//! Presidential briefings. People and prison baselines are scenario assumptions.
use crate::{economy::Economy, nation::Nation};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Intervention {
    pub id: u64, pub topic: String, pub speaker: String, pub role: String,
    pub title: String, pub body: String, pub recommendation: String,
    pub severity: String, pub metric: String, pub section: String, pub page: String,
    pub hour: u64, pub updated_hour: u64, pub status: String,
    pub followup_hour: Option<u64>, pub response_hour: Option<u64>, pub response: Option<String>,
    #[serde(default)] pub resolved_hour: Option<u64>,
    #[serde(default)] pub war_briefing: Option<crate::war_reports::WarBriefing>,
    #[serde(default)] pub peace_result:Option<crate::war_reports::PeaceResult>,
    #[serde(default)] pub peace_treaty:Option<crate::operations::Treaty>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Signal { pub topic: String, pub hour: u64, pub severity: String, #[serde(default)] pub last_seen: u64 }
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Prisons {
    pub initialized: bool, pub prisoners: f64, pub capacity: f64,
    pub annual_admissions: f64, pub annual_releases: f64, pub occupancy: f64,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Presidency {
    pub initialized: bool, pub next_id: u64, pub last_routine_day: u64,
    pub inbox: Vec<Intervention>, pub signals: Vec<Signal>, pub prisons: Prisons,
    pub war_reports: Vec<(u64,u64)>,pub peace_results:Vec<u64>,
}
impl Default for Presidency {
    fn default()->Self {Self{initialized:false,next_id:1,last_routine_day:0,inbox:vec![],signals:vec![],prisons:Prisons::default(),war_reports:vec![],peace_results:vec![]}}
}
fn figure(value:f64,unit:&str)->String {format!("{value:.1} {unit}").replace('.',",")}
fn priority(severity:&str)->u8 {match severity {"urgent"=>2,"watch"=>1,_=>0}}
fn briefing(id:u64,topic:&str,body:String)->String {
    if topic.starts_with("meeting-")||topic.starts_with("fortnight-war-"){return body;}
    let intro=match id%4 {0=>"Voici les éléments dont vous avez besoin pour décider.",1=>"Mes équipes ont fait le point sur ce dossier.",2=>"Je vous transmets notre analyse et les options possibles.",_=>"Je souhaite attirer votre attention sur cette situation."};
    format!("{intro}\n\n{}",body.strip_prefix("Présidence, ").unwrap_or(&body))
}
fn family(topic:&str)->&str {
    if topic.ends_with("-brief")||topic=="weekly-economy" {return "routine";}
    for prefix in ["eu-event-","political-decision-","world-war-"] {if topic.starts_with(prefix){return prefix;}}
    topic
}
fn war_subject(topic:&str,operations:&crate::operations::Operations)->Option<(u64,u64)>{
    let suffix=topic.strip_prefix("fortnight-war-")?;
    let report_id=suffix.rsplit('-').next()?.parse::<u64>().ok()?;
    let campaign=operations.reports.iter().find(|r|r.id==report_id).and_then(|r|r.campaign).or_else(||suffix.split_once('-').and_then(|(id,_)|id.parse().ok()))?;
    Some((campaign,report_id))
}
fn deadline(topic:&str)->bool {
    if topic.starts_with("enemy-alliance-")||topic.starts_with("tax-reform-"){return true;}
    ["alliance-call-","regional-revolt-","fortnight-war-","state-decision-","meeting-","imotion-","institution-","election-","bill-","vote-","world-war-","operation-peace-","operation-surrender-","peace-result-","operation-war-","eu-vote-","military-strike-result-","military-delivery-","power-complete-","factory-ready-","arms-sale-","summit-"].iter().any(|prefix|topic.starts_with(prefix))||["political-49-3","social-reform","mandate-ended"].contains(&topic)
}
/// Seuls les sujets qui demandent une réponse ou changent le cours de la partie deviennent des notifications :
/// guerres, paix, alliances, votes, élections, crises majeures. Rapports de routine, indicateurs,
/// bilans de guerre, livraisons et confirmations de nos propres décisions restent silencieux.
fn essential(topic:&str)->bool {
    ["alliance-call-","enemy-alliance-","world-war-","rebels-","operation-war-","operation-peace-","operation-surrender-","peace-result-","regional-revolt-","meeting-","summit-","imotion-","institution-result-","election-","bill-","vote-","eu-vote-"].iter().any(|prefix|topic.starts_with(prefix))
        ||["welcome","war","mandate-ended","sovereign-default","political-49-3","caretaker"].contains(&topic)
}
impl Presidency {
    // An open subject is updated instead of issuing a new visitor every hour.
    fn report(&mut self,hour:u64,topic:&str,person:(&str,&str),title:&str,body:String,recommendation:&str,severity:&str,metric:String,target:(&str,&str),cooldown:u64,notes:&mut Vec<String>) {
        if !essential(topic){return;}
        if let Some(message)=self.inbox.iter_mut().rev().find(|m|family(&m.topic)==family(topic)&&["unread","waiting"].contains(&m.status.as_str())) {
            if let Some(signal)=self.signals.iter_mut().find(|s|s.topic==topic){signal.last_seen=hour;signal.severity=severity.into();}
            else{self.signals.push(Signal{topic:topic.into(),hour,last_seen:hour,severity:severity.into()});}
            if message.topic!=topic{message.hour=hour;message.status="unread".into();message.followup_hour=None;}
            message.topic=topic.into();
            message.speaker=person.0.into();message.role=person.1.into();
            message.body=briefing(message.id,topic,body);message.metric=metric;message.title=title.into();message.recommendation=recommendation.into();message.section=target.0.into();message.page=target.1.into();message.updated_hour=hour;message.resolved_hour=None;
            // Escalation brings a deferred warning back immediately.
            if priority(severity)>priority(&message.severity) {message.status="unread".into();message.followup_hour=None;}
            message.severity=severity.into();return;
        }
        if let Some(signal)=self.signals.iter_mut().find(|s|s.topic==topic) {
            let continuous=hour.saturating_sub(signal.last_seen.max(signal.hour))<=24;
            signal.last_seen=hour;
            if priority(severity)<=priority(&signal.severity)&&(continuous||hour.saturating_sub(signal.hour)<cooldown.max(720)){return;}
        }
        // Routine updates are quiet; deadlines and genuinely urgent alerts bypass this cap.
        if !deadline(topic)&&severity!="urgent"&&self.inbox.iter().filter(|m|hour.saturating_sub(m.hour)<168&&m.severity!="urgent"&&!deadline(&m.topic)).count()>=2{return;}
        if self.inbox.len()>=80 {
            if let Some(index)=self.inbox.iter().position(|m|["read","archived"].contains(&m.status.as_str())).or_else(||if topic.starts_with("operation-surrender-"){self.inbox.iter().position(|m|m.severity!="urgent")}else{None}){self.inbox.remove(index);}else{return;}
        }
        if let Some(signal)=self.signals.iter_mut().find(|s|s.topic==topic){signal.hour=hour;signal.last_seen=hour;signal.severity=severity.into();}
        else {self.signals.push(Signal{topic:topic.into(),hour,last_seen:hour,severity:severity.into()});}
        let id=self.next_id;self.next_id+=1;
        let body=briefing(id,topic,body);
        self.inbox.push(Intervention{id,topic:topic.into(),speaker:person.0.into(),role:person.1.into(),title:title.into(),body,recommendation:recommendation.into(),severity:severity.into(),metric,section:target.0.into(),page:target.1.into(),hour,updated_hour:hour,status:"unread".into(),followup_hour:None,response_hour:None,response:None,resolved_hour:None,war_briefing:None,peace_result:None,peace_treaty:None});
        notes.push(format!("{} vous remet un rapport : {title}.",person.0));
    }
    pub fn reply(&mut self,id:u64,choice:&str,hour:u64)->Result<(), &'static str> {
        if !["acknowledge","followup","archive"].contains(&choice){return Err("Réponse au conseiller inconnue.");}
        let message=self.inbox.iter_mut().find(|m|m.id==id).ok_or("Cette intervention n’est plus dans le dossier présidentiel.")?;
        if message.status=="archived" {return Err("Cette intervention est déjà archivée.");}
        if choice=="followup"&&message.status=="waiting" {return Err("Un point de suivi est déjà prévu pour ce dossier.");}
        message.status=match choice {"followup"=>"waiting","archive"=>"archived",_=>"read"}.into();
        message.followup_hour=if choice=="followup" {Some(hour+24)} else {None};
        message.response=Some(choice.into());message.response_hour=Some(hour);Ok(())
    }
    pub fn valid(&self)->bool {
        self.inbox.len()<=80&&self.signals.len()<=80&&self.next_id>0
            &&self.inbox.iter().all(|m|m.id<self.next_id&&["unread","read","waiting","archived"].contains(&m.status.as_str()))
            &&[self.prisons.prisoners,self.prisons.capacity,self.prisons.occupancy,self.prisons.annual_admissions,self.prisons.annual_releases].iter().all(|v|v.is_finite()&&*v>=0.)
    }
    pub fn refresh(&mut self,n:&Nation,e:&Economy,hour:u64,dt:f64)->Vec<String> {
        // Keep one fortnightly notification per conflict, including read messages from old saves.
        let mut conflicts=std::collections::HashSet::new();
        for message in self.inbox.iter_mut().rev(){
            if message.resolved_hour.is_some(){message.status="archived".into();message.followup_hour=None;}
            if message.topic.starts_with("fortnight-war-"){
                message.followup_hour=None;if message.status=="waiting"{message.status="read".into();}
                if let Some((campaign,report))=war_subject(&message.topic,&n.operations){
                    if !conflicts.insert(campaign){message.status="archived".into();message.followup_hour=None;}
                    if let Some(v)=self.war_reports.iter_mut().find(|v|v.0==campaign){v.1=v.1.max(report);}else{self.war_reports.push((campaign,report));}
                }else{message.status="archived".into();message.followup_hour=None;}
            }
        }
        for signal in self.signals.iter_mut().filter(|s|s.last_seen==0){signal.last_seen=hour;}
        // Migrate the old inbox too: one visible thread for each subject.
        let mut subjects=std::collections::HashSet::new();
        for message in self.inbox.iter_mut().rev().filter(|m|["unread","waiting"].contains(&m.status.as_str())) {
            if !subjects.insert(family(&message.topic).to_owned()){message.status="archived".into();message.followup_hour=None;}
        }
        let mut notes=vec![];
        let pop=n.demography.population;
        let services=&e.services;
        let programs=e.program_services.unwrap_or([[100.;3];9]);
        let prison=&mut self.prisons;
        if !prison.initialized {prison.initialized=true;prison.prisoners=pop*0.0011;prison.capacity=pop*0.001;}
        // Construction follows the penitentiary programme over three years.
        let capacity_target=(n.initial_population*0.001*programs[5][1]/100.).max(1.);
        prison.capacity=(prison.capacity+(capacity_target-prison.capacity)*dt/3.).max(1.);
        prison.annual_admissions=pop*0.00055*(1.+(e.unemployment-7.).max(0.)*0.025)*(services[4]/100.).clamp(0.5,1.5);
        prison.annual_releases=prison.prisoners/2.*(programs[5][0]/100.).clamp(0.4,1.8);
        prison.prisoners=(prison.prisoners+(prison.annual_admissions-prison.annual_releases)*dt).max(0.);
        prison.occupancy=prison.prisoners/prison.capacity*100.;
        let current_metric=|page:&str|->String {match page {
            "social"=>format!("{} grève(s) active(s) ; confiance syndicale {:.1} / 100",n.society.strikes.iter().filter(|s|s.status=="active").count(),n.society.trust),
            "industry"=>format!("{:.1} % de cadence industrielle",n.society.production_rate*100.),"care"=>format!("{:.1} jours d’attente ; accès {:.1} / 100",n.society.waiting_days,n.society.hospital_access),"employment"=>figure(e.unemployment,"% de chômage"),"family_support"=>figure(n.society.birth_target,"‰ de natalité cible"),
            "debt"=>figure(e.debt/e.gdp()*100.,"% du PIB"),
            "budget"|"accounts"|"loans"=>figure(e.accounts(&e.policy).balance/e.gdp()*100.,"% du PIB de solde public"),
            "justice"=>figure(programs[5][0],"/ 100 de capacité judiciaire"),
            "overview"|"taxes"=>format!("croissance {} ; inflation {}",figure(e.growth,"%"),figure(e.inflation,"%")),
            
            "electricity"|"transition"=>format!("{} produits ; {} non couvert",figure(n.energy.production,"TWh / an"),figure(n.energy.shortage*100.,"%")),
            "storage"=>format!("{} en réserve ; {} de délestage",figure(n.grid.storage_charge,"GWh"),figure(n.grid.policy.rationing,"%")),
            "power_prices"=>format!("{} / MWh ; soutien annuel {:.1} millions {}",figure(n.grid.consumer_price,&e.profile.currency),n.grid.annual_subsidy,e.profile.currency),
            "power_projects"=>format!("{} chantier(s) en cours ; {} en service",n.grid.projects.iter().filter(|p|p.status=="building").count(),n.grid.projects.iter().filter(|p|p.status=="completed").count()),
            "demography"|"migration"=>format!("{:.0} habitants ; solde migratoire {:.0} / an",pop,n.demography.annual_arrivals-n.demography.annual_departures),
            "parties"|"parliament"|"votes"=>format!("{} sièges dans la coalition ; majorité à {}",n.coalition_seats(),n.majority()),
            "confidence"|"cabinet"=>format!("gouvernement {} ; {} scrutin(s) en attente",if n.institutions.government=="active"{"investi"}else{"en affaires courantes"},n.institutions.motions.iter().filter(|m|m.status=="pending").count()),
            "institutions"=>format!("intégrité {} ; libertés {}",figure(n.institutions.integrity,"/ 100"),figure(n.institutions.liberties,"/ 100")),
            "elections"=>if let Some(v)=n.institutions.elections.iter().find(|v|v.status=="campaign"){format!("{} heures avant le scrutin",v.vote_hour.saturating_sub(hour))}else{format!("{} sièges dans la coalition après le scrutin",n.coalition_seats())},
            "fronts"=>format!("{} front(s) actif(s)",n.wars.iter().filter(|w|w.active).count()),
            "forces"|"deployments"|"recruitment"=>format!("{} unités actives ; {:.0} réservistes",n.military.units.iter().filter(|u|u.status!="destroyed").count(),n.military.reserves),
            "logistics"=>format!("{} livraisons d’équipement en cours",n.military.orders.iter().filter(|o|o.status=="ordered").count()),
            "bombardments"=>format!("{} opérations en préparation",n.military.strikes.iter().filter(|s|s.status=="pending").count()),
            "doctrine"|"reports"=>format!("fatigue {:.1} / 100 ; réputation {:.1} / 100",n.military.fatigue,n.military.reputation),
            "agenda"|"relations"|"agreements"=>format!("{} rendez-vous en cours",n.meetings.iter().filter(|m|["requested","accepted","postponed","ready","in_progress"].contains(&m.status.as_str())).count()),
            "health"=>figure(services[1],"/ 100 de capacité"),"education"=>figure(services[2],"/ 100 de capacité"),
            "military"=>figure(services[3],"/ 100 de capacité"),"police"=>figure(services[4],"/ 100 de capacité"),
            "infrastructure"=>figure(services[6],"/ 100 de capacité"),"research"=>figure(services[7],"/ 100 de capacité"),"ecology"=>figure(services[8],"/ 100 de capacité"),
            _=>figure(n.popularity,"% de popularité")
        }};
        for message in &mut self.inbox {
            if message.status=="waiting"&&message.followup_hour.is_some_and(|h|hour>=h) {
                message.status="unread".into();message.followup_hour=None;message.response=None;
                message.metric=current_metric(&message.page);
                message.body=format!("Présidence, voici le point de suivi demandé pour « {} ». La situation actuelle est : {}. Le dossier de gestion détaille les paramètres et les décisions en vigueur.",message.title,message.metric);
                message.updated_hour=hour;notes.push(format!("{} revient pour le suivi de « {} ».",message.speaker,message.title));
            }
        }
        let initial=!self.initialized;
        self.initialized=true;
        let accounts=e.accounts(&e.policy);let gdp=e.gdp();
        let debt=e.debt/gdp*100.;let deficit=-accounts.balance/gdp*100.;
        let finance=("Camille Derval","Ministre de l’Économie");
        let justice=("Lina Vermeil","Ministre de la Justice");
        let cabinet=("Louise Ardent","Directrice de cabinet");
        for event in n.events.iter().filter(|event|event.kind=="political"&&hour.saturating_sub(event.hour)<=24).rev().take(1){
            self.report(hour,&format!("political-decision-{}",event.id),("Camille Rouvier","Conseillère aux affaires politiques"),"Votre décision provoque des réactions",format!("Présidence, voici le bilan : {}",event.text),"Consultez les réactions politiques, les votes et les indicateurs institutionnels.","watch",format!("Intégrité {:.1} / 100 · popularité {:.1} %",n.institutions.integrity,n.popularity),("politics","power"),u64::MAX,&mut notes);
        }
        if let Some(procedure)=n.political.procedure.as_ref().filter(|p|p.status=="pending"){
            self.report(hour,"political-49-3",cabinet,"Le 49.3 engage la survie du gouvernement",format!("Présidence, l’opposition vote la censure dans {} heures. Si elle obtient la majorité absolue, votre cabinet tombe et le texte est retiré. Sinon, la réforme est adoptée sans vote ordinaire.",procedure.deadline.saturating_sub(hour)),"Reprenez le temps pour que le Parlement vote. Les voix et le résultat sont consultables dans Parlement → Votes, censure et résultats.","urgent",format!("Vote dans {} heures",procedure.deadline.saturating_sub(hour)),("politics","confidence"),48,&mut notes);
        }
        if let Some(case)=n.political.investigations.iter().find(|c|c.status=="pending"){
            self.report(hour,&format!("political-investigation-{}",case.party),("Lina Vermeil","Ministre de la Justice"),"Une enquête sur la mort d’un opposant",format!("Présidence, les magistrats enquêtent sur la mort de {}. Les conclusions sont attendues dans {} heures. Les groupes politiques se mobilisent ; la justice ne peut pas être interrompue par une déclaration d’urgence.",case.victim,case.discovery_hour.saturating_sub(hour)),"Suivez l’enquête et les risques institutionnels. Le groupe de l’opposant conserve ses sièges.","urgent",format!("Conclusions dans {} h",case.discovery_hour.saturating_sub(hour)),("politics","power"),u64::MAX,&mut notes);
        }
        for strike in n.society.strikes.iter().filter(|s|s.status=="active"){
            self.report(hour,&format!("social-strike-{}",strike.id),(&strike.union,"Représentant syndical"),"Un secteur se mobilise",format!("Présidence, notre mouvement rassemble {:.1} % du secteur. Nous demandons : {}. La mobilisation perturbe l’activité, les services et la stabilité. Les commandes et soins peuvent prendre du retard.",strike.participation,strike.demand),"Recevez les syndicats, organisez une médiation et soumettez une réforme de financement ou de protections au Parlement.",if strike.participation>40.{"urgent"}else{"watch"},format!("{:.1} % de participation",strike.participation),("politics","social"),72,&mut notes);
        }
        if n.society.hospital_access<75.{self.report(hour,"social-care",("Maëlle Renaud","Ministre de la Santé"),"L’accès aux soins se dégrade",format!("Présidence, l’accès aux soins est à {:.1} / 100 et l’attente moyenne à {:.1} jours. Budgets, aides aux établissements, protections et grèves influencent ces capacités. La dégradation pèse sur les décès et les naissances.",n.society.hospital_access,n.society.waiting_days),"Rééquilibrez les moyens de santé et répondez aux mouvements des soignants.","urgent",format!("{:.1} jours d’attente",n.society.waiting_days),("population","care"),168,&mut notes);}
        if n.society.production_rate<0.7&&n.military.orders.iter().any(|o|o.status=="ordered"){self.report(hour,"social-industry",("Sacha Monteil","Responsable des industries de défense"),"Les livraisons militaires ralentissent",format!("Présidence, la cadence industrielle est à {:.1} % de sa référence. Les subventions, la fiscalité, les moyens de production, les grèves et l’électricité déterminent l’avancement des commandes. Les échéances sont réestimées chaque heure.",n.society.production_rate*100.),"Consultez la production et les commandes ; un soutien industriel agit progressivement.","watch",format!("{:.1} % de cadence",n.society.production_rate*100.),("defense","industry"),168,&mut notes);}
        if let Some(until)=n.society.judicial_block_until.filter(|h|*h>hour){self.report(hour,"social-court",("Alix Vernay","Présidente du Conseil des garanties"),"L’état d’urgence est suspendu",format!("Présidence, notre décision bloque une nouvelle déclaration d’urgence pendant encore {} heures. Les restrictions disproportionnées cessent ; le contrôle parlementaire et les garanties judiciaires restent applicables.",until.saturating_sub(hour)),"Rétablissez les libertés et la confiance institutionnelle. La décision du Conseil ne peut être contournée par une nouvelle déclaration.","urgent",format!("{} h de suspension",until.saturating_sub(hour)),("politics","institutions"),720,&mut notes);}
        if let Some(reform)=n.society.reform.as_ref().filter(|r|r.status=="pending"){self.report(hour,"social-reform",cabinet,"Votre réforme attend le Parlement",format!("Présidence, le vote sur les subventions, allègements et garanties sociales aura lieu dans {} heures. Chaque groupe se prononcera selon ses relations et ses priorités. Les mesures proposées ne s’appliquent pas encore.",reform.vote_hour.saturating_sub(hour)),"Négociez le soutien des groupes et consultez les coûts du projet.","info",format!("Vote dans {} h",reform.vote_hour.saturating_sub(hour)),("politics","social"),72,&mut notes);}
        if n.institutions.initialized {
            if let Some(motion)=n.institutions.motions.iter().find(|m|m.status=="pending") {
                let title=match motion.kind.as_str(){"censure"|"executive_censure"=>"L’opposition demande la chute du gouvernement","removal"=>"Votre mandat est menacé par une destitution",_=>"Le gouvernement attend la confiance"};
                self.report(hour,&format!("imotion-{}",motion.id),cabinet,title,format!("Présidence, le Parlement se prononcera dans {} heures. Il faudra {} votes favorables. Les relations avec les groupes, les difficultés du pays et la coalition pèseront sur leur décision.",motion.vote_hour.saturating_sub(hour),motion.threshold),"Rencontrez les groupes parlementaires et suivez le scrutin. Une censure fait tomber le cabinet ; une destitution adoptée termine votre mandat.",if motion.kind=="confidence"{"watch"}else{"urgent"},format!("{} voix requises · vote dans {} h",motion.threshold,motion.vote_hour.saturating_sub(hour)),("politics","confidence"),u64::MAX,&mut notes);
            }
            if let Some(motion)=n.institutions.motions.iter().rev().find(|m|m.status!="pending"&&hour.saturating_sub(m.vote_hour)<=24) {
                let label=match motion.kind.as_str(){"censure"|"executive_censure"=>"la motion de censure","removal"=>"la procédure de destitution",_=>"la confiance du gouvernement"};
                let consequence=if n.institutions.ended(){"Votre mandat est terminé."}else if n.institutions.government=="caretaker"{"Le cabinet reste en affaires courantes ; une nouvelle investiture est nécessaire."}else{"Le gouvernement est investi."};
                self.report(hour,&format!("institution-result-{}",motion.id),cabinet,"Le Parlement a rendu sa décision",format!("Présidence, {label} est {} : {} voix pour et {} contre, pour un seuil de {}. {consequence}",if motion.status=="adopted"{"adoptée"}else{"rejetée"},motion.yes,motion.no,motion.threshold),"Consultez le scrutin et les groupes qui ont voté pour.",if n.institutions.government=="caretaker"{"urgent"}else{"info"},format!("{} voix pour · {}",motion.yes,if motion.status=="adopted"{"adopté"}else{"rejeté"}),("politics","confidence"),u64::MAX,&mut notes);
            }
            if n.institutions.government=="caretaker"&&!n.institutions.ended() {
                let awaiting=n.institutions.motions.iter().find(|m|m.kind=="confidence"&&m.status=="pending");
                let campaign=n.institutions.elections.iter().find(|v|v.status=="campaign");
                let body=if let Some(m)=awaiting{format!("Le Premier ministre est nommé. Le Parlement votera la confiance dans {} heures de jeu ; le cabinet reste en affaires courantes jusqu’au résultat.",m.vote_hour.saturating_sub(hour))}else if let Some(v)=campaign{format!("Les législatives sont en cours : scrutin dans {} heures de jeu. Préparez les soutiens et nommez le gouvernement après le résultat.",v.vote_hour.saturating_sub(hour))}else{"Le cabinet assure les affaires courantes. Le dépôt ordinaire de budget attend une nouvelle confiance. Les décrets et guerres restent possibles avec leurs conséquences politiques.".into()};
                self.report(hour,"caretaker",cabinet,if awaiting.is_some(){"Le nouveau cabinet attend son investiture"}else{"Formation du gouvernement"},body,"Ouvrez Gouvernement : négociez les groupes, nommez le Premier ministre, puis reprenez le temps pour attendre le vote.",if awaiting.is_some()||campaign.is_some(){"watch"}else{"urgent"},"Confiance parlementaire nécessaire".into(),("politics","cabinet"),168,&mut notes);
            }
            if let Some(election)=n.institutions.elections.iter().find(|v|v.status=="campaign") {
                self.report(hour,&format!("election-{}",election.id),cabinet,"Les électeurs vont renouveler l’Assemblée",format!("Présidence, le scrutin législatif aura lieu dans {} heures. Popularité, relations avec les partis et difficultés du pays détermineront la nouvelle répartition des sièges.",election.vote_hour.saturating_sub(hour)),"Préparez vos alliances ; le gouvernement issu du scrutin devra obtenir la confiance.","watch",format!("Scrutin dans {} jours",election.vote_hour.saturating_sub(hour)/24),("politics","elections"),u64::MAX,&mut notes);
            }
            if let Some(election)=n.institutions.elections.iter().rev().find(|v|v.status=="completed"&&hour.saturating_sub(v.vote_hour)<=24) {
                self.report(hour,&format!("election-result-{}",election.id),cabinet,"Les résultats législatifs sont proclamés",format!("Présidence, les sièges ont été redistribués. Notre coalition dispose de {} sièges ; la majorité absolue est à {}. Nous devons former un gouvernement et obtenir son investiture.",n.coalition_seats(),n.majority()),"Examinez les résultats, négociez une coalition et nommez un Premier ministre.","watch",format!("{} sièges dans la coalition",n.coalition_seats()),("politics","elections"),u64::MAX,&mut notes);
            }
            if n.institutions.integrity<60. {
                self.report(hour,"integrity",("Lina Vermeil","Ministre de la Justice"),"L’intégrité des institutions se dégrade",format!("Présidence, l’intégrité institutionnelle est de {:.1} sur 100. Les restrictions d’urgence accumulées augmentent le risque d’une procédure de destitution dans notre constitution de scénario.",n.institutions.integrity),"Examinez la fin des restrictions et le financement d’une mission de contrôle indépendante.",if n.institutions.integrity<35.{"urgent"}else{"watch"},figure(n.institutions.integrity,"/ 100 d’intégrité"),("politics","institutions"),168,&mut notes);
            }
            if n.institutions.ended() {
                self.report(hour,"mandate-ended",cabinet,"Le Parlement a mis fin à votre mandat","Présidence, la procédure de destitution a obtenu les voix nécessaires. Le mandat prend fin et la simulation est arrêtée. Le bilan et les scrutins restent consultables.".into(),"Consultez le vote final et le bilan de votre mandat, puis choisissez une nouvelle campagne dans le menu.","urgent","Mandat terminé".into(),("politics","confidence"),u64::MAX,&mut notes);
            }
        }
        if n.grid.initialized {
            if n.grid.policy.rationing>0. {
                self.report(hour,"rationing",("Sacha Doreval","Ministre de l’Écologie"),"Le délestage pèse sur le pays",format!("Présidence, {:.1} % de la demande est réduite par les restrictions. Elles soulagent le réseau, mais pénalisent l’activité et la satisfaction. Notre réserve contient {:.1} GWh.",n.grid.policy.rationing,n.grid.storage_charge),"Réévaluez les restrictions, les batteries et les importations au regard du bilan horaire.","watch",figure(n.grid.policy.rationing,"% de délestage"),("energy","storage"),72,&mut notes);
            }
            if n.grid.annual_subsidy>e.gdp()*0.002 {
                self.report(hour,"electricity-subsidy",finance,"Le soutien au tarif électrique coûte davantage",format!("Présidence, la compensation entre prix de gros et tarif consommateur représente {:.1} millions {} annualisés. Elle entre dans les dépenses publiques, en plus du réseau et des importations.",n.grid.annual_subsidy,e.profile.currency),"Comparez le soutien au tarif avec les autres dépenses avant de modifier le prix payé par les consommateurs.","watch",figure(n.grid.annual_subsidy/e.gdp()*100.,"% du PIB de soutien"),("energy","power_prices"),168,&mut notes);
            }
            if let Some(project)=n.grid.projects.iter().rev().find(|p|p.status=="completed"&&hour.saturating_sub(p.finish_hour)<=24) {
                self.report(hour,&format!("power-complete-{}",project.id),("Sacha Doreval","Ministre de l’Écologie"),"Un nouvel équipement électrique entre en service",format!("Présidence, le chantier {} #{} est terminé. {:.3} {} sont ajoutés à notre parc et disponibles dans les calculs du réseau.",crate::electricity::label(&project.kind),project.id,project.capacity,if project.kind=="storage"{"GWh"}else{"GW"}),"Consultez le réseau et les chantiers pour préparer les prochaines capacités.","info",format!("Chantier #{} en service",project.id),("energy","power_projects"),u64::MAX,&mut notes);
            }
        }
        if initial {
            self.report(hour,"welcome",cabinet,"Votre cabinet prend ses fonctions",format!("Présidence, vos ministres vous présenteront les difficultés de {} et leurs propositions ici. Les rapports évoluent avec la partie ; un suivi revient après 24 heures de jeu.",e.profile.code),"Consultez un dossier, puis ouvrez le ministère concerné pour préparer votre décision.","info","Briefing de prise de fonctions".into(),("statistics","indicators"),u64::MAX,&mut notes);
        }
        self.report(hour,"accounts",finance,"Le point budgétaire",format!("Présidence, les recettes annualisées sont de {} et les dépenses, intérêts compris, de {}. Le solde est de {}. Les emprunts financent la trésorerie mais augmentent aussi la dette.",figure(accounts.revenue,&format!("M{}",e.profile.currency)),figure(accounts.spending,&format!("M{}",e.profile.currency)),figure(accounts.balance,&format!("M{}",e.profile.currency))),"Examinez les comptes avant de modifier les impôts ou les crédits des ministères.","info",figure(accounts.balance/gdp*100.,"% du PIB de solde"),("economy","accounts"),168,&mut notes);
        // Alerts react hourly; routine visitors are spread over the game calendar.
        if debt>=80. {self.report(hour,"debt",finance,"La dette appelle votre attention",format!("Présidence, la dette atteint {}. Le coût estimé d’un nouvel emprunt est de {}. Réduire les services trop vite peut aussi affaiblir la croissance.",figure(debt,"% du PIB"),figure(e.borrowing_rate(),"%")),"Comparez dépenses, recettes et croissance avant de préparer un plan de financement.",if debt>=120.{"urgent"}else{"watch"},figure(debt,"% du PIB"),("economy","debt"),168,&mut notes);}
        if deficit>3. {self.report(hour,"deficit",finance,"Les comptes restent en déficit",format!("Présidence, le déficit annualisé est de {}. À politique inchangée, il consomme notre trésorerie puis alimente les emprunts.",figure(deficit,"% du PIB")),"Préparez un arbitrage entre fiscalité et dépenses dans le budget de l’État.",if deficit>8.{"urgent"}else{"watch"},figure(deficit,"% du PIB"),("economy","budget"),168,&mut notes);}
        let interest_share=accounts.interest/accounts.revenue.max(0.001)*100.;
        if interest_share>10. {self.report(hour,"interest",finance,"Le poids des intérêts augmente",format!("Présidence, le service des intérêts représente {}. Ces sommes réduisent notre marge pour l’éducation, la santé et la sécurité.",figure(interest_share,"% des recettes")),"Consultez les émissions obligataires et leurs échéances avant de lever de nouveaux fonds.",if interest_share>25.{"urgent"}else{"watch"},figure(interest_share,"% des recettes"),("economy","loans"),168,&mut notes);}
        if accounts.balance<0.&&e.cash/(-accounts.balance)*365.<7. {self.report(hour,"treasury",finance,"Notre réserve de trésorerie est faible",format!("Présidence, la réserve couvre environ {} du déficit projeté. Le moteur refinance le manque automatiquement : ce n’est pas une faillite immédiate, mais la dette continuera de monter.",figure(e.cash/(-accounts.balance)*365.,"jours")),"Étudiez les emprunts et une trajectoire budgétaire soutenable.","watch",figure(e.cash,&format!("M{} en trésorerie",e.profile.currency)),("economy","loans"),168,&mut notes);}
        if e.growth<0. {self.report(hour,"recession",finance,"L’activité économique se contracte",format!("Présidence, la croissance réelle annualisée est de {}. La fiscalité, les capacités publiques, le commerce et l’énergie influencent cette trajectoire.",figure(e.growth,"%")),"Analysez les facteurs du ralentissement avant d’ajuster les taxes ou l’investissement.",if e.growth< -3.{"urgent"}else{"watch"},figure(e.growth,"% de croissance"),("economy","overview"),168,&mut notes);}
        if e.inflation>4. {self.report(hour,"inflation",finance,"Le pouvoir d’achat est sous pression",format!("Présidence, l’inflation atteint {}. Une hausse de TVA ou un manque d’électricité peut amplifier la pression sur les prix.",figure(e.inflation,"%")),"Comparez la fiscalité de consommation et le bilan électrique avant de décider.",if e.inflation>10.{"urgent"}else{"watch"},figure(e.inflation,"% d’inflation"),("economy","taxes"),168,&mut notes);}
        if self.prisons.occupancy>105. {self.report(hour,"prisons",justice,"Les prisons dépassent leur capacité",format!("Présidence, notre modèle pénitentiaire compte {:.0} détenus pour {:.0} places : {} d’occupation. Le financement des prisons augmente la capacité progressivement ; les tribunaux influencent les sorties.",self.prisons.prisoners,self.prisons.capacity,figure(self.prisons.occupancy,"%")),"Réexaminez les crédits de la Justice et la part affectée à l’administration pénitentiaire.",if self.prisons.occupancy>140.{"urgent"}else{"watch"},figure(self.prisons.occupancy,"% d’occupation"),("economy","justice"),168,&mut notes);}
        if programs[5][0]<80. {self.report(hour,"courts",justice,"Les tribunaux perdent en capacité",format!("Présidence, la capacité du programme Tribunaux est de {}. Un financement insuffisant ralentit les sorties du système pénitentiaire dans notre scénario.",figure(programs[5][0],"/ 100")),"Rééquilibrez les programmes de Justice en tenant compte des délais de montée en capacité.","watch",figure(programs[5][0],"/ 100"),("economy","justice"),168,&mut notes);}
        let ministries=[(1,"health","Maya Delcourt","Ministre de la Santé","La capacité de soins se dégrade","Les moyens de santé diminuent et la mortalité projetée en dépend.","Préparez un arbitrage entre hôpitaux, proximité et prévention."),(2,"education","Hugo Clairmont","Ministre de l’Éducation","L’enseignement manque de moyens","La capacité éducative diminue ; sa reconstitution prend plusieurs années.","Réexaminez les crédits des écoles et la répartition entre les cycles."),(4,"police","Adrien Solenne","Ministre de l’Intérieur","La sécurité intérieure perd des moyens","La capacité de la police est en retrait par rapport au début du scénario.","Rééquilibrez police de terrain, enquêtes et secours."),(0,"social","Émile Varenne","Ministre des Solidarités","Les solidarités sont sous tension","La capacité des services sociaux diminue, ce qui pèse sur la satisfaction et la natalité.","Examinez retraites, aides sociales et accompagnement vers l’emploi."),(6,"infrastructure","Théo Montel","Ministre des Infrastructures","L’entretien des réseaux ralentit","Nos infrastructures perdent de la capacité et freinent l’activité.","Comparez routes, rail et équipements portuaires avant d’arbitrer."),(7,"research","Inès Valcourt","Ministre de la Recherche","La recherche perd en capacité","Les capacités de recherche reculent ; les programmes ont des délais longs.","Préparez une trajectoire durable pour la recherche et l’innovation."),(8,"ecology","Sacha Doreval","Ministre de l’Écologie","La transition manque de moyens","Les capacités écologiques reculent et l’efficacité énergétique en souffre.","Examinez efficacité énergétique, eau et énergies renouvelables."),(3,"military","Nora Belvaux","Ministre de la Défense","La disponibilité militaire diminue","La capacité militaire est en recul et influence le rapport de force des campagnes.","Étudiez les crédits des forces terrestres, navales et aériennes.")];
        for (index,page,name,role,title,description,recommendation) in ministries {
            if services[index]<80. {self.report(hour,&format!("capacity-{page}"),(name,role),title,format!("Présidence, {description} L’indice actuel est de {}.",figure(services[index],"/ 100")),recommendation,if services[index]<55.{"urgent"}else{"watch"},figure(services[index],"/ 100"),("economy",page),168,&mut notes);}
        }
        if e.unemployment>9. {self.report(hour,"employment",("Émile Varenne","Ministre des Solidarités"),"L’emploi demande un arbitrage",format!("Présidence, le chômage est de {}. Il affaiblit la satisfaction, influence les départs à l’étranger et accroît les admissions pénitentiaires du modèle.",figure(e.unemployment,"%")),"Consultez les moyens d’accompagnement vers l’emploi et la conjoncture.",if e.unemployment>18.{"urgent"}else{"watch"},figure(e.unemployment,"% de chômage"),("economy","social"),168,&mut notes);}
        if n.energy.shortage>0.01 {self.report(hour,"electricity",("Sacha Doreval","Ministre de l’Écologie"),"La production ne couvre plus la demande",format!("Présidence, {} de la demande électrique reste non couverte après importations. Cette pénurie affecte croissance, prix et satisfaction.",figure(n.energy.shortage*100.,"%")),"Revoyez les importations et les investissements ; les nouvelles capacités prennent du temps.",if n.energy.shortage>0.1{"urgent"}else{"watch"},figure(n.energy.shortage*100.,"% non couvert"),("energy","electricity"),72,&mut notes);}
        if n.energy.imports/n.energy.demand.max(0.001)>0.15 {self.report(hour,"energy-imports",("Sacha Doreval","Ministre de l’Écologie"),"Notre électricité dépend des importations",format!("Présidence, les importations couvrent {} de la demande et leur facture entre dans le budget national.",figure(n.energy.imports/n.energy.demand*100.,"%")),"Comparez le coût des importations à un investissement dans le parc de production.","watch",figure(n.energy.imports,"TWh importés / an"),("energy","transition"),168,&mut notes);}
        if n.demography.annual_deaths>n.demography.annual_births {self.report(hour,"births",("Émile Varenne","Ministre des Solidarités"),"Les décès dépassent les naissances",format!("Présidence, notre projection annuelle compte {:.0} naissances et {:.0} décès. Santé, politique familiale et conditions sociales influencent ce solde.",n.demography.annual_births,n.demography.annual_deaths),"Examinez le soutien aux familles et les capacités de soins.","watch",format!("{:.0} habitants / an de solde naturel",n.demography.annual_births-n.demography.annual_deaths),("population","demography"),336,&mut notes);}
        if n.demography.annual_departures>n.demography.annual_arrivals {self.report(hour,"migration",("Adrien Solenne","Ministre de l’Intérieur"),"Le solde migratoire est négatif",format!("Présidence, les départs projetés dépassent les arrivées de {:.0} personnes par an. Emploi, intégration, guerre et pénuries influencent l’attractivité.",n.demography.annual_departures-n.demography.annual_arrivals),"Consultez les quotas et l’intégration, puis les causes économiques des départs.","watch",format!("{:.0} personnes / an",n.demography.annual_arrivals-n.demography.annual_departures),("population","migration"),168,&mut notes);}
        if !n.has_majority() {self.report(hour,"majority",cabinet,"Il nous manque une majorité",format!("Présidence, la coalition rassemble {} sièges ; {} sont nécessaires à la majorité. Les projets fiscaux doivent obtenir le vote des partis et une guerre requiert une coalition majoritaire.",n.coalition_seats(),n.majority()),"Rencontrez les chefs de partis et négociez une coalition.","watch",format!("{} / {} sièges",n.coalition_seats(),n.majority()),("politics","parties"),336,&mut notes);}
        if let Some(bill)=n.bills.iter().rev().find(|b|b.status=="pending") {self.report(hour,&format!("bill-{}",bill.id),cabinet,"Le vote approche au Parlement",format!("Présidence, le projet #{} sera voté dans {} heures. Les relations avec chaque parti et les arbitrages du texte détermineront les soutiens.",bill.id,bill.vote_hour.saturating_sub(hour)),"Suivez les intentions des partis avant le scrutin.","info",format!("Vote dans {} h",bill.vote_hour.saturating_sub(hour)),("politics","votes"),u64::MAX,&mut notes);}
        if let Some(bill)=n.bills.iter().rev().find(|b|["adopted","rejected"].contains(&b.status.as_str())&&hour.saturating_sub(b.vote_hour)<=24) {self.report(hour,&format!("vote-{}",bill.id),cabinet,"Le résultat du vote est arrivé",format!("Présidence, le texte #{} est {} : {} voix pour et {} contre. Un texte adopté entre en vigueur au prochain minuit.",bill.id,if bill.status=="adopted"{"adopté"}else{"rejeté"},bill.yes,bill.no),"Consultez le détail du scrutin et les mesures en vigueur.",if bill.status=="rejected"{"watch"}else{"info"},format!("{} voix pour",bill.yes),("politics","votes"),u64::MAX,&mut notes);}
        if n.popularity<35. {self.report(hour,"popularity",cabinet,"La confiance dans votre mandat recule",format!("Présidence, la popularité est de {}. Emploi, inflation, services publics, pénuries et conflits alimentent cet indicateur.",figure(n.popularity,"%")),"Examinez les indicateurs du mandat et les alertes prioritaires.",if n.popularity<20.{"urgent"}else{"watch"},figure(n.popularity,"% de popularité"),("statistics","indicators"),168,&mut notes);}
        if n.stability<40. {self.report(hour,"stability",cabinet,"Les institutions sont fragilisées",format!("Présidence, la stabilité est de {}. Une coalition majoritaire et la confiance publique aident à la rétablir progressivement.",figure(n.stability,"/ 100")),"Travaillez les alliances parlementaires et les difficultés qui pèsent sur la popularité.","urgent",figure(n.stability,"/ 100"),("politics","parliament"),168,&mut notes);}
        let diplomat=("Alice Montbrun","Ministre des Affaires étrangères");
        for meeting in n.meetings.iter().filter(|m|m.status=="ready") {
            let target=if meeting.kind=="party" {n.parties.iter().find(|p|p.id==meeting.target).map(|p|p.name.as_str())}else{n.relations.iter().find(|r|r.code==meeting.target).map(|r|r.name.as_str())}.unwrap_or(&meeting.target);
            let leader=if meeting.kind=="party"{n.parties.iter().find(|p|p.id==meeting.target).map(|p|p.leader.clone()).unwrap_or_default()}else{n.relations.iter().find(|r|r.code==meeting.target).map(|r|crate::leaders::leader(&r.code,&r.continent)["name"].as_str().unwrap_or("Dirigeant").to_owned()).unwrap_or_default()};
            self.report(hour,&format!("meeting-{}",meeting.id),(&leader,"Votre interlocuteur"),"Votre rendez-vous est prêt",format!("Je suis disponible pour notre entretien avec {target}. Parlons de : {}.",meeting.subject),"Ouvrez ce message pour recevoir votre interlocuteur et choisir vos réponses.","info","Entretien disponible".into(),("diplomacy","agenda"),u64::MAX,&mut notes);
        }
        if let Some(r)=n.relations.iter().filter(|r|r.score()< -45.&&!r.sanctions).min_by(|a,b|a.score().total_cmp(&b.score())) {self.report(hour,"diplomatic-tension",diplomat,"Une relation diplomatique se détériore",format!("Présidence, la relation avec {} est de {}. Dans ces conditions, une demande d’entretien peut être refusée.",r.name,figure(r.score(),"/ 100")),"Consultez cette relation avant toute sanction, aide ou négociation.","watch",figure(r.score(),"/ 100"),("diplomacy","relations"),168,&mut notes);}
        if n.relations.iter().any(|r|r.sanctions) {self.report(hour,"sanctions",diplomat,"Les sanctions ont un coût économique",format!("Présidence, {} pays sont sous sanctions. Les accords concernés sont suspendus et la croissance du scénario en subit les effets.",n.relations.iter().filter(|r|r.sanctions).count()),"Réexaminez vos sanctions et leurs objectifs dans les accords diplomatiques.","watch","Échanges perturbés".into(),("diplomacy","agreements"),168,&mut notes);}
        let fronts=n.wars.iter().filter(|w|w.active).count();
        if n.military.initialized {
            let general=("Nora Belvaux","Ministre de la Défense");
            if let Some(f)=n.military.fronts.iter().filter(|f|f.status=="active"&&f.supply<50.&&n.military.units.iter().any(|u|u.front==Some(f.region_id)&&u.status=="deployed")).min_by(|a,b|a.supply.total_cmp(&b.supply)) {self.report(hour,"military-supply",general,"Un front manque de ravitaillement",format!("Présidence, le front de {} reçoit {:.0} % du ravitaillement nécessaire. Les stocks, l’effort logistique et les dégâts régionaux influencent la livraison aux unités.",f.name,f.supply),"Revoyez les dépôts, la logistique et la posture du front.",if f.supply<20.{"urgent"}else{"watch"},figure(f.supply,"% ravitaillé"),("defense","logistics"),72,&mut notes);}
            let damaged=n.military.units.iter().filter(|u|u.status!="destroyed"&&u.strength<35.).count();
            if damaged>0 {self.report(hour,"military-refit",general,"Des unités doivent être reconstituées",format!("Présidence, {damaged} groupement(s) sont sous 35 % de leur effectif. Les pertes ne se réparent pas automatiquement : il faut rappeler les unités puis engager des réservistes et des équipements."),"Examinez les déploiements et planifiez sept jours de reconstitution.","watch",format!("{damaged} unité(s) affaiblie(s)"),("defense","deployments"),168,&mut notes);}
            if let Some(s)=n.military.strikes.iter().rev().find(|s|s.status=="pending") {self.report(hour,&format!("military-strike-{}",s.id),general,"L’opération de bombardement est en préparation",format!("Présidence, l’opération #{} doit s’exécuter dans {} heures avec {} groupement(s). Les munitions sont engagées. Vous pouvez encore annuler avant son exécution, avec remboursement partiel.",s.id,s.execute_hour.saturating_sub(hour),s.units.len()),"Suivez la préparation, les unités engagées et le risque civil.","info",format!("Exécution dans {} h",s.execute_hour.saturating_sub(hour)),("defense","bombardments"),u64::MAX,&mut notes);}
            if let Some(s)=n.military.strikes.iter().rev().find(|s|s.status=="completed"&&hour.saturating_sub(s.execute_hour)<=24) {self.report(hour,&format!("military-strike-result-{}",s.id),general,"Le rapport du bombardement est arrivé",format!("Présidence, l’opération #{} a produit {:.1} points d’impact. Les pertes propres sont estimées à {:.0} personnes, les victimes civiles à {:.0}. L’état du front et les relations ont été actualisés.",s.id,s.damage,s.friendly_losses,s.civilian_losses),"Consultez le résultat et réévaluez l’engagement avant une nouvelle opération.",if s.civilian_losses>5.{"watch"}else{"info"},figure(s.damage,"points d’impact"),("defense","bombardments"),u64::MAX,&mut notes);}
            if let Some(o)=n.military.orders.iter().rev().find(|o|o.status=="delivered"&&hour.saturating_sub(o.finish_hour)<=24) {self.report(hour,&format!("military-delivery-{}",o.id),general,"De nouvelles unités sont disponibles",format!("Présidence, la commande #{} est livrée : {} groupement(s) {} ont terminé leur formation et sont disponibles dans la réserve.",o.id,o.count,crate::military::label(&o.kind)),"Affectez les nouvelles forces ou conservez-les pour protéger le territoire.","info",format!("{} unité(s) livrée(s)",o.count),("defense","deployments"),u64::MAX,&mut notes);}
            if n.military.fatigue>40. {self.report(hour,"military-fatigue",general,"La guerre épuise le pays",format!("Présidence, la fatigue atteint {:.1} sur 100. Elle pèse sur le moral des unités ; la mobilisation et les conflits perturbent aussi l’économie.",n.military.fatigue),"Consultez le bilan des fronts et les possibilités de retrait ou de cessez-le-feu.",if n.military.fatigue>70.{"urgent"}else{"watch"},figure(n.military.fatigue,"/ 100 de fatigue"),("defense","reports"),168,&mut notes);}
            if n.military.home_damage>1. {self.report(hour,"military-home-damage",general,"Les ripostes affectent notre territoire",format!("Présidence, les dégâts dans notre pays atteignent {:.1} sur 100. Ils réduisent la disponibilité électrique et perturbent la croissance. Les unités de chasse et de défense antiaérienne en réserve protègent le territoire.",n.military.home_damage),"Revoyez la défense nationale, le contrôle aérien des fronts et les réparations logistiques.","watch",figure(n.military.home_damage,"/ 100 de dégâts"),("defense","reports"),72,&mut notes);}
        }
        if fronts>0&&!n.operations.initialized {self.report(hour,"war",("Nora Belvaux","Ministre de la Défense"),"Le rapport des opérations est arrivé",format!("Présidence, {fronts} front(s) sont actifs. Le surcoût annuel de guerre est de {} du PIB ; les pertes cumulées sur ces fronts sont de {:.0} personnes.",figure(fronts as f64*0.35,"%"),n.wars.iter().filter(|w|w.active).map(|w|w.losses).sum::<f64>()),"Examinez la progression des fronts et les possibilités de cessez-le-feu.","urgent",format!("{fronts} front(s) actif(s)"),("defense","fronts"),72,&mut notes);}
        if let Some(b)=n.bonds.iter().find(|b|b.status=="active"&&b.maturity_hour>=hour&&b.maturity_hour-hour<=720) {self.report(hour,&format!("bond-{}",b.id),finance,"Une obligation arrive à échéance",format!("Présidence, l’émission #{} de {} arrive à échéance dans {} jours. La trésorerie disponible remboursera le principal ; le reliquat sera refinancé.",b.id,figure(b.amount,&format!("M{}",e.profile.currency)),(b.maturity_hour-hour)/24),"Anticipez les besoins de trésorerie et le coût du refinancement.","watch",format!("Échéance dans {} jours",(b.maturity_hour-hour)/24),("economy","loans"),u64::MAX,&mut notes);}
        // One routine briefing per week; each department returns every twelve weeks.
        let day=hour/24;
        if day>=self.last_routine_day.saturating_add(7) {
            self.last_routine_day=day;
            match (day/7-1)%12 {
                0=>self.report(hour,"education-brief",("Hugo Clairmont","Ministre de l’Éducation"),"Le point sur l’enseignement",format!("Présidence, l’indice éducatif est de {}. Les crédits votés aujourd’hui monteront en capacité sur deux à trois ans et demi selon les programmes.",figure(services[2],"/ 100")),"Fixez des priorités entre écoles, secondaire et supérieur.","info",figure(services[2],"/ 100"),("economy","education"),168,&mut notes),
                1=>self.report(hour,"health-brief",("Maya Delcourt","Ministre de la Santé"),"Notre bilan de santé publique",format!("Présidence, la capacité de soins est de {} et le taux de mortalité projeté de {}. Les moyens hospitaliers et la prévention évoluent progressivement.",figure(services[1],"/ 100"),figure(n.demography.death_rate,"‰")),"Consultez les trois programmes de santé pour préparer vos arbitrages.","info",figure(services[1],"/ 100"),("economy","health"),168,&mut notes),
                2=>self.report(hour,"police-brief",("Adrien Solenne","Ministre de l’Intérieur"),"Le point sur la sécurité intérieure",format!("Présidence, nos capacités de police sont de {}. Les effectifs de terrain, les enquêtes et les secours dépendent de la répartition des crédits.",figure(services[4],"/ 100")),"Examinez la police et la protection civile.","info",figure(services[4],"/ 100"),("economy","police"),168,&mut notes),
                3=>self.report(hour,"energy-brief",("Sacha Doreval","Ministre de l’Écologie"),"Le bilan de notre réseau électrique",format!("Présidence, la production annualisée est de {} pour une demande de {}. Le mix actuel est à {:.1} % nucléaire et {:.1} % renouvelable.",figure(n.energy.production,"TWh"),figure(n.energy.demand,"TWh"),n.energy.nuclear_share,n.energy.renewable_share),"Planifiez le mix et les investissements en tenant compte des délais.","info",figure(n.energy.production,"TWh / an"),("energy","electricity"),168,&mut notes),
                4=>self.report(hour,"diplomacy-brief",diplomat,"Nos possibilités de coopération",format!("Présidence, nous avons {} accords commerciaux et {} pactes de défense. Un entretien récent et de bonnes relations sont nécessaires pour en signer d’autres.",n.relations.iter().filter(|r|r.trade_agreement).count(),n.relations.iter().filter(|r|r.alliance).count()),"Choisissez vos partenaires et demandez un entretien dans l’agenda.","info","Préparer nos rencontres".into(),("diplomacy","agenda"),168,&mut notes),
                5=>self.report(hour,"demography-brief",("Émile Varenne","Ministre des Solidarités"),"Le bilan des familles et de la population",format!("Présidence, la projection annuelle compte {:.0} naissances, {:.0} décès, {:.0} arrivées et {:.0} départs. Les effets de nos décisions s’accumulent heure par heure.",n.demography.annual_births,n.demography.annual_deaths,n.demography.annual_arrivals,n.demography.annual_departures),"Comparez le soutien familial et l’intégration aux objectifs de population.","info",figure(n.demography.birth_rate,"‰ de natalité"),("population","demography"),168,&mut notes),
                6=>self.report(hour,"infrastructure-brief",("Théo Montel","Ministre des Infrastructures"),"Les priorités de nos réseaux",format!("Présidence, l’indice d’infrastructures est de {}. L’entretien des routes, le rail et les plateformes de transport concourent aux capacités économiques.",figure(services[6],"/ 100")),"Consultez les programmes d’infrastructures avant le prochain budget.","info",figure(services[6],"/ 100"),("economy","infrastructure"),168,&mut notes),
                7=>self.report(hour,"research-brief",("Inès Valcourt","Ministre de la Recherche"),"Nos investissements de long terme",format!("Présidence, la recherche affiche un indice de {}. Selon le programme, les crédits mettent un an et demi à trois ans à produire leur capacité.",figure(services[7],"/ 100")),"Construisez une trajectoire pour les laboratoires, l’industrie et la formation.","info",figure(services[7],"/ 100"),("economy","research"),168,&mut notes),
                8=>self.report(hour,"justice-brief",justice,"Le dossier de la Justice",format!("Présidence, nos prisons comptent {:.0} détenus pour {:.0} places dans le modèle. La capacité des tribunaux est de {}.",self.prisons.prisoners,self.prisons.capacity,figure(programs[5][0],"/ 100")),"Coordonnez tribunaux, prisons et accès au droit dans le budget de la Justice.","info",figure(self.prisons.occupancy,"% d’occupation"),("economy","justice"),168,&mut notes),
                9=>self.report(hour,"defense-brief",("Nora Belvaux","Ministre de la Défense"),"La disponibilité des forces",format!("Présidence, la capacité militaire est de {} et {fronts} front(s) sont actifs. Les investissements navals nécessitent davantage de temps que les programmes terrestres.",figure(services[3],"/ 100")),"Consultez la répartition des crédits de défense.","info",figure(services[3],"/ 100"),("economy","military"),168,&mut notes),
                10=>self.report(hour,"ecology-brief",("Sacha Doreval","Ministre de l’Écologie"),"Le bilan de la transition",format!("Présidence, les émissions électriques du scénario sont de {}. L’efficacité énergétique des services publics réduit la demande d’électricité.",figure(n.energy.emissions,"Mt / an")),"Coordonnez votre budget écologique avec le mix électrique.","info",figure(n.energy.emissions,"Mt / an"),("energy","transition"),168,&mut notes),
                _=>self.report(hour,"weekly-economy",finance,"Le rapport de conjoncture",format!("Présidence, croissance réelle : {}, inflation : {}, chômage : {}. Notre dette représente {} du PIB.",figure(e.growth,"%"),figure(e.inflation,"%"),figure(e.unemployment,"%"),figure(debt,"%")),"Comparez les indicateurs et les effets des mesures adoptées avant un nouvel arbitrage.","info",figure(e.growth,"% de croissance"),("economy","overview"),168,&mut notes),
            }
        }
        if n.europe.initialized {
            let delegate=("Anaïs Verdan","Représentante permanente auprès de l’Union européenne");
            if n.europe.funds_suspended {self.report(hour,"eu-funds",delegate,"Les fonds européens sont suspendus",format!("{} Votre contribution annuelle de {:.1} millions {} reste due, mais les fonds ne sont plus versés.",n.europe.suspension_reason,n.europe.annual_contribution,e.profile.currency),"Rétablissez les garanties institutionnelles ou signez la paix avec l’État membre concerné. Consultez le budget européen.","urgent","Fonds suspendus".into(),("europe","budget"),168,&mut notes);}
            if let Some(p)=n.europe.proposals.iter().find(|p|p.status=="pending") {self.report(hour,&format!("eu-vote-{}",p.id),delegate,"Un dossier européen attend les délégations",format!("Dossier #{} : {} États favorables, {:.1} % de population. {} Vote dans {} heures de jeu.",p.id,p.yes_states,p.population_share,p.reason,p.vote_hour.saturating_sub(hour)),"Négociez les délégations, choisissez la position de votre pays et reprenez le temps depuis le Conseil européen.","watch",format!("{} États favorables",p.yes_states),("europe","council"),168,&mut notes);}
            if let Some(event)=n.events.iter().rev().find(|event|event.kind=="europe"&&hour.saturating_sub(event.hour)<=24&&(event.text.contains("adopt")||event.text.contains("rejet")||event.text.contains("adhésion")||event.text.contains("retrait"))) {self.report(hour,&format!("eu-event-{}",event.id),delegate,"Décision des institutions européennes",event.text.clone(),"Consultez les décisions et leurs conséquences dans Union européenne.","info","Dossier européen".into(),("europe","council"),87600,&mut notes);}
        }
        if let Some(s)=n.diplomacy.summits.iter().find(|s|s.status=="open"){
            let pending=s.resolutions.iter().filter(|r|r.player_vote.is_none()).count();
            self.report(hour,&format!("summit-{}",s.id),("Alice Montbrun","Ministre des Affaires étrangères"),"Un sommet international s’ouvre",format!("{} réunit {} pays. {} résolution(s) attendent votre position ; vote dans {} heures de jeu. Sans position, votre délégation s’abstient.",s.name,s.participants.len(),pending,s.vote_hour.saturating_sub(hour)),"Choisissez votre vote sur chaque résolution : voter avec un pays améliore vos relations, voter contre les dégrade.","watch",format!("{pending} vote(s) en attente"),("diplomacy","summits"),168,&mut notes);
        }
        for event in n.world.decisions.iter().rev().filter(|event|event.kind=="war"&&hour.saturating_sub(event.hour)<=24).take(1){
            let topic=format!("world-war-{}",event.id);
            let country_name=|code:&str|n.relations.iter().find(|r|r.code==code).map(|r|r.name.as_str()).unwrap_or(code).to_string();
            let title=event.target.as_deref().map(|target|format!("{} a déclaré la guerre à {}",country_name(&event.actor),country_name(target))).unwrap_or_else(||"Un conflit éclate à l’étranger".into());
            self.report(hour,&topic,diplomat,&title,event.text.clone(),"Consultez Situation mondiale pour les belligérants, les pertes et les territoires. Un conflit chez un partenaire commercial affecte notre croissance.","watch","Situation internationale".into(),("diplomacy","world"),u64::MAX,&mut notes);
            if event.kind=="peace"{if let Some(treaty)=n.operations.treaties.iter().rev().find(|t|t.status=="accepted"&&t.proposed_hour==event.hour&&event.target.as_ref().is_some_and(|other|(t.a==event.actor&&t.b==*other)||(t.b==event.actor&&t.a==*other))){if let Some(message)=self.inbox.iter_mut().find(|m|m.topic==topic){message.peace_treaty=Some(treaty.clone());message.peace_result=treaty.result.clone();}}}
        }
        if let Some(event)=n.events.iter().rev().find(|event|event.kind=="taxes"&&hour.saturating_sub(event.hour)<=24){
            self.report(hour,&format!("tax-reform-{}",event.id),finance,"Réaction à la réforme fiscale",event.text.clone(),"Consultez les impôts en vigueur et les recettes publiques. La satisfaction évoluera ensuite avec l’emploi, les prix et les services.","info",format!("Popularité {:.1} / 100",n.popularity),("economy","taxes"),u64::MAX,&mut notes);
        }
        for campaign in n.operations.campaigns.iter().filter(|c|c.active&&(c.a==e.profile.code||c.b==e.profile.code)&&c.capitulated.is_some()){
            let surrendered=campaign.capitulated.as_deref().unwrap_or("");
            let own=surrendered==e.profile.code;
            let country=if own{e.profile.code.as_str()}else{surrendered};
            let name=n.relations.iter().find(|r|r.code==country).map(|r|r.name.as_str()).unwrap_or(country);
            let title=if own{"Nos forces demandent la reddition".to_string()}else{format!("{name} demande la reddition")};
            let body=if own{"Nos forces ont atteint le seuil de reddition. Les combats continuent jusqu’à la signature d’un accord.".to_string()}else{format!("{name} demande la fin des combats. La guerre continue tant qu’aucun traité n’est signé. Vous pouvez choisir les conditions de paix et les territoires à demander.")};
            self.report(hour,&format!("operation-surrender-{}",campaign.id),("Nora Belvaux","Ministre de la Défense"),&title,body,"Ouvrez les négociations pour examiner les conditions et les territoires disponibles.","urgent","Décision de paix".into(),("defense","peace"),u64::MAX,&mut notes);
        }
        for treaty in n.operations.treaties.iter().filter(|t|t.status=="awaiting_player"&&(t.a==e.profile.code||t.b==e.profile.code)){
            self.report(hour,&format!("operation-peace-{}",treaty.id),("Nora Belvaux","Ministre de la Défense"),"Une proposition de paix vous attend",format!("{} Conditions : {}, indemnité {:.1} millions {}. Vous pouvez accepter ou négocier d’autres conditions.",treaty.reason,treaty.terms,treaty.amount,e.profile.currency),"Ouvrez Défense → Traités pour répondre.","watch","Votre réponse est attendue".into(),("defense","peace"),u64::MAX,&mut notes);
        }
        let mut peace_pairs=std::collections::HashSet::new();
        for treaty in n.operations.treaties.iter().rev().filter(|t|["accepted","refused"].contains(&t.status.as_str())&&(t.a==e.profile.code||t.b==e.profile.code)){
            let other=if treaty.a==e.profile.code{&treaty.b}else{&treaty.a};
            let latest=peace_pairs.insert(other.clone());
            if self.peace_results.contains(&treaty.id)||self.inbox.iter().any(|m|m.topic==format!("peace-result-{}",treaty.id)){continue;}
            // Recover the latest completed agreement from old saves, without inventing population transfers.
            if treaty.result.is_none()&&(!latest||treaty.status!="accepted"){continue;}
            let result=treaty.result.clone().unwrap_or_else(||n.operations.peace_result(treaty,n,e,hour,None));
            let country=n.relations.iter().find(|r|r.code==*other).map(|r|r.name.as_str()).unwrap_or(other);
            let topic=format!("peace-result-{}",treaty.id);
            let body=if treaty.status=="accepted"{format!("L’accord avec {country} est signé. {} Le bilan récapitule les pertes de chaque camp et les effets effectivement appliqués.",treaty.reason)}else{format!("{country} : la proposition n’a pas été retenue. {} Les conditions demandées ne sont pas appliquées ; les combats peuvent continuer.",treaty.reason)};
            if self.inbox.len()>=80{let index=self.inbox.iter().position(|m|["read","archived"].contains(&m.status.as_str())).or_else(||self.inbox.iter().position(|m|!deadline(&m.topic))).unwrap_or(0);self.inbox.remove(index);}
            self.report(hour,&topic,("Nora Belvaux","Ministre de la Défense"),if treaty.status=="accepted"{"Paix signée · bilan de la guerre"}else{"Proposition de paix refusée"},body,if treaty.status=="accepted"{"Consultez le bilan humain, matériel et territorial de l’accord."}else{"Examinez le rapport de forces et proposez des conditions différentes depuis les négociations de paix."},"watch",if treaty.status=="accepted"{"Traité appliqué"}else{"Conditions refusées"}.into(),("defense","peace"),u64::MAX,&mut notes);
            let campaign=result.briefing.as_ref().map(|b|b.campaign);
            let attached=if let Some(message)=self.inbox.iter_mut().find(|m|m.topic==topic){message.peace_result=Some(result);message.peace_treaty=Some(treaty.clone());true}else{false};
            if attached{self.peace_results.push(treaty.id);if treaty.status=="accepted"{if let Some(campaign)=campaign{self.inbox.retain(|m|war_subject(&m.topic,&n.operations).is_none_or(|v|v.0!=campaign));}}}
        }
        if self.peace_results.len()>80{self.peace_results.retain(|id|n.operations.treaties.iter().any(|t|t.id==*id));}
        if let Some(impact)=n.operations.territorial_impacts.iter().find(|v|v.country==e.profile.code){
            if impact.occupation>0.05{self.report(hour,"territory-occupation",("Nora Belvaux","Ministre de la Défense"),if impact.occupation>0.8{"Notre administration a perdu la majeure partie du territoire"}else{"L’occupation prive l’État de ressources"},format!("{:.1} % du territoire pondéré est occupé. {:.0} habitants échappent à notre administration ; {:.1} millions {} de production annuelle sont indisponibles. Les usines occupées ne livrent plus nos dépôts.",impact.occupation*100.,impact.unavailable_population,impact.unavailable_output,e.profile.currency),"Libérez les territoires ou examinez les conditions d’un accord de paix. Les offres adverses sont consultables ici.",if impact.occupation>0.8{"urgent"}else{"watch"},figure(impact.occupation*100.,"% occupé"),("defense","peace"),336,&mut notes);}
            if impact.damage>0.02{self.report(hour,"urban-reconstruction",("Sofia Darnel","Ministre des Infrastructures"),"Les destructions réduisent les recettes des villes",format!("Dégâts urbains pondérés : {:.1} %. Les villes libérées et hors combats se reconstruisent quotidiennement, avec des dépenses et une récupération progressive des impôts. Les pertes civiles ne sont pas annulées.",impact.damage*100.),"Consultez la reconstruction et les usines, protégez le réseau électrique et les infrastructures.","watch",figure(impact.damage*100.,"% de dégâts"),("defense","industry"),720,&mut notes);}
        }
        for factory in n.operations.factories.iter().filter(|f|f.country==e.profile.code&&f.ready_hour<=hour&&hour.saturating_sub(f.ready_hour)<24){
            self.report(hour,&format!("factory-ready-{}",factory.id),("Sofia Darnel","Ministre de l’Industrie"),"Un nouvel établissement est prêt à produire",format!("{} : capacité nominale {:.0} unités de {} par jour. Les intrants sont financés au fil de la production ; les stocks pleins, les pénuries et l’occupation peuvent arrêter l’activité.",factory.name,factory.capacity,crate::war_economy::resource_label(&factory.resource)),"Suivez la production ou négociez une vente de surplus depuis Usines et production.","info","Chantier achevé".into(),("defense","industry"),u64::MAX,&mut notes);
        }
        for sale in n.operations.arms_sales.iter().filter(|s|s.status!="pending"&&s.answer_hour<=hour&&hour.saturating_sub(s.answer_hour)<24){
            self.report(hour,&format!("arms-sale-{}",sale.id),("Lina Morel","Déléguée au Commerce extérieur"),if sale.status=="delivered"{"Une livraison internationale a été payée"}else{"Une vente d’armement n’a pas abouti"},format!("{} : {:.0} unités de {}. {} Valeur de l’offre : {:.1} millions {}.",sale.target,sale.quantity,crate::war_economy::resource_label(&sale.resource),sale.reason,sale.quantity*sale.unit_price,e.profile.currency),"Consultez les dépôts et le carnet de commandes avant de proposer un autre lot.","info",sale.status.clone(),("defense","industry"),u64::MAX,&mut notes);
        }
        for campaign in n.operations.campaigns.iter().filter(|c|c.active&&(c.a==e.profile.code||c.b==e.profile.code)&&hour.saturating_sub(c.started_hour)<=24){
            self.report(hour,&format!("operation-war-{}",campaign.id),("Nora Belvaux","Ministre de la Défense"),"Un conflit mobilise nos forces",format!("{} / {} : objectif {}. Les groupes se déploient sur la carte ; les pertes et les dépenses sont comptabilisées.",campaign.a,campaign.b,campaign.region_name),"Sélectionnez vos groupes sur la carte militaire ou consultez les rapports.","urgent","Opérations en cours".into(),("defense","forces"),u64::MAX,&mut notes);
        }
        if e.credit_blocked{self.report(hour,"sovereign-default",finance,"L’État ne peut plus emprunter",format!("Le crédit est suspendu. Arriérés : {:.1} millions {}. Les dépenses impayées réduisent progressivement la capacité des services publics.",e.arrears,e.profile.currency),"Ouvrez Économie → Défaut et restructuration pour négocier la dette.","urgent","Défaut souverain".into(),("economy","sovereign"),u64::MAX,&mut notes);}
        for call in n.alliances.calls.iter().filter(|c|c.status=="awaiting_player"){
            self.report(hour,&format!("alliance-call-{}",call.id),diplomat,"Un allié nous appelle aux armes",format!("{} demande notre intervention contre {}. Réponse avant l’heure {} de la partie. {}",call.requester,call.enemy,call.response_hour,call.reason),"Ouvrez Diplomatie → Alliances pour accepter ou refuser. Les forces se déploieront sur la carte si vous acceptez.","urgent","Intervention à décider".into(),("diplomacy","alliances"),u64::MAX,&mut notes);
        }
        for call in n.alliances.calls.iter().filter(|c|c.enemy==e.profile.code&&c.requester!=e.profile.code&&c.ally!=e.profile.code){
            let pending=call.status=="pending";
            if pending&&hour.saturating_sub(call.requested_hour)>48{continue;}
            if !pending&&(!["accepted","refused"].contains(&call.status.as_str())||hour.saturating_sub(call.response_hour)>48){continue;}
            let title=if pending{"L’adversaire appelle un allié aux armes"}else if call.status=="accepted"{"Un allié ennemi entre en guerre"}else{"Un allié refuse l’appel adverse"};
            let topic=format!("enemy-alliance-{}-{}",call.id,if pending{"request"}else{"response"});
            let body=if pending{format!("{} sollicite {} pour combattre notre pays. La délégation doit répondre dans 24 heures. Aucun renfort n’est engagé avant son acceptation.",call.requester,call.ally)}else{format!("{} répond à l’appel de {} : {}. {}",call.ally,call.requester,if call.status=="accepted"{"intervention acceptée"}else{"intervention refusée"},call.reason)};
            self.report(hour,&topic,("Nora Belvaux","Ministre de la Défense"),title,body,"Consultez Diplomatie → Alliances pour la demande et la réponse, ou la carte militaire pour les nouveaux fronts.",if call.status=="accepted"{"urgent"}else{"watch"},"Appel aux armes adverse".into(),("diplomacy","alliances"),u64::MAX,&mut notes);
        }
        for revolt in n.counterpowers.revolts.iter().filter(|r|r.status=="active"){
            self.report(hour,&format!("regional-revolt-{}",revolt.id),("Maël Saintier","Ministre de l’Intérieur"),"Une révolte mobilise une région",format!("{} : {:.0} participants, intensité {:.0}/100. {}",revolt.name,revolt.participants,revolt.intensity,if revolt.response.is_empty(){"Aucune réponse n’est engagée."}else{"Une intervention est déjà engagée."}),"Ouvrez Population → Révoltes : dialogue, concessions, police ou déploiement de l’armée.","urgent",format!("{:.0}/100",revolt.intensity),("population","revolts"),u64::MAX,&mut notes);
        }
        for rebels in n.operations.rebels.iter().filter(|r|r.status=="active"){
            let stake=if !rebels.assigned.is_empty(){format!("{} division(s) envoyée(s) automatiquement les combattent.",rebels.assigned.len())}else if rebels.cause=="occupation"{format!("Aucune division disponible : la province sera perdue dans {} heures.",48u32.saturating_sub(rebels.unopposed_hours))}else{"Aucune division disponible : stabilité, popularité et légitimité baissent chaque jour.".into()};
            self.report(hour,&format!("rebels-{}",rebels.id),("Nora Belvaux","Ministre de la Défense"),"Des rebelles prennent les armes",format!("{} : {:.0} combattants armés. {stake}",rebels.name,rebels.fighters),"Les divisions autonomes les plus proches partent seules ; libérez des divisions d’une armée si aucune n’est disponible.","urgent",format!("{:.0} combattants",rebels.fighters),("defense","forces"),u64::MAX,&mut notes);
        }
        let mut latest=std::collections::HashSet::new();
        for report in n.operations.reports.iter().rev().filter(|r|r.country==e.profile.code&&r.text.starts_with("Rapport ")&&r.campaign.is_some_and(|id|n.operations.campaigns.iter().any(|c|c.id==id&&c.active))){
            let Some(campaign)=report.campaign else{continue;};
            if !latest.insert(campaign)||self.war_reports.iter().any(|v|v.0==campaign&&v.1>=report.id){continue;}
            self.inbox.retain(|m|war_subject(&m.topic,&n.operations).is_none_or(|v|v.0!=campaign));
            let topic=format!("fortnight-war-{campaign}-{}",report.id);
            self.report(hour,&topic,("Nora Belvaux","Ministre de la Défense"),"Bilan de guerre · les deux dernières semaines",report.text.clone(),"Le bilan compare les deux armées. Retrouvez le suivi en direct sur le symbole de guerre de la carte.","info","Bilan à 14 jours".into(),("defense","reports"),u64::MAX,&mut notes);
            if let Some(message)=self.inbox.iter_mut().find(|m|m.topic==topic){message.war_briefing=report.briefing.clone();}
            if self.inbox.iter().any(|m|m.topic==topic){if let Some(v)=self.war_reports.iter_mut().find(|v|v.0==campaign){v.1=report.id;}else{self.war_reports.push((campaign,report.id));}}
        }
        if self.war_reports.len()>128{self.war_reports.retain(|v|n.operations.campaigns.iter().any(|c|c.id==v.0));}
        for event in n.events.iter().rev().filter(|v|["research","constitution","alliance","territory"].contains(&v.kind.as_str())&&hour.saturating_sub(v.hour)<=24&&(v.text.starts_with("Recherche achevée")||v.text.starts_with("Transition constitutionnelle")||v.text.starts_with("Révolte de")||v.text.starts_with("Appel aux armes à")||v.text.starts_with("Proposition pour"))).take(3){
            let (section,page,title)=match event.kind.as_str(){"research"=>("development","research","Un programme scientifique est achevé"),"constitution"=>if event.text.starts_with("Révolte de"){("population","revolts","Résultat d’une intervention régionale")}else{("politics","regime","Décision constitutionnelle")},"alliance"=>("diplomacy","alliances","Réponse à notre appel aux armes"),_=>("diplomacy","territories","Réponse à une proposition territoriale")};
            self.report(hour,&format!("state-decision-{}",event.id),("Camille Vernois","Secrétaire générale du gouvernement"),title,event.text.clone(),"Ouvrez le dossier pour consulter les conséquences et les décisions disponibles.","info","Décision sauvegardée".into(),(section,page),u64::MAX,&mut notes);
        }
        // Inform the president when an open warning is no longer applicable.
        for message in &mut self.inbox {
            if message.status=="archived"||message.resolved_hour.is_some(){continue;}
            let clear=match message.topic.as_str() {
                topic if topic.starts_with("alliance-call-")=>!n.alliances.calls.iter().any(|c|format!("alliance-call-{}",c.id)==topic&&c.status=="awaiting_player"),
                topic if topic.starts_with("rebels-")=>!n.operations.rebels.iter().any(|r|format!("rebels-{}",r.id)==topic&&r.status=="active"),
                topic if topic.starts_with("regional-revolt-")=>!n.counterpowers.revolts.iter().any(|r|format!("regional-revolt-{}",r.id)==topic&&r.status=="active"),
                "sovereign-default"=>!e.credit_blocked,
                topic if topic.starts_with("operation-war-")=>!n.operations.campaigns.iter().any(|c|format!("operation-war-{}",c.id)==topic&&c.active),
                topic if topic.starts_with("operation-peace-")=>!n.operations.treaties.iter().any(|t|format!("operation-peace-{}",t.id)==topic&&t.status=="awaiting_player"),
                topic if topic.starts_with("operation-surrender-")=>!n.operations.campaigns.iter().any(|c|format!("operation-surrender-{}",c.id)==topic&&c.active&&c.capitulated.is_some()),
                "eu-funds"=>!n.europe.funds_suspended,
                topic if topic.starts_with("eu-vote-")=>!n.europe.proposals.iter().any(|p|format!("eu-vote-{}",p.id)==topic&&p.status=="pending"),
                "political-49-3"=>n.political.procedure.as_ref().is_none_or(|p|p.status!="pending"),
                topic if topic.starts_with("political-investigation-")=>!n.political.investigations.iter().any(|c|format!("political-investigation-{}",c.party)==topic&&c.status=="pending"),
                "social-care"=>n.society.hospital_access>=75.,"social-industry"=>n.society.production_rate>=0.7||!n.military.orders.iter().any(|o|o.status=="ordered"),
                "social-court"=>n.society.judicial_block_until.is_none_or(|h|h<=hour),"social-reform"=>n.society.reform.as_ref().is_none_or(|r|r.status!="pending"),
                topic if topic.starts_with("social-strike-")=>!n.society.strikes.iter().any(|s|format!("social-strike-{}",s.id)==topic&&s.status=="active"),
                "debt"=>debt<80.,"deficit"=>deficit<=3.,"interest"=>interest_share<=10.,
                "treasury"=>accounts.balance>=0.||e.cash/(-accounts.balance)*365.>=7.,
                "recession"=>e.growth>=0.,"inflation"=>e.inflation<=4.,"prisons"=>self.prisons.occupancy<=105.,"courts"=>programs[5][0]>=80.,
                "employment"=>e.unemployment<=9.,"electricity"=>n.energy.shortage<=0.01,"energy-imports"=>n.energy.imports/n.energy.demand.max(0.001)<=0.15,
                "births"=>n.demography.annual_deaths<=n.demography.annual_births,"migration"=>n.demography.annual_departures<=n.demography.annual_arrivals,
                "majority"=>n.has_majority(),"popularity"=>n.popularity>=35.,"stability"=>n.stability>=40.,
                "diplomatic-tension"=>!n.relations.iter().any(|r|r.score()< -45.&&!r.sanctions),"sanctions"=>!n.relations.iter().any(|r|r.sanctions),"war"=>fronts==0,
                "caretaker"=>n.institutions.government=="active"||n.institutions.ended(),"integrity"=>n.institutions.integrity>=60.,
                "territory-occupation"=>n.operations.territorial_impacts.iter().find(|v|v.country==e.profile.code).is_none_or(|v|v.occupation<=0.05),"urban-reconstruction"=>n.operations.territorial_impacts.iter().find(|v|v.country==e.profile.code).is_none_or(|v|v.damage<=0.02),
                "military-ammo"|"military-fuel"=>true,
                "military-supply"=>!n.military.fronts.iter().any(|f|f.status=="active"&&f.supply<50.&&n.military.units.iter().any(|u|u.front==Some(f.region_id)&&u.status=="deployed")),
                "military-refit"=>!n.military.units.iter().any(|u|u.status!="destroyed"&&u.strength<35.),"military-fatigue"=>n.military.fatigue<=40.,"military-home-damage"=>n.military.home_damage<=1.,
                topic if topic.starts_with("military-strike-")&&!topic.starts_with("military-strike-result-")=>!n.military.strikes.iter().any(|s|format!("military-strike-{}",s.id)==topic&&s.status=="pending"),
                "rationing"=>n.grid.policy.rationing==0.,"electricity-subsidy"=>n.grid.annual_subsidy<=e.gdp()*0.002,
                topic if topic.starts_with("imotion-")=>!n.institutions.motions.iter().any(|m|format!("imotion-{}",m.id)==topic&&m.status=="pending"),
                topic if topic.starts_with("election-")=>!n.institutions.elections.iter().any(|v|format!("election-{}",v.id)==topic&&v.status=="campaign"),
                topic if topic.starts_with("capacity-")=>{
                    let index=match message.page.as_str(){"health"=>1,"education"=>2,"police"=>4,"social"=>0,"infrastructure"=>6,"research"=>7,"ecology"=>8,"military"=>3,_=>5};services[index]>=80.
                },
                topic if topic.starts_with("bill-")=>!n.bills.iter().any(|b|format!("bill-{}",b.id)==topic&&b.status=="pending"),
                topic if topic.starts_with("meeting-")=>!n.meetings.iter().any(|m|format!("meeting-{}",m.id)==topic&&["ready","in_progress"].contains(&m.status.as_str())),
                topic if topic.starts_with("bond-")=>!n.bonds.iter().any(|b|format!("bond-{}",b.id)==topic&&b.status=="active"),
                _=>false
            };
            if clear {message.resolved_hour=Some(hour);message.updated_hour=hour;message.status="archived".into();message.followup_hour=None;}
        }
        // Signals for one-time bills/appointments are bounded independently of inbox history.
        if self.signals.len()>80 {self.signals.sort_by_key(|s|s.last_seen.max(s.hour));self.signals.drain(0..self.signals.len()-80);}
        notes
    }
}








