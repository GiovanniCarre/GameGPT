use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::HashMap;
use crate::{economy::Economy,nation::Nation,operations::{Operations,Group,equipment,branch_label}};

pub const MATERIALS:[&str;6]=["armor","air","navy","missile","anti_missile","missiles"];
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForceTarget{pub kind:String,pub quantity:u32}
#[derive(Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct ForcePlan{
    pub initialized:bool,pub active:bool,pub personnel:u32,
    pub reference:Vec<ForceTarget>,pub targets:Vec<ForceTarget>,
    pub last_hour:u64,pub recruitment_output:f64,pub recruitment_buffer:f64,pub outputs:HashMap<String,f64>,
    pub buffers:HashMap<String,f64>,pub garrisons:HashMap<u64,u32>,pub status:String,
}
impl ForcePlan{
    pub(crate) fn valid(&self)->bool{
        self.reference.len()<=6&&self.targets.len()<=6&&self.garrisons.len()<=4096&&self.outputs.len()<=6&&self.buffers.len()<=6
        &&self.recruitment_output.is_finite()&&self.recruitment_buffer.is_finite()&&self.recruitment_buffer>=0.&&self.outputs.values().chain(self.buffers.values()).all(|v|v.is_finite()&&*v>=0.)
        &&self.reference.iter().chain(self.targets.iter()).all(|t|MATERIALS.contains(&t.kind.as_str()))
    }
}
impl Operations{
    pub(crate) fn material_count(&self,code:&str,kind:&str)->f64{
        if kind=="missiles"{return self.arsenals.iter().find(|a|a.country==code).map(|a|f64::from(a.missiles)).unwrap_or(0.);}
        self.groups.iter().filter(|g|g.country==code&&g.branch==kind&&g.status!="destroyed").map(|g|g.equipment).sum::<f64>().floor()
    }
    pub(crate) fn initialize_force_plan(&mut self,n:&Nation,e:&Economy,hour:u64)->bool{
        if self.force_plan.initialized{return false;}
        self.force_plan.initialized=true;self.force_plan.last_hour=hour;
        self.force_plan.personnel=self.personnel(&e.profile.code).round() as u32;
        self.force_plan.reference=MATERIALS.iter().map(|kind|ForceTarget{kind:(*kind).into(),quantity:self.material_count(&e.profile.code,kind) as u32}).collect();
        self.force_plan.targets=self.force_plan.reference.clone();
        self.assign_garrisons(n,e,hour);true
    }
    fn assign_garrisons(&mut self,n:&Nation,e:&Economy,hour:u64){
        let code=&e.profile.code;
        let regions:Vec<_>=self.region_weights.iter().filter(|r|r.position.is_some()&&n.controls.iter().find(|c|c.region_id==r.region_id).map(|c|c.owner.as_str()).unwrap_or(&r.country)==code&&!n.controls.iter().any(|c|c.region_id==r.region_id&&c.occupied)).map(|r|r.region_id).collect();
        if regions.is_empty(){return;}
        let mut split_ids=std::collections::HashSet::new();
        // Split idle infantry formations without adding people or equipment. Old orders and wartime deployments stay intact.
        if !self.campaigns.iter().any(|c|c.active&&(c.a==*code||c.b==*code)){
            while self.groups.iter().filter(|g|g.country==*code&&g.branch=="infantry"&&g.status!="destroyed").count()<regions.len()&&self.groups.len()<4096{
                let Some(index)=self.groups.iter().enumerate().filter(|(_,g)|g.country==*code&&g.branch=="infantry"&&g.automatic&&g.status=="ready"&&g.ready_hour<=hour&&g.destination.is_none()&&g.personnel>=200.).max_by(|(_,a),(_,b)|a.personnel.total_cmp(&b.personnel)).map(|(i,_)|i)else{break;};
                let mut split=self.groups[index].clone();
                self.groups[index].personnel*=0.5;self.groups[index].nominal*=0.5;self.groups[index].equipment*=0.5;
                split.personnel*=0.5;split.nominal*=0.5;split.equipment*=0.5;split.id=self.id();split_ids.insert(split.id);split.name=format!("Garnison #{}",split.id);split.ai_plan=None;split.movement_history.clear();self.groups.push(split);
            }
        }
        self.force_plan.garrisons.clear();
        for branch in ["infantry","armor","air","missile","anti_missile"]{
            let ids:Vec<_>=self.groups.iter().filter(|g|g.country==*code&&g.branch==branch&&g.status!="destroyed").map(|g|g.id).collect();
            for (slot,id) in ids.iter().enumerate(){
                let region=regions[slot*regions.len()/ids.len().max(1)];self.force_plan.garrisons.insert(*id,region);
                if split_ids.contains(id){if let Some(position)=self.region_weights.iter().find(|r|r.region_id==region).and_then(|r|r.position){if let Some(g)=self.groups.iter_mut().find(|g|g.id==*id){g.position=position;}}}
            }
        }
    }
    pub(crate) fn planned_garrison(&self,id:u64,n:&Nation)->Option<([f64;2],u32)>{
        let group=self.groups.iter().find(|g|g.id==id)?;
        let region=*self.force_plan.garrisons.get(&id)?;
        let r=self.region_weights.iter().find(|r|r.region_id==region)?;
        let owner=n.controls.iter().find(|c|c.region_id==region).map(|c|c.owner.as_str()).unwrap_or(&r.country);
        if owner!=group.country||n.controls.iter().any(|c|c.region_id==region&&c.occupied)||self.cities.iter().any(|c|c.region_id==region&&c.controller()!=group.country){return None;}
        Some((r.position?,region))
    }
    pub(crate) fn set_force_objectives(&mut self,n:&Nation,e:&Economy,personnel:u32,targets:Vec<ForceTarget>,hour:u64)->Result<String,&'static str>{
        let (min,max)=self.personnel_bounds(n,e,hour);
        if personnel<min||personnel>max{return Err("Objectif soldats : de 5 000 à 10 % de la population disponible, dans les limites des traités.");}
        if targets.len()!=MATERIALS.len(){return Err("Tous les objectifs de matériel sont requis.");}
        for kind in MATERIALS{
            let entries:Vec<_>=targets.iter().filter(|t|t.kind==kind).collect();
            let reference=self.force_plan.reference.iter().find(|t|t.kind==kind).map(|t|t.quantity).unwrap_or(0);
            let maximum=reference.saturating_mul(if kind=="missiles"{6}else{2}).max(2).min(if kind=="missiles"{100_000}else{u32::MAX});
            if entries.len()!=1||entries[0].quantity<reference/2||entries[0].quantity>maximum{return Err("Objectif matériel hors limites : 50 à 200 % de la référence (jusqu’à 600 % pour les missiles).");}
        }
        self.force_plan.personnel=personnel;self.force_plan.targets=targets;self.force_plan.active=true;
        self.force_plan.buffers.clear();
        self.force_plan.recruitment_buffer=0.;
        self.force_plan.status="Objectifs enregistrés ; adaptation quotidienne des forces.".into();
        self.assign_garrisons(n,e,hour);
        Ok("Objectifs enregistrés ; recrutement, production et répartition automatiques.".into())
    }
    pub(crate) fn force_plan_view(&self,n:&Nation,e:&Economy,hour:u64)->Value{
        let (min,max)=self.personnel_bounds(n,e,hour);
        let budget=e.accounts(&e.policy).ministries[3].max(0.);
        let efficiency=n.society.production_rate.max(0.)*(1.-n.energy.shortage).clamp(0.,1.);
        // Target roughly 100,000 recruits/month for a 67-million-person
        // country at full support, while keeping the cost inside the defense budget.
        let recruitment_budget=budget*0.87/365.;
        let unavailable=self.territorial_impacts.iter().find(|v|v.country==e.profile.code).map(|v|v.unavailable_population).unwrap_or(0.);
        let available_population=(n.demography.population-unavailable).max(0.);
        let public_support=(0.75+n.popularity/400.).clamp(0.75,1.);
        let recruit_rate=(available_population*0.0015/30.*public_support*(1.+n.policy.family*0.1)).min(recruitment_budget/0.025).max(0.);
        // Fund only the recruits still needed, then devote the remaining daily
        // allocation to equipment instead of leaving it reserved but unused.
        let current_personnel=self.personnel(&e.profile.code);
        let remaining=(f64::from(self.force_plan.personnel.min(max))-current_personnel).max(0.);
        let recruitment_spending=if self.force_plan.active{recruit_rate.min(remaining)*0.025}else{0.};
        let equipment_budget=(budget/365.-recruitment_spending).max(0.)*efficiency;
        let daily_budget=recruitment_spending+equipment_budget;
        let slots=self.force_plan.targets.iter().filter(|t|f64::from(t.quantity)>self.material_count(&e.profile.code,&t.kind)).count().max(1) as f64;
        json!({"personnel_min":min,"personnel_max":max,"daily_budget":daily_budget,"efficiency":efficiency,"recruitment_monthly":recruit_rate*30.,"status":self.force_plan.status,"materials":MATERIALS.iter().map(|kind|{
            let reference=self.force_plan.reference.iter().find(|t|t.kind==*kind).map(|t|t.quantity).unwrap_or(0);
            let target=self.force_plan.targets.iter().find(|t|t.kind==*kind).map(|t|t.quantity).unwrap_or(reference);
            let current=self.material_count(&e.profile.code,kind);
            json!({"kind":kind,"current":current,"reference":reference,"target":target,"min":reference/2,"max":reference.saturating_mul(if *kind=="missiles"{6}else{2}).max(2).min(if *kind=="missiles"{100_000}else{u32::MAX}),"monthly_capacity":if current<f64::from(target){equipment_budget/slots/material_price(kind)*30.}else{0.},"last_output":self.force_plan.outputs.get(*kind).copied().unwrap_or(0.)})
        }).collect::<Vec<_>>()})
    }
    pub(crate) fn tick_force_plan(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        if !self.force_plan.active||hour%24!=0||hour<=self.force_plan.last_hour{return;}
        self.force_plan.last_hour=hour;self.force_plan.outputs.clear();self.force_plan.recruitment_output=0.;
        if self.bankrupt(&e.profile.code)||e.credit_blocked{self.force_plan.status="Production suspendue : restructuration de la dette requise.".into();return;}
        let code=e.profile.code.clone();let view=self.force_plan_view(n,e,hour);
        let rate=view["recruitment_monthly"].as_f64().unwrap_or(0.)/30.;
        let (_,max)=self.personnel_bounds(n,e,hour);let target=f64::from(self.force_plan.personnel.min(max));let current=self.personnel(&code);
        let change=(target-current).clamp(-rate,rate);
        if change<0.&&current>0.{let ratio=(current+change)/current;for g in self.groups.iter_mut().filter(|g|g.country==code&&g.status!="destroyed"){g.personnel*=ratio;g.nominal*=ratio;if g.branch=="infantry"{g.equipment=equipment("infantry",g.personnel);}}self.force_plan.recruitment_output=change;}
        if change>0.{
            let count=self.groups.iter().filter(|g|g.country==code&&g.branch=="infantry"&&g.status!="destroyed").count();
            if count>0{for g in self.groups.iter_mut().filter(|g|g.country==code&&g.branch=="infantry"&&g.status!="destroyed"){g.personnel+=change/count as f64;g.nominal+=change/count as f64;g.equipment=equipment("infantry",g.personnel);}e.transfer(change*0.025);self.force_plan.recruitment_output=change;self.force_plan.recruitment_buffer=0.;}
            else{
                self.force_plan.recruitment_buffer=(self.force_plan.recruitment_buffer+change).min((target-current).max(0.));
                let recruits=self.force_plan.recruitment_buffer.floor();
                if recruits>=100.&&self.create_planned_group(n,e,"infantry",recruits,hour){e.transfer(recruits*0.025);self.force_plan.recruitment_output=recruits;self.force_plan.recruitment_buffer-=recruits;}
            }
        }
        let targets=self.force_plan.targets.clone();
        for target in targets{
            let current=self.material_count(&code,&target.kind);
            if current>f64::from(target.quantity){
                // Missile objectives set a production threshold; they must never discard
                // purchased stock when the arsenal is above that threshold.
                if target.kind!="missiles"{let ratio=f64::from(target.quantity)/current;for g in self.groups.iter_mut().filter(|g|g.country==code&&g.branch==target.kind&&g.status!="destroyed"){g.equipment*=ratio;}}
                continue;
            }
            let monthly=view["materials"].as_array().and_then(|rows|rows.iter().find(|r|r["kind"].as_str()==Some(target.kind.as_str()))).and_then(|r|r["monthly_capacity"].as_f64()).unwrap_or(0.);
            let buffered=self.force_plan.buffers.get(&target.kind).copied().unwrap_or(0.)+monthly/30.;
            let amount=buffered.floor().min((f64::from(target.quantity)-current).max(0.));
            self.force_plan.buffers.insert(target.kind.clone(),if current>=f64::from(target.quantity){0.}else{buffered-amount});
            if amount<=0.{continue;}
            if target.kind=="missiles"{if let Some(a)=self.arsenals.iter_mut().find(|a|a.country==code){a.missiles=a.missiles.saturating_add(amount as u32).min(100_000);}else{continue;}}
            else{
                if !self.groups.iter().any(|g|g.country==code&&g.branch==target.kind&&g.status!="destroyed"){
                    let crew=match target.kind.as_str(){"navy"=>1500.,"air"=>300.,"armor"=>100.,_=>200.};
                    let source=self.groups.iter().enumerate().filter(|(_,g)|g.country==code&&g.branch=="infantry"&&g.status!="destroyed"&&g.personnel>=crew+100.).max_by(|(_,a),(_,b)|a.personnel.total_cmp(&b.personnel)).map(|(i,_)|i);
                    if let Some(index)=source{if self.create_planned_group(n,e,&target.kind,crew,hour){self.groups[index].personnel-=crew;self.groups[index].nominal=(self.groups[index].nominal-crew).max(self.groups[index].personnel);self.groups[index].equipment=equipment("infantry",self.groups[index].personnel);}}
                }
                let candidates:Vec<_>=self.groups.iter().enumerate().filter(|(_,g)|g.country==code&&g.branch==target.kind&&g.status!="destroyed").map(|(i,_)|i).collect();
                if candidates.is_empty(){self.force_plan.buffers.insert(target.kind.clone(),buffered.fract());continue;}
                for (slot,index) in candidates.iter().enumerate(){self.groups[*index].equipment+=(amount as usize/candidates.len()+usize::from(slot<(amount as usize%candidates.len()))) as f64;}
            }
            e.transfer(amount*material_price(&target.kind));self.force_plan.outputs.insert(target.kind,amount);
        }
        self.force_plan.status=if rate<=0.{"Capacité indisponible : vérifiez budget, industrie et énergie."}else{"Recrutement, production et garnisons automatiques en activité."}.into();
        if hour%720==0{self.assign_garrisons(n,e,hour);}
    }
    fn create_planned_group(&mut self,n:&Nation,e:&Economy,branch:&str,personnel:f64,hour:u64)->bool{
        if self.groups.len()>=4096{return false;}
        let Some(base)=self.bases.iter().find(|b|b.country==e.profile.code&&b.health>0.&&b.ready_hour<=hour&&n.controls.iter().find(|c|c.region_id==b.region_id).is_none_or(|c|c.owner==e.profile.code)&&!self.cities.iter().any(|c|c.region_id==b.region_id&&c.controller()!=e.profile.code)).cloned()else{return false;};
        let id=self.id();self.groups.push(Group{id,country:e.profile.code.clone(),name:format!("{} #{id}",branch_label(branch)),branch:branch.into(),personnel,nominal:personnel,equipment:if branch=="infantry"{equipment(branch,personnel)}else{0.},position:base.position,destination:None,destination_region:None,base_id:base.id,automatic:true,ready_hour:hour+720,cooldown:hour,status:"training".into(),attack_target:None,stationed_since:None,movement_history:vec![],organization:1.,ai_plan:None});
        true
    }
}
fn material_price(kind:&str)->f64{match kind{"armor"=>3.,"air"=>15.,"navy"=>112.5,"missiles"=>2.,_=>10.}}
