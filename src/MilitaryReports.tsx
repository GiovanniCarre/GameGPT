import type {GameSnapshot} from './useGame';
import {countryNameFor,countryText} from './countryNames';
import {decimal,hourDate} from './economy';
import {assaultState,isGround,operationStatus,troopCount} from './operations';
import {WarReport,liveWarBriefing} from './WarReport';

export function MilitaryReports({game}:{game:GameSnapshot}){
 const n=game.nation!,o=n.operations!,code=game.country!.code,name=(c:string)=>countryNameFor(game,c);
 const wars=o.campaigns.filter(c=>c.active&&(c.a===code||c.b===code));
 const battles=(o.battles||[]).filter(b=>b.status==='active'&&(b.attacker===code||b.defender===code));
 const rebels=(o.rebels||[]).filter(r=>r.status==='active');
 const unrest=[...(o.insurgencies||[])].sort((a,b)=>b.resistance-a.resistance);
 const integrations=[...(o.integrations||[])].sort((a,b)=>b.resistance-a.resistance);
 const tiedUp=integrations.reduce((s,v)=>s+v.population*0.012*v.resistance/100,0);
 // Garnison présente : divisions terrestres prêtes stationnées dans la province (même règle que le moteur).
 const present=(region:number)=>o.groups.filter(g=>g.country===code&&g.status!=='destroyed'&&isGround(g.branch)&&g.ready_hour<=game.elapsed_hours&&g.personnel>0&&g.region_id===region).reduce((s,g)=>s+g.personnel,0);
 const reports=[...o.reports].reverse().filter(r=>r.country===code).slice(0,30);
 return <>
  {battles.length>0&&<article className="operation-form"><h3>Assauts en cours · {battles.length}</h3>{battles.slice(0,12).map(b=><div className="nation-data-row" key={b.id}><span><strong>{b.name}</strong><small>{troopCount(b.attackers)} / {troopCount(b.defenders)} militaires</small></span><strong>{assaultState(b,true)}</strong></div>)}</article>}
  {(rebels.length>0||unrest.length>0)&&<article className="operation-form"><h3>Occupation et rebelles</h3>
   <small>La résistance monte dans chaque province occupée ; des divisions stationnées dans la province la font baisser (5 000 militaires suffisent à l’inverser). À 70/100, des rebelles prennent les armes ; les divisions autonomes les plus proches partent seules les combattre. Sans elles, la province est perdue après 48 heures.</small>
   {rebels.map(r=><div className="nation-data-row" key={'rebels-'+r.id}><span><strong>⚔ Rebelles · {r.name}</strong><small>{troopCount(r.fighters)} combattants · {r.assigned?.length?r.assigned.length+' division(s) envoyée(s)':r.cause==='occupation'?'aucune division disponible · province perdue dans '+Math.max(0,48-r.unopposed_hours)+' h':'révolte armée · aucune division disponible'}</small></span><strong>{troopCount(r.inflicted)} pertes</strong></div>)}
   {unrest.map(v=><div className="nation-data-row" key={'unrest-'+v.region_id}><span><strong>{v.name}</strong><small>Occupée sur {name(v.original)} · garnison {troopCount(v.garrison)}</small></span><strong>{decimal(v.resistance,0)}/100</strong></div>)}
  </article>}
  {integrations.length>0&&<article className="operation-form"><h3>Territoires annexés · intégration</h3>
   <small>Chaque province annexée exige une garnison de vraies divisions ({troopCount(tiedUp)} soldats en tout aujourd’hui) et bride son économie. Les divisions libres hors armée s’y rendent automatiquement. Garnison complète : la résistance baisse chaque mois et s’éteint en deux ans au plus ; garnison insuffisante : elle remonte et la production retenue avec elle.</small>
   {integrations.map(v=><div className="nation-data-row" key={'integration-'+v.region_id}><span><strong>{v.name}</strong><small>Prise à {name(v.original)} · garnison {troopCount(present(v.region_id))} / {troopCount(v.population*0.012*v.resistance/100)} exigés · économie à {decimal(100-60*v.resistance/100,0)} %</small></span><strong>{decimal(v.resistance,0)}/100</strong></div>)}
  </article>}
  {wars.map(c=><details className="defense-fold" key={c.id}><summary>Bilan · {name(c.a)} / {name(c.b)}</summary><div className="defense-fold-body"><WarReport game={game} briefing={liveWarBriefing(game,c)} live/></div></details>)}
  <details className="defense-fold"><summary>Journal militaire et frappes</summary><div className="defense-fold-body">
   {[...o.missions].reverse().filter(m=>m.actor===code||m.target_country===code).slice(0,12).map(m=><div className="nation-data-row" key={`mission-${m.id}`}><span>Frappe #{m.id} · {name(m.actor)} → {name(m.target_country)}<small>{m.quantity} projectiles · {m.intercepted} interceptés</small></span><strong>{operationStatus[m.status]||m.status}</strong></div>)}
   {reports.map(r=><div className="military-log-entry" key={r.id}><small>{hourDate(r.hour)} UTC</small><p>{countryText(game,r.text)}</p></div>)}
  </div></details>
  <details className="defense-fold"><summary>Ordres du commandement</summary><div className="defense-fold-body">{o.groups.filter(g=>g.country===code&&g.status!=='destroyed').map(g=><div className="military-log-entry" key={g.id}><strong>{g.name} · {operationStatus[g.status]||g.status}</strong><small>{g.ai_plan?countryText(game,g.ai_plan.reason):g.automatic?'Objectif réévalué à la prochaine heure.':'Ordre manuel.'}</small></div>)}</div></details>
 </>;
}
