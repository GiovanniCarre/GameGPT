//! Aggregate hourly electricity model. Costs, load profiles and plants are game assumptions.
use crate::{economy::Economy,nation::Nation};
use serde::{Deserialize,Serialize};
pub const KINDS:[&str;6]=["nuclear","gas","coal","hydro","wind","solar"];
const FACTORS:[f64;6]=[0.78,0.65,0.65,0.4,0.3,0.18];
const CAPEX:[f64;7]=[6500.,900.,2200.,3500.,1500.,750.,250.];
const DELAYS:[u64;7]=[61320,6570,13140,17520,8760,4380,2190];
pub fn technology(kind:&str)->Option<usize>{KINDS.iter().position(|k|*k==kind).or_else(||if kind=="storage"{Some(6)}else{None})}
pub fn label(kind:&str)->&str{match kind{"nuclear"=>"Nucléaire","gas"=>"Gaz","coal"=>"Charbon","hydro"=>"Hydraulique","wind"=>"Éolien","solar"=>"Solaire","storage"=>"Stockage",_=>"Projet"}}
#[derive(Clone,Serialize,Deserialize,PartialEq)]
#[serde(deny_unknown_fields)]
pub struct GridPolicy{pub consumer_tariff:f64,pub maintenance:f64,pub efficiency:f64,pub rationing:f64,pub export_surplus:bool,pub dispatch:[f64;6]}
impl Default for GridPolicy{fn default()->Self{Self{consumer_tariff:80.,maintenance:0.1,efficiency:0.,rationing:0.,export_surplus:false,dispatch:[100.;6]}}}
impl GridPolicy{pub fn validate(&self)->Result<(), &'static str>{if [(self.consumer_tariff,10.,500.),(self.maintenance,0.,1.),(self.efficiency,0.,1.),(self.rationing,0.,30.)].iter().any(|(x,a,b)|!x.is_finite()||x<a||x>b)||self.dispatch.iter().any(|x|!x.is_finite()||*x<0.||*x>100.){Err("Plan électrique invalide : tarifs, réseau, sobriété ou disponibilité hors limites.")}else{Ok(())}}}
#[derive(Clone,Serialize,Deserialize)]
pub struct Plant{pub kind:String,pub capacity_gw:f64,pub available_gw:f64,pub generation_gw:f64}
#[derive(Clone,Serialize,Deserialize)]
pub struct Project{pub id:u64,pub kind:String,pub capacity:f64,pub cost:f64,pub start_hour:u64,pub finish_hour:u64,pub status:String}
#[derive(Clone,Serialize,Deserialize)]
pub struct Pipeline{pub kind:String,pub capacity:f64,pub finish_hour:u64}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Grid{
    pub initialized:bool,pub next_id:u64,pub policy:GridPolicy,pub plants:Vec<Plant>,pub projects:Vec<Project>,pub pipeline:Vec<Pipeline>,
    pub investment_reserve:f64,pub storage_capacity:f64,pub storage_charge:f64,pub storage_flow:f64,
    pub demand_gw:f64,pub gross_demand_gw:f64,pub delivered_gw:f64,pub exports:f64,pub losses:f64,pub wholesale_price:f64,
    pub annual_public_cost:f64,pub annual_fuel_cost:f64,pub annual_subsidy:f64,pub annual_export_receipts:f64,pub efficiency_index:f64,
    pub consumer_price:f64,
    pub unserved_gwh:f64,pub blackout_hours:u64,pub last_blackout_hour:Option<u64>,pub last_auto_hour:Option<u64>,
}
impl Default for Grid{fn default()->Self{Self{initialized:false,next_id:1,policy:GridPolicy::default(),plants:vec![],projects:vec![],pipeline:vec![],investment_reserve:0.,storage_capacity:0.,storage_charge:0.,storage_flow:0.,demand_gw:0.,gross_demand_gw:0.,delivered_gw:0.,exports:0.,losses:6.,wholesale_price:80.,annual_public_cost:0.,annual_fuel_cost:0.,annual_subsidy:0.,annual_export_receipts:0.,efficiency_index:1.,consumer_price:80.,unserved_gwh:0.,blackout_hours:0,last_blackout_hour:None,last_auto_hour:None}}}
impl Nation{
    /// Estimate the extra average demand introduced by a territorial transfer,
    /// and integrate enough existing local generation to cover 90% on average.
    pub(crate) fn integrate_annexed_electricity(&mut self,e:&Economy,previous_population:f64,previous_real_gdp:f64)->f64{
        if !self.grid.initialized||previous_population<=0.||previous_real_gdp<=0.{return 0.;}
        let demand=|population:f64,gdp:f64|{
            self.initial_demand*(gdp/self.initial_real_gdp.max(1.)).powf(0.7)*(population/self.initial_population.max(1.)).powf(0.3)
                /(e.services[8]/100.).clamp(0.5,2.).powf(0.15)/self.grid.efficiency_index.max(0.01)*self.development.demand_factor()/8.76
        };
        let additional=(demand(self.demography.population,e.real_gdp)-demand(previous_population,previous_real_gdp)).max(0.);
        let delivered_target=additional*0.9;
        if delivered_target<=0.{return 0.;}
        let loss_factor=(1.-self.grid.losses/100.).clamp(0.5,1.);
        let current_average=self.grid.plants.iter().enumerate().map(|(i,p)|p.capacity_gw*FACTORS.get(i).copied().unwrap_or(0.)).sum::<f64>();
        if current_average>0.{
            let scale=1.+delivered_target/(current_average*loss_factor);
            for plant in &mut self.grid.plants{plant.capacity_gw*=scale;}
        }else if let Some(plant)=self.grid.plants.iter_mut().find(|p|p.kind=="nuclear"){
            plant.capacity_gw+=delivered_target/(FACTORS[0]*loss_factor);
        }
        delivered_target
    }
}

impl Grid{
    pub fn initialize(&mut self,n:&Nation){
        if self.initialized{return;}self.initialized=true;
        let shares=[n.energy.nuclear_share/100.,(100.-n.energy.nuclear_share-n.energy.renewable_share).max(0.)/100.*0.7,(100.-n.energy.nuclear_share-n.energy.renewable_share).max(0.)/100.*0.3,n.energy.renewable_share/100.*0.3,n.energy.renewable_share/100.*0.4,n.energy.renewable_share/100.*0.3];
        self.plants=KINDS.iter().enumerate().map(|(i,k)|Plant{kind:(*k).into(),capacity_gw:n.energy.capacity*shares[i]/FACTORS[i]/8.76,available_gw:0.,generation_gw:0.}).collect();
        self.storage_capacity=n.initial_demand/8.76*1.5;self.storage_charge=self.storage_capacity*0.5;
    }
    pub fn build(&mut self,e:&mut Economy,kind:&str,capacity:f64,hour:u64)->Result<String,&'static str>{
        let index=technology(kind).ok_or("Filière électrique inconnue.")?;let cost=capacity*CAPEX[index];
        if !capacity.is_finite()||capacity<=0.||capacity>100.||cost>e.gdp()*0.03{return Err("Projet invalide : capacité positive et investissement limité à 3 % du PIB par projet.");}
        if self.projects.iter().filter(|p|p.status=="building").count()>=12{return Err("Douze chantiers électriques sont déjà en cours.");}
        if self.projects.len()>=60{if let Some(i)=self.projects.iter().position(|p|p.status!="building"){self.projects.remove(i);}}
        let id=self.next_id;self.next_id+=1;e.transfer(cost);
        self.projects.push(Project{id,kind:kind.into(),capacity,cost,start_hour:hour,finish_hour:hour+DELAYS[index],status:"building".into()});
        Ok(format!("Chantier {} #{id} lancé : {capacity:.3} {}, {cost:.1} millions {} engagés. Mise en service à l’heure {}.",label(kind),if index==6{"GWh"}else{"GW"},e.profile.currency,hour+DELAYS[index]))
    }
    pub fn cancel(&mut self,e:&mut Economy,id:u64)->Result<String,&'static str>{
        let project=self.projects.iter_mut().find(|p|p.id==id&&p.status=="building").ok_or("Ce chantier n’est plus annulable.")?;
        project.status="cancelled".into();let refund=project.cost*0.75;e.transfer(-refund);
        Ok(format!("Chantier #{id} annulé : {refund:.1} millions {} récupérés ; 25 % des engagements restent consommés.",e.profile.currency))
    }
    pub fn tick(&mut self,n:&mut Nation,e:&Economy,hour:u64,dt:f64)->Vec<String>{
        self.initialize(n);let mut notes=vec![];
        for project in &mut self.projects{if project.status=="building"&&hour>=project.finish_hour{project.status="completed".into();if project.kind=="storage"{self.storage_capacity+=project.capacity;}else if let Some(plant)=self.plants.iter_mut().find(|p|p.kind==project.kind){plant.capacity_gw+=project.capacity;}notes.push(format!("{} #{} mis en service : {:.3} {}.",label(&project.kind),project.id,project.capacity,if project.kind=="storage"{"GWh"}else{"GW"}));}}
        for cohort in self.pipeline.iter().filter(|p|p.finish_hour<=hour){if let Some(plant)=self.plants.iter_mut().find(|p|p.kind==cohort.kind){plant.capacity_gw+=cohort.capacity;}}
        self.pipeline.retain(|p|p.finish_hour>hour);
        self.investment_reserve+=e.gdp()*n.policy.energy_investment/100.*dt;
        if dt>0.&&hour%720==0&&self.last_auto_hour!=Some(hour)&&self.investment_reserve>0.{
            self.last_auto_hour=Some(hour);let shares=[n.policy.nuclear_share/100.,(100.-n.policy.nuclear_share-n.policy.renewable_share).max(0.)/100.,0.,n.policy.renewable_share/100.*0.2,n.policy.renewable_share/100.*0.45,n.policy.renewable_share/100.*0.35];
            for i in 0..6{let capacity=self.investment_reserve*shares[i]/CAPEX[i];if capacity>0.{self.pipeline.push(Pipeline{kind:KINDS[i].into(),capacity,finish_hour:hour+DELAYS[i]});}}
            self.investment_reserve=0.;
        }
        let season=(std::f64::consts::TAU*(hour%8760) as f64/8760.).cos();let time=(hour%24) as f64;
        self.efficiency_index+=(1.+self.policy.efficiency*0.2-self.efficiency_index)*dt/2.;
        let base=n.initial_demand*(e.real_gdp/n.initial_real_gdp).powf(0.7)*(n.demography.population/n.initial_population).powf(0.3)/(e.services[8]/100.).clamp(0.5,2.).powf(0.15)/self.efficiency_index*n.development.demand_factor();
        let price_response=(self.policy.consumer_tariff/80.).powf(-0.08).clamp(0.85,1.12);
        self.gross_demand_gw=base/8.76*(1.+season*0.1)*(1.+0.12*(std::f64::consts::TAU*(time-19.)/24.).cos())*price_response;
        self.demand_gw=self.gross_demand_gw*(1.-self.policy.rationing/100.);
        self.losses+=( (7.-self.policy.maintenance*4.-(e.services[6]-100.)*0.02).clamp(2.,15.)-self.losses)*dt;
        let fronts=n.wars.iter().filter(|w|w.active).count() as f64;
        let maintain=(0.9+self.policy.maintenance*0.3).clamp(0.65,1.);let availability=(1.-fronts*0.04-n.military.home_damage*0.003).max(0.4);
        let daylight=(12.-season*3.).clamp(8.,16.);let solar=if (time-12.).abs()<daylight/2.{(std::f64::consts::PI*(time-12.)/daylight).cos()*0.65}else{0.};
        let factors=[0.78,0.75,0.7,(0.4*(1.+season*0.2)).clamp(0.15,0.65),(0.3*(1.+season*0.2+0.15*(hour as f64/18.).sin())).clamp(0.1,0.6),solar];
        for (i,plant) in self.plants.iter_mut().enumerate(){plant.capacity_gw=(plant.capacity_gw*(1.-0.002*dt)).max(0.);plant.available_gw=plant.capacity_gw*factors[i]*maintain*availability*self.policy.dispatch[i]/100.;plant.generation_gw=0.;}
        let loss_factor=1.-self.losses/100.;let mut remaining=self.demand_gw/loss_factor;
        let mut surplus=0.;
        for i in [3,4,5,0,1,2]{let plant=&mut self.plants[i];let produced=plant.available_gw.min(remaining.max(0.));plant.generation_gw=produced;remaining-=produced;surplus+=plant.available_gw-produced;}
        let mut delivered=self.plants.iter().map(|p|p.generation_gw).sum::<f64>()*loss_factor;
        self.storage_flow=0.;
        // A paused refresh estimates the dispatch without consuming or charging stored energy.
        let deficit=(self.demand_gw-delivered).max(0.);let discharge=deficit.min(self.storage_capacity/4.).min(self.storage_charge*0.9);
        self.storage_flow=discharge;delivered+=discharge;
        if dt>0.{self.storage_charge=(self.storage_charge-discharge/0.9).max(0.);}
        if discharge==0.&&surplus>0.{let charge=(surplus*loss_factor).min(self.storage_capacity/4.).min((self.storage_capacity-self.storage_charge)/0.9);if dt>0.{self.storage_charge+=charge*0.9;}self.storage_flow= -charge;surplus=(surplus-charge/loss_factor).max(0.);}
        self.delivered_gw=delivered;let deficit=(self.demand_gw-delivered).max(0.);
        n.energy.imports=deficit.min(self.demand_gw*n.policy.electricity_imports/100.)*8.76;
        n.energy.shortage=((deficit-n.energy.imports/8.76)/self.demand_gw.max(0.000001)).clamp(0.,1.);
        self.exports=if self.policy.export_surplus{surplus.min(self.demand_gw*0.1)*8.76}else{0.};
        // Surplus generation used for charging/export also consumes fuel and emits CO₂.
        let mut surplus_used=(-self.storage_flow).max(0.)/loss_factor+self.exports/8.76;
        for i in [3,4,5,0,1,2]{let plant=&mut self.plants[i];let extra=(plant.available_gw-plant.generation_gw).min(surplus_used.max(0.));plant.generation_gw+=extra;surplus_used-=extra;}
        let generation=self.plants.iter().map(|p|p.generation_gw).sum::<f64>();
        let costs=[35.,75.+e.policy.carbon*0.4,55.+e.policy.carbon*0.9,20.,15.,12.];
        self.annual_fuel_cost=self.plants.iter().enumerate().map(|(i,p)|p.generation_gw*8.76*costs[i]).sum();
        self.wholesale_price=(self.annual_fuel_cost/(generation*8.76).max(0.001)+20.)*e.consumer_index*(1.+n.energy.shortage*2.);
        self.annual_subsidy=(self.wholesale_price-self.policy.consumer_tariff*e.consumer_index).max(0.)*(delivered*8.76).min(self.demand_gw*8.76);
        self.consumer_price=self.policy.consumer_tariff*e.consumer_index;
        self.annual_public_cost=e.gdp()*(self.policy.maintenance+self.policy.efficiency)/100.+self.annual_subsidy;
        self.annual_export_receipts=self.exports*self.wholesale_price*0.8;
        n.energy.capacity=self.plants.iter().enumerate().map(|(i,p)|p.capacity_gw*FACTORS[i]*8.76).sum::<f64>().max(0.001);
        n.energy.production=delivered*8.76;n.energy.demand=self.demand_gw*8.76;n.energy.price=self.wholesale_price;
        let avg=self.plants.iter().enumerate().map(|(i,p)|p.capacity_gw*FACTORS[i]).sum::<f64>().max(0.001);
        n.energy.nuclear_share=self.plants[0].capacity_gw*FACTORS[0]/avg*100.;n.energy.renewable_share=self.plants.iter().enumerate().skip(3).map(|(i,p)|p.capacity_gw*FACTORS[i]/avg*100.).sum();
        n.energy.emissions=self.plants[1].generation_gw*8.76*0.4+self.plants[2].generation_gw*8.76*0.9;
        if dt>0.{let unserved=(deficit-n.energy.imports/8.76).max(0.);self.unserved_gwh+=unserved;if n.energy.shortage>0.01{self.blackout_hours+=1;self.last_blackout_hour=Some(hour);}}
        notes
    }
    pub fn valid(&self)->bool{self.policy.validate().is_ok()&&self.projects.len()<=60&&self.pipeline.len()<=600&&(!self.initialized||(self.plants.len()==6&&self.plants.iter().enumerate().all(|(i,p)|p.kind==KINDS[i]&&p.capacity_gw.is_finite()&&p.capacity_gw>=0.)))&&[self.storage_capacity,self.storage_charge,self.investment_reserve,self.efficiency_index].iter().all(|v|v.is_finite()&&*v>=0.)&&self.projects.iter().all(|p|technology(&p.kind).is_some()&&p.capacity.is_finite()&&p.cost.is_finite())}
}
