use crate::{operations::{Operations,Campaign,distance,advance_toward},nation::Nation,economy::Economy};
impl Operations{
    pub fn start_campaign(&mut self,a:&str,b:&str,region_id:u32,region_name:String,objective:[f64;2],hour:u64,source:&str){
        if !self.initialized||self.fighting(a,b)||self.campaigns.iter().any(|c|((c.a==a&&c.b==b)||(c.a==b&&c.b==a))&&c.ended_hour.is_some_and(|h|hour.saturating_sub(h)<720)){return;}
        if self.campaigns.len()>=128{if let Some(i)=self.campaigns.iter().position(|c|!c.active){self.campaigns.remove(i);}else{return;}}
        // Load the actual main city of the objective province on demand, keeping the atlas shared.
        if !self.cities.iter().any(|c|c.region_id==region_id&&c.country==b)&&self.cities.len()<15000{
            let town=self.atlas_cities["features"].as_array().into_iter().flatten().filter(|f|f["properties"]["REGION_ID"].as_u64()==Some(u64::from(region_id))).max_by(|a,b|a["properties"]["POP_MAX"].as_f64().unwrap_or(0.).total_cmp(&b["properties"]["POP_MAX"].as_f64().unwrap_or(0.))).cloned();
            if let Some(f)=town{if let (Some(x),Some(y))=(f["geometry"]["coordinates"][0].as_f64(),f["geometry"]["coordinates"][1].as_f64()){let id=self.id();self.cities.push(crate::operations::City{id,place_id:f["properties"]["PLACE_ID"].as_u64().unwrap_or(0),country:b.into(),name:f["properties"]["NAME"].as_str().unwrap_or("Ville").into(),region_id,position:[x,y],population:f["properties"]["POP_MAX"].as_f64().unwrap_or(0.).max(0.),damage:0.,controlled_by:None,occupied_since:None});}}
        }
        let objective=self.cities.iter().filter(|c|c.region_id==region_id&&c.country==b&&c.population>0.).max_by(|a,b|a.population.total_cmp(&b.population)).map(|c|c.position).unwrap_or(objective);
        let ground=|country:&str|self.groups.iter().filter(|g|g.country==country&&g.ready_hour<=hour&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())).map(|g|g.personnel).sum::<f64>();let war_data=crate::war_reports::WarData{baseline_a:Some(self.army_snapshot(a,hour)),baseline_b:Some(self.army_snapshot(b,hour)),ground_baseline_a:Some(ground(a)),ground_baseline_b:Some(ground(b)),surrender_rules_version:1,..Default::default()};let id=self.id();self.campaigns.push(Campaign{id,a:a.into(),b:b.into(),region_id,region_name:region_name.clone(),objective,started_hour:hour,ended_hour:None,score:0.,losses_a:0.,losses_b:0.,civilians:0.,active:true,status:"active".into(),source:source.into(),occupied:vec![],capitulated:None,last_report_hour:None,report_losses_a:0.,report_losses_b:0.,report_civilians:0.,front_regions:vec![region_id],war_data,first_action:None});self.report(hour,Some(id),a,format!("Guerre entre {a} et {b} sur l’ensemble du territoire : première offensive vers {region_name}. Les commandants progressent de ville en ville et ouvrent plusieurs axes ; vos ordres manuels restent prioritaires."));
    }
    fn resolve_missions(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        let due:Vec<_>=self.missions.iter().enumerate().filter(|(_,m)|m.status=="pending"&&m.execute_hour<=hour).map(|(i,_)|i).collect();
        for i in due{
            let mission=self.missions[i].clone();
            if !self.fighting(&mission.actor,&mission.target_country){self.missions[i].status="cancelled".into();continue;}
            let cover=self.groups.iter().filter(|g|g.country==mission.target_country&&g.branch=="anti_missile"&&g.status!="destroyed"&&g.ready_hour<=hour&&distance(g.position,mission.position)<if mission.target_country==e.profile.code&&n.development.has("integrated_air_defense"){350.}else{250.}).map(|g|g.equipment).sum::<f64>();
            let mut intercepted=0;if let Some(a)=self.arsenals.iter_mut().find(|a|a.country==mission.target_country){intercepted=mission.quantity.min(a.missiles).min((cover*0.8).ceil() as u32);a.missiles-=intercepted;}
            // Each projectile that gets through inflicts twice the previous damage.
            let impacts=f64::from(mission.quantity-intercepted)*2.;let civilian_factor=if mission.actor==e.profile.code&&n.development.has("precision_guidance"){0.65}else{1.};let mut killed=0.;let mut civilians=0.;let mut destroyed_equipment:Vec<(String,f64)>=vec![];
            let population=if mission.target_country==e.profile.code{n.demography.population}else{n.relations.iter().find(|r|r.code==mission.target_country).map(|r|r.population).unwrap_or(1.)};let reserves=if mission.target_country==e.profile.code{n.military.reserves}else{0.};let civilian_available=(population-self.personnel(&mission.target_country)-reserves-1.).max(0.);
            match mission.target_kind.as_str(){
                "city"=>{if let Some(city)=self.cities.iter_mut().find(|c|c.id==mission.target_id){civilians=(impacts*250.*civilian_factor*(city.population/100_000.).sqrt().clamp(0.5,3.)).min(city.population).min(civilian_available);city.population-=civilians;city.damage=(city.damage+impacts*3.).min(100.);}},
                "base"=>{if let Some(base)=self.bases.iter_mut().find(|b|b.id==mission.target_id){let before=base.health;base.health=(base.health-impacts*8.).max(0.);if before>0.&&base.health<=0.{destroyed_equipment.push(("base".into(),1.));}}for g in self.groups.iter_mut().filter(|g|g.country==mission.target_country&&distance(g.position,mission.position)<30.){let before=g.equipment;let loss=(g.personnel*0.003).min(80.)*impacts;let loss=loss.min(g.personnel);g.personnel-=loss;killed+=loss;g.equipment=(g.equipment-impacts*2.).max(0.);if g.personnel<1.{g.status="destroyed".into();g.equipment=0.;}destroyed_equipment.push((g.branch.clone(),(before-g.equipment).max(0.)));}civilians=(impacts*1200.*civilian_factor).min(civilian_available);},
                _=>{if let Some(g)=self.groups.iter_mut().find(|g|g.id==mission.target_id&&g.country==mission.target_country){let before=g.equipment;killed=((g.personnel*0.005).min(120.)*impacts).min(g.personnel);g.personnel-=killed;g.equipment=(g.equipment-impacts*3.).max(0.);if g.personnel<1.{g.status="destroyed".into();g.equipment=0.;}destroyed_equipment.push((g.branch.clone(),(before-g.equipment).max(0.)));}}
            }
            self.casualties(n,e,&mission.target_country,killed,false);self.casualties(n,e,&mission.target_country,civilians,true);
            if civilians>0.{let penalty=(civilians/200.).clamp(1.,25.);if mission.actor==e.profile.code{n.military.reputation=(n.military.reputation-penalty).max(0.);n.popularity=(n.popularity-penalty*0.4).max(0.);n.institutions.integrity=(n.institutions.integrity-penalty*0.5).max(0.);for r in &mut n.relations{r.trust=(r.trust-penalty*0.3).max(-100.);}}if mission.target_country==e.profile.code{n.military.home_damage=(n.military.home_damage+impacts*0.5).min(100.);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==mission.target_country){r.gdp*=(1.-impacts*0.0005).max(0.95);}}
            let campaign=self.campaigns.iter_mut().find(|c|c.active&&((c.a==mission.actor&&c.b==mission.target_country)||(c.b==mission.actor&&c.a==mission.target_country)));let cid=campaign.as_ref().map(|c|c.id);if let Some(c)=campaign{c.civilians+=civilians;if c.a==mission.target_country{c.war_data.civilians_a+=civilians;}else{c.war_data.civilians_b+=civilians;}if c.a==mission.target_country{c.losses_a+=killed}else{c.losses_b+=killed}}
            let material=destroyed_equipment.iter().filter(|(_,loss)|*loss>0.).map(|(branch,loss)|format!("{loss:.1} {}",if branch=="base"{"bases"}else{crate::operations::branch_label(branch)})).collect::<Vec<_>>().join(", ");
            if let Some(cid)=cid{for (branch,loss) in destroyed_equipment{self.material_loss(cid,&mission.target_country,&branch,loss);}if let Some(c)=self.campaigns.iter_mut().find(|c|c.id==cid){if c.a==mission.target_country{c.war_data.interceptors_used_a+=u64::from(intercepted);}else{c.war_data.interceptors_used_b+=u64::from(intercepted);}}}
            if let Some(cid)=cid{self.mark_first_action(cid,mission.position);}
            let m=&mut self.missions[i];m.status="completed".into();m.intercepted=intercepted;m.killed=killed;m.civilians=civilians;
            self.report(hour,cid,&mission.actor,format!("Mission #{} sur {} : {} projectiles, {intercepted} interceptés, {:.0} morts militaires et {:.0} morts civils. Matériel détruit : {}.",mission.id,mission.target_country,mission.quantity,killed,civilians,if material.is_empty(){"aucun"}else{&material}));
        }
        if self.missions.len()>300{while self.missions.len()>300{if let Some(i)=self.missions.iter().position(|m|m.status!="pending"){self.missions.remove(i);}else{break;}}}
    }
    pub fn tick(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,dt:f64){
        if !self.initialized{return;}
        for war in &n.wars{if war.active{let p=self.bases.iter().find(|b|b.region_id==war.region_id).map(|b|b.position).or_else(||self.cities.iter().find(|c|c.region_id==war.region_id).map(|c|c.position)).or_else(||self.bases.iter().find(|b|b.country==war.target).map(|b|b.position));if let Some(p)=p{self.start_campaign(&e.profile.code,&war.target,war.region_id,war.region_name.clone(),p,war.started_hour,"national");}}}
        for war in &n.world.wars{if war.active{if let Some(p)=self.bases.iter().find(|b|b.region_id==war.region_id).or_else(||self.bases.iter().find(|b|b.country==war.defender)).map(|b|b.position){self.start_campaign(&war.attacker,&war.defender,war.region_id,war.region_name.clone(),p,war.started_hour,"world");}}}
        self.map_war_cities(n);self.reconcile_neutral_liberations(n);self.initialize_war_data(hour);self.territory_impacts(n,e);
        let defeated:Vec<_>=self.campaigns.iter().filter(|c|c.active&&c.capitulated.is_some()).cloned().collect();for c in defeated{self.incoming_peace(n,e,&c,hour);}
        // Old saves did not store foreign fuel or ammunition: initialize once,
        // then consume and replenish these stocks exactly as for the player.
        for code in self.arsenals.iter().map(|a|a.country.clone()).filter(|code|code!=&e.profile.code).collect::<Vec<_>>(){
            if !self.depots.iter().any(|d|d.country==code){self.depots.push(crate::war_economy::Depot{country:code,ammunition:500.,fuel:600.});}
        }
        if dt<=0.{return;}
        // Existing saved missions may still resolve through the old combat model once.
        let mut legacy=(n.military.total_losses-self.legacy_losses).max(0.);
        for g in self.groups.iter_mut().filter(|g|g.country==e.profile.code&&g.status!="destroyed"){let loss=legacy.min(g.personnel);g.personnel-=loss;legacy-=loss;if legacy<=0.{break;}}
        self.legacy_losses=n.military.total_losses;
        self.tick_force_plan(n,e,hour);self.merge_small_player_groups(n,e,hour);self.consolidate_groups(n,hour);self.split_player_infantry(n,e,hour);self.automatic_orders(n,e,hour);self.follow_targets(hour);
        // Strength and readiness are fixed during movement; only positions change, and the grid follows them.
        let power=self.group_powers(n,e);
        let live=|g:&crate::operations::Group|g.ready_hour<=hour&&g.status!="destroyed";
        let mut grid=crate::spatial::Grid::new(self.groups.iter().enumerate().filter(|(_,g)|live(g)).map(|(i,g)|(i,g.position)));
        let mut enemies=std::collections::HashMap::<String,std::collections::HashSet<String>>::new();
        for c in self.campaigns.iter().filter(|c|c.active){enemies.entry(c.a.clone()).or_default().insert(c.b.clone());enemies.entry(c.b.clone()).or_default().insert(c.a.clone());}
        let no_enemies=std::collections::HashSet::new();
        for index in 0..self.groups.len(){
            if self.groups[index].status=="destroyed"||self.groups[index].ready_hour>hour{continue;}
            // Move the history out instead of copying up to 128 points every hour.
            let history=std::mem::take(&mut self.groups[index].movement_history);
            let mut g=self.groups[index].clone();g.movement_history=history;let previous_position=g.position;
            if g.status=="firing"&&g.cooldown<=hour{g.status="ready".into();g.automatic=true;g.ai_plan=None;}else if g.status=="training"{g.status="ready".into();}
            if let Some(to)=g.destination{
                let d=distance(g.position,to);let mut speed=match g.branch.as_str(){"air"=>180.,"navy"=>15.,"infantry"=>3.,"armor"=>4.,_=>3.};
                if ["infantry","armor"].contains(&g.branch.as_str()){
                    let candidate=advance_toward(g.position,to,speed);
                    let hostile=enemies.get(&g.country).unwrap_or(&no_enemies);
                    let resistance=if hostile.is_empty(){0.}else{grid.near(candidate,30.).into_iter().filter(|&j|{let other=&self.groups[j];other.country!=g.country&&other.personnel>0.&&["infantry","armor"].contains(&other.branch.as_str())&&hostile.contains(&other.country)&&distance(other.position,candidate)<30.&&distance(other.position,candidate)<distance(other.position,g.position)}).map(|j|power[j]).sum::<f64>()};
                    if resistance>0.{
                        // The moving group still sits at its index with its previous position, as before.
                        let support=grid.near(g.position,45.).into_iter().filter(|&j|{let other=&self.groups[j];other.country==g.country&&["infantry","armor"].contains(&other.branch.as_str())&&distance(other.position,g.position)<45.}).map(|j|power[j]).sum::<f64>();
                        speed*=if support<resistance*1.15{0.}else{(support/(support+resistance*12.)).clamp(0.05,1.)};
                    }
                }
                let next=advance_toward(g.position,to,speed);
                if d<=speed{g.stationed_since.get_or_insert(hour);g.position=to;g.destination=None;g.status="ready".into();if !g.automatic&&g.attack_target.is_none()&&!n.counterpowers.revolts.iter().any(|r|r.status=="active"&&r.group==Some(g.id)){g.automatic=true;g.ai_plan=None;}}else{g.stationed_since=None;g.position=next;g.status=if speed==0.{"attacking"}else{"moving"}.into();}
            }
            if g.position!=previous_position{g.movement_history.push(crate::operations::MovementPoint{hour,position:g.position});if g.movement_history.len()>128{g.movement_history.remove(0);}grid.relocate(index,previous_position,g.position);}
            self.groups[index]=g;
        }
        self.resolve_missions(n,e,hour);
        for i in 0..self.campaigns.len(){let c=self.campaigns[i].clone();if !c.active{continue;}
            let ai=self.groups.iter().enumerate().filter(|(_,g)|g.country==c.a&&g.ready_hour<=hour&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())).map(|(i,_)|i).collect::<Vec<_>>();let bi=self.groups.iter().enumerate().filter(|(_,g)|g.country==c.b&&g.ready_hour<=hour&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())).map(|(i,_)|i).collect::<Vec<_>>();
            let mut la=0.;let mut lb=0.;
            // Rebuilt per campaign: a peace settlement handled by the previous campaign may add formations.
            let combat_grid=crate::spatial::Grid::new(self.groups.iter().enumerate().filter(|(_,g)|g.ready_hour<=hour&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())).map(|(i,g)|(i,g.position)));
            let city_grid=crate::spatial::Grid::new(self.cities.iter().enumerate().map(|(i,c)|(i,c.position)));
            let in_b={let mut mask=vec![false;self.groups.len()];for &j in &bi{mask[j]=true;}mask};
            // Count contacts once per hour. A formation fighting several groups
            // shares its personnel and combat power across those engagements.
            let mut contacts:Vec<(usize,usize)>=Vec::new();
            for &a in &ai{for b in combat_grid.near(self.groups[a].position,45.){if in_b[b]&&distance(self.groups[a].position,self.groups[b].position)<=45.{contacts.push((a,b));}}}
            let mut opponents=std::collections::HashMap::<usize,usize>::new();
            for &(a,b) in &contacts{*opponents.entry(a).or_default()+=1;*opponents.entry(b).or_default()+=1;}
            let engaged:Vec<usize>=opponents.keys().copied().collect();
            for (a,b) in contacts{
                let ga=self.groups[a].clone();let gb=self.groups[b].clone();
                if ga.personnel<=0.||gb.personnel<=0.{continue;}
                self.mark_first_action(c.id,[(ga.position[0]+gb.position[0])/2.,(ga.position[1]+gb.position[1])/2.]);
                let count_a=*opponents.get(&a).unwrap_or(&1) as f64;let count_b=*opponents.get(&b).unwrap_or(&1) as f64;
                let pa=self.battle_power(&ga,n,e)/count_a;let pb=self.battle_power(&gb,n,e)/count_b;let total=(pa+pb).max(1.);
                // A strong local advantage inflicts heavier hourly losses, without
                // counting the same formation at full strength in every contact.
                let al=(ga.personnel/count_a*0.0015*pb/total*(pb/pa.max(1.)).sqrt().clamp(0.5,6.)*(pb/pa.max(1.)).sqrt().clamp(1.,3.)).min(ga.personnel);
                let bl=(gb.personnel/count_b*0.0015*pa/total*(pa/pb.max(1.)).sqrt().clamp(0.5,6.)*(pa/pb.max(1.)).sqrt().clamp(1.,3.)).min(gb.personnel);
                let ea=if ga.personnel-al<1.{ga.equipment}else{ga.equipment*al/ga.personnel.max(1.)};
                let eb=if gb.personnel-bl<1.{gb.equipment}else{gb.equipment*bl/gb.personnel.max(1.)};
                self.groups[a].equipment=(self.groups[a].equipment-ea).max(0.);self.groups[b].equipment=(self.groups[b].equipment-eb).max(0.);
                self.material_loss(c.id,&c.a,&ga.branch,ea);self.material_loss(c.id,&c.b,&gb.branch,eb);
                self.groups[a].personnel-=al;self.groups[b].personnel-=bl;
                la+=al;lb+=bl;self.city_combat(&c,&c.a,hour,ga.position,al,bl,Some((&combat_grid,&city_grid)));self.city_combat(&c,&c.b,hour,gb.position,bl,al,Some((&combat_grid,&city_grid)));
                self.change_stock(n,&ga.country,"ammunition",-ga.personnel*0.0000002/count_a,&e.profile.code);self.change_stock(n,&gb.country,"ammunition",-gb.personnel*0.0000002/count_b,&e.profile.code);
            }
            // Shattered remnants facing overwhelming local forces disperse instead of
            // pinning entire armies indefinitely. Survivors are not counted as deaths.
            let dispersed:Vec<usize>=engaged.into_iter().filter(|&i|{
                let g=&self.groups[i];
                if g.personnel<=0.||g.personnel>5_000.||g.personnel>=g.nominal*0.1{return false;}
                let (friends,enemies)=if g.country==c.a{(&ai,&bi)}else{(&bi,&ai)};
                let local_power=|side:&Vec<usize>|side.iter().filter(|&&j|self.groups[j].personnel>0.&&distance(g.position,self.groups[j].position)<=45.).map(|&j|self.battle_power(&self.groups[j],n,e)).sum::<f64>();
                let own=local_power(friends);let hostile=local_power(enemies);
                hostile>0.&&hostile>=own.max(1.)*5.
            }).collect();
            for i in dispersed{
                let g=self.groups[i].clone();
                self.material_loss(c.id,&g.country,&g.branch,g.equipment);
                self.groups[i].personnel=0.;self.groups[i].equipment=0.;self.groups[i].status="destroyed".into();self.groups[i].destination=None;self.groups[i].attack_target=None;
                self.report(hour,Some(c.id),&g.country,format!("{} est dispersé face à des forces très supérieures : {:.0} survivants quittent le combat.",g.name,g.personnel));
            }
            self.casualties(n,e,&c.a,la,false);self.casualties(n,e,&c.b,lb,false);
            for g in self.groups.iter_mut().filter(|g|g.personnel<1.){g.status="destroyed".into();g.equipment=0.;g.destination=None;}
            let territorial=self.territorial_score(&c,n);
            {let active=&mut self.campaigns[i];active.losses_a+=la;active.losses_b+=lb;active.score=territorial;}
            let pa=self.groups.iter().filter(|g|g.country==c.a&&g.ready_hour<=hour&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())).map(|g|g.personnel).sum::<f64>();let pb=self.groups.iter().filter(|g|g.country==c.b&&g.ready_hour<=hour&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())).map(|g|g.personnel).sum::<f64>();let na=c.war_data.ground_baseline_a.unwrap_or(pa).max(pa+self.campaigns[i].losses_a);let nb=c.war_data.ground_baseline_b.unwrap_or(pb).max(pb+self.campaigns[i].losses_b);
            if c.capitulated.is_none(){let loser=if (na>0.&&pa<na*0.35)||self.campaigns[i].score<=-80.||self.territorial_impacts.iter().any(|v|v.country==c.a&&v.occupation>=0.95){Some(c.a.clone())}else if (nb>0.&&pb<nb*0.35)||self.campaigns[i].score>=85.||self.territorial_impacts.iter().any(|v|v.country==c.b&&v.occupation>=0.95){Some(c.b.clone())}else{None};if let Some(loser)=loser{self.campaigns[i].capitulated=Some(loser.clone());self.campaigns[i].status="surrender_requested".into();let surrendered=self.campaigns[i].clone();self.incoming_peace(n,e,&surrendered,hour);self.report(hour,Some(c.id),&loser,format!("{loser} demande la fin des combats. Les opérations continuent jusqu’à la signature d’un traité ; négociez les conditions de paix."));}}
            if let Some(w)=n.wars.iter_mut().find(|w|w.active&&w.target==c.b&&c.a==e.profile.code){w.progress=self.campaigns[i].score;w.losses=self.campaigns[i].losses_a;}
            if let Some(w)=n.world.wars.iter_mut().find(|w|w.active&&w.attacker==c.a&&w.defender==c.b){w.progress=self.campaigns[i].score;w.losses=self.campaigns[i].losses_a+self.campaigns[i].losses_b;}
        }
        let actors:std::collections::BTreeSet<String>=self.campaigns.iter().filter(|c|c.active).flat_map(|c|[c.a.clone(),c.b.clone()]).collect();
        for actor in actors{self.ai_strikes(n,e,&actor,hour);}
        self.tick_city_battles(n,e,hour);self.tick_rural_fronts(n,hour);self.resolve_assaults(n,e,hour,1.);self.settle_complete_occupations(n,e,hour);self.tick_treaties(n,e,hour);self.fortnight_reports(n,e,hour);self.tick_industry(n,e,hour);if hour%24==0{let defeated:Vec<_>=self.campaigns.iter().filter(|c|c.active&&c.capitulated.is_some()).cloned().collect();for c in defeated{self.incoming_peace(n,e,&c,hour);}}
        if hour%24==0{self.tick_finance(n,e,hour);self.foreign_demobilization(n,e,hour);self.foreign_logistics(n,e,hour);self.ai_peace_offers(n,e,hour);self.ai_player_decisions(n,e,hour);self.purge_destroyed_groups(n,hour);}
        self.annual_cost=(self.personnel(&e.profile.code)*0.045+self.bases.iter().filter(|b|b.country==e.profile.code&&b.health>0.).count() as f64*12.-e.accounts(&e.policy).ministries[3]).max(0.);
        if self.vassals.iter().any(|(v,_)|v==&e.profile.code){self.annual_cost+=e.gdp()*0.02;}
        // Existing equipment deliveries join the map forces; people remain a subset of population.
        for unit in n.military.units.iter().filter(|u|!self.processed_units.contains(&u.id)).cloned().collect::<Vec<_>>(){self.processed_units.push(unit.id);let branch=match unit.kind.as_str(){"fighter"|"bomber"=>"air","air_defense"=>"anti_missile","artillery"=>"missile",value=>value};if let Some(g)=self.groups.iter_mut().find(|g|g.country==e.profile.code&&g.branch==branch&&g.status!="destroyed"){g.equipment+=1.;}}
        self.processed_units.retain(|id|n.military.units.iter().any(|u|u.id==*id));
    }
    fn ai_player_decisions(&mut self,n:&mut Nation,e:&Economy,hour:u64){
        if hour%720!=0||self.campaigns.iter().filter(|c|c.active).count()>=8{return;}
        let player=&e.profile.code;
        let defense=self.ready_power(player,n,e,hour)+n.relations.iter().filter(|r|r.alliance&&!r.sanctions).map(|r|self.ready_power(&r.code,n,e,hour)*0.35).sum::<f64>();
        let mut candidates=vec![];
        for r in &n.relations{
            let grievance=n.controls.iter().any(|v|v.original==r.code&&v.owner==*player);
            let military=n.world.governments.iter().any(|g|g.code==r.code&&g.strategy=="military");
            let common_union=n.europe.members.iter().any(|m|m.code==*player)&&n.europe.members.iter().any(|m|m.code==r.code);
            let truce=self.campaigns.iter().any(|c|((c.a==*player&&c.b==r.code)||(c.b==*player&&c.a==r.code))&&c.ended_hour.is_some_and(|h|hour.saturating_sub(h)<4320));
            if n.diplomacy.pact(player,&r.code,hour)||r.score()>=-65.||(!military&&!grievance)||r.alliance||common_union||truce||r.debt/r.gdp>1.3||self.bankrupt(&r.code)||self.vassals.iter().any(|(v,_)|v==&r.code)||self.campaigns.iter().any(|c|c.active&&(c.a==r.code||c.b==r.code)){continue;}
            let strength=self.ready_power(&r.code,n,e,hour);let ratio=strength/defense.max(1.);if strength<1000.||ratio<1.2{continue;}
            if crate::world::seed(&format!("player-opportunity:{}:{}",r.code,hour/720))%100>=25{continue;}
            let base=self.bases.iter().filter(|b|b.country==*player&&b.health>0.&&n.controls.iter().find(|v|v.region_id==b.region_id).is_none_or(|v|v.owner==*player)).filter_map(|b|{
                let km=self.bases.iter().filter(|v|v.country==r.code&&v.health>0.).map(|v|distance(v.position,b.position)).min_by(f64::total_cmp)?;
                (km<2200.).then_some((b,km))
            }).min_by(|a,b|a.1.total_cmp(&b.1));
            if let Some((base,km))=base{candidates.push((-r.score()+ratio.min(3.)*20.-km/100.,r.code.clone(),base.clone(),ratio));}
        }
        candidates.sort_by(|a,b|b.0.total_cmp(&a.0));
        if let Some((_,code,base,ratio))=candidates.into_iter().next(){
            self.start_campaign(&code,player,base.region_id,base.name.clone(),base.position,hour,"autonomous");
            if self.fighting(&code,player){
                if let Some(r)=n.relations.iter_mut().find(|r|r.code==code){r.trust=-100.;r.security=-100.;r.trade_agreement=false;}
                n.world.record(hour,&code,Some(player),"war",format!("{code} engage une offensive contre votre pays après estimation de vos forces, de vos alliés et de ses finances. Avantage estimé {ratio:.1}×."));
            }
        }
    }
}
impl Nation{
    pub fn initialize_operations(&mut self,e:&Economy,regions:&[crate::nation::Region],cities:&std::sync::Arc<serde_json::Value>,hour:u64)->bool{self.counterpowers.load_regions(regions);let mut ops=std::mem::take(&mut self.operations);let migrated=ops.combat_flow_version<2||ops.arsenals.iter().any(|a|!a.unified_stock)||ops.factories.iter().any(|f|f.resource=="interceptors");ops.initialize(self,e,regions,cities,hour);let planned=ops.initialize_force_plan(self,e,hour);let restored=ops.restore_annexed_controls(self)||migrated||planned;self.operations=ops;let scenario=self.initialize_world_scenario(e,hour);restored||scenario}
    pub fn refresh_operations(&mut self,e:&mut Economy,hour:u64,dt:f64){let mut ops=std::mem::take(&mut self.operations);ops.tick(self,e,hour,dt);self.operations=ops;}
}









