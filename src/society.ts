export type SectorPolicy={subsidy:number;tax_relief:number;payroll_relief:number;regulation:number};
export type SocialPolicy={sectors:SectorPolicy[];bargaining:number;minimum_wage:number;childcare:number};
export type SocialStrike={id:number;sector:string;union:string;start_hour:number;end_hour:number|null;status:string;participation:number;demand:string;last_talk:number|null};
export type Society={policy:SocialPolicy;reform:{policy:SocialPolicy;vote_hour:number;status:string;yes:number;no:number}|null;strikes:SocialStrike[];pressure:number[];capacity:number[];trust:number;hospital_access:number;waiting_days:number;annual_subsidies:number;annual_tax_expenditure:number;production_rate:number;unemployment_effect:number;birth_target:number;judicial_block_until:number|null};
export type SocialDecision={kind:'reform';policy:SocialPolicy}|{kind:'negotiate'|'mediate';strike:number};
export const socialSectors=[{id:'defense',label:'Industrie militaire'},{id:'health',label:'Santé et soins'},{id:'employment',label:'Entreprises et emploi'},{id:'family',label:'Familles et petite enfance'}];
