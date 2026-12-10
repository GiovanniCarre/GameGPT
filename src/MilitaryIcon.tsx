import type {Map as AtlasMap} from 'maplibre-gl';

type Shape={d:string;line?:boolean};
const silhouettes:Record<string,Shape[]>={
 infantry:[
  {d:'M22 15a10 10 0 0 1 20 0v3H22Z M25 20h14v4a7 7 0 0 1-14 0Z'},
  {d:'M24 30h16l5 14-7 3v13h-7V46h-3v14h-7V43l-7-5 4-7 7 6Z'},
  {d:'M40 33 51 16l4 2-11 19 7 4-3 5-12-7Z'}
 ],
 armor:[
  {d:'M8 42h48a8 8 0 0 1 0 16H8a8 8 0 0 1 0-16Z M9 46a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z M21 46a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z M33 46a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z M45 46a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z M55 47a3 3 0 1 0 0 6 3 3 0 0 0 0-6Z'},
  {d:'M9 39l6-9h32l8 9Z M23 27l4-11h14l5 11Z M40 19h22v5H40Z M28 11h9v4h-9Z'}
 ],
 // Cavalerie : tête de cheval stylisée (unités de reconnaissance rapides).
 cavalry:[{d:'M16 58h34v-6H23l3-9c7-1 13-6 15-13l6 4 6-3-4-10 2-7-7 1-5-5C29 10 20 19 18 31Z M37 19a2.5 2.5 0 1 0 .1 0Z'}],
 air:[{d:'M32 3c-3 0-5 11-5 21L6 40v7l21-7v12l-9 6v4l14-4 14 4v-4l-9-6V40l21 7v-7L37 24C37 14 35 3 32 3Z'}],
 navy:[{d:'M5 43h54l-9 14H16Z M17 39V29h31l5 10Z M25 25V14h13v11Z M30 5h4v8h-4Z M39 22h19v4H39Z'},{d:'M5 61q7-5 14 0t14 0t14 0t13 0',line:true}],
 missile:[{d:'M5 40h36V30h11l8 11v11h-5a7 7 0 0 0-14 0H22a7 7 0 0 0-14 0H5Z M15 47a5 5 0 1 0 0 10 5 5 0 0 0 0-10Z M48 47a5 5 0 1 0 0 10 5 5 0 0 0 0-10Z M12 31 30 7l7-4-2 8-18 25Z M25 34 43 10l7-4-2 8-18 25Z'}],
 projectile:[{d:'M32 3Q41 12 41 25V39L48 49V54L37 49H27L16 54V49L23 39V25Q23 12 32 3Z M28 53H36L32 63Z'}],
 anti_missile:[{d:'M5 42h36V32h11l8 11v9h-5a7 7 0 0 0-14 0H22a7 7 0 0 0-14 0H5Z M15 47a5 5 0 1 0 0 10 5 5 0 0 0 0-10Z M48 47a5 5 0 1 0 0 10 5 5 0 0 0 0-10Z M14 36 23 20l5 3-9 15Z M24 35 33 19l5 3-9 15Z M42 18h4v11h-4Z'}, {d:'M38 15q8-10 16 0 M34 10q12-14 24 0',line:true}],
 base:[{d:'M7 58V27l10-11h30l10 11v31H42V38H22v20Z M24 20h16v8H24Z M14 37h5v7h-5Z M45 37h5v7h-5Z M29 13V3h4v10Z M35 3h14v8H35Z'}],
 city:[{d:'M5 58V32h16v26h4V14h15v44h4V25h15v33Z M29 19h7v6h-7Z M29 31h7v6h-7Z M9 37h8v6H9Z M48 31h7v6h-7Z'}]
};
const aliases:Record<string,string>={artillery:'missile',fighter:'air',bomber:'air',air_defense:'anti_missile'};
const iconKind=(kind:string)=>silhouettes[kind]?kind:aliases[kind]||'infantry';
export const unitImageId=(kind:string)=>`unit-${iconKind(kind)}`;

export function MilitaryIcon({kind,size=22}:{kind:string;size?:number}){
 return <svg className="military-silhouette" width={size} height={size} viewBox="0 0 64 64" aria-hidden="true" focusable="false">{silhouettes[iconKind(kind)].map((shape,index)=><path key={index} d={shape.d} fill={shape.line?'none':'currentColor'} fillRule="evenodd" stroke={shape.line?'currentColor':'none'} strokeWidth={3} strokeLinecap="round" strokeLinejoin="round"/>)}</svg>;
}

/** Local vector silhouettes rasterized once for MapLibre; no font glyphs or network assets. */
export function registerUnitImages(map:AtlasMap){
 const canvas=document.createElement('canvas');canvas.width=96;canvas.height=96;
 const ctx=canvas.getContext('2d');if(!ctx)return;
 for(const [kind,shapes] of Object.entries(silhouettes)){
  ctx.clearRect(0,0,96,96);ctx.save();ctx.scale(1.5,1.5);ctx.fillStyle='#fff';ctx.strokeStyle='#fff';ctx.lineWidth=3;ctx.lineCap='round';ctx.lineJoin='round';
  for(const shape of shapes){const path=new Path2D(shape.d);if(shape.line)ctx.stroke(path);else ctx.fill(path,'evenodd');}
  ctx.restore();map.addImage(unitImageId(kind),ctx.getImageData(0,0,96,96),{pixelRatio:2});
 }
}
