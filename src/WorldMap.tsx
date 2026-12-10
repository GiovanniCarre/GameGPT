import {registerUnitImages,unitImageId} from './MilitaryIcon';
import {provinceControllers} from './provinceGraph';
import {armyColors,armyFrontLines,borderCountries,borderCountryAt,borderSegments,zoneControllers,zoneFrontLines,type ZoneAtlas} from './zones';
import { forwardRef, memo, useEffect, useImperativeHandle, useRef, useState } from 'react';
import * as ml from 'maplibre-gl';
import workerUrl from 'maplibre-gl/dist/maplibre-gl-worker.mjs?url';
import type { FeatureCollection } from 'geojson';
import type {Campaign,CityBattle,Force,Operations,MilitaryEntity,Point,TacticalOrder} from './operations';
import {assaultState,branches,isGround,operationStatus,symbols,troopCount} from './operations';
import {countryFlag} from './countryFlag';
import {blocColors} from './blocs';
import {countryColors,countryLabelLines,countryPalette,labelPoints} from './mapLayout';
const labelZooms=[0,1,2,3,4,5,6];
import {routeGeometry,UnitMotion} from './unitMotion';
import {StrikeMotion} from './strikeMotion';
import type { Kind, Place } from './geography';
import { boundsOf, placeName, countryName } from './geography';
import 'maplibre-gl/dist/maplibre-gl.css';
ml.setWorkerUrl(`${workerUrl}?v=6.13.0`);
export type MapMode = 'political' | 'regions' | 'population' | 'military' | 'detail' | 'economic' | 'diplomatic';
export const mapTitles: Record<MapMode, string> = { political: 'Classique', regions: 'Provinces', population: 'Population', military:'Militaire', detail: 'Détaillée',economic:'Économique',diplomatic:'Diplomatique' };
export type MapCountryState={code:string;income:number;debt:number;growth:number;unemployment:number;trust:number;alliance:boolean;trade:boolean;war:boolean;europe:boolean;bloc:number};
/** Vue Militaire depuis un autre pays (clic droit) : ce pays en bleu, ses alliés en vert, ses ennemis en rouge. */
export type MilitaryFocus={code:string;allies:string[];enemies:string[]};
export type AtlasData = Record<Kind, FeatureCollection>;
export type FocusOptions = { padding?: { top: number; bottom: number; left: number; right: number }; duration?: number; maxZoom?: number };
export type WorldMapHandle = { focus: (place: Place, options?: FocusOptions) => void; world: () => void; zoom: (delta: number) => void; flyTo: (point: [number, number], zoom?: number) => void };
type Props = { data: AtlasData; mode: MapMode; level: Kind; regionsVisible: boolean; citiesVisible: boolean; selected: Place | null; playerCode: string | null; onSelect: (place: Place) => void; onInspectCountry: (place: Place,point?:{x:number;y:number}) => void; onView: (view: { lat: number; lng: number; zoom: number }) => void; onReady: () => void; onDetailStatus: (value: string) => void;operations?:Operations;selectedEntity?:MilitaryEntity|null;commandGroup?:number|null;visibleBranches?:string[];foreignForces?:boolean;running?:boolean;onEntitySelect?:(entity:MilitaryEntity,additive?:boolean)=>void;commandGroups?:number[];zones?:ZoneAtlas|null;selectedArmy?:number|null;frontPick?:{color:string;label:string}|null;onFrontPick?:(country:string)=>void;onFrontPickCancel?:()=>void;onBorders?:(countries:string[])=>void;onStackSelect?:(ids:number[],additive:boolean)=>void;onTacticalOrder?:(order:TacticalOrder)=>void;onDeselect?:()=>void;revolts?:import('./statecraft').Revolt[];allies?:string[];onRevoltInspect?:()=>void;onWarInspect?:(campaign:number)=>void;picking?:boolean;playable?:string[] };
// Carte d’état-major : teintes franches pour les pays (deux voisins jamais de la même couleur), encre sombre pour les traits et les noms.
const palette = countryPalette;
const OCEAN = '#0e2131', INK = '#2c2b25', PAPER = '#f1ead6';
// Quadrillage tous les 15° : repère discret façon carte militaire.
const graticule = { type: 'FeatureCollection', features: [
  ...Array.from({ length: 25 }, (_, i) => -180 + i * 15).map(lng => ({ type: 'Feature', properties: {}, geometry: { type: 'LineString', coordinates: Array.from({ length: 33 }, (_, k) => [lng, -80 + k * 5]) } })),
  ...Array.from({ length: 11 }, (_, i) => -75 + i * 15).map(lat => ({ type: 'Feature', properties: {}, geometry: { type: 'LineString', coordinates: Array.from({ length: 73 }, (_, k) => [-180 + k * 5, lat]) } })),
] } as FeatureCollection;
const colors = ['match', ['%', ['get', 'id'], palette.length], ...palette.flatMap((c, i) => [i, c]), palette[0]] as unknown as ml.ExpressionSpecification;
// Fond de chaque pays selon son code, calculé par coloration des voisins.
const countryFillOf=(byCode:Map<string,string>)=>byCode.size?(['match',['get','ADM0_A3'],...[...byCode].flat(),palette[0]] as unknown as ml.ExpressionSpecification):colors;
const escapeHtml=(value:string)=>value.replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]!));
const routeFilter=(hovered:number)=>expression(['all',['==',['get','kind'],'route'],['any',['get','selected'],['==',['get','group'],hovered]]]);
const destinationFilter=(hovered:number)=>expression(['all',['==',['get','kind'],'destination'],['any',['get','selected'],['==',['get','group'],hovered]]]);
const expression = (value: unknown): ml.ExpressionSpecification => value as ml.ExpressionSpecification;
// Insigne de combat : disque rouge sombre cerclé d’or, deux épées croisées blanches. Sert aux guerres et aux assauts.
function warBadgeImage():ImageData{
  const size=96,c=size/2,canvas=document.createElement('canvas');canvas.width=canvas.height=size;
  const ctx=canvas.getContext('2d')!;
  // Ombre portée, disque, liseré or.
  ctx.beginPath();ctx.arc(c,c+2,40,0,Math.PI*2);ctx.fillStyle='rgba(8,14,20,.45)';ctx.fill();
  const disc=ctx.createRadialGradient(c,c-12,6,c,c,40);disc.addColorStop(0,'#b2382d');disc.addColorStop(1,'#5a1410');
  ctx.beginPath();ctx.arc(c,c,38,0,Math.PI*2);ctx.fillStyle=disc;ctx.fill();
  ctx.lineWidth=4;ctx.strokeStyle='#e8c27a';ctx.stroke();
  ctx.beginPath();ctx.arc(c,c,32,0,Math.PI*2);ctx.lineWidth=1.5;ctx.strokeStyle='rgba(232,194,122,.45)';ctx.stroke();
  // Épée : lame, garde, poignée, pommeau ; dessinée puis tournée de ±45°.
  const sword=(angle:number)=>{
    ctx.save();ctx.translate(c,c);ctx.rotate(angle);
    ctx.fillStyle='#f6f1e4';ctx.strokeStyle='#3a0d0a';ctx.lineWidth=1.2;
    ctx.beginPath();ctx.moveTo(0,-25);ctx.lineTo(3.2,-20);ctx.lineTo(3.2,9);ctx.lineTo(-3.2,9);ctx.lineTo(-3.2,-20);ctx.closePath();ctx.fill();ctx.stroke();
    ctx.fillStyle='#e8c27a';ctx.fillRect(-9,9,18,4);ctx.strokeRect(-9,9,18,4);
    ctx.fillStyle='#7a4a24';ctx.fillRect(-2,13,4,9);
    ctx.beginPath();ctx.arc(0,24,3.2,0,Math.PI*2);ctx.fillStyle='#e8c27a';ctx.fill();ctx.stroke();
    ctx.restore();
  };
  sword(Math.PI/4);sword(-Math.PI/4);
  return ctx.getImageData(0,0,size,size);
}
// Small countries remain a single visual territory; their underlying provinces
// are kept for game state and existing saves.
function compactCountries(regions: FeatureCollection): string[] {
  const totals = new Map<string, { area: number; count: number }>();
  for (const feature of regions.features) {
    const code = feature.properties?.adm0_a3;
    const geometry = feature.geometry;
    if (typeof code !== 'string' || !geometry || (geometry.type !== 'Polygon' && geometry.type !== 'MultiPolygon')) continue;
    const polygons = geometry.type === 'Polygon' ? [geometry.coordinates] : geometry.coordinates;
    const ringArea = (ring: number[][]) => Math.abs(ring.reduce((sum, point, i) => {
      const next = ring[(i + 1) % ring.length];
      return sum + (next[0] - point[0]) * Math.PI / 180 * (2 + Math.sin(point[1] * Math.PI / 180) + Math.sin(next[1] * Math.PI / 180));
    }, 0) * 6371 ** 2 / 2);
    const area = polygons.reduce((sum, polygon) => sum + Math.max(0, ringArea(polygon[0]) - polygon.slice(1).reduce((holes, ring) => holes + ringArea(ring), 0)), 0);
    const total = totals.get(code) || { area: 0, count: 0 };
    total.area += area; total.count++; totals.set(code, total);
  }
  return [...totals].filter(([, value]) => value.count > 1 && value.area < 30000).map(([code]) => code);
}
const troopLayers=['operation-detail','operation-icon','operation-dot'];
const entityLayers=[...troopLayers,'operation-place-dot','operation-place-icon','operation-label'];
const strikeLayers=['operation-strike-route','operation-strike-trail','operation-mission-pulse','operation-mission-dot','operation-mission-icon','operation-mission-label'];
// Simplification des frontières à l’affichage (pixels de tuile) : plus haut = tracé moins détaillé.
const BORDER_TOLERANCE = 1.5;
const style: ml.StyleSpecification = { version: 8, projection: { type: 'mercator' }, sources: {}, layers: [{ id: 'ocean', type: 'background', paint: { 'background-color': OCEAN } }] };
function mainBounds(place: Place) {
  if (place.kind !== 'countries' || place.feature.geometry.type !== 'MultiPolygon') return boundsOf(place.feature);
  // Focus the largest land mass; all overseas territories remain highlighted.
  const polygons = place.feature.geometry.coordinates;
  const area = (p: number[][][]) => Math.abs(p[0].reduce((sum, c, i) => { const next = p[0][(i + 1) % p[0].length]; return sum + c[0] * next[1] - next[0] * c[1]; }, 0));
  const largest = [...polygons].sort((a,b) => area(b) - area(a))[0];
  return boundsOf({ ...place.feature, geometry: { type: 'Polygon', coordinates: largest } });
}
export const WorldMap = memo(forwardRef<WorldMapHandle, Props & {territorialControls?:import('./nation').TerritoryControl[];foreignWars?:import('./nation').WorldWar[];military?:import('./military').MilitaryState;countryStates?:MapCountryState[];economicMetric?:string;diplomaticMetric?:string;elapsedHours?:number;militaryFocus?:MilitaryFocus|null;onMilitaryInspect?:(mission:boolean)=>void}>(function WorldMap(props, ref) {
  const container = useRef<HTMLDivElement>(null);
  const map = useRef<ml.Map | null>(null);
  const current = useRef(props); current.current = props;
  const [loaded, setLoaded] = useState(false);
  const zoneController=useRef<Map<number,string>>(new Map());
  const suppressContext=useRef(false);
  const bordersKey=useRef('');
  const bordersList=useRef<string[]>([]);
  // Mode désignation d’une frontière : pays survolé et fiche au survol.
  const pickHover=useRef<string|null>(null);
  const hoverPopupRef=useRef<ml.Popup|null>(null);
  const [viewZoom,setViewZoom]=useState(1);
  const [remoteLoaded, setRemoteLoaded] = useState(false);
  const remote = useRef<string[]>([]);
  const pendingRemote = useRef(false);
  const unitMotion=useRef(new UnitMotion());
  const strikeMotion=useRef(new StrikeMotion());
  const placesSignature=useRef('');
  const hoveredGroup=useRef(-1);
  useImperativeHandle(ref, () => ({
    focus(place, options) {
      const m = map.current; if (!m) return;
      if (place.feature.geometry.type === 'Point') m.flyTo({ center: place.feature.geometry.coordinates as [number, number], zoom: 9, duration: 1000 });
      else { const bounds = mainBounds(place); if (bounds) m.fitBounds(bounds, { padding: options?.padding ?? (window.innerWidth <= 650 ? { top: 75, bottom: window.innerHeight * .43, left: 25, right: 55 } : 100), maxZoom: options?.maxZoom ?? 7, duration: options?.duration ?? 1000, essential: true }); }
    },
    world() { map.current?.fitBounds([[-180,-60],[180,84]], { padding: 35, duration: 900 }); },
    zoom(delta) { const m = map.current; if (m) m.zoomTo(m.getZoom() + delta); },
    flyTo(point, zoom = 6) { map.current?.flyTo({ center: point, zoom: Math.max(zoom, map.current.getZoom()), duration: 900 }); },
  }), []);
  useEffect(() => {
    if (!container.current) return;
    const m = new ml.Map({ container: container.current, style, center: [0,20], zoom: 1, minZoom: .2, maxZoom: 16, maxPitch: 0, renderWorldCopies: false, attributionControl: false });
    map.current = m; placesSignature.current='';m.dragRotate.disable(); m.touchZoomRotate.disableRotation();
    m.addControl(new ml.ScaleControl({ unit: 'metric' }), 'bottom-left');
    m.on('moveend', () => { const c = m.getCenter(); current.current.onView({ lat: c.lat, lng: c.lng, zoom: m.getZoom() }); });
    m.on('zoomend',()=>setViewZoom(m.getZoom()));
    m.on('error', e => console.warn('Map resource:', e.error.message));
    m.on('load', () => {
      registerUnitImages(m);
      m.fitBounds([[-180,-60],[180,84]], { padding: 35, duration: 0 });
      // Tuiles calculées jusqu’au zoom 10 seulement, puis agrandies : une carte de stratégie n’a pas besoin
      // du détail d’une rue, et le zoom comme le déplacement demandent beaucoup moins de calcul.
      // Léger lissage des tracés (invisible à l’échelle des pays) et marge de tuile réduite.
      for (const kind of ['countries','regions','cities'] as Kind[]) m.addSource(kind, { type: 'geojson', data: props.data[kind], promoteId: 'id', maxzoom: 10, tolerance: kind === 'cities' ? 0.375 : BORDER_TOLERANCE, buffer: 64 });
      // Étiquettes : un seul point par pays ou province, au cœur de sa plus grande terre (jamais répété par île ni par tuile).
      m.addSource('country-labels', { type: 'geojson', data: countryLabelLines(props.data.countries), maxzoom: 10 });
      m.addSource('region-labels', { type: 'geojson', data: labelPoints(props.data.regions), maxzoom: 10 });
      for (const source of ['selection','player','territories','military-fronts','military-units','military-missions','operation-entities','operation-places','operation-routes','operation-missions','city-battles','war-summaries','revolts','rebels']) m.addSource(source, { type: 'geojson', data: { type: 'FeatureCollection', features: [] }, maxzoom: 12 });
      m.addSource('graticule', { type: 'geojson', data: graticule });
      m.addLayer({ id: 'graticule', type: 'line', source: 'graticule', paint: { 'line-color': '#9fc3d6', 'line-opacity': .09, 'line-width': .8 } });
      // Lueur côtière sous les terres : seul le côté mer reste visible.
      m.addLayer({ id: 'coast-glow', type: 'line', source: 'countries', paint: { 'line-color': '#5d8ea6', 'line-opacity': .35, 'line-blur': 6, 'line-width': ['interpolate',['linear'],['zoom'],1,5,6,14] } });
      m.addLayer({ id: 'country-fill', type: 'fill', source: 'countries', paint: { 'fill-color': countryFillOf(countryColors(props.data.countries)), 'fill-opacity': .97 } });
      m.addLayer({ id: 'region-fill', type: 'fill', source: 'regions', paint: { 'fill-color': colors, 'fill-opacity': 0 } });
      // Zones militaires (vue Militaire) : invisibles mais cliquables, surlignées quand une division peut s’y rendre.
      m.addSource('zones',{type:'geojson',data:{type:'FeatureCollection',features:[]},promoteId:'id',maxzoom:10,tolerance:BORDER_TOLERANCE,buffer:64});
      m.addLayer({id:'zone-fill',type:'fill',source:'zones',layout:{visibility:'none'},paint:{'fill-color':['match',['coalesce',['feature-state','order'],''],'attack','#e3605a','move','#8fc1ff','#000000'],'fill-opacity':['case',['==',['coalesce',['feature-state','order'],''],''],0,.34]}});
      // Limites de provinces : trait fin et discret ; seules les frontières nationales sont appuyées.
      m.addLayer({ id: 'region-border', type: 'line', source: 'regions', minzoom: 3, layout: { 'line-join': 'round' }, paint: { 'line-color': INK, 'line-opacity': ['interpolate',['linear'],['zoom'],3,.08,6,.2], 'line-width': ['interpolate',['linear'],['zoom'],3,.3,7,.7] } });
      m.addLayer({id:'zone-border',type:'line',source:'zones',minzoom:3.5,layout:{visibility:'none','line-join':'round'},paint:{'line-color':INK,'line-opacity':['interpolate',['linear'],['zoom'],3.5,.14,7,.32],'line-width':['interpolate',['linear'],['zoom'],3.5,.3,7,.8],'line-dasharray':[2,2]}});
      m.addLayer({ id: 'country-border', type: 'line', source: 'countries', layout: { 'line-join': 'round' }, paint: { 'line-color': INK, 'line-width': ['interpolate',['linear'],['zoom'],1,1,6,2.4] } });
      m.addLayer({ id: 'player-fill', type: 'fill', source: 'player', paint: { 'fill-color': '#ffe0a0', 'fill-opacity': .12 } });
      m.addLayer({ id: 'player-border', type: 'line', source: 'player', paint: { 'line-color': '#dfc181', 'line-width': 2.1 } });
      // Hachures d’occupation : la couleur dessous est celle de l’occupant, les rayures disent « temporaire ».
      {const canvas=document.createElement('canvas');canvas.width=canvas.height=16;const ctx=canvas.getContext('2d');if(ctx){ctx.strokeStyle='rgba(16,30,38,.55)';ctx.lineWidth=3;ctx.beginPath();for(const offset of [-16,0,16]){ctx.moveTo(offset,16);ctx.lineTo(offset+16,0);}ctx.stroke();m.addImage('occupation-hatch',ctx.getImageData(0,0,16,16),{pixelRatio:1});}}
      m.addLayer({id:'territory-fill',type:'fill',source:'territories',paint:{'fill-color':['get','owner_color'],'fill-opacity':.95}});
      m.addLayer({id:'territory-hatch',type:'fill',source:'territories',filter:['==',['get','occupied'],true],paint:{'fill-pattern':'occupation-hatch'}});
      m.addLayer({id:'territory-border',type:'line',source:'territories',filter:['all',['==',['get','occupied'],false],['get','is_player']],paint:{'line-color':'#dfc181','line-width':1.6}});
      m.addLayer({id:'territory-occupation-border',type:'line',source:'territories',filter:['==',['get','occupied'],true],paint:{'line-color':'#f3e2c3','line-width':1.4,'line-dasharray':[3,2]}});
      // Vue Militaire : contrôle peint zone par zone (raccord au front), hachures sur les zones tenues par un autre pays que leur propriétaire légal.
      m.addSource('zone-occupied',{type:'geojson',data:{type:'FeatureCollection',features:[]},maxzoom:10,tolerance:BORDER_TOLERANCE,buffer:64});
      m.addLayer({id:'zone-control',type:'fill',source:'zones',layout:{visibility:'none'},paint:{'fill-color':['coalesce',['feature-state','control_color'],'#98a1ac'],'fill-opacity':['case',['to-boolean',['feature-state','control_color']],.95,0]}});
      m.addLayer({id:'zone-occupied-hatch',type:'fill',source:'zone-occupied',layout:{visibility:'none'},paint:{'fill-pattern':'occupation-hatch'}});
      m.addLayer({id:'zone-occupied-border',type:'line',source:'zone-occupied',layout:{visibility:'none','line-join':'round'},paint:{'line-color':'#f3e2c3','line-opacity':.7,'line-width':1,'line-dasharray':[3,2]}});
      // Surlignage des ordres et limites de zones au-dessus du contrôle.
      m.moveLayer('zone-border');m.moveLayer('zone-fill');
      m.addLayer({id:'enemy-border',type:'line',source:'countries',filter:['in',['get','ADM0_A3'],['literal',[]]],paint:{'line-color':'#e3605a','line-width':['interpolate',['linear'],['zoom'],1,1.4,6,2.6]}});
      m.addLayer({id:'military-front-fill',type:'fill',source:'military-fronts',layout:{visibility:'none'},paint:{'fill-color':['case',['==',['get','status'],'active'],'#b96452','#ddac65'],'fill-opacity':.62}});
      m.addLayer({id:'military-front-border',type:'line',source:'military-fronts',layout:{visibility:'none'},paint:{'line-color':'#ffd5a0','line-width':2.5,'line-dasharray':[2,2]}});
      m.addSource('front-line',{type:'geojson',data:{type:'FeatureCollection',features:[]}});
      m.addLayer({id:'front-line-casing',type:'line',source:'front-line',layout:{visibility:'none','line-join':'round','line-cap':'round'},paint:{'line-color':'#1c1414','line-opacity':.75,'line-width':['interpolate',['linear'],['zoom'],2,4,7,8]}});
      m.addLayer({id:'front-line',type:'line',source:'front-line',layout:{visibility:'none','line-join':'round','line-cap':'round'},paint:{'line-color':['case',['get','player'],'#ff5a4a','#f2a65a'],'line-width':['interpolate',['linear'],['zoom'],2,2,7,4.5]}});
      // Frontières tenues par les armées, et frontière visée au survol quand une armée est sélectionnée.
      m.addSource('army-front',{type:'geojson',data:{type:'FeatureCollection',features:[]}});
      m.addLayer({id:'army-front',type:'line',source:'army-front',layout:{visibility:'none','line-join':'round','line-cap':'round'},paint:{'line-color':['get','color'],'line-width':['interpolate',['linear'],['zoom'],2,['case',['get','selected'],4,2.5],7,['case',['get','selected'],8,5]],'line-opacity':['case',['get','selected'],1,.8],'line-offset':['interpolate',['linear'],['zoom'],2,-2,7,-5]}});
      // Frontière survolée en mode désignation : zones à tenir teintées, halo et trait clair le long de la frontière.
      m.addSource('army-preview',{type:'geojson',data:{type:'FeatureCollection',features:[]}});
      m.addLayer({id:'army-preview-zone',type:'fill',source:'army-preview',filter:['==',['get','part'],'zone'],layout:{visibility:'none'},paint:{'fill-color':['get','color'],'fill-opacity':.24}});
      m.addLayer({id:'army-preview-glow',type:'line',source:'army-preview',filter:['==',['get','part'],'line'],layout:{visibility:'none','line-join':'round','line-cap':'round'},paint:{'line-color':['get','color'],'line-width':['interpolate',['linear'],['zoom'],2,10,7,24],'line-blur':['interpolate',['linear'],['zoom'],2,5,7,12],'line-opacity':.6}});
      m.addLayer({id:'army-preview',type:'line',source:'army-preview',filter:['==',['get','part'],'line'],layout:{visibility:'none','line-join':'round','line-cap':'round'},paint:{'line-color':'#fffaf0','line-width':['interpolate',['linear'],['zoom'],2,2.4,7,5],'line-opacity':.95}});
      m.addLayer({id:'foreign-front-label',type:'symbol',source:'military-fronts',filter:['has','foreign_label'],layout:{visibility:'none','text-field':['get','foreign_label'],'text-font':['Arial'],'text-size':12,'text-max-width':16},paint:{'text-color':'#ffdbb1','text-halo-color':'#302e34','text-halo-width':1.5}});
      m.addLayer({ id: 'selected-fill', type: 'fill', source: 'selection', paint: { 'fill-color': '#d6b66e', 'fill-opacity': .3 } });
      m.addLayer({ id: 'selected-border', type: 'line', source: 'selection', paint: { 'line-color': '#ffdc8d', 'line-width': 2.5 } });
      // Noms de pays posés en courbe le long du pays : la taille suit la taille réelle du pays à l’écran
      // (double à chaque zoom), plafonnée ; un nom trop petit pour être lu reste caché.
      m.addLayer({ id: 'country-label', type: 'symbol', source: 'country-labels', maxzoom: 6.5, layout: { 'symbol-placement': 'line-center', 'symbol-sort-key': ['-',0,['get','label_fit']], 'text-field': ['coalesce',['get','NAME_FR'],['get','ADMIN']], 'text-font': ['Arial'], 'text-size': expression(['interpolate',['linear'],['zoom'],...labelZooms.flatMap(z=>[z,['min',72,['max',1,['*',['get','label_fit'],2**z]]]])]), 'text-transform': 'uppercase', 'text-letter-spacing': expression(['get','label_spacing']), 'text-max-angle': 38, 'text-keep-upright': true, 'text-rotation-alignment': 'map', 'text-pitch-alignment': 'map', 'text-padding': 2 }, paint: { 'text-color': INK, 'text-halo-color': 'rgba(241,234,214,.55)', 'text-halo-width': 1, 'text-halo-blur': .6, 'text-opacity': expression(['interpolate',['linear'],['zoom'],...labelZooms.flatMap(z=>[z,['case',['<',['*',['get','label_fit'],2**z],7],0,z>=6?0:z>=5?.55:.8]])]) } });
      m.addLayer({ id: 'region-label', type: 'symbol', source: 'region-labels', minzoom: 4, maxzoom: 12, layout: { 'symbol-sort-key': ['-',0,['get','label_area']], 'text-field': ['coalesce',['get','name_fr'],['get','name']], 'text-font': ['Arial'], 'text-size': ['interpolate',['linear'],['zoom'],4,9,8,12], 'text-max-width': 8, 'text-transform': 'uppercase', 'text-letter-spacing': .1, 'text-padding': 6 }, paint: { 'text-color': '#4a483d', 'text-halo-color': PAPER, 'text-halo-width': 1.1 } });
      m.addLayer({id:'territory-label',type:'symbol',source:'territories',minzoom:3.5,layout:{'text-field':['get','control_label'],'text-font':['Arial'],'text-size':11,'text-max-width':14},paint:{'text-color':'#ffffff','text-halo-color':'#142b3b','text-halo-width':1.6}});
      const cityFilter: ml.FilterSpecification = ['any',['==',['get','REGION_RANK'],1],['all',['==',['get','FEATURECLA'],'Admin-0 capital'],['==',['get','REGION_ID'],null]]] as ml.FilterSpecification;
      // Villes et capitales : invisibles en vue d’ensemble, elles apparaissent à l’échelle d’une région.
      m.addLayer({ id: 'city-dot', type: 'circle', source: 'cities', minzoom: 4, filter: cityFilter, paint: { 'circle-radius': ['case',['==',['get','FEATURECLA'],'Admin-0 capital'],4.5,3], 'circle-color': ['case',['==',['get','FEATURECLA'],'Admin-0 capital'],'#9e2b25',INK], 'circle-stroke-color': PAPER, 'circle-stroke-width': ['case',['==',['get','FEATURECLA'],'Admin-0 capital'],2,1.3] } });
      m.addLayer({ id: 'city-label', type: 'symbol', source: 'cities', minzoom: 5, filter: cityFilter, layout: { 'text-field': ['get','NAME'], 'text-font': ['Arial'], 'text-size': 12, 'text-anchor': 'top', 'text-offset': [0,.7] }, paint: { 'text-color': INK, 'text-halo-color': PAPER, 'text-halo-width': 1.4 } });
      m.addLayer({ id: 'selected-point', type: 'circle', source: 'selection', filter: ['==',['geometry-type'],'Point'], paint: { 'circle-radius': 8, 'circle-color': '#ffdc8d', 'circle-opacity': .8, 'circle-stroke-width': 2, 'circle-stroke-color': '#fff' } });
      m.addLayer({id:'military-unit-dot',type:'circle',source:'military-units',layout:{visibility:'none'},paint:{'circle-radius':['interpolate',['linear'],['get','count'],1,17,20,20],'circle-color':['case',['>', ['get','moving'],0],'#d69963','#dedfa4'],'circle-stroke-color':'#384947','circle-stroke-width':2}});
      m.addLayer({id:'military-unit-label',type:'symbol',source:'military-units',layout:{visibility:'none','text-field':['get','label'],'text-font':['Arial'],'text-size':11,'text-anchor':'top','text-offset':[0,2.0]},paint:{'text-color':'#fff3cb','text-halo-color':'#283d43','text-halo-width':1.5}});
      m.addLayer({id:'military-type-icon',type:'symbol',source:'military-units',layout:{visibility:'none','icon-image':['get','icon'],'icon-size':.65,'icon-allow-overlap':true,'icon-ignore-placement':true}});
      m.addLayer({id:'military-mission-dot',type:'circle',source:'military-missions',layout:{visibility:'none'},paint:{'circle-radius':11,'circle-color':'#c95743','circle-opacity':.8,'circle-stroke-color':'#ffd4a5','circle-stroke-width':2}});
      m.addLayer({id:'military-mission-label',type:'symbol',source:'military-missions',layout:{visibility:'none','text-field':['get','label'],'text-font':['Arial'],'text-size':12,'text-anchor':'bottom','text-offset':[0,-1.2],'text-allow-overlap':true},paint:{'text-color':'#ffdbb1','text-halo-color':'#302e34','text-halo-width':1.5}});
      // Trajets : uniquement pour l’unité sélectionnée ou survolée.
      m.addLayer({id:'operation-route-outline',type:'line',source:'operation-routes',filter:routeFilter(-1),layout:{visibility:'none','line-cap':'round'},paint:{'line-color':'#112533','line-width':5,'line-opacity':.9}});
      m.addLayer({id:'operation-route',type:'line',source:'operation-routes',filter:routeFilter(-1),layout:{visibility:'none','line-cap':'round'},paint:{'line-color':['get','color'],'line-width':2.6,'line-opacity':.95,'line-dasharray':[2.5,2]}});
      m.addLayer({id:'operation-destination',type:'circle',source:'operation-routes',filter:destinationFilter(-1),layout:{visibility:'none'},paint:{'circle-color':'#102333','circle-radius':5,'circle-stroke-color':['get','color'],'circle-stroke-width':2}});
      // Villes : point clair cerclé de la couleur du pays ; ville occupée remplie de la couleur de l’occupant.
      m.addLayer({id:'operation-place-dot',type:'circle',source:'operation-places',layout:{visibility:'none'},paint:{'circle-radius':['case',['==',['get','kind'],'base'],7,['to-boolean',['get','occupied']],5.5,4],'circle-color':['case',['==',['get','kind'],'base'],'#102333',['to-boolean',['get','occupied']],['get','color'],'#eef2f4'],'circle-stroke-width':['case',['to-boolean',['get','occupied']],2,1.8],'circle-stroke-color':['case',['to-boolean',['get','occupied']],'#ffffff',['get','color']]}});
      m.addLayer({id:'operation-place-icon',type:'symbol',source:'operation-places',filter:['==',['get','kind'],'base'],layout:{visibility:'none','icon-image':['get','icon'],'icon-size':.25,'icon-allow-overlap':true,'icon-ignore-placement':true}});
      // Unités : disque teinté selon le camp (bleu nous, rouge ennemi, vert allié), nom du pays sous les unités étrangères.
      m.addLayer({id:'operation-dot',type:'circle',source:'operation-entities',layout:{visibility:'none','circle-sort-key':['-',0,['get','priority']]},paint:{'circle-radius':['case',['get','selected'],15,12],'circle-color':['get','fill'],'circle-opacity':.97,'circle-stroke-width':['case',['get','selected'],2.8,2],'circle-stroke-color':['get','rim']}});
      m.addLayer({id:'operation-icon',type:'symbol',source:'operation-entities',layout:{visibility:'none','symbol-sort-key':['get','priority'],'icon-image':['get','icon'],'icon-size':.39,'icon-padding':1,'text-field':['get','count_label'],'text-font':['Arial'],'text-size':11,'text-anchor':'top','text-offset':[0,1.22],'text-optional':true,'text-padding':1},paint:{'text-color':['get','text_color'],'text-halo-color':'#102333','text-halo-width':2}});
      m.addLayer({id:'operation-label',type:'symbol',source:'operation-places',filter:['all',['!=',['get','kind'],'group'],['!',['to-boolean',['get','battle']]]],minzoom:4.5,layout:{visibility:'none','text-field':['get','label'],'text-font':['Arial'],'text-size':11,'text-anchor':'top','text-offset':[0,1.1],'text-max-width':15},paint:{'text-color':['coalesce',['get','label_color'],'#e3edf3'],'text-halo-color':'#102333','text-halo-width':2}});
      m.addLayer({id:'operation-detail',type:'symbol',source:'operation-entities',layout:{visibility:'none','symbol-sort-key':['get','priority'],'text-field':['step',['zoom'],['get','overview_label'],4.5,['get','detail_label']],'text-font':['Arial'],'text-size':11,'text-anchor':'bottom','text-offset':[0,-1.48],'text-ignore-placement':true},paint:{'text-color':['get','activity_color'],'text-halo-color':'#102333','text-halo-width':2}});
      m.addLayer({id:'operation-strike-route',type:'line',source:'operation-missions',filter:['==',['get','kind'],'planned'],layout:{visibility:'none'},paint:{'line-color':'#ffe096','line-width':1.7,'line-opacity':.8,'line-dasharray':[1,2]}},'operation-place-dot');
      m.addLayer({id:'operation-strike-trail',type:'line',source:'operation-missions',filter:['==',['get','kind'],'trail'],layout:{visibility:'none','line-cap':'round'},paint:{'line-color':'#ffa353','line-width':3.5,'line-blur':.65}});
      m.addLayer({id:'operation-mission-pulse',type:'circle',source:'operation-missions',filter:['==',['get','kind'],'pulse'],layout:{visibility:'none'},paint:{'circle-color':'transparent','circle-radius':['get','radius'],'circle-stroke-color':['get','color'],'circle-stroke-width':2,'circle-stroke-opacity':['get','opacity']}});
      m.addLayer({id:'operation-mission-dot',type:'circle',source:'operation-missions',filter:['in',['get','kind'],['literal',['target','result']]],layout:{visibility:'none'},paint:{'circle-color':'#202c34','circle-radius':5,'circle-stroke-color':['get','color'],'circle-stroke-width':2}});
      m.addLayer({id:'operation-mission-icon',type:'symbol',source:'operation-missions',filter:['==',['get','kind'],'flight'],layout:{visibility:'none','icon-image':unitImageId('projectile'),'icon-size':.57,'icon-rotate':['get','bearing'],'icon-rotation-alignment':'map','icon-allow-overlap':true,'icon-ignore-placement':true}});
      m.addLayer({id:'operation-mission-label',type:'symbol',source:'operation-missions',filter:['has','label'],layout:{visibility:'none','symbol-sort-key':['get','priority'],'text-field':['get','label'],'text-font':['Arial'],'text-size':12,'text-radial-offset':1.15,'text-variable-anchor':['right','left','top','bottom'],'text-ignore-placement':true},paint:{'text-color':['get','color'],'text-halo-color':'#172831','text-halo-width':2}});
      m.addImage('war-badge',warBadgeImage(),{pixelRatio:2});
      // Halo qui pulse doucement autour des guerres et des assauts (rayon et opacité animés plus bas).
      m.addLayer({id:'city-battle-pulse',type:'circle',source:'city-battles',layout:{visibility:'none'},paint:{'circle-radius':14,'circle-color':'transparent','circle-stroke-color':'#ff6b57','circle-stroke-width':2,'circle-stroke-opacity':.6}});
      m.addLayer({id:'city-battle-dot',type:'symbol',source:'city-battles',layout:{visibility:'none','icon-image':'war-badge','icon-size':.42,'icon-allow-overlap':true,'icon-ignore-placement':true}});
      for(let progress=0;progress<=100;progress+=5){const canvas=document.createElement('canvas');canvas.width=52;canvas.height=52;const ctx=canvas.getContext('2d');if(!ctx)continue;ctx.lineWidth=5;ctx.strokeStyle='#553b36';ctx.beginPath();ctx.arc(26,26,21,0,Math.PI*2);ctx.stroke();if(progress>0){ctx.strokeStyle='#ffd080';ctx.lineCap='round';ctx.beginPath();ctx.arc(26,26,21,-Math.PI/2,-Math.PI/2+Math.PI*2*progress/100);ctx.stroke();}m.addImage(`battle-progress-${progress}`,ctx.getImageData(0,0,52,52),{pixelRatio:1});}
      m.addLayer({id:'city-battle-progress',type:'symbol',source:'city-battles',layout:{visibility:'none','icon-image':['concat','battle-progress-',['to-string',['get','progress_step']]],'icon-size':.62,'icon-allow-overlap':true,'icon-ignore-placement':true}});
      m.addLayer({id:'city-battle-label',type:'symbol',source:'city-battles',layout:{visibility:'none','text-field':['get','label'],'text-font':['Arial'],'text-size':11,'text-anchor':'top','text-offset':[0,1.5],'text-allow-overlap':false},paint:{'text-color':'#ffdea9','text-halo-color':'#182c31','text-halo-width':2}});
      m.addLayer({id:'war-summary-pulse',type:'circle',source:'war-summaries',layout:{visibility:'none'},paint:{'circle-radius':20,'circle-color':'transparent','circle-stroke-color':'#ff6b57','circle-stroke-width':2.5,'circle-stroke-opacity':.6}});
      m.addLayer({id:'war-summary-dot',type:'symbol',source:'war-summaries',layout:{visibility:'none','icon-image':'war-badge','icon-size':.78,'icon-allow-overlap':true,'icon-ignore-placement':true}});
      m.addLayer({id:'war-summary-marker',type:'symbol',source:'war-summaries',layout:{visibility:'none','text-field':['upcase',['get','label']],'text-font':['Arial'],'text-size':11,'text-letter-spacing':.08,'text-anchor':'top','text-offset':[0,1.9],'text-allow-overlap':true},paint:{'text-color':'#f6e3bd','text-halo-color':'#2a0f0c','text-halo-width':2}});
      m.addLayer({id:'revolt-dot',type:'circle',source:'revolts',paint:{'circle-color':'#df9244','circle-radius':12,'circle-stroke-color':'#ffe5b7','circle-stroke-width':2}});
      m.addLayer({id:'revolt-label',type:'symbol',source:'revolts',layout:{'text-field':['get','label'],'text-font':['Arial'],'text-size':11,'text-anchor':'bottom','text-offset':[0,-1.5]},paint:{'text-color':'#ffdfb5','text-halo-color':'#162d37','text-halo-width':2}});
      // Rebelles : cible rouge sombre cerclée, visible sur toutes les cartes comme les révoltes.
      m.addLayer({id:'rebel-halo',type:'circle',source:'rebels',paint:{'circle-color':'#8f1d22','circle-radius':['interpolate',['linear'],['get','fighters'],500,14,8000,24],'circle-opacity':.22,'circle-stroke-color':'#ff8a7a','circle-stroke-width':1,'circle-stroke-opacity':.6}});
      m.addLayer({id:'rebel-dot',type:'circle',source:'rebels',paint:{'circle-color':'#5c1115','circle-radius':9,'circle-stroke-color':'#ffb0a3','circle-stroke-width':2}});
      m.addLayer({id:'rebel-label',type:'symbol',source:'rebels',layout:{'text-field':['get','label'],'text-font':['Arial'],'text-size':11,'text-anchor':'top','text-offset':[0,1.4]},paint:{'text-color':'#ffc2b8','text-halo-color':'#1a0d10','text-halo-width':2}});
      setLoaded(true); current.current.onReady();
    });
    const giveMapOrder=(e:ml.MapMouseEvent)=>{
      const p=current.current;
      if(p.mode!=='military'||p.commandGroup==null||!p.onTacticalOrder)return false;
      const group=p.operations?.groups.find(g=>g.id===p.commandGroup&&g.country===p.playerCode&&g.status!=='destroyed');
      if(!group)return false;
      const hits=m.queryRenderedFeatures(e.point,{layers:entityLayers});
      const marker=hits.find(f=>f.properties.country!==group.country)||hits[0];
      const entity=marker?{kind:marker.properties.kind as MilitaryEntity['kind'],id:Number(marker.properties.id)}:undefined;
      const item=entity?(entity.kind==='group'?p.operations?.groups.find(g=>g.id===entity.id):entity.kind==='base'?p.operations?.bases.find(b=>b.id===entity.id):p.operations?.cities.find(c=>c.id===entity.id)):undefined;
      const position:Point=item?.position||[e.lngLat.lng,e.lngLat.lat];
      const region=m.queryRenderedFeatures(m.project(position),{layers:['region-fill']})[0];
      const zone=m.queryRenderedFeatures(m.project(position),{layers:['zone-fill']})[0];
      const city=!entity?m.queryRenderedFeatures(e.point,{layers:['city-dot','city-label']})[0]:undefined;
      p.onTacticalOrder({entity,placeId:city?Number(city.properties.PLACE_ID):undefined,region:region?Number(region.properties.id):-1,zone:zone?Number(zone.properties.id):undefined,position,naval:e.originalEvent.shiftKey});return true;
    };
    const stackOf=(f:ml.MapGeoJSONFeature)=>String(f.properties.stack||'').split(',').filter(Boolean).map(Number);
    const ownGroupAt=(point:ml.MapMouseEvent["point"]):(MilitaryEntity&{stack:number[]})|undefined=>{
      const p=current.current;
      const hits=m.queryRenderedFeatures(point,{layers:troopLayers}).filter(f=>f.properties.kind==='group'&&f.properties.country===p.playerCode);
      const ids=[...new Set(hits.map(f=>Number(f.properties.id)))].sort((a,b)=>a-b);
      if(!ids.length)return;
      const selected=p.selectedEntity?.kind==='group'?p.selectedEntity.id:-1;
      const id=ids.includes(selected)?selected:ids[0];const hit=hits.find(f=>Number(f.properties.id)===id);
      return {kind:'group',id,stack:hit?stackOf(hit):[]};
    };
    // Clic (ou Maj+clic) sur un pion de divisions : toute la pile est sélectionnée.
    const pickOwn=(point:ml.MapMouseEvent["point"],shift:boolean)=>{
      const p=current.current;const own=ownGroupAt(point);if(!own)return false;
      if(own.stack.length&&p.onStackSelect){p.onStackSelect(own.stack,shift);return true;}
      const additive=shift&&p.commandGroup!=null;if(!additive&&p.selectedEntity?.kind===own.kind&&p.selectedEntity.id===own.id)p.onDeselect?.();else p.onEntitySelect?.(own,additive);return true;
    };
    // Désignation d’une frontière : pays voisin pointé par la souris (sa zone, ou la zone étrangère la plus proche
    // quand on pointe une zone à nous sur la frontière).
    const frontAt=(e:ml.MapMouseEvent):string|null=>{
      const p=current.current,atlas=p.zones;if(!atlas||!p.playerCode)return null;
      const hit=m.queryRenderedFeatures(e.point,{layers:['zone-fill']})[0];if(!hit)return null;
      const zone=Number(hit.properties.id),controllers=zoneController.current,owner=controllers.get(zone);
      const country=owner&&owner!==p.playerCode?owner:borderCountryAt(atlas,controllers,p.playerCode,zone,[e.lngLat.lng,e.lngLat.lat]);
      return country&&bordersList.current.includes(country)?country:null;
    };
    /** Zones à nous qui touchent `country` : là où l’armée prendra position. */
    const frontZones=(country:string)=>{
      const p=current.current,atlas=p.zones,controllers=zoneController.current,own=new Set<number>();
      if(atlas)for(const z of atlas.list)if(controllers.get(z.id)===p.playerCode&&z.neighbors.some(n=>controllers.get(n)===country))own.add(z.id);
      return own;
    };
    const showFrontPreview=(country:string|null)=>{
      const p=current.current,source=m.getSource('army-preview') as ml.GeoJSONSource|undefined;if(!source)return 0;
      if(!country||!p.zones||!p.playerCode){source.setData({type:'FeatureCollection',features:[]});return 0;}
      const color=p.frontPick?.color||'#ffd27a',own=frontZones(country);
      const zones=p.zones.geo.features.filter(f=>own.has(Number(f.properties?.id))).map(f=>({...f,properties:{part:'zone',color}}));
      source.setData({type:'FeatureCollection',features:[...zones,{type:'Feature',geometry:{type:'MultiLineString',coordinates:borderSegments(p.zones,zoneController.current,p.playerCode,country)},properties:{part:'line',color}}]});
      return own.size;
    };
    let pickZones=0;
    const frontCard=(country:string)=>{
      const p=current.current,o=p.operations;
      const war=!!o?.campaigns.some(c=>c.active&&((c.a===p.playerCode&&c.b===country)||(c.b===p.playerCode&&c.a===country)));
      const f=p.data.countries.features.find(v=>v.properties?.ADM0_A3===country);const name=f?placeName('countries',f.properties||{}):country;
      const held=(o?.armies||[]).filter(a=>a.country===p.playerCode&&a.front===country).map(a=>a.name);
      return `<div class="map-hover-card front-pick-card"><header class="${war?'enemy':'neutral'}"><span>${countryFlag(country)}</span><div><strong>Frontière ${escapeHtml(name)}</strong><small>${war?'En guerre':'En paix'} · clic pour affecter ${escapeHtml(p.frontPick?.label||'')}</small></div></header>`
        +`<p><span>Zones à tenir</span><b>${pickZones}</b></p>`+(held.length?`<p><span>Déjà tenue par</span><b>${escapeHtml(held.join(', '))}</b></p>`:'')+'</div>';
    };
    const hoverFront=(e:ml.MapMouseEvent)=>{
      const country=frontAt(e),popup=hoverPopupRef.current;
      if(country!==pickHover.current){pickHover.current=country;pickZones=showFrontPreview(country);}
      if(popup){if(country){popup.setLngLat(e.lngLat).setHTML(frontCard(country));if(!popup.isOpen())popup.addTo(m);}else if(popup.isOpen())popup.remove();}
      m.getCanvas().style.cursor=country?'pointer':'not-allowed';
    };
    // Vue Militaire : glisser au clic gauche trace un rectangle de sélection (Maj : ajoute à la sélection) ;
    // la carte se déplace en glissant au clic droit ou au clic molette, ou avec les flèches du clavier.
    {
      const container=m.getCanvasContainer();
      let box:{start:ml.Point;el:HTMLDivElement|null;shift:boolean}|null=null;
      let pan:{x:number;y:number;moved:boolean}|null=null;
      const local=(ev:MouseEvent)=>{const r=container.getBoundingClientRect();return new ml.Point(ev.clientX-r.left,ev.clientY-r.top);};
      const militaryOn=()=>{const p=current.current;return p.mode==='military'&&!!p.operations?.initialized&&!p.picking;};
      // Rectangle abandonné (relâché hors de la fenêtre, nouveau clic, mode quitté) : toujours retiré.
      const dropBox=()=>{box?.el?.remove();box=null;};
      window.addEventListener('blur',dropBox);
      window.addEventListener('mousedown',ev=>{
        dropBox();
        if(!militaryOn()||!(ev.target instanceof Node)||!container.contains(ev.target))return;
        if(ev.button===1||ev.button===2){if(ev.button===1)ev.preventDefault();pan={x:ev.clientX,y:ev.clientY,moved:false};return;}
        if(ev.button!==0||!current.current.onStackSelect||current.current.frontPick)return;
        // Pas de sélection du texte de l'interface pendant le tracé.
        ev.preventDefault();
        box={start:local(ev),el:null,shift:ev.shiftKey};
      },true);
      window.addEventListener('mousemove',ev=>{
        if(pan){const dx=ev.clientX-pan.x,dy=ev.clientY-pan.y;if(!pan.moved&&Math.abs(dx)+Math.abs(dy)<4)return;pan.moved=true;suppressContext.current=true;pan.x=ev.clientX;pan.y=ev.clientY;m.panBy([-dx,-dy],{duration:0});return;}
        if(!box)return;
        // Bouton déjà relâché sans que l'événement nous parvienne : le rectangle est abandonné.
        if(!(ev.buttons&1)||!militaryOn()){dropBox();return;}
        const q=local(ev),s=box.start;
        if(!box.el){if(Math.abs(q.x-s.x)<5&&Math.abs(q.y-s.y)<5)return;box.el=document.createElement('div');box.el.className='map-select-box';container.appendChild(box.el);}
        Object.assign(box.el.style,{left:Math.min(s.x,q.x)+'px',top:Math.min(s.y,q.y)+'px',width:Math.abs(q.x-s.x)+'px',height:Math.abs(q.y-s.y)+'px'});
      });
      window.addEventListener('mouseup',ev=>{
        if(pan&&(ev.button===1||ev.button===2)){const moved=pan.moved;pan=null;if(moved)setTimeout(()=>{suppressContext.current=false;},50);return;}
        if(!box||ev.button!==0)return;const {start:s,el,shift}=box;box=null;
        // Simple clic : laissé au gestionnaire de clic de la carte.
        if(!el)return;el.remove();
        const p=current.current;const q=local(ev);
        const hits=m.queryRenderedFeatures([[Math.min(s.x,q.x),Math.min(s.y,q.y)],[Math.max(s.x,q.x),Math.max(s.y,q.y)]],{layers:troopLayers}).filter(f=>f.properties.kind==='group'&&f.properties.country===p.playerCode);
        const ids=[...new Set(hits.flatMap(f=>{const stack=stackOf(f);return stack.length?stack:[Number(f.properties.id)];}))];
        if(ids.length)p.onStackSelect?.(ids,shift);else if(!shift)p.onDeselect?.();
      },true);
    }
    m.on('click', e => {
      // Choix du pays : la carte sert de sélecteur, seuls les pays comptent.
      if(current.current.picking){const p=current.current;const hit=m.queryRenderedFeatures([[e.point.x-4,e.point.y-4],[e.point.x+4,e.point.y+4]],{layers:['country-fill']})[0];if(!hit)return;const feature=p.data.countries.features.find(f=>f.properties?.id===hit.properties.id);if(feature)p.onSelect({kind:'countries',feature,name:placeName('countries',feature.properties||{}),country:countryName('countries',feature.properties||{})});return;}
      if (e.originalEvent.button !== 0) return;
      if (!m.getLayer('country-fill')) return;
      const p = current.current;
      if(p.frontPick&&p.mode==='military'){const country=frontAt(e);if(country)p.onFrontPick?.(country);return;}
      if(p.mode==='military'&&p.operations?.initialized){
        if(pickOwn(e.point,e.originalEvent.shiftKey))return;
      }
      if(p.mode==='diplomatic'||(p.mode==='military'&&p.commandGroup==null)){const war=m.queryRenderedFeatures(e.point,{layers:['war-summary-marker','war-summary-dot']})[0];if(war){p.onWarInspect?.(Number(war.properties.campaign));return;}}
      if(m.queryRenderedFeatures(e.point,{layers:['revolt-dot','revolt-label']}).length){p.onRevoltInspect?.();return;}
      if(p.mode==='military'&&p.operations?.initialized){
        const hit=m.queryRenderedFeatures(e.point,{layers:entityLayers})[0];
        if(!hit&&m.queryRenderedFeatures(e.point,{layers:['operation-mission-dot','operation-mission-label','operation-mission-icon']}).length){p.onMilitaryInspect?.(true);return;}
        if(hit){p.onEntitySelect?.({kind:hit.properties.kind as MilitaryEntity['kind'],id:Number(hit.properties.id)});return;}
        if(m.queryRenderedFeatures(e.point,{layers:['city-battle-dot','city-battle-progress','city-battle-label']}).length){p.onMilitaryInspect?.(false);return;}
        const city=m.queryRenderedFeatures(e.point,{layers:['city-dot','city-label']})[0];if(city){const feature=p.data.cities.features.find(f=>f.properties?.id===city.properties.id);if(feature)p.onSelect({kind:'cities',feature,name:placeName('cities',feature.properties||{}),country:countryName('cities',feature.properties||{})});return;}
      }
      if(p.mode==='military'&&p.operations?.initialized)p.onDeselect?.();
      if(p.mode==='military'&&p.onMilitaryInspect){const hit=m.queryRenderedFeatures(e.point,{layers:['military-unit-dot','military-type-icon','military-mission-dot']})[0];if(hit){p.onMilitaryInspect(hit.source==='military-missions');return;}}
      const layers = p.level === 'cities' && p.citiesVisible ? ['city-dot'] : p.level === 'regions' && p.regionsVisible ? ['region-fill'] : ['country-fill'];
      const hit = m.queryRenderedFeatures([[e.point.x-4,e.point.y-4],[e.point.x+4,e.point.y+4]], { layers })[0];
      if (!hit) return;
      const kind = hit.source as Kind; const feature = p.data[kind].features.find(f => f.properties?.id === hit.properties.id);
      if (feature) p.onSelect({ kind, feature, name: placeName(kind, feature.properties || {}), country: countryName(kind, feature.properties || {}) });
    });
    const hoverPopup=new ml.Popup({closeButton:false,closeOnClick:false,className:'map-hover',offset:18,maxWidth:'260px'});hoverPopupRef.current=hoverPopup;
    const setHovered=(id:number)=>{
      if(hoveredGroup.current===id)return;
      hoveredGroup.current=id;
      m.setFilter('operation-route-outline',routeFilter(id));m.setFilter('operation-route',routeFilter(id));m.setFilter('operation-destination',destinationFilter(id));
    };
    // Fiche au survol : pays, camp et état de l’unité, de la ville ou de l’assaut pointé.
    const hoverCard=(point:ml.MapMouseEvent['point']):{html:string;at:Point;group?:number;passive?:boolean}|undefined=>{
      const p=current.current,o=p.operations;
      if(p.mode!=='military'||!o?.initialized)return;
      const enemies=new Set(o.campaigns.filter(c=>c.active&&(c.a===p.playerCode||c.b===p.playerCode)).map(c=>c.a===p.playerCode?c.b:c.a));
      const allies=new Set(p.allies||[]);
      const side=(code:string)=>code===p.playerCode?['us','Vos forces']:enemies.has(code)?['enemy','Ennemi']:allies.has(code)?['ally','Allié']:['neutral','Neutre'];
      const country=(code:string)=>{const f=p.data.countries.features.find(v=>v.properties?.ADM0_A3===code);return f?placeName('countries',f.properties||{}):code;};
      const head=(code:string,title:string)=>{const [cls,label]=side(code);return `<header class="${cls}"><span>${countryFlag(code)}</span><div><strong>${escapeHtml(title)}</strong><small>${escapeHtml(country(code))} · ${label}</small></div></header>`;};
      const line=(label:string,value:string)=>`<p><span>${escapeHtml(label)}</span><b>${escapeHtml(value)}</b></p>`;
      const regionName=(id:number|null|undefined)=>{if(id==null)return '';const f=p.data.regions.features.find(r=>Number(r.properties?.id)===id);return f?placeName('regions',f.properties||{}):'';};
      const siege=(b:CityBattle)=>{return line('Assaillant',`${country(b.attacker)} · ${troopCount(b.attackers)}`)+line('Défenseur',`${country(b.defender)} · ${troopCount(b.defenders)}`)+line('État',assaultState(b));};
      const hits=m.queryRenderedFeatures(point,{layers:[...troopLayers,'rebel-dot','rebel-halo','city-battle-dot','city-battle-progress','operation-place-dot','operation-label']});
      const rebelHit=hits.find(f=>f.source==='rebels');
      if(rebelHit){const r=(o.rebels||[]).find(v=>v.id===Number(rebelHit.properties.id));if(r){const hold=r.cause==='occupation'?(r.assigned?.length?line('Nos renforts',`${r.assigned.length} division(s)`):line('Province perdue dans',`${Math.max(0,48-r.unopposed_hours)} h`)):line('Effet','stabilité et popularité en baisse');return {at:r.position,html:`<header class="enemy"><span>⚔</span><div><strong>${escapeHtml(`Rebelles · ${r.name}`)}</strong><small>${escapeHtml(r.cause==='occupation'?`Insurrection pour ${country(r.homeland)}`:'Révolte armée')}</small></div></header>`+line('Combattants',troopCount(r.fighters))+line('Pertes infligées',troopCount(r.inflicted))+hold};}}
      const groupHit=hits.find(f=>f.properties.kind==='group');
      if(groupHit){
        const g=o.groups.find(v=>v.id===Number(groupHit.properties.id));if(!g)return;
        const zoneName=(id:number|null|undefined)=>id?p.zones?.byId.get(id)?.name||'':'';
        const destination=g.destination?zoneName(g.destination_zone)||regionName(g.destination_region)||'position ciblée':'';
        const count=Number(groupHit.properties.stack_count)||1,army=g.army!=null?o.armies?.find(a=>a.id===g.army):undefined;
        const title=count>1?`${count} divisions`:g.name;
        const body=count>1?line('Effectif',`${troopCount(Number(groupHit.properties.stack_personnel)||g.personnel)} militaires`):line(branches[g.branch]||g.branch,`${troopCount(g.personnel)} militaires`)+(g.branch!=='infantry'?line('Matériel',String(Math.round(g.equipment))):'');
        return {group:g.id,at:(groupHit.geometry.type==='Point'?groupHit.geometry.coordinates:g.position) as Point,html:head(g.country,title)+body+(zoneName(g.zone_id)?line('Zone',zoneName(g.zone_id)):'')+(army?line('Armée',army.name+(army.front?` · frontière ${country(army.front)}${army.offensive?' · offensive':''}`:'')):'')+line('État',operationStatus[g.status]||g.status)+(g.attack_zone?line('Attaque',zoneName(g.attack_zone)):'')+(destination&&!g.attack_zone?line('Destination',destination):'')};
      }
      const battleHit=hits.find(f=>f.source==='city-battles');
      if(battleHit){const b=(o.battles||[]).find(v=>v.id===Number(battleHit.properties.id));if(b)return {at:b.position,html:head(b.defender,`Assaut sur ${b.name}`)+siege(b)};}
      const placeHit=hits.find(f=>f.properties.kind==='city'||f.properties.kind==='base');
      if(placeHit?.properties.kind==='city'){
        const c=o.cities.find(v=>v.id===Number(placeHit.properties.id));if(!c)return;
        const controller=c.controlled_by||c.country,battle=(o.battles||[]).find(b=>b.city===c.id&&b.status==='active');
        const unrest=controller===p.playerCode?(o.insurgencies||[]).find(v=>v.region_id===c.region_id):undefined;
        const integration=controller===p.playerCode?(o.integrations||[]).find(v=>v.region_id===c.region_id):undefined;
        return {at:c.position,html:head(c.country,c.name)+line('Population',Math.round(c.population).toLocaleString('fr-FR'))+(controller!==c.country?line('Occupée par',country(controller)):'')+(unrest?line('Résistance',`${Math.round(unrest.resistance)}/100 · garnison ${troopCount(unrest.garrison)}`):'')+(integration?line('Intégration',`résistance ${Math.round(integration.resistance)}/100 · économie à ${Math.round(100-60*integration.resistance/100)} %`):'')+(battle?siege(battle):'')};
      }
      if(placeHit?.properties.kind==='base'){const b=o.bases.find(v=>v.id===Number(placeHit.properties.id));if(b)return {at:b.position,html:head(b.country,b.name)+line('Base','état '+Math.round(b.health)+' %')};}
      // Zone survolée : la ville qui lui donne son nom, sa province et qui la tient.
      const zoneHit=m.getLayer('zone-control')?m.queryRenderedFeatures(point,{layers:['zone-control']})[0]:undefined;
      const zone=zoneHit?p.zones?.byId.get(Number(zoneHit.properties?.id)):undefined;
      if(zone){
        const region=p.data.regions.features.find(r=>Number(r.properties?.id)===zone.province),origin=String(region?.properties?.adm0_a3||'');
        const holder=o.zone_control?.[String(zone.id)]||p.territorialControls?.find(c=>c.region_id===zone.province)?.owner||origin;
        const at=m.unproject(point);
        return {passive:true,at:[at.lng,at.lat],html:head(holder,zone.name)+line('Province',regionName(zone.province))+(origin&&holder!==origin?line('Pays souverain',country(origin)):'')};
      }
    };
    m.on('mousemove', e => {
      if(!m.getLayer('country-fill'))return;
      const p=current.current;
      if(p.picking){
        const hit=m.queryRenderedFeatures(e.point,{layers:['country-fill']})[0];
        const feature=hit&&p.data.countries.features.find(f=>f.properties?.id===hit.properties.id);
        const code=String(feature?.properties?.ADM0_A3||'');
        if(feature){const playable=!p.playable||p.playable.includes(code);hoverPopup.setLngLat(e.lngLat).setHTML(`<div class="map-hover-card"><header class="${playable?'us':'neutral'}"><span>${countryFlag(code)}</span><div><strong>${escapeHtml(placeName('countries',feature.properties||{}))}</strong><small>${playable?'Cliquer pour choisir ce pays':'Non jouable dans ce scénario'}</small></div></header></div>`);if(!hoverPopup.isOpen())hoverPopup.addTo(m);}
        else if(hoverPopup.isOpen())hoverPopup.remove();
        m.getCanvas().style.cursor=feature?'pointer':'';
        return;
      }
      if(p.frontPick&&p.mode==='military'){setHovered(-1);hoverFront(e);return;}
      const card=hoverCard(e.point);
      setHovered(card?.group??-1);
      if(card){hoverPopup.setLngLat(card.at).setHTML(`<div class="map-hover-card">${card.html}</div>`);if(!hoverPopup.isOpen())hoverPopup.addTo(m);}else if(hoverPopup.isOpen())hoverPopup.remove();
      m.getCanvas().style.cursor=p.mode==='military'&&p.commandGroup!=null?'crosshair':(card&&!card.passive)||m.queryRenderedFeatures(e.point,{layers:['country-fill','city-dot']}).length?'pointer':'';
    });
    m.getCanvas().addEventListener('mouseleave',()=>{hoverPopup.remove();setHovered(-1);});
    m.on('contextmenu', e => {
      e.originalEvent.preventDefault();
      // Fin d’un déplacement de la carte au clic droit : pas d’ordre.
      if(suppressContext.current){suppressContext.current=false;return;}
      if (!m.getLayer('country-fill')) return;
      const p = current.current;
      if(p.frontPick){p.onFrontPickCancel?.();return;}
      if(giveMapOrder(e))return;
      if(p.mode==='military'||p.mode==='diplomatic'){const war=m.queryRenderedFeatures(e.point,{layers:['war-summary-marker','war-summary-dot']})[0];if(war){p.onWarInspect?.(Number(war.properties.campaign));return;}}
      if(p.mode==='military'&&p.operations?.initialized){
        const own=ownGroupAt(e.point);if(own){p.onEntitySelect?.(own);return;}
      }
      // Inspect the country even when cities or provinces are selected as the map level.
      const hit = m.queryRenderedFeatures(e.point, { layers: ['country-fill'] })[0];
      if (!hit) return;
      const region=m.queryRenderedFeatures(e.point,{layers:['territory-fill']})[0];
      const controlled=p.territorialControls?.find(c=>c.region_id===Number(region?.properties?.id));
      const feature = controlled?p.data.countries.features.find(f=>f.properties?.ADM0_A3===controlled.owner):p.data.countries.features.find(f => f.properties?.id === hit.properties.id);
      if (feature) p.onInspectCountry({kind:'countries',feature,name:placeName('countries',feature.properties||{}),country:countryName('countries',feature.properties||{})},{x:e.point.x,y:e.point.y});
    });
    return () => { map.current = null; m.remove(); };
  }, []);
  useEffect(()=>{const m=map.current;if(!m||!loaded)return;for(const kind of ["countries","regions","cities"] as Kind[])(m.getSource(kind) as ml.GeoJSONSource).setData(props.data[kind]);(m.getSource('country-labels') as ml.GeoJSONSource).setData(countryLabelLines(props.data.countries));(m.getSource('region-labels') as ml.GeoJSONSource).setData(labelPoints(props.data.regions));},[loaded,props.data]);
  useEffect(() => {
    const m = map.current; if (!loaded || !m) return;
    (m.getSource('selection') as ml.GeoJSONSource).setData({ type: 'FeatureCollection', features: props.selected ? [props.selected.feature] : [] });
  }, [loaded, props.selected]);
  useEffect(() => {
    const m = map.current; if (!loaded || !m) return;
    const country = props.data.countries.features.find(f => f.properties?.ADM0_A3 === props.playerCode);
    (m.getSource('player') as ml.GeoJSONSource).setData({ type: 'FeatureCollection', features: country ? [country] : [] });
  }, [loaded, props.playerCode, props.data]);
  useEffect(()=>{
    const m=map.current;if(!loaded||!m)return;
    const features=(props.territorialControls||[]).flatMap(control=>{const feature=props.data.regions.features.find(f=>Number(f.properties?.id)===control.region_id);if(!feature||!control.occupied&&control.owner===feature.properties?.adm0_a3)return [];const owner=props.data.countries.features.find(f=>f.properties?.ADM0_A3===control.owner);const name=owner?placeName('countries',owner.properties||{}):control.owner;return [{...feature,properties:{...feature.properties,occupied:control.occupied,owner_code:control.owner,owner_color:countryColors(props.data.countries).get(control.owner)||palette[0],is_player:control.owner===props.playerCode,control_label:control.occupied?`${control.name}\nOccupée par ${name}`:`${control.name}\nAnnexée par ${name}`}}];});
    (m.getSource('territories') as ml.GeoJSONSource).setData({type:'FeatureCollection',features});
    const controls=new Map((props.territorialControls||[]).map(c=>[c.region_id,c.occupied?c.original:c.owner]));
    const fullyTransferred=props.data.countries.features.filter(country=>{const code=String(country.properties?.ADM0_A3||'');const regions=props.data.regions.features.filter(r=>r.properties?.adm0_a3===code);return regions.length>0&&regions.every(r=>controls.has(Number(r.properties?.id))&&controls.get(Number(r.properties?.id))!==code);}).map(c=>String(c.properties?.ADM0_A3));
    m.setFilter('country-label',expression(['!', ['in',['get','ADM0_A3'],['literal',fullyTransferred]]]));
  },[loaded,props.data,props.playerCode,props.territorialControls]);
  useEffect(() => {
    const m = map.current; if (!loaded || !m || props.mode !== 'detail' || remoteLoaded || pendingRemote.current) return;
    pendingRemote.current = true; props.onDetailStatus('Chargement du fond en ligne…');
    (async () => {
      try {
        const response = await fetch('https://tiles.openfreemap.org/styles/liberty');
        if (!response.ok) throw new Error();
        const remoteStyle = await response.json(); if (map.current !== m) return;
        if (remoteStyle.sprite) m.setSprite(remoteStyle.sprite);
        for (const [id, source] of Object.entries(remoteStyle.sources)) m.addSource(`osm-${id}`, source as any);
        for (const layer of remoteStyle.layers) {
          if (layer.type === 'background') continue;
          layer.id = `osm-${layer.id}`; if (layer.source) layer.source = `osm-${layer.source}`;
          layer.layout = { ...layer.layout, visibility: 'none' };
          if (layer.type === 'symbol') {
            layer.layout['text-font'] = ['Arial'];
            if (layer.layout['text-field'] && JSON.stringify(layer.layout['text-field']).includes('name')) layer.layout['text-field'] = ['coalesce',['get','name:fr'],['get','name:latin'],['get','name']];
          }
          remote.current.push(layer.id); m.addLayer(layer, layer.type === 'symbol' ? 'city-dot' : 'country-fill');
        }
        setRemoteLoaded(true); current.current.onDetailStatus('Fond OpenStreetMap en ligne');
      } catch { current.current.onDetailStatus('Fond en ligne indisponible · carte locale conservée'); }
      finally { pendingRemote.current = false; }
    })();
  }, [loaded, props.mode, remoteLoaded]);
  useEffect(() => {
    const m = map.current; if (!loaded || !m) return;
    const detailed = props.mode === 'detail' && remoteLoaded;
    const compact = compactCountries(props.data.regions);
    const regularRegions = expression(['!', ['in', ['get','adm0_a3'], ['literal',compact]]]);
    m.setFilter('region-border', regularRegions);
    m.setFilter('region-label', regularRegions);
    m.setFilter('territory-border', expression(['all',['==',['get','occupied'],false],['get','is_player'],regularRegions]));
    m.setFilter('territory-occupation-border', expression(['all',['==',['get','occupied'],true],regularRegions]));
    const compactSet = new Set(compact);
    const largestCities = new Map<string, { id: number; population: number }>();
    for (const city of props.data.cities.features) {
      const code = city.properties?.ADM0_A3, id = city.properties?.id;
      if (typeof code !== 'string' || !compactSet.has(code) || typeof id !== 'number') continue;
      const population = Number(city.properties?.POP_MAX) || 0;
      if (!largestCities.has(code) || population > largestCities.get(code)!.population) largestCities.set(code, { id, population });
    }
    const cityFilter = expression(['any',
      ['in',['get','id'],['literal',[...largestCities.values()].map(city=>city.id)]],
      ['all',['!', ['in',['get','ADM0_A3'],['literal',compact]]],['any',['==',['get','REGION_RANK'],1],['all',['==',['get','FEATURECLA'],'Admin-0 capital'],['==',['get','REGION_ID'],null]]]]
    ]);
    m.setFilter('city-dot', cityFilter); m.setFilter('city-label', cityFilter);
    const show = (id: string, visible: boolean) => m.setLayoutProperty(id,'visibility',visible ? 'visible' : 'none');
    for(const id of ['military-front-fill','military-front-border','foreign-front-label','military-unit-dot','military-unit-label','military-type-icon','military-mission-dot','military-mission-label'])show(id,props.mode==='military'&&(!props.operations?.initialized||['military-front-fill','foreign-front-label'].includes(id)));
    for(const id of [...entityLayers,'operation-route-outline','operation-route','operation-destination',...strikeLayers])show(id,props.mode==='military'&&!!props.operations?.initialized);
    for(const id of ['war-summary-pulse','war-summary-marker','war-summary-dot'])show(id,!!props.operations?.initialized&&(props.mode==='military'||props.mode==='diplomatic'));
    for(const id of ['city-battle-pulse','city-battle-dot','city-battle-progress','city-battle-label'])show(id,props.mode==='military'&&!!props.operations?.initialized);
    remote.current.forEach(id => show(id, detailed));
    m.setPaintProperty('ocean','background-color', detailed ? '#e8ede2' : OCEAN);
    m.setLayoutProperty('graticule','visibility', detailed ? 'none' : 'visible');
    m.setLayoutProperty('coast-glow','visibility', detailed ? 'none' : 'visible');
    m.setPaintProperty('country-fill','fill-opacity', detailed ? .12 : .97);
    m.setPaintProperty('country-border','line-color', props.mode === 'political' ? INK : '#263b43');
    m.setPaintProperty('country-border','line-width', expression(props.mode === 'political' ? ['interpolate',['linear'],['zoom'],1,.9,6,2.2] : ['interpolate',['linear'],['zoom'],1,.6,6,1.8]));
    m.setPaintProperty('country-fill','fill-color', props.mode === 'population' ? ['interpolate',['linear'],['get','POP_EST'],0,'#c5d1ba',1e6,'#aac187',1e7,'#d0af6c',1e8,'#c27654',1.5e9,'#803d48'] : countryFillOf(countryColors(props.data.countries)));
    m.setPaintProperty('region-border','line-opacity', expression(props.mode === 'regions' ? ['interpolate',['linear'],['zoom'],3,.2,6,.45] : ['interpolate',['linear'],['zoom'],3,.08,6,.2]));
    if(props.mode==='economic'){
      const metric=props.economicMetric||'income';
      const ramp=metric==='debt'?['interpolate',['linear'],['coalesce',['feature-state','debt'],0],0,'#69ad97',60,'#b4b88a',100,'#d6b475',180,'#bc6254']:metric==='growth'?['interpolate',['linear'],['coalesce',['feature-state','growth'],0],-5,'#bc6254',0,'#d6b475',3,'#98b584',8,'#69ad97']:metric==='unemployment'?['interpolate',['linear'],['coalesce',['feature-state','unemployment'],0],0,'#69ad97',8,'#b4b88a',15,'#d6b475',30,'#bc6254']:['interpolate',['linear'],['coalesce',['feature-state','income'],0],500,'#bc6254',5000,'#d6b475',20000,'#aab587',50000,'#69ad97',100000,'#41877c'];
      m.setPaintProperty('country-fill','fill-color',expression(['case',['coalesce',['feature-state','available'],false],ramp,'#718184']));
    }
    if(props.mode==='diplomatic'){
      const theme=props.diplomaticMetric||'trust';
      const ramp=theme==='trust'?['interpolate',['linear'],['coalesce',['feature-state','trust'],0],-100,'#b56651',0,'#aab09a',100,'#60ac94']:['case',['coalesce',['feature-state',theme],false],theme==='europe'?'#598bcc':'#60ac94','#949d90'];
      if(theme==='blocs')m.setPaintProperty('country-fill','fill-color',expression(['match',['coalesce',['feature-state','bloc'],-1],...blocColors.flatMap((c,i)=>[i,c]),'#6f7b80']));
      else m.setPaintProperty('country-fill','fill-color',expression(['case',['coalesce',['feature-state','war'],false],'#cb5d51',['coalesce',['feature-state','available'],false],ramp,'#718184']));
    }
    m.setPaintProperty('region-fill','fill-opacity', props.mode === 'regions' ? expression(['case',regularRegions,.85,0]) : 0);
    m.setPaintProperty('region-fill','fill-color',colors);
    // Classique / provinces : un territoire pris prend la couleur de son nouveau maître ; ailleurs seules les hachures restent.
    m.setPaintProperty('territory-fill','fill-color',expression(['get','owner_color']));
    m.setPaintProperty('territory-fill','fill-opacity',props.mode==='military'||props.mode==='political'||props.mode==='regions'?.95:detailed?.35:0);
    const militaryOps=props.mode==='military'&&!!props.operations?.initialized;
    // Les villes de la couche opérationnelle remplacent les points de fond (toujours cliquables).
    m.setPaintProperty('city-dot','circle-opacity',militaryOps?0:1);m.setPaintProperty('city-dot','circle-stroke-opacity',militaryOps?0:1);
    m.setPaintProperty('city-label','text-opacity',militaryOps?0:1);
    show('enemy-border',props.mode!=='military');
    m.setPaintProperty('player-fill','fill-opacity',props.mode==='military'?0:.12);
    m.setPaintProperty('selected-fill','fill-opacity',props.mode==='military'?.06:.3);
    show('military-front-fill',false);
    show('region-border',props.regionsVisible); show('region-label',props.regionsVisible && !detailed);
    show('city-dot',props.citiesVisible); show('city-label',props.citiesVisible);
    show('country-label',!detailed);
    m.setPaintProperty('city-label','text-color', detailed ? '#243b47' : '#f5f5dd');
    m.setPaintProperty('city-label','text-halo-color', detailed ? '#f7f7ed' : '#334b4d');
  }, [loaded, remoteLoaded, props.mode, props.regionsVisible, props.citiesVisible,props.economicMetric,props.diplomaticMetric,props.operations?.initialized,props.data.regions,props.data.cities,props.data.countries]);
  useEffect(()=>{const m=map.current;if(!loaded||!m)return;const entries=new Map((props.countryStates||[]).map(s=>[s.code,s]));for(const country of props.data.countries.features){const id=country.properties?.id;if(id==null)continue;const state=entries.get(String(country.properties?.ADM0_A3));m.setFeatureState({source:'countries',id},state?{...state,available:true}:{available:false,war:false,trust:0,alliance:false,trade:false,europe:false,bloc:-1});}},[loaded,props.data,props.countryStates]);
  useEffect(()=>{
    const m=map.current;if(!loaded||!m)return;
    const regionIndex=new Map(props.data.regions.features.map(f=>[Number(f.properties?.id),f] as const));
    const recent=new Map((props.military?.fronts||[]).map(f=>[f.region_id,f] as const));
    const fronts:FeatureCollection['features']=[...recent.values()].filter(f=>f.status==='active'||f.status==='occupied').flatMap(front=>{const f=regionIndex.get(front.region_id);return f?[{...f,properties:{...f.properties,status:front.status}}]:[];});
    const countryNameOf=(code:string)=>{const p=props.data.countries.features.find(f=>f.properties?.ADM0_A3===code)?.properties;return p?.NAME_FR||p?.ADMIN||code;};
    for(const war of props.foreignWars||[]){if(!war.active)continue;const feature=regionIndex.get(war.region_id);if(feature)fronts.push({...feature,properties:{...feature.properties,status:'active',foreign_label:`⚔ ${countryNameOf(war.attacker)} → ${countryNameOf(war.defender)}`}});}
    (m.getSource('military-fronts') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:fronts});
    const groups=new Map<string,{region:number;kind:string;count:number;moving:number}>();
    for(const u of props.military?.units||[]){if(u.status==='destroyed')continue;const region=u.front??-1,key=`${region}:${u.kind}`;const group=groups.get(key)||{region,kind:u.kind,count:0,moving:0};group.count++;if(u.status==='moving')group.moving++;groups.set(key,group);}
    const unitNames:Record<string,string>={infantry:'Infanterie',armor:'Blindés',artillery:'Artillerie',fighter:'Chasse',bomber:'Bombardiers',navy:'Marine',air_defense:'Défense AA'};
    const symbols:Record<string,string>={infantry:'●',armor:'▣',artillery:'◆',fighter:'✈',bomber:'✈',navy:'⚓',air_defense:'⊕'};
    const points:FeatureCollection['features']=[];
    const slots=new Map<number,number>();
    for(const group of groups.values()){
      const id=group.region,feature=id===-1?props.data.countries.features.find(f=>f.properties?.ADM0_A3===props.playerCode):regionIndex.get(id);if(!feature)continue;
      const bounds=id===-1?mainBounds({kind:'countries',feature,name:'',country:''}):boundsOf(feature);if(!bounds)continue;
      const slot=slots.get(id)||0;slots.set(id,slot+1);
      const dx=Math.max(.05,(bounds[1][0]-bounds[0][0])*.1),dy=Math.max(.05,(bounds[1][1]-bounds[0][1])*.1);
      points.push({type:'Feature',geometry:{type:'Point',coordinates:[(bounds[0][0]+bounds[1][0])/2+(slot%3-1)*dx,(bounds[0][1]+bounds[1][1])/2-Math.floor(slot/3)*dy]},properties:{...group,symbol:symbols[group.kind]||'●',icon:unitImageId(group.kind),label:`${unitNames[group.kind]||group.kind} ×${group.count}${group.moving?' · Transfert':id===-1?' · Réserve':''}`}});
    }
    (m.getSource('military-units') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:points});
    const missions:FeatureCollection['features']=[];
    for(const strike of (props.military?.strikes||[]).filter(s=>s.status==='pending'||s.status==='completed'&&(props.elapsedHours||0)-s.execute_hour<=24).slice(-12)){
      const region=regionIndex.get(strike.region_id);if(!region)continue;const bounds=boundsOf(region);if(!bounds)continue;
      missions.push({type:'Feature',geometry:{type:'Point',coordinates:[(bounds[0][0]+bounds[1][0])/2,(bounds[0][1]+bounds[1][1])/2]},properties:{label:`✦ ${strike.kind==='air'?'Bombardement aérien':strike.kind==='naval'?'Appui naval':'Artillerie'} #${strike.id} · ${strike.status==='pending'?'en préparation':'effectué'}`}});
    }
    (m.getSource('military-missions') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:missions});
  },[loaded,props.data,props.military,props.playerCode,props.foreignWars]);
  const operationSignature=[
    props.operations?.initialized,
    props.operations?.groups.map(g=>`${g.id}:${g.position.join(',')}:${g.personnel.toFixed(0)}:${g.destination?.join(',')}:${g.status}:${g.attack_target?.id}:${g.zone_id}:${g.attack_zone}:${g.army}`).join('|'),
    props.commandGroups?.join(','),
    props.operations?.armies?.map(a=>`${a.id}:${a.color}`).join(','),
    props.operations?.bases.map(b=>`${b.id}:${b.country}:${b.health}`).join('|'),
    props.operations?.cities.map(c=>`${c.id}:${c.country}:${c.controlled_by}:${c.population.toFixed(0)}`).join('|'),
    props.operations?.campaigns.map(c=>`${c.id}:${c.active}:${c.front_regions?.join(',')}:${c.occupied.join(',')}`).join('|'),
    props.operations?.missions.map(m=>`${m.id}:${m.status}:${m.intercepted}`).join('|'),
    props.operations?.battles?.map(b=>`${b.id}:${b.status}:${b.siege_hours}:${b.attackers}:${b.defenders}`).join('|'),
    Math.floor(props.elapsedHours||0),
  ].join('#');
  const alliesSignature=props.allies?.join(',')||'';
  const zoneControlSignature=Object.entries(props.operations?.zone_control||{}).map(([z,c])=>`${z}:${c}`).join(',');
  const frontSignature=(props.operations?.campaigns.filter(c=>c.active).map(c=>`${c.id}:${c.a}:${c.b}`).join('|')||'')+'#'+(props.territorialControls||[]).map(c=>`${c.region_id}:${c.owner}`).join(',')+'#'+zoneControlSignature;
  const orderGroup=props.operations?.groups.find(g=>g.id===props.commandGroup&&g.country===props.playerCode&&g.status!=='destroyed'&&isGround(g.branch));
  const orderSignature=orderGroup?`${orderGroup.id}:${orderGroup.zone_id}`:'';
  const armySignature=(props.operations?.armies||[]).map(a=>`${a.id}:${a.front}:${a.color}`).join('|')+'#'+(props.selectedArmy??'');
  const orderStates=useRef<number[]>([]);
  useEffect(()=>{const m=map.current;if(!loaded||!m||!props.zones||!m.getSource('zones'))return;(m.getSource('zones') as ml.GeoJSONSource).setData(props.zones.geo);},[loaded,props.zones]);
  useEffect(()=>{const m=map.current;if(!loaded||!m||!m.getSource('front-line'))return;
    const military=props.mode==='military'&&!!props.operations?.initialized;
    for(const id of ['front-line-casing','front-line','zone-fill','zone-border','army-front','army-preview-zone','army-preview-glow','army-preview'])if(m.getLayer(id))m.setLayoutProperty(id,'visibility',military?'visible':'none');
    for(const id of orderStates.current)m.removeFeatureState({source:'zones',id},'order');
    orderStates.current=[];
    const atlas=props.zones,empty={type:'FeatureCollection' as const,features:[]};
    if(!military||!atlas){(m.getSource('front-line') as ml.GeoJSONSource).setData(empty);(m.getSource('army-front') as ml.GeoJSONSource).setData(empty);return;}
    // Front et frontières d’armée tracés entre zones ; contrôleurs gardés pour les clics.
    const controllers=zoneControllers(atlas,provinceControllers(props.data.regions,props.territorialControls),props.operations?.zone_control);
    zoneController.current=controllers;
    (m.getSource('front-line') as ml.GeoJSONSource).setData(zoneFrontLines(atlas,controllers,props.operations?.campaigns||[],props.playerCode));
    (m.getSource('army-front') as ml.GeoJSONSource).setData(armyFrontLines(atlas,controllers,props.operations?.armies||[],props.playerCode,props.selectedArmy??null));
    // Fronts possibles des armées : pays voisins par la terre.
    if(props.playerCode){const borders=borderCountries(atlas,controllers,props.playerCode);bordersList.current=borders;const key=borders.join(',');if(key!==bordersKey.current){bordersKey.current=key;props.onBorders?.(borders);}}
    // Zones voisines de la division sélectionnée : bleu pour un déplacement, rouge pour une attaque.
    if(!orderGroup?.zone_id)return;
    const enemies=new Set((props.operations?.campaigns||[]).filter(c=>c.active&&(c.a===props.playerCode||c.b===props.playerCode)).map(c=>c.a===props.playerCode?c.b:c.a));
    for(const id of atlas.byId.get(orderGroup.zone_id)?.neighbors||[]){const owner=controllers.get(id);const order=owner===props.playerCode?'move':owner&&enemies.has(owner)?'attack':null;if(!order)continue;m.setFeatureState({source:'zones',id},{order});orderStates.current.push(id);}
  },[loaded,props.mode,props.operations?.initialized,props.data,props.zones,props.playerCode,frontSignature,orderSignature,armySignature]);
  // Vue Militaire : le clic gauche glissé sert à sélectionner, pas à déplacer la carte.
  useEffect(()=>{const m=map.current;if(!loaded||!m)return;
    const military=props.mode==='military'&&!!props.operations?.initialized&&!props.picking;
    if(military){m.dragPan.disable();m.boxZoom.disable();}else{m.dragPan.enable();m.boxZoom.enable();}
  },[loaded,props.mode,props.operations?.initialized,props.picking]);
  // Fin de la désignation d’une frontière : surlignage, fiche et curseur effacés.
  const frontPicking=props.mode==='military'&&!!props.frontPick;
  useEffect(()=>{const m=map.current;if(!loaded||!m||!m.getSource('army-preview'))return;
    if(frontPicking){m.getCanvas().style.cursor='crosshair';return;}
    pickHover.current=null;
    (m.getSource('army-preview') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:[]});
    hoverPopupRef.current?.remove();m.getCanvas().style.cursor='';
  },[loaded,frontPicking]);
  const militaryWarSignature=(props.operations?.campaigns.filter(c=>c.active).map(c=>`${c.a}:${c.b}`).join('|')||'')+'#'+(props.military?.fronts.filter(f=>f.status==='active').map(f=>f.target).join('|')||'');
  const focus=props.militaryFocus,focusSignature=focus?`${focus.code}|${focus.allies.join(",")}|${focus.enemies.join(",")}`:"";
  useEffect(()=>{
    const m=map.current;if(!m||!loaded||props.mode!=='military')return;
    const self=focus?.code??props.playerCode;
    const enemies=focus?new Set(focus.enemies):new Set((props.operations?.campaigns||[]).filter(c=>c.active&&(c.a===props.playerCode||c.b===props.playerCode)).map(c=>c.a===props.playerCode?c.b:c.a));
    if(!focus&&!props.operations?.initialized)for(const front of props.military?.fronts||[])if(front.status==='active')enemies.add(front.target);
    const allies=new Set(focus?focus.allies:props.allies||[]),controls=new Map((props.territorialControls||[]).map(c=>[c.region_id,c.occupied?c.original:c.owner]));
    const color=(owner:string)=>owner===self?'#448ff0':enemies.has(owner)?'#ef5b55':allies.has(owner)?'#50b879':'#98a1ac';
    const affiliation=(code:unknown)=>expression(['case',['==',code,self||''],'#448ff0',['in',code,['literal',[...enemies]]],'#ef5b55',['in',code,['literal',[...allies]]],'#50b879','#98a1ac']);
    m.setPaintProperty('country-fill','fill-color',affiliation(['get','ADM0_A3']));
    for(const region of props.data.regions.features){const id=region.properties?.id;if(id==null)continue;const owner=controls.get(Number(id))||String(region.properties?.adm0_a3||'');m.setFeatureState({source:'regions',id},{military_color:color(owner)});}
    m.setPaintProperty('region-fill','fill-color',expression(['coalesce',['feature-state','military_color'],'#98a1ac']));
    m.setPaintProperty('region-fill','fill-opacity',.95);
    m.setPaintProperty('territory-fill','fill-color',affiliation(['get','owner_code']));
  },[loaded,remoteLoaded,props.mode,props.regionsVisible,props.citiesVisible,props.economicMetric,props.diplomaticMetric,props.operations?.initialized,props.data,props.playerCode,props.territorialControls,militaryWarSignature,alliesSignature,focusSignature]);
  // Vue Militaire : couleur de chaque zone selon son contrôleur, hachures sur les zones occupées.
  // Les provinces (remplissage et hachures par province) sont masquées : la carte suit exactement le front.
  const zoneColors=useRef<{atlas:ZoneAtlas|null;painted:Map<number,string>}>({atlas:null,painted:new Map()});
  useEffect(()=>{const m=map.current;if(!loaded||!m||!m.getLayer('zone-control'))return;
    const military=props.mode==='military'&&!!props.operations?.initialized&&!!props.zones;
    for(const id of ['zone-control','zone-occupied-hatch','zone-occupied-border'])m.setLayoutProperty(id,'visibility',military?'visible':'none');
    for(const id of ['territory-fill','territory-hatch','territory-border','territory-occupation-border','territory-label'])if(m.getLayer(id))m.setLayoutProperty(id,'visibility',military?'none':'visible');
    const atlas=props.zones;
    if(!military||!atlas){(m.getSource('zone-occupied') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:[]});return;}
    const self=focus?.code??props.playerCode;
    const enemies=focus?new Set(focus.enemies):new Set((props.operations?.campaigns||[]).filter(c=>c.active&&(c.a===props.playerCode||c.b===props.playerCode)).map(c=>c.a===props.playerCode?c.b:c.a));
    const allies=new Set(focus?focus.allies:props.allies||[]);
    const color=(owner:string)=>owner===self?'#448ff0':enemies.has(owner)?'#ef5b55':allies.has(owner)?'#50b879':'#98a1ac';
    // Propriétaire légal d'une province : pays d'origine si elle est occupée, nouveau titulaire si elle est annexée.
    const legal=new Map<number,string>();
    for(const f of props.data.regions.features){const id=Number(f.properties?.id);if(Number.isFinite(id))legal.set(id,String(f.properties?.adm0_a3||''));}
    for(const c of props.territorialControls||[])legal.set(c.region_id,c.occupied?c.original:c.owner);
    const controllers=zoneControllers(atlas,provinceControllers(props.data.regions,props.territorialControls),props.operations?.zone_control);
    // Seules les zones dont la couleur change sont repeintes.
    if(zoneColors.current.atlas!==atlas)zoneColors.current={atlas,painted:new Map()};
    const painted=zoneColors.current.painted,occupied=new Set<number>();
    for(const z of atlas.list){
      const owner=controllers.get(z.id);if(!owner)continue;
      const c=color(owner);if(painted.get(z.id)!==c){m.setFeatureState({source:'zones',id:z.id},{control_color:c});painted.set(z.id,c);}
      if(owner!==legal.get(z.province))occupied.add(z.id);
    }
    (m.getSource('zone-occupied') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:atlas.geo.features.filter(f=>occupied.has(Number(f.properties?.id)))});
  },[loaded,props.mode,props.operations?.initialized,props.data,props.zones,props.playerCode,props.territorialControls,frontSignature,militaryWarSignature,alliesSignature,focusSignature]);
  // Contour rouge des pays en guerre contre nous, visible sur toutes les cartes non militaires.
  useEffect(()=>{
    const m=map.current;if(!m||!loaded)return;
    const enemies=new Set((props.operations?.campaigns||[]).filter(c=>c.active&&(c.a===props.playerCode||c.b===props.playerCode)).map(c=>c.a===props.playerCode?c.b:c.a));
    for(const front of props.military?.fronts||[])if(front.status==='active')enemies.add(front.target);
    m.setFilter('enemy-border',expression(['in',['get','ADM0_A3'],['literal',[...enemies]]]));
  },[loaded,props.playerCode,militaryWarSignature]);
  useEffect(()=>{
    if(props.mode==='military'&&props.operations?.initialized)return;
    unitMotion.current=new UnitMotion();
    strikeMotion.current=new StrikeMotion();
  },[props.mode,props.operations?.initialized]);
  useEffect(()=>{
    const m=map.current,o=props.operations;if(!m||!loaded||!o?.initialized)return;
    if(props.mode!=='military'&&props.mode!=='diplomatic')return;
    const enemies=new Set(o.campaigns.filter(c=>c.active&&(c.a===props.playerCode||c.b===props.playerCode)).map(c=>c.a===props.playerCode?c.b:c.a));
    const belligerents=new Set(o.campaigns.filter(c=>c.active).flatMap(c=>[c.a,c.b]));
    const allies=new Set(props.allies||[]);
    const color=(country:string)=>country===props.playerCode?'#448ff0':enemies.has(country)?'#ef5b55':allies.has(country)?'#50b879':'#98a1ac';
    const fill=(country:string)=>country===props.playerCode?'#1b3f6e':enemies.has(country)?'#6a2326':allies.has(country)?'#1e4c34':'#2e3944';
    const names=new Map<string,string>(props.data.countries.features.map(f=>[String(f.properties?.ADM0_A3||''),placeName('countries',f.properties||{})] as const));
    const name=(code:string)=>names.get(code)||({VUT:'Vanuatu',NRU:'Nauru',RUS:'Russie',UKR:'Ukraine'} as Record<string,string>)[code]||code;
    const features:FeatureCollection['features']=[],places:FeatureCollection['features']=[];
    const add=(kind:MilitaryEntity['kind'],id:number,country:string,position:Point,label:string,symbol:string,branch?:string)=>{
      const feature:FeatureCollection['features'][number]={type:'Feature',geometry:{type:'Point',coordinates:position},properties:{kind,id,country,label,symbol,branch:branch||'',icon:unitImageId(kind==="group"?branch||"infantry":kind),color:color(country),selected:(props.selectedEntity?.id===id&&props.selectedEntity.kind===kind)||(kind==='group'&&!!props.commandGroups?.includes(id))}};
      (kind==='group'?features:places).push(feature);return feature;
    };
    const visibleCountry=(country:string)=>props.foreignForces||country===props.playerCode||enemies.has(country)||allies.has(country)||belligerents.has(country);
    for(const b of o.bases.filter(b=>b.health>0&&visibleCountry(b.country)))add('base',b.id,b.country,b.position,b.name,'⌂');
    const shownGroups=o.groups.filter(g=>g.status!=='destroyed'&&g.personnel>0&&visibleCountry(g.country)&&(!props.visibleBranches||props.visibleBranches.includes(g.branch)));
    // Divisions : un seul pion par pile (même zone, même pays, même mouvement, même armée).
    const stacks=new Map<number,Force[]>(),stackKeys=new Map<string,Force[]>(),visibleGroups:Force[]=[];
    for(const g of shownGroups){
      if(!isGround(g.branch)||!g.zone_id){visibleGroups.push(g);continue;}
      const key=`${g.country}:${g.zone_id}:${g.route?.[0]??''}:${g.attack_zone??''}:${g.army??''}`;
      let list=stackKeys.get(key);if(!list){stackKeys.set(key,list=[]);visibleGroups.push(g);stacks.set(g.id,list);}list.push(g);
    }
    const armyColor=new Map((o.armies||[]).map(a=>[a.id,armyColors[a.color%armyColors.length]] as const));
    const groupsAtPosition=new Map<string,number>();
    for(const g of visibleGroups){
      const key=g.position.join(',');
      groupsAtPosition.set(key,(groupsAtPosition.get(key)??0)+1);
    }
    const now=performance.now(),hour=props.elapsedHours||0;
    const militaryView=props.mode==='military';
    const visibleMissions=o.missions.filter(mission=>visibleCountry(mission.actor)||visibleCountry(mission.target_country));
    const firing=new Set(visibleMissions.filter(mission=>mission.status==='pending').map(mission=>mission.group));
    if(militaryView){
      unitMotion.current.receive(visibleGroups,hour,props.playerCode,now,props.running!==false);
      strikeMotion.current.receive(visibleMissions,new Map(o.groups.map(g=>[g.id,g.position])),hour,props.playerCode,now);
    }
    const orderedGroups=[...visibleGroups].sort((a,b)=>{
      const priority=(id:number,country:string)=>props.selectedEntity?.kind==='group'&&props.selectedEntity.id===id?0:firing.has(id)?1:country===props.playerCode?2:enemies.has(country)?3:4;
      return priority(a.id,a.country)-priority(b.id,b.country)||a.id-b.id;
    });
    const markers=orderedGroups.map((g,priority)=>{
      const stack=stacks.get(g.id)||[g];const total=stack.reduce((s,v)=>s+v.personnel,0);
      const feature=add('group',g.id,g.country,g.position,troopCount(total),symbols[g.branch],g.branch);
      const selected=stack.some(v=>(props.selectedEntity?.kind==='group'&&props.selectedEntity.id===v.id)||!!props.commandGroups?.includes(v.id));
      const own=g.country===props.playerCode;
      const isFiring=firing.has(g.id),isFighting=g.status==='attacking'||g.status==='defending';
      const moving=g.destination&&g.status==='moving';
      const detail=isFiring?'Salve engagée':g.status==='firing'?'Réarmement':moving&&g.attack_target?'Approche de la cible':operationStatus[g.status]||g.status;
      const activityColor=isFiring?'#ffe096':isFighting?'#ffd3a9':g.status==='awaiting_fuel'?'#f9c9a1':'#e0f0ff';
      const stacked=groupsAtPosition.get(g.position.join(','))??1;
      const count=stack.length>1?`${stack.length} div. · ${troopCount(total)}`:troopCount(total);
      const countLabel=(own?'':name(g.country)+' · ')+(stacked>1?`${count} ×${stacked}`:count);
      const ringColor=own&&g.army!=null?armyColor.get(g.army):undefined;
      feature.properties={...feature.properties,selected,stack:stacks.has(g.id)?stack.map(v=>v.id).join(','):'',stack_count:stack.length,stack_personnel:total,priority,fill:fill(g.country),text_color:own?'#ffffff':enemies.has(g.country)?'#ffc4bd':allies.has(g.country)?'#c6efd6':'#dfe4ea',rim:selected?'#fff':isFiring?'#ffe096':ringColor||color(g.country),activity_color:activityColor,count_label:countLabel,overview_label:selected?detail:'',detail_label:selected||own&&(isFiring||isFighting)?detail:''};
      const routeColor=g.attack_target?'#ffc995':g.status==='awaiting_fuel'?'#c8cdd2':own?'#9ed9ff':color(g.country);
      const routeStyle={color:routeColor,selected,group:g.id};
      return {g,feature,routeStyle};
    });
    const activeBattles=new Map((o.battles||[]).filter(b=>b.status==='active').map(b=>[b.city,b]));
    for(const c of o.cities.filter(c=>visibleCountry(c.country)||visibleCountry(c.controlled_by||c.country))){
      const controller=c.controlled_by||c.country,battle=activeBattles.get(c.id),occupied=controller!==c.country;
      const city=add('city',c.id,occupied?controller:c.country,c.position,occupied?`⚑ ${c.name}`:c.name,battle?'⚔':occupied?'⚑':'◎');
      city.properties={...city.properties,occupied,battle:!!battle,label_color:occupied?(controller===props.playerCode?'#bcd8ff':enemies.has(controller)?'#ffc4bd':'#f3e2c3'):'#e3edf3'};
    }
    const placeKey=JSON.stringify(places);
    if(placeKey!==placesSignature.current){(m.getSource('operation-places') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:places});placesSignature.current=placeKey;}
    // Geographic positions only: camera movement never relocates a marker.
    let frame=0,lastFrame=0,lastPositions='',movingUnits=true,movingStrikes=true;
    const drawUnits=(now:number)=>{
      // Chaque setData fait recalculer toute la couche par MapLibre : on ne renvoie les unités
      // et les trajets que si une position affichée a réellement bougé (≈ 100 m près).
      const positions=markers.map(({g})=>unitMotion.current.point(g.id,now));
      const key=positions.map(([x,y])=>`${x.toFixed(3)},${y.toFixed(3)}`).join(';');
      const animating=props.running!==false&&markers.some(({g})=>unitMotion.current.moving(g.id,now));
      if(key===lastPositions)return animating;
      lastPositions=key;
      const routes:FeatureCollection['features']=[];
      markers.forEach(({g,feature,routeStyle},i)=>{
        const position=positions[i];
        feature.geometry={type:'Point',coordinates:position};
        if(g.destination){
          routes.push({type:'Feature',geometry:routeGeometry(position,g.destination),properties:{...routeStyle,kind:'route'}});
          routes.push({type:'Feature',geometry:{type:'Point',coordinates:g.destination},properties:{...routeStyle,kind:'destination'}});
        }
      });
      (m.getSource('operation-entities') as ml.GeoJSONSource).setData({type:'FeatureCollection',features});
      (m.getSource('operation-routes') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:routes});
      return animating;
    };
    const draw=(now:number)=>{
      if(movingUnits)movingUnits=drawUnits(now);
      if(movingStrikes){
        const strike=strikeMotion.current.draw(now);
        (m.getSource('operation-missions') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:strike.features});
        movingStrikes=strike.animating;
      }
      return movingUnits||movingStrikes;
    };
    const animate=(now:number)=>{
      frame=0;
      if(document.hidden)return;
      // 20 images/s suffisent pour des pions stratégiques ; 10 au-delà de 80 groupes.
      const interval=markers.length>80?100:50;
      if(now-lastFrame>=interval){lastFrame=now;if(!draw(now))return;}
      frame=requestAnimationFrame(animate);
    };
    const visibility=()=>{
      cancelAnimationFrame(frame);frame=0;
      if(!document.hidden&&draw(performance.now()))frame=requestAnimationFrame(animate);
    };
    if(militaryView){
      if(draw(now)&&!document.hidden)frame=requestAnimationFrame(animate);
      document.addEventListener('visibilitychange',visibility);
    }
    // La bulle apparaît au premier affrontement réel (combat, assaut, frappe), pas sur l’objectif théorique.
    // Anciennes sauvegardes : à défaut, la première bataille urbaine de la guerre.
    const firstAction=(c:Campaign)=>c.first_action??(o.battles||[]).filter(b=>b.campaign===c.id).sort((a,b)=>a.started_hour-b.started_hour||a.id-b.id)[0]?.position;
    (m.getSource('war-summaries') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:o.campaigns.filter(c=>c.active&&(c.a===props.playerCode||c.b===props.playerCode)).flatMap(c=>{const position=firstAction(c);return position?[{type:'Feature' as const,geometry:{type:'Point' as const,coordinates:position},properties:{campaign:c.id,label:`${name(c.a)} / ${name(c.b)}`}}]:[];})});
    (m.getSource('city-battles') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:(o.battles||[]).filter(b=>b.status==='active').map(b=>{const progress=Math.max(0,Math.min(100,Math.round(b.siege_hours/24*100)));return {type:'Feature' as const,geometry:{type:'Point' as const,coordinates:b.position},properties:{id:b.id,color:color(b.attacker),progress_step:Math.round(progress/5)*5,label:`Assaut sur ${b.name} · ${assaultState(b,true)}`}};})});
    const regionIndex=new Map(props.data.regions.features.map(f=>[Number(f.properties?.id),f] as const));
    const fronts:FeatureCollection['features']=o.campaigns.filter(c=>c.active).flatMap(c=>[...new Set(c.occupied)].flatMap(id=>{
      const f=regionIndex.get(id),control=props.territorialControls?.find(v=>v.region_id===id);
      const owner=control?.owner,contested=!!control?.occupied&&o.cities.some(v=>v.region_id===id&&(v.controlled_by||v.country)!==owner);
      // Seules les provinces disputées portent une étiquette ; l’occupation se lit aux hachures.
      return f?[{...f,properties:{...f.properties,status:control?.occupied&&!contested?'occupied':'active',...(contested?{foreign_label:'⚔ Combats en cours'}:{})}}]:[];
    }));
    (m.getSource('military-fronts') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:fronts});
    return ()=>{cancelAnimationFrame(frame);document.removeEventListener('visibilitychange',visibility);};
  },[loaded,operationSignature,props.data,props.selectedEntity,props.playerCode,props.visibleBranches,props.foreignForces,alliesSignature,props.mode,props.running,props.territorialControls]);
  useEffect(()=>{
    const m=map.current;if(!m||!loaded)return;
    // Pulsation des halos de combat : l’anneau s’élargit en s’effaçant, toutes les 1,8 s.
    const timer=window.setInterval(()=>{
      if(document.hidden)return;const t=(performance.now()%1800)/1800;
      for(const [id,base,spread] of [['war-summary-pulse',18,16],['city-battle-pulse',12,10]] as const){
        if(!m.getLayer(id)||m.getLayoutProperty(id,'visibility')==='none')continue;
        m.setPaintProperty(id,'circle-radius',base+spread*t);m.setPaintProperty(id,'circle-stroke-opacity',.7*(1-t));
      }
    },60);
    return()=>window.clearInterval(timer);
  },[loaded]);
  useEffect(()=>{const m=map.current;if(!m||!loaded)return;(m.getSource('rebels') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:(props.operations?.rebels||[]).filter(r=>r.status==='active').map(r=>({type:'Feature' as const,geometry:{type:'Point' as const,coordinates:r.position},properties:{id:r.id,fighters:r.fighters,label:`⚔ Rebelles · ${r.name} · ${troopCount(r.fighters)}`}}))});},[loaded,props.operations?.rebels]);
  useEffect(()=>{const m=map.current;if(!m||!loaded)return;(m.getSource('revolts') as ml.GeoJSONSource).setData({type:'FeatureCollection',features:(props.revolts||[]).filter(r=>r.status==='active').map(r=>({type:'Feature' as const,geometry:{type:'Point' as const,coordinates:r.position},properties:{label:`! Révolte · ${r.name} · ${Math.round(r.intensity)}/100`}}))});},[loaded,props.revolts]);
  return <div className="map" ref={container}/>;
}));





