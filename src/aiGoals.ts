import type {GameSnapshot} from './useGame';
import {countryNameFor} from './countryNames';

export type GovernmentGoal={posture:string;tone:'hostile'|'watch'|'calm';summary:string;priority:string;reason:string;targets:string[];wars:string[];allies:string[];readiness:number};
const priorities:Record<string,string>={military:'Renforcer l’armée',social:'Emploi et services publics',trade:'Commerce et coopération',energy:'Énergie et industrie',fiscal:'Assainir les finances',inflation:'Maîtriser les prix',recovery:'Relancer l’économie'};

/** Ce que cherche un gouvernement étranger, déduit de sa stratégie, de ses rancunes, guerres et alliances. */
export function governmentGoal(game:GameSnapshot,code:string):GovernmentGoal|null{
  const world=game.nation?.world,g=world?.governments.find(v=>v.code===code);
  if(!world||!g)return null;
  const name=(c:string)=>countryNameFor(game,c);
  const campaigns=game.nation?.operations?.campaigns||[];
  const wars=campaigns.filter(c=>c.active&&(c.a===code||c.b===code)).map(c=>c.a===code?c.b:c.a);
  const pairs=world.pairs.filter(p=>p.a===code||p.b===code);
  const other=(p:{a:string;b:string})=>p.a===code?p.b:p.a;
  const allies=pairs.filter(p=>p.alliance&&!p.sanctions).map(other);
  const grievances=(game.nation?.controls||[]).filter(c=>c.original===code&&c.owner!==code).map(c=>c.owner);
  const hostile=pairs.filter(p=>p.trust< -35&&!p.alliance).map(other);
  const targets=[...new Set([...grievances,...(g.strategy==='military'?hostile:[])])].filter(c=>!wars.includes(c));
  let posture='Neutre',tone:GovernmentGoal['tone']='calm',summary='';
  if(wars.length){posture='En guerre';tone='hostile';summary=`Mobilisé contre ${wars.map(name).join(', ')}.`;}
  else if(g.strategy==='military'&&targets.length){posture='Expansionniste';tone='hostile';summary=`Pourrait attaquer ${targets.slice(0,3).map(name).join(', ')} s’il se juge assez fort.`;}
  else if(g.strategy==='military'){posture='Dissuasion';tone='watch';summary='Renforce ses forces sans cible déclarée.';}
  else if(g.strategy==='trade'){posture='Commerçant';summary='Cherche des accords commerciaux avec les pays de confiance.';}
  else if(g.strategy==='energy'){posture='Industriel';summary='Investit dans ses réseaux et capacités productives.';}
  else if(g.strategy==='social'){posture='Tourné vers l’intérieur';summary='Priorise l’emploi et la stabilité sociale.';}
  else {posture='Prudent';summary='Surveille sa dette et évite les aventures extérieures.';}
  if(!wars.length&&grievances.length&&g.strategy!=='military'){tone='watch';summary+=` Revendique des territoires détenus par ${[...new Set(grievances)].map(name).join(', ')}.`;}
  if(!allies.length&&g.strategy!=='military'&&!wars.length)posture+=' · non aligné';
  return {posture,tone,summary,priority:priorities[g.priority||g.strategy]||g.priority||g.strategy,reason:g.reason||'',targets,wars,allies,readiness:g.readiness};
}
