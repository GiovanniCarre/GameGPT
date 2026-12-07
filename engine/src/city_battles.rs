use serde::{Deserialize,Serialize};
use crate::{operations::{Operations,Campaign,Point,distance},nation::Nation,economy::Economy};
#[derive(Clone,Serialize,Deserialize)]
pub struct Battle {pub id:u64,pub campaign:u64,pub city:u64,pub name:String,pub position:Point,pub attacker:String,pub defender:String,pub started_hour:u64,pub updated_hour:u64,pub ended_hour:Option<u64>,pub status:String,pub attackers:f64,pub defenders:f64,pub losses_a:f64,pub losses_b:f64,pub civilians:f64,pub siege_hours:f64,#[serde(default)]pub pressure_ratio:f64,#[serde(default)]pub capture_hours:Option<f64>}
pub(crate) fn capture_duration(attack_power:f64,defense_power:f64,defenders:f64)->Option<f64>{
    let ratio=attack_power/defense_power.max(1.);
    if attack_power<100.{None}else if defenders<100.{Some(6.)}else if ratio>1.05{Some((48./(ratio-1.)).clamp(6.,336.))}else{None}
}
impl Operations {
    pub(crate) fn fortnight_reports(&mut self,n:&Nation,e:&Economy,hour:u64){
        for i in 0..self.campaigns.len(){let c=self.campaigns[i].clone();if !c.active||(c.a!=e.profile.code&&c.b!=e.profile.code)||hour.saturating_sub(c.last_report_hour.unwrap_or(c.started_hour))<336{continue;}
            let country=if c.a==e.profile.code||c.b==e.profile.code||n.alliances.calls.iter().any(|v|v.status=="accepted"&&v.support_campaign==Some(c.id)){e.profile.code.as_str()}else{c.a.as_str()};
            let pa=self.personnel(&c.a);let pb=self.personnel(&c.b);let battles=self.battles.iter().filter(|b|b.campaign==c.id&&b.status=="active").count();
            self.report(hour,Some(c.id),country,format!("Rapport {} / {} : bilan des 14 derniers jours, {:.0} pertes contre {:.0}, {:.0} morts civils. Cumul : {:.0} / {:.0} pertes militaires, {:.0} morts civils. Score {:.1}, {} provinces occupées, {battles} batailles urbaines en cours. Effectifs disponibles : {:.0} / {:.0}. {}",c.a,c.b,(c.losses_a-c.report_losses_a).max(0.),(c.losses_b-c.report_losses_b).max(0.),(c.civilians-c.report_civilians).max(0.),c.losses_a,c.losses_b,c.civilians,c.score,c.occupied.len(),pa,pb,if c.capitulated.is_some(){"Demande de reddition transmise ; les combats continuent jusqu’à un accord signé."}else{"Combats actifs."}));
            let briefing=crate::war_reports::WarBriefing{campaign:c.id,a:c.a.clone(),b:c.b.clone(),from_hour:c.last_report_hour.unwrap_or(c.started_hour),to_hour:hour,period_losses_a:(c.losses_a-c.report_losses_a).max(0.),period_losses_b:(c.losses_b-c.report_losses_b).max(0.),period_civilians:(c.civilians-c.report_civilians).max(0.),losses_a:c.losses_a,losses_b:c.losses_b,civilians:c.civilians,score:c.score,occupied:c.occupied.len(),cities_a:self.cities.iter().filter(|v|v.country==c.b&&v.controller()==c.a).count(),cities_b:self.cities.iter().filter(|v|v.country==c.a&&v.controller()==c.b).count(),battles,current_a:self.army_snapshot(&c.a,hour),current_b:self.army_snapshot(&c.b,hour),war_data:c.war_data.clone(),suspended:!c.active};
            if let Some(report)=self.reports.last_mut(){report.briefing=Some(briefing);}
            let c=&mut self.campaigns[i];c.last_report_hour=Some(hour);c.report_losses_a=c.losses_a;c.report_losses_b=c.losses_b;c.report_civilians=c.civilians;
        }
    }
    /// `index`: optional (ground groups, cities) grids; candidates are filtered exactly as a full scan would.
    pub(crate) fn city_combat(&mut self,c:&Campaign,actor:&str,hour:u64,position:Point,la:f64,lb:f64,index:Option<(&crate::spatial::Grid,&crate::spatial::Grid)>){
        let enemy=if actor==c.a{&c.b}else{&c.a};
        let near_city=|v:&crate::operations::City|v.controller()==enemy&&distance(v.position,position)<90.;
        let closest=|a:&&crate::operations::City,b:&&crate::operations::City|distance(a.position,position).total_cmp(&distance(b.position,position));
        let city=match index{Some((_,cities))=>cities.near(position,90.).into_iter().map(|i|&self.cities[i]).filter(|v|near_city(v)).min_by(closest).cloned(),None=>self.cities.iter().filter(|v|near_city(v)).min_by(closest).cloned()};
        let Some(city)=city else{return;};
        let attacker=|g:&crate::operations::Group|g.country==actor&&g.ready_hour<=hour&&g.personnel>100.&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())&&distance(g.position,city.position)<30.;
        let present=match index{Some((groups,_))=>groups.near(city.position,30.).into_iter().any(|i|attacker(&self.groups[i])),None=>self.groups.iter().any(|g|attacker(g))};
        if !present{return;}
        let index=if let Some(i)=self.battles.iter().position(|b|b.campaign==c.id&&b.city==city.id&&b.attacker==actor&&b.status=="active"){i}else{
            if self.battles.len()>=200{if let Some(i)=self.battles.iter().position(|b|b.status!="active"){self.battles.remove(i);}else{return;}}
            self.mark_first_action(c.id,city.position);
            // Assaut de province : la bataille porte le nom de la province, sa ville principale sert d’objectif.
            let province=self.region_weights.iter().find(|r|r.region_id==city.region_id).map(|r|r.name.clone()).unwrap_or_else(||city.name.clone());
            let id=self.id();self.battles.push(Battle{id,campaign:c.id,city:city.id,name:province.clone(),position:city.position,attacker:actor.into(),defender:enemy.clone(),started_hour:hour,updated_hour:hour,ended_hour:None,status:"active".into(),attackers:0.,defenders:0.,losses_a:0.,losses_b:0.,civilians:0.,siege_hours:0.,pressure_ratio:0.,capture_hours:None});
            self.report(hour,Some(c.id),actor,format!("Assaut sur {} : forces de {} face à {}. La province reste contrôlée par {} tant que l’assaut n’a pas abouti.",province,actor,enemy,enemy));self.battles.len()-1
        };
        let b=&mut self.battles[index];b.losses_a+=la;b.losses_b+=lb;b.updated_hour=hour;
    }
    pub(crate) fn tick_city_battles(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        let campaigns:Vec<_>=self.campaigns.iter().filter(|c|c.active).cloned().collect();
        for c in campaigns{for (actor,enemy) in [(&c.a,&c.b),(&c.b,&c.a)]{
            let mut objectives=std::collections::HashSet::new();
            for g in self.groups.iter().filter(|g|g.country==*actor&&g.ready_hour<=hour&&g.personnel>100.&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())){
                let ordered=g.attack_target.as_ref().filter(|t|t.kind=="city").map(|t|t.id).or_else(||g.ai_plan.as_ref().and_then(|p|p.city));
                let closest=self.cities.iter().filter(|v|v.controller()==enemy&&distance(g.position,v.position)<30.).min_by(|a,b|{
                    let priority=|city:&crate::operations::City|if ordered==Some(city.id){-1.}else{distance(g.position,city.position)};
                    priority(a).total_cmp(&priority(b)).then(a.id.cmp(&b.id))
                });
                if let Some(city)=closest{objectives.insert(city.id);}
            }
            let cities:Vec<_>=self.cities.iter().filter(|v|objectives.contains(&v.id)).cloned().collect();
            for city in cities{self.city_combat(&c,actor,hour,city.position,0.,0.,None);}
        }}
        for i in 0..self.battles.len(){let battle=self.battles[i].clone();if battle.status!="active"{continue;}
            let live=self.campaigns.iter().any(|c|c.id==battle.campaign&&c.active)&&self.cities.iter().any(|v|v.id==battle.city&&v.controller()==battle.defender);
            if !live{let b=&mut self.battles[i];b.status="ended".into();b.ended_hour=Some(hour);continue;}
            // A formation can engage only one city at a time, even in a microstate.
            let local=|country:&str,radius:f64|self.groups.iter().filter(|g|g.country==country&&g.ready_hour<=hour&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())&&distance(g.position,battle.position)<radius).filter(|g|{
                let ordered=g.attack_target.as_ref().filter(|t|t.kind=="city").map(|t|t.id).or_else(||g.ai_plan.as_ref().and_then(|p|p.city));
                let assigned=ordered.filter(|id|self.battles.iter().any(|b|b.city==*id&&b.status=="active"&&(b.attacker==country||b.defender==country)&&distance(g.position,b.position)<radius)).or_else(||self.battles.iter().filter(|b|b.status=="active"&&(b.attacker==country||b.defender==country)&&distance(g.position,b.position)<radius).min_by(|a,b|distance(g.position,a.position).total_cmp(&distance(g.position,b.position)).then(a.id.cmp(&b.id))).map(|b|b.city));
                assigned==Some(battle.city)
            }).fold((0.,0.),|(people,power),g|(people+g.personnel,power+self.battle_power(g,n,e)));
            let (attackers,attack_power)=local(&battle.attacker,30.);
            let (defenders,defense_power)=local(&battle.defender,45.);
            let defense_power=defense_power*1.25;
            let ratio=attack_power/defense_power.max(1.);
            let city_size=self.cities.iter().find(|v|v.id==battle.city).map(|v|(1.+v.population/100_000.).ln()).unwrap_or(0.);
            let duration=capture_duration(attack_power,defense_power,defenders).map(|hours|hours*(1.+city_size.min(3.)*0.35));
            {let b=&mut self.battles[i];b.attackers=attackers;b.defenders=defenders;b.updated_hour=hour;b.pressure_ratio=ratio;b.capture_hours=duration;b.siege_hours=if let Some(hours)=duration{(b.siege_hours+24./hours).min(24.)}else{(b.siege_hours-0.1).max(0.)};}
            if attackers<100.{let b=&mut self.battles[i];b.status="withdrawn".into();b.ended_hour=Some(hour);continue;}
            if defenders>=100.{let available=if battle.defender==e.profile.code{n.demography.population-self.personnel(&battle.defender)-n.military.reserves-1.}else{n.relations.iter().find(|r|r.code==battle.defender).map(|r|r.population-self.personnel(&r.code)-1.).unwrap_or(0.)};let dead=if let Some(city)=self.cities.iter_mut().find(|v|v.id==battle.city){let intensity=((attackers+defenders)/20_000.).sqrt().clamp(0.5,3.);let dead=(city.population*0.012*intensity/24.).min(available.max(0.)).min(city.population);city.population-=dead;city.damage=(city.damage+0.6*intensity/24.).min(100.);dead}else{0.};self.casualties(n,e,&battle.defender,dead,true);self.battles[i].civilians+=dead;if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==battle.campaign){c.civilians+=dead;if c.a==battle.defender{c.war_data.civilians_a+=dead;}else{c.war_data.civilians_b+=dead;}}}
            if self.battles[i].siege_hours>=24.{
                let Some(original)=self.cities.iter().find(|v|v.id==battle.city).map(|city|city.country.clone())else{continue;};
                // Recapturing a third party's city liberates it unless its owner is also an enemy.
                let liberated=original==battle.attacker||!self.fighting(&battle.attacker,&original);
                let city=self.cities.iter_mut().find(|v|v.id==battle.city).unwrap();let region=city.region_id;
                city.controlled_by=if liberated{None}else{Some(battle.attacker.clone())};city.occupied_since=if liberated{None}else{Some(hour)};
                // La prise de l’objectif fait tomber toute la province : les autres villes du défenseur suivent.
                let others:Vec<(u64,bool)>=self.cities.iter().filter(|v|v.region_id==region&&v.id!=battle.city&&v.controller()==battle.defender).map(|v|(v.id,v.country==battle.attacker||!self.fighting(&battle.attacker,&v.country))).collect();
                for (id,free) in others{if let Some(v)=self.cities.iter_mut().find(|v|v.id==id){v.controlled_by=if free{None}else{Some(battle.attacker.clone())};v.occupied_since=if free{None}else{Some(hour)};}}
                let controller=if liberated{original.as_str()}else{battle.attacker.as_str()};
                let secured=self.cities.iter().filter(|v|v.region_id==region).all(|v|v.controller()==controller);
                if secured{self.secure_province(n,battle.campaign,region,controller,&original);}
                let b=&mut self.battles[i];b.status="captured".into();b.ended_hour=Some(hour);
                self.report(hour,Some(battle.campaign),&battle.attacker,format!("{} {} par {} après {} heures d’assaut. {} Les commandants poursuivent vers les provinces voisines.",battle.name,if liberated{"libérée"}else{"prise"},battle.attacker,hour.saturating_sub(battle.started_hour),if secured{"Toute la province passe sous son contrôle."}else{"Une partie de la province reste tenue par un autre belligérant."}));
            }
        }
    }
}

