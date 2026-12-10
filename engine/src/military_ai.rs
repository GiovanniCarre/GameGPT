//! Puissance de combat et frappes automatiques. Les ordres terrestres de l’IA sont dans divisions.rs.
use serde::{Deserialize,Serialize};
use crate::{operations::{Operations,Group,Point,distance,equipment},nation::Nation,economy::Economy};

#[derive(Clone,Serialize,Deserialize)]
pub struct Plan {pub mission:String,pub reason:String,pub campaign:Option<u64>,pub city:Option<u64>,pub position:Point,pub region:Option<u32>,pub decided_hour:u64,pub review_hour:u64}

pub fn combat_power(g:&Group,n:&Nation,e:&Economy)->f64{
    let material=(g.equipment/equipment(&g.branch,g.nominal).max(1.)).clamp(0.15,1.4);
    let readiness=if g.country==e.profile.code{(e.services[3]/100.).clamp(0.35,1.3)*(n.military.policy.readiness/75.).clamp(0.3,1.4)}
        else{n.world.governments.iter().find(|v|v.code==g.country).map(|v|v.readiness).unwrap_or(1.).clamp(0.5,1.8)};
    let branch=match g.branch.as_str(){"armor"=>1.8,"cavalry"=>1.4,"air"=>2.5,"navy"=>1.4,"infantry"=>1.,_=>0.35};
    let research=if g.country==e.profile.code&&n.development.has("network_warfare"){1.1}else{1.};
    g.personnel*branch*(0.2+0.8*material)*readiness*research
}
fn ground(g:&Group)->bool{crate::divisions::is_ground(&g.branch)}
/// Rang de frappe d'un groupe ennemi (0 = visé en premier) : antimissiles, lance-missiles, aviation, puis le reste.
/// Les bases ont le rang 3.
fn strike_priority(branch:&str)->u8{match branch{"anti_missile"=>0,"missile"=>1,"air"=>2,"armor"=>4,_=>5}}

impl Operations {
    pub(crate) fn battle_power(&self,g:&Group,n:&Nation,e:&Economy)->f64{
        // Plus de munitions ni de carburant : la puissance dépend de l’effectif, du matériel, de l’organisation et du moral.
        combat_power(g,n,e)
    }
    pub(crate) fn allied(&self,a:&str,b:&str,n:&Nation,e:&Economy)->bool{
        if a==b{return true;}if self.fighting(a,b){return false;}
        if a==e.profile.code{return n.relations.iter().any(|r|r.code==b&&r.alliance&&!r.sanctions);}
        if b==e.profile.code{return n.relations.iter().any(|r|r.code==a&&r.alliance&&!r.sanctions);}
        n.world.pairs.iter().any(|p|p.alliance&&!p.sanctions&&((p.a==a&&p.b==b)||(p.b==a&&p.a==b)))
    }
    pub(crate) fn ready_power(&self,country:&str,n:&Nation,e:&Economy,hour:u64)->f64{
        self.groups.iter().filter(|g|g.country==country&&g.ready_hour<=hour&&g.status!="destroyed").map(|g|self.battle_power(g,n,e)*if ground(g){1.}else{0.35}).sum()
    }
    pub(crate) fn ai_strikes(&mut self,n:&mut Nation,e:&mut Economy,actor:&str,hour:u64){
        if self.bankrupt(actor){return;}
        let stock=self.arsenals.iter().find(|a|a.country==actor).map(|a|a.missiles).unwrap_or(0);if stock<1{return;}
        let enemies:std::collections::HashSet<String>=self.campaigns.iter().filter(|c|c.active&&(c.a==actor||c.b==actor)).map(|c|if c.a==actor{c.b.clone()}else{c.a.clone()}).collect();
        if enemies.is_empty(){return;}
        let shooters:Vec<_>=self.groups.iter().filter(|g|g.country==actor&&g.automatic&&["missile","air","navy"].contains(&g.branch.as_str())&&g.ready_hour<=hour&&g.cooldown<=hour&&g.status!="destroyed"&&g.equipment>=1.).cloned().collect();
        for g in shooters{
            let range=(match g.branch.as_str(){"missile"=>3500.,"air"=>1800.,_=>900.})*if actor==e.profile.code&&n.development.has("advanced_propulsion"){1.2}else{1.};
            let cover=|target:&str,point:Point|self.groups.iter().filter(|v|v.country==target&&v.branch=="anti_missile"&&v.status!="destroyed"&&v.ready_hour<=hour&&distance(v.position,point)<if target==e.profile.code&&n.development.has("integrated_air_defense"){350.}else{250.}).map(|v|v.equipment).sum::<f64>();
            // Priorités de frappe : défenses antimissiles et lance-missiles d'abord (ils protègent et menacent),
            // puis l'aviation, les bases, et enfin les autres forces. À priorité égale, la cible la moins déjà visée
            // par des missions en vol, puis la plus proche.
            let pending=|kind:&str,id:u64|self.missions.iter().filter(|m|m.status=="pending"&&m.actor==actor&&m.target_kind==kind&&m.target_id==id).map(|m|m.quantity).sum::<u32>();
            let mut victims:Vec<(u8,u32,f64,&str,u64,f64)>=vec![];
            for v in self.groups.iter().filter(|v|enemies.contains(&v.country)&&v.status!="destroyed"&&v.ready_hour<=hour&&distance(v.position,g.position)<=range&&(v.personnel>100.||(strike_priority(&v.branch)<=1&&v.equipment>=1.))){
                victims.push((strike_priority(&v.branch),pending("group",v.id),distance(g.position,v.position),"group",v.id,cover(&v.country,v.position)));
            }
            for b in self.bases.iter().filter(|b|enemies.contains(&b.country)&&b.health>0.&&distance(b.position,g.position)<=range&&n.controls.iter().find(|v|v.region_id==b.region_id).is_none_or(|v|v.owner==b.country)){
                victims.push((3,pending("base",b.id),distance(g.position,b.position),"base",b.id,cover(&b.country,b.position)));
            }
            victims.sort_by(|a,b|a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.total_cmp(&b.2)).then(a.4.cmp(&b.4)));
            let Some((_,_,_,kind,id,defense))=victims.first().cloned()else{continue;};
            let available=self.arsenals.iter().find(|a|a.country==actor).map(|a|a.missiles).unwrap_or(0);
            let quantity=(2+(defense*0.25).ceil() as u32).min(8).min(available);
            if quantity>0{let _=self.order_strike(n,e,actor,g.id,kind,id,quantity,hour);}
        }
    }
}
