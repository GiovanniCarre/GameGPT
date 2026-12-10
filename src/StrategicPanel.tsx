
import {MilitaryIcon} from './MilitaryIcon';
import {useEffect,useState,type ReactNode} from 'react';
import {ArmyPersonnel} from './ArmyPersonnel';
import type {GameSnapshot} from './useGame';
import type {Act,RegionOption} from './nation';
import {branches,isGround,troopCount,operationStatus,type OperationDecision} from './operations';
import {decimal,hourDate,money} from './economy';
import './operations.css';
import {DefenseNavigation,defensePage,defenseSection} from './DefenseNavigation';
import {MilitaryReports} from './MilitaryReports';
import {PolicySlider} from './PolicySlider';
/** Types de division proposés au recrutement (10 000 hommes chacune), puis les autres forces. */
const DIVISION_SIZE=10000;
const divisionTypes=[
 {id:'infantry',label:'Infanterie',note:'Tient le terrain · la moins chère'},
 {id:'armor',label:'Blindée',note:'Chars · percée, la plus puissante'},
 {id:'cavalry',label:'Cavalerie',note:'Légère et rapide · reconnaissance'},
];
const recruitPrice=(branch:string)=>branch==='infantry'?.025:branch==='armor'?.06:branch==='cavalry'?.04:branch==='navy'?.15:.1;
export function StrategicPanel({game,page,regions,busy,act,onMap,onPeace,onPageSelect,armyContent,extraArmy,extraEquipment}:{game:GameSnapshot;page:string;regions:RegionOption[];busy:boolean;act:Act;onMap:()=>void;onPeace?:()=>void;onPageSelect?:(page:string)=>void;armyContent?:ReactNode;extraArmy?:ReactNode;extraEquipment?:ReactNode}){
 const n=game.nation!,e=game.economy!,o=n.operations,code=game.country!.code;
 const [tab,setTab]=useState(defensePage(page)),[notice,setNotice]=useState(''),[sending,setSending]=useState(false);
 const [country,setCountry]=useState(code),[baseId,setBase]=useState(0),[province,setProvince]=useState(0),[name,setName]=useState('Nouvelle base'),[branch,setBranch]=useState('armor'),[personnel,setPersonnel]=useState(3000),[divisions,setDivisions]=useState(1),[quantity,setQuantity]=useState(10);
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
 {current==='forces'&&<>{armyContent||<ArmyPersonnel game={game} busy={locked} act={act} onMap={onMap}/>} {armyContent&&<div className="tactical-buttons"><button onClick={onMap}>Commander sur la carte</button>{wars.length>0&&<button disabled={locked} onClick={()=>void run({kind:'resume_offensives'})}>Relancer les offensives automatiques</button>}</div>}{extraArmy}
  <details className="defense-fold"><summary>Renseignement et répartition des forces</summary><div className="defense-fold-body"><label>Pays<select value={country} onChange={ev=>setCountry(ev.target.value)}><option value={code}>{title(code)}</option>{n.relations.map(r=><option value={r.code} key={r.code}>{r.name}</option>)}</select></label>
   <strong>{title(country)} : {troopCount(groups.reduce((sum,g)=>sum+g.personnel,0))} militaires</strong><span>{o.bases.filter(b=>b.country===country&&b.health>0).length} bases · {o.arsenals.find(a=>a.country===country)?.missiles||0} missiles</span>
   {Object.entries(branches).map(([id,label])=>{const list=groups.filter(g=>g.branch===id);return <div className="nation-data-row" key={id}><span><MilitaryIcon kind={id}/> {label}</span><strong>{isGround(id)&&list.length?`${list.length} division${list.length>1?'s':''} · `:''}{troopCount(list.reduce((sum,g)=>sum+g.personnel,0))}</strong></div>;})}
  </div></details></>}
 {current==='equipment'&&<>
  <article className="operation-form" id="military-stock-shop"><h3>Missiles</h3><strong>{decimal(arsenal?.missiles||0,0)} disponibles</strong><small>Réserve commune aux frappes et aux interceptions.</small><PolicySlider label="Missiles à acheter" value={quantity} min={1} max={10000} step={1} unit="missiles" change={setQuantity}/><button disabled={locked} onClick={()=>void run({kind:'buy_missiles',resource:'missiles',quantity})}>Acheter {decimal(quantity,0)} missiles · {money(quantity*2,cur)}</button></article>
  {extraEquipment}
  <details className="defense-fold" open={page==='bases'} id="military-base-construction"><summary>Bases militaires · {bases.length}</summary><div className="defense-fold-body"><select value={region?.id??''} onChange={ev=>setProvince(Number(ev.target.value))}>{home.map(r=><option value={r.id} key={r.id}>{r.name}</option>)}</select><input maxLength={80} value={name} onChange={ev=>setName(ev.target.value)} aria-label="Nom de la base"/><button disabled={locked||!region||!name.trim()} onClick={()=>region&&void run({kind:'build_base',region_id:region.id,name})}>Construire · {money(e.gdp*.00005,cur)} · 7 jours</button>{bases.map(b=><div className="nation-data-row" key={b.id}><span>{b.name}</span><strong>{b.ready_hour>game.elapsed_hours?hourDate(b.ready_hour):`${decimal(b.health,0)} %`}</strong></div>)}</div></details>
  <details className="defense-fold recruit-divisions" open><summary>Recruter des divisions</summary><div className="defense-fold-body">
   <div className="division-types" role="radiogroup" aria-label="Type de force">
    {divisionTypes.map(t=><button type="button" role="radio" key={t.id} aria-checked={branch===t.id} className={branch===t.id?'active':''} onClick={()=>setBranch(t.id)}><MilitaryIcon kind={t.id} size={30}/><strong>{t.label}</strong><small>{t.note}</small></button>)}
    <button type="button" role="radio" aria-checked={!isGround(branch)} className={!isGround(branch)?'active':''} onClick={()=>{if(isGround(branch)){setBranch('air');setPersonnel(value=>Math.max(value,300));}}}><MilitaryIcon kind="air" size={30}/><strong>Autres forces</strong><small>Avions, navires, missiles</small></button>
   </div>
   {isGround(branch)?<div className="division-count">
    <span>Divisions à former</span>
    <div><button type="button" aria-label="Une division de moins" disabled={divisions<=1} onClick={()=>setDivisions(v=>Math.max(1,v-1))}>−</button><strong>{divisions}</strong><button type="button" aria-label="Une division de plus" disabled={divisions>=30} onClick={()=>setDivisions(v=>Math.min(30,v+1))}>+</button></div>
    <small>{troopCount(divisions*DIVISION_SIZE)} militaires · 10 000 par division</small>
   </div>:<>
    <select aria-label="Type de force" value={branch} onChange={ev=>{const next=ev.target.value;setBranch(next);setPersonnel(value=>Math.max(value,next==='navy'?1500:next==='air'?300:200));}}>{Object.entries(branches).filter(([id])=>!isGround(id)).map(([id,label])=><option value={id} key={id}>{label}</option>)}</select>
    <PolicySlider label="Militaires à recruter" value={personnel} min={100} max={300000} step={100} unit="militaires" change={setPersonnel}/>
   </>}
   {isGround(branch)?<small>Formation : 30 jours, à la capitale (ou dans la plus grande ville tenue si elle est occupée). Les divisions apparaissent ensuite sur la carte et peuvent rejoindre une armée.</small>
    :<><select aria-label="Base de formation" value={base?.id??''} onChange={ev=>setBase(Number(ev.target.value))}>{bases.map(b=><option value={b.id} key={b.id}>{b.name}</option>)}</select><small>Formation : 30 jours, à la base choisie.</small></>}
   {(()=>{const men=isGround(branch)?divisions*DIVISION_SIZE:personnel;const what=isGround(branch)?`${divisions} division${divisions>1?'s':''}`:'le groupement';
    return <button disabled={locked||(!isGround(branch)&&!base)} onClick={()=>void run({kind:'recruit',base:base?.id??0,branch,personnel:men})}>Former {what} · {money(men*recruitPrice(branch),cur)} · 30 jours</button>;})()}
  </div></details>
 </>}
 {current==='reports'&&<><div className="defense-conflicts">{wars.map(c=><div className="nation-data-row" key={c.id}><strong>{title(c.a)} / {title(c.b)}</strong><span>{decimal(c.score)} / 100 · {c.occupied.length} provinces occupées</span><button onClick={onMap}>Voir la carte</button></div>)}</div><button className="nation-action" onClick={onPeace}>Négocier la paix</button></>}
 {current==='finance'&&<><div className="operation-summary"><strong>Dette nationale : {money(e.debt,cur)}</strong><span>Arriérés impayés : {money(e.arrears||0,cur)} · prime de crédit {decimal(e.credit_premium||0)} points</span><p>Après 60 jours avec dette supérieure à 175 % du PIB et déficit supérieur à 5 %, le pays passe en défaut. Les emprunts et les nouveaux achats militaires sont suspendus ; les dépenses non financées deviennent des arriérés.</p><button disabled={locked||!e.credit_blocked} onClick={()=>void run({kind:'restructure'})}>Restructurer : réduction de 30 % de la dette et des arriérés</button><small>Les créanciers et obligations supportent la réduction ; la réputation et la croissance sont pénalisées, et la prime de risque dure deux ans.</small></div><div className="operation-list">{o.finances.filter(f=>f.country===code||f.status!=='solvent').map(f=><article key={f.country}><strong>{title(f.country)} · {operationStatus[f.status]}</strong><span>{f.distressed_days} jours de tension · {f.defaults} défaut(s)</span>{f.penalty_until>game.elapsed_hours&&<small>Prime de risque jusqu’au {hourDate(f.penalty_until)}</small>}</article>)}</div></>}
 {current==='reports'&&<MilitaryReports game={game}/>}
 </div>;
}




