//! Local deterministic command decisions; player orders always take priority.
use std::collections::HashMap;
use serde::{Deserialize,Serialize};
use crate::{operations::{Operations,Group,Point,distance,equipment},nation::Nation,economy::Economy,spatial::Grid};

#[derive(Clone,Serialize,Deserialize)]
pub struct Plan {pub mission:String,pub reason:String,pub campaign:Option<u64>,pub city:Option<u64>,pub position:Point,pub region:Option<u32>,pub decided_hour:u64,pub review_hour:u64}

pub fn combat_power(g:&Group,n:&Nation,e:&Economy)->f64{
    let material=(g.equipment/equipment(&g.branch,g.nominal).max(1.)).clamp(0.15,1.4);
    let readiness=if g.country==e.profile.code{(e.services[3]/100.).clamp(0.35,1.3)*(n.military.policy.readiness/75.).clamp(0.3,1.4)}
        else{n.world.governments.iter().find(|v|v.code==g.country).map(|v|v.readiness).unwrap_or(1.).clamp(0.5,1.8)};
    let branch=match g.branch.as_str(){"armor"=>1.8,"air"=>2.5,"navy"=>1.4,"infantry"=>1.,_=>0.35};
    let research=if g.country==e.profile.code&&n.development.has("network_warfare"){1.1}else{1.};
    g.personnel*branch*(0.2+0.8*material)*readiness*research
}
#[derive(Default)]
struct ForceIndex{
    power:Vec<f64>,grid:Grid,
    ready_by_country:HashMap<String,Vec<usize>>,ground_by_country:HashMap<String,Vec<usize>>,
    cities_by_country:HashMap<String,Vec<usize>>,cities_by_controller:HashMap<String,Vec<usize>>,
    city_index:HashMap<u64,usize>,city_regions:std::collections::HashSet<u32>,
}
impl ForceIndex{
    fn ready(&self,country:&str)->&[usize]{self.ready_by_country.get(country).map(Vec::as_slice).unwrap_or(&[])}
    fn ground(&self,country:&str)->&[usize]{self.ground_by_country.get(country).map(Vec::as_slice).unwrap_or(&[])}
    fn cities_of(&self,country:&str)->&[usize]{self.cities_by_country.get(country).map(Vec::as_slice).unwrap_or(&[])}
    fn controlled_by(&self,country:&str)->&[usize]{self.cities_by_controller.get(country).map(Vec::as_slice).unwrap_or(&[])}
}
fn ground(g:&Group)->bool{["infantry","armor"].contains(&g.branch.as_str())}
fn point_between(a:Point,b:Point,f:f64)->Point{let dx=(b[0]-a[0]+540.).rem_euclid(360.)-180.;[(a[0]+dx*f+540.).rem_euclid(360.)-180.,a[1]+(b[1]-a[1])*f]}

impl Operations {
    pub(crate) fn battle_power(&self,g:&Group,n:&Nation,e:&Economy)->f64{
        // Apply the same stock penalties to every country, including the player.
        let ammunition=self.resource_stock(n,&g.country,"ammunition",&e.profile.code);
        let supply=(ammunition/10.).clamp(0.,1.);
        combat_power(g,n,e)*(0.3+0.7*supply)
    }
    pub(crate) fn allied(&self,a:&str,b:&str,n:&Nation,e:&Economy)->bool{
        if a==b{return true;}if self.fighting(a,b){return false;}
        if a==e.profile.code{return n.relations.iter().any(|r|r.code==b&&r.alliance&&!r.sanctions);}
        if b==e.profile.code{return n.relations.iter().any(|r|r.code==a&&r.alliance&&!r.sanctions);}
        n.world.pairs.iter().any(|p|p.alliance&&!p.sanctions&&((p.a==a&&p.b==b)||(p.b==a&&p.a==b)))
    }
    pub(crate) fn ready_power(&self,country:&str,n:&Nation,e:&Economy,hour:u64)->f64{
        self.groups.iter().filter(|g|g.country==country&&g.ready_hour<=hour&&g.status!="destroyed").map(|g|self.battle_power(g,n,e)*if ground(g){1.}else{0.35}).sum()
    }
    /// battle_power of every group, indexed like `self.groups`; stocks are read once per country.
    pub(crate) fn group_powers(&self,n:&Nation,e:&Economy)->Vec<f64>{
        let mut supply=HashMap::<&str,f64>::new();
        self.groups.iter().map(|g|{
            let s=*supply.entry(g.country.as_str()).or_insert_with(||(self.resource_stock(n,&g.country,"ammunition",&e.profile.code)/10.).clamp(0.,1.));
            combat_power(g,n,e)*(0.3+0.7*s)
        }).collect()
    }
    /// Snapshot for one AI pass. Valid while positions, strength and readiness are unchanged.
    fn force_index(&self,n:&Nation,e:&Economy,hour:u64)->ForceIndex{
        let mut ix=ForceIndex{power:self.group_powers(n,e),..ForceIndex::default()};
        let live=|g:&Group|g.ready_hour<=hour&&g.status!="destroyed";
        ix.grid=Grid::new(self.groups.iter().enumerate().filter(|(_,g)|live(g)).map(|(i,g)|(i,g.position)));
        for (i,g) in self.groups.iter().enumerate().filter(|(_,g)|live(g)){
            ix.ready_by_country.entry(g.country.clone()).or_default().push(i);
            if ground(g){ix.ground_by_country.entry(g.country.clone()).or_default().push(i);}
        }
        for (i,c) in self.cities.iter().enumerate(){
            ix.cities_by_country.entry(c.country.clone()).or_default().push(i);
            ix.cities_by_controller.entry(c.controller().to_owned()).or_default().push(i);
            ix.city_index.entry(c.id).or_insert(i);
            ix.city_regions.insert(c.region_id);
        }
        ix
    }
    fn local_power(&self,ix:&ForceIndex,country:&str,position:Point,radius:f64,land_only:bool)->f64{
        ix.grid.near(position,radius).into_iter().filter(|&j|{let g=&self.groups[j];g.country==country&&(!land_only||ground(g))&&distance(g.position,position)<radius}).map(|j|ix.power[j]).sum()
    }
    /// Live check: destination regions change while the AI pass assigns plans.
    fn approaching(&self,enemy_land:&[usize],city:&crate::operations::City)->bool{
        enemy_land.iter().any(|&j|self.threatens(j,city))
    }
    fn threatens(&self,j:usize,city:&crate::operations::City)->bool{
        let other=&self.groups[j];let d=distance(other.position,city.position);
        d<180.||(other.destination_region==Some(city.region_id)&&d<400.)
    }
    fn safe_base(&self,ix:&ForceIndex,g:&Group,power:f64,enemies:&[String],n:&Nation,hour:u64)->Option<(Point,u32)>{
        self.bases.iter().filter(|b|b.country==g.country&&b.health>20.&&b.ready_hour<=hour&&n.controls.iter().find(|v|v.region_id==b.region_id).is_none_or(|v|v.owner==g.country)).min_by(|a,b|{
            let cost=|p:Point|distance(g.position,p)+enemies.iter().map(|enemy|self.local_power(ix,enemy,p,180.,true)/power.max(1.)*1200.).sum::<f64>();cost(a.position).total_cmp(&cost(b.position))
        }).map(|b|(b.position,b.region_id))
    }
    pub(crate) fn automatic_orders(&mut self,n:&Nation,e:&Economy,hour:u64){
        let mut enemies_by_country=HashMap::<String,Vec<String>>::new();
        for c in self.campaigns.iter().filter(|c|c.active){
            enemies_by_country.entry(c.a.clone()).or_default().push(c.b.clone());
            enemies_by_country.entry(c.b.clone()).or_default().push(c.a.clone());
        }
        // Positions, strength and readiness do not change during this pass: index them once.
        let ix=self.force_index(n,e,hour);
        let ready_power=|country:&str|ix.ready(country).iter().map(|&j|ix.power[j]*if ground(&self.groups[j]){1.}else{0.35}).sum::<f64>();
        // The strongest opposing army is the main front; reserve roughly 75% of
        // available player ground personnel for it, choosing the nearest formations.
        let primary=self.campaigns.iter().filter(|c|c.active&&(c.a==e.profile.code||c.b==e.profile.code)).max_by(|a,b|{
            let enemy_a=if a.a==e.profile.code{a.b.as_str()}else{a.a.as_str()};
            let enemy_b=if b.a==e.profile.code{b.b.as_str()}else{b.a.as_str()};
            ready_power(enemy_a).total_cmp(&ready_power(enemy_b))
        });
        let mut priority_groups=std::collections::HashSet::<u64>::new();
        if let Some(c)=primary{
            let enemy=if c.a==e.profile.code{&c.b}else{&c.a};
            let mut units:Vec<_>=self.groups.iter().filter(|g|g.country==e.profile.code&&g.automatic&&ground(g)&&g.status!="destroyed"&&g.ready_hour<=hour&&g.cooldown<=hour&&g.personnel>=100.).collect();
            let nearest=|g:&Group|self.bases.iter().filter(|b|b.country==*enemy&&b.health>0.).map(|b|distance(g.position,b.position)).fold(f64::INFINITY,f64::min);
            units.sort_by(|a,b|nearest(a).total_cmp(&nearest(b)).then(a.id.cmp(&b.id)));
            let total=units.iter().map(|g|g.personnel).sum::<f64>();let mut allocated=0.;
            for g in units{if allocated<total*0.75{priority_groups.insert(g.id);allocated+=g.personnel;}}
        }
        let primary_id=primary.map(|c|c.id);
        // Reserve part of each country's automatic ground forces to retake occupied home cities.
        let mut liberators=std::collections::HashSet::<u64>::new();
        let mut liberation_assignments=HashMap::<u64,usize>::new();
        for (country,enemies) in &enemies_by_country{
            let occupied:Vec<_>=self.cities.iter().filter(|city|city.country==*country&&enemies.iter().any(|enemy|city.controller()==enemy)).collect();
            if occupied.is_empty(){continue;}
            let mut candidates:Vec<_>=self.groups.iter().filter(|g|g.country==*country&&g.automatic&&ground(g)&&g.status!="destroyed"&&g.ready_hour<=hour&&g.cooldown<=hour&&g.personnel>=100.).collect();
            let nearest=|g:&Group|occupied.iter().map(|city|distance(g.position,city.position)).fold(f64::INFINITY,f64::min);
            let continuing=|g:&Group|g.ai_plan.as_ref().is_some_and(|p|p.mission=="defend"&&hour<p.review_hour&&p.city.is_some_and(|id|occupied.iter().any(|city|city.id==id)));
            candidates.sort_by(|a,b|continuing(b).cmp(&continuing(a)).then(nearest(a).total_cmp(&nearest(b))).then(a.id.cmp(&b.id)));
            let target=candidates.iter().map(|g|g.personnel).sum::<f64>()*0.1;let mut assigned=0.;
            for g in candidates{
                if assigned+g.personnel>target{continue;}
                liberators.insert(g.id);assigned+=g.personnel;
            }
        }
        let mut commitments=HashMap::<(String,u64),f64>::new();
        let mut assigned_city=HashMap::<u64,u64>::new();
        // Include existing and manual approaches so the AI does not ignore promised reinforcements.
        for (index,g) in self.groups.iter().enumerate().filter(|(_,g)|ground(g)&&g.status!="destroyed"&&g.ready_hour<=hour){
            let city=if g.automatic{g.ai_plan.as_ref().filter(|p|["advance","defend","regroup"].contains(&p.mission.as_str())).and_then(|p|p.city)}else{g.destination.and_then(|point|self.cities.iter().find(|c|distance(c.position,point)<2.).map(|c|c.id))};
            if let Some(city)=city{*commitments.entry((g.country.clone(),city)).or_default()+=ix.power[index];assigned_city.insert(g.id,city);}
        }
        let mut intercept_commitments=HashMap::<u64,f64>::new();
        let mut order:Vec<_>=(0..self.groups.len()).collect();order.sort_by_key(|i|if ground(&self.groups[*i]){0}else{1});
        for i in order{
            let current=&self.groups[i];if !current.automatic||current.personnel<100.||current.ready_hour>hour||current.status=="destroyed"||current.cooldown>hour{continue;}
            let enemies=enemies_by_country.get(&current.country).cloned().unwrap_or_default();
            if enemies.is_empty()&&current.ai_plan.as_ref().is_some_and(|p|p.mission=="consolidate"&&hour<p.review_hour){self.apply_ai_plan(i,hour);continue;}
            if enemies.is_empty()&&current.ai_plan.as_ref().is_some_and(|p|p.campaign.is_none()&&p.mission!="recover"&&hour<p.review_hour){self.apply_ai_plan(i,hour);continue;}
            let g=current.clone();
            let power=ix.power[i];
            let danger=enemies.iter().map(|v|self.local_power(&ix,v,g.position,90.,true)).sum::<f64>();
            let friendly=self.local_power(&ix,&g.country,g.position,150.,true).max(power);
            let battered=g.personnel/g.nominal.max(1.)<0.35;
            let emergency=ground(&g)&&(battered||danger>friendly*2.5);
            let home_threatened=!enemies.is_empty()&&ground(&g)&&danger>friendly*0.8&&ix.cities_of(&g.country).iter().map(|&ci|&self.cities[ci]).any(|city|city.controller()==g.country&&enemies.iter().any(|enemy|self.approaching(ix.ground(enemy),city)));
            if liberators.contains(&g.id)&&!emergency{
                let city=g.ai_plan.as_ref().filter(|p|p.mission=="defend"&&hour<p.review_hour)
                    .and_then(|p|p.city).and_then(|id|self.cities.iter().find(|city|city.id==id&&city.country==g.country&&enemies.iter().any(|enemy|city.controller()==enemy)))
                    .or_else(||self.cities.iter().filter(|city|city.country==g.country&&enemies.iter().any(|enemy|city.controller()==enemy))
                    .min_by(|a,b|{
                        let score=|city:&crate::operations::City|distance(g.position,city.position)+*liberation_assignments.get(&city.id).unwrap_or(&0) as f64*60.;
                        score(a).total_cmp(&score(b)).then(a.id.cmp(&b.id))
                    }));
                if let Some(city)=city{
                    let city_id=city.id;let position=city.position;let region=city.region_id;let name=city.name.clone();let controller=city.controller().to_owned();
                    let campaign=self.campaigns.iter().find(|c|c.active&&((c.a==g.country&&c.b==controller)||(c.b==g.country&&c.a==controller))).map(|c|c.id);
                    *liberation_assignments.entry(city_id).or_default()+=1;
                    let review_hour=g.ai_plan.as_ref().filter(|p|p.mission=="defend"&&p.city==Some(city_id)&&hour<p.review_hour).map(|p|p.review_hour).unwrap_or(hour+6);
                    self.groups[i].ai_plan=Some(Plan{mission:"defend".into(),reason:format!("Libérer {name}, territoire national occupé."),campaign,city:Some(city_id),position,region:Some(region),decided_hour:hour,review_hour});
                    self.apply_ai_plan(i,hour);continue;
                }
            }
            // Engage nearby enemy ground formations before pursuing territorial objectives.
            // Re-evaluate the moving target every hour, and keep manual orders untouched.
            let city_battle=g.ai_plan.as_ref().and_then(|p|p.city).is_some_and(|id|self.battles.iter().any(|b|b.city==id&&b.attacker==g.country&&b.status=="active"&&distance(g.position,b.position)<30.));
            if ground(&g)&&!emergency&&!city_battle{
                let target=enemies.iter().flat_map(|enemy|ix.ground(enemy).iter().copied())
                    .filter(|&j|distance(g.position,self.groups[j].position)<=250.&&intercept_commitments.get(&self.groups[j].id).copied().unwrap_or(0.)<ix.power[j].max(1.)*2.)
                    .min_by(|&a,&b|{
                        let score=|j:usize|{
                            let enemy=&self.groups[j];let previous=g.ai_plan.as_ref().is_some_and(|p|p.mission=="intercept"&&p.reason==format!("Engager les forces ennemies : {}.",enemy.name));
                            distance(g.position,enemy.position)-if previous{40.}else{0.}
                        };
                        score(a).total_cmp(&score(b)).then(self.groups[a].id.cmp(&self.groups[b].id))
                    });
                if let Some(j)=target{
                    let enemy=&self.groups[j];let target_position=enemy.position;let target_name=enemy.name.clone();
                    let allied_power=self.local_power(&ix,&g.country,target_position,150.,true).max(power);
                    let opposing_power=enemies.iter().map(|country|self.local_power(&ix,country,target_position,90.,true)).sum::<f64>();
                    if allied_power>=opposing_power*0.8{
                        let campaign=self.campaigns.iter().find(|c|c.active&&((c.a==g.country&&c.b==enemy.country)||(c.b==g.country&&c.a==enemy.country))).map(|c|c.id);
                        let position=if distance(g.position,target_position)<=40.{g.position}else{target_position};
                        *intercept_commitments.entry(enemy.id).or_default()+=power;
                        self.groups[i].ai_plan=Some(Plan{mission:"intercept".into(),reason:format!("Engager les forces ennemies : {}.",target_name),campaign,city:None,position,region:None,decided_hour:hour,review_hour:hour+1});
                        self.apply_ai_plan(i,hour);continue;
                    }
                }
            }
            let previous_valid=g.ai_plan.as_ref().is_some_and(|p|(p.mission!="recover"||battered)&&hour<p.review_hour&&(p.campaign.is_some()||enemies.is_empty())&&p.campaign.is_none_or(|id|self.campaigns.iter().any(|c|c.id==id&&c.active))&&p.city.is_none_or(|id|ix.city_index.get(&id).is_some_and(|&ci|p.mission!="advance"||self.fighting(&g.country,self.cities[ci].controller())))&&(!emergency||p.mission=="recover")&&(!home_threatened||!["advance","regroup"].contains(&p.mission.as_str())));
            if previous_valid{self.apply_ai_plan(i,hour);continue;}
            if let Some(old)=assigned_city.get(&g.id){
                if let Some(v)=commitments.get_mut(&(g.country.clone(),*old)){*v=(*v-power).max(0.);}
            }
            let home=if enemies.is_empty()&&!battered{self.planned_garrison(g.id,n).or_else(||self.safe_base(&ix,&g,power,&enemies,n,hour))}else{self.safe_base(&ix,&g,power,&enemies,n,hour)};
            let mut plan=home.map(|(p,r)|Plan{mission:if battered{"recover"}else{"garrison"}.into(),reason:if battered{"Repli vers une base pour une unité aux effectifs très réduits."}else{"Protection de la base et réserve disponible."}.into(),campaign:None,city:None,position:p,region:Some(r),decided_hour:hour,review_hour:hour+24});
            if !enemies.is_empty()&&!emergency{
                if ground(&g){
                    let max_pop=ix.cities_of(&g.country).iter().map(|&ci|self.cities[ci].population).fold(1_f64,f64::max);
                    let mut best:Option<(f64,Plan)>=None;
                    let mut best_offense:Option<(f64,Plan)>=None;
                    let mut best_primary:Option<(f64,Plan)>=None;
                    let mut best_secondary:Option<(f64,Plan)>=None;
                    let mut best_primary_offense:Option<(f64,Plan)>=None;
                    for c in self.campaigns.iter().filter(|c|c.active&&(c.a==g.country||c.b==g.country)){
                        let enemy=if c.a==g.country{&c.b}else{&c.a};
                        let enemy_land=ix.ground(enemy);
                        // Keep every threatened friendly city, but bound expensive offensive scoring.
                        let mut objectives:Vec<_>=ix.controlled_by(enemy).iter().map(|&ci|&self.cities[ci]).filter(|v|v.country!=g.country).collect();
                        // Advance through nearby objectives before targeting cities deep behind the front.
                        let nearest=objectives.iter().map(|city|distance(g.position,city.position)).fold(f64::INFINITY,f64::min);
                        objectives.retain(|city|distance(g.position,city.position)<=nearest+50.);
                        objectives.sort_by(|a,b|{
                            let priority=|city:&crate::operations::City|distance(g.position,city.position)/35.-(city.population/max_pop).sqrt().clamp(0.,2.)*25.;
                            priority(a).total_cmp(&priority(b))
                        });objectives.truncate(32);
                        objectives.extend(ix.cities_of(&g.country).iter().map(|&ci|&self.cities[ci]).filter(|v|v.controller()==enemy||self.approaching(enemy_land,v)));
                        for city in objectives{
                            let defense=city.country==g.country;
                            let approaching=self.approaching(enemy_land,city);
                            let liberated=defense&&city.controller()==enemy;
                            if defense&&!approaching&&!liberated{continue;}
                            if !defense&&city.controller()!=enemy{continue;}
                            let enemy_power=if defense{enemy_land.iter().filter(|&&j|self.threatens(j,city)).map(|&j|ix.power[j]).sum::<f64>()}else{self.local_power(&ix,enemy,city.position,60.,true)};
                            let assigned=*commitments.get(&(g.country.clone(),city.id)).unwrap_or(&0.);
                            let here=(self.local_power(&ix,&g.country,city.position,120.,true)-if distance(g.position,city.position)<120.{power}else{0.}).max(0.);
                            if defense&&!liberated&&assigned>=enemy_power.max(power)*2.{continue;}
                            let near_reinforcements=ix.ground(&g.country).iter().filter(|&&j|{let v=&self.groups[j];j!=i&&v.ai_plan.as_ref().is_some_and(|p|p.city==Some(city.id))&&(distance(v.position,city.position)<350.||distance(v.position,g.position)<150.)}).map(|&j|ix.power[j]).sum::<f64>();
                            let ratio=(power+near_reinforcements.max(here))/enemy_power.max(100.);
                            let importance=(city.population/max_pop).sqrt().clamp(0.,2.);
                            let travel=distance(g.position,city.position);
                            let base=self.bases.iter().any(|b|b.country==*enemy&&b.health>0.&&distance(b.position,city.position)<80.);
                            let support=ix.grid.near(city.position,150.).into_iter().filter(|&j|{let v=&self.groups[j];v.country!=g.country&&ground(v)&&distance(v.position,city.position)<150.&&self.fighting(&v.country,enemy)&&self.allied(&g.country,&v.country,n,e)}).map(|j|ix.power[j]).sum::<f64>();
                            let ratio=ratio+support/enemy_power.max(100.);
                            let overload=assigned/(enemy_power.max(power)*1.3);
                            let siege=self.battles.iter().find(|b|b.city==city.id&&b.status=="active"&&b.attacker==g.country).map(|b|b.siege_hours).unwrap_or(0.);
                            let concentration=if !defense&&ratio<1.3{(assigned/enemy_power.max(100.)).min(1.)*55.}else{0.};
                            let defense_priority=if liberated{110.}else if ratio<1.5{100.}else{35.};
                            let value=(if defense{defense_priority}else{65.})+importance*25.+concentration+if liberated{35.}else{0.}+if base{10.}else{0.}+siege.min(24.)+if travel<30.&&self.battles.iter().any(|b|b.city==city.id&&b.attacker==g.country&&b.status=="active"){80.}else{0.}-travel/10.-overload*35.-(1.15-ratio).max(0.)*80.;
                            let rally=!defense&&enemy_power>100.&&ratio<1.15;
                            let (position,region,mission,reason)=if rally{
                                // Gather near the chosen objective, not at a remote base forever.
                                let point=ix.ready(&g.country).iter().filter(|&&j|j!=i).map(|&j|&self.groups[j]).filter_map(|other|other.ai_plan.as_ref().filter(|p|p.city==Some(city.id)&&p.mission=="regroup").map(|p|(other.id,p.position))).min_by_key(|(id,_)|*id).map(|(_,position)|position).unwrap_or_else(||point_between(city.position,g.position,(60./travel.max(1.)).min(1.)));let region=Some(city.region_id);
                                (point,region,"regroup",format!("Regroupement avant {} : défense estimée trop forte pour une attaque isolée ({ratio:.1}×).",city.name))
                            }else{(city.position,Some(city.region_id),if defense{"defend"}else{"advance"},format!("{} {} : priorité urbaine, menace et renforts évalués ; rapport de forces local {ratio:.1}×.",if defense{"Défendre / libérer"}else{"Prendre"},city.name))};
                            let candidate=Plan{mission:mission.into(),reason,campaign:Some(c.id),city:Some(city.id),position,region,decided_hour:hour,review_hour:hour+6};
                            if Some(c.id)==primary_id{
                                if best_primary.as_ref().is_none_or(|(score,_)|value>*score){best_primary=Some((value,candidate.clone()));}
                                if !defense&&ratio>=1.5&&travel<=400.&&best_primary_offense.as_ref().is_none_or(|(score,_)|value>*score){best_primary_offense=Some((value,candidate.clone()));}
                            }else if best_secondary.as_ref().is_none_or(|(score,_)|value>*score){best_secondary=Some((value,candidate.clone()));}
                            if !defense&&ratio>=1.5&&travel<=400.&&best_offense.as_ref().is_none_or(|(score,_)|value>*score){best_offense=Some((value,candidate.clone()));}
                            if best.as_ref().is_none_or(|(score,_)|value>*score){best=Some((value,candidate));}
                        }
                    }
                    // Keep some player formations advancing while others recover occupied territory.
                    // Do not interrupt a liberation already underway or override manual orders.
                    let liberating=g.ai_plan.as_ref().and_then(|p|p.city).is_some_and(|id|self.battles.iter().any(|b|b.city==id&&b.attacker==g.country&&b.status=="active"&&distance(g.position,b.position)<30.));
                    let attack_detachment=g.country==e.profile.code&&g.id%3==0&&!liberating;
                    let chosen=if g.country==e.profile.code&&!liberating&&primary_id.is_some(){
                        if priority_groups.contains(&g.id){if attack_detachment{best_primary_offense.or(best_primary).or(best)}else{best_primary.or(best)}}
                        else{best_secondary.or(best)}
                    }else if attack_detachment{best_offense.or(best)}else{best};
                    if let Some((_,p))=chosen{if let Some(city)=p.city{*commitments.entry((g.country.clone(),city)).or_default()+=power;}plan=Some(p);}
                    else if let Some(c)=self.campaigns.iter().find(|c|c.active&&(c.a==g.country||c.b==g.country)){
                        let enemy=if c.a==g.country{&c.b}else{&c.a};
                        if let Some((p,r))=self.region_weights.iter().filter(|r|!ix.city_regions.contains(&r.region_id)&&n.controls.iter().find(|v|v.region_id==r.region_id).map(|v|v.owner.as_str()).unwrap_or(&r.country)==enemy).filter_map(|r|r.position.map(|p|(p,r.region_id))).min_by(|a,b|distance(g.position,a.0).total_cmp(&distance(g.position,b.0))){plan=Some(Plan{mission:"advance".into(),reason:"Sécuriser un secteur rural sans ville suivie.".into(),campaign:Some(c.id),city:None,position:p,region:Some(r),decided_hour:hour,review_hour:hour+6});}
                    }
                }else if g.branch!="navy"{
                    let lead=ix.ground(&g.country).iter().map(|&j|&self.groups[j]).filter(|v|v.automatic).filter_map(|v|v.ai_plan.as_ref().filter(|p|p.campaign.is_some()&&["advance","defend"].contains(&p.mission.as_str())).map(|p|(v,p))).min_by(|a,b|distance(g.position,a.1.position).total_cmp(&distance(g.position,b.1.position)));
                    if let Some((_,p))=lead{
                        let target=p.position;let origin=home.map(|h|h.0).unwrap_or(g.position);let d=distance(target,origin);
                        let position=point_between(target,origin,((if g.branch=="anti_missile"{60.}else{160.})/d.max(1.)).min(1.));
                        plan=Some(Plan{mission:if g.branch=="anti_missile"{"air_defense"}else{"support"}.into(),reason:if g.branch=="anti_missile"{"Couvrir les troupes et les villes sur le front."}else{"Appui à distance du front, en conservant une position de repli."}.into(),campaign:p.campaign,city:p.city,position,region:p.region,decided_hour:hour,review_hour:hour+6});
                    }
                }
            }
            if let Some(p)=plan{self.groups[i].ai_plan=Some(p);self.apply_ai_plan(i,hour);}
        }
        for c in &mut self.campaigns{c.front_regions.clear();for g in &self.groups{if let Some(p)=&g.ai_plan{if g.automatic&&p.campaign==Some(c.id)&&g.status!="destroyed"{if let Some(region)=p.region{if !c.front_regions.contains(&region){c.front_regions.push(region);}}}}}for g in self.groups.iter().filter(|g|!g.automatic&&(g.country==c.a||g.country==c.b)&&g.status!="destroyed"){if let Some(region)=g.destination_region{if !c.front_regions.contains(&region){c.front_regions.push(region);}}}}
    }
    fn apply_ai_plan(&mut self,index:usize,hour:u64){
        let g=&mut self.groups[index];let Some(p)=g.ai_plan.as_ref()else{return;};
        if distance(g.position,p.position)>1.{g.destination=Some(p.position);g.destination_region=p.region;g.stationed_since=None;g.status="moving".into();}
        else{g.destination=None;g.destination_region=p.region;g.stationed_since.get_or_insert(hour);g.status=match p.mission.as_str(){"recover"=>"recovering","regroup"=>"regrouping","defend"=>"defending","advance"|"intercept"=>"attacking",_=>"ready"}.into();}
    }
    pub(crate) fn ai_strikes(&mut self,n:&mut Nation,e:&mut Economy,actor:&str,hour:u64){
        if self.bankrupt(actor){return;}
        let stock=self.arsenals.iter().find(|a|a.country==actor).map(|a|a.missiles).unwrap_or(0);if stock<1{return;}
        let enemies:std::collections::HashSet<String>=self.campaigns.iter().filter(|c|c.active&&(c.a==actor||c.b==actor)).map(|c|if c.a==actor{c.b.clone()}else{c.a.clone()}).collect();
        if enemies.is_empty(){return;}
        let shooters:Vec<_>=self.groups.iter().filter(|g|g.country==actor&&g.automatic&&["missile","air","navy"].contains(&g.branch.as_str())&&g.ready_hour<=hour&&g.cooldown<=hour&&g.status!="destroyed"&&g.equipment>=1.).cloned().collect();
        for g in shooters{
            let range=(match g.branch.as_str(){"missile"=>3500.,"air"=>1800.,_=>900.})*if actor==e.profile.code&&n.development.has("advanced_propulsion"){1.2}else{1.};
            let cover=|target:&str,point:Point|self.groups.iter().filter(|v|v.country==target&&v.branch=="anti_missile"&&v.status!="destroyed"&&v.ready_hour<=hour&&distance(v.position,point)<if target==e.profile.code&&n.development.has("integrated_air_defense"){350.}else{250.}).map(|v|v.equipment).sum::<f64>();
            let mut victims:Vec<(f64,&str,u64,f64,String)>=vec![];
            for v in self.groups.iter().filter(|v|enemies.contains(&v.country)&&v.personnel>100.&&v.status!="destroyed"&&v.ready_hour<=hour&&distance(v.position,g.position)<=range){
                victims.push((distance(g.position,v.position),"group",v.id,cover(&v.country,v.position),v.country.clone()));
            }
            for b in self.bases.iter().filter(|b|enemies.contains(&b.country)&&b.health>0.&&distance(b.position,g.position)<=range&&n.controls.iter().find(|v|v.region_id==b.region_id).is_none_or(|v|v.owner==b.country)){
                victims.push((distance(g.position,b.position),"base",b.id,cover(&b.country,b.position),b.country.clone()));
            }
            victims.sort_by(|a,b|a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
            let Some((_,kind,id,defense,_target))=victims.first().cloned()else{continue;};
            let available=self.arsenals.iter().find(|a|a.country==actor).map(|a|a.missiles).unwrap_or(0);
            let quantity=(2+(defense*0.25).ceil() as u32).min(8).min(available);
            if quantity>0{let _=self.order_strike(n,e,actor,g.id,kind,id,quantity,hour);}
        }
    }
}
