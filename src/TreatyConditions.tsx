import type {GameSnapshot} from './useGame';
import type {Treaty} from './operations';
import {termsLabels} from './operations';
import {decimal,hourDate,money} from './economy';
export function TreatyConditions({game,treaty:t}:{game:GameSnapshot;treaty:Treaty}){
 const n=game.nation!,code=game.country!.code;
 const name=(c:string)=>c===code?game.country!.name:n.relations.find(r=>r.code===c)?.name||c;
 const loser=t.proposer===t.a?t.b:t.a;
 const proposerPays=(t.terms==='cede')===(t.amount>0);
 const payer=proposerPays?t.proposer:loser,recipient=proposerPays?loser:t.proposer;
 return <article className="treaty-conditions"><h3>{t.status==='accepted'?'Conditions appliquées':t.status==='refused'?'Conditions refusées — aucun effet appliqué':'Conditions proposées'} · {name(t.proposer)}</h3><strong>{termsLabels[t.terms]||t.terms}</strong><ul>
 <li>Fin des combats entre {name(t.a)} et {name(t.b)}.</li>
 {['annex','cede'].includes(t.terms)?<li>Intégration définitive à {name(t.terms==='cede'?loser:t.proposer)} : <b>{t.region_ids.map(id=>t.claims?.find(c=>c.region_id===id)?.name||n.controls.find(c=>c.region_id===id)?.name||`Province ${id}`).join(', ')}</b>. Population, villes, ressources et recettes transférées.</li>:<li>Les territoires occupés sont restitués à leur pays.</li>}
 {t.amount!==0&&<li>{name(payer)} verse à {name(recipient)} une indemnité de <b>{money(Math.abs(t.amount),game.economy!.profile.currency)}</b> à la signature.</li>}
 {t.terms==='vassal'&&<li>{name(loser)} devient vassal et verse chaque année 2 % de son PIB.</li>}
 {t.army_limit!=null&&<li>Armée de {name(loser)} plafonnée à <b>{decimal(t.army_limit,0)} militaires</b> jusqu’au {t.restriction_until!=null?hourDate(t.restriction_until):'terme prévu'}. Démobilisation des excédents ; achat et production de missiles offensifs suspendus.</li>}
 </ul><small>{t.reason}</small></article>;
}

