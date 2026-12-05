import {useEffect,useRef,useState} from 'react';
import {X,CalendarDays} from 'lucide-react';
import {CharacterPortrait} from './CharacterPortrait';
import {countryFlag} from './countryFlag';
import {hourDate,money} from './economy';
import {PolicySlider} from './PolicySlider';
import {statusLabel,type Act,type NationAction,type RegionOption} from './nation';
import type {GameSnapshot} from './useGame';
import type {AppointmentTarget} from './DiplomacyPanel';
import type {TimeControl} from './GameTimeActions';
export type AppointmentView={id?:number;target?:AppointmentTarget};
const subjects=[['listen','Écouter ses priorités'],['trade','Proposer un accord commercial'],['security','Proposer un pacte de défense'],['climate','Coopérer sur l’énergie'],['migration','Parler des migrations'],['support','Négocier un soutien parlementaire']] as const;
export function AppointmentDialog({game,view,regions,busy,act,control,error,close}:{game:GameSnapshot;view:AppointmentView;regions:RegionOption[];busy:boolean;act:Act;control:TimeControl;error:string;close:()=>void}){
  const n=game.nation!;
  const [id,setId]=useState<number|null>(()=>view.id??n.meetings.find(m=>m.target===view.target?.code&&['requested','accepted','postponed','ready','in_progress'].includes(m.status))?.id??null);
  const [kind,setKind]=useState<'country'|'party'>('country');
  const [selected,setSelected]=useState(view.target?.code||n.relations[0]?.code||'');
  const [subject,setSubject]=useState('Relations bilatérales et coopération'),[delay,setDelay]=useState(72);
  const [leader,setLeader]=useState(view.target?.leader||''),[notice,setNotice]=useState('');
  const [territoryOpen,setTerritoryOpen]=useState(false),[territoryKind,setTerritoryKind]=useState<'buy'|'sell'>('buy'),[territoryId,setTerritoryId]=useState(0),[territoryAmount,setTerritoryAmount]=useState(Math.max(.1,game.economy!.gdp*.025/(1+n.controls.length)));
  const meeting=n.meetings.find(m=>m.id===id),target=meeting?.target||selected,targetKind=meeting?.kind||kind;
  const party=n.parties.find(p=>p.id===target),country=n.relations.find(r=>r.code===target);
  const name=targetKind==='party'?party?.name:country?.name;
  const nationality=targetKind==='party'?game.country?.name:country?.name;
  const nationalityCode=targetKind==='party'?game.country?.code:target;
  const person=targetKind==='party'?party?.leader:leader||'Chef de l’État';
  const lines=meeting?.dialogue||[];
  const territoryChoices=regions.filter(r=>(n.controls.find(c=>c.region_id===r.id)?.owner||r.country)===(territoryKind==='buy'?target:game.country?.code)&&!n.controls.some(c=>c.region_id===r.id&&c.occupied));
  const territory=territoryChoices.find(r=>r.id===territoryId)||territoryChoices[0];
  const history=useRef<HTMLDivElement>(null);
  const dialog=useRef<HTMLElement>(null),closeButton=useRef<HTMLButtonElement>(null);
  useEffect(()=>{
    const previous=document.activeElement as HTMLElement|null;closeButton.current?.focus();
    const key=(e:KeyboardEvent)=>{
      if(e.key==='Escape')close();
      if(e.key==='Tab'){
        const elements=Array.from(dialog.current?.querySelectorAll<HTMLElement>('button:not(:disabled),input:not(:disabled),select:not(:disabled)')||[]);
        const first=elements[0],last=elements[elements.length-1];
        if(e.shiftKey&&document.activeElement===first){e.preventDefault();last?.focus();}
        else if(!e.shiftKey&&document.activeElement===last){e.preventDefault();first?.focus();}
      }
    };
    window.addEventListener('keydown',key);return()=>{window.removeEventListener('keydown',key);if(previous?.isConnected)previous.focus();};
  },[close]);
  useEffect(()=>{history.current?.scrollTo({top:history.current.scrollHeight,behavior:'smooth'});},[lines.length]);
  useEffect(()=>{
    if(targetKind==='party')return;
    const abort=new AbortController();setLeader(view.target&&view.target.code===target?view.target.leader:'');
    void fetch(`/api/countries/${encodeURIComponent(target)}`,{signal:abort.signal,cache:'no-store'}).then(async r=>{if(!r.ok)throw Error('Fiche dirigeant indisponible.');return r.json();}).then(report=>{if(!abort.signal.aborted)setLeader(report.leader.name);}).catch(()=>{});
    return()=>abort.abort();
  },[target,targetKind,game.engine_id,view.target]);
  async function run(action:NationAction){setNotice('');const result=await act(action);if(!result)setNotice('La décision n’a pas pu être enregistrée.');return result;}
  async function request(){
    const result=await run({action:'meeting',target:selected,kind,subject,delay});
    const created=result?.nation?.meetings.slice().reverse().find(m=>m.target===selected&&m.kind===kind&&m.status==='requested');if(created)setId(created.id);
  }
  async function begin(){if(game.running&&!await control('pause'))return;await run({action:'meeting_decision',id:meeting!.id,choice:'begin'});}
  const finished=meeting&&['completed','refused','cancelled'].includes(meeting.status);
  return <div className="appointment-shade" onMouseDown={e=>{if(e.target===e.currentTarget)close();}}><section ref={dialog} className="appointment-dialog" role="dialog" aria-modal="true" aria-label="Rendez-vous présidentiel"><button ref={closeButton} className="advisor-close" aria-label="Fermer" onClick={close}><X size={18}/></button>
    <div className="advisor-identity"><CharacterPortrait name={person||''} size={70}/><div><strong>{person}</strong><span>{targetKind==='party'?'Chef de groupe parlementaire':'Chef de l’État'} · {name}</span><small>{countryFlag(nationalityCode||'')} Nationalité : {nationality}</small></div></div>
    {(notice||error)&&<p className="appointment-error" role="alert">{error||notice}</p>}
    {!meeting?<div className="appointment-form"><h2><CalendarDays size={19}/>Préparer un entretien</h2><label>Interlocuteur<select value={kind} disabled={busy} onChange={e=>{const next=e.target.value as 'party'|'country';setKind(next);setSelected(next==='party'?n.parties[0]?.id||'':n.relations[0]?.code||'');}}><option value="country">Dirigeant étranger</option><option value="party">Groupe parlementaire</option></select></label><label>{kind==='country'?'Pays':'Parti'}<select value={selected} disabled={busy} onChange={e=>setSelected(e.target.value)}>{(kind==='country'?n.relations.map(r=>({id:r.code,name:r.name})):n.parties).map(p=><option key={p.id} value={p.id}>{p.name}</option>)}</select></label><label>Objet<input value={subject} maxLength={160} onChange={e=>setSubject(e.target.value)}/></label><label>Échéance<select value={delay} onChange={e=>setDelay(Number(e.target.value))}>{[24,72,168,336].map(h=><option value={h} key={h}>Dans {h/24} jours · {hourDate(game.elapsed_hours+h)} UTC</option>)}</select></label><button disabled={busy||!selected||!subject.trim()} onClick={()=>void request()}>Demander le rendez-vous</button><p>La réponse arrivera dans 12 heures. À l’heure convenue, une notification vous invitera à recevoir votre interlocuteur.</p></div>:<>
      <div className="appointment-status"><strong>{statusLabel[meeting.status]||meeting.status}</strong><span>{meeting.subject}</span><small>{hourDate(meeting.hour)} UTC{meeting.status==='requested'?` · réponse ${hourDate(meeting.response_hour)} UTC`:''}</small></div>
      {meeting.status==='ready'&&<div className="appointment-welcome"><p>Votre interlocuteur vous attend. Recevez-le pour écouter ses priorités et choisir vos réponses.</p><button disabled={busy} onClick={()=>void begin()}>Recevoir {person}</button><small>Le temps sera mis en pause pendant l’entretien.</small></div>}
      {!!lines.length&&<div className="appointment-history" ref={history} aria-live="polite">{lines.map((line,i)=><article className={line.speaker===game.leader?.name?'player':'guest'} key={i}><strong>{line.speaker}</strong><p>{line.text}</p></article>)}</div>}
      {meeting.status==='in_progress'&&<div className="appointment-replies"><small>Choisissez votre réponse · jusqu’à trois sujets par entretien</small>{subjects.filter(([choice])=>targetKind==='party'?['listen','support','climate'].includes(choice):choice!=='support').map(([choice,label])=><button disabled={busy||(meeting.discussed||[]).includes(choice)||(meeting.discussed?.length||0)>=3} key={choice} onClick={()=>void run({action:'meeting_decision',id:meeting.id,choice})}>{label}{meeting.discussed?.includes(choice)?' ✓':''}</button>)}{targetKind==='country'&&<><button disabled={busy||(meeting.discussed||[]).includes('territory')||(meeting.discussed?.length||0)>=3} onClick={()=>setTerritoryOpen(v=>!v)}>Proposer une cession régionale{meeting.discussed?.includes('territory')?' ✓':''}</button>{territoryOpen&&!meeting.discussed?.includes('territory')&&<div className="appointment-territory"><label>Proposition<select value={territoryKind} disabled={busy} onChange={e=>{setTerritoryKind(e.target.value as 'buy'|'sell');setTerritoryId(0);}}><option value="buy">Demander la cession d’une région de ce pays</option><option value="sell">Proposer la cession d’une de nos régions</option></select></label><label>Région<select value={territory?.id??''} disabled={busy} onChange={e=>setTerritoryId(Number(e.target.value))}>{territoryChoices.map(r=><option key={r.id} value={r.id}>{r.name}</option>)}</select></label><PolicySlider label={territoryKind==='buy'?'Somme proposée à votre interlocuteur':'Somme demandée pour la cession'} value={territoryAmount} min={.1} max={Math.max(.1,game.economy!.gdp*.1)} step={.1} unit={`millions ${game.economy!.profile.currency}`} disabled={busy} change={setTerritoryAmount}/><small>Prix indicatif du scénario : {money(game.economy!.gdp*.025/(1+n.controls.length),game.economy!.profile.currency)}. Réponse dans 72 heures ; le gouvernement peut refuser. La proposition compte parmi les trois sujets de l’entretien.</small><button disabled={busy||!territory||(meeting.discussed?.length||0)>=3} onClick={async()=>{if(territory&&await run({action:'meeting_territory',id:meeting.id,region_id:territory.id,kind:territoryKind,amount:territoryAmount}))setTerritoryOpen(false);}}>Présenter la proposition à {person}</button></div>}</>}<button className="appointment-finish" disabled={busy} onClick={()=>void run({action:'meeting_decision',id:meeting.id,choice:'finish'})}>Conclure l’entretien</button></div>}
      {!finished&&meeting.status!=='in_progress'&&<div className="appointment-schedule"><label>Nouvelle échéance<select value={delay} onChange={e=>setDelay(Number(e.target.value))}>{[24,72,168,336].map(h=><option key={h} value={h}>Dans {h/24} jours</option>)}</select></label><button disabled={busy} onClick={()=>void run({action:'meeting_decision',id:meeting.id,choice:'reschedule',delay})}>Reprogrammer</button><button disabled={busy} onClick={()=>void run({action:'meeting_decision',id:meeting.id,choice:'cancel'})}>Annuler</button></div>}
      {finished&&<button className="appointment-finish" disabled={busy} onClick={()=>{setSelected(meeting.target);setKind(meeting.kind as 'country'|'party');setId(null);}}>Préparer un nouvel entretien</button>}
    </>}
    
  </section></div>;
}
