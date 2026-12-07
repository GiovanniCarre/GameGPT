//! Négociations à contreparties et sommets internationaux.
//! Les valeurs attribuées aux contreparties sont des hypothèses de jeu, pas des modèles diplomatiques réels.
use serde::{Deserialize,Serialize};
use crate::{economy::Economy,nation::Nation,world::seed};

#[derive(Clone,Serialize,Deserialize)]
pub struct Term{pub kind:String,#[serde(default)]pub amount:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct Pact{pub a:String,pub b:String,pub kind:String,pub until:u64}
#[derive(Clone,Serialize,Deserialize)]
pub struct Pledge{pub from:String,pub to:String,pub until:u64}
#[derive(Clone,Serialize,Deserialize)]
pub struct DealRecord{pub id:u64,pub hour:u64,pub target:String,pub give:Vec<Term>,pub ask:Vec<Term>,pub score:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct Resolution{pub id:u64,pub kind:String,pub subject:Option<String>,pub other:Option<String>,pub title:String,pub text:String,
    #[serde(default)]pub player_vote:Option<String>,#[serde(default)]pub yes:Vec<String>,#[serde(default)]pub no:Vec<String>,#[serde(default)]pub abstain:Vec<String>,#[serde(default)]pub passed:Option<bool>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Summit{pub id:u64,pub host:String,pub name:String,pub opened_hour:u64,pub vote_hour:u64,pub status:String,pub participants:Vec<String>,pub resolutions:Vec<Resolution>}
#[derive(Clone,Serialize,Deserialize,Default)]
#[serde(default)]
pub struct Diplomacy{pub next_id:u64,pub pacts:Vec<Pact>,pub pledges:Vec<Pledge>,pub deals:Vec<DealRecord>,pub summits:Vec<Summit>,pub last_summit_hour:Option<u64>}
impl Diplomacy{
    fn id(&mut self)->u64{self.next_id+=1;self.next_id}
    pub fn pact(&self,a:&str,b:&str,hour:u64)->bool{self.pacts.iter().any(|p|p.until>hour&&((p.a==a&&p.b==b)||(p.a==b&&p.b==a)))}
    pub fn valid(&self)->bool{self.pacts.len()<=200&&self.pledges.len()<=200&&self.deals.len()<=60&&self.summits.len()<=12}
}
#[derive(Serialize)]
pub struct DealPreview{pub score:f64,pub accept:bool,pub lines:Vec<(String,f64)>}

const SUMMIT_EVERY:u64=2160;
const VOTE_DELAY:u64=72;
const ACCEPT:f64=8.;

impl Nation {
    fn trust_between(&self,a:&str,b:&str,player:&str)->f64{
        if a==player{return self.relations.iter().find(|r|r.code==b).map(|r|r.score()).unwrap_or(0.);}
        if b==player{return self.relations.iter().find(|r|r.code==a).map(|r|r.score()).unwrap_or(0.);}
        self.world.pairs.iter().find(|p|(p.a==a&&p.b==b)||(p.a==b&&p.b==a)).map(|p|p.trust).unwrap_or((seed(&format!("{a}:{b}"))%81) as f64-40.)
    }
    fn allied(&self,a:&str,b:&str,player:&str)->bool{
        if a==player||b==player{let other=if a==player{b}else{a};return self.relations.iter().any(|r|r.code==other&&r.alliance);}
        self.world.pairs.iter().any(|p|p.alliance&&!p.sanctions&&((p.a==a&&p.b==b)||(p.a==b&&p.b==a)))
    }
    fn at_war(&self,code:&str)->bool{self.operations.campaigns.iter().any(|c|c.active&&(c.a==code||c.b==code))}
    /// PIB du partenaire exprimé approximativement dans la monnaie du joueur.
    fn gdp_in_ours(&self,e:&Economy,code:&str)->f64{
        let Some(r)=self.relations.iter().find(|r|r.code==code)else{return 1.;};
        (if r.currency==e.profile.currency{r.gdp}else if r.currency=="EUR"{r.gdp*1.1}else if e.profile.currency=="EUR"{r.gdp/1.1}else{r.gdp}).max(1.)
    }

    /// Ce que le partenaire gagne (positif) ou concède (négatif) avec chaque élément proposé.
    pub fn evaluate_deal(&self,e:&Economy,player:&str,target:&str,give:&[Term],ask:&[Term],hour:u64)->Result<DealPreview,&'static str>{
        if give.is_empty()&&ask.is_empty(){return Err("Ajoutez au moins une contrepartie.");}
        if give.len()+ask.len()>8{return Err("Proposition trop complexe : huit éléments au maximum.");}
        let r=self.relations.iter().find(|r|r.code==target).ok_or("Pays inconnu.")?;
        if self.wars.iter().any(|w|w.target==target&&w.active)||self.operations.fighting(player,target){return Err("Vous êtes en guerre avec ce pays : négociez d’abord la paix.");}
        for t in give.iter().chain(ask){if !t.amount.is_finite()||t.amount<0.{return Err("Montant invalide.");}}
        let mutual=["trade","alliance","non_aggression"];
        for kind in mutual{if give.iter().chain(ask).filter(|t|t.kind==kind).count()>1{return Err("Un accord mutuel ne peut figurer qu’une fois dans la proposition.");}}
        let ours=e.gdp().max(1.);let theirs=self.gdp_in_ours(e,target);
        let weight=(ours/theirs).sqrt().clamp(0.2,5.);
        let threatened=self.at_war(target)||self.world.pairs.iter().any(|p|(p.a==target||p.b==target)&&p.trust< -35.);
        let our_war=self.at_war(player);
        let stock=|code:&str|self.operations.arsenals.iter().find(|a|a.country==code).map(|a|a.missiles+a.interceptors).unwrap_or(0) as f64;
        let mut lines=vec![("Relations actuelles".to_string(),r.score()*0.25)];
        let mut add=|label:String,value:f64|lines.push((label,(value*10.).round()/10.));
        for (giving,t) in give.iter().map(|t|(true,t)).chain(ask.iter().map(|t|(false,t))){
            match (t.kind.as_str(),giving){
                ("money",true)=>{if t.amount<=0.||t.amount>ours*0.03{return Err("L’aide proposée doit être positive et ne pas dépasser 3 % de votre PIB.");}add(format!("Versement de {:.0} M",t.amount),(t.amount/theirs*3000.).min(60.));}
                ("money",false)=>{if t.amount<=0.||t.amount>theirs*0.02{return Err("Le paiement demandé ne peut dépasser 2 % de leur PIB.");}add(format!("Paiement demandé de {:.0} M",t.amount),-(t.amount/theirs*3500.).min(80.));}
                ("trade",_)=>{if r.trade_agreement{return Err("Un accord commercial est déjà en vigueur.");}if r.sanctions{return Err("Levez les sanctions dans la même proposition ou avant l’accord commercial.");}add("Accord commercial".into(),6.+weight.min(3.)*3.);}
                ("alliance",_)=>{if r.alliance{return Err("Le pacte de défense existe déjà.");}let mut v=if threatened{18.}else{4.}+weight.min(3.)*2.;if our_war{v-=25.;}if r.score()< -10.{v-=20.;}add("Pacte de défense".into(),v);}
                ("lift_sanctions",true)=>{if !r.sanctions{return Err("Aucune sanction à lever avec ce pays.");}if self.europe.member&&self.europe.common_sanctions.iter().any(|c|c==target){return Err("Les sanctions européennes communes ne peuvent pas être levées par une décision nationale.");}add("Levée de nos sanctions".into(),14.);}
                ("lift_sanctions",false)=>return Err("Les sanctions se lèvent de notre côté : placez-les dans ce que vous offrez."),
                ("arms",true)=>{let n=t.amount.floor();if n<1.||n>stock(player){return Err("Stock de missiles insuffisant pour cette livraison.");}add(format!("{n:.0} missiles livrés"),(n*0.6*if threatened{1.5}else{1.}).min(40.));}
                ("arms",false)=>{let n=t.amount.floor();if n<1.||n>stock(target){return Err("Ce pays ne dispose pas d’autant de missiles.");}add(format!("{n:.0} missiles demandés"),-(n*0.8).min(50.));}
                ("non_aggression",_)=>{if self.diplomacy.pact(player,target,hour){return Err("Un pacte de non-agression est déjà en vigueur.");}add("Non-agression pendant un an".into(),if weight>1.2{12.}else{5.});}
                ("vote",true)=>add("Notre soutien au prochain sommet".into(),6.),
                ("vote",false)=>add("Leur soutien au prochain sommet".into(),-5.),
                _=>return Err("Contrepartie inconnue."),
            }
        }
        let score=(lines.iter().map(|(_,v)|v).sum::<f64>()*10.).round()/10.;
        Ok(DealPreview{score,accept:score>=ACCEPT,lines})
    }

    pub(crate) fn conclude_deal(&mut self,e:&mut Economy,player:&str,target:String,give:Vec<Term>,ask:Vec<Term>,hour:u64)->Result<String,&'static str>{
        let preview=self.evaluate_deal(e,player,&target,&give,&ask,hour)?;
        let name=self.relations.iter().find(|r|r.code==target).map(|r|r.name.clone()).unwrap_or_default();
        if !preview.accept{return Err("Votre interlocuteur juge la proposition insuffisante. Ajoutez une contrepartie ou réduisez vos demandes.");}
        for (giving,t) in give.iter().map(|t|(true,t)).chain(ask.iter().map(|t|(false,t))){
            match t.kind.as_str(){
                "money"=>{if giving{e.transfer(t.amount);}else{e.transfer(-t.amount);if let Some(r)=self.relations.iter_mut().find(|r|r.code==target){r.debt+=t.amount;}}}
                "trade"=>if let Some(r)=self.relations.iter_mut().find(|r|r.code==target){r.trade_agreement=true;r.trade=(r.trade+15.).min(100.);},
                "alliance"=>if let Some(r)=self.relations.iter_mut().find(|r|r.code==target){r.alliance=true;r.security=(r.security+20.).min(100.);},
                "lift_sanctions"=>if let Some(r)=self.relations.iter_mut().find(|r|r.code==target){r.sanctions=false;},
                "arms"=>{
                    let n=t.amount.floor() as u32;let (from,to)=if giving{(player,target.as_str())}else{(target.as_str(),player)};
                    if let Some(a)=self.operations.arsenals.iter_mut().find(|a|a.country==from){let used=a.missiles.min(n);a.missiles-=used;a.interceptors=a.interceptors.saturating_sub(n-used);}
                    if let Some(a)=self.operations.arsenals.iter_mut().find(|a|a.country==to){a.missiles=a.missiles.saturating_add(n);}else{self.operations.arsenals.push(crate::operations::Arsenal{country:to.into(),missiles:n,interceptors:0,unified_stock:true});}
                }
                "non_aggression"=>self.diplomacy.pacts.push(Pact{a:player.into(),b:target.clone(),kind:"non_aggression".into(),until:hour+8760}),
                "vote"=>{let (from,to)=if giving{(player,target.as_str())}else{(target.as_str(),player)};self.diplomacy.pledges.push(Pledge{from:from.into(),to:to.into(),until:hour+SUMMIT_EVERY+VOTE_DELAY});}
                _=>{}
            }
        }
        if let Some(r)=self.relations.iter_mut().find(|r|r.code==target){r.trust=(r.trust+3.).min(100.);}
        let id=self.diplomacy.id();
        self.diplomacy.deals.push(DealRecord{id,hour,target:target.clone(),give,ask,score:preview.score});
        if self.diplomacy.deals.len()>60{self.diplomacy.deals.remove(0);}
        self.diplomacy.pacts.retain(|p|p.until>hour);self.diplomacy.pledges.retain(|p|p.until>hour);
        if self.diplomacy.pacts.len()>200{self.diplomacy.pacts.remove(0);}
        if self.diplomacy.pledges.len()>200{self.diplomacy.pledges.remove(0);}
        Ok(format!("Accord conclu avec {name} : toutes les contreparties prennent effet immédiatement."))
    }

    pub(crate) fn vote_summit(&mut self,id:u64,resolution:u64,vote:&str,hour:u64)->Result<String,&'static str>{
        if !["yes","no","abstain"].contains(&vote){return Err("Vote inconnu.");}
        let summit=self.diplomacy.summits.iter_mut().find(|s|s.id==id).ok_or("Sommet inconnu.")?;
        if summit.status!="open"||hour>=summit.vote_hour{return Err("Le vote de ce sommet est clos.");}
        let r=summit.resolutions.iter_mut().find(|r|r.id==resolution).ok_or("Résolution inconnue.")?;
        r.player_vote=Some(vote.into());
        Ok(format!("Position enregistrée sur « {} ».",r.title))
    }

    fn open_summit(&mut self,e:&Economy,player:&str,hour:u64){
        let name=|n:&Nation,code:&str|if code==player{"votre pays".to_string()}else{n.relations.iter().find(|r|r.code==code).map(|r|r.name.clone()).unwrap_or(code.into())};
        let mut largest:Vec<_>=self.relations.iter().map(|r|(r.code.clone(),self.gdp_in_ours(e,&r.code))).collect();
        largest.sort_by(|a,b|b.1.total_cmp(&a.1));
        let mut participants=vec![player.to_string()];
        let belligerents:Vec<String>=self.operations.campaigns.iter().filter(|c|c.active).flat_map(|c|[c.a.clone(),c.b.clone()]).collect();
        for code in belligerents.into_iter().chain(largest.into_iter().map(|(c,_)|c)){if participants.len()>=20{break;}if !participants.contains(&code)&&self.relations.iter().any(|r|r.code==code){participants.push(code);}}
        let id=self.diplomacy.id();
        let hosts:Vec<_>=participants.iter().filter(|c|!self.at_war(c)).cloned().collect();
        let host=hosts.get((id as usize)%hosts.len().max(1)).cloned().unwrap_or(player.into());
        // La guerre la plus meurtrière en cours structure l’ordre du jour.
        let war=self.operations.campaigns.iter().filter(|c|c.active).max_by(|a,b|(a.losses_a+a.losses_b).total_cmp(&(b.losses_a+b.losses_b))).map(|c|(c.a.clone(),c.b.clone()));
        let mut resolutions=vec![];let mut rid=0;
        let mut push=|kind:&str,subject:Option<String>,other:Option<String>,title:String,text:String|{rid+=1;resolutions.push(Resolution{id:rid,kind:kind.into(),subject,other,title,text,player_vote:None,yes:vec![],no:vec![],abstain:vec![],passed:None});};
        if let Some((a,b))=war{
            let (na,nb)=(name(self,&a),name(self,&b));
            push("ceasefire",Some(a.clone()),Some(b.clone()),format!("Cessez-le-feu entre {na} et {nb}"),format!("Les participants exigent l’arrêt immédiat des combats entre {na} et {nb}. Adoptée, la résolution impose un cessez-le-feu entre pays tiers et pèse sur la popularité d’un joueur agresseur."));
            push("sanctions",Some(a.clone()),None,format!("Sanctions contre {na}"),format!("Sanctions économiques coordonnées contre {na} pour son offensive contre {nb}. Les pays favorables rompent leurs échanges avec {na}."));
        }
        if id%2==0{push("climate",None,None,"Fonds mondial pour le climat et le développement".into(),"Chaque pays signataire verse 0,05 % de son PIB. Coût immédiat, gain de popularité et de confiance avec les autres signataires.".into());}
        else{push("trade",None,None,"Réduction coordonnée des barrières commerciales".into(),"Les signataires renforcent leurs échanges : la croissance des partenaires favorables augmente et vos relations commerciales avec eux progressent.".into());}
        let host_name=name(self,&host);
        let summit=Summit{id,host:host.clone(),name:format!("Sommet international · {host_name}"),opened_hour:hour,vote_hour:hour+VOTE_DELAY,status:"open".into(),participants,resolutions};
        self.log(hour,"diplomacy",format!("{} s’ouvre : {} résolution(s) à l’ordre du jour, vote dans {VOTE_DELAY} h de jeu.",summit.name,summit.resolutions.len()));
        self.world.record(hour,&host,None,"summit",format!("{} réunit {} pays.",summit.name,summit.participants.len()));
        self.diplomacy.summits.push(summit);self.diplomacy.last_summit_hour=Some(hour);
        if self.diplomacy.summits.len()>12{self.diplomacy.summits.remove(0);}
    }

    /// Vote d’un gouvernement étranger : intérêts, alliances, engagements pris et proximité avec le joueur.
    fn ai_vote(&self,code:&str,r:&Resolution,player:&str,hour:u64)->&'static str{
        let pledged=self.diplomacy.pledges.iter().any(|p|p.from==code&&p.to==player&&p.until>hour);
        let close=self.relations.iter().find(|v|v.code==code).is_some_and(|v|v.score()>40.);
        if let Some(v)=r.player_vote.as_deref(){if v!="abstain"&&(pledged||close){return if v=="yes"{"yes"}else{"no"};}}
        let strategy=self.world.governments.iter().find(|g|g.code==code).map(|g|g.strategy.as_str()).unwrap_or("trade");
        match r.kind.as_str(){
            "sanctions"=>{let x=r.subject.as_deref().unwrap_or("");if code==x||self.allied(code,x,player){"no"}else{let t=self.trust_between(code,x,player);if t< -20.{"yes"}else if t<10.{if strategy=="trade"{"abstain"}else{"yes"}}else{"abstain"}}}
            "ceasefire"=>{let (a,b)=(r.subject.as_deref().unwrap_or(""),r.other.as_deref().unwrap_or(""));
                let score=self.operations.campaigns.iter().find(|c|c.active&&c.a==a&&c.b==b).map(|c|c.score).unwrap_or(0.);
                if code==a{if score< -20.{"yes"}else{"no"}}else if code==b{if score>0.{"yes"}else{"no"}}else if (self.allied(code,a,player)&&score>0.)||(self.allied(code,b,player)&&score<0.){"abstain"}else{"yes"}}
            "climate"=>{let debt=self.relations.iter().find(|v|v.code==code).map(|v|v.debt/v.gdp.max(1.)).unwrap_or(1.);if strategy=="fiscal"||debt>1.2{"no"}else if strategy=="military"{"abstain"}else{"yes"}}
            "trade"=>if strategy=="military"{"abstain"}else if self.world.pairs.iter().filter(|p|p.sanctions&&(p.a==code||p.b==code)).count()>2{"no"}else{"yes"},
            _=>"abstain",
        }
    }

    fn close_summit(&mut self,e:&mut Economy,player:&str,index:usize,hour:u64){
        let mut summit=self.diplomacy.summits[index].clone();
        let mut outcomes=vec![];
        for r in summit.resolutions.iter_mut(){
            r.yes.clear();r.no.clear();r.abstain.clear();
            for code in &summit.participants{
                let vote=if code==player{r.player_vote.clone().unwrap_or("abstain".into())}else{self.ai_vote(code,r,player,hour).into()};
                match vote.as_str(){"yes"=>r.yes.push(code.clone()),"no"=>r.no.push(code.clone()),_=>r.abstain.push(code.clone())}
            }
            let passed=r.yes.len()>r.no.len()&&r.yes.len()>=3;r.passed=Some(passed);
            outcomes.push(format!("{} : {} ({} pour, {} contre)",r.title,if passed{"adoptée"}else{"rejetée"},r.yes.len(),r.no.len()));
            // Voter comme un pays rapproche, voter contre lui éloigne.
            if let Some(mine)=r.player_vote.as_deref().filter(|v|*v!="abstain"){
                for rel in self.relations.iter_mut(){
                    if r.yes.contains(&rel.code){rel.trust=(rel.trust+if mine=="yes"{2.}else{-3.}).clamp(-100.,100.);}
                    else if r.no.contains(&rel.code){rel.trust=(rel.trust+if mine=="no"{2.}else{-3.}).clamp(-100.,100.);}
                }
            }
            if !passed{continue;}
            let mine_yes=r.player_vote.as_deref()==Some("yes");
            match r.kind.as_str(){
                "sanctions"=>{
                    let x=r.subject.clone().unwrap_or_default();
                    if x==player{self.popularity=(self.popularity-3.).max(0.);for rel in self.relations.iter_mut().filter(|v|r.yes.contains(&v.code)){rel.trust=(rel.trust-8.).max(-100.);rel.trade=(rel.trade-10.).max(-100.);}}
                    else{
                        if let Some(rel)=self.relations.iter_mut().find(|v|v.code==x){rel.growth=(rel.growth-0.6).max(-10.);}
                        if mine_yes{if let Some(rel)=self.relations.iter_mut().find(|v|v.code==x){rel.sanctions=true;rel.trade_agreement=false;rel.trust=(rel.trust-10.).max(-100.);}}
                        for voter in r.yes.iter().filter(|c|*c!=player&&**c!=x){
                            if let Some(p)=self.world.pairs.iter_mut().find(|p|(p.a==*voter&&p.b==x)||(p.a==x&&p.b==*voter)){p.sanctions=true;p.trade=false;p.trust=(p.trust-10.).max(-100.);}
                            else if self.world.pairs.len()<256{self.world.pairs.push(crate::world::Pair{a:voter.clone(),b:x.clone(),trust:-30.,trade:false,alliance:false,sanctions:true});}
                        }
                    }
                }
                "ceasefire"=>{
                    let (a,b)=(r.subject.clone().unwrap_or_default(),r.other.clone().unwrap_or_default());
                    if a==player||b==player{
                        if a==player{self.popularity=(self.popularity-4.).max(0.);self.stability=(self.stability-2.).max(0.);}
                        for rel in self.relations.iter_mut().filter(|v|r.yes.contains(&v.code)&&(a==player)){rel.trust=(rel.trust-6.).max(-100.);}
                    }else{let mut ops=std::mem::take(&mut self.operations);ops.summit_ceasefire(self,e,&a,&b,hour);self.operations=ops;}
                }
                "climate"=>{
                    for rel in self.relations.iter_mut().filter(|v|r.yes.contains(&v.code)){rel.debt+=rel.gdp*0.0005;}
                    if mine_yes{e.transfer(e.gdp()*0.0005);self.popularity=(self.popularity+1.).min(100.);for rel in self.relations.iter_mut().filter(|v|r.yes.contains(&v.code)){rel.trust=(rel.trust+3.).min(100.);}}
                }
                "trade"=>{
                    for rel in self.relations.iter_mut().filter(|v|r.yes.contains(&v.code)){rel.growth=(rel.growth+0.15).min(8.);if mine_yes{rel.trade=(rel.trade+5.).min(100.);}}
                }
                _=>{}
            }
        }
        summit.status="closed".into();
        let text=format!("{} se termine. {}",summit.name,outcomes.join(" · "));
        let host=summit.host.clone();
        self.diplomacy.summits[index]=summit;
        self.log(hour,"diplomacy",text.clone());
        self.world.record(hour,&host,None,"summit",text);
        self.diplomacy.pledges.retain(|p|p.until>hour);
    }

    pub(crate) fn tick_summits(&mut self,e:&mut Economy,player:&str,hour:u64){
        if !self.world.initialized{return;}
        if let Some(index)=self.diplomacy.summits.iter().position(|s|s.status=="open"&&s.vote_hour<=hour){self.close_summit(e,player,index,hour);}
        let open=self.diplomacy.summits.iter().any(|s|s.status=="open");
        let due=match self.diplomacy.last_summit_hour{Some(last)=>hour.saturating_sub(last)>=SUMMIT_EVERY,None=>hour>=self.world.start_hour+336};
        if !open&&due&&hour%24==12{self.open_summit(e,player,hour);}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{clock::Country,economy::Profile};
    fn setup()->(Nation,Economy,String,String){
        let profiles:Vec<Profile>=serde_json::from_str(include_str!("../../public/data/economy-profiles.json")).unwrap();
        let countries:Vec<Country>=serde_json::from_str(include_str!("../../public/data/playable-countries.json")).unwrap();
        let player=countries.iter().find(|c|c.code=="FRA").unwrap().clone();
        let e=Economy::new(profiles.iter().find(|p|p.code=="FRA").unwrap().clone());
        let n=Nation::new(&player,&e,&countries,&profiles,0);
        let target=n.relations.iter().find(|r|r.code=="DEU").map(|r|r.code.clone()).unwrap_or_else(||n.relations[0].code.clone());
        (n,e,player.code,target)
    }
    fn term(kind:&str,amount:f64)->Term{Term{kind:kind.into(),amount}}

    #[test]
    fn empty_or_unknown_deals_are_rejected(){
        let (n,e,p,t)=setup();
        assert!(n.evaluate_deal(&e,&p,&t,&[],&[],0).is_err());
        assert!(n.evaluate_deal(&e,&p,&t,&[term("bribe",1.)],&[],0).is_err());
        assert!(n.evaluate_deal(&e,&p,&t,&[term("trade",0.)],&[term("trade",0.)],0).is_err());
    }
    #[test]
    fn giving_raises_and_asking_lowers_the_partner_score(){
        let (n,e,p,t)=setup();
        let base=n.evaluate_deal(&e,&p,&t,&[term("vote",0.)],&[],0).unwrap().score;
        let generous=n.evaluate_deal(&e,&p,&t,&[term("vote",0.),term("money",e.gdp()*0.01)],&[],0).unwrap().score;
        let greedy=n.evaluate_deal(&e,&p,&t,&[term("vote",0.)],&[term("vote",0.)],0).unwrap().score;
        assert!(generous>base,"{generous} <= {base}");
        assert!(greedy<base,"{greedy} >= {base}");
    }
    #[test]
    fn accepted_deal_applies_terms_and_pact_blocks_war_check(){
        let (mut n,mut e,p,t)=setup();
        let give=vec![term("money",e.gdp()*0.02),term("non_aggression",0.)];
        let preview=n.evaluate_deal(&e,&p,&t,&give,&[],0).unwrap();
        assert!(preview.accept,"score {}",preview.score);
        n.conclude_deal(&mut e,&p,t.clone(),give,vec![],0).unwrap();
        assert!(n.diplomacy.pact(&p,&t,100));
        assert!(!n.diplomacy.pact(&p,&t,9000));
        assert_eq!(n.diplomacy.deals.len(),1);
        assert!(n.evaluate_deal(&e,&p,&t,&[term("non_aggression",0.)],&[],0).is_err());
    }
    #[test]
    fn refused_deal_changes_nothing(){
        let (mut n,mut e,p,t)=setup();
        let ask=vec![term("money",n.gdp_in_ours(&e,&t)*0.02)];
        let before=n.relations.iter().find(|r|r.code==t).unwrap().trust;
        assert!(n.conclude_deal(&mut e,&p,t.clone(),vec![],ask,0).is_err());
        assert_eq!(n.relations.iter().find(|r|r.code==t).unwrap().trust,before);
        assert!(n.diplomacy.deals.is_empty());
    }
    #[test]
    fn summits_open_take_votes_and_close(){
        let (mut n,mut e,p,_)=setup();
        n.world.initialized=true;n.world.start_hour=0;
        n.tick_summits(&mut e,&p,300);
        assert!(n.diplomacy.summits.is_empty(),"trop tôt");
        n.tick_summits(&mut e,&p,348);
        let summit=n.diplomacy.summits.last().expect("sommet ouvert").clone();
        assert_eq!(summit.status,"open");
        assert!(summit.participants.contains(&p));
        let first=summit.resolutions[0].id;
        n.vote_summit(summit.id,first,"yes",349).unwrap();
        assert!(n.vote_summit(summit.id,first,"maybe",349).is_err());
        n.tick_summits(&mut e,&p,summit.vote_hour);
        let closed=n.diplomacy.summits.iter().find(|s|s.id==summit.id).unwrap();
        assert_eq!(closed.status,"closed");
        assert!(closed.resolutions.iter().all(|r|r.passed.is_some()));
        assert!(closed.resolutions[0].yes.contains(&p));
        assert!(n.vote_summit(summit.id,first,"no",summit.vote_hour+1).is_err());
    }
}
