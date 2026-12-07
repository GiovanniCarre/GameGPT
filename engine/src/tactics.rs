use crate::{economy::Economy,nation::{Nation,Region},operations::{Operations,Point,contains}};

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
        // Une division attaque toujours une zone : celle de la cible.
        let target_zone=if kind=="group"{self.groups.iter().find(|v|v.id==target).map(|v|v.zone_id).filter(|z|*z>0)}else{None};
        let region=match kind{
            "city"=>self.cities.iter().find(|c|c.id==target).map(|c|c.region_id),
            "base"=>self.bases.iter().find(|b|b.id==target).map(|b|b.region_id),
            _=>self.groups.iter().find(|v|v.id==target).map(|v|v.region_id).filter(|r|*r>0),
        }.or_else(||regions.iter().find(|r|r.geometry.as_ref().is_some_and(|geometry|contains(geometry,position))).map(|r|r.id)).ok_or("Les forces terrestres ne peuvent pas attaquer une cible en mer.")?;
        let index=self.groups.iter().position(|g|g.id==group).ok_or("Division introuvable.")?;
        let zone=target_zone.or_else(||self.zone_near(region,position)).ok_or("Zone de la cible introuvable.")?;
        let control=self.controllers(n);let message=self.order_division(&control,index,zone)?;
        self.groups[index].automatic=false;self.groups[index].army=None;
        Ok(message.into())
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

}
