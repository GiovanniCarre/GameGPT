use serde::{Deserialize,Serialize};
use std::collections::HashMap;
use crate::{operations::{Operations,Point,distance},nation::{Nation,Region},economy::Economy};
#[derive(Clone,Serialize,Deserialize)]
pub struct Factory{pub id:u64,pub country:String,pub region_id:u32,pub name:String,pub resource:String,pub capacity:f64,pub ready_hour:u64,pub produced:f64,pub enabled:bool,#[serde(default)]pub last_output:f64,#[serde(default)]pub buffer:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct Depot{pub country:String,pub ammunition:f64,pub fuel:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct ArmsSale{pub id:u64,pub target:String,pub resource:String,pub quantity:f64,pub unit_price:f64,pub answer_hour:u64,pub status:String,pub reason:String}
#[derive(Clone,Serialize,Deserialize)]
pub struct TerritorialImpact{pub country:String,pub occupation:f64,pub damage:f64,pub unavailable_population:f64,pub unavailable_output:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct RegionalImpact{pub region_id:u32,pub country:String,pub name:String,pub devastation:f64,pub occupation:f64,pub population_estimate:f64,pub displaced_estimate:f64,pub production_loss:f64}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum IndustryDecision{Build{region_id:u32,resource:String,capacity:f64},Toggle{id:u64,enabled:bool},Sell{target:String,resource:String,quantity:f64,unit_price:f64}}
pub fn resource_label(resource:&str)->&str{match resource{"fuel"=>"carburant","ammunition"=>"munitions","missiles"=>"missiles",_=>"intercepteurs"}}
pub fn resource_price(resource:&str)->f64{match resource{"fuel"=>0.2,"ammunition"=>0.35,"missiles"=>2.,_=>2.}}
pub fn resource_capacity(resource:&str)->f64{if ["missiles","interceptors"].contains(&resource){100_000.}else{5000.}}
impl Operations{
    pub(crate) fn industry_act(&mut self,n:&mut Nation,e:&mut Economy,regions:&[Region],hour:u64,decision:IndustryDecision)->Result<String,&'static str>{
        let code=e.profile.code.clone();
        match decision{
            IndustryDecision::Build{region_id,resource,capacity}=>{
                if !["missiles","interceptors"].contains(&resource.as_str())||!capacity.is_finite()||capacity<1.||capacity>(if resource=="missiles"||resource=="interceptors"{20.}else{200.}){return Err("Capacité : 1 à 200 lots par jour, ou 1 à 20 projectiles par jour.");}
                let r=regions.iter().find(|r|r.id==region_id).ok_or("Province inconnue.")?;
                if n.owner(r)!=code||n.controls.iter().any(|c|c.region_id==region_id&&c.occupied)||self.bankrupt(&code){return Err("Implantation nationale non occupée et accès au financement nécessaires.");}
                if self.factories.iter().filter(|f|f.country==code&&f.resource!="fuel").count()>=30{return Err("Maximum trente établissements nationaux.");}

                let cost=capacity*match resource.as_str(){"fuel"=>8.,"ammunition"=>5.,"missiles"=>150.,_=>100.};
                if cost>e.gdp()*0.03{return Err("Le chantier dépasse 3 % du PIB ; réduisez sa capacité.");}e.transfer(cost);
                let id=self.id();self.factories.push(Factory{id,country:code,region_id,name:format!("{} de {}",if resource=="fuel"{"Raffinerie"}else{"Usine"},r.label()),resource,capacity,ready_hour:hour+if capacity<=50. {336}else{720},produced:0.,enabled:true,last_output:0.,buffer:0.});
                Ok("Chantier financé. La production quotidienne paiera ses intrants et remplira vos dépôts.".into())
            },
            IndustryDecision::Toggle{id,enabled}=>{let f=self.factories.iter_mut().find(|f|f.id==id&&f.country==code).ok_or("Usine nationale introuvable.")?;f.enabled=enabled;Ok("Activité de l’établissement enregistrée.".into())},
            IndustryDecision::Sell{target,resource,quantity,unit_price}=>{
                let r=n.relations.iter().find(|r|r.code==target).ok_or("Acheteur inconnu.")?;
                if self.fighting(&code,&target)||r.sanctions||r.population<=1.{return Err("Commerce impossible avec un ennemi, un pays sous sanctions ou intégré à un autre État.");}
                if !["missiles","interceptors"].contains(&resource.as_str())||!quantity.is_finite()||quantity<1.||quantity>2000.||quantity.fract()!=0.||!unit_price.is_finite()||unit_price<resource_price(&resource)*0.5||unit_price>resource_price(&resource)*1.5{return Err("Lot entier de 1 à 2 000 unités ; prix entre 50 % et 150 % du tarif de référence.");}

                if self.resource_stock(n,&code,&resource,&code)<quantity{return Err("Stock insuffisant pour proposer ce lot.");}
                if self.arms_sales.iter().filter(|s|s.status=="pending").count()>=12{return Err("Douze négociations commerciales sont déjà en cours.");}
                if self.arms_sales.len()>=80{if let Some(i)=self.arms_sales.iter().position(|s|s.status!="pending"){self.arms_sales.remove(i);}else{return Err("Carnet de commandes complet.");}}
                let id=self.id();self.arms_sales.push(ArmsSale{id,target,resource,quantity,unit_price,answer_hour:hour+48,status:"pending".into(),reason:"L’acheteur étudie la commande ; stock vérifié à la livraison.".into()});Ok("Offre transmise ; réponse sous 48 heures, paiement et livraison si elle est acceptée.".into())
            }
        }
    }
    pub(crate) fn resource_stock(&self,n:&Nation,country:&str,resource:&str,player:&str)->f64{
        match resource{"missiles"|"interceptors"=>self.arsenals.iter().find(|a|a.country==country).map(|a|f64::from(a.missiles)).unwrap_or(0.),_ if country==player=>if resource=="fuel"{n.military.fuel}else{n.military.ammunition},_=>self.depots.iter().find(|d|d.country==country).map(|d|if resource=="fuel"{d.fuel}else{d.ammunition}).unwrap_or(0.)}
    }
    pub(crate) fn change_stock(&mut self,n:&mut Nation,country:&str,resource:&str,amount:f64,player:&str){
        match resource{"missiles"|"interceptors"=>{if let Some(a)=self.arsenals.iter_mut().find(|a|a.country==country){let stock=&mut a.missiles;*stock=(f64::from(*stock)+amount).clamp(0.,100_000.) as u32;}},_ if country==player=>{let stock=if resource=="fuel"{&mut n.military.fuel}else{&mut n.military.ammunition};*stock=(*stock+amount).clamp(0.,5000.);},_=>{if !self.depots.iter().any(|d|d.country==country){self.depots.push(Depot{country:country.into(),ammunition:0.,fuel:0.});}if let Some(d)=self.depots.iter_mut().find(|d|d.country==country){let stock=if resource=="fuel"{&mut d.fuel}else{&mut d.ammunition};*stock=(*stock+amount).clamp(0.,5000.);}}}
    }
    pub(crate) fn territory_impacts(&mut self,n:&Nation,e:&Economy){
        let mut urban=HashMap::<u32,(f64,f64,f64)>::new();
        for city in &self.cities{let v=urban.entry(city.region_id).or_default();v.0+=1.;if city.controller()!=city.country{v.1+=1.;}v.2+=city.damage/100.;}
        let mut countries=HashMap::<String,(f64,f64,f64)>::new();
        for region in &self.region_weights{
            let control=n.controls.iter().find(|c|c.region_id==region.region_id);
            let legal=control.map(|c|if c.occupied{&c.original}else{&c.owner}).unwrap_or(&region.country);
            let city=urban.get(&region.region_id);
            let occupied=city.map(|v|v.1/v.0).unwrap_or(if control.is_some_and(|c|c.occupied&&c.owner!=*legal){1.}else{0.});
            let damage=city.map(|v|v.2/v.0).unwrap_or(0.);
            let v=countries.entry(legal.clone()).or_default();v.0+=region.weight;v.1+=region.weight*occupied;v.2+=region.weight*damage;
        }
        self.regional_impacts=self.region_weights.iter().map(|region|{
            let control=n.controls.iter().find(|c|c.region_id==region.region_id);
            let legal=control.map(|c|if c.occupied{&c.original}else{&c.owner}).unwrap_or(&region.country);
            let total=countries.get(legal).map(|v|v.0).unwrap_or(1.).max(1.);
            let share=region.weight/total;
            let (pop,gdp)=if *legal==e.profile.code{(n.demography.population,e.gdp())}else{n.relations.iter().find(|r|r.code==*legal).map(|r|(r.population,r.gdp)).unwrap_or((0.,0.))};
            let city=urban.get(&region.region_id);
            let occupation=city.map(|v|v.1/v.0).unwrap_or(if control.is_some_and(|c|c.occupied&&c.owner!=*legal){1.}else{0.});
            let devastation=city.map(|v|v.2/v.0).unwrap_or(0.).clamp(0.,1.);
            let displaced=pop*share*devastation*0.4;
            RegionalImpact{region_id:region.region_id,country:legal.clone(),name:region.name.clone(),devastation,occupation,population_estimate:(pop*share-displaced).max(0.),displaced_estimate:displaced,production_loss:gdp*share*(occupation+(1.-occupation)*devastation*0.8)}
        }).collect();
        self.territorial_impacts=countries.into_iter().map(|(country,(weight,occupied,damage))|{let occupation=(occupied/weight.max(1.)).clamp(0.,1.);let damage=(damage/weight.max(1.)).clamp(0.,1.);let (pop,gdp)=if country==e.profile.code{(n.demography.population,e.gdp())}else{n.relations.iter().find(|r|r.code==country).map(|r|(r.population,r.gdp)).unwrap_or((0.,0.))};TerritorialImpact{country,occupation,damage,unavailable_population:pop*occupation,unavailable_output:gdp*(occupation+(1.-occupation)*damage*0.8)}}).collect();
    }
    pub(crate) fn tick_industry(&mut self,n:&mut Nation,e:&mut Economy,hour:u64){
        self.territory_impacts(n,e);
        if hour%24!=0{return;}
        let player=e.profile.code.clone();
        // Matériel détruit : son remplacement pèse sur les finances publiques de chaque pays.
        for (country,bill) in std::mem::take(&mut self.war_bills){if bill<=0.{continue;}if country==player{e.transfer(bill);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==country){r.debt+=bill;}}
        for impact in &self.territorial_impacts{if impact.country!=player{if let Some(r)=n.relations.iter_mut().find(|r|r.code==impact.country){r.debt+=impact.unavailable_output*r.revenue_ratio/100./365.;}}}
        for city in &mut self.cities{if city.damage>0.&&!self.battles.iter().any(|b|b.city==city.id&&b.status=="active")&&city.controller()==city.country{let speed=if city.country==player{(e.services[6]/100.).clamp(0.1,1.5)*if e.credit_blocked{0.2}else{1.}}else{0.8};let restored=city.damage.min(0.08*speed);city.damage-=restored;if city.country==player{e.transfer(restored*city.population*0.00002);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==city.country){r.debt+=restored*city.population*0.00002;}}}
        for i in 0..self.factories.len(){let f=self.factories[i].clone();self.factories[i].last_output=0.;if !["missiles","interceptors"].contains(&f.resource.as_str())||!f.enabled||f.ready_hour>hour{continue;}
            let legal=n.controls.iter().find(|c|c.region_id==f.region_id).map(|c|&c.owner).unwrap_or(&f.country);
            if legal!=&f.country||self.cities.iter().any(|v|v.region_id==f.region_id&&v.controller()!=f.country)||self.bankrupt(&f.country){continue;}
            let damage=self.cities.iter().filter(|v|v.region_id==f.region_id).map(|v|v.damage).fold(0_f64,f64::max)/100.;
            let efficiency=if f.country==player{n.society.production_rate*(1.-n.energy.shortage)*(1.-damage)}else{1.-damage};
            let wartime=if self.campaigns.iter().any(|c|c.active&&(c.a==f.country||c.b==f.country)){0.3}else{1.};
            let mut output=(f.capacity*efficiency.clamp(0.,1.5)*wartime).min(resource_capacity(&f.resource)-self.resource_stock(n,&f.country,&f.resource,&player)).max(0.);if ["missiles","interceptors"].contains(&f.resource.as_str()){self.factories[i].buffer+=output;output=self.factories[i].buffer.floor().min(resource_capacity(&f.resource)-self.resource_stock(n,&f.country,&f.resource,&player));self.factories[i].buffer-=output;}
            if f.country==player&&self.force_plan.active&&["missiles","interceptors"].contains(&f.resource.as_str()){
                if let Some(goal)=self.force_plan.targets.iter().find(|t|t.kind=="missiles"){
                    output=output.min((f64::from(goal.quantity)-self.resource_stock(n,&player,"missiles",&player)).max(0.));
                }
            }
            if output<=0.{continue;}let cost=output*resource_price(&f.resource)*0.4+0.02;
            if f.country==player{e.transfer(cost);}else if let Some(r)=n.relations.iter_mut().find(|r|r.code==f.country){r.debt+=cost;}
            self.change_stock(n,&f.country,&f.resource,output,&player);self.factories[i].produced+=output;self.factories[i].last_output=output;
        }
        self.territory_impacts(n,e);
        for i in 0..self.arms_sales.len(){let s=self.arms_sales[i].clone();if s.status!="pending"||s.answer_hour>hour{continue;}
            if !["missiles","interceptors"].contains(&s.resource.as_str()){self.arms_sales[i].status="refused".into();self.arms_sales[i].reason="Seuls les missiles et intercepteurs se vendent désormais.".into();continue;}
            let buyer=n.relations.iter().find(|r|r.code==s.target).cloned();
            let reason=if buyer.as_ref().is_none_or(|r|r.sanctions||r.population<=1.||r.score()< -55.)||self.fighting(&player,&s.target){Some("Refus diplomatique : guerre, sanctions ou confiance insuffisante.")}
                else if self.bankrupt(&s.target)||s.quantity*s.unit_price>buyer.as_ref().unwrap().gdp*0.005||s.unit_price>resource_price(&s.resource)*1.2{Some("L’acheteur refuse ce prix ou ne peut pas financer ce lot.")}

                else if self.resource_stock(n,&player,&s.resource,&player)<s.quantity||self.resource_stock(n,&s.target,&s.resource,&player)+s.quantity>resource_capacity(&s.resource){Some("Livraison annulée : stock vendeur insuffisant ou dépôt acheteur plein.")}else{None};
            if let Some(reason)=reason{self.arms_sales[i].status="refused".into();self.arms_sales[i].reason=reason.into();}
            else{self.change_stock(n,&player,&s.resource,-s.quantity,&player);self.change_stock(n,&s.target,&s.resource,s.quantity,&player);let receipt=s.quantity*s.unit_price;e.transfer(-receipt);if let Some(r)=n.relations.iter_mut().find(|r|r.code==s.target){r.debt+=if r.currency==e.profile.currency{receipt}else if e.profile.currency=="EUR"{receipt*1.1}else{receipt/1.1};r.trust=(r.trust+1.).min(100.);}self.arms_sales[i].status="delivered".into();self.arms_sales[i].reason="Lot payé et livré ; stocks des deux pays actualisés.".into();}
            self.report(hour,None,&player,format!("Commerce #{} avec {} : {}. {:.0} lots de {}, {:.1} millions {}.",s.id,s.target,self.arms_sales[i].reason,s.quantity,resource_label(&s.resource),s.quantity*s.unit_price,e.profile.currency));
        }
    }
    pub(crate) fn army_ceiling(&self,country:&str,hour:u64)->f64{self.treaties.iter().filter(|t|t.status=="accepted"&&t.restriction_until.is_some_and(|h|h>hour)&&if t.proposer==t.a{t.b==country}else{t.a==country}).filter_map(|t|t.army_limit).fold(f64::INFINITY,f64::min)}
    pub(crate) fn arms_restricted(&self,country:&str,hour:u64)->bool{self.army_ceiling(country,hour).is_finite()}
    pub(crate) fn neighboring_regions(&mut self,regions:&[Region]){
        if !self.region_neighbors.is_empty()&&!self.adjacency.is_empty(){return;}fn points(value:&serde_json::Value,out:&mut Vec<Point>){if let Some(a)=value.as_array(){if a.len()>=2&&a[0].is_number(){if let (Some(x),Some(y))=(a[0].as_f64(),a[1].as_f64()){out.push([x,y]);}}else{for v in a{points(v,out);}}}}
        let mut vertices=HashMap::<(i64,i64),Vec<u32>>::new();
        for r in regions{if let Some(g)=&r.geometry{let mut coords=vec![];points(&g["coordinates"],&mut coords);let unique:std::collections::HashSet<_>=coords.into_iter().map(|p|((p[0]*1000.).round() as i64,(p[1]*1000.).round() as i64)).collect();for point in unique{vertices.entry(point).or_default().push(r.id);}}}
        let mut pairs=HashMap::<(u32,u32),usize>::new();for ids in vertices.values(){for a in 0..ids.len(){for b in a+1..ids.len(){let pair=(ids[a].min(ids[b]),ids[a].max(ids[b]));*pairs.entry(pair).or_default()+=1;}}}
        self.region_neighbors=pairs.into_iter().filter(|(_,count)|*count>=2).map(|(pair,_)|pair).collect();
        self.region_neighbors.sort_unstable();
        // Table de voisinage des provinces, utilisée pour les déplacements et le front des divisions.
        self.adjacency.clear();
        for &(a,b) in &self.region_neighbors{self.adjacency.entry(a).or_default().push(b);self.adjacency.entry(b).or_default().push(a);}
        for list in self.adjacency.values_mut(){list.sort_unstable();}
    }
    pub(crate) fn border_claims(&self,n:&Nation,winner:&str,loser:&str)->Vec<u32>{
        let owner=|id:u32|self.region_weights.iter().find(|r|r.region_id==id).map(|r|n.controls.iter().find(|c|c.region_id==id).map(|c|if c.occupied{c.original.as_str()}else{c.owner.as_str()}).unwrap_or(&r.country));
        let own:std::collections::HashSet<_>=self.region_weights.iter().filter(|r|owner(r.region_id)==Some(winner)).map(|r|r.region_id).collect();
        let mut options:Vec<_>=self.region_weights.iter().filter(|r|owner(r.region_id)==Some(loser)&&n.controls.iter().any(|c|c.region_id==r.region_id&&c.occupied&&c.owner==winner)).filter_map(|r|{let adjacent=self.region_neighbors.iter().any(|(a,b)|(*a==r.region_id&&own.contains(b))||(*b==r.region_id&&own.contains(a)));let km=r.position.map(|p|self.region_weights.iter().filter(|v|own.contains(&v.region_id)).filter_map(|v|v.position.map(|q|distance(p,q))).fold(f64::INFINITY,f64::min)).unwrap_or(f64::INFINITY);(adjacent||km<140.).then_some((!adjacent,km,r.region_id))}).collect();
        options.sort_by(|a,b|a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));options.into_iter().take(3).map(|(_,_,id)|id).collect()
    }
}






