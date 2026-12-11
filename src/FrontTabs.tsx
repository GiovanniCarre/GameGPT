import type {GameSnapshot} from './useGame';
import type {Point} from './operations';
import {countryFlag} from './countryFlag';
import {countryNameFor} from './countryNames';

export type FrontTarget={campaign:number;enemy:string;label:string;position:Point};

/** Points chauds des guerres du joueur : assauts de province en cours d’abord, sinon premier affrontement ou objectif. */
export function frontTargets(game:GameSnapshot|null):FrontTarget[]{
  const o=game?.nation?.operations,player=game?.country?.code;
  if(!o?.initialized||!player)return [];
  return o.campaigns.filter(c=>c.active&&(c.a===player||c.b===player)).flatMap(c=>{
    const enemy=c.a===player?c.b:c.a;
    const sieges=(o.battles||[]).filter(b=>b.campaign===c.id&&b.status==='active').sort((a,b)=>a.started_hour-b.started_hour);
    if(sieges.length)return sieges.map(b=>({campaign:c.id,enemy,label:`Assaut sur ${b.name}`,position:b.position}));
    return [{campaign:c.id,enemy,label:c.region_name,position:(c.first_action||c.objective) as Point}];
  });
}

export function FrontTabs({game,targets,go}:{game:GameSnapshot;targets:FrontTarget[];go:(target:FrontTarget)=>void}){
  const campaigns=[...new Map(targets.map(t=>[t.campaign,t])).values()];
  if(!campaigns.length)return null;
  return <nav className="front-tabs" aria-label="Fronts actifs">
    <small>Fronts · touche F</small>
    {campaigns.map(first=>{
      const own=targets.filter(t=>t.campaign===first.campaign);
      return <div key={first.campaign} className="front-tab">
        <button className="front-tab-war" onClick={()=>go(first)} title="Centrer la carte sur ce front"><span>{countryFlag(first.enemy)}</span>{countryNameFor(game,first.enemy)}{own.length>1&&<b>{own.length}</b>}</button>
        {own.length>1&&<div className="front-tab-list">{own.map(t=><button key={t.label} onClick={()=>go(t)}>{t.label}</button>)}</div>}
      </div>;
    })}
  </nav>;
}

export const shortcuts:[string,string][]=[
  ['Espace','Pause / reprendre'],['1 · 2 · 3 · 4','Vitesse ×1 · ×8 · ×24 · ×168'],['N','Avancer d’une heure (en pause)'],
  ['C · E · D · M','Carte classique · économique · diplomatique · militaire'],['F','Front suivant (carte militaire)'],
  ['+ · −','Zoom'],['W','Vue mondiale'],['/','Rechercher un lieu'],['S','Couper / activer les sons'],['Échap','Désélectionner, fermer'],['?','Afficher cette aide'],
];
export function ShortcutHelp({close}:{close:()=>void}){
  return <div className="shortcut-shade" onMouseDown={event=>{if(event.target===event.currentTarget)close();}}><section className="shortcut-help" role="dialog" aria-label="Raccourcis clavier"><h2>Raccourcis clavier</h2><dl>{shortcuts.map(([key,label])=><div key={key}><dt>{key.split(' · ').map(k=><kbd key={k}>{k}</kbd>)}</dt><dd>{label}</dd></div>)}</dl><button onClick={close}>Fermer</button></section></div>;
}
