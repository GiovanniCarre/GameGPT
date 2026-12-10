export type CustomTax = {id:string;name:string;base:'consumption'|'income'|'profits'|'property'|'gdp';rate:number};
export type TaxRevenue = {id:string;name:string;base:string;rate:number;base_amount:number;receipt:number};
export type EconomicPolicy = {vat:number;vat_reduced:number;corporate:number;payroll:number;property:number;income_rates:number[];ministry_multipliers:number[];index_budgets:boolean;custom_taxes:CustomTax[];sector_allocations:number[][]};
export type Accounts = {revenues:number[];ministries:number[];revenue:number;primary:number;interest:number;spending:number;balance:number;primary_balance:number;custom_revenues:TaxRevenue[];custom_revenue_total:number;scenario_spending?:number;scenario_revenue?:number};
export type Ledger = {year:number;receipts:number;spending:number;interest:number;opening_debt:number;opening_cash:number};
export type EconomyPoint = {hour:number;gdp:number;real_gdp:number;debt:number;growth:number;inflation:number;deficit:number};
export type EconomyView = {
  profile:{code:string;currency:string;gdp_million:number;population:number;growth:number;inflation:number;deflator:number;unemployment:number;debt_ratio:number;revenue_ratio:number;spending_ratio:number;interest_ratio:number;sources:{field:string;year:number;label:string;source:string;url:string}[];assumptions:string[];imported_at:string};
  territorial_disruption?:number;available_gdp?:number;arrears?:number;credit_blocked?:boolean;credit_premium?:number;model_version:number;policy:EconomicPolicy;policy_version:number;pending:{effective_hour:number;policy:EconomicPolicy}|null;
  gdp:number;real_gdp:number;growth:number;real_growth_since_start:number;nominal_growth_since_start:number;inflation:number;unemployment:number;debt:number;debt_ratio:number;cash:number;coupon:number;borrowing_rate:number;gdp_per_capita:number;purchasing_power_index:number;
  accounts:Accounts;ledger:Ledger;completed_years:Ledger[];history:EconomyPoint[];services:number[];ministries:string[];tax_labels:string[];income_thresholds:number[];decisions:{hour:number;effective_hour:number;description:string}[];warnings:string[];
  program_services?:number[][];program_names?:string[][];program_delays?:number[][];sector_reference_allocations?:number[][];
};
export const decimal=(n:number,digits=1)=>new Intl.NumberFormat('fr-FR',{maximumFractionDigits:digits,minimumFractionDigits:digits}).format(n);
export const money=(millions:number,currency:string)=>`${decimal(Math.abs(millions)>=1000?millions/1000:millions)} ${Math.abs(millions)>=1000?'Md':'M'}${currency==='EUR'?'€':' USD'}`;
/** Instant de départ de la partie (UTC) : 1er janvier 2026 sauf scénario historique. */
let gameStart=Date.UTC(2026,0,1);
export const setGameStart=(iso?:string|null)=>{const t=iso?Date.parse(iso):NaN;gameStart=Number.isFinite(t)?t:Date.UTC(2026,0,1);};
/** Instant (ms UTC) d’une heure de jeu. */
export const gameTime=(hour:number)=>gameStart+hour*3600000;
export const hourDate=(hour:number)=>new Intl.DateTimeFormat('fr-FR',{day:'numeric',month:'long',year:'numeric',hour:'2-digit',minute:'2-digit',timeZone:'UTC'}).format(new Date(gameTime(hour)));


