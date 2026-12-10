use serde::{Deserialize,Serialize};
use crate::{operations::{Operations,Point},nation::Nation,economy::Economy};
#[derive(Clone,Serialize,Deserialize)]
/// Offensive sur une province. `city` est sa ville principale (0 si aucune), `region_id` la province attaquée.
pub struct Battle {pub id:u64,pub campaign:u64,pub city:u64,#[serde(default)]pub region_id:u32,#[serde(default)]pub zone_id:u32,pub name:String,pub position:Point,pub attacker:String,pub defender:String,pub started_hour:u64,pub updated_hour:u64,pub ended_hour:Option<u64>,pub status:String,pub attackers:f64,pub defenders:f64,pub losses_a:f64,pub losses_b:f64,pub civilians:f64,pub siege_hours:f64,#[serde(default)]pub pressure_ratio:f64,#[serde(default)]pub capture_hours:Option<f64>,
    /// Tenue de la défense, de 1 (intacte) à 0 (sur le point de céder) : organisation des divisions avant leur repli
    /// et effectif restant de la milice avant sa rupture, pondérés par les hommes.
    #[serde(default)]pub defense:f64}
impl Operations {
    pub(crate) fn fortnight_reports(&mut self,n:&Nation,e:&Economy,hour:u64){
        for i in 0..self.campaigns.len(){let c=self.campaigns[i].clone();if !c.active||(c.a!=e.profile.code&&c.b!=e.profile.code)||hour.saturating_sub(c.last_report_hour.unwrap_or(c.started_hour))<336{continue;}
            let country=if c.a==e.profile.code||c.b==e.profile.code||n.alliances.calls.iter().any(|v|v.status=="accepted"&&v.support_campaign==Some(c.id)){e.profile.code.as_str()}else{c.a.as_str()};
            let pa=self.personnel(&c.a);let pb=self.personnel(&c.b);let battles=self.battles.iter().filter(|b|b.campaign==c.id&&b.status=="active").count();
            self.report(hour,Some(c.id),country,format!("Rapport {} / {} : bilan des 14 derniers jours, {:.0} pertes contre {:.0}, {:.0} morts civils. Cumul : {:.0} / {:.0} pertes militaires, {:.0} morts civils. Score {:.1}, {} provinces occupées, {battles} offensives en cours. Effectifs disponibles : {:.0} / {:.0}. {}",c.a,c.b,(c.losses_a-c.report_losses_a).max(0.),(c.losses_b-c.report_losses_b).max(0.),(c.civilians-c.report_civilians).max(0.),c.losses_a,c.losses_b,c.civilians,c.score,c.occupied.len(),pa,pb,if c.capitulated.is_some(){"Demande de reddition transmise ; les combats continuent jusqu’à un accord signé."}else{"Combats actifs."}));
            let briefing=crate::war_reports::WarBriefing{campaign:c.id,a:c.a.clone(),b:c.b.clone(),from_hour:c.last_report_hour.unwrap_or(c.started_hour),to_hour:hour,period_losses_a:(c.losses_a-c.report_losses_a).max(0.),period_losses_b:(c.losses_b-c.report_losses_b).max(0.),period_civilians:(c.civilians-c.report_civilians).max(0.),losses_a:c.losses_a,losses_b:c.losses_b,civilians:c.civilians,score:c.score,occupied:c.occupied.len(),cities_a:self.cities.iter().filter(|v|v.country==c.b&&v.controller()==c.a).count(),cities_b:self.cities.iter().filter(|v|v.country==c.a&&v.controller()==c.b).count(),battles,current_a:self.army_snapshot(&c.a,hour),current_b:self.army_snapshot(&c.b,hour),war_data:c.war_data.clone(),suspended:!c.active};
            if let Some(report)=self.reports.last_mut(){report.briefing=Some(briefing);}
            let c=&mut self.campaigns[i];c.last_report_hour=Some(hour);c.report_losses_a=c.losses_a;c.report_losses_b=c.losses_b;c.report_civilians=c.civilians;
        }
    }
}

