import {useEffect,useRef,useState} from 'react';
import {Coins,Globe2,Landmark,Users,Shield,BarChart3,ChevronUp,type LucideIcon} from 'lucide-react';
export type GameWindow={section:'europe'|'economy'|'diplomacy'|'politics'|'population'|'energy'|'defense'|'statistics'|'development';page:string;title:string};
type Entry=readonly [GameWindow['section'],string,string];
// Six menus seulement : chaque entrée ouvre un panneau dont les onglets internes donnent accès au détail.
const items:readonly {label:string;Icon:LucideIcon;pages:readonly Entry[]}[]=[
  {label:'Économie',Icon:Coins,pages:[['economy','overview','Vue d’ensemble'],['economy','budget','Budget et ministères'],['economy','taxes','Impôts et taxes'],['economy','debt','Dette et emprunts'],['economy','sovereign','Défaut souverain'],['energy','electricity','Énergie']]},
  {label:'Politique',Icon:Landmark,pages:[['politics','cabinet','Gouvernement et Parlement'],['politics','power','Pouvoir exécutif'],['politics','regime','Constitution']]},
  {label:'Société',Icon:Users,pages:[['population','demography','Population'],['population','social_policy','Santé, emploi et syndicats'],['development','education','Éducation et recherche'],['population','revolts','Ordre public']]},
  {label:'International',Icon:Globe2,pages:[['diplomacy','world','Situation mondiale'],['diplomacy','relations','Relations et accords'],['diplomacy','alliances','Alliances'],['diplomacy','summits','Sommets internationaux'],['diplomacy','territories','Guerres et territoires'],['europe','overview','Union européenne']]},
  {label:'Défense',Icon:Shield,pages:[['defense','forces','Armée'],['defense','equipment','Arsenal et bases'],['defense','reports','Rapports de guerre']]},
  {label:'Bilan',Icon:BarChart3,pages:[['statistics','indicators','Indicateurs'],['statistics','events','Journal']]},
];
export const economyPage:Record<string,number>={overview:0,taxes:1,budget:2,accounts:2,sources:4,debt:5,loans:6,education:7,police:8,military:9,health:10,social:11,justice:12,infrastructure:13,research:14,ecology:15};
export function MapDock({active,disabled,open}:{active:GameWindow|null;disabled:boolean;open:(value:GameWindow)=>void}) {
  const [hover,setHover]=useState<number|null>(null);
  const dock=useRef<HTMLElement>(null);
  useEffect(()=>{const outside=(event:PointerEvent)=>{if(!dock.current?.contains(event.target as Node))setHover(null);};document.addEventListener('pointerdown',outside);return()=>document.removeEventListener('pointerdown',outside);},[]);
  return <nav ref={dock} className="map-dock" aria-label="Gérer votre pays depuis la carte">{items.map((item,index)=>{
    const Icon=item.Icon;const expanded=hover===index;
    const current=item.pages.some(([section,page])=>active?.section===section&&active.page===page);
    return <div className={`dock-item ${expanded?'expanded':''}`} key={item.label} onMouseEnter={()=>!disabled&&setHover(index)} onMouseLeave={()=>setHover(null)} onFocusCapture={()=>!disabled&&setHover(index)} onBlur={event=>{if(!event.currentTarget.contains(event.relatedTarget as Node|null))setHover(null);}} onKeyDown={event=>{if(event.key==='Escape'){setHover(null);(event.currentTarget.firstElementChild as HTMLButtonElement)?.focus();}}}>
      <button className={`dock-main ${current?'active':''}`} disabled={disabled} aria-expanded={expanded} aria-controls={`dock-menu-${index}`} onClick={()=>setHover(index)}><Icon size={19}/><span>{item.label}</span><ChevronUp size={12}/></button>
      <div className="dock-submenu" id={`dock-menu-${index}`} hidden={!expanded}><small>{item.label}</small>{item.pages.map(([section,page,title])=><button key={`${section}-${page}`} className={active?.section===section&&active.page===page?'active':''} onClick={()=>{open({section,page,title});setHover(null);}}><span>{title}</span><span>›</span></button>)}</div>
    </div>;
  })}</nav>;
}
