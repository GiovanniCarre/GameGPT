//! Scénarios historiques : date de départ, chiffres d’époque, empires, dirigeants,
//! alliances et calendrier des déclarations de guerre. Les données viennent de
//! public/data/scenarios.json ; ce sont des ordres de grandeur de jeu.
use crate::{clock::Country,economy::{Economy,Profile},nation::{Nation,Region},operations::distance,world::{Pair,WorldWar}};
use chrono::{DateTime,NaiveDate,TimeZone,Utc};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::collections::{BTreeMap,BTreeSet};

pub const MODERN:&str="2026";
const REGIMES:[&str;5]=["republic","constitutional_monarchy","absolute_monarchy","dictatorship","empire"];

#[derive(Deserialize,Clone,Default)]
#[serde(default)]
pub struct Catalog{pub scenarios:Vec<Scenario>}
impl Catalog{
    pub fn find(&self,id:Option<&str>)->Option<&Scenario>{let id=id.filter(|v|!v.is_empty()).unwrap_or(MODERN);self.scenarios.iter().find(|s|s.id==id)}
}
#[derive(Deserialize,Clone,Default)]
#[serde(default)]
pub struct Scenario{pub id:String,pub name:String,pub year:i32,pub start:String,pub era:String,pub cost_scale:f64,pub tagline:String,pub summary:String,pub defaults:Defaults,pub countries:BTreeMap<String,Spec>,pub alliances:Vec<[String;2]>,pub wars:Vec<WarEvent>}
#[derive(Deserialize,Clone,Default)]
#[serde(default)]
pub struct Defaults{pub regions:BTreeMap<String,[f64;2]>,pub debt:f64,pub revenue:f64,pub spending:f64,pub growth:f64,pub inflation:f64,pub unemployment:f64}
#[derive(Deserialize,Clone,Default)]
#[serde(default)]
pub struct Spec{pub name:Option<String>,pub pop:Option<f64>,pub gdp:Option<f64>,pub debt:Option<f64>,pub revenue:Option<f64>,pub spending:Option<f64>,pub growth:Option<f64>,pub army:Option<f64>,pub leader:Option<String>,pub title:Option<String>,pub regime:Option<String>,pub territories:Vec<String>}
#[derive(Deserialize,Clone,Default)]
#[serde(default)]
pub struct WarEvent{pub date:String,pub attacker:String,pub defender:String,pub text:String}

/// Scénario de la partie, enregistré avec elle : dirigeants d’époque et guerres à venir.
#[derive(Clone,Serialize,Deserialize,Default)]
#[serde(default)]
pub struct Active{pub id:String,pub name:String,pub start:String,pub leaders:BTreeMap<String,Leader>,pub events:Vec<Pending>}
#[derive(Clone,Serialize,Deserialize,Default)]
#[serde(default)]
pub struct Leader{pub name:String,pub title:String,pub regime:String}
#[derive(Clone,Serialize,Deserialize,Default)]
#[serde(default)]
pub struct Pending{pub hour:u64,pub date:String,pub attacker:String,pub defender:String,pub text:String,pub done:bool}

/// Minuit UTC du jour de départ ; une date absente ou invalide donne le 1er janvier 2026.
pub fn origin(start:&str)->DateTime<Utc>{
    NaiveDate::parse_from_str(start,"%Y-%m-%d").ok().and_then(|d|d.and_hms_opt(0,0,0)).map(|d|Utc.from_utc_datetime(&d)).unwrap_or_else(||Utc.with_ymd_and_hms(2026,1,1,0,0,0).unwrap())
}

impl Scenario{
    pub fn modern(&self)->bool{self.era.is_empty()||self.era=="modern"}
    /// Pays entièrement rattachés à un autre au départ : ils ne sont ni jouables ni présents dans les relations.
    pub fn absorbed(&self)->BTreeMap<String,String>{
        let mut map=BTreeMap::new();
        for (owner,spec) in &self.countries{for t in &spec.territories{if !t.starts_with("region:")&&t!=owner{map.insert(t.clone(),owner.clone());}}}
        map
    }
    /// Pays jouables et profils économiques de l’époque. Le scénario moderne garde les données 2026.
    pub fn prepare(&self,countries:&[Country],profiles:&[Profile])->(Vec<Country>,Vec<Profile>){
        if self.modern(){return (countries.to_vec(),profiles.to_vec());}
        let absorbed=self.absorbed();
        let mut out_countries=vec![];let mut out_profiles=vec![];
        for c in countries.iter().filter(|c|!absorbed.contains_key(&c.code)){
            let Some(modern)=profiles.iter().find(|p|p.code==c.code)else{continue;};
            let spec=self.countries.get(&c.code).cloned().unwrap_or_default();
            let [pop_factor,income_factor]=self.defaults.regions.get(&c.continent).copied().unwrap_or([0.3,0.2]);
            let population=spec.pop.map(|m|m*1e6).unwrap_or(modern.population*pop_factor).max(1000.);
            // PIB d’époque en milliards de dollars ; la France compte en euros (1 € = 1,1 $ dans le jeu).
            let gdp=spec.gdp.map(|b|b*1000./if modern.currency=="EUR"{1.1}else{1.}).unwrap_or_else(||modern.gdp_million/modern.population.max(1.)*income_factor*population).max(1.);
            let debt=spec.debt.unwrap_or(self.defaults.debt).clamp(0.,300.);
            let revenue=spec.revenue.unwrap_or(self.defaults.revenue).clamp(1.,60.);
            let spending=spec.spending.unwrap_or(self.defaults.spending.max(revenue)).clamp(1.,70.);
            let mut p=modern.clone();
            p.population=population;p.gdp_million=gdp;p.debt_ratio=debt;p.revenue_ratio=revenue;p.spending_ratio=spending.max(debt*0.04+0.5);
            p.interest_ratio=debt*0.04;p.growth=spec.growth.unwrap_or(self.defaults.growth);p.inflation=self.defaults.inflation;p.unemployment=self.defaults.unemployment;
            p.sources=vec![json!({"field":"scenario","year":self.year,"label":format!("Scénario {} · ordres de grandeur d’époque",self.name),"source":"Estimations historiques de jeu (d’après le Maddison Project)","url":"https://www.rug.nl/ggdc/historicaldevelopment/maddison/"})];
            p.assumptions=vec![format!("Scénario {} ({}) : population, PIB, dette et budget sont des estimations d’époque arrondies, pas des comptes officiels.",self.name,self.year)];
            let mut country=c.clone();country.population=population;if let Some(name)=&spec.name{country.name=name.clone();}
            out_countries.push(country);out_profiles.push(p);
        }
        (out_countries,out_profiles)
    }
    fn hour_of(&self,date:&str)->u64{let start=origin(&self.start);let at=origin(date);(at-start).num_hours().max(0) as u64}
    /// Applique le scénario juste après la création de la nation, avant le monde et les armées.
    pub fn apply(&self,n:&mut Nation,e:&mut Economy,player:&Country,regions:&[Region]){
        n.scenario=Active{id:self.id.clone(),name:self.name.clone(),start:self.start.clone(),leaders:BTreeMap::new(),events:vec![]};
        if self.modern(){return;}
        e.ledger.year=self.year;
        for (code,spec) in &self.countries{if let Some(name)=&spec.leader{
            n.scenario.leaders.insert(code.clone(),Leader{name:name.clone(),title:spec.title.clone().unwrap_or_else(||"Chef de l’État".into()),regime:spec.regime.clone().filter(|r|REGIMES.contains(&r.as_str())).unwrap_or_else(||"republic".into())});
        }}
        n.scenario.events=self.wars.iter().map(|w|Pending{hour:self.hour_of(&w.date),date:w.date.clone(),attacker:w.attacker.clone(),defender:w.defender.clone(),text:w.text.clone(),done:false}).collect();
        // Empires : pays entiers d’abord, puis provinces détachées d’un autre pays.
        for pass in 0..2{for (owner,spec) in &self.countries{for t in &spec.territories{
            let matching:Vec<&Region>=match t.strip_prefix("region:"){Some(id)=>{if pass==0{continue;}let id=id.parse::<u32>().unwrap_or(0);regions.iter().filter(|r|r.id==id).collect()},None=>{if pass==1{continue;}regions.iter().filter(|r|r.adm0_a3==*t).collect()}};
            for r in matching{if r.adm0_a3!=*owner||n.controls.iter().any(|c|c.region_id==r.id){n.set_control(r.id,r.label(),r.adm0_a3.clone(),owner.clone(),false);}}
        }}}
        // Une province rendue à son pays d’origine n’a pas besoin de contrôle.
        n.controls.retain(|c|c.owner!=c.original||c.occupied);
        // Régime et dirigeant du pays joué.
        if let Some(spec)=self.countries.get(&player.code){
            let regime=spec.regime.clone().filter(|r|REGIMES.contains(&r.as_str())).unwrap_or_else(||"republic".into());
            let cp=&mut n.counterpowers;cp.regime=regime.clone();
            if regime!="republic"{cp.royal_name=spec.leader.clone().unwrap_or_default();}
            if regime=="empire"{cp.country_name=spec.name.clone().unwrap_or_else(||player.name.clone());cp.empire_started_hour=Some(0);}
            if regime=="dictatorship"{cp.dictatorship_started_hour=Some(0);}
            if cp.autocratic(){n.institutions.government="active".into();}
        }
        // Pas d’Union européenne ni de nucléaire avant 1945.
        n.europe=crate::europe::EuropeanUnion{initialized:true,status:"external".into(),member:false,euro:false,eligible:false,members:vec![],..Default::default()};
        n.policy.nuclear_share=0.;n.policy.renewable_share=n.policy.renewable_share.min(10.);
        let player_code=player.code.as_str();
        for [a,b] in &self.alliances{
            let other=if a==player_code{b}else if b==player_code{a}else{continue;};
            if let Some(r)=n.relations.iter_mut().find(|r|r.code==*other){r.alliance=true;r.trust=r.trust.max(60.);r.security=r.security.max(60.);r.trade_agreement=true;}
        }
        for w in &self.wars{
            let other=if w.attacker==player_code{&w.defender}else if w.defender==player_code{&w.attacker}else{continue;};
            if let Some(r)=n.relations.iter_mut().find(|r|r.code==*other){if !r.alliance{r.trust=r.trust.min(-35.);r.security=r.security.min(-30.);}}
        }
        let ops=&mut n.operations;
        ops.era=self.era.clone();ops.soldier_cost_scale=if self.cost_scale>0.{self.cost_scale}else{1.};
        ops.scenario_forces=self.countries.iter().filter_map(|(code,spec)|spec.army.map(|a|(code.clone(),a.max(1000.)))).collect();
    }
    /// Alliances et tensions entre gouvernements autonomes, après l’initialisation du monde.
    pub fn apply_world(&self,n:&mut Nation,player:&str){
        if self.modern(){return;}
        let known:BTreeSet<&str>=n.relations.iter().map(|r|r.code.as_str()).collect();
        let mut set=|a:&str,b:&str,alliance:bool|{
            if a==player||b==player||!known.contains(a)||!known.contains(b)||a==b{return;}
            if let Some(p)=n.world.pairs.iter_mut().find(|p|(p.a==a&&p.b==b)||(p.a==b&&p.b==a)){if alliance{p.alliance=true;p.trust=p.trust.max(70.);p.trade=true;}else if !p.alliance{p.trust=p.trust.min(-40.);}return;}
            if n.world.pairs.len()>=256{return;}
            n.world.pairs.push(Pair{a:a.into(),b:b.into(),trust:if alliance{70.}else{-40.},trade:alliance,alliance,sanctions:false});
        };
        for [a,b] in &self.alliances{set(a.as_str(),b.as_str(),true);}
        for w in &self.wars{set(w.attacker.as_str(),w.defender.as_str(),false);}
        let attackers:BTreeSet<&str>=self.wars.iter().map(|w|w.attacker.as_str()).collect();
        for g in n.world.governments.iter_mut().filter(|g|attackers.contains(g.code.as_str())){g.strategy="military".into();}
    }
}

impl Nation{
    /// Dirigeant d’un pays : celui de l’époque si le scénario le nomme, sinon un personnage du jeu.
    pub fn leader_of(&self,code:&str,continent:&str)->Value{
        match self.scenario.leaders.get(code){
            Some(l)=>json!({"name":l.name,"title":l.title,"fictional":false,"description":""}),
            None=>crate::leaders::leader(code,continent),
        }
    }
    fn scenario_name(&self,code:&str,player:&str)->String{if code==player{"votre pays".into()}else{self.relations.iter().find(|r|r.code==code).map(|r|r.name.clone()).unwrap_or_else(||code.into())}}
    /// Déclenche les déclarations de guerre historiques arrivées à échéance.
    pub fn tick_scenario(&mut self,e:&Economy,hour:u64){
        if !self.operations.initialized||!self.scenario.events.iter().any(|v|!v.done&&v.hour<=hour){return;}
        let player=e.profile.code.clone();
        let due:Vec<usize>=self.scenario.events.iter().enumerate().filter(|(_,v)|!v.done&&v.hour<=hour).map(|(i,_)|i).collect();
        for i in due{
            self.scenario.events[i].done=true;
            let ev=self.scenario.events[i].clone();
            let exists=|n:&Nation,code:&str|code==player||n.relations.iter().any(|r|r.code==code);
            if !exists(self,&ev.attacker)||!exists(self,&ev.defender)||self.operations.fighting(&ev.attacker,&ev.defender){continue;}
            if ev.attacker==player{
                let target=self.scenario_name(&ev.defender,&player);
                self.log(hour,"war",format!("Rendez-vous de l’Histoire : {} À vous de décider s’il faut entrer en guerre contre {target}.",ev.text));
                continue;
            }
            // Objectif : la ville du défenseur la plus proche des grandes villes de l’attaquant.
            let owner_of=|n:&Nation,region:u32,default:&str|n.controls.iter().find(|c|c.region_id==region).map(|c|c.owner.clone()).unwrap_or_else(||default.to_owned());
            let origin=self.operations.cities.iter().find(|c|c.country==ev.attacker).map(|c|c.position)
                .or_else(||self.operations.bases.iter().find(|b|b.country==ev.attacker&&b.health>0.).map(|b|b.position));
            let target=self.operations.cities.iter().filter(|c|c.country==ev.defender&&c.region_id>0&&owner_of(self,c.region_id,&c.country)==ev.defender)
                .min_by(|a,b|origin.map(|o|distance(o,a.position).total_cmp(&distance(o,b.position))).unwrap_or(b.population.total_cmp(&a.population)))
                .map(|c|(c.region_id,c.name.clone(),c.position))
                .or_else(||self.operations.bases.iter().find(|b|b.country==ev.defender&&b.health>0.).map(|b|(b.region_id,b.name.clone(),b.position)));
            let Some((region,name,position))=target else{continue;};
            self.operations.start_campaign(&ev.attacker,&ev.defender,region,name.clone(),position,hour,"scenario");
            if !self.operations.fighting(&ev.attacker,&ev.defender){continue;}
            if self.world.wars.len()<64{let id=self.world.next_id;self.world.next_id+=1;self.world.wars.push(WorldWar{id,attacker:ev.attacker.clone(),defender:ev.defender.clone(),region_id:region,region_name:name,started_hour:hour,ended_hour:None,progress:0.,losses:0.,active:true,status:"active".into()});}
            if let Some(p)=self.world.pairs.iter_mut().find(|p|(p.a==ev.attacker&&p.b==ev.defender)||(p.a==ev.defender&&p.b==ev.attacker)){p.trust=-100.;p.trade=false;p.alliance=false;}
            let enemy=if ev.defender==player{Some(&ev.attacker)}else if ev.attacker==player{Some(&ev.defender)}else{None};
            if let Some(enemy)=enemy{if let Some(r)=self.relations.iter_mut().find(|r|&r.code==enemy){r.trust=-100.;r.security=-100.;r.trade_agreement=false;r.alliance=false;}}
            self.world.record(hour,&ev.attacker,Some(ev.defender.as_str()),"war",ev.text.clone());
            if ev.defender==player{self.log(hour,"war",format!("{} Nos armées doivent défendre le territoire.",ev.text));}
        }
    }
}
