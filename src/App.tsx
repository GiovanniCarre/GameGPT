import {nationalAtlas} from './territoryAtlas';
import {WarReport,liveWarBriefing} from './WarReport';
import {useGameSounds} from './useGameSounds';
import {FrontTabs,ShortcutHelp,frontTargets,type FrontTarget} from './FrontTabs';
import {setSoundSettings,soundSettings} from './sound';
import {CountryActions,CountryActionDialog,type CountryContext,type CountryAction} from './CountryActions';
import {branches,isGround,type MilitaryEntity,type OperationDecision,type TacticalOrder} from './operations';
import {armyColors,loadZones,type ZoneAtlas} from './zones';
import {ArmyBar} from './ArmyBar';
import {countryFlag} from './countryFlag';
import './operations.css';
import { lazy, Suspense, useCallback, useEffect, useMemo, useRef, useState } from 'react';
// Les fenêtres de gestion sont chargées à la première ouverture : la carte démarre plus vite.
const PeaceNegotiation=lazy(()=>import('./PeaceNegotiation').then(m=>({default:m.PeaceNegotiation})));
const StrategicPanel=lazy(()=>import('./StrategicPanel').then(m=>({default:m.StrategicPanel})));
const AlliancesPanel=lazy(()=>import('./AlliancesPanel').then(m=>({default:m.AlliancesPanel})));
const EconomyPanel=lazy(()=>import('./EconomyPanel').then(m=>({default:m.EconomyPanel})));
const DiplomacyPanel=lazy(()=>import('./DiplomacyPanel').then(m=>({default:m.DiplomacyPanel})));
const GovernmentPanels=lazy(()=>import('./GovernmentPanels').then(m=>({default:m.GovernmentPanels})));
const EuropeanUnionPanel=lazy(()=>import('./EuropeanUnionPanel').then(m=>({default:m.EuropeanUnionPanel})));
import { Globe2, Search, Compass, X,Landmark,Keyboard } from 'lucide-react';
import { buildIndex, placeName, countryName, searchPlaces, type Kind, type Place } from './geography';
import { WorldMap, type AtlasData, type MapMode, type MilitaryFocus, type WorldMapHandle } from './WorldMap';
import { useGame, type PlayableCountry } from './useGame';
import { NationBar, PauseMenu, TimeBar } from './GameControls';
import { CountryMenu } from './CountryMenu';
import { CountryReportPanel } from './CountryReportPanel';
import type { AppointmentTarget } from './DiplomacyPanel';
import {MapDock,economyPage,type GameWindow} from './MapDock';
import {GameModal} from './GameModal';
import {AdvisorDialog} from './AdvisorDialog';
import {AppointmentDialog,type AppointmentView} from './AppointmentDialog';
import './appointments.css';
import {NationEmblem,NationSheet} from './NationSheet';
import {MapChooser} from './MapChooser';
import {LaunchScreen} from './LaunchScreen';
import {AchievementToasts,useAchievements} from './achievements';
import {relationScore} from './nation';
import {allianceBlocs} from './blocs';
import {loadScenarios,type Scenario} from './scenarios';
import './style.css';
import './game.css';
import './economy.css';
import './sectors.css';
import './diplomacy.css';
import './management.css';
import './presidency.css';
import './governance.css';
import './military.css';
import './immersive.css';
import './app.css';
import './ui.css';
import './hud.css';
import './topbar.css';

const kinds: Kind[] = ['countries', 'regions', 'cities'];



export default function App() {
  const map = useRef<WorldMapHandle>(null);
  const selectionRequest=useRef(0);
  const [rawData, setData] = useState<AtlasData | null>(null);
  const [countries, setCountries] = useState<PlayableCountry[]>([]);
  const [scenarios, setScenarios] = useState<Scenario[]>([]);
  useEffect(() => { const abort = new AbortController(); void loadScenarios(abort.signal).then(list => { if (!abort.signal.aborted) setScenarios(list); }); return () => abort.abort(); }, []);

  const [ready, setReady] = useState(false);
  const [error, setError] = useState('');
  const [query, setQuery] = useState('');
  const [selected, setSelected] = useState<Place | null>(null);
  const [inspectedCountry,setInspectedCountry]=useState<Place|null>(null);
  const [countryContext,setCountryContext]=useState<CountryContext|null>(null);
  // Vue Militaire : pays pointé au clic droit, vu depuis son camp (bleu, alliés verts, ennemis rouges).
  const [focusCountry,setFocusCountry]=useState<string|null>(null);
  const [countryAction,setCountryAction]=useState<CountryAction|null>(null);
  const [militaryEntity,setMilitaryEntity]=useState<MilitaryEntity|null>(null);
  const [commandGroup,setCommandGroup]=useState<number|null>(null);
  const [extraGroups,setExtraGroups]=useState<number[]>([]);
  const [selectedArmy,setSelectedArmy]=useState<number|null>(null);
  const [armyBorders,setArmyBorders]=useState<string[]>([]);
  // Désignation d’une frontière sur la carte pour l’armée (ou les divisions) sélectionnée.
  const [frontPick,setFrontPick]=useState(false);
  const [zones,setZones]=useState<ZoneAtlas|null>(null);
  useEffect(()=>{if(commandGroup==null){setExtraGroups([]);setSelectedArmy(null);}},[commandGroup]);
  const salvo=1;
  const [warCampaign,setWarCampaign]=useState<number|null>(null);
  const [tacticalNotice,setTacticalNotice]=useState('');
  const [dismissedWarning,setDismissedWarning]=useState('');
  const commandPending=useRef(false);
  const [mode, setMode] = useState<MapMode>('political');
  const [level, setLevel] = useState<Kind>('countries');
  const [regionsVisible, setRegionsVisible] = useState(true);
  const [citiesVisible, setCitiesVisible] = useState(true);
  const [position, setPosition] = useState({ lng: 0, lat: 20, zoom: 1 });

  const [menuOpen, setMenuOpen] = useState(false);
  const [titleOpen, setTitleOpen] = useState(true);
  const [detailStatus, setDetailStatus] = useState('');
  const [activeWindow,setWindow]=useState<GameWindow|null>(null);
  const [nationOpen,setNationOpen]=useState(false);
  const [meetingTarget,setMeetingTarget]=useState<AppointmentTarget|null>(null);
  const [appointment,setAppointment]=useState<AppointmentView|null>(null);
  const [economicMetric,setEconomicMetric]=useState('income');
  const [diplomaticMetric,setDiplomaticMetric]=useState('trust');
  const [searchOpen,setSearchOpen]=useState(false);
  const { game, error: gameError, busy, control, newGame,enact,act,loadSave } = useGame();
  const armyMembers=useMemo(()=>selectedArmy==null?[]:(game?.nation?.operations?.groups||[]).filter(g=>g.army===selectedArmy&&g.country===game?.country?.code&&g.status!=='destroyed').map(g=>g.id),[selectedArmy,game]);
  const commandGroups=useMemo(()=>selectedArmy!=null?armyMembers:commandGroup==null?[]:[commandGroup,...extraGroups.filter(id=>id!==commandGroup)],[selectedArmy,armyMembers,commandGroup,extraGroups]);
  // Divisions nationales sélectionnées hors de toute armée : elles peuvent former une armée.
  const looseDivisions=useMemo(()=>selectedArmy!=null?[]:commandGroups.filter(id=>game?.nation?.operations?.groups.some(g=>g.id===id&&g.country===game?.country?.code&&isGround(g.branch)&&g.status!=='destroyed')),[selectedArmy,commandGroups,game]);
  useEffect(()=>setFrontPick(false),[selectedArmy,looseDivisions.length>0,mode]);
  const frontPickStyle=useMemo(()=>{
    if(!frontPick)return null;
    const army=game?.nation?.operations?.armies?.find(a=>a.id===selectedArmy);
    if(army)return {color:armyColors[army.color%armyColors.length],label:army.name};
    return looseDivisions.length?{color:'#ffd27a',label:`${looseDivisions.length} division${looseDivisions.length>1?'s':''}`}:null;
  },[frontPick,selectedArmy,game?.nation?.operations?.armies,looseDivisions.length]);
  useEffect(()=>{let live=true;loadZones().then(z=>{if(live)setZones(z);}).catch(()=>console.warn('Zones militaires indisponibles : lancez npm run data:zones.'));return()=>{live=false;};},[]);
  // Armée dissoute ou sans division : sélection levée.
  useEffect(()=>{if(selectedArmy!=null&&!armyMembers.length){setSelectedArmy(null);setCommandGroup(null);setMilitaryEntity(null);}},[selectedArmy,armyMembers]);
  useGameSounds(game);
  const achievementState=useAchievements(game);
  const [helpOpen,setHelpOpen]=useState(false);
  // Menu Échap : met le temps en pause et le relance à la fermeture s’il tournait.
  const [pauseMenu,setPauseMenu]=useState<{resume:boolean}|null>(null);
  const frontIndex=useRef(-1);
  const fronts=useMemo(()=>frontTargets(game),[game?.nation?.operations?.campaigns,game?.nation?.operations?.battles,game?.country?.code]);
  const mapWarning=gameError||game?.persistence_error||'';
  useEffect(()=>{
    setDismissedWarning('');
    if(!mapWarning)return;
    const timer=setTimeout(()=>setDismissedWarning(mapWarning),8000);
    return()=>clearTimeout(timer);
  },[mapWarning]);
  const sovereigntySignature=game?.nation?.controls.map(c=>c.region_id+":"+(c.occupied?c.original:c.owner)).join("|")||"";
  const data=useMemo(()=>rawData?nationalAtlas(rawData,game?.nation?.controls||[]):null,[rawData,sovereigntySignature]);
  const showMenu = titleOpen || menuOpen || !game?.has_game;
  const index = useMemo(() => data ? buildIndex(data) : [], [data]);
  const results = useMemo(() => searchPlaces(index, query), [index, query]);
  const onReady = useCallback(() => setReady(true), []);
  const selectPlace=useCallback((place:Place)=>{
    const request=++selectionRequest.current;setSelected(place);setInspectedCountry(null);setCountryContext(null);
    if(mode==='military'&&place.kind==='cities'&&game?.nation?.operations?.initialized){const placeId=Number(place.feature.properties?.PLACE_ID);if(!placeId)return;const found=game.nation.operations.cities.find(c=>c.place_id===placeId);if(found){setMilitaryEntity({kind:'city',id:found.id});}else void act({action:'operations',decision:{kind:'inspect_city',place_id:placeId}}).then(result=>{if(request!==selectionRequest.current)return;const city=result?.nation?.operations?.cities.find(c=>c.place_id===placeId);if(city){setMilitaryEntity({kind:'city',id:city.id});}});}
  },[mode,game?.nation?.operations,act]);
  const inspectCountry=useCallback((place:Place,point?:{x:number;y:number})=>{if(mode==='military'){const code=String(place.feature.properties?.ADM0_A3||'');setFocusCountry(code&&code!==game?.country?.code?code:null);}setSelected(place);setInspectedCountry(null);setCountryContext({place,x:point?.x??350,y:point?.y??160});},[mode,game?.country?.code]);
  const closeCountryReport=useCallback(()=>setInspectedCountry(null),[]);
  const openAppointment=useCallback((view:AppointmentView)=>{setWindow(null);setInspectedCountry(null);setAppointment(view);},[]);
  const closeAppointment=useCallback(()=>setAppointment(null),[]);
  const requestMeeting=useCallback((target:AppointmentTarget)=>{setMeetingTarget(target);setCountryContext(null);setCountryAction(null);setInspectedCountry(null);setWindow(null);setAppointment({target});},[]);
  const closeWindow=useCallback(()=>setWindow(null),[]);
  const openWindow=useCallback((value:GameWindow)=>{setWarCampaign(null);setAppointment(null);setCountryContext(null);setCountryAction(null);setInspectedCountry(null);if(value.section==='defense'&&['deployments','fronts','bombardments'].includes(value.page)){setWindow(null);setMode('military');setLevel('regions');setRegionsVisible(true);return;}setWindow(value);if(value.section!=='diplomacy')setMeetingTarget(null);},[]);
  const regionOptions=useMemo(()=>data?.regions.features.map(f=>({id:Number(f.properties?.id),name:placeName('regions',f.properties||{}),country:String(f.properties?.adm0_a3||'')}))||[],[data]);
  const controlsSignature=game?.nation?.controls.map(c=>`${c.region_id}:${c.owner}:${c.occupied}`).join('|')||'';
  const territorialControls=useMemo(()=>game?.nation?.controls||[],[controlsSignature]);
  const foreignWarSignature=game?.nation?.world?.wars.map(w=>`${w.id}:${w.active}`).join('|')||'';
  const foreignWars=useMemo(()=>game?.nation?.world?.wars||[],[foreignWarSignature,game?.engine_id]);
  const militaryMapSignature=(game?.nation?.military?.fronts.map(f=>`${f.region_id}:${f.started_hour}:${f.status}`).join('|')||'')+'#'+(game?.nation?.military?.units.map(u=>`${u.id}:${u.front}:${u.status}`).join('|')||'');
  const militaryMissionsSignature=(game?.nation?.military?.strikes.map(s=>s.id+':'+s.status).join('|')||'')+':'+Math.floor((game?.elapsed_hours||0)/24);
  const militaryMapState=useMemo(()=>game?.nation?.military,[militaryMapSignature,militaryMissionsSignature,game?.engine_id]);
  const mapSignature=(game?.nation?.relations.map(r=>`${r.code}:${r.gdp.toFixed(0)}:${r.debt.toFixed(0)}:${r.trust.toFixed(1)}:${r.trade_agreement}:${r.alliance}`).join('|')||'')+'#'+game?.economy?.gdp.toFixed(0)+'#'+game?.economy?.debt.toFixed(0)+'#'+game?.economy?.growth.toFixed(1)+'#'+game?.nation?.wars.map(w=>`${w.target}:${w.active}`).join('|')+'#'+game?.nation?.world?.wars.map(w=>w.id+':'+w.active).join('|')+'#'+game?.nation?.operations?.campaigns.map(c=>c.id+':'+c.active).join('|')+'#'+game?.nation?.europe?.status+'#'+game?.nation?.europe?.members.map(m=>m.code).join(',')+'#'+Math.floor((game?.elapsed_hours||0)/24)+'#'+(game?.nation?.world?.pairs.filter(p=>p.alliance&&!p.sanctions).map(p=>p.a+p.b).join(',')||'');
  const blocs=useMemo(()=>allianceBlocs(game),[mapSignature,game?.engine_id]);
  const mapCountries=useMemo(()=>{
    const list=(game?.nation?.relations||[]).map(r=>({code:r.code,income:r.gdp*1e6/Math.max(1,r.population),debt:r.debt/Math.max(1,r.gdp)*100,growth:r.effective_growth??r.growth,unemployment:r.unemployment,trust:relationScore(r),alliance:r.alliance,trade:r.trade_agreement,europe:!!game?.nation?.europe?.members.some(m=>m.code===r.code),bloc:blocs.of.get(r.code)??-1,war:!!game?.nation?.operations?.campaigns.some(c=>c.active&&(c.a===r.code||c.b===r.code))||!!game?.nation?.wars.some(w=>w.active&&w.target===r.code)||!!game?.nation?.world?.wars.some(w=>w.active&&(w.attacker===r.code||w.defender===r.code))}));
    if(game?.country&&game.economy){const e=game.economy;list.push({code:game.country.code,income:e.gdp*1e6/Math.max(1,game.nation?.demography.population||e.profile.population),debt:e.debt_ratio,growth:e.growth,unemployment:e.unemployment,trust:100,alliance:true,trade:true,europe:!!game.nation?.europe?.member,bloc:blocs.of.get(game.country.code)??-1,war:!!game.nation?.operations?.campaigns.some(c=>c.active&&(c.a===game.country?.code||c.b===game.country?.code))});}return list;
  },[mapSignature,game?.engine_id]);

  useEffect(() => {
    const abort = new AbortController();
    const read = async (file: string) => { const r = await fetch(`/data/${file}`, { signal: abort.signal, cache: 'no-store' }); if (!r.ok) throw new Error(`Données locales indisponibles (${file}).`); return r.json(); };
    Promise.all([Promise.all(kinds.map(async kind => [kind, await read(`${kind}.geojson`)])), read('playable-countries.json')]).then(([entries, catalog]) => { setData(Object.fromEntries(entries)); setCountries(catalog); }).catch(e => { if (!abort.signal.aborted) setError(e.message); });
    return () => abort.abort();
  }, []);

  function focus(place: Place) { setInspectedCountry(null); setSelected(place); setQuery(''); setLevel(place.kind); if (place.kind === 'regions') setRegionsVisible(true); if (place.kind === 'cities') setCitiesVisible(true); map.current?.focus(place); }
  // Remet l’interface à zéro après une nouvelle partie ou un chargement, puis centre la carte sur le pays joué.
  function enterGame(country?: string) { selectionRequest.current++; setInspectedCountry(null);setNationOpen(false); setWindow(null); setMeetingTarget(null);setAppointment(null);  setMenuOpen(false);setMilitaryEntity(null);setCommandGroup(null);setCountryContext(null);setCountryAction(null); setMode('political');setLevel('countries'); const place = country ? index.find(p => p.kind === 'countries' && p.feature.properties?.ADM0_A3 === country) : undefined; if (place) focus(place); }
  async function start(country: string, scenario?: string) { selectionRequest.current++;const result = await newGame(country, scenario); if (result) enterGame(country); }
  async function loadGame(id: string) { const result = await loadSave(id); if (result) enterGame(result.country?.code); return result; }
  async function openMenu() { setWindow(null);setAppointment(null); if (game?.running) await control('pause'); setTitleOpen(true); }
  const previewCountry=useCallback((code:string)=>{const place=index.find(p=>p.kind==='countries'&&p.feature.properties?.ADM0_A3===code);if(!place)return;setSelected(place);const narrow=window.innerWidth<=900;map.current?.focus(place,{padding:narrow?{top:window.innerHeight*.44+30,bottom:250,left:30,right:30}:{top:70,bottom:70,left:450,right:410},duration:2200,maxZoom:5.5});},[index]);
  const picking=ready&&showMenu&&!titleOpen;
  const mapPick=useMemo(()=>picking&&selected?{code:String(selected.feature.properties?.ADM0_A3||selected.feature.properties?.adm0_a3||''),name:selected.kind==='countries'?selected.name:selected.country}:null,[picking,selected]);
  const playableCodes=useMemo(()=>countries.map(c=>c.code),[countries]);
  function changeMode(next: MapMode) { setMode(next);setFocusCountry(null);if(next!=='military'){setMilitaryEntity(null);setCommandGroup(null);}setCountryContext(null); if (next === 'regions'||next==='military') { setRegionsVisible(true); setLevel('regions'); } else setLevel('countries'); }
  const ownCapital=useMemo(()=>game?.country&&data?String(data.cities.features.find(feature=>feature.properties?.ADM0_A3===game.country?.code&&feature.properties?.FEATURECLA==='Admin-0 capital')?.properties?.NAME||''):'',[game?.country?.code,data]);
  const capital=useMemo(()=>inspectedCountry&&data?String(data.cities.features.find(feature=>feature.properties?.ADM0_A3===inspectedCountry.feature.properties?.ADM0_A3&&feature.properties?.FEATURECLA==='Admin-0 capital')?.properties?.NAME||''):'',[inspectedCountry,data]);

  function pickEntity(entity:MilitaryEntity,additive?:boolean){
    // Maj+clic sur une autre division nationale : elle rejoint (ou quitte) la sélection.
    const own=entity.kind==='group'?game?.nation?.operations?.groups.find(g=>g.id===entity.id&&g.country===game?.country?.code&&isGround(g.branch)):undefined;
    if(additive&&own&&commandGroup!=null&&own.id!==commandGroup){setExtraGroups(list=>list.includes(own.id)?list.filter(id=>id!==own.id):[...list,own.id]);return;}
    setExtraGroups([]);setSelectedArmy(null);selectionRequest.current++;setCountryContext(null);setInspectedCountry(null);setMilitaryEntity(entity);const group=entity.kind==='group'?game?.nation?.operations?.groups.find(g=>g.id===entity.id):undefined;setCommandGroup(group&&group.country===game?.country?.code?group.id:null);}
  /** Pion de divisions cliqué ou rectangle de sélection : toutes les divisions de la pile. */
  function pickStack(ids:number[],additive:boolean){
    const own=ids.filter(id=>game?.nation?.operations?.groups.some(g=>g.id===id&&g.country===game?.country?.code));
    if(!own.length)return;
    if(additive&&commandGroup!=null&&selectedArmy==null){
      const current=new Set(commandGroups);const all=own.every(id=>current.has(id));
      const next=all?commandGroups.filter(id=>!own.includes(id)):[...commandGroups,...own.filter(id=>!current.has(id))];
      if(!next.length){setMilitaryEntity(null);setCommandGroup(null);return;}
      setCommandGroup(next[0]);setExtraGroups(next.slice(1));setMilitaryEntity({kind:'group',id:next[0]});return;
    }
    if(!additive&&selectedArmy==null&&own.length===commandGroups.length&&own.every(id=>commandGroups.includes(id))){selectionRequest.current++;setMilitaryEntity(null);setCommandGroup(null);return;}
    selectionRequest.current++;setSelectedArmy(null);setCountryContext(null);setInspectedCountry(null);
    setCommandGroup(own[0]);setExtraGroups(own.slice(1));setMilitaryEntity({kind:'group',id:own[0]});
  }
  function selectArmy(army:number|null){
    const ids=army==null?[]:(game?.nation?.operations?.groups||[]).filter(g=>g.army===army&&g.status!=='destroyed').map(g=>g.id);
    if(army==null||!ids.length){setSelectedArmy(null);setMilitaryEntity(null);setCommandGroup(null);return;}
    selectionRequest.current++;setCountryContext(null);setInspectedCountry(null);
    setCommandGroup(ids[0]);setExtraGroups([]);setMilitaryEntity({kind:'group',id:ids[0]});setSelectedArmy(army);
  }
  const countryLabel=useCallback((code:string)=>{const f=data?.countries.features.find(v=>v.properties?.ADM0_A3===code);return f?placeName('countries',f.properties||{}):code;},[data]);
  // Camp du pays pointé : ses alliés (pactes de défense) et ses adversaires dans une guerre en cours.
  const militaryFocus=useMemo<MilitaryFocus|null>(()=>{
    const n=game?.nation,player=game?.country?.code;if(!focusCountry||!n||!player||mode!=='military')return null;
    const allies=new Set<string>(),enemies=new Set<string>();
    for(const p of n.world?.pairs||[])if(p.alliance&&(p.a===focusCountry||p.b===focusCountry))allies.add(p.a===focusCountry?p.b:p.a);
    if(n.relations.find(r=>r.code===focusCountry)?.alliance)allies.add(player);
    for(const c of n.operations?.campaigns||[])if(c.active&&(c.a===focusCountry||c.b===focusCountry))enemies.add(c.a===focusCountry?c.b:c.a);
    for(const w of n.world?.wars||[])if(w.active&&(w.attacker===focusCountry||w.defender===focusCountry))enemies.add(w.attacker===focusCountry?w.defender:w.attacker);
    for(const w of n.wars)if(w.active&&w.target===focusCountry)enemies.add(player);
    for(const e of enemies)allies.delete(e);
    return {code:focusCountry,allies:[...allies],enemies:[...enemies]};
  },[focusCountry,mode,game?.nation,game?.country?.code]);
  async function armyOrder(decision:OperationDecision){if(busy)return null;return act({action:'operations',decision});}
  async function assignFront(id:number,country:string|null){
    const army=game?.nation?.operations?.armies?.find(a=>a.id===id);if(!army)return;
    await armyOrder({kind:'assign_army',army:army.id,country});
  }
  /** Divisions sélectionnées affectées d’un coup à une frontière : elles forment une armée qui part la tenir. */
  async function assignSelection(country:string){
    const code=game?.country?.code;if(busy||!code||!looseDivisions.length)return;
    const before=new Set((game?.nation?.operations?.armies||[]).map(a=>a.id));
    const created=await act({action:'operations',decision:{kind:'create_army',groups:looseDivisions}});
    const army=created?.nation?.operations?.armies?.find(a=>a.country===code&&!before.has(a.id));
    if(!army)return;
    await act({action:'operations',decision:{kind:'assign_army',army:army.id,country}});
    setExtraGroups([]);setSelectedArmy(army.id);
  }
  /** Frontière cliquée sur la carte en mode désignation. */
  function pickFront(country:string){
    setFrontPick(false);
    if(selectedArmy!=null){const army=game?.nation?.operations?.armies?.find(a=>a.id===selectedArmy);if(army&&army.front!==country)void assignFront(army.id,country);return;}
    void assignSelection(country);
  }
  const cancelFrontPick=useCallback(()=>setFrontPick(false),[]);
  async function armyAttack(id:number,enabled:boolean){
    const army=game?.nation?.operations?.armies?.find(a=>a.id===id);if(!army)return;
    const result=await armyOrder({kind:'army_offensive',army:army.id,enabled});
    if(result)setTacticalNotice(enabled?`${army.name} passe à l’offensive contre ${army.front?countryLabel(army.front):'l’ennemi'} : ses divisions attaquent là où elles ont l’avantage et suivent le front.`:`${army.name} repasse en défense.`);
  }
  async function orderOnMap(order:TacticalOrder){
    const group=game?.nation?.operations?.groups.find(g=>g.id===commandGroup&&g.country===game?.country?.code&&g.status!=='destroyed');
    if(!group||busy||commandPending.current)return;
    commandPending.current=true;setCountryContext(null);setTacticalNotice('');
    try {
      // Divisions : l’ordre porte sur la zone cliquée, déplacement chez soi ou attaque chez l’ennemi.
      if(isGround(group.branch)){
        if(order.zone==null){setTacticalNotice('Les divisions se déplacent uniquement sur terre : choisissez une zone.');return;}
        const army=game?.nation?.operations?.armies?.find(a=>a.id===selectedArmy);
        // Maj + clic droit : débarquement forcé depuis le port le plus proche, même si la côte est accessible par la terre.
        if(order.naval){
          const own=(game?.nation?.operations?.groups||[]).filter(g=>g.status!=='destroyed'&&isGround(g.branch)&&(army?g.army===army.id:commandGroups.includes(g.id)));
          const result=await act({action:'operations',decision:{kind:'land',groups:own.map(g=>g.id),zone:order.zone}});
          const landing=result?.nation?.operations?.landings?.find(l=>l.groups.some(id=>own.some(g=>g.id===id)));
          if(landing)setTacticalNotice(`Débarquement préparé : ${landing.groups.length} division${landing.groups.length>1?'s':''} embarquent à ${landing.port_name}, cap sur ${landing.target_name}. Une flotte escorte le convoi.`);
          return;
        }
        if(army){const result=await act({action:'operations',decision:{kind:'move_army',army:army.id,zone:order.zone}});if(result)setTacticalNotice(`${army.name} : ordre transmis${army.front?', affectation à la frontière levée':''}. Zone à vous : déplacement ; zone ennemie : attaque.`);return;}
        const ids=commandGroups.filter(id=>game?.nation?.operations?.groups.some(g=>g.id===id&&g.status!=='destroyed'&&isGround(g.branch)));
        let done=0,last:Awaited<ReturnType<typeof act>>=null;
        for(const id of ids){const result=await act({action:'operations',decision:{kind:'move_division',group:id,zone:order.zone}});if(result){done++;last=result;}}
        // Côte sans accès terrestre : le moteur a transformé l’ordre en débarquement.
        const landing=last?.nation?.operations?.landings?.find(l=>l.phase==='embark'&&l.target===order.zone&&l.groups.some(id=>ids.includes(id)));
        if(landing){setTacticalNotice(`Pas d’accès par la terre : débarquement préparé depuis ${landing.port_name} vers ${landing.target_name}, escorté par une flotte.`);return;}
        if(done)setTacticalNotice(`${done>1?`${done} divisions`:group.name} : ordre transmis. Zone à vous : déplacement ; zone ennemie : attaque.`);
        return;
      }
      let entity=order.entity,snapshot=game;
      if(order.placeId){const found=snapshot?.nation?.operations?.cities.find(c=>c.place_id===order.placeId);if(found)entity={kind:'city',id:found.id};else{snapshot=await act({action:'operations',decision:{kind:'inspect_city',place_id:order.placeId}});const city=snapshot?.nation?.operations?.cities.find(c=>c.place_id===order.placeId);if(!city)return;entity={kind:'city',id:city.id};}}
      const o=snapshot?.nation?.operations;
      const target=entity?(entity.kind==='group'?o?.groups.find(g=>g.id===entity!.id):entity.kind==='base'?o?.bases.find(b=>b.id===entity!.id):o?.cities.find(c=>c.id===entity!.id)):undefined;
      const targetCountry=entity?.kind==='city'?(o?.cities.find(c=>c.id===entity!.id)?.controlled_by||target?.country):target?.country;
      const attack=target&&targetCountry!==group.country;
      const result=await act({action:'operations',decision:attack&&entity?{kind:'attack',group:group.id,target_kind:entity.kind,target_id:entity.id,quantity:salvo}:order.region<0?{kind:'sail',group:group.id,position:order.position}:{kind:'move',group:group.id,region_id:order.region,position:order.position}});
      if(result)setTacticalNotice(attack?`${branches[group.branch]} : ordre d’attaque transmis à ${group.name}.`:`${branches[group.branch]} : destination enregistrée.`);
    } finally {commandPending.current=false;}
  }
  useEffect(()=>{if(!tacticalNotice)return;const timer=setTimeout(()=>setTacticalNotice(''),6000);return()=>clearTimeout(timer);},[tacticalNotice]);
  // Échap ferme d’abord ce qui est ouvert (fenêtre, sélection, dialogue) ; sinon, il ouvre le menu de pause.
  const escapeState=useRef({busy:false,overlay:false,pause:false,game});
  escapeState.current={game,busy,pause:pauseMenu!=null,overlay:showMenu||!!activeWindow||!!appointment||!!countryContext||!!countryAction||nationOpen||warCampaign!=null||!!inspectedCountry||helpOpen||searchOpen||!!focusCountry||!!militaryEntity||commandGroup!=null||selectedArmy!=null};
  const pauseRef=useRef(pauseMenu);pauseRef.current=pauseMenu;
  const closePauseMenu=useCallback(()=>{const resume=pauseRef.current?.resume;setPauseMenu(null);if(resume)void control('resume');},[control]);
  useEffect(()=>{const escape=(event:KeyboardEvent)=>{if(event.key!=='Escape')return;
    const s=escapeState.current;
    if(s.pause){closePauseMenu();return;}
    const dialogOpen=!!document.querySelector('[role="dialog"],[aria-modal="true"]');
    if(!s.overlay&&!dialogOpen&&s.game?.has_game&&!event.defaultPrevented){const running=!!s.game.running;if(running&&!s.busy)void control('pause');setPauseMenu({resume:running});return;}
    setHelpOpen(false);setFocusCountry(null);selectionRequest.current++;setMilitaryEntity(null);setCommandGroup(null);setTacticalNotice('');setDismissedWarning(mapWarning);};window.addEventListener('keydown',escape);return()=>window.removeEventListener('keydown',escape);},[mapWarning,control,closePauseMenu]);
  function goFront(target:FrontTarget){if(mode!=='military')changeMode('military');map.current?.flyTo(target.position,6);frontIndex.current=fronts.indexOf(target);}
  const shortcutState=useRef({game,busy,mode,fronts,showMenu:showMenu||pauseMenu!=null,goFront,changeMode,control});shortcutState.current={game,busy,mode,fronts,showMenu:showMenu||pauseMenu!=null,goFront,changeMode,control};
  useEffect(()=>{
    const keydown=(event:KeyboardEvent)=>{
      const target=event.target as HTMLElement|null;
      if(event.ctrlKey||event.metaKey||event.altKey||target?.closest('input,textarea,select,[contenteditable=true]'))return;
      const s=shortcutState.current,g=s.game,ended=g?.nation?.institutions?.president==='removed';
      if(event.key==='?'){event.preventDefault();setHelpOpen(v=>!v);return;}
      if(s.showMenu||!g?.has_game)return;
      const key=event.key.toLowerCase();
      const canControl=!s.busy&&!ended;
      if(event.key===' '){if(target?.closest('button'))return;event.preventDefault();if(canControl)void s.control(g.running?'pause':'resume');}
      else if(['1','2','3','4'].includes(key)){if(canControl)void s.control('speed',[1,8,24,168][Number(key)-1]);}
      else if(key==='n'){if(canControl&&!g.running)void s.control('step');}
      else if(key==='c')s.changeMode('political');else if(key==='e')s.changeMode('economic');else if(key==='d')s.changeMode('diplomatic');else if(key==='m')s.changeMode('military');
      else if(key==='f'){if(s.fronts.length){const next=s.fronts[(frontIndex.current+1)%s.fronts.length];s.goFront(next);}}
      else if(event.key==='+'||event.key==='=')map.current?.zoom(1);else if(event.key==='-')map.current?.zoom(-1);
      else if(key==='w')map.current?.world();
      else if(event.key==='/'){event.preventDefault();setSearchOpen(true);}
      else if(key==='s')setSoundSettings({muted:!soundSettings().muted});
    };
    window.addEventListener('keydown',keydown);return()=>window.removeEventListener('keydown',keydown);
  },[]);
  return <div className={`app map-game immersive-game${picking?' picking':''}`}>
    {game?.country&&!showMenu&&<NationEmblem game={game} open={()=>{setWindow(null);setAppointment(null);setCountryContext(null);setInspectedCountry(null);setNationOpen(true);}}/>}
    <div className={`game-topbar${game?.country&&!showMenu?' with-emblem':''}`}><div className="topbar-left"><div className="topbar-row"><NationBar game={game} menu={()=>void openMenu()}/>{game?.nation?.institutions?.government==='caretaker'&&game.nation.institutions.president!=='removed'&&!['dictatorship','empire'].includes(game.nation.counterpowers?.regime||'')&&<button className="cabinet-shortcut" onClick={()=>openWindow({section:'politics',page:'cabinet',title:'Former le gouvernement'})}>Gouvernement →</button>}</div><MapDock active={activeWindow} disabled={!game?.economy} open={openWindow}/></div><TimeBar game={game} busy={busy} control={control}/></div>
    <main>{data && <WorldMap ref={map} data={data} picking={picking} playable={playableCodes} mode={mode} level={level} regionsVisible={regionsVisible} citiesVisible={citiesVisible} selected={selected} playerCode={game?.country?.code || null} operations={game?.nation?.operations} selectedEntity={militaryEntity} onWarInspect={id=>{setWarCampaign(id);setWindow(null);setMilitaryEntity(null);setCommandGroup(null);setCountryContext(null);setAppointment(null);}} onEntitySelect={pickEntity} onDeselect={()=>{selectionRequest.current++;setMilitaryEntity(null);setCommandGroup(null);}} commandGroup={commandGroup} commandGroups={commandGroups} zones={zones} selectedArmy={selectedArmy} frontPick={frontPickStyle} onFrontPick={pickFront} onFrontPickCancel={cancelFrontPick} onBorders={setArmyBorders} onStackSelect={pickStack} onTacticalOrder={order=>void orderOnMap(order)} onSelect={selectPlace} onInspectCountry={inspectCountry} onView={setPosition} onReady={onReady} onDetailStatus={setDetailStatus} territorialControls={territorialControls} foreignWars={foreignWars} military={militaryMapState} militaryFocus={militaryFocus} elapsedHours={game?.elapsed_hours||0} running={game?.running??false} countryStates={mapCountries} economicMetric={economicMetric} diplomaticMetric={diplomaticMetric} revolts={game?.nation?.counterpowers?.revolts} allies={game?.nation?.relations.filter(r=>r.alliance).map(r=>r.code)} onRevoltInspect={()=>openWindow({section:'population',page:'revolts',title:'Révoltes régionales'})} onMilitaryInspect={()=>openWindow({section:'defense',page:'reports',title:'Batailles et rapports de guerre'})}/>}<div className="map-vignette"/>
      {game?.has_game&&!showMenu&&<AdvisorDialog key={`${game.engine_id}-${game.country?.code}`} game={game} busy={busy} act={act} open={openWindow} onMeeting={id=>openAppointment({id})}/>}
      <div className="map-quick-tools"><button aria-label="Rechercher un lieu" title="Rechercher un lieu ( / )" onClick={()=>setSearchOpen(v=>!v)}><Search size={18}/></button><button aria-label="Raccourcis clavier" title="Raccourcis clavier ( ? )" onClick={()=>setHelpOpen(true)}><Keyboard size={18}/></button></div>
      {game?.has_game&&!showMenu&&<FrontTabs game={game} targets={fronts} go={goFront}/>}
      {helpOpen&&<ShortcutHelp close={()=>setHelpOpen(false)}/>}
      {pauseMenu&&game?.has_game&&!showMenu&&<PauseMenu resume={closePauseMenu} mainMenu={()=>{setPauseMenu(null);void openMenu();}}/>}
      {searchOpen&&<div className="floating-search"><div className="search-wrap"><Search size={17}/><input autoFocus aria-label="Pays, région ou ville" placeholder="Pays, région, ville…" value={query} onChange={e=>setQuery(e.target.value)}/><button onClick={()=>setSearchOpen(false)} aria-label="Fermer"><X size={16}/></button></div>{query.trim().length>=2&&<div className="results">{results.length?results.map(p=><button key={`${p.kind}-${p.feature.properties?.id}`} onClick={()=>{focus(p);setSearchOpen(false);}}><span><strong>{p.name}</strong><small>{p.country}</small></span></button>):<p>Aucun résultat.</p>}</div>}</div>}
      <MapChooser mode={mode} change={changeMode} economicMetric={economicMetric} setEconomicMetric={setEconomicMetric} diplomaticMetric={diplomaticMetric} setDiplomaticMetric={setDiplomaticMetric} level={level} setLevel={setLevel} regionsVisible={regionsVisible} setRegionsVisible={setRegionsVisible} citiesVisible={citiesVisible} setCitiesVisible={setCitiesVisible} detailStatus={detailStatus} blocs={blocs.blocs}/>
      {militaryFocus&&!showMenu&&<div className="military-focus-banner" role="status"><span>{countryFlag(militaryFocus.code)}</span><span>Vue depuis <strong>{countryLabel(militaryFocus.code)}</strong> · <i className="focus-ally"/>{militaryFocus.allies.length} allié{militaryFocus.allies.length>1?'s':''} · <i className="focus-enemy"/>{militaryFocus.enemies.length} ennemi{militaryFocus.enemies.length>1?'s':''}</span></div>}
      {mode==='military'&&game?.has_game&&!showMenu&&<ArmyBar game={game} loose={looseDivisions} selectedArmy={selectedArmy} busy={busy} borders={armyBorders} picking={frontPick} setPicking={setFrontPick} order={armyOrder} select={selectArmy} assign={(army,country)=>void assignFront(army,country)} attack={(army,enabled)=>void armyAttack(army,enabled)} countryName={countryLabel}/>}
      {tacticalNotice&&mode==='military'&&<div className="tactical-toast" role="status"><span>{tacticalNotice}</span><button type="button" aria-label="Fermer le message" onClick={()=>setTacticalNotice('')}><X size={16}/></button></div>}
      {mode === 'population' && <div className="map-legend"><strong>Population nationale</strong><div className="population-gradient"/><small>Faible <b>Élevée</b></small></div>}
      {mode === 'regions' && <div className="map-legend"><strong>Régions & provinces</strong><span>Une couleur par division · zoomez pour les noms</span><small>Les couleurs distinguent les territoires.</small></div>}
      {mode==='military'&&<div className="map-legend"><strong>Contrôle militaire</strong><span><b className="legend-dot us">Bleu : nous</b> · <b className="legend-dot enemy">Rouge : ennemis</b></span><span><b className="legend-dot ally">Vert : alliés</b> · <b className="legend-dot neutral">Gris : neutres</b></span><small>Hachures : occupation · survol d’une unité : trajet</small></div>}
      {mapWarning&&mapWarning!==dismissedWarning&&!showMenu&&<div className="game-warning" role="alert" onContextMenu={event=>{event.preventDefault();setDismissedWarning(mapWarning);}}><span>{mapWarning}</span><button type="button" aria-label="Fermer le message" onClick={()=>setDismissedWarning(mapWarning)}><X size={16}/></button></div>}
      <div className="bottom-bar"><span><Compass size={15}/> {Math.abs(position.lat).toFixed(2)}° {position.lat >= 0 ? 'N' : 'S'} <i/> {Math.abs(position.lng).toFixed(2)}° {position.lng >= 0 ? 'E' : 'O'}</span><span>{game?.idle_paused ? 'Pause automatique · partie inactive' : game?.saved ? 'Sauvegarde locale à jour' : 'Sauvegarde automatique'}<i/> ZOOM {position.zoom.toFixed(1)}</span></div>
      {!ready && <div className="loading"><Globe2 size={35}/><h2>{error ? 'Chargement interrompu' : 'Le monde se dessine…'}</h2><p>{error || 'Chargement des données locales.'}</p>{error && <button onClick={() => location.reload()}>Réessayer</button>}</div>}
      {appointment&&game?.nation&&!showMenu&&<AppointmentDialog key={`${game.engine_id}-${game.country?.code}-${appointment.id??appointment.target?.code??'new'}`} game={game} view={appointment} regions={regionOptions} busy={busy} act={act} control={control} error={gameError} close={closeAppointment}/>}
      {!activeWindow&&inspectedCountry&&<CountryReportPanel key={`${inspectedCountry.feature.properties?.ADM0_A3}-${game?.engine_id}`} place={inspectedCountry} game={game} capital={capital} close={closeCountryReport} requestMeeting={requestMeeting}/>}
      {countryContext&&game?.nation&&!showMenu&&<CountryActions key={String(countryContext.place.feature.properties?.ADM0_A3)} context={countryContext} game={game} close={()=>setCountryContext(null)} report={place=>{setCountryContext(null);setInspectedCountry(place);}} meeting={requestMeeting} choose={value=>{setCountryContext(null);setCountryAction(value);}} peace={()=>openWindow({section:'defense',page:'peace',title:'Traités et reddition'})}/>}
      {countryAction&&game?.nation&&!showMenu&&<CountryActionDialog key={`${countryAction.mode}-${countryAction.place.feature.properties?.ADM0_A3}`} value={countryAction} game={game} regions={regionOptions} busy={busy} act={act} error={gameError} close={()=>{setCountryAction(null);if(countryAction.mode==='war')changeMode('military');}} meeting={requestMeeting}/>}
      {warCampaign!=null&&game?.nation?.operations?.campaigns.some(c=>c.id===warCampaign)&&!showMenu&&<GameModal title="Bilan des deux armées" close={()=>setWarCampaign(null)}><WarReport game={game} briefing={liveWarBriefing(game,game.nation!.operations!.campaigns.find(c=>c.id===warCampaign)!)} live/></GameModal>}
      {nationOpen&&game?.country&&!showMenu&&<NationSheet game={game} capital={ownCapital} close={()=>setNationOpen(false)} openGovernment={()=>{setNationOpen(false);openWindow({section:'politics',page:'cabinet',title:'Gouvernement et Parlement'});}} openConstitution={()=>{setNationOpen(false);openWindow({section:'politics',page:'regime',title:'Constitution'});}} openReport={()=>{setNationOpen(false);const place=index.find(p=>p.kind==='countries'&&p.feature.properties?.ADM0_A3===game.country?.code);if(place){setWindow(null);setSelected(place);setInspectedCountry(place);}}}/>}
      {game?.nation?.institutions?.president==='removed'&&!activeWindow&&!showMenu&&<section className="mandate-ended" role="status"><Landmark size={23}/><span><strong>Votre mandat est terminé.</strong><p>Le Parlement a destitué le président. La partie est arrêtée ; vous pouvez consulter le bilan ou commencer une nouvelle campagne.</p></span><button onClick={()=>void openMenu()}>Nouvelle partie</button><button onClick={()=>openWindow({section:'politics',page:'confidence',title:'Résultat de la destitution'})}>Voir le vote</button></section>}
      {activeWindow&&game?.economy&&<GameModal title={({economy:'Économie',energy:'Énergie',politics:'Politique',europe:'Union européenne',defense:'Défense'} as Record<string,string>)[activeWindow.section]??activeWindow.title} close={closeWindow} appearance={activeWindow.section==='defense'&&activeWindow.page==='peace'?'peace':activeWindow.section==='defense'&&['forces','recruitment'].includes(activeWindow.page)?'army':undefined}>
        {gameError&&(activeWindow.section!=='economy'||activeWindow.page==='sovereign')&&<p className="nation-error" role="alert">{gameError}</p>}
        <Suspense fallback={<p className="panel-loading">Chargement…</p>}>{activeWindow.section==='economy'?activeWindow.page==='sovereign'&&game.nation?<StrategicPanel key="sovereign" game={game} page="finance" regions={regionOptions} busy={busy} act={act} onMap={()=>{changeMode('military');setWindow(null);}}/>:<EconomyPanel game={game} busy={busy} error={gameError} enact={enact} initialTab={economyPage[activeWindow.page]??0} act={act} onParliament={()=>openWindow({section:'politics',page:'cabinet',title:'Former le gouvernement'})}/>:game.nation?activeWindow.section==='defense'&&activeWindow.page==='peace'?(game.nation.operations?.initialized?<PeaceNegotiation game={game} regions={regionOptions} busy={busy} act={act}/>:<p>La négociation sera disponible après le lancement du moteur militaire.</p>):activeWindow.section==='diplomacy'?activeWindow.page==='alliances'?<AlliancesPanel game={game} busy={busy} act={act} control={control} onAppointment={openAppointment}/>:<DiplomacyPanel game={game} countries={countries} regions={regionOptions} target={meetingTarget} onAppointment={openAppointment} page={activeWindow.page} busy={busy} act={act} onMilitary={()=>{changeMode('military');setWindow(null);}} onPeace={()=>openWindow({section:'defense',page:'peace',title:'Paix et territoires'})}/>:activeWindow.section==='europe'?<EuropeanUnionPanel game={game} page={activeWindow.page} busy={busy} act={act} control={control} onCabinet={()=>openWindow({section:'politics',page:'cabinet',title:'Former le gouvernement'})}/>:<GovernmentPanels onPeace={()=>openWindow({section:'defense',page:'peace',title:'Négocier la paix'})} key={`${activeWindow.section}-${game.engine_id}`} section={activeWindow.section} page={activeWindow.page} game={game} busy={busy} act={act} control={control} onCabinet={()=>openWindow({section:'politics',page:'cabinet',title:'Former le gouvernement'})} regions={regionOptions} onMilitaryMap={region=>{changeMode('military');setWindow(null);const feature=data?.regions.features.find(f=>f.properties?.id===region);if(feature)map.current?.focus({kind:'regions',feature,name:placeName('regions',feature.properties||{}),country:countryName('regions',feature.properties||{})});}} onDiplomacy={()=>openWindow({section:'diplomacy',page:'agenda',title:'Agenda diplomatique'})}/>:<div className="nation-card"><h2>Moteur à mettre à jour</h2><p>Les nouveaux modules nécessitent la nouvelle image du moteur local. Les images existantes n’ont pas été reconstruites automatiquement.</p></div>}</Suspense>
      </GameModal>}
    </main>
    {picking && <CountryMenu preview={previewCountry} mapPick={mapPick} countries={countries} scenarios={scenarios} game={game} busy={busy} error={gameError || game?.persistence_error || ''} start={(country, scenario) => void start(country, scenario)} close={() => setMenuOpen(false)} home={()=>{setMenuOpen(false);setTitleOpen(true);}}/>}
    <AchievementToasts fresh={achievementState.fresh} dismiss={achievementState.dismiss}/>
    {titleOpen && <LaunchScreen land={rawData?.countries??null} ready={ready} error={error} game={game} onContinue={()=>{setMenuOpen(false);setTitleOpen(false);}} onNewGame={()=>{setMenuOpen(true);setTitleOpen(false);changeMode('political');map.current?.world();}} loadSave={loadGame}/>}

  </div>;
}













