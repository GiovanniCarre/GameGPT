import type {GameSnapshot} from './useGame';
import type {OperationDecision} from './operations';
import {armyColors} from './zones';
import './army-bar.css';

type Props={
  game:GameSnapshot;
  /** Divisions nationales sélectionnées hors armée (Maj+clic, Maj+glisser). */
  loose:number[];
  selectedArmy:number|null;
  busy:boolean;
  order:(decision:OperationDecision)=>Promise<unknown>;
  select:(army:number|null)=>void;
  countryName:(code:string)=>string;
};

/** Barre des armées (vue Militaire) : former une armée avec la sélection, la choisir, l’affecter ou la dissoudre. */
export function ArmyBar({game,loose,selectedArmy,busy,order,select,countryName}:Props){
  const o=game.nation?.operations,code=game.country?.code;
  if(!o?.initialized||!code)return null;
  const armies=(o.armies||[]).filter(a=>a.country===code);
  const members=(id:number)=>o.groups.filter(g=>g.army===id&&g.status!=='destroyed');
  const current=armies.find(a=>a.id===selectedArmy);
  const plural=(n:number)=>n>1?'s':'';
  return <div className="army-bar" role="toolbar" aria-label="Armées">
    {armies.map(a=>{const list=members(a.id);return <div key={a.id} className={`army-chip${a.id===selectedArmy?' active':''}`} style={{['--army' as string]:armyColors[a.color%armyColors.length]}}>
      <button type="button" className="army-chip-main" onClick={()=>select(a.id===selectedArmy?null:a.id)} title={a.id===selectedArmy?'Désélectionner':'Sélectionner l’armée'}>
        <i/><span><strong>{a.name}</strong><small>{list.length} division{plural(list.length)} · {a.front?`frontière ${countryName(a.front)}`:'sans affectation'}</small></span>
      </button>
      {selectedArmy==null&&loose.length>0&&<button type="button" className="army-chip-add" disabled={busy} title={`Ajouter ${loose.length} division${plural(loose.length)} à ${a.name}`} onClick={()=>void order({kind:'join_army',army:a.id,groups:loose})}>+</button>}
    </div>;})}
    {selectedArmy==null&&loose.length>0&&<button type="button" className="army-new" disabled={busy} onClick={()=>void order({kind:'create_army',groups:loose})}>Nouvelle armée · {loose.length} division{plural(loose.length)}</button>}
    {current&&<div className="army-actions">
      <span>Clic gauche près d’une frontière : l’armée la tient. Clic droit sur une zone : déplacement ou attaque.</span>
      {current.front&&<button type="button" disabled={busy} onClick={()=>void order({kind:'assign_army',army:current.id,country:null})}>Lever l’affectation</button>}
      <button type="button" disabled={busy} onClick={()=>{void order({kind:'disband_army',army:current.id});select(null);}}>Dissoudre</button>
    </div>}
    {!armies.length&&!loose.length&&<span className="army-hint">Maj+glisser pour sélectionner des divisions, puis « Nouvelle armée ».</span>}
  </div>;
}
