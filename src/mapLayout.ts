import type {Feature,FeatureCollection,Position} from 'geojson';

// Teintes « état-major » plus franches : dix couleurs nettement distinctes en teinte comme en clarté.
export const countryPalette=['#d8b86a','#9fbf72','#e09a6e','#7fb0c8','#c08fb4','#e6d48c','#86bfa6','#cf8a80','#a99bd6','#bfae7c','#e2b5c4','#9cc2d9'];

type Ring=Position[];type Polygon=Ring[];
const polygonsOf=(feature:Feature):Polygon[]=>{const g=feature.geometry;return !g?[]:g.type==='Polygon'?[g.coordinates]:g.type==='MultiPolygon'?g.coordinates:[];};
const ringArea=(ring:Ring)=>{let sum=0;for(let i=0,j=ring.length-1;i<ring.length;j=i++)sum+=(ring[j][0]-ring[i][0])*(ring[j][1]+ring[i][1]);return Math.abs(sum/2)*Math.cos((ring[0]?.[1]||0)*Math.PI/180);};

// Coloration des pays : deux voisins (sommets partagés) n’ont jamais la même couleur.
// Une couleur attribuée reste acquise pour toute la session, même après une annexion.
const assigned=new Map<string,string>();
const colorCache=new WeakMap<FeatureCollection,Map<string,string>>();
export function countryColors(countries:FeatureCollection):Map<string,string>{
  const cached=colorCache.get(countries);if(cached)return cached;
  const result=computeColors(countries);colorCache.set(countries,result);return result;
}
function computeColors(countries:FeatureCollection):Map<string,string>{
  const codeOf=(f:Feature)=>String(f.properties?.ADM0_A3||'');
  const owners=new Map<string,Set<string>>();
  for(const feature of countries.features){
    const code=codeOf(feature);if(!code)continue;
    for(const polygon of polygonsOf(feature))for(const ring of polygon)for(const [x,y] of ring){
      const key=`${Math.round(x*20)},${Math.round(y*20)}`;let set=owners.get(key);if(!set)owners.set(key,set=new Set());set.add(code);
    }
  }
  const neighbours=new Map<string,Set<string>>();
  for(const set of owners.values())if(set.size>1)for(const a of set)for(const b of set)if(a!==b){let n=neighbours.get(a);if(!n)neighbours.set(a,n=new Set());n.add(b);}
  const usage=new Map(countryPalette.map(c=>[c,0]));
  for(const color of assigned.values())usage.set(color,(usage.get(color)||0)+1);
  // Les pays les plus connectés d’abord : la coloration gloutonne reste alors sans conflit.
  const codes=[...new Set(countries.features.map(codeOf).filter(Boolean))].sort((a,b)=>(neighbours.get(b)?.size||0)-(neighbours.get(a)?.size||0)||a.localeCompare(b));
  for(const code of codes){
    if(assigned.has(code))continue;
    const taken=new Set([...(neighbours.get(code)||[])].map(n=>assigned.get(n)).filter(Boolean));
    const seed=[...code].reduce((v,c)=>v*31+c.charCodeAt(0),7);
    const free=countryPalette.filter(c=>!taken.has(c));
    const pool=free.length?free:countryPalette;
    const least=Math.min(...pool.map(c=>usage.get(c)||0));
    const candidates=pool.filter(c=>(usage.get(c)||0)<=least+1);
    const color=candidates[seed%candidates.length];
    assigned.set(code,color);usage.set(color,(usage.get(color)||0)+1);
  }
  return new Map(codes.map(code=>[code,assigned.get(code)!]));
}

// Point intérieur le plus éloigné des bords (approximation de « polylabel ») sur la plus grande terre.
function inside(polygon:Polygon,x:number,y:number){let hit=false;for(const ring of polygon)for(let i=0,j=ring.length-1;i<ring.length;j=i++){const [xi,yi]=ring[i],[xj,yj]=ring[j];if((yi>y)!==(yj>y)&&x<(xj-xi)*(y-yi)/(yj-yi)+xi)hit=!hit;}return hit;}
function edgeDistance(polygon:Polygon,x:number,y:number,k:number){let best=Infinity;for(const ring of polygon)for(let i=0,j=ring.length-1;i<ring.length;j=i++){const ax=ring[j][0]*k,ay=ring[j][1],bx=ring[i][0]*k,by=ring[i][1],px=x*k,dx=bx-ax,dy=by-ay,len=dx*dx+dy*dy;const t=len?Math.max(0,Math.min(1,((px-ax)*dx+(y-ay)*dy)/len)):0;const ex=ax+t*dx-px,ey=ay+t*dy-y;best=Math.min(best,ex*ex+ey*ey);}return best;}
function labelPoint(polygon:Polygon):Position{
  const outer=polygon[0];let minX=Infinity,minY=Infinity,maxX=-Infinity,maxY=-Infinity;
  for(const [x,y] of outer){minX=Math.min(minX,x);minY=Math.min(minY,y);maxX=Math.max(maxX,x);maxY=Math.max(maxY,y);}
  const k=Math.cos((minY+maxY)/2*Math.PI/180);
  let best:Position=[(minX+maxX)/2,(minY+maxY)/2],score=-1,w=(maxX-minX),h=(maxY-minY);
  let cx=best[0],cy=best[1];
  for(const steps of [12,6,6]){
    for(let i=0;i<steps;i++)for(let j=0;j<steps;j++){
      const x=cx-w/2+(i+.5)*w/steps,y=cy-h/2+(j+.5)*h/steps;
      if(!inside(polygon,x,y))continue;
      const d=edgeDistance(polygon,x,y,k);if(d>score){score=d;best=[x,y];}
    }
    cx=best[0];cy=best[1];w=w/steps*2;h=h/steps*2;
  }
  return best;
}
// Noms de pays « grande stratégie » : le nom suit l’axe principal du pays, en courbe,
// et sa taille dépend de la longueur et de l’épaisseur de la terre qui le porte.
// Coordonnées Mercator en pixels du monde au zoom 0 (512 px de large, tuiles MapLibre).
const toPx=([lng,lat]:Position):[number,number]=>{const φ=Math.max(-85,Math.min(85,lat))*Math.PI/180;return [(lng+180)/360*512,(1-Math.log(Math.tan(Math.PI/4+φ/2))/Math.PI)/2*512];};
const toLngLat=([x,y]:[number,number]):Position=>[x/512*360-180,Math.atan(Math.sinh(Math.PI*(1-2*y/512)))*180/Math.PI];
function centreLine(polygon:Polygon,name:string):{line:Position[];fit:number;spacing:number}|null{
  const ring=polygon[0].map(toPx);if(ring.length<4)return null;
  let cx=0,cy=0;for(const [x,y] of ring){cx+=x;cy+=y;}cx/=ring.length;cy/=ring.length;
  let sxx=0,syy=0,sxy=0;for(const [x,y] of ring){sxx+=(x-cx)**2;syy+=(y-cy)**2;sxy+=(x-cx)*(y-cy);}
  const angle=Math.atan2(2*sxy,sxx-syy)/2;
  let ux=Math.cos(angle),uy=Math.sin(angle);
  // Lecture de gauche à droite ; un pays presque vertical se lit de bas en haut.
  if(ux<-1e-6||(Math.abs(ux)<1e-6&&uy>0)){ux=-ux;uy=-uy;}
  const vx=-uy,vy=ux;
  let a0=Infinity,a1=-Infinity;for(const [x,y] of ring){const t=(x-cx)*ux+(y-cy)*uy;a0=Math.min(a0,t);a1=Math.max(a1,t);}
  const samples:{t:number;s:number;w:number}[]=[];
  const steps=28;
  for(let i=0;i<=steps;i++){
    const t=a0+(a1-a0)*(.06+.88*i/steps);
    const px=cx+t*ux,py=cy+t*uy;const cuts:number[]=[];
    for(let k=0,j=ring.length-1;k<ring.length;j=k++){
      const [x1,y1]=ring[j],[x2,y2]=ring[k];
      const t1=(x1-px)*ux+(y1-py)*uy,t2=(x2-px)*ux+(y2-py)*uy;
      if((t1>0)===(t2>0))continue;
      const r=t1/(t1-t2),qx=x1+(x2-x1)*r,qy=y1+(y2-y1)*r;
      cuts.push((qx-px)*vx+(qy-py)*vy);
    }
    cuts.sort((a,b)=>a-b);
    let best:{s:number;w:number}|null=null;
    for(let k=0;k+1<cuts.length;k+=2){const w=cuts[k+1]-cuts[k];if(!best||w>best.w)best={s:(cuts[k]+cuts[k+1])/2,w};}
    if(best)samples.push({t,...best});
  }
  if(samples.length<3)return null;
  const widths=samples.map(s=>s.w).sort((a,b)=>a-b);
  const thickness=widths[Math.floor(widths.length*.5)];
  // On garde le corps du pays : les pointes trop fines (péninsules, isthmes) ne portent pas le nom.
  const body=samples.filter(s=>s.w>=thickness*.4);
  const kept=body.length>=3?body:samples;
  // Lissage fort pour une courbe douce et lisible.
  const smooth=kept.map((_,i)=>{let sum=0,n=0;for(let k=Math.max(0,i-3);k<=Math.min(kept.length-1,i+3);k++){sum+=kept[k].s;n++;}return sum/n;});
  const points=kept.map((s,i)=>[cx+s.t*ux+smooth[i]*vx,cy+s.t*uy+smooth[i]*vy] as [number,number]);
  let length=0;for(let i=1;i<points.length;i++)length+=Math.hypot(points[i][0]-points[i-1][0],points[i][1]-points[i-1][1]);
  if(length<=0)return null;
  const chars=Math.max(3,name.length);
  // Largeur d’une capitale Arial ≈ 0,68 em ; le nom couvre environ 75 % du tracé, sans dépasser l’épaisseur du pays.
  const byLength=length*.75/(chars*.82),byThickness=thickness*.5;
  const fit=Math.min(byLength,byThickness);
  // Taille limitée par l’épaisseur : on espace les lettres pour occuper la longueur (effet carte d’état-major).
  const spacing=Math.max(.1,Math.min(1.4,length*.75/(chars*fit)-.68));
  return {line:points.map(toLngLat),fit,spacing};
}
const lineCache=new WeakMap<FeatureCollection,FeatureCollection>();
/** Un tracé par pays pour poser son nom le long de sa forme ; `fit` = taille du texte en px au zoom 0. */
export function countryLabelLines(collection:FeatureCollection):FeatureCollection{
  const cached=lineCache.get(collection);if(cached)return cached;
  const features:Feature[]=[];
  for(const feature of collection.features){
    const polygons=polygonsOf(feature);if(!polygons.length)continue;
    const largest=polygons.reduce((a,b)=>ringArea(b[0])>ringArea(a[0])?b:a);
    const name=String(feature.properties?.NAME_FR||feature.properties?.ADMIN||'');
    const label=centreLine(largest,name);if(!label)continue;
    features.push({type:'Feature',properties:{...feature.properties,label_fit:label.fit,label_spacing:label.spacing},geometry:{type:'LineString',coordinates:label.line}});
  }
  const result:FeatureCollection={type:'FeatureCollection',features};
  lineCache.set(collection,result);return result;
}

const labelCache=new WeakMap<FeatureCollection,FeatureCollection>();
/** Une seule étiquette par territoire, placée au cœur de sa plus grande terre. */
export function labelPoints(collection:FeatureCollection):FeatureCollection{
  const cached=labelCache.get(collection);if(cached)return cached;
  const features:Feature[]=[];
  for(const feature of collection.features){
    const polygons=polygonsOf(feature);if(!polygons.length)continue;
    const largest=polygons.reduce((a,b)=>ringArea(b[0])>ringArea(a[0])?b:a);
    features.push({type:'Feature',properties:{...feature.properties,label_area:polygons.reduce((s,p)=>s+ringArea(p[0]),0)},geometry:{type:'Point',coordinates:labelPoint(largest)}});
  }
  const result:FeatureCollection={type:'FeatureCollection',features};
  labelCache.set(collection,result);return result;
}
