//! Map-level strategy simulation. Bases and force structures are scenario assumptions.
use serde::{Deserialize,Serialize};
use serde_json::Value;
use crate::{nation::{Nation,Region,Control},economy::Economy};
pub type Point=[f64;2];
// Rounded scenario baselines, not a count of front-line combatants.
// FRA: Senat l25-6664 (201,500 military personnel at end-2025).
// ESP: Armada, Revista General de Marina December 2025 (~120,000 active).
pub(crate) fn starting_personnel(code:&str,population:f64)->f64{
    // RUS/UKR are mobilized scenario forces, not claimed official census values.
    match code{"FRA"=>201_500.,"ESP"=>120_000.,"RUS"=>1_000_000.,"UKR"=>800_000.,_ =>(population*0.003).min(3_000_000.)}.min(population*0.03)
}
/// Coût d'un soldat tué pour son pays, en millions : pensions, indemnités et remplacement.
pub(crate) const SOLDIER_LOSS_COST:f64=0.3;
pub fn distance(a:Point,b:Point)->f64{let dy=(a[1]-b[1]).to_radians();let dx=((a[0]-b[0]+540.).rem_euclid(360.)-180.).to_radians();let h=(dy/2.).sin().powi(2)+a[1].to_radians().cos()*b[1].to_radians().cos()*(dx/2.).sin().powi(2);6371.*2.*h.clamp(0.,1.).sqrt().asin()}
pub fn advance_toward(from:Point,to:Point,max_km:f64)->Point{
    let remaining=distance(from,to);if remaining<=max_km{return to;}
    // Stay on the flat map's route, but cap the actual distance at every latitude.
    let delta=(to[0]-from[0]+540.).rem_euclid(360.)-180.;
    let point=|fraction:f64|[(from[0]+delta*fraction+540.).rem_euclid(360.)-180.,from[1]+(to[1]-from[1])*fraction];
    let mut high=(max_km/remaining).clamp(0.,1.);if distance(from,point(high))<=max_km{return point(high);}
    let mut low=0.;for _ in 0..16{let mid=(low+high)/2.;if distance(from,point(mid))>max_km{high=mid;}else{low=mid;}}
    point(low)
}
fn inside_ring(p:Point,ring:&[Value])->bool{let mut inside=false;for i in 0..ring.len(){let a=&ring[i];let b=&ring[(i+1)%ring.len()];let (Some(x),Some(y),Some(xx),Some(yy))=(a[0].as_f64(),a[1].as_f64(),b[0].as_f64(),b[1].as_f64())else{continue;};if ((xx-x)*(p[1]-y)-(yy-y)*(p[0]-x)).abs()<1e-8&&p[0]>=x.min(xx)-1e-8&&p[0]<=x.max(xx)+1e-8&&p[1]>=y.min(yy)-1e-8&&p[1]<=y.max(yy)+1e-8{return true;}if (y>p[1])!=(yy>p[1])&&p[0]<(xx-x)*(p[1]-y)/(yy-y)+x{inside=!inside;}}inside}
pub fn contains(geometry:&Value,p:Point)->bool{let polygon=|v:&Value|->bool{let Some(rings)=v.as_array()else{return false;};rings.first().and_then(Value::as_array).is_some_and(|r|inside_ring(p,r))&&!rings.iter().skip(1).filter_map(Value::as_array).any(|r|inside_ring(p,r))};match geometry["type"].as_str(){Some("Polygon")=>polygon(&geometry["coordinates"]),Some("MultiPolygon")=>geometry["coordinates"].as_array().is_some_and(|ps|ps.iter().any(polygon)),_=>false}}
pub fn center(geometry:&Value)->Option<Point>{
    let rings:Vec<&Value>=match geometry["type"].as_str(){Some("Polygon")=>vec![&geometry["coordinates"]],Some("MultiPolygon")=>geometry["coordinates"].as_array()?.iter().collect(),_=>return None};
    let mut best=None;let mut largest=0.;for polygon in rings{let ring=polygon[0].as_array()?;if ring.len()<3{continue;}let mut area=0.;let mut x=0.;let mut y=0.;for i in 0..ring.len(){let a=&ring[i];let b=&ring[(i+1)%ring.len()];let cross=a[0].as_f64()?*b[1].as_f64()?-b[0].as_f64()?*a[1].as_f64()?;area+=cross;x+=(a[0].as_f64()?+b[0].as_f64()?)*cross;y+=(a[1].as_f64()?+b[1].as_f64()?)*cross;}if area.abs()>largest{largest=area.abs();let candidate=if area.abs()>1e-8{[x/(3.*area),y/(3.*area)]}else{[ring[0][0].as_f64()?,ring[0][1].as_f64()?]};best=Some(if contains(geometry,candidate){candidate}else{[ring[0][0].as_f64()?,ring[0][1].as_f64()?]});}}best.filter(|p|p[1]> -60.&&p[1]<84.)
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Base{pub id:u64,pub country:String,pub name:String,pub region_id:u32,pub position:Point,pub health:f64,pub ready_hour:u64}
#[derive(Clone,Serialize,Deserialize)]
pub struct MovementPoint{pub hour:u64,pub position:Point}
pub fn full_organization()->f64{1.}
#[derive(Clone,Serialize,Deserialize)]
pub struct Group{pub id:u64,pub country:String,pub name:String,pub branch:String,pub personnel:f64,pub nominal:f64,pub equipment:f64,pub position:Point,pub destination:Option<Point>,pub destination_region:Option<u32>,pub base_id:u64,pub automatic:bool,pub ready_hour:u64,pub cooldown:u64,pub status:String,#[serde(default)]pub attack_target:Option<AttackTarget>,#[serde(default)]pub stationed_since:Option<u64>,#[serde(default)]pub movement_history:Vec<MovementPoint>,#[serde(default="full_organization")]pub organization:f64,#[serde(default)]pub ai_plan:Option<crate::military_ai::Plan>,
    /// Province occupée (toutes forces). Divisions terrestres : zones restant à traverser, avancée vers la suivante (0 à 1),
    /// zone attaquée, zone occupée, zone de destination et armée.
    #[serde(default)]pub region_id:u32,#[serde(default)]pub route:Vec<u32>,#[serde(default)]pub progress:f64,#[serde(default)]pub attack_zone:Option<u32>,
    #[serde(default)]pub zone_id:u32,#[serde(default)]pub destination_zone:Option<u32>,#[serde(default)]pub army:Option<u64>}
#[derive(Clone,Serialize,Deserialize)]
pub struct AttackTarget{pub kind:String,pub id:u64,pub country:String,pub region_id:u32,pub assault_hours:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct City{pub id:u64,#[serde(default)]pub place_id:u64,pub country:String,pub name:String,pub region_id:u32,pub position:Point,pub population:f64,pub damage:f64,#[serde(default)]pub controlled_by:Option<String>,#[serde(default)]pub occupied_since:Option<u64>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Arsenal{pub country:String,pub missiles:u32,pub interceptors:u32,#[serde(default)]pub unified_stock:bool}
#[derive(Clone,Serialize,Deserialize)]
pub struct Campaign{pub id:u64,pub a:String,pub b:String,pub region_id:u32,pub region_name:String,pub objective:Point,pub started_hour:u64,pub ended_hour:Option<u64>,pub score:f64,pub losses_a:f64,pub losses_b:f64,pub civilians:f64,pub active:bool,pub status:String,pub source:String,pub occupied:Vec<u32>,pub capitulated:Option<String>,#[serde(default)]pub last_report_hour:Option<u64>,#[serde(default)]pub report_losses_a:f64,#[serde(default)]pub report_losses_b:f64,#[serde(default)]pub report_civilians:f64,#[serde(default)]pub front_regions:Vec<u32>,#[serde(default)]pub war_data:crate::war_reports::WarData,#[serde(default)]pub first_action:Option<Point>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Mission{pub id:u64,pub actor:String,pub group:u64,pub target_kind:String,pub target_id:u64,pub target_country:String,#[serde(default)]pub origin:Option<Point>,pub position:Point,pub quantity:u32,pub execute_hour:u64,pub status:String,pub intercepted:u32,pub killed:f64,pub civilians:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct Report{pub id:u64,pub hour:u64,pub campaign:Option<u64>,pub country:String,pub text:String,#[serde(default)]pub briefing:Option<crate::war_reports::WarBriefing>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Claim{pub region_id:u32,pub name:String,pub original:String,#[serde(default)]pub share:f64}
#[derive(Clone)]
pub struct RegionWeight{pub region_id:u32,pub country:String,pub name:String,pub weight:f64,pub position:Option<Point>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Treaty{pub id:u64,pub a:String,pub b:String,pub proposer:String,pub terms:String,pub region_ids:Vec<u32>,#[serde(default)]pub claims:Vec<Claim>,pub amount:f64,pub proposed_hour:u64,pub answer_hour:u64,pub status:String,pub reason:String,#[serde(default)]pub army_limit:Option<f64>,#[serde(default)]pub restriction_until:Option<u64>,#[serde(default)]pub result:Option<crate::war_reports::PeaceResult>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Finance{pub country:String,pub status:String,pub distressed_days:u32,pub defaults:u32,pub penalty_until:u64}
#[derive(Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct Operations{pub force_plan:crate::force_plan::ForcePlan,pub initialized:bool,pub next_id:u64,pub city_control_version:u32,pub combat_flow_version:u32,#[serde(skip)]pub atlas_cities:std::sync::Arc<Value>,#[serde(skip)]pub region_weights:Vec<RegionWeight>,#[serde(skip)]pub mapped_countries:std::collections::HashSet<String>,#[serde(default)]pub annexed_spending:f64,pub bases:Vec<Base>,pub groups:Vec<Group>,pub cities:Vec<City>,pub arsenals:Vec<Arsenal>,pub campaigns:Vec<Campaign>,pub missions:Vec<Mission>,pub reports:Vec<Report>,pub battles:Vec<crate::city_battles::Battle>,pub treaties:Vec<Treaty>,pub finances:Vec<Finance>,pub vassals:Vec<(String,String)>,pub processed_units:Vec<u64>,pub legacy_losses:f64,pub annual_cost:f64,pub ai_countries:Vec<crate::country_ai::CommandState>,pub factories:Vec<crate::war_economy::Factory>,pub depots:Vec<crate::war_economy::Depot>,pub arms_sales:Vec<crate::war_economy::ArmsSale>,pub territorial_impacts:Vec<crate::war_economy::TerritorialImpact>,#[serde(skip_deserializing)]pub regional_impacts:Vec<crate::war_economy::RegionalImpact>,#[serde(skip)]pub region_neighbors:Vec<(u32,u32)>,#[serde(skip)]pub adjacency:std::collections::HashMap<u32,Vec<u32>>,#[serde(skip)]pub region_index:std::collections::HashMap<u32,usize>,
    /// Zones militaires de l'atlas et index (non sauvegardés).
    #[serde(skip)]pub zones:std::sync::Arc<Vec<crate::divisions::Zone>>,#[serde(skip)]pub zone_index:std::collections::HashMap<u32,usize>,#[serde(skip)]pub province_zones:std::collections::HashMap<u32,Vec<u32>>,
    /// Zones tenues par un autre pays que le contrôleur de leur province, et armées du joueur.
    pub zone_control:std::collections::BTreeMap<u32,String>,pub armies:Vec<crate::divisions::Army>,
    /// Résistance des provinces occupées par le joueur et groupes rebelles actifs ou récents.
    pub insurgencies:Vec<crate::insurgency::Insurgency>,pub rebels:Vec<crate::insurgency::Rebels>,
    /// Matériel détruit en attente de règlement (millions, monnaie de chaque pays) : versé à la dette chaque jour.
    pub war_bills:std::collections::BTreeMap<String,f64>,
    /// Résistance des provinces annexées par le joueur (deux ans d'intégration).
    pub integrations:Vec<crate::insurgency::Integration>,
    /// Milice locale des zones attaquées sans division pour les défendre : [combattants, effectif initial].
    pub militia:std::collections::BTreeMap<u32,[f64;2]>,
    /// Nominal strength of purged destroyed groups per country: [ground, all branches]. Keeps capitulation and war-fatigue ratios unchanged.
    pub destroyed_nominal:std::collections::HashMap<String,[f64;2]>,
    /// Scénario historique : époque (vide = 2026), effectifs de départ par pays et coût relatif d’un soldat.
    pub era:String,pub scenario_forces:std::collections::BTreeMap<String,f64>,pub soldier_cost_scale:f64,
    /// Débarquements en préparation, en mer ou à l'assaut d'une plage.
    pub landings:Vec<crate::landings::Landing>,
    /// Zones côtières de l'atlas (non sauvegardées).
    #[serde(skip)]pub coastal:std::collections::HashSet<u32>}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision{ForceObjectives{personnel:u32,targets:Vec<crate::force_plan::ForceTarget>},SetPersonnel{personnel:u32},RestoreOrganization,ResumeOffensives,Industry{decision:crate::war_economy::IndustryDecision},BuildBase{region_id:u32,name:String},Recruit{base:u64,branch:String,personnel:u32},BuyMissiles{resource:String,quantity:u32},Move{group:u64,region_id:u32,position:Option<Point>},Sail{group:u64,position:Point},Automatic{group:u64,enabled:bool},Bombard{group:u64,target_kind:String,target_id:u64,quantity:u32},Attack{group:u64,target_kind:String,target_id:u64,quantity:u32},Stop{group:u64},Peace{target:String,terms:String,region_ids:Vec<u32>,amount:f64},InspectCity{place_id:u64},Surrender{target:String},ReplyTreaty{id:u64,accept:bool},Restructure,
    MoveDivision{group:u64,zone:u32},CreateArmy{groups:Vec<u64>,#[serde(default)]name:Option<String>},JoinArmy{army:u64,groups:Vec<u64>},DisbandArmy{army:u64},AssignArmy{army:u64,country:Option<String>},MoveArmy{army:u64,zone:u32},ArmyOffensive{army:u64,enabled:bool},ArmyReinforce{army:u64,enabled:bool},Land{groups:Vec<u64>,zone:u32}}
pub fn branch_label(branch:&str)->&str{match branch{"infantry"=>"Soldats","armor"=>"Blindés","cavalry"=>"Cavalerie","air"=>"Aviation","navy"=>"Flotte","missile"=>"Lance-missiles",_=>"Défense antimissile"}}
impl Operations{
    /// Armée de référence d’un pays : celle du scénario si elle est connue.
    pub(crate) fn baseline(&self,code:&str,population:f64)->f64{
        if let Some(army)=self.scenario_forces.get(code){return *army;}
        if self.historical(){(population*0.004).min(3_000_000.)}else{starting_personnel(code,population)}
    }
    pub(crate) fn historical(&self)->bool{!self.era.is_empty()&&self.era!="modern"}
    /// Coût d’un soldat relatif à 2026 : les salaires et le matériel d’époque coûtaient bien moins.
    pub(crate) fn cost_scale(&self)->f64{if self.soldier_cost_scale>0.{self.soldier_cost_scale}else{1.}}
    /// Répartition des forces de départ : (branche, part de l’effectif, nombre de groupes visé).
    fn doctrine(&self)->Vec<(&'static str,f64,usize)>{match self.era.as_str(){
        "1870"=>vec![("infantry",0.74,6),("cavalry",0.18,3),("navy",0.08,1)],
        "1914"=>vec![("infantry",0.76,6),("cavalry",0.1,2),("air",0.02,1),("navy",0.12,1)],
        "1939"=>vec![("infantry",0.52,6),("armor",0.14,4),("cavalry",0.04,2),("air",0.18,2),("navy",0.12,1)],
        _=>vec![("infantry",0.42,6),("armor",0.2,4),("cavalry",0.06,2),("air",0.15,2),("navy",0.08,1),("missile",0.04,2),("anti_missile",0.05,3)],
    }}
    pub(crate) fn id(&mut self)->u64{let id=self.next_id.max(1);self.next_id=id+1;id}
    /// Lieu du premier affrontement réel d’une guerre (combat, siège, frappe) : la bulle de guerre s’y affiche.
    pub(crate) fn mark_first_action(&mut self,campaign:u64,position:Point){if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==campaign&&c.first_action.is_none()){c.first_action=Some(position);}}
    pub(crate) fn report(&mut self,hour:u64,campaign:Option<u64>,country:&str,text:String){let id=self.id();self.reports.push(Report{id,hour,campaign,country:country.into(),text,briefing:None});if self.reports.len()>crate::history::REPORT_LIMIT{self.reports.remove(0);}}
    pub fn personnel(&self,code:&str)->f64{self.groups.iter().filter(|g|g.country==code&&g.status!="destroyed").map(|g|g.personnel).sum()}
    pub fn fighting(&self,a:&str,b:&str)->bool{self.campaigns.iter().any(|c|c.active&&((c.a==a&&c.b==b)||(c.a==b&&c.b==a)))}
    pub fn bankrupt(&self,code:&str)->bool{self.finances.iter().any(|f|f.country==code&&f.status=="default")}
    pub fn initialize(&mut self,n:&Nation,e:&Economy,regions:&[Region],cities:&std::sync::Arc<Value>,hour:u64){
        if self.city_control_version<2 && self.initialized {
            let mut seen=std::collections::HashMap::new();let mut aliases=std::collections::HashMap::new();
            self.cities.retain(|city|{let key=(city.region_id,city.name.clone());if let Some(id)=seen.get(&key){aliases.insert(city.id,*id);false}else{seen.insert(key,city.id);true}});
            for battle in &mut self.battles{if let Some(id)=aliases.get(&battle.city){battle.city=*id;}}
            for group in &mut self.groups{if let Some(plan)=&mut group.ai_plan{if let Some(id)=plan.city.and_then(|id|aliases.get(&id)){plan.city=Some(*id);}}if let Some(target)=&mut group.attack_target{if target.kind=="city"{if let Some(id)=aliases.get(&target.id){target.id=*id;}}}}
            let mut active=std::collections::HashSet::new();for battle in &mut self.battles{if battle.status=="active"&&!active.insert((battle.campaign,battle.city,battle.attacker.clone())){battle.status="ended".into();battle.ended_hour=Some(hour);}}
        }
        if self.combat_flow_version<1 {
            // The former capitulation pause could erase a manual target and
            // leave the unit idle forever. Repair only those old suspended wars.
            let countries:std::collections::HashSet<_>=self.campaigns.iter().filter(|c|c.active&&c.capitulated.is_some()).flat_map(|c|[c.a.clone(),c.b.clone()]).collect();
            for g in self.groups.iter_mut().filter(|g|countries.contains(&g.country)&&!g.automatic&&g.attack_target.is_none()&&g.destination.is_none()&&g.status=="ready"){g.automatic=true;g.ai_plan=None;}
            self.combat_flow_version=1;
        }
        if self.combat_flow_version<2 {
            // Restore idle player formations left in manual mode by completed orders in older saves.
            let at_war=self.campaigns.iter().any(|c|c.active&&(c.a==e.profile.code||c.b==e.profile.code));
            if at_war{for g in self.groups.iter_mut().filter(|g|g.country==e.profile.code&&!g.automatic&&g.attack_target.is_none()&&g.destination.is_none()&&g.status=="ready"&&!n.counterpowers.revolts.iter().any(|r|r.status=="active"&&r.group==Some(g.id))){g.automatic=true;g.ai_plan=None;}}
            self.combat_flow_version=2;
        }
        for a in &mut self.arsenals{if !a.unified_stock{a.missiles=a.missiles.saturating_add(a.interceptors);a.interceptors=0;a.unified_stock=true;}}
        for factory in &mut self.factories{if factory.resource=="interceptors"{factory.resource="missiles".into();}}
        self.atlas_cities=std::sync::Arc::clone(cities);self.neighboring_regions(regions);
        let mut urban=std::collections::HashMap::<u32,f64>::new();for f in cities["features"].as_array().into_iter().flatten(){if let Some(id)=f["properties"]["REGION_ID"].as_u64(){let population=f["properties"]["POP_MAX"].as_f64().unwrap_or(0.).max(0.);*urban.entry(id as u32).or_default()+=population;}}
        let mut main_town=std::collections::HashMap::<u32,(f64,Point)>::new();for f in cities["features"].as_array().into_iter().flatten(){if let (Some(id),Some(x),Some(y))=(f["properties"]["REGION_ID"].as_u64(),f["geometry"]["coordinates"][0].as_f64(),f["geometry"]["coordinates"][1].as_f64()){let population=f["properties"]["POP_MAX"].as_f64().unwrap_or(0.);let entry=main_town.entry(id as u32).or_insert((-1.,[x,y]));if population>entry.0{*entry=(population,[x,y]);}}}
        // Ancre de la province, où se tiennent les divisions : son centre, sinon sa ville principale.
        self.region_weights=regions.iter().map(|r|RegionWeight{region_id:r.id,country:r.adm0_a3.clone(),name:r.label(),weight:urban.get(&r.id).copied().unwrap_or(0.)+50_000.,position:r.center.or_else(||main_town.get(&r.id).map(|v|v.1))}).collect();
        self.region_index=self.region_weights.iter().enumerate().map(|(i,r)|(r.region_id,i)).collect();
        self.load_zones();
        if self.initialized{if self.city_control_version<1{for city in &mut self.cities{if city.controlled_by.is_none(){if let Some(control)=n.controls.iter().find(|v|v.region_id==city.region_id&&v.occupied&&v.original==city.country){city.controlled_by=Some(control.owner.clone());city.occupied_since=Some(hour);}}}}self.city_control_version=2;if !n.development.initialized{for c in self.campaigns.iter_mut().filter(|c|c.active){c.last_report_hour=Some(hour);c.report_losses_a=c.losses_a;c.report_losses_b=c.losses_b;c.report_civilians=c.civilians;}}return;}self.initialized=true;self.city_control_version=2;self.next_id=1;
        let mut countries:Vec<_>=n.relations.iter().map(|r|(r.code.clone(),r.population)).collect();countries.push((e.profile.code.clone(),n.demography.population));
        for (code,pop) in countries{
            let initial_missiles=if self.historical(){0}else if code==e.profile.code{(pop/1_000_000.).clamp(2.,150.) as u32+(pop/500_000.).clamp(4.,300.) as u32}else{
                let gdp=n.relations.iter().find(|r|r.code==code).map(|r|r.gdp).unwrap_or(0.);
                crate::country_ai::missile_reserve_target(gdp,pop)
            };
            self.arsenals.push(Arsenal{country:code.clone(),missiles:initial_missiles,interceptors:0,unified_stock:true});self.finances.push(Finance{country:code.clone(),status:"solvent".into(),distressed_days:0,defaults:0,penalty_until:0});
            let mut towns:Vec<_>=cities["features"].as_array().into_iter().flatten().filter(|f|f["properties"]["ADM0_A3"].as_str()==Some(code.as_str())).collect();towns.sort_by(|a,b|b["properties"]["POP_MAX"].as_f64().unwrap_or(0.).total_cmp(&a["properties"]["POP_MAX"].as_f64().unwrap_or(0.)));
            for town in towns.iter().take(5){let p=&town["properties"];let Some(x)=town["geometry"]["coordinates"][0].as_f64()else{continue;};let Some(y)=town["geometry"]["coordinates"][1].as_f64()else{continue;};let id=self.id();self.cities.push(City{id,place_id:p["PLACE_ID"].as_u64().unwrap_or(0),country:code.clone(),name:p["NAME"].as_str().unwrap_or("Ville").into(),region_id:p["REGION_ID"].as_u64().unwrap_or(0) as u32,position:[x,y],population:p["POP_MAX"].as_f64().unwrap_or(0.).min(pop).max(0.),damage:0.,controlled_by:None,occupied_since:None});}
            let anchor=towns.first().and_then(|town|Some([town["geometry"]["coordinates"][0].as_f64()?,town["geometry"]["coordinates"][1].as_f64()?]));
            let mut home_regions:Vec<_>=regions.iter().filter(|r|n.owner(r)==code&&r.center.is_some()&&anchor.is_none_or(|p|distance(p,r.center.unwrap())<2500.)).collect();
            home_regions.sort_by(|a,b|urban.get(&b.id).copied().unwrap_or(0.).total_cmp(&urban.get(&a.id).copied().unwrap_or(0.)).then(a.id.cmp(&b.id)));
            if home_regions.is_empty(){continue;}
            let mut bases=vec![];for region in home_regions.iter().take(if pop>=10_000_000.{6}else{3}){
                let position=towns.iter().find(|t|t["properties"]["REGION_ID"].as_u64()==Some(u64::from(region.id))).and_then(|t|Some([t["geometry"]["coordinates"][0].as_f64()?,t["geometry"]["coordinates"][1].as_f64()?])).unwrap_or(region.center.unwrap());
                let id=self.id();self.bases.push(Base{id,country:code.clone(),name:format!("Base de {}",region.label()),region_id:region.id,position,health:100.,ready_hour:hour});bases.push(id);
            }
            let army=self.baseline(&code,pop);
            // Divisions réparties d’abord dans les zones frontalières, puis dans les zones des provinces les plus peuplées.
            let provinces:Vec<u32>=home_regions.iter().map(|r|r.id).collect();let sites=self.starting_sites(&code,&provinces);
            for (branch,share,wanted) in self.doctrine(){
                if crate::divisions::is_ground(branch){self.starting_divisions(&code,branch,army*share,&sites,&bases,hour);continue;}
                let parts=wanted.min(bases.len()).min(((army*share/100.).floor() as usize).max(1));
                for slot in 0..parts{let base=self.bases.iter().find(|b|b.id==bases[slot%bases.len()]).unwrap().clone();let personnel=army*share/parts as f64;let id=self.id();self.groups.push(Group{id,country:code.clone(),name:format!("{} · {}",branch_label(branch),base.name),branch:branch.into(),personnel,nominal:personnel,equipment:equipment(branch,personnel),position:base.position,destination:None,destination_region:None,attack_target:None,stationed_since:None,movement_history:vec![],organization:1.,ai_plan:None,base_id:base.id,automatic:true,ready_hour:hour,cooldown:hour,status:"ready".into(),region_id:base.region_id,route:vec![],progress:0.,attack_zone:None,zone_id:0,destination_zone:None,army:None});}
            }

        }
        self.processed_units=n.military.units.iter().map(|u|u.id).collect();self.legacy_losses=n.military.total_losses;
    }
    fn base_site(&self,region:&Region)->Option<Point>{
        let center=region.center?;
        let existing:Vec<_>=self.bases.iter().filter(|b|b.region_id==region.id&&b.health>0.).map(|b|b.position).collect();
        if existing.is_empty(){return Some(center);}
        let mut sites=vec![center];
        for town in self.atlas_cities["features"].as_array().into_iter().flatten().filter(|f|f["properties"]["REGION_ID"].as_u64()==Some(u64::from(region.id))).take(32){if let (Some(x),Some(y))=(town["geometry"]["coordinates"][0].as_f64(),town["geometry"]["coordinates"][1].as_f64()){sites.push([x,y]);}}
        for ring in 1..=12{for direction in 0..12{let angle=direction as f64*std::f64::consts::TAU/12.;let radius=ring as f64*0.025;let point=[center[0]+angle.cos()*radius/center[1].to_radians().cos().abs().max(0.15),center[1]+angle.sin()*radius];if region.geometry.as_ref().is_some_and(|geometry|contains(geometry,point)){sites.push(point);}}}
        sites.into_iter().filter(|p|p[0].abs()<=180.&&p[1]>=-60.&&p[1]<=84.&&region.geometry.as_ref().is_none_or(|geometry|contains(geometry,*p))).max_by(|a,b|{let clearance=|p:Point|existing.iter().map(|v|distance(*v,p)).fold(f64::INFINITY,f64::min);clearance(*a).total_cmp(&clearance(*b))})
    }
    pub fn act(&mut self,n:&mut Nation,e:&mut Economy,regions:&[Region],hour:u64,decision:Decision)->Result<String,&'static str>{
        let code=e.profile.code.clone();
        match decision{Decision::Industry{decision}=>self.industry_act(n,e,regions,hour,decision),
            Decision::ForceObjectives{personnel,targets}=>self.set_force_objectives(n,e,personnel,targets,hour),
            Decision::SetPersonnel{personnel}=>self.set_personnel(n,e,personnel,hour),
            Decision::RestoreOrganization=>{for group in self.groups.iter_mut().filter(|g|g.country==code&&g.status!="destroyed"){group.organization=1.;}self.report(hour,None,&code,"Organisation des unités nationales rétablie à 100 %.".into());Ok("Organisation des unités nationales rétablie à 100 %.".into())},
            Decision::ResumeOffensives=>self.resume_offensives(&code,hour),
            Decision::Attack{group,target_kind,target_id,quantity}=>self.order_attack(n,e,regions,group,&target_kind,target_id,quantity,hour),
            Decision::Stop{group}=>{let g=self.groups.iter_mut().find(|g|g.id==group&&g.country==code&&g.status!="destroyed").ok_or("Groupe national introuvable.")?;g.automatic=false;g.ai_plan=None;g.attack_target=None;g.destination=None;g.destination_region=None;g.destination_zone=None;g.route.clear();g.attack_zone=None;g.progress=0.;if g.ready_hour<=hour{g.status="ready".into();}Ok("Déplacement et poursuite arrêtés. Les tirs déjà engagés poursuivent leur mission.".into())},
            Decision::BuildBase{region_id,name}=>{let region=regions.iter().find(|r|r.id==region_id).ok_or("Province inconnue.")?;if n.owner(region)!=code||name.trim().is_empty()||name.chars().count()>80||self.bases.iter().filter(|b|b.country==code&&b.health>0.).count()>=12{return Err("Choisissez une province contrôlée, un nom de 1 à 80 caractères ; maximum douze bases.");}if self.bankrupt(&code){return Err("Restructurez la dette avant de financer une base.");}let p=self.base_site(region).ok_or("Position géographique indisponible.")?;let cost=e.gdp()*0.00005;e.transfer(cost);let id=self.id();self.bases.push(Base{id,country:code,name:name.trim().into(),region_id,position:p,health:100.,ready_hour:hour+168});Ok("Base financée : ouverture dans sept jours, position enregistrée sur la carte.".into())},
            Decision::Recruit{base,branch,personnel}=>{if !["infantry","armor","cavalry","air","navy","missile","anti_missile"].contains(&branch.as_str())||personnel<100||personnel>300_000{return Err("Choisissez un type de force et un effectif de 100 à 300 000 personnes.");}if equipment(&branch,f64::from(personnel))<1.{return Err("Effectif trop faible pour ce matériel : aviation 300, marine 1 500, lanceurs 200 personnes minimum.");}if self.groups.len()>=crate::divisions::MAX_GROUPS||self.groups.iter().filter(|g|g.country==code&&g.status!="destroyed").count()>=300{return Err("Limite de 300 groupes nationaux atteinte.");}if self.personnel(&code)+f64::from(personnel)+n.military.reserves>self.army_ceiling(&code,hour){return Err("Plafond militaire du traité dépassé.");}if self.personnel(&code)+f64::from(personnel)+n.military.reserves>(n.demography.population-self.territorial_impacts.iter().find(|v|v.country==code).map(|v|v.unavailable_population).unwrap_or(0.))*0.10{return Err("Les forces et réserves dépasseraient 10 % de la population disponible.");}if self.bankrupt(&code){return Err("Le recrutement attend une restructuration de la dette.");}// Divisions terrestres : elles se forment à la capitale ; les autres forces, à la base choisie.
                let ground=crate::divisions::is_ground(&branch);let home=if ground{self.capital(n,&code)}else{None};
                let b=self.bases.iter().find(|b|b.id==base&&b.country==code&&b.health>0.&&b.ready_hour<=hour).or_else(||home.and(self.bases.iter().find(|b|b.country==code&&b.health>0.))).cloned();
                if b.is_none()&&home.is_none(){return Err("Base nationale disponible requise.");}
                let (spawn,spawn_region,spawn_base)=match (home,&b){(Some((p,r)),_)=>(p,r,b.as_ref().map(|v|v.id).unwrap_or(0)),(None,Some(v))=>(v.position,v.region_id,v.id),(None,None)=>unreachable!()};
                let cost=f64::from(personnel)*match branch.as_str(){"infantry"=>0.025,"armor"=>0.06,"cavalry"=>0.04,"navy"=>0.15,_=>0.1};if cost>e.gdp()*0.03{return Err("Ce recrutement dépasse 3 % du PIB. Réduisez l’effectif.");}e.transfer(cost);// Forces terrestres : autant de divisions complètes que l’effectif en contient (10 000 hommes chacune).
                let parts=if ground{(f64::from(personnel)/crate::divisions::DIVISION_SIZE).round().max(1.) as usize}else{1};let each=f64::from(personnel)/parts as f64;
                if self.groups.len()+parts>crate::divisions::MAX_GROUPS{return Err("Limite des groupements atteinte ; réduisez le recrutement.");}
                for _ in 0..parts{let id=self.id();let ordinal=self.groups.iter().filter(|g|g.country==code&&g.branch==branch).count()+1;let name=if ground{crate::divisions::division_name(&branch,ordinal)}else{format!("{} #{id}",branch_label(&branch))};self.groups.push(Group{id,country:code.clone(),name,equipment:equipment(&branch,each),branch:branch.clone(),personnel:each,nominal:each,position:spawn,destination:None,destination_region:None,attack_target:None,stationed_since:None,movement_history:vec![],organization:1.,ai_plan:None,base_id:spawn_base,automatic:true,ready_hour:hour+720,cooldown:hour,status:"training".into(),region_id:spawn_region,route:vec![],progress:0.,attack_zone:None,zone_id:0,destination_zone:None,army:None});}
                Ok(if ground{format!("{parts} division{} financée{} : effectif réservé dans la population, disponible{} dans trente jours.",if parts>1{"s"}else{""},if parts>1{"s"}else{""},if parts>1{"s"}else{""})}else{"Formation financée : effectif réservé dans la population, disponible dans trente jours.".into()})},
            Decision::BuyMissiles{resource,quantity}=>{if !["missiles","interceptors"].contains(&resource.as_str())||quantity==0||quantity>10_000{return Err("Commande de 1 à 10 000 missiles.");}if self.bankrupt(&code){return Err("Les achats d’armement attendent la restructuration.");}let cost=f64::from(quantity)*2.;if cost>e.gdp()*0.02{return Err("L’achat dépasse 2 % du PIB.");}let a=self.arsenals.iter_mut().find(|a|a.country==code).ok_or("Arsenal indisponible.")?;if a.missiles.saturating_add(quantity)>100_000{return Err("Stock maximal : 100 000 missiles.");}a.missiles+=quantity;e.transfer(cost);Ok("Achat comptabilisé ; missiles disponibles pour les frappes et la défense antimissile.".into())},
            Decision::Move{group,region_id,position} if self.groups.iter().any(|g|g.id==group&&crate::divisions::is_ground(&g.branch))=>{
                let zone=match position{Some(p)=>self.zone_near(region_id,p),None=>self.main_zone(region_id)}.ok_or("Province inconnue.")?;
                self.command_division(n,&code,group,zone,hour)
            },
            Decision::Move{group,region_id,position}=>{let region=regions.iter().find(|r|r.id==region_id).ok_or("Province inconnue.")?;let owner=n.owner(region);if owner!=code&&!self.fighting(&code,owner){return Err("Le déplacement terrestre exige un territoire contrôlé ou un pays en guerre avec vous.");}let point=position.or(region.center).ok_or("Destination indisponible.")?;if !point.iter().all(|x|x.is_finite())||point[1]< -60.||point[1]>84.||point[0]< -180.||point[0]>180.||!region.geometry.as_ref().is_some_and(|g|contains(g,point)){return Err("Le point doit appartenir à la province sélectionnée.");}let g=self.groups.iter_mut().find(|g|g.id==group&&g.country==code&&g.status!="destroyed").ok_or("Groupe national introuvable.")?;if g.ready_hour>hour||g.cooldown>hour{return Err("Le groupe est en formation ou en mission.");}g.automatic=false;g.ai_plan=None;g.attack_target=None;g.destination=Some(point);g.destination_region=Some(region_id);g.status="moving".into();Ok("Destination enregistrée ; le groupe se déplacera à chaque heure de jeu. Le commandement automatique reprend à l’arrivée.".into())},
            Decision::Sail{group,position}=>{if !position.iter().all(|v|v.is_finite())||position[0].abs()>180.||position[1]< -60.||position[1]>84.||regions.iter().any(|r|r.geometry.as_ref().is_some_and(|g|contains(g,position))){return Err("Choisissez une destination en mer, hors des pôles.");}let g=self.groups.iter_mut().find(|g|g.id==group&&g.country==code&&g.branch=="navy"&&g.status!="destroyed").ok_or("Un groupe naval national est nécessaire pour un déplacement en mer.")?;if g.ready_hour>hour||g.cooldown>hour{return Err("La flotte est en formation ou en mission.");}g.automatic=false;g.ai_plan=None;g.attack_target=None;g.destination=Some(position);g.destination_region=None;g.status="moving".into();Ok("Destination maritime enregistrée ; le commandement automatique reprend à l’arrivée.".into())},
            Decision::Automatic{group,enabled}=>{let g=self.groups.iter_mut().find(|g|g.id==group&&g.country==code&&g.status!="destroyed").ok_or("Groupe inconnu.")?;g.automatic=enabled;g.ai_plan=None;g.attack_target=None;if enabled{g.army=None;}if !enabled{g.destination=None;g.destination_region=None;g.destination_zone=None;g.route.clear();g.attack_zone=None;g.progress=0.;if ["moving","attacking"].contains(&g.status.as_str()){g.status="ready".into();}}Ok(if enabled{"Commandement autonome rétabli."}else{"Ordres suspendus : le groupe attend vos instructions."}.into())},
            Decision::Bombard{group,target_kind,target_id,quantity}=>{if self.bankrupt(&code){return Err("Stocks seuls insuffisants : financez une restructuration avant une nouvelle opération offensive.");}let message=self.order_strike(n,e,&code,group,&target_kind,target_id,quantity,hour)?;if let Some(g)=self.groups.iter_mut().find(|g|g.id==group){g.automatic=false;g.ai_plan=None;g.destination=None;g.destination_region=None;g.status="firing".into();}Ok(message)},
            Decision::Peace{target,terms,region_ids,amount}=>{
                if terms=="annex"&&region_ids.iter().any(|id|!regions.iter().any(|r|r.id==*id&&(n.owner(r)==target||n.controls.iter().any(|c|c.region_id==*id&&c.occupied&&c.original==target&&c.owner==code)))){return Err("Les provinces demandées doivent appartenir à l’adversaire ou être occupées par votre armée à ses dépens.");}
                if terms=="cede"&&region_ids.iter().any(|id|!regions.iter().any(|r|r.id==*id&&n.controls.iter().find(|c|c.region_id==*id).map(|c|if c.occupied{c.original.as_str()}else{c.owner.as_str()}).unwrap_or(&r.adm0_a3)==code)){return Err("Vous ne pouvez céder que vos propres provinces.");}
                let claims=self.claims_for(n,if terms=="cede"{&code}else{&target},&region_ids);self.propose_peace(n,e,&target,&terms,region_ids,claims,amount,hour)
            },
            Decision::InspectCity{place_id}=>{
                if self.cities.iter().any(|c|c.place_id==place_id&&place_id>0){return Ok("Ville sélectionnée.".into());}
                let f=self.atlas_cities["features"].as_array().into_iter().flatten().find(|f|f["properties"]["PLACE_ID"].as_u64()==Some(place_id)&&place_id>0).ok_or("Ville absente de l’atlas local.")?.clone();
                let p=&f["properties"];let region_id=p["REGION_ID"].as_u64().ok_or("Province indisponible.")? as u32;let original=p["ADM0_A3"].as_str().ok_or("Pays indisponible.")?;
                let country=n.controls.iter().find(|c|c.region_id==region_id).map(|c|if c.occupied{c.original.as_str()}else{c.owner.as_str()}).unwrap_or(original).to_owned();let pop=if country==e.profile.code{n.demography.population}else{n.relations.iter().find(|r|r.code==country).map(|r|r.population).ok_or("Ce territoire n’a pas de profil national dans le scénario.")?};
                let x=f["geometry"]["coordinates"][0].as_f64().ok_or("Coordonnées absentes.")?;let y=f["geometry"]["coordinates"][1].as_f64().ok_or("Coordonnées absentes.")?;
                if self.cities.len()>=15000{return Err("Limite des villes suivies dans les opérations atteinte.");}
                let controlled_by=n.controls.iter().find(|v|v.region_id==region_id&&v.occupied&&v.owner!=country).map(|v|v.owner.clone());let occupied_since=controlled_by.as_ref().map(|_|hour);
                let id=self.id();self.cities.push(City{id,place_id,country,name:p["NAME"].as_str().unwrap_or("Ville").into(),region_id,position:[x,y],population:p["POP_MAX"].as_f64().unwrap_or(0.).min(pop).max(0.),damage:0.,controlled_by,occupied_since});Ok("Ville géographique ajoutée au suivi des opérations.".into())
            },
            Decision::Surrender{target}=>self.surrender(n,e,&target,hour),
            Decision::ReplyTreaty{id,accept}=>self.reply_treaty(n,e,id,accept,hour),
            Decision::Restructure=>self.restructure(n,e,hour),
            Decision::MoveDivision{group,zone}=>self.command_division(n,&code,group,zone,hour),
            Decision::CreateArmy{groups,name}=>self.create_army(&code,&groups,name),
            Decision::JoinArmy{army,groups}=>self.join_army(&code,army,&groups),
            Decision::DisbandArmy{army}=>self.disband_army(&code,army),
            Decision::AssignArmy{army,country}=>self.assign_army(n,e,&code,army,country,hour),
            Decision::MoveArmy{army,zone}=>self.move_army(n,&code,army,zone,hour),
            Decision::ArmyOffensive{army,enabled}=>self.army_offensive(n,e,&code,army,enabled,hour),
            Decision::ArmyReinforce{army,enabled}=>self.army_reinforce(&code,army,enabled),
            Decision::Land{groups,zone}=>{let control=self.controllers(n);self.order_landing(&control,&code,&groups,zone,hour,false)},
        }
    }
    pub(crate) fn claims_for(&self,n:&Nation,target:&str,ids:&[u32])->Vec<Claim>{
        let owned=|r:&RegionWeight|n.controls.iter().find(|c|c.region_id==r.region_id).map(|c|c.owner.as_str()).unwrap_or(r.country.as_str())==target||n.controls.iter().any(|c|c.region_id==r.region_id&&c.occupied&&c.original==target);
        let total=self.region_weights.iter().filter(|r|owned(r)).map(|r|r.weight).sum::<f64>().max(1.);
        self.region_weights.iter().filter(|r|ids.contains(&r.region_id)).map(|r|Claim{region_id:r.region_id,name:r.name.clone(),original:r.country.clone(),share:r.weight/total}).collect()
    }
    pub fn order_strike(&mut self,n:&mut Nation,e:&mut Economy,actor:&str,group:u64,kind:&str,target:u64,quantity:u32,hour:u64)->Result<String,&'static str>{
        if self.arms_restricted(actor,hour){return Err("Le traité suspend les frappes offensives ; les missiles restent disponibles pour l’interception défensive.");}
        if !["city","base","group"].contains(&kind)||quantity==0||quantity>50||self.missions.iter().filter(|m|m.status=="pending").count()>=100{return Err("Cible inconnue, limite de cinquante projectiles ou de cent missions en cours.");}
        let (country,point)=match kind{"city"=>self.cities.iter().find(|v|v.id==target).map(|v|(v.controller().to_owned(),v.position)),"base"=>self.bases.iter().find(|v|v.id==target&&v.health>0.).map(|v|(v.country.clone(),v.position)),_=>self.groups.iter().find(|v|v.id==target&&v.status!="destroyed").map(|v|(v.country.clone(),v.position))}.ok_or("Cette cible n’est plus disponible.")?;
        if !self.fighting(actor,&country){return Err("Une opération offensive nécessite une guerre active avec le propriétaire de la cible.");}
        let g=self.groups.iter().find(|g|g.id==group&&g.country==actor&&g.status!="destroyed").ok_or("Groupe introuvable.")?.clone();
        if !["missile","air","navy"].contains(&g.branch.as_str())||g.ready_hour>hour||g.cooldown>hour||g.equipment<1.{return Err("Choisissez une unité aérienne, navale ou lance-missiles disponible et équipée.");}
        let range=(match g.branch.as_str(){"missile"=>3500.,"air"=>1800.,_=>900.})*if actor==e.profile.code&&n.development.has("advanced_propulsion"){1.2}else{1.};if distance(g.position,point)>range{return Err("La cible est hors de portée du groupe. Rapprochez-le sur la carte.");}
        let a=self.arsenals.iter_mut().find(|a|a.country==actor).ok_or("Arsenal indisponible.")?;if a.missiles<quantity{return Err("Stock de missiles insuffisant.");}let cost=f64::from(quantity)*0.2;if actor==e.profile.code{if cost>e.gdp()*0.01{return Err("Coût d’opération excessif.");}e.transfer(cost);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==actor){r.debt+=cost;}a.missiles-=quantity;
        if let Some(c)=self.campaigns.iter_mut().find(|c|c.active&&((c.a==actor&&c.b==country)||(c.b==actor&&c.a==country))){if c.a==actor{c.war_data.missiles_fired_a+=u64::from(quantity);}else{c.war_data.missiles_fired_b+=u64::from(quantity);}}
        if self.missions.len()>=300{if let Some(i)=self.missions.iter().position(|m|m.status!="pending"){self.missions.remove(i);}}
        let id=self.id();let execute_hour=hour+if g.branch=="missile"{1}else{6};self.missions.push(Mission{id,actor:actor.into(),group,target_kind:kind.into(),target_id:target,target_country:country,origin:Some(g.position),position:point,quantity,execute_hour,status:"pending".into(),intercepted:0,killed:0.,civilians:0.});if let Some(g)=self.groups.iter_mut().find(|v|v.id==group){g.cooldown=execute_hour+12;}
        Ok(format!("Mission #{id} engagée : exécution dans {} heures. Les défenses antimissiles peuvent intercepter les projectiles.",execute_hour-hour))
    }
    pub(crate) fn casualties(&mut self,n:&mut Nation,e:&mut Economy,country:&str,people:f64,civilian:bool){
        let pop=if country==e.profile.code{n.demography.population}else{n.relations.iter().find(|r|r.code==country).map(|r|r.population).unwrap_or(0.)};let people=people.max(0.).min((pop-1.).max(0.));
        if people<=0.{return;}
        // Working-age participation is approximated at 60%; emergency support costs 0.01 million per death.
        // Soldat tué : pensions, indemnités et formation de son remplaçant s'ajoutent aux secours d'urgence.
        let output_factor=(1.-0.6*people/pop.max(1.)).max(0.01);let response_cost=people*if civilian{0.01}else{SOLDIER_LOSS_COST*self.cost_scale()};
        if country==e.profile.code{n.demography.population-=people;n.demography.deaths+=people;e.real_gdp=(e.real_gdp*output_factor).max(1.);e.transfer(response_cost);if civilian{n.military.civilian_losses+=people}else{n.military.total_losses+=people;self.legacy_losses=n.military.total_losses;}}
        else if let Some(r)=n.relations.iter_mut().find(|r|r.code==country){r.population=(r.population-people).max(1.);r.gdp=(r.gdp*output_factor).max(1.);r.debt+=response_cost;}
    }
    pub fn valid(&self)->bool{self.force_plan.valid()&&(!self.initialized||self.next_id>0)&&self.bases.len()<=1200&&self.groups.len()<=crate::divisions::MAX_GROUPS&&self.cities.len()<=15000&&self.missions.len()<=300&&self.campaigns.len()<=128&&self.treaties.len()<=256&&self.reports.len()<=160&&self.battles.len()<=crate::divisions::BATTLE_LIMIT&&self.armies.len()<=256&&self.landings.len()<=400&&self.zone_control.len()<=20_000&&self.finances.len()<=300&&self.ai_countries.len()<=300&&self.factories.len()<=9000&&self.depots.len()<=300&&self.arms_sales.len()<=80&&self.factories.iter().all(|f|[f.capacity,f.produced,f.buffer].iter().all(|v|v.is_finite()&&*v>=0.)&&f.capacity>0.&&f.capacity<=200.&&["fuel","ammunition","missiles","interceptors"].contains(&f.resource.as_str()))&&self.arms_sales.iter().all(|s|[s.quantity,s.unit_price].iter().all(|v|v.is_finite()&&*v>0.))&&self.bases.iter().all(|b|b.health.is_finite()&&(0.0..=100.0).contains(&b.health))&&self.groups.iter().all(|g|[g.personnel,g.nominal,g.equipment].iter().all(|v|v.is_finite()&&*v>=0.)&&g.position.iter().all(|v|v.is_finite())&&g.progress.is_finite()&&g.route.len()<=1000&&g.organization.is_finite()&&(0.0..=1.0).contains(&g.organization)&&g.ai_plan.as_ref().is_none_or(|p|p.position.iter().all(|v|v.is_finite())&&p.review_hour>=p.decided_hour))}
}
pub(crate) fn equipment(branch:&str,people:f64)->f64{(people/match branch{"infantry"=>1.,"armor"=>50.,"cavalry"=>100.,"air"=>300.,"navy"=>1500.,_=>200.}).floor()}













