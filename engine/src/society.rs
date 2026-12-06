//! Fictional aggregate social and industrial model; coefficients are game assumptions.
use crate::{economy::Economy,nation::Nation};
use serde::{Deserialize,Serialize};
pub const SECTORS:[&str;4]=["defense","health","employment","family"];
#[derive(Clone,Serialize,Deserialize)]
#[serde(default,deny_unknown_fields)]
pub struct SectorPolicy{pub subsidy:f64,pub tax_relief:f64,pub payroll_relief:f64,pub regulation:f64}
impl Default for SectorPolicy{fn default()->Self{Self{subsidy:0.,tax_relief:0.,payroll_relief:0.,regulation:50.}}}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default,deny_unknown_fields)]
pub struct SocialPolicy{pub sectors:[SectorPolicy;4],pub bargaining:f64,pub minimum_wage:f64,pub childcare:f64}
impl Default for SocialPolicy{fn default()->Self{Self{sectors:std::array::from_fn(|_|SectorPolicy::default()),bargaining:50.,minimum_wage:100.,childcare:0.}}}
impl SocialPolicy{pub fn valid(&self)->bool{self.sectors.iter().all(|s|[(s.subsidy,0.,2.),(s.tax_relief,0.,100.),(s.payroll_relief,0.,100.),(s.regulation,0.,100.)].iter().all(|(x,a,b)|x.is_finite()&&x>=a&&x<=b))&&[(self.bargaining,0.,100.),(self.minimum_wage,50.,150.),(self.childcare,0.,1.)].iter().all(|(x,a,b)|x.is_finite()&&x>=a&&x<=b)}}
#[derive(Clone,Serialize,Deserialize)]
pub struct Strike{pub id:u64,pub sector:String,pub union:String,pub start_hour:u64,pub end_hour:Option<u64>,pub status:String,pub participation:f64,pub demand:String,pub last_talk:Option<u64>}
#[derive(Clone,Serialize,Deserialize)]
pub struct Reform{pub policy:SocialPolicy,pub vote_hour:u64,pub status:String,pub yes:u32,pub no:u32}
#[derive(Clone,Serialize,Deserialize)]
#[serde(default)]
pub struct Society{
    pub policy:SocialPolicy,pub reform:Option<Reform>,pub strikes:Vec<Strike>,pub next_id:u64,
    pub pressure:[f64;4],pub capacity:[f64;4],pub trust:f64,pub hospital_access:f64,pub waiting_days:f64,
    pub annual_subsidies:f64,pub annual_tax_expenditure:f64,pub production_rate:f64,
    pub annual_corporate_relief:f64,pub annual_payroll_relief:f64,
    pub unemployment_effect:f64,pub birth_target:f64,pub last_review_hour:u64,pub judicial_block_until:Option<u64>,
}
impl Default for Society{fn default()->Self{Self{policy:SocialPolicy::default(),reform:None,strikes:vec![],next_id:1,pressure:[20.;4],capacity:[100.;4],trust:55.,hospital_access:100.,waiting_days:15.,annual_subsidies:0.,annual_tax_expenditure:0.,annual_corporate_relief:0.,annual_payroll_relief:0.,production_rate:1.,unemployment_effect:0.,birth_target:11.,last_review_hour:0,judicial_block_until:None}}}
#[derive(Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub enum Decision{Reform{policy:SocialPolicy},Negotiate{strike:u64},Mediate{strike:u64}}
impl Society{
    pub fn disruption(&self,sector:&str)->f64{self.strikes.iter().filter(|s|s.status=="active"&&s.sector==sector).map(|s|s.participation/100.).sum::<f64>().clamp(0.,0.7)}
    pub fn act(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,d:Decision)->Result<String,&'static str>{let mediation=matches!(&d,Decision::Mediate{..});match d{
        Decision::Reform{policy}=>{
            if !policy.valid(){return Err("Subventions, allègements ou protections hors limites.");}
            if n.institutions.government!="active"{return Err("Un gouvernement investi est requis pour déposer une réforme sociale.");}
            if self.reform.as_ref().is_some_and(|r|["pending","executive_pending"].contains(&r.status.as_str())){return Err("Une réforme sociale attend déjà son vote.");}
            if n.counterpowers.regime=="empire"{self.policy=policy.clone();self.reform=Some(Reform{policy,vote_hour:hour,status:"adopted".into(),yes:0,no:0});return Ok("Réforme sociale adoptée par l’exécutif ; la population et les syndicats continuent de réagir.".into());}
            self.reform=Some(Reform{policy,vote_hour:hour+72,status:"pending".into(),yes:0,no:0});
            Ok("Réforme industrielle et sociale déposée : vote parlementaire dans 72 heures. Les paramètres actifs restent en vigueur jusqu’à l’adoption.".into())
        },
        Decision::Negotiate{strike}|Decision::Mediate{strike}=>{
            let s=self.strikes.iter_mut().find(|s|s.id==strike&&s.status=="active").ok_or("Ce mouvement est terminé.")?;
            if s.last_talk.is_some_and(|h|hour.saturating_sub(h)<72){return Err("Attendez 72 heures entre deux négociations avec ce syndicat.");}
            if mediation&&self.policy.bargaining<30.{return Err("La médiation nécessite au moins 30 de dialogue social.");}
            e.transfer(e.gdp()*if mediation{0.00015}else{0.00005});s.last_talk=Some(hour);
            let index=SECTORS.iter().position(|v|*v==s.sector).unwrap_or(0);
            self.trust=(self.trust+if mediation{5.}else{2.}).min(100.);
            self.pressure[index]=(self.pressure[index]-if mediation{18.}else{8.}).max(0.);
            s.participation=(s.participation-if mediation{12.}else{5.}).max(5.);
            Ok("Rencontre syndicale effectuée : participation et tension réduites. Sans amélioration durable des conditions, la mobilisation peut repartir.".into())
        }
    }}
    pub fn tick(&mut self,n:&mut Nation,e:&mut Economy,hour:u64,dt:f64)->Vec<String>{
        let mut notes=vec![];
        if let Some(r)=&mut self.reform{if r.status=="pending"{
            if n.institutions.government!="active"{r.status="withdrawn".into();notes.push("La réforme industrielle et sociale est retirée : gouvernement en affaires courantes.".into());}
            else if dt>0.&&hour>=r.vote_hour{
                let aid=r.policy.sectors.iter().map(|s|s.subsidy).sum::<f64>()+r.policy.childcare;
                let protection=r.policy.bargaining-self.policy.bargaining;
                for p in &n.parties{let alignment=match p.id.as_str(){"social"=>aid*8.+protection*0.3-(100.-r.policy.minimum_wage).max(0.)*0.5,"territory"=>r.policy.sectors[0].subsidy*12.,"green"=>r.policy.sectors[1].regulation*0.15,_=>r.policy.sectors[2].tax_relief*0.12-aid*5.};if p.relation+(if p.coalition{40.}else{-10.})+alignment>=25.{r.yes+=p.seats;}else{r.no+=p.seats;}}
                let passed=r.yes>=(r.yes+r.no)/2+1;r.status=if passed{"adopted"}else{"rejected"}.into();if passed{self.policy=r.policy.clone();}
                notes.push(format!("Réforme industrielle et sociale {} : {} voix pour, {} contre.",r.status,r.yes,r.no));
            }
        }}
        let p=&self.policy;
        self.annual_subsidies=e.gdp()*(p.sectors.iter().map(|s|s.subsidy).sum::<f64>()+p.childcare)/100.;
        // Credits reduce existing corporate/payroll receipts, capped by each estimated sector base.
        let shares=[0.03,0.12,0.30,0.05];
        self.annual_corporate_relief=p.sectors.iter().enumerate().map(|(i,s)|e.gdp()*shares[i]*0.18*e.policy.corporate/100.*s.tax_relief/100.).sum();
        self.annual_payroll_relief=p.sectors.iter().enumerate().map(|(i,s)|e.gdp()*shares[i]*0.5*e.policy.payroll/100.*s.payroll_relief/100.).sum();
        self.annual_tax_expenditure=self.annual_corporate_relief+self.annual_payroll_relief;
        for (i,s) in p.sectors.iter().enumerate(){
            let public_capacity=match i{0=>(e.services[3]-100.)*0.2+(e.services[7]-100.)*0.15,1=>0.,2=>(e.services[2]-100.)*0.15+(e.services[6]-100.)*0.1,_=>(e.services[0]-100.)*0.1};
            let target=(100.+public_capacity+s.subsidy*30.+(25.-e.policy.corporate*(1.-s.tax_relief/100.))*0.7+(40.-e.policy.payroll*(1.-s.payroll_relief/100.))*0.3+(50.-s.regulation)*0.15-n.energy.shortage*50.).clamp(30.,200.);
            self.capacity[i]+=(target-self.capacity[i])*dt/(if i==0{1.5}else{2.});
            let stress=(20.+(e.unemployment-8.).max(0.)*2.+(e.inflation-2.).max(0.)*4.+(100.-n.popularity)*0.25+(100.-p.minimum_wage).max(0.)*0.5+(50.-s.regulation).max(0.)*0.4+(100.-n.institutions.liberties)*0.25+(100.-e.services[if i==0{3}else if i==1{1}else{0}]).max(0.)*0.3-p.bargaining*0.25-(self.trust-50.)*0.2).clamp(0.,100.);
            self.pressure[i]+=(stress-self.pressure[i])*dt*12.;
        }
        self.trust+=((40.+p.bargaining*0.4-(100.-n.institutions.liberties)*0.25)-self.trust)*dt*2.;self.trust=self.trust.clamp(0.,100.);
        if dt>0.&&hour%24==0{
            for (i,sector) in SECTORS.iter().enumerate(){
                let active=self.strikes.iter().position(|s|s.sector==*sector&&s.status=="active");
                if let Some(index)=active{let s=&mut self.strikes[index];s.participation+=(self.pressure[i]*0.7-s.participation)/14.;if self.pressure[i]<40.&&hour.saturating_sub(s.start_hour)>=72{s.status="settled".into();s.end_hour=Some(hour);notes.push(format!("Fin de la grève {} : reprise progressive de l’activité.",s.union));}}
                else if self.pressure[i]>60.&&!self.strikes.iter().any(|s|s.sector==*sector&&s.end_hour.is_some_and(|h|hour.saturating_sub(h)<336)){
                    if self.strikes.len()>=40{if let Some(index)=self.strikes.iter().position(|s|s.status!="active"){self.strikes.remove(index);}}
                    let union=["Union des industries de défense","Collectif des soignants","Confédération du travail","Union des services aux familles"][i];
                    self.strikes.push(Strike{id:self.next_id,sector:(*sector).into(),union:union.into(),start_hour:hour,end_hour:None,status:"active".into(),participation:self.pressure[i]*0.5,demand:"Pouvoir d’achat, moyens et garanties sociales".into(),last_talk:None});self.next_id+=1;
                    notes.push(format!("{} annonce une grève : négociez et améliorez les conditions du secteur.",union));
                }
            }
            if hour.saturating_sub(self.last_review_hour)>=168{
                self.last_review_hour=hour;
                if n.institutions.emergency_until.is_some_and(|h|h>hour)&&(n.institutions.integrity<45.||n.institutions.liberties<65.){
                    n.institutions.emergency_until=None;n.institutions.integrity=(n.institutions.integrity+3.).min(100.);self.judicial_block_until=Some(hour+720);
                    notes.push("Le Conseil des garanties suspend l’état d’urgence : restrictions disproportionnées. Nouvelle déclaration bloquée trente jours ; les libertés se rétablissent progressivement.".into());
                }
            }
        }
        let health_strike=self.disruption("health");
        let health_target=(e.services[1]*self.capacity[1]/100.*(1.-health_strike*0.5)*(0.8+p.sectors[1].regulation*0.004)).clamp(15.,200.);
        self.hospital_access+=(health_target-self.hospital_access)*dt*3.;self.waiting_days=(15.*100./self.hospital_access.max(15.)).clamp(3.,120.);
        self.production_rate=(self.capacity[0]/100.*(1.-self.disruption("defense"))*(1.-n.energy.shortage*0.7)).clamp(0.05,2.);
        // Lower effective employer contributions encourage hiring gradually.
        // The employment-sector relief is applied to the national contribution rate.
        let effective_payroll=e.policy.payroll*(1.-p.sectors[2].payroll_relief/100.);
        let hiring_incentive=((crate::economy::Policy::default().payroll-effective_payroll)*0.30).clamp(-3.,3.);
        self.unemployment_effect=(-(self.capacity[2]-100.)*0.02+(p.minimum_wage-100.).max(0.)*0.012+self.disruption("employment")*2.-hiring_incentive).clamp(-2.,3.);
        let purchasing=(e.real_gdp/n.initial_real_gdp-1.)*100.;
        self.birth_target=(11.+n.policy.family*2.+p.childcare*2.+p.sectors[3].subsidy+(self.capacity[3]-100.)*0.02+(self.hospital_access-100.)*0.008-(e.unemployment-e.profile.unemployment)*0.15+(purchasing*0.03).clamp(-2.,2.)-(e.inflation-2.).max(0.)*0.04-self.disruption("family")-n.military.fatigue*0.015-(100.-n.stability)*0.01).clamp(5.,35.);
        if dt>0.{e.unemployment=(e.unemployment+self.unemployment_effect*dt).clamp(0.5,45.);n.stability=(n.stability-self.strikes.iter().filter(|s|s.status=="active").count() as f64*dt*4.).clamp(0.,100.);}
        notes
    }
    pub fn valid(&self)->bool{self.policy.valid()&&self.reform.as_ref().is_none_or(|r|r.policy.valid()&&["pending","executive_pending","adopted","rejected","withdrawn"].contains(&r.status.as_str()))&&self.strikes.len()<=40&&self.strikes.iter().all(|s|SECTORS.contains(&s.sector.as_str())&&s.participation.is_finite()&&(0.0..=100.0).contains(&s.participation))&&self.pressure.iter().chain(self.capacity.iter()).chain([self.trust,self.hospital_access,self.waiting_days,self.annual_subsidies,self.annual_tax_expenditure,self.annual_corporate_relief,self.annual_payroll_relief,self.production_rate,self.unemployment_effect,self.birth_target].iter()).all(|x|x.is_finite())}
}
