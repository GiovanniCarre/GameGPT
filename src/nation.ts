import type {Operations,OperationDecision} from './operations';
import type {Development,DevelopmentDecision} from './development';
import type {Counterpowers,CounterpowerDecision,Alliances,AllianceDecision} from './statecraft';
import type {EuropeanUnion,EuropeanDecision} from './europe';
import type {EconomicPolicy} from './economy';
import type {GameSnapshot} from './useGame';
import type {Grid,GridPolicy,PowerKind,Institutions,InstitutionDecision} from './governance';
import type {MilitaryState,MilitaryDecision} from './military';
import type {Society,SocialDecision} from './society';
import type {PoliticalState,PoliticalDecision} from './political';
export type NationalPolicy={family:number;immigration_quota:number;integration:number;energy_investment:number;nuclear_share:number;renewable_share:number;electricity_imports:number};
export type Party={id:string;name:string;leader:string;line:string;seats:number;relation:number;coalition:boolean};
export type Relation={code:string;name:string;continent:string;currency:string;trust:number;trade:number;security:number;meeting_until:number;trade_agreement:boolean;alliance:boolean;sanctions:boolean;gdp:number;debt:number;population:number;growth:number;inflation:number;unemployment:number;revenue_ratio:number;spending_ratio:number;interest_ratio:number;reference_gdp:number;effective_growth?:number|null};
export type Meeting={id:number;target:string;kind:string;subject:string;requested_hour:number;response_hour:number;hour:number;status:string;dialogue?:{speaker:string;text:string;hour:number}[];discussed?:string[]};
export type WorldWar={id:number;attacker:string;defender:string;region_id:number;region_name:string;started_hour:number;ended_hour:number|null;progress:number;losses:number;active:boolean;status:string};
export type WorldState={initialized:boolean;governments:{code:string;strategy:string;priority?:string;reason?:string;readiness:number;last_decision:number}[];pairs:{a:string;b:string;trust:number;trade:boolean;alliance:boolean;sanctions:boolean}[];wars:WorldWar[];decisions:{id:number;hour:number;actor:string;target:string|null;kind:string;text:string}[]};
export type War={target:string;region_id:number;region_name:string;started_hour:number;progress:number;losses:number;active:boolean;status:string};
export type TerritoryControl={region_id:number;name:string;original:string;owner:string;occupied:boolean};
export type RegionOption={id:number;name:string;country:string};
export type Intervention={id:number;topic:string;speaker:string;role:string;title:string;body:string;recommendation:string;severity:'info'|'watch'|'urgent';metric:string;section:string;page:string;hour:number;updated_hour:number;status:'unread'|'read'|'waiting'|'archived';followup_hour:number|null;response_hour:number|null;response:string|null;resolved_hour:number|null;peace_result?:import("./operations").PeaceResult|null;peace_treaty?:import("./operations").Treaty|null;war_briefing?:import('./operations').WarBriefing|null};
export type Presidency={initialized:boolean;inbox:Intervention[];prisons:{initialized:boolean;prisoners:number;capacity:number;occupancy:number;annual_admissions:number;annual_releases:number}};
export type NationView={version:number;next_id:number;policy:NationalPolicy;parties:Party[];bills:{id:number;submitted_hour:number;vote_hour:number;status:string;yes:number;no:number;voters:string[];policy:EconomicPolicy}[];relations:Relation[];meetings:Meeting[];wars:War[];controls:TerritoryControl[];offers:{id:number;target:string;region_id:number;name:string;kind:string;amount:number;response_hour:number;status:string}[];bonds:{id:number;amount:number;rate:number;issued_hour:number;maturity_hour:number;status:string}[];events:{id:number;hour:number;kind:string;text:string}[];demography:{population:number;birth_rate:number;death_rate:number;births:number;deaths:number;arrivals:number;departures:number;annual_births:number;annual_deaths:number;annual_arrivals:number;annual_departures:number};energy:{capacity:number;production:number;demand:number;imports:number;shortage:number;price:number;emissions:number;nuclear_share:number;renewable_share:number};popularity:number;stability:number;initial_population:number;initial_real_gdp:number;initial_demand:number;annual_extra_spending:number;presidency?:Presidency;grid?:Grid;institutions?:Institutions;military?:MilitaryState;society?:Society;political?:PoliticalState;europe?:EuropeanUnion;world?:WorldState;operations?:Operations;development?:Development;counterpowers?:Counterpowers;alliances?:Alliances;diplomacy?:Diplomacy};
export type DealTerm={kind:'money'|'trade'|'alliance'|'lift_sanctions'|'arms'|'non_aggression'|'vote';amount?:number};
export type DealPreview={score:number;accept:boolean;lines:[string,number][]};
export type SummitResolution={id:number;kind:string;subject:string|null;other:string|null;title:string;text:string;player_vote:string|null;yes:string[];no:string[];abstain:string[];passed:boolean|null};
export type Summit={id:number;host:string;name:string;opened_hour:number;vote_hour:number;status:string;participants:string[];resolutions:SummitResolution[]};
export type Diplomacy={pacts:{a:string;b:string;kind:string;until:number}[];pledges:{from:string;to:string;until:number}[];deals:{id:number;hour:number;target:string;give:DealTerm[];ask:DealTerm[];score:number}[];summits:Summit[];last_summit_hour:number|null};
export type NationAction=
 |{action:'deal';target:string;give:DealTerm[];ask:DealTerm[]}
 |{action:'summit';id:number;resolution:number;vote:'yes'|'no'|'abstain'}
 |{action:'development';decision:DevelopmentDecision}
 |{action:'counterpowers';decision:CounterpowerDecision}
 |{action:'alliance';decision:AllianceDecision}
 |{action:'meeting_territory';id:number;region_id:number;kind:'buy'|'sell';amount:number}
 |{action:'reset_notifications'}
 |{action:'operations';decision:OperationDecision}
 |{action:'meeting';target:string;kind:'country'|'party';subject:string;delay?:number;reconcile?:boolean}
 |{action:'meeting_decision';id:number;choice:'begin'|'finish'|'cancel'|'reschedule'|'listen'|'trade'|'security'|'migration'|'support';delay?:number}
 |{action:'coalition';party:string;join:boolean}
 |{action:'national_policy';policy:NationalPolicy}
 |{action:'agreement';target:string;kind:'trade'|'alliance'|'sanctions'}
 |{action:'aid';target:string;amount:number}
 |{action:'war';target:string;region_id:number}
 |{action:'peace';target:string}
 |{action:'territory';target:string;region_id:number;kind:'buy'|'sell';amount:number}
 |{action:'borrow';amount:number;years:number}
 |{action:'respond_intervention';id:number;choice:'acknowledge'|'followup'|'archive'}
 |{action:'electricity_plan';national:NationalPolicy;policy:GridPolicy}
 |{action:'build_power';kind:PowerKind;capacity:number}
 |{action:'cancel_power';id:number}
 |{action:'institution';decision:InstitutionDecision}
 |{action:'society';decision:SocialDecision}
 |{action:'europe';decision:EuropeanDecision}
 |{action:'political';decision:PoliticalDecision}
 |{action:'military';decision:MilitaryDecision};
export type Act=(action:NationAction)=>Promise<GameSnapshot|null>;
export const relationScore=(r:Relation)=>r.trust*.5+r.trade*.25+r.security*.25;
export const statusLabel:Record<string,string>={ready:'Prêt à vous rencontrer',in_progress:'Entretien en cours',requested:'Demande envoyée',accepted:'Accepté',postponed:'Reporté',refused:'Refusé',completed:'Entretien terminé',cancelled:'Annulé',withdrawn:'Retiré',executive_pending:'49.3 : censure en attente',pending:'En attente',adopted:'Adopté',rejected:'Rejeté',active:'Actif',occupied:'Occupation',defeat:'Défaite',ceasefire:'Cessez-le-feu',defaulted:'Impayé en défaut',repaid:'Remboursé',refinanced:'Refinancé'};




