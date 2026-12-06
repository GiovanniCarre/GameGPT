//! Saved, player-led conversations; time alone never completes an interview.
use crate::{clock::Country,economy::Economy,nation::Nation};
use serde::{Deserialize,Serialize};

#[derive(Clone,Serialize,Deserialize)]
pub struct DialogueLine { pub speaker:String,pub text:String,pub hour:u64 }

impl Nation {
    pub(crate) fn meeting_territory(&mut self,id:u64,region_id:u32,kind:&str,amount:f64,e:&mut Economy,country:&Country,regions:&[crate::nation::Region],hour:u64)->Result<(),&'static str>{
        let index=self.meetings.iter().position(|m|m.id==id&&m.kind=="country"&&m.status=="in_progress").ok_or("Ouvrez un entretien avec le dirigeant étranger avant de proposer une cession.")?;
        let meeting=self.meetings[index].clone();if meeting.discussed.iter().any(|s|s=="territory"){return Err("Une proposition territoriale a déjà été discutée pendant cet entretien.");}if meeting.discussed.len()>=3{return Err("Trois sujets ont déjà été abordés. Demandez un nouvel entretien.");}
        let region=regions.iter().find(|r|r.id==region_id).ok_or("Province inconnue.")?;let name=region.label();let target=meeting.target;
        let relation=self.relations.iter().find(|r|r.code==target).ok_or("Interlocuteur inconnu.")?;let previous=relation.meeting_until;let guest=crate::leaders::leader(&target,&relation.continent)["name"].as_str().unwrap_or("Dirigeant").to_owned();
        self.relations.iter_mut().find(|r|r.code==target).unwrap().meeting_until=hour+720;
        let result=self.act(crate::nation::Action::Territory{target:target.clone(),region_id,kind:kind.into(),amount},e,country,regions,hour);
        if let Err(reason)=result{self.relations.iter_mut().find(|r|r.code==target).unwrap().meeting_until=previous;return Err(reason);}
        let player=crate::head_of_state(country,Some(self))["name"].as_str().unwrap_or("Présidence").to_owned();let m=&mut self.meetings[index];m.discussed.push("territory".into());
        m.dialogue.push(DialogueLine{speaker:player,text:format!("Je propose {} de {name} pour {amount:.1} millions {}.",if kind=="buy"{"l’acquisition"}else{"la cession"},e.profile.currency),hour});
        m.dialogue.push(DialogueLine{speaker:guest,text:"Je transmets cette proposition à mon gouvernement. Notre décision arrivera dans 72 heures ; aucune frontière ni somme ne change avant notre acceptation.".into(),hour});Ok(())
    }
    pub(crate) fn meeting_decision(&mut self,id:u64,choice:&str,delay:Option<u64>,e:&mut Economy,country:&Country,hour:u64)->Result<(),&'static str> {
        let index=self.meetings.iter().position(|m|m.id==id).ok_or("Rendez-vous introuvable.")?;
        let m=self.meetings[index].clone();
        if ["cancelled","refused","completed"].contains(&m.status.as_str()){return Err("Cet entretien est terminé. Demandez un nouveau rendez-vous.");}
        if choice=="cancel" {self.meetings[index].status="cancelled".into();self.close_meeting_notification(id,hour);return Ok(());}
        if choice=="reschedule" {
            if m.status=="in_progress" {return Err("Terminez la conversation avant de demander un nouvel entretien.");}
            let d=delay.ok_or("Choisissez une nouvelle échéance.")?;
            if ![24,72,168,336].contains(&d) {return Err("Échéance invalide.");}
            let meeting=&mut self.meetings[index];meeting.hour=hour+d;meeting.response_hour=hour+12;meeting.status="requested".into();
            self.close_meeting_notification(id,hour);self.presidency.signals.retain(|s|s.topic!=format!("meeting-{id}"));return Ok(());
        }
        let (name,score)=if m.kind=="party" {
            let p=self.parties.iter().find(|p|p.id==m.target).ok_or("Groupe politique introuvable.")?;(p.leader.clone(),p.relation)
        }else{
            let r=self.relations.iter().find(|r|r.code==m.target).ok_or("Pays introuvable.")?;
            if self.wars.iter().any(|w|w.active&&w.target==m.target)||self.operations.fighting(&country.code,&m.target) {return Err("Le conflit a interrompu ce rendez-vous. Négociez d’abord un cessez-le-feu.");}
            (crate::leaders::leader(&r.code,&r.continent)["name"].as_str().unwrap_or("Dirigeant").to_owned(),r.score())
        };
        let player=crate::head_of_state(country,Some(self))["name"].as_str().unwrap_or("Présidence").to_owned();
        if choice=="begin" {
            // Les rendez-vous en attente des anciennes sauvegardes peuvent commencer tout de suite.
            if !["requested","accepted","postponed","ready"].contains(&m.status.as_str()) {return Err("Cet entretien ne peut pas commencer.");}
            let welcome=if m.kind=="party"{"Notre groupe attend des engagements sur son programme. Parlons de vos prochaines réformes et des conditions d’un soutien parlementaire."}else{match (id+hour/24)%3 {0=>"Merci de me recevoir. Parlons de nos priorités et voyons ce que nous pouvons construire ensemble.",1=>"J’ai étudié votre demande. Mon pays attend des engagements concrets ; je suis prêt à vous écouter.",_=>"Nous avons des intérêts communs et des désaccords. Profitons de cet entretien pour avancer."}};
            let meeting=&mut self.meetings[index];meeting.status="in_progress".into();meeting.dialogue.push(DialogueLine{speaker:name,text:format!("{welcome} Vous souhaitez discuter de : {}.",m.subject),hour});self.close_meeting_notification(id,hour);return Ok(());
        }
        if m.status!="in_progress" {return Err("Recevez d’abord votre interlocuteur.");}
        if choice=="finish" {
            let meeting=&mut self.meetings[index];meeting.status="completed".into();meeting.dialogue.push(DialogueLine{speaker:name,text:"Notre entretien est clos. Nos équipes conserveront les engagements pris et prépareront la suite.".into(),hour});
            if m.kind=="country" {if let Some(r)=self.relations.iter_mut().find(|r|r.code==m.target){r.meeting_until=hour+720;}}
            self.log(hour,"diplomacy",format!("Entretien avec {} achevé : {} sujet(s) discuté(s).",m.target,m.discussed.len()));return Ok(());
        }
        if !["listen","trade","security","climate","migration","support"].contains(&choice){return Err("Sujet de conversation inconnu.");}
        if m.discussed.iter().any(|t|t==choice){return Err("Ce sujet a déjà été discuté pendant cet entretien.");}
        if m.discussed.len()>=3{return Err("Trois sujets ont été discutés. Concluez cet entretien avant d’en demander un autre.");}
        if m.kind=="party"&&!["listen","support","climate"].contains(&choice){return Err("Choisissez un sujet de politique intérieure.");}
        if m.kind=="country"&&choice=="support"{return Err("Cette discussion est réservée aux groupes parlementaires.");}
        let question=match choice {"listen"=>"Quelles sont vos priorités et vos inquiétudes ?","trade"=>"Je propose un accord commercial : ouvrons nos échanges.","security"=>"Nous souhaitons conclure un pacte de défense.","climate"=>"Travaillons ensemble sur l’énergie et la transition.","migration"=>"Organisons ensemble la mobilité et la coopération migratoire.",_=>"Quels engagements permettraient de soutenir notre gouvernement ?"};
        let answer=if m.kind=="party" {
            let p=self.parties.iter_mut().find(|p|p.id==m.target).ok_or("Groupe introuvable.")?;
            let increase=match choice {"support"=>15.,"listen"=>8.,_=>6.};p.relation=(p.relation+increase).min(100.);
            format!("Notre priorité reste : {}. Cet échange améliore nos relations de {increase:.0} points. {}",p.line,if choice=="support"&&p.relation>=15.{"Nous acceptons de négocier une coalition depuis le Parlement. Le soutien dépendra aussi du contenu de vos textes."}else if choice=="support"{"Nos désaccords restent importants : cette ouverture ne suffit pas encore pour entrer dans votre coalition."}else{"Nous examinerons vos prochains arbitrages budgétaires."})
        }else{
            let strategy=self.world.governments.iter().find(|g|g.code==m.target).map(|g|g.strategy.as_str()).unwrap_or("trade");
            let r=self.relations.iter_mut().find(|r|r.code==m.target).ok_or("Pays introuvable.")?;
            match choice {
                "trade" if r.trade_agreement=>"Nous avons déjà un accord commercial. Veillons à sa mise en œuvre.".into(),
                "security" if r.alliance=>"Notre pacte de défense est déjà signé. Gardons nos forces coordonnées.".into(),
                "trade"|"security" if r.sanctions||score<(if choice=="security"{15.}else{0.})=>{r.trust=(r.trust-2.).max(-100.);"Je ne peux pas signer dans ces conditions. Levons nos différends et reconstruisons la confiance avant de nous engager.".into()},
                "trade"=>{r.trade_agreement=true;r.trade=(r.trade+25.).min(100.);r.trust=(r.trust+5.).min(100.);"J’accepte. L’accord commercial est signé : nos échanges et la croissance bénéficieront progressivement de cette ouverture.".into()},
                "security"=>{r.alliance=true;r.security=(r.security+35.).min(100.);r.trust=(r.trust+5.).min(100.);"Nous signons le pacte de défense. Cet engagement renforce notre coopération de sécurité.".into()},
                "climate"=>{let cost=e.gdp()*0.00005;e.transfer(cost);r.trust=(r.trust+5.).min(100.);r.trade=(r.trade+3.).min(100.);format!("Nos équipes lanceront une coopération énergétique. Votre contribution de {cost:.1} millions {} est comptabilisée ; confiance +5, échanges +3.",e.profile.currency)},
                "migration"=>{r.trust=(r.trust+4.).min(100.);r.security=(r.security+4.).min(100.);"Nous renforçons la coordination consulaire et la sécurité de nos échanges : confiance +4, coopération de sécurité +4. Les quotas nationaux restent à votre décision.".into()},
                _=>{r.trust=(r.trust+8.).min(100.);let priority=if r.debt/r.gdp>1.3{"Le poids de la dette limite notre marge de manœuvre : nous devons négocier des projets abordables."}else{match strategy{"military"=>"La sécurité de notre territoire et la disponibilité de nos forces sont mes priorités.","social"=>"L’emploi, les hôpitaux et l’accès aux services publics sont au cœur de notre programme.","energy"=>"Nous voulons sécuriser l’électricité, développer nos réseaux et moderniser notre industrie.","fiscal"=>"Nous cherchons à maîtriser le déficit sans compromettre l’investissement.",_=>"Notre pays souhaite diversifier ses partenaires et ouvrir de nouveaux débouchés commerciaux."}};format!("{priority} Notre croissance est de {:.1} %, notre dette de {:.1} % du PIB. {} Confiance +8.",r.growth,r.debt/r.gdp*100.,if r.unemployment>10.{"Le chômage pèse fortement sur nos choix."}else if r.inflation>6.{"L’inflation fragilise le pouvoir d’achat et les entreprises."}else if r.growth<0.{"La récession nous impose de choisir les projets qui peuvent relancer l’activité."}else{"Nous pouvons envisager des projets communs."})}
            }
        };
        let meeting=&mut self.meetings[index];meeting.discussed.push(choice.into());
        meeting.dialogue.push(DialogueLine{speaker:player,text:question.into(),hour});meeting.dialogue.push(DialogueLine{speaker:name,text:answer,hour});Ok(())
    }

    fn close_meeting_notification(&mut self,id:u64,hour:u64){
        for message in self.presidency.inbox.iter_mut().filter(|m|m.topic==format!("meeting-{id}")&&["unread","waiting"].contains(&m.status.as_str())){message.status="read".into();message.followup_hour=None;message.response_hour=Some(hour);message.response=Some("acknowledge".into());}
    }

    // One explicit scenario migration, never repeated after an election or lost confidence.
    pub fn apply_france_majority(&mut self,code:&str,hour:u64)->bool {
        if code!="FRA"||self.france_majority_applied{return false;}
        self.france_majority_applied=true;
        let total=self.parties.iter().map(|p|p.seats).sum::<u32>();let mut assigned=0;
        for (index,p) in self.parties.iter_mut().enumerate(){p.seats=if index==3{total-assigned}else{total*[55,22,15,8][index]/100};assigned+=p.seats;if p.id=="civic"{p.coalition=true;p.relation=p.relation.max(50.);}}
        if !self.institutions.ended()&&!self.institutions.motions.iter().any(|m|m.status=="pending")&&!self.institutions.elections.iter().any(|v|v.status=="campaign"){self.institutions.government="active".into();self.institutions.prime_minister_party="civic".into();}
        self.log(hour,"scenario","Scénario français : majorité absolue de 55 % pour l’Alliance civique. Les scrutins à venir peuvent changer cette majorité.");true
    }
}

