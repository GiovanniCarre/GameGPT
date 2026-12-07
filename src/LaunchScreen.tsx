import {useEffect,useRef,useState} from 'react';
import type {FeatureCollection,Position} from 'geojson';
import {ArrowLeft,Copy,FolderOpen,Trophy,Globe2,Maximize,Play,Plus,Settings2,Sparkles,Trash2,Volume2} from 'lucide-react';
import {copySave,deleteSave,listSaves,type GameSnapshot,type SaveEntry} from './useGame';
import {countryFlag} from './countryFlag';
import {AchievementGallery,achievements,readUnlocked} from './achievements';
import {onSoundSettings,playSound,setSoundSettings,soundSettings} from './sound';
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
  return <div className={`launch-screen${leaving?' leaving':''}`} role="dialog" aria-modal="true" aria-label="Menu principal">
    <GlobeBackdrop land={land}/>
    <div className="launch-shade"/>
    <div className="launch-content">
      <header className="launch-title">
        <span className="launch-emblem"><Globe2 size={30}/></span>
        <small>Simulateur géopolitique · Scénario 2026</small>
        <h1><span>Game</span><b>GPT</b></h1>
        <p>Gouvernez un pays. Négociez, réformez, résistez.</p>
      </header>
      {view==='main'&&<nav className="launch-menu" aria-label="Menu principal">
        {game?.has_game&&<button className="primary" disabled={!canContinue} onClick={()=>leave(onContinue)} autoFocus><Play size={18}/><span>Continuer<small>{game.country?.name} · {game.date}</small></span></button>}
        <button className={game?.has_game?'':'primary'} disabled={!canPlay} onClick={()=>leave(onNewGame)} autoFocus={!game?.has_game}><Plus size={18}/><span>Nouvelle partie<small>Choisir un pays · 1er janvier 2026</small></span></button>
        <button disabled={!canPlay} onClick={()=>setView('load')}><FolderOpen size={18}/><span>Charger une partie<small>Toutes vos sauvegardes</small></span></button>
        <button onClick={()=>setView('achievements')}><Trophy size={18}/><span>Succès<small>{achievements.filter(a=>readUnlocked()[a.id]).length} / {achievements.length} débloqués</small></span></button>
        <button onClick={()=>setView('settings')}><Settings2 size={18}/><span>Paramètres<small>Son, musique, affichage</small></span></button>
        <button onClick={()=>setView('credits')}><Sparkles size={18}/><span>Crédits<small>L’équipe et les sources</small></span></button>
      </nav>}
      {view==='load'&&<SavesPanel game={game} back={()=>setView('main')} load={async id=>{if(id===game?.save_slot?.id){leave(onContinue);return null;}const next=await loadSave(id);if(!next)throw new Error('Impossible de charger cette sauvegarde : elle est peut-être illisible ou d’une version incompatible.');leave(onContinue);return next;}}/>}
      {view==='achievements'&&<section className="launch-panel" aria-label="Succès"><h2><Trophy size={18}/> Succès</h2><AchievementGallery/><button className="launch-back" onClick={()=>setView('main')}><ArrowLeft size={16}/> Retour</button></section>}
      {view==='settings'&&<LaunchSettings back={()=>setView('main')}/>}
      {view==='credits'&&<Credits back={()=>setView('main')}/>}
    </div>
    <footer className="launch-footer">
      <span className={`launch-status${error?' error':canPlay?' ok':''}`}><i/>{status}{error&&<button onClick={()=>location.reload()}>Réessayer</button>}</span>
      <span>v{VERSION} · Moteur Rust local · Données Natural Earth</span>
    </footer>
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
function SavesPanel({game,back,load}:{game:GameSnapshot|null;back:()=>void;load:(id:string)=>Promise<GameSnapshot|null>}){
  const [saves,setSaves]=useState<SaveEntry[]|null>(null);
  const [failure,setFailure]=useState('');
  const [pending,setPending]=useState('');
  const [confirm,setConfirm]=useState('');
  const run=async(id:string,task:()=>Promise<SaveEntry[]|unknown>)=>{setPending(id);setFailure('');try{const result=await task();if(Array.isArray(result))setSaves(result);}catch(e){setFailure(e instanceof Error?e.message:'Opération impossible.');}finally{setPending('');setConfirm('');}};
  useEffect(()=>{void run('list',listSaves);},[]);
  const sorted=[...(saves||[])].sort((a,b)=>Number(!!b.active)-Number(!!a.active)||(b.saved_at||'').localeCompare(a.saved_at||''));
  return <section className="launch-panel launch-saves" aria-label="Charger une partie">
    <h2><FolderOpen size={18}/> Charger une partie</h2>
    {failure&&<p className="launch-error" role="alert">{failure}</p>}
    {!saves&&!failure&&<p className="launch-hint">Lecture des sauvegardes…</p>}
    {saves&&!sorted.length&&<p className="launch-hint">Aucune sauvegarde pour l’instant. Chaque nouvelle partie crée la sienne.</p>}
    <ul className="save-list">{sorted.map(save=><li key={save.id} className={save.active?'active':save.compatible===false?'outdated':''}>
      <button className="save-open" disabled={!!pending||save.compatible===false} title={save.compatible===false?'Partie jouée sur l’ancienne carte du monde : elle ne peut plus être ouverte.':undefined} onClick={()=>void run(save.id,()=>load(save.id))}>
        <span className="save-flag">{countryFlag(save.country?.code||'')||'🌐'}</span>
        <span className="save-text"><strong>{save.name}</strong><small>{save.country?.name} · {gameDate(save.date)}</small><small>{save.active?'Partie ouverte · ':save.compatible===false?'Ancienne carte · ':''}{pending===save.id?'Chargement…':save.saved_at?`Enregistrée ${savedAgo(save.saved_at)}`:'Pas encore enregistrée'}</small></span>
      </button>
      {save.active?<button className="save-action" title="Créer une copie de cette partie" aria-label="Créer une copie" disabled={!!pending} onClick={()=>void run('copy',()=>copySave())}><Copy size={16}/></button>
        :<button className={`save-action danger${confirm===save.id?' confirm':''}`} title={confirm===save.id?'Cliquer encore pour supprimer définitivement':'Supprimer'} aria-label="Supprimer" disabled={!!pending} onClick={()=>confirm===save.id?void run(save.id,()=>deleteSave(save.id)):setConfirm(save.id)}>{confirm===save.id?'Sûr ?':<Trash2 size={16}/>}</button>}
    </li>)}</ul>
    {game?.has_game&&<p className="launch-hint">La copie crée un point de sauvegarde : vous continuez dans la partie ouverte, la copie reste intacte.</p>}
    <button className="launch-back" onClick={back}><ArrowLeft size={16}/> Retour</button>
  </section>;
}

function LaunchSettings({back}:{back:()=>void}){
  const [s,setS]=useState(soundSettings());
  useEffect(()=>onSoundSettings(()=>setS(soundSettings())),[]);
  const [full,setFull]=useState(!!document.fullscreenElement);
  useEffect(()=>{const on=()=>setFull(!!document.fullscreenElement);document.addEventListener('fullscreenchange',on);return()=>document.removeEventListener('fullscreenchange',on);},[]);
  return <section className="launch-panel" aria-label="Paramètres">
    <h2><Volume2 size={18}/> Paramètres</h2>
    <label className="launch-toggle"><input type="checkbox" checked={!s.muted} onChange={e=>{setSoundSettings({muted:!e.target.checked});if(e.target.checked)setTimeout(()=>playSound('notify'),50);}}/>Son activé</label>
    <label className="launch-range">Bruitages<input type="range" min={0} max={1} step={.05} value={s.volume} disabled={s.muted} onChange={e=>setSoundSettings({volume:Number(e.target.value)})} onPointerUp={()=>playSound('notify')}/><output>{Math.round(s.volume*100)} %</output></label>
    <label className="launch-toggle"><input type="checkbox" checked={s.music} disabled={s.muted} onChange={e=>setSoundSettings({music:e.target.checked})}/>Musique d’ambiance</label>
    <label className="launch-range">Musique<input type="range" min={0} max={1} step={.05} value={s.musicVolume} disabled={s.muted||!s.music} onChange={e=>setSoundSettings({musicVolume:Number(e.target.value)})}/><output>{Math.round(s.musicVolume*100)} %</output></label>
    <button className="launch-secondary" onClick={()=>{if(document.fullscreenElement)void document.exitFullscreen();else void document.documentElement.requestFullscreen();}}><Maximize size={16}/>{full?'Quitter le plein écran':'Plein écran'}</button>
    <p className="launch-hint">Les catégories de bruitages se règlent aussi en jeu. Appuyez sur « ? » pendant la partie pour voir les raccourcis.</p>
    <button className="launch-back" onClick={back}><ArrowLeft size={16}/> Retour</button>
  </section>;
}

const credits:[string,string[]][]=[
  ['Créé par',['Giovanni Carré','&','Claude · Anthropic']],
  ['Conception et direction',['Giovanni Carré']],
  ['Programmation',['Claude · Anthropic','avec Giovanni Carré']],
  ['Simulation',['Moteur de simulation en Rust','Économie, politique, diplomatie, défense','Calendrier horaire et sauvegarde locale']],
  ['Interface',['React · TypeScript · Vite','Cartographie MapLibre GL','Icônes Lucide']],
  ['Données',['Frontières, régions et villes : Natural Earth','Profils économiques : jeux de données publics retraités localement']],
  ['Son',['Bruitages et musique synthétisés en temps réel (Web Audio)']],
  ['Avertissement',['Les dirigeants, portraits et partis sont fictifs.','Toute ressemblance avec des personnes réelles serait fortuite.','Les mécanismes simplifient volontairement la réalité.']],
  ['Merci',['À toutes celles et ceux qui testent, critiquent et rejouent.']],
];

function Credits({back}:{back:()=>void}){
  return <section className="launch-panel launch-credits" aria-label="Crédits">
    <h2><Sparkles size={18}/> Crédits</h2>
    <div className="credits-window"><div className="credits-roll">
      <p className="credits-logo">Game<b>GPT</b></p>
      {credits.map(([title,lines])=><div key={title} className="credits-block"><small>{title}</small>{lines.map(line=><span key={line}>{line}</span>)}</div>)}
      <p className="credits-end">© 2026 · Giovanni Carré & Claude</p>
    </div></div>
    <button className="launch-back" onClick={back}><ArrowLeft size={16}/> Retour</button>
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

type Arc={from:LonLat;to:LonLat;born:number;life:number};

function GlobeBackdrop({land}:{land:FeatureCollection|null}){
  const canvas=useRef<HTMLCanvasElement>(null);
  const points=useRef<LonLat[]>([]);
  const appeared=useRef(0);
  useEffect(()=>{points.current=landPoints(land);appeared.current=performance.now();},[land]);
  useEffect(()=>{
    const el=canvas.current;if(!el)return;
    const c=el.getContext('2d');if(!c)return;
    const css=getComputedStyle(document.documentElement);
    const accent=css.getPropertyValue('--color-accent').trim()||'#c49a46';
    const blue=css.getPropertyValue('--data-us').trim()||'#448ff0';
    const reduced=matchMedia('(prefers-reduced-motion: reduce)').matches;
    let w=0,h=0,dpr=1,frame=0;
    const stars=Array.from({length:140},()=>({x:Math.random(),y:Math.random(),r:Math.random()*1.2+.2,p:Math.random()*6}));
    const arcs:Arc[]=[];
    const resize=()=>{dpr=Math.min(2,devicePixelRatio||1);w=el.clientWidth;h=el.clientHeight;el.width=w*dpr;el.height=h*dpr;};
    resize();window.addEventListener('resize',resize);
    const tilt=-18*RAD,sinT=Math.sin(tilt),cosT=Math.cos(tilt);
    const draw=(now:number)=>{
      c.setTransform(dpr,0,0,dpr,0,0);c.clearRect(0,0,w,h);
      // Étoiles scintillantes.
      for(const s of stars){c.globalAlpha=.25+.25*Math.sin(now/900+s.p);c.fillStyle='#fff';c.beginPath();c.arc(s.x*w,s.y*h,s.r,0,7);c.fill();}
      const wide=w>900;
      const R=Math.min(wide?h*.42:h*.3,wide?w*.32:w*.48);
      const cx=wide?w*.68:w*.5,cy=wide?h*.52:h*.3;
      const rot=(reduced?0:now/1000*6)*RAD;
      const project=(lon:number,lat:number):[number,number,number]=>{
        const l=lon*RAD+rot,p=lat*RAD,cp=Math.cos(p),sp=Math.sin(p),cl=Math.cos(l);
        return [cx+R*cp*Math.sin(l),cy-R*(cosT*sp-sinT*cp*cl),sinT*sp+cosT*cp*cl];
      };
      // Halo et sphère.
      c.globalAlpha=1;
      const halo=c.createRadialGradient(cx,cy,R*.85,cx,cy,R*1.35);halo.addColorStop(0,'rgba(68,143,240,.22)');halo.addColorStop(1,'rgba(68,143,240,0)');
      c.fillStyle=halo;c.beginPath();c.arc(cx,cy,R*1.35,0,7);c.fill();
      const body=c.createRadialGradient(cx-R*.35,cy-R*.4,R*.1,cx,cy,R);body.addColorStop(0,'rgba(52,78,97,.55)');body.addColorStop(1,'rgba(10,20,32,.9)');
      c.fillStyle=body;c.beginPath();c.arc(cx,cy,R,0,7);c.fill();
      // Graticule.
      c.strokeStyle='rgba(255,255,255,.07)';c.lineWidth=1;
      const line=(pts:[number,number,number][])=>{c.beginPath();let pen=false;for(const [x,y,z] of pts){if(z>0){if(pen)c.lineTo(x,y);else c.moveTo(x,y);pen=true;}else pen=false;}c.stroke();};
      for(let lon=-180;lon<180;lon+=20){const pts:[number,number,number][]=[];for(let lat=-90;lat<=90;lat+=4)pts.push(project(lon,lat));line(pts);}
      for(let lat=-60;lat<=60;lat+=20){const pts:[number,number,number][]=[];for(let lon=-180;lon<=180;lon+=4)pts.push(project(lon,lat));line(pts);}
      // Terres en points, apparition en fondu.
      const fade=Math.min(1,(now-appeared.current)/1500);
      c.fillStyle=blue;
      for(const [lon,lat] of points.current){const [x,y,z]=project(lon,lat);if(z<=0)continue;c.globalAlpha=fade*(.25+.6*z);c.fillRect(x-.8,y-.8,1.6,1.6);}
      // Liaisons diplomatiques animées entre deux terres.
      const pool=points.current;
      if(!reduced&&pool.length>50&&arcs.length<7&&Math.random()<.04)arcs.push({from:pool[Math.floor(Math.random()*pool.length)],to:pool[Math.floor(Math.random()*pool.length)],born:now,life:2600+Math.random()*1800});
      for(let i=arcs.length-1;i>=0;i--){
        const a=arcs[i],t=(now-a.born)/a.life;if(t>=1){arcs.splice(i,1);continue;}
        const head=Math.min(1,t*1.6),tail=Math.max(0,t*1.6-.6);
        const [x1,y1,z1]=sphere(a.from),[x2,y2,z2]=sphere(a.to);
        const dot=Math.max(-1,Math.min(1,x1*x2+y1*y2+z1*z2)),om=Math.acos(dot);if(om<.05){arcs.splice(i,1);continue;}
        c.strokeStyle=accent;c.lineWidth=1.4;c.beginPath();let pen=false;let last:[number,number,number]|null=null;
        for(let k=0;k<=40;k++){const f=tail+(head-tail)*k/40;const s1=Math.sin((1-f)*om)/Math.sin(om),s2=Math.sin(f*om)/Math.sin(om);
          const lift=1+.18*Math.sin(Math.PI*f)*Math.min(1,om);
          const X=(s1*x1+s2*x2)*lift,Y=(s1*y1+s2*y2)*lift,Z=(s1*z1+s2*z2)*lift;
          const lat=Math.asin(Math.max(-1,Math.min(1,Z/lift)))/RAD,lon=Math.atan2(Y,X)/RAD;
          const [px,py,pz]=project(lon,lat);const sx=cx+(px-cx)*lift,sy=cy+(py-cy)*lift;
          if(pz>-.15){if(pen)c.lineTo(sx,sy);else c.moveTo(sx,sy);pen=true;last=[sx,sy,pz];}else pen=false;}
        c.globalAlpha=Math.sin(Math.PI*t)*.9;c.stroke();
        if(last&&head<1){c.fillStyle=accent;c.beginPath();c.arc(last[0],last[1],2.4,0,7);c.fill();}
      }
      // Liseré lumineux.
      c.globalAlpha=1;c.strokeStyle='rgba(196,154,70,.35)';c.lineWidth=1.2;c.beginPath();c.arc(cx,cy,R,0,7);c.stroke();
      frame=requestAnimationFrame(draw);
    };
    frame=requestAnimationFrame(draw);
    return()=>{cancelAnimationFrame(frame);window.removeEventListener('resize',resize);};
  },[]);
  return <canvas ref={canvas} className="launch-globe" aria-hidden="true"/>;
}

function sphere([lon,lat]:LonLat):[number,number,number]{const l=lon*RAD,p=lat*RAD;return [Math.cos(p)*Math.cos(l),Math.cos(p)*Math.sin(l),Math.sin(p)];}
