import type {GameSnapshot} from './useGame';
import type {Act} from './nation';
import {FlagImage} from './NationSheet';
import './war-allies.css';

/** Effectifs compacts : 203K, 1,2M. */
const soldiers=(value:number)=>value>=1e6?`${(value/1e6).toFixed(1).replace('.',',').replace(',0','')}M`:value>=1000?`${Math.round(value/1000)}K`:String(Math.floor(value));

/** Alliés actifs d'un pays, selon les pactes du joueur et ceux du monde. */
export function warAllies(game:GameSnapshot,code:string,exclude:string[]=[]){
 const nation=game.nation,player=game.country?.code,found=new Set<string>();
 if(code===player) nation?.relations.filter(r=>r.alliance&&!r.sanctions).forEach(r=>found.add(r.code));
 else {
  const relation=nation?.relations.find(r=>r.code===code);
  if(player&&relation?.alliance&&!relation.sanctions) found.add(player);
  nation?.world?.pairs.filter(p=>p.alliance&&!p.sanctions&&(p.a===code||p.b===code)).forEach(p=>found.add(p.a===code?p.b:p.a));
 }
 exclude.forEach(c=>found.delete(c));
 return [...found];
}

type Row={code:string;name:string;personnel:number;tag?:string;ally?:boolean};

export function WarAllies({game,actor,target,called,onCall}:{game:GameSnapshot;actor:{code:string;name:string};target:{code:string;name:string};called?:string[];onCall?:(codes:string[])=>void}){
 const nation=game.nation,player=game.country?.code;
 const name=(code:string)=>code===player?game.country!.name:nation?.relations.find(r=>r.code===code)?.name||code;
 const personnel=(code:string)=>nation?.operations?.groups.filter(g=>g.country===code&&g.status!=='destroyed').reduce((s,g)=>s+g.personnel,0)||0;
 const pick=onCall&&actor.code===player,selected=new Set(called||[]);
 const ourAllies=warAllies(game,actor.code,[target.code]).map(code=>({code,name:name(code),personnel:personnel(code),ally:true}) as Row).sort((a,b)=>b.personnel-a.personnel);
 const theirAllies=warAllies(game,target.code,[actor.code]).map(code=>({code,name:name(code),personnel:personnel(code)}) as Row).sort((a,b)=>b.personnel-a.personnel);
 const ours:Row[]=[{code:actor.code,name:actor.name,personnel:personnel(actor.code),tag:actor.code===player?'vous':'agresseur'},...ourAllies];
 const theirs:Row[]=[{code:target.code,name:target.name,personnel:personnel(target.code),tag:target.code===player?'vous':'cible'},...theirAllies];
 // Sans appel possible (guerre étrangère), on suppose que tous les alliés suivent.
 const engaged=(r:Row)=>!r.ally||!pick||selected.has(r.code);
 const ourTotal=ours.filter(engaged).reduce((s,r)=>s+r.personnel,0),theirTotal=theirs.reduce((s,r)=>s+r.personnel,0);
 const ourPct=ourTotal+theirTotal>0?Math.round(ourTotal/(ourTotal+theirTotal)*100):50;
 const verdict=ourPct>=60?['Avantage net','good']:ourPct>=50?['Léger avantage','good']:ourPct>=42?['Incertain','mid']:['Défavorable','bad'];
 const max=Math.max(1,...ours.map(r=>r.personnel),...theirs.map(r=>r.personnel));
 const toggle=(code:string)=>onCall?.(selected.has(code)?[...selected].filter(c=>c!==code):[...selected,code]);
 const allCalled=ourAllies.length>0&&ourAllies.every(r=>selected.has(r.code));
 const row=(r:Row,side:'us'|'them')=>{const on=r.ally&&pick&&selected.has(r.code);return <div className={`war-ally-row ${side} ${r.tag?'lead':''} ${on?'called':''}`} key={r.code}>
  <FlagImage code={r.code} width={48}/>
  <div className="war-ally-info"><div><strong>{r.name}{r.tag&&<span> · {r.tag}</span>}</strong><b>{soldiers(r.personnel)} soldats</b></div><div className="war-ally-bar" role="img" aria-label={`Force relative ${Math.round(r.personnel/max*100)} %`}><i style={{width:`${Math.max(2,r.personnel/max*100)}%`}}/></div></div>
  {r.ally&&pick&&<button type="button" className={on?'on':''} aria-pressed={on} onClick={()=>toggle(r.code)}>{on?'Appelé':'Appeler'}</button>}
 </div>;};
 return <div className="war-allies">
  <section className="war-balance" aria-label="Rapport de force">
   <h4>Rapport de force</h4>
   <div className="war-balance-pct"><span>{ourPct} %</span><span>{100-ourPct} %</span></div>
   <div className="war-balance-bar" role="img" aria-label={`Rapport de force ${ourPct} % contre ${100-ourPct} %`}><i style={{width:`${ourPct}%`}}/></div>
   <div className="war-balance-stats">
    <div><small>{actor.code===player?'Votre camp':actor.name}</small><strong>{soldiers(ourTotal)} soldats</strong></div>
    <div><small>Alliés disponibles</small><strong>{soldiers(ourAllies.reduce((s,r)=>s+r.personnel,0))} soldats</strong></div>
    <div><small>Camp adverse</small><strong>{soldiers(theirTotal)} soldats</strong></div>
    <div><small>Verdict</small><strong className={verdict[1]}>{verdict[0]}</strong></div>
   </div>
  </section>
  <div className="war-sides">
   <section className="war-side us" aria-label="Camp de l'attaquant">
    <header><div><h4>{actor.code===player?'Votre camp':actor.name}</h4><small>{pick?`${ourAllies.filter(r=>selected.has(r.code)).length} / ${ourAllies.length} alliés appelés`:`${ourAllies.length} alliés`}</small></div>
     {pick&&ourAllies.length>0&&<button type="button" disabled={allCalled} onClick={()=>onCall?.(ourAllies.map(r=>r.code))}>{allCalled?'Tous appelés':'Appeler tous les alliés'}</button>}</header>
    {ours.map(r=>row(r,'us'))}
    {ourAllies.length===0&&<p className="war-empty">Aucun allié</p>}
   </section>
   <section className="war-side them" aria-label="Camp adverse">
    <header><div><h4>Camp adverse</h4><small>{theirAllies.length} alliés</small></div></header>
    {theirs.map(r=>row(r,'them'))}
    {theirAllies.length===0&&<p className="war-empty">Aucun allié</p>}
   </section>
  </div>
 </div>;
}

/** Après une déclaration de guerre, transmet un appel aux armes à chaque allié choisi. */
export async function callWarAllies(act:Act,snapshot:GameSnapshot|null,target:string,allies:string[]){
 const player=snapshot?.country?.code;if(!snapshot||!player||!allies.length)return;
 const campaign=snapshot.nation?.operations?.campaigns.filter(c=>c.active&&((c.a===player&&c.b===target)||(c.b===player&&c.a===target))).sort((a,b)=>b.id-a.id)[0];
 if(!campaign)return;
 for(const ally of allies.filter(a=>a!==target&&a!==player))await act({action:'alliance',decision:{kind:'call',ally,campaign:campaign.id}});
}
