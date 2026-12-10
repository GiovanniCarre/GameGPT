//! Autonomous scenario governments. Strategies and wars are game assumptions.
use crate::nation::{Nation,Region,Control};
use serde::{Deserialize,Serialize};

#[derive(Clone,Serialize,Deserialize)]
pub struct Government {pub code:String,pub strategy:String,pub readiness:f64,pub last_decision:u64,pub region_id:Option<u32>,pub region_name:String,#[serde(default)]pub priority:String,#[serde(default)]pub reason:String}
#[derive(Clone,Serialize,Deserialize)]
pub struct Pair {pub a:String,pub b:String,pub trust:f64,pub trade:bool,pub alliance:bool,pub sanctions:bool}
#[derive(Clone,Serialize,Deserialize)]
pub struct WorldWar {pub id:u64,pub attacker:String,pub defender:String,pub region_id:u32,pub region_name:String,pub started_hour:u64,pub ended_hour:Option<u64>,pub progress:f64,pub losses:f64,pub active:bool,pub status:String}
#[derive(Clone,Serialize,Deserialize)]
pub struct WorldDecision {pub id:u64,pub hour:u64,pub actor:String,pub target:Option<String>,pub kind:String,pub text:String}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct World {pub initialized:bool,pub start_hour:u64,pub last_week:u64,pub next_id:u64,pub governments:Vec<Government>,pub pairs:Vec<Pair>,pub wars:Vec<WorldWar>,pub decisions:Vec<WorldDecision>,pub scenario_initialized:bool}
impl Default for World {fn default()->Self{Self{initialized:false,start_hour:0,last_week:0,next_id:1,governments:vec![],pairs:vec![],wars:vec![],decisions:vec![],scenario_initialized:false}}}
pub(crate) fn seed(s:&str)->u64{s.bytes().fold(2166136261u64,|h,b|(h^u64::from(b)).wrapping_mul(16777619))}
impl World {
    pub(crate) fn record(&mut self,hour:u64,actor:&str,target:Option<&str>,kind:&str,text:String){let id=self.next_id;self.next_id+=1;self.decisions.push(WorldDecision{id,hour,actor:actor.into(),target:target.map(str::to_owned),kind:kind.into(),text});if self.decisions.len()>crate::history::WORLD_DECISION_LIMIT{self.decisions.remove(0);}}
    pub fn valid(&self)->bool{self.governments.len()<=300&&self.pairs.len()<=45000&&self.wars.len()<=64&&self.decisions.len()<=120&&self.next_id>0&&self.governments.iter().all(|g|g.readiness.is_finite()&&(0.1..=3.).contains(&g.readiness))&&self.pairs.iter().all(|p|p.trust.is_finite()&&(-100.0..=100.0).contains(&p.trust))&&self.wars.iter().all(|w|w.id<self.next_id&&w.progress.is_finite()&&w.losses.is_finite()&&w.losses>=0.)}
}
impl Nation {
    pub(crate) fn initialize_world_scenario(&mut self,e:&crate::economy::Economy,hour:u64)->bool{
        if self.world.scenario_initialized{return false;}self.world.scenario_initialized=true;
        // Les scénarios historiques ont leur propre calendrier de guerres (scenarios.rs).
        if !self.scenario.id.is_empty()&&self.scenario.id!=crate::scenarios::MODERN{return false;}
        if let Some(g)=self.world.governments.iter_mut().find(|g|g.code=="RUS"){g.strategy="military".into();}
        // Historical conflict present at the start; the game front is simplified.
        // Existing campaigns and games already advanced in time are never reset.
        if hour>0||self.world.wars.len()>=64||self.world.pairs.len()>=45000||self.operations.campaigns.iter().any(|c|(c.a=="RUS"&&c.b=="UKR")||(c.a=="UKR"&&c.b=="RUS")){return true;}
        if !self.operations.groups.iter().any(|g|g.country=="RUS")||!self.operations.groups.iter().any(|g|g.country=="UKR"){return true;}
        let target=self.operations.cities.iter().filter(|c|c.country=="UKR"&&c.region_id>0).max_by(|a,b|a.position[0].total_cmp(&b.position[0])).map(|c|(c.region_id,c.name.clone(),c.position));
        let Some((region,name,position))=target else{return true;};
        self.operations.start_campaign("RUS","UKR",region,name.clone(),position,hour,"scenario");
        let id=self.world.next_id;self.world.next_id+=1;
        self.world.wars.push(WorldWar{id,attacker:"RUS".into(),defender:"UKR".into(),region_id:region,region_name:name,started_hour:hour,ended_hour:None,progress:0.,losses:0.,active:true,status:"active".into()});
        if let Some(pair)=self.world.pairs.iter_mut().find(|p|(p.a=="RUS"&&p.b=="UKR")||(p.a=="UKR"&&p.b=="RUS")){pair.trust=-100.;pair.trade=false;pair.alliance=false;}
        else{self.world.pairs.push(Pair{a:"RUS".into(),b:"UKR".into(),trust:-100.,trade:false,alliance:false,sanctions:true});}
        if ["RUS","UKR"].contains(&e.profile.code.as_str()){
            let enemy=if e.profile.code=="RUS"{"UKR"}else{"RUS"};if let Some(r)=self.relations.iter_mut().find(|r|r.code==enemy){r.trust=-100.;r.security=-100.;r.trade_agreement=false;}
        }
        self.world.record(hour,"RUS",Some("UKR"),"war","Le conflit Russie–Ukraine est actif au début du scénario 2026. Le front, les effectifs et les opérations sont simplifiés ; ils ne reproduisent pas la ligne de front historique.".into());true
    }
    pub fn initialize_world(&mut self,regions:&[Region],hour:u64){
        if self.world.initialized{return;}
        self.world.initialized=true;self.world.start_hour=hour;self.world.last_week=hour/168;
        self.world.governments=self.relations.iter().map(|r|{
            let region=regions.iter().find(|p|p.adm0_a3==r.code);
            Government{code:r.code.clone(),strategy:match seed(&r.code)%5{0=>"military",1=>"social",2=>"trade",3=>"energy",_=>"fiscal"}.into(),readiness:1.,last_decision:hour,region_id:region.map(|p|p.id),region_name:region.map(Region::label).unwrap_or_default(),priority:String::new(),reason:String::new()}
        }).collect();
    }
    pub(crate) fn tick_world(&mut self,e:&crate::economy::Economy,hour:u64,hours_year:f64){
        if !self.world.initialized||hour%24!=0{return;}
        let mut world=std::mem::take(&mut self.world);
        let mut outcomes=vec![];
        for war in world.wars.iter_mut().filter(|w|w.active){
            if self.operations.initialized{continue;}
            let Some(a)=self.relations.iter().position(|r|r.code==war.attacker)else{continue;};
            let Some(b)=self.relations.iter().position(|r|r.code==war.defender)else{continue;};
            let power=|code:&str,pop:f64|->f64{let base=world.governments.iter().find(|g|g.code==code).map(|g|g.readiness).unwrap_or(1.);let allies=world.pairs.iter().filter(|p|p.alliance&&(p.a==code||p.b==code)).count().min(3) as f64;pop.sqrt()*base*(1.+allies*0.15)};
            let ratio=power(&war.attacker,self.relations[a].population)/power(&war.defender,self.relations[b].population).max(1.);
            war.progress=(war.progress+(ratio-0.8).clamp(-1.5,2.0)*1.3).clamp(-100.,100.);
            let casualties=(self.relations[a].population.min(self.relations[b].population).sqrt()*0.025).max(1.);
            war.losses+=casualties*2.;
            for i in [a,b]{let r=&mut self.relations[i];r.debt+=r.gdp*0.025*24./hours_year;r.gdp*=(1.-0.08_f64).powf(24./hours_year);r.population=(r.population-casualties).max(1.);}
            let exhausted=[a,b].iter().any(|i|self.relations[*i].debt/self.relations[*i].gdp>1.8);
            let player_conflict=self.wars.iter().any(|w|w.active&&(w.target==war.attacker||w.target==war.defender));
            let occupied=self.controls.iter().any(|c|c.region_id==war.region_id&&c.owner!=war.defender);
            if war.progress>=100.||war.progress<=-100.||hour.saturating_sub(war.started_hour)>=4320||exhausted||player_conflict||occupied{
                war.active=false;war.ended_hour=Some(hour);war.status=if war.progress>=100.&&!occupied&&!player_conflict{"occupied"}else if war.progress<=-100.{"defeat"}else{"ceasefire"}.into();
                if war.status=="occupied"{if let Some(c)=self.controls.iter_mut().find(|c|c.region_id==war.region_id){c.owner=war.attacker.clone();c.occupied=true;}else{self.controls.push(Control{region_id:war.region_id,name:war.region_name.clone(),original:war.defender.clone(),owner:war.attacker.clone(),occupied:true});}}
                let text=format!("{} et {} : {} après {:.0} pertes. {}",self.relations[a].name,self.relations[b].name,match war.status.as_str(){"occupied"=>"victoire de l’attaquant","defeat"=>"offensive repoussée",_=>"cessez-le-feu"},war.losses,if war.status=="occupied"{format!("{} est désormais occupée par {}.",war.region_name,self.relations[a].name)}else{"Les combats ont cessé sans transfert territorial.".into()});
                outcomes.push((war.attacker.clone(),war.defender.clone(),text));
            }
        }
        for (a,b,text) in outcomes{world.record(hour,&a,Some(&b),"peace",text);}
        let week=hour/168;
        if week>world.last_week{
            world.last_week=week;
            world.choose_policies(self,e,hour,week);
        }
        self.world=world;
    }
}

