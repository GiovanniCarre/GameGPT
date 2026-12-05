
import {MilitaryIcon} from './MilitaryIcon';
import {useEffect,useState,type ReactNode} from 'react';
import {ArmyPersonnel} from './ArmyPersonnel';
import type {GameSnapshot} from './useGame';
import type {Act,RegionOption} from './nation';
import {branches,troopCount,operationStatus,type OperationDecision} from './operations';
import {decimal,hourDate,money} from './economy';
import './operations.css';
import {DefenseNavigation,defensePage,defenseSection} from './DefenseNavigation';
import {MilitaryReports} from './MilitaryReports';
export function StrategicPanel({game,page,regions,busy,act,onMap,onPeace,onPageSelect,armyContent,extraArmy,extraEquipment}:{game:GameSnapshot;page:string;regions:RegionOption[];busy:boolean;act:Act;onMap:()=>void;onPeace?:()=>void;onPageSelect?:(page:string)=>void;armyContent?:ReactNode;extraArmy?:ReactNode;extraEquipment?:ReactNode}){
 const n=game.nation!,e=game.economy!,o=n.operations,code=game.country!.code;
 const [tab,setTab]=useState(defensePage(page)),[notice,setNotice]=useState(''),[sending,setSending]=useState(false);
 const [country,setCountry]=useState(code),[baseId,setBase]=useState(0),[province,setProvince]=useState(0),[name,setName]=useState('Nouvelle base'),[branch,setBranch]=useState('armor'),[personnel,setPersonnel]=useState(3000),[quantity,setQuantity]=useState(10);
 useEffect(()=>{setTab(defensePage(page));},[page]);
 useEffect(()=>{if(['bases','missiles'].includes(page))document.getElementById(page==='bases'?'military-base-construction':'military-stock-shop')?.scrollIntoView({block:'start'});},[page]);
 if(!o?.initialized)return <p>Les opérations sur la carte seront disponibles après le redémarrage du moteur local.</p>;
 const locked=busy||sending,cur=e.profile.currency;
 const owner=(r:RegionOption)=>n.controls.find(c=>c.region_id===r.id)?.owner||r.country;
 const bases=o.bases.filter(b=>b.country===code&&b.health>0),home=regions.filter(r=>owner(r)===code),base=bases.find(b=>b.id===baseId)||bases[0],region=home.find(r=>r.id===province)||home[0];
 const groups=o.groups.filter(g=>g.country===country&&g.status!=='destroyed'),arsenal=o.arsenals.find(a=>a.country===code);
 const wars=o.campaigns.filter(c=>c.active&&(c.a===code||c.b===code));
 const title=(c:string)=>game.country?.code===c?game.country.name:n.relations.find(r=>r.code===c)?.name||c;
 async function run(decision:OperationDecision){setSending(true);setNotice('');try{const result=await act({action:'operations',decision});if(result)setNotice('Décision appliquée.');}finally{setSending(false);}}
 
 const current=defenseSection(tab);
 return <div className="strategic-panel">{current!=='finance'&&<DefenseNavigation page={current} change={next=>{setTab(next);onPageSelect?.(next);}}/>}{notice&&<p className="nation-notice">{notice}</p>}
 {current==='forces'&&<>{armyContent||<ArmyPersonnel game={game} busy={locked} act={act} onMap={onMap}/>} {armyContent&&<div className="tactical-buttons"><button onClick={onMap}>Commander sur la carte</button><button disabled={locked} onClick={()=>void run({kind:'restore_organization'})}>Rétablir l’organisation à 100 %</button>{wars.length>0&&<button disabled={locked} onClick={()=>void run({kind:'resume_offensives'})}>Relancer les offensives automatiques</button>}</div>}{extraArmy}
  <details className="defense-fold"><summary>Renseignement et répartition des forces</summary><div className="defense-fold-body"><label>Pays<select value={country} onChange={ev=>setCountry(ev.target.value)}><option value={code}>{title(code)}</option>{n.relations.map(r=><option value={r.code} key={r.code}>{r.name}</option>)}</select></label>
   <strong>{title(country)} : {troopCount(groups.reduce((sum,g)=>sum+g.personnel,0))} militaires</strong><span>{o.bases.filter(b=>b.country===country&&b.health>0).length} bases · {o.arsenals.find(a=>a.country===country)?.missiles||0} missiles</span>
   {Object.entries(branches).map(([id,label])=><div className="nation-data-row" key={id}><span><MilitaryIcon kind={id}/> {label}</span><strong>{troopCount(groups.filter(g=>g.branch===id).reduce((sum,g)=>sum+g.personnel,0))}</strong></div>)}
  </div></details></>}
 {current==='equipment'&&<>
  <article className="operation-form" id="military-stock-shop"><h3>Missiles</h3><strong>{decimal(arsenal?.missiles||0,0)} disponibles</strong><small>Réserve commune aux frappes et aux interceptions.</small><label>Quantité<input type="range" min={1} max={10000} step={1} value={quantity} onChange={ev=>setQuantity(Number(ev.target.value))}/><input type="number" min={1} max={10000} step={1} value={quantity} aria-label="Nombre de missiles" onChange={ev=>setQuantity(Math.max(1,Math.min(10000,Math.floor(Number(ev.target.value)||1))))}/></label><button disabled={locked} onClick={()=>void run({kind:'buy_missiles',resource:'missiles',quantity})}>Acheter {decimal(quantity,0)} missiles · {money(quantity*2,cur)}</button></article>
  {extraEquipment}
  <details className="defense-fold" open={page==='bases'} id="military-base-construction"><summary>Bases militaires · {bases.length}</summary><div className="defense-fold-body"><select value={region?.id??''} onChange={ev=>setProvince(Number(ev.target.value))}>{home.map(r=><option value={r.id} key={r.id}>{r.name}</option>)}</select><input maxLength={80} value={name} onChange={ev=>setName(ev.target.value)} aria-label="Nom de la base"/><button disabled={locked||!region||!name.trim()} onClick={()=>region&&void run({kind:'build_base',region_id:region.id,name})}>Construire · {money(e.gdp*.00005,cur)} · 7 jours</button>{bases.map(b=><div className="nation-data-row" key={b.id}><span>{b.name}</span><strong>{b.ready_hour>game.elapsed_hours?hourDate(b.ready_hour):`${decimal(b.health,0)} %`}</strong></div>)}</div></details>
  <details className="defense-fold"><summary>Recruter un groupement</summary><div className="defense-fold-body"><select value={base?.id??''} onChange={ev=>setBase(Number(ev.target.value))}>{bases.map(b=><option value={b.id} key={b.id}>{b.name}</option>)}</select><select value={branch} onChange={ev=>{const next=ev.target.value;setBranch(next);setPersonnel(value=>Math.max(value,next==='navy'?1500:next==='air'?300:200));}}>{Object.entries(branches).map(([id,label])=><option value={id} key={id}>{label}</option>)}</select><label>Militaires : {decimal(personnel,0)}<input type="range" min={200} max={300000} step={100} value={personnel} onChange={ev=>setPersonnel(Number(ev.target.value))}/><input aria-label="Nombre de militaires à recruter" type="number" min={100} max={300000} step={100} value={personnel} onChange={ev=>setPersonnel(Math.max(100,Math.min(300000,Math.floor(Number(ev.target.value)||100))))}/></label><small>Formation : 30 jours. Une base opérationnelle et une place de groupement sont nécessaires.</small><button disabled={locked||!base} onClick={()=>base&&void run({kind:'recruit',base:base.id,branch,personnel})}>Former · {money(personnel*(branch==='infantry'?.025:branch==='armor'?.06:branch==='navy'?.15:.1),cur)} · 30 jours</button></div></details>
 </>}
 {current==='reports'&&<><div className="defense-conflicts">{wars.map(c=><div className="nation-data-row" key={c.id}><strong>{title(c.a)} / {title(c.b)}</strong><span>{decimal(c.score)} / 100 · {c.occupied.length} provinces occupées</span><button onClick={onMap}>Voir la carte</button></div>)}</div><button className="nation-action" onClick={onPeace}>Négocier la paix</button></>}
 {current==='finance'&&<><div className="operation-summary"><strong>Dette nationale : {money(e.debt,cur)}</strong><span>Arriérés impayés : {money(e.arrears||0,cur)} · prime de crédit {decimal(e.credit_premium||0)} points</span><p>Après 60 jours avec dette supérieure à 175 % du PIB et déficit supérieur à 5 %, le pays passe en défaut. Les emprunts et les nouveaux achats militaires sont suspendus ; les dépenses non financées deviennent des arriérés.</p><button disabled={locked||!e.credit_blocked} onClick={()=>void run({kind:'restructure'})}>Restructurer : réduction de 30 % de la dette et des arriérés</button><small>Les créanciers et obligations supportent la réduction ; la réputation et la croissance sont pénalisées, et la prime de risque dure deux ans.</small></div><div className="operation-list">{o.finances.filter(f=>f.country===code||f.status!=='solvent').map(f=><article key={f.country}><strong>{title(f.country)} · {operationStatus[f.status]}</strong><span>{f.distressed_days} jours de tension · {f.defaults} défaut(s)</span>{f.penalty_until>game.elapsed_hours&&<small>Prime de risque jusqu’au {hourDate(f.penalty_until)}</small>}</article>)}</div></>}
 {current==='reports'&&<MilitaryReports game={game}/>}
 </div>;
}




