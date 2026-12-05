//! Bilateral defense pacts lead to saved requests and visible supporting campaigns.
use serde::{Deserialize,Serialize};
use crate::{nation::Nation,economy::Economy};
#[derive(Clone,Serialize,Deserialize)]
pub struct Call {pub id:u64,pub campaign:u64,pub requester:String,pub ally:String,pub enemy:String,pub defensive:bool,pub requested_hour:u64,pub response_hour:u64,pub status:String,pub reason:String,pub support_campaign:Option<u64>}
#[derive(Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct Alliances {pub next_id:u64,pub calls:Vec<Call>}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision {Call{ally:String,campaign:u64},Reply{id:u64,accept:bool},Leave{ally:String}}
// A country remains sovereign while it legally owns at least one atlas region.
// Occupation alone does not transfer sovereignty; unknown atlas coverage is not
// enough evidence to declare a country annexed.
fn country_exists(n:&Nation,code:&str)->bool{
    let regions=&n.operations.region_weights;
    if !regions.iter().any(|r|r.country==code) {return true;}
    regions.iter().any(|r|n.controls.iter().find(|c|c.region_id==r.region_id).map(|c|if c.occupied{c.original.as_str()}else{c.owner.as_str()}).unwrap_or(r.country.as_str())==code)
}
impl Alliances {
    fn request(&mut self,requester:&str,ally:&str,enemy:&str,campaign:u64,defensive:bool,hour:u64)->Result<(),&'static str>{
        if self.calls.iter().any(|c|c.campaign==campaign&&c.ally==ally&&c.requester==requester){return Err("Un appel a déjà été adressé à cet allié pour cette guerre.");}
        if self.calls.len()>=100{if let Some(i)=self.calls.iter().position(|c|!["pending","awaiting_player","accepted"].contains(&c.status.as_str())){self.calls.remove(i);}else{return Err("Trop d’appels militaires en cours.");}}
        let id=self.next_id.max(1);self.next_id=id+1;self.calls.push(Call{id,campaign,requester:requester.into(),ally:ally.into(),enemy:enemy.into(),defensive,requested_hour:hour,response_hour:hour+24,status:"pending".into(),reason:if defensive{"Pacte défensif invoqué face à une attaque"}else{"Participation à une offensive demandée"}.into(),support_campaign:None});Ok(())
    }
    fn join(&mut self,n:&mut Nation,e:&mut Economy,index:usize,hour:u64)->Result<(),&'static str>{
        let call=self.calls[index].clone();if !country_exists(n,&call.ally)||!country_exists(n,&call.requester){return Err("Un pays entièrement annexé ne peut plus participer à cet appel.");}let primary=n.operations.campaigns.iter().find(|c|c.id==call.campaign&&c.active).cloned().ok_or("Le conflit est terminé ou les combats sont suspendus.")?;
        if n.operations.bankrupt(&call.ally)||n.operations.ready_power(&call.ally,n,e,hour)<1000.{return Err("L’allié n’a pas les moyens de mobiliser ses forces opérationnelles.");}
        if call.ally!=e.profile.code{
            let affordable=n.relations.iter().find(|r|r.code==call.ally).is_some_and(|r|r.debt/r.gdp<1.5);
            let power=n.operations.ready_power(&call.ally,n,e,hour)+n.operations.ready_power(&call.requester,n,e,hour);
            let threat=n.operations.ready_power(&call.enemy,n,e,hour);
            if !affordable||power<threat*(if call.defensive{0.65}else{0.95})||n.operations.campaigns.iter().filter(|c|c.active&&(c.a==call.ally||c.b==call.ally)).count()>=2||n.operations.campaigns.iter().filter(|c|c.active).count()>=8{return Err("L’allié refuse : finances, forces disponibles ou engagements actuels insuffisants.");}
        }
        if let Some(c)=n.operations.campaigns.iter().find(|c|c.active&&((c.a==call.ally&&c.b==call.enemy)||(c.b==call.ally&&c.a==call.enemy))){self.calls[index].support_campaign=Some(c.id);}else{
            let base=n.operations.bases.iter().find(|b|b.country==call.enemy&&b.health>0.);let (region,name,point)=if primary.b==call.enemy{(primary.region_id,primary.region_name.clone(),primary.objective)}else{base.map(|b|(b.region_id,b.name.clone(),b.position)).ok_or("L’adversaire n’a plus de base accessible.")?};
            n.operations.start_campaign(&call.ally,&call.enemy,region,name,point,hour,"alliance");
            self.calls[index].support_campaign=n.operations.campaigns.iter().find(|c|c.active&&c.a==call.ally&&c.b==call.enemy).map(|c|c.id);
            if self.calls[index].support_campaign.is_none(){return Err("L’intervention est empêchée par une trêve ou la limite de conflits.");}
        }
        self.calls[index].status="accepted".into();self.calls[index].reason="Appel accepté : les groupes de l’allié se déploient sur la carte".into();
        if call.ally==e.profile.code{e.transfer(e.gdp()*0.0001);if let Some(r)=n.relations.iter_mut().find(|r|r.code==call.enemy){r.alliance=false;r.trade_agreement=false;r.trust=-100.;r.security=-100.;}if !call.defensive{n.popularity=(n.popularity-4.).max(0.);}}
        Ok(())
    }
    pub fn act(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,decision:Decision)->Result<String,&'static str>{match decision{
        Decision::Call{ally,campaign}=>{if !country_exists(n,&ally){return Err("Ce pays a été entièrement annexé et ne peut plus être appelé.");}let c=n.operations.campaigns.iter().find(|c|c.id==campaign&&c.active&&(c.a==e.profile.code||c.b==e.profile.code)).ok_or("Sélectionnez une guerre active de votre pays.")?;let r=n.relations.iter().find(|r|r.code==ally&&r.alliance&&!r.sanctions).ok_or("Un pacte de défense signé est nécessaire.")?;let enemy=if c.a==e.profile.code{&c.b}else{&c.a};if &r.code==enemy{return Err("Ce pays est votre adversaire.");}self.request(&e.profile.code,&ally,enemy,c.id,c.b==e.profile.code,hour)?;Ok("Appel aux armes transmis. La réponse arrivera dans 24 heures ; un pacte défensif ne garantit pas une aide offensive.".into())},
        Decision::Reply{id,accept}=>{let i=self.calls.iter().position(|c|c.id==id&&c.ally==e.profile.code&&c.status=="awaiting_player").ok_or("Aucun appel entrant ne correspond.")?;
            if accept&&!n.relations.iter().any(|r|r.code==self.calls[i].requester&&r.alliance&&!r.sanctions){return Err("Le pacte de défense avec ce pays n’est plus en vigueur.");}
            if accept{self.join(n,e,i,hour)?;}else{self.calls[i].status="refused".into();self.calls[i].reason="La présidence refuse l’intervention".into();if let Some(r)=n.relations.iter_mut().find(|r|r.code==self.calls[i].requester){r.trust=(r.trust-20.).max(-100.);r.security=(r.security-15.).max(-100.);}n.popularity=(n.popularity+2.).min(100.);}Ok(if accept{"Intervention engagée : unités autonomes mobilisées contre l’agresseur."}else{"Appel refusé : confiance de l’allié −20, sécurité commune −15."}.into())},
        Decision::Leave{ally}=>{let r=n.relations.iter_mut().find(|r|r.code==ally&&r.alliance).ok_or("Pacte introuvable.")?;r.alliance=false;r.trust=(r.trust-15.).max(-100.);r.security=(r.security-25.).max(-100.);for c in &mut self.calls{if ["pending","awaiting_player"].contains(&c.status.as_str())&&(c.ally==ally||c.requester==ally){c.status="cancelled".into();}}Ok("Pacte rompu. Les guerres déjà engagées nécessitent encore un traité de paix.".into())}
    }}
    pub fn tick(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,dt:f64)->Vec<String>{let mut notes=vec![];let _=dt;
        let wars=n.operations.campaigns.iter().filter(|c|c.active&&c.source!="alliance").cloned().collect::<Vec<_>>();
        for c in wars{if !country_exists(n,&c.b){continue;}for r in n.relations.iter().filter(|r|r.alliance&&!r.sanctions&&country_exists(n,&r.code)){
            if c.b==e.profile.code&&c.a!=r.code{let _=self.request(&e.profile.code,&r.code,&c.a,c.id,true,hour);}
            else if c.b==r.code&&c.a!=e.profile.code&&!self.calls.iter().any(|v|v.campaign==c.id&&v.ally==e.profile.code&&v.requester==r.code){if self.request(&r.code,&e.profile.code,&c.a,c.id,true,hour).is_ok(){let last=self.calls.last_mut().unwrap();last.status="awaiting_player".into();last.response_hour=hour+168;notes.push(format!("{} appelle notre pays aux armes contre {}. Acceptez ou refusez depuis Diplomatie → Alliances.",r.name,c.a));}}
        }
            for pact in n.world.pairs.iter().filter(|p|p.alliance&&!p.sanctions&&(p.a==c.b||p.b==c.b)){
                let ally=if pact.a==c.b{&pact.b}else{&pact.a};
                if ally!=&c.a&&ally!=&e.profile.code&&country_exists(n,ally){let _=self.request(&c.b,ally,&c.a,c.id,true,hour);}
            }
        }
        for i in 0..self.calls.len(){let call=self.calls[i].clone();let primary_active=n.operations.campaigns.iter().any(|c|c.id==call.campaign&&c.active);
            if !primary_active&&["pending","awaiting_player","accepted"].contains(&call.status.as_str()){
                self.calls[i].status="ended".into();self.calls[i].reason="La guerre principale est terminée".into();
                if let Some(id)=call.support_campaign{
                    let other_support=self.calls.iter().any(|v|v.id!=call.id&&v.status=="accepted"&&v.support_campaign==Some(id)&&n.operations.campaigns.iter().any(|c|c.id==v.campaign&&c.active));
                    if !other_support{if let Some(c)=n.operations.campaigns.iter_mut().find(|c|c.id==id&&c.source=="alliance"&&c.active){c.active=false;c.status="peace".into();c.ended_hour=Some(hour);let ids=c.occupied.clone();for control in &mut n.controls{if control.occupied&&ids.contains(&control.region_id)&&(control.owner==call.ally||control.owner==call.enemy){control.owner=control.original.clone();control.occupied=false;}}
                        for city in &mut n.operations.cities{if (city.country==call.enemy&&city.controller()==call.ally)||(city.country==call.ally&&city.controller()==call.enemy){city.controlled_by=None;city.occupied_since=None;}}
                        for m in &mut n.operations.missions{if m.status=="pending"&&((m.actor==call.ally&&m.target_country==call.enemy)||(m.actor==call.enemy&&m.target_country==call.ally)){m.status="cancelled".into();}}
                        for group in n.operations.groups.iter_mut().filter(|g|g.country==call.ally&&g.status!="destroyed"){group.attack_target=None;group.ai_plan=None;group.automatic=true;if let Some(base)=n.operations.bases.iter().find(|b|b.id==group.base_id&&b.country==group.country&&b.health>0.).or_else(||n.operations.bases.iter().find(|b|b.country==group.country&&b.health>0.)){group.base_id=base.id;group.destination=Some(base.position);group.destination_region=Some(base.region_id);group.status="moving".into();}else{group.destination=None;group.destination_region=None;group.status="ready".into();}}
                        let result=format!("{} termine son intervention après la paix de {}. Les forces repartent vers leurs bases.",call.ally,call.requester);
                        if call.requester==e.profile.code||call.ally==e.profile.code{notes.push(result);}else{n.world.record(hour,&call.ally,Some(&call.enemy),"peace",result);}
                    }}
                }
                continue;
            }
            if ["pending","awaiting_player"].contains(&call.status.as_str())&&(!country_exists(n,&call.requester)||!country_exists(n,&call.ally)){self.calls[i].status="cancelled".into();self.calls[i].reason="Un pays de l’appel a été entièrement annexé".into();continue;}
            if call.status=="accepted"&&call.support_campaign.is_some_and(|id|!n.operations.campaigns.iter().any(|c|c.id==id&&c.active)){self.calls[i].status="ended".into();self.calls[i].reason="L’allié a signé une paix séparée".into();continue;}
            let pact=if call.requester==e.profile.code{n.relations.iter().any(|r|r.code==call.ally&&r.alliance&&!r.sanctions)}else{n.world.pairs.iter().any(|p|p.alliance&&!p.sanctions&&((p.a==call.requester&&p.b==call.ally)||(p.b==call.requester&&p.a==call.ally)))};
            if call.status=="pending"&&!pact{self.calls[i].status="cancelled".into();self.calls[i].reason="Le pacte n’est plus en vigueur".into();continue;}
            if call.status=="awaiting_player"&&hour>=call.response_hour{self.calls[i].status="expired".into();self.calls[i].reason="Aucune réponse dans les sept jours".into();if let Some(r)=n.relations.iter_mut().find(|r|r.code==call.requester){r.trust=(r.trust-10.).max(-100.);}notes.push(format!("L’appel aux armes de {} est resté sans réponse : confiance −10.",call.requester));}
            if call.status!="pending"||hour<call.response_hour{continue;}
            let trust=if call.requester==e.profile.code{n.relations.iter().find(|r|r.code==call.ally).map(|r|r.score()).unwrap_or(-100.)}else{n.world.pairs.iter().find(|p|(p.a==call.requester&&p.b==call.ally)||(p.b==call.requester&&p.a==call.ally)).map(|p|p.trust).unwrap_or(-100.)};
            let allowed=pact&&trust>=(if call.defensive{0.}else{30.})&&!n.operations.fighting(&call.ally,&call.requester)&&!n.operations.allied(&call.ally,&call.enemy,n,e);
            if allowed{if let Err(reason)=self.join(n,e,i,hour){self.calls[i].status="refused".into();self.calls[i].reason=reason.into();}}else{self.calls[i].status="refused".into();self.calls[i].reason="Relations insuffisantes ou engagements incompatibles".into();}
            let result=format!("Appel aux armes de {} à {} : {}. {}.",call.requester,call.ally,self.calls[i].status,self.calls[i].reason);
            if call.requester==e.profile.code||call.ally==e.profile.code{notes.push(result);}else{n.world.record(hour,&call.ally,Some(&call.enemy),"intervention",result);}
        }notes
    }
    pub fn valid(&self)->bool{self.calls.len()<=100}
}
impl Nation{pub fn refresh_alliances(&mut self,e:&mut Economy,hour:u64,dt:f64){let mut state=std::mem::take(&mut self.alliances);let notes=state.tick(self,e,hour,dt);self.alliances=state;for note in notes{self.log(hour,"alliance",note);}}}
