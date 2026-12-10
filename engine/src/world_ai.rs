//! Utility-based foreign policy: economic pressures, credible threats and mutual interests.
use std::collections::HashMap;
use crate::{world::{World,Pair,WorldWar,seed},nation::Nation,economy::Economy,operations::{distance,equipment}};
impl World {
    pub(crate) fn choose_policies(&mut self,n:&mut Nation,e:&Economy,hour:u64,week:u64){
        let mut power=HashMap::<String,f64>::new();
        for g in n.operations.groups.iter().filter(|g|g.status!="destroyed"&&g.ready_hour<=hour){
            let factor=match g.branch.as_str(){"armor"=>1.8,"cavalry"=>1.4,"infantry"=>1.,"air"=>0.9,"missile"=>0.3,"navy"=>0.15,_=>0.2};
            let readiness=if g.country==e.profile.code{(n.military.policy.readiness/75.).clamp(0.3,1.5)}else{self.governments.iter().find(|v|v.code==g.country).map(|v|v.readiness).unwrap_or(1.)};
            *power.entry(g.country.clone()).or_default()+=g.personnel*factor*(0.2+0.8*(g.equipment/equipment(&g.branch,g.nominal).max(1.)).clamp(0.,1.4))*readiness;
        }
        let actors:Vec<_>=self.governments.iter().enumerate().filter(|(_,g)|hour.saturating_sub(g.last_decision)>=(if g.strategy=="military"{336}else{720})&&seed(&g.code)%4==week%4).map(|(i,_)|i).collect();
        for index in actors{
            let g=self.governments[index].clone();let Some(a)=n.relations.iter().position(|r|r.code==g.code)else{continue;};let actor=n.relations[a].clone();self.governments[index].last_decision=hour;
            let at_war=n.operations.campaigns.iter().any(|c|c.active&&(c.a==g.code||c.b==g.code));
            let deficit=actor.spending_ratio-actor.revenue_ratio;
            let priority=if n.operations.bankrupt(&g.code)||actor.debt/actor.gdp>1.5||deficit>6.{"fiscal"}else if actor.inflation>8.{"inflation"}else if at_war{"military"}else if actor.unemployment>11.{"social"}else if actor.growth<0.{"recovery"}else{g.strategy.as_str()};
            let reason=match priority{"fiscal"=>format!("Dette {:.0} % du PIB ; déficit {:.1} %. Priorité à la solvabilité.",actor.debt/actor.gdp*100.,deficit),"inflation"=>format!("Inflation {:.1} % : limiter les tensions sur les prix.",actor.inflation),"military" if at_war=>"Pays en guerre : préparer les forces tout en finançant les stocks et les renforts.".into(),"social"=>format!("Chômage {:.1} % : soutien à l’emploi et à la formation.",actor.unemployment),"recovery"=>"Récession : soutenir l’activité si la dette permet un investissement.".into(),"trade"=>"Rechercher des débouchés et des partenaires fiables.".into(),"energy"=>"Investir dans les réseaux et les capacités productives.".into(),_=>"Préparer la défense et réduire les risques extérieurs.".into()};
            self.governments[index].priority=priority.into();self.governments[index].reason=reason.clone();
            
            let mut diplomatic=false;
            if !at_war{
                let origin=n.operations.bases.iter().find(|b|b.country==actor.code&&b.health>0.).map(|b|b.position);
                let strength=*power.get(&actor.code).unwrap_or(&0.);
                let mut candidates:Vec<_>=n.relations.iter().enumerate().filter(|(_,r)|r.code!=actor.code).filter_map(|(i,r)|{
                    let destination=n.operations.bases.iter().filter(|b|b.country==r.code&&b.health>0.).min_by(|a,b|origin.map(|p|distance(p,a.position).total_cmp(&distance(p,b.position))).unwrap_or(std::cmp::Ordering::Equal)).map(|b|b.position);
                    let km=origin.zip(destination).map(|(p,q)|distance(p,q)).unwrap_or(10_000.);
                    if km>5000.&&r.continent!=actor.continent{return None;}
                    let pair=self.pairs.iter().find(|p|(p.a==actor.code&&p.b==r.code)||(p.b==actor.code&&p.a==r.code));
                    let trust=pair.map(|p|p.trust).unwrap_or((seed(&format!("{}:{}",actor.code,r.code))%81) as f64-40.);
                    let target_power=*power.get(&r.code).unwrap_or(&0.);
                    let grievance=n.controls.iter().any(|v|v.original==actor.code&&v.owner==r.code);
                    let utility=match g.strategy.as_str(){"military"=>if trust< -15.||grievance{35.+(strength/target_power.max(1.)).min(3.)*12.+if grievance{35.}else{0.}}else{trust*0.5+15.},_=>trust*0.35+(r.gdp/actor.gdp).sqrt().min(4.)*12.+if pair.is_some_and(|p|!p.trade&&!p.sanctions){15.}else{0.}}-km/160.;
                    Some((utility,i,km))
                }).collect();candidates.sort_by(|a,b|b.0.total_cmp(&a.0));
                if let Some((_,b,km))=candidates.first().copied(){
                    let other=n.relations[b].clone();
                    let pi=self.pairs.iter().position(|p|(p.a==actor.code&&p.b==other.code)||(p.b==actor.code&&p.a==other.code)).or_else(||{if self.pairs.len()>=45000{return None;}self.pairs.push(Pair{a:actor.code.clone(),b:other.code.clone(),trust:(seed(&format!("{}:{}",actor.code,other.code))%81) as f64-40.,trade:false,alliance:false,sanctions:false});Some(self.pairs.len()-1)});
                    if let Some(pi)=pi{
                        let pair=self.pairs[pi].clone();let common_union=n.europe.members.iter().any(|m|m.code==actor.code)&&n.europe.members.iter().any(|m|m.code==other.code);
                        let defenders=self.pairs.iter().filter(|p|p.alliance&&!p.sanctions&&(p.a==other.code||p.b==other.code)).map(|p|if p.a==other.code{&p.b}else{&p.a}).take(3).map(|ally|power.get(ally).copied().unwrap_or(0.)*0.35).sum::<f64>();
                        let ratio=strength/(power.get(&other.code).copied().unwrap_or(0.)+defenders).max(1.);
                        let grievance=n.controls.iter().any(|v|v.original==actor.code&&v.owner==other.code);
                        let truce=n.operations.campaigns.iter().any(|c|((c.a==actor.code&&c.b==other.code)||(c.b==actor.code&&c.a==other.code))&&c.ended_hour.is_some_and(|h|hour.saturating_sub(h)<4320));
                        let busy=n.operations.campaigns.iter().any(|c|c.active&&(c.a==other.code||c.b==other.code));
                        let offensive=g.strategy=="military"&&(pair.trust< -35.||grievance)&&strength>=1000.&&ratio>1.05&&km<2200.&&!pair.alliance&&!common_union&&!truce&&!busy&&!n.operations.bankrupt(&actor.code)&&actor.debt/actor.gdp<1.3&&!n.operations.vassals.iter().any(|(v,_)|v==&actor.code)&&n.operations.campaigns.iter().filter(|c|c.active&&c.a!=e.profile.code&&c.b!=e.profile.code).count()<8&&seed(&format!("opportunity:{}:{week}",actor.code))%100<35;
                        if offensive{
                            let target=n.operations.bases.iter().filter(|v|v.country==other.code&&v.health>0.&&n.controls.iter().find(|c|c.region_id==v.region_id).is_none_or(|c|c.owner==other.code)).min_by(|a,b|origin.map(|p|distance(p,a.position).total_cmp(&distance(p,b.position))).unwrap_or(std::cmp::Ordering::Equal)).cloned();
                            if let Some(base)=target{
                                if self.wars.len()>=64{if let Some(i)=self.wars.iter().position(|w|!w.active){self.wars.remove(i);}}
                                if self.wars.len()<64{let id=self.next_id;self.next_id+=1;self.wars.push(WorldWar{id,attacker:actor.code.clone(),defender:other.code.clone(),region_id:base.region_id,region_name:base.name.clone(),started_hour:hour,ended_hour:None,progress:0.,losses:0.,active:true,status:"active".into()});self.pairs[pi].trust=-100.;self.pairs[pi].trade=false;
                                    if pair.trade{n.relations[a].growth-=0.12;n.relations[b].growth-=0.12;}
                                    n.operations.start_campaign(&actor.code,&other.code,base.region_id,base.name.clone(),base.position,hour,"world");
                                    self.record(hour,&actor.code,Some(&other.code),"war",format!("{} attaque {} après estimation des forces, alliances et finances. Avantage estimé {:.1}× ; premier axe {}.",actor.name,other.name,ratio,base.name));diplomatic=true;
                                }
                            }
                        }else if pair.sanctions&&pair.trust> -15.&&!busy{
                            self.pairs[pi].sanctions=false;n.relations[a].growth=(n.relations[a].growth+0.1).min(8.);n.relations[b].growth=(n.relations[b].growth+0.25).min(8.);self.record(hour,&actor.code,Some(&other.code),"detente",format!("{} et {} lèvent leurs sanctions après amélioration du dialogue. Les échanges peuvent reprendre.",actor.name,other.name));diplomatic=true;
                        }else if pair.trust>=10.&&!pair.trade&&!pair.sanctions&&g.strategy!="military"{
                            self.pairs[pi].trade=true;self.pairs[pi].trust=(pair.trust+5.).min(100.);n.relations[a].growth=(n.relations[a].growth+0.12).min(8.);n.relations[b].growth=(n.relations[b].growth+0.12).min(8.);self.record(hour,&actor.code,Some(&other.code),"trade",format!("{} et {} ouvrent des débouchés commerciaux choisis selon leur économie et leur confiance mutuelle.",actor.name,other.name));diplomatic=true;
                        }else if pair.trust>=30.&&!pair.alliance&&!pair.sanctions&&self.pairs.iter().filter(|p|p.alliance&&(p.a==actor.code||p.b==actor.code)).count()<3&&self.pairs.iter().filter(|p|p.alliance&&(p.a==other.code||p.b==other.code)).count()<3{
                            self.pairs[pi].alliance=true;self.record(hour,&actor.code,Some(&other.code),"alliance",format!("{} et {} signent un pacte défensif pour dissuader les offensives ; les interventions seront évaluées selon les moyens disponibles.",actor.name,other.name));diplomatic=true;
                        }else if pair.trust< -60.&&!pair.sanctions&&!common_union&&!pair.trade{
                            self.pairs[pi].sanctions=true;n.relations[a].growth=(n.relations[a].growth-0.1).max(-10.);n.relations[b].growth=(n.relations[b].growth-0.25).max(-10.);self.record(hour,&actor.code,Some(&other.code),"sanctions",format!("{} choisit des sanctions contre {} face aux tensions, en évitant de rompre un accord commercial actif.",actor.name,other.name));diplomatic=true;
                        }else{self.pairs[pi].trust=(pair.trust+if pair.sanctions{3.}else if pair.trade||pair.alliance{2.}else if g.strategy=="military"{if ratio>1.2{-4.}else{2.}}else{4.}).clamp(-100.,100.);}
                    }
                }
            }
            if !diplomatic{
                let r=&mut n.relations[a];let mut cost=0.;
                match priority{
                    "fiscal"=>{if deficit>1.{r.revenue_ratio=(r.revenue_ratio+0.25).min(65.);r.spending_ratio=(r.spending_ratio-0.15).max(10.);r.growth=(r.growth-0.04).max(-10.);r.unemployment=(r.unemployment+0.03).min(35.);}},
                    "inflation"=>{r.inflation=(r.inflation-0.2).max(2.);r.growth=(r.growth-0.03).max(-10.);},
                    "social"=>{cost=r.gdp*0.0003;r.unemployment=(r.unemployment-0.12).max(2.);},
                    "military"=>{cost=r.gdp*0.0002;self.governments[index].readiness=(g.readiness+0.03).min(1.8);},
                    _=>{cost=r.gdp*0.0003;r.growth=(r.growth+0.06).min(5.);r.unemployment=(r.unemployment-0.02).max(2.);}
                }
                r.debt+=cost;
                let name=r.name.clone();self.record(hour,&actor.code,None,priority,format!("{name} adapte sa politique : {reason} Coût supplémentaire engagé : {:.1} millions dans sa monnaie.",cost));
            }
        }
    }
}
