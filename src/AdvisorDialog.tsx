import {WarAllies} from './WarAllies';
import {countryText} from './countryNames';
import {PeaceOutcome} from './PeaceOutcome';
import {TreatyConditions} from './TreatyConditions';
import {useEffect,useState} from 'react';
import {MessageSquare,X,ChevronRight} from 'lucide-react';
import type {GameSnapshot} from './useGame';
import type {Act,Intervention} from './nation';
import type {GameWindow} from './MapDock';
import {countryFlag} from './countryFlag';
import {CharacterPortrait} from './CharacterPortrait';
import {WarReport,liveWarBriefing} from './WarReport';
import {decimal} from './economy';
import type {PeaceResult,Treaty} from './operations';

function ForeignPeace({game,treaty,result}:{game:GameSnapshot;treaty:Treaty;result:PeaceResult}){
 const name=(code:string)=>game.nation?.relations.find(r=>r.code===code)?.name||code;
 const loser=treaty.proposer===treaty.a?treaty.b:treaty.a;
 const share=(treaty.claims||[]).reduce((sum,c)=>sum+c.share,0);
 const territorial=treaty.terms==='annex'?(treaty.claims?.length===treaty.region_ids.length&&treaty.region_ids.length>0?(share>=.999?'Annexion totale':'Annexion partielle'):'Annexion : étendue non enregistrée'):'Aucune annexion';
 const b=result.briefing;
 return <div className="foreign-peace"><div className="foreign-peace-result"><small>RÉSULTAT DU CONFLIT</small><strong>{territorial}</strong><p>{treaty.terms==='annex'?`${name(treaty.proposer)} annexe ${treaty.region_ids.length} province(s) de ${name(loser)}.`:'Les combats prennent fin sans annexion de territoire.'}</p>{treaty.claims?.length?<small>{treaty.claims.map(c=>c.name).join(', ')}</small>:null}</div><div className="foreign-peace-sides">{[treaty.a,treaty.b].map(code=>{const side=b?(code===b.a?'a':'b'):null;const civilians=side&&b?.war_data?.civilian_accounting_version?side==='a'?b.war_data.civilians_a:b.war_data.civilians_b:null;const military=side&&b?(side==='a'?b.losses_a:b.losses_b):null;return <section key={code}><h3>{countryFlag(code)} {name(code)}</h3><div><span>Militaires tués</span><strong>{military==null?'Non enregistré':decimal(military,0)}</strong></div><div><span>Civils tués identifiés</span><strong>{civilians==null?'Non enregistré':decimal(civilians,0)}</strong></div></section>;})}</div>{b&&b.civilians-(b.war_data.civilians_a??0)-(b.war_data.civilians_b??0)>1&&<small>Certains décès civils anciens ne sont pas attribués à un pays.</small>}</div>;
}
export function AdvisorDialog({game,busy,act,open,onMeeting}:{game:GameSnapshot;busy:boolean;act:Act;open:(window:GameWindow)=>void;onMeeting:(id:number)=>void}){
  const inbox=game.nation?.presidency?.inbox||[];
  const army=game.nation?.military;
  const [current,setCurrent]=useState<number|null>(null),[history,setHistory]=useState(false),[hidden,setHidden]=useState<Set<number>>(new Set());
  const pending=inbox.filter(m=>!(m.topic.startsWith('world-war-')&&m.title==='Les combats cessent à l’étranger')&&m.resolved_hour==null&&(history?m.status!=='archived':m.status==='unread'||m.status==='waiting')&&!hidden.has(m.id)).sort((a,b)=>(a.severity==='urgent'?0:1)-(b.severity==='urgent'?0:1)||b.hour-a.hour);
  useEffect(()=>{if(current!==null&&!inbox.some(m=>m.id===current&&m.status!=='archived'&&m.resolved_hour==null))setCurrent(null);},[inbox,current]);
  useEffect(()=>{if(current==null)return;const key=(event:KeyboardEvent)=>{if(event.key==='Escape')setCurrent(null);};window.addEventListener('keydown',key);return()=>window.removeEventListener('keydown',key);},[current]);
  const message=inbox.find(m=>m.id===current&&m.status!=='archived'&&m.resolved_hour==null);
  const report=message?.topic.startsWith('fortnight-war-')?game.nation?.operations?.reports.find(r=>r.id===Number(message.topic.split('-').at(-1))):undefined;
  const campaign=report?.campaign!=null?game.nation?.operations?.campaigns.find(c=>c.id===report.campaign):undefined;
  const treaty=message?.topic.startsWith("operation-peace-")?game.nation?.operations?.treaties.find(t=>t.id===Number(message.topic.slice(16))):undefined;
  const worldEvent=message?.topic.startsWith('world-war-')?game.nation?.world?.decisions.find(e=>e.id===Number(message.topic.slice(10))&&e.kind==='peace'):undefined;
  const declaration=message?.topic.startsWith('world-war-')?game.nation?.world?.decisions.find(e=>e.id===Number(message.topic.slice(10))&&e.kind==='war'&&e.target&&e.actor!==game.country?.code&&e.target!==game.country?.code):undefined;
  const declarationCampaign=declaration?game.nation?.operations?.campaigns.find(c=>c.a===declaration.actor&&c.b===declaration.target&&c.started_hour===declaration.hour):undefined;
  const declarationName=(code:string)=>game.nation?.relations.find(r=>r.code===code)?.name||code;
  const notificationTitle=(m:Intervention)=>{
    const event=m.topic.startsWith('world-war-')?game.nation?.world?.decisions.find(e=>e.id===Number(m.topic.slice(10))&&e.kind==='war'&&e.target):undefined;
    if(!event?.target)return countryText(game,m.title);
    const name=(code:string)=>code===game.country?.code?game.country.name:declarationName(code);
    return `${name(event.actor)} a déclaré la guerre à ${name(event.target)}`;
  };
  const declarationStrength=(side:'a'|'b')=>{const snapshot=side==='a'?declarationCampaign?.war_data?.baseline_a:declarationCampaign?.war_data?.baseline_b;return snapshot?`${decimal(snapshot.personnel,0)} soldats`:'Effectif initial non enregistré';};
  const foreignTreaty=worldEvent?game.nation?.operations?.treaties.find(t=>t.status==='accepted'&&t.proposed_hour===worldEvent.hour&&((t.a===worldEvent.actor&&t.b===worldEvent.target)||(t.b===worldEvent.actor&&t.a===worldEvent.target))):undefined;
  const peaceTreaty=message?.peace_treaty||foreignTreaty||(message?.topic.startsWith("peace-result-")?game.nation?.operations?.treaties.find(t=>t.id===Number(message.topic.slice(13))):undefined);
  const peaceResult=message?.peace_result||peaceTreaty?.result;
  const savedBrief=message?.war_briefing||report?.briefing;
  const warBrief=savedBrief||(campaign?liveWarBriefing(game,campaign):null);
  function openMessage(m:Intervention){
    const meetingId=m.topic.startsWith('meeting-')?Number(m.topic.slice(8)):NaN;
    if(Number.isFinite(meetingId)&&game.nation?.meetings.some(a=>a.id===meetingId)){
      if(m.status==='unread')void act({action:'respond_intervention',id:m.id,choice:'acknowledge'});
      setCurrent(null);onMeeting(meetingId);
    }else setCurrent(m.id);
  }
  async function respond(m:Intervention,choice:'acknowledge'|'followup'|'archive',manage=false){
    if(choice==='archive'){setHidden(ids=>new Set([...ids,m.id]));if(current===m.id)setCurrent(null);}
    const result=await act({action:'respond_intervention',id:m.id,choice});
    if(result){if(choice!=='archive')setCurrent(null);if(manage)open({section:m.section as GameWindow['section'],page:m.page,title:m.title});}
    else if(choice==='archive')setHidden(ids=>{const next=new Set(ids);next.delete(m.id);return next;});
  }
  // Suppression optimiste : la notification disparaît tout de suite, le moteur confirme ensuite.
  async function clearAll(){
    const ids=inbox.filter(m=>m.status!=='archived').map(m=>m.id);
    const before=hidden;
    setHidden(new Set([...hidden,...ids]));setCurrent(null);
    if(!await act({action:'reset_notifications'}))setHidden(before);
  }
  return <><button className="messages-trigger" onClick={()=>setHistory(v=>!v)}><MessageSquare size={17}/>{history?'Messages en attente':'Notifications'} {pending.length>0&&<b>{pending.length}</b>}</button>
    {pending.length>0&&<aside className="notification-stack" aria-label="Notifications des conseillers"><button className="notification-reset" onClick={()=>void clearAll()}>Effacer toutes les notifications</button><small>{history?'Messages reçus':'Cliquer pour ouvrir · clic droit pour supprimer'}</small>{pending.map(m=><button className={`advisor-notification ${m.severity}`} key={m.id} onClick={()=>openMessage(m)} onContextMenu={event=>{event.preventDefault();void respond(m,'archive');}} title="Ouvrir le rapport · clic droit pour le supprimer"><CharacterPortrait name={m.speaker} size={36}/><span><strong>{notificationTitle(m)}</strong><small>{m.speaker}{m.status==='waiting'?' · suivi prévu':''}</small></span></button>)}</aside>}
    {message&&<div className="advisor-detail-shade" onMouseDown={event=>{if(event.target===event.currentTarget)setCurrent(null);}}><section className={`advisor-dialog ${message.severity} ${warBrief||peaceResult?'war-briefing':treaty?'treaty-briefing':''}`} role="dialog" aria-modal="true" aria-label={countryText(game,message.title)}><button className="advisor-close" aria-label="Fermer le dialogue" onClick={()=>setCurrent(null)}><X size={17}/></button>{!declaration&&<div className="advisor-identity"><CharacterPortrait name={message.speaker}/><div><strong>{message.speaker}</strong><span>{message.role}</span></div></div>}<div className="advisor-message"><small>{message.severity==='urgent'?'ALERTE':message.severity==='watch'?'POINT DE SITUATION':'ENTRETIEN'}</small><h2>{notificationTitle(message)}</h2>{declaration&&declaration.target?<><div className="foreign-peace-sides"><section><h3>{countryFlag(declaration.actor)} {declarationName(declaration.actor)}</h3><div><span>Déclare la guerre</span><strong>{declarationStrength('a')}</strong></div></section><section><h3>{countryFlag(declaration.target)} {declarationName(declaration.target)}</h3><div><span>Pays attaqué</span><strong>{declarationStrength('b')}</strong></div></section></div><WarAllies game={game} countries={[{code:declaration.actor,name:declarationName(declaration.actor)},{code:declaration.target,name:declarationName(declaration.target)}]}/></>:peaceTreaty&&peaceResult?(message.topic.startsWith('world-war-')?<ForeignPeace game={game} treaty={peaceTreaty} result={peaceResult}/>:<PeaceOutcome game={game} treaty={peaceTreaty} result={peaceResult}/>):treaty?<TreatyConditions game={game} treaty={treaty}/>:warBrief?<><WarReport game={game} briefing={warBrief} live={!savedBrief}/>{!savedBrief&&<small>Ancien rapport : la comparaison ci-dessus affiche la situation actuelle.</small>}</>:<p>{countryText(game,message.body)}</p>}{!declaration&&<p className="advisor-recommendation">{countryText(game,message.recommendation)}</p>}</div><div className="advisor-actions">{treaty?.status==='awaiting_player'&&<><button disabled={busy} onClick={async()=>{if(await act({action:'operations',decision:{kind:'reply_treaty',id:treaty.id,accept:true}}))setCurrent(null);}}>Accepter ces conditions</button><button disabled={busy} onClick={async()=>{if(await act({action:'operations',decision:{kind:'reply_treaty',id:treaty.id,accept:false}})){setCurrent(null);open({section:"defense",page:"peace",title:"Négocier la paix"});}}}>Refuser et négocier</button></>}
{!declaration&&<>{army&&message.topic==='military-ammo'&&<><button disabled={busy||(message.topic==='military-ammo'?army.ammunition:army.fuel)+army.shipments.filter(s=>s.status==='shipping'&&s.resource===(message.topic==='military-ammo'?'ammunition':'fuel')).reduce((sum,s)=>sum+s.quantity,0)+500>5000} onClick={()=>void act({action:'military',decision:{kind:'supply',resource:message.topic==='military-ammo'?'ammunition':'fuel',quantity:500}})}>Commander 500 lots · {message.topic==='military-ammo'?175:100} M {game.economy?.profile.currency} · livraison 24 h</button><button disabled={busy} onClick={()=>{setCurrent(null);open({section:'defense',page:'industry',title:'Usines d’armement'});}}>Construire une usine</button></>}<button disabled={busy} onClick={()=>void respond(message,'acknowledge',true)}>{message.topic.startsWith('operation-surrender-')?'Négocier la paix':'Ouvrir le dossier'} <ChevronRight size={15}/></button>{!message.topic.startsWith('fortnight-war-')&&!message.topic.startsWith('peace-result-')&&<button disabled={busy||message.status==='waiting'} onClick={()=>void respond(message,'followup')}>Point dans 24 h</button>}</>}<button disabled={busy} onClick={()=>void respond(message,'acknowledge')}>Bien reçu</button><button disabled={busy} onClick={()=>void respond(message,'archive')}>Supprimer</button></div></section></div>}
  </>;
}





