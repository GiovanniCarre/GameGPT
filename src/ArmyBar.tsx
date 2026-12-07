import {useEffect,useState} from 'react';
import type {GameSnapshot} from './useGame';
import type {OperationDecision} from './operations';
import {armyColors} from './zones';
import {countryFlag} from './countryFlag';
import './army-bar.css';

type Props={
  game:GameSnapshot;
  /** Divisions nationales sélectionnées (rectangle au clic gauche, clic ou Maj+clic sur un pion). */
  loose:number[];
  selectedArmy:number|null;
  busy:boolean;
  /** Pays voisins par la terre : les fronts auxquels une armée peut être affectée. */
  borders:string[];
  order:(decision:OperationDecision)=>Promise<unknown>;
  select:(army:number|null)=>void;
  assign:(army:number,country:string|null)=>void;
  /** Offensive (true) ou défense (false) de l’armée sur son front. */
  attack:(army:number,enabled:boolean)=>void;
  preview:(country:string|null)=>void;
  countryName:(code:string)=>string;
};

/** Barre des armées (vue Militaire) : la liste des armées, « + » pour en former une avec la sélection,
 *  et la barre d’actions de l’armée choisie (affectation à un front, dissolution). */
export function ArmyBar({game,loose,selectedArmy,busy,borders,order,select,assign,attack,preview,countryName}:Props){
  const [menu,setMenu]=useState(false);
  useEffect(()=>{setMenu(false);preview(null);},[selectedArmy]);
  const o=game.nation?.operations,code=game.country?.code;
  if(!o?.initialized||!code)return null;
  const armies=(o.armies||[]).filter(a=>a.country===code);
  const members=(id:number)=>o.groups.filter(g=>g.army===id&&g.status!=='destroyed');
  const free=o.groups.filter(g=>g.country===code&&g.army==null&&g.status!=='destroyed'&&(g.branch==='infantry'||g.branch==='armor')).length;
  const current=armies.find(a=>a.id===selectedArmy);
  const plural=(n:number)=>n>1?'s':'';
  // Fronts en guerre d’abord, puis les autres voisins par ordre alphabétique.
  const enemies=new Set(o.campaigns.filter(c=>c.active&&(c.a===code||c.b===code)).map(c=>c.a===code?c.b:c.a));
  const fronts=[...borders].sort((a,b)=>Number(enemies.has(b))-Number(enemies.has(a))||countryName(a).localeCompare(countryName(b),'fr'));
  const pick=(country:string|null)=>{if(!current)return;setMenu(false);preview(null);if((current.front??null)!==country)assign(current.id,country);};
  return <div className="army-dock">
    {current&&<div className="army-actions" role="toolbar" aria-label={`Actions de ${current.name}`} style={{['--army' as string]:armyColors[current.color%armyColors.length]}}>
      <strong><i/>{current.name}</strong>
      <small>{members(current.id).length} division{plural(members(current.id).length)}</small>
      <div className="army-assign">
        <button type="button" className="army-action" disabled={busy} aria-expanded={menu} onClick={()=>setMenu(v=>!v)}>
          Affectation : {current.front?<>{countryFlag(current.front)} {countryName(current.front)}</>:'aucune'} ▾
        </button>
        {menu&&<div className="army-front-menu" role="menu" onMouseLeave={()=>preview(null)}>
          <header>Choisir un front</header>
          {fronts.length?fronts.map(c=><button key={c} type="button" role="menuitem" className={c===current.front?'active':''} onMouseEnter={()=>preview(c)} onFocus={()=>preview(c)} onClick={()=>pick(c)}>
            <span>{countryFlag(c)}</span><span>Frontière {countryName(c)}</span>{enemies.has(c)&&<em>en guerre</em>}
          </button>):<p>Aucune frontière terrestre.</p>}
          {current.front&&<button type="button" role="menuitem" className="army-front-none" onMouseEnter={()=>preview(null)} onClick={()=>pick(null)}>Lever l’affectation</button>}
        </div>}
      </div>
      {current.front&&(()=>{const war=enemies.has(current.front??'');const on=!!current.offensive;
        return <button type="button" className={`army-action offensive${on?' on':''}`} disabled={busy||(!on&&!war)} aria-pressed={on}
          title={on?'Repasser en défense : l’armée tient sa frontière sans attaquer':war?'L’armée attaque le long de toute sa frontière, là où elle a l’avantage, et suit le front':'Offensive possible seulement contre un pays avec lequel vous êtes en guerre'}
          onClick={()=>attack(current.id,!on)}>{on?'⚔ Offensive en cours':'⚔ Offensive'}</button>;})()}
      <button type="button" className="army-action danger" disabled={busy} onClick={()=>{void order({kind:'disband_army',army:current.id});select(null);}}>Dissoudre</button>
      <button type="button" className="army-close" title="Désélectionner (Échap)" onClick={()=>select(null)}>×</button>
    </div>}
    <div className="army-bar" role="toolbar" aria-label="Armées">
      {armies.map(a=>{const list=members(a.id);return <div key={a.id} className={`army-chip${a.id===selectedArmy?' active':''}`} style={{['--army' as string]:armyColors[a.color%armyColors.length]}}>
        <button type="button" className="army-chip-main" onClick={()=>select(a.id===selectedArmy?null:a.id)} title={a.id===selectedArmy?'Désélectionner':'Sélectionner l’armée'}>
          <i/><span><strong>{a.name}</strong><small>{list.length} division{plural(list.length)} · {a.front?`${a.offensive?'⚔ ':''}${countryFlag(a.front)} ${countryName(a.front)}`:'sans affectation'}</small></span>
        </button>
        {selectedArmy==null&&loose.length>0&&<button type="button" className="army-chip-add" disabled={busy} title={`Ajouter ${loose.length} division${plural(loose.length)} à ${a.name}`} onClick={()=>void order({kind:'join_army',army:a.id,groups:loose})}>+</button>}
      </div>;})}
      {!armies.length&&<span className="army-hint">Aucune armée. Glissez au clic gauche sur la carte pour sélectionner des divisions, puis « + ».</span>}
      {free>0&&<span className="army-free" title="Divisions hors de toute armée : elles restent sous vos ordres directs.">{free} division{plural(free)} sans armée</span>}
      <button type="button" className="army-new" disabled={busy||selectedArmy!=null||!loose.length}
        title={loose.length&&selectedArmy==null?`Former une armée avec ${loose.length} division${plural(loose.length)}`:'Sélectionnez des divisions (glisser au clic gauche), puis + pour former une armée'}
        onClick={()=>void order({kind:'create_army',groups:loose})}>+{loose.length&&selectedArmy==null?<small>{loose.length}</small>:null}</button>
    </div>
  </div>;
}
