import type {GameSnapshot} from './useGame';
import {countryFlag} from './countryFlag';

export function WarAllies({game,countries}:{game:GameSnapshot;countries:{code:string;name:string}[]}){
 const nation=game.nation, player=game.country?.code;
 const allies=(code:string)=>{
  const found=new Set<string>();
  if(code===player) nation?.relations.filter(r=>r.alliance&&!r.sanctions).forEach(r=>found.add(r.code));
  else {
   const relation=nation?.relations.find(r=>r.code===code);
   if(player&&relation?.alliance&&!relation.sanctions) found.add(player);
   nation?.world?.pairs.filter(p=>p.alliance&&!p.sanctions&&(p.a===code||p.b===code)).forEach(p=>found.add(p.a===code?p.b:p.a));
  }
  return [...found].map(ally=>`${countryFlag(ally)} ${ally===player?game.country?.name:nation?.relations.find(r=>r.code===ally)?.name||ally}`.trim()).sort((a,b)=>a.localeCompare(b,'fr'));
 };
 return <div className="war-allies"><strong>Alliés actuels</strong>{countries.map(country=>{const list=allies(country.code);return <p key={country.code}><b>{country.name} :</b> {list.length?list.join(', '):nation?.world?.initialized?'Aucun pacte connu':'Aucun pacte connu dans les données disponibles'}</p>;})}<small>Les alliés peuvent être appelés à intervenir ; leur participation dépend de leur décision.</small></div>;
}
