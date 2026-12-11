//! Guerre terrestre par divisions, zones et armées.
//! Chaque province est découpée en zones militaires (public/data/zones.json, produit par
//! scripts/prepare-zones.mjs). Une division (environ 10 000 hommes, infanterie ou blindés) occupe
//! toujours une zone : elle se déplace de zone voisine en zone voisine à travers le territoire de
//! son pays et attaque une zone ennemie voisine. Le contrôle militaire se tient par zone ; une
//! province change de mains quand la majorité de ses zones est tenue par un autre pays.
//! Les armées regroupent des divisions du joueur et peuvent tenir une frontière.
//! Pas de terrain, de général ni de fortification.
use std::{collections::{BTreeMap,HashMap,HashSet,VecDeque},sync::{Arc,OnceLock}};
use serde::{Deserialize,Serialize};
use crate::{operations::{Operations,Group,Point,distance,equipment},nation::Nation,economy::Economy};

pub const DIVISION_SIZE:f64=10_000.;
/// Nombre maximal de groupements (toutes armes, tous pays) dans une partie.
pub const MAX_GROUPS:usize=6144;
/// Bonus générique du défenseur (retranchement), sans terrain ni fortification.
const DEFENSE_BONUS:f64=1.5;
/// Pertes humaines horaires de base, par camp : l'attaquant, à découvert, saigne bien plus que le défenseur retranché.
const ATTACK_LOSS_RATE:f64=0.0035;
const DEFENSE_LOSS_RATE:f64=0.002;
/// Usure horaire de l'organisation : l'assaut épuise vite, une position tenue s'effondre lentement.
const ATTACK_SHOCK:f64=0.05;
const DEFENSE_SHOCK:f64=0.022;
/// Milice locale : effectif de base par zone, par habitant des villes de la zone, plafond, et puissance par milicien
/// (armement léger : 0,6 comme les rebelles). Elle cède sous le quart de son effectif initial.
const MILITIA_BASE:f64=300.;
const MILITIA_PER_RESIDENT:f64=0.003;
const MILITIA_MAX:f64=6000.;
const MILITIA_POWER:f64=0.6;
fn militia_holds(m:&[f64;2])->bool{m[0]>=50.&&m[0]>=m[1]*0.25}
/// Part d'une division tuée ou capturée lors d'un repli sous le feu (le matériel lourd perd 1,5 fois plus).
const RETREAT_LOSS:f64=0.10;
/// Part de la population de la ville principale tuée par jour de combat dans la province (avant intensité ×0,5 à ×3,
/// répartie entre ses zones) : 0,05 % par jour, soit quelques milliers de morts pour une grande ville assiégée dix jours.
const GROUND_CIVILIAN_RATE:f64=0.0005;
/// Usure horaire des divisions qui avancent ou attaquent en territoire ennemi : environ 3,6 % des hommes par mois
/// d'offensive continue. Les troupes qui tiennent une zone conquise n'en subissent pas.
const ADVANCE_ATTRITION:f64=0.00005;
/// Rapport de force minimal pour qu'une IA lance une attaque contre une zone défendue.
const AI_ATTACK_RATIO:f64=1.5;
/// Rapport de forces suffisant pour qu'une armée du joueur en offensive attaque une zone défendue.
const ARMY_ATTACK_RATIO:f64=1.1;
/// Organisation minimale d'une division d'armée pour attaquer.
const ARMY_ATTACK_ORGANIZATION:f64=0.5;
/// Rapport de forces au-delà duquel la défense s'effondre plus vite (voir province_battles).
const OVERWHELM_RATIO:f64=8.;
/// Heures de présence pour prendre une zone vide : jamais défendue, ou après la déroute de ses défenseurs.
// Zones d'environ 5 500 km² (environ 75 km de côté) : une demi-journée pour une zone vide.
const CAPTURE_UNDEFENDED:f64=10.;
const CAPTURE_ROUTED:f64=4.;
pub const MAX_ARMIES:usize=24;
pub const BATTLE_LIMIT:usize=600;

/// Zone militaire de l'atlas : province d'appartenance, nom, point où se tiennent les divisions, zones voisines.
#[derive(Clone,Serialize,Deserialize)]
pub struct Zone{pub id:u32,pub province:u32,pub name:String,pub center:Point,#[serde(default)]pub neighbors:Vec<u32>}
#[derive(Deserialize)]
struct ZoneFile{zones:Vec<Zone>}
static ZONES:OnceLock<Arc<Vec<Zone>>>=OnceLock::new();
/// Zones de l'atlas, lues une seule fois et partagées par toutes les parties.
pub fn atlas_zones()->Arc<Vec<Zone>>{
    ZONES.get_or_init(||{
        let path=std::env::var("GAMEGPT_ZONES").unwrap_or_else(|_|format!("{}/../public/data/zones.json",env!("CARGO_MANIFEST_DIR")));
        match std::fs::read(&path).ok().and_then(|bytes|serde_json::from_slice::<ZoneFile>(&bytes).ok()){
            Some(file)=>Arc::new(file.zones),
            None=>{eprintln!("Zones militaires introuvables ou illisibles ({path}) : lancez « npm run data:zones »."); Arc::new(vec![])}
        }
    }).clone()
}

/// Armée du joueur : un ensemble de divisions, éventuellement affecté à la frontière avec un pays.
#[derive(Clone,Serialize,Deserialize)]
pub struct Army{pub id:u64,pub country:String,pub name:String,#[serde(default)]pub front:Option<String>,#[serde(default)]pub color:u8,
    /// Offensive : l'armée attaque le pays de sa frontière (en guerre) là où elle a l'avantage.
    #[serde(default)]pub offensive:bool,
    /// Défense imposée par le joueur : sans elle, une armée sur le front d'un pays en guerre passe d'elle-même à l'offensive.
    #[serde(default)]pub hold:bool,
    /// Renfort automatique : les divisions terrestres levées à partir de cet identifiant rejoignent l'armée
    /// (une seule armée par pays). Avancé après chaque arrivée pour qu'une division ne soit ajoutée qu'une fois.
    #[serde(default)]pub reinforce_from:Option<u64>}

/// Nom d'une division selon son type : « 3e division blindée », « 1re division de cavalerie »…
pub fn division_name(branch:&str,ordinal:usize)->String{
    let rank=if ordinal==1{"1re".to_owned()}else{format!("{ordinal}e")};
    format!("{rank} division {}",match branch{"armor"=>"blindée","cavalry"=>"de cavalerie",_=>"d’infanterie"})
}
pub fn is_ground(branch:&str)->bool{matches!(branch,"infantry"|"armor"|"cavalry")}
fn speed(branch:&str)->f64{match branch{"cavalry"=>9.,"armor"=>7.,_=>5.}}
pub(crate) fn lerp(a:Point,b:Point,f:f64)->Point{let dx=(b[0]-a[0]+540.).rem_euclid(360.)-180.;[(a[0]+dx*f+540.).rem_euclid(360.)-180.,a[1]+(b[1]-a[1])*f]}
/// L'organisation (moral et cohésion) pèse sur la puissance : une division épuisée garde un quart de sa force.
fn organized(power:f64,organization:f64)->f64{power*(0.25+0.75*organization.clamp(0.,1.))}
fn alive(g:&Group,hour:u64)->bool{is_ground(&g.branch)&&g.status!="destroyed"&&g.status!="at_sea"&&g.ready_hour<=hour}

/// Contrôleur actuel de chaque zone.
pub type Controllers=HashMap<u32,String>;

impl Operations {
    // ---- Atlas des zones ---------------------------------------------------------
    pub(crate) fn load_zones(&mut self){
        if !self.zone_index.is_empty(){return;}
        self.zones=atlas_zones();
        self.zone_index=self.zones.iter().enumerate().map(|(i,z)|(z.id,i)).collect();
        let mut by=HashMap::<u32,Vec<u32>>::new();
        for z in self.zones.iter(){by.entry(z.province).or_default().push(z.id);}
        self.province_zones=by;
        self.compute_coast();
    }
    fn zone(&self,id:u32)->Option<&Zone>{self.zone_index.get(&id).map(|&i|&self.zones[i])}
    pub(crate) fn anchor(&self,zone:u32)->Option<Point>{self.zone(zone).map(|z|z.center)}
    pub(crate) fn neighbors(&self,zone:u32)->&[u32]{self.zone(zone).map(|z|z.neighbors.as_slice()).unwrap_or(&[])}
    pub(crate) fn adjacent(&self,a:u32,b:u32)->bool{self.neighbors(a).contains(&b)}
    pub(crate) fn province_of(&self,zone:u32)->u32{self.zone(zone).map(|z|z.province).unwrap_or(0)}
    pub(crate) fn zone_name(&self,zone:u32)->String{self.zone(zone).map(|z|z.name.clone()).unwrap_or_else(||format!("Zone #{zone}"))}
    /// Zone principale d'une province : celle dont le centre est le plus proche de l'ancre de la province.
    pub(crate) fn main_zone(&self,province:u32)->Option<u32>{
        let list=self.province_zones.get(&province)?;
        let anchor=self.region_index.get(&province).and_then(|&i|self.region_weights[i].position);
        list.iter().copied().min_by(|a,b|{let d=|z:u32|anchor.zip(self.anchor(z)).map(|(p,q)|distance(p,q)).unwrap_or(0.);d(*a).total_cmp(&d(*b)).then(a.cmp(b))})
    }
    /// Zone d'une province la plus proche d'un point (ville, base).
    pub(crate) fn zone_near(&self,province:u32,p:Point)->Option<u32>{
        self.province_zones.get(&province)?.iter().copied().min_by(|a,b|{let d=|z:u32|self.anchor(z).map(|q|distance(p,q)).unwrap_or(f64::MAX);d(*a).total_cmp(&d(*b)).then(a.cmp(b))})
    }
    /// Place une division dans une zone (et donc dans sa province).
    pub(crate) fn place(&mut self,index:usize,zone:u32){
        let (province,anchor)=(self.province_of(zone),self.anchor(zone));
        let g=&mut self.groups[index];g.zone_id=zone;g.region_id=province;if let Some(p)=anchor{g.position=p;}
    }

    // ---- Contrôle ------------------------------------------------------------------
    /// Contrôleur de chaque province : contrôle enregistré, sinon pays d'origine de l'atlas.
    pub(crate) fn province_controllers(&self,n:&Nation)->HashMap<u32,String>{
        let mut map:HashMap<u32,String>=self.region_weights.iter().map(|r|(r.region_id,r.country.clone())).collect();
        for c in &n.controls{map.insert(c.region_id,c.owner.clone());}
        map
    }
    /// Contrôleur de chaque zone : zone prise par un belligérant, sinon contrôleur de sa province.
    pub(crate) fn controllers(&self,n:&Nation)->Controllers{
        let provinces=self.province_controllers(n);
        self.zones.iter().filter_map(|z|self.zone_control.get(&z.id).or_else(||provinces.get(&z.province)).map(|c|(z.id,c.clone()))).collect()
    }
    fn legal_owner(&self,n:&Nation,province:u32)->String{
        n.controls.iter().find(|c|c.region_id==province).map(|c|if c.occupied{c.original.clone()}else{c.owner.clone()})
            .unwrap_or_else(||self.region_index.get(&province).map(|&i|self.region_weights[i].country.clone()).unwrap_or_default())
    }
    /// Les zones prises reviennent au contrôleur de leur province quand la guerre entre eux est finie
    /// (paix, traité) ou quand la province elle-même a changé de mains.
    pub(crate) fn settle_zone_control(&mut self,n:&Nation){
        if self.zone_control.is_empty(){return;}
        let provinces=self.province_controllers(n);
        let stale:Vec<u32>=self.zone_control.iter().filter(|(z,owner)|{
            let Some(zone)=self.zone(**z)else{return true;};
            provinces.get(&zone.province).is_none_or(|p|p==*owner||!self.fighting(owner,p))
        }).map(|(z,_)|*z).collect();
        for z in stale{self.zone_control.remove(&z);}
    }
    /// Prise d'une zone. Quand un pays tient la majorité des zones d'une province, la province change de mains
    /// avec ses villes. Renvoie la province et son nouveau contrôleur dans ce cas.
    fn capture_zone(&mut self,n:&mut Nation,cid:u64,zone:u32,winner:&str,hour:u64)->Option<(u32,String)>{
        let province=self.province_of(zone);
        let current=self.province_controllers(n).get(&province).cloned().unwrap_or_default();
        if winner==current{self.zone_control.remove(&zone);}else{self.zone_control.insert(zone,winner.into());}
        let list=self.province_zones.get(&province).cloned().unwrap_or_default();
        let holder_of=|ops:&Operations,z:&u32|ops.zone_control.get(z).cloned().unwrap_or_else(||current.clone());
        let mut counts=BTreeMap::<String,usize>::new();
        for z in &list{*counts.entry(holder_of(self,z)).or_default()+=1;}
        let (holder,count)=counts.into_iter().max_by(|a,b|a.1.cmp(&b.1).then(b.0.cmp(&a.0)))?;
        if holder==current||count*2<=list.len(){return None;}
        let legal=self.legal_owner(n,province);
        self.secure_province(n,cid,province,&holder,&legal);
        for city in self.cities.iter_mut().filter(|c|c.region_id==province){
            if city.country==holder{city.controlled_by=None;city.occupied_since=None;}else{city.controlled_by=Some(holder.clone());city.occupied_since=Some(hour);}
        }
        // Les zones restent tenues par leurs occupants, exprimées par rapport au nouveau contrôleur de la province.
        for z in list{let c=holder_of(self,&z);if c==holder{self.zone_control.remove(&z);}else{self.zone_control.insert(z,c);}}
        Some((province,holder))
    }

    // ---- Ordres ------------------------------------------------------------------------
    /// Itinéraire le plus court en nombre de zones, à travers les zones contrôlées par `country`.
    /// La zone d'arrivée, reconnue par `goal`, peut avoir n'importe quel contrôleur.
    fn path(&self,control:&Controllers,country:&str,from:u32,goal:&dyn Fn(u32)->bool)->Option<Vec<u32>>{
        if goal(from){return Some(vec![]);}
        let mut previous=HashMap::<u32,u32>::new();let mut queue=VecDeque::from([from]);let mut seen=HashSet::from([from]);
        while let Some(zone)=queue.pop_front(){
            for &next in self.neighbors(zone){
                if !seen.insert(next){continue;}
                if goal(next){
                    let mut route=vec![next];let mut current=zone;
                    while current!=from{route.push(current);current=previous[&current];}
                    route.reverse();return Some(route);
                }
                if control.get(&next).is_some_and(|c|c==country){previous.insert(next,zone);queue.push_back(next);}
            }
        }
        None
    }

    /// Ordre terrestre vers une zone : déplacement si elle est contrôlée par le pays de la division,
    /// sinon attaque depuis une zone voisine (la division s'y rend d'abord).
    pub(crate) fn order_division(&mut self,control:&Controllers,index:usize,target:u32)->Result<&'static str,&'static str>{
        let (country,from)={let g=&self.groups[index];(g.country.clone(),g.zone_id)};
        let owner=control.get(&target).cloned().ok_or("Zone inconnue.")?;
        let (route,attack,message)=if owner==country{
            let route=self.path(control,&country,from,&|z|z==target).ok_or("Aucun itinéraire terrestre à travers votre territoire jusqu’à cette zone.")?;
            (route,None,"Déplacement enregistré : la division traverse les zones contrôlées une à une.")
        }else{
            if !self.fighting(&country,&owner){return Err("Cette zone est contrôlée par un pays avec lequel vous n’êtes pas en guerre.");}
            let route=self.path(control,&country,from,&|z|control.get(&z).is_some_and(|c|*c==country)&&self.adjacent(z,target)).ok_or("Aucune zone contrôlée ne touche cette cible : l’attaque terrestre est impossible.")?;
            (route,Some(target),"Attaque enregistrée : la division attaque depuis une zone voisine.")
        };
        let (destination,province)=(self.anchor(target),self.province_of(target));
        let g=&mut self.groups[index];
        g.progress=0.;g.attack_zone=attack;g.destination_zone=Some(target);g.destination_region=Some(province);g.destination=destination;g.attack_target=None;g.ai_plan=None;
        g.status=if !route.is_empty(){"moving"}else if attack.is_some(){"attacking"}else{"ready"}.into();
        g.route=route;
        if g.status=="ready"{g.destination=None;g.destination_region=None;g.destination_zone=None;}
        Ok(message)
    }
    pub(crate) fn clear_division_order(&mut self,index:usize){
        let g=&mut self.groups[index];g.route.clear();g.attack_zone=None;g.progress=0.;g.destination=None;g.destination_region=None;g.destination_zone=None;
        if g.status!="destroyed"&&g.status!="training"{g.status="ready".into();}
    }

    /// Capitale d'un pays (position, province) : la capitale nationale si le pays la tient encore,
    /// sinon sa plus grande ville non occupée. Les divisions recrutées s'y forment.
    pub(crate) fn capital(&self,n:&Nation,code:&str)->Option<(Point,u32)>{
        let held=|region:u32|n.controls.iter().find(|c|c.region_id==region).is_none_or(|c|c.owner==code);
        let official=self.atlas_cities["features"].as_array().into_iter().flatten()
            .find(|f|f["properties"]["ADM0_A3"].as_str()==Some(code)&&f["properties"]["FEATURECLA"].as_str()==Some("Admin-0 capital"));
        if let Some(f)=official{
            let region=f["properties"]["REGION_ID"].as_u64().unwrap_or(0) as u32;
            if let (Some(x),Some(y))=(f["geometry"]["coordinates"][0].as_f64(),f["geometry"]["coordinates"][1].as_f64()){if region==0||held(region){return Some(([x,y],region));}}
        }
        self.cities.iter().filter(|c|c.country==code&&c.controlled_by.is_none()&&held(c.region_id)).max_by(|a,b|a.population.total_cmp(&b.population)).map(|c|(c.position,c.region_id))
    }

    /// Capitale nationale tombée : la province de la capitale officielle n'est plus tenue par le pays.
    pub(crate) fn capital_lost(&self,n:&Nation,code:&str)->bool{
        self.atlas_cities["features"].as_array().into_iter().flatten()
            .find(|f|f["properties"]["ADM0_A3"].as_str()==Some(code)&&f["properties"]["FEATURECLA"].as_str()==Some("Admin-0 capital"))
            .and_then(|f|f["properties"]["REGION_ID"].as_u64()).filter(|r|*r>0)
            .is_some_and(|r|n.controls.iter().find(|c|c.region_id==r as u32).is_some_and(|c|c.owner!=code))
    }

    /// Place les nouvelles divisions dans une zone, puis (une fois par jour) découpe les formations trop grandes
    /// et fusionne les petits restes, afin de garder des divisions d'environ 10 000 hommes.
    pub(crate) fn organize_divisions(&mut self,n:&Nation,hour:u64){
        for i in 0..self.groups.len(){
            let g=&self.groups[i];
            if !is_ground(&g.branch)||g.status=="destroyed"||self.zone_index.contains_key(&g.zone_id){continue;}
            // Province où la division a été formée (capitale pour un recrutement), à défaut celle de sa base ;
            // dans cette province, la zone la plus proche de son point de formation.
            let province=Some(g.region_id).filter(|r|self.province_zones.contains_key(r)).or(self.bases.iter().find(|b|b.id==g.base_id).map(|b|b.region_id).filter(|r|self.province_zones.contains_key(r)));
            let nearest=|list:&[u32]|list.iter().copied().min_by(|a,b|{let d=|z:u32|self.anchor(z).map(|p|distance(p,g.position)).unwrap_or(f64::MAX);d(*a).total_cmp(&d(*b)).then(a.cmp(b))});
            let zone=province.and_then(|p|self.province_zones.get(&p).and_then(|list|nearest(list))).or_else(||self.zones.iter().min_by(|a,b|distance(a.center,g.position).total_cmp(&distance(b.center,g.position))).map(|z|z.id));
            let Some(zone)=zone else{continue;};
            self.place(i,zone);let g=&mut self.groups[i];g.route.clear();g.progress=0.;
        }
        if hour%24!=0{return;}
        // Armées sans aucune division en vie : dissoutes.
        let living:HashSet<u64>=self.groups.iter().filter(|g|g.status!="destroyed").filter_map(|g|g.army).collect();
        self.armies.retain(|a|living.contains(&a.id));
        let busy:HashSet<u64>=self.missions.iter().filter(|m|m.status=="pending").flat_map(|m|[m.group,if m.target_kind=="group"{m.target_id}else{0}]).chain(n.counterpowers.revolts.iter().filter_map(|r|r.group)).chain(self.garrison_held()).collect();
        // Découpage : une formation trop grande devient plusieurs divisions dans la même zone et la même armée.
        let mut i=0;
        while i<self.groups.len(){
            let g=&self.groups[i];
            if !is_ground(&g.branch)||g.status=="destroyed"||g.status=="at_sea"||g.personnel<=DIVISION_SIZE*1.15||busy.contains(&g.id){i+=1;continue;}
            let parts=(g.personnel/DIVISION_SIZE).round().max(2.) as usize;
            if self.groups.len()+parts-1>MAX_GROUPS{i+=1;continue;}
            let original=self.groups[i].clone();let fraction=1./parts as f64;
            {let g=&mut self.groups[i];g.personnel*=fraction;g.nominal*=fraction;g.equipment*=fraction;}
            for _ in 1..parts{
                let mut unit=original.clone();unit.id=self.id();let ordinal=self.groups.iter().filter(|v|v.country==unit.country&&v.branch==unit.branch).count()+1;unit.name=division_name(&unit.branch,ordinal);
                unit.personnel=original.personnel*fraction;unit.nominal=original.nominal*fraction;unit.equipment=original.equipment*fraction;
                unit.route.clear();unit.attack_zone=None;unit.progress=0.;unit.destination=None;unit.destination_region=None;unit.destination_zone=None;unit.attack_target=None;unit.ai_plan=None;unit.movement_history.clear();
                unit.automatic=unit.army.is_none();
                if unit.ready_hour<=hour{unit.status="ready".into();}
                self.groups.push(unit);
            }
            i+=1;
        }
        // Fusion : un petit reste au repos rejoint une division incomplète du même pays, du même type et de la même armée,
        // de préférence dans la même zone.
        let idle=|g:&Group|is_ground(&g.branch)&&g.status!="destroyed"&&g.status!="at_sea"&&g.ready_hour<=hour&&g.route.is_empty()&&g.attack_zone.is_none()&&!busy.contains(&g.id);
        let mut small:Vec<usize>=self.groups.iter().enumerate().filter(|(_,g)|idle(g)&&g.personnel>0.&&g.personnel<5_000.).map(|(i,_)|i).collect();
        small.sort_by(|a,b|self.groups[*a].personnel.total_cmp(&self.groups[*b].personnel));
        let mut absorbed=HashMap::<u64,u64>::new();
        for i in small{
            let g=self.groups[i].clone();if absorbed.contains_key(&g.id){continue;}
            let receiver=self.groups.iter().enumerate().filter(|(j,v)|*j!=i&&idle(v)&&!absorbed.contains_key(&v.id)&&v.country==g.country&&v.branch==g.branch&&v.army==g.army&&v.personnel+g.personnel<=DIVISION_SIZE*1.1&&(v.zone_id==g.zone_id||g.personnel<2_000.))
                .min_by(|(_,a),(_,b)|{let key=|v:&Group|(v.zone_id!=g.zone_id,distance(v.position,g.position));let (x,y)=(key(a),key(b));x.0.cmp(&y.0).then(x.1.total_cmp(&y.1))}).map(|(j,_)|j);
            let Some(j)=receiver else{continue;};
            let v=&mut self.groups[j];let combined=v.personnel+g.personnel;
            v.organization=((v.organization*v.personnel+g.organization*g.personnel)/combined).clamp(0.,1.);
            v.personnel=combined;v.nominal+=g.nominal;v.equipment+=g.equipment;absorbed.insert(g.id,v.id);
        }
        if !absorbed.is_empty(){self.groups.retain(|g|!absorbed.contains_key(&g.id));for id in absorbed.keys(){self.force_plan.garrisons.remove(id);}}
    }

    /// Avance d'une heure une division : suit son itinéraire zone par zone, ou recalcule l'ordre lorsqu'un
    /// autre système (traité, révolte, alliance) a changé sa province de destination.
    pub(crate) fn advance_division(&mut self,control:&Controllers,index:usize,hour:u64){
        let g=&self.groups[index];
        if g.status=="destroyed"||g.ready_hour>hour{return;}
        // En mer ou à l'assaut d'une plage : le débarquement conduit la division.
        if g.status=="at_sea"||self.landing_phase(g.id)==Some("assault"){return;}
        let ordered=!g.route.is_empty()||g.attack_zone.is_some();
        // But de la division : sa zone de destination, ou la zone principale d'une province fixée par un autre système.
        let goal=match (g.destination_region,g.destination_zone){
            (None,_)=>None,
            (Some(p),Some(z)) if self.province_of(z)==p=>Some(z),
            (Some(p),_) if g.region_id==p&&!ordered=>None,
            (Some(p),_)=>self.main_zone(p),
        };
        match goal{
            None=>{if ordered||g.destination_region.is_some(){self.clear_division_order(index);}}
            Some(goal)=>{
                let consistent=if g.attack_zone.is_some(){g.attack_zone==Some(goal)}else{g.route.last()==Some(&goal)||(g.route.is_empty()&&g.zone_id==goal)};
                if !consistent&&self.order_division(control,index,goal).is_err(){
                    // Sans itinéraire terrestre (île, territoire coupé) : transfert stratégique direct vers une zone contrôlée.
                    if control.get(&goal).is_some_and(|c|*c==self.groups[index].country){self.place(index,goal);}
                    self.clear_division_order(index);
                }
            }
        }
        let g=&self.groups[index];let country=g.country.clone();
        if let Some(&next)=g.route.first(){
            if control.get(&next)!=Some(&country){
                // Le territoire a changé de mains en chemin : nouvel itinéraire vers la même destination.
                let goal=g.destination_zone;
                if goal.is_none_or(|goal|self.order_division(control,index,goal).is_err()){self.clear_division_order(index);}
                return;
            }
            let from=self.anchor(g.zone_id).unwrap_or(g.position);let to=self.anchor(next).unwrap_or(from);
            let step=speed(&g.branch)/distance(from,to).max(1.);
            {let g=&mut self.groups[index];g.progress+=step;g.status="moving".into();}
            if self.groups[index].progress>=1.{self.place(index,next);let g=&mut self.groups[index];g.route.remove(0);g.progress=0.;}
        }
        let g=&self.groups[index];
        let here=self.anchor(g.zone_id).unwrap_or(g.position);
        let position=if let Some(&next)=g.route.first(){lerp(here,self.anchor(next).unwrap_or(here),g.progress)}
            else if let Some(target)=g.attack_zone{lerp(here,self.anchor(target).unwrap_or(here),0.22)}else{here};
        let arrived=g.route.is_empty()&&g.attack_zone.is_none()&&g.destination_zone.is_some_and(|d|d==g.zone_id);
        let attacking=g.route.is_empty()&&g.attack_zone.is_some();
        let g=&mut self.groups[index];g.position=position;
        if attacking{g.status="attacking".into();}
        if arrived{g.destination=None;g.destination_region=None;g.destination_zone=None;g.status="ready".into();}
        if g.status=="moving"&&g.route.is_empty()&&g.attack_zone.is_none(){g.status="ready".into();}
    }

    // ---- Combats ---------------------------------------------------------------------
    /// Combats de zone : chaque zone attaquée oppose ses attaquants (depuis les zones voisines) à ses défenseurs.
    /// Pertes et organisation dépendent du rapport de forces ; un défenseur épuisé recule vers une zone amie
    /// voisine ou se rend s'il est encerclé ; une zone vide tombe. Renvoie les divisions engagées pendant l'heure.
    pub(crate) fn province_battles(&mut self,n:&mut Nation,e:&mut Economy,control:&Controllers,hour:u64)->HashSet<usize>{
        let mut engaged=HashSet::new();
        let mut targets=BTreeMap::<u32,Vec<usize>>::new();
        let mut invalid=vec![];
        for (i,g) in self.groups.iter().enumerate(){
            if !alive(g,hour)||!g.route.is_empty(){continue;}
            let Some(t)=g.attack_zone else{continue;};
            let valid=(self.adjacent(g.zone_id,t)||self.beach_assault(g.id,t))&&control.get(&t).is_some_and(|owner|self.fighting(&g.country,owner))&&g.personnel>=1.;
            if valid{targets.entry(t).or_default().push(i);}else{invalid.push(i);}
        }
        for i in invalid{self.clear_division_order(i);}
        let mut taken:HashSet<u32>=HashSet::new();
        for (t,attackers) in targets{
            if taken.contains(&t){continue;}
            let Some(owner)=control.get(&t).cloned()else{continue;};
            // Pays principal de l'assaut : celui qui engage le plus d'hommes.
            let mut by_country=HashMap::<String,f64>::new();for &i in &attackers{*by_country.entry(self.groups[i].country.clone()).or_default()+=self.groups[i].personnel;}
            let mut ranking:Vec<_>=by_country.into_iter().collect();ranking.sort_by(|a,b|b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            let attacker=ranking[0].0.clone();
            let Some(cid)=self.campaigns.iter().find(|c|c.active&&((c.a==attacker&&c.b==owner)||(c.b==attacker&&c.a==owner))).map(|c|c.id)else{continue;};
            let attacker_countries:HashSet<String>=attackers.iter().map(|&i|self.groups[i].country.clone()).collect();
            let defenders:Vec<usize>=self.groups.iter().enumerate().filter(|(_,g)|alive(g,hour)&&g.zone_id==t&&g.personnel>=1.&&attacker_countries.iter().any(|a|self.fighting(a,&g.country))).map(|(i,_)|i).collect();
            let anchor=self.anchor(t).unwrap_or(self.groups[attackers[0]].position);
            let province=self.province_of(t);
            let name=self.zone_name(t);
            // Milice locale : sur son propre sol, chaque zone attaquée se défend aussi avec ses habitants armés.
            let home=owner==self.legal_owner(n,province);
            if home&&!self.militia.contains_key(&t){let s=self.militia_strength(province);self.militia.insert(t,[s,s]);}
            let militia=if home{self.militia.get(&t).filter(|m|militia_holds(m)).map(|m|m[0]).unwrap_or(0.)}else{0.};
            // Bataille enregistrée pour les rapports et la carte.
            let battle=match self.battles.iter().position(|b|b.status=="active"&&b.campaign==cid&&b.attacker==attacker&&b.zone_id==t){Some(i)=>i,None=>{
                if self.battles.len()>=BATTLE_LIMIT{if let Some(i)=self.battles.iter().position(|b|b.status!="active"){self.battles.remove(i);}else{continue;}}
                let city=self.cities.iter().filter(|c|c.region_id==province).max_by(|a,b|a.population.total_cmp(&b.population)).map(|c|c.id).unwrap_or(0);
                let id=self.id();self.battles.push(crate::city_battles::Battle{id,campaign:cid,city,region_id:province,zone_id:t,name:name.clone(),position:anchor,attacker:attacker.clone(),defender:owner.clone(),started_hour:hour,updated_hour:hour,ended_hour:None,status:"active".into(),attackers:0.,defenders:0.,losses_a:0.,losses_b:0.,civilians:0.,siege_hours:0.,pressure_ratio:0.,capture_hours:None,defense:1.});
                self.mark_first_action(cid,anchor);
                self.battles.len()-1
            }};
            let people=|list:&[usize],ops:&Operations|list.iter().map(|&i|ops.groups[i].personnel).sum::<f64>();
            let power=|list:&[usize],ops:&Operations,n:&Nation,e:&Economy|list.iter().map(|&i|organized(ops.battle_power(&ops.groups[i],n,e),ops.groups[i].organization)).sum::<f64>();
            let a_people=people(&attackers,self);let d_people=people(&defenders,self)+militia;
            // Assaut depuis la mer : une partie de la puissance se perd sur la plage.
            let beach=attackers.iter().filter(|&&i|self.beach_assault(self.groups[i].id,t)).map(|&i|organized(self.battle_power(&self.groups[i],n,e),self.groups[i].organization)).sum::<f64>();
            let pa=(power(&attackers,self,&*n,&*e)-beach*(1.-crate::landings::BEACH_FACTOR)).max(1.);let pd=(power(&defenders,self,&*n,&*e)+militia*MILITIA_POWER)*DEFENSE_BONUS;
            engaged.extend(attackers.iter().copied());engaged.extend(defenders.iter().copied());
            {let b=&mut self.battles[battle];b.attackers=a_people;b.defenders=d_people;b.updated_hour=hour;b.pressure_ratio=pa/pd.max(1.);}
            if !defenders.is_empty()||militia>0.{
                let pd=pd.max(1.);let total=pa+pd;
                let attack_loss=(a_people*ATTACK_LOSS_RATE*pd/total*(pd/pa).sqrt().clamp(0.7,3.)).min(a_people);
                // Défense écrasée (au-delà de 8 contre 1) : pertes et désorganisation multipliées, jusqu'à ×12.
                // Une poignée de défenseurs ne retient plus une armée entière pendant des jours.
                let crush=(pa/pd/OVERWHELM_RATIO).clamp(1.,12.);
                let defense_loss=(d_people*DEFENSE_LOSS_RATE*pa/total*(pa/pd).sqrt().clamp(0.5,3.)*crush).min(d_people);
                let attack_shock=ATTACK_SHOCK*pd/total*(pd/pa).sqrt().clamp(0.5,2.);
                let defense_shock=DEFENSE_SHOCK*pa/total*(pa/pd).sqrt().clamp(0.5,1.6)*crush;
                let mut losses=HashMap::<String,f64>::new();
                for (list,loss,shock,side_people) in [(&attackers,attack_loss,attack_shock,a_people),(&defenders,defense_loss,defense_shock,d_people)]{
                    for &i in list.iter(){
                        let g=&mut self.groups[i];let share=loss*g.personnel/side_people.max(1.);
                        let material=if g.personnel-share<1.{g.equipment}else{g.equipment*share/g.personnel.max(1.)};
                        g.personnel=(g.personnel-share).max(0.);g.equipment=(g.equipment-material).max(0.);g.organization=(g.organization-shock).max(0.);
                        if g.status!="attacking"{g.status="defending".into();}
                        let (country,branch)=(g.country.clone(),g.branch.clone());
                        *losses.entry(country.clone()).or_default()+=share;self.material_loss(cid,&country,&branch,material);
                    }
                }
                // Part des pertes défensives subie par la milice.
                if militia>0.{let dead=(defense_loss*militia/d_people.max(1.)).min(militia);if let Some(m)=self.militia.get_mut(&t){m[0]=(m[0]-dead).max(0.);}*losses.entry(owner.clone()).or_default()+=dead;}
                for (country,dead) in losses{self.casualties(n,e,&country,dead,false);if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==cid){if c.a==country{c.losses_a+=dead;}else if c.b==country{c.losses_b+=dead;}}}
                {let b=&mut self.battles[battle];b.losses_a+=attack_loss;b.losses_b+=defense_loss;}
                // Tenue de la défense : organisation au-dessus du seuil de repli (0,1), milice au-dessus de sa rupture (25 %).
                {
                    let mut weight=0.;let mut held=0.;
                    for &i in &defenders{let g=&self.groups[i];weight+=g.personnel;held+=g.personnel*((g.organization-0.1)/0.9).clamp(0.,1.);}
                    if let Some(m)=self.militia.get(&t).filter(|_|militia>0.){weight+=m[0];held+=m[0]*((m[0]/m[1].max(1.)-0.25)/0.75).clamp(0.,1.);}
                    self.battles[battle].defense=if weight>0.{held/weight}else{0.};
                }
                // Combats dans une province peuplée : pertes civiles limitées à sa ville principale, réparties entre ses zones.
                let zones=self.province_zones.get(&province).map(Vec::len).unwrap_or(1).max(1) as f64;
                let intensity=((a_people+d_people)/30_000.).sqrt().clamp(0.5,3.);
                let available=if owner==e.profile.code{n.demography.population-self.personnel(&owner)-n.military.reserves-1.}else{n.relations.iter().find(|r|r.code==owner).map(|r|r.population-self.personnel(&r.code)-1.).unwrap_or(0.)};
                let dead=if let Some(city)=self.cities.iter_mut().filter(|c|c.region_id==province).max_by(|a,b|a.population.total_cmp(&b.population)){let dead=(city.population*GROUND_CIVILIAN_RATE*intensity/24./zones).min(available.max(0.)).min(city.population);city.population-=dead;city.damage=(city.damage+0.3*intensity/24./zones).min(100.);dead}else{0.};
                if dead>0.{self.casualties(n,e,&owner,dead,true);self.battles[battle].civilians+=dead;if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==cid){c.civilians+=dead;if c.a==owner{c.war_data.civilians_a+=dead;}else{c.war_data.civilians_b+=dead;}}}
                // Défenseurs épuisés : repli vers une zone amie voisine, ou reddition s'ils sont encerclés.
                for &i in &defenders{
                    let g=self.groups[i].clone();if g.organization>=0.1&&g.personnel>=1.{continue;}
                    let retreat=self.neighbors(t).iter().copied().filter(|z|control.get(z).is_some_and(|c|*c==g.country)&&!taken.contains(z)).max_by_key(|z|(self.groups.iter().filter(|v|v.country==g.country&&v.zone_id==*z&&v.status!="destroyed").count(),std::cmp::Reverse(*z)));
                    match retreat{
                        Some(z)=>{
                            // Repli sous le feu : une partie de la division est tuée ou capturée, son matériel lourd abandonné.
                            let lost=g.personnel*RETREAT_LOSS;
                            {let v=&mut self.groups[i];v.personnel-=lost;v.equipment*=1.-RETREAT_LOSS*1.5;}
                            self.material_loss(cid,&g.country,&g.branch,g.equipment*RETREAT_LOSS*1.5);
                            self.casualties(n,e,&g.country,lost,false);
                            if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==cid){if c.a==g.country{c.losses_a+=lost;}else if c.b==g.country{c.losses_b+=lost;}}
                            {let b=&mut self.battles[battle];b.losses_b+=lost;}
                            self.place(i,z);let v=&mut self.groups[i];v.route.clear();v.attack_zone=None;v.progress=0.;v.destination=None;v.destination_region=None;v.destination_zone=None;v.status="recovering".into();}
                        None=>{self.material_loss(cid,&g.country,&g.branch,g.equipment);
                            if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==cid){if c.a==g.country{c.losses_a+=g.personnel;}else if c.b==g.country{c.losses_b+=g.personnel;}}
                            let v=&mut self.groups[i];v.personnel=0.;v.equipment=0.;v.status="destroyed".into();v.route.clear();v.attack_zone=None;v.destination=None;v.destination_region=None;v.destination_zone=None;
                            self.report(hour,Some(cid),&g.country,format!("{} est encerclée dans {name} et se rend : {:.0} soldats faits prisonniers.",g.name,g.personnel));}
                    }
                }
                // Attaquants épuisés : l'offensive s'arrête, ils restent dans leur zone.
                for &i in &attackers{if self.groups[i].organization<0.15||self.groups[i].personnel<1.{self.clear_division_order(i);if self.groups[i].personnel<1.{self.groups[i].status="destroyed".into();}else{self.groups[i].status="recovering".into();}}}
            }
            for &i in defenders.iter().chain(attackers.iter()){if self.groups[i].personnel<1.&&self.groups[i].status!="destroyed"{let g=&mut self.groups[i];g.status="destroyed".into();g.equipment=0.;g.route.clear();g.attack_zone=None;g.destination=None;g.destination_region=None;g.destination_zone=None;}}
            let holding=self.groups.iter().any(|g|alive(g,hour)&&g.zone_id==t&&g.personnel>=1.&&attacker_countries.iter().any(|a|self.fighting(a,&g.country)))
                ||(home&&self.militia.get(&t).is_some_and(militia_holds));
            let pressing:Vec<usize>=attackers.iter().copied().filter(|&i|self.groups[i].status!="destroyed"&&self.groups[i].attack_zone==Some(t)).collect();
            if pressing.is_empty(){let b=&mut self.battles[battle];b.status="withdrawn".into();b.ended_hour=Some(hour);b.capture_hours=None;continue;}
            if holding{let b=&mut self.battles[battle];b.siege_hours=0.;b.capture_hours=None;continue;}
            let capture=if self.battles[battle].losses_b>0.{CAPTURE_ROUTED}else{CAPTURE_UNDEFENDED};
            {let b=&mut self.battles[battle];b.capture_hours=Some(capture);b.siege_hours=(b.siege_hours+24./capture).min(24.);}
            if self.battles[battle].siege_hours<24.{continue;}
            // Zone prise : libérée si elle revient légalement à l'attaquant ou à un pays avec lequel il n'est pas en guerre.
            let legal=self.legal_owner(n,province);
            let winner=if legal==attacker||!self.fighting(&attacker,&legal){legal.clone()}else{attacker.clone()};
            let flipped=self.capture_zone(n,cid,t,&winner,hour);
            self.militia.remove(&t);
            for &i in &pressing{self.place(i,t);let v=&mut self.groups[i];v.route.clear();v.attack_zone=None;v.progress=0.;v.destination=None;v.destination_region=None;v.destination_zone=None;v.status="ready".into();v.stationed_since=Some(hour);}
            taken.insert(t);
            {let b=&mut self.battles[battle];b.status="captured".into();b.ended_hour=Some(hour);}
            if let Some((province,holder))=flipped{
                let province_name=self.region_index.get(&province).map(|&i|self.region_weights[i].name.clone()).unwrap_or_else(||format!("Province #{province}"));
                self.report(hour,Some(cid),&attacker,format!("{province_name} {} par {holder} : la majorité de ses zones est tenue. Le front avance.",if holder==legal{"libérée"}else{"occupée"}));
            }
        }
        // Les batailles dont plus personne n'attaque la zone sont closes.
        for b in self.battles.iter_mut().filter(|b|b.status=="active"&&b.updated_hour<hour){b.status="withdrawn".into();b.ended_hour=Some(hour);}
        // Milices hors combat : elles se reconstituent (pleines en deux mois environ) ; celles des zones perdues disparaissent.
        let fought:HashSet<u32>=self.battles.iter().filter(|b|b.status=="active"&&b.updated_hour==hour).map(|b|b.zone_id).collect();
        let lost:Vec<u32>=self.militia.keys().copied().filter(|z|control.get(z).is_none_or(|c|*c!=self.legal_owner(n,self.province_of(*z)))).collect();
        for z in lost{self.militia.remove(&z);}
        for (z,m) in self.militia.iter_mut(){if !fought.contains(z){m[0]=(m[0]+m[1]*0.0007).min(m[1]);}}
        engaged
    }

    /// Effectif de la milice d'une zone : quelques centaines d'hommes à la campagne, jusqu'à 6 000 dans une grande ville.
    fn militia_strength(&self,province:u32)->f64{
        let urban=self.cities.iter().filter(|c|c.region_id==province).map(|c|c.population).sum::<f64>();
        let zones=self.province_zones.get(&province).map(Vec::len).unwrap_or(1).max(1) as f64;
        (MILITIA_BASE+urban/zones*MILITIA_PER_RESIDENT).min(MILITIA_MAX)
    }

    /// Usure de l'avance : chaque heure, les divisions qui avancent ou attaquent en territoire ennemi
    /// (ravitaillement étiré, embuscades) perdent une petite part de leurs hommes, comptée dans les pertes de la guerre.
    pub(crate) fn advance_attrition(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        let mut losses=HashMap::<(u64,String),f64>::new();
        for i in 0..self.groups.len(){
            let g=&self.groups[i];if !alive(g,hour)||g.zone_id==0||(g.route.is_empty()&&g.attack_zone.is_none()){continue;}
            let legal=self.legal_owner(n,self.province_of(g.zone_id));
            if legal==g.country||!self.fighting(&g.country,&legal){continue;}
            let Some(cid)=self.campaigns.iter().find(|c|c.active&&((c.a==g.country&&c.b==legal)||(c.b==g.country&&c.a==legal))).map(|c|c.id)else{continue;};
            let dead=g.personnel*ADVANCE_ATTRITION;
            let country=g.country.clone();
            let g=&mut self.groups[i];g.personnel-=dead;g.equipment*=1.-ADVANCE_ATTRITION;
            *losses.entry((cid,country)).or_default()+=dead;
        }
        for ((cid,country),dead) in losses{
            self.casualties(n,e,&country,dead,false);
            if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==cid){if c.a==country{c.losses_a+=dead;}else if c.b==country{c.losses_b+=dead;}}
        }
    }

    /// Récupération de l'organisation hors combat : complète en deux jours au repos, plus lente en marche.
    pub(crate) fn recover_divisions(&mut self,engaged:&HashSet<usize>,hour:u64){
        for (i,g) in self.groups.iter_mut().enumerate(){
            if !alive(g,hour)||engaged.contains(&i){continue;}
            g.organization=(g.organization+if g.route.is_empty(){0.02}else{0.008}).min(1.);
            if g.status=="defending"||(g.status=="recovering"&&g.organization>=0.6){g.status=if g.route.is_empty(){if g.attack_zone.is_some(){"attacking"}else{"ready"}}else{"moving"}.into();}
        }
    }

    /// Provinces du front de chaque guerre : celles qui contiennent une zone touchant une zone de l'autre camp.
    pub(crate) fn update_fronts(&mut self,control:&Controllers){
        let campaigns:Vec<(usize,String,String)>=self.campaigns.iter().enumerate().filter(|(_,c)|c.active).map(|(i,c)|(i,c.a.clone(),c.b.clone())).collect();
        for (i,a,b) in campaigns{
            let mut front=HashSet::new();
            for z in self.zones.iter(){
                let Some(cz)=control.get(&z.id)else{continue;};
                let other=if *cz==a{&b}else if *cz==b{&a}else{continue;};
                if z.neighbors.iter().any(|v|control.get(v)==Some(other)){front.insert(z.province);}
            }
            let mut front:Vec<u32>=front.into_iter().collect();front.sort_unstable();self.campaigns[i].front_regions=front;
        }
    }

    /// Puissance terrestre utilisable de chaque division (0 pour les autres forces).
    pub(crate) fn ground_power(&self,n:&Nation,e:&Economy,hour:u64)->Vec<f64>{
        self.groups.iter().map(|g|if alive(g,hour){organized(self.battle_power(g,n,e),g.organization)}else{0.}).collect()
    }

    /// IA des fronts, toutes les six heures, pour chaque pays en guerre et ses divisions automatiques hors armée :
    /// répartit les divisions sur les zones du front selon la menace, puis attaque là où elle a l'avantage.
    pub(crate) fn division_ai(&mut self,n:&Nation,e:&Economy,control:&Controllers,hour:u64){
        if hour%6!=0{return;}
        let mut enemies=BTreeMap::<String,HashSet<String>>::new();
        for c in self.campaigns.iter().filter(|c|c.active){enemies.entry(c.a.clone()).or_default().insert(c.b.clone());enemies.entry(c.b.clone()).or_default().insert(c.a.clone());}
        if enemies.is_empty(){return;}
        let power=self.ground_power(n,e,hour);
        let mut present=HashMap::<u32,Vec<usize>>::new();
        for (i,g) in self.groups.iter().enumerate(){if power[i]>0.{present.entry(g.zone_id).or_default().push(i);}}
        let zones:Vec<u32>=self.zones.iter().map(|z|z.id).collect();
        for (country,foes) in enemies{
            let hostile=|z:u32|control.get(&z).is_some_and(|c|foes.contains(c));
            let front:Vec<u32>=zones.iter().copied().filter(|z|control.get(z)==Some(&country)&&self.neighbors(*z).iter().any(|t|hostile(*t))).collect();
            if front.is_empty(){continue;}
            // Puissance ennemie par zone, figée pour ce passage : aucune référence à `self` ne survit aux ordres.
            let enemy_at:HashMap<u32,f64>=present.iter().map(|(&z,list)|(z,list.iter().filter(|&&i|foes.contains(&self.groups[i].country)).map(|&i|power[i]).sum::<f64>())).collect();
            let enemy_power=|t:u32|enemy_at.get(&t).copied().unwrap_or(0.);
            let threat:HashMap<u32,f64>=front.iter().map(|&f|(f,1.+self.neighbors(f).iter().filter(|t|hostile(**t)).map(|&t|enemy_power(t)/DIVISION_SIZE).sum::<f64>())).collect();
            let mine:Vec<usize>=self.groups.iter().enumerate().filter(|(i,g)|g.country==country&&g.automatic&&g.army.is_none()&&power[*i]>0.&&g.personnel>=500.).map(|(i,_)|i).collect();
            if mine.is_empty(){continue;}
            // Répartition : chaque zone du front reçoit une part des divisions proportionnelle à la menace.
            let total_threat=threat.values().sum::<f64>().max(1.);
            let mut ranked=front.clone();ranked.sort_by(|a,b|threat[b].total_cmp(&threat[a]).then(a.cmp(b)));
            let mut desired=HashMap::<u32,f64>::new();
            for (rank,&f) in ranked.iter().enumerate(){desired.insert(f,if mine.len()>=front.len(){(mine.len() as f64*threat[&f]/total_threat).max(1.)}else if rank<mine.len(){1.}else{0.});}
            let front_set:HashSet<u32>=front.iter().copied().collect();
            let mut assigned=HashMap::<u32,f64>::new();
            for &i in &mine{
                let g=&self.groups[i];
                // Une division qui attaque reste comptée dans sa zone de départ.
                let place=if g.route.is_empty()||g.attack_zone.is_some(){Some(g.zone_id)}else{g.destination_zone};
                if let Some(z)=place.filter(|z|front_set.contains(z)){*assigned.entry(z).or_default()+=1.;}
            }
            let idle:Vec<usize>=mine.iter().copied().filter(|&i|{let g=&self.groups[i];g.route.is_empty()&&g.attack_zone.is_none()&&!front_set.contains(&g.zone_id)}).collect();
            for i in idle{
                let position=self.groups[i].position;
                let Some(&f)=front.iter().max_by(|a,b|{let score=|f:u32|{let gap=desired[&f]-assigned.get(&f).copied().unwrap_or(0.);gap-self.anchor(f).map(|p|distance(p,position)/3000.).unwrap_or(0.)};score(**a).total_cmp(&score(**b)).then(b.cmp(a))})else{continue;};
                if self.order_division(control,i,f).is_ok(){*assigned.entry(f).or_default()+=1.;}
            }
            // Attaques depuis chaque zone du front.
            for &f in &front{
                let mut available:Vec<usize>=present.get(&f).map(|list|list.iter().copied().filter(|&i|{let g=&self.groups[i];g.country==country&&g.automatic&&g.army.is_none()&&g.route.is_empty()&&g.attack_zone.is_none()&&g.organization>=0.6}).collect()).unwrap_or_default();
                if available.is_empty(){continue;}
                available.sort_by(|a,b|power[*b].total_cmp(&power[*a]).then(a.cmp(b)));
                let mut targets:Vec<u32>=self.neighbors(f).iter().copied().filter(|t|hostile(*t)).collect();targets.sort_unstable();
                // Zones vides : une division suffit pour les prendre.
                for &t in targets.iter().filter(|t|enemy_power(**t)<=0.){
                    if available.len()<=1&&targets.iter().any(|x|enemy_power(*x)>0.){break;}
                    let Some(i)=available.pop()else{break;};let _=self.order_division(control,i,t);
                }
                if available.is_empty(){continue;}
                let own=available.iter().map(|&i|power[i]).sum::<f64>();
                let best=targets.iter().copied().filter(|t|enemy_power(*t)>0.).map(|t|(t,own/(enemy_power(t)*DEFENSE_BONUS))).max_by(|a,b|a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
                if let Some((t,ratio))=best{if ratio>=AI_ATTACK_RATIO{for i in available{let _=self.order_division(control,i,t);}}}
            }
        }
    }

    /// Armées des pays IA, toutes les six heures : une armée par ennemi touché par la terre, affectée à sa frontière.
    /// Les divisions se partagent entre les fronts selon leur longueur et les divisions ennemies qui les bordent ;
    /// un quart reste en réserve (IA des fronts). À la paix, ou sans frontière commune, l'armée est dissoute.
    /// Une fois affectées, les armées IA suivent les mêmes règles que celles du joueur (`army_ai`) : offensive en guerre.
    pub(crate) fn ai_armies(&mut self,n:&Nation,e:&Economy,control:&Controllers,player:&str,hour:u64){
        if hour%6!=0{return;}
        let mut enemies=BTreeMap::<String,Vec<String>>::new();
        for c in self.campaigns.iter().filter(|c|c.active){enemies.entry(c.a.clone()).or_default().push(c.b.clone());enemies.entry(c.b.clone()).or_default().push(c.a.clone());}
        for list in enemies.values_mut(){list.sort();list.dedup();}
        // Fronts terrestres de chaque pays IA en guerre.
        let fronts:BTreeMap<String,Vec<(String,Vec<u32>)>>=enemies.iter().filter(|(c,_)|c.as_str()!=player)
            .map(|(c,foes)|(c.clone(),foes.iter().map(|f|(f.clone(),self.border_zones(control,c,f))).filter(|(_,z)|!z.is_empty()).collect::<Vec<_>>())).collect();
        // Armées IA sans front actif : dissoutes, leurs divisions reviennent à l'IA des fronts.
        let ended:HashSet<u64>=self.armies.iter().filter(|a|a.country!=player&&!a.front.as_ref().is_some_and(|f|fronts.get(&a.country).is_some_and(|list|list.iter().any(|(foe,_)|foe==f)))).map(|a|a.id).collect();
        if !ended.is_empty(){
            for g in self.groups.iter_mut().filter(|g|g.army.is_some_and(|id|ended.contains(&id))){g.army=None;g.automatic=true;}
            self.armies.retain(|a|!ended.contains(&a.id));
        }
        if fronts.is_empty(){return;}
        let power=self.ground_power(n,e,hour);
        for (country,list) in fronts{
            if list.is_empty(){continue;}
            let own_armies:HashSet<u64>=self.armies.iter().filter(|a|a.country==country).map(|a|a.id).collect();
            let pool:Vec<usize>=self.groups.iter().enumerate().filter(|(i,g)|g.country==country&&power[*i]>0.&&g.personnel>=500.&&match g.army{Some(id)=>own_armies.contains(&id),None=>g.automatic}).map(|(i,_)|i).collect();
            if pool.is_empty(){continue;}
            // Poids d'un front : nombre de zones à tenir, plus deux par division ennemie qui le borde.
            let weights:Vec<f64>=list.iter().map(|(foe,zones)|{
                let facing:HashSet<u32>=zones.iter().flat_map(|z|self.neighbors(*z).iter().copied()).filter(|t|control.get(t).is_some_and(|c|c==foe)).collect();
                let near=self.groups.iter().enumerate().filter(|(i,g)|&g.country==foe&&power[*i]>0.&&facing.contains(&g.zone_id)).count();
                zones.len() as f64+2.*near as f64
            }).collect();
            // Pays envahi (5 % du territoire occupé ou plus) : plus de réserve, toutes les divisions vont au front.
            let invaded=self.territorial_impacts.iter().find(|v|v.country==country).is_some_and(|v|v.occupation>=0.05);
            let reserve=if !invaded&&pool.len()>list.len()*2{pool.len()/4}else{0};
            let engaged=pool.len()-reserve;let total=weights.iter().sum::<f64>().max(1e-9);
            let mut targets:Vec<usize>=weights.iter().map(|w|((engaged as f64*w/total).round() as usize).max(1)).collect();
            // L'arrondi ne doit pas dépasser les divisions engagées : on retire aux fronts les plus dotés.
            while targets.iter().sum::<usize>()>engaged.max(1){let Some(k)=(0..targets.len()).filter(|&k|targets[k]>1).max_by_key(|&k|targets[k])else{break;};targets[k]-=1;}
            // Une armée par front ; création si besoin.
            let mut ids=vec![];
            for (foe,_) in &list{
                if let Some(a)=self.armies.iter().find(|a|a.country==country&&a.front.as_deref()==Some(foe.as_str())){ids.push(Some(a.id));continue;}
                if self.armies.iter().filter(|a|a.country==country).count()>=MAX_ARMIES{ids.push(None);continue;}
                let ordinal=(1..).find(|k|!self.armies.iter().any(|a|a.country==country&&a.name==format!("{}{} Armée",k,if *k==1{"re"}else{"e"}))).unwrap_or(1);
                let id=self.id();let color=(self.armies.iter().filter(|a|a.country==country).count()%8) as u8;
                self.armies.push(Army{id,country:country.clone(),name:format!("{}{} Armée",ordinal,if ordinal==1{"re"}else{"e"}),front:Some(foe.clone()),color,offensive:false,hold:false,reinforce_from:None});
                ids.push(Some(id));
            }
            // Excédents rendus à la réserve : les divisions les plus éloignées de leur front d'abord.
            let center=|zones:&[u32]|->Point{let pts:Vec<Point>=zones.iter().filter_map(|z|self.anchor(*z)).collect();let k=pts.len().max(1) as f64;[pts.iter().map(|p|p[0]).sum::<f64>()/k,pts.iter().map(|p|p[1]).sum::<f64>()/k]};
            let centers:Vec<Point>=list.iter().map(|(_,z)|center(z)).collect();
            for (k,id) in ids.iter().enumerate(){
                let Some(id)=*id else{continue;};
                let mut members:Vec<usize>=pool.iter().copied().filter(|&i|self.groups[i].army==Some(id)).collect();
                if members.len()<=targets[k]{continue;}
                members.sort_by(|a,b|distance(self.groups[*b].position,centers[k]).total_cmp(&distance(self.groups[*a].position,centers[k])).then(a.cmp(b)));
                for &i in members.iter().take(members.len()-targets[k]){let g=&mut self.groups[i];g.army=None;g.automatic=true;}
            }
            // Fronts en manque : les divisions libres les plus proches les rejoignent.
            for (k,id) in ids.iter().enumerate(){
                let Some(id)=*id else{continue;};
                let have=pool.iter().filter(|&&i|self.groups[i].army==Some(id)).count();
                if have>=targets[k]{continue;}
                let mut free:Vec<usize>=pool.iter().copied().filter(|&i|{let g=&self.groups[i];g.army.is_none()&&g.attack_zone.is_none()}).collect();
                free.sort_by(|a,b|distance(self.groups[*a].position,centers[k]).total_cmp(&distance(self.groups[*b].position,centers[k])).then(a.cmp(b)));
                for &i in free.iter().take(targets[k]-have){self.groups[i].army=Some(id);}
            }
        }
    }

    // ---- Armées ------------------------------------------------------------------------
    /// Zones d'un pays qui touchent une zone contrôlée par `other` : la frontière tenue par une armée.
    pub(crate) fn border_zones(&self,control:&Controllers,country:&str,other:&str)->Vec<u32>{
        let mut list:Vec<u32>=self.zones.iter().filter(|z|control.get(&z.id).is_some_and(|c|c==country)&&z.neighbors.iter().any(|v|control.get(v).is_some_and(|c|c==other))).map(|z|z.id).collect();
        list.sort_unstable();list
    }

    /// Armées affectées à une frontière, toutes les trois heures (ou tout de suite pour l'armée `only`) :
    /// leurs divisions se répartissent le long de la frontière, davantage là où l'adversaire est le plus fort.
    /// En défense, elles n'attaquent pas d'elles-mêmes ; en offensive, elles prennent les zones vides d'en face
    /// et attaquent les zones défendues où elles ont l'avantage. Renvoie les divisions, zones tenues et attaques lancées.
    pub(crate) fn army_ai(&mut self,n:&Nation,e:&Economy,control:&Controllers,hour:u64,only:Option<u64>)->(usize,usize,usize){
        if only.is_none(){self.reinforce_armies();}
        if only.is_none()&&hour%3!=0{return (0,0,0);}
        let armies:Vec<(u64,String,String,bool)>=self.armies.iter().filter(|a|only.is_none_or(|id|a.id==id)).filter_map(|a|a.front.clone().map(|f|(a.id,a.country.clone(),f,!a.hold))).collect();
        if armies.is_empty(){return (0,0,0);}
        let power=self.ground_power(n,e,hour);
        let mut result=(0,0,0);
        for (army,country,other,offensive) in armies{
            // En guerre, l'armée attaque d'elle-même (sauf défense imposée) et suit le front qui avance ;
            // en paix, elle tient la frontière.
            let offensive=offensive&&self.fighting(&country,&other);
            if let Some(a)=self.armies.iter_mut().find(|a|a.id==army){a.offensive=offensive;}
            let front=self.border_zones(control,&country,&other);
            let members:Vec<usize>=self.groups.iter().enumerate().filter(|(i,g)|g.army==Some(army)&&g.country==country&&power[*i]>0.&&g.personnel>=500.).map(|(i,_)|i).collect();
            if front.is_empty()||members.is_empty(){continue;}
            // Menace : puissance des divisions du pays voisin dans les zones qui touchent chaque zone de la frontière.
            let mut foreign=HashMap::<u32,f64>::new();
            for (i,g) in self.groups.iter().enumerate(){if g.country==other&&power[i]>0.{*foreign.entry(g.zone_id).or_default()+=power[i];}}
            let threat:HashMap<u32,f64>=front.iter().map(|&f|(f,1.+self.neighbors(f).iter().filter(|v|control.get(*v).is_some_and(|c|*c==other)).map(|v|foreign.get(v).copied().unwrap_or(0.)/DIVISION_SIZE).sum::<f64>())).collect();
            // Nombre de divisions voulu dans chaque zone.
            let mut slots=HashMap::<u32,usize>::new();
            if members.len()>=front.len(){
                for &f in &front{slots.insert(f,1);}
                let extra=members.len()-front.len();
                let total=front.iter().map(|f|threat[f]).sum::<f64>().max(1e-9);
                let mut parts:Vec<(u32,f64)>=front.iter().map(|&f|(f,extra as f64*threat[&f]/total)).collect();
                let mut given=0;
                for (f,share) in &parts{let whole=share.floor() as usize;*slots.get_mut(f).unwrap()+=whole;given+=whole;}
                parts.sort_by(|a,b|(b.1-b.1.floor()).total_cmp(&(a.1-a.1.floor())).then(a.0.cmp(&b.0)));
                for (f,_) in parts.iter().take(extra-given){*slots.get_mut(f).unwrap()+=1;}
            }else{
                // Moins de divisions que de zones : les plus menacées d'abord, puis des zones réparties le long de la frontière.
                let mut chosen:Vec<u32>=vec![];
                while chosen.len()<members.len(){
                    let pick=front.iter().copied().filter(|f|!chosen.contains(f)).max_by(|a,b|{
                        let score=|f:u32|{let spread=chosen.iter().filter_map(|c|self.anchor(*c).zip(self.anchor(f)).map(|(p,q)|distance(p,q))).fold(f64::INFINITY,f64::min);threat[&f]*if spread.is_finite(){1.+spread/150.}else{1.}};
                        score(*a).total_cmp(&score(*b)).then(b.cmp(a))});
                    let Some(pick)=pick else{break;};chosen.push(pick);
                }
                for f in chosen{slots.insert(f,1);}
            }
            // Les divisions déjà sur place (ou en route vers une zone de la frontière) gardent leur poste.
            let mut free=slots.clone();
            let mut moving=vec![];
            for &i in &members{
                let g=&self.groups[i];
                let place=if g.route.is_empty(){Some(g.zone_id)}else{g.destination_zone};
                match place.and_then(|z|free.get_mut(&z).filter(|v|**v>0).map(|v|{*v-=1;})){Some(())=>{},None=>moving.push(i)}
            }
            for i in moving{
                let position=self.groups[i].position;
                let Some(f)=free.iter().filter(|(_,v)|**v>0).map(|(f,_)|*f).min_by(|a,b|{let d=|z:u32|self.anchor(z).map(|p|distance(p,position)).unwrap_or(f64::MAX);d(*a).total_cmp(&d(*b)).then(a.cmp(b))})else{break;};
                if self.order_division(control,i,f).is_ok(){if let Some(v)=free.get_mut(&f){*v-=1;}}
            }
            // Offensive : depuis chaque zone de la frontière, les divisions de l'armée présentes et organisées attaquent.
            let mut attacks=0;
            if offensive{
                let enemy=|t:u32|foreign.get(&t).copied().unwrap_or(0.);
                for &f in &front{
                    let mut available:Vec<usize>=members.iter().copied().filter(|&i|{let g=&self.groups[i];g.zone_id==f&&g.route.is_empty()&&g.attack_zone.is_none()&&g.organization>=ARMY_ATTACK_ORGANIZATION}).collect();
                    if available.is_empty(){continue;}
                    available.sort_by(|a,b|power[*b].total_cmp(&power[*a]).then(a.cmp(b)));
                    let mut targets:Vec<u32>=self.neighbors(f).iter().copied().filter(|t|control.get(t).is_some_and(|c|*c==other)).collect();targets.sort_unstable();
                    // Zones vides : une division suffit pour les prendre ; la plus forte reste pour une zone défendue.
                    for &t in targets.iter().filter(|t|enemy(**t)<=0.){
                        if available.len()<=1&&targets.iter().any(|x|enemy(*x)>0.){break;}
                        let Some(i)=available.pop()else{break;};if self.order_division(control,i,t).is_ok(){attacks+=1;}
                    }
                    if available.is_empty(){continue;}
                    let own=available.iter().map(|&i|power[i]).sum::<f64>();
                    let best=targets.iter().copied().filter(|t|enemy(*t)>0.).map(|t|(t,own/(enemy(t)*DEFENSE_BONUS))).max_by(|a,b|a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
                    if let Some((t,ratio))=best{if ratio>=ARMY_ATTACK_RATIO{for i in available{if self.order_division(control,i,t).is_ok(){attacks+=1;}}}}
                }
            }
            if only==Some(army){result=(members.len(),slots.len(),attacks);}
        }
        result
    }

    /// Divisions de départ d'un pays : environ 10 000 hommes chacune, réparties d'abord dans les zones frontalières.
    pub(crate) fn starting_divisions(&mut self,code:&str,branch:&str,people:f64,sites:&[u32],bases:&[u64],hour:u64){
        if sites.is_empty()||bases.is_empty(){return;}
        let minimum=if branch=="infantry"{1_000.}else{5_000.};if people<minimum{return;}
        let count=((people/DIVISION_SIZE).round() as usize).clamp(1,450);let each=people/count as f64;
        for slot in 0..count{
            if self.groups.len()>=MAX_GROUPS-96{return;}
            let zone=sites[slot%sites.len()];let Some(position)=self.anchor(zone)else{continue;};
            let id=self.id();let province=self.province_of(zone);
            self.groups.push(Group{id,country:code.into(),name:division_name(branch,slot+1),branch:branch.into(),personnel:each,nominal:each,equipment:equipment(branch,each),position,destination:None,destination_region:None,base_id:bases[slot%bases.len()],automatic:true,ready_hour:hour,cooldown:hour,status:"ready".into(),attack_target:None,stationed_since:None,movement_history:vec![],organization:1.,ai_plan:None,region_id:province,route:vec![],progress:0.,attack_zone:None,zone_id:zone,destination_zone:None,army:None});
        }
    }

    /// Zones où placer les divisions de départ : celles qui touchent un autre pays d'abord.
    pub(crate) fn starting_sites(&self,code:&str,provinces:&[u32])->Vec<u32>{
        let country_of=|zone:u32|self.region_index.get(&self.province_of(zone)).map(|&i|self.region_weights[i].country.as_str());
        let (mut border,mut inland)=(vec![],vec![]);
        for p in provinces{for &z in self.province_zones.get(p).into_iter().flatten(){
            if self.neighbors(z).iter().any(|v|country_of(*v).is_some_and(|c|c!=code)){border.push(z);}else{inland.push(z);}
        }}
        border.extend(inland);border
    }
}

// ---- Ordres du joueur sur les divisions et les armées ------------------------------------
impl Operations {
    fn own_division(&self,code:&str,group:u64)->Result<usize,&'static str>{
        self.groups.iter().position(|g|g.id==group&&g.country==code&&g.status!="destroyed"&&is_ground(&g.branch)).ok_or("Division nationale introuvable.")
    }
    /// Ordre manuel à une division : elle quitte son armée et le commandement automatique.
    pub(crate) fn command_division(&mut self,n:&Nation,code:&str,group:u64,zone:u32,hour:u64)->Result<String,&'static str>{
        if !self.zone_index.contains_key(&zone){return Err("Zone inconnue.");}
        let index=self.own_division(code,group)?;
        if self.groups[index].ready_hour>hour{return Err("La division est encore en formation.");}
        if matches!(self.landing_phase(group),Some("sea"|"assault")){return Err("La division est en mer : attendez la fin du débarquement.");}
        let control=self.controllers(n);
        // Sans itinéraire terrestre vers une côte, l'ordre devient un débarquement.
        let message=match self.order_division(&control,index,zone){Ok(m)=>m,Err(err)=>return if self.is_coastal(zone){self.order_landing(&control,code,&[group],zone,hour,false)}else{Err(err)}};
        let g=&mut self.groups[index];g.automatic=false;g.army=None;
        Ok(message.into())
    }
    pub(crate) fn create_army(&mut self,code:&str,groups:&[u64],name:Option<String>)->Result<String,&'static str>{
        let members:Vec<usize>=groups.iter().filter_map(|id|self.own_division(code,*id).ok()).collect();
        if members.is_empty(){return Err("Sélectionnez au moins une division nationale.");}
        if self.armies.iter().filter(|a|a.country==code).count()>=MAX_ARMIES{return Err("Limite de vingt-quatre armées atteinte.");}
        let name=name.map(|v|v.trim().to_owned()).filter(|v|!v.is_empty()&&v.chars().count()<=60);
        let ordinal=(1..).find(|k|!self.armies.iter().any(|a|a.country==code&&a.name==format!("{}{} Armée",k,if *k==1{"re"}else{"e"}))).unwrap_or(1);
        let name=name.unwrap_or_else(||format!("{}{} Armée",ordinal,if ordinal==1{"re"}else{"e"}));
        let id=self.id();let color=(self.armies.iter().filter(|a|a.country==code).count()%8) as u8;
        self.armies.push(Army{id,country:code.into(),name:name.clone(),front:None,color,offensive:false,hold:false,reinforce_from:None});
        for i in &members{let g=&mut self.groups[*i];g.army=Some(id);g.automatic=false;}
        self.armies.retain(|a|a.country!=code||self.groups.iter().any(|g|g.army==Some(a.id)&&g.status!="destroyed"));
        Ok(format!("{name} formée avec {} division{}. Choisissez son front dans « Affectation ».",members.len(),if members.len()>1{"s"}else{""}))
    }
    pub(crate) fn join_army(&mut self,code:&str,army:u64,groups:&[u64])->Result<String,&'static str>{
        let name=self.armies.iter().find(|a|a.id==army&&a.country==code).map(|a|a.name.clone()).ok_or("Armée introuvable.")?;
        let members:Vec<usize>=groups.iter().filter_map(|id|self.own_division(code,*id).ok()).collect();
        if members.is_empty(){return Err("Sélectionnez au moins une division nationale.");}
        for i in &members{let g=&mut self.groups[*i];g.army=Some(army);g.automatic=false;}
        self.armies.retain(|a|a.country!=code||self.groups.iter().any(|g|g.army==Some(a.id)&&g.status!="destroyed"));
        Ok(format!("{} division{} rejoignent {name}.",members.len(),if members.len()>1{"s"}else{""}))
    }
    pub(crate) fn disband_army(&mut self,code:&str,army:u64)->Result<String,&'static str>{
        let name=self.armies.iter().find(|a|a.id==army&&a.country==code).map(|a|a.name.clone()).ok_or("Armée introuvable.")?;
        // Les divisions libérées reprennent le commandement automatique (défense, garnisons).
        for g in self.groups.iter_mut().filter(|g|g.army==Some(army)){g.army=None;g.automatic=true;g.ai_plan=None;}
        self.armies.retain(|a|a.id!=army);
        Ok(format!("{name} dissoute : ses divisions reprennent le commandement automatique."))
    }
    pub(crate) fn assign_army(&mut self,n:&Nation,e:&Economy,code:&str,army:u64,country:Option<String>,hour:u64)->Result<String,&'static str>{
        let index=self.armies.iter().position(|a|a.id==army&&a.country==code).ok_or("Armée introuvable.")?;
        let name=self.armies[index].name.clone();
        let Some(other)=country else{self.armies[index].front=None;self.armies[index].offensive=false;self.armies[index].hold=false;return Ok(format!("{name} n’est plus affectée à une frontière."));};
        if other==code{return Err("Choisissez la frontière avec un autre pays.");}
        let control=self.controllers(n);
        if self.border_zones(&control,code,&other).is_empty(){return Err("Aucune de vos zones ne touche ce pays par voie de terre.");}
        // Nouveau front : l'armée s'y installe en défense ; l'offensive se relance ensuite.
        if self.armies[index].front.as_deref()!=Some(other.as_str()){self.armies[index].offensive=false;self.armies[index].hold=false;}
        self.armies[index].front=Some(other.clone());
        for g in self.groups.iter_mut().filter(|g|g.army==Some(army)){g.automatic=false;}
        let (divisions,zones,_)=self.army_ai(n,e,&control,hour,Some(army));
        Ok(format!("{name} tient la frontière avec {other} : {divisions} division{} sur {zones} zone{}.",if divisions>1{"s"}else{""},if zones>1{"s"}else{""}))
    }
    pub(crate) fn move_army(&mut self,n:&Nation,code:&str,army:u64,zone:u32,hour:u64)->Result<String,&'static str>{
        let index=self.armies.iter().position(|a|a.id==army&&a.country==code).ok_or("Armée introuvable.")?;
        if !self.zone_index.contains_key(&zone){return Err("Zone inconnue.");}
        self.armies[index].front=None;self.armies[index].offensive=false;let name=self.armies[index].name.clone();
        let control=self.controllers(n);
        let members:Vec<usize>=self.groups.iter().enumerate().filter(|(_,g)|g.army==Some(army)&&alive(g,hour)).map(|(i,_)|i).collect();
        let mut done=0;let mut error=None;
        let ids:Vec<u64>=members.iter().map(|&i|self.groups[i].id).collect();
        for i in members{match self.order_division(&control,i,zone){Ok(_)=>done+=1,Err(e)=>error=Some(e)}}
        if done==0&&!ids.is_empty()&&self.is_coastal(zone){return self.order_landing(&control,code,&ids,zone,hour,false).map(|m|format!("{name} : {m}"));}
        if done==0{return Err(error.unwrap_or("Aucune division disponible dans cette armée."));}
        Ok(format!("{name} : ordre transmis à {done} division{}.",if done>1{"s"}else{""}))
    }
    /// Nouvelles divisions terrestres versées dans l'armée qui reçoit les recrues de leur pays (hors garnisons planifiées).
    fn reinforce_armies(&mut self){
        for k in 0..self.armies.len(){
            let Some(from)=self.armies[k].reinforce_from else{continue;};
            let (id,country)=(self.armies[k].id,self.armies[k].country.clone());
            let mut next=from;
            let held=self.garrison_held();
            for g in self.groups.iter_mut().filter(|g|g.id>=from&&g.country==country&&g.army.is_none()&&g.status!="destroyed"&&is_ground(&g.branch)&&!self.force_plan.garrisons.contains_key(&g.id)&&!held.contains(&g.id)){g.army=Some(id);g.automatic=true;next=next.max(g.id+1);}
            self.armies[k].reinforce_from=Some(next);
        }
    }
    /// Choix de l'armée qui reçoit les nouvelles recrues (une seule par pays), ou arrêt du renfort.
    pub(crate) fn army_reinforce(&mut self,code:&str,army:u64,enabled:bool)->Result<String,&'static str>{
        let index=self.armies.iter().position(|a|a.id==army&&a.country==code).ok_or("Armée introuvable.")?;
        let name=self.armies[index].name.clone();
        if !enabled{self.armies[index].reinforce_from=None;return Ok(format!("{name} ne reçoit plus les nouvelles recrues."));}
        let from=self.next_id.max(1);
        for a in self.armies.iter_mut().filter(|a|a.country==code){a.reinforce_from=None;}
        self.armies[index].reinforce_from=Some(from);
        Ok(format!("Les prochaines divisions levées rejoindront {name} dès leur formation."))
    }
    /// Offensive (ou retour en défense) d'une armée affectée à la frontière d'un pays en guerre avec le joueur.
    pub(crate) fn army_offensive(&mut self,n:&Nation,e:&Economy,code:&str,army:u64,enabled:bool,hour:u64)->Result<String,&'static str>{
        let index=self.armies.iter().position(|a|a.id==army&&a.country==code).ok_or("Armée introuvable.")?;
        let name=self.armies[index].name.clone();
        if !enabled{self.armies[index].offensive=false;self.armies[index].hold=true;return Ok(format!("{name} repasse en défense : elle tient sa frontière sans attaquer."));}
        let other=self.armies[index].front.clone().ok_or("Affectez d’abord l’armée à un front.")?;
        if !self.fighting(code,&other){return Err("Vous n’êtes pas en guerre avec ce pays : l’offensive est impossible.");}
        self.armies[index].offensive=true;self.armies[index].hold=false;
        let control=self.controllers(n);
        let (_,zones,attacks)=self.army_ai(n,e,&control,hour,Some(army));
        let s=|k:usize|if k>1{"s"}else{""};
        Ok(if attacks>0{format!("{name} passe à l’offensive : {attacks} attaque{} lancée{} depuis {zones} zone{} de front.",s(attacks),s(attacks),s(zones))}
           else{format!("{name} passe à l’offensive : ses divisions prennent position et attaqueront dès qu’elles auront l’avantage (toutes les trois heures).")})
    }
}
