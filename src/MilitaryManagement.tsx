import {useEffect,useState} from 'react';
import {ArmsIndustryPanel} from './ArmsIndustryPanel';
import {SocietyPanel} from './SocietyPanel';
import {PolicySlider} from './PolicySlider';
import type {GameSnapshot} from './useGame';
import type {Act,RegionOption} from './nation';
import {formations,type MilitaryPolicy,type MilitaryDecision,type UnitKind} from './military';
import {decimal,hourDate,money} from './economy';

export function MilitaryManagement({game,regions,busy,act,onCabinet,variant,initialPage}:{game:GameSnapshot;regions:RegionOption[];busy:boolean;act:Act;onCabinet:()=>void;variant:'army'|'arsenal';initialPage:string}){
 const n=game.nation!,e=game.economy!,army=n.military,cur=e.profile.currency;
 const [policy,setPolicy]=useState<MilitaryPolicy|null>(army?{...army.policy}:null),[dirty,setDirty]=useState(false),[sending,setSending]=useState(false),[notice,setNotice]=useState('');
 const [resource,setResource]=useState<'ammunition'|'fuel'>('ammunition'),[quantity,setQuantity]=useState(500),[unitKind,setUnitKind]=useState<UnitKind>('armor'),[count,setCount]=useState(1);
 useEffect(()=>{if(army&&!dirty)setPolicy({...army.policy});},[army?.policy,dirty]);
 if(!army?.initialized||!policy)return null;
 const locked=busy||sending,tech=formations.find(f=>f.kind===unitKind)!,cost=tech.price*count*army.personnel_scale;
 const supplyCost=quantity*(resource==='ammunition'?.35:.2);
 const stocks=(resource==='ammunition'?army.ammunition:army.fuel)+army.shipments.filter(s=>s.status==='shipping'&&s.resource===resource).reduce((sum,s)=>sum+s.quantity,0);
 const edit=<K extends keyof MilitaryPolicy>(field:K,value:MilitaryPolicy[K])=>{setPolicy({...policy,[field]:value});setDirty(true);};
 async function run(decision:MilitaryDecision){setSending(true);setNotice('');try{const result=await act({action:'military',decision});if(result)setNotice('Décision appliquée.');return result;}finally{setSending(false);}}
 return <div className="military-management">{notice&&<small role="status">{notice}</small>}
  {variant==='army'?<details className="defense-fold" open={initialPage==='doctrine'}><summary>Préparation, réserves et doctrine</summary>
   <div className="defense-fold-body"><PolicySlider disabled={locked} label="Préparation" min={25} max={100} step={1} value={policy.readiness} change={v=>edit('readiness',v)}/>
   <PolicySlider disabled={locked} label="Mobilisation des réserves" max={100} step={1} value={policy.mobilization} change={v=>edit('mobilization',v)}/><small>{decimal(army.reserves,0)} réservistes</small>
   <label>Posture<select disabled={locked} value={policy.doctrine} onChange={ev=>edit('doctrine',ev.target.value as MilitaryPolicy['doctrine'])}><option value="cautious">Prudente</option><option value="balanced">Équilibrée</option><option value="aggressive">Offensive</option></select></label>
   <label>Protection des civils<select disabled={locked} value={policy.protection} onChange={ev=>edit('protection',ev.target.value as MilitaryPolicy['protection'])}><option value="strict">Renforcée</option><option value="standard">Standard</option></select></label>
   <PolicySlider disabled={locked} label="Entraînement" max={.5} step={.01} unit="% du PIB / an" value={policy.training} change={v=>edit('training',v)}/><PolicySlider disabled={locked} label="Logistique" max={.5} step={.01} unit="% du PIB / an" value={policy.logistics} change={v=>edit('logistics',v)}/>
   <button disabled={locked||!dirty} onClick={()=>void run({kind:'policy',policy}).then(result=>{if(result)setDirty(false);})}>Appliquer le plan</button></div>
  </details>:<>
   <article className="operation-form"><h3>Munitions et carburant</h3><span>{decimal(army.ammunition,0)} lots de munitions · {decimal(army.fuel,0)} lots de carburant</span>
    <label>Ressource<select disabled={locked} value={resource} onChange={ev=>setResource(ev.target.value as 'ammunition'|'fuel')}><option value="ammunition">Munitions</option><option value="fuel">Carburant</option></select></label>
    <PolicySlider disabled={locked} label="Quantité à commander" min={10} max={2000} step={10} unit="lots" value={quantity} change={setQuantity}/>
    <button disabled={locked||supplyCost>e.gdp*.02||stocks+quantity>5000} onClick={()=>void run({kind:'supply',resource,quantity})}>Commander · {money(supplyCost,cur)} · livraison 24 h</button>
    {army.shipments.some(s=>s.status==='shipping')&&<small>{decimal(army.shipments.filter(s=>s.status==='shipping').reduce((sum,s)=>sum+s.quantity,0),0)} lots en livraison</small>}
   </article>
   <details className="defense-fold" open={initialPage==='industry'}><summary>Usines, raffineries et ventes</summary><div className="defense-fold-body"><ArmsIndustryPanel game={game} regions={regions} busy={locked} act={act}/></div></details>
   <details className="defense-fold"><summary>Acheter chars, avions et autres équipements</summary><div className="defense-fold-body">
    <label>Matériel<select disabled={locked} value={unitKind} onChange={ev=>setUnitKind(ev.target.value as UnitKind)}>{formations.filter(f=>f.kind!=='infantry').map(f=><option key={f.kind} value={f.kind}>{f.label}</option>)}</select></label>
    <PolicySlider disabled={locked} label="Nombre de lots" min={1} max={4} step={1} unit="lots" value={count} change={v=>setCount(Math.round(v))}/>
    <span>{money(cost,cur)} · livraison de référence en {tech.days} jours</span><button disabled={locked||cost>e.gdp*.03||army.orders.filter(o=>o.status==='ordered').length>=12} onClick={()=>void run({kind:'procure',unit_kind:unitKind,count})}>Financer la commande</button>
    {army.orders.filter(order=>order.status==='ordered').map(order=><div className="nation-data-row" key={order.id}><span>{formations.find(f=>f.kind===order.kind)?.label} × {order.count} · {hourDate(order.finish_hour)}</span><button disabled={locked} onClick={()=>void run({kind:'cancel_order',id:order.id})}>Annuler</button></div>)}
   </div></details>
   <details className="defense-fold"><summary>Subventions et fiscalité industrielle</summary><div className="defense-fold-body"><SocietyPanel game={game} page="industry" industryOnly busy={locked} act={act} onCabinet={onCabinet}/></div></details>
  </>}
 </div>;
}
