import {useState} from 'react';
import type {GameSnapshot} from './useGame';
import type {Act,RegionOption} from './nation';
import type {OperationDecision} from './operations';
import {money,hourDate,decimal} from './economy';
const resources:Record<string,string>={fuel:'Carburant · raffinerie',ammunition:'Munitions',missiles:'Missiles',interceptors:'Missiles'};
const prices:Record<string,number>={fuel:.2,ammunition:.35,missiles:2,interceptors:2};
const construction:Record<string,number>={fuel:8,ammunition:5,missiles:150,interceptors:150};
export function ArmsIndustryPanel({game,regions,busy,act}:{game:GameSnapshot;regions:RegionOption[];busy:boolean;act:Act}){
 const n=game.nation!,e=game.economy!,o=n.operations!,code=game.country!.code,cur=e.profile.currency;
 const [resource,setResource]=useState('fuel'),[capacity,setCapacity]=useState(10),[region,setRegion]=useState(0),[target,setTarget]=useState(''),[quantity,setQuantity]=useState(100),[price,setPrice]=useState(100),[sending,setSending]=useState(false),[notice,setNotice]=useState('');
 const army=n.military;
 if(!army?.initialized)return <p>Les stocks militaires ne sont pas encore disponibles.</p>;
 const eligible=regions.filter(r=>(n.controls.find(c=>c.region_id===r.id)?.owner||r.country)===code&&!n.controls.some(c=>c.region_id===r.id&&c.occupied));
 const chosen=eligible.some(r=>r.id===region)?region:eligible[0]?.id;
 const arsenal=o.arsenals.find(a=>a.country===code);
 const stocks:Record<string,number>={fuel:army.fuel,ammunition:army.ammunition,missiles:arsenal?.missiles||0,interceptors:arsenal?.interceptors||0};
 const buyers=n.relations.filter(r=>r.population>1&&!r.sanctions&&!o.campaigns.some(c=>c.active&&(c.a===code&&c.b===r.code||c.b===code&&c.a===r.code)));
 const buyer=buyers.some(r=>r.code===target)?target:buyers[0]?.code;
 const max=resource==='fuel'||resource==='ammunition'?200:20,actual=Math.min(capacity,max),cost=actual*construction[resource];
 const impact=o.territorial_impacts?.find(v=>v.country===code);
 async function run(decision:OperationDecision){setSending(true);try{if(await act({action:'operations',decision}))setNotice('Décision enregistrée.');}finally{setSending(false);}}
 const locked=busy||sending;
 return <section className="nation-card"><h2>Raffineries et usines d’armement</h2><p>Construisez vos capacités de production, puis vendez les stocks disponibles. Les usines paient leurs intrants chaque jour ; occupation, dégâts, électricité et grèves réduisent ou arrêtent leur activité.</p>
 {notice&&<p role="status">{notice}</p>}
 <div className="nation-data-row">{Object.keys(resources).filter(r=>r!=="interceptors").map(r=><span key={r}>{resources[r]} : <b>{decimal(stocks[r],0)}</b></span>)}</div>
 {impact&&<p>Territoires occupés : {decimal(impact.occupation*100,1)} % · {decimal(impact.unavailable_population,0)} habitants hors de notre administration. Production économique indisponible : {money(impact.unavailable_output,cur)} par an.</p>}
 <label>Production<select value={resource} onChange={ev=>setResource(ev.target.value)}>{Object.entries(resources).filter(([r])=>r!=="interceptors").map(([r,label])=><option key={r} value={r}>{label}</option>)}</select></label>
 <label>Province<select value={chosen??''} onChange={ev=>setRegion(Number(ev.target.value))}>{eligible.map(r=><option key={r.id} value={r.id}>{r.name}</option>)}</select></label>
 <label>Capacité : {actual} {max===20?'projectiles':'lots'} / jour<input type="range" min={1} max={max} step={1} value={actual} disabled={locked} onChange={ev=>setCapacity(Number(ev.target.value))}/></label>
 <p>Construction : {money(cost,cur)} · {actual<=50?14:30} jours. Stock maximal : 100 000 missiles ; 5 000 lots pour les autres ressources.</p>
 <button disabled={locked||chosen===undefined||cost>e.gdp*.03} onClick={()=>void run({kind:'industry',decision:{kind:'build',region_id:chosen!,resource,capacity:actual}})}>Construire {resource==='fuel'?'la raffinerie':'l’usine'}</button>
 {(o.factories||[]).filter(f=>f.country===code).map(f=><div className="nation-data-row" key={f.id}><span><b>{f.name}</b> · {resources[f.resource]}<br/>{f.capacity}/jour · {f.ready_hour>game.elapsed_hours?`Chantier : ${hourDate(f.ready_hour)}`:!f.enabled?'Arrêt volontaire':(n.controls.some(c=>c.region_id===f.region_id&&c.occupied)||o.cities.some(c=>c.region_id===f.region_id&&(c.controlled_by||c.country)!==code))?'Production suspendue : occupation':'Activée'} · {decimal(f.produced,0)} unités produites · dernière journée : {decimal(f.last_output||0,1)} unités</span><button disabled={locked} onClick={()=>void run({kind:'industry',decision:{kind:'toggle',id:f.id,enabled:!f.enabled}})}>{f.enabled?'Suspendre':'Relancer'}</button></div>)}
 <h3>Vendre à un autre pays</h3><label>Acheteur<select value={buyer||''} onChange={ev=>setTarget(ev.target.value)}>{buyers.map(r=><option key={r.code} value={r.code}>{r.name}</option>)}</select></label>
 <label>Quantité de {resources[resource]} : {quantity}<input type="range" min={1} max={2000} step={1} value={quantity} onChange={ev=>setQuantity(Number(ev.target.value))}/></label>
 <label>Prix : {price} % du tarif de référence<input type="range" min={50} max={150} value={price} onChange={ev=>setPrice(Number(ev.target.value))}/></label><p>Offre de {money(quantity*prices[resource]*price/100,cur)} · réponse sous 48 h. L’acheteur peut refuser ; paiement et livraison à l’acceptation.</p>
 <button disabled={locked||!buyer||stocks[resource]<quantity} onClick={()=>void run({kind:'industry',decision:{kind:'sell',target:buyer!,resource,quantity,unit_price:prices[resource]*price/100}})}>Proposer la vente</button>
 {(o.arms_sales||[]).slice().reverse().map(s=><p key={s.id}>{n.relations.find(r=>r.code===s.target)?.name||s.target} · {s.quantity} {resources[s.resource]} · {s.status==='pending'?`Réponse ${hourDate(s.answer_hour)}`:s.reason}</p>)}
 <h3>Reconstruction des villes</h3><p>Après la fin des combats et la libération, les villes se reconstruisent chaque jour. Les dommages réduisent leur assiette fiscale jusqu’à réparation ; les morts civils restent comptabilisés.</p>
 {o.cities.filter(c=>c.country===code&&c.damage>1).sort((a,b)=>b.damage-a.damage).slice(0,12).map(c=><p key={c.id}>{c.name} · {decimal(c.damage,1)} % de dégâts · {c.controlled_by&&c.controlled_by!==code?'Sous occupation':o.battles?.some(b=>b.city===c.id&&b.status==='active')?'Combats : chantier suspendu':'Reconstruction progressive'}</p>)}
 </section>;
}


