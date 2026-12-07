import type {Feature,FeatureCollection,MultiLineString,Position} from 'geojson';
import type {Army,Campaign,Point} from './operations';
import {provinceGraph,type ProvinceGraph} from './provinceGraph';

/** Zone militaire : découpage des provinces produit par scripts/prepare-zones.mjs, lu aussi par le moteur. */
export type ZoneInfo={id:number;province:number;name:string;center:Point;neighbors:number[]};
export type ZoneAtlas={list:ZoneInfo[];byId:Map<number,ZoneInfo>;geo:FeatureCollection;graph:ProvinceGraph};

let pending:Promise<ZoneAtlas>|null=null;
/** Zones de l’atlas, chargées une seule fois. */
export function loadZones():Promise<ZoneAtlas>{
  pending??=Promise.all([fetch('/data/zones.json').then(r=>{if(!r.ok)throw new Error('zones');return r.json();}),fetch('/data/zones.geojson').then(r=>{if(!r.ok)throw new Error('zones');return r.json();})])
    .then(([data,geo]:[{zones:ZoneInfo[]},FeatureCollection])=>{
      const list=data.zones;
      // Contours partagés entre zones (pour tracer les fronts) ; le voisinage, lui, vient du fichier.
      return {list,byId:new Map(list.map(z=>[z.id,z])),geo,graph:provinceGraph(geo)};
    })
    .catch(error=>{pending=null;throw error;});
  return pending;
}

/** Contrôleur de chaque zone : zone prise par un belligérant, sinon contrôleur de sa province. */
export function zoneControllers(atlas:ZoneAtlas,provinces:Map<number,string>,zoneControl:Record<string,string>|undefined):Map<number,string>{
  const map=new Map<number,string>();
  for(const z of atlas.list){const owner=zoneControl?.[String(z.id)]??provinces.get(z.province);if(owner)map.set(z.id,owner);}
  return map;
}

/** Segments de frontière entre les zones de `a` et celles de `b`. */
export function borderSegments(atlas:ZoneAtlas,controllers:Map<number,string>,a:string,b:string):Position[][]{
  const lines:Position[][]=[];
  for(const [key,segments] of atlas.graph.borders){
    const [x,y]=key.split(':').map(Number);const cx=controllers.get(x),cy=controllers.get(y);
    if((cx===a&&cy===b)||(cx===b&&cy===a))lines.push(...segments);
  }
  return lines;
}

/** Ligne de front de chaque guerre active, entre les zones tenues par les deux camps. */
export function zoneFrontLines(atlas:ZoneAtlas,controllers:Map<number,string>,campaigns:Campaign[],player:string|null):FeatureCollection<MultiLineString>{
  const features:Feature<MultiLineString>[]=[];
  for(const c of campaigns){
    if(!c.active)continue;
    const lines=borderSegments(atlas,controllers,c.a,c.b);
    if(lines.length)features.push({type:'Feature',geometry:{type:'MultiLineString',coordinates:lines},properties:{campaign:c.id,player:c.a===player||c.b===player}});
  }
  return {type:'FeatureCollection',features};
}

export const armyColors=['#f2c14e','#7fd1ff','#c792ea','#8ee08a','#ff9f6b','#f78fb3','#5ee7d0','#e6e6e6'];

/** Frontières tenues par les armées du joueur, à la couleur de chaque armée. */
export function armyFrontLines(atlas:ZoneAtlas,controllers:Map<number,string>,armies:Army[],player:string|null,selected:number|null):FeatureCollection<MultiLineString>{
  const features:Feature<MultiLineString>[]=[];
  for(const army of armies){
    if(!army.front||army.country!==player)continue;
    const lines=borderSegments(atlas,controllers,army.country,army.front);
    if(lines.length)features.push({type:'Feature',geometry:{type:'MultiLineString',coordinates:lines},properties:{army:army.id,color:armyColors[army.color%armyColors.length],selected:army.id===selected}});
  }
  return {type:'FeatureCollection',features};
}

/** Pays qui touchent par la terre une zone tenue par `player` : les fronts possibles d’une armée. */
export function borderCountries(atlas:ZoneAtlas,controllers:Map<number,string>,player:string):string[]{
  const found=new Set<string>();
  for(const key of atlas.graph.borders.keys()){
    const [x,y]=key.split(':').map(Number);const cx=controllers.get(x),cy=controllers.get(y);
    if(cx===player&&cy&&cy!==player)found.add(cy);else if(cy===player&&cx&&cx!==player)found.add(cx);
  }
  return [...found].sort();
}

/** Pays dont la frontière est désignée par un clic dans la zone `zone` : la zone elle-même si elle est étrangère
 *  et touche une zone du joueur, sinon le pays voisin le plus proche du clic. */
export function borderCountryAt(atlas:ZoneAtlas,controllers:Map<number,string>,player:string,zone:number,click:Point):string|null{
  const z=atlas.byId.get(zone);if(!z)return null;
  const owner=controllers.get(zone);
  if(owner&&owner!==player)return z.neighbors.some(n=>controllers.get(n)===player)?owner:null;
  let best:string|null=null,distance=Infinity;
  for(const n of z.neighbors){
    const c=controllers.get(n);const other=atlas.byId.get(n);if(!c||c===player||!other)continue;
    const d=(other.center[0]-click[0])**2+(other.center[1]-click[1])**2;
    if(d<distance){distance=d;best=c;}
  }
  return best;
}
