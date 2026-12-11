//! Insurrections dans les provinces conquises et groupes rebelles sur la carte.
//!
//! Une province occupée par le joueur accumule de la résistance : elle monte avec le temps
//! et les destructions, baisse avec des divisions stationnées dans la province. Au-delà d’un
//! seuil, des rebelles tiennent une zone de la province. Une révolte intérieure laissée sans
//! réponse produit aussi des rebelles. Des divisions autonomes partent d’elles-mêmes vers leur
//! zone et les combattent depuis cette zone ou une zone voisine. Sans renforts en route ni
//! divisions au contact pendant 48 heures, ils libèrent la province occupée (ou, chez nous,
//! minent stabilité et popularité chaque jour).
use std::collections::{HashMap, HashSet};
use serde::{Deserialize, Serialize};
use crate::{divisions::{Controllers, is_ground}, economy::Economy, nation::Nation, operations::{Group, Operations, Point, distance}};

#[derive(Clone, Serialize, Deserialize)]
pub struct Insurgency { pub region_id: u32, pub name: String, pub original: String, pub resistance: f64, pub garrison: f64, pub since: u64,
    /// Divisions envoyées en garnison ; elles suivent la province si elle est annexée.
    #[serde(default)] pub garrison_ids: Vec<u64> }

#[derive(Clone, Serialize, Deserialize)]
pub struct Rebels {
    pub id: u64, pub region_id: u32, pub name: String,
    /// "occupation" (province conquise) ou "revolt" (révolte intérieure).
    pub cause: String,
    /// Pays dont les rebelles réclament la province (le propriétaire légal), ou notre pays pour une révolte.
    pub homeland: String,
    pub position: Point, pub fighters: f64, pub nominal: f64,
    /// Zone militaire tenue par les rebelles (0 : aucune zone connue).
    #[serde(default)] pub zone: u32,
    /// active, destroyed, victorious
    pub status: String, pub started_hour: u64, pub ended_hour: Option<u64>,
    pub unopposed_hours: u32, pub revolt: Option<u64>, pub losses: f64, pub inflicted: f64,
    /// Nos groupes envoyés automatiquement contre ces rebelles ; ils reprennent l’autonomie à la fin.
    #[serde(default)] pub assigned: Vec<u64>,
}

/// Province annexée par le joueur : sa résistance exige une vraie garnison (des divisions sur place,
/// payées comme le reste de l'armée) et retient une part de son économie. Bien tenue, elle se résorbe
/// en deux ans au plus ; sans garnison suffisante, elle remonte.
#[derive(Clone, Serialize, Deserialize)]
pub struct Integration {
    pub region_id: u32, pub name: String, pub original: String, pub since: u64,
    /// Résistance actuelle et de départ (0 à 100).
    pub resistance: f64, pub initial: f64,
    /// Habitants de la province et production annuelle réelle qu'elle apporte, en monnaie du joueur.
    pub population: f64, pub output: f64,
    /// Production encore retenue par la résistance (déjà retirée du PIB, rendue mois après mois).
    pub withheld: f64,
    /// Divisions envoyées automatiquement en garnison ; elles reprennent l'autonomie à la fin.
    #[serde(default)] pub garrison_ids: Vec<u64>,
}

/// Durée de l'intégration, en mois de 720 heures.
const INTEGRATION_MONTHS: f64 = 24.;
const MONTH: u64 = 720;
/// À résistance 100 : part de la production de la province perdue, et garnison exigée par habitant.
const INTEGRATION_OUTPUT_LOSS: f64 = 0.6;
const INTEGRATION_MANPOWER: f64 = 0.012;
/// Garnison exigée par une province annexée, selon sa population et sa résistance.
fn garrison_need(v: &Integration) -> f64 { v.population * INTEGRATION_MANPOWER * v.resistance / 100. }


/// Seuil de résistance qui fait apparaître un groupe rebelle.
const UPRISING: f64 = 70.;
/// Effectif de garnison qui neutralise entièrement la hausse de la résistance.
const FULL_GARRISON: f64 = 5000.;
/// Heures sans opposition avant que les rebelles ne prennent la province.
const TAKEOVER_HOURS: u32 = 48;

impl Operations {
    fn province_anchor(&self, region: u32) -> Option<Point> {
        self.cities.iter().filter(|c| c.region_id == region).max_by(|a, b| a.population.total_cmp(&b.population)).map(|c| c.position)
            .or_else(|| self.region_weights.iter().find(|r| r.region_id == region).and_then(|r| r.position))
    }
    /// Divisions terrestres disponibles d’un pays qui satisfont `place`.
    fn divisions_where(&self, country: &str, hour: u64, place: &dyn Fn(&Group) -> bool) -> Vec<usize> {
        self.groups.iter().enumerate()
            .filter(|(_, g)| g.country == country && g.status != "destroyed" && g.ready_hour <= hour && g.personnel > 0. && is_ground(&g.branch) && place(g))
            .map(|(i, _)| i).collect()
    }
    /// Divisions au contact des rebelles : dans leur zone ou une zone voisine.
    fn facing(&self, country: &str, r: &Rebels, hour: u64) -> Vec<usize> {
        if r.zone == 0 { return self.divisions_where(country, hour, &|g: &Group| g.region_id == r.region_id); }
        self.divisions_where(country, hour, &|g: &Group| g.zone_id == r.zone || self.adjacent(g.zone_id, r.zone))
    }
    fn spawn_rebels(&mut self, hour: u64, region: u32, name: String, cause: &str, homeland: String, at: Point, fighters: f64, revolt: Option<u64>) {
        if self.rebels.len() >= 60 { if let Some(i) = self.rebels.iter().position(|r| r.status != "active") { self.rebels.remove(i); } else { return; } }
        let id = self.id();
        // Les rebelles tiennent la zone de la province la plus proche de la ville, ou de la révolte.
        let zone = self.zone_near(region, at).unwrap_or(0);
        let position = self.anchor(zone).unwrap_or([at[0] + 0.12, at[1] - 0.08]);
        self.rebels.push(Rebels { id, region_id: region, name: name.clone(), cause: cause.into(), homeland, position, fighters, nominal: fighters, zone, status: "active".into(), started_hour: hour, ended_hour: None, unopposed_hours: 0, revolt, losses: 0., inflicted: 0., assigned: vec![] });
    }

    /// Une partie de l’armée part d’elle-même : les divisions autonomes les plus proches, hors armée et
    /// hors attaque, jusqu’à 1,5 fois la puissance rebelle (trois divisions au plus). Elles rejoignent
    /// la zone rebelle de zone en zone à travers notre territoire.
    fn dispatch_against(&mut self, i: usize, n: &Nation, e: &Economy, control: &Controllers, player: &str, hour: u64) {
        let r = self.rebels[i].clone();
        let alive = |g: &Group| g.status != "destroyed" && g.personnel >= 1.;
        let living: Vec<u64> = self.rebels[i].assigned.iter().copied().filter(|id| self.groups.iter().any(|g| g.id == *id && alive(g))).collect();
        self.rebels[i].assigned = living;
        let mut sent: f64 = self.rebels[i].assigned.iter().filter_map(|id| self.groups.iter().find(|g| g.id == *id)).map(|g| self.battle_power(g, n, e)).sum();
        let needed = r.fighters * 0.6 * 1.5;
        if r.zone == 0 || sent >= needed || self.rebels[i].assigned.len() >= 3 { return; }
        let busy: Vec<u64> = self.rebels.iter().filter(|v| v.status == "active").flat_map(|v| v.assigned.iter().copied()).chain(n.counterpowers.revolts.iter().filter(|v| v.status == "active").filter_map(|v| v.group)).collect();
        let mut candidates: Vec<(usize, f64)> = self.groups.iter().enumerate()
            .filter(|(_, g)| g.country == player && alive(g) && g.automatic && g.army.is_none() && g.ready_hour <= hour && g.attack_zone.is_none() && g.route.is_empty() && g.personnel >= 500. && is_ground(&g.branch) && !busy.contains(&g.id) && distance(g.position, r.position) < 2000.)
            .map(|(j, g)| (j, distance(g.position, r.position))).collect();
        candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (j, _) in candidates {
            if sent >= needed || self.rebels[i].assigned.len() >= 3 { break; }
            // Sans itinéraire à travers notre territoire, la division suivante est essayée.
            if self.order_division(control, j, r.zone).is_err() { continue; }
            sent += self.battle_power(&self.groups[j], n, e);
            let g = &mut self.groups[j];
            g.automatic = false; g.ai_plan = None;
            let id = g.id;
            self.rebels[i].assigned.push(id);
        }
    }
    /// Fin des rebelles : nos divisions engagées s’arrêtent et redeviennent autonomes.
    fn release(&mut self, i: usize) {
        let assigned = std::mem::take(&mut self.rebels[i].assigned);
        let indexes: Vec<usize> = self.groups.iter().enumerate().filter(|(_, g)| assigned.contains(&g.id) && g.status != "destroyed").map(|(j, _)| j).collect();
        for j in indexes { self.clear_division_order(j); let g = &mut self.groups[j]; g.automatic = true; g.ai_plan = None; }
    }

    /// Début de l'intégration d'une province annexée par le joueur. La résistance de départ dépend des
    /// destructions et de la résistance accumulée sous l'occupation ; la part retenue de son économie
    /// est retirée tout de suite du PIB. `output` : production annuelle réelle, en monnaie du joueur.
    pub(crate) fn start_integration(&mut self, e: &mut Economy, region: u32, name: String, original: String, population: f64, output: f64, hour: u64) {
        let damage = { let v: Vec<f64> = self.cities.iter().filter(|c| c.region_id == region).map(|c| c.damage).collect(); if v.is_empty() { 0. } else { v.iter().sum::<f64>() / v.len() as f64 / 100. } };
        let occupation = self.insurgencies.iter().find(|v| v.region_id == region).map(|v| v.resistance).unwrap_or(0.);
        let initial = (55. + damage * 30. + occupation * 0.3).clamp(30., 100.);
        let withheld = (output * INTEGRATION_OUTPUT_LOSS * initial / 100.).max(0.);
        e.real_gdp = (e.real_gdp - withheld).max(1.);
        // La garnison d'occupation reste sur place et devient celle de l'intégration.
        let inherited = self.insurgencies.iter_mut().find(|v| v.region_id == region).map(|v| std::mem::take(&mut v.garrison_ids)).unwrap_or_default();
        self.integrations.retain(|v| v.region_id != region);
        self.integrations.push(Integration { region_id: region, name, original, since: hour, resistance: initial, initial, population: population.max(0.), output: output.max(0.), withheld, garrison_ids: inherited });
    }

    /// Garnison exigée par la résistance de toutes les provinces annexées.
    pub(crate) fn resistance_manpower(&self) -> f64 {
        self.integrations.iter().map(garrison_need).sum()
    }
    /// Hommes réellement en garnison dans une province (divisions terrestres prêtes présentes).
    fn garrison_in(&self, country: &str, region: u32, hour: u64) -> f64 {
        self.divisions_where(country, hour, &|g: &Group| g.region_id == region).iter().map(|&j| self.groups[j].personnel).sum()
    }
    /// Divisions affectées en garnison, dans les provinces occupées comme dans les provinces annexées.
    pub(crate) fn garrison_held(&self) -> HashSet<u64> {
        self.integrations.iter().flat_map(|v| v.garrison_ids.iter().copied()).chain(self.insurgencies.iter().flat_map(|v| v.garrison_ids.iter().copied())).collect()
    }
    /// Zone de la province tenue par le joueur, où la garnison se poste.
    fn post_zone(&self, control: &Controllers, player: &str, region: u32) -> Option<u32> {
        let zones = self.province_zones.get(&region)?;
        let main = self.main_zone(region).filter(|z| control.get(z).is_some_and(|c| c == player));
        main.or_else(|| zones.iter().copied().find(|z| control.get(z).is_some_and(|c| c == player)))
    }
    /// Chaque jour : chaque province occupée ou annexée dont la garnison est insuffisante reçoit la division
    /// disponible la plus proche, où qu'elle soit. En paix, une division d'armée peut être détachée sur place
    /// (l'armée en garde au moins deux) : pas de retour à la base. En guerre, les armées ne sont pas touchées.
    /// Le surplus, au-delà du besoin, est rendu chaque jour. La garnison reste jusqu'à la fin de la
    /// résistance, et passe d'elle-même de l'occupation à l'annexion.
    fn dispatch_garrisons(&mut self, n: &Nation, player: &str, hour: u64) {
        let control = self.controllers(n);
        let usable = |g: &Group| g.country == player && is_ground(&g.branch) && g.status != "destroyed" && g.status != "at_sea" && g.personnel >= 1.;
        // Une division détruite, partie en mer ou versée dans une armée par le joueur n'est plus une garnison.
        let keep: HashSet<u64> = self.groups.iter().filter(|g| usable(g) && g.army.is_none() && self.landing_phase(g.id).is_none()).map(|g| g.id).collect();
        for v in self.integrations.iter_mut() { v.garrison_ids.retain(|id| keep.contains(id)); }
        for v in self.insurgencies.iter_mut() { v.garrison_ids.retain(|id| keep.contains(id)); }
        // Postes à tenir : (annexée, index, province, effectif exigé).
        let posts: Vec<(bool, usize, u32, f64)> = self.integrations.iter().enumerate().map(|(i, v)| (true, i, v.region_id, garrison_need(v)))
            .chain(self.insurgencies.iter().enumerate().map(|(i, v)| (false, i, v.region_id, FULL_GARRISON))).collect();
        let ids_of = |ops: &Operations, annexed: bool, i: usize| if annexed { ops.integrations[i].garrison_ids.clone() } else { ops.insurgencies[i].garrison_ids.clone() };
        // Garnison affectée qui n'est ni sur place ni en route : nouvel ordre ; sans itinéraire, transfert direct.
        for &(annexed, i, region, _) in &posts {
            let Some(zone) = self.post_zone(&control, player, region) else { continue };
            for id in ids_of(self, annexed, i) {
                let Some(j) = self.groups.iter().position(|g| g.id == id) else { continue };
                let g = &self.groups[j];
                if g.region_id == region || (!g.route.is_empty() && g.destination_region == Some(region)) || g.attack_zone.is_some() || g.ready_hour > hour { continue; }
                if self.order_division(&control, j, zone).is_err() { self.place(j, zone); self.clear_division_order(j); }
                self.groups[j].automatic = false;
            }
        }
        // Surplus : quand la résistance baisse, le besoin baisse aussi. Les divisions affectées au-delà du besoin
        // (les plus petites et celles encore en route d'abord) redeviennent libres pour le front.
        let mut freed: Vec<u64> = vec![];
        for &(annexed, i, region, need) in &posts {
            let mut present = self.garrison_in(player, region, hour);
            let mut ids = ids_of(self, annexed, i);
            let here = |ops: &Operations, id: u64| ops.groups.iter().find(|g| g.id == id).map(|g| if g.region_id == region { g.personnel } else { 0. }).unwrap_or(0.);
            ids.sort_by(|a, b| here(self, *a).total_cmp(&here(self, *b)).then(a.cmp(b)));
            let mut kept = vec![];
            for id in ids {
                let p = here(self, id);
                if present - p >= need { present -= p; freed.push(id); } else { kept.push(id); }
            }
            if annexed { self.integrations[i].garrison_ids = kept; } else { self.insurgencies[i].garrison_ids = kept; }
        }
        if !freed.is_empty() {
            for g in self.groups.iter_mut().filter(|g| freed.contains(&g.id)) { g.automatic = true; g.ai_plan = None; }
        }
        // En guerre, les armées gardent toutes leurs divisions : seules les divisions libres partent en garnison.
        let at_war = self.campaigns.iter().any(|c| c.active && (c.a == player || c.b == player));
        let mut army_size = HashMap::<u64, usize>::new();
        for g in self.groups.iter().filter(|g| usable(g)) { if let Some(a) = g.army { *army_size.entry(a).or_default() += 1; } }
        let mut deficits: Vec<(bool, usize, u32, f64)> = posts.iter().map(|&(annexed, i, region, need)| {
            let ids = ids_of(self, annexed, i);
            let assigned: f64 = ids.iter().filter_map(|id| self.groups.iter().find(|g| g.id == *id)).map(|g| g.personnel).sum();
            let here: f64 = ids.iter().filter_map(|id| self.groups.iter().find(|g| g.id == *id && g.region_id == region)).map(|g| g.personnel).sum();
            // Les autres divisions déjà présentes comptent aussi.
            let others = (self.garrison_in(player, region, hour) - here).max(0.);
            (annexed, i, region, need - assigned - others)
        }).filter(|v| v.3 > 1000.).collect();
        deficits.sort_by(|a, b| b.3.total_cmp(&a.3).then(a.2.cmp(&b.2)));
        let mut skip: HashSet<u64> = self.garrison_held();
        skip.extend(self.rebels.iter().filter(|r| r.status == "active").flat_map(|r| r.assigned.iter().copied()));
        skip.extend(n.counterpowers.revolts.iter().filter(|r| r.status == "active").filter_map(|r| r.group));
        for (annexed, i, region, mut deficit) in deficits {
            let Some(zone) = self.post_zone(&control, player, region) else { continue };
            let Some(goal) = self.anchor(zone) else { continue };
            while deficit > 0. {
                let candidate = self.groups.iter().enumerate()
                    .filter(|(_, g)| usable(g) && g.ready_hour <= hour && g.personnel >= 1000. && g.attack_zone.is_none() && !skip.contains(&g.id)
                        && self.landing_phase(g.id).is_none()
                        && match g.army { None => g.automatic || (g.route.is_empty() && g.destination_zone.is_none()), Some(a) => !at_war && army_size.get(&a).copied().unwrap_or(0) > 2 })
                    // Les divisions libres d'abord ; une division d'armée doit être nettement plus proche pour être détachée.
                    .min_by(|(_, a), (_, b)| {
                        let score = |g: &Group| distance(g.position, goal) + if g.army.is_some() { 400. } else { 0. };
                        score(a).total_cmp(&score(b)).then(a.id.cmp(&b.id))
                    }).map(|(j, _)| j);
                let Some(j) = candidate else { break };
                let id = self.groups[j].id;
                skip.insert(id);
                if let Some(a) = self.groups[j].army { if let Some(k) = army_size.get_mut(&a) { *k -= 1; } self.groups[j].army = None; }
                // Aucun itinéraire terrestre (île, territoire coupé) : transfert direct.
                if self.groups[j].zone_id != zone && self.order_division(&control, j, zone).is_err() { self.place(j, zone); self.clear_division_order(j); }
                self.groups[j].automatic = false;
                if annexed { self.integrations[i].garrison_ids.push(id); } else { self.insurgencies[i].garrison_ids.push(id); }
                deficit -= self.groups[j].personnel;
            }
        }
    }
    /// Rend l'autonomie aux garnisons d'une province intégrée ou reperdue.
    fn release_garrisons(&mut self, ids: &[u64]) {
        for g in self.groups.iter_mut().filter(|g| ids.contains(&g.id)) { g.automatic = true; }
    }

    /// Chaque mois : la résistance des provinces annexées baisse, l'économie retenue revient au PIB.
    fn tick_integration(&mut self, n: &Nation, e: &mut Economy, hour: u64) {
        if self.integrations.is_empty() { return; }
        let player = e.profile.code.clone();
        // Province reperdue : son intégration n'a plus d'objet, ses garnisons redeviennent libres.
        let lost: Vec<u64> = self.integrations.iter().filter(|v| !n.controls.iter().any(|c| c.region_id == v.region_id && c.owner == player && !c.occupied)).flat_map(|v| v.garrison_ids.clone()).collect();
        self.release_garrisons(&lost);
        self.integrations.retain(|v| n.controls.iter().any(|c| c.region_id == v.region_id && c.owner == player && !c.occupied));
        // Mise à jour quotidienne : la résistance baisse (ou remonte) un peu chaque jour.
        if hour % 24 != 0 { return; }
        let day = 24. / MONTH as f64;
        let mut short = (0., 0_usize);
        for i in 0..self.integrations.len() {
            let region = self.integrations[i].region_id;
            let garrison = self.garrison_in(&player, region, hour);
            let need = garrison_need(&self.integrations[i]);
            // Couverture de la garnison exigée : 0 = province livrée à elle-même, 1 = tenue, 2 = quadrillée.
            let coverage = if need < 1. { 1. } else { garrison / need };
            let v = &mut self.integrations[i];
            // Sans garnison la résistance remonte d'un demi-pas par mois ; tenue, elle baisse d'un pas ; au double, d'un pas et demi.
            let factor = if coverage < 1. { 1.5 * coverage - 0.5 } else { 1. + 0.5 * (coverage - 1.).min(1.) };
            let step = v.initial / INTEGRATION_MONTHS * factor * day;
            let expired = hour.saturating_sub(v.since) >= MONTH * INTEGRATION_MONTHS as u64 && coverage >= 1.;
            v.resistance = if expired { 0. } else { (v.resistance - step).clamp(0., 100.) };
            if coverage < 1. { short.0 += need - garrison; short.1 += 1; }
            let target = v.output * INTEGRATION_OUTPUT_LOSS * v.resistance / 100.;
            // La production retenue suit la résistance : rendue quand elle baisse, reprise quand elle remonte.
            let release = v.withheld - target;
            v.withheld = target;
            e.real_gdp = (e.real_gdp + release).max(1.);
        }
        if short.1 > 0 && hour % MONTH == 0 { self.report(hour, None, &player, format!("Garnisons insuffisantes dans {} province(s) annexée(s) : il manque {:.0} soldats sur place. La résistance y baisse mal ; recrutez des divisions : la plus proche s’y rend d’elle-même, détachée de son armée si besoin.", short.1, short.0)); }
        let freed: Vec<u64> = self.integrations.iter().filter(|v| v.resistance <= 0.).flat_map(|v| v.garrison_ids.clone()).collect();
        self.release_garrisons(&freed);
        let done: Vec<String> = self.integrations.iter().filter(|v| v.resistance <= 0.).map(|v| v.name.clone()).collect();
        self.integrations.retain(|v| v.resistance > 0.);
        for name in done { self.report(hour, None, &player, format!("{name} est pleinement intégrée : la résistance s’est éteinte, son économie tourne à plein et nos hommes y sont libérés.")); }
    }

    /// Avance d’une heure résistance et rebelles du joueur.
    pub(crate) fn tick_insurgency(&mut self, n: &mut Nation, e: &mut Economy, hour: u64) {
        let player = e.profile.code.clone();
        self.tick_integration(n, e, hour);
        // 1. Résistance des provinces que nous occupons.
        let occupied: Vec<(u32, String, String)> = n.controls.iter().filter(|c| c.occupied && c.owner == player && c.original != player).map(|c| (c.region_id, c.name.clone(), c.original.clone())).collect();
        let ended: Vec<u64> = self.insurgencies.iter().filter(|v| !occupied.iter().any(|(id, _, _)| *id == v.region_id)).flat_map(|v| v.garrison_ids.clone()).collect();
        self.insurgencies.retain(|v| occupied.iter().any(|(id, _, _)| *id == v.region_id));
        if !ended.is_empty() { let held = self.garrison_held(); let free: Vec<u64> = ended.into_iter().filter(|id| !held.contains(id)).collect(); self.release_garrisons(&free); }
        for (region, name, original) in occupied {
            let Some(anchor) = self.province_anchor(region) else { continue };
            let garrison: f64 = self.divisions_where(&player, hour, &|g: &Group| g.region_id == region).iter().map(|&i| self.groups[i].personnel).sum();
            let damage = { let v: Vec<f64> = self.cities.iter().filter(|c| c.region_id == region).map(|c| c.damage).collect(); if v.is_empty() { 0. } else { v.iter().sum::<f64>() / v.len() as f64 / 100. } };
            let at_war = self.fighting(&player, &original);
            let rebels_active = self.rebels.iter().any(|r| r.status == "active" && r.region_id == region);
            // +6 par jour au départ, jusqu’à +13 avec destructions et guerre en cours ; une garnison pleine retire 14 par jour.
            let growth = 0.25 + damage * 0.2 + if at_war { 0.1 } else { 0. } + (50. - n.popularity).max(0.) * 0.002;
            let suppression = (garrison / FULL_GARRISON).min(1.5) * 0.6;
            let entry = match self.insurgencies.iter().position(|v| v.region_id == region) {
                Some(i) => i,
                None => { self.insurgencies.push(Insurgency { region_id: region, name: name.clone(), original: original.clone(), resistance: 10., garrison: 0., since: hour, garrison_ids: vec![] }); self.insurgencies.len() - 1 }
            };
            let v = &mut self.insurgencies[entry];
            v.garrison = garrison;
            if !rebels_active { v.resistance = (v.resistance + growth - suppression).clamp(0., 100.); }
            if v.resistance >= UPRISING && !rebels_active {
                let fighters = 1500. + v.resistance * 40.;
                v.resistance -= 35.;
                self.spawn_rebels(hour, region, name.clone(), "occupation", original.clone(), anchor, fighters, None);
                self.report(hour, None, &player, format!("Insurrection en {name} : {fighters:.0} combattants prennent les armes contre notre occupation. Des divisions partent d’elles-mêmes les combattre ; sans elles, la province serait perdue en 48 heures."));
            }
        }
        if hour % 24 == 0 { self.dispatch_garrisons(n, &player, hour); }
        // 2. Révoltes intérieures sans réponse : elles s’arment.
        let neglected: Vec<(u64, u32, String, Point, f64)> = n.counterpowers.revolts.iter()
            .filter(|r| r.status == "active" && r.intensity >= 90. && r.resolve_hour.is_none() && r.group.is_none() && hour.saturating_sub(r.started_hour) >= 72)
            .map(|r| (r.id, r.region_id, r.name.clone(), r.position, r.participants)).collect();
        for (id, region, name, position, participants) in neglected {
            if self.rebels.iter().any(|r| r.revolt == Some(id)) { continue; }
            let fighters = (participants * 0.05).clamp(500., 8000.);
            self.spawn_rebels(hour, region, name.clone(), "revolt", player.clone(), position, fighters, Some(id));
            self.report(hour, None, &player, format!("La révolte de {name} prend les armes : {fighters:.0} rebelles. Des divisions partent d’elles-mêmes les combattre."));
        }
        // 3. Renforts automatiques, combats et prises de province.
        let control = if self.rebels.iter().any(|r| r.status == "active") { self.controllers(n) } else { Controllers::new() };
        for i in 0..self.rebels.len() {
            if self.rebels[i].status != "active" { continue; }
            let r = self.rebels[i].clone();
            // Révolte apaisée autrement, ou province rendue par traité : les rebelles déposent les armes.
            let cause_over = match r.revolt {
                Some(id) => !n.counterpowers.revolts.iter().any(|v| v.id == id && v.status == "active"),
                None => !n.controls.iter().any(|c| c.region_id == r.region_id && c.occupied && c.owner == player),
            };
            if cause_over { let rebel = &mut self.rebels[i]; rebel.status = "disbanded".into(); rebel.ended_hour = Some(hour); self.release(i); continue; }
            self.dispatch_against(i, n, e, &control, &player, hour);
            let near = self.facing(&player, &r, hour);
            if near.is_empty() {
                // Tant que des renforts sont en route, la province ne tombe pas : le compte à rebours attend leur arrivée.
                let en_route = !self.rebels[i].assigned.is_empty();
                let rebel = &mut self.rebels[i];
                if !en_route { rebel.unopposed_hours += 1; }
                rebel.fighters = (rebel.fighters * 1.0008).min(rebel.nominal * 1.6);
                if r.cause == "revolt" {
                    // Chez nous, des rebelles libres sapent l’autorité chaque jour.
                    if !en_route && rebel.unopposed_hours > 0 && rebel.unopposed_hours % 24 == 0 { n.stability = (n.stability - 1.5).max(0.); n.popularity = (n.popularity - 0.8).max(0.); n.counterpowers.legitimacy = (n.counterpowers.legitimacy - 1.).max(0.); }
                } else if rebel.unopposed_hours >= TAKEOVER_HOURS {
                    rebel.status = "victorious".into(); rebel.ended_hour = Some(hour);
                    self.release(i);
                    self.liberate(n, r.region_id, &r.homeland);
                    self.report(hour, None, &player, format!("Les rebelles ont repris {} : la province retourne à son propriétaire légal.", r.name));
                }
                continue;
            }
            self.rebels[i].unopposed_hours = 0;
            // Milices sans matériel lourd : 0,6 de puissance par combattant.
            let ours: f64 = near.iter().map(|&j| self.battle_power(&self.groups[j], n, e)).sum();
            let theirs = r.fighters * 0.6;
            let total = (ours + theirs).max(1.);
            let rebel_loss = (r.fighters * 0.006 * ours / total * (ours / theirs.max(1.)).sqrt().clamp(0.5, 4.)).min(r.fighters);
            let personnel: f64 = near.iter().map(|&j| self.groups[j].personnel).sum();
            let our_loss = (personnel * 0.0012 * theirs / total * (theirs / ours.max(1.)).sqrt().clamp(0.5, 3.)).min(personnel);
            for &j in &near {
                let g = &mut self.groups[j];
                let loss = our_loss * g.personnel / personnel.max(1.);
                g.equipment = (g.equipment - g.equipment * loss / g.personnel.max(1.)).max(0.);
                g.personnel = (g.personnel - loss).max(0.);
                if g.personnel < 1. { g.status = "destroyed".into(); g.equipment = 0.; }
            }
            self.casualties(n, e, &player, our_loss, false);
            let rebel = &mut self.rebels[i];
            rebel.fighters -= rebel_loss; rebel.losses += rebel_loss; rebel.inflicted += our_loss;
            if rebel.fighters < 100. {
                rebel.status = "destroyed".into(); rebel.ended_hour = Some(hour); rebel.fighters = 0.;
                let (losses, inflicted) = (rebel.losses, rebel.inflicted);
                self.release(i);
                if let Some(v) = self.insurgencies.iter_mut().find(|v| v.region_id == r.region_id) { v.resistance = (v.resistance - 30.).max(0.); }
                if let Some(id) = r.revolt { if let Some(revolt) = n.counterpowers.revolts.iter_mut().find(|v| v.id == id && v.status == "active") { revolt.status = "resolved".into(); revolt.intensity = 0.; } }
                self.report(hour, None, &player, format!("Les rebelles de {} sont dispersés : {losses:.0} tués dans leurs rangs, {inflicted:.0} pertes chez nous.", r.name));
            }
        }
    }

    /// Les rebelles victorieux rendent la province à son propriétaire légal.
    fn liberate(&mut self, n: &mut Nation, region: u32, homeland: &str) {
        for city in self.cities.iter_mut().filter(|c| c.region_id == region) {
            if city.country == homeland { city.controlled_by = None; } else { city.controlled_by = Some(homeland.into()); }
            city.occupied_since = None;
        }
        if let Some(control) = n.controls.iter_mut().find(|c| c.region_id == region) { control.owner = control.original.clone(); control.occupied = false; }
        // Les zones que nous tenions dans la province reviennent aussi à son propriétaire.
        let zones = self.province_zones.get(&region).cloned().unwrap_or_default();
        for z in zones { self.zone_control.remove(&z); }
        for campaign in &mut self.campaigns { campaign.occupied.retain(|id| *id != region); }
        self.insurgencies.retain(|v| v.region_id != region);
    }
}
