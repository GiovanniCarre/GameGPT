//! Strategic political actions against scenario characters; no operational violence mechanics.
use crate::{economy::{Economy,Policy},nation::{Nation,Bill},society::{SocialPolicy,Reform}};
use serde::{Deserialize,Serialize};
#[derive(Clone,Serialize,Deserialize)]
pub struct Procedure{pub scope:String,pub source_id:u64,pub motion_id:u64,pub deadline:u64,pub status:String}
#[derive(Clone,Serialize,Deserialize)]
pub struct Campaign{pub start_hour:u64,pub end_hour:u64,pub intensity:f64,pub annual_cost:f64,pub exposure_hour:u64,pub exposed:bool}
#[derive(Clone,Serialize,Deserialize)]
pub struct Investigation{pub party:String,pub victim:String,pub discovery_hour:u64,pub status:String}
#[derive(Clone,Serialize,Deserialize,Default)]
#[serde(default)]
pub struct Political{pub procedure:Option<Procedure>,pub campaign:Option<Campaign>,pub investigations:Vec<Investigation>,pub last_force:Option<u64>,pub last_propaganda:Option<u64>}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision{ForceBudget{policy:Policy,expected_version:u64,method:String},ForceSocial{policy:SocialPolicy,method:String},Force{scope:String,method:String},Propaganda{intensity:f64,days:u32},StopPropaganda,EliminateOpponent{party:String}}
impl Political{
    fn check_force(&self,n:&Nation,hour:u64,method:&str)->Result<(),&'static str>{
        if !["decree","49_3"].contains(&method){return Err("Choisissez le décret ou le 49.3.");}
        if n.counterpowers.regime=="empire"&&method=="49_3"{return Err("L’Assemblée est suspendue ; il n’y a pas de vote de censure.");}
        if self.procedure.as_ref().is_some_and(|p|p.status=="pending"){return Err("Un engagement de responsabilité attend sa résolution.");}
        if self.last_force.is_some_and(|h|hour.saturating_sub(h)<168){return Err("Attendez sept jours entre deux passages en force.");}
        if method=="49_3"{
            if n.institutions.motions.iter().any(|m|m.status=="pending"){return Err("Un vote institutionnel est déjà en cours. Ouvrez Parlement → Former le gouvernement pour voir son échéance et reprendre le temps.");}
            if n.institutions.elections.iter().any(|e|e.status=="campaign"){return Err("Les législatives sont en cours. Ouvrez Parlement → Former le gouvernement, reprenez le temps et attendez le scrutin avant la nomination.");}
            if n.institutions.government!="active"{return Err("Le cabinet attend la confiance : ouvrez Parlement → Former le gouvernement, négociez les groupes, nommez le Premier ministre puis attendez les 72 heures du vote.");}
        }
        Ok(())
    }
    fn force(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,scope:&str,method:&str)->Result<String,&'static str>{
        self.check_force(n,hour,method)?;
        let source_id=if scope=="budget"{n.bills.iter().find(|b|b.status=="pending").map(|b|b.id).ok_or("Aucun budget en attente. Préparez-le depuis Économie.")?}else if scope=="social"{if !n.society.reform.as_ref().is_some_and(|r|r.status=="pending"){return Err("Aucune réforme sociale en attente.");}0}else{return Err("Dossier de réforme inconnu.");};
        if method=="49_3"{
            let mut institutions=std::mem::take(&mut n.institutions);let motion=institutions.executive_censure(n,hour);n.institutions=institutions;let motion_id=motion?;
            if scope=="budget"{if let Some(b)=n.bills.iter_mut().find(|b|b.id==source_id){b.status="executive_pending".into();b.vote_hour=hour+48;}}else if let Some(r)=&mut n.society.reform{r.status="executive_pending".into();r.vote_hour=hour+48;}
            self.procedure=Some(Procedure{scope:scope.into(),source_id,motion_id,deadline:hour+48,status:"pending".into()});
            n.institutions.integrity=(n.institutions.integrity-5.).max(0.);n.popularity=(n.popularity-3.).max(0.);
        }else{
            Self::apply(n,e,hour,scope,source_id)?;
            n.institutions.integrity=(n.institutions.integrity-20.).max(0.);n.institutions.liberties=(n.institutions.liberties-10.).max(0.);n.popularity=(n.popularity-8.).max(0.);n.stability=(n.stability-8.).max(0.);
            for p in &mut n.parties{p.relation=(p.relation-if p.coalition{10.}else{20.}).max(-100.);}
            for pressure in &mut n.society.pressure{*pressure=(*pressure+15.).min(100.);}
        }
        self.last_force=Some(hour);
        Ok(if method=="49_3"{"Responsabilité engagée : l’opposition vote la censure dans 48 heures. Censure adoptée : cabinet renversé et texte retiré. Censure rejetée : texte adopté sans vote ordinaire."}else{"Texte imposé par décret : application enclenchée, intégrité −20, libertés −10, popularité −8, stabilité −8. Opposition et syndicats se durcissent."}.into())
    }
    fn apply(n:&mut Nation,e:&mut Economy,hour:u64,scope:&str,id:u64)->Result<(),&'static str>{
        if scope=="budget"{let b=n.bills.iter_mut().find(|b|b.id==id).ok_or("Budget introuvable.")?;e.queue(b.policy.clone(),hour)?;b.status="adopted".into();b.vote_hour=hour;b.yes=0;b.no=0;}else{let r=n.society.reform.as_mut().ok_or("Réforme introuvable.")?;n.society.policy=r.policy.clone();r.status="adopted".into();r.vote_hour=hour;}
        Ok(())
    }
    pub fn act(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,d:Decision)->Result<String,&'static str>{match d{
        Decision::ForceBudget{policy,expected_version,method}=>{
            policy.validate()?;self.check_force(n,hour,&method)?;
            if expected_version!=e.policy_version{return Err("La politique a changé : rechargez le projet avant le passage en force.");}
            if e.pending.is_some()||n.bills.iter().any(|b|["pending","executive_pending"].contains(&b.status.as_str())){return Err("Un budget attend déjà son adoption. Utilisez le passage en force depuis Parlement pour ce texte.");}
            let id=n.next_id;n.next_id+=1;if n.bills.len()>=30{n.bills.remove(0);}n.bills.push(Bill{id,submitted_hour:hour,vote_hour:hour+72,status:"pending".into(),yes:0,no:0,voters:vec![],policy});e.policy_version+=1;
            self.force(n,e,hour,"budget",&method)
        },
        Decision::ForceSocial{policy,method}=>{if !policy.valid(){return Err("Réforme sociale hors limites.");}self.check_force(n,hour,&method)?;if n.society.reform.as_ref().is_some_and(|r|["pending","executive_pending"].contains(&r.status.as_str())){return Err("Une réforme attend déjà son adoption.");}n.society.reform=Some(Reform{policy,vote_hour:hour+72,status:"pending".into(),yes:0,no:0});self.force(n,e,hour,"social",&method)},
        Decision::Force{scope,method}=>self.force(n,e,hour,&scope,&method),
        Decision::Propaganda{intensity,days}=>{
            if !intensity.is_finite()||!(1.0..=100.0).contains(&intensity)||![7,30,90].contains(&days){return Err("Campagne : intensité de 1 à 100, durée de 7, 30 ou 90 jours.");}
            if self.campaign.as_ref().is_some_and(|c|c.end_hour>hour){return Err("Une campagne est déjà active.");}
            if self.last_propaganda.is_some_and(|h|hour.saturating_sub(h)<168){return Err("Attendez sept jours entre deux campagnes.");}
            let annual_cost=e.gdp()*intensity/100.*0.005;let duration=u64::from(days)*24;let exposure_hour=hour+(duration*2/3).max(24);
            e.transfer(annual_cost*duration as f64/8760.);self.campaign=Some(Campaign{start_hour:hour,end_hour:hour+duration,intensity,annual_cost,exposure_hour,exposed:false});self.last_propaganda=Some(hour);
            n.institutions.integrity=(n.institutions.integrity-intensity*0.05).max(0.);
            Ok("Campagne de propagande financée : effet temporaire sur la popularité ; une campagne intense sera révélée et provoquera un retour de défiance.".into())
        },
        Decision::StopPropaganda=>{let c=self.campaign.as_mut().filter(|c|c.end_hour>hour).ok_or("Aucune campagne active.")?;c.end_hour=hour;Ok("Campagne arrêtée. Les dépenses engagées ne sont pas remboursées et l’intégrité doit se rétablir.".into())},
        Decision::EliminateOpponent{party}=>{
            if self.investigations.iter().any(|v|v.party==party){return Err("Ce dirigeant a déjà été éliminé ; son groupe est maintenant dirigé par une direction provisoire.");}
            let p=n.parties.iter_mut().find(|p|p.id==party&&!p.coalition).ok_or("Choisissez un groupe d’opposition.")?;
            let victim=p.leader.clone();p.leader=format!("{} — direction provisoire",p.name);p.relation=-100.;
            if self.investigations.len()>=20{self.investigations.remove(0);}self.investigations.push(Investigation{party:party.clone(),victim:victim.clone(),discovery_hour:hour+72,status:"pending".into()});
            e.transfer(e.gdp()*0.0001);n.institutions.integrity=(n.institutions.integrity-35.).max(0.);n.institutions.liberties=(n.institutions.liberties-15.).max(0.);n.stability=(n.stability-12.).max(0.);n.popularity=(n.popularity-5.).max(0.);
            for p in &mut n.parties{if !p.coalition{p.relation=-100.;}else{p.relation=(p.relation-25.).max(-100.);}}
            for pressure in &mut n.society.pressure{*pressure=(*pressure+25.).min(100.);}
            Ok(format!("{victim} a été éliminé. Son groupe conserve ses sièges et une direction provisoire. Une enquête s’ouvre ; instabilité, mobilisation, sanctions et risque de destitution augmentent."))
        }
    }}
    pub fn tick(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,dt:f64)->Vec<String>{
        let mut notes=vec![];if dt<=0.{return notes;}
        if let Some(p)=&mut self.procedure{if p.status=="pending"{if let Some(m)=n.institutions.motions.iter().find(|m|m.id==p.motion_id&&m.status!="pending"){
            if m.status=="adopted"||n.institutions.ended(){p.status="withdrawn".into();if p.scope=="budget"{if let Some(b)=n.bills.iter_mut().find(|b|b.id==p.source_id){b.status="withdrawn".into();e.policy_version+=1;}}else if let Some(r)=&mut n.society.reform{r.status="withdrawn".into();}notes.push("49.3 : censure adoptée, le texte est retiré et le gouvernement tombe.".into());}
            else{match Self::apply(n,e,hour,&p.scope,p.source_id){Ok(())=>{p.status="adopted".into();notes.push("49.3 : censure rejetée, texte adopté. Le budget s’applique au prochain minuit ; la réforme sociale entre en vigueur maintenant.".into());},Err(reason)=>{p.status="withdrawn".into();notes.push(format!("49.3 interrompu : {reason}"));}}}
        }}}
        if let Some(c)=&mut self.campaign{if hour<=c.end_hour{
            n.popularity=(n.popularity+dt*c.intensity*8.).min(100.);n.institutions.liberties=(n.institutions.liberties-dt*c.intensity).max(0.);
            if !c.exposed&&hour>=c.exposure_hour&&c.intensity>=60.{c.exposed=true;n.popularity=(n.popularity-c.intensity*0.12).max(0.);n.institutions.integrity=(n.institutions.integrity-12.).max(0.);n.society.trust=(n.society.trust-10.).max(0.);notes.push("La presse révèle le financement de votre propagande : popularité, intégrité et confiance syndicale chutent.".into());}
        }}
        for case in &mut self.investigations{if case.status=="pending"&&hour>=case.discovery_hour{case.status="revealed".into();n.institutions.integrity=(n.institutions.integrity-35.).max(0.);n.popularity=(n.popularity-20.).max(0.);n.stability=(n.stability-15.).max(0.);for r in &mut n.relations{r.trust=(r.trust-35.).max(-100.);r.security=(r.security-20.).max(-100.);r.trade_agreement=false;}notes.push(format!("L’enquête établit la responsabilité présidentielle dans la mort de {} : scandale, isolement diplomatique et procédure de destitution probable.",case.victim));}}
        notes
    }
    pub fn valid(&self)->bool{self.investigations.len()<=20&&self.campaign.as_ref().is_none_or(|c|c.intensity.is_finite()&&(1.0..=100.0).contains(&c.intensity)&&c.annual_cost.is_finite()&&c.annual_cost>=0.)}
}
