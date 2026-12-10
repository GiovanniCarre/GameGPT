use crate::{economy::Economy,nation::Nation,operations::{Operations,Group,equipment,distance}};
/// Recrues que les centres d’instruction du joueur forment chaque semaine, par habitant disponible.
const PLAYER_WEEKLY_TRAINING:f64=0.001;

impl Operations {
    /// Above GROUP_TARGET formations, a country merges only as many pairs as it has extra groups:
    /// the smallest formations first, each with its nearest compatible neighbour.
    /// Automatic formations can leave their garrisons to meet; manual orders remain untouched.
    pub(crate) fn consolidate_groups(&mut self,n:&Nation,hour:u64){
        const GROUP_TARGET:usize=30;
        const MERGE_RADIUS_KM:f64=120.;
        if hour%24!=0{return;}
        let mut counts=std::collections::BTreeMap::<String,usize>::new();
        // Les divisions terrestres ont leur propre organisation : seules les autres forces sont regroupées ici.
        for g in self.groups.iter().filter(|g|g.status!="destroyed"&&!crate::divisions::is_ground(&g.branch)){*counts.entry(g.country.clone()).or_default()+=1;}
        let mut absorbed=std::collections::HashMap::<u64,u64>::new();
        for (code,count) in counts.into_iter().filter(|(_,count)|*count>GROUP_TARGET){
            let mut needed=count-GROUP_TARGET;
            // Same ceiling as split_player_infantry, so a merged group is never split again.
            let limit=self.personnel(&code)*0.10;
            let mut eligible:Vec<usize>=self.groups.iter().enumerate().filter(|(_,g)|{
                g.country==code&&!crate::divisions::is_ground(&g.branch)&&g.automatic&&g.attack_target.is_none()&&g.cooldown<=hour&&g.personnel>0.
                &&["ready","recovering","training","moving","regrouping","defending"].contains(&g.status.as_str())
                &&!n.counterpowers.revolts.iter().any(|r|r.status=="active"&&r.group==Some(g.id))
                &&!self.missions.iter().any(|m|m.status=="pending"&&(m.group==g.id||(m.target_kind=="group"&&m.target_id==g.id)))
            }).map(|(i,_)|i).collect();
            eligible.sort_by(|a,b|self.groups[*a].personnel.total_cmp(&self.groups[*b].personnel).then(self.groups[*a].id.cmp(&self.groups[*b].id)));
            let peaceful=!self.campaigns.iter().any(|c|c.active&&(c.a==code||c.b==code));
            let compatible=|a:&Group,b:&Group|{
                a.branch==b.branch&&(a.ready_hour>hour)==(b.ready_hour>hour)
                &&a.personnel+b.personnel<=limit
                &&(peaceful||match (a.destination,b.destination){
                    (None,None)=>true,
                    (Some(x),Some(y))=>distance(x,y)<=MERGE_RADIUS_KM,
                    (Some(x),None)=>distance(x,b.position)<=MERGE_RADIUS_KM,
                    (None,Some(y))=>distance(a.position,y)<=MERGE_RADIUS_KM,
                })
            };
            let mut pairs=vec![];let mut rendezvous=vec![];let mut used=std::collections::HashSet::new();
            for &i in &eligible{
                if needed==0{break;}
                if used.contains(&i){continue;}
                let g=&self.groups[i];
                let Some(j)=eligible.iter().copied().filter(|j|*j!=i&&!used.contains(j)&&compatible(g,&self.groups[*j]))
                    .min_by(|a,b|distance(g.position,self.groups[*a].position).total_cmp(&distance(g.position,self.groups[*b].position)))else{continue;};
                let (keep,drop)=if self.groups[j].personnel>g.personnel{(j,i)}else{(i,j)};
                if distance(self.groups[keep].position,self.groups[drop].position)<=MERGE_RADIUS_KM{
                    used.insert(i);used.insert(j);needed-=1;pairs.push((keep,drop));
                }else if peaceful&&self.groups[keep].ready_hour<=hour&&self.groups[drop].ready_hour<=hour{
                    used.insert(i);used.insert(j);needed-=1;rendezvous.push((keep,drop));
                }
            }
            for (keep,drop) in rendezvous{
                let position=self.groups[keep].position;
                for index in [keep,drop]{
                    let g=&mut self.groups[index];
                    g.ai_plan=Some(crate::military_ai::Plan{mission:"consolidate".into(),reason:"Rassemblement des formations pour réduire leur nombre.".into(),campaign:None,city:None,position,region:None,decided_hour:hour,review_hour:hour+48});
                    g.destination=Some(position);g.destination_region=None;g.status="moving".into();
                }
            }
            for (keep,drop) in pairs{
                let other=self.groups[drop].clone();let g=&mut self.groups[keep];
                let combined=g.personnel+other.personnel;
                g.organization=((g.organization*g.personnel+other.organization*other.personnel)/combined).clamp(0.,1.);
                g.personnel=combined;g.nominal+=other.nominal;g.equipment+=other.equipment;
                g.ready_hour=g.ready_hour.max(other.ready_hour);g.cooldown=g.cooldown.max(other.cooldown);
                absorbed.insert(other.id,g.id);
            }
        }
        if absorbed.is_empty(){return;}
        // Merged formations disappear instead of piling up as destroyed entries.
        self.groups.retain(|g|!absorbed.contains_key(&g.id));
        for g in &mut self.groups{if let Some(t)=&mut g.attack_target{if t.kind=="group"{if let Some(id)=absorbed.get(&t.id){t.id=*id;}}}}
        for id in absorbed.keys(){self.force_plan.garrisons.remove(id);}
    }
    /// Daily removal of destroyed formations that nothing references any more.
    /// Their nominal strength is kept per country so capitulation and war fatigue are unchanged,
    /// and each country keeps at least one entry so "has a military scenario" checks still hold.
    pub(crate) fn purge_destroyed_groups(&mut self,n:&Nation,hour:u64){
        if hour%24!=0{return;}
        let mut referenced=std::collections::HashSet::new();
        for m in self.missions.iter().filter(|m|m.status=="pending"){referenced.insert(m.group);if m.target_kind=="group"{referenced.insert(m.target_id);}}
        for g in &self.groups{if let Some(t)=&g.attack_target{if t.kind=="group"{referenced.insert(t.id);}}}
        for r in n.counterpowers.revolts.iter(){if let Some(id)=r.group{referenced.insert(id);}}
        let purgeable=|g:&Group|g.status=="destroyed"&&g.ready_hour<=hour&&!referenced.contains(&g.id);
        if !self.groups.iter().any(|g|purgeable(g)){return;}
        // Keep the first entry of every country, whatever its state.
        let mut first=std::collections::HashSet::new();
        let keep:Vec<bool>=self.groups.iter().map(|g|first.insert(g.country.clone())||!purgeable(g)).collect();
        for (g,_) in self.groups.iter().zip(&keep).filter(|(_,k)|!**k){
            let lost=self.destroyed_nominal.entry(g.country.clone()).or_default();
            if crate::divisions::is_ground(&g.branch){lost[0]+=g.nominal;}
            lost[1]+=g.nominal;
            self.force_plan.garrisons.remove(&g.id);
        }
        let mut flags=keep.into_iter();self.groups.retain(|_|flags.next().unwrap_or(true));
    }
    pub(crate) fn personnel_bounds(&self,n:&Nation,e:&Economy,hour:u64)->(u32,u32) {
        let unavailable=self.territorial_impacts.iter().find(|v|v.country==e.profile.code).map(|v|v.unavailable_population).unwrap_or(0.);
        let ceiling=((n.demography.population-unavailable).max(0.)*0.10-n.military.reserves).max(0.).min((self.army_ceiling(&e.profile.code,hour)-n.military.reserves).max(0.)).floor();
        // Tiny countries and treaty restrictions take precedence over the normal minimum.
        let minimum=5_000_f64.min(ceiling) as u32;
        let maximum=ceiling as u32;
        (minimum.min(maximum),maximum)
    }

    pub(crate) fn set_personnel(&mut self,n:&mut Nation,e:&mut Economy,personnel:u32,hour:u64)->Result<String,&'static str> {
        let code=e.profile.code.clone();
        let (minimum,maximum)=self.personnel_bounds(n,e,hour);
        if personnel<minimum||personnel>maximum{return Err("Effectif hors des limites : minimum 5 000, maximum 10 % de la population disponible ; restrictions des traités prioritaires.");}
        let current=self.personnel(&code);let target=f64::from(personnel);let delta=target-current;
        if delta.abs()<1.{self.force_plan.personnel=personnel;return Ok("L’effectif est déjà atteint.".into());}
        if delta<0. {
            let ratio=target/current.max(1.);
            for g in self.groups.iter_mut().filter(|g|g.country==code&&g.status!="destroyed") {
                g.personnel*=ratio;g.nominal*=ratio;
                // Personnel leave the forces, not the national population.
                if g.branch=="infantry"{g.equipment=equipment("infantry",g.personnel);}
                if g.personnel<1.{g.status="destroyed".into();g.equipment=0.;g.destination=None;g.attack_target=None;g.ai_plan=None;}
            }
            self.report(hour,None,&code,format!("Démobilisation : {:.0} personnes retournent à la vie civile ; effectif de l’armée {:.0}. Aucune perte humaine.",-delta,target));
            self.force_plan.personnel=personnel;
            return Ok("Démobilisation appliquée ; les personnes restent dans la population.".into());
        }
        if self.bankrupt(&code){return Err("Restructurez la dette avant de financer des recrutements.");}
        let bases:Vec<_>=self.bases.iter().filter(|b|b.country==code&&b.health>0.&&b.ready_hour<=hour&&n.controls.iter().find(|v|v.region_id==b.region_id).is_none_or(|v|v.owner==code)&&!self.cities.iter().any(|c|c.region_id==b.region_id&&c.controller()!=code)).cloned().collect();
        if bases.is_empty(){return Err("Une base nationale opérationnelle et libre d’occupation est nécessaire.");}
        let recruits=delta.ceil() as u32;
        if recruits<100{return Err("Recrutez au moins cent soldats par décision.");}
        let group_limit=(target*0.10).floor().max(100.) as u32;
        let batches=(f64::from(recruits)/f64::from(group_limit)).ceil() as usize;
        if self.groups.len()+batches>crate::divisions::MAX_GROUPS||self.groups.iter().filter(|g|g.country==code&&g.status!="destroyed").count()+batches>600{return Err("La limite des groupements est atteinte ; réduisez le recrutement.");}
        let cost=f64::from(recruits)*0.025;
        if cost>e.gdp()*0.03{return Err("Ce recrutement dépasse 3 % du PIB en une décision ; augmentez les effectifs par étapes.");}
        // All constraints are checked before charging or creating formations.
        // Capacité des centres d'instruction : 0,1 % de la population disponible par semaine (au moins 20 000).
        // Les recrues déjà en formation passent avant ; les suivantes attendent leur tour, semaine après semaine.
        let unavailable=self.territorial_impacts.iter().find(|v|v.country==code).map(|v|v.unavailable_population).unwrap_or(0.);
        let weekly=((n.demography.population-unavailable).max(0.)*PLAYER_WEEKLY_TRAINING).max(20_000.);
        let mut queued:f64=self.groups.iter().filter(|g|g.country==code&&g.status!="destroyed"&&g.ready_hour>hour).map(|g|g.personnel).sum();
        let mut last_ready=hour+720;
        e.transfer(cost);let mut remaining=recruits;
        for batch in 0..batches {
            let count=((f64::from(remaining)/(batches-batch) as f64).ceil() as u32).min(group_limit);remaining-=count;
            let base=&bases[batch%bases.len()];let id=self.id();let people=f64::from(count);
            let ready_hour=hour+720+168*(queued/weekly).floor() as u64;queued+=people;last_ready=last_ready.max(ready_hour);
            self.groups.push(Group{id,country:code.clone(),name:format!("Soldats #{id}"),branch:"infantry".into(),personnel:people,nominal:people,equipment:equipment("infantry",people),position:base.position,destination:None,destination_region:None,base_id:base.id,automatic:true,ready_hour,cooldown:hour,status:"training".into(),attack_target:None,stationed_since:None,movement_history:vec![],organization:1.,ai_plan:None,region_id:base.region_id,route:vec![],progress:0.,attack_zone:None,zone_id:0,destination_zone:None,army:None});
        }
        self.report(hour,None,&code,format!("Recrutement : {recruits} soldats en formation pour {:.1} millions {}. Instruction de {:.0} recrues par semaine : premiers disponibles dans 30 jours, derniers dans {} jours ; effectif total réservé {:.0}.",cost,e.profile.currency,weekly,(last_ready-hour)/24,self.personnel(&code)));
        self.force_plan.personnel=personnel;
        Ok(format!("Recrutement financé ; soldats disponibles par vagues, les derniers dans {} jours de jeu.",(last_ready-hour)/24))
    }

    pub(crate) fn resume_offensives(&mut self,code:&str,hour:u64)->Result<String,&'static str> {
        if !self.campaigns.iter().any(|c|c.active&&(c.a==code||c.b==code)){return Err("Aucun conflit actif pour votre pays.");}
        for g in self.groups.iter_mut().filter(|g|g.country==code&&g.status!="destroyed") {
            g.automatic=true;g.ai_plan=None;g.attack_target=None;g.destination=None;g.destination_region=None;g.route.clear();g.attack_zone=None;g.destination_zone=None;g.progress=0.;
            if g.ready_hour<=hour&&g.cooldown<=hour{g.status="ready".into();}
        }
        Ok("Commandement autonome rétabli : les offensives seront réévaluées à la prochaine heure de jeu.".into())
    }
}
