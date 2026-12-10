import type {GameSnapshot} from './useGame';
import type {PeaceResult,Treaty} from './operations';
import {WarReport} from './WarReport';
import {TreatyConditions} from './TreatyConditions';
import {countryFlag} from './countryFlag';
import {decimal,hourDate} from './economy';
export function PeaceOutcome({game,treaty:t,result}:{game:GameSnapshot;treaty:Treaty;result:PeaceResult}){
 const accepted=t.status==='accepted';
 const name=(code:string)=>code===game.country?.code?game.country.name:game.nation?.relations.find(r=>r.code===code)?.name||code;
 const before=result.population_before,after=result.population_after;
 return <div className="peace-outcome"><header className={`peace-outcome-heading ${accepted?'accepted':'refused'}`}><small>PRÉSIDENCE · RÉPONSE DIPLOMATIQUE</small><h2>{accepted?'Le traité de paix est signé':'La proposition de paix est refusée'}</h2><p>{hourDate(result.hour)} UTC · {name(t.a)} / {name(t.b)}</p><strong>{accepted?'Les conditions de l’accord ont été appliquées.':'Aucune annexion ni indemnité demandée n’est appliquée.'}</strong><p>{t.reason}</p></header>
 {accepted&&before&&after&&<section className="peace-population"><h3>Population après le traité</h3><p>Variation causée par le transfert territorial à la signature. Les décès de guerre figurent séparément dans le bilan humain.</p><div>{[t.a,t.b].map((code,i)=>{
   // Le moteur garde un habitant résiduel à un pays vidé (pas de division par zéro) : affiché comme annexé.
   const gone=after[i]<2&&before[i]>=2,left=gone?0:after[i],delta=left-before[i];
   return <article key={code}><span>{countryFlag(code)} {name(code)}</span><strong className={delta>0?'gain':delta<0?'loss':''}>{delta>0?'+':delta<0?'−':''}{decimal(Math.abs(delta),0)} habitants</strong><small>{decimal(before[i],0)} → {decimal(left,0)} habitants</small><b>{gone?'Pays entièrement annexé':delta>0?'Population intégrée au pays':delta<0?'Population cédée par le pays':'Aucun transfert de population'}</b></article>;})}</div></section>}
 {accepted&&!before&&<p className="peace-legacy">{result.transferred_population!=null?<><strong>Annexion : + {decimal(result.transferred_population,0)} habitants pour {name(t.proposer)}.</strong><br/>Nombre conservé dans le journal de signature, arrondi à l’habitant ; les populations complètes avant et après n’avaient pas été sauvegardées.</>:'Ancien accord : le nombre exact d’habitants transférés n’a pas été enregistré à la signature. Le bilan disponible est présenté ci-dessous.'}</p>}
 {result.briefing&&<WarReport game={game} briefing={result.briefing} kind={accepted?'final':'negotiation'}/>}
 <TreatyConditions game={game} treaty={t}/>
 </div>;
}

