//! Regional strategy-game combat. Forces, costs and opponents are fictional scenario parameters.
use crate::{economy::Economy,nation::{Nation,Control}};
use serde::{Deserialize,Serialize};

pub const KINDS:[&str;7]=["infantry","armor","artillery","fighter","bomber","navy","air_defense"];
const PRICES:[f64;7]=[45.,120.,65.,180.,300.,700.,90.];
const DELAYS:[u64;7]=[720,2160,1440,2880,4320,6480,2160];
const UPKEEP:[f64;7]=[8.,18.,10.,32.,45.,80.,12.];
const CREWS:[f64;7]=[1000.,250.,180.,120.,180.,600.,200.];
const LAND:[f64;7]=[7.,13.,9.,0.,0.,0.,2.];
pub fn index(kind:&str)->Option<usize>{KINDS.iter().position(|v|*v==kind)}
pub fn label(kind:&str)->&str{match kind{"infantry"=>"Infanterie","armor"=>"Blindés","artillery"=>"Artillerie","fighter"=>"Chasse","bomber"=>"Bombardement","navy"=>"Groupe naval","air_defense"=>"Défense antiaérienne",_=>"Unité"}}

#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MilitaryPolicy{pub readiness:f64,pub mobilization:f64,pub training:f64,pub logistics:f64,pub doctrine:String,pub protection:String}
impl Default for MilitaryPolicy{fn default()->Self{Self{readiness:75.,mobilization:0.,training:0.1,logistics:0.1,doctrine:"balanced".into(),protection:"strict".into()}}}
impl MilitaryPolicy{pub fn validate(&self)->Result<(),&'static str>{
    if [(self.readiness,25.,100.),(self.mobilization,0.,100.),(self.training,0.,0.5),(self.logistics,0.,0.5)].iter().any(|(v,a,b)|!v.is_finite()||v<a||v>b)
        ||!["cautious","balanced","aggressive"].contains(&self.doctrine.as_str())||!["strict","standard"].contains(&self.protection.as_str()){
        Err("Doctrine ou plan militaire hors limites.")
    }else{Ok(())}
}}
#[derive(Clone,Serialize,Deserialize)]
pub struct Unit{
    pub id:u64,pub name:String,pub kind:String,pub strength:f64,pub readiness:f64,pub experience:f64,pub morale:f64,
    pub status:String,pub front:Option<u32>,pub arrives_hour:Option<u64>,pub cooldown_until:u64,pub refit_until:Option<u64>,pub losses:f64,
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Procurement{pub id:u64,pub kind:String,pub count:u32,pub cost:f64,pub start_hour:u64,pub finish_hour:u64,pub status:String,#[serde(default)]pub work_hours:Option<f64>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Shipment{pub id:u64,pub resource:String,pub quantity:f64,pub cost:f64,pub finish_hour:u64,pub status:String}
#[derive(Clone,Serialize,Deserialize)]
pub struct Front{
    pub region_id:u32,pub target:String,pub name:String,pub started_hour:u64,pub status:String,pub stance:String,pub commander:String,
    pub initial_enemy:f64,pub enemy_strength:f64,pub fortification:f64,pub enemy_air:f64,pub air_defense:f64,pub enemy_supply:f64,
    pub infrastructure:f64,pub reconnaissance:f64,pub recon_until:Option<u64>,pub supply:f64,pub air_control:f64,
    pub friendly_losses:f64,pub enemy_losses:f64,pub civilian_losses:f64,pub bombardments:u32,pub last_battle_hour:Option<u64>,
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Strike{
    pub id:u64,pub region_id:u32,pub started_hour:u64,pub kind:String,pub target:String,pub intensity:u32,pub units:Vec<u64>,
    pub ordered_hour:u64,pub execute_hour:u64,pub status:String,pub cost:f64,pub ammunition:f64,pub fuel:f64,
    pub damage:f64,pub friendly_losses:f64,pub civilian_losses:f64,pub protection:String,
}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Military{
    pub initialized:bool,pub next_id:u64,pub policy:MilitaryPolicy,pub units:Vec<Unit>,pub orders:Vec<Procurement>,pub shipments:Vec<Shipment>,
    pub fronts:Vec<Front>,pub strikes:Vec<Strike>,pub ammunition:f64,pub fuel:f64,pub reserves:f64,pub personnel_scale:f64,
    pub annual_upkeep:f64,pub annual_extra_cost:f64,pub fatigue:f64,pub reputation:f64,pub home_damage:f64,
    pub total_losses:f64,pub civilian_losses:f64,pub last_counterstrike:Option<u64>,
}
impl Default for Military{fn default()->Self{Self{initialized:false,next_id:1,policy:MilitaryPolicy::default(),units:vec![],orders:vec![],shipments:vec![],fronts:vec![],strikes:vec![],ammunition:500.,fuel:600.,reserves:0.,personnel_scale:1.,annual_upkeep:0.,annual_extra_cost:0.,fatigue:0.,reputation:100.,home_damage:0.,total_losses:0.,civilian_losses:0.,last_counterstrike:None}}}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision{
    Policy{policy:MilitaryPolicy},Procure{unit_kind:String,count:u32},CancelOrder{id:u64},
    Deploy{unit:u64,region_id:u32},Recall{unit:u64},Reinforce{unit:u64},Supply{resource:String,quantity:f64},
    Stance{region_id:u32,stance:String},Recon{region_id:u32},
    Bombard{region_id:u32,mode:String,target:String,intensity:u32,units:Vec<u64>},CancelStrike{id:u64},
}
impl Military{
    fn id(&mut self)->u64{let id=self.next_id;self.next_id+=1;id}
    fn add_unit(&mut self,kind:&str){
        if self.units.len()>=120{if let Some(i)=self.units.iter().position(|u|u.status=="destroyed"){self.units.remove(i);}}
        let id=self.id();self.units.push(Unit{id,name:format!("{} #{id}",label(kind)),kind:kind.into(),strength:100.,readiness:75.,experience:25.,morale:85.,status:"reserve".into(),front:None,arrives_hour:None,cooldown_until:0,refit_until:None,losses:0.});
    }
    pub fn initialize(&mut self,n:&Nation,e:&Economy){
        if self.initialized{return;}self.initialized=true;
        self.personnel_scale=(n.initial_population/1_000_000.).clamp(0.001,1.);self.reserves=n.demography.population*0.0005;
        self.total_losses=n.wars.iter().map(|w|w.losses).sum();
        let scale=(e.accounts(&e.policy).ministries[3]/1000.).sqrt().clamp(0.25,2.);
        for (i,base) in [4.,2.,1.,1.,1.,1.,1.].iter().enumerate(){let count=(base*scale).floor() as u32;let count=if i==0{count.max(1)}else{count};for _ in 0..count{self.add_unit(KINDS[i]);}}
    }
    fn sync_fronts(&mut self,n:&mut Nation,e:&Economy,hour:u64,notes:&mut Vec<String>){
        for war in n.wars.iter().filter(|w|w.active){
            if self.fronts.iter().any(|f|f.region_id==war.region_id&&f.started_hour==war.started_hour){continue;}
            if self.fronts.len()>=64{if let Some(i)=self.fronts.iter().position(|f|f.status!="active"){self.fronts.remove(i);}}
            let enemy=n.relations.iter().find(|r|r.code==war.target).map(|r|(r.gdp/e.gdp()).powf(0.35)*50.).unwrap_or(50.).clamp(12.,180.);
            self.fronts.push(Front{region_id:war.region_id,target:war.target.clone(),name:war.region_name.clone(),started_hour:war.started_hour,status:"active".into(),stance:"hold".into(),commander:["Général Alix Vernay","Générale Camille Rouvier","Amiral Sacha Monteil"][war.region_id as usize%3].into(),initial_enemy:enemy,enemy_strength:enemy,fortification:100.,enemy_air:enemy*0.6,air_defense:100.,enemy_supply:100.,infrastructure:100.,reconnaissance:20.,recon_until:None,supply:0.,air_control:0.,friendly_losses:war.losses,enemy_losses:0.,civilian_losses:0.,bombardments:0,last_battle_hour:None});
            notes.push(format!("Front de {} ouvert. Affectez des unités puis choisissez une posture ; aucune conquête automatique sans force terrestre.",war.region_name));
        }
        for front in &mut self.fronts{
            if front.status!="active"{continue;}
            if let Some(war)=n.wars.iter().find(|w|w.region_id==front.region_id&&w.started_hour==front.started_hour){if !war.active{front.status=war.status.clone();}}
            else{front.status="ceasefire".into();}
        }
        for mission in &mut self.strikes{if mission.status=="pending"&&!self.fronts.iter().any(|f|f.region_id==mission.region_id&&f.started_hour==mission.started_hour&&f.status=="active"){
            mission.status="aborted".into();self.ammunition=(self.ammunition+mission.ammunition*0.5).min(5000.);self.fuel=(self.fuel+mission.fuel*0.5).min(5000.);
            notes.push(format!("Opération #{} interrompue par la fermeture du front ; la moitié des stocks engagés est récupérée.",mission.id));
        }}
        for unit in &mut self.units{if let Some(region)=unit.front{if unit.status!="destroyed"&&!self.fronts.iter().any(|f|f.region_id==region&&f.status=="active"){
            unit.front=None;unit.status="moving".into();unit.arrives_hour=Some(hour+24);
        }}}
    }
    fn active_front(&self,region:u32)->Result<usize,&'static str>{self.fronts.iter().position(|f|f.region_id==region&&f.status=="active").ok_or("Aucun front actif dans cette région.")}
    pub fn act(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,decision:Decision)->Result<String,&'static str>{
        self.initialize(n,e);
        match decision{
            Decision::Policy{policy}=>{policy.validate()?;self.policy=policy;Ok("Plan militaire enregistré : préparation, réserves, entraînement, logistique et doctrine.".into())},
            Decision::Procure{unit_kind,count}=>{
                let k=index(&unit_kind).ok_or("Type d’unité inconnu.")?;
                let committed=self.orders.iter().filter(|o|o.status=="ordered").map(|o|o.count).sum::<u32>();
                let cost=PRICES[k]*f64::from(count)*self.personnel_scale;
                if count==0||count>4||cost>e.gdp()*0.03{return Err("Commande limitée à quatre unités et à 3 % du PIB.");}
                if self.orders.iter().filter(|o|o.status=="ordered").count()>=12||self.units.iter().filter(|u|u.status!="destroyed").count()+committed as usize+count as usize>120{return Err("Limite de douze commandes ou de 120 unités atteinte.");}
                let personnel=self.units.iter().filter(|u|u.status!="destroyed").map(|u|CREWS[index(&u.kind).unwrap()]*self.personnel_scale*u.strength/100.).sum::<f64>()+self.orders.iter().filter(|o|o.status=="ordered").map(|o|CREWS[index(&o.kind).unwrap()]*self.personnel_scale*f64::from(o.count)).sum::<f64>();
                if personnel+CREWS[k]*self.personnel_scale*f64::from(count)>n.demography.population*0.01{return Err("Le recrutement dépasserait 1 % de la population ; l’armée doit rester soutenable.");}
                if self.orders.len()>=48{if let Some(i)=self.orders.iter().position(|o|o.status!="ordered"){self.orders.remove(i);}}
                let id=self.id();e.transfer(cost);self.orders.push(Procurement{id,kind:unit_kind.clone(),count,cost,start_hour:hour,finish_hour:hour+DELAYS[k],status:"ordered".into(),work_hours:Some(0.)});
                Ok(format!("Commande #{id} : {count} unité(s) {} financées ; délai de référence {} jours. L’échéance dépend de la cadence industrielle, des autres commandes et des grèves.",label(&unit_kind),DELAYS[k]/24))
            },
            Decision::CancelOrder{id}=>{let order=self.orders.iter_mut().find(|o|o.id==id&&o.status=="ordered").ok_or("Cette commande n’est plus annulable.")?;order.status="cancelled".into();e.transfer(-order.cost*0.7);Ok(format!("Commande #{id} annulée ; 70 % de l’engagement récupérés."))},
            Decision::Deploy{unit,region_id}=>{
                self.active_front(region_id)?;
                let u=self.units.iter_mut().find(|u|u.id==unit&&u.status!="destroyed").ok_or("Unité inconnue.")?;
                if u.status=="moving"||u.refit_until.is_some()||u.cooldown_until>hour{return Err("L’unité se déplace, se reconstitue ou termine une mission.");}
                if u.front==Some(region_id){return Err("Cette unité est déjà sur ce front.");}
                if u.strength<20.{return Err("Reconstituez cette unité avant son déploiement.");}
                u.front=Some(region_id);u.status="moving".into();u.arrives_hour=Some(hour+48);u.readiness=(u.readiness-8.).max(0.);
                Ok(format!("{} en transfert : arrivée sur le front dans 48 heures.",u.name))
            },
            Decision::Recall{unit}=>{let u=self.units.iter_mut().find(|u|u.id==unit&&u.front.is_some()&&u.status!="destroyed").ok_or("Cette unité n’est pas affectée à un front.")?;if u.cooldown_until>hour{return Err("Attendez le retour de mission avant de rappeler l’unité.");}u.front=None;u.status="moving".into();u.arrives_hour=Some(hour+24);Ok(format!("{} rappelée : retour à la réserve dans 24 heures.",u.name))},
            Decision::Reinforce{unit}=>{
                let u=self.units.iter_mut().find(|u|u.id==unit&&u.status=="reserve"&&u.refit_until.is_none()).ok_or("La reconstitution nécessite une unité disponible en réserve.")?;
                let k=index(&u.kind).unwrap();let people=(100.-u.strength)*CREWS[k]*self.personnel_scale/100.;
                if u.strength>=99.9{return Err("L’unité est déjà à son effectif nominal.");}if people>self.reserves{return Err("Réservistes insuffisants ; augmentez la mobilisation puis avancez le temps.");}
                let cost=PRICES[k]*self.personnel_scale*(100.-u.strength)/100.*0.3;self.reserves-=people;e.transfer(cost);u.refit_until=Some(hour+168);
                Ok(format!("{} en reconstitution pour sept jours ; réservistes et équipements engagés.",u.name))
            },
            Decision::Supply{resource,quantity}=>{
                let price=match resource.as_str(){"ammunition"=>0.35,"fuel"=>0.2,_=>return Err("Stock militaire inconnu.")};
                let stock=if resource=="ammunition"{self.ammunition}else{self.fuel};let inbound=self.shipments.iter().filter(|s|s.status=="shipping"&&s.resource==resource).map(|s|s.quantity).sum::<f64>();
                if !quantity.is_finite()||quantity<10.||quantity>2000.||stock+inbound+quantity>5000.||quantity*price>e.gdp()*0.02{return Err("Livraison de 10 à 2 000 lots, dépôt limité à 5 000 lots et coût limité à 2 % du PIB.");}
                if self.shipments.iter().filter(|s|s.status=="shipping").count()>=10{return Err("Dix livraisons sont déjà en cours.");}
                if self.shipments.len()>=30{if let Some(i)=self.shipments.iter().position(|s|s.status!="shipping"){self.shipments.remove(i);}}
                let id=self.id();let cost=quantity*price;e.transfer(cost);self.shipments.push(Shipment{id,resource:resource.clone(),quantity,cost,finish_hour:hour+24,status:"shipping".into()});
                Ok(format!("Livraison #{id} financée : {quantity:.0} lots de {resource}, arrivée dans 24 heures."))
            },
            Decision::Stance{region_id,stance}=>{if n.operations.initialized{return Err("Commandez les groupes sur la carte ; utilisez Traités et reddition pour arrêter un conflit.");}if !["hold","advance","assault","withdraw"].contains(&stance.as_str()){return Err("Posture de front inconnue.");}let i=self.active_front(region_id)?;self.fronts[i].stance=stance;Ok("Ordre transmis au commandement ; effet au prochain pas horaire.".into())},
            Decision::Recon{region_id}=>{let i=self.active_front(region_id)?;if self.fronts[i].recon_until.is_some(){return Err("Une mission de reconnaissance est déjà en cours.");}let cost=e.gdp()*0.000001;e.transfer(cost);self.fronts[i].recon_until=Some(hour+24);Ok("Reconnaissance financée ; renseignement disponible dans 24 heures.".into())},
            Decision::Bombard{region_id,mode,target,intensity,units}=>{
                if n.operations.initialized{return Err("Sélectionnez une force sur la carte militaire pour désigner une ville, une base ou un groupe.");}
                let f=self.active_front(region_id)?;
                if !["air","artillery","naval"].contains(&mode.as_str())||!["military","logistics","air_defense","infrastructure"].contains(&target.as_str())||!(1..=3).contains(&intensity)||units.is_empty()||units.len()>4{return Err("Opération invalide : mode, objectif, intensité ou unités.");}
                if self.strikes.iter().filter(|s|s.status=="pending").count()>=12{return Err("Douze opérations sont déjà en préparation.");}
                for (i,id) in units.iter().enumerate(){let u=self.units.iter().find(|u|u.id==*id).ok_or("Unité d’appui inconnue.")?;let appropriate=match mode.as_str(){"air"=>["fighter","bomber"].contains(&u.kind.as_str()),"artillery"=>u.kind=="artillery",_=>u.kind=="navy"};
                    if units[..i].contains(id)||!appropriate||u.status!="deployed"||u.front!=Some(region_id)||u.readiness<45.||u.strength<30.||u.cooldown_until>hour||u.refit_until.is_some(){return Err("Chaque unité doit être adaptée, déployée sur ce front, à au moins 45 de préparation et 30 % d’effectif, sans autre mission.");}
                }
                let multiplier=f64::from(intensity)*units.len() as f64;let ammo=8.*multiplier;let fuel=if mode=="artillery"{2.*multiplier}else{5.*multiplier};let cost=3.*multiplier;
                if self.ammunition<ammo||self.fuel<fuel{return Err("Stocks insuffisants pour engager cette opération.");}if cost>e.gdp()*0.01{return Err("Le coût de cette opération dépasse 1 % du PIB.");}
                let duration=match mode.as_str(){"air"=>12,"artillery"=>6,_=>18};let id=self.id();let execute=hour+duration;
                self.ammunition-=ammo;self.fuel-=fuel;e.transfer(cost);
                for unit in self.units.iter_mut().filter(|u|units.contains(&u.id)){unit.cooldown_until=execute+24;unit.readiness=(unit.readiness-8.).max(0.);}
                if self.strikes.len()>=80{if let Some(i)=self.strikes.iter().position(|s|s.status!="pending"){self.strikes.remove(i);}}
                self.strikes.push(Strike{id,region_id,started_hour:self.fronts[f].started_hour,kind:mode,target,intensity,units,ordered_hour:hour,execute_hour:execute,status:"pending".into(),cost,ammunition:ammo,fuel,damage:0.,friendly_losses:0.,civilian_losses:0.,protection:self.policy.protection.clone()});
                Ok(format!("Bombardement #{id} préparé : exécution dans {duration} heures. Stocks engagés et unités réservées pour la mission."))
            },
            Decision::CancelStrike{id}=>{let mission=self.strikes.iter_mut().find(|s|s.id==id&&s.status=="pending"&&hour<s.execute_hour).ok_or("Cette opération n’est plus annulable.")?;mission.status="cancelled".into();self.ammunition=(self.ammunition+mission.ammunition*0.75).min(5000.);self.fuel=(self.fuel+mission.fuel*0.75).min(5000.);e.transfer(-mission.cost*0.5);for unit in self.units.iter_mut().filter(|u|mission.units.contains(&u.id)){unit.cooldown_until=hour+6;}Ok("Opération annulée : 75 % des stocks et 50 % des frais récupérés ; récupération des unités pendant six heures.".into())},
        }
    }
    fn finish_front(&mut self,n:&mut Nation,i:usize,code:&str,status:&str,notes:&mut Vec<String>){
        let f=&mut self.fronts[i];f.status=status.into();
        if let Some(w)=n.wars.iter_mut().find(|w|w.region_id==f.region_id&&w.started_hour==f.started_hour){w.active=false;w.status=status.into();}
        if status=="occupied"{if let Some(c)=n.controls.iter_mut().find(|c|c.region_id==f.region_id){c.owner=code.into();c.occupied=true;}else{n.controls.push(Control{region_id:f.region_id,name:f.name.clone(),original:f.target.clone(),owner:code.into(),occupied:true});}}
        n.popularity=(n.popularity+(match status{"occupied"=>2.,"defeat"=>-4.,_=>-2.})).clamp(0.,100.);
        if status=="defeat"{n.stability=(n.stability-3.).max(0.);}
        notes.push(format!("Front de {} : {}. Les unités retournent en réserve ; le contrôle territorial apparaît sur la carte.",f.name,match status{"occupied"=>"objectif occupé","defeat"=>"défaite et repli imposé",_=>"retrait ordonné"}));
    }
    fn resolve_strike(&mut self,n:&mut Nation,si:usize,hour:u64,notes:&mut Vec<String>){
        let mission=self.strikes[si].clone();
        let Some(fi)=self.fronts.iter().position(|f|f.region_id==mission.region_id&&f.started_hour==mission.started_hour&&f.status=="active")else{return;};
        let f=&mut self.fronts[fi];let mut power=0.;let mut losses=0.;
        for unit in self.units.iter_mut().filter(|u|mission.units.contains(&u.id)&&u.status=="deployed"&&u.front==Some(mission.region_id)){
            let base=match unit.kind.as_str(){"bomber"=>9.,"fighter"=>3.,"artillery"=>5.,_=>8.};
            power+=base*unit.strength/100.*unit.readiness/100.*(0.7+unit.experience/100.);
            let attrition=if mission.kind=="air"{(0.25+f.air_defense/100.*0.8)*(1.-f.air_control/150.)}else{0.15};
            let damaged=attrition*f64::from(mission.intensity);let change=damaged.min(unit.strength);let killed=change/100.*CREWS[index(&unit.kind).unwrap()]*self.personnel_scale;
            unit.strength=(unit.strength-change).max(0.);unit.losses+=killed;unit.experience=(unit.experience+1.).min(100.);losses+=killed;
            if unit.strength<=0.01{unit.status="destroyed".into();unit.front=None;}
        }
        if power<=0.{self.strikes[si].status="aborted".into();notes.push(format!("Bombardement #{} interrompu : les unités ne sont plus opérationnelles.",mission.id));return;}
        let weather=0.85+(mission.id.wrapping_mul(17).wrapping_add(hour)%31) as f64/100.;
        let access=if mission.kind=="air"{(0.4+f.air_control/100.*0.6)*(1.-f.air_defense/200.)}else{1.};
        let damage=power*f64::from(mission.intensity)*(0.55+f.reconnaissance/200.)*access*weather*(if mission.protection=="strict"{0.8}else{1.});
        let enemy_losses=damage*8.;
        match mission.target.as_str(){
            "military"=>{f.enemy_strength=(f.enemy_strength-damage*0.7).max(0.);f.fortification=(f.fortification-damage).max(0.);},
            "logistics"=>f.enemy_supply=(f.enemy_supply-damage*2.).max(5.),
            "air_defense"=>{f.air_defense=(f.air_defense-damage*2.).max(0.);f.enemy_air=(f.enemy_air-damage*0.2).max(0.);},
            _=>{f.infrastructure=(f.infrastructure-damage*0.8).max(0.);f.enemy_supply=(f.enemy_supply-damage).max(5.);}
        }
        let civilian=damage*(if mission.target=="infrastructure"{1.8}else{0.12})*(if mission.protection=="strict"{0.2}else{1.});
        f.enemy_losses+=enemy_losses;f.civilian_losses+=civilian;f.friendly_losses+=losses;f.bombardments+=1;
        if let Some(w)=n.wars.iter_mut().find(|w|w.region_id==f.region_id&&w.started_hour==f.started_hour){w.losses+=losses;}
        if let Some(r)=n.relations.iter_mut().find(|r|r.code==f.target){r.population=(r.population-enemy_losses-civilian).max(1.);r.gdp*=(1.-damage*(if mission.target=="infrastructure"{0.00004}else{0.000004})).max(0.98);}
        self.total_losses+=losses;self.civilian_losses+=civilian;n.demography.population=(n.demography.population-losses).max(1.);n.demography.deaths+=losses;
        if civilian>0.{let condemnation=(civilian/25.).min(3.);self.reputation=(self.reputation-condemnation).max(0.);n.popularity=(n.popularity-condemnation*0.5).max(0.);n.institutions.integrity=(n.institutions.integrity-condemnation*0.3).max(0.);for r in &mut n.relations{r.trust=(r.trust-condemnation).max(-100.);}}
        let operation=&mut self.strikes[si];operation.status="completed".into();operation.damage=damage;operation.friendly_losses=losses;operation.civilian_losses=civilian;
        notes.push(format!("Bombardement #{} terminé sur {} : {:.1} d’impact, {:.0} pertes propres, {:.0} victimes civiles estimées. Le renseignement, la préparation et les défenses ont déterminé le résultat.",mission.id,f.name,damage,losses,civilian));
    }
    pub fn tick(&mut self,n:&mut Nation,e:&Economy,code:&str,hour:u64,dt:f64)->Vec<String>{
        self.initialize(n,e);let mut notes=vec![];self.sync_fronts(n,e,hour,&mut notes);
        if dt>0.&&!n.institutions.ended(){
            let queue=self.orders.iter().filter(|o|o.status=="ordered").count().max(1) as f64;
            for order in &mut self.orders{if order.status=="ordered"{
                let required=DELAYS[index(&order.kind).unwrap_or(0)] as f64;
                let completed=order.work_hours.get_or_insert((hour.saturating_sub(order.start_hour).saturating_sub(1) as f64).min(required));
                let rate=(n.society.production_rate/queue.sqrt()/f64::from(order.count).sqrt()).max(0.01);
                *completed=(*completed+rate).min(required);
                order.finish_hour=hour+((required-*completed)/rate).ceil() as u64;
            }}
            let delivered=self.orders.iter().filter(|o|o.status=="ordered"&&o.work_hours.is_some_and(|work|work>=DELAYS[index(&o.kind).unwrap_or(0)] as f64)).map(|o|(o.id,o.kind.clone(),o.count)).collect::<Vec<_>>();
            for (id,kind,count) in delivered{for _ in 0..count{self.add_unit(&kind);}if let Some(o)=self.orders.iter_mut().find(|o|o.id==id){o.status="delivered".into();}notes.push(format!("Commande #{id} livrée : {count} unité(s) {} disponibles en réserve.",label(&kind)));}
            for s in &mut self.shipments{if s.status=="shipping"&&hour>=s.finish_hour{if s.resource=="ammunition"{self.ammunition=(self.ammunition+s.quantity).min(5000.);}else{self.fuel=(self.fuel+s.quantity).min(5000.);}s.status="delivered".into();notes.push(format!("Livraison #{} reçue : {:.0} lots de {}.",s.id,s.quantity,s.resource));}}
            let reserve_target=(n.demography.population*(0.0005+self.policy.mobilization/100.*0.02)).min((n.demography.population*0.10-n.operations.personnel(code)).max(0.));self.reserves+=(reserve_target-self.reserves)*dt*4.;
            let mut programs=e.program_services.unwrap_or([[100.;3];9]);
            if e.program_services.is_none(){programs[3]=[e.services[3];3];}
            for u in &mut self.units{
                if u.status=="destroyed"{continue;}
                if u.arrives_hour.is_some_and(|h|hour>=h){u.arrives_hour=None;u.status=if u.front.is_some(){"deployed"}else{"reserve"}.into();notes.push(format!("{} arrivée : {}.",u.name,if u.front.is_some(){"déploiement opérationnel"}else{"réserve nationale"}));}
                if u.refit_until.is_some_and(|h|hour>=h){u.refit_until=None;u.strength=100.;u.readiness=65.;notes.push(format!("{} reconstituée et disponible.",u.name));}
                let branch=match u.kind.as_str(){"fighter"|"bomber"=>2,"navy"=>1,_=>0};
                let target=(self.policy.readiness*(programs[3][branch]/100.).clamp(0.5,1.2)).clamp(25.,100.);
                u.readiness=(u.readiness+(target-u.readiness)*dt*(6.+self.policy.training*30.)).clamp(0.,100.);
                u.experience=(u.experience+self.policy.training*dt*20.).min(100.);
                u.morale=(u.morale+(85.-self.fatigue*0.3-self.policy.mobilization*0.05-u.morale)*dt*12.).clamp(0.,100.);
            }
            for f in &mut self.fronts{if f.status=="active"{if f.recon_until.is_some_and(|h|hour>=h){f.recon_until=None;f.reconnaissance=(f.reconnaissance+35.).min(100.);notes.push(format!("Reconnaissance de {} terminée : renseignement {:.0} / 100.",f.name,f.reconnaissance));}f.reconnaissance=(f.reconnaissance-dt*20.).max(10.);}}
            // A withdrawal closes the theatre before any bombardment due in this same hour.
            let withdrawals=self.fronts.iter().enumerate().filter(|(_,f)|f.status=="active"&&f.stance=="withdraw"&&!n.operations.initialized).map(|(i,_)|i).collect::<Vec<_>>();
            for i in withdrawals{self.finish_front(n,i,code,"retreated",&mut notes);}
            self.sync_fronts(n,e,hour,&mut notes);
            let due=self.strikes.iter().enumerate().filter(|(_,s)|s.status=="pending"&&hour>=s.execute_hour).map(|(i,_)|i).collect::<Vec<_>>();for i in due{self.resolve_strike(n,i,hour,&mut notes);}
            let home_cover=self.units.iter().filter(|u|u.status=="reserve"&&u.refit_until.is_none()).map(|u|u.strength/100.*u.readiness/100.*(match u.kind.as_str(){"fighter"=>10.,"air_defense"=>8.,_=>0.})).sum::<f64>();
            for fi in 0..self.fronts.len(){
                if n.operations.initialized{continue;}
                if self.fronts[fi].status!="active"{continue;}
                let region=self.fronts[fi].region_id;
                let deployed=self.units.iter().enumerate().filter(|(_,u)|u.front==Some(region)&&u.status=="deployed"&&u.refit_until.is_none()).map(|(i,_)|i).collect::<Vec<_>>();
                let count=deployed.len() as f64;let ammo_needed=count*0.03;let fuel_needed=count*0.04;
                let supplied=if count>0.{(self.ammunition/ammo_needed).min(self.fuel/fuel_needed).min(1.)}else{0.};
                self.ammunition=(self.ammunition-ammo_needed).max(0.);self.fuel=(self.fuel-fuel_needed).max(0.);
                let f=&mut self.fronts[fi];f.supply=(supplied*(0.65+self.policy.logistics*2.)*(0.6+f.infrastructure/250.)).min(1.)*100.;
                let mut land=0.;let mut air=0.;let mut shield=0.;let mut has_ground=false;
                for &i in &deployed{let u=&self.units[i];let k=index(&u.kind).unwrap();let quality=u.strength/100.*u.readiness/100.*(0.7+u.experience/100.)*(0.5+u.morale/200.);land+=LAND[k]*quality;if ["fighter","bomber"].contains(&u.kind.as_str()){air+=quality*(if u.kind=="fighter"{14.}else{6.});}if u.kind=="air_defense"{shield+=quality*10.;}if ["infantry","armor"].contains(&u.kind.as_str())&&u.strength>10.{has_ground=true;}}
                f.air_control=(air+shield*0.5)/(air+shield*0.5+f.enemy_air*(0.3+f.air_defense/150.)+0.01)*100.;
                let enemy=(f.enemy_strength*(0.5+f.enemy_supply/200.)*(0.65+f.fortification/200.)).max(1.);
                let allied=n.relations.iter().filter(|r|r.alliance&&!r.sanctions&&r.code!=f.target).count().min(4) as f64;
                let own=land*(0.1+f.supply/100.*0.9)*(0.85+f.air_control/200.)*(1.+allied*0.04);
                let doctrine=match self.policy.doctrine.as_str(){"cautious"=>0.75,"aggressive"=>1.3,_=>1.};
                let stance=if f.stance=="assault"{1.6}else{1.};
                let ratio=own/enemy;
                let gain=if f.stance=="hold"{if ratio<0.6{-0.8*(0.6-ratio)}else{0.}}else if has_ground{((ratio-0.75)*2.5*stance*doctrine).clamp(-2.,4.)}else{-0.5};
                let mut friendly=0.;
                for &i in &deployed{let u=&mut self.units[i];let daily=(0.15+1./(ratio+0.3))*stance*doctrine*(1.3-f.supply/200.);let points=(daily/24.).min(u.strength);let killed=points/100.*CREWS[index(&u.kind).unwrap()]*self.personnel_scale;u.strength=(u.strength-points).max(0.);u.losses+=killed;u.readiness=(u.readiness-0.01*stance).max(0.);u.experience=(u.experience+0.012).min(100.);friendly+=killed;if u.strength<=0.01{u.status="destroyed".into();u.front=None;notes.push(format!("{} détruite sur le front de {}.",u.name,f.name));}}
                let enemy_damage=own*0.004/24.*stance;f.enemy_strength=(f.enemy_strength-enemy_damage).max(0.);let enemy_losses=enemy_damage*8.;f.enemy_losses+=enemy_losses;f.friendly_losses+=friendly;f.last_battle_hour=Some(hour);
                self.total_losses+=friendly;n.demography.population=(n.demography.population-friendly).max(1.);n.demography.deaths+=friendly;
                if let Some(r)=n.relations.iter_mut().find(|r|r.code==f.target){r.population=(r.population-enemy_losses).max(1.);}
                let mut result=None;
                if let Some(w)=n.wars.iter_mut().find(|w|w.region_id==region&&w.started_hour==f.started_hour){w.losses+=friendly;w.progress=(w.progress+gain/24.).clamp(-100.,100.);if w.progress>=100.&&has_ground{result=Some("occupied");}else if w.progress<=-100.{result=Some("defeat");}}
                if hour%72==0&&f.enemy_air>air+home_cover+5.{let victims=(f.enemy_air-air-home_cover)*0.02;self.home_damage=(self.home_damage+0.3).min(100.);self.civilian_losses+=victims;self.last_counterstrike=Some(hour);n.demography.population=(n.demography.population-victims).max(1.);n.demography.deaths+=victims;notes.push(format!("Riposte aérienne adverse depuis le front de {} : {:.0} victimes civiles estimées dans notre pays ; le réseau et l’activité sont perturbés.",f.name,victims));}
                if hour%24==0{notes.push(format!("Rapport de {} : ravitaillement {:.0} %, contrôle aérien {:.0} %, {:.0} pertes propres cumulées.",f.name,f.supply,f.air_control,f.friendly_losses));}
                if let Some(status)=result{self.finish_front(n,fi,code,status,&mut notes);}
            }
            let fronts=self.fronts.iter().filter(|f|f.status=="active").count() as f64;
            self.fatigue=(self.fatigue+dt*(if fronts>0.{fronts*20.}else{-25.})).clamp(0.,100.);
            self.reputation=(self.reputation+dt*3.).min(100.);self.home_damage=(self.home_damage-dt*(2.+self.policy.logistics*20.)).max(0.);
            self.sync_fronts(n,e,hour,&mut notes);
        }
        self.annual_upkeep=self.units.iter().filter(|u|u.status!="destroyed").map(|u|UPKEEP[index(&u.kind).unwrap()]*self.personnel_scale*(0.5+self.policy.readiness/100.)).sum::<f64>()+self.reserves*0.005+e.gdp()*(self.policy.training+self.policy.logistics)/100.;
        self.annual_extra_cost=(self.annual_upkeep-e.accounts(&e.policy).ministries[3]).max(0.);
        notes
    }
    pub fn valid(&self)->bool{
        self.policy.validate().is_ok()&&self.next_id>0&&self.units.len()<=120&&self.orders.len()<=48&&self.shipments.len()<=30&&self.fronts.len()<=64&&self.strikes.len()<=80
        &&[self.ammunition,self.fuel,self.reserves,self.personnel_scale,self.annual_upkeep,self.annual_extra_cost,self.total_losses,self.civilian_losses].iter().all(|v|v.is_finite()&&*v>=0.)
        &&[self.fatigue,self.reputation,self.home_damage].iter().all(|v|v.is_finite()&&*v>=0.&&*v<=100.)
        &&self.units.iter().all(|u|index(&u.kind).is_some()&&[u.strength,u.readiness,u.experience,u.morale].iter().all(|v|v.is_finite()&&*v>=0.&&*v<=100.)&&["reserve","moving","deployed","destroyed"].contains(&u.status.as_str()))
        &&self.orders.iter().all(|o|index(&o.kind).is_some()&&(1..=4).contains(&o.count)&&o.cost.is_finite()&&o.cost>=0.&&o.work_hours.is_none_or(|w|w.is_finite()&&w>=0.)&&o.finish_hour>=o.start_hour&&["ordered","delivered","cancelled"].contains(&o.status.as_str()))
        &&self.shipments.iter().all(|s|["ammunition","fuel"].contains(&s.resource.as_str())&&s.quantity.is_finite()&&s.quantity>0.&&s.cost.is_finite()&&s.cost>=0.&&["shipping","delivered"].contains(&s.status.as_str()))
        &&self.fronts.iter().all(|f|[f.initial_enemy,f.enemy_strength,f.fortification,f.enemy_air,f.air_defense,f.enemy_supply,f.infrastructure,f.reconnaissance,f.supply,f.air_control,f.friendly_losses,f.enemy_losses,f.civilian_losses].iter().all(|v|v.is_finite()&&*v>=0.))
        &&self.strikes.iter().all(|s|["air","artillery","naval"].contains(&s.kind.as_str())&&["military","logistics","air_defense","infrastructure"].contains(&s.target.as_str())&&(1..=3).contains(&s.intensity)&&s.units.len()<=4&&s.execute_hour>=s.ordered_hour&&[s.cost,s.ammunition,s.fuel,s.damage,s.friendly_losses,s.civilian_losses].iter().all(|v|v.is_finite()&&*v>=0.))
    }
}


