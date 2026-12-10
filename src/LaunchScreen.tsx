import {useEffect,useRef,useState,type CSSProperties,type KeyboardEvent as ReactKeyboardEvent,type MutableRefObject,type PointerEvent as ReactPointerEvent,type ReactNode} from 'react';
import type {FeatureCollection,Position} from 'geojson';
import {ArrowLeft,ChevronRight,Copy,Globe2,Trash2,Trophy} from 'lucide-react';
import {copySave,deleteSave,listSaves,type GameSnapshot,type SaveEntry} from './useGame';
import {countryFlag} from './countryFlag';
import {AchievementGallery,achievements,readUnlocked} from './achievements';
import {onSoundSettings,playSound,setSoundSettings,soundSettings} from './sound';
import {PresidentialOffice} from './PresidentialOffice';
import {Mascot,mascotEnabled,setMascotEnabled} from './Mascot';
import './launch.css';

const VERSION='0.3';
type View='main'|'load'|'achievements'|'settings'|'credits';

/** Écran titre : globe animé en fond, menu principal, réglages et crédits. */
export function LaunchScreen({land,ready,error,game,onContinue,onNewGame,loadSave}:{land:FeatureCollection|null;ready:boolean;error:string;game:GameSnapshot|null;onContinue:()=>void;onNewGame:()=>void;loadSave:(id:string)=>Promise<GameSnapshot|null>}){
  const [view,setView]=useState<View>('main');
  const [leaving,setLeaving]=useState(false);
  const canPlay=ready&&!!game&&!error;
  const canContinue=canPlay&&!!game?.has_game;
  useEffect(()=>{
    const key=(event:KeyboardEvent)=>{if(event.key==='Escape'&&view!=='main'){event.preventDefault();setView('main');}};
    window.addEventListener('keydown',key);return()=>window.removeEventListener('keydown',key);
  },[view]);
  // Laisse le fondu de sortie se jouer avant de révéler la carte.
  const leave=(next:()=>void)=>{playSound('notify',.6);setLeaving(true);setTimeout(next,450);};
  const status=error?error:!game?'Connexion au moteur de simulation…':!ready?'Le monde se dessine…':game.has_game?`Partie en cours · ${game.country?.name??''}`:'Prêt';
  const root=useRef<HTMLDivElement>(null);
  const pointer=useRef({x:0,y:0});
  // Parallaxe : la souris décale légèrement le globe et le titre.
  const move=(event:ReactPointerEvent)=>{
    const x=event.clientX/window.innerWidth*2-1,y=event.clientY/window.innerHeight*2-1;
    pointer.current={x,y};root.current?.style.setProperty('--mx',x.toFixed(3));root.current?.style.setProperty('--my',y.toFixed(3));
  };
  // Flèches du clavier pour parcourir le bouton principal puis la rangée du menu.
  const navigate=(event:ReactKeyboardEvent<HTMLElement>)=>{
    const step=event.key==='ArrowDown'||event.key==='ArrowRight'?1:event.key==='ArrowUp'||event.key==='ArrowLeft'?-1:0;if(!step)return;
    const items=[...event.currentTarget.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];if(!items.length)return;
    const index=items.indexOf(document.activeElement as HTMLButtonElement);
    items[(index+step+items.length)%items.length].focus();event.preventDefault();
  };
  const unlockedCount=achievements.filter(a=>readUnlocked()[a.id]).length;
  const items:{key:string;label:string;hint:string;primary?:boolean;disabled?:boolean;run:()=>void}[]=[
    ...(game?.has_game?[{key:'continue',label:'Continuer',hint:`${game.country?.name??''} · ${gameDate(game.date)}`,primary:true,disabled:!canContinue,run:()=>leave(onContinue)}]:[]),
    {key:'new',label:'Nouvelle partie',hint:'Choisir un pays',primary:!game?.has_game,disabled:!canPlay,run:()=>leave(onNewGame)},
    {key:'load',label:'Charger',hint:'Vos sauvegardes',disabled:!canPlay,run:()=>setView('load')},
    {key:'achievements',label:'Succès',hint:`${unlockedCount} / ${achievements.length}`,run:()=>setView('achievements')},
    {key:'settings',label:'Paramètres',hint:'Son et affichage',run:()=>setView('settings')},
    {key:'credits',label:'Crédits',hint:'Générique',run:()=>setView('credits')},
  ];
  const primary=items.find(item=>item.primary);
  const secondary=items.filter(item=>item!==primary);
  return <div ref={root} className={`launch-screen view-${view}${leaving?' leaving':''}`} role="dialog" aria-modal="true" aria-label="Menu principal" onPointerMove={move}>
    <GlobeBackdrop land={land} pointer={pointer} active={view==='main'}/>
    <div className="launch-shade"/>
    {(view==='load'||view==='settings')&&<PresidentialOffice/>}
    <div className="launch-content">
      {view==='main'?<div className="launch-hero" onKeyDown={navigate}>
        <p className="hero-kicker">Simulation géopolitique · 1870 – 2026</p>
        <h1 className="hero-title" aria-label="GameGPT">
          {[...'GAME'].map((l,i)=><span key={i} style={{animationDelay:`${.5+i*.08}s`}}>{l}</span>)}
          <b>{[...'GPT'].map((l,i)=><span key={i} style={{animationDelay:`${.82+i*.08}s`}}>{l}</span>)}</b>
        </h1>
        <p className="hero-tagline">Gouvernez un pays. Négociez, réformez, résistez.</p>
        {primary&&<button className="hero-cta" disabled={primary.disabled} onClick={primary.run} autoFocus>
          <span>{primary.label}</span><small>{primary.hint}</small>
        </button>}
        <nav className="launch-menu" aria-label="Menu principal">
          {secondary.map((item,i)=><button key={item.key} disabled={item.disabled} onClick={item.run} style={{animationDelay:`${1.9+i*.07}s`}}>
            {item.label}<small>{item.hint}</small>
          </button>)}
        </nav>
      </div>:view==='load'?<OfficePanel title="Charger une partie" kicker="Archives" back={()=>setView('main')}>
        <SavesPanel game={game} load={async id=>{if(id===game?.save_slot?.id){leave(onContinue);return null;}const next=await loadSave(id);if(!next)throw new Error('Impossible de charger cette sauvegarde : elle est peut-être illisible ou d’une version incompatible.');leave(onContinue);return next;}}/>
      </OfficePanel>:view==='settings'?<OfficePanel title="Paramètres" kicker="Cabinet" back={()=>setView('main')}>
        <LaunchSettings/>
      </OfficePanel>:<div className={`launch-card${view==='achievements'?' wide':''}`}>
      <header className="launch-title">
        <span className="launch-emblem"><Globe2 size={26}/></span>
        <span className="launch-name">
          <small>Simulateur géopolitique · Scénarios 1870, 1914, 1939 et 2026</small>
          <h1>Game<b>GPT</b></h1>
          <p>Gouvernez un pays. Négociez, réformez, résistez.</p>
        </span>
      </header>
      {view==='achievements'&&<section className="launch-panel" aria-label="Succès"><h2><Trophy size={18}/> Succès</h2><AchievementGallery/><button className="launch-back" onClick={()=>setView('main')}><ArrowLeft size={16}/> Retour</button></section>}
    </div>}</div>
    {view==='main'&&mascotEnabled()&&<Mascot/>}
    <footer className="launch-footer">
      <span className={`launch-status${error?' error':canPlay?' ok':''}`}><i/>{status}{error&&<button onClick={()=>location.reload()}>Réessayer</button>}</span>
      <Dispatch/>
      <span>v{VERSION}</span>
    </footer>
    {view==='credits'&&<Credits back={()=>setView('main')}/>}
  </div>;
}

const gameDate=(iso:string)=>new Intl.DateTimeFormat('fr-FR',{day:'numeric',month:'long',year:'numeric',timeZone:'UTC'}).format(new Date(iso));
function savedAgo(iso:string|null){
  if(!iso)return '';
  const minutes=Math.round((Date.now()-new Date(iso).getTime())/60000);
  if(minutes<1)return 'à l’instant';if(minutes<60)return `il y a ${minutes} min`;
  const hours=Math.round(minutes/60);if(hours<24)return `il y a ${hours} h`;
  return new Intl.DateTimeFormat('fr-FR',{dateStyle:'medium',timeStyle:'short'}).format(new Date(iso));
}
/** Panneau des sous-écrans posés dans le bureau présidentiel. */
function OfficePanel({title,kicker,back,children}:{title:string;kicker:string;back:()=>void;children:ReactNode}){
  return <section className="office-panel" aria-label={title}>
    <button className="office-back" onClick={back}><ArrowLeft size={18}/> Retour <kbd>Échap</kbd></button>
    <p className="office-kicker">Palais présidentiel · {kicker}</p>
    <h2 className="office-title">{title}</h2>
    {children}
  </section>;
}

function SavesPanel({game,load}:{game:GameSnapshot|null;load:(id:string)=>Promise<GameSnapshot|null>}){
  const [saves,setSaves]=useState<SaveEntry[]|null>(null);
  const [failure,setFailure]=useState('');
  const [pending,setPending]=useState('');
  const [confirm,setConfirm]=useState('');
  const run=async(id:string,task:()=>Promise<SaveEntry[]|unknown>)=>{setPending(id);setFailure('');try{const result=await task();if(Array.isArray(result))setSaves(result);}catch(e){setFailure(e instanceof Error?e.message:'Opération impossible.');}finally{setPending('');setConfirm('');}};
  useEffect(()=>{void run('list',listSaves);},[]);
  const sorted=[...(saves||[])].sort((a,b)=>Number(!!b.active)-Number(!!a.active)||(b.saved_at||'').localeCompare(a.saved_at||''));
  return <div className="office-body">
    {failure&&<p className="launch-error" role="alert">{failure}</p>}
    {!saves&&!failure&&<p className="office-hint">Ouverture des archives…</p>}
    {saves&&!sorted.length&&<p className="office-hint">Aucune sauvegarde pour l’instant. Chaque nouvelle partie crée la sienne.</p>}
    <ul className="save-list">{sorted.map((save,i)=><li key={save.id} className={save.active?'active':save.compatible===false?'outdated':''} style={{animationDelay:`${.15+i*.06}s`}}>
      <button className="save-open" disabled={!!pending||save.compatible===false} title={save.compatible===false?'Partie d’une ancienne version du jeu (carte ou armées) : elle ne peut plus être ouverte.':undefined} onClick={()=>void run(save.id,()=>load(save.id))}>
        <span className="save-flag">{countryFlag(save.country?.code||'')||'🌐'}</span>
        <span className="save-text">
          <strong>{save.name}</strong>
          <span>{save.country?.name} · {gameDate(save.date)}</span>
          <small>{save.active?<b>Partie ouverte</b>:save.compatible===false?<b>Ancienne version</b>:null}{pending===save.id?'Chargement…':save.saved_at?`Enregistrée ${savedAgo(save.saved_at)}`:'Pas encore enregistrée'}</small>
        </span>
        <ChevronRight className="save-go" size={22}/>
      </button>
      {save.active?<button className="save-action" title="Créer une copie de cette partie" disabled={!!pending} onClick={()=>void run('copy',()=>copySave())}><Copy size={18}/><span>Copier</span></button>
        :<button className={`save-action danger${confirm===save.id?' confirm':''}`} title={confirm===save.id?'Cliquer encore pour supprimer définitivement':'Supprimer'} disabled={!!pending} onClick={()=>confirm===save.id?void run(save.id,()=>deleteSave(save.id)):setConfirm(save.id)}><Trash2 size={18}/><span>{confirm===save.id?'Sûr ?':'Supprimer'}</span></button>}
    </li>)}</ul>
    {game?.has_game&&<p className="office-hint">La copie crée un point de sauvegarde : vous continuez dans la partie ouverte, la copie reste intacte.</p>}
  </div>;
}

function Switch({label,on,disabled,toggle}:{label:string;on:boolean;disabled?:boolean;toggle:()=>void}){
  return <button className="office-row office-switch" role="switch" aria-checked={on} disabled={disabled} onClick={toggle}>
    <span><strong>{label}</strong></span><i aria-hidden="true"><b/></i>
  </button>;
}
function Slider({label,value,disabled,change,release}:{label:string;value:number;disabled?:boolean;change:(v:number)=>void;release?:()=>void}){
  return <label className={`office-row office-slider${disabled?' disabled':''}`}>
    <span><strong>{label}</strong><output>{Math.round(value*100)} %</output></span>
    <input type="range" min={0} max={1} step={.05} value={value} disabled={disabled} style={{'--v':`${value*100}%`} as CSSProperties} onChange={e=>change(Number(e.target.value))} onPointerUp={release}/>
  </label>;
}

/** Paramètres : l’essentiel seulement, son et affichage. */
function LaunchSettings(){
  const [s,setS]=useState(soundSettings());
  useEffect(()=>onSoundSettings(()=>setS(soundSettings())),[]);
  const [full,setFull]=useState(!!document.fullscreenElement);
  useEffect(()=>{const on=()=>setFull(!!document.fullscreenElement);document.addEventListener('fullscreenchange',on);return()=>document.removeEventListener('fullscreenchange',on);},[]);
  const [mascot,setMascot]=useState(mascotEnabled());
  return <div className="office-settings">
    <h3 className="office-group">Son</h3>
    <Switch label="Son" on={!s.muted} toggle={()=>{setSoundSettings({muted:!s.muted});if(s.muted)setTimeout(()=>playSound('notify'),50);}}/>
    <Slider label="Bruitages" value={s.volume} disabled={s.muted} change={v=>setSoundSettings({volume:v})} release={()=>playSound('notify')}/>
    <Switch label="Musique" on={s.music} disabled={s.muted} toggle={()=>setSoundSettings({music:!s.music})}/>
    <Slider label="Volume de la musique" value={s.musicVolume} disabled={s.muted||!s.music} change={v=>setSoundSettings({musicVolume:v})}/>
    <h3 className="office-group">Affichage</h3>
    <Switch label="Plein écran" on={full} toggle={()=>{if(document.fullscreenElement)void document.exitFullscreen();else void document.documentElement.requestFullscreen();}}/>
    <Switch label="Gaston le pigeon" on={mascot} toggle={()=>{setMascotEnabled(!mascot);setMascot(!mascot);}}/>
  </div>;
}

const credits:[string,string[]][]=[
  ['Créé par',['Giovanni Carré','&','Claude · Anthropic']],
  ['Conception et direction',['Giovanni Carré']],
  ['Programmation',['Claude · Anthropic','avec Giovanni Carré']],
  ['Données',['Frontières, régions et villes : Natural Earth','Noms de lieux : GeoNames','Communes françaises : API Géo (geo.api.gouv.fr)','Profils économiques : jeux de données publics retraités localement']],
  ['Son',['Bruitages et musique synthétisés en temps réel']],
  ['Avertissement',['Les dirigeants, portraits et partis sont fictifs.','Toute ressemblance avec des personnes réelles serait fortuite.','Les mécanismes simplifient volontairement la réalité.']],
  ['Merci',['À toutes celles et ceux qui testent, critiquent et rejouent.']],
];

/** Générique plein écran : le texte défile de bas en haut, puis on revient au menu. */
function Credits({back}:{back:()=>void}){
  return <section className="credits-screen" aria-label="Crédits">
    <div className="credits-grid" aria-hidden="true"/>
    <div className="credits-roll" onAnimationEnd={back}>
      <p className="credits-logo">Game<b>GPT</b></p>
      <p className="credits-tagline">Simulateur géopolitique · De 1870 à 2026</p>
      {credits.map(([title,lines])=><div key={title} className="credits-block"><small>{title}</small>{lines.map(line=><span key={line}>{line}</span>)}</div>)}
      <p className="credits-end">© 2026 · Giovanni Carré & Claude</p>
    </div>
    <button className="credits-close" onClick={back} autoFocus><ArrowLeft size={16}/> Retour <kbd>Échap</kbd></button>
  </section>;
}

/* ---------- Fond animé : globe en points, graticule et liaisons ---------- */
type LonLat=[number,number];
const RAD=Math.PI/180;

function landPoints(land:FeatureCollection|null,limit=7000):LonLat[]{
  if(!land)return [];
  const rings:Position[][]=[];
  for(const f of land.features){const g=f.geometry;if(!g)continue;if(g.type==='Polygon')rings.push(...g.coordinates);else if(g.type==='MultiPolygon')g.coordinates.forEach(p=>rings.push(...p));}
  const total=rings.reduce((n,r)=>n+r.length,0);
  const step=Math.max(1,Math.ceil(total/limit));
  const out:LonLat[]=[];let i=0;
  for(const ring of rings)for(const p of ring){if(i++%step===0)out.push([p[0],p[1]]);}
  return out;
}

type Arc={from:LonLat;to:LonLat;born:number;life:number;landed:boolean};
type Ping={at:LonLat;born:number};
type Star={x:number;y:number;size:number;phase:number;depth:number};
const easeOut=(t:number)=>1-Math.pow(1-Math.min(1,Math.max(0,t)),3);
const clamp01=(v:number)=>Math.min(1,Math.max(0,v));

/**
 * Fond : la Terre vue depuis l’orbite, en arc d’horizon au bas de l’écran.
 * Le soleil se lève derrière le limbe ; côté jour, les terres sont claires,
 * côté nuit, elles brillent comme des lumières de villes. Quelques liaisons
 * dorées relient les pays visibles.
 */
function GlobeBackdrop({land,pointer,active}:{land:FeatureCollection|null;pointer:MutableRefObject<{x:number;y:number}>;active:boolean}){
  const canvas=useRef<HTMLCanvasElement>(null);
  // Hors de l’accueil, le globe est caché ou flouté : inutile de le redessiner.
  const running=useRef(active);running.current=active;
  const world=useRef<{points:LonLat[];glow:Float32Array}>({points:[],glow:new Float32Array(0)});
  const appeared=useRef(0);
  useEffect(()=>{
    const points=landPoints(land,10000);
    // Éclat propre à chaque point, stable d’une image à l’autre : les villes ne clignotent pas toutes pareil.
    const glow=new Float32Array(points.length);for(let i=0;i<points.length;i++){const s=Math.sin(i*12.9898)*43758.5453;glow[i]=.35+.65*(s-Math.floor(s));}
    world.current={points,glow};appeared.current=performance.now();
  },[land]);
  useEffect(()=>{
    const el=canvas.current;if(!el)return;
    const c=el.getContext('2d');if(!c)return;
    const reduced=matchMedia('(prefers-reduced-motion: reduce)').matches;
    let w=0,h=0,dpr=1,frame=0,last=0;
    // Points de terre groupés par opacité : un seul tracé par groupe au lieu d’un fillRect par point.
    const LEVELS=8;const groups=Array.from({length:LEVELS*3},()=>[] as number[]);
    const arcs:Arc[]=[];const pings:Ping[]=[];let stars:Star[]=[];
    const start=performance.now();
    const view={x:0,y:0};
    const resize=()=>{
      dpr=Math.min(1.5,devicePixelRatio||1);w=el.clientWidth;h=el.clientHeight;el.width=w*dpr;el.height=h*dpr;
      stars=Array.from({length:Math.round(w*h/7000)},()=>({x:Math.random()*w,y:Math.random()*h*.8,size:Math.random()<.92?1:1.7,phase:Math.random()*7,depth:Math.random()*.8+.2}));
    };
    resize();window.addEventListener('resize',resize);
    const tilt=-32*RAD,sinT=Math.sin(tilt),cosT=Math.cos(tilt);
    const draw=(now:number)=>{
      frame=requestAnimationFrame(draw);
      // Après l’intro, 30 images par seconde suffisent : la planète tourne d’un degré par seconde.
      if(!running.current||(now-start>4500&&now-last<32))return;
      last=now;
      c.setTransform(dpr,0,0,dpr,0,0);c.globalCompositeOperation='source-over';c.globalAlpha=1;c.clearRect(0,0,w,h);
      view.x+=(pointer.current.x-view.x)*.07;view.y+=(pointer.current.y-view.y)*.07;
      const t=(now-start)/1000;
      const rise=reduced?1:easeOut(t/4.2);
      const wide=w>900;
      const R=wide?Math.max(w*1.05,h*1.6):Math.max(w*1.7,h*1.1);
      const horizon=h*((wide?.7:.76)+(1-easeOut(t/2.8))*(reduced?0:.22))+view.y*h*.012;
      const cx=w/2+view.x*w*.012,cy=horizon+R;
      const rot=(reduced?0:t*1.1)*RAD;
      const project=(lon:number,lat:number):[number,number,number]=>{
        const l=lon*RAD+rot,p=lat*RAD,cp=Math.cos(p),sp=Math.sin(p),cl=Math.cos(l);
        return [cx+R*cp*Math.sin(l),cy-R*(cosT*sp-sinT*cp*cl),sinT*sp+cosT*cp*cl];
      };
      // Position du soleil : juste derrière le limbe, à droite du centre, qui monte pendant l’intro.
      const phi=Math.asin(Math.min(.9,w*.15/R));
      const lift=-h*.07+h*.085*rise;
      const sx=cx+(R+lift)*Math.sin(phi),sy=cy-(R+lift)*Math.cos(phi);
      // Étoiles, plus pâles près du soleil.
      for(const s of stars){
        const near=clamp01(1-Math.hypot(s.x-sx,s.y-sy)/(w*.35));
        c.globalAlpha=(reduced?.35:.18+.3*(.5+.5*Math.sin(t*.7*s.depth+s.phase)))*s.depth*(1-near*rise);
        c.fillStyle='#d6e2ea';c.fillRect(s.x-view.x*12*s.depth,s.y-view.y*8*s.depth,s.size,s.size);
      }
      // Lueur du soleil derrière la planète.
      c.globalCompositeOperation='lighter';
      const sunGlow=(radius:number,color:string,alpha:number)=>{const g=c.createRadialGradient(sx,sy,0,sx,sy,radius);g.addColorStop(0,color.replace('A',String(alpha)));g.addColorStop(1,color.replace('A','0'));c.fillStyle=g;c.globalAlpha=1;c.fillRect(sx-radius,sy-radius,radius*2,radius*2);};
      sunGlow(w*.55,'rgba(255,170,90,A)',.16*rise);
      sunGlow(Math.min(h,w*.9)*.22,'rgba(255,214,150,A)',.5*rise);
      sunGlow(Math.min(h,w*.9)*.035,'rgba(255,250,235,A)',1*rise);
      c.globalCompositeOperation='source-over';
      // Corps de la planète.
      const appear=reduced?1:clamp01(t/1.4);
      c.globalAlpha=1;
      const body=c.createLinearGradient(0,horizon,0,h);body.addColorStop(0,'#0c1b2a');body.addColorStop(1,'#04080e');
      c.fillStyle=body;c.beginPath();c.arc(cx,cy,R,0,Math.PI*2);c.fill();
      c.save();c.beginPath();c.arc(cx,cy,R,0,Math.PI*2);c.clip();
      // Côté jour : lumière rasante venue du soleil.
      const day=c.createRadialGradient(sx,sy,0,sx,sy,w*.6);day.addColorStop(0,`rgba(120,165,200,${.42*rise})`);day.addColorStop(.4,`rgba(60,100,135,${.16*rise})`);day.addColorStop(1,'rgba(40,70,100,0)');
      c.fillStyle=day;c.fillRect(0,horizon-10,w,h-horizon+10);
      // Terres : claires côté jour, lumières de villes dorées côté nuit.
      const {points,glow}=world.current;
      const fade=Math.min(1,(now-appeared.current)/1800)*appear;
      const visible:number[]=[];
      for(const g of groups)g.length=0;
      for(let i=0;i<points.length;i++){
        const [x,y,z]=project(points[i][0],points[i][1]);
        if(z<=0||x<-2||x>w+2||y>h+2)continue;
        const lit=Math.pow(clamp01(1-Math.abs(x-sx)/(w*.5)),1.4)*rise;
        const limb=clamp01(z*4);
        const day=lit>=.3;
        const alpha=day?fade*limb*(.25+.6*lit)*(.6+.4*glow[i]):fade*limb*(.35+.65*glow[i])*(1-lit);
        if(alpha<.02)continue;
        const kind=day?0:glow[i]>.8?2:1;
        groups[kind*LEVELS+Math.min(LEVELS-1,Math.floor(alpha*LEVELS))].push(x,y);visible.push(i);
      }
      for(let g=0;g<groups.length;g++){
        const list=groups[g];if(!list.length)continue;
        const kind=Math.floor(g/LEVELS),s=kind===0?2:kind===1?1.6:2.4,half=s/2;
        c.fillStyle=kind===0?'#dfe8ee':'#ffb648';c.globalAlpha=(g%LEVELS+.5)/LEVELS;
        c.beginPath();for(let k=0;k<list.length;k+=2)c.rect(list[k]-half,list[k+1]-half,s,s);c.fill();
      }
      // Liaisons dorées entre deux terres visibles.
      if(!reduced&&t>2.5&&visible.length>40&&arcs.length<6&&Math.random()<.04){
        const a=points[visible[Math.floor(Math.random()*visible.length)]],b=points[visible[Math.floor(Math.random()*visible.length)]];
        arcs.push({from:a,to:b,born:now,life:2600+Math.random()*1600,landed:false});
      }
      c.strokeStyle='#e6b458';c.lineWidth=1.2;
      for(let i=arcs.length-1;i>=0;i--){
        const a=arcs[i],u=(now-a.born)/a.life;if(u>=1){arcs.splice(i,1);continue;}
        const head=Math.min(1,u*1.6),tail=Math.max(0,u*1.6-.6);
        if(head>=1&&!a.landed){a.landed=true;pings.push({at:a.to,born:now});}
        const [x1,y1,z1]=sphere(a.from),[x2,y2,z2]=sphere(a.to);
        const dot=Math.max(-1,Math.min(1,x1*x2+y1*y2+z1*z2)),om=Math.acos(dot);if(om<.03){arcs.splice(i,1);continue;}
        c.beginPath();let pen=false;let last:[number,number]|null=null;
        for(let k=0;k<=36;k++){const f=tail+(head-tail)*k/36;const s1=Math.sin((1-f)*om)/Math.sin(om),s2=Math.sin(f*om)/Math.sin(om);
          const up=1+.06*Math.sin(Math.PI*f)*Math.min(1,om*2);
          const X=s1*x1+s2*x2,Y=s1*y1+s2*y2,Z=s1*z1+s2*z2;
          const lat=Math.asin(Math.max(-1,Math.min(1,Z)))/RAD,lon=Math.atan2(Y,X)/RAD;
          const [px,py,pz]=project(lon,lat);const ex=cx+(px-cx)*up,ey=cy+(py-cy)*up;
          if(pz>0){if(pen)c.lineTo(ex,ey);else c.moveTo(ex,ey);pen=true;last=[ex,ey];}else pen=false;}
        c.globalAlpha=Math.sin(Math.PI*u)*.85;c.stroke();
        if(last&&head<1){c.fillStyle='#fff1d2';c.beginPath();c.arc(last[0],last[1],1.8,0,7);c.fill();}
      }
      for(let i=pings.length-1;i>=0;i--){
        const p=pings[i],u=(now-p.born)/1500;if(u>=1){pings.splice(i,1);continue;}
        const [x,y,z]=project(p.at[0],p.at[1]);if(z<=0)continue;
        c.globalAlpha=(1-u)*.8;c.beginPath();c.ellipse(x,y,2+easeOut(u)*16,(2+easeOut(u)*16)*Math.max(.25,z),0,0,7);c.stroke();
      }
      c.restore();
      // Atmosphère : halo bleu fin tout le long du limbe, doré près du soleil.
      const th=Math.max(16,h*.03);
      const haze=c.createRadialGradient(cx,cy,R-1,cx,cy,R+th);haze.addColorStop(0,'rgba(140,195,235,.42)');haze.addColorStop(.3,'rgba(100,160,215,.14)');haze.addColorStop(1,'rgba(100,160,215,0)');
      // Anneau seul : à l’intérieur du disque, le dégradé reprendrait sa première couleur.
      c.globalAlpha=appear;c.fillStyle=haze;c.beginPath();c.arc(cx,cy,R+th,0,Math.PI*2);c.arc(cx,cy,R,0,Math.PI*2,true);c.fill();
      const rim=c.createLinearGradient(0,0,w,0);const at=clamp01(sx/w);
      rim.addColorStop(0,'rgba(120,180,225,.18)');rim.addColorStop(Math.max(0,at-.25),'rgba(150,200,235,.45)');rim.addColorStop(at,`rgba(255,238,200,${.5+.5*rise})`);rim.addColorStop(Math.min(1,at+.25),'rgba(150,200,235,.45)');rim.addColorStop(1,'rgba(120,180,225,.18)');
      c.strokeStyle=rim;c.lineWidth=1.6;c.beginPath();c.arc(cx,cy,R,0,Math.PI*2);c.stroke();
      // Le soleil déborde du limbe : éclat et traînée horizontale.
      c.globalCompositeOperation='lighter';
      const sp=Math.min(h,w*.9)*.16;const spill=c.createRadialGradient(sx,sy,0,sx,sy,sp);spill.addColorStop(0,`rgba(255,226,170,${.55*rise})`);spill.addColorStop(1,'rgba(255,226,170,0)');
      c.globalAlpha=1;c.fillStyle=spill;c.fillRect(sx-sp,sy-sp,sp*2,sp*2);
      c.save();c.translate(sx,sy);c.scale(1,.03);
      const streak=c.createRadialGradient(0,0,0,0,0,w*.42);streak.addColorStop(0,`rgba(255,230,180,${.6*rise})`);streak.addColorStop(1,'rgba(255,230,180,0)');
      c.fillStyle=streak;c.fillRect(-w*.42,-w*.42,w*.84,w*.84);c.restore();
      c.globalCompositeOperation='source-over';
    };
    frame=requestAnimationFrame(draw);
    return()=>{cancelAnimationFrame(frame);window.removeEventListener('resize',resize);};
  },[]);
  return <canvas ref={canvas} className="launch-globe" aria-hidden="true"/>;
}

function sphere([lon,lat]:LonLat):[number,number,number]{const l=lon*RAD,p=lat*RAD;return [Math.cos(p)*Math.cos(l),Math.cos(p)*Math.sin(l),Math.sin(p)];}

/* ---------- Dépêche fictive qui change toutes les quelques secondes, en pied de page ---------- */
const headlines=[
  'Sommet extraordinaire : les capitales retiennent leur souffle',
  'Marchés : le baril franchit un seuil symbolique',
  'Tensions frontalières : les chancelleries appellent au calme',
  'Élections anticipées : les sondages s’affolent',
  'Grève générale annoncée dans plusieurs secteurs clés',
  'Bruxelles prépare un nouveau plan d’investissement',
  'Course aux semi-conducteurs : les alliances se redessinent',
  'Crise énergétique : les réserves de gaz au plus bas',
  'Le Conseil de sécurité convoqué en urgence',
  'Inflation : les banques centrales sous pression',
];

function Dispatch(){
  const [index,setIndex]=useState(()=>Math.floor(Math.random()*headlines.length));
  useEffect(()=>{const timer=setInterval(()=>setIndex(i=>(i+1)%headlines.length),7000);return()=>clearInterval(timer);},[]);
  return <span className="launch-dispatch" aria-hidden="true"><b>Dépêche</b><span key={index}>{headlines[index]}</span></span>;
}
