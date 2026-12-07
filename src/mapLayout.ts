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
