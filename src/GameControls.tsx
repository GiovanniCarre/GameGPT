import { Pause, Play, FastForward, ChevronDown,Volume2,Menu,Smile,Scale,Users,Banknote,TrendingUp,TrendingDown,Briefcase,CreditCard,Shield,type LucideIcon } from 'lucide-react';
import {useEffect,useRef,useState,type ReactNode} from 'react';
import {categoryLabels,onSoundSettings,playSound,setSoundSettings,soundSettings,type SoundCategory} from './sound';
import type { GameSnapshot } from './useGame';
import {countryFlag} from './countryFlag';
import {decimal,money} from './economy';
/** Réglages du son, affichés dans le menu Échap. */
function SoundSettings(){
  const [settings,setSettings]=useState(soundSettings());
  useEffect(()=>onSoundSettings(()=>setSettings(soundSettings())),[]);
  return <div className="sound-settings">
    <label className="sound-row"><input type="checkbox" checked={!settings.muted} onChange={event=>{setSoundSettings({muted:!event.target.checked});if(event.target.checked)setTimeout(()=>playSound('notify'),50);}}/>Son activé <kbd>S</kbd></label>
    <label className="sound-slider">Bruitages<input type="range" min={0} max={1} step={.05} value={settings.volume} disabled={settings.muted} onChange={event=>setSoundSettings({volume:Number(event.target.value)})} onPointerUp={()=>playSound('notify')}/></label>
    <fieldset disabled={settings.muted}>{(Object.keys(categoryLabels) as SoundCategory[]).map(category=><label key={category} className="sound-row"><input type="checkbox" checked={settings.categories[category]} onChange={event=>setSoundSettings({categories:{...settings.categories,[category]:event.target.checked}})}/>{categoryLabels[category]}</label>)}</fieldset>
    <label className="sound-row"><input type="checkbox" checked={settings.music} disabled={settings.muted} onChange={event=>setSoundSettings({music:event.target.checked})}/>Musique d’ambiance</label>
    <label className="sound-slider">Musique<input type="range" min={0} max={1} step={.05} value={settings.musicVolume} disabled={settings.muted||!settings.music} onChange={event=>setSoundSettings({musicVolume:Number(event.target.value)})}/></label>
    <small>La musique devient plus sombre en temps de guerre.</small>
  </div>;
}

/** Menu Échap : reprendre, son et musique, retour au menu principal. La partie se sauvegarde seule. */
export function PauseMenu({ resume, mainMenu }: { resume: () => void; mainMenu: () => void }) {
  const panel=useRef<HTMLDivElement>(null);
  useEffect(()=>{panel.current?.querySelector<HTMLButtonElement>('button')?.focus();},[]);
  return <div className="pause-shade" onMouseDown={event=>{if(event.target===event.currentTarget)resume();}}>
    <div className="pause-menu" role="dialog" aria-modal="true" aria-label="Menu" ref={panel}>
      <h2>Pause</h2>
      <button className="pause-primary" onClick={resume}>Reprendre</button>
      <section><h3><Volume2 size={14}/>Son et musique</h3><SoundSettings/></section>
      <button className="pause-secondary" onClick={mainMenu}>Menu principal</button>
      <small className="pause-note">La partie est sauvegardée automatiquement.</small>
    </div>
  </div>;
}

const people=(n:number)=>n>=1e9?`${decimal(n/1e9,2)} Md`:n>=1e6?`${decimal(n/1e6,1)} M`:n>=1e3?`${decimal(n/1e3,0)} k`:decimal(n,0);
const signed=(n:number,digits=1)=>`${n>0?'+':''}${decimal(n,digits)}`;
type Stat={key:string;Icon:LucideIcon;value:string;label:string;detail:ReactNode;text?:string;tone?:'good'|'bad'};

/** Garnison exigée par habitant d'une province annexée, à résistance 100 (même valeur que le moteur). */
const INTEGRATION_MANPOWER=0.012;

/** Effectifs à la manière de HOI4 : où sont les hommes, et combien on peut encore en lever. */
function manpower(game:GameSnapshot):{available:number;detail:ReactNode;text:string;tone?:'good'|'bad'}|null{
  const n=game.nation,o=n?.operations,code=game.country?.code;if(!n||!o?.initialized||!code)return null;
  const groups=o.groups.filter(g=>g.country===code&&g.status!=='destroyed');
  const total=groups.reduce((s,g)=>s+g.personnel,0),training=groups.filter(g=>g.ready_hour>game.elapsed_hours).reduce((s,g)=>s+g.personnel,0);
  const resistance=(o.integrations||[]).reduce((s,v)=>s+v.population*INTEGRATION_MANPOWER*v.resistance/100,0);
  const garrisons=(o.insurgencies||[]).reduce((s,v)=>s+v.garrison,0);
  const losses=o.campaigns.filter(c=>c.active&&(c.a===code||c.b===code)).reduce((s,c)=>s+(c.a===code?c.losses_a:c.losses_b),0);
  const reserves=n.military?.reserves||0;
  const available=Math.max(0,(o.personnel_bounds?.max??0)-total);
  const rows:[string,number,string?][]=[['Dans l’armée (opérationnels)',total-training],['En formation',training],['Garnisons d’occupation',garrisons],['Réserves mobilisées',reserves],['Garnison exigée par la résistance (comprise dans l’armée)',resistance],['Tués dans les guerres en cours',losses,'bad'],['Encore recrutables',available,'good']];
  const shown=rows.filter(([,v],i)=>v>=1||i===0||i===rows.length-1);
  const detail=<span className="manpower-tip">{shown.map(([label,v,tone])=><span key={label} className={tone??''}><em>{label}</em><b>{people(v)}</b></span>)}<i>La résistance des provinces annexées exige une garnison : les divisions libres hors armée s’y rendent d’elles-mêmes. Sans garnison suffisante, la résistance remonte.</i></span>;
  const text=shown.map(([label,v])=>`${label} : ${decimal(v,0)}`).join(' ; ');
  return {available,detail,text,tone:available<Math.max(5000,total*0.05)?'bad':undefined};
}

/** Bande du pays, collée en haut à côté du drapeau : une icône et une valeur par indicateur, le détail au survol. */
export function NationBar({ game, menu }: { game: GameSnapshot | null; menu: () => void }) {
  const n=game?.nation,e=game?.economy;
  const level=(v:number):Stat['tone']=>v>=55?'good':v<35?'bad':undefined;
  const stats:Stat[]=[];
  if(n){
    const popularity=n.popularity||0,stability=n.stability||0;
    stats.push({key:'popularity',Icon:Smile,value:`${decimal(popularity,0)} %`,label:`Popularité · ${decimal(popularity,0)} %`,detail:'Soutien de l’opinion à votre action. Sous 35 %, la contestation monte.',tone:level(popularity)});
    stats.push({key:'stability',Icon:Scale,value:`${decimal(stability,0)} %`,label:`Stabilité · ${decimal(stability,0)} %`,detail:'Ordre public et solidité des institutions.',tone:level(stability)});
  }
  const population=n?.demography?.population??e?.profile.population;
  if(population)stats.push({key:'population',Icon:Users,value:people(population),label:'Population',detail:`${decimal(population,0)} habitants`});
  const men=game?manpower(game):null;
  if(men)stats.push({key:'manpower',Icon:Shield,value:people(men.available),label:`Effectifs · ${people(men.available)} recrutables`,detail:men.detail,text:men.text,tone:men.tone});
  if(e){
    const unit=e.profile.currency==='EUR'?'€':'USD';
    stats.push({key:'gdp',Icon:Banknote,value:money(e.gdp,e.profile.currency),label:`PIB · ${money(e.gdp,e.profile.currency)}`,detail:`${decimal(e.gdp_per_capita,0)} ${unit} par habitant.`});
    stats.push({key:'growth',Icon:e.growth<0?TrendingDown:TrendingUp,value:`${signed(e.growth,1)} %`,label:`Croissance · ${signed(e.growth,2)} %`,detail:`Croissance réelle, rythme annuel. ${signed(e.real_growth_since_start,1)} % depuis le début de la partie.`,tone:e.growth<0?'bad':e.growth>=2?'good':undefined});
    stats.push({key:'unemployment',Icon:Briefcase,value:`${decimal(e.unemployment,1)} %`,label:`Chômage · ${decimal(e.unemployment,1)} %`,detail:'Part de la population active sans emploi.',tone:e.unemployment>=10?'bad':undefined});
    stats.push({key:'debt',Icon:CreditCard,value:`${decimal(e.debt_ratio,0)} %`,label:`Dette publique · ${decimal(e.debt_ratio,1)} % du PIB`,detail:`${money(e.debt,e.profile.currency)} d’encours.`,tone:e.debt_ratio>100?'bad':undefined});
  }
  return <div className="nation-bar">
    {game?.country
      ?<button className="topbar-menu" onClick={menu} aria-label="Menu de la partie" title="Menu de la partie"><Menu size={16}/></button>
      :<button className="country-menu-button" onClick={menu}><span className="header-country-flag">{countryFlag('')||'🌐'}</span><span>Choisir un pays</span><ChevronDown size={13}/></button>}
    {stats.length>0&&<ul className="nation-stats">{stats.map(({key,Icon,value,label,detail,text,tone})=><li key={key} className={`nation-stat ${tone??''}`} tabIndex={0} aria-label={`${label}. ${text??(typeof detail==='string'?detail:'')}`}>
      <Icon size={15} aria-hidden/><b>{value}</b>
      <span className="stat-tip" role="tooltip"><strong>{label}</strong>{typeof detail==='string'?<small>{detail}</small>:detail}</span>
    </li>)}</ul>}
  </div>;
}

/** Temps de jeu, en haut à droite : la date, pause/lecture et l’accélération ×8. */
export function TimeBar({ game, busy, control }: { game: GameSnapshot | null; busy: boolean; control: (action: string, speed?: number) => unknown }) {
  const date = new Date(game?.date || '2026-01-01T00:00:00Z');
  const ended=game?.nation?.institutions?.president==='removed';
  const state=ended?'Mandat terminé':game?.running?'En cours':'En pause';
  const fast=(game?.speed??1)>1;
  const off=!game?.has_game||busy||ended;
  return <div className="time-bar">
    <div className="game-calendar" title={`Temps mondial du jeu · UTC · ${state}`}><strong>{new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(date)}</strong><b>{String(date.getUTCHours()).padStart(2, '0')}:00</b></div>
    <button className={`time-button play-button${game?.running?' running':''}`} aria-label={game?.running ? 'Mettre en pause' : 'Reprendre le temps'} title={game?.running ? 'Pause (Espace)' : 'Lecture (Espace)'} disabled={off} onClick={() => control(game?.running ? 'pause' : 'resume')}>{game?.running ? <Pause size={15}/> : <Play size={15}/>}</button>
    <button className={`time-button fast-button${fast?' active':''}`} aria-pressed={fast} aria-label="Accélérer ×8" title={fast?'Revenir à la vitesse normale':'Accélérer ×8'} disabled={off} onClick={() => control('speed', fast ? 1 : 8)}><FastForward size={15}/></button>
  </div>;
}
