import {useState} from 'react';
import {MessageSquare,ArrowUpRight,Clock3,Check,Archive,ChevronDown,ChevronUp,Bell,Landmark,Inbox} from 'lucide-react';
import type {GameSnapshot} from './useGame';
import type {Act,Intervention} from './nation';
import type {GameWindow} from './MapDock';

const levels={urgent:'Urgent',watch:'À surveiller',info:'Rapport'};
const rank={urgent:2,watch:1,info:0};
const titles:Record<string,string>={debt:'Dette publique',budget:'Budget de l’État',accounts:'Comptes publics',loans:'Emprunts',overview:'Conjoncture économique',taxes:'Taxes et impôts',justice:'Justice et prisons',health:'Santé',education:'Éducation',social:'Affaires sociales',police:'Police et intérieur',military:'Budget militaire',infrastructure:'Infrastructures',research:'Recherche',ecology:'Écologie',electricity:'Électricité',transition:'Transition énergétique',demography:'Démographie',migration:'Immigration',parties:'Relations avec les partis',votes:'Projets de loi et votes',parliament:'Parlement',agenda:'Agenda diplomatique',relations:'Relations internationales',agreements:'Accords diplomatiques',fronts:'Conflits en cours',indicators:'Indicateurs du mandat',confidence:'Confiance et censure',institutions:'Présidence et pouvoirs',elections:'Élections législatives',storage:'Batteries et délestage',power_prices:'Tarifs électriques',power_projects:'Centrales et chantiers',forces:'Forces armées',recruitment:'Recrutement et matériel',deployments:'Déploiements',logistics:'Ravitaillement',bombardments:'Bombardements',doctrine:'Doctrine militaire',reports:'Rapports militaires',industry:'Production militaire',care:'Santé et accès aux soins',employment:'Emploi et protections sociales',family_support:'Aides et petite enfance'};
const sections=new Set(['economy','diplomacy','politics','population','energy','defense','statistics']);
function dateAt(hour:number) {return new Intl.DateTimeFormat('fr-FR',{day:'2-digit',month:'short',hour:'2-digit',minute:'2-digit',timeZone:'UTC'}).format(new Date(Date.UTC(2026,0,1)+hour*3600000));}
export function PresidencyPanel({game,busy,act,open}:{game:GameSnapshot;busy:boolean;act:Act;open:(window:GameWindow)=>void}) {
  const [filter,setFilter]=useState<'inbox'|'alerts'|'history'>('inbox');
  const [expanded,setExpanded]=useState<number|null>(null);
  const presidency=game.nation?.presidency;
  const messages=presidency?.inbox||[];
  const unread=messages.filter(m=>m.status==='unread').length;
  const pending=messages.filter(m=>m.status==='unread'||m.status==='waiting');
  const visible=messages.filter(m=>filter==='history'?m.status==='read'||m.status==='archived':(m.status==='unread'||m.status==='waiting')&&(filter!=='alerts'||m.severity!=='info')).sort((a,b)=>filter==='history'?b.updated_hour-a.updated_hour:rank[b.severity]-rank[a.severity]||b.hour-a.hour||b.id-a.id);
  const active=expanded===-1?null:visible.some(m=>m.id===expanded)?expanded:visible[0]?.id;
  async function respond(message:Intervention,choice:'acknowledge'|'followup'|'archive',manage=false) {
    if(!sections.has(message.section))return;
    const result=await act({action:'respond_intervention',id:message.id,choice});
    if(result&&manage)open({section:message.section as GameWindow['section'],page:message.page,title:message.section==='politics'&&message.page==='social'?'Syndicats et contre-pouvoirs':titles[message.page]||message.title});
  }
  return <section className="presidency-panel" aria-label="Interventions auprès de la présidence">
    <div className="presidency-heading"><div className="eyebrow">VOTRE CABINET · PERSONNAGES FICTIFS</div><h1>À votre attention<span>.</span></h1><p>Vos ministres vous rendent compte.<br/>À vous de fixer le cap du pays.</p><span className="presidency-incoming"><i className="live-dot"/>{unread} intervention{unread>1?'s':''} à lire <MessageSquare size={15}/></span></div>
    <div className="inbox-filters" aria-label="Filtrer les interventions"><button className={filter==='inbox'?'active':''} onClick={()=>setFilter('inbox')}>En cours <b>{pending.length}</b></button><button className={filter==='alerts'?'active':''} onClick={()=>setFilter('alerts')}>Alertes <b>{pending.filter(m=>m.severity!=='info').length}</b></button><button className={filter==='history'?'active':''} onClick={()=>setFilter('history')}>Traités</button></div>
    {!presidency&&<div className="presidency-empty"><Landmark size={29}/><strong>Le cabinet se prépare</strong><p>Ces interventions nécessitent la nouvelle version du moteur local.</p></div>}
    {presidency&&!visible.length&&<div className="presidency-empty"><Inbox size={29}/><strong>{filter==='history'?'Aucun dossier traité':filter==='alerts'?'Aucune alerte en attente':'Votre cabinet est à jour'}</strong><p>Les nouveaux rapports arrivent avec les heures et les journées de jeu.</p></div>}
    <div className="intervention-list">{visible.map(message=>{
      const detailed=active===message.id;
      const initials=message.speaker.split(' ').map(part=>part[0]).slice(0,2).join('');
      const waiting=message.status==='waiting';
      const closed=message.status==='read'||message.status==='archived';
      return <article className={`intervention ${message.severity} ${detailed?'expanded':''} ${closed?'resolved':''}`} key={message.id}>
        <button className="intervention-summary" aria-expanded={detailed} aria-controls={`intervention-${message.id}`} onClick={()=>setExpanded(detailed?-1:message.id)}>
          <span className={`advisor-avatar advisor-${message.page}`} aria-hidden="true">{initials}<i/></span><span className="advisor-heading"><strong>{message.speaker}</strong><small>{message.role}</small></span>{detailed?<ChevronUp size={14}/>:<ChevronDown size={14}/>}</button>
        <div className="intervention-label"><span>{message.severity==='urgent'&&<Bell size={10}/>} {message.resolved_hour!==null?'Signalement levé':levels[message.severity]}</span><time dateTime={new Date(Date.UTC(2026,0,1)+message.hour*3600000).toISOString()}>{dateAt(message.hour)}</time></div>
        <h2>{message.title}</h2>
        {!detailed&&<button className="intervention-read" onClick={()=>setExpanded(message.id)}>{message.metric}<ArrowUpRight size={12}/></button>}
        <div id={`intervention-${message.id}`} hidden={!detailed} className="intervention-dialogue">
          <blockquote>{message.body}</blockquote><div className="intervention-metric">{message.metric}<small>Situation du {dateAt(message.updated_hour)}</small></div>
          <div className="intervention-advice"><small>MA RECOMMANDATION</small><p>{message.recommendation}</p></div>
          {waiting&&<div className="intervention-followup"><Clock3 size={12}/>Suivi dans {Math.max(0,(message.followup_hour??game.elapsed_hours)-game.elapsed_hours)} h de jeu</div>}
          {closed&&<div className="intervention-followup"><Check size={12}/>{message.status==='archived'?'Dossier archivé':'Rapport pris en compte'}{message.response_hour!==null&&` · ${dateAt(message.response_hour)}`}</div>}
          {!closed&&<><button className="intervention-manage" disabled={busy} onClick={()=>void respond(message,'acknowledge',true)}>Ouvrir {titles[message.page]||'le dossier'}<ArrowUpRight size={14}/></button><div className="intervention-actions"><button disabled={busy} onClick={()=>void respond(message,'acknowledge')}><Check size={12}/>Prendre acte</button><button disabled={busy||waiting} onClick={()=>void respond(message,'followup')}><Clock3 size={12}/>Suivi à 24 h</button><button disabled={busy} aria-label={`Archiver : ${message.title}`} title="Archiver le dossier" onClick={()=>void respond(message,'archive')}><Archive size={13}/></button></div></>}
          {closed&&<button className="intervention-manage" onClick={()=>open({section:message.section as GameWindow['section'],page:message.page,title:message.section==='politics'&&message.page==='social'?'Syndicats et contre-pouvoirs':titles[message.page]||message.title})}>Consulter le dossier<ArrowUpRight size={14}/></button>}
        </div>
      </article>;
    })}</div>
  </section>;
}
