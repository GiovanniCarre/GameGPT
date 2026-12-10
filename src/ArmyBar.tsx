import {useEffect} from 'react';
import type {GameSnapshot} from './useGame';
import {isGround,type OperationDecision} from './operations';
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
  /** Mode « désigner une frontière » : la frontière se choisit d’un clic sur la carte. */
  picking:boolean;
  setPicking:(value:boolean)=>void;
  order:(decision:OperationDecision)=>Promise<unknown>;
  select:(army:number|null)=>void;
  assign:(army:number,country:string|null)=>void;
  /** Offensive (true) ou défense (false) de l’armée sur son front. */
  attack:(army:number,enabled:boolean)=>void;
  countryName:(code:string)=>string;
};

/** Barre des armées (vue Militaire) : la liste des armées, « + » pour en former une avec la sélection,
 *  et la barre d’actions de l’armée choisie (désignation d’un front sur la carte, offensive, dissolution). */
export function ArmyBar({game,loose,selectedArmy,busy,borders,picking,setPicking,order,select,assign,attack,countryName}:Props){
  const o=game.nation?.operations,code=game.country?.code;
  const armies=(o?.armies||[]).filter(a=>a.country===code);
  const current=armies.find(a=>a.id===selectedArmy);
  const canPick=!busy&&borders.length>0&&(!!current||loose.length>0);
  // Raccourci A : désigner une frontière ; Échap : annuler la désignation (avant tout autre usage d’Échap).
  useEffect(()=>{
    const keydown=(event:KeyboardEvent)=>{
      const target=event.target as HTMLElement|null;
      if(event.ctrlKey||event.metaKey||event.altKey||target?.closest('input,textarea,select,[contenteditable=true]'))return;
      if(event.key==='Escape'&&picking){event.preventDefault();event.stopImmediatePropagation();setPicking(false);return;}
      if(event.key.toLowerCase()==='a'&&(picking||canPick)){event.preventDefault();setPicking(!picking);}
    };
    window.addEventListener('keydown',keydown,true);return()=>window.removeEventListener('keydown',keydown,true);
  },[picking,canPick,setPicking]);
  if(!o?.initialized||!code)return null;
  const members=(id:number)=>o.groups.filter(g=>g.army===id&&g.status!=='destroyed');
  const free=o.groups.filter(g=>g.country===code&&g.army==null&&g.status!=='destroyed'&&isGround(g.branch)).length;
  const plural=(n:number)=>n>1?'s':'';
  const enemies=new Set(o.campaigns.filter(c=>c.active&&(c.a===code||c.b===code)).map(c=>c.a===code?c.b:c.a));
  const pickButton=(label:string)=><button type="button" className={`army-action army-pick${picking?' on':''}`} disabled={!picking&&!canPick} aria-pressed={picking}
    title={borders.length?'Cliquez ensuite sur la frontière visée, directement sur la carte (raccourci A)':'Aucune frontière terrestre'} onClick={()=>setPicking(!picking)}>
    <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="5.2"/><path d="M8 0v4M8 12v4M0 8h4M12 8h4"/></svg>{picking?'Annuler':label}<kbd>A</kbd>
  </button>;
  return <div className="army-dock">
    {picking&&<div className="army-targeting" role="status" style={{['--army' as string]:current?armyColors[current.color%armyColors.length]:'#ffd27a'}}>
      <span className="army-targeting-reticle" aria-hidden="true"/>
      <span><strong>Désignez une frontière</strong><small>Survolez la carte puis cliquez sur la frontière à tenir · clic droit ou Échap pour annuler</small></span>
    </div>}
    {!current&&loose.length>0&&<div className="army-actions" role="toolbar" aria-label="Actions des divisions sélectionnées">
      <strong><i/>Sélection</strong>
      <small>{loose.length} division{plural(loose.length)} · clic droit sur une armée pour les affecter</small>
      {pickButton('Affecter à une frontière')}
    </div>}
    {current&&<div className="army-actions" role="toolbar" aria-label={`Actions de ${current.name}`} style={{['--army' as string]:armyColors[current.color%armyColors.length]}}>
      <strong><i/>{current.name}</strong>
      <small>{members(current.id).length} division{plural(members(current.id).length)}</small>
      {current.front?<span className={`army-front-tag${enemies.has(current.front)?' war':''}`} title={enemies.has(current.front)?'Frontière d’un pays en guerre avec vous':'Frontière tenue en défense'}>
        <span>{countryFlag(current.front)}</span>{countryName(current.front)}
        <button type="button" disabled={busy} title="Lever l’affectation" aria-label="Lever l’affectation" onClick={()=>assign(current.id,null)}>×</button>
      </span>:<span className="army-front-tag none">Sans affectation</span>}
      {pickButton(current.front?'Changer de frontière':'Affecter à une frontière')}
      {current.front&&(()=>{const war=enemies.has(current.front??'');const on=!!current.offensive;
        return <button type="button" className={`army-action offensive${on?' on':''}`} disabled={busy||(!on&&!war)} aria-pressed={on}
          title={on?'En guerre, l’armée attaque d’elle-même là où elle a l’avantage et suit le front. Cliquer pour la tenir en défense':war?'Défense imposée : cliquer pour relancer l’offensive et suivre le front':'En paix, l’armée tient la frontière ; elle passera à l’offensive si la guerre éclate'}
          onClick={()=>attack(current.id,!on)}>{on?'⚔ Offensive en cours':'⚔ Offensive'}</button>;})()}
      {(()=>{const on=current.reinforce_from!=null;
        return <button type="button" className={`army-action reinforce${on?' on':''}`} disabled={busy} aria-pressed={on}
          title={on?'Les nouvelles divisions terrestres rejoignent cette armée dès leur formation. Cliquer pour arrêter':'Verser automatiquement les prochaines divisions levées dans cette armée (une seule armée à la fois)'}
          onClick={()=>void order({kind:'army_reinforce',army:current.id,enabled:!on})}>{on?'＋ Recrues : oui':'＋ Recrues'}</button>;})()}
      <button type="button" className="army-action danger" disabled={busy} onClick={()=>{void order({kind:'disband_army',army:current.id});select(null);}}>Dissoudre</button>
      <button type="button" className="army-close" title="Désélectionner (Échap)" onClick={()=>select(null)}>×</button>
    </div>}
    <div className="army-bar" role="toolbar" aria-label="Armées">
      {armies.map(a=>{const list=members(a.id);return <div key={a.id} className={`army-chip${a.id===selectedArmy?' active':''}`} style={{['--army' as string]:armyColors[a.color%armyColors.length]}} onContextMenu={event=>{event.preventDefault();if(!busy&&selectedArmy==null&&loose.length>0)void order({kind:'join_army',army:a.id,groups:loose});}}>
        <button type="button" className="army-chip-main" onClick={()=>select(a.id===selectedArmy?null:a.id)} title={loose.length&&selectedArmy==null?`Clic droit : affecter ${loose.length} division${plural(loose.length)} à ${a.name}`:a.id===selectedArmy?'Désélectionner':'Sélectionner l’armée'}>
          <i/><span><strong>{a.name}</strong><small>{list.length} division{plural(list.length)}{a.reinforce_from!=null?' · ＋ recrues':''} · {a.front?`${a.offensive?'⚔ ':''}${countryFlag(a.front)} ${countryName(a.front)}`:'sans affectation'}</small></span>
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
