//! Country-wide objectives, distinct city control and automatic advance.
use std::collections::{HashMap,HashSet};
use crate::{operations::{Operations,City,Campaign,distance},nation::{Nation,Control}};

impl City {pub fn controller(&self)->&str{self.controlled_by.as_deref().unwrap_or(&self.country)}}

impl Operations {
    pub(crate) fn map_war_cities(&mut self,n:&Nation){
        let countries:HashSet<_>=self.campaigns.iter().filter(|c|c.active).flat_map(|c|[c.a.clone(),c.b.clone()]).collect();
        for country in countries{
            if !self.mapped_countries.insert(country.clone()){continue;}
            let mut known:HashSet<_>=self.cities.iter().map(|c|(c.region_id,c.name.clone())).collect();
            let regions:HashSet<_>=self.region_weights.iter().filter(|r|n.controls.iter().find(|v|v.region_id==r.region_id).map(|v|if v.occupied{v.original.as_str()}else{v.owner.as_str()}).unwrap_or(&r.country)==country).map(|r|r.region_id).collect();
            let mut towns:Vec<_>=self.atlas_cities["features"].as_array().into_iter().flatten().filter(|f|f["properties"]["REGION_ID"].as_u64().is_some_and(|id|regions.contains(&(id as u32)))).cloned().collect();
            towns.sort_by(|a,b|b["properties"]["POP_MAX"].as_f64().unwrap_or(0.).total_cmp(&a["properties"]["POP_MAX"].as_f64().unwrap_or(0.)));
            let mut counts=HashMap::<u32,u32>::new();
            for f in towns{
                let p=&f["properties"];let region=p["REGION_ID"].as_u64().unwrap_or(0) as u32;let count=counts.entry(region).or_default();if *count>=5{continue;}*count+=1;
                let place_id=p["PLACE_ID"].as_u64().unwrap_or(0);let name=p["NAME"].as_str().unwrap_or("Ville").to_owned();if known.contains(&(region,name.clone()))||self.cities.len()>=15000{continue;}
                let (Some(x),Some(y))=(f["geometry"]["coordinates"][0].as_f64(),f["geometry"]["coordinates"][1].as_f64())else{continue;};
                let controlled_by=n.controls.iter().find(|v|v.region_id==region&&v.occupied&&v.owner!=country).map(|v|v.owner.clone());
                let occupied_since=controlled_by.as_ref().and_then(|_|self.campaigns.iter().find(|c|c.active&&(c.a==country||c.b==country)).map(|c|c.started_hour));
                known.insert((region,name.clone()));let id=self.id();self.cities.push(City{id,place_id,country:country.clone(),name,region_id:region,position:[x,y],population:p["POP_MAX"].as_f64().unwrap_or(0.).max(0.),damage:0.,controlled_by,occupied_since});
            }
        }
    }

    /// Repair cities assigned to a third party while it was fighting the occupier,
    /// but was not at war with the city's legal owner. Annexed cities are unchanged.
    pub(crate) fn reconcile_neutral_liberations(&mut self,n:&mut Nation){
        let active:Vec<(String,String)>=self.campaigns.iter().filter(|c|c.active).map(|c|(c.a.clone(),c.b.clone())).collect();
        let mut restored=HashSet::<u32>::new();
        for city in &mut self.cities{
            let Some(controller)=city.controlled_by.as_ref()else{continue;};
            let involved=active.iter().any(|(a,b)|a==controller||b==controller);
            let hostile=active.iter().any(|(a,b)|(a==controller&&b==&city.country)||(b==controller&&a==&city.country));
            if controller!=&city.country&&involved&&!hostile{
                restored.insert(city.region_id);city.controlled_by=None;city.occupied_since=None;
            }
        }
        for region in restored{
            let Some(control)=n.controls.iter_mut().find(|c|c.region_id==region&&c.occupied)else{continue;};
            if self.cities.iter().filter(|city|city.region_id==region).all(|city|city.controller()==control.original){
                control.owner=control.original.clone();control.occupied=false;
                for campaign in &mut self.campaigns{campaign.occupied.retain(|id|*id!=region);}
            }
        }
    }

    pub(crate) fn secure_province(&mut self,n:&mut Nation,campaign:u64,region:u32,actor:&str,original:&str){
        let legal=n.controls.iter().find(|v|v.region_id==region).map(|v|if v.occupied{v.original.clone()}else{v.owner.clone()}).unwrap_or_else(||original.into());
        let occupied=legal!=actor;
        if let Some(v)=n.controls.iter_mut().find(|v|v.region_id==region){v.original=legal;v.owner=actor.into();v.occupied=occupied;}
        else{let name=self.region_weights.iter().find(|r|r.region_id==region).map(|r|r.name.clone()).unwrap_or_else(||format!("Province #{region}"));n.controls.push(Control{region_id:region,name,original:legal,owner:actor.into(),occupied});}
        if let Some(c)=self.campaigns.iter_mut().find(|v|v.id==campaign){if occupied&&!c.occupied.contains(&region){c.occupied.push(region);}else if !occupied{c.occupied.retain(|id|*id!=region);}}
    }

    pub(crate) fn tick_rural_fronts(&mut self,n:&mut Nation,hour:u64){
        let groups:Vec<_>=self.groups.iter().filter(|g|g.automatic&&g.personnel>100.&&g.ready_hour<=hour&&g.status!="destroyed"&&["infantry","armor"].contains(&g.branch.as_str())&&g.destination.is_none()&&g.stationed_since.is_some_and(|h|hour.saturating_sub(h)>=24)).cloned().collect();
        for g in groups{let Some(region)=g.destination_region else{continue;};if self.cities.iter().any(|v|v.region_id==region){continue;}
            let Some(r)=self.region_weights.iter().find(|r|r.region_id==region).cloned()else{continue;};
            let owner=n.controls.iter().find(|v|v.region_id==region).map(|v|v.owner.clone()).unwrap_or(r.country.clone());
            let Some(c)=self.campaigns.iter().find(|c|c.active&&((c.a==g.country&&c.b==owner)||(c.b==g.country&&c.a==owner))).cloned()else{continue;};
            if self.groups.iter().any(|v|v.country==owner&&v.personnel>100.&&v.status!="destroyed"&&v.ready_hour<=hour&&distance(v.position,g.position)<120.){if let Some(v)=self.groups.iter_mut().find(|v|v.id==g.id){v.stationed_since=Some(hour);}continue;}
            self.secure_province(n,c.id,region,&g.country,&owner);self.report(hour,Some(c.id),&g.country,format!("{} sécurisée après 24 heures de contrôle territorial sans défense organisée.",r.name));
        }
    }

    pub(crate) fn territorial_score(&self,c:&Campaign,n:&Nation)->f64{
        let mut cities=HashMap::<u32,(f64,f64,f64)>::new();
        for v in &self.cities{let entry=cities.entry(v.region_id).or_default();entry.0+=1.;if v.controller()==c.a{entry.1+=1.;}if v.controller()==c.b{entry.2+=1.;}}
        let territory=|country:&str,enemy:&str|{
            let regions:Vec<_>=self.region_weights.iter().filter(|r|n.controls.iter().find(|v|v.region_id==r.region_id).map(|v|if v.occupied{v.original.as_str()}else{v.owner.as_str()}).unwrap_or(&r.country)==country).collect();
            let captured=regions.iter().map(|r|cities.get(&r.region_id).map(|v|if enemy==c.a{v.1/v.0}else{v.2/v.0}).unwrap_or_else(||if n.controls.iter().any(|v|v.region_id==r.region_id&&v.owner==enemy){1.}else{0.})).sum::<f64>();
            captured/regions.len().max(1) as f64
        };
        (territory(&c.b,&c.a)-territory(&c.a,&c.b))*100.
    }
}
