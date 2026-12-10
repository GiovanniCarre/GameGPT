//! Constitutional choices and regional unrest use saved, delayed decisions.
use serde::{Deserialize,Serialize};
use crate::{nation::{Nation,Region},economy::Economy,operations::distance};
#[derive(Clone)]
pub struct RegionLocation {pub id:u32,pub name:String,pub country:String,pub position:[f64;2]}
#[derive(Clone,Serialize,Deserialize)]
pub struct Constitution {pub target:String,pub route:String,#[serde(default)]pub royal_name:String,pub submitted_hour:u64,pub vote_hour:u64,pub status:String,pub support:f64,pub yes:u32,pub threshold:u32}
#[derive(Clone,Serialize,Deserialize)]
pub struct Revolt {pub id:u64,pub region_id:u32,pub name:String,pub position:[f64;2],pub started_hour:u64,pub intensity:f64,pub participants:f64,pub status:String,pub response:String,pub resolve_hour:Option<u64>,pub group:Option<u64>,pub civilians:f64,pub soldiers:f64}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Counterpowers {pub regime:String,pub royal_name:String,pub country_name:String,pub legitimacy:f64,pub constitution:Option<Constitution>,pub revolts:Vec<Revolt>,pub next_id:u64,pub last_revolt_hour:Option<u64>,pub last_transition_hour:Option<u64>,pub empire_started_hour:Option<u64>,pub dictatorship_started_hour:Option<u64>,pub last_royal_decision:Option<u64>,#[serde(skip)]pub regions:Vec<RegionLocation>}
impl Default for Counterpowers{fn default()->Self{Self{regime:"republic".into(),royal_name:"".into(),country_name:"".into(),legitimacy:65.,constitution:None,revolts:vec![],next_id:1,last_revolt_hour:None,last_transition_hour:None,empire_started_hour:None,dictatorship_started_hour:None,last_royal_decision:None,regions:vec![]}}}
/// Une condition à remplir pour un changement de régime, affichée ✔ / ✘ dans le panneau.
#[derive(Serialize)]
pub struct Condition {pub label:String,pub ok:bool}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision {Coup,ProclaimEmpire{country_name:String},RenameCountry{country_name:String},RoyalDecision{measure:String},Constitution{target:String,route:String,royal_name:String},CancelConstitution,Revolt{id:u64,response:String,group:Option<u64>}}
impl Counterpowers {
    pub fn load_regions(&mut self,regions:&[Region]){self.regions=regions.iter().filter_map(|r|r.center.map(|position|RegionLocation{id:r.id,name:r.label(),country:r.adm0_a3.clone(),position})).collect();}
    pub fn act(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,decision:Decision)->Result<String,&'static str>{match decision{
        Decision::Coup=>{
            if self.autocratic(){return Err("Le pays est déjà sous un régime autoritaire.");}
            if n.institutions.ended(){return Err("Le mandat est déjà terminé.");}
            if self.constitution.as_ref().is_some_and(|c|c.status=="pending"){return Err("Une transition constitutionnelle est déjà en cours.");}
            if !self.coup_conditions(n,e,hour).iter().all(|c|c.ok){return Err("Toutes les conditions du coup d’État ne sont pas remplies.");}
            self.regime="dictatorship".into();self.last_transition_hour=Some(hour);self.dictatorship_started_hour=Some(hour);self.empire_started_hour=None;
            self.legitimacy=(self.legitimacy-20.).max(0.);n.popularity=(n.popularity-15.).max(0.);n.stability=(n.stability-20.).max(0.);
            n.institutions.integrity=(n.institutions.integrity-35.).max(0.);n.institutions.liberties=(n.institutions.liberties-25.).max(0.);n.institutions.government="active".into();
            for motion in &mut n.institutions.motions{if motion.status=="pending"{motion.status="cancelled".into();}}
            for election in &mut n.institutions.elections{if election.status=="campaign"{election.status="cancelled".into();}}
            for bill in &mut n.bills{if ["pending","executive_pending"].contains(&bill.status.as_str()){bill.status="withdrawn".into();e.policy_version+=1;}}
            if let Some(reform)=n.society.reform.as_mut(){if ["pending","executive_pending"].contains(&reform.status.as_str()){reform.status="withdrawn".into();}}
            if let Some(procedure)=n.political.procedure.as_mut(){if procedure.status=="pending"{procedure.status="withdrawn".into();}}
            for r in &mut n.relations{r.trust=(r.trust-10.).max(-100.);}
            Ok("Coup d’État : la dictature est instaurée, le parti au pouvoir est maintenu et l’Assemblée est suspendue. Popularité −15, stabilité −20 ; manifestations et révoltes restent possibles.".into())
        },
        Decision::ProclaimEmpire{country_name}=>{
            if self.regime!="dictatorship"{return Err("L’Empire ne peut être proclamé que depuis une dictature.");}
            let name=country_name.trim();if name.is_empty()||name.chars().count()>60||name.contains(['\n','\r']){return Err("Choisissez un nom de pays sur une ligne de 1 à 60 caractères.");}
            if !self.empire_conditions(n,e,hour).iter().all(|c|c.ok){return Err("Toutes les conditions de l’Empire ne sont pas remplies.");}
            self.regime="empire".into();self.country_name=name.into();self.last_transition_hour=Some(hour);self.empire_started_hour=Some(hour);
            self.legitimacy=(self.legitimacy+10.).min(100.);
            Ok(format!("Proclamation de l’Empire : {name} est né. Légitimité +10 ; les libertés remontent progressivement au fil des années."))
        },
        Decision::RenameCountry{country_name}=>{
            if self.regime!="empire"{return Err("Le changement de nom est disponible sous le nouveau régime.");}
            let name=country_name.trim();if name.is_empty()||name.chars().count()>60||name.contains(['\n','\r']){return Err("Choisissez un nom de pays sur une ligne de 1 à 60 caractères.");}
            self.country_name=name.into();Ok(format!("Le pays prend le nom de {name}."))
        },
        Decision::RoyalDecision{measure}=>{
            if self.regime=="republic"{return Err("Ces décisions nécessitent une monarchie en vigueur.");}
            if self.last_royal_decision.is_some_and(|h|hour.saturating_sub(h)<336){return Err("Une nouvelle décision royale doit attendre quatorze jours.");}
            let text=match measure.as_str(){
                "audiences"=>{e.transfer(e.gdp()*0.00005);self.legitimacy=(self.legitimacy+3.).min(100.);n.popularity=(n.popularity+2.).min(100.);for p in &mut n.parties{p.relation=(p.relation+3.).min(100.);}"Audiences nationales organisées : légitimité +3, popularité +2, dialogue avec les partis +3. Coût : 0,005 % du PIB.".to_owned()},
                "pardon"=>{if !n.presidency.prisons.initialized||n.presidency.prisons.prisoners<1.{return Err("Aucun détenu n’est disponible dans le modèle pénitentiaire.");}let released=(n.presidency.prisons.prisoners*0.05).min(1000.);n.presidency.prisons.prisoners-=released;n.presidency.prisons.occupancy=n.presidency.prisons.prisoners/n.presidency.prisons.capacity.max(1.)*100.;n.institutions.liberties=(n.institutions.liberties+2.).min(100.);n.popularity=(n.popularity+1.).min(100.);e.transfer(e.gdp()*0.00003);format!("Grâce royale : {released:.0} libérations, libertés +2, popularité +1. Les personnes libérées faisaient déjà partie des habitants ; coût : 0,003 % du PIB.")},
                "research_charter"=>{let funding=(n.development.funding+0.05).min(2.);if funding<=n.development.funding{return Err("Le financement scientifique est déjà à son plafond.");}n.development.act(crate::development::Decision::Funding{percent:funding},hour)?;format!("Charte royale de recherche : financement scientifique porté à {funding:.2} % du PIB par an. Les programmes restent soumis à leurs prérequis et à leur durée.")},
                "guard"=>{let base=n.operations.bases.iter().find(|b|b.country==e.profile.code&&b.health>0.&&b.ready_hour<=hour).map(|b|b.id).ok_or("Une base nationale opérationnelle est requise.")?;let mut ops=std::mem::take(&mut n.operations);let next_group=ops.next_id;let result=ops.act(n,e,&[],hour,crate::operations::Decision::Recruit{base,branch:"infantry".into(),personnel:3000});if result.is_ok(){if let Some(g)=ops.groups.iter_mut().find(|g|g.id==next_group){g.name="Garde royale".into();}}n.operations=ops;let message=result?;format!("Création d’une garde royale de 3 000 fantassins. {message}")},
                _=>return Err("Décision royale inconnue.")
            };self.last_royal_decision=Some(hour);if self.regime=="absolute_monarchy"{n.institutions.integrity=(n.institutions.integrity-1.).max(0.);}Ok(text)
        },
        Decision::Constitution{target,route,royal_name}=>{
            if self.autocratic()&&route=="parliament"{return Err("L’Assemblée est suspendue : choisissez un référendum ou un passage en force.");}
            if !["republic","constitutional_monarchy","absolute_monarchy"].contains(&target.as_str())||!["parliament","referendum","force"].contains(&route.as_str()){return Err("Choisissez un régime et une procédure de transition.");}
            if self.regime==target||self.constitution.as_ref().is_some_and(|c|c.status=="pending"){return Err("Le régime est déjà en vigueur ou une transition est en cours.");}
            if self.last_transition_hour.is_some_and(|h|hour.saturating_sub(h)<2160){return Err("Une nouvelle transition doit attendre 90 jours après la précédente décision.");}
            if n.institutions.motions.iter().any(|m|m.status=="pending")||n.institutions.elections.iter().any(|v|v.status=="campaign"){return Err("Terminez le scrutin institutionnel en cours.");}
            if royal_name.chars().count()>60||(royal_name.contains('\n')||royal_name.contains('\r')){return Err("Le nom royal doit tenir sur une ligne de 60 caractères.");}
            if route=="force"&&(n.operations.personnel(&e.profile.code)<1000.||n.military.policy.readiness<50.){return Err("Un passage en force requiert 1 000 militaires actifs et une préparation d’au moins 50 %.");}
            let total=n.parties.iter().map(|p|p.seats).sum::<u32>();
            self.constitution=Some(Constitution{target,route:route.clone(),royal_name:royal_name.trim().into(),submitted_hour:hour,vote_hour:hour+if route=="referendum"{336}else{72},status:"pending".into(),support:0.,yes:0,threshold:(total*2).div_ceil(3)});
            e.transfer(e.gdp()*if route=="referendum"{0.0005}else{0.00015});
            Ok(if route=="force"{"Transition autoritaire engagée : décision dans 72 heures ; sanctions, perte de libertés et risque de révolte."}else if route=="referendum"{"Campagne référendaire ouverte pour 14 jours. Le soutien populaire décidera de la transition."}else{"Révision constitutionnelle inscrite : vote dans 72 heures, majorité des deux tiers requise."}.into())
        },
        Decision::CancelConstitution=>{let c=self.constitution.as_mut().filter(|c|c.status=="pending").ok_or("Aucune transition en cours.")?;c.status="cancelled".into();Ok("Révision retirée ; les dépenses de procédure restent engagées.".into())},
        Decision::Revolt{id,response,group}=>{
            let i=self.revolts.iter().position(|r|r.id==id&&r.status=="active").ok_or("Révolte introuvable ou déjà résolue.")?;
            if self.revolts[i].resolve_hour.is_some()||self.revolts[i].group.is_some(){return Err("Une réponse est déjà engagée. Attendez son résultat.");}
            match response.as_str(){
                "dialogue"=>{e.transfer(e.gdp()*0.00003);self.revolts[i].resolve_hour=Some(hour+72);},
                "concessions"=>{e.transfer(e.gdp()*0.0005);self.revolts[i].resolve_hour=Some(hour+48);},
                "police"=>{if e.services[4]<30.{return Err("La capacité policière est insuffisante.");}e.transfer(e.gdp()*0.0001);self.revolts[i].resolve_hour=Some(hour+48);},
                "army"=>{let id=group.ok_or("Sélectionnez une unité d’infanterie ou de blindés.")?;let region=self.revolts[i].region_id;let position=self.revolts[i].position;
                    if n.operations.campaigns.iter().any(|c|c.active&&c.occupied.contains(&region)){return Err("Ce territoire est encore un théâtre de guerre.");}
                    if self.revolts.iter().any(|r|r.status=="active"&&r.group==Some(id)){return Err("Cette unité est déjà engagée contre une autre révolte.");}
                    let g=n.operations.groups.iter_mut().find(|g|g.id==id&&g.country==e.profile.code&&crate::divisions::is_ground(&g.branch)&&g.personnel>=1000.&&g.status!="destroyed"&&g.ready_hour<=hour&&g.cooldown<=hour).ok_or("Unité terrestre nationale disponible d’au moins 1 000 soldats requise.")?;
                    g.automatic=false;g.attack_target=None;g.destination=Some(position);g.destination_region=Some(region);g.status="moving".into();self.revolts[i].group=Some(id);e.transfer(e.gdp()*0.0002);
                },_=>return Err("Réponse inconnue.")
            }
            self.revolts[i].response=response;Ok("Réponse engagée. L’armée doit réellement rejoindre la région avant son intervention ; le résultat et les pertes seront sauvegardés.".into())
        }
    }}
    pub fn tick(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,dt:f64)->Vec<String>{let mut notes=vec![];if dt<=0.{return notes;}
        // Sous un régime autoritaire, les conquêtes nourrissent la légitimité (prestige militaire) :
        // +1,5 point de cible par région étrangère tenue, plafonné à +12.
        let glory=if self.autocratic(){(self.conquered_regions(n,&e.profile.code) as f64*1.5).min(12.)}else{0.};
        let target=(n.popularity+glory).min(100.);
        self.legitimacy+=(target-self.legitimacy)*dt*0.5;
        if let Some(c)=self.constitution.as_mut().filter(|c|c.status=="pending"){
            c.support=(n.popularity*0.6+self.legitimacy*0.25+n.stability*0.15-if c.target=="absolute_monarchy"{18.}else{0.}+if c.target=="republic"{5.}else{0.}).clamp(0.,100.);
            c.yes=n.parties.iter().filter(|p|p.coalition&&p.relation>=if c.target=="absolute_monarchy"{30.}else{0.}||!p.coalition&&p.relation>if c.target=="absolute_monarchy"{75.}else{55.}).map(|p|p.seats).sum();
            if hour>=c.vote_hour{let passed=match c.route.as_str(){"referendum"=>c.support>=50.,"parliament"=>c.yes>=c.threshold,_=>n.operations.personnel(&e.profile.code)>=1000.&&n.military.policy.readiness>=50.};
                c.status=if passed{"adopted"}else{"rejected"}.into();self.last_transition_hour=Some(hour);
                if passed{let was_autocratic=matches!(self.regime.as_str(),"dictatorship"|"empire");self.regime=c.target.clone();self.royal_name=c.royal_name.clone();if was_autocratic{self.country_name.clear();self.dictatorship_started_hour=None;self.empire_started_hour=None;n.institutions.next_election_hour=hour+35040;}let forced=c.route=="force";self.legitimacy=(c.support-if forced{25.}else{0.}).clamp(0.,100.);
                    if forced{n.institutions.integrity=(n.institutions.integrity-35.).max(0.);n.institutions.liberties=(n.institutions.liberties-30.).max(0.);n.stability=(n.stability-25.).max(0.);for r in &mut n.relations{r.trust=(r.trust-20.).max(-100.);}}
                    if self.regime=="absolute_monarchy"{n.institutions.liberties=(n.institutions.liberties-25.).max(0.);n.institutions.integrity=(n.institutions.integrity-20.).max(0.);n.stability=(n.stability-10.).max(0.);for p in &mut n.parties{if !p.coalition{p.relation=(p.relation-30.).max(-100.);}}}
                    notes.push(format!("Transition constitutionnelle adoptée : {}. {}",self.regime,if forced{"Passage en force : intégrité −35, libertés −30, stabilité −25 et relations extérieures −20."}else{"Le titre du chef de l’État change ; les votes et contre-pouvoirs continuent de produire leurs conséquences."}));
                }else{n.popularity=(n.popularity-4.).max(0.);notes.push(format!("Transition constitutionnelle rejetée : {:.1} % de soutien populaire, {} voix sur {} requises.",c.support,c.yes,c.threshold));}
            }
        }
        for i in 0..self.revolts.len(){if self.revolts[i].status!="active"{continue;}let r=self.revolts[i].clone();
            let owner=n.controls.iter().find(|v|v.region_id==r.region_id).map(|v|v.owner.as_str()).or_else(||self.regions.iter().find(|v|v.id==r.region_id).map(|v|v.country.as_str()));
            if owner.is_some_and(|owner|owner!=e.profile.code){self.revolts[i].status="transferred".into();self.revolts[i].group=None;self.revolts[i].resolve_hour=None;notes.push(format!("La révolte de {} sort de notre gestion après le changement de contrôle territorial.",r.name));continue;}
            if hour.saturating_sub(r.started_hour)>=1440{
                if let Some(g)=n.operations.groups.iter_mut().find(|g|Some(g.id)==r.group&&g.destination_region==Some(r.region_id)){g.destination=None;g.destination_region=None;g.automatic=true;if g.status=="moving"{g.status="ready".into();}}
                let revolt=&mut self.revolts[i];revolt.status="resolved".into();revolt.intensity=0.;revolt.group=None;revolt.resolve_hour=None;revolt.response="".into();
                notes.push(format!("Révolte de {} : le mouvement s’éteint après 60 jours ; les perturbations économiques cessent.",r.name));continue;
            }
            if let Some(id)=r.group {let g=n.operations.groups.iter().find(|g|g.id==id&&g.country==e.profile.code&&g.status!="destroyed"&&g.personnel>=1000.);
                if g.is_none(){self.revolts[i].group=None;self.revolts[i].resolve_hour=None;self.revolts[i].response="".into();notes.push(format!("{} : l’unité affectée à la révolte est indisponible. Choisissez une autre réponse.",r.name));}
                else{let g=g.unwrap();let arrived=(g.region_id==r.region_id&&g.route.is_empty()&&g.attack_zone.is_none())||distance(g.position,r.position)<30.;
                    if arrived&&r.resolve_hour.is_none(){self.revolts[i].resolve_hour=Some(hour+24);}else if !arrived{self.revolts[i].resolve_hour=None;}}
            }
            if self.revolts[i].resolve_hour.is_some_and(|h|hour>=h){let mut civilians=0.;let mut soldiers=0.;let mediation=if n.development.has("civic_mediation"){15.}else{0.};
                let reduction=match r.response.as_str(){"concessions"=>65.,"dialogue"=>25.+mediation+n.popularity*0.15,"police"=>e.services[4]*0.4,_=>{civilians=(r.participants*0.005*r.intensity/100.).max(1.);soldiers=r.participants*0.0005;80.}};
                if r.response=="police"{civilians=r.participants*0.00015;n.institutions.liberties=(n.institutions.liberties-2.).max(0.);}
                if r.response=="army"{if let Some(g)=n.operations.groups.iter_mut().find(|g|Some(g.id)==r.group){soldiers=soldiers.min(g.personnel);g.personnel-=soldiers;g.automatic=true;g.status="ready".into();}n.institutions.integrity=(n.institutions.integrity-10.).max(0.);n.institutions.liberties=(n.institutions.liberties-8.).max(0.);n.popularity=(n.popularity-6.).max(0.);self.legitimacy=(self.legitimacy-5.).max(0.);for relation in &mut n.relations{relation.trust=(relation.trust-3.).max(-100.);}}
                civilians=civilians.min((n.demography.population-n.operations.personnel(&e.profile.code)-1.).max(0.));n.demography.population=(n.demography.population-civilians-soldiers).max(1.);n.demography.deaths+=civilians+soldiers;n.military.civilian_losses+=civilians;n.military.total_losses+=soldiers;n.operations.legacy_losses=n.military.total_losses;
                let revolt=&mut self.revolts[i];revolt.intensity=(revolt.intensity-reduction).max(0.);revolt.civilians+=civilians;revolt.soldiers+=soldiers;revolt.resolve_hour=None;revolt.group=None;revolt.response="".into();if revolt.intensity<20.{revolt.status="resolved".into();n.stability=(n.stability+4.).min(100.);}
                notes.push(format!("Révolte de {} : intensité {:.0}/100, réponse {}, {:.0} morts civils, {:.0} morts militaires. {}",r.name,revolt.intensity,r.response,civilians,soldiers,if revolt.status=="resolved"{"La révolte est terminée."}else{"Une nouvelle réponse peut être engagée."}));
            }else if r.group.is_none()&&r.resolve_hour.is_none(){self.revolts[i].intensity=(r.intensity+30.*dt).min(100.);}
        }self.maybe_revolt(n,e,hour);notes
    }
    pub fn maybe_revolt(&mut self,n:&Nation,e:&Economy,hour:u64){
        if hour%168!=0||self.revolts.iter().filter(|r|r.status=="active").count()>=3||self.last_revolt_hour.is_some_and(|h|hour.saturating_sub(h)<720){return;}
        let risk=(65.-n.stability).max(0.)+(50.-n.popularity).max(0.)*0.5+(e.unemployment-12.).max(0.)*2.+(65.-n.institutions.liberties).max(0.)*0.5;
        if risk<35.{return;}
        let possible:Vec<_>=self.regions.iter().filter(|r|n.controls.iter().find(|c|c.region_id==r.id).map(|c|c.owner.as_str()).unwrap_or(&r.country)==e.profile.code&&!self.revolts.iter().any(|v|v.status=="active"&&v.region_id==r.id)).collect();if possible.is_empty(){return;}let r=(*possible[(hour as usize/168+self.next_id as usize)%possible.len()]).clone();
        if self.revolts.len()>=40{if let Some(i)=self.revolts.iter().position(|r|r.status!="active"){self.revolts.remove(i);}}
        self.revolts.push(Revolt{id:self.next_id,region_id:r.id,name:r.name,position:r.position,started_hour:hour,intensity:risk.clamp(35.,90.),participants:(n.demography.population*0.0005*risk/50.).clamp(100.,100000.),status:"active".into(),response:"".into(),resolve_hour:None,group:None,civilians:0.,soldiers:0.});self.next_id+=1;self.last_revolt_hour=Some(hour);
    }
    /// Dictature et Empire : l’Assemblée est suspendue et l’exécutif décide seul.
    pub fn autocratic(&self)->bool{matches!(self.regime.as_str(),"dictatorship"|"empire")}
    /// République ou monarchie → Dictature : armée prête, peuple qui suit, pouvoir installé.
    pub fn coup_conditions(&self,n:&Nation,e:&Economy,hour:u64)->Vec<Condition>{
        let troops=n.operations.groups.iter().filter(|g|g.country==e.profile.code&&g.status!="destroyed"&&g.ready_hour<=hour).map(|g|g.personnel).sum::<f64>();
        let readiness=n.military.policy.readiness;let days=hour/24;
        vec![
            Condition{label:format!("Armée prête : 1 000 soldats disponibles ({troops:.0}) et préparation ≥ 50 % ({readiness:.0} %)"),ok:troops>=1000.&&readiness>=50.},
            Condition{label:format!("Le peuple suit : popularité ≥ 40 % ({:.0} %)",n.popularity),ok:n.popularity>=40.},
            Condition{label:format!("Pouvoir installé : 30 jours au pouvoir ({days} j)"),ok:days>=30},
        ]
    }
    /// Dictature → Empire : régime tenu, légitimité, conquêtes.
    pub fn empire_conditions(&self,n:&Nation,e:&Economy,hour:u64)->Vec<Condition>{
        let days=if self.regime=="dictatorship"{self.dictatorship_started_hour.map_or(0,|h|hour.saturating_sub(h)/24)}else{0};
        let conquered=self.conquered_regions(n,&e.profile.code);
        vec![
            Condition{label:format!("Régime solide : 90 jours de dictature ({days} j)"),ok:days>=90},
            Condition{label:format!("Légitimité ≥ 50 ({:.0})",self.legitimacy),ok:self.legitimacy>=50.},
            Condition{label:format!("Conquête : 3 régions étrangères contrôlées ({conquered})"),ok:conquered>=3},
        ]
    }
    /// Régions étrangères tenues par le pays : occupées ou annexées. L’annexion réécrit `original`
    /// et la purge d’un pays entièrement annexé efface ses traces ; on se fie donc au pays d’origine
    /// de l’atlas, puis aux contrôles restants pour les régions absentes de l’atlas.
    pub fn conquered_regions(&self,n:&Nation,code:&str)->usize{
        let mut ids=std::collections::BTreeSet::new();
        for r in self.regions.iter().filter(|r|r.country!=code){if n.controls.iter().any(|c|c.region_id==r.id&&c.owner==code){ids.insert(r.id);}}
        for c in n.controls.iter().filter(|c|c.owner==code&&c.original!=code){ids.insert(c.region_id);}
        ids.len()
    }
    pub fn valid(&self)->bool{["republic","constitutional_monarchy","absolute_monarchy","dictatorship","empire"].contains(&self.regime.as_str())&&self.legitimacy.is_finite()&&self.revolts.len()<=40&&self.revolts.iter().all(|r|[r.intensity,r.participants,r.civilians,r.soldiers].iter().all(|v|v.is_finite()&&*v>=0.))}
}
impl Nation{pub fn refresh_counterpowers(&mut self,e:&mut Economy,hour:u64,dt:f64){let mut state=std::mem::take(&mut self.counterpowers);let notes=state.tick(self,e,hour,dt);self.counterpowers=state;for note in notes{self.log(hour,"constitution",note);}}}
