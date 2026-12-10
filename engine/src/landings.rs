//! Débarquements : des divisions rejoignent un port (une zone côtière tenue par leur pays), embarquent
//! sur un convoi escorté par une flotte, traversent la mer puis prennent pied sur une zone côtière.
//! Sans flotte disponible, pas de débarquement. La flotte ennemie présente près de la côte visée fait
//! peser un risque d'interception, payé en pertes pendant la traversée. Sur une côte ennemie, les troupes
//! donnent l'assaut depuis la mer (pénalité de plage) ; repoussées, les survivants rentrent au port.
//! Les pays IA débarquent d'eux-mêmes chez un ennemi qu'ils ne touchent pas par la terre.
use std::collections::{BTreeMap,HashSet,VecDeque};
use serde::{Deserialize,Serialize};
use crate::{operations::{Operations,Point,distance,advance_toward},nation::Nation,economy::Economy};
use crate::divisions::{Controllers,DIVISION_SIZE,is_ground,lerp};

/// Vitesse d'un convoi (km par heure de jeu).
const CONVOY_SPEED:f64=15.;
/// Distance maritime maximale entre le port d'embarquement et la côte visée.
pub const MAX_SEA_KM:f64=3000.;
/// Heures de chargement au port avant l'appareillage.
const LOADING_HOURS:u64=12;
/// Délai au-delà duquel un embarquement qui n'aboutit pas est annulé.
const EMBARK_TIMEOUT:u64=24*21;
/// Pertes maximales en mer d'un convoi pleinement intercepté (part des hommes).
const INTERCEPTION_LOSS:f64=0.35;
/// Puissance d'une division qui attaque depuis la plage (le reste de sa force est perdu au débarquement).
pub const BEACH_FACTOR:f64=0.7;

#[derive(Clone,Serialize,Deserialize)]
pub struct Landing{pub id:u64,pub country:String,pub groups:Vec<u64>,pub fleet:u64,pub port:u32,pub port_name:String,pub target:u32,pub target_name:String,
    /// embark : les divisions rejoignent le port ; sea : traversée ; assault : combat sur la plage.
    pub phase:String,pub from:Point,pub to:Point,pub ordered_hour:u64,#[serde(default)]pub depart_hour:u64,#[serde(default)]pub arrive_hour:u64,
    /// Risque d'interception (0 à 1) estimé à l'appareillage.
    #[serde(default)]pub risk:f64,
    /// Débarquement décidé par l'IA : ses divisions lui reviennent à la fin.
    #[serde(default)]pub ai:bool}

/// Capacité d'une flotte : une division par navire, entre deux et dix.
fn capacity(ships:f64)->usize{(ships.floor() as usize).clamp(2,10)}
fn plural(k:usize)->&'static str{if k>1{"s"}else{""}}

impl Operations{
    /// Zones côtières : un voisinage qui laisse un large secteur vide (la mer), ou presque aucun voisin (île).
    pub(crate) fn compute_coast(&mut self){
        let mut coast=HashSet::new();
        for z in self.zones.iter(){
            let lat=z.center[1].to_radians().cos().max(0.2);
            let mut angles:Vec<f64>=z.neighbors.iter().filter_map(|v|self.zone_index.get(v).map(|&i|self.zones[i].center))
                .map(|c|{let dx=((c[0]-z.center[0]+540.).rem_euclid(360.)-180.)*lat;(c[1]-z.center[1]).atan2(dx)}).collect();
            if angles.len()<3{coast.insert(z.id);continue;}
            angles.sort_by(f64::total_cmp);
            let wrap=angles[0]+std::f64::consts::TAU-angles[angles.len()-1];
            let gap=angles.windows(2).map(|w|w[1]-w[0]).fold(wrap,f64::max);
            if gap>1.9{coast.insert(z.id);}
        }
        self.coastal=coast;
    }
    pub fn is_coastal(&self,zone:u32)->bool{self.coastal.contains(&zone)}
    /// Phase du débarquement auquel participe une division ou une flotte.
    pub(crate) fn landing_phase(&self,group:u64)->Option<&str>{
        self.landings.iter().find(|l|l.fleet==group||l.groups.contains(&group)).map(|l|l.phase.as_str())
    }
    /// Division qui donne l'assaut depuis la mer sur cette zone.
    pub(crate) fn beach_assault(&self,group:u64,zone:u32)->bool{
        self.landings.iter().any(|l|l.phase=="assault"&&l.target==zone&&l.groups.contains(&group))
    }
    /// Zones atteignables par la terre depuis `from` à travers le territoire de `country`.
    fn reachable(&self,control:&Controllers,country:&str,from:u32)->HashSet<u32>{
        let mut seen=HashSet::from([from]);let mut queue=VecDeque::from([from]);
        while let Some(z)=queue.pop_front(){for &v in self.neighbors(z){if control.get(&v).is_some_and(|c|c==country)&&seen.insert(v){queue.push_back(v);}}}
        seen
    }
    fn free_fleet(&self,country:&str,near:Point,hour:u64)->Option<usize>{
        self.groups.iter().enumerate().filter(|(_,g)|g.country==country&&g.branch=="navy"&&g.status!="destroyed"&&g.ready_hour<=hour&&g.cooldown<=hour&&g.equipment>=1.&&g.status!="firing"&&!self.landings.iter().any(|l|l.fleet==g.id))
            .min_by(|(_,a),(_,b)|distance(a.position,near).total_cmp(&distance(b.position,near)).then(a.id.cmp(&b.id))).map(|(i,_)|i)
    }

    /// Ordre de débarquement : les divisions gagnent le port le plus proche de la cible, une flotte les y rejoint.
    pub(crate) fn order_landing(&mut self,control:&Controllers,country:&str,groups:&[u64],target:u32,hour:u64,ai:bool)->Result<String,&'static str>{
        if !self.zone_index.contains_key(&target){return Err("Zone inconnue.");}
        if !self.is_coastal(target){return Err("Cette zone n’a pas de côte : aucun débarquement possible.");}
        let owner=control.get(&target).cloned().ok_or("Zone inconnue.")?;
        if owner!=country&&!self.fighting(country,&owner){return Err("Débarquement possible seulement sur votre territoire ou chez un pays en guerre avec vous.");}
        let mut members:Vec<usize>=groups.iter().filter_map(|id|self.groups.iter().position(|g|g.id==*id&&g.country==country&&is_ground(&g.branch)&&g.status!="destroyed"&&g.ready_hour<=hour)).collect();
        if members.iter().any(|&i|matches!(self.landing_phase(self.groups[i].id),Some("sea"|"assault"))){return Err("Une division sélectionnée est déjà en mer.");}
        if members.is_empty(){return Err("Sélectionnez au moins une division prête.");}
        // Un nouvel ordre retire les divisions d'un embarquement en cours.
        let ids:HashSet<u64>=members.iter().map(|&i|self.groups[i].id).collect();
        for l in self.landings.iter_mut().filter(|l|l.phase=="embark"){l.groups.retain(|g|!ids.contains(g));}
        let to=self.anchor(target).ok_or("Zone inconnue.")?;
        // Port : la zone côtière atteignable par la première division la plus proche de la cible.
        let start=self.groups[members[0]].zone_id;
        let port=self.reachable(control,country,start).into_iter().filter(|z|self.is_coastal(*z)&&*z!=target)
            .min_by(|a,b|{let d=|z:u32|self.anchor(z).map(|p|distance(p,to)).unwrap_or(f64::MAX);d(*a).total_cmp(&d(*b)).then(a.cmp(b))})
            .ok_or("Aucun port : la division ne peut rejoindre aucune côte que vous contrôlez.")?;
        let from=self.anchor(port).unwrap_or(to);
        let sea=distance(from,to);
        if sea>MAX_SEA_KM{return Err("Côte trop éloignée : plus de 3 000 km de mer depuis votre port le plus proche.");}
        // Convoi déjà en préparation vers la même côte depuis le même port : les divisions s'y ajoutent.
        let existing=self.landings.iter().position(|l|l.phase=="embark"&&l.country==country&&l.port==port&&l.target==target);
        let (slot,fleet)=match existing{
            Some(k)=>{let f=self.groups.iter().position(|g|g.id==self.landings[k].fleet).ok_or("Flotte d’escorte introuvable.")?;(Some(k),f)},
            None=>(None,self.free_fleet(country,from,hour).ok_or("Aucune flotte disponible : un convoi doit être escorté par un groupe naval prêt.")?),
        };
        let room=capacity(self.groups[fleet].equipment).saturating_sub(slot.map(|k|self.landings[k].groups.len()).unwrap_or(0));
        if room==0{return Err("La flotte d’escorte est pleine : une division par navire, dix au plus.");}
        let skipped=members.len().saturating_sub(room);members.truncate(room);
        let fronted:HashSet<u64>=self.armies.iter().filter(|a|a.front.is_some()).map(|a|a.id).collect();
        let mut sent=vec![];
        for i in members{
            if self.order_division(control,i,port).is_err(){continue;}
            let g=&mut self.groups[i];g.automatic=false;if g.army.is_some_and(|a|fronted.contains(&a)){g.army=None;}
            sent.push(g.id);
        }
        if sent.is_empty(){return Err("Aucune division ne peut rejoindre le port d’embarquement.");}
        let (port_name,target_name)=(self.zone_name(port),self.zone_name(target));
        let fleet_name=self.groups[fleet].name.clone();
        {let f=&mut self.groups[fleet];f.automatic=false;f.ai_plan=None;f.attack_target=None;f.destination=None;f.destination_region=None;f.status="escorting".into();}
        let k=sent.len();
        match slot{
            Some(k)=>self.landings[k].groups.extend(sent),
            None=>{let id=self.id();self.landings.push(Landing{id,country:country.into(),groups:sent,fleet:self.groups[fleet].id,port,port_name:port_name.clone(),target,target_name:target_name.clone(),phase:"embark".into(),from,to,ordered_hour:hour,depart_hour:0,arrive_hour:0,risk:0.,ai});}
        }
        let days=((sea*1.2/CONVOY_SPEED+LOADING_HOURS as f64)/24.).ceil().max(1.);
        Ok(format!("Débarquement préparé : {k} division{} rejoi{} le port de {port_name} ; {fleet_name} escortera le convoi vers {target_name} (environ {days:.0} jour{} de mer).{}",
            plural(k),if k>1{"gnent"}else{"nt"},plural(days as usize),if skipped>0{format!(" {skipped} division{} ne tienne{} pas dans la flotte.",plural(skipped),if skipped>1{"nt"}else{""})}else{String::new()}))
    }

    /// Risque d'interception : flottes ennemies à moins de 1 200 km de la côte visée face à l'escorte.
    fn convoy_risk(&self,n:&Nation,e:&Economy,country:&str,fleet:usize,to:Point)->f64{
        let own=self.battle_power(&self.groups[fleet],n,e)*self.groups[fleet].organization.max(0.25);
        let threat:f64=self.groups.iter().filter(|g|g.status!="destroyed"&&self.fighting(country,&g.country)&&match g.branch.as_str(){"navy"=>distance(g.position,to)<1200.,"air"=>distance(g.position,to)<600.,_=>false})
            .map(|g|self.battle_power(g,n,e)*if g.branch=="air"{0.3}else{1.}).sum();
        (0.04+0.8*threat/(threat+own.max(1.))).clamp(0.04,0.85)
    }
    fn release_landing(&mut self,l:&Landing,members:&[usize]){
        for &i in members{let g=&mut self.groups[i];g.automatic=l.ai;if g.status=="at_sea"{g.status="ready".into();}}
        if let Some(f)=self.groups.iter_mut().find(|g|g.id==l.fleet&&g.status!="destroyed"){f.status="ready".into();f.destination=None;f.automatic=true;f.ai_plan=None;}
    }
    fn landing_report(&mut self,hour:u64,l:&Landing,also:Option<&str>,text:String){
        let cid=self.campaigns.iter().find(|c|c.active&&(c.a==l.country||c.b==l.country)&&also.is_some_and(|o|c.a==o||c.b==o)).map(|c|c.id);
        self.report(hour,cid,&l.country,text.clone());
        if let Some(o)=also.filter(|o|*o!=l.country){self.report(hour,cid,o,text);}
    }

    /// Avance d'une heure tous les débarquements.
    pub(crate) fn tick_landings(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        if self.landings.is_empty(){return;}
        let control=self.controllers(n);
        let mut k=0;
        while k<self.landings.len(){
            let l=self.landings[k].clone();
            match self.step_landing(n,e,&control,l,hour){Some(v)=>{self.landings[k]=v;k+=1;}None=>{self.landings.remove(k);}}
        }
    }

    fn step_landing(&mut self,n:&mut Nation,e:&mut Economy,control:&Controllers,mut l:Landing,hour:u64)->Option<Landing>{
        let fleet=self.groups.iter().position(|g|g.id==l.fleet&&g.status!="destroyed");
        let mut members:Vec<usize>=l.groups.iter().filter_map(|id|self.groups.iter().position(|g|g.id==*id&&g.status!="destroyed"&&g.country==l.country)).collect();
        let owner=control.get(&l.target).cloned().unwrap_or_default();
        match l.phase.as_str(){
            "embark"=>{
                // Les divisions qui ont reçu un autre ordre quittent le convoi.
                members.retain(|&i|{let g=&self.groups[i];g.zone_id==l.port||g.destination_zone==Some(l.port)});
                l.groups=members.iter().map(|&i|self.groups[i].id).collect();
                let Some(f)=fleet else{
                    self.release_landing(&l,&members);
                    self.landing_report(hour,&l,None,format!("Débarquement vers {} annulé : la flotte d’escorte a été perdue.",l.target_name));return None;
                };
                if members.is_empty(){self.release_landing(&l,&[]);return None;}
                if hour>l.ordered_hour+EMBARK_TIMEOUT||(owner!=l.country&&!self.fighting(&l.country,&owner)){
                    self.release_landing(&l,&members);
                    self.landing_report(hour,&l,None,format!("Débarquement vers {} abandonné : la côte n’est plus accessible.",l.target_name));return None;
                }
                {let g=&mut self.groups[f];g.status="escorting".into();g.destination=None;g.position=advance_toward(g.position,l.from,CONVOY_SPEED);}
                // Une division arrêtée en chemin reprend la route du port.
                for &i in &members{let g=&self.groups[i];if g.zone_id!=l.port&&g.route.is_empty(){if self.order_division(control,i,l.port).is_err(){self.groups[i].destination_zone=None;}}}
                let ready=members.iter().all(|&i|{let g=&self.groups[i];g.zone_id==l.port&&g.route.is_empty()})&&distance(self.groups[f].position,l.from)<=CONVOY_SPEED*2.;
                if !ready{return Some(l);}
                l.risk=self.convoy_risk(&*n,&*e,&l.country,f,l.to);
                l.depart_hour=hour;l.arrive_hour=hour+LOADING_HOURS+(distance(l.from,l.to)*1.2/CONVOY_SPEED).ceil() as u64;
                l.phase="sea".into();
                let province=self.province_of(l.target);
                for &i in &members{let g=&mut self.groups[i];g.status="at_sea".into();g.route.clear();g.attack_zone=None;g.progress=0.;g.destination=Some(l.to);g.destination_zone=Some(l.target);g.destination_region=Some(province);g.position=l.from;}
                {let g=&mut self.groups[f];g.position=l.from;}
                let level=if l.risk<0.25{"faible"}else if l.risk<0.5{"moyen"}else{"élevé"};
                let days=(l.arrive_hour-hour) as f64/24.;
                self.landing_report(hour,&l,None,format!("Convoi parti de {} vers {} : {} division{}, arrivée dans {days:.1} jour{}. Risque d’interception {level}.",l.port_name,l.target_name,members.len(),plural(members.len()),if days>=2.{"s"}else{""}));
                Some(l)
            }
            "sea"=>{
                let t=((hour.saturating_sub(l.depart_hour)) as f64/(l.arrive_hour.saturating_sub(l.depart_hour)).max(1) as f64).clamp(0.,1.);
                let p=lerp(l.from,l.to,t*0.92);
                l.groups=members.iter().map(|&i|self.groups[i].id).collect();
                if members.is_empty(){self.release_landing(&l,&[]);return None;}
                for &i in &members{let g=&mut self.groups[i];g.status="at_sea".into();g.position=p;g.destination=Some(l.to);}
                let Some(f)=fleet else{
                    // Escorte coulée en pleine mer : la moitié des hommes est perdue, le reste regagne le port.
                    for &i in &members{let lost=self.groups[i].personnel*0.5;{let g=&mut self.groups[i];g.personnel-=lost;g.equipment*=0.5;}let c=l.country.clone();self.casualties(n,e,&c,lost,false);self.place(i,l.port);self.clear_division_order(i);}
                    self.release_landing(&l,&members);
                    self.landing_report(hour,&l,None,format!("Convoi vers {} décimé : l’escorte a été coulée, les survivants regagnent {}.",l.target_name,l.port_name));return None;
                };
                {let g=&mut self.groups[f];g.position=p;g.status="escorting".into();}
                if hour<l.arrive_hour{return Some(l);}
                // Arrivée : pertes d'interception pendant la traversée.
                let loss=l.risk*INTERCEPTION_LOSS;let mut dead=0.;
                for &i in &members{let g=&mut self.groups[i];let lost=g.personnel*loss;g.personnel-=lost;g.equipment*=1.-loss;dead+=lost;}
                {let g=&mut self.groups[f];g.personnel*=1.-l.risk*0.15;g.equipment*=1.-l.risk*0.15;}
                if dead>=1.{let c=l.country.clone();self.casualties(n,e,&c,dead,false);}
                let intercepted=if dead>=1.{format!(" {dead:.0} hommes perdus en mer.")}else{String::new()};
                if owner==l.country{
                    for &i in &members{self.place(i,l.target);self.clear_division_order(i);}
                    self.release_landing(&l,&members);
                    self.landing_report(hour,&l,None,format!("Débarquement sans combat à {} : les divisions prennent position.{intercepted}",l.target_name));return None;
                }
                if !self.fighting(&l.country,&owner){
                    for &i in &members{self.place(i,l.port);self.clear_division_order(i);}
                    self.release_landing(&l,&members);
                    self.landing_report(hour,&l,None,format!("Le convoi fait demi-tour : {} n’est plus une côte ennemie.{intercepted}",l.target_name));return None;
                }
                l.phase="assault".into();
                let beach=lerp(l.from,l.to,0.95);let province=self.province_of(l.target);
                for &i in &members{let g=&mut self.groups[i];g.status="attacking".into();g.attack_zone=Some(l.target);g.destination_zone=Some(l.target);g.destination_region=Some(province);g.destination=Some(l.to);g.route.clear();g.progress=0.;g.position=beach;}
                {let g=&mut self.groups[f];g.position=lerp(l.from,l.to,0.88);}
                self.landing_report(hour,&l,Some(owner.as_str()),format!("Débarquement à {} : {} division{} donnent l’assaut depuis la mer.{intercepted}",l.target_name,members.len(),plural(members.len())));
                Some(l)
            }
            _=>{
                // Assaut de plage : tête de pont si la zone tombe, repli au port si l'attaque s'éteint.
                if members.iter().any(|&i|self.groups[i].zone_id==l.target){
                    for &i in &members{if self.groups[i].zone_id!=l.target&&self.groups[i].attack_zone!=Some(l.target){self.place(i,l.port);}}
                    self.release_landing(&l,&members);
                    self.landing_report(hour,&l,Some(owner.as_str()),format!("Tête de pont établie à {} : les troupes débarquées tiennent la côte.",l.target_name));return None;
                }
                let pressing:Vec<usize>=members.iter().copied().filter(|&i|self.groups[i].attack_zone==Some(l.target)).collect();
                if pressing.is_empty()||fleet.is_none(){
                    for &i in &members{self.place(i,l.port);self.clear_division_order(i);let g=&mut self.groups[i];if g.status!="destroyed"{g.status="recovering".into();}}
                    self.release_landing(&l,&members);
                    self.landing_report(hour,&l,Some(owner.as_str()),format!("Débarquement repoussé à {} : les survivants rembarquent vers {}.",l.target_name,l.port_name));return None;
                }
                let beach=lerp(l.from,l.to,0.95);
                for &i in &pressing{self.groups[i].position=beach;}
                if let Some(f)=fleet{self.groups[f].position=lerp(l.from,l.to,0.88);}
                Some(l)
            }
        }
    }

    /// IA : une fois par jour, un pays en guerre contre un ennemi qu'il ne touche pas par la terre
    /// lance un débarquement sur la côte ennemie la moins défendue et la plus proche de ses ports.
    pub(crate) fn ai_landings(&mut self,n:&Nation,e:&Economy,control:&Controllers,player:&str,hour:u64){
        if hour%24!=6{return;}
        let mut enemies=BTreeMap::<String,Vec<String>>::new();
        for c in self.campaigns.iter().filter(|c|c.active){enemies.entry(c.a.clone()).or_default().push(c.b.clone());enemies.entry(c.b.clone()).or_default().push(c.a.clone());}
        if enemies.is_empty(){return;}
        let power=self.ground_power(n,e,hour);
        for (country,mut foes) in enemies{
            if country==player||self.landings.iter().any(|l|l.country==country){continue;}
            if self.free_fleet(&country,[0.,0.],hour).is_none(){continue;}
            foes.sort();foes.dedup();
            let ports:Vec<(u32,Point)>=self.zones.iter().filter(|z|control.get(&z.id)==Some(&country)&&self.is_coastal(z.id)).map(|z|(z.id,z.center)).collect();
            if ports.is_empty(){continue;}
            for foe in foes{
                if !self.border_zones(control,&country,&foe).is_empty(){continue;}
                // Défense ennemie par zone.
                let mut defense=std::collections::HashMap::<u32,f64>::new();
                for (i,g) in self.groups.iter().enumerate(){if g.country==foe&&power[i]>0.{*defense.entry(g.zone_id).or_default()+=power[i];}}
                let target=self.zones.iter().filter(|z|control.get(&z.id)==Some(&foe)&&self.is_coastal(z.id))
                    .filter_map(|z|{let sea=ports.iter().map(|(_,p)|distance(*p,z.center)).fold(f64::INFINITY,f64::min);(sea<=MAX_SEA_KM*0.8).then(||(z.id,sea,defense.get(&z.id).copied().unwrap_or(0.)))})
                    .min_by(|a,b|(a.2/DIVISION_SIZE+a.1/800.).total_cmp(&(b.2/DIVISION_SIZE+b.1/800.)).then(a.0.cmp(&b.0)));
                let Some((target,_,defended))=target else{continue;};
                let mut free:Vec<usize>=self.groups.iter().enumerate().filter(|(i,g)|g.country==country&&g.automatic&&g.army.is_none()&&power[*i]>0.&&g.personnel>=5000.&&g.organization>=0.7&&g.route.is_empty()&&g.attack_zone.is_none()&&self.landing_phase(g.id).is_none()).map(|(i,_)|i).collect();
                if free.len()<2{continue;}
                let take=(free.len()/3).clamp(2,6);
                let to=self.anchor(target).unwrap_or([0.,0.]);
                free.sort_by(|a,b|distance(self.groups[*a].position,to).total_cmp(&distance(self.groups[*b].position,to)).then(a.cmp(b)));
                free.truncate(take);
                let strength:f64=free.iter().map(|&i|power[i]).sum::<f64>()*BEACH_FACTOR;
                if defended>0.&&strength<defended*1.5*1.5{continue;}
                let ids:Vec<u64>=free.iter().map(|&i|self.groups[i].id).collect();
                if self.order_landing(control,&country,&ids,target,hour,true).is_ok(){break;}
            }
        }
    }
}
