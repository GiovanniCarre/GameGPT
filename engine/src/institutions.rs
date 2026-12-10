//! Scenario constitution shared by playable countries, not a reproduction of national law.
use crate::{economy::Economy,nation::Nation};
use serde::{Deserialize,Serialize};
#[derive(Clone,Serialize,Deserialize)]
pub struct Motion{pub id:u64,pub kind:String,pub sponsor:String,pub submitted_hour:u64,pub vote_hour:u64,pub status:String,pub yes:u32,pub no:u32,pub threshold:u32,pub voters:Vec<String>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Election{pub id:u64,pub announced_hour:u64,pub vote_hour:u64,pub status:String,pub results:Vec<(String,u32)>}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Institutions{
    pub initialized:bool,pub next_id:u64,pub prime_minister_party:String,pub government:String,pub president:String,
    pub integrity:f64,pub liberties:f64,pub emergency_until:Option<u64>,pub oversight_until:Option<u64>,
    pub last_censure_hour:Option<u64>,pub last_dissolution_hour:Option<u64>,pub next_election_hour:u64,
    pub last_removal_hour:Option<u64>,
    pub motions:Vec<Motion>,pub elections:Vec<Election>,pub ended_hour:Option<u64>,
    pub negotiations:Vec<(String,u64)>,
    pub crisis_since:Option<u64>,pub last_auto_censure_hour:Option<u64>,pub cabinet_grace_until:u64,
}
impl Default for Institutions{fn default()->Self{Self{initialized:false,next_id:1,prime_minister_party:"civic".into(),government:"active".into(),president:"in_office".into(),integrity:100.,liberties:100.,emergency_until:None,oversight_until:None,last_censure_hour:None,last_removal_hour:None,last_dissolution_hour:None,next_election_hour:35040,motions:vec![],elections:vec![],ended_hour:None,negotiations:vec![],crisis_since:None,last_auto_censure_hour:None,cabinet_grace_until:720}}}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision{Confidence,Censure{party:String},Removal{party:String},FormGovernment{party:String},NegotiateSupport{party:String},Dissolve,Emergency{days:u32},EndEmergency,Oversight}
impl Institutions{
    pub fn initialize(&mut self,hour:u64){if !self.initialized{self.initialized=true;self.next_election_hour=hour+35040;}}
    pub fn ended(&self)->bool{self.president=="removed"}
    pub fn executive_censure(&mut self,n:&Nation,hour:u64)->Result<u64,&'static str>{
        if self.motions.iter().any(|m|m.status=="pending"){return Err("Un scrutin institutionnel est déjà en cours.");}
        let id=self.next_id;self.next_id+=1;let total=n.parties.iter().map(|p|p.seats).sum::<u32>();
        let sponsor=n.parties.iter().filter(|p|!p.coalition).max_by_key(|p|p.seats).map(|p|p.id.clone()).unwrap_or_else(||"opposition".into());
        if self.motions.len()>=40{self.motions.remove(0);}
        self.motions.push(Motion{id,kind:"executive_censure".into(),sponsor,submitted_hour:hour,vote_hour:hour+48,status:"pending".into(),yes:0,no:0,threshold:total/2+1,voters:vec![]});self.last_censure_hour=Some(hour);Ok(id)
    }
    fn election_pending(&self)->bool{self.elections.iter().any(|e|e.status=="campaign")}
    fn motion(&mut self,n:&Nation,kind:&str,sponsor:&str,hour:u64)->Result<String,&'static str>{
        if self.election_pending(){return Err("Les motions sont suspendues pendant la campagne législative.");}
        if self.motions.iter().any(|m|m.status=="pending"){return Err("Un scrutin institutionnel est déjà inscrit à l’ordre du jour.");}
        if kind!="confidence"{
            let party=n.parties.iter().find(|p|p.id==sponsor&&!p.coalition).ok_or("Le dépôt doit venir d’un parti d’opposition.")?;
            let total=n.parties.iter().map(|p|p.seats).sum::<u32>();let minimum=if kind=="removal"{total.div_ceil(3)}else{total.div_ceil(10)};
            let sponsors=n.parties.iter().filter(|p|!p.coalition&&(p.id==party.id||p.relation<0.)).map(|p|p.seats).sum::<u32>();
            if sponsors<minimum{return Err("Les groupes d’opposition réunis n’ont pas assez de signatures.");}
            if kind=="removal"&&self.integrity>=50.{return Err("La destitution requiert une intégrité institutionnelle inférieure à 50 dans le scénario.");}
            if kind=="censure"&&self.last_censure_hour.is_some_and(|h|hour.saturating_sub(h)<336){return Err("Une nouvelle motion de censure ne peut être déposée avant quatorze jours.");}
            if kind=="removal"&&self.last_removal_hour.is_some_and(|h|hour.saturating_sub(h)<720){return Err("Une nouvelle demande de destitution doit attendre trente jours.");}
        }
        let total=n.parties.iter().map(|p|p.seats).sum::<u32>();let threshold=if kind=="removal"{(total*2).div_ceil(3)}else{total/2+1};
        let id=self.next_id;self.next_id+=1;
        if self.motions.len()>=40{self.motions.remove(0);}
        self.motions.push(Motion{id,kind:kind.into(),sponsor:sponsor.into(),submitted_hour:hour,vote_hour:hour+72,status:"pending".into(),yes:0,no:0,threshold,voters:vec![]});
        if kind=="censure"{self.last_censure_hour=Some(hour);}
        if kind=="removal"{self.last_removal_hour=Some(hour);}
        Ok(format!("Scrutin institutionnel #{id} inscrit : {kind}, vote dans 72 heures, {threshold} voix requises."))
    }
    fn announce_election(&mut self,n:&mut Nation,e:&mut Economy,hour:u64)->String{
        let id=self.next_id;self.next_id+=1;let date=hour+504;
        if self.elections.len()>=20{self.elections.remove(0);}
        self.elections.push(Election{id,announced_hour:hour,vote_hour:date,status:"campaign".into(),results:vec![]});
        self.government="caretaker".into();n.stability=(n.stability-5.).max(0.);e.transfer(e.gdp()*0.0003);
        for bill in &mut n.bills{if bill.status=="pending"{bill.status="withdrawn".into();e.policy_version+=1;}}
        format!("Élections législatives #{id} annoncées dans 21 jours. Gouvernement en affaires courantes ; les projets non votés sont retirés.")
    }
    pub fn act(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,decision:Decision)->Result<String,&'static str>{
        self.initialize(hour);if self.ended(){return Err("Votre mandat a pris fin. Commencez une nouvelle partie depuis le menu.");}
        if n.counterpowers.autocratic()&&matches!(&decision,Decision::Confidence|Decision::Censure{..}|Decision::Removal{..}|Decision::FormGovernment{..}|Decision::NegotiateSupport{..}|Decision::Dissolve){return Err("L’Assemblée et les scrutins parlementaires sont suspendus.");}
        match decision{
            Decision::NegotiateSupport{party}=>{
                if self.negotiations.iter().any(|(id,h)|id==&party&&hour.saturating_sub(*h)<24){return Err("Ce groupe participe déjà à une négociation. Attendez 24 heures de jeu avant un nouvel entretien.");}
                let group=n.parties.iter_mut().find(|p|p.id==party).ok_or("Groupe parlementaire inconnu.")?;
                if group.relation>=100.{return Err("Ce groupe accorde déjà sa confiance maximale. Invitez-le dans la coalition ou consultez ses soutiens estimés.");}
                group.relation=(group.relation+20.).min(100.);let name=group.name.clone();
                if let Some((_,h))=self.negotiations.iter_mut().find(|(id,_)|id==&party){*h=hour;}else{self.negotiations.push((party,hour));}
                e.transfer(e.gdp()*0.00005);
                Ok(format!("Accord de dialogue avec {name} : relation +20. L’entretien coûte 0,005 % du PIB ; il ne garantit pas le vote. Invitez le groupe dans la coalition à partir de +15."))
            },
            Decision::Confidence=>{let sponsor=self.prime_minister_party.clone();self.motion(n,"confidence",&sponsor,hour)},
            Decision::Censure{party}=>{if self.government!="active"{return Err("Le gouvernement est déjà en affaires courantes.");}self.motion(n,"censure",&party,hour)},
            Decision::Removal{party}=>self.motion(n,"removal",&party,hour),
            Decision::FormGovernment{party}=>{
                if self.election_pending()||self.motions.iter().any(|m|m.status=="pending"){return Err("Attendez la fin du scrutin en cours avant de former le gouvernement.");}
                let group=n.parties.iter_mut().find(|p|p.id==party).ok_or("Choisissez un chef de groupe parlementaire.")?;
                if !group.coalition&&group.relation<15.{return Err("Ce groupe n’accepte pas de gouverner. Négociez son soutien jusqu’à +15, puis invitez-le dans la coalition.");}
                group.coalition=true;
                let name=group.leader.clone();self.prime_minister_party=party;
                // The new cabinet requires a vote before leaving caretaker status.
                self.government="caretaker".into();let sponsor=self.prime_minister_party.clone();self.motion(n,"confidence",&sponsor,hour)?;
                Ok(format!("{name} nommé à la tête du gouvernement ; confiance soumise au vote dans 72 heures."))
            },
            Decision::Dissolve=>{
                if self.election_pending(){return Err("Une campagne législative est déjà en cours.");}
                if self.motions.iter().any(|m|m.status=="pending"){return Err("Une dissolution ne peut pas interrompre un vote institutionnel déjà déposé.");}
                if self.last_dissolution_hour.is_some_and(|h|hour.saturating_sub(h)<8760){return Err("La dissolution est limitée à une fois par année de jeu.");}
                self.last_dissolution_hour=Some(hour);Ok(self.announce_election(n,e,hour))
            },
            Decision::Emergency{days}=>{
                if n.society.judicial_block_until.is_some_and(|h|h>hour){return Err("Le Conseil des garanties a suspendu l’urgence ; sa décision interdit une nouvelle déclaration pendant trente jours.");}
                if ![30,60,90].contains(&days){return Err("L’état d’urgence dure 30, 60 ou 90 jours.");}
                if self.emergency_until.is_some_and(|h|h>hour){return Err("L’état d’urgence est déjà en cours ; il ne peut pas être prolongé avant son terme.");}
                if self.government!="active"||self.election_pending(){return Err("Un gouvernement investi est requis pour l’état d’urgence.");}
                self.emergency_until=Some(hour+u64::from(days)*24);self.integrity=(self.integrity-8.).max(0.);n.popularity=(n.popularity-3.).max(0.);
                Ok(format!("État d’urgence déclaré pour {days} jours : sécurité renforcée, libertés et intégrité sous pression."))
            },
            Decision::EndEmergency=>{if self.emergency_until.is_none(){return Err("Aucun état d’urgence à lever.");}self.emergency_until=None;Ok("État d’urgence levé ; les libertés se rétablissent progressivement.".into())},
            Decision::Oversight=>{
                if self.oversight_until.is_some_and(|h|h>hour){return Err("La mission de contrôle est déjà financée.");}
                e.transfer(e.gdp()*0.0002);self.oversight_until=Some(hour+4320);
                Ok("Commission indépendante de contrôle financée pour six mois : intégrité renforcée progressivement.".into())
            }
        }
    }
    pub fn tick(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,dt:f64)->Vec<String>{
        self.initialize(hour);let mut notes=vec![];if self.ended(){return notes;}
        if self.emergency_until.is_some_and(|h|hour>=h){self.emergency_until=None;notes.push("L’état d’urgence expire ; les restrictions cessent.".into());}
        let empire=n.counterpowers.regime=="empire";
        let autocratic=n.counterpowers.autocratic();
        let emergency=self.emergency_until.is_some_and(|h|h>hour);
        let oversight=self.oversight_until.is_some_and(|h|h>hour);
        self.integrity=(self.integrity+(if emergency{-dt*180.}else{dt*6.})+(if oversight{dt*18.}else{0.})).clamp(0.,100.);
        // An established empire gradually relaxes its normal target from 35 to
        // 80 over five game years. Emergency restrictions remain effective.
        let normal_liberties=if empire{
            let fallback=n.counterpowers.last_transition_hour.unwrap_or(hour);
            let start=*n.counterpowers.empire_started_hour.get_or_insert(fallback);
            let progress=(hour.saturating_sub(start) as f64/43_800.).clamp(0.,1.);
            35.+45.*progress
        }else if autocratic{35.}else{100.};
        let target=if emergency{normal_liberties.min(55.)}else{normal_liberties};
        self.liberties+=(target-self.liberties)*dt*4.;
        if autocratic{return notes;}
        if let Some(index)=self.motions.iter().position(|m|m.status=="pending"&&hour>=m.vote_hour){
            let kind=self.motions[index].kind.clone();let mut yes=0;let mut voters=vec![];
            for party in &n.parties{
                let confidence=party.relation+(if party.coalition{35.}else{-25.})+(n.popularity-50.)*0.6-(e.unemployment-10.).max(0.)*1.5-n.energy.shortage*80.-n.society.strikes.iter().filter(|s|s.status=="active").count() as f64*4.;
                let support=match kind.as_str(){"confidence"=>confidence>=20.,"censure"|"executive_censure"=>confidence<0.,_=>self.integrity<35.&&(party.relation< -20.||!party.coalition)||self.integrity<15.};
                if support{yes+=party.seats;voters.push(party.id.clone());}
            }
            let total=n.parties.iter().map(|p|p.seats).sum::<u32>();let passed=yes>=self.motions[index].threshold;
            let motion=&mut self.motions[index];motion.yes=yes;motion.no=total-yes;motion.voters=voters;motion.status=if passed{"adopted"}else{"rejected"}.into();
            match kind.as_str(){
                "confidence"=>{self.government=if passed{"active"}else{"caretaker"}.into();if passed{self.cabinet_grace_until=hour+720;self.crisis_since=None;}else{n.popularity=(n.popularity-3.).max(0.);}},
                "censure"|"executive_censure" if passed=>{self.government="caretaker".into();n.stability=(n.stability-10.).max(0.);n.popularity=(n.popularity-5.).max(0.);for bill in &mut n.bills{if bill.status=="pending"{bill.status="withdrawn".into();e.policy_version+=1;}}},
                "removal" if passed=>{self.president="removed".into();self.ended_hour=Some(hour);self.government="caretaker".into();},_=>{}
            }
            notes.push(format!("Scrutin {kind} : {yes} voix pour, {} contre ; {}. {}",total-yes,if passed{"adopté"}else{"rejeté"},if self.ended(){"Le président est destitué : fin du mandat et de la partie."}else if self.government=="caretaker"{"Gouvernement en affaires courantes : formez un cabinet et obtenez la confiance."}else{"Le gouvernement reste investi."}));
        }
        if self.ended(){return notes;}
        if let Some(index)=self.elections.iter().position(|v|v.status=="campaign"&&hour>=v.vote_hour){
            let total=n.parties.iter().map(|p|p.seats).sum::<u32>();let mut weights=vec![];
            for party in &n.parties{let base=match party.id.as_str(){"civic"=>40.,"social"=>28.,"territory"=>20.,_=>12.};let ruling=if party.coalition{(n.popularity-50.)*0.8}else{(50.-n.popularity)*0.3};let agenda=match party.id.as_str(){"social"=>(e.unemployment-8.).max(0.),"territory"=>(100.-self.liberties)*0.1,_=>0.};weights.push((base+ruling+party.relation*0.04+agenda).max(2.));}
            let sum=weights.iter().sum::<f64>();let mut assigned=0;let count=n.parties.len();let mut results=vec![];
            for (i,party) in n.parties.iter_mut().enumerate(){party.seats=if i+1==count{total-assigned}else{(f64::from(total)*weights[i]/sum).floor() as u32};assigned+=party.seats;results.push((party.id.clone(),party.seats));if party.coalition&&party.relation<0.{party.coalition=false;}}
            self.elections[index].status="completed".into();self.elections[index].results=results;self.next_election_hour=hour+35040;self.government="caretaker".into();
            notes.push("Les élections redistribuent les sièges. Négociez une coalition, nommez un Premier ministre et obtenez la confiance de la nouvelle Assemblée.".into());
        }
        if hour>=self.next_election_hour&&!self.election_pending()&&!self.motions.iter().any(|m|m.status=="pending"){notes.push(self.announce_election(n,e,hour));}
        // Ordinary opposition needs a sustained serious crisis, rather than a daily complaint.
        let strikes=n.society.strikes.iter().filter(|s|s.status=="active").count();
        let pressures=u32::from(n.popularity<35.)+u32::from(n.energy.shortage>0.15)+u32::from(e.unemployment>18.)+u32::from(strikes>=3);
        let crisis=self.government=="active"&&hour>=self.cabinet_grace_until&&(pressures>=2||n.popularity<22.||n.energy.shortage>0.30);
        if dt>0.{if crisis{self.crisis_since.get_or_insert(hour);}else{self.crisis_since=None;}}
        if dt>0.&&hour%168==0&&!self.election_pending()&&!self.motions.iter().any(|m|m.status=="pending"){
            if let Some(party)=n.parties.iter().filter(|p|!p.coalition).max_by_key(|p|p.seats).map(|p|p.id.clone()){
                if self.integrity<35.{if let Ok(note)=self.motion(n,"removal",&party,hour){notes.push(note);}}
                else if self.crisis_since.is_some_and(|h|hour.saturating_sub(h)>=336)&&self.last_auto_censure_hour.is_none_or(|h|hour.saturating_sub(h)>=2160)&&self.last_censure_hour.is_none_or(|h|hour.saturating_sub(h)>=2160){if let Ok(note)=self.motion(n,"censure",&party,hour){self.last_auto_censure_hour=Some(hour);self.crisis_since=None;notes.push(note);}}
            }
        }
        notes
    }
    pub fn valid(&self)->bool{[self.integrity,self.liberties].iter().all(|v|v.is_finite()&&*v>=0.&&*v<=100.)&&["active","caretaker"].contains(&self.government.as_str())&&["in_office","removed"].contains(&self.president.as_str())&&self.motions.len()<=40&&self.elections.len()<=20&&self.negotiations.len()<=4}
}
