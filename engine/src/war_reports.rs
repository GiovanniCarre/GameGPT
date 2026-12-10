use serde::{Deserialize,Serialize};
use crate::operations::Operations;
#[derive(Clone,Serialize,Deserialize)]
pub struct MaterialLoss{pub branch:String,pub quantity:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct ArmySnapshot{pub hour:u64,pub personnel:f64,pub equipment:Vec<MaterialLoss>,pub missiles:u32,pub interceptors:u32,pub bases:usize}
#[derive(Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct WarData{pub baseline_a:Option<ArmySnapshot>,pub baseline_b:Option<ArmySnapshot>,pub ground_baseline_a:Option<f64>,pub ground_baseline_b:Option<f64>,pub surrender_rules_version:u32,pub final_a:Option<ArmySnapshot>,pub final_b:Option<ArmySnapshot>,pub final_cities_a:usize,pub final_cities_b:usize,pub equipment_lost_a:Vec<MaterialLoss>,pub equipment_lost_b:Vec<MaterialLoss>,pub civilian_accounting_version:u32,pub civilians_a:f64,pub civilians_b:f64,pub missiles_fired_a:u64,pub missiles_fired_b:u64,pub interceptors_used_a:u64,pub interceptors_used_b:u64}
#[derive(Clone,Serialize,Deserialize)]
pub struct WarBriefing{pub campaign:u64,pub a:String,pub b:String,pub from_hour:u64,pub to_hour:u64,pub period_losses_a:f64,pub period_losses_b:f64,pub period_civilians:f64,pub losses_a:f64,pub losses_b:f64,pub civilians:f64,pub score:f64,pub occupied:usize,pub cities_a:usize,pub cities_b:usize,pub battles:usize,pub current_a:ArmySnapshot,pub current_b:ArmySnapshot,pub war_data:WarData,pub suspended:bool}
#[derive(Clone,Serialize,Deserialize)]
pub struct PeaceResult{pub hour:u64,pub briefing:Option<WarBriefing>,pub population_before:Option<[f64;2]>,pub population_after:Option<[f64;2]>,#[serde(default)]pub transferred_population:Option<f64>,#[serde(default)]pub population_from_log:bool}
impl Operations{
    pub(crate) fn peace_population(&self,t:&crate::operations::Treaty,n:&crate::nation::Nation,e:&crate::economy::Economy)->[f64;2]{
        let population=|code:&str|if code==e.profile.code{n.demography.population}else{n.relations.iter().find(|r|r.code==code).map(|r|r.population).unwrap_or(0.)};
        [population(&t.a),population(&t.b)]
    }
    pub(crate) fn peace_result(&self,t:&crate::operations::Treaty,n:&crate::nation::Nation,e:&crate::economy::Economy,hour:u64,before:Option<[f64;2]>)->PeaceResult{
        let campaign=self.campaigns.iter().rev().find(|c|((c.a==t.a&&c.b==t.b)||(c.a==t.b&&c.b==t.a))&&c.started_hour<=t.proposed_hour&&if t.status=="accepted"{c.ended_hour.is_some_and(|h|h>=t.proposed_hour)}else{c.active});
        let briefing=campaign.map(|c|WarBriefing{campaign:c.id,a:c.a.clone(),b:c.b.clone(),from_hour:c.started_hour,to_hour:if t.status=="accepted"{c.ended_hour.unwrap_or(hour)}else{hour},period_losses_a:0.,period_losses_b:0.,period_civilians:0.,losses_a:c.losses_a,losses_b:c.losses_b,civilians:c.civilians,score:c.score,occupied:c.occupied.len(),cities_a:if t.status=="accepted"{c.war_data.final_cities_a}else{self.cities.iter().filter(|v|v.country==c.b&&v.controller()==c.a).count()},cities_b:if t.status=="accepted"{c.war_data.final_cities_b}else{self.cities.iter().filter(|v|v.country==c.a&&v.controller()==c.b).count()},battles:if t.status=="accepted"{0}else{self.battles.iter().filter(|b|b.campaign==c.id&&b.status=="active").count()},current_a:c.war_data.final_a.clone().unwrap_or_else(||self.army_snapshot(&c.a,hour)),current_b:c.war_data.final_b.clone().unwrap_or_else(||self.army_snapshot(&c.b,hour)),war_data:c.war_data.clone(),suspended:t.status=="accepted"||!c.active});
        let resolved_hour=briefing.as_ref().map(|b|b.to_hour).unwrap_or(hour);
        let after=before.map(|_|self.peace_population(t,n,e));
        let logged:Vec<_>=self.reports.iter().filter(|r|r.hour==resolved_hour&&r.country==t.proposer&&r.text.starts_with("Annexion : ")).collect();
        let transferred_population=if t.status=="accepted"&&t.terms=="annex"{if let (Some(before),Some(after))=(before,after){let index=if t.proposer==t.a{0}else{1};Some((after[index]-before[index]).max(0.))}else if logged.len()==1{logged[0].text.split_whitespace().nth(2).and_then(|v|v.parse::<f64>().ok())}else{None}}else{None};
        PeaceResult{hour:resolved_hour,briefing,population_before:before,population_after:after,population_from_log:before.is_none()&&transferred_population.is_some(),transferred_population}
    }
    pub(crate) fn army_snapshot(&self,country:&str,hour:u64)->ArmySnapshot{
        let groups:Vec<_>=self.groups.iter().filter(|g|g.country==country&&g.status!="destroyed").collect();
        let stock=self.arsenals.iter().find(|a|a.country==country);
        ArmySnapshot{hour,personnel:groups.iter().map(|g|g.personnel).sum(),equipment:["infantry","armor","cavalry","air","navy","missile","anti_missile"].iter().map(|branch|MaterialLoss{branch:(*branch).into(),quantity:groups.iter().filter(|g|g.branch==*branch).map(|g|g.equipment).sum()}).collect(),missiles:stock.map(|a|a.missiles).unwrap_or(0),interceptors:stock.map(|a|a.interceptors).unwrap_or(0),bases:self.bases.iter().filter(|b|b.country==country&&b.health>0.&&b.ready_hour<=hour).count()}
    }
    pub(crate) fn initialize_war_data(&mut self,hour:u64){
        for i in 0..self.campaigns.len(){
            if self.campaigns[i].war_data.civilian_accounting_version==0{
                let c=&self.campaigns[i];let mut a=0.;let mut b=0.;
                for m in self.missions.iter().filter(|m|m.status=="completed"&&m.execute_hour>=c.started_hour&&m.execute_hour<=c.ended_hour.unwrap_or(hour)&&((m.actor==c.a&&m.target_country==c.b)||(m.actor==c.b&&m.target_country==c.a))){if m.target_country==c.a{a+=m.civilians;}else{b+=m.civilians;}}
                for battle in self.battles.iter().filter(|b|b.campaign==c.id){if battle.defender==c.a{a+=battle.civilians;}else{b+=battle.civilians;}}
                let total=self.campaigns[i].civilians;let data=&mut self.campaigns[i].war_data;
                if a+b<=total+0.01{data.civilians_a=a;data.civilians_b=b;}
                data.civilian_accounting_version=1;
            }
            if self.campaigns[i].active{
            if self.campaigns[i].war_data.baseline_a.is_none(){let snapshot=self.army_snapshot(&self.campaigns[i].a,hour);self.campaigns[i].war_data.baseline_a=Some(snapshot);}
            if self.campaigns[i].war_data.baseline_b.is_none(){let snapshot=self.army_snapshot(&self.campaigns[i].b,hour);self.campaigns[i].war_data.baseline_b=Some(snapshot);}
            if self.campaigns[i].war_data.surrender_rules_version==0{
                let c=self.campaigns[i].clone();
                let live=|country:&str|self.groups.iter().filter(|g|g.country==country&&g.ready_hour<=hour&&g.status!="destroyed"&&crate::divisions::is_ground(&g.branch)).map(|g|g.personnel).sum::<f64>();
                let a=live(&c.a);let b=live(&c.b);
                // Older saves have total snapshots only; cap the reconstructed ground
                // baseline by the recorded army size at the start of this campaign.
                let baseline_a=c.war_data.baseline_a.as_ref().map(|v|v.personnel.min(a+c.losses_a)).unwrap_or(a+c.losses_a);
                let baseline_b=c.war_data.baseline_b.as_ref().map(|v|v.personnel.min(b+c.losses_b)).unwrap_or(b+c.losses_b);
                let occupation=|country:&str|self.territorial_impacts.iter().find(|v|v.country==country).map(|v|v.occupation).unwrap_or(0.);
                let justified=match c.capitulated.as_deref(){
                    Some(code) if code==c.a=>((baseline_a>0.&&a<baseline_a.max(a+c.losses_a)*0.35)||c.score<=-80.||occupation(&c.a)>=0.95),
                    Some(code) if code==c.b=>((baseline_b>0.&&b<baseline_b.max(b+c.losses_b)*0.35)||c.score>=85.||occupation(&c.b)>=0.95),
                    _=>true,
                };
                let data=&mut self.campaigns[i].war_data;data.ground_baseline_a=Some(baseline_a);data.ground_baseline_b=Some(baseline_b);data.surrender_rules_version=1;
                if !justified&&self.campaigns[i].status=="surrender_requested"{self.campaigns[i].capitulated=None;self.campaigns[i].status="active".into();}
            }
        }}
    }
    pub(crate) fn material_loss(&mut self,campaign:u64,country:&str,branch:&str,quantity:f64){
        if quantity<=0.{return;}
        // Matériel à remplacer, en millions par unité ; réglé chaque jour sur la dette du pays (war_economy.rs).
        let price=match branch{"armor"=>8.,"cavalry"=>3.,"air"=>60.,"navy"=>500.,"missile"=>20.,"anti_missile"=>30.,"base"=>2000.,_=>0.};
        if price>0.{*self.war_bills.entry(country.into()).or_default()+=quantity*price;}
        if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==campaign){let losses=if c.a==country{&mut c.war_data.equipment_lost_a}else{&mut c.war_data.equipment_lost_b};if let Some(v)=losses.iter_mut().find(|v|v.branch==branch){v.quantity+=quantity;}else{losses.push(MaterialLoss{branch:branch.into(),quantity});}}
    }
}



