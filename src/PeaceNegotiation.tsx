import {useEffect,useState} from 'react';
import type {GameSnapshot} from './useGame';
import type {Act,RegionOption} from './nation';
import {termsLabels,type OperationDecision} from './operations';
import {money} from './economy';
import {countryFlag} from './countryFlag';
import type {FeatureCollection,Polygon,MultiPolygon} from 'geojson';

function PeaceMap({target,claims,occupied,onToggle}:{target:string;claims:number[];occupied:number[];onToggle:(id:number)=>void}) {
 const [geo,setGeo]=useState<FeatureCollection|null>(null);
 useEffect(()=>{let live=true;fetch('/data/regions.geojson').then(r=>r.json()).then(data=>{if(live)setGeo(data);}).catch(()=>{});return()=>{live=false;};},[]);
 const features=(geo?.features||[]).filter(f=>f.properties?.adm0_a3===target&&(f.geometry?.type==='Polygon'||f.geometry?.type==='MultiPolygon'));
 const polygons=(g:Polygon|MultiPolygon)=>g.type==='Polygon'?[g.coordinates]:g.coordinates;
 const points=features.flatMap(f=>polygons(f.geometry as Polygon|MultiPolygon).flatMap(p=>p[0]));
 if(!points.length)return <p>Carte des provinces indisponible.</p>;
 const {minX,maxX,minY,maxY}=points.reduce((b,p)=>({minX:Math.min(b.minX,p[0]),maxX:Math.max(b.maxX,p[0]),minY:Math.min(b.minY,p[1]),maxY:Math.max(b.maxY,p[1])}),{minX:Infinity,maxX:-Infinity,minY:Infinity,maxY:-Infinity});
 const scale=Math.min(460/Math.max(.1,maxX-minX),250/Math.max(.1,maxY-minY));
 const path=(g:Polygon|MultiPolygon)=>polygons(g).flatMap(p=>p.map(r=>r.map((v,i)=>`${i?'L':'M'}${(v[0]-minX)*scale+10},${(maxY-v[1])*scale+10}`).join(' ')+'Z')).join(' ');
 return <div className="peace-map"><div className="peace-map-heading"><b>Territoires de {target}</b><small>Cliquez sur une province pour la sélectionner</small></div><svg viewBox={`0 0 ${(maxX-minX)*scale+20} ${(maxY-minY)*scale+20}`} role="img" aria-label={`Carte des provinces de ${target}`}>
 {features.map(f=>{const id=Number(f.properties?.id);return <path key={id} d={path(f.geometry as Polygon|MultiPolygon)} className={`peace-region ${claims.includes(id)?'claimed':occupied.includes(id)?'occupied':'other'}`} fillRule="evenodd" onClick={()=>onToggle(id)}><title>{f.properties?.name_fr||f.properties?.name}{claims.includes(id)?' · sélectionnée':occupied.includes(id)?' · occupée':''}</title></path>;})}</svg><div className="peace-map-legend"><span><i className="peace-region-key claimed"/>Sélectionnée</span><span><i className="peace-region-key occupied"/>Occupée</span><span><i className="peace-region-key other"/>Autre</span></div></div>;
}

export function PeaceNegotiation({game,regions,busy,act,initialTarget}:{game:GameSnapshot;regions:RegionOption[];busy:boolean;act:Act;initialTarget?:string}) {
 const n=game.nation!,o=n.operations!,e=game.economy!,code=game.country!.code;
 const wars=o.campaigns.filter(c=>c.active&&(c.a===code||c.b===code));
 const opponents=[...new Set(wars.map(c=>c.a===code?c.b:c.a))];
 const [selected,setSelected]=useState(initialTarget||''),[terms,setTerms]=useState('annex'),[claims,setClaims]=useState<number[]>([]),[indemnityPosition,setIndemnityPosition]=useState(0),[query,setQuery]=useState(''),[sending,setSending]=useState(false),[notice,setNotice]=useState('');
 const target=opponents.includes(selected)?selected:opponents[0]||'';
 useEffect(()=>{setClaims([]);setQuery('');},[target]);
 const targetWars=wars.filter(c=>c.a===target||c.b===target);
 const targetRegions=regions.filter(r=>{const control=n.controls.find(c=>c.region_id===r.id);return (control?.owner||r.country)===target||!!control&&control.occupied&&control.owner===code&&control.original===target&&targetWars.some(c=>c.occupied.includes(r.id));});
 const ownRegions=regions.filter(r=>{const control=n.controls.find(c=>c.region_id===r.id);return (control?(control.occupied?control.original:control.owner):r.country)===code;});
 const occupied=targetRegions.filter(r=>n.controls.some(c=>c.region_id===r.id&&c.occupied&&c.owner===code)).map(r=>r.id);
 const validClaims=claims.filter(id=>(terms==='cede'?ownRegions:targetRegions).some(r=>r.id===id));
 const pending=o.treaties.some(t=>t.proposer===code&&t.status==='pending'&&(t.a===target||t.b===target));
 const capitulated=targetWars.some(c=>c.capitulated===target);
 const campaign=targetWars[0],score=campaign?(campaign.a===code?campaign.score:-campaign.score):0;
 const allOccupied=validClaims.length>0&&validClaims.every(id=>occupied.includes(id));
 const baseForecast=terms==='cede'?(validClaims.length?(indemnityPosition>0?'Dépend de l’épuisement et des finances adverses':'Acceptation prévue'):'Choisissez une province'):terms==='annex'?(capitulated?'Acceptation prévue':!allOccupied?'Refus prévu : provinces non occupées':score>=40?'Acceptation prévue':score<20?'Refus prévu : score insuffisant':'Dépend de l’épuisement adverse'):terms==='vassal'?(capitulated||score>=75?'Acceptation prévue':'Refus prévu : score insuffisant'):terms==='demilitarize'?(capitulated||score>=55?'Acceptation prévue':'Refus prévu : score insuffisant'):terms==='ceasefire'?(indemnityPosition>0?'Dépend de l’épuisement et des finances adverses':capitulated||score>=-20?'Acceptation prévue':'Dépend de l’épuisement adverse'):'Dépend de l’épuisement et des finances adverses';
 const forecast=indemnityPosition>0&&!baseForecast.startsWith('Refus')&&!baseForecast.startsWith('Choisissez')?'Dépend de l’épuisement et des finances adverses':baseForecast;
 const opponent=n.relations.find(r=>r.code===target);
 const opponentGdp=opponent?.gdp??0;
 const opponentCurrency=opponent?.currency??e.profile.currency;
 const opponentGdpInPlayerCurrency=opponentCurrency===e.profile.currency?opponentGdp:opponentCurrency==='EUR'?opponentGdp*1.1:opponentGdp/1.1;
 const indemnityMax=(indemnityPosition<0?e.gdp:opponentGdpInPlayerCurrency)*0.5;
 const indemnity=Math.floor(indemnityMax*Math.abs(indemnityPosition))/100;
 // The sign reverses the historical payer for cessions, preserving old saved treaties.
 const treatyAmount=indemnityPosition===0?0:indemnity*(terms==='cede'?(indemnityPosition<0?1:-1):(indemnityPosition<0?-1:1));
 const locked=busy||sending;
 const title=(country:string)=>country===code?game.country!.name:n.relations.find(r=>r.code===country)?.name||country;
 async function run(decision:OperationDecision,message:string){setSending(true);setNotice('');try{const result=await act({action:'operations',decision});if(result)setNotice(message);}finally{setSending(false);}}
 return <div className="peace-workspace">
  {notice&&<p className="nation-notice" role="status">{notice}</p>}
  {target?<section className="operation-form peace-negotiator"><div className="peace-header"><div><small>CONFÉRENCE DE PAIX</small><h3>{title(code)} <span> / </span> {title(target)}</h3></div><select aria-label="Pays adverse" value={target} onChange={ev=>setSelected(ev.target.value)}>{opponents.map(c=><option key={c} value={c}>{title(c)}</option>)}</select></div>
   <div className="peace-overview"><div><small>RAPPORT DE GUERRE</small><strong>{score>0?'+':''}{score.toFixed(0)} / 100</strong><progress max={100} value={Math.max(0,Math.min(100,(score+100)/2))}/><small>Défavorable ←　→ Favorable</small></div><div><small>RÉPONSE ESTIMÉE</small><strong>{forecast}</strong><progress aria-label="Indication qualitative de la réponse" max={2} value={forecast.startsWith('Acceptation')?2:forecast.startsWith('Refus')?0:1}/><small>Indication qualitative, pas une probabilité. Réponse après 24 h de jeu.</small></div></div>
   <div className="peace-terms">{Object.entries(termsLabels).filter(([id])=>id!=='reparations').map(([id,label])=><button key={id} aria-pressed={terms===id} onClick={()=>setTerms(id)}>{label}</button>)}</div>
   {capitulated&&<strong>L’adversaire demande sa reddition : vous pouvez négocier l’ensemble de ses provinces. Les combats continuent jusqu’à la signature.</strong>}
   {terms==='annex'&&<><div className="tactical-buttons"><button disabled={locked} onClick={()=>setClaims(targetRegions.map(r=>r.id))}>Annexer tout ({targetRegions.length})</button><button disabled={locked||!occupied.length} onClick={()=>setClaims(occupied)}>Provinces occupées ({occupied.length})</button><button onClick={()=>setClaims([])}>Effacer la sélection</button></div><div className="peace-territories"><PeaceMap target={target} claims={validClaims} occupied={occupied} onToggle={id=>{if(targetRegions.some(r=>r.id===id))setClaims(ids=>ids.includes(id)?ids.filter(v=>v!==id):[...ids,id]);}}/><div><strong>{validClaims.length} province(s) demandée(s)</strong><input aria-label="Filtrer les provinces" placeholder="Rechercher une province…" value={query} onChange={ev=>setQuery(ev.target.value)}/><div className="territory-claims">{targetRegions.filter(r=>r.name.toLocaleLowerCase().includes(query.toLocaleLowerCase())).map(r=><label key={r.id}><input type="checkbox" checked={validClaims.includes(r.id)} onChange={ev=>setClaims(ids=>ev.target.checked?[...new Set([...ids,r.id])]:ids.filter(id=>id!==r.id))}/>{r.name}{occupied.includes(r.id)?' · occupée':''}</label>)}</div></div></div><small>Sans capitulation, seules les provinces occupées peuvent être concédées, avec un rapport de forces favorable.</small></>}
   {terms==='ceasefire'&&<strong>Aucune annexion : tous les territoires occupés seront rendus.</strong>}
   {terms==='cede'&&<><p>Les provinces sélectionnées seront transférées définitivement à {title(target)} si la paix est signée.</p><div className="peace-territories"><PeaceMap target={code} claims={validClaims} occupied={[]} onToggle={id=>{if(ownRegions.some(r=>r.id===id))setClaims(ids=>ids.includes(id)?ids.filter(v=>v!==id):[...ids,id]);}}/><div><strong>{validClaims.length} province(s) proposées</strong><input aria-label="Filtrer vos provinces" placeholder="Rechercher une province…" value={query} onChange={ev=>setQuery(ev.target.value)}/><div className="territory-claims">{ownRegions.filter(r=>r.name.toLocaleLowerCase().includes(query.toLocaleLowerCase())).map(r=><label key={r.id}><input type="checkbox" checked={validClaims.includes(r.id)} onChange={ev=>setClaims(ids=>ev.target.checked?[...new Set([...ids,r.id])]:ids.filter(id=>id!==r.id))}/>{r.name}</label>)}</div></div></div><button onClick={()=>setClaims([])}>Effacer la sélection</button></>}
   {terms==='demilitarize'&&<p>L’adversaire démobilise la moitié de ses forces et ne peut ni acheter ni produire de missiles offensifs pendant deux ans.</p>}{terms==='vassal'&&<p>Le pays reste distinct et verse chaque année 2 % de son PIB à votre État.</p>}
   <div className="peace-indemnity"><div className="peace-indemnity-title"><strong>Indemnités de guerre</strong><span>{indemnityPosition===0?'Aucune indemnité':indemnityPosition<0?`${title(code)} verse ${money(indemnity,e.profile.currency)} à ${title(target)}`:`${title(target)} verse ${money(indemnity,e.profile.currency)} à ${title(code)}`}</span></div><div className="peace-indemnity-sides"><span>{countryFlag(code)} {title(code)} verse</span><span>{countryFlag(target)} {title(target)} verse</span></div><input aria-label="Indemnité de guerre : à gauche vous payez, à droite l’adversaire paie" aria-valuetext={indemnityPosition===0?'Aucune indemnité':`${indemnityPosition<0?title(code):title(target)} verse ${money(indemnity,e.profile.currency)}`} type="range" min={-100} max={100} step={1} value={indemnityPosition} onChange={ev=>setIndemnityPosition(Number(ev.target.value))}/><div className="peace-indemnity-scale"><span>50 % de votre PIB</span><span>0</span><span>50 % de son PIB</span></div></div>
   <button disabled={locked||pending||indemnityPosition!==0&&indemnity<=0||['annex','cede'].includes(terms)&&!validClaims.length} onClick={()=>void run({kind:'peace',target,terms:terms==='ceasefire'&&indemnityPosition>0?'reparations':terms,region_ids:['annex','cede'].includes(terms)?validClaims:[],amount:treatyAmount},'Conditions transmises : réponse après 24 heures de jeu, puis application si elles sont acceptées.')}>{pending?'Réponse en attente':terms==='annex'?`Demander l’annexion de ${validClaims.length} province(s)`:terms==='cede'?`Proposer la cession de ${validClaims.length} province(s)`:'Envoyer ces conditions'}</button>
   <details><summary>Abandonner le conflit</summary><p>Votre reddition impose une indemnité de 3 % du PIB et ne vous accorde aucun territoire.</p><button className="danger" disabled={locked} onClick={()=>void run({kind:'surrender',target},'Reddition signée, sans annexion.')}>Signer notre reddition</button></details>
  </section>:<p>Aucun conflit actif à négocier. Les annexions prévues par les traités acceptés restent visibles sur la carte.</p>}
 </div>;
}




