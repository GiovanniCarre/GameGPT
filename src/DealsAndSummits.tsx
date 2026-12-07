import {useEffect,useState} from 'react';
import type {GameSnapshot} from './useGame';
import type {Act,DealPreview,DealTerm} from './nation';
import {countryFlag} from './countryFlag';
import {countryNameFor} from './countryNames';
import {decimal,hourDate,money} from './economy';

type Kind=DealTerm['kind'];
const offers:{kind:Kind;label:string;amount?:'money'|'arms'}[]=[
  {kind:'money',label:'Verser une aide',amount:'money'},{kind:'arms',label:'Livrer des missiles',amount:'arms'},
  {kind:'trade',label:'Accord commercial'},{kind:'alliance',label:'Pacte de défense'},{kind:'non_aggression',label:'Non-agression (1 an)'},
  {kind:'lift_sanctions',label:'Lever nos sanctions'},{kind:'vote',label:'Les soutenir au prochain sommet'},
];
const demands:{kind:Kind;label:string;amount?:'money'|'arms'}[]=[
  {kind:'money',label:'Paiement de leur part',amount:'money'},{kind:'arms',label:'Missiles de leur arsenal',amount:'arms'},
  {kind:'vote',label:'Leur soutien au prochain sommet'},
];
const mutual:Kind[]=['trade','alliance','non_aggression'];

/** Proposition à contreparties : le partenaire évalue l’ensemble, l’estimation se met à jour en direct. */
export function DealNegotiation({game,target,busy,act}:{game:GameSnapshot;target:string;busy:boolean;act:Act}){
  const e=game.economy!;
  const [give,setGive]=useState<Partial<Record<Kind,number>>>({});
  const [ask,setAsk]=useState<Partial<Record<Kind,number>>>({});
  const [preview,setPreview]=useState<DealPreview|null>(null);
  const [problem,setProblem]=useState('');
  const [done,setDone]=useState('');
  useEffect(()=>{setGive({});setAsk({});setDone('');},[target]);
  const terms=(side:Partial<Record<Kind,number>>)=>Object.entries(side).map(([kind,amount])=>({kind:kind as Kind,amount:amount??0}));
  const signature=JSON.stringify([target,give,ask]);
  useEffect(()=>{
    const g=terms(give),a=terms(ask);
    if(!g.length&&!a.length){setPreview(null);setProblem('');return;}
    const abort=new AbortController();
    const timer=setTimeout(async()=>{
      try{
        const response=await fetch('/api/nation/deal-preview',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({target,give:g,ask:a}),signal:abort.signal});
        const body=await response.json();
        if(!response.ok){setPreview(null);setProblem(body.error||'Proposition invalide.');return;}
        setPreview(body);setProblem('');
      }catch{/* requête remplacée */}
    },250);
    return()=>{clearTimeout(timer);abort.abort();};
  },[signature,game.revision]);
  const toggle=(side:'give'|'ask',kind:Kind,amount?:'money'|'arms')=>{
    const set=side==='give'?setGive:setAsk;
    set(current=>{const next={...current};if(kind in next)delete next[kind];else next[kind]=amount==='money'?Math.round(e.gdp*.005):amount==='arms'?10:0;return next;});
    // Un accord mutuel n’apparaît que d’un côté.
    if(mutual.includes(kind))(side==='give'?setAsk:setGive)(current=>{const next={...current};delete next[kind];return next;});
  };
  const row=(side:'give'|'ask',item:typeof offers[number])=>{
    const values=side==='give'?give:ask,checked=item.kind in values;
    const set=side==='give'?setGive:setAsk;
    return <label key={item.kind} className={`deal-term ${checked?'on':''}`}>
      <input type="checkbox" checked={checked} onChange={()=>toggle(side,item.kind,item.amount)}/>
      <span>{item.label}</span>
      {checked&&item.amount&&<input type="number" min={1} step={item.amount==='money'?Math.max(1,Math.round(e.gdp/2000)):1} value={values[item.kind]} onChange={event=>set(current=>({...current,[item.kind]:Math.max(0,Number(event.target.value))}))} aria-label={item.amount==='money'?`Montant en millions ${e.profile.currency}`:'Nombre de missiles'}/>}
      {checked&&item.amount==='money'&&<small>M {e.profile.currency}</small>}
    </label>;
  };
  const score=preview?.score??0;
  const submit=async()=>{const result=await act({action:'deal',target,give:terms(give),ask:terms(ask)});if(result){setDone('Accord conclu : les contreparties sont appliquées.');setGive({});setAsk({});}};
  return <article className="nation-card deal-card">
    <h2>Négociation à contreparties</h2>
    <p>Composez un échange : {countryNameFor(game,target)} évalue l’ensemble selon ses intérêts, sa sécurité et vos relations.</p>
    <div className="deal-columns">
      <fieldset><legend>Nous offrons</legend>{offers.map(item=>row('give',item))}</fieldset>
      <fieldset><legend>Nous demandons</legend>{demands.map(item=>row('ask',item))}</fieldset>
    </div>
    {problem&&<p className="deal-problem">{problem}</p>}
    {preview&&<div className="deal-preview">
      <div className="deal-meter"><i style={{left:`${Math.max(0,Math.min(100,50+score))}%`}}/><span style={{left:'58%'}}/></div>
      <strong className={preview.accept?'accept':'refuse'}>{preview.accept?'Accepté probable':score>-5?'Hésitant : ajoutez une contrepartie':'Refus probable'} · {decimal(score,1)} pts</strong>
      <ul>{preview.lines.map(([label,value])=><li key={label}><span>{label}</span><b className={value>=0?'plus':'minus'}>{value>=0?'+':''}{decimal(value,1)}</b></li>)}</ul>
    </div>}
    {done&&<p className="nation-notice" role="status">{done}</p>}
    <button className="nation-action" disabled={busy||!preview?.accept} onClick={()=>void submit()}>Proposer cet accord</button>
    <small className="deal-note">Il faut au moins 8 points pour qu’ils acceptent. Accords mutuels : un seul côté suffit.</small>
  </article>;
}

const voteLabels:Record<string,string>={yes:'Pour',no:'Contre',abstain:'Abstention'};
export function SummitsPanel({game,busy,act}:{game:GameSnapshot;busy:boolean;act:Act}){
  const d=game.nation?.diplomacy,summits=(d?.summits||[]).slice().reverse();
  const open=summits.find(s=>s.status==='open');
  const name=(code:string)=>code===game.country?.code?game.country.name:countryNameFor(game,code);
  const next=d?.last_summit_hour!=null?d.last_summit_hour+2160:null;
  return <section className="diplomacy-panel"><div className="section-page-heading"><div><div className="eyebrow">DIPLOMATIE MULTILATÉRALE</div><h1>Sommets internationaux<span>.</span></h1><p>Tous les 90 jours, les grandes puissances et les belligérants votent des résolutions. Voter avec un pays améliore la relation, voter contre la dégrade. Les engagements de vote obtenus en négociation sont tenus.</p></div></div>
    {open?<article className="nation-card summit-open"><div className="nation-card-title"><h2>{open.name}</h2><span className="ai-posture watch">Vote le {hourDate(open.vote_hour)}</span></div>
      <p className="summit-participants">{open.participants.map(code=><span key={code} title={name(code)}>{countryFlag(code)}</span>)} · {open.participants.length} pays</p>
      {open.resolutions.map(r=><div className="summit-resolution" key={r.id}><h3>{r.title}</h3><p>{r.text}</p><div className="summit-votes">{(['yes','no','abstain'] as const).map(vote=><button key={vote} className={`${vote} ${r.player_vote===vote?'active':''}`} disabled={busy} onClick={()=>void act({action:'summit',id:open.id,resolution:r.id,vote})}>{voteLabels[vote]}</button>)}</div></div>)}
    </article>:<article className="nation-card"><h2>Aucun sommet en cours</h2><p>{next?`Prochain sommet vers le ${hourDate(next)}.`:'Le premier sommet s’ouvre deux semaines après le début de la partie.'}</p></article>}
    <article className="nation-card"><h2>Résultats des sommets</h2><div className="nation-list">{summits.filter(s=>s.status==='closed').map(s=><details key={s.id} className="summit-result"><summary><strong>{s.name}</strong><small>{hourDate(s.vote_hour)}</small></summary>{s.resolutions.map(r=><div key={r.id} className="summit-outcome"><span><strong>{r.title}</strong><small>{r.passed?'Adoptée':'Rejetée'} · {r.yes.length} pour · {r.no.length} contre · {r.abstain.length} abstentions{r.player_vote?` · votre vote : ${voteLabels[r.player_vote]}`:''}</small><small>Pour : {r.yes.map(c=>countryFlag(c)).join(' ')}{r.no.length?` · Contre : ${r.no.map(c=>countryFlag(c)).join(' ')}`:''}</small></span><b className={`status-badge ${r.passed?'accepted':'refused'}`}>{r.passed?'Adoptée':'Rejetée'}</b></div>)}</details>)}{!summits.some(s=>s.status==='closed')&&<p>Aucun sommet terminé.</p>}</div></article>
    {!!d?.deals.length&&<article className="nation-card"><h2>Accords négociés</h2><div className="nation-list">{d.deals.slice().reverse().map(deal=><div key={deal.id}><span><strong>{countryFlag(deal.target)} {name(deal.target)}</strong><small>{hourDate(deal.hour)} · offert : {deal.give.map(t=>t.kind==='money'?money(t.amount||0,game.economy!.profile.currency):t.kind).join(', ')||'—'} · obtenu : {deal.ask.map(t=>t.kind==='money'?money(t.amount||0,game.economy!.profile.currency):t.kind).join(', ')||'—'}</small></span></div>)}</div></article>}
  </section>;
}
