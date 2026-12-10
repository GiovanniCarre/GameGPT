export type Point=[number,number];
export type MaterialLoss={branch:string;quantity:number};
export type ArmySnapshot={hour:number;personnel:number;equipment:MaterialLoss[];missiles:number;interceptors:number;bases:number};
export type WarData={civilian_accounting_version?:number;civilians_a?:number;civilians_b?:number;baseline_a:ArmySnapshot|null;baseline_b:ArmySnapshot|null;final_a?:ArmySnapshot|null;final_b?:ArmySnapshot|null;final_cities_a?:number;final_cities_b?:number;equipment_lost_a:MaterialLoss[];equipment_lost_b:MaterialLoss[];missiles_fired_a:number;missiles_fired_b:number;interceptors_used_a:number;interceptors_used_b:number};
export type WarBriefing={campaign:number;a:string;b:string;from_hour:number;to_hour:number;period_losses_a:number;period_losses_b:number;period_civilians:number;losses_a:number;losses_b:number;civilians:number;score:number;occupied:number;cities_a:number;cities_b:number;battles:number;current_a:ArmySnapshot;current_b:ArmySnapshot;war_data:WarData;suspended:boolean};
export type MilitaryEntity={kind:'base'|'group'|'city';id:number};
export type TacticalOrder={entity?:MilitaryEntity;placeId?:number;region:number;zone?:number;position:Point;naval?:boolean};
/** Débarquement : divisions convoyées d'un port vers une côte, escortées par une flotte. */
export type Landing={id:number;country:string;groups:number[];fleet:number;port:number;port_name:string;target:number;target_name:string;phase:'embark'|'sea'|'assault';from:Point;to:Point;ordered_hour:number;depart_hour:number;arrive_hour:number;risk:number;ai:boolean};
/** Armée du joueur : divisions regroupées, éventuellement affectées à la frontière avec un pays. */
export type Army={id:number;country:string;name:string;front?:string|null;color:number;offensive?:boolean;reinforce_from?:number|null};
export type Base={id:number;country:string;name:string;region_id:number;position:Point;health:number;ready_hour:number};
export type CommandPlan={mission:string;reason:string;campaign:number|null;city:number|null;position:Point;region:number|null;decided_hour:number;review_hour:number};
export type Force={region_id?:number;route?:number[];progress?:number;attack_zone?:number|null;zone_id?:number;destination_zone?:number|null;army?:number|null;id:number;country:string;name:string;branch:string;personnel:number;nominal:number;equipment:number;position:Point;destination:Point|null;destination_region:number|null;base_id:number;automatic:boolean;ready_hour:number;cooldown:number;status:string;attack_target?:{id:number;kind:string}|null;movement_history?:{hour:number;position:Point}[];organization?:number;ai_plan?:CommandPlan|null};
export type MilitaryCity={id:number;place_id:number;country:string;name:string;region_id:number;position:Point;population:number;damage:number;controlled_by?:string|null;occupied_since?:number|null};
export type CityBattle={id:number;campaign:number;city:number;region_id?:number;zone_id?:number;name:string;position:Point;attacker:string;defender:string;started_hour:number;updated_hour:number;ended_hour:number|null;status:string;attackers:number;defenders:number;losses_a:number;losses_b:number;civilians:number;siege_hours:number;pressure_ratio?:number;capture_hours?:number|null;defense?:number};
export type Campaign={id:number;a:string;b:string;region_id:number;region_name:string;objective:Point;started_hour:number;ended_hour:number|null;score:number;losses_a:number;losses_b:number;civilians:number;active:boolean;status:string;source:string;occupied:number[];capitulated:string|null;front_regions?:number[];war_data?:WarData;first_action?:Point|null};
export type Factory={id:number;country:string;region_id:number;name:string;resource:string;capacity:number;ready_hour:number;produced:number;last_output?:number;enabled:boolean};
export type PeaceResult={transferred_population?:number|null;population_from_log?:boolean;hour:number;briefing:WarBriefing|null;population_before:[number,number]|null;population_after:[number,number]|null};
export type StrikeMission={id:number;actor:string;group:number;target_kind:string;target_id:number;target_country:string;origin?:Point|null;position:Point;quantity:number;execute_hour:number;status:string;intercepted:number;killed:number;civilians:number};
export type Treaty={result?:PeaceResult|null;id:number;a:string;b:string;proposer:string;terms:string;region_ids:number[];claims?:{region_id:number;name:string;share:number}[];amount:number;proposed_hour:number;answer_hour:number;status:string;reason:string;army_limit?:number|null;restriction_until?:number|null};
export type ForcePlanMaterial={kind:string;current:number;reference:number;target:number;min:number;max:number;monthly_capacity:number;last_output:number};
export type ForcePlan={initialized:boolean;active:boolean;personnel:number;targets:{kind:string;quantity:number}[];reference:{kind:string;quantity:number}[];status:string};
export type ForcePlanView={personnel_min:number;personnel_max:number;daily_budget:number;efficiency:number;recruitment_monthly:number;status:string;materials:ForcePlanMaterial[]};
export type RegionalImpact={region_id:number;country:string;name:string;devastation:number;occupation:number;population_estimate:number;displaced_estimate:number;production_loss:number};
/** Résistance d’une province occupée par le joueur (0 à 100) et garnison terrestre à moins de 40 km. */
export type Insurgency={region_id:number;name:string;original:string;resistance:number;garrison:number;since:number};
/** Province annexée en cours d’intégration : résistance, hommes immobilisés et économie retenue (cinq ans au plus). */
export type Integration={region_id:number;name:string;original:string;since:number;resistance:number;initial:number;population:number;output:number;withheld:number};
/** Groupe rebelle : cause « occupation » (province conquise) ou « revolt » (révolte intérieure). */
export type Rebels={id:number;region_id:number;name:string;cause:'occupation'|'revolt';homeland:string;position:Point;fighters:number;nominal:number;status:'active'|'destroyed'|'victorious'|'disbanded';started_hour:number;ended_hour:number|null;unopposed_hours:number;revolt:number|null;losses:number;inflicted:number;zone?:number;assigned?:number[]};
export type Operations={regional_impacts?:RegionalImpact[];zone_control?:Record<string,string>;armies?:Army[];landings?:Landing[];insurgencies?:Insurgency[];integrations?:Integration[];rebels?:Rebels[];force_plan?:ForcePlan;force_plan_view?:ForcePlanView;personnel_bounds?:{min:number;max:number};factories?:Factory[];arms_sales?:{id:number;target:string;resource:string;quantity:number;unit_price:number;answer_hour:number;status:string;reason:string}[];territorial_impacts?:{country:string;occupation:number;damage:number;unavailable_population:number;unavailable_output:number}[];initialized:boolean;bases:Base[];groups:Force[];cities:MilitaryCity[];arsenals:{country:string;missiles:number;interceptors:number}[];campaigns:Campaign[];missions:StrikeMission[];battles?:CityBattle[];reports:{id:number;hour:number;campaign:number|null;country:string;text:string;briefing?:WarBriefing|null}[];treaties:Treaty[];finances:{country:string;status:string;distressed_days:number;defaults:number;penalty_until:number}[];vassals:[string,string][];annual_cost:number};
export type OperationDecision=
 |{kind:'force_objectives';personnel:number;targets:{kind:string;quantity:number}[]}
 |{kind:'set_personnel';personnel:number}
 |{kind:'restore_organization'}
 |{kind:'resume_offensives'}
 |{kind:'industry';decision:{kind:'build';region_id:number;resource:string;capacity:number}|{kind:'toggle';id:number;enabled:boolean}|{kind:'sell';target:string;resource:string;quantity:number;unit_price:number}}
 |{kind:'build_base';region_id:number;name:string}
 |{kind:'recruit';base:number;branch:string;personnel:number}
 |{kind:'buy_missiles';resource:string;quantity:number}
 |{kind:'move';group:number;region_id:number;position:Point|null}
 |{kind:'sail';group:number;position:Point}
 |{kind:'automatic';group:number;enabled:boolean}
 |{kind:'bombard';group:number;target_kind:string;target_id:number;quantity:number}
 |{kind:'attack';group:number;target_kind:string;target_id:number;quantity:number}
 |{kind:'stop';group:number}
 |{kind:'peace';target:string;terms:string;region_ids:number[];amount:number}
 |{kind:'surrender';target:string}
 |{kind:'reply_treaty';id:number;accept:boolean}
 |{kind:'inspect_city';place_id:number}
 |{kind:'restructure'}
 |{kind:'move_division';group:number;zone:number}
 |{kind:'create_army';groups:number[];name?:string|null}
 |{kind:'join_army';army:number;groups:number[]}
 |{kind:'disband_army';army:number}
 |{kind:'assign_army';army:number;country:string|null}
 |{kind:'move_army';army:number;zone:number}
 |{kind:'army_offensive';army:number;enabled:boolean}
 |{kind:'army_reinforce';army:number;enabled:boolean}
 |{kind:'land';groups:number[];zone:number};
/** Forces terrestres : celles qui forment des divisions (infanterie, blindés, cavalerie). */
export const isGround=(branch:string)=>branch==='infantry'||branch==='armor'||branch==='cavalry';
export const branches:Record<string,string>={infantry:'Infanterie',armor:'Blindés',cavalry:'Cavalerie',air:'Avions',navy:'Navires',missile:'Lance-missiles',anti_missile:'Antimissiles'};
export const symbols:Record<string,string>={infantry:'●',armor:'▣',cavalry:'◣',air:'✈',navy:'⚓',missile:'◆',anti_missile:'⊕'};
export const movementSpeed:Record<string,number>={infantry:5,armor:7,cavalry:9,air:180,navy:15,missile:3,anti_missile:3};
export const troopCount=(value:number)=>value>=1e6?`${(value/1e6).toFixed(1)} M`:value>=1000?`${(value/1000).toFixed(value<10000?1:0)} K`:Math.floor(value).toLocaleString('fr-FR');
export const termsLabels:Record<string,string>={ceasefire:'Cessez-le-feu',annex:'Annexer des provinces',cede:'Céder nos provinces',vassal:'État vassal',reparations:'Indemnités de guerre',demilitarize:'Restrictions militaires'};
export const missionLabels:Record<string,string>={garrison:'Garnison et réserve',recover:'Repli et réorganisation',defend:'Défense / libération',advance:'Offensive',intercept:'Interception ennemie',regroup:'Regroupement',support:'Appui du front',air_defense:'Couverture antimissile'};
export const operationStatus:Record<string,string>={at_sea:'En mer',escorting:'Escorte de convoi',awaiting_player:'Votre réponse est attendue',firing:'Mission de tir',awaiting_fuel:'En déplacement',ready:'Disponible',recovering:'Réorganisation',regrouping:'Regroupement',defending:'En défense',attacking:'Attaque',moving:'En déplacement',training:'En formation',destroyed:'Détruit',pending:'En attente',completed:'Effectuée',cancelled:'Annulée',accepted:'Accepté',refused:'Refusé',active:'Combats',surrender_requested:'Capitulation demandée',peace:'Paix',default:'Défaut souverain',distressed:'Dette sous tension',restructuring:'Restructuration',solvent:'Solvable'};
export const nearby=(a:Point,b:Point)=>{const dy=(a[1]-b[1])*Math.PI/180,dx=(a[0]-b[0])*Math.PI/180;const h=Math.sin(dy/2)**2+Math.cos(a[1]*Math.PI/180)*Math.cos(b[1]*Math.PI/180)*Math.sin(dx/2)**2;return 12742*Math.asin(Math.sqrt(Math.min(1,Math.max(0,h))))<30;};

export function strikeActivity(group:Force,operations:Operations,hour:number){
 const pending=operations.missions.find(m=>m.group===group.id&&m.status==='pending');
 if(!pending)return;
 const target=pending.target_kind==='city'?operations.cities.find(c=>c.id===pending.target_id)?.name:pending.target_kind==='base'?operations.bases.find(b=>b.id===pending.target_id)?.name:operations.groups.find(g=>g.id===pending.target_id)?.name;
 return {label:'Salve engagée',detail:`${target||pending.target_country} · ${pending.quantity} missile${pending.quantity===1?'':'s'} · arrivée prévue dans ${Math.max(0,pending.execute_hour-hour)} h de jeu.`};
}

export function airActivity(group:Force,operations:Operations,hour:number):{label:string;detail:string}{
 if(group.ready_hour>hour)return {label:'Formation',detail:'Le groupe aérien n’est pas encore opérationnel.'};
 if(group.cooldown>hour)return {label:'Réarmement',detail:`Prochaine mission possible dans ${group.cooldown-hour} h de jeu.`};
 if(group.destination)return {label:'Déplacement',detail:'Repositionnement du groupe aérien ; cela ne signifie pas qu’une frappe est engagée.'};
 if(!group.automatic)return {label:'Attend un ordre',detail:'Sélectionnez une cible ennemie pour engager une frappe.'};
 const war=operations.campaigns.some(c=>c.active&&(c.a===group.country||c.b===group.country));
 if(!war)return {label:'En réserve',detail:'Aucun conflit actif : le groupe ne bombarde pas.'};
 if(!(operations.arsenals.find(a=>a.country===group.country)?.missiles))return {label:'Sans missiles',detail:'Les frappes aériennes utilisent actuellement le stock de missiles. Un achat ou une livraison est nécessaire.'};
 return {label:'Appui disponible',detail:'L’IA peut lancer une frappe sur une cible à portée. Aucune mission n’est actuellement engagée.'};
}










/** État d’un assaut de zone : combats (tenue de la défense, rapport de force) tant que des défenseurs tiennent, puis avancement de la prise. */
export function assaultState(b:CityBattle,short=false):string{
  if(b.capture_hours!=null)return `prise ${Math.max(0,Math.min(100,Math.round(b.siege_hours/24*100)))} %`;
  const ratio=b.pressure_ratio??0,force=ratio>=1?`${ratio.toFixed(1).replace(".",",")} contre 1`:ratio>0?`1 contre ${(1/ratio).toFixed(1).replace(".",",")}`:"";
  const defense=`défense ${Math.round((b.defense??1)*100)} %`;
  return short?`combats · ${defense}`:[`combats`,defense,force].filter(Boolean).join(" · ");
}
