import {MilitaryIcon} from './MilitaryIcon';
import type {GameSnapshot} from './useGame';
import type {Act} from './nation';
import {branches,troopCount,nearby,operationStatus,missionLabels,movementSpeed,airActivity,strikeActivity,type MilitaryEntity} from './operations';
import {decimal,hourDate} from './economy';
import {useState} from 'react';

export function MilitarySelection({game,entity,commandGroup,busy,act,quantity,setQuantity,pick,manage,close}:{game:GameSnapshot;entity:MilitaryEntity;commandGroup:number|null;busy:boolean;act:Act;quantity:number;setQuantity:(value:number)=>void;pick:(entity:MilitaryEntity)=>void;manage:()=>void;close:()=>void}) {
 const [airTarget,setAirTarget]=useState('');
 const o=game.nation!.operations!,code=game.country!.code;
 const item=entity.kind==='base'?o.bases.find(b=>b.id===entity.id):entity.kind==='city'?o.cities.find(c=>c.id===entity.id):o.groups.find(g=>g.id===entity.id);
 if(!item)return null;
 const group=entity.kind==='group'?o.groups.find(g=>g.id===entity.id):undefined;
 const active=o.groups.find(g=>g.id===commandGroup&&g.country===code&&g.status!=='destroyed');
 const city=entity.kind==='city'?o.cities.find(c=>c.id===entity.id):undefined;
 const controller=city?.controlled_by||item.country;
 const own=controller===code,arsenal=o.arsenals.find(a=>a.country===code);
 const country=own?game.country!.name:game.nation!.relations.find(r=>r.code===controller)?.name||controller;
 const battle=city?o.battles?.find(b=>b.city===city.id&&b.status==='active'):undefined;
 const activity=group&&(strikeActivity(group,o,game.elapsed_hours)??(group.branch==='air'?airActivity(group,o,game.elapsed_hours):undefined));
 const region=group?.destination_region==null?undefined:game.nation!.controls.find(r=>r.region_id===group.destination_region)?.name;
 const stationed=entity.kind==='base'?o.groups.filter(g=>g.country===item.country&&g.status!=='destroyed'&&nearby(g.position,item.position)):[];
 const enemies=new Set(o.campaigns.filter(c=>c.active&&(c.a===code||c.b===code)).map(c=>c.a===code?c.b:c.a));
 const aircraft=o.groups.filter(g=>enemies.has(g.country)&&g.branch==='air'&&g.status!=='destroyed'&&g.equipment>0);
 const target=aircraft.find(g=>String(g.id)===airTarget);
 return <aside className="tactical-strip" aria-label="Sélection militaire">
  <div className="tactical-identity"><strong><MilitaryIcon kind={group?.branch||entity.kind} size={28}/> {item.name}</strong><small>{group?`${branches[group.branch]} · `:''}{country}{group?` · ${troopCount(group.personnel)} militaires`:''}{group&&group.branch!=='infantry'?` · ${decimal(group.equipment,0)} engins`:''}</small></div>
  {group&&<><span className="tactical-state">{activity?.label||(group.status==='attacking'?'⚔ Attaque':operationStatus[group.status]||group.status)}{group.ready_hour>game.elapsed_hours?` · ${hourDate(group.ready_hour)}`:''} · {movementSpeed[group.branch]??3} km/h maximum{group.branch!=='air'?' · progression ralentie au contact':''}</span>{activity&&<small>{activity.detail}</small>}{own&&<div className="tactical-buttons"><button disabled={busy} onClick={()=>void act({action:'operations',decision:{kind:'stop',group:group.id}})}>Arrêter</button>{!group.automatic&&<button disabled={busy} onClick={()=>void act({action:'operations',decision:{kind:'automatic',group:group.id,enabled:true}})}>Mode automatique</button>}</div>}</>}
  {entity.kind==='base'&&<><span>Intégrité {decimal(o.bases.find(b=>b.id===entity.id)!.health,0)} %</span><div className="garrison-chips">{stationed.map(g=><button key={g.id} onClick={()=>pick({kind:'group',id:g.id})} title={g.name}><MilitaryIcon kind={g.branch}/> {branches[g.branch]} <b>{troopCount(g.personnel)}</b></button>)}{!stationed.length&&<small>Aucune garnison sur place.</small>}</div>{own&&<button onClick={manage}>Équiper la base</button>}</>}
  {city&&<><span>{troopCount(city.population)} habitants · dégâts {decimal(city.damage,0)} %</span><strong className="city-control-state">{battle?`⚔ En combats · assaut ${Math.round(battle.siege_hours/24*100)} %`:controller!==city.country?`⚑ Occupée par ${country}`:`◎ Ville de ${country}`}{city.occupied_since!=null?` depuis le ${hourDate(city.occupied_since)} UTC`:''}</strong>{controller!==city.country&&<small>Pays souverain : {game.nation!.relations.find(r=>r.code===city.country)?.name||(city.country===code?game.country!.name:city.country)}. L’occupation devient une annexion uniquement par traité.</small>}</>}
  {group?.destination&&<small>→ {region||(group.destination_region==null?'Destination en mer':`Province n° ${group.destination_region}`)} · {group.automatic?'Commandement automatique':'Ordre manuel'}</small>}
  {group&&<small>Organisation {decimal((group.organization??1)*100,0)} % · effectif {decimal(group.personnel/Math.max(1,group.nominal)*100,0)} % du groupe initial</small>}
  {group?.automatic&&group.ai_plan&&<small title={group.ai_plan.reason}><b>{missionLabels[group.ai_plan.mission]||group.ai_plan.mission}</b> · {group.ai_plan.reason}</small>}
  {group&&(!game.running?<small>⏸ Jeu en pause : reprenez le temps pour déplacer les unités.</small>:group.status==='awaiting_fuel'?<small>Déplacement bloqué : augmentez les réserves de carburant dans Défense → Doctrine et ravitaillement.</small>:null)}
  {active&&['missile','air','navy'].includes(active.branch)&&<label className="tactical-salvo">Salve <input aria-label="Nombre de missiles par salve" type="number" min={1} max={50} value={quantity} onChange={ev=>setQuantity(Math.max(1,Math.min(50,Number(ev.target.value)||1)))}/><small>{arsenal?.missiles||0} missiles disponibles</small><button onClick={manage}>Acheter des missiles</button></label>}
  {active&&['missile','air','navy'].includes(active.branch)&&<div className="tactical-air-target"><label>Frapper des avions ennemis <select aria-label="Groupe aérien ennemi" value={target?airTarget:''} onChange={ev=>setAirTarget(ev.target.value)}><option value="">Choisir une cible</option>{aircraft.map(g=><option key={g.id} value={g.id}>{game.nation!.relations.find(r=>r.code===g.country)?.name||g.country} · {g.name} · {decimal(g.equipment,0)} avions</option>)}</select></label><button disabled={busy||!target} onClick={()=>{if(target)void act({action:'operations',decision:{kind:'attack',group:active.id,target_kind:'group',target_id:target.id,quantity}});}}>Tirer sur ces avions</button><small>Portée et interceptions vérifiées par le moteur.</small></div>}
  {group?.branch==='anti_missile'&&own&&<small>{arsenal?.missiles||0} missiles en réserve commune · défense automatique à 250 km <button onClick={manage}>Acheter des missiles</button></small>}
  <small className="tactical-hint">{active?'Clic droit sur une destination pour déplacer le groupe ou sur une cible ennemie pour attaquer. Clic gauche sur l’unité ou Échap pour désélectionner.':'Sélectionnez une de vos unités pour lui donner un ordre.'}</small>
  <button className="tactical-dismiss" onClick={close}>Désélectionner</button>
 </aside>;
}


