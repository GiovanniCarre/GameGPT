use crate::{operations::{Operations,Treaty},nation::Nation,economy::Economy};
// Scenario exchange rate, shared with the European accounts; no online price feed.
fn exchange(amount:f64,from:&str,to:&str)->f64{if from==to{amount}else if from=="EUR"{amount*1.1}else{amount/1.1}}
fn national_amount(n:&Nation,e:&Economy,code:&str,amount:f64)->f64{let currency=n.relations.iter().find(|r|r.code==code).map(|r|r.currency.as_str()).unwrap_or(e.profile.currency.as_str());exchange(amount,&e.profile.currency,currency)}
/// Réparations exigibles d'un vaincu, reddition comprise : 10 % de son PIB au plus.
const MAX_REPARATIONS:f64=0.10;
/// Trésor national saisi quand un pays est entièrement annexé : part de son PIB versée au vainqueur.
const PLUNDER_SHARE:f64=0.10;
impl Operations{
    pub(crate) fn settle_complete_occupations(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        let campaigns:Vec<_>=self.campaigns.iter().filter(|c|c.active).cloned().collect();
        if campaigns.is_empty(){return;}
        for campaign in campaigns{
            if !self.campaigns.iter().any(|c|c.id==campaign.id&&c.active){continue;}
            let controls:std::collections::HashMap<u32,(String,String,bool)>=n.controls.iter().map(|c|(c.region_id,(c.original.clone(),c.owner.clone(),c.occupied))).collect();
            let mut outcome=None;
            for (winner,loser) in [(&campaign.a,&campaign.b),(&campaign.b,&campaign.a)]{
                let regions:Vec<u32>=self.region_weights.iter().filter(|region|{
                    controls.get(&region.region_id).map(|c|c.0.as_str()).unwrap_or(region.country.as_str())==loser
                }).map(|region|region.region_id).collect();
                if !regions.is_empty()&&regions.iter().all(|id|controls.get(id).is_some_and(|control|control.0==*loser&&control.1==*winner&&control.2)){
                    outcome=Some((winner.clone(),loser.clone(),regions));break;
                }
            }
            let Some((winner,loser,regions))=outcome else{continue;};
            if self.treaties.len()>=80{
                if let Some(i)=self.treaties.iter().position(|t|!["pending","awaiting_player"].contains(&t.status.as_str())||((t.a==campaign.a&&t.b==campaign.b)||(t.a==campaign.b&&t.b==campaign.a))){self.treaties.remove(i);}else{continue;}
            }
            if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==campaign.id){c.capitulated=Some(loser.clone());}
            let claims=self.claims_for(n,&loser,&regions);
            let id=self.id();
            let mut treaty=Treaty{id,result:None,a:campaign.a.clone(),b:campaign.b.clone(),proposer:winner.clone(),terms:"annex".into(),region_ids:regions,claims,amount:0.,army_limit:None,restriction_until:None,proposed_hour:hour,answer_hour:hour,status:"accepted".into(),reason:format!("{loser} capitule après l’occupation complète de son territoire. Les provinces occupées sont annexées immédiatement.")};
            treaty.result=Some(self.apply_treaty(n,e,&treaty,hour));
            self.report(hour,Some(campaign.id),&winner,treaty.reason.clone());
            self.treaties.push(treaty);
        }
    }
    pub(crate) fn transfer_ceded_region(&mut self,n:&mut Nation,e:&mut Economy,region_id:u32,seller:&str,buyer:&str,hour:u64){
        let previous_population=n.demography.population;let previous_real_gdp=e.real_gdp;
        let weight=self.region_weights.iter().find(|r|r.region_id==region_id).map(|r|r.weight).unwrap_or(0.);
        let total=self.region_weights.iter().filter(|r|r.region_id==region_id||n.controls.iter().find(|c|c.region_id==r.region_id).map(|c|c.owner.as_str()).unwrap_or(&r.country)==seller).map(|r|r.weight).sum::<f64>().max(1.);let share=(weight/total).clamp(0.,1.);
        let (population,gdp,spending,currency)=if seller==e.profile.code{(n.demography.population,e.gdp(),e.accounts(&e.policy).primary,e.profile.currency.clone())}else{n.relations.iter().find(|r|r.code==seller).map(|r|(r.population,r.gdp,r.gdp*r.spending_ratio/100.,r.currency.clone())).unwrap_or((1.,1.,0.,e.profile.currency.clone()))};
        let people=(population*share).min((population-1.).max(0.));let output=(gdp*share).min((gdp-1.).max(0.));
        if seller==e.profile.code{n.demography.population-=people;e.real_gdp=(e.real_gdp-output/e.price_index).max(1.);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==seller){r.population-=people;r.gdp-=output;}
        if buyer==e.profile.code{n.demography.population+=people;e.real_gdp+=exchange(output,&currency,&e.profile.currency)/e.price_index;self.annexed_spending+=exchange(spending*share,&currency,&e.profile.currency);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==buyer){r.population+=people;r.gdp+=exchange(output,&currency,&r.currency);}
        if buyer==e.profile.code{
            let capacity=n.integrate_annexed_electricity(e,previous_population,previous_real_gdp);
            if capacity>0.{self.report(hour,None,buyer,format!("Réseau intégré aux territoires acquis : capacité correspondant à {:.1} GW moyens disponibles après pertes, soit 90 % des besoins supplémentaires estimés.",capacity));}
        }
        self.mapped_countries.remove(buyer);self.mapped_countries.remove(seller);if let Some(c)=n.controls.iter_mut().find(|c|c.region_id==region_id){c.original=buyer.into();}for f in self.factories.iter_mut().filter(|f|f.region_id==region_id){f.country=buyer.into();}
        for b in &mut self.bases{if b.region_id==region_id&&b.country==seller{b.country=buyer.into();}}for c in &mut self.cities{if c.region_id==region_id{c.country=buyer.into();c.controlled_by=None;c.occupied_since=None;}}
        let evacuate:Vec<u64>=self.groups.iter().filter(|g|g.country==seller&&self.bases.iter().any(|b|b.id==g.base_id&&b.region_id==region_id)).map(|g|g.id).collect();
        for g in self.groups.iter_mut().filter(|g|evacuate.contains(&g.id)){
            if let Some(b)=self.bases.iter().find(|b|b.country==seller&&b.health>0.){g.base_id=b.id;g.destination=Some(b.position);g.destination_region=Some(b.region_id);g.automatic=true;g.attack_target=None;g.status="moving".into();}else{g.personnel=0.;g.equipment=0.;g.status="destroyed".into();g.destination=None;g.attack_target=None;}
        }
        for country in [seller,buyer]{let population=if country==e.profile.code{n.demography.population}else{n.relations.iter().find(|r|r.code==country).map(|r|r.population).unwrap_or(1.)};if country==e.profile.code{n.military.reserves=n.military.reserves.min(population*0.03);}let cap=(population*(if country==e.profile.code{0.10}else{0.03})-if country==e.profile.code{n.military.reserves}else{0.}).max(0.);let current=self.personnel(country);if current>cap{let ratio=cap/current;for g in self.groups.iter_mut().filter(|g|g.country==country&&g.status!="destroyed"){g.personnel*=ratio;g.nominal=g.nominal.min(g.personnel);}}}
        self.report(hour,None,&e.profile.code,format!("Cession régionale {seller} → {buyer} : {:.0} habitants, {:.1} millions de PIB transférés. La dette reste au pays d’origine. Les parts régionales sont estimées à partir de l’atlas ; les garnisons du vendeur évacuent le territoire.",people,output));
    }

    pub(crate) fn restore_annexed_controls(&mut self,n:&mut Nation)->bool{
        let before=n.controls.len();
        for t in self.treaties.iter().rev().filter(|t|t.status=="accepted"&&t.terms=="annex"){
            for id in &t.region_ids{
                if n.controls.iter().any(|c|c.region_id==*id){continue;}
                if let Some(region)=self.region_weights.iter().find(|r|r.region_id==*id){n.controls.push(crate::nation::Control{region_id:*id,name:region.name.clone(),original:t.proposer.clone(),owner:t.proposer.clone(),occupied:false});}
            }
        }
        for control in n.controls.iter_mut().filter(|c|!c.occupied){control.original=control.owner.clone();for city in self.cities.iter_mut().filter(|v|v.region_id==control.region_id){city.country=control.owner.clone();if city.controlled_by.as_deref()==Some(control.owner.as_str()){city.controlled_by=None;}}for f in self.factories.iter_mut().filter(|f|f.region_id==control.region_id){f.country=control.owner.clone();}}n.controls.len()!=before
    }
    pub(crate) fn reply_treaty(&mut self,n:&mut Nation,e:&mut Economy,id:u64,accept:bool,hour:u64)->Result<String,&'static str>{
        let i=self.treaties.iter().position(|t|t.id==id&&t.status=="awaiting_player"&&t.proposer!=e.profile.code&&(t.a==e.profile.code||t.b==e.profile.code)).ok_or("Cette proposition ne vous attend plus.")?;
        self.treaties[i].status=if accept{"accepted"}else{"refused"}.into();
        self.treaties[i].reason=if accept{"La présidence a accepté les conditions ; fin des combats."}else{"La présidence demande d’autres conditions. Proposez un nouveau traité."}.into();
        let t=self.treaties[i].clone();let result=if accept{self.apply_treaty(n,e,&t,hour)}else{self.peace_result(&t,n,e,hour,Some(self.peace_population(&t,n,e)))};self.treaties[i].result=Some(result);
        Ok(if accept{"Traité accepté et appliqué."}else{"Proposition refusée ; vous pouvez envoyer vos propres conditions."}.into())
    }
    pub(crate) fn incoming_peace(&mut self,n:&Nation,e:&Economy,c:&crate::operations::Campaign,hour:u64){
        if c.a!=e.profile.code&&c.b!=e.profile.code{return;}
        let proposer=if c.a==e.profile.code{c.b.clone()}else{c.a.clone()};let lost=c.capitulated.as_deref()==Some(e.profile.code.as_str());
        if lost{if let Some(i)=self.treaties.iter().position(|t|t.status=="awaiting_player"&&t.proposer==proposer&&((t.a==c.a&&t.b==c.b)||(t.a==c.b&&t.b==c.a))&&t.army_limit.is_none()){
            let regions=self.border_claims(n,&proposer,&e.profile.code);let claims=self.claims_for(n,&e.profile.code,&regions);let limit=(self.personnel(&e.profile.code)*0.5).max(100.);
            let t=&mut self.treaties[i];t.terms=if regions.is_empty(){"reparations"}else{"annex"}.into();t.amount=e.gdp()*if regions.is_empty(){0.03}else{0.015};t.region_ids=regions;t.claims=claims;t.army_limit=Some(limit);t.restriction_until=Some(hour+17520);t.reason="Conditions précisées : frontières occupées, indemnité et limitation militaire pendant deux ans.".into();return;
        }}
        if self.treaties.iter().any(|t|((t.a==c.a&&t.b==c.b)||(t.a==c.b&&t.b==c.a))&&(["pending","awaiting_player"].contains(&t.status.as_str())||hour.saturating_sub(t.proposed_hour)<168)){return;}
        let regions=if lost{self.border_claims(n,&proposer,&e.profile.code)}else{vec![]};let claims=self.claims_for(n,&e.profile.code,&regions);
        if self.treaties.len()>=80{if let Some(i)=self.treaties.iter().position(|t|!["pending","awaiting_player"].contains(&t.status.as_str())){self.treaties.remove(i);}else{return;}}
        let id=self.id();let amount=if lost{e.gdp()*if regions.is_empty(){0.03}else{0.015}}else{0.};let army_limit=if lost{Some((self.personnel(&e.profile.code)*0.5).max(100.))}else{None};
        self.treaties.push(Treaty{id,result:None,a:c.a.clone(),b:c.b.clone(),proposer,terms:if !regions.is_empty(){"annex"}else if lost{"reparations"}else{"ceasefire"}.into(),region_ids:regions,claims,amount,army_limit,restriction_until:army_limit.map(|_|hour+17520),proposed_hour:hour,answer_hour:hour,status:"awaiting_player".into(),reason:if lost{"L’adversaire demande des provinces frontalières occupées lorsqu’elles existent, une indemnité et deux ans de restrictions militaires. Aucune île lointaine n’est choisie par défaut."}else{"L’adversaire propose l’arrêt des combats sans transfert de territoire ; vous pouvez négocier vos conditions."}.into()});
    }
    pub(crate) fn propose_peace(&mut self,n:&Nation,e:&Economy,target:&str,terms:&str,region_ids:Vec<u32>,claims:Vec<crate::operations::Claim>,amount:f64,hour:u64)->Result<String,&'static str>{
        let code=&e.profile.code;
        let c=self.campaigns.iter().find(|c|c.active&&((c.a==*code&&c.b==target)||(c.b==*code&&c.a==target))).ok_or("Aucune guerre active avec ce pays.")?;
        if !["ceasefire","annex","cede","vassal","reparations","demilitarize"].contains(&terms)||!amount.is_finite()||region_ids.len()>600{return Err("Conditions de paix invalides.");}
        let proposer_pays=(terms=="cede")==(amount>0.);
        let (payer,payer_gdp)=if proposer_pays{(code.as_str(),e.gdp())}else{(target,n.relations.iter().find(|r|r.code==target).map(|r|r.gdp).ok_or("PIB du pays adverse indisponible.")?)};
        if national_amount(n,e,payer,amount.abs())>payer_gdp*(if proposer_pays{0.5}else{MAX_REPARATIONS}){return Err(if proposer_pays{"Indemnité maximale : 50 % du PIB du pays qui la verse."}else{"Réparations maximales : 10 % du PIB du pays vaincu, même après sa reddition."});}
        if ["annex","cede"].contains(&terms)&&(region_ids.is_empty()||claims.len()!=region_ids.len()||region_ids.iter().collect::<std::collections::BTreeSet<_>>().len()!=region_ids.len()){return Err("Sélectionnez des provinces distinctes présentes dans l’atlas local.");}
        if terms=="reparations"&&amount<=0.{return Err("Indiquez une indemnité positive.");}
        if self.treaties.iter().any(|t|t.status=="pending"&&((t.a==*code&&t.b==target)||(t.b==*code&&t.a==target))){return Err("Une proposition de paix attend déjà sa réponse.");}
        let a=c.a.clone();let b=c.b.clone();if self.treaties.len()>=80{if let Some(i)=self.treaties.iter().position(|t|t.status!="pending"){self.treaties.remove(i);}else{return Err("Trop de propositions de paix en cours.");}}
        let id=self.id();self.treaties.push(Treaty{id,result:None,army_limit:None,restriction_until:None,a,b,proposer:code.clone(),terms:terms.into(),region_ids,claims,amount,proposed_hour:hour,answer_hour:hour+24,status:"pending".into(),reason:"Délégation envoyée ; réponse dans vingt-quatre heures.".into()});if terms=="demilitarize"{let limit=(self.personnel(target)*0.5).max(100.);if let Some(t)=self.treaties.last_mut(){t.army_limit=Some(limit);t.restriction_until=Some(hour+17520);}}let _=n;Ok("Conditions de paix transmises. La réponse dépend du rapport de forces, des territoires occupés et d’une éventuelle capitulation.".into())
    }
    pub(crate) fn surrender(&mut self,n:&mut Nation,e:&mut Economy,target:&str,hour:u64)->Result<String,&'static str>{
        let code=e.profile.code.clone();if !self.fighting(&code,target){return Err("Aucune guerre active avec ce pays.");}
        let c=self.campaigns.iter().find(|c|c.active&&((c.a==code&&c.b==target)||(c.b==code&&c.a==target))).unwrap().clone();
        let id=self.id();let mut treaty=Treaty{id,result:None,army_limit:None,restriction_until:None,a:c.a,b:c.b,proposer:target.into(),terms:"reparations".into(),region_ids:vec![],claims:vec![],amount:e.gdp()*0.03,proposed_hour:hour,answer_hour:hour,status:"accepted".into(),reason:"Votre reddition met fin à la guerre ; indemnité de 3 % de votre PIB.".into()};
        treaty.result=Some(self.apply_treaty(n,e,&treaty,hour));if self.treaties.len()>=80{self.treaties.remove(0);}self.treaties.push(treaty);n.popularity=(n.popularity-8.).max(0.);Ok("Reddition enregistrée : combats arrêtés, occupation restituée et indemnité comptabilisée. Votre mandat continue.".into())
    }
    /// Cessez-le-feu imposé par une résolution de sommet entre deux pays tiers.
    pub(crate) fn summit_ceasefire(&mut self,n:&mut Nation,e:&mut Economy,a:&str,b:&str,hour:u64){
        if !self.fighting(a,b){return;}
        let id=self.id();
        let mut t=Treaty{id,result:None,army_limit:None,restriction_until:None,a:a.into(),b:b.into(),proposer:a.into(),terms:"ceasefire".into(),region_ids:vec![],claims:vec![],amount:0.,proposed_hour:hour,answer_hour:hour,status:"accepted".into(),reason:"Cessez-le-feu imposé par une résolution adoptée en sommet international.".into()};
        t.result=Some(self.apply_treaty(n,e,&t,hour));
        n.world.record(hour,a,Some(b),"peace",format!("{a} et {b} acceptent le cessez-le-feu voté au sommet international."));
        // Même plafond que les autres traités : le plus ancien traité réglé laisse sa place.
        while self.treaties.len()>=80{let Some(i)=self.treaties.iter().position(|t|!["pending","awaiting_player"].contains(&t.status.as_str()))else{break};self.treaties.remove(i);}
        self.treaties.push(t);
    }
    fn apply_treaty(&mut self,n:&mut Nation,e:&mut Economy,t:&Treaty,hour:u64)->crate::war_reports::PeaceResult{
        let population_before=self.peace_population(t,n,e);
        let player_campaign=if t.a==e.profile.code||t.b==e.profile.code{
            self.campaigns.iter().find(|c|c.active&&((c.a==t.a&&c.b==t.b)||(c.a==t.b&&c.b==t.a))).cloned()
        }else{None};
        let peace_relief=player_campaign.as_ref().map(|c|{
            let opponent=if c.a==e.profile.code{&c.b}else{&c.a};
            let losses=if c.a==e.profile.code{c.losses_a}else{c.losses_b};
            let duration=(hour.saturating_sub(c.started_hour) as f64/720.).min(2.);
            let hardship=(losses/n.demography.population.max(1.)*1000.).min(2.);
            n.opponent_war_weight(e,opponent)*(2.+duration+hardship)
        }).unwrap_or(0.);
        self.mapped_countries.remove(&t.a);self.mapped_countries.remove(&t.b);
        // Freeze the military balance before territorial transfers and demobilization.
        let final_a=self.army_snapshot(&t.a,hour);let final_b=self.army_snapshot(&t.b,hour);
        for c in &mut self.campaigns{if c.active&&((c.a==t.a&&c.b==t.b)||(c.a==t.b&&c.b==t.a)){c.war_data.final_a=Some(if c.a==t.a{final_a.clone()}else{final_b.clone()});c.war_data.final_b=Some(if c.b==t.b{final_b.clone()}else{final_a.clone()});c.war_data.final_cities_a=self.cities.iter().filter(|v|v.country==c.b&&v.controller()==c.a).count();c.war_data.final_cities_b=self.cities.iter().filter(|v|v.country==c.a&&v.controller()==c.b).count();}}
        let other=if t.proposer==t.a{t.b.clone()}else{t.a.clone()};let (winner,loser)=if t.terms=="cede"{(other,t.proposer.clone())}else{(t.proposer.clone(),other)};
        let claims=if t.claims.is_empty(){self.claims_for(n,&loser,&t.region_ids)}else{t.claims.clone()};
        let ids:Vec<u32>=self.campaigns.iter().filter(|c|c.active&&((c.a==t.a&&c.b==t.b)||(c.a==t.b&&c.b==t.a))).flat_map(|c|c.occupied.clone()).collect();
        for control in &mut n.controls{if ["annex","cede"].contains(&t.terms.as_str())&&t.region_ids.contains(&control.region_id){control.owner=winner.clone();control.original=winner.clone();control.occupied=false;}else if ids.contains(&control.region_id)&&control.occupied{control.owner=control.original.clone();control.occupied=false;}}
        if ["annex","cede"].contains(&t.terms.as_str()){
            let previous_population=n.demography.population;let previous_real_gdp=e.real_gdp;
            let share=claims.iter().map(|c|c.share).sum::<f64>().clamp(0.,1.);
            let (population,gdp,spending,currency)=if loser==e.profile.code{(n.demography.population,e.gdp(),e.accounts(&e.policy).primary,e.profile.currency.clone())}else{n.relations.iter().find(|r|r.code==loser).map(|r|(r.population,r.gdp,r.gdp*r.spending_ratio/100.,r.currency.clone())).unwrap_or((1.,1.,0.,e.profile.currency.clone()))};
            let people=(population*share).min((population-1.).max(0.));let output=(gdp*share).min((gdp-1.).max(0.));
            if loser==e.profile.code{n.demography.population-=people;e.real_gdp=(e.real_gdp-output/e.price_index).max(1.);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==loser){r.population-=people;r.gdp-=output;}
            if winner==e.profile.code{n.demography.population+=people;e.real_gdp+=exchange(output,&currency,&e.profile.currency)/e.price_index;self.annexed_spending+=exchange(spending*share,&currency,&e.profile.currency);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==winner){r.population+=people;r.gdp+=exchange(output,&currency,&r.currency);}
            if winner==e.profile.code{
                let capacity=n.integrate_annexed_electricity(e,previous_population,previous_real_gdp);
                if capacity>0.{self.report(hour,None,&winner,format!("Réseau intégré aux territoires annexés : capacité correspondant à {:.1} GW moyens disponibles après pertes, soit 90 % des besoins supplémentaires estimés.",capacity));}
                // Chaque province annexée résiste : garnison exigée et économie bridée pendant cinq ans au plus.
                for claim in &claims{
                    let real=exchange(gdp*claim.share,&currency,&e.profile.currency)/e.price_index;
                    self.start_integration(e,claim.region_id,claim.name.clone(),loser.clone(),population*claim.share,real,hour);
                }
                // Pays entièrement annexé : son trésor national est saisi, 10 % de son PIB versés au vainqueur.
                if share>=0.99{
                    let loot=exchange(gdp*PLUNDER_SHARE,&currency,&e.profile.currency);
                    e.transfer(-loot);
                    self.report(hour,None,&winner,format!("Trésor national de {loser} saisi : {loot:.0} millions {} versés au budget de l’État.",e.profile.currency));
                }
                if !claims.is_empty(){
                    let (tied,held)=(self.resistance_manpower(),self.integrations.iter().map(|v|v.withheld).sum::<f64>()*e.price_index);
                    self.report(hour,None,&winner,format!("Résistance dans les territoires annexés : garnison exigée d’environ {tied:.0} soldats et {held:.1} millions de production perdus par an au départ. Les divisions libres hors armée s’y rendent automatiquement. Bien gardée, la résistance s’éteint en cinq ans au plus ; sans garnison suffisante, elle remonte."));
                }
            }
            for claim in &claims{if !n.controls.iter().any(|c|c.region_id==claim.region_id){n.controls.push(crate::nation::Control{region_id:claim.region_id,name:claim.name.clone(),original:winner.clone(),owner:winner.clone(),occupied:false});}}
            for b in &mut self.bases{if t.region_ids.contains(&b.region_id){b.country=winner.clone();}}
            for city in &mut self.cities{if t.region_ids.contains(&city.region_id){city.country=winner.clone();city.controlled_by=None;city.occupied_since=None;}}
            self.report(hour,None,&winner,format!("Annexion : {:.0} habitants, {:.1} millions de PIB transférés. La dette reste au pays d’origine. Les parts provinciales sont estimées à partir des populations urbaines de l’atlas, avec une pondération rurale ; ce ne sont pas des comptes régionaux officiels.",people,output));
        }
        for city in &mut self.cities{if (city.country==t.a&&city.controller()==t.b)||(city.country==t.b&&city.controller()==t.a){city.controlled_by=None;city.occupied_since=None;}}
        if t.terms=="vassal"{self.vassals.retain(|(v,_)|v!=&loser&&v!=&winner);self.vassals.push((loser.clone(),winner.clone()));}
        if t.amount!=0.{let (payer,recipient)=if t.amount>0.{(&loser,&winner)}else{(&winner,&loser)};let amount=t.amount.abs();let payment=national_amount(n,e,payer,amount);let receipt=national_amount(n,e,recipient,amount);if *payer==e.profile.code{e.transfer(amount);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==*payer){r.debt+=payment;}if *recipient==e.profile.code{e.transfer(-amount);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==*recipient){r.debt=(r.debt-receipt).max(0.);}}
        for factory in &mut self.factories{if ["annex","cede"].contains(&t.terms.as_str())&&t.region_ids.contains(&factory.region_id){factory.country=winner.clone();}}
        if let Some(limit)=t.army_limit{let total=self.personnel(&loser);if total>limit{for g in self.groups.iter_mut().filter(|g|g.country==loser&&g.status!="destroyed"){let ratio=limit/total;g.personnel*=ratio;g.nominal=g.nominal.min(g.personnel);g.equipment*=ratio;}}if loser==e.profile.code{n.military.reserves=n.military.reserves.min((limit-self.personnel(&loser)).max(0.));}}
        for c in &mut self.campaigns{if c.active&&((c.a==t.a&&c.b==t.b)||(c.a==t.b&&c.b==t.a)){c.active=false;c.ended_hour=Some(hour);c.status="peace".into();}}
        let ended:Vec<_>=self.campaigns.iter().filter(|c|!c.active&&c.ended_hour==Some(hour)&&((c.a==t.a&&c.b==t.b)||(c.a==t.b&&c.b==t.a))).map(|c|c.id).collect();for battle in &mut self.battles{if battle.status=="active"&&ended.contains(&battle.campaign){battle.status="ended".into();battle.ended_hour=Some(hour);battle.updated_hour=hour;}}
        for war in &mut n.wars{if war.active&&((t.a==e.profile.code&&war.target==t.b)||(t.b==e.profile.code&&war.target==t.a)){war.active=false;war.status="ceasefire".into();}}
        for war in &mut n.world.wars{if war.active&&((war.attacker==t.a&&war.defender==t.b)||(war.attacker==t.b&&war.defender==t.a)){war.active=false;war.ended_hour=Some(hour);war.status="ceasefire".into();}}
        for m in &mut self.missions{if m.status=="pending"&&((m.actor==t.a&&m.target_country==t.b)||(m.actor==t.b&&m.target_country==t.a)){m.status="cancelled".into();}}
        for other in &mut self.treaties{if other.id!=t.id&&["pending","awaiting_player"].contains(&other.status.as_str())&&((other.a==t.a&&other.b==t.b)||(other.a==t.b&&other.b==t.a)){other.status="cancelled".into();}}
        for g in self.groups.iter_mut().filter(|g|g.country==t.a||g.country==t.b){g.attack_target=None;g.ai_plan=None;if g.status=="destroyed"{continue;}if let Some(base)=self.bases.iter().find(|b|b.id==g.base_id&&b.country==g.country&&b.health>0.).or_else(||self.bases.iter().find(|b|b.country==g.country&&b.health>0.)){g.base_id=base.id;g.destination=Some(base.position);g.destination_region=Some(base.region_id);g.status="moving".into();}else{g.destination=None;g.destination_region=None;g.personnel=0.;g.equipment=0.;g.status="destroyed".into();}}
        for country in [&t.a,&t.b]{let population=if *country==e.profile.code{n.demography.population}else{n.relations.iter().find(|r|&r.code==country).map(|r|r.population).unwrap_or(1.)};if *country==e.profile.code{n.military.reserves=n.military.reserves.min(population*0.03);}let reserves=if *country==e.profile.code{n.military.reserves}else{0.};let available=(population*(if *country==e.profile.code{0.10}else{0.03})-reserves).max(0.);let total=self.personnel(country);if total>available&&total>0.{let ratio=available/total;for group in self.groups.iter_mut().filter(|g|&g.country==country&&g.status!="destroyed"){group.personnel*=ratio;group.nominal=group.nominal.min(group.personnel);if group.personnel<1.{group.status="destroyed".into();group.destination=None;}}self.report(hour,None,country,format!("{:.0} militaires démobilisés après le traité pour adapter les armées à la population restante. Ces personnes restent des habitants ; aucune perte humaine supplémentaire n’est comptée.",total-available));}}
        if peace_relief>0.{
            let other_wars=self.campaigns.iter().any(|c|c.active&&(c.a==e.profile.code||c.b==e.profile.code));
            let relief=peace_relief*if other_wars{0.5}else{1.};
            let before=n.popularity;n.popularity=(n.popularity+relief).clamp(0.,100.);
            self.report(hour,None,&e.profile.code,format!("La fin du conflit apporte un soulagement : popularité +{:.1} point(s). Les conséquences humaines et les autres guerres restent prises en compte.",n.popularity-before));
        }
        self.report(hour,None,&e.profile.code,format!("Traité #{} : {} / {}, {}. {}",t.id,t.a,t.b,t.terms,t.reason));
        self.peace_result(t,n,e,hour,Some(population_before))
    }
    pub(crate) fn tick_treaties(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        let due:Vec<_>=self.treaties.iter().enumerate().filter(|(_,t)|t.status=="pending"&&t.answer_hour<=hour).map(|(i,_)|i).collect();
        for i in due{
            let t=self.treaties[i].clone();let Some(c)=self.campaigns.iter().find(|c|c.active&&((c.a==t.a&&c.b==t.b)||(c.a==t.b&&c.b==t.a))).cloned()else{self.treaties[i].status="cancelled".into();continue;};
            let loser=if t.proposer==t.a{&t.b}else{&t.a};let score=if c.a==t.proposer{c.score}else{-c.score};let capitulated=c.capitulated.as_deref()==Some(loser.as_str());
            let fatigue=self.war_exhaustion(loser,&c,n,e,hour);
            let occupied=t.region_ids.iter().all(|id|c.occupied.contains(id)&&n.controls.iter().any(|control|control.region_id==*id&&control.owner==t.proposer));
            let territorial_share=t.claims.iter().map(|claim|claim.share).sum::<f64>().clamp(0.,1.);
            let defending_power=self.ready_power(loser,n,e,hour);
            let attacking_power=self.ready_power(&t.proposer,n,e,hour);
            // A major territorial demand requires more than a modest score when
            // the defender still has substantial forces and little war fatigue.
            let major_annexation=territorial_share>0.15;
            let major_terms_justified=!major_annexation||fatigue>=60.||score>=75.||(score>=55.&&defending_power<attacking_power*0.5);
            let accepted=match t.terms.as_str(){
                "ceasefire"=>score>=-20.||capitulated||fatigue>=55.||self.bankrupt(loser),
                "annex"=>capitulated||(occupied&&major_terms_justified&&(score>=40.||(score>=20.&&fatigue>=55.))),
                "cede"=>true,
                "vassal"=>capitulated||score>=75.,
                "demilitarize"=>capitulated||score>=55.,
                _=>{let gdp=n.relations.iter().find(|r|r.code==*loser).map(|r|r.gdp).unwrap_or_else(||e.gdp());(capitulated||score>=25.||(score>=10.&&fatigue>=65.))&&national_amount(n,e,loser,t.amount)<=gdp*MAX_REPARATIONS}
            };
            let opponent_pays=t.amount!=0.&&((t.terms=="cede")!=(t.amount>0.));
            let accepted=accepted&&(!opponent_pays||{let gdp=n.relations.iter().find(|r|r.code==*loser).map(|r|r.gdp).unwrap_or_else(||e.gdp());national_amount(n,e,loser,t.amount.abs())<=gdp*MAX_REPARATIONS&&(capitulated||score>=25.||(score>=10.&&fatigue>=65.))});
            self.treaties[i].status=if accepted{"accepted"}else{"refused"}.into();
            self.treaties[i].reason=format!("{} Avantage territorial : {score:.0}/100 ; épuisement adverse : {fatigue:.0}/100 ; population demandée : {:.1} % ; forces opérationnelles adverse / proposant : {:.0} / {:.0}.",if accepted{"Conditions acceptées : fin des combats."}else{"Demande refusée : pertes, fatigue, forces et territoires demandés ne justifient pas ces conditions."},territorial_share*100.,defending_power,attacking_power);
            if accepted{let accepted=self.treaties[i].clone();let result=self.apply_treaty(n,e,&accepted,hour);self.treaties[i].result=Some(result);}else{let refused=self.treaties[i].clone();let result=self.peace_result(&refused,n,e,hour,Some(self.peace_population(&refused,n,e)));self.treaties[i].result=Some(result);self.report(hour,Some(c.id),&t.proposer,format!("Proposition de paix #{} refusée. {}",t.id,self.treaties[i].reason));}
        }
        // Foreign wars also end without requiring the player to negotiate for them.
        let foreign:Vec<_>=self.campaigns.iter().filter(|c|c.active&&c.a!=e.profile.code&&c.b!=e.profile.code&&(c.capitulated.is_some()||hour.saturating_sub(c.started_hour)>4320||(hour.saturating_sub(c.started_hour)>=336&&hour%24==0&&(self.war_exhaustion(&c.a,c,n,e,hour)>=70.||self.war_exhaustion(&c.b,c,n,e,hour)>=70.)))).cloned().collect();
        for c in foreign{
            if self.treaties.len()>=80{if let Some(i)=self.treaties.iter().position(|v|!["pending","awaiting_player"].contains(&v.status.as_str())){self.treaties.remove(i);}else{continue;}}
            let winner=if c.capitulated.as_deref()==Some(c.a.as_str())||(c.capitulated.is_none()&&c.score<0.){c.b.clone()}else{c.a.clone()};let loser=if winner==c.a{c.b.clone()}else{c.a.clone()};
            let annexed=if c.capitulated.is_some()||c.score.abs()>=20.{c.occupied.iter().filter(|id|n.controls.iter().any(|v|v.region_id==**id&&v.owner==winner&&v.original==loser)).copied().collect()}else{vec![]};
            let claims=self.claims_for(n,&loser,&annexed);let id=self.id();let mut t=Treaty{id,result:None,army_limit:None,restriction_until:None,a:c.a,b:c.b,proposer:winner,terms:if annexed.is_empty(){"ceasefire"}else{"annex"}.into(),region_ids:annexed,claims,amount:0.,proposed_hour:hour,answer_hour:hour,status:"accepted".into(),reason:"Les gouvernements négocient selon leurs pertes, leur dette, leurs occupations et la durée du conflit.".into()};
            t.result=Some(self.apply_treaty(n,e,&t,hour));n.world.record(hour,&t.a,Some(&t.b),"peace",format!("{} et {} signent un traité ({}) ; {} province(s) transférée(s). {}",t.a,t.b,t.terms,t.region_ids.len(),t.reason));
            self.treaties.push(t);
        }
    }
    pub(crate) fn tick_finance(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        for i in 0..self.finances.len(){
            let code=self.finances[i].country.clone();let own=code==e.profile.code;
            let Some((gdp,debt,base_deficit))=(if own{Some((e.gdp(),e.debt+e.arrears,-e.accounts(&e.policy).balance/e.gdp()*100.))}else{n.relations.iter().find(|r|r.code==code).map(|r|(r.gdp,r.debt,r.spending_ratio-r.revenue_ratio))})else{continue;};
            let mut deficit=base_deficit;
            if !own{
                let people=self.personnel(&code);
                let at_war=self.campaigns.iter().any(|c|c.active&&(c.a==code||c.b==code));
                let cost=(people*0.045*self.cost_scale()-gdp*0.015).max(0.)/365.;
                let war_cost=if at_war{(gdp*0.0035+people*0.02)/365.}else{0.};
                let workforce_cost=n.relations.iter().find(|r|r.code==code).map(|r|gdp*(people/r.population.max(1.)).clamp(0.,0.03)*0.6*(r.revenue_ratio/100.).clamp(0.,1.)/365.).unwrap_or(0.);
                let premium=if self.finances[i].penalty_until>hour{debt*0.04/365.}else{0.};
                // Occupation revenue losses are charged separately in tick_industry;
                // include them here only when assessing the deficit and default risk.
                let lost_revenue=n.relations.iter().find(|r|r.code==code).map(|r|self.territorial_impacts.iter().find(|v|v.country==code).map(|v|v.unavailable_output*r.revenue_ratio/100.).unwrap_or(0.)).unwrap_or(0.);
                deficit+=(cost+war_cost+workforce_cost+premium)*365./gdp.max(1.)*100.+lost_revenue/gdp.max(1.)*100.;
                if let Some(r)=n.relations.iter_mut().find(|r|r.code==code){r.debt+=cost+war_cost+workforce_cost+premium;}
            }
            let stressed=debt/gdp.max(1.)>1.75&&deficit>5.;let f=&mut self.finances[i];if stressed{f.distressed_days=f.distressed_days.saturating_add(1)}else{f.distressed_days=f.distressed_days.saturating_sub(2)};
            if f.status!="default"&&f.distressed_days>=60{f.status="default".into();f.defaults+=1;f.penalty_until=hour+17520;if own{e.credit_blocked=true;e.credit_premium=4.;n.popularity=(n.popularity-15.).max(0.);n.stability=(n.stability-12.).max(0.);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==code){r.growth=(r.growth-1.5).max(-15.);}self.report(hour,None,&code,format!("{code} est en défaut souverain après soixante jours de dette supérieure à 175 % du PIB et de déficit supérieur à 5 %. Accès au crédit suspendu ; une restructuration est nécessaire."));}
            else if f.status!="default"{f.status=if f.distressed_days>0{"distressed"}else if f.penalty_until>hour{"restructuring"}else{"solvent"}.into();}
            if !own&&self.finances[i].penalty_until>0&&self.finances[i].penalty_until<=hour{if let Some(r)=n.relations.iter_mut().find(|r|r.code==code){r.growth=(r.growth+1.).min(8.);}self.finances[i].penalty_until=0;}
            if !own&&self.finances[i].status=="default"&&hour%720==0{if let Some(r)=n.relations.iter_mut().find(|r|r.code==code){r.debt*=0.7;r.growth=(r.growth+0.5).min(8.);}self.finances[i].status="restructuring".into();self.finances[i].distressed_days=0;self.report(hour,None,&code,format!("{code} obtient une restructuration : réduction de 30 % de sa dette ; la prime de risque et les restrictions de financement militaire s'atténuent sur deux ans."));}
        }
        e.credit_premium=if self.finances.iter().any(|f|f.country==e.profile.code&&f.penalty_until>hour){4.}else{0.};
        for (vassal,overlord) in &self.vassals{
            let payment=if vassal==&e.profile.code{Some((e.gdp()*0.02/365.,e.profile.currency.clone()))}else{n.relations.iter().find(|r|&r.code==vassal).map(|r|(r.gdp*0.02/365.,r.currency.clone()))};
            if let Some((amount,currency))=payment{if vassal!=&e.profile.code{if let Some(r)=n.relations.iter_mut().find(|r|&r.code==vassal){r.debt+=amount;}}if overlord==&e.profile.code{e.transfer(-exchange(amount,&currency,&e.profile.currency));}else if let Some(r)=n.relations.iter_mut().find(|r|&r.code==overlord){r.debt=(r.debt-exchange(amount,&currency,&r.currency)).max(0.);}}
        }
    }
    pub(crate) fn restructure(&mut self,n:&mut Nation,e:&mut Economy,hour:u64)->Result<String,&'static str>{
        let f=self.finances.iter_mut().find(|f|f.country==e.profile.code&&f.status=="default").ok_or("Votre pays n’est pas en défaut souverain.")?;f.status="restructuring".into();f.distressed_days=0;f.penalty_until=hour+17520;e.debt*=0.7;e.arrears*=0.7;e.bond_debt*=0.7;e.bond_interest*=0.7;e.credit_blocked=false;e.credit_premium=4.;for b in n.bonds.iter_mut().filter(|b|b.status=="active"){b.amount*=0.7;}n.popularity=(n.popularity-5.).max(0.);for r in &mut n.relations{r.trust=(r.trust-8.).max(-100.);}self.report(hour,None,&e.profile.code,"Dette restructurée : créanciers et obligations subissent une réduction de 30 %. Le crédit reprend avec une prime de risque et une croissance pénalisée pendant deux ans.".into());Ok("Restructuration appliquée : dette et arriérés réduits de 30 %, accès au crédit rétabli ; réputation financière dégradée.".into())
    }
}












