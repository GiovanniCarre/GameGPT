import type {Feature,FeatureCollection,MultiLineString,Position} from 'geojson';
import type {TerritoryControl} from './nation';
import type {Campaign} from './operations';

/** Voisinage des provinces et tracé de leurs frontières communes. */
export type ProvinceGraph={neighbors:Map<number,number[]>;borders:Map<string,Position[][]>};

const vertexKey=(p:Position)=>`${Math.round(p[0]*1000)}:${Math.round(p[1]*1000)}`;
const pairKey=(a:number,b:number)=>a<b?`${a}:${b}`:`${b}:${a}`;
const ringsOf=(feature:Feature):Position[][]=>{const g=feature.geometry;if(!g)return [];if(g.type==='Polygon')return g.coordinates;if(g.type==='MultiPolygon')return g.coordinates.flat();return [];};

const cache=new WeakMap<FeatureCollection,ProvinceGraph>();
/** Même règle que le moteur (war_economy.rs, neighboring_regions) : deux provinces sont voisines
 *  lorsqu’elles partagent au moins deux sommets arrondis au millième de degré. */
export function provinceGraph(regions:FeatureCollection):ProvinceGraph{
  const cached=cache.get(regions);if(cached)return cached;
  const vertexOwners=new Map<string,Set<number>>();
  const edges=new Map<string,{ids:Set<number>;line:Position[]}>();
  for(const feature of regions.features){
    const id=Number(feature.properties?.id);if(!Number.isFinite(id))continue;
    for(const ring of ringsOf(feature)){
      for(let i=0;i<ring.length;i++){
        const p=ring[i],k=vertexKey(p);
        let owners=vertexOwners.get(k);if(!owners)vertexOwners.set(k,owners=new Set());owners.add(id);
        const q=ring[(i+1)%ring.length],kq=vertexKey(q);if(k===kq)continue;
        const ek=k<kq?`${k}|${kq}`:`${kq}|${k}`;
        let edge=edges.get(ek);if(!edge)edges.set(ek,edge={ids:new Set(),line:[p,q]});edge.ids.add(id);
      }
    }
  }
  const shared=new Map<string,number>();
  for(const owners of vertexOwners.values()){if(owners.size<2)continue;const ids=[...owners];for(let a=0;a<ids.length;a++)for(let b=a+1;b<ids.length;b++){const k=pairKey(ids[a],ids[b]);shared.set(k,(shared.get(k)||0)+1);}}
  const neighbors=new Map<number,number[]>();
  for(const [k,count] of shared){if(count<2)continue;const [a,b]=k.split(':').map(Number);(neighbors.get(a)||neighbors.set(a,[]).get(a)!).push(b);(neighbors.get(b)||neighbors.set(b,[]).get(b)!).push(a);}
  const borders=new Map<string,Position[][]>();
  for(const edge of edges.values()){if(edge.ids.size!==2)continue;const [a,b]=[...edge.ids];const k=pairKey(a,b);(borders.get(k)||borders.set(k,[]).get(k)!).push(edge.line);}
  const graph={neighbors,borders};cache.set(regions,graph);return graph;
}

/** Contrôleur actuel de chaque province : contrôle enregistré, sinon pays de l’atlas. */
export function provinceControllers(regions:FeatureCollection,controls:TerritoryControl[]|undefined):Map<number,string>{
  const map=new Map<number,string>();
  for(const f of regions.features){const id=Number(f.properties?.id);if(Number.isFinite(id))map.set(id,String(f.properties?.adm0_a3||''));}
  for(const c of controls||[])map.set(c.region_id,c.owner);
  return map;
}

/** Ligne de front de chaque guerre active : frontières communes entre provinces tenues par les deux camps. */
export function frontLines(graph:ProvinceGraph,controllers:Map<number,string>,campaigns:Campaign[],player:string|null):FeatureCollection<MultiLineString>{
  const features:Feature<MultiLineString>[]=[];
  for(const c of campaigns){
    if(!c.active)continue;
    const lines:Position[][]=[];
    for(const [k,segments] of graph.borders){
      const [a,b]=k.split(':').map(Number);const ca=controllers.get(a),cb=controllers.get(b);
      if((ca===c.a&&cb===c.b)||(ca===c.b&&cb===c.a))lines.push(...segments);
    }
    if(lines.length)features.push({type:'Feature',geometry:{type:'MultiLineString',coordinates:lines},properties:{campaign:c.id,player:c.a===player||c.b===player}});
  }
  return {type:'FeatureCollection',features};
}
