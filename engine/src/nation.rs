//! Deterministic game assumptions, not demographic forecasts or real diplomatic positions.
use crate::{clock::Country, economy::{Economy, Policy, Profile}};
use serde::{Deserialize, Serialize};
use crate::presidency::Presidency;

// Le coût d'une guerre en dette vient de ses pertes (soldats tués, matériel détruit : operations.rs et war_reports.rs),
// de l'occupation (production perdue : war_economy.rs) et des recrues achetées, pas du seul fait d'être en guerre.
/// Points de croissance annuelle perdus : 1 en guerre, plus 2 par armée de paix supplémentaire (les mobilisés quittent l'emploi).
const WAR_GROWTH_BASE:f64=2.5;
/// Effort de guerre du joueur, en points de PIB (dépenses), de croissance et d'inflation par an.
/// `war_pressure` vaut 0 à 2 selon la taille des adversaires ; la mobilisation 0 à 3.
const WAR_SPENDING:f64=1.5;
const WAR_MOBILIZATION_SPENDING:f64=2.;
const WAR_GROWTH_PLAYER:f64=2.;
const WAR_INFLATION:f64=1.8;
const WAR_MOBILIZATION_INFLATION:f64=1.2;
/// Perte de croissance annualisée (points) d'un pays selon la part occupée et détruite de son territoire.
const OCCUPATION_GROWTH_DRAG:f64=40.;
const WAR_GROWTH_DRAG:f64=2.;
use crate::{electricity::{Grid,GridPolicy},institutions::{Institutions,Decision as InstitutionalDecision}};
use crate::military::{Military,Decision as MilitaryDecision};
use crate::society::{Society,Decision as SocialDecision};
use crate::political::{Political,Decision as PoliticalDecision};
use crate::europe::{EuropeanUnion,Decision as EuropeanDecision};

#[derive(Clone, Deserialize)]
pub struct Region {
    pub id: u32,
    pub adm0_a3: String,
    #[serde(default)] pub name: Option<String>,
    #[serde(default)] pub name_fr: Option<String>,
    #[serde(skip)] pub center: Option<[f64;2]>,
    #[serde(skip)] pub geometry: Option<serde_json::Value>,
}
#[derive(Deserialize)]
pub struct RegionFeature { pub properties: Region, #[serde(default)] pub geometry: Option<serde_json::Value> }
#[derive(Deserialize)]
pub struct RegionCatalog { pub features: Vec<RegionFeature> }
impl Region { pub fn label(&self) -> String { self.name_fr.clone().filter(|s| !s.is_empty()).or_else(||self.name.clone()).unwrap_or_else(||format!("Province {}",self.id)) } }

#[derive(Clone, Serialize, Deserialize)]
pub struct Party {
    pub id: String, pub name: String, pub leader: String, pub line: String,
    pub seats: u32, pub relation: f64, pub coalition: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Bill {
    pub id: u64, pub submitted_hour: u64, pub vote_hour: u64, pub status: String,
    pub yes: u32, pub no: u32, pub voters: Vec<String>, pub policy: Policy,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Relation {
    pub code: String, pub name: String, pub continent: String, pub currency: String,
    pub trust: f64, pub trade: f64, pub security: f64, pub meeting_until: u64,
    pub trade_agreement: bool, pub alliance: bool, pub sanctions: bool,
    pub gdp: f64, pub debt: f64, pub population: f64, pub growth: f64,
    pub inflation: f64, pub unemployment: f64, pub revenue_ratio: f64, pub spending_ratio: f64,
    pub interest_ratio: f64, pub reference_gdp: f64,
    /// Croissance réelle effective du dernier jour : guerre, sanctions et occupation comprises.
    #[serde(default)] pub effective_growth: Option<f64>,
}
impl Relation { pub fn score(&self) -> f64 { (self.trust*0.5+self.trade*0.25+self.security*0.25).clamp(-100.,100.) } }
#[derive(Clone, Serialize, Deserialize)]
pub struct Meeting {
    pub id: u64, pub target: String, pub kind: String, pub subject: String,
    pub requested_hour: u64, pub response_hour: u64, pub hour: u64, pub status: String,
    #[serde(default)] pub dialogue: Vec<crate::appointments::DialogueLine>,
    #[serde(default)] pub discussed: Vec<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct War {
    pub target: String, pub region_id: u32, pub region_name: String,
    pub started_hour: u64, pub progress: f64, pub losses: f64, pub active: bool, pub status: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Control {
    pub region_id: u32, pub name: String, pub original: String, pub owner: String, pub occupied: bool,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Offer {
    pub id: u64, pub target: String, pub region_id: u32, pub name: String,
    pub kind: String, pub amount: f64, pub response_hour: u64, pub status: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Bond { pub id: u64, pub amount: f64, pub rate: f64, pub issued_hour: u64, pub maturity_hour: u64, pub status: String }
#[derive(Clone, Serialize, Deserialize)]
pub struct Event { pub id: u64, pub hour: u64, pub kind: String, pub text: String }
#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NationalPolicy {
    pub family: f64, pub immigration_quota: f64, pub integration: f64,
    pub energy_investment: f64, pub nuclear_share: f64, pub renewable_share: f64,
    pub electricity_imports: f64,
}
impl Default for NationalPolicy {
    fn default() -> Self { Self {family:0., immigration_quota:0.25, integration:0.1, energy_investment:0.3, nuclear_share:30., renewable_share:35., electricity_imports:10.} }
}
impl NationalPolicy {
    pub fn validate(&self) -> Result<(), &'static str> {
        let ranges=[(self.family,0.,2.),(self.immigration_quota,0.,2.),(self.integration,0.,1.),(self.energy_investment,0.,3.),(self.nuclear_share,0.,90.),(self.renewable_share,0.,100.),(self.electricity_imports,0.,40.)];
        if ranges.iter().any(|(x,a,b)|!x.is_finite()||x<a||x>b)||self.nuclear_share+self.renewable_share>100. {return Err("Paramètres nationaux invalides : le mix électrique doit totaliser au maximum 100 %.");} Ok(())
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Demography {
    pub population: f64, pub birth_rate: f64, pub death_rate: f64,
    pub births: f64, pub deaths: f64, pub arrivals: f64, pub departures: f64,
    pub annual_births: f64, pub annual_deaths: f64, pub annual_arrivals: f64, pub annual_departures: f64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Energy {
    pub capacity: f64, pub production: f64, pub demand: f64, pub imports: f64,
    pub shortage: f64, pub price: f64, pub emissions: f64, pub nuclear_share: f64, pub renewable_share: f64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Nation {
    pub version: u32, pub next_id: u64, pub policy: NationalPolicy,
    pub parties: Vec<Party>, pub bills: Vec<Bill>, pub relations: Vec<Relation>,
    pub meetings: Vec<Meeting>, pub wars: Vec<War>, pub controls: Vec<Control>, pub offers: Vec<Offer>,
    pub bonds: Vec<Bond>, pub events: Vec<Event>, pub demography: Demography, pub energy: Energy,
    pub popularity: f64, pub stability: f64, pub initial_population: f64,
    #[serde(default)] pub fiscal_reference: Option<f64>,
    #[serde(default)] pub fiscal_pressure_seen: Option<f64>,
    #[serde(default)] pub fiscal_support: f64,
    pub initial_real_gdp: f64, pub initial_demand: f64, pub annual_extra_spending: f64,
    #[serde(default)] pub presidency: Presidency,
    #[serde(default)] pub grid: Grid,
    #[serde(default)] pub institutions: Institutions,
    #[serde(default)] pub military: Military,
    #[serde(default)] pub society: Society,
    #[serde(default)] pub political: Political,
    #[serde(default)] pub europe: EuropeanUnion,
    #[serde(default)] pub france_majority_applied: bool,
    #[serde(default)] pub world: crate::world::World,
    #[serde(default)] pub operations: crate::operations::Operations,
    #[serde(default)] pub development: crate::development::Development,
    #[serde(default)] pub counterpowers: crate::counterpowers::Counterpowers,
    #[serde(default)] pub alliances: crate::alliances::Alliances,
    #[serde(default)] pub diplomacy: crate::diplomacy::Diplomacy,
    /// Scénario de la partie : dirigeants d’époque et déclarations de guerre programmées.
    #[serde(default)] pub scenario: crate::scenarios::Active,
    /// Réaction internationale aux agressions et annexions du joueur.
    #[serde(default)] pub reactions: crate::reactions::Reactions,
}
#[derive(Deserialize)]
#[serde(tag="action",rename_all="snake_case",deny_unknown_fields)]
pub enum Action {
    Development {decision:crate::development::Decision},
    Counterpowers {decision:crate::counterpowers::Decision},
    Alliance {decision:crate::alliances::Decision},
    Deal {target:String,#[serde(default)]give:Vec<crate::diplomacy::Term>,#[serde(default)]ask:Vec<crate::diplomacy::Term>},
    Summit {id:u64,resolution:u64,vote:String},
    MeetingTerritory {id:u64,region_id:u32,kind:String,amount:f64},
    Meeting {target:String,kind:String,#[serde(default)]subject:String,#[serde(default)]delay:u64},
    MeetingDecision {id:u64,choice:String,delay:Option<u64>},
    ResetNotifications,
    Operations {decision:crate::operations::Decision},
    Coalition {party:String,join:bool},
    NationalPolicy {policy:NationalPolicy},
    Agreement {target:String,kind:String},
    Aid {target:String,amount:f64},
    War {target:String,region_id:u32},
    Peace {target:String},
    Territory {target:String,region_id:u32,kind:String,amount:f64},
    Borrow {amount:f64,years:u32},
    RespondIntervention {id:u64,choice:String},
    ElectricityPlan {national:NationalPolicy,policy:GridPolicy},
    BuildPower {kind:String,capacity:f64},
    CancelPower {id:u64},
    Institution {decision:InstitutionalDecision},
    Military {decision:MilitaryDecision},
    Society {decision:SocialDecision},
    Political {decision:PoliticalDecision},
    Europe {decision:EuropeanDecision},
}
fn hash(s:&str)->u64 { s.bytes().fold(0u64,|a,b|a.wrapping_mul(31).wrapping_add(u64::from(b))) }
fn status_label(value:&str)->&str {match value {"accepted"=>"accepté","refused"=>"refusé","postponed"=>"reporté","repaid"=>"remboursée","refinanced"=>"refinancée",_=>value}}
impl Nation {
    pub(crate) fn foreign_growth(&self,r:&Relation)->f64{
        let conflict=self.wars.iter().any(|w|w.target==r.code&&w.active)||self.operations.campaigns.iter().any(|c|c.active&&(c.a==r.code||c.b==r.code));
        let disruption=self.operations.territorial_impacts.iter().find(|v|v.country==r.code).map(|v|v.occupation+(1.-v.occupation)*v.damage*0.8).unwrap_or(0.);
        let mobilization=if conflict{(self.operations.personnel(&r.code)/self.operations.baseline(&r.code,r.population).max(1.)-1.).clamp(0.,3.)}else{0.};
        (r.growth+if r.trade_agreement{0.15}else{0.}-if r.sanctions{0.4}else{0.}-if conflict{WAR_GROWTH_BASE}else{0.}-mobilization*WAR_GROWTH_DRAG-disruption*OCCUPATION_GROWTH_DRAG).clamp(-40.,40.)
    }
    // Approximate a conflict's scale from the opponent's economy relative to ours.
    pub(crate) fn opponent_war_weight(&self,e:&Economy,target:&str)->f64{
        let Some(r)=self.relations.iter().find(|r|r.code==target)else{return 0.1;};
        let foreign_gdp=if r.currency==e.profile.currency{r.gdp}else if r.currency=="EUR"{r.gdp*1.1}else if e.profile.currency=="EUR"{r.gdp/1.1}else{r.gdp};
        (foreign_gdp/e.gdp().max(1.)).clamp(0.,1.).sqrt().clamp(0.05,1.)
    }
    fn war_pressure(&self,e:&Economy)->f64{
        let code=&e.profile.code;let mut opponents=std::collections::HashSet::<String>::new();
        for c in self.operations.campaigns.iter().filter(|c|c.active&&(c.a==*code||c.b==*code)){opponents.insert(if c.a==*code{c.b.clone()}else{c.a.clone()});}
        for w in self.wars.iter().filter(|w|w.active){opponents.insert(w.target.clone());}
        opponents.iter().map(|target|self.opponent_war_weight(e,target)).sum::<f64>().min(2.)
    }
    pub fn new(country:&Country, economy:&Economy, countries:&[Country], profiles:&[Profile], hour:u64)->Self {
        let seats=if country.code=="FRA" {577} else {300};
        let specs=[("civic","Alliance civique","Élise Marval","Centre et institutions",45,50.),("social","Union sociale","Noé Vallier","Services publics et solidarité",31,10.),("territory","Mouvement des territoires","Mina Corbel","Sécurité et souveraineté",24,-15.)];
        let mut assigned=0;
        let parties=specs.into_iter().enumerate().map(|(i,(id,name,leader,line,weight,relation))| { let weight=if country.code=="FRA" {[55,25,20][i]}else{weight}; let count=if i==2 {seats-assigned} else {seats*weight/100};assigned+=count; Party{id:id.into(),name:name.into(),leader:leader.into(),line:line.into(),seats:count,relation,coalition:i==0} }).collect();
        let relations=countries.iter().filter(|c|c.code!=country.code).filter_map(|c|profiles.iter().find(|p|p.code==c.code).map(|p| {
            let seed=hash(&format!("{}:{}",country.code,c.code));
            let trust=(seed%61) as f64-30.;
            Relation{code:c.code.clone(),name:c.name.clone(),continent:c.continent.clone(),currency:p.currency.clone(),trust,trade:if c.continent==country.continent {20.} else {0.},security:trust/2.,meeting_until:0,trade_agreement:false,alliance:false,sanctions:false,gdp:p.gdp_million,debt:p.gdp_million*p.debt_ratio/100.,population:p.population,growth:p.growth,inflation:p.inflation,unemployment:p.unemployment,revenue_ratio:p.revenue_ratio,spending_ratio:p.spending_ratio,interest_ratio:p.interest_ratio,reference_gdp:p.gdp_million,effective_growth:None}
        })).collect();
        let pop=economy.profile.population;
        let demand=(pop/1e6*(economy.gdp()*1e6/pop/10000.).clamp(1.,8.)*1.7).max(0.01);
        let mut nation=Self {version:1,next_id:1,policy:NationalPolicy::default(),parties,bills:vec![],relations,meetings:vec![],wars:vec![],controls:vec![],offers:vec![],bonds:vec![],events:vec![],demography:Demography{population:pop,birth_rate:11.,death_rate:9.,births:0.,deaths:0.,arrivals:0.,departures:0.,annual_births:pop*0.011,annual_deaths:pop*0.009,annual_arrivals:pop*0.0025,annual_departures:pop*0.001},energy:Energy{capacity:demand*1.03,production:demand*1.03,demand,imports:0.,shortage:0.,price:80.,emissions:demand*0.35*0.45,nuclear_share:30.,renewable_share:35.},popularity:50.,stability:70.,fiscal_reference:None,fiscal_pressure_seen:None,fiscal_support:0.,initial_population:pop,initial_real_gdp:economy.real_gdp,initial_demand:demand,annual_extra_spending:0.,presidency:Presidency::default(),grid:Grid::default(),institutions:Institutions::default(),military:Military::default(),society:Society::default(),political:Political::default(),europe:EuropeanUnion::default(),france_majority_applied:country.code=="FRA",world:crate::world::World::default(),operations:crate::operations::Operations::default(),development:crate::development::Development::default(),counterpowers:crate::counterpowers::Counterpowers::default(),alliances:crate::alliances::Alliances::default(),diplomacy:crate::diplomacy::Diplomacy::default(),scenario:crate::scenarios::Active::default(),reactions:crate::reactions::Reactions::default()};
        nation.log(hour,"scenario","Institutions, relations internationales, démographie et énergie initialisées avec des hypothèses de jeu. Les heures antérieures ne sont pas recalculées.");
        nation.refresh_grid(economy,hour,0.);
        nation.institutions.initialize(hour);
        nation.refresh_europe(economy,hour,0.);
        nation.refresh_military(economy,hour,0.);
        nation.refresh_presidency(economy,hour,0.);
        nation
    }
    fn id(&mut self)->u64 {let id=self.next_id;self.next_id+=1;id}
    pub(crate) fn log(&mut self,hour:u64,kind:&str,text:impl Into<String>) {let id=self.id();self.events.push(Event{id,hour,kind:kind.into(),text:text.into()});if self.events.len()>crate::history::EVENT_LIMIT {self.events.remove(0);}}
    pub fn majority(&self)->u32 {self.parties.iter().map(|p|p.seats).sum::<u32>()/2+1}
    pub fn coalition_seats(&self)->u32 {self.parties.iter().filter(|p|p.coalition).map(|p|p.seats).sum()}
    /// Sous l’Empire l’Assemblée est suspendue : l’exécutif n’a pas besoin de majorité.
    pub fn has_majority(&self)->bool {self.counterpowers.autocratic()||self.coalition_seats()>=self.majority()}
    pub fn submit_bill(&mut self,policy:Policy,economy:&mut Economy,hour:u64)->Result<(), &'static str> {
        if self.institutions.ended()||self.institutions.government!="active"||self.institutions.elections.iter().any(|v|v.status=="campaign"){return Err("Le dépôt ordinaire attend l’investiture. Ouvrez Parlement → Former le gouvernement pour les soutiens, la nomination et les commandes de temps ; un scrutin déjà en cours doit d’abord se terminer.");}
        if self.bills.iter().any(|b|["pending","executive_pending"].contains(&b.status.as_str()))||economy.pending.is_some(){return Err("Un texte attend déjà son vote ou son entrée en vigueur.");}
        if self.counterpowers.autocratic(){economy.queue(policy,hour)?;if let Some(decision)=economy.decisions.last_mut(){decision.description="Budget décidé par l’exécutif · application au prochain minuit".into();}self.log(hour,"constitution","Budget décidé par l’exécutif ; application au prochain minuit.");return Ok(());}
        let id=self.id();self.bills.push(Bill{id,submitted_hour:hour,vote_hour:hour+72,status:"pending".into(),yes:0,no:0,voters:vec![],policy});
        economy.policy_version+=1;
        if self.bills.len()>30 {self.bills.remove(0);}
        self.log(hour,"parliament","Projet fiscal et budgétaire déposé. Le Parlement votera dans 72 heures.");
        self.refresh_presidency(economy,hour,0.);Ok(())
    }
    pub fn owner<'a>(&'a self,region:&'a Region)->&'a str {self.controls.iter().find(|c|c.region_id==region.id).map(|c|c.owner.as_str()).unwrap_or(&region.adm0_a3)}
    pub(crate) fn set_control(&mut self,region_id:u32,name:String,original:String,owner:String,occupied:bool) {
        if let Some(c)=self.controls.iter_mut().find(|c|c.region_id==region_id){c.owner=owner;c.occupied=occupied;} else {self.controls.push(Control{region_id,name,original,owner,occupied});}
    }
    pub fn act(&mut self,action:Action,e:&mut Economy,country:&Country,regions:&[Region],hour:u64)->Result<(), &'static str> {
        if self.institutions.ended()&&!matches!(&action,Action::RespondIntervention{..}|Action::ResetNotifications){return Err("Votre mandat est terminé ; commencez une nouvelle partie depuis le menu.");}
        match action {
            Action::Development{decision}=>{let result=self.development.act(decision,hour)?;self.log(hour,"research",result);},
            Action::Counterpowers{decision}=>{let mut state=std::mem::take(&mut self.counterpowers);let result=state.act(self,e,hour,decision);self.counterpowers=state;self.log(hour,"constitution",result?);},
            Action::Deal{target,give,ask}=>{let text=self.conclude_deal(e,&country.code,target,give,ask,hour)?;self.log(hour,"diplomacy",text);},
            Action::Summit{id,resolution,vote}=>{let text=self.vote_summit(id,resolution,&vote,hour)?;self.log(hour,"diplomacy",text);},
            Action::Alliance{decision}=>{let mut state=std::mem::take(&mut self.alliances);let result=state.act(self,e,hour,decision);self.alliances=state;self.log(hour,"alliance",result?);},
            Action::MeetingTerritory{id,region_id,kind,amount}=>self.meeting_territory(id,region_id,&kind,amount,e,country,regions,hour)?,
            Action::ResetNotifications=>{for m in &mut self.presidency.inbox{m.status="archived".into();m.followup_hour=None;}for s in &mut self.presidency.signals{s.last_seen=hour;}self.log(hour,"presidency","Toutes les notifications ont été supprimées ; les alertes déjà traitées restent mémorisées pour éviter leur retour immédiat.");},
            Action::Operations{decision}=>{let mut operations=std::mem::take(&mut self.operations);let result=operations.act(self,e,regions,hour,decision);self.operations=operations;self.log(hour,"operations",result?);},
            Action::MeetingDecision{id,choice,delay}=>self.meeting_decision(id,&choice,delay,e,country,hour)?,
            Action::Europe{decision}=>{
                let mut europe=std::mem::take(&mut self.europe);
                let result=europe.act(self,e,hour,decision);self.europe=europe;
                self.log(hour,"europe",result?);
            },
            Action::Political{decision}=>{
                let mut political=std::mem::take(&mut self.political);
                let result=political.act(self,e,hour,decision);self.political=political;
                self.log(hour,"political",result?);
            },
            Action::Society{decision}=>{
                let mut society=std::mem::take(&mut self.society);
                let result=society.act(self,e,hour,decision);self.society=society;
                self.log(hour,"society",result?);
            },
            Action::Military{decision}=>{
                let mut military=std::mem::take(&mut self.military);
                let result=military.act(self,e,hour,decision);self.military=military;
                self.log(hour,"military",result?);
            },
            Action::ElectricityPlan{national,policy}=>{national.validate()?;policy.validate()?;self.policy=national;self.grid.policy=policy;self.log(hour,"electricity","Plan électrique enregistré : tarifs, réseau, sobriété et disponibilité des filières.");},
            Action::BuildPower{kind,capacity}=>{let note=self.grid.build(e,&kind,capacity,hour)?;self.log(hour,"electricity",note);},
            Action::CancelPower{id}=>{let note=self.grid.cancel(e,id)?;self.log(hour,"electricity",note);},
            Action::Institution{decision}=>{
                let mut institutions=std::mem::take(&mut self.institutions);
                let result=institutions.act(self,e,hour,decision);self.institutions=institutions;
                self.log(hour,"institutions",result?);
            },
            Action::RespondIntervention{id,choice}=>{
                self.presidency.reply(id,&choice,hour)?;
                let label=match choice.as_str(){"followup"=>"point de suivi demandé dans 24 heures","archive"=>"dossier archivé",_=>"rapport pris en compte"};
                self.log(hour,"presidency",format!("Intervention #{id} : {label}."));
            }
            Action::Meeting{target,kind,subject,..}=>{
                // L’entretien commence immédiatement : plus de demande, d’échéance ni de confirmation.
                let subject=subject.trim();
                let subject=if subject.is_empty(){"Relations bilatérales et coopération".to_owned()}else{subject.chars().take(160).collect()};
                let relation=match kind.as_str(){"country"=>self.relations.iter().find(|r|r.code==target).map(Relation::score),"party"=>self.parties.iter().find(|p|p.id==target).map(|p|p.relation),_=>None}.ok_or("Interlocuteur inconnu.")?;
                if kind=="country"&&(self.wars.iter().any(|w|w.active&&w.target==target)||self.operations.fighting(&country.code,&target)){return Err("Le conflit empêche cette rencontre. Négociez d’abord un cessez-le-feu.");}
                if relation < -45. {return Err("Votre interlocuteur refuse de vous recevoir : vos relations sont trop dégradées.");}
                // Un rendez-vous déjà ouvert (anciennes sauvegardes comprises) est repris tel quel.
                if let Some(open)=self.meetings.iter().find(|m|m.target==target&&m.kind==kind&&["requested","accepted","postponed","ready","in_progress"].contains(&m.status.as_str())){
                    let (id,status)=(open.id,open.status.clone());
                    if status!="in_progress"{self.meeting_decision(id,"begin",None,e,country,hour)?;}
                    return Ok(());
                }
                if self.meetings.len()>=64 {if let Some(i)=self.meetings.iter().position(|m|!["requested","accepted","postponed","ready","in_progress"].contains(&m.status.as_str())){self.meetings.remove(i);}else{return Err("L’agenda contient déjà 64 rendez-vous en cours.");}}
                let id=self.id();self.meetings.push(Meeting{id,target,kind,subject,requested_hour:hour,response_hour:hour,hour,status:"ready".into(),dialogue:vec![],discussed:vec![]});
                self.meeting_decision(id,"begin",None,e,country,hour)?;
                self.log(hour,"diplomacy","Entretien ouvert.");
            }
            Action::Coalition{party,join}=>{
                let p=self.parties.iter_mut().find(|p|p.id==party).ok_or("Parti inconnu.")?;
                if join&&p.relation<15. {return Err("Ce parti refuse la coalition. Améliorez vos relations lors d’un rendez-vous.");}
                if p.coalition==join {return Err("Ce parti possède déjà ce statut.");}p.coalition=join;
                let name=p.name.clone();self.log(hour,"parliament",format!("{name} : {}.",if join {"entrée dans la coalition"} else {"départ de la coalition"}));
            }
            Action::NationalPolicy{policy}=>{policy.validate()?;self.policy=policy;self.log(hour,"policy","Plan de démographie et d’électricité modifié. Effets progressifs et dépenses incluses dans le budget.");}
            Action::Agreement{target,kind}=>{
                if kind=="sanctions"&&self.europe.member&&self.europe.common_sanctions.contains(&target){return Err("Les sanctions européennes communes ne peuvent pas être levées par une décision nationale.");}
                if self.wars.iter().any(|w|w.target==target&&w.active){return Err("Négociez la paix avant de signer un accord.");}
                let r=self.relations.iter_mut().find(|r|r.code==target).ok_or("Pays inconnu.")?;
                match kind.as_str(){
                    "trade"|"alliance"=>{if r.meeting_until<=hour {return Err("Un rendez-vous doit avoir eu lieu dans les trente derniers jours.");}if r.sanctions{return Err("Levez les sanctions avant de signer un accord.");}if r.score()<(if kind=="alliance" {15.} else {0.}) {return Err("Votre interlocuteur refuse cet accord : relations insuffisantes.");}
                        if kind=="trade" {if r.trade_agreement {return Err("Accord commercial déjà signé.");}r.trade_agreement=true;r.trade=(r.trade+15.).min(100.);}else{if r.alliance{return Err("Pacte de défense déjà signé.");}r.alliance=true;r.security=(r.security+20.).min(100.);}},
                    "sanctions"=>{r.sanctions=!r.sanctions;r.trust=(r.trust-10.).max(-100.);if r.sanctions{r.trade_agreement=false;r.alliance=false;}},
                    _=>return Err("Accord inconnu.")
                }let name=r.name.clone();self.log(hour,"diplomacy",format!("{name} : décision diplomatique {kind}."));
            }
            Action::Aid{target,amount}=>{
                if !amount.is_finite()||amount<=0.||amount>e.gdp()*0.02{return Err("L’aide doit être positive et ne pas dépasser 2 % du PIB.");}
                let r=self.relations.iter_mut().find(|r|r.code==target).ok_or("Pays inconnu.")?;
                if r.sanctions||self.wars.iter().any(|w|w.target==target&&w.active){return Err("L’aide est suspendue avec ce pays.");}
                r.trust=(r.trust+amount/e.gdp()*1000.).min(100.);let name=r.name.clone();e.transfer(amount);
                self.log(hour,"diplomacy",format!("Aide à {name} : {amount:.1} millions {} comptabilisés en dépenses.",e.profile.currency));
            }
            Action::War{target,region_id}=>{
                if self.diplomacy.pact(&country.code,&target,hour){return Err("Un pacte de non-agression vous lie à ce pays : attendez son expiration.");}
                if self.operations.initialized&&(self.operations.fighting(&country.code,&target)||self.operations.campaigns.iter().any(|c|((c.a==country.code&&c.b==target)||(c.b==country.code&&c.a==target))&&c.ended_hour.is_some_and(|h|hour.saturating_sub(h)<720))){return Err("Une guerre existe déjà avec ce pays, ou le traité impose encore trente jours de trêve.");}
                if self.operations.initialized&&(!self.operations.groups.iter().any(|g|g.country==target)||!self.operations.groups.iter().any(|g|g.country==country.code)){return Err("Le scénario militaire de ce pays ne dispose pas encore d’une armée sur la carte.");}
                if self.wars.iter().filter(|w|w.active).count()>=6||self.wars.iter().any(|w|w.region_id==region_id&&(w.active||w.started_hour==hour)){return Err("Front déjà ouvert dans cette région, limite de six fronts atteinte ou réouverture pendant la même heure. Avancez le temps avant de rouvrir un front fermé.");}
                let region=regions.iter().find(|r|r.id==region_id).ok_or("Région inconnue.")?;
                if self.owner(region)!=target{return Err("Cette région n’appartient pas à ce pays dans votre partie.");}
                let conflict_weight=self.opponent_war_weight(e,&target);
                let r=self.relations.iter_mut().find(|r|r.code==target).ok_or("Pays inconnu.")?;
                r.trust=-100.;r.security=-100.;r.trade_agreement=false;r.alliance=false;
                if self.wars.len()>=64 {if let Some(i)=self.wars.iter().position(|w|!w.active){self.wars.remove(i);}}
                self.wars.push(War{target:target.clone(),region_id,region_name:region.label(),started_hour:hour,progress:0.,losses:0.,active:true,status:"active".into()});
                if let Some(point)=region.center{self.operations.start_campaign(&country.code,&target,region_id,region.label(),point,hour,"national");}
                if self.institutions.government!="active"||!self.has_majority(){self.institutions.integrity=(self.institutions.integrity-12.*conflict_weight).max(0.);self.stability=(self.stability-8.*conflict_weight).max(0.);for p in &mut self.parties{if !p.coalition{p.relation=(p.relation-15.*conflict_weight).max(-100.);}}self.log(hour,"political",format!("Guerre décidée sans soutien parlementaire : intégrité −{:.1}, stabilité −{:.1} et opposition renforcée.",12.*conflict_weight,8.*conflict_weight));}
                self.popularity=(self.popularity-8.*conflict_weight).max(0.);self.log(hour,"war",format!("Guerre déclarée. Objectif territorial : {}. Coûts, pertes et perturbations économiques commencent.",region.label()));
            }
            Action::Peace{target}=>{
                if self.operations.initialized{let mut ops=std::mem::take(&mut self.operations);let result=ops.propose_peace(self,e,&target,"ceasefire",vec![],vec![],0.,hour);self.operations=ops;self.log(hour,"war",result?);}else{
                    if !self.wars.iter().any(|w|w.target==target&&w.active){return Err("Aucun front actif avec ce pays.");}
                    for war in self.wars.iter_mut().filter(|w|w.target==target&&w.active){war.active=false;war.status="ceasefire".into();}
                    self.log(hour,"war","Cessez-le-feu signé sur les fronts de ce pays.");
                }
            }
            Action::Territory{target,region_id,kind,amount}=>{
                if !["buy","sell"].contains(&kind.as_str())||!amount.is_finite()||amount<=0.||amount>e.gdp()*0.1{return Err("Offre invalide : montant positif, inférieur à 10 % de votre PIB.");}
                if self.wars.iter().any(|w|w.target==target&&w.active)||self.operations.fighting(&country.code,&target){return Err("Un accord territorial nécessite la paix.");}
                let r=self.relations.iter().find(|r|r.code==target).ok_or("Pays inconnu.")?;
                // Les ventes et achats de régions ne demandent pas de rendez-vous préalable.
                if r.sanctions {return Err("Levez les sanctions avant de négocier un territoire.");}
                let region=regions.iter().find(|r|r.id==region_id).ok_or("Région inconnue.")?;
                if self.owner(region)!=(if kind=="buy" {target.as_str()} else {country.code.as_str()}) {return Err("Le vendeur ne possède pas ce territoire.");}
                if self.controls.iter().any(|c|c.region_id==region_id&&c.occupied){return Err("Une région occupée doit être négociée dans le traité de paix.");}
                if self.offers.iter().any(|o|o.region_id==region_id&&o.status=="pending"){return Err("Cette région fait déjà l’objet d’une offre.");}
                if self.offers.len()>=64 {if let Some(i)=self.offers.iter().position(|o|o.status!="pending"){self.offers.remove(i);}else{return Err("Soixante-quatre négociations territoriales sont déjà en cours.");}}
                let id=self.id();self.offers.push(Offer{id,target,region_id,name:region.label(),kind,amount,response_hour:hour+72,status:"pending".into()});
                self.log(hour,"territory","Proposition territoriale envoyée. Réponse et paiement éventuel dans 72 heures.");
            }
            Action::Borrow{amount,years}=>{
                if self.operations.bankrupt(&country.code){return Err("État en défaut : ouvrez Finances de guerre pour restructurer avant de revenir sur les marchés.");}
                if !amount.is_finite()||amount<=0.||amount>e.gdp()*0.25||![2,5,10,30].contains(&years){return Err("Emprunt invalide : maximum 25 % du PIB, durée 2, 5, 10 ou 30 ans.");}
                if self.bonds.iter().filter(|b|b.status=="active").count()>=30{return Err("Limite de trente émissions actives atteinte.");}
                let rate=e.borrowing_rate();e.debt+=amount;e.cash+=amount;
                let id=self.id();self.bonds.push(Bond{id,amount,rate,issued_hour:hour,maturity_hour:hour+u64::from(years)*8760,status:"active".into()});
                if self.bonds.len()>64 {if let Some(i)=self.bonds.iter().position(|b|b.status!="active"){self.bonds.remove(i);}}
                self.log(hour,"debt",format!("Émission : {amount:.1} millions {}, {rate:.2} %, {years} ans. Trésorerie et dette augmentent ensemble.",e.profile.currency));
            }
        }self.refresh_systems(e,hour,0.);self.update_impact(e,hour);self.refresh_presidency(e,hour,0.);Ok(())
    }
    pub fn refresh_systems(&mut self,e:&mut Economy,hour:u64,dt:f64) {
        self.refresh_development(e,hour,dt);
        self.refresh_counterpowers(e,hour,dt);
        self.refresh_alliances(e,hour,dt);
        let player=e.profile.code.clone();self.purge_annexed_countries(&player,hour);
        self.refresh_society(e,hour,dt);
        self.refresh_military(e,hour,dt);
        self.refresh_grid(e,hour,dt);
        self.refresh_institutions(e,hour,dt);
        self.refresh_europe(e,hour,0.);
        self.refresh_operations(e,hour,0.);
    }
    fn refresh_military(&mut self,e:&Economy,hour:u64,dt:f64) {
        let mut military=std::mem::take(&mut self.military);
        let notes=military.tick(self,e,&e.profile.code,hour,dt);self.military=military;
        for note in notes{self.log(hour,"military",note);}
    }
    fn refresh_society(&mut self,e:&mut Economy,hour:u64,dt:f64) {
        let mut society=std::mem::take(&mut self.society);
        let notes=society.tick(self,e,hour,dt);self.society=society;
        for note in notes{self.log(hour,"society",note);}
    }
    fn refresh_political(&mut self,e:&mut Economy,hour:u64,dt:f64){let mut political=std::mem::take(&mut self.political);let notes=political.tick(self,e,hour,dt);self.political=political;for note in notes{self.log(hour,"political",note);}}
    fn refresh_europe(&mut self,e:&Economy,hour:u64,dt:f64){let mut europe=std::mem::take(&mut self.europe);let notes=europe.tick(self,e,hour,dt);self.europe=europe;for note in notes{self.log(hour,"europe",note);}}
    fn refresh_grid(&mut self,e:&Economy,hour:u64,dt:f64) {
        let mut grid=std::mem::take(&mut self.grid);let notes=grid.tick(self,e,hour,dt);self.grid=grid;
        for note in notes {self.log(hour,"electricity",note);}
    }
    fn refresh_institutions(&mut self,e:&mut Economy,hour:u64,dt:f64) {
        let mut institutions=std::mem::take(&mut self.institutions);let notes=institutions.tick(self,e,hour,dt);self.institutions=institutions;
        for note in notes {self.log(hour,"institutions",note);}
    }
    pub fn refresh_presidency(&mut self,e:&Economy,hour:u64,dt:f64) {
        let mut presidency=std::mem::take(&mut self.presidency);
        let notes=presidency.refresh(self,e,hour,dt);
        self.presidency=presidency;
        for note in notes {self.log(hour,"presidency",note);}
    }
    pub fn update_impact(&mut self,e:&mut Economy,hour:u64) {
        let war_pressure=self.war_pressure(e);
        // Économie de guerre du joueur : chaque homme mobilisé au-delà de l'armée du temps de paix
        // quitte l'emploi et doit être payé, armé et ravitaillé (0 à 3, comme pour les pays IA).
        let mobilization=if war_pressure>0.&&self.operations.initialized{(self.operations.personnel(&e.profile.code)/self.operations.baseline(&e.profile.code,self.demography.population).max(1.)-1.).clamp(0.,3.)}else{0.};
        let trade=self.relations.iter().filter(|r|r.trade_agreement&&!r.sanctions).count() as f64;
        let sanctions=self.relations.iter().filter(|r|r.sanctions).count() as f64;
        self.annual_extra_spending=e.gdp()*(self.policy.family+self.policy.integration+self.policy.energy_investment+war_pressure*WAR_SPENDING+mobilization*WAR_MOBILIZATION_SPENDING)/100.+self.energy.imports*self.energy.price*1.15+self.grid.annual_public_cost*(if self.development.has("advanced_nuclear"){0.95}else{1.})+self.military.annual_extra_cost.max(self.operations.annual_cost);
        // Military personnel remain inhabitants, but are unavailable for civilian work.
        let military_people=self.operations.personnel(&e.profile.code);
        let workforce_share=(military_people/self.demography.population.max(1.)).clamp(0.,0.03)*0.6;
        let workforce_revenue_loss=e.gdp()*workforce_share*(e.profile.revenue_ratio/100.).clamp(0.,1.);
        let deployed=self.operations.groups.iter().filter(|g|g.country==e.profile.code&&g.status!="destroyed"&&g.ready_hour<=hour&&(g.attack_zone.is_some()||self.operations.campaigns.iter().any(|c|c.active&&(c.a==g.country||c.b==g.country)&&c.front_regions.contains(&g.region_id))||g.attack_target.as_ref().is_some_and(|target|self.operations.fighting(&g.country,&target.country)))).map(|g|g.personnel).sum::<f64>();
        self.annual_extra_spending+=workforce_revenue_loss+deployed*0.02;
        // Les services publics des territoires annexés suivent les coupes ou hausses des ministères.
        self.annual_extra_spending+=self.society.annual_subsidies+self.operations.annexed_spending*e.ministry_level();
        self.annual_extra_spending+=self.europe.annual_contribution;
        self.annual_extra_spending+=self.development.education.annual_cost+e.gdp()*self.development.funding/100.;
        e.scenario_spending=self.annual_extra_spending;
        e.annexed_reference=self.operations.annexed_spending.max(0.);
        e.scenario_tax_relief=self.society.annual_corporate_relief;
        e.scenario_payroll_relief=self.society.annual_payroll_relief;
        e.scenario_revenue=self.grid.annual_export_receipts+self.europe.annual_receipts;e.territorial_disruption=self.operations.territorial_impacts.iter().find(|v|v.country==e.profile.code).map(|v|v.occupation+(1.-v.occupation)*v.damage*0.8).unwrap_or(0.);
        e.scenario_growth= -e.territorial_disruption*6.+trade.min(12.)*0.08-sanctions.min(12.)*0.05-war_pressure*WAR_GROWTH_PLAYER-mobilization*WAR_GROWTH_DRAG-self.energy.shortage*12.-self.grid.policy.rationing*0.08-self.military.policy.mobilization*0.012-self.military.home_damage*0.02-(if self.institutions.government=="caretaker"{0.3}else{0.});
        e.scenario_growth-=self.society.disruption("employment")*2.+self.society.disruption("defense")*0.3+self.society.disruption("health")*0.5;
        e.scenario_growth-=self.political.investigations.iter().filter(|case|case.status=="revealed").count() as f64*0.5;
        e.scenario_growth+=self.europe.growth_bonus;
        // Isolement diplomatique : investisseurs, assureurs et partenaires se retirent (jusqu'à −2,5 points).
        e.scenario_growth-=self.reactions.isolation*0.025;
        e.scenario_growth+=self.development.growth_bonus();
        e.scenario_growth-=self.counterpowers.revolts.iter().filter(|r|r.status=="active").map(|r|r.intensity*0.004*(1.+2.*(hour.saturating_sub(r.started_hour) as f64/1440.).min(1.))).sum::<f64>();
        if self.operations.initialized{e.scenario_growth-=self.operations.personnel(&e.profile.code)/self.demography.population.max(1.)*50.;}
        if e.credit_premium>0.||e.credit_blocked{e.scenario_growth-=1.5;}
        e.scenario_growth-=self.world.wars.iter().filter(|w|w.active&&self.relations.iter().any(|r|r.trade_agreement&&(r.code==w.attacker||r.code==w.defender))).count() as f64*0.12;
        e.scenario_inflation=self.energy.shortage*6.+war_pressure*WAR_INFLATION+mobilization*WAR_MOBILIZATION_INFLATION+((self.grid.policy.consumer_tariff-80.)/80.*0.5).clamp(-1.,2.);
        e.bond_debt=self.bonds.iter().filter(|b|b.status=="active").map(|b|b.amount).sum();
        e.bond_interest=self.bonds.iter().filter(|b|b.status=="active").map(|b|b.amount*b.rate/100.).sum();
    }
    pub fn tick(&mut self,e:&mut Economy,code:&str,hour:u64,hours_year:f64) {
        let dt=1./hours_year;
        // React only to enacted rates. A fixed reference prevents gains from
        // repeatedly raising then lowering the same tax while the game is paused.
        let p=&e.policy;
        let income=p.income_rates.iter().zip([0.04,0.12,0.30,0.34,0.20]).map(|(rate,weight)|rate*weight).sum::<f64>();
        let pressure=p.vat*0.45+p.vat_reduced*0.12+p.payroll*0.25+income*0.55+p.corporate*0.10+p.property*1.5+p.custom_taxes.iter().map(|tax|tax.base_share()*tax.rate).sum::<f64>();
        let reference=*self.fiscal_reference.get_or_insert(pressure);
        let support=((reference-pressure)*3.).clamp(-35.,35.);
        if let Some(previous)=self.fiscal_pressure_seen {
            if (pressure-previous).abs()>0.0001 {
                let reaction=support-self.fiscal_support;
                // Tax changes produce a visible reaction in both directions;
                // fiscal_support remains anchored to the same fixed reference.
                let immediate_reaction=reaction*2.;
                self.popularity=(self.popularity+immediate_reaction).clamp(0.,100.);
                self.log(hour,"taxes",format!("La réforme fiscale entre en vigueur : réaction de popularité {:+.1} points. Les recettes et les services publics déterminent son effet durable.",immediate_reaction));
            }
        }
        self.fiscal_pressure_seen=Some(pressure);self.fiscal_support=support;
        self.refresh_institutions(e,hour,dt);
        if self.institutions.ended(){self.refresh_presidency(e,hour,0.);return;}
        self.refresh_development(e,hour,dt);
        self.refresh_counterpowers(e,hour,dt);
        self.refresh_political(e,hour,dt);
        self.refresh_europe(e,hour,dt);
        self.refresh_society(e,hour,dt);
        if self.institutions.government!="active" {
            let mut withdrawn=false;
            for bill in &mut self.bills {if bill.status=="pending"{bill.status="withdrawn".into();e.policy_version+=1;withdrawn=true;}}
            if withdrawn{self.log(hour,"parliament","Les budgets en attente sont retirés : le gouvernement doit obtenir la confiance avant un nouveau dépôt.");}
        }
        // Parliamentary decisions have no effect before their recorded vote.
        if let Some(index)=self.bills.iter().position(|b|b.status=="pending"&&b.vote_hour<=hour){
            let policy=self.bills[index].policy.clone();let old=&e.policy;
            let tax=(policy.vat-old.vat)+(policy.corporate-old.corporate)*0.2+(policy.income_rates[4]-old.income_rates[4])*0.2+policy.custom_taxes.iter().map(|t|t.rate).sum::<f64>()*0.1;
            let deficit=e.accounts(&policy).balance/e.gdp()*100.;
            let mut yes=0;let mut voters=vec![];
            for p in &mut self.parties {
                let alignment=match p.id.as_str(){"social"=>(policy.ministry_multipliers[0]+policy.ministry_multipliers[1]-2.)*25.+tax*0.3,"territory"=>(policy.ministry_multipliers[3]+policy.ministry_multipliers[4]-2.)*25.-tax*0.4,_=>-tax*0.3+(deficit+3.).min(0.)*2.};
                let support=p.relation+alignment+if p.coalition{40.}else{-10.};
                if support>=25. {yes+=p.seats;voters.push(p.id.clone());}p.relation=(p.relation+alignment*0.1).clamp(-100.,100.);
            }
            let total=self.parties.iter().map(|p|p.seats).sum::<u32>();let adopted=yes>=self.majority();
            let b=&mut self.bills[index];b.yes=yes;b.no=total-yes;b.voters=voters;b.status=if adopted {"adopted"}else{"rejected"}.into();
            if adopted {let _=e.queue(policy,hour);} else {e.policy_version+=1;self.popularity=(self.popularity-2.).max(0.);}
            self.log(hour,"parliament",format!("Projet {} : {yes} voix pour, {} contre. {}",if adopted{"adopté"}else{"rejeté"},total-yes,if adopted{"Entrée en vigueur au prochain minuit."}else{"La politique en vigueur reste applicable."}));
        }
        let mut notes=vec![];
        for m in &mut self.meetings {
            let relation=if m.kind=="party" {self.parties.iter().find(|p|p.id==m.target).map(|p|p.relation)} else {self.relations.iter().find(|r|r.code==m.target).map(Relation::score)}.unwrap_or(-100.);
            let at_war=m.kind=="country"&&(self.wars.iter().any(|w|w.active&&w.target==m.target)||self.operations.fighting(code,&m.target));
            if at_war&&["accepted","postponed","ready","in_progress"].contains(&m.status.as_str()){m.status="cancelled".into();notes.push(format!("Rendez-vous avec {} interrompu par le conflit.",m.target));continue;}
            if m.status=="requested"&&hour>=m.response_hour {
                m.status=if at_war||relation < -45. {"refused"} else if relation<0. {m.hour+=72;"postponed"} else {"accepted"}.into();
                notes.push(format!("Rendez-vous avec {} : {}.",m.target,status_label(&m.status)));
            }
            if ["accepted","postponed"].contains(&m.status.as_str())&&hour>=m.hour {
                if at_war{m.status="cancelled".into();notes.push(format!("Rendez-vous avec {} annulé par le conflit.",m.target));continue;}
                m.status="ready".into();
                notes.push(format!("Votre interlocuteur {} est prêt pour l’entretien. Ouvrez sa notification ou l’agenda pour le recevoir.",m.target));
            }
        }
        let mut cessions=vec![];
        for o in &mut self.offers {
            if o.status!="pending"||hour<o.response_hour {continue;}
            let control=self.controls.iter().find(|c|c.region_id==o.region_id);
            let current=control.map(|c|c.owner.as_str()).unwrap_or(if o.kind=="buy"{o.target.as_str()}else{code});
            let r=self.relations.iter().find(|r|r.code==o.target);
            // All prices are game amounts in the player's currency; no live exchange market.
            let fair=e.gdp()*0.025/(1.+self.controls.len() as f64);
            let allowed=r.is_some_and(|r|r.score()>=(if o.kind=="buy"{10.}else{0.})&&!r.sanctions)
                &&!self.wars.iter().any(|w|w.active&&w.target==o.target)&&!self.operations.fighting(code,&o.target)
                &&current==(if o.kind=="buy"{o.target.as_str()}else{code})
                &&control.is_none_or(|c|!c.occupied)
                &&(if o.kind=="buy"{o.amount>=fair}else{o.amount<=fair*1.5});
            o.status=if allowed {"accepted"}else{"refused"}.into();
            if allowed {
                cessions.push((o.region_id,if o.kind=="buy"{o.target.clone()}else{code.to_string()},if o.kind=="buy"{code.to_string()}else{o.target.clone()}));
                e.transfer(if o.kind=="buy"{o.amount}else{-o.amount});
                if let Some(r)=self.relations.iter_mut().find(|r|r.code==o.target){let payment=if r.currency==e.profile.currency{o.amount}else if e.profile.currency=="EUR"{o.amount*1.1}else{o.amount/1.1};r.debt=(r.debt+if o.kind=="sell"{payment}else{-payment}).max(0.);}
                let owner=if o.kind=="buy"{code.to_string()}else{o.target.clone()};
                if let Some(c)=self.controls.iter_mut().find(|c|c.region_id==o.region_id){c.owner=owner;c.occupied=false;}else{self.controls.push(Control{region_id:o.region_id,name:o.name.clone(),original:if o.kind=="buy"{o.target.clone()}else{code.into()},owner,occupied:false});}
            }
            notes.push(format!("Proposition pour {} : {}. {}",o.name,status_label(&o.status),if allowed{"Paiement comptabilisé et contrôle territorial transféré."}else{"Aucun paiement."}));
        }
        for (region,seller,buyer) in cessions{let mut ops=std::mem::take(&mut self.operations);ops.transfer_ceded_region(self,e,region,&seller,&buyer,hour);self.operations=ops;}
        for b in &mut self.bonds {
            if b.status=="active"&&hour>=b.maturity_hour {
                let payable=b.amount.min(e.debt);
                let legacy=(e.debt-e.bond_debt).max(0.);
                let paid=e.cash.min(payable);e.cash-=paid;e.debt-=paid;
                let refinanced=(payable-paid).max(0.);
                if e.credit_blocked{e.debt=(e.debt-refinanced).max(0.);e.arrears+=refinanced;}
                if legacy+refinanced>0. {e.coupon=(legacy*e.coupon+refinanced*e.borrowing_rate())/(legacy+refinanced);}
                e.bond_debt=(e.bond_debt-b.amount).max(0.);
                e.bond_interest=(e.bond_interest-b.amount*b.rate/100.).max(0.);
                b.status=if paid+0.001>=payable {"repaid"}else if e.credit_blocked{"defaulted"}else{"refinanced"}.into();
                notes.push(format!("Obligation #{} arrivée à échéance : {}. Le reliquat rejoint les arriérés en défaut souverain, ou la dette refinancée si le crédit est ouvert.",b.id,status_label(&b.status)));
            }
        }
        let fronts=self.wars.iter().filter(|w|w.active).count().max(self.operations.campaigns.iter().filter(|c|c.active&&(c.a==code||c.b==code)).count()) as f64;
        let war_pressure=self.war_pressure(e);
        let war_losses=self.operations.campaigns.iter().filter(|c|c.active&&(c.a==code||c.b==code)).map(|c|if c.a==code{c.losses_a}else{c.losses_b}).sum::<f64>();
        let loss_pressure=(war_losses/self.demography.population.max(1.)*600.).clamp(0.,30.);
        let health=self.society.hospital_access/100.*(1.+if self.development.has("telemedicine"){0.05}else{0.}+if self.development.has("pandemic_network"){0.05}else{0.});let social=e.services[0]/100.;
        let birth_target=(self.society.birth_target+(social-1.)*2.).clamp(5.,35.);
        let death_target=(9.-self.development.mortality_bonus()-(health-1.)*2.+war_pressure*0.4+self.energy.shortage*5.).clamp(3.,25.);
        let d=&mut self.demography;d.birth_rate+=(birth_target-d.birth_rate)*dt/2.;d.death_rate+=(death_target-d.death_rate)*dt;
        let attraction=(1.+(e.growth-2.)*0.1-(e.unemployment-7.)*0.04+(health-1.)*0.2).clamp(0.1,2.);
        d.annual_births=d.population*d.birth_rate/1000.;d.annual_deaths=d.population*d.death_rate/1000.;
        d.annual_arrivals=d.population*self.policy.immigration_quota/100.*attraction.min(1.);
        d.annual_departures=d.population*(0.001+(e.unemployment-8.).max(0.)*0.0002+war_pressure*0.0005+self.energy.shortage*0.004);
        let natural=(d.annual_births-d.annual_deaths)*dt;let migration=(d.annual_arrivals-d.annual_departures)*dt;
        d.births+=d.annual_births*dt;d.deaths+=d.annual_deaths*dt;d.arrivals+=d.annual_arrivals*dt;d.departures+=d.annual_departures*dt;
        d.population=(d.population+natural+migration).max(1.);
        // Only working-age net migration adds labour immediately; births enter the workforce later.
        e.real_gdp*=(1.+migration/d.population*0.6*(0.5+self.policy.integration)).max(0.999);
        self.refresh_military(e,hour,dt);
        self.refresh_grid(e,hour,dt);
        let en=&self.energy;
        let satisfaction=(68.+self.fiscal_support+e.growth*2.-e.unemployment*1.2-(e.inflation-2.).max(0.)*2.+(health-1.)*10.+(social-1.)*10.-en.shortage*35.-war_pressure*8.-loss_pressure-self.grid.policy.rationing*0.2-(100.-self.institutions.liberties)*0.05).clamp(0.,100.);
        self.popularity+=(satisfaction-self.popularity)*(1.-(-1_f64/(24.*45.)).exp());
        let emergency_support=if self.institutions.emergency_until.is_some_and(|h|h>hour){8.}else{0.};
        let peaceful=if fronts==0.&&en.shortage<0.02&&e.unemployment<12.{5.}else{0.};
        let stability_target=(self.popularity*0.45+self.development.stability_bonus()+(if self.has_majority(){50.}else{20.})+peaceful+emergency_support-war_pressure*5.-self.society.strikes.iter().filter(|s|s.status=="active").count() as f64*3.).clamp(0.,100.);
        self.stability+=(stability_target-self.stability)*(1.-(-1_f64/(24.*60.)).exp());
        if hour%24==0 {
            let foreign_growth:std::collections::HashMap<String,f64>=self.relations.iter().map(|r|(r.code.clone(),self.foreign_growth(r))).collect();
            for r in &mut self.relations {
                let growth=*foreign_growth.get(&r.code).unwrap_or(&r.growth);
                r.effective_growth=Some(growth);
                let conflict=self.wars.iter().any(|w|w.target==r.code&&w.active)||self.operations.campaigns.iter().any(|c|c.active&&(c.a==r.code||c.b==r.code));
                let mobilization=if conflict{(self.operations.personnel(&r.code)/self.operations.baseline(&r.code,r.population).max(1.)-1.).clamp(0.,3.)}else{0.};
                let disruption=self.operations.territorial_impacts.iter().find(|v|v.country==r.code).map(|v|v.occupation+(1.-v.occupation)*v.damage*0.8).unwrap_or(0.).clamp(0.,1.);
                // Inflation de guerre : pénuries, monnaie créée pour financer l'effort, puis lent retour au calme.
                if conflict{r.inflation=(r.inflation+(0.6+mobilization*0.4+disruption*3.)*24./hours_year*4.).min(60.);}
                // Dépenses militaires et recettes perdues : le déficit se creuse pendant la guerre.
                if conflict{r.debt+=r.gdp*(1.5+mobilization*2.)/100.*24./hours_year;}
                r.gdp*=(1.+growth/100.).powf(24./hours_year);
                r.debt=(r.debt+r.gdp*(r.spending_ratio-r.revenue_ratio)/100.*24./hours_year).max(0.);
                r.population*=(1.002_f64).powf(24./hours_year);
                if r.trade_agreement {r.trust=(r.trust+0.02).min(100.);}if r.sanctions{r.trust=(r.trust-0.05).max(-100.);}
            }
        }
        self.tick_world(e,hour,hours_year);
        self.tick_scenario(e,hour);
        self.tick_summits(e,code,hour);
        self.refresh_operations(e,hour,dt);
        self.refresh_alliances(e,hour,dt);
        self.refresh_reactions(e,hour);
        self.purge_annexed_countries(code,hour);
        if hour%24==0{self.prune_history(hour);}
        self.update_impact(e,hour);
        for note in notes {self.log(hour,"event",note);}
        self.refresh_presidency(e,hour,dt);
    }
    pub fn valid(&self)->bool {
        if !self.fiscal_support.is_finite()||self.fiscal_support.abs()>35.||self.fiscal_reference.is_some_and(|v|!v.is_finite())||self.fiscal_pressure_seen.is_some_and(|v|!v.is_finite()){return false;}
        self.version==1&&self.policy.validate().is_ok()&&self.grid.valid()&&self.institutions.valid()&&self.military.valid()&&self.society.valid()&&self.political.valid()&&self.europe.valid()&&self.reactions.valid()&&self.world.valid()&&self.operations.valid()&&self.development.valid()&&self.counterpowers.valid()&&self.diplomacy.valid()&&self.alliances.valid()&&self.presidency.valid()&&(3..=4).contains(&self.parties.len())&&self.parties.iter().map(|p|p.seats).sum::<u32>()>0
            &&[self.demography.population,self.energy.capacity,self.energy.demand,self.initial_population,self.initial_real_gdp].iter().all(|x|x.is_finite()&&*x>0.)
            &&self.bills.iter().all(|b|b.policy.validate().is_ok())
            &&self.relations.iter().all(|r|[r.gdp,r.debt,r.population,r.trust,r.trade,r.security].iter().all(|x|x.is_finite())&&r.gdp>0.&&r.population>0.)
    }
}






