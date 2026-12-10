//! Allègement des sauvegardes : ce qui est terminé et ancien n’a plus d’usage en jeu.
//! On ne garde que l’état utile (guerres en cours, traités qui produisent encore des effets,
//! dossiers en attente) et un court journal récent.
use crate::nation::Nation;

/// Journal national et rapports militaires conservés.
pub const EVENT_LIMIT:usize=60;
pub const REPORT_LIMIT:usize=60;
/// Points de trajet conservés par unité (animation du dernier déplacement).
pub const MOVEMENT_LIMIT:usize=24;
/// Décisions mondiales conservées.
pub const WORLD_DECISION_LIMIT:usize=40;

const DAY:u64=24;
/// Bataille terminée : retirée deux jours après sa fin, une fois la guerre close.
const BATTLE_KEEP:u64=2*DAY;
/// Missions, ventes, appels, traités refusés : un mois.
const SHORT_KEEP:u64=30*DAY;
/// Guerres terminées, révoltes et grèves closes : trois mois.
const LONG_KEEP:u64=90*DAY;

fn old(hour:u64,since:u64,keep:u64)->bool{hour.saturating_sub(since)>keep}

impl Nation{
    /// Appelé chaque jour de jeu et au chargement d’une partie.
    pub fn prune_history(&mut self,hour:u64){
        let ops=&mut self.operations;
        // Guerres : campagnes closes depuis trois mois, puis tout ce qui ne servait qu’à les raconter.
        ops.campaigns.retain(|c|c.active||!c.ended_hour.is_some_and(|h|old(hour,h,LONG_KEEP)));
        let campaigns:std::collections::BTreeSet<u64>=ops.campaigns.iter().map(|c|c.id).collect();
        let active:std::collections::BTreeSet<u64>=ops.campaigns.iter().filter(|c|c.active).map(|c|c.id).collect();
        ops.battles.retain(|b|b.status=="active"||active.contains(&b.campaign)||!b.ended_hour.is_some_and(|h|old(hour,h,BATTLE_KEEP)));
        ops.missions.retain(|m|m.status=="pending"||!old(hour,m.execute_hour,SHORT_KEEP));
        ops.arms_sales.retain(|s|s.status=="pending"||!old(hour,s.answer_hour,SHORT_KEEP));
        // Traités refusés ou annulés : sans effet. Les traités acceptés restent (frontières, limitations d’armée).
        ops.treaties.retain(|t|["pending","awaiting_player","accepted"].contains(&t.status.as_str())||!old(hour,t.answer_hour,SHORT_KEEP));
        ops.reports.retain(|r|r.campaign.is_none_or(|c|campaigns.contains(&c)));
        if ops.reports.len()>REPORT_LIMIT{let excess=ops.reports.len()-REPORT_LIMIT;ops.reports.drain(..excess);}
        // L’interface n’anime que le dernier déplacement : les points de plus d’un jour ne servent plus.
        for g in &mut ops.groups{g.movement_history.retain(|p|!old(hour,p.hour,DAY));if g.movement_history.len()>MOVEMENT_LIMIT{let excess=g.movement_history.len()-MOVEMENT_LIMIT;g.movement_history.drain(..excess);}}
        self.alliances.calls.retain(|c|["pending","awaiting_player"].contains(&c.status.as_str())||campaigns.contains(&c.campaign)||!old(hour,c.response_hour,SHORT_KEEP));
        self.presidency.war_reports.retain(|v|campaigns.contains(&v.0));
        self.presidency.peace_results.retain(|id|self.operations.treaties.iter().any(|t|t.id==*id));
        // Anciens fronts diplomatiques et guerres du monde terminées.
        self.wars.retain(|w|w.active||!old(hour,w.started_hour,LONG_KEEP));
        self.world.wars.retain(|w|w.active||!w.ended_hour.is_some_and(|h|old(hour,h,LONG_KEEP)));
        if self.world.decisions.len()>WORLD_DECISION_LIMIT{let excess=self.world.decisions.len()-WORLD_DECISION_LIMIT;self.world.decisions.drain(..excess);}
        // Troubles intérieurs clos.
        self.counterpowers.revolts.retain(|r|r.status=="active"||!old(hour,r.started_hour,LONG_KEEP));
        self.society.strikes.retain(|s|s.status=="active"||!s.end_hour.is_some_and(|h|old(hour,h,LONG_KEEP)));
        if self.events.len()>EVENT_LIMIT{let excess=self.events.len()-EVENT_LIMIT;self.events.drain(..excess);}
    }
}
