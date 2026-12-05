export type Technology={id:string;branch:string;name:string;tier:number;prerequisites:string[];points:number;effect:string};
export type Education={schools:number;universities:number;vocational:number;scholarships:number;quality:number;skills:number;graduates:number;annual_cost:number;programs:string[]};
export type Development={initialized:boolean;catalog:Technology[];completed:string[];active:{technology:string;progress:number;started_hour:number}|null;queue:string[];funding:number;points_day:number;education:Education;last_completion:number|null};
export type DevelopmentDecision={kind:'funding';percent:number}|{kind:'research'|'cancel';technology:string}|{kind:'education';schools:number;universities:number;vocational:number;scholarships:number}|{kind:'program';program:string;enabled:boolean};
export const researchBranches:Record<string,string>={education:'Éducation',health:'Santé',energy:'Énergie',economy:'Industrie',military:'Défense',civic:'Administration'};
