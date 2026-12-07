//! Insurrections dans les provinces conquises et groupes rebelles sur la carte.
//!
//! Une province occupée par le joueur accumule de la résistance : elle monte avec le temps
//! et les destructions, baisse avec une garnison terrestre sur place. Au-delà d’un seuil, un
//! groupe rebelle apparaît. Une révolte intérieure laissée sans réponse produit aussi des
//! rebelles. Les rebelles se battent contre nos troupes terrestres à moins de 30 km ; s’ils
//! tiennent 48 heures sans opposition, ils libèrent la province occupée (ou, chez nous,
//! minent stabilité et popularité chaque jour).
use serde::{Deserialize, Serialize};
use crate::{economy::Economy, nation::Nation, operations::{Operations, Point, distance}};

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
    /// active, destroyed, victorious
    pub status: String, pub started_hour: u64, pub ended_hour: Option<u64>,
    pub unopposed_hours: u32, pub revolt: Option<u64>, pub losses: f64, pub inflicted: f64,
    /// Nos groupes envoyés automatiquement contre ces rebelles ; ils reprennent l’autonomie à la fin.
    #[serde(default)] pub assigned: Vec<u64>,
}

/// Seuil de résistance qui fait apparaître un groupe rebelle.
const UPRISING: f64 = 70.;
/// Rayon d’engagement et de garnison autour du point d’ancrage de la province.
const RANGE: f64 = 30.;
const GARRISON_RANGE: f64 = 40.;
/// Effectif de garnison qui neutralise entièrement la hausse de la résistance.
const FULL_GARRISON: f64 = 5000.;
/// Heures sans opposition avant que les rebelles ne prennent la province.
const TAKEOVER_HOURS: u32 = 48;

impl Operations {
    fn province_anchor(&self, region: u32) -> Option<Point> {
        self.cities.iter().filter(|c| c.region_id == region).max_by(|a, b| a.population.total_cmp(&b.population)).map(|c| c.position)
            .or_else(|| self.region_weights.iter().find(|r| r.region_id == region).and_then(|r| r.position))
    }
    fn ground_near(&self, country: &str, at: Point, range: f64, hour: u64) -> Vec<usize> {
        self.groups.iter().enumerate()
            .filter(|(_, g)| g.country == country && g.status != "destroyed" && g.ready_hour <= hour && g.personnel > 0. && ["infantry", "armor"].contains(&g.branch.as_str()) && distance(g.position, at) < range)
            .map(|(i, _)| i).collect()
    }
    fn spawn_rebels(&mut self, hour: u64, region: u32, name: String, cause: &str, homeland: String, at: Point, fighters: f64, revolt: Option<u64>) {
        if self.rebels.len() >= 60 { if let Some(i) = self.rebels.iter().position(|r| r.status != "active") { self.rebels.remove(i); } else { return; } }
        let id = self.id();
        // Légèrement décalés de la ville : les rebelles tiennent la campagne autour.
        let position = [at[0] + 0.12, at[1] - 0.08];
        self.rebels.push(Rebels { id, region_id: region, name: name.clone(), cause: cause.into(), homeland, position, fighters, nominal: fighters, status: "active".into(), started_hour: hour, ended_hour: None, unopposed_hours: 0, revolt, losses: 0., inflicted: 0., assigned: vec![] });
    }

    /// Une partie de l’armée part d’elle-même : les groupes terrestres autonomes les plus proches,
    /// jusqu’à 1,5 fois la puissance rebelle (trois groupes au plus), en épargnant ceux qui attaquent.
    fn dispatch_against(&mut self, i: usize, n: &Nation, e: &Economy, player: &str, hour: u64) {
        let r = self.rebels[i].clone();
        let alive = |g: &crate::operations::Group| g.status != "destroyed" && g.personnel >= 1.;
        let living: Vec<u64> = self.rebels[i].assigned.iter().copied().filter(|id| self.groups.iter().any(|g| g.id == *id && alive(g))).collect();
        self.rebels[i].assigned = living;
        let mut sent: f64 = self.rebels[i].assigned.iter().filter_map(|id| self.groups.iter().find(|g| g.id == *id)).map(|g| self.battle_power(g, n, e)).sum();
        let needed = r.fighters * 0.6 * 1.5;
        if sent >= needed || self.rebels[i].assigned.len() >= 3 { return; }
        let busy: Vec<u64> = self.rebels.iter().filter(|v| v.status == "active").flat_map(|v| v.assigned.iter().copied()).chain(n.counterpowers.revolts.iter().filter(|v| v.status == "active").filter_map(|v| v.group)).collect();
        let mut candidates: Vec<(usize, f64)> = self.groups.iter().enumerate()
            .filter(|(_, g)| g.country == player && alive(g) && g.automatic && g.ready_hour <= hour && g.attack_target.is_none() && ["infantry", "armor"].contains(&g.branch.as_str()) && !busy.contains(&g.id) && distance(g.position, r.position) < 1500.)
            .map(|(j, g)| (j, distance(g.position, r.position))).collect();
        candidates.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (j, _) in candidates {
            if sent >= needed || self.rebels[i].assigned.len() >= 3 { break; }
            sent += self.battle_power(&self.groups[j], n, e);
            let g = &mut self.groups[j];
            g.automatic = false; g.ai_plan = None; g.attack_target = None;
            g.destination = Some(r.position); g.destination_region = Some(r.region_id); g.status = "moving".into(); g.stationed_since = None;
            let id = g.id;
            self.rebels[i].assigned.push(id);
        }
    }
    /// Fin des rebelles : nos groupes engagés redeviennent autonomes.
    fn release(&mut self, i: usize) {
        let assigned = std::mem::take(&mut self.rebels[i].assigned);
        for g in self.groups.iter_mut().filter(|g| assigned.contains(&g.id) && g.status != "destroyed") { g.automatic = true; g.ai_plan = None; if g.destination.is_some() { g.destination = None; g.status = "ready".into(); } }
    }

    /// Avance d’une heure résistance et rebelles du joueur.
    pub(crate) fn tick_insurgency(&mut self, n: &mut Nation, e: &mut Economy, hour: u64) {
        let player = e.profile.code.clone();
        // 1. Résistance des provinces que nous occupons.
        let occupied: Vec<(u32, String, String)> = n.controls.iter().filter(|c| c.occupied && c.owner == player && c.original != player).map(|c| (c.region_id, c.name.clone(), c.original.clone())).collect();
        self.insurgencies.retain(|v| occupied.iter().any(|(id, _, _)| *id == v.region_id));
        for (region, name, original) in occupied {
            let Some(anchor) = self.province_anchor(region) else { continue };
            let garrison: f64 = self.ground_near(&player, anchor, GARRISON_RANGE, hour).iter().map(|&i| self.groups[i].personnel).sum();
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
                self.report(hour, None, &player, format!("Insurrection en {name} : {fighters:.0} combattants prennent les armes contre notre occupation. Sans troupes sur place sous 48 heures, la province sera perdue."));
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
            self.report(hour, None, &player, format!("La révolte de {name} prend les armes : {fighters:.0} rebelles. Envoyez des troupes terrestres à moins de 30 km pour les combattre."));
        }
        // 3. Combats et prises de province.
        for i in 0..self.rebels.len() {
            if self.rebels[i].status != "active" { continue; }
            let r = self.rebels[i].clone();
            // Révolte apaisée autrement, ou province rendue par traité : les rebelles déposent les armes.
            let cause_over = match r.revolt {
                Some(id) => !n.counterpowers.revolts.iter().any(|v| v.id == id && v.status == "active"),
                None => !n.controls.iter().any(|c| c.region_id == r.region_id && c.occupied && c.owner == player),
            };
            if cause_over { let rebel = &mut self.rebels[i]; rebel.status = "disbanded".into(); rebel.ended_hour = Some(hour); self.release(i); continue; }
            self.dispatch_against(i, n, e, &player, hour);
            let near = self.ground_near(&player, r.position, RANGE, hour);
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
        for campaign in &mut self.campaigns { campaign.occupied.retain(|id| *id != region); }
        self.insurgencies.retain(|v| v.region_id != region);
    }
}
