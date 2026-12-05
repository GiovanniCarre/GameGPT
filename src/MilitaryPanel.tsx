import {useEffect,useState} from 'react';
import {StrategicPanel} from './StrategicPanel';
import {defenseSection} from './DefenseNavigation';
import {MilitaryManagement} from './MilitaryManagement';
import {ArmyManagement} from './ArmyManagement';
import type {GameSnapshot} from './useGame';
import type {Act,RegionOption} from './nation';

export function MilitaryPanel({game,page,regions,busy,act,onMap,onCabinet,onPeace}:{game:GameSnapshot;page:string;regions:RegionOption[];busy:boolean;act:Act;onMap:(region?:number)=>void;onCabinet:()=>void;onPeace:()=>void}){
 const [tab,setTab]=useState(page);
 useEffect(()=>setTab(page),[page]);
 if(!game.nation?.operations?.initialized)return <p>Le moteur militaire sera disponible après le prochain lancement du jeu.</p>;
 const armyContent=tab==='doctrine'?undefined:<ArmyManagement game={game} busy={busy} act={act}/>;
 const army=<MilitaryManagement game={game} regions={regions} busy={busy} act={act} onCabinet={onCabinet} variant="army" initialPage={page}/>;
 const arsenal=<MilitaryManagement game={game} regions={regions} busy={busy} act={act} onCabinet={onCabinet} variant="arsenal" initialPage={page}/>;
 return <StrategicPanel game={game} page={tab==='peace'?'peace':defenseSection(tab)} regions={regions} busy={busy} act={act} onMap={()=>onMap()} onPeace={onPeace} onPageSelect={setTab} armyContent={armyContent} extraArmy={army} extraEquipment={arsenal}/>;
}
