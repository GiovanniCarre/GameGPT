//! Saved decision cooldowns, funded foreign reinforcements and war fatigue.
use serde::{Serialize,Deserialize};
use crate::{operations::{Operations,Group,Treaty,equipment,distance},nation::Nation,economy::Economy};
// Game-scale reserve target: larger economies and populations sustain larger arsenals.
pub(crate) fn missile_reserve_target(gdp:f64,population:f64)->u32{
    (gdp.max(0.)/2500.+population.max(0.)/500_000.).clamp(32.,5_000.) as u32
}

#[derive(Clone,Default,Serialize,Deserialize)]
#[serde(default)]
pub struct CommandState {pub country:String,pub last_supply:Option<u64>,pub last_recruit:Option<u64>,pub last_strike:Option<u64>,pub last_peace:Option<u64>}

impl Operations {
    pub(crate) fn foreign_demobilization(&mut self,n:&Nation,e:&Economy,hour:u64){
        if hour%168!=0{return;}
        for relation in &n.relations{
            let code=&relation.code;
            if code==&e.profile.code||self.campaigns.iter().any(|c|c.active&&(c.a==*code||c.b==*code))||!self.campaigns.iter().any(|c|!c.active&&c.ended_hour.is_some_and(|end|end<=hour)&&(c.a==*code||c.b==*code)){continue;}
            let total=self.personnel(code);
            let strategy=n.world.governments.iter().find(|g|g.code==*code).map(|g|g.strategy.as_str()).unwrap_or("fiscal");
            let target=crate::operations::starting_personnel(code,relation.population)*if strategy=="military"{2.25}else{2.};
            let reduction=((total-target).max(0.)*0.10).min(total);
            if reduction<1.{continue;}
            let ratio=(total-reduction)/total;
            for group in self.groups.iter_mut().filter(|g|g.country==*code&&g.status!="destroyed"){
                group.personnel*=ratio;group.nominal*=ratio;group.equipment*=ratio;
                if group.personnel<1.{group.status="destroyed".into();group.destination=None;group.attack_target=None;group.ai_plan=None;}
            }
            self.report(hour,None,code,format!("Démobilisation progressive : {:.0} militaires retournent à la vie civile après la guerre.",reduction));
        }
    }
    pub(crate) fn command_state(&mut self,country:&str)->Option<usize>{
        if let Some(i)=self.ai_countries.iter().position(|v|v.country==country){return Some(i);}
        if self.ai_countries.len()>=300{return None;}
        self.ai_countries.push(CommandState{country:country.into(),..CommandState::default()});Some(self.ai_countries.len()-1)
    }
    pub(crate) fn foreign_logistics(&mut self,n:&mut Nation,e:&Economy,hour:u64){
        if hour%24!=0{return;}
        let countries:Vec<_>=n.relations.iter().map(|r|r.code.clone()).collect();
        for code in countries{
            let Some(index)=self.command_state(&code)else{continue;};
            if self.ai_countries[index].last_supply.is_none(){self.ai_countries[index].last_supply=Some(hour);continue;}
            if self.ai_countries[index].last_supply.is_some_and(|h|hour.saturating_sub(h)<168){continue;}
            self.ai_countries[index].last_supply=Some(hour);
            let Some(r)=n.relations.iter().find(|r|r.code==code).cloned()else{continue;};
            if self.bankrupt(&code)||r.debt/r.gdp>1.7{continue;}
            let war=self.campaigns.iter().any(|c|c.active&&(c.a==code||c.b==code));
            let surrendered=self.campaigns.iter().any(|c|c.active&&c.capitulated.as_deref()==Some(code.as_str()));
            let occupation=self.territorial_impacts.iter().find(|v|v.country==code).map(|v|v.occupation).unwrap_or(0.);
            let worst_score=self.campaigns.iter().filter(|c|c.active&&(c.a==code||c.b==code)).map(|c|if c.a==code{c.score}else{-c.score}).fold(0_f64,f64::min);
            let emergency=war&&(occupation>=0.25||worst_score<=-50.);
            let threatened=war&&(occupation>=0.05||worst_score<=-20.);
            // Defenders mobilize against the actual forces attacking them, not only
            // against a peacetime army target derived from their own population.
            let attackers:std::collections::HashSet<&str>=self.campaigns.iter().filter(|c|c.active&&c.b==code).map(|c|c.a.as_str()).collect();
            let attacking_personnel=self.groups.iter().filter(|g|attackers.contains(g.country.as_str())&&g.status!="destroyed"&&g.ready_hour<=hour).map(|g|g.personnel).sum::<f64>();
            let defending=!attackers.is_empty();
            let strategy=n.world.governments.iter().find(|g|g.code==code).map(|g|g.strategy.as_str()).unwrap_or("fiscal");
            // After restructuring, access to military funding recovers gradually
            // over the same two years as the sovereign risk premium.
            let recovery=self.finances.iter().find(|f|f.country==code&&f.penalty_until>hour)
                .map(|f|1.-0.6*((f.penalty_until-hour) as f64/17_520.).clamp(0.,1.))
                .unwrap_or(1.);
            let mut budget=r.gdp*(if emergency{0.0015}else if threatened{0.0008}else if war{0.00025}else if strategy=="military"{0.00012}else{0.00006})*(if r.debt/r.gdp>1.3{0.35}else{1.})*recovery*(1.-occupation).clamp(0.,1.)*(if war{0.3}else{1.});let initial=budget;
            let base=self.bases.iter().filter(|b|b.country==code&&b.health>0.&&b.ready_hour<=hour&&n.controls.iter().find(|v|v.region_id==b.region_id).is_none_or(|v|v.owner==code)).max_by(|a,b|a.health.total_cmp(&b.health)).cloned();
            if let Some(base)=base{
                // Foreign supplies are purchased from the same finite resource model.
                for (resource,desired) in [("ammunition",if war{500.}else{200.})]{
                    let price=crate::war_economy::resource_price(resource);
                    let needed=(desired-self.resource_stock(n,&code,resource,&e.profile.code)).max(0.);
                    let amount=needed.min(budget*0.25/price);
                    self.change_stock(n,&code,resource,amount,&e.profile.code);budget-=amount*price;
                }
                if let Some(arsenal)=self.arsenals.iter_mut().find(|a|a.country==code){
                    let threat=self.missions.iter().filter(|m|m.target_country==code&&m.execute_hour+168>=hour).map(|m|m.quantity).sum::<u32>();
                    let reserve=missile_reserve_target(r.gdp,r.population);
                    let target=if war{reserve.saturating_add(reserve/2).saturating_add(threat.min(250)).min(7_500)}else{reserve};
                    let needed=target.saturating_sub(arsenal.missiles);
                    let weekly_limit=if war{400}else{250};
                    let quantity=needed.min((budget*0.6/2.).floor() as u32).min(weekly_limit);arsenal.missiles=arsenal.missiles.saturating_add(quantity).min(100_000);budget-=f64::from(quantity)*2.;
                }
                for g in self.groups.iter_mut().filter(|g|g.country==code&&g.status!="destroyed"&&g.ready_hour<=hour&&distance(g.position,base.position)<180.){
                    let missing=(equipment(&g.branch,g.personnel)-g.equipment).max(0.);let price=match g.branch.as_str(){"infantry"=>0.001,"armor"=>2.5,"air"=>45.,"navy"=>150.,_=>3.};let amount=missing.min((budget*0.5/price).floor()).max(0.);g.equipment+=amount;budget-=amount*price;
                }
                if let Some(b)=self.bases.iter_mut().find(|b|b.id==base.id){let repair=(100.-b.health).min(budget/5.).min(10.);b.health+=repair;budget-=repair*5.;}
                let interval=if defending{168}else{720};
                let recruit_due=self.ai_countries[index].last_recruit.is_none_or(|h|hour.saturating_sub(h)>=interval);
                let trained=self.groups.iter().filter(|g|g.country==code&&g.status!="destroyed").map(|g|g.personnel).sum::<f64>();
                let base_ideal=crate::operations::starting_personnel(&code,r.population)*if emergency{2.5}else if threatened{2.0}else if war{4./3.}else{1.};
                let ideal=if defending{base_ideal.max(attacking_personnel)}else{base_ideal};
                let available_population=r.population*(1.-occupation);
                let room=(available_population*0.03-trained).min(self.army_ceiling(&code,hour)-trained).max(0.);
                let country_count=self.groups.iter().filter(|g|g.country==code&&g.status!="destroyed").count();
                let slots=40_usize.saturating_sub(country_count).min(4096_usize.saturating_sub(self.groups.len()));
                if !surrendered&&recruit_due&&trained<ideal*0.85&&budget>5.&&slots>0{
                    let branch=if emergency||self.groups.iter().filter(|g|g.country==code&&g.status!="destroyed"&&g.branch=="infantry").map(|g|g.personnel).sum::<f64>()<ideal*0.5{"infantry"}else{"armor"};
                    let price=if branch=="infantry"{0.025}else{0.06};
                    let wave_limit=if defending{available_population*0.002}else{available_population*0.0005};
                    let max_group=((trained+room)*0.10).max(100.);
                    let people=((ideal-trained).min(room).min(budget/price).min(wave_limit).min(max_group*slots as f64)/100.).floor()*100.;
                    let group_limit=((trained+people)*0.10).max(100.);let parts=(people/group_limit).ceil() as usize;
                    if people>=100.&&parts<=slots{
                        let formation=if emergency{336}else if threatened{504}else{720};
                        for _ in 0..parts{let unit_people=people/parts as f64;let id=self.id();self.groups.push(Group{id,country:code.clone(),name:format!("Renfort {} #{id}",code),branch:branch.into(),personnel:unit_people,nominal:unit_people,equipment:equipment(branch,unit_people),position:base.position,destination:None,destination_region:None,base_id:base.id,automatic:true,ready_hour:hour+formation,cooldown:hour,status:"training".into(),attack_target:None,stationed_since:None,movement_history:vec![],organization:if emergency{0.6}else if threatened{0.8}else{1.},ai_plan:None});}
                        budget-=people*price;self.ai_countries[index].last_recruit=Some(hour);
                        if emergency||threatened{self.report(hour,None,&code,format!("Mobilisation {} : {:.0} militaires en formation, disponibles dans {} jours. Coût {:.1} millions {} ; effectifs limités par les bases, la population et le budget.",if emergency{"d’urgence"}else{"renforcée"},people,formation/24,people*price,r.currency));}
                    }
                }
            }
            if let Some(r)=n.relations.iter_mut().find(|r|r.code==code){r.debt+=(initial-budget).max(0.);}
        }
    }
    pub(crate) fn war_exhaustion(&self,code:&str,c:&crate::operations::Campaign,n:&Nation,e:&Economy,hour:u64)->f64{
        let (gdp,debt)=if code==e.profile.code{(e.gdp(),e.debt+e.arrears)}else{n.relations.iter().find(|r|r.code==code).map(|r|(r.gdp,r.debt)).unwrap_or((1.,0.))};
        let live=self.groups.iter().filter(|g|g.country==code&&g.ready_hour<=hour&&g.status!="destroyed").map(|g|g.personnel).sum::<f64>();
        let (baseline,losses)=if c.a==code{(&c.war_data.baseline_a,c.losses_a)}else{(&c.war_data.baseline_b,c.losses_b)};
        let nominal=baseline.as_ref().map(|v|v.personnel).unwrap_or(live).max(live+losses).max(1.);
        let score=if c.a==code{c.score}else{-c.score};
        ((1.-live/nominal).max(0.)*55.+(debt/gdp-1.).max(0.)*25.+(-score).max(0.)*0.3+hour.saturating_sub(c.started_hour) as f64/720.*2.+if self.bankrupt(code){25.}else{0.}).clamp(0.,100.)
    }
    pub(crate) fn ai_peace_offers(&mut self,n:&Nation,e:&Economy,hour:u64){
        if hour%24!=0{return;}
        let wars:Vec<_>=self.campaigns.iter().filter(|c|c.active&&(c.a==e.profile.code||c.b==e.profile.code)&&hour.saturating_sub(c.started_hour)>=336).cloned().collect();
        for c in wars{
            let foreign=if c.a==e.profile.code{&c.b}else{&c.a};let fatigue=self.war_exhaustion(foreign,&c,n,e,hour);
            if fatigue<45.{continue;}
            let Some(i)=self.command_state(foreign)else{continue;};if self.ai_countries[i].last_peace.is_some_and(|h|hour.saturating_sub(h)<720){continue;}
            if self.treaties.iter().any(|t|["pending","awaiting_player"].contains(&t.status.as_str())&&((t.a==c.a&&t.b==c.b)||(t.a==c.b&&t.b==c.a))){continue;}
            if self.treaties.len()>=80{if let Some(i)=self.treaties.iter().position(|t|!["pending","awaiting_player"].contains(&t.status.as_str())){self.treaties.remove(i);}else{continue;}}
            let id=self.id();self.treaties.push(Treaty{id,result:None,army_limit:None,restriction_until:None,a:c.a.clone(),b:c.b.clone(),proposer:foreign.clone(),terms:"ceasefire".into(),region_ids:vec![],claims:vec![],amount:0.,proposed_hour:hour,answer_hour:hour,status:"awaiting_player".into(),reason:format!("Le gouvernement adverse demande un cessez-le-feu face aux pertes et à la pression financière (épuisement {:.0}/100). Les combats continuent jusqu’à un accord.",fatigue)});self.ai_countries[i].last_peace=Some(hour);
            self.report(hour,Some(c.id),&e.profile.code,format!("{} propose un cessez-le-feu négocié. Acceptez, refusez ou proposez d’autres conditions dans Défense → Paix et territoires.",foreign));
        }
    }
}



