import {useEffect,useRef,useState} from 'react';
import {Award,Briefcase,CalendarClock,Crown,Flag,Gauge,Handshake,HeartHandshake,Landmark,Shield,Smile,Sparkles,Swords,TrendingDown,TrendingUp,Trophy,X,type LucideIcon} from 'lucide-react';
import type {GameSnapshot} from './useGame';
import {playSound} from './sound';
import './achievements.css';

/**
 * Succès du joueur : calculés dans l’interface à partir de l’état du jeu,
 * conservés dans le navigateur pour toutes les parties.
 */
type Check=(g:GameSnapshot,player:string)=>boolean;
export type Achievement={id:string;title:string;description:string;icon:LucideIcon;secret?:boolean;check:Check};

const year=24*365;
const myCampaigns=(g:GameSnapshot,p:string)=>(g.nation?.operations?.campaigns||[]).filter(c=>c.a===p||c.b===p);
const conquests=(g:GameSnapshot,p:string)=>(g.nation?.controls||[]).filter(c=>c.owner===p&&c.original!==p).length;

export const achievements:Achievement[]=[
  {id:'first-step',title:'Premier jour',description:'Commencer une partie.',icon:Flag,check:g=>!!g.has_game},
  {id:'week',title:'Bizutage réussi',description:'Tenir une semaine au pouvoir.',icon:CalendarClock,check:g=>g.elapsed_hours>=24*7},
  {id:'year',title:'Bilan annuel',description:'Gouverner pendant un an.',icon:CalendarClock,check:g=>g.elapsed_hours>=year},
  {id:'five-years',title:'Quinquennat',description:'Gouverner pendant cinq ans.',icon:Landmark,check:g=>g.elapsed_hours>=year*5},
  {id:'fast-forward',title:'Le temps file',description:'Lancer la simulation à la vitesse maximale.',icon:Gauge,check:g=>g.running&&g.speed>=168},
  {id:'cabinet',title:'Majorité trouvée',description:'Faire investir un gouvernement par le Parlement.',icon:Landmark,check:g=>g.nation?.institutions?.government==='active'&&g.nation.institutions.president!=='removed'},
  {id:'popular',title:'Chouchou de la nation',description:'Atteindre 70 % de popularité.',icon:Smile,check:g=>(g.nation?.popularity??0)>=70},
  {id:'stable',title:'Main de fer, gant de velours',description:'Atteindre 85 % de stabilité.',icon:Shield,check:g=>(g.nation?.stability??0)>=85},
  {id:'growth',title:'Les Trente Glorieuses',description:'Afficher une croissance d’au moins 4 %.',icon:TrendingUp,check:g=>(g.economy?.growth??0)>=4},
  {id:'full-employment',title:'Plein emploi',description:'Faire passer le chômage sous 4 %.',icon:Briefcase,check:g=>!!g.economy&&g.economy.unemployment<4},
  {id:'deleverage',title:'Bon père de famille',description:'Réduire la dette de 10 points de PIB par rapport au départ.',icon:TrendingDown,check:g=>!!g.economy&&g.economy.debt_ratio<=g.economy.profile.debt_ratio-10},
  {id:'trade',title:'Libre-échangiste',description:'Signer trois accords commerciaux.',icon:Handshake,check:g=>(g.nation?.relations||[]).filter(r=>r.trade_agreement).length>=3},
  {id:'ally',title:'Jamais seul',description:'Conclure une alliance.',icon:HeartHandshake,check:g=>(g.nation?.relations||[]).some(r=>r.alliance)},
  {id:'bloc',title:'Chef de bloc',description:'Compter cinq alliés.',icon:HeartHandshake,check:g=>(g.nation?.relations||[]).filter(r=>r.alliance).length>=5},
  {id:'europe',title:'Europhile',description:'Faire adopter un programme européen.',icon:Sparkles,check:g=>!!g.nation?.europe?.member&&(g.nation.europe.programmes||[]).length>0},
  {id:'war',title:'Le sort des armes',description:'Être engagé dans une guerre.',icon:Swords,check:(g,p)=>myCampaigns(g,p).some(c=>c.active)},
  {id:'conquest',title:'Nouvelle frontière',description:'Contrôler une région étrangère.',icon:Flag,check:(g,p)=>conquests(g,p)>=1},
  {id:'conqueror',title:'Conquérant',description:'Contrôler dix régions étrangères.',icon:Trophy,check:(g,p)=>conquests(g,p)>=10},
  {id:'peace',title:'Artisan de paix',description:'Terminer une guerre et revenir à la paix.',icon:Handshake,check:(g,p)=>{const mine=myCampaigns(g,p);return mine.length>0&&mine.some(c=>!c.active)&&!mine.some(c=>c.active);}},
  {id:'crown',title:'Couronnement',description:'Changer de régime pour une monarchie ou un empire.',icon:Crown,secret:true,check:g=>['absolute_monarchy','empire'].includes(g.nation?.counterpowers?.regime||'republic')},
  {id:'removed',title:'Sortie par la petite porte',description:'Être destitué par le Parlement.',icon:Award,secret:true,check:g=>g.nation?.institutions?.president==='removed'},
];

export type Unlocked=Record<string,{at:string;country:string}>;
const STORAGE='gamegpt-achievements';
export function readUnlocked():Unlocked{try{const v=JSON.parse(localStorage.getItem(STORAGE)||'{}');return v&&typeof v==='object'?v:{};}catch{return {};}}
function writeUnlocked(v:Unlocked){try{localStorage.setItem(STORAGE,JSON.stringify(v));}catch{/* stockage indisponible */}}

/** Vérifie les succès à chaque nouvel état du jeu et renvoie ceux qui viennent d’être obtenus. */
export function useAchievements(game:GameSnapshot|null){
  const [fresh,setFresh]=useState<Achievement[]>([]);
  const lastRevision=useRef('');
  useEffect(()=>{
    const player=game?.country?.code;
    if(!game?.has_game||!player)return;
    const key=`${game.engine_id}-${game.revision}-${game.running}-${game.speed}`;
    if(key===lastRevision.current)return;lastRevision.current=key;
    const unlocked=readUnlocked();
    const earned=achievements.filter(a=>!unlocked[a.id]&&(()=>{try{return a.check(game,player);}catch{return false;}})());
    if(!earned.length)return;
    const at=new Date().toISOString();
    for(const a of earned)unlocked[a.id]={at,country:game.country?.name||player};
    writeUnlocked(unlocked);
    playSound('triumph',.7);
    setFresh(list=>[...list,...earned]);
  },[game]);
  const dismiss=(id:string)=>setFresh(list=>list.filter(a=>a.id!==id));
  return {fresh,dismiss};
}

/** Bandeaux « Succès débloqué » empilés en haut de l’écran, retirés automatiquement. */
export function AchievementToasts({fresh,dismiss}:{fresh:Achievement[];dismiss:(id:string)=>void}){
  const shown=fresh.slice(0,3);
  useEffect(()=>{
    const first=shown[0];if(!first)return;
    const timer=setTimeout(()=>dismiss(first.id),5500);return()=>clearTimeout(timer);
  },[shown[0]?.id]);
  if(!shown.length)return null;
  return <div className="achievement-toasts" aria-live="polite">{shown.map(a=>{const Icon=a.icon;return <div key={a.id} className="achievement-toast" role="status">
    <span className="achievement-medal"><Icon size={22}/></span>
    <span><small>Succès débloqué</small><strong>{a.title}</strong><em>{a.description}</em></span>
    <button aria-label="Fermer" onClick={()=>dismiss(a.id)}><X size={15}/></button>
  </div>;})}</div>;
}

/** Vitrine des succès, ouverte depuis l’écran titre. */
export function AchievementGallery(){
  const [unlocked]=useState(readUnlocked);
  const count=achievements.filter(a=>unlocked[a.id]).length;
  const date=(iso:string)=>new Intl.DateTimeFormat('fr-FR',{dateStyle:'medium'}).format(new Date(iso));
  return <div className="achievement-gallery">
    <div className="achievement-progress"><span><strong>{count}</strong> / {achievements.length} succès</span><i><b style={{width:`${count/achievements.length*100}%`}}/></i></div>
    <ul>{achievements.map(a=>{const got=unlocked[a.id];const hidden=a.secret&&!got;const Icon=hidden?Award:a.icon;return <li key={a.id} className={got?'unlocked':'locked'} title={got?`Obtenu le ${date(got.at)} avec ${got.country}`:undefined}>
      <span className="achievement-medal"><Icon size={18}/></span>
      <span><strong>{hidden?'Succès secret':a.title}</strong><small>{hidden?'Continuez à jouer pour le découvrir.':got?`${a.description} · ${got.country}, ${date(got.at)}`:a.description}</small></span>
    </li>;})}</ul>
  </div>;
}
