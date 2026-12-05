//! Scenario research programmes: real technology families, fictional national development pace.
use serde::{Deserialize,Serialize};
use crate::{economy::Economy,nation::Nation};

#[derive(Clone,Serialize,Deserialize)]
pub struct Technology {pub id:String,pub branch:String,pub name:String,pub tier:u32,pub prerequisites:Vec<String>,pub points:f64,pub effect:String}
fn tech(id:&str,branch:&str,name:&str,tier:u32,parents:&[&str],days:f64,effect:&str)->Technology {
    Technology{id:id.into(),branch:branch.into(),name:name.into(),tier,prerequisites:parents.iter().map(|v|(*v).into()).collect(),points:days*100.,effect:effect.into()}
}
pub fn catalog()->Vec<Technology>{vec![
    tech("schools","education","Enseignement scolaire",0,&[],0.,"Socle scolaire du scénario 2026"),
    tech("teacher_training","education","Formation continue des enseignants",1,&["schools"],45.,"Qualité scolaire +5 points"),
    tech("digital_school","education","Ressources pédagogiques numériques",1,&["schools"],60.,"Débloque le programme École numérique"),
    tech("apprenticeship","education","Alternance et certification professionnelle",2,&["teacher_training"],90.,"Débloque le programme Alternance ; croissance +0,1 point"),
    tech("university_labs","education","Laboratoires universitaires partagés",2,&["teacher_training","digital_school"],120.,"Vitesse de recherche +15 %"),
    tech("lifelong_learning","education","Formation tout au long de la vie",3,&["apprenticeship","university_labs"],180.,"Débloque le programme Reconversion"),
    tech("clinical","health","Médecine clinique et vaccination",0,&[],0.,"Socle sanitaire du scénario 2026"),
    tech("telemedicine","health","Télémédecine interopérable",1,&["clinical","digital_school"],75.,"Capacité sanitaire effective +5 %"),
    tech("diagnostics","health","Diagnostic moléculaire",1,&["clinical"],90.,"Mortalité naturelle cible −0,15 ‰"),
    tech("biomedicine","health","Bioproduction de médicaments",2,&["diagnostics","university_labs"],150.,"Croissance +0,1 point ; mortalité cible −0,15 ‰"),
    tech("precision_care","health","Médecine de précision",3,&["biomedicine","telemedicine"],210.,"Mortalité naturelle cible −0,25 ‰"),
    tech("pandemic_network","health","Surveillance sanitaire intégrée",3,&["diagnostics","public_data"],180.,"Capacité sanitaire effective +5 %"),
    tech("grid_basics","energy","Réseau électrique national",0,&[],0.,"Socle énergétique du scénario 2026"),
    tech("smart_grid","energy","Réseaux intelligents",1,&["grid_basics","public_data"],90.,"Demande électrique −3 %"),
    tech("battery_materials","energy","Batteries à haute densité",1,&["grid_basics"],120.,"Demande électrique −2 %"),
    tech("power_electronics","energy","Électronique de puissance",2,&["battery_materials","semiconductors"],150.,"Demande électrique −3 %"),
    tech("advanced_nuclear","energy","Ingénierie nucléaire avancée",3,&["power_electronics","university_labs"],300.,"Coût public du réseau −5 %"),
    tech("green_hydrogen","energy","Hydrogène industriel bas carbone",3,&["smart_grid","power_electronics"],240.,"Croissance +0,15 point"),
    tech("industrial_base","economy","Industrie et ingénierie",0,&[],0.,"Socle industriel du scénario 2026"),
    tech("automation","economy","Automatisation industrielle",1,&["industrial_base"],90.,"Croissance +0,15 point"),
    tech("semiconductors","economy","Chaîne nationale des semi-conducteurs",2,&["automation","university_labs"],180.,"Croissance +0,2 point"),
    tech("industrial_ai","economy","IA industrielle et contrôle qualité",2,&["automation","public_data"],150.,"Croissance +0,15 point"),
    tech("circular_industry","economy","Recyclage industriel avancé",3,&["industrial_ai","battery_materials"],180.,"Demande électrique −2 % ; croissance +0,1 point"),
    tech("robotics","economy","Robotique collaborative",3,&["semiconductors","industrial_ai"],210.,"Croissance +0,2 point"),
    tech("combined_arms","military","Doctrine interarmes",0,&[],0.,"Forces conventionnelles disponibles dès 2026"),
    tech("logistics_network","military","Logistique militaire numérique",1,&["combined_arms","public_data"],90.,"Consommation de carburant en déplacement −15 %"),
    tech("precision_guidance","military","Guidage de précision",1,&["combined_arms"],120.,"Pertes civiles des frappes −35 %"),
    tech("integrated_air_defense","military","Défense aérienne intégrée",2,&["precision_guidance","semiconductors"],180.,"Couverture des antimissiles : 250 → 350 km"),
    tech("network_warfare","military","Commandement en réseau",2,&["logistics_network","industrial_ai"],180.,"Puissance militaire nationale +10 %"),
    tech("advanced_propulsion","military","Propulsion et allonge opérationnelle",3,&["network_warfare","power_electronics"],240.,"Portée des frappes nationales +20 %"),
    tech("administration","civic","Administration et état civil",0,&[],0.,"Socle institutionnel du scénario 2026"),
    tech("public_data","civic","Données publiques interopérables",1,&["administration"],60.,"Croissance +0,05 point"),
    tech("cybersecurity","civic","Cybersécurité des services publics",2,&["public_data"],120.,"Stabilité cible +3 points"),
    tech("civic_mediation","civic","Médiation et participation citoyenne",1,&["administration"],90.,"Négociations de révolte plus efficaces"),
    tech("territorial_services","civic","Services publics territoriaux intégrés",2,&["civic_mediation","telemedicine"],150.,"Stabilité cible +3 points"),
    tech("transparent_state","civic","Traçabilité des décisions publiques",3,&["cybersecurity","territorial_services"],180.,"Stabilité cible +4 points"),
    tech("adaptive_learning","education","Enseignement personnalisé",3,&["lifelong_learning","industrial_ai"],210.,"Croissance +0,1 point"),
    tech("research_computing","education","Calcul scientifique partagé",3,&["university_labs","semiconductors"],210.,"Vitesse de recherche +10 %"),
    tech("preventive_care","health","Prévention et dépistage",2,&["diagnostics"],120.,"Mortalité naturelle cible −0,1 ‰"),
    tech("medical_research","health","Recherche médicale avancée",3,&["preventive_care","biomedicine"],210.,"Mortalité naturelle cible −0,15 ‰"),
    tech("grid_storage","energy","Stockage et pilotage du réseau",2,&["smart_grid","battery_materials"],150.,"Demande électrique −2 %"),
    tech("industrial_efficiency","energy","Efficacité énergétique industrielle",3,&["grid_storage","automation"],210.,"Demande électrique −2 %"),
    tech("advanced_materials","economy","Matériaux industriels avancés",2,&["automation"],150.,"Croissance +0,1 point"),
    tech("supply_chains","economy","Chaînes d’approvisionnement résilientes",3,&["advanced_materials","industrial_ai"],180.,"Croissance +0,1 point"),
    tech("military_research","military","Recherche industrielle de défense",2,&["logistics_network","automation"],180.,"Croissance +0,05 point"),
    tech("secure_commands","military","Communications militaires sécurisées",3,&["network_warfare","cybersecurity"],210.,"Stabilité cible +1 point"),
    tech("digital_services","civic","Services publics numériques",2,&["public_data"],120.,"Stabilité cible +1 point"),
    tech("resilient_institutions","civic","Continuité des institutions",3,&["digital_services","cybersecurity"],180.,"Stabilité cible +2 points"),
]}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Education {pub schools:f64,pub universities:f64,pub vocational:f64,pub scholarships:f64,pub quality:f64,pub skills:f64,pub graduates:f64,pub annual_cost:f64,pub programs:Vec<String>}
impl Default for Education{fn default()->Self{Self{schools:100.,universities:100.,vocational:100.,scholarships:0.1,quality:65.,skills:60.,graduates:0.,annual_cost:0.,programs:vec![]}}}
#[derive(Clone,Serialize,Deserialize)]
pub struct Project {pub technology:String,pub progress:f64,pub started_hour:u64}
#[derive(Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct Development {pub initialized:bool,pub catalog:Vec<Technology>,pub completed:Vec<String>,pub active:Option<Project>,pub queue:Vec<String>,pub funding:f64,pub points_day:f64,pub education:Education,pub last_completion:Option<u64>}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision {Funding{percent:f64},Research{technology:String},Cancel{technology:String},Education{schools:f64,universities:f64,vocational:f64,scholarships:f64},Program{program:String,enabled:bool}}
impl Development {
    pub fn initialize(&mut self){if !self.initialized{self.initialized=true;self.funding=0.15;self.completed=["schools","clinical","grid_basics","industrial_base","combined_arms","administration"].iter().map(|s|(*s).into()).collect();}if !self.catalog.iter().any(|t|t.id=="resilient_institutions"){for technology in catalog(){if !self.catalog.iter().any(|t|t.id==technology.id){self.catalog.push(technology);}}}}
    pub fn has(&self,id:&str)->bool{self.completed.iter().any(|s|s==id)}
    pub fn act(&mut self,decision:Decision,hour:u64)->Result<String,&'static str>{self.initialize();match decision{
        Decision::Funding{percent}=>{if !percent.is_finite()||!(0.0..=2.0).contains(&percent){return Err("Financement de recherche : 0 à 2 % du PIB.");}self.funding=percent;Ok("Financement des programmes enregistré ; les points se produisent heure par heure.".into())},
        Decision::Education{schools,universities,vocational,scholarships}=>{if [schools,universities,vocational].iter().any(|v|!v.is_finite()||!(50.0..=200.0).contains(v))||!scholarships.is_finite()||!(0.0..=1.0).contains(&scholarships){return Err("Moyens éducatifs : 50 à 200 %, bourses : 0 à 1 % du PIB.");}self.education.schools=schools;self.education.universities=universities;self.education.vocational=vocational;self.education.scholarships=scholarships;Ok("Plan éducatif enregistré. Qualification et qualité réagissent progressivement ; les crédits supplémentaires entrent dans les comptes publics.".into())},
        Decision::Research{technology}=>{let t=self.catalog.iter().find(|t|t.id==technology).ok_or("Technologie inconnue.")?;if self.has(&technology)||self.active.as_ref().is_some_and(|p|p.technology==technology)||self.queue.contains(&technology){return Err("Programme déjà acquis ou inscrit.");}if !t.prerequisites.iter().all(|id|self.has(id)){return Err("Achevez tous les prérequis avant de lancer ce programme.");}if self.active.is_some(){if self.queue.len()>=5{return Err("La file contient déjà cinq programmes.");}self.queue.push(technology);}else{self.active=Some(Project{technology,progress:0.,started_hour:hour});}Ok("Programme scientifique inscrit. Aucun résultat n’est acquis avant son achèvement.".into())},
        Decision::Cancel{technology}=>{if self.active.as_ref().is_some_and(|p|p.technology==technology){self.active=None;self.start_next(hour);}else if let Some(i)=self.queue.iter().position(|s|s==&technology){self.queue.remove(i);}else{return Err("Programme absent de la file.");}Ok("Programme arrêté ; le travail non achevé est perdu.".into())},
        Decision::Program{program,enabled}=>{let required=match program.as_str(){"digital"=>"digital_school","dual"=>"apprenticeship","retraining"=>"lifelong_learning",_=>return Err("Programme éducatif inconnu.")};if enabled&&!self.has(required){return Err("La recherche correspondante n’est pas achevée.");}self.education.programs.retain(|p|p!=&program);if enabled{self.education.programs.push(program);}Ok("Programme éducatif mis à jour ; son coût et ses effets sont calculés par le moteur.".into())}
    }}
    fn start_next(&mut self,hour:u64){if !self.queue.is_empty(){let technology=self.queue.remove(0);self.active=Some(Project{technology,progress:0.,started_hour:hour});}}
    fn start_automatic(&mut self,hour:u64){if self.active.is_some(){return;}self.start_next(hour);if self.active.is_some(){return;}let next=self.catalog.iter().filter(|t|t.points>0.&&!self.has(&t.id)&&t.prerequisites.iter().all(|id|self.has(id))).min_by_key(|t|(t.tier,self.completed.iter().filter(|id|self.catalog.iter().any(|v|v.id.as_str()==id.as_str()&&v.branch==t.branch)).count())).map(|t|t.id.clone());if let Some(technology)=next{self.active=Some(Project{technology,progress:0.,started_hour:hour});}}
    pub fn tick(&mut self,e:&Economy,hour:u64,dt:f64)->Vec<String>{self.initialize();let mut notes=vec![];let service=(e.services[2]/100.).clamp(0.2,1.5);let research=(e.services[7]/100.).clamp(0.2,1.5);let edu=&self.education;
        self.points_day=100.*(self.funding/0.15).clamp(0.,4.)*research*(0.5+edu.skills/120.)*(edu.universities/100.).sqrt()*(if self.has("university_labs"){1.15}else{1.})*(if self.has("research_computing"){1.10}else{1.});if e.credit_blocked{self.points_day*=0.5;}
        self.education.annual_cost=e.gdp()*(self.education.scholarships/100.+(self.education.schools-100.).max(0.)*0.00008+(self.education.universities-100.).max(0.)*0.00004+(self.education.vocational-100.).max(0.)*0.00003+self.education.programs.len() as f64*0.0003);
        if dt<=0.{return notes;}
        self.start_automatic(hour);
        let quality=(65.*service*self.education.schools/100.+if self.has("teacher_training"){5.}else{0.}+if self.education.programs.iter().any(|p|p=="digital"){4.}else{0.}).clamp(5.,100.);
        let skills=(40.+self.education.quality*0.25+self.education.vocational*0.1+self.education.scholarships*8.+self.education.programs.len() as f64*3.).clamp(10.,100.);
        self.education.quality+=(quality-self.education.quality)*dt/2.;self.education.skills+=(skills-self.education.skills)*dt/3.;self.education.graduates+=e.profile.population*0.008*(self.education.universities/100.)*service*dt;
        let completion=if let Some(p)=self.active.as_mut(){p.progress+=self.points_day/24.;self.catalog.iter().find(|t|t.id==p.technology).filter(|t|p.progress>=t.points).map(|t|(t.id.clone(),t.name.clone(),t.effect.clone()))}else{None};
        if let Some((id,name,effect))=completion{self.completed.push(id);self.active=None;self.last_completion=Some(hour);self.start_automatic(hour);notes.push(format!("Recherche achevée : {name}. {effect}."));}notes
    }
    pub fn growth_bonus(&self)->f64{[("automation",0.15),("semiconductors",0.2),("industrial_ai",0.15),("robotics",0.2),("circular_industry",0.1),("public_data",0.05),("biomedicine",0.1),("green_hydrogen",0.15),("apprenticeship",0.1),("adaptive_learning",0.1),("advanced_materials",0.1),("supply_chains",0.1),("military_research",0.05)].iter().filter(|(id,_)|self.has(id)).map(|(_,v)|v).sum::<f64>()+(self.education.skills-60.)*0.015+if self.education.programs.iter().any(|p|p=="retraining"){0.15}else{0.}}
    pub fn demand_factor(&self)->f64{1.-[("smart_grid",0.03),("battery_materials",0.02),("power_electronics",0.03),("circular_industry",0.02),("grid_storage",0.02),("industrial_efficiency",0.02)].iter().filter(|(id,_)|self.has(id)).map(|(_,v)|v).sum::<f64>()}
    pub fn mortality_bonus(&self)->f64{[("diagnostics",0.15),("biomedicine",0.15),("precision_care",0.25),("preventive_care",0.1),("medical_research",0.15)].iter().filter(|(id,_)|self.has(id)).map(|(_,v)|v).sum()}
    pub fn stability_bonus(&self)->f64{[("cybersecurity",3.),("territorial_services",3.),("transparent_state",4.),("digital_services",1.),("resilient_institutions",2.),("secure_commands",1.)].iter().filter(|(id,_)|self.has(id)).map(|(_,v)|v).sum()}
    pub fn valid(&self)->bool{self.queue.len()<=5&&self.completed.len()<=128&&self.funding.is_finite()&&(0.0..=2.0).contains(&self.funding)&&[self.education.schools,self.education.universities,self.education.vocational,self.education.quality,self.education.skills,self.points_day].iter().all(|v|v.is_finite()&&*v>=0.)&&self.active.as_ref().is_none_or(|p|p.progress.is_finite()&&p.progress>=0.)}
}
impl Nation{pub fn refresh_development(&mut self,e:&Economy,hour:u64,dt:f64){for note in self.development.tick(e,hour,dt){self.log(hour,"research",note);}}}
