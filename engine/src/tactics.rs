use crate::{economy::Economy,nation::{Nation,Region},operations::{Operations,AttackTarget,Point,distance,contains}};

impl Operations {
    fn tactical_target(&self,kind:&str,id:u64)->Option<(String,Point)> {
        match kind {
            "base"=>self.bases.iter().find(|b|b.id==id&&b.health>0.).map(|b|(b.country.clone(),b.position)),
            "city"=>self.cities.iter().find(|c|c.id==id&&c.population>0.).map(|c|(c.controller().to_owned(),c.position)),
            "group"=>self.groups.iter().find(|g|g.id==id&&g.status!="destroyed"&&g.personnel>0.).map(|g|(g.country.clone(),g.position)),
            _=>None,
        }
    }
    pub(crate) fn order_attack(&mut self,n:&mut Nation,e:&mut Economy,regions:&[Region],group:u64,kind:&str,target:u64,quantity:u32,hour:u64)->Result<String,&'static str> {
        let actor=e.profile.code.clone();
        let g=self.groups.iter().find(|g|g.id==group&&g.country==actor&&g.status!="destroyed").ok_or("Sélectionnez une unité nationale sur la carte.")?.clone();
        if ["air","navy","missile"].contains(&g.branch.as_str()) {
            if self.bankrupt(&actor){return Err("Une restructuration est nécessaire avant de financer une frappe.");}
            let message=self.order_strike(n,e,&actor,group,kind,target,quantity,hour)?;
            let g=self.groups.iter_mut().find(|g|g.id==group).unwrap();g.automatic=false;g.ai_plan=None;g.attack_target=None;g.destination=None;g.destination_region=None;g.status="firing".into();
            return Ok(message);
        }
        if g.branch=="anti_missile"{return Err("Les antimissiles défendent automatiquement les forces proches. Faites un clic droit sur un lieu pour les repositionner.");}
        if g.ready_hour>hour||g.cooldown>hour{return Err("Cette unité n’est pas encore disponible.");}
        if kind=="group"&&self.groups.iter().find(|v|v.id==target).is_some_and(|v|!["infantry","armor"].contains(&v.branch.as_str())){return Err("Une unité terrestre ne peut pas attaquer directement ce groupe. Visez une ville, une base ou des forces terrestres ; utilisez une frappe pour viser les avions.");}
        let (country,position)=self.tactical_target(kind,target).ok_or("La cible n’est plus disponible.")?;
        if !self.fighting(&actor,&country){return Err("Déclarez la guerre avant d’attaquer ce pays.");}
        let region=regions.iter().find(|r|r.geometry.as_ref().is_some_and(|geometry|contains(geometry,position))).ok_or("Les forces terrestres ne peuvent pas attaquer une cible en mer.")?;
        let g=self.groups.iter_mut().find(|g|g.id==group).unwrap();g.automatic=false;g.ai_plan=None;g.destination=Some(position);g.destination_region=Some(region.id);g.status="moving".into();
        g.attack_target=Some(AttackTarget{kind:kind.into(),id:target,country,region_id:region.id,assault_hours:0.});
        Ok("Ordre d’attaque enregistré : poursuite de la cible, combat à portée et occupation après sécurisation.".into())
    }
    pub(crate) fn follow_targets(&mut self,hour:u64) {
        for i in 0..self.groups.len() {
            let Some(target)=self.groups[i].attack_target.clone() else{continue;};
            let actor=self.groups[i].country.clone();
            let live=self.campaigns.iter().any(|c|c.active&&((c.a==actor&&c.b==target.country)||(c.b==actor&&c.a==target.country)));
            let unsupported=target.kind=="group"&&self.groups.iter().find(|v|v.id==target.id).is_some_and(|v|!["infantry","armor"].contains(&v.branch.as_str()));
            let position=self.tactical_target(&target.kind,target.id).filter(|(country,_)|*country==target.country).map(|(_,point)|point);
            let g=&mut self.groups[i];
            if unsupported{g.automatic=true;g.ai_plan=None;g.attack_target=None;g.destination=None;g.destination_region=None;if g.personnel>0.&&g.ready_hour<=hour{g.status="ready".into();}continue;}
            if !live||position.is_none()||g.personnel<1. {if g.personnel>0.{g.automatic=true;g.ai_plan=None;}g.attack_target=None;g.destination=None;g.destination_region=None;if g.personnel>0.&&g.ready_hour<=hour{g.status="ready".into();}continue;}
            g.destination=position;g.destination_region=Some(target.region_id);
        }
    }
    pub(crate) fn resolve_assaults(&mut self,n:&mut Nation,e:&Economy,hour:u64,dt:f64) {
        for i in 0..self.groups.len() {
            let g=self.groups[i].clone();let Some(target)=g.attack_target.clone() else{continue;};
            if g.status=="destroyed"||g.ready_hour>hour{continue;}
            let Some((_,position))=self.tactical_target(&target.kind,target.id) else{continue;};
            if distance(g.position,position)>30.{continue;}
            self.groups[i].status="attacking".into();
            // City sieges resolve individually in city_battles, including manual orders.
            if target.kind=="city"{continue;}
            let ground=|v:&crate::operations::Group|v.status!="destroyed"&&v.ready_hour<=hour&&["infantry","armor"].contains(&v.branch.as_str());
            let attack_power=self.groups.iter().filter(|v|v.country==g.country&&ground(v)&&distance(v.position,position)<30.).map(|v|self.battle_power(v,n,e)).sum::<f64>();
            let (defenders,defense_power)=self.groups.iter().filter(|v|v.country==target.country&&ground(v)&&distance(v.position,position)<45.).fold((0.,0.),|(people,power),v|(people+v.personnel,power+self.battle_power(v,n,e)));
            let duration=crate::city_battles::capture_duration(attack_power,defense_power,defenders);
            if let Some(t)=self.groups[i].attack_target.as_mut(){t.assault_hours=if let Some(hours)=duration{(t.assault_hours+24./hours*dt).min(24.)}else{(t.assault_hours-0.1*dt).max(0.)};}
            if self.groups[i].attack_target.as_ref().is_none_or(|t|t.assault_hours<24.)||target.kind=="group"{continue;}
            let Some(campaign)=self.campaigns.iter_mut().find(|c|c.active&&((c.a==g.country&&c.b==target.country)||(c.b==g.country&&c.a==target.country))) else{continue;};
            let campaign_id=campaign.id;
            let name=self.region_weights.iter().find(|r|r.region_id==target.region_id).map(|r|r.name.clone()).unwrap_or_else(||format!("Province #{}",target.region_id));
            let secured=self.cities.iter().filter(|v|v.region_id==target.region_id).all(|v|v.controller()==g.country);
            if secured{self.secure_province(n,campaign_id,target.region_id,&g.country,&target.country);}
            if target.kind=="base"{if let Some(base)=self.bases.iter_mut().find(|b|b.id==target.id){base.health=0.;}self.material_loss(campaign_id,&target.country,"base",1.);}
            self.groups[i].attack_target=None;self.groups[i].destination=None;self.groups[i].destination_region=None;self.groups[i].automatic=true;self.groups[i].ai_plan=None;self.groups[i].status="ready".into();
            self.report(hour,Some(campaign_id),&g.country,format!("Objectif neutralisé dans {name} après un assaut terrestre ; la durée dépend de la puissance des deux camps. {}",if secured{"Province sécurisée ; annexion à négocier par traité."}else{"D’autres villes doivent être prises pour sécuriser la province."}));
        }
        let _=e;
    }
}
