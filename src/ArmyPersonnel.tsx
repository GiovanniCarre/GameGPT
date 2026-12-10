import {useState} from 'react';
import {PolicySlider} from './PolicySlider';
import type {GameSnapshot} from './useGame';
import type {Act} from './nation';
import {decimal,money} from './economy';
import {troopCount} from './operations';

export function ArmyPersonnel({game,busy,act,onMap}:{game:GameSnapshot;busy:boolean;act:Act;onMap:()=>void}){
 const n=game.nation!,e=game.economy!,o=n.operations!,code=game.country!.code;
 const groups=o.groups.filter(g=>g.country===code&&g.status!=='destroyed');
 const total=groups.reduce((sum,g)=>sum+g.personnel,0),training=groups.filter(g=>g.ready_hour>game.elapsed_hours).reduce((sum,g)=>sum+g.personnel,0);
 const cap=Math.max(0,Math.floor(n.demography.population*.10-(n.military?.reserves||0)));
 const maximum=o.personnel_bounds?.max??cap;
 const minimum=o.personnel_bounds?.min??Math.min(maximum,5000);
 const [draft,setDraft]=useState(0),[dirty,setDirty]=useState(false),[sending,setSending]=useState(false),[notice,setNotice]=useState('');
 const proposed=Math.round(Math.max(minimum,Math.min(maximum,dirty?draft:total))),delta=proposed-total;
 const locked=busy||sending;
 async function apply(){setSending(true);setNotice('');try{if(await act({action:'operations',decision:{kind:'set_personnel',personnel:proposed}})){setDirty(false);setNotice(delta>0?'Recrutement financé : formation pendant 30 jours.':'Démobilisation appliquée.');}}finally{setSending(false);}}
 async function resume(){setSending(true);setNotice('');try{if(await act({action:'operations',decision:{kind:'resume_offensives'}}))setNotice('Les commandants reprendront leurs offensives à la prochaine heure de jeu.');}finally{setSending(false);}}
 return <article className="operation-form army-personnel"><div className="army-total"><strong>{troopCount(total-training)} opérationnels</strong><span>{troopCount(training)} en formation · {decimal(total/n.demography.population*100,2)} % des habitants</span></div>
  <PolicySlider label="Effectif total de l’armée" value={proposed} min={minimum} max={maximum} step={100} unit="militaires" disabled={locked||minimum===maximum} change={value=>{setDraft(Math.round(value));setDirty(true);}}/>
  <small>Minimum 5 000 militaires, jusqu’à 10 % de la population disponible. Les réserves et les restrictions des traités peuvent réduire ces limites.</small>
  {dirty&&<span>{delta>0?`Recruter ${decimal(delta,0)} soldats · ${money(Math.ceil(delta)*.025,e.profile.currency)} · formation par vagues dès 30 jours`:`Démobiliser ${decimal(-delta,0)} militaires`}</span>}
  <div className="tactical-buttons"><button disabled={locked||!dirty||Math.abs(delta)<1} onClick={()=>void apply()}>Appliquer l’effectif</button><button onClick={onMap}>Commander sur la carte</button>{o.campaigns.some(c=>c.active&&(c.a===code||c.b===code))&&<button disabled={locked} onClick={()=>void resume()}>Relancer les offensives automatiques</button>}</div>
  {notice&&<small role="status">{notice}</small>}
 </article>;
}
