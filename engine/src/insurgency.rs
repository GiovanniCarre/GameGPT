//! Insurrections dans les provinces conquises et groupes rebelles sur la carte.
//!
//! Une province occupée par le joueur accumule de la résistance : elle monte avec le temps
//! et les destructions, baisse avec des divisions stationnées dans la province. Au-delà d’un
//! seuil, des rebelles tiennent une zone de la province. Une révolte intérieure laissée sans
//! réponse produit aussi des rebelles. Des divisions autonomes partent d’elles-mêmes vers leur
//! zone et les combattent depuis cette zone ou une zone voisine. Sans renforts en route ni
//! divisions au contact pendant 48 heures, ils libèrent la province occupée (ou, chez nous,
//! minent stabilité et popularité chaque jour).
use serde::{Deserialize, Serialize};
use crate::{divisions::{Controllers, is_ground}, economy::Economy, nation::Nation, operations::{Group, Operations, Point, distance}};

#[derive(Clone, Serialize, Deserialize)]
pub struct Insurgency { pub region_id: u32, pub name: String, pub original: String, pub resistance: f64, pub garrison: f64, pub since: u64 }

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

    /// Avance d’une heure résistance et rebelles du joueur.
    pub(crate) fn tick_insurgency(&mut self, n: &mut Nation, e: &mut Economy, hour: u64) {
        let player = e.profile.code.clone();
        // 1. Résistance des provinces que nous occupons.
        let occupied: Vec<(u32, String, String)> = n.controls.iter().filter(|c| c.occupied && c.owner == player && c.original != player).map(|c| (c.region_id, c.name.clone(), c.original.clone())).collect();
        self.insurgencies.retain(|v| occupied.iter().any(|(id, _, _)| *id == v.region_id));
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
                None => { self.insurgencies.push(Insurgency { region_id: region, name: name.clone(), original: original.clone(), resistance: 10., garrison: 0., since: hour }); self.insurgencies.len() - 1 }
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
