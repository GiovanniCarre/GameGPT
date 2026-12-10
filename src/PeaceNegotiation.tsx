import {useEffect,useMemo,useState,type CSSProperties} from 'react';
import type {GameSnapshot} from './useGame';
import type {Act,RegionOption} from './nation';
import type {OperationDecision} from './operations';
import {money} from './economy';
import {countryFlag} from './countryFlag';
import type {FeatureCollection,Polygon,MultiPolygon} from 'geojson';
import './peace.css';

type Terms='ceasefire'|'annex'|'cede'|'vassal'|'demilitarize';
type Tone='good'|'mixed'|'bad'|'idle';
type Forecast={text:string;tone:Tone};

const clauses:{id:Terms;label:string;hint:string}[]=[
 {id:'ceasefire',label:'Cessez-le-feu',hint:'Fin des combats, territoires occupés rendus'},
 {id:'annex',label:'Annexion',hint:'Exiger des provinces adverses'},
 {id:'vassal',label:'Vassalisation',hint:'Tribut annuel de 2 % du PIB'},
 {id:'demilitarize',label:'Démilitarisation',hint:'Forces adverses réduites de moitié'},
 {id:'cede',label:'Cession',hint:'Céder certaines de nos provinces'},
];

let regionsCache:Promise<FeatureCollection>|null=null;
const loadRegions=()=>regionsCache??=fetch('/data/regions.geojson').then(r=>r.json()).catch(()=>{regionsCache=null;return {type:'FeatureCollection',features:[]} as FeatureCollection;});

function PeaceMap({country,selectable,claims,occupied,onToggle}:{country:string;selectable:number[];claims:number[];occupied:number[];onToggle:(id:number)=>void}) {
 const [geo,setGeo]=useState<FeatureCollection|null>(null),[hover,setHover]=useState('');
 useEffect(()=>{let live=true;void loadRegions().then(data=>{if(live)setGeo(data);});return()=>{live=false;};},[]);
 const shape=useMemo(()=>{
  const features=(geo?.features||[]).filter(f=>f.properties?.adm0_a3===country&&(f.geometry?.type==='Polygon'||f.geometry?.type==='MultiPolygon'));
  const polygons=(g:Polygon|MultiPolygon)=>g.type==='Polygon'?[g.coordinates]:g.coordinates;
  const points=features.flatMap(f=>polygons(f.geometry as Polygon|MultiPolygon).flatMap(p=>p[0]));
  if(!points.length)return null;
  const b=points.reduce((b,p)=>({minX:Math.min(b.minX,p[0]),maxX:Math.max(b.maxX,p[0]),minY:Math.min(b.minY,p[1]),maxY:Math.max(b.maxY,p[1])}),{minX:Infinity,maxX:-Infinity,minY:Infinity,maxY:-Infinity});
  const scale=Math.min(520/Math.max(.1,b.maxX-b.minX),300/Math.max(.1,b.maxY-b.minY));
  const path=(g:Polygon|MultiPolygon)=>polygons(g).flatMap(p=>p.map(r=>r.map((v,i)=>`${i?'L':'M'}${((v[0]-b.minX)*scale+8).toFixed(1)},${((b.maxY-v[1])*scale+8).toFixed(1)}`).join(' ')+'Z')).join(' ');
  return {box:`0 0 ${((b.maxX-b.minX)*scale+16).toFixed(0)} ${((b.maxY-b.minY)*scale+16).toFixed(0)}`,items:features.map(f=>({id:Number(f.properties?.id),name:String(f.properties?.name_fr||f.properties?.name||''),d:path(f.geometry as Polygon|MultiPolygon)}))};
 },[geo,country]);
 if(!geo)return <div className="pn-map pn-map-empty">Chargement de la carte…</div>;
 if(!shape)return <div className="pn-map pn-map-empty">Carte des provinces indisponible.</div>;
 return <div className="pn-map">
  <svg viewBox={shape.box} role="img" aria-label="Carte des provinces" onMouseLeave={()=>setHover('')}>
   {shape.items.map(r=>{const can=selectable.includes(r.id),state=claims.includes(r.id)?'claimed':occupied.includes(r.id)?'occupied':'other';
    return <path key={r.id} d={r.d} fillRule="evenodd" className={`pn-region ${state}${can?' selectable':''}`} onMouseEnter={()=>setHover(r.name+(state==='claimed'?' · demandée':state==='occupied'?' · occupée':''))} onClick={()=>can&&onToggle(r.id)}><title>{r.name}</title></path>;})}
  </svg>
  <div className="pn-map-foot"><span className="pn-map-hover">{hover||'Cliquez sur une province pour l’ajouter au traité'}</span><span className="pn-legend"><i className="claimed"/>Demandée<i className="occupied"/>Occupée<i className="other"/>Autre</span></div>
 </div>;
}

export function PeaceNegotiation({game,regions,busy,act,initialTarget}:{game:GameSnapshot;regions:RegionOption[];busy:boolean;act:Act;initialTarget?:string}) {
 const n=game.nation!,o=n.operations!,e=game.economy!,code=game.country!.code,currency=e.profile.currency;
 const wars=o.campaigns.filter(c=>c.active&&(c.a===code||c.b===code));
 const opponents=[...new Set(wars.map(c=>c.a===code?c.b:c.a))];
 const [selected,setSelected]=useState(initialTarget||''),[terms,setTerms]=useState<Terms>('ceasefire'),[claims,setClaims]=useState<number[]>([]),[indemnityPosition,setIndemnityPosition]=useState(0),[query,setQuery]=useState(''),[sending,setSending]=useState(false),[notice,setNotice]=useState(''),[confirmSurrender,setConfirmSurrender]=useState(false);
 const target=opponents.includes(selected)?selected:opponents[0]||'';
 useEffect(()=>{setClaims([]);setQuery('');setTerms('ceasefire');setIndemnityPosition(0);setConfirmSurrender(false);},[target]);
 const title=(country:string)=>country===code?game.country!.name:n.relations.find(r=>r.code===country)?.name||country;
 if(!target)return <div className="pn"><div className="pn-empty"><strong>Aucun conflit en cours</strong><p>Les annexions prévues par les traités acceptés restent visibles sur la carte.</p></div></div>;

 const targetWars=wars.filter(c=>c.a===target||c.b===target);
 const targetRegions=regions.filter(r=>{const control=n.controls.find(c=>c.region_id===r.id);return (control?.owner||r.country)===target||!!control&&control.occupied&&control.owner===code&&control.original===target&&targetWars.some(c=>c.occupied.includes(r.id));});
 const ownRegions=regions.filter(r=>{const control=n.controls.find(c=>c.region_id===r.id);return (control?(control.occupied?control.original:control.owner):r.country)===code;});
 const occupied=targetRegions.filter(r=>n.controls.some(c=>c.region_id===r.id&&c.occupied&&c.owner===code)).map(r=>r.id);
 const pool=terms==='cede'?ownRegions:targetRegions;
 const validClaims=claims.filter(id=>pool.some(r=>r.id===id));
 const pending=o.treaties.some(t=>t.proposer===code&&t.status==='pending'&&(t.a===target||t.b===target));
 const capitulated=targetWars.some(c=>c.capitulated===target);
 const campaign=targetWars[0],score=campaign?(campaign.a===code?campaign.score:-campaign.score):0;

 // Mêmes seuils que le moteur ; indication qualitative, pas une probabilité.
 const forecastFor=(t:Terms,ids:number[],position:number):Forecast=>{
  const allOccupied=ids.length>0&&ids.every(id=>occupied.includes(id));
  const base:Forecast=t==='cede'?(ids.length?(position>0?{text:'Incertain',tone:'mixed'}:{text:'Acceptation probable',tone:'good'}):{text:'Choisissez des provinces',tone:'idle'})
   :t==='annex'?(!ids.length?{text:'Choisissez des provinces',tone:'idle'}:capitulated?{text:'Acceptation probable',tone:'good'}:!allOccupied?{text:'Refus : provinces non occupées',tone:'bad'}:score>=40?{text:'Acceptation probable',tone:'good'}:score<20?{text:'Refus : rapport de force insuffisant',tone:'bad'}:{text:'Incertain',tone:'mixed'})
   :t==='vassal'?(capitulated||score>=75?{text:'Acceptation probable',tone:'good'}:{text:'Refus : rapport de force insuffisant',tone:'bad'})
   :t==='demilitarize'?(capitulated||score>=55?{text:'Acceptation probable',tone:'good'}:{text:'Refus : rapport de force insuffisant',tone:'bad'})
   :position>0?{text:'Incertain',tone:'mixed'}:capitulated||score>=-20?{text:'Acceptation probable',tone:'good'}:{text:'Incertain',tone:'mixed'};
  return position>0&&(base.tone==='good')?{text:'Incertain : dépend de ses finances',tone:'mixed'}:base;
 };

 const opponent=n.relations.find(r=>r.code===target);
 const opponentGdp=opponent?.gdp??0,opponentCurrency=opponent?.currency??currency;
 const opponentGdpInPlayerCurrency=opponentCurrency===currency?opponentGdp:opponentCurrency==='EUR'?opponentGdp*1.1:opponentGdp/1.1;
 // Plafonds du moteur : 50 % de notre PIB si nous payons, 10 % du PIB adverse pour des réparations.
 const indemnityMax=indemnityPosition<0?e.gdp*0.5:opponentGdpInPlayerCurrency*0.10;
 const indemnity=Math.floor(indemnityMax*Math.abs(indemnityPosition))/100;
 // Le signe inverse le payeur historique des cessions, pour garder les anciens traités sauvegardés.
 const treatyAmount=indemnityPosition===0?0:indemnity*(terms==='cede'?(indemnityPosition<0?1:-1):(indemnityPosition<0?-1:1));
 const locked=busy||sending;
 const forecast=forecastFor(terms,validClaims,indemnityPosition);

 async function run(decision:OperationDecision,message:string){setSending(true);setNotice('');try{const result=await act({action:'operations',decision});if(result)setNotice(message);}finally{setSending(false);}}
 const sent='Proposition transmise : réponse sous 24 h de jeu.';
 const send=(t:Terms,ids:number[],amount:number)=>void run({kind:'peace',target,terms:t==='ceasefire'&&amount>0?'reparations':t,region_ids:['annex','cede'].includes(t)?ids:[],amount},sent);

 const chooseClause=(t:Terms)=>{if((t==='cede')!==(terms==='cede'))setClaims([]);setQuery('');setTerms(t);};
 // Cliquer une province bascule seul vers l'annexion ou la cession : pas besoin de choisir la clause avant.
 const toggle=(id:number,mode:'annex'|'cede')=>{
  const base=terms===mode?validClaims:[];
  const next=base.includes(id)?base.filter(v=>v!==id):[...base,id];
  setTerms(next.length?mode:'ceasefire');setClaims(next);
 };

 const quick=[
  {key:'ceasefire',label:'Cessez-le-feu',detail:'Paix blanche : les territoires occupés sont rendus.',f:forecastFor('ceasefire',[],0),go:()=>send('ceasefire',[],0),disabled:false},
  {key:'occupied',label:`Annexer les zones occupées`,detail:occupied.length?`${occupied.length} province(s) tenue(s) par vos troupes.`:'Aucune province occupée pour l’instant.',f:forecastFor('annex',occupied,0),go:()=>send('annex',occupied,0),disabled:!occupied.length},
 ];

 const summary=[
  terms==='ceasefire'?'Cessez-le-feu':terms==='annex'?`Annexion de ${validClaims.length} province(s)`:terms==='cede'?`Cession de ${validClaims.length} province(s)`:terms==='vassal'?'Vassalisation':'Démilitarisation',
  indemnityPosition!==0&&indemnity>0?(indemnityPosition>0?`+ ${money(indemnity,currency)} reçus`:`+ ${money(indemnity,currency)} versés`):'',
 ].filter(Boolean).join(' ');
 const cannotSend=locked||pending||indemnityPosition!==0&&indemnity<=0||(terms==='annex'||terms==='cede')&&!validClaims.length;
 const fill=(indemnityPosition+100)/2;
 const sliderStyle={'--from':`${Math.min(50,fill)}%`,'--to':`${Math.max(50,fill)}%`} as CSSProperties;

 return <div className="pn">
  <header className="pn-head">
   <div className="pn-belligerents">
    <span className="pn-side"><b>{countryFlag(code)}</b>{title(code)}</span>
    <span className="pn-vs">contre</span>
    <span className="pn-side"><b>{countryFlag(target)}</b>{title(target)}</span>
   </div>
   {opponents.length>1&&<nav className="pn-tabs" aria-label="Adversaire">{opponents.map(c=><button key={c} aria-pressed={c===target} onClick={()=>setSelected(c)}>{countryFlag(c)} {title(c)}</button>)}</nav>}
   <div className="pn-score">
    <div className="pn-score-label"><span>Rapport de force</span><strong className={score>=20?'good':score<=-20?'bad':''}>{score>0?'+':''}{score.toFixed(0)}</strong></div>
    <div className="pn-score-bar" aria-hidden><i style={{left:`${Math.max(0,Math.min(100,(score+100)/2))}%`}}/></div>
    <div className="pn-score-scale"><span>Défavorable</span><span>Favorable</span></div>
   </div>
  </header>

  {notice&&<p className="pn-notice" role="status">{notice}</p>}
  {pending&&<p className="pn-pending" role="status">Une proposition attend la réponse de {title(target)}. Vous pourrez en envoyer une autre après sa décision.</p>}
  {capitulated&&<p className="pn-capitulation">{title(target)} demande sa reddition : toutes ses provinces sont négociables. Les combats continuent jusqu’à la signature.</p>}

  <section className="pn-quick" aria-label="Propositions rapides">
   {quick.map(q=><button key={q.key} className="pn-quick-card" disabled={locked||pending||q.disabled} onClick={q.go}>
    <span className="pn-quick-title">{q.label}</span>
    <span className="pn-quick-detail">{q.detail}</span>
    <span className={`pn-chip ${q.f.tone}`}>{q.f.text}</span>
    <span className="pn-quick-go">Proposer →</span>
   </button>)}
  </section>

  <section className="pn-composer">
   <div className="pn-section-title"><h3>Traité sur mesure</h3><small>Combinez une clause principale et des indemnités.</small></div>
   <div className="pn-clauses" role="radiogroup" aria-label="Clause principale">
    {clauses.map(c=><button key={c.id} role="radio" aria-checked={terms===c.id} onClick={()=>chooseClause(c.id)}><strong>{c.label}</strong><small>{c.hint}</small></button>)}
   </div>

   {(terms==='ceasefire'||terms==='annex')&&<div className="pn-territory">
    <PeaceMap country={target} selectable={targetRegions.map(r=>r.id)} claims={terms==='annex'?validClaims:[]} occupied={occupied} onToggle={id=>toggle(id,'annex')}/>
    <aside className="pn-list">
     <div className="pn-list-head"><strong>{terms==='annex'?`${validClaims.length} province(s) demandée(s)`:'Provinces adverses'}</strong>
      <div className="pn-list-actions"><button disabled={!occupied.length} onClick={()=>{setTerms('annex');setClaims(occupied);}}>Occupées</button><button onClick={()=>{setTerms('annex');setClaims(targetRegions.map(r=>r.id));}}>Tout</button>{terms==='annex'&&<button onClick={()=>{setClaims([]);setTerms('ceasefire');}}>Vider</button>}</div></div>
     <input type="search" aria-label="Filtrer les provinces" placeholder="Rechercher…" value={query} onChange={ev=>setQuery(ev.target.value)}/>
     <ul>{targetRegions.filter(r=>r.name.toLocaleLowerCase().includes(query.toLocaleLowerCase())).map(r=>{const on=terms==='annex'&&validClaims.includes(r.id);return <li key={r.id}><button aria-pressed={on} onClick={()=>toggle(r.id,'annex')}><span>{r.name}</span>{occupied.includes(r.id)&&<em>occupée</em>}</button></li>;})}</ul>
     {!capitulated&&<small className="pn-note">Sans capitulation, seules les provinces occupées peuvent être obtenues.</small>}
    </aside>
   </div>}
   {terms==='cede'&&<div className="pn-territory">
    <PeaceMap country={code} selectable={ownRegions.map(r=>r.id)} claims={validClaims} occupied={[]} onToggle={id=>toggle(id,'cede')}/>
    <aside className="pn-list">
     <div className="pn-list-head"><strong>{validClaims.length} province(s) cédée(s)</strong><div className="pn-list-actions">{validClaims.length>0&&<button onClick={()=>setClaims([])}>Vider</button>}</div></div>
     <input type="search" aria-label="Filtrer vos provinces" placeholder="Rechercher…" value={query} onChange={ev=>setQuery(ev.target.value)}/>
     <ul>{ownRegions.filter(r=>r.name.toLocaleLowerCase().includes(query.toLocaleLowerCase())).map(r=>{const on=validClaims.includes(r.id);return <li key={r.id}><button aria-pressed={on} onClick={()=>toggle(r.id,'cede')}><span>{r.name}</span></button></li>;})}</ul>
     <small className="pn-note">Transfert définitif à {title(target)} si la paix est signée.</small>
    </aside>
   </div>}
   {terms==='vassal'&&<p className="pn-clause-text">{title(target)} reste un État distinct et verse chaque année 2 % de son PIB à {title(code)}.</p>}
   {terms==='demilitarize'&&<p className="pn-clause-text">{title(target)} démobilise la moitié de ses forces et ne peut ni acheter ni produire de missiles offensifs pendant deux ans.</p>}

   <div className="pn-indemnity">
    <div className="pn-indemnity-head"><strong>Indemnités de guerre</strong><span>{indemnityPosition===0||indemnity<=0?'Aucune':indemnityPosition<0?`${title(code)} verse ${money(indemnity,currency)}`:`${title(target)} verse ${money(indemnity,currency)}`}</span>{indemnityPosition!==0&&<button onClick={()=>setIndemnityPosition(0)}>Remettre à zéro</button>}</div>
    <div className="pn-slider" style={sliderStyle}><input type="range" min={-100} max={100} step={1} value={indemnityPosition} aria-label="Indemnité de guerre : à gauche vous payez, à droite l’adversaire paie" aria-valuetext={indemnityPosition===0?'Aucune indemnité':`${indemnityPosition<0?title(code):title(target)} verse ${money(indemnity,currency)}`} onChange={ev=>{const v=Number(ev.target.value);setIndemnityPosition(Math.abs(v)<3?0:v);}}/></div>
    <div className="pn-indemnity-scale"><span>Nous payons · max 50 % de notre PIB</span><span>Ils paient · max 10 % de leur PIB</span></div>
   </div>

   <footer className="pn-submit">
    <div className="pn-recap"><small>Votre proposition</small><strong>{summary}</strong><span className={`pn-chip ${forecast.tone}`}>{forecast.text}</span></div>
    <button className="pn-send" disabled={cannotSend} onClick={()=>send(terms,validClaims,treatyAmount)}>{pending?'Réponse en attente':sending?'Envoi…':'Envoyer la proposition'}</button>
   </footer>
  </section>

  <section className="pn-surrender">
   {!confirmSurrender?<button className="pn-link-danger" disabled={locked} onClick={()=>setConfirmSurrender(true)}>Abandonner le conflit…</button>
   :<div className="pn-surrender-confirm"><p><strong>Signer la reddition ?</strong> Indemnité de 3 % de votre PIB, aucun territoire obtenu. Effet immédiat.</p><div><button onClick={()=>setConfirmSurrender(false)}>Annuler</button><button className="pn-danger" disabled={locked} onClick={()=>{setConfirmSurrender(false);void run({kind:'surrender',target},'Reddition signée, sans annexion.');}}>Signer la reddition</button></div></div>}
  </section>
 </div>;
}
