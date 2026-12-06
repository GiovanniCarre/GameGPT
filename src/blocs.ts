import type {GameSnapshot} from './useGame';
import {countryNameFor} from './countryNames';

export const blocColors=['#4d93ee','#e3a33c','#59b77d','#b36ad6','#e36f9a','#3fb8c4','#c9c14a','#8b7cf0'];
export type Bloc={index:number;color:string;leader:string;label:string;members:string[]};

/** Blocs = groupes de pays reliés par des pactes de défense (y compris ceux du joueur). */
export function allianceBlocs(game:GameSnapshot|null):{blocs:Bloc[];of:Map<string,number>}{
  const n=game?.nation,player=game?.country?.code;
  const parent=new Map<string,string>();
  const find=(x:string):string=>{let root=x;while(parent.get(root)&&parent.get(root)!==root)root=parent.get(root)!;parent.set(x,root);return root;};
  const link=(a:string,b:string)=>{if(!parent.has(a))parent.set(a,a);if(!parent.has(b))parent.set(b,b);const ra=find(a),rb=find(b);if(ra!==rb)parent.set(ra,rb);};
  for(const p of n?.world?.pairs||[])if(p.alliance&&!p.sanctions)link(p.a,p.b);
  if(player)for(const r of n?.relations||[])if(r.alliance)link(player,r.code);
  const groups=new Map<string,string[]>();
  for(const code of parent.keys()){const root=find(code);groups.set(root,[...(groups.get(root)||[]),code]);}
  const weight=(code:string)=>code===player?(game?.economy?.gdp||0):(n?.relations.find(r=>r.code===code)?.gdp||0);
  const sorted=[...groups.values()].filter(g=>g.length>1).map(members=>({members,gdp:members.reduce((s,c)=>s+weight(c),0)})).sort((a,b)=>b.gdp-a.gdp).slice(0,blocColors.length);
  const of=new Map<string,number>();
  const blocs=sorted.map(({members},index)=>{
    const leader=members.includes(player||'')?player!:[...members].sort((a,b)=>weight(b)-weight(a))[0];
    members.forEach(code=>of.set(code,index));
    return {index,color:blocColors[index],leader,members,label:`${leader===player?'Votre bloc':`Bloc ${countryNameFor(game!,leader)}`} · ${members.length} pays`};
  });
  return {blocs,of};
}
