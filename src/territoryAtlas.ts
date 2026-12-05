import type {AtlasData} from './WorldMap';
import type {TerritoryControl} from './nation';
import type {Feature,MultiPolygon} from 'geojson';
import {placeName} from './geography';
/** Sovereignty changes the atlas; temporary occupation changes only military overlays. */
export function nationalAtlas(atlas:AtlasData,controls:TerritoryControl[]):AtlasData{
 const owners=new Map(controls.map(c=>[c.region_id,c.occupied?c.original:c.owner]));
 const names=new Map(atlas.countries.features.map(f=>[String(f.properties?.ADM0_A3),placeName('countries',f.properties||{})]));
 const changed=new Set<string>();
 const regions=atlas.regions.features.map(f=>{const owner=owners.get(Number(f.properties?.id)),old=String(f.properties?.adm0_a3||'');if(!owner||owner===old)return f;changed.add(old);changed.add(owner);return {...f,properties:{...f.properties,adm0_a3:owner,admin:names.get(owner)||owner}};});
 if(!changed.size)return atlas;
 const byRegion=new Map(regions.map(f=>[Number(f.properties?.id),String(f.properties?.adm0_a3||'')]));
 const countries=atlas.countries.features.flatMap(f=>{const code=String(f.properties?.ADM0_A3||'');if(!changed.has(code))return [f];const owned=regions.filter(r=>r.properties?.adm0_a3===code);if(!owned.length)return [];const coordinates:MultiPolygon['coordinates']=owned.flatMap(r=>r.geometry.type==='Polygon'?[r.geometry.coordinates]:r.geometry.type==='MultiPolygon'?r.geometry.coordinates:[]);return coordinates.length?[{...f,geometry:{type:'MultiPolygon' as const,coordinates}} as Feature]:[f];});
 const cities=atlas.cities.features.map(f=>{const owner=byRegion.get(Number(f.properties?.REGION_ID));return owner&&owner!==f.properties?.ADM0_A3?{...f,properties:{...f.properties,ADM0_A3:owner,ADM0NAME:names.get(owner)||owner,FEATURECLA:f.properties?.FEATURECLA==="Admin-0 capital"?"Admin-1 capital":f.properties?.FEATURECLA}}:f;});
 return {countries:{...atlas.countries,features:countries},regions:{...atlas.regions,features:regions},cities:{...atlas.cities,features:cities}};
}

