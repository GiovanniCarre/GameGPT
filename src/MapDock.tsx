import {useEffect,useRef,useState} from 'react';
import {Coins,Handshake,Landmark,Users,Zap,Shield,BarChart3,ChevronUp,GraduationCap,HeartPulse,Flag} from 'lucide-react';
export type GameWindow={section:'europe'|'economy'|'diplomacy'|'politics'|'population'|'energy'|'defense'|'statistics'|'development';page:string;title:string};
const items=[
  {section:'economy',label:'Économie',Icon:Coins,pages:[['overview','Vue d’ensemble'],['debt','Dette publique'],['sovereign','Défaut et restructuration'],['taxes','Taxes et impôts'],['loans','Emprunts'],['budget','Budget de l’État']]},
  {section:'diplomacy',label:'Diplomatie',Icon:Handshake,pages:[['world','Situation mondiale'],['relations','Relations, accords et agenda'],['alliances','Alliances et appels aux armes'],['territories','Territoires, guerres et paix']]},
  {section:'europe',label:'Union européenne',Icon:Flag,pages:[['overview','Votre participation'],['council','Dossiers et votes européens'],['members','Délégations et négociations'],['budget','Budget et fonds européens'],['institutions','Institutions européennes'],['membership','Adhésion et retrait']]},
  {section:'politics',label:'Parlement',Icon:Landmark,pages:[['cabinet','Former le gouvernement'],['parliament','Assemblée'],['parties','Coalitions et partis'],['votes','Projets de loi et votes'],['social','Syndicats, grèves et contre-pouvoirs'],['confidence','Votes, censure et résultats'],['power','49.3, propagande et pouvoir'],['institutions','Urgence et destitution'],['regime','Constitution et royauté'],['elections','Dissolution et élections']]},
  {section:'population',label:'Population',Icon:Users,pages:[['demography','Naissances et décès'],['migration','Immigration et intégration'],['social_policy','Santé, emploi et familles'],['revolts','Révoltes et maintien de l’ordre']]},
  {section:'energy',label:'Énergie',Icon:Zap,pages:[['electricity','Production et réseau'],['power_projects','Centrales et chantiers'],['storage','Batteries et délestage'],['power_prices','Tarifs et dépenses'],['transition','Plan de transition']]},
  {section:'economy',label:'Ministères',Icon:HeartPulse,pages:[['police','Police et intérieur'],['military','Budget militaire'],['health','Santé'],['social','Affaires sociales'],['justice','Justice'],['infrastructure','Infrastructures'],['ecology','Écologie']]},
  {section:'development',label:'Éducation et recherche',Icon:GraduationCap,pages:[['education','Éducation et formation'],['research','Arbres et programmes de recherche']]},
  {section:'defense',label:'Défense',Icon:Shield,pages:[['forces','Armée'],['equipment','Arsenal et bases'],['reports','Guerres et paix']]},
  {section:'statistics',label:'Statistiques',Icon:BarChart3,pages:[['indicators','Indicateurs du mandat'],['events','Journal des événements'],['sources','Hypothèses et sources']]},
] as const;
export const economyPage:Record<string,number>={overview:0,taxes:1,budget:2,accounts:2,sources:4,debt:5,loans:6,education:7,police:8,military:9,health:10,social:11,justice:12,infrastructure:13,research:14,ecology:15};
export function MapDock({active,disabled,open}:{active:GameWindow|null;disabled:boolean;open:(value:GameWindow)=>void}) {
  const [hover,setHover]=useState<number|null>(null);
  const dock=useRef<HTMLElement>(null);
  useEffect(()=>{const outside=(event:PointerEvent)=>{if(!dock.current?.contains(event.target as Node))setHover(null);};document.addEventListener('pointerdown',outside);return()=>document.removeEventListener('pointerdown',outside);},[]);
  return <nav ref={dock} className="map-dock" aria-label="Gérer votre pays depuis la carte">{items.map((item,index)=>{
    const Icon=item.Icon;const expanded=hover===index;
    return <div className={`dock-item ${expanded?'expanded':''}`} key={item.label} onMouseEnter={()=>!disabled&&setHover(index)} onMouseLeave={()=>setHover(null)} onFocusCapture={()=>!disabled&&setHover(index)} onBlur={event=>{if(!event.currentTarget.contains(event.relatedTarget as Node|null))setHover(null);}} onKeyDown={event=>{if(event.key==='Escape'){setHover(null);(event.currentTarget.firstElementChild as HTMLButtonElement)?.focus();}}}>
      <button className={`dock-main ${active?.section===item.section&&item.pages.some(p=>p[0]===active?.page)?'active':''}`} disabled={disabled} aria-expanded={expanded} aria-controls={`dock-menu-${index}`} onClick={()=>setHover(index)}><Icon size={19}/><span>{item.label}</span><ChevronUp size={12}/></button>
      <div className="dock-submenu" id={`dock-menu-${index}`} hidden={!expanded}><small>{item.label.toUpperCase()}</small>{item.pages.map(([page,title])=><button key={page} onClick={()=>{open({section:item.section,page,title});setHover(null);}}>{page==='education'&&<GraduationCap size={15}/>}<span>{title}</span><span>›</span></button>)}</div>
    </div>;
  })}</nav>;
}





