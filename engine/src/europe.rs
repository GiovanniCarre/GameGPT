//! EU membership and Council rules for the 1 January 2026 scenario.
//! Diplomatic positions, programmes, budgets and procedural delays are game assumptions.
use crate::{economy::Economy,nation::Nation};
use serde::{Deserialize,Serialize};

// Country codes match the local Natural Earth atlas; seats are the 2024–2029 allocation.
const MEMBERS:[(&str,&str,u32);27]=[
    ("AUT","Autriche",20),("BEL","Belgique",22),("BGR","Bulgarie",17),
    ("HRV","Croatie",12),("CYP","Chypre",6),("CZE","Tchéquie",21),
    ("DNK","Danemark",15),("EST","Estonie",7),("FIN","Finlande",15),
    ("FRA","France",81),("DEU","Allemagne",96),("GRC","Grèce",21),
    ("HUN","Hongrie",21),("IRL","Irlande",14),("ITA","Italie",76),
    ("LVA","Lettonie",9),("LTU","Lituanie",11),("LUX","Luxembourg",6),
    ("MLT","Malte",6),("NLD","Pays-Bas",31),("POL","Pologne",53),
    ("PRT","Portugal",21),("ROU","Roumanie",33),("SVK","Slovaquie",15),
    ("SVN","Slovénie",9),("ESP","Espagne",61),("SWE","Suède",21),
];
fn euro(code:&str)->bool{!matches!(code,"CZE"|"DNK"|"HUN"|"POL"|"ROU"|"SWE")}
fn to_euro(amount:f64,currency:&str)->f64{if currency=="EUR"{amount}else{amount/1.1}}
fn to_local(amount:f64,currency:&str)->f64{if currency=="EUR"{amount}else{amount*1.1}}
fn hash(code:&str)->u64{code.bytes().fold(0u64,|v,b|v.wrapping_mul(31).wrapping_add(u64::from(b)))}

#[derive(Clone,Serialize,Deserialize)]
pub struct Member{
    pub code:String,pub name:String,pub population:f64,pub gdp_eur:f64,pub euro:bool,pub seats:u32,
    pub relationship:f64,pub lobbying:f64,pub last_lobby:Option<u64>,
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Ballot{pub code:String,pub yes:bool,pub score:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct Proposal{
    pub id:u64,pub kind:String,pub target:String,pub effort:f64,pub created_hour:u64,pub vote_hour:u64,
    pub status:String,pub rule:String,pub player_vote:bool,pub ballots:Vec<Ballot>,
    pub yes_states:u32,pub population_share:f64,pub parliament_yes:u32,pub council_passed:bool,
    pub parliament_passed:bool,pub reason:String,
    #[serde(default)] pub electorate_states:u32,
    #[serde(default)] pub electorate_seats:u32,
}
#[derive(Clone,Serialize,Deserialize)]
pub struct Programme{pub id:u64,pub kind:String,pub annual_eur:f64,pub start_hour:u64,pub end_hour:u64}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct EuropeanUnion{
    pub initialized:bool,pub status:String,pub member:bool,pub euro:bool,pub eligible:bool,
    pub members:Vec<Member>,pub next_id:u64,pub influence:f64,pub annual_budget_eur:f64,
    pub annual_contribution:f64,pub annual_receipts:f64,pub total_contribution:f64,pub total_receipts:f64,
    pub funds_suspended:bool,pub suspension_reason:String,pub growth_bonus:f64,
    pub proposals:Vec<Proposal>,pub programmes:Vec<Programme>,pub common_sanctions:Vec<String>,
    pub next_summit_hour:u64,pub withdrawal_hour:Option<u64>,pub accession_progress:f64,
}
impl Default for EuropeanUnion{fn default()->Self{Self{
    initialized:false,status:"external".into(),member:false,euro:false,eligible:false,members:vec![],
    next_id:1,influence:55.,annual_budget_eur:0.,annual_contribution:0.,annual_receipts:0.,
    total_contribution:0.,total_receipts:0.,funds_suspended:false,suspension_reason:String::new(),growth_bonus:0.,
    proposals:vec![],programmes:vec![],common_sanctions:vec![],next_summit_hour:720,
    withdrawal_hour:None,accession_progress:0.,
}}}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision{
    Lobby{country:String},Propose{topic:String,target:Option<String>,effort:f64},
    Vote{id:u64,support:bool},Withdraw,CancelWithdrawal,ApplyMembership,RequestAdmission,
}
impl EuropeanUnion{
    pub fn initialize(&mut self,n:&Nation,e:&Economy,hour:u64){
        if self.initialized{return;}
        let code=&e.profile.code;
        self.member=MEMBERS.iter().any(|(c,_,_)|*c==code.as_str());self.euro=self.member&&euro(code);
        self.status=if self.member{"member"}else{"external"}.into();
        self.eligible=self.member||["ALB","BIH","MNE","MKD","SRB","MDA","UKR","GEO","TUR","NOR","ISL","CHE","GBR","AND","SMR","MCO"].contains(&code.as_str());
        self.members=MEMBERS.iter().map(|(c,name,seats)|{
            let r=n.relations.iter().find(|r|r.code==*c);
            let (population,gdp_eur)=if *c==code.as_str(){(n.demography.population,to_euro(e.gdp(),&e.profile.currency))}
                else{r.map(|r|(r.population,to_euro(r.gdp,&r.currency))).unwrap_or((1.,0.))};
            Member{code:(*c).into(),name:(*name).into(),population,gdp_eur,euro:euro(c),seats:*seats,relationship:0.,lobbying:0.,last_lobby:None}
        }).collect();
        self.next_summit_hour=hour+720;self.initialized=true;
        self.metrics(n,e,hour);
    }
    fn metrics(&mut self,n:&Nation,e:&Economy,hour:u64){
        let code=&e.profile.code;
        for m in &mut self.members{
            if m.code==*code{m.population=n.demography.population;m.gdp_eur=to_euro(e.gdp(),&e.profile.currency);m.relationship=100.;}
            else if let Some(r)=n.relations.iter().find(|r|r.code==m.code){m.population=r.population;m.gdp_eur=to_euro(r.gdp,&r.currency);m.relationship=r.score();}
        }
        self.annual_budget_eur=self.members.iter().map(|m|m.gdp_eur).sum::<f64>()*0.01;
        let member_war=n.wars.iter().any(|w|w.active&&self.members.iter().any(|m|m.code==w.target))||n.operations.campaigns.iter().any(|c|c.active&&(c.a==*code||c.b==*code)&&self.members.iter().any(|m|m.code!=*code&&(m.code==c.a||m.code==c.b)));
        let condemned=n.reactions.isolation>=50.;
        self.funds_suspended=self.member&&(n.institutions.integrity<40.||n.institutions.liberties<45.||member_war||condemned);
        self.suspension_reason=if !self.funds_suspended{String::new()}else if member_war{"Conflit armé avec un État membre.".into()}else if condemned{"Condamnation internationale : agression ou annexion non reconnue.".into()}else{"Intégrité inférieure à 40 ou libertés inférieures à 45.".into()};
        self.annual_contribution=if self.member{e.gdp()*0.01}else{0.};
        let weight=|m:&Member|m.population*(40000./(m.gdp_eur*1e6/m.population.max(1.)).max(1000.)).sqrt().clamp(0.5,2.);
        let all_weights=self.members.iter().map(&weight).sum::<f64>().max(1.);
        let share=self.members.iter().find(|m|m.code==*code).map(&weight).unwrap_or(0.)/all_weights;
        let active=self.programmes.iter().filter(|p|p.end_hour>hour).map(|p|p.annual_eur).sum::<f64>();
        self.annual_receipts=if self.member&&!self.funds_suspended{to_local((self.annual_budget_eur*0.7+active)*share,&e.profile.currency)}else{0.};
        self.growth_bonus=if self.member{0.25}else{0.};
        if self.funds_suspended{self.growth_bonus-=0.35;}
        if self.member&&!self.funds_suspended{for p in self.programmes.iter().filter(|p|p.end_hour>hour){self.growth_bonus+=match p.kind.as_str(){"energy"=>0.15,"research"=>0.2,"cohesion"=>0.12,_=>0.};}}
    }
    fn add_proposal(&mut self,kind:String,target:String,effort:f64,hour:u64)->u64{
        if self.proposals.len()>=24{self.proposals.remove(0);}
        let id=self.next_id;self.next_id+=1;
        let rule=if kind=="sanctions"||kind=="accession"{"unanimity"}else{"qualified"};
        self.proposals.push(Proposal{id,kind,target,effort,created_hour:hour,vote_hour:hour+168,status:"pending".into(),rule:rule.into(),player_vote:true,ballots:vec![],yes_states:0,population_share:0.,parliament_yes:0,council_passed:false,parliament_passed:false,reason:String::new(),electorate_states:0,electorate_seats:0});id
    }
    pub fn act(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,d:Decision)->Result<String,&'static str>{
        self.initialize(n,e,hour);
        match d{
            Decision::Lobby{country}=>{
                let m=self.members.iter_mut().find(|m|m.code==country&&m.code!=e.profile.code).ok_or("Choisissez un autre État membre.")?;
                if m.last_lobby.is_some_and(|h|hour.saturating_sub(h)<72){return Err("Cette délégation attend 72 heures entre deux négociations.");}
                if n.wars.iter().any(|w|w.active&&w.target==country){return Err("Un cessez-le-feu est nécessaire pour négocier cette délégation.");}
                m.lobbying=(m.lobbying+12.).min(60.);m.last_lobby=Some(hour);
                if let Some(r)=n.relations.iter_mut().find(|r|r.code==country){r.trust=(r.trust+4.).min(100.);}
                e.transfer(e.gdp()*0.00003);self.influence=(self.influence+1.).min(100.);
                Ok(format!("Négociation avec {} : soutien aux dossiers +12 et confiance +4. Coût 0,003 % du PIB ; les intentions restent révocables jusqu’au scrutin.",m.name))
            },
            Decision::Propose{topic,target,effort}=>{
                if !self.member||self.status=="withdrawing"{return Err("Seul un État membre engagé dans l’Union peut saisir la Commission pour ce dossier.");}
                if n.institutions.government!="active"{return Err("Formez votre gouvernement avant de saisir la Commission. Les négociations et votes européens restent accessibles.");}
                if self.proposals.iter().any(|p|p.status=="pending"){return Err("Un dossier européen attend déjà son vote.");}
                if !["energy","research","cohesion","sanctions"].contains(&topic.as_str())||!effort.is_finite()||!(0.05..=0.30).contains(&effort){return Err("Choisissez un dossier et une enveloppe de 0,05 à 0,30 % du PIB européen.");}
                let target=target.unwrap_or_default();
                if topic=="sanctions"{
                    if !n.relations.iter().any(|r|r.code==target)||self.members.iter().any(|m|m.code==target){return Err("Les sanctions communes de ce module visent un pays extérieur à l’Union.");}
                    if self.common_sanctions.contains(&target){return Err("Des sanctions communes sont déjà en vigueur contre ce pays.");}
                    if self.common_sanctions.len()>=24{return Err("La limite des 24 régimes de sanctions communes du scénario est atteinte.");}
                }else{
                    let committed=self.programmes.iter().filter(|p|p.end_hour>hour).map(|p|p.annual_eur).sum::<f64>();
                    if committed+self.annual_budget_eur*effort>self.annual_budget_eur*0.30+0.001{return Err("Les programmes occupent la réserve disponible : 30 % du budget commun. Attendez une échéance ou réduisez l’enveloppe.");}
                }
                e.transfer(e.gdp()*0.00002);let id=self.add_proposal(topic,target,effort,hour);
                Ok(format!("Dossier européen #{id} transmis à la Commission puis au Conseil. Vote dans sept jours ; négociez les délégations et choisissez votre position."))
            },
            Decision::Vote{id,support}=>{
                if !self.member{return Err("Votre pays n’a pas de siège au Conseil de l’Union.");}
                let p=self.proposals.iter_mut().find(|p|p.id==id&&p.status=="pending").ok_or("Ce dossier ne peut plus recevoir de vote.")?;
                p.player_vote=support;Ok(if support{"Votre délégation soutiendra le dossier."}else{"Votre délégation votera contre le dossier."}.into())
            },
            Decision::Withdraw=>{
                if !self.member||self.withdrawal_hour.is_some(){return Err("Le retrait n’est pas disponible dans votre situation.");}
                if self.proposals.iter().any(|p|p.status=="pending"){return Err("Attendez le vote du dossier européen en cours avant de notifier le retrait.");}
                self.status="withdrawing".into();self.withdrawal_hour=Some(hour+17520);n.popularity=(n.popularity-5.).max(0.);self.influence=(self.influence-25.).max(0.);
                Ok("Retrait notifié : deux années de négociation. Cotisations, droits de vote et fonds restent actifs jusqu’à la sortie ; l’incertitude pèse sur la croissance.".into())
            },
            Decision::CancelWithdrawal=>{
                if self.withdrawal_hour.is_none(){return Err("Aucun retrait en cours.");}
                self.withdrawal_hour=None;self.status="member".into();self.influence=(self.influence+10.).min(100.);n.popularity=(n.popularity-2.).max(0.);
                Ok("Notification de retrait révoquée : votre pays poursuit sa participation à l’Union.".into())
            },
            Decision::ApplyMembership=>{
                if self.member||!self.eligible||self.status=="candidate"{return Err("Votre pays n’est pas éligible à une nouvelle candidature dans ce scénario.");}
                if n.institutions.integrity<60.||n.institutions.liberties<70.||n.wars.iter().any(|w|w.active){return Err("Candidature : intégrité ≥60, libertés ≥70 et aucun conflit actif sont requis dans le jeu.");}
                self.status="candidate".into();self.accession_progress=0.;e.transfer(e.gdp()*0.0002);
                Ok("Candidature déposée. La conformité progresse sur plusieurs années avec des institutions stables. L’adhésion nécessitera ensuite l’unanimité des membres et le consentement du Parlement.".into())
            },
            Decision::RequestAdmission=>{
                if self.status!="candidate"||self.accession_progress<100.{return Err("Terminez les négociations d’adhésion avant de demander le vote.");}
                if n.institutions.integrity<60.||n.institutions.liberties<70.||n.wars.iter().any(|w|w.active){return Err("Les conditions institutionnelles et la paix doivent rester remplies jusqu’au vote d’adhésion.");}
                if self.proposals.iter().any(|p|p.status=="pending"){return Err("Un scrutin européen est déjà en cours.");}
                let id=self.add_proposal("accession".into(),e.profile.code.clone(),0.,hour);
                Ok(format!("Adhésion #{id} inscrite : unanimité au Conseil et consentement du Parlement dans sept jours."))
            }
        }
    }
    fn forecast(members:&[Member],influence:f64,n:&Nation,e:&Economy,p:&mut Proposal){
        let population=members.iter().map(|m|m.population).sum::<f64>().max(1.);
        p.electorate_states=members.len() as u32;
        p.electorate_seats=members.iter().map(|m|m.seats).sum::<u32>();
        p.ballots=members.iter().map(|m|{
            let preference=match p.kind.as_str(){"cohesion"=>if m.gdp_eur*1e6/m.population.max(1.)<30000.{12.}else{-4.},"energy"=>8.,"research"=>5.,"sanctions"=>if n.wars.iter().any(|w|w.active&&w.target==p.target){20.}else{-15.},"accession"=>-5.,_=>0.};
            let score=(35.+(hash(&m.code)%17) as f64+m.relationship*0.3+m.lobbying+influence*0.1+preference-p.effort*20.).clamp(0.,100.);
            Ballot{code:m.code.clone(),yes:if m.code==e.profile.code{p.player_vote}else{score>=50.},score}
        }).collect();
        p.yes_states=p.ballots.iter().filter(|v|v.yes).count() as u32;
        let yes_pop=p.ballots.iter().filter(|v|v.yes).filter_map(|v|members.iter().find(|m|m.code==v.code)).map(|m|m.population).sum::<f64>();p.population_share=yes_pop/population*100.;
        let states=(members.len() as f64*0.55).ceil() as u32;
        // A population blocking minority needs at least four opposing member states.
        p.council_passed=if p.rule=="unanimity"{p.yes_states==members.len() as u32}else{p.yes_states>=states&&(p.population_share>=65.||members.len().saturating_sub(p.yes_states as usize)<4)};
        let seats=p.electorate_seats;
        let lobbying=members.iter().map(|m|m.lobbying).sum::<f64>()/members.len().max(1) as f64;
        let rate=(0.40+influence*0.0015+lobbying*0.002+(if p.kind=="energy"{0.08}else if p.kind=="research"{0.04}else{0.})-(100.-n.institutions.integrity)*0.001).clamp(0.05,0.95);
        p.parliament_yes=(f64::from(seats)*rate).round() as u32;
        p.parliament_passed=p.kind=="sanctions"||p.parliament_yes>seats/2;
        p.reason=if !p.council_passed{if p.rule=="unanimity"{"Un ou plusieurs États opposent leur veto."}else{"La double majorité du Conseil n’est pas atteinte."}}else if !p.parliament_passed{"Le Parlement européen n’accorde pas la majorité nécessaire."}else if p.kind=="sanctions"{"Le Conseil réunit l’unanimité ; le Parlement est informé."}else{"Conseil et Parlement réunissent les soutiens requis."}.into();
    }
    pub fn tick(&mut self,n:&mut Nation,e:&Economy,hour:u64,dt:f64)->Vec<String>{
        self.initialize(n,e,hour);let mut notes=vec![];
        let suspended=self.funds_suspended;self.metrics(n,e,hour);
        if self.funds_suspended!=suspended{notes.push(if self.funds_suspended{format!("La Commission suspend les fonds du scénario : {} Les cotisations restent dues.",self.suspension_reason)}else{"Les garanties institutionnelles sont rétablies : les fonds européens reprennent.".into()});}
        if dt>0.{
            self.total_contribution+=self.annual_contribution*dt;self.total_receipts+=self.annual_receipts*dt;
            for m in &mut self.members{m.lobbying=(m.lobbying-dt*24.).max(0.);}
            if self.status=="candidate"&&n.institutions.integrity>=60.&&n.institutions.liberties>=70.&&!n.wars.iter().any(|w|w.active){self.accession_progress=(self.accession_progress+dt*20.*n.institutions.integrity/100.).min(100.);}
        }
        if self.withdrawal_hour.is_some_and(|h|h<=hour){
            self.member=false;self.euro=false;self.status="withdrawn".into();self.withdrawal_hour=None;self.members.retain(|m|m.code!=e.profile.code);
            for r in &mut n.relations{if self.members.iter().any(|m|m.code==r.code){r.trade=(r.trade-12.).max(-100.);}}
            notes.push("Le retrait de l’Union est effectif : fin des fonds, de la contribution et du siège au Conseil. Les relations commerciales se dégradent.".into());
        }
        for p in &mut self.proposals{if p.status=="pending"{
            Self::forecast(&self.members,self.influence,n,e,p);
            if hour>=p.vote_hour{
                let accession_ok=p.kind!="accession"||(n.institutions.integrity>=60.&&n.institutions.liberties>=70.&&!n.wars.iter().any(|w|w.active));
                let passed=p.council_passed&&p.parliament_passed&&accession_ok;
                p.status=if passed{"adopted"}else{"rejected"}.into();
                if !accession_ok{p.reason="Les garanties institutionnelles ou la paix ne sont plus réunies.".into();}
                if passed{match p.kind.as_str(){
                    "sanctions"=>{self.common_sanctions.push(p.target.clone());if let Some(r)=n.relations.iter_mut().find(|r|r.code==p.target){r.sanctions=true;r.trade_agreement=false;r.trust=(r.trust-15.).max(-100.);}},
                    "accession"=>{self.member=true;self.status="member".into();self.euro=false;let original=MEMBERS.iter().find(|(code,_,_)|*code==e.profile.code.as_str());self.members.push(Member{code:e.profile.code.clone(),name:original.map(|(_,name,_)|(*name).into()).unwrap_or_else(||e.profile.code.clone()),population:n.demography.population,gdp_eur:to_euro(e.gdp(),&e.profile.currency),euro:false,seats:original.map(|(_,_,seats)|*seats).unwrap_or(6),relationship:100.,lobbying:0.,last_lobby:None});},
                    _=>{self.programmes.push(Programme{id:p.id,kind:p.kind.clone(),annual_eur:self.annual_budget_eur*p.effort,start_hour:hour,end_hour:hour+8760});}
                }self.influence=(self.influence+4.).min(100.);}
                notes.push(format!("Dossier européen #{} {} : {} États favorables, {:.1} % de population ; {} voix au Parlement. {}",p.id,if passed{"adopté"}else{"rejeté"},p.yes_states,p.population_share,p.parliament_yes,p.reason));
            }
        }}
        self.programmes.retain(|p|p.end_hour>hour);
        if hour>=self.next_summit_hour{
            self.next_summit_hour=hour+720;
            if self.member&&dt>0.{self.influence=(self.influence+(if self.funds_suspended{-3.}else{1.})).clamp(0.,100.);notes.push("Sommet européen : les délégations examinent les relations, les fonds et les programmes communs. Le prochain sommet est prévu dans trente jours.".into());}
        }
        self.metrics(n,e,hour);if self.status=="withdrawing"{self.growth_bonus-=0.3;}
        notes
    }
    pub fn valid(&self)->bool{
        self.members.len()<=28&&self.proposals.len()<=24&&self.programmes.len()<=24&&self.common_sanctions.len()<=24
        &&["member","external","candidate","withdrawing","withdrawn"].contains(&self.status.as_str())
        &&[self.influence,self.accession_progress].iter().all(|v|v.is_finite()&&(0.0..=100.0).contains(v))
        &&[self.annual_budget_eur,self.annual_contribution,self.annual_receipts,self.total_contribution,self.total_receipts].iter().all(|v|v.is_finite()&&*v>=0.)
        &&self.growth_bonus.is_finite()
        &&self.members.iter().all(|m|m.population.is_finite()&&m.population>0.&&m.gdp_eur.is_finite()&&m.gdp_eur>=0.&&m.relationship.is_finite()&&m.lobbying.is_finite()&&(0.0..=60.0).contains(&m.lobbying))
        &&self.programmes.iter().all(|p|p.annual_eur.is_finite()&&p.annual_eur>=0.&&p.end_hour>=p.start_hour)
        &&self.proposals.iter().all(|p|["pending","adopted","rejected"].contains(&p.status.as_str())&&p.effort.is_finite()&&(0.0..=0.3).contains(&p.effort)&&p.population_share.is_finite())
    }
}
