//! Réaction internationale aux guerres d’agression et aux annexions menées par le joueur.
//! Chaque agression et chaque annexion n’est jugée qu’une fois ; la réprobation qui en résulte
//! (`isolation`, 0 à 100) pèse ensuite sur la croissance et ne retombe qu’en temps de paix.
use serde::{Deserialize,Serialize};
use crate::{economy::Economy,nation::Nation};

/// Pays qui alignent leurs sanctions sur celles de l’Union quand un État membre est attaqué.
const WESTERN_PARTNERS:[&str;10]=["GBR","NOR","CHE","ISL","USA","CAN","JPN","AUS","NZL","KOR"];
/// Une agression ou une annexion plus ancienne (anciennes sauvegardes) n’est plus jugée.
const RECENT_HOURS:u64=720;

#[derive(Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct Reactions{
    /// Campagnes d’agression déjà condamnées.
    pub campaigns:Vec<u64>,
    /// Traités d’annexion ou de cession déjà condamnés.
    pub treaties:Vec<u64>,
    /// Réprobation internationale, 0 à 100.
    pub isolation:f64,
}
impl Reactions{
    pub fn valid(&self)->bool{self.isolation.is_finite()&&(0.0..=100.0).contains(&self.isolation)&&self.campaigns.len()<=256&&self.treaties.len()<=256}
    fn remember(list:&mut Vec<u64>,id:u64){list.push(id);if list.len()>256{list.remove(0);}}
}

fn eu_member(n:&Nation,code:&str)->bool{n.europe.members.iter().any(|m|m.code==code)}
fn western(n:&Nation,code:&str)->bool{eu_member(n,code)||WESTERN_PARTNERS.contains(&code)}

impl Nation{
    /// À appeler après les opérations (traités du jour connus) et avant la purge des pays annexés,
    /// tant que la victime figure encore dans les relations et dans l’Union.
    pub fn refresh_reactions(&mut self,e:&Economy,hour:u64){
        let player=e.profile.code.clone();
        let mut state=std::mem::take(&mut self.reactions);let mut notes=vec![];
        // 1. Agressions : campagnes nationales ouvertes par le joueur contre un autre pays.
        let aggressions:Vec<(u64,String)>=self.operations.campaigns.iter().filter(|c|c.a==player&&c.source=="national"&&hour.saturating_sub(c.started_hour)<=RECENT_HOURS&&!state.campaigns.contains(&c.id)).map(|c|(c.id,c.b.clone())).collect();
        for (id,victim) in aggressions{
            Reactions::remember(&mut state.campaigns,id);
            // Une seule condamnation par victime tant que la guerre continue : un nouveau front ne relance pas tout.
            if self.operations.campaigns.iter().any(|c|c.id!=id&&c.a==player&&c.b==victim&&state.campaigns.contains(&c.id)&&(c.active||c.ended_hour.is_some_and(|h|hour.saturating_sub(h)<RECENT_HOURS))){continue;}
            let name=self.relations.iter().find(|r|r.code==victim).map(|r|r.name.clone()).unwrap_or_else(||victim.clone());
            let continent=self.relations.iter().find(|r|r.code==victim).map(|r|r.continent.clone()).unwrap_or_default();
            let victim_eu=eu_member(self,&victim);
            let allies:Vec<String>=self.world.pairs.iter().filter(|p|p.alliance&&(p.a==victim||p.b==victim)).map(|p|if p.a==victim{p.b.clone()}else{p.a.clone()}).collect();
            let mut sanctioning=0;
            for i in 0..self.relations.len(){let code=self.relations[i].code.clone();if code==victim{continue;}
                let sanctions=victim_eu&&western(self,&code);let ally=allies.contains(&code);
                let penalty=5.+if self.relations[i].continent==continent{7.}else{0.}+if ally{15.}else{0.}+if sanctions{12.}else{0.};
                let r=&mut self.relations[i];r.trust=(r.trust-penalty).max(-100.);r.security=(r.security-penalty*0.5).max(-100.);
                if sanctions||(ally&&r.trust< -40.){if !r.sanctions{sanctioning+=1;}r.sanctions=true;r.trade_agreement=false;r.trade=(r.trade-15.).max(-100.);}
            }
            state.isolation=(state.isolation+if victim_eu{40.}else{20.}).min(100.);
            if victim_eu&&self.europe.member{self.europe.influence=(self.europe.influence-30.).max(0.);}
            notes.push(if victim_eu{format!("Agression contre {name}, État membre de l’Union européenne : condamnation unanime. Les Vingt-Sept et leurs partenaires occidentaux rappellent leurs ambassadeurs ; {sanctioning} pays imposent des sanctions et suspendent leurs accords commerciaux.{}",if self.europe.member{" Notre influence au Conseil s’effondre et les fonds européens sont gelés."}else{""})}
                else{format!("Agression contre {name} : la communauté internationale condamne l’offensive. La confiance recule partout, surtout chez les voisins et les alliés de la victime{}.",if sanctioning>0{format!(" ; {sanctioning} alliés de {name} imposent des sanctions")}else{String::new()})});
        }
        // 2. Annexions et cessions obtenues par le joueur.
        let annexations:Vec<(u64,String,f64)>=self.operations.treaties.iter().filter(|t|t.status=="accepted"&&["annex","cede"].contains(&t.terms.as_str())&&hour.saturating_sub(t.answer_hour)<=RECENT_HOURS&&!state.treaties.contains(&t.id)).filter_map(|t|{
            let other=if t.proposer==t.a{t.b.clone()}else{t.a.clone()};
            let (winner,loser)=if t.terms=="cede"{(other,t.proposer.clone())}else{(t.proposer.clone(),other)};
            (winner==player).then(||(t.id,loser,t.claims.iter().map(|c|c.share).sum::<f64>()))
        }).collect();
        for (id,victim,share) in annexations{
            Reactions::remember(&mut state.treaties,id);
            let total=share>=0.99;
            let name=self.relations.iter().find(|r|r.code==victim).map(|r|r.name.clone()).unwrap_or_else(||victim.clone());
            let continent=self.relations.iter().find(|r|r.code==victim).map(|r|r.continent.clone()).unwrap_or_default();
            let victim_eu=eu_member(self,&victim);
            let mut sanctioning=0;
            for r in self.relations.iter_mut().filter(|r|r.code!=victim){
                let sanctions=victim_eu&&(self.europe.members.iter().any(|m|m.code==r.code)||WESTERN_PARTNERS.contains(&r.code.as_str()));
                let penalty=6.+if total{8.}else{0.}+if r.continent==continent{6.}else{0.}+if sanctions{10.}else{0.};
                r.trust=(r.trust-penalty).max(-100.);r.security=(r.security-penalty*0.5).max(-100.);
                if sanctions||r.trust< -60.{if !r.sanctions{sanctioning+=1;}r.sanctions=true;r.trade_agreement=false;r.trade=(r.trade-20.).max(-100.);}
            }
            state.isolation=(state.isolation+15.+if total{20.}else{0.}+if victim_eu{25.}else{0.}).min(100.);
            if victim_eu&&self.europe.member{self.europe.influence=0.;}
            self.popularity=(self.popularity-if total{4.}else{2.}).max(0.);
            notes.push(format!("{} de {name} : aucune grande puissance ne reconnaît le transfert de souveraineté.{} {}",if total{"Annexion totale"}else{"Annexion"},
                if victim_eu{" L’Union européenne et ses partenaires décrètent un embargo et le gel des avoirs."}else{""},
                if sanctioning>0{format!("{sanctioning} nouveaux pays nous sanctionnent ; le commerce extérieur se contracte.")}else{"La confiance de nos partenaires recule encore.".into()}));
        }
        // 3. Évolution quotidienne : la guerre d’agression entretient la défiance, la paix l’apaise lentement.
        if hour%24==0{
            let aggressing=self.operations.campaigns.iter().any(|c|c.active&&c.a==player&&c.source=="national");
            if aggressing{for r in &mut self.relations{r.trust=(r.trust-0.05).max(-100.);}}
            else{state.isolation=(state.isolation-100./365.).max(0.);}
        }
        self.reactions=state;
        for note in notes{self.log(hour,"diplomacy",note);}
    }
}
