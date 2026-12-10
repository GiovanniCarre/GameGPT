import type {Feature,FeatureCollection,Position} from 'geojson';

// Teintes « état-major » plus franches : dix couleurs nettement distinctes en teinte comme en clarté.
export const countryPalette=['#d8b86a','#9fbf72','#e09a6e','#7fb0c8','#c08fb4','#e6d48c','#86bfa6','#cf8a80','#a99bd6','#bfae7c','#e2b5c4','#9cc2d9'];

// Couleurs nationales (code ADM0_A3), tirées des couleurs du drapeau ou de la couleur
// traditionnelle de chaque pays. Elles passent avant la coloration automatique ; un pays
// absent de cette table reçoit une teinte de la palette, différente de celles de ses voisins.
export const nationalColors:Record<string,string>={
  // Europe de l'Ouest
  GBR:'#c4473f', // Royaume-Uni : rouge
  IRL:'#5aa35a', // Irlande : vert
  FRA:'#3f6fbf', // France : bleu
  ESP:'#e0893a', // Espagne : orange
  PRT:'#2f6f4a', // Portugal : vert sombre
  AND:'#e6c84f', // Andorre : jaune
  MCO:'#d8605a', // Monaco : rouge
  BEL:'#e8d040', // Belgique : jaune
  NLD:'#f08a3a', // Pays-Bas : orange
  LUX:'#8ec8e8', // Luxembourg : bleu clair
  DEU:'#3a3a3c', // Allemagne : noir
  CHE:'#a8383a', // Suisse : rouge sombre
  LIE:'#2f4f9f', // Liechtenstein : bleu
  AUT:'#e8e3d6', // Autriche : blanc
  ITA:'#8fc46a', // Italie : vert clair
  SMR:'#9cc8e6', // Saint-Marin : bleu ciel
  VAT:'#f0d870', // Vatican : jaune
  MLT:'#c45a5a', // Malte : rouge
  // Europe du Nord
  ISL:'#4a78b8', // Islande : bleu
  DNK:'#cf6a5f', // Danemark : rouge clair
  NOR:'#b8564c', // Norvège : rouge
  SWE:'#e2c046', // Suède : jaune
  FIN:'#e9eef3', // Finlande : blanc
  EST:'#3f7fbf', // Estonie : bleu
  LVA:'#7a2f3a', // Lettonie : carmin
  LTU:'#e0b83a', // Lituanie : jaune or
  // Europe centrale et orientale
  POL:'#e594a4', // Pologne : rose
  CZE:'#7fa3d6', // Tchéquie : bleu de Bohême
  SVK:'#c45a62', // Slovaquie : rouge
  HUN:'#7fa86a', // Hongrie : vert
  SVN:'#6a8fd0', // Slovénie : bleu
  HRV:'#e07a6a', // Croatie : rouge à damier
  BIH:'#2f5aa8', // Bosnie-Herzégovine : bleu
  SRB:'#8a3d4d', // Serbie : bordeaux
  MNE:'#c9a23f', // Monténégro : or
  KOS:'#4a6fc0', // Kosovo : bleu
  ALB:'#a8302f', // Albanie : rouge sombre
  MKD:'#f0c040', // Macédoine du Nord : jaune
  BGR:'#5a9a6a', // Bulgarie : vert
  ROU:'#3d5fa0', // Roumanie : bleu
  MDA:'#b85a3a', // Moldavie : terre cuite
  UKR:'#e8cf55', // Ukraine : jaune
  BLR:'#d4604f', // Biélorussie : rouge
  RUS:'#4f8f4f', // Russie : vert
  GRC:'#7faedb', // Grèce : bleu clair
  CYP:'#d8a050', // Chypre : cuivre
  // Caucase et Moyen-Orient
  TUR:'#9a9a96', // Turquie : gris
  GEO:'#d8cfc8', // Géorgie : blanc
  ARM:'#e09040', // Arménie : orange
  AZE:'#4fa0c8', // Azerbaïdjan : bleu
  IRN:'#5f9a5a', // Iran : vert
  IRQ:'#b0503f', // Irak : rouge
  SYR:'#6a9a6a', // Syrie : vert
  LBN:'#c94a3f', // Liban : rouge
  ISR:'#6f9fd8', // Israël : bleu
  PSX:'#3f8f4f', // Palestine : vert
  JOR:'#d8c8a0', // Jordanie : sable
  SAU:'#2f7a3f', // Arabie saoudite : vert
  KWT:'#e0e0d8', // Koweït : blanc
  BHR:'#c8484a', // Bahreïn : rouge
  QAT:'#7a2a3a', // Qatar : marron
  ARE:'#c8504a', // Émirats arabes unis : rouge
  OMN:'#e6e0d0', // Oman : blanc
  YEM:'#a03a3a', // Yémen : rouge
  // Afrique du Nord
  EGY:'#d9b44a', // Égypte : or
  LBY:'#3a3a3a', // Libye : noir
  TUN:'#c4403a', // Tunisie : rouge
  DZA:'#8fbf7a', // Algérie : vert clair
  MAR:'#a8302f', // Maroc : rouge
  SAH:'#c9b48a', // Sahara occidental : sable
  // Afrique de l'Ouest
  MRT:'#2f6f3a', // Mauritanie : vert sombre
  MLI:'#e0d050', // Mali : jaune
  SEN:'#5aa04a', // Sénégal : vert
  GMB:'#3a6ab0', // Gambie : bleu
  GNB:'#e0c040', // Guinée-Bissau : jaune
  GIN:'#c44a3f', // Guinée : rouge
  SLE:'#5fa04a', // Sierra Leone : vert
  LBR:'#2f4f8f', // Liberia : bleu
  CIV:'#f0a050', // Côte d'Ivoire : orange
  BFA:'#c4403a', // Burkina Faso : rouge
  GHA:'#3a3a3a', // Ghana : étoile noire
  TGO:'#4f8f4f', // Togo : vert
  BEN:'#e0c040', // Bénin : jaune
  NGA:'#3f9f5a', // Nigeria : vert
  NER:'#e8903a', // Niger : orange
  CPV:'#3a5fb0', // Cap-Vert : bleu
  // Afrique centrale
  TCD:'#2f4f9f', // Tchad : bleu
  CMR:'#b84a3a', // Cameroun : rouge
  CAF:'#e0c84a', // Centrafrique : jaune
  GNQ:'#3f8fbf', // Guinée équatoriale : bleu
  GAB:'#e0c84a', // Gabon : jaune
  COG:'#3f8f4f', // Congo : vert
  COD:'#4f9fd8', // RD Congo : bleu ciel
  STP:'#5aa04a', // Sao Tomé-et-Principe : vert
  // Afrique de l'Est
  SDN:'#4f8f5f', // Soudan : vert
  SDS:'#2f2f3a', // Soudan du Sud : noir
  ETH:'#e0c040', // Éthiopie : jaune
  ERI:'#3f8fbf', // Érythrée : bleu
  DJI:'#e8e8e0', // Djibouti : blanc
  SOM:'#4a90d0', // Somalie : bleu
  SOL:'#3a8a4a', // Somaliland : vert
  KEN:'#a03a3a', // Kenya : rouge
  UGA:'#e0c03a', // Ouganda : jaune
  RWA:'#6aa04a', // Rwanda : vert
  BDI:'#c45050', // Burundi : rouge
  TZA:'#3f9f8f', // Tanzanie : vert-bleu
  // Afrique australe et océan Indien
  AGO:'#a8302f', // Angola : rouge
  ZMB:'#4f9f4f', // Zambie : vert
  MWI:'#303034', // Malawi : noir
  MOZ:'#c8403a', // Mozambique : rouge
  ZWE:'#e6c040', // Zimbabwe : jaune
  NAM:'#3f6fb0', // Namibie : bleu
  BWA:'#8fc0e0', // Botswana : bleu clair
  ZAF:'#3f8f5a', // Afrique du Sud : vert
  SWZ:'#3f5fb0', // Eswatini : bleu
  LSO:'#e8e4dc', // Lesotho : blanc
  MDG:'#c84a3f', // Madagascar : rouge
  COM:'#3f8f4f', // Comores : vert
  MUS:'#c8403a', // Maurice : rouge
  SYC:'#3a5fb0', // Seychelles : bleu
  // Asie centrale
  KAZ:'#30a8b8', // Kazakhstan : turquoise
  UZB:'#9ccf8a', // Ouzbékistan : vert clair
  TKM:'#2a6a3a', // Turkménistan : vert sombre
  KGZ:'#e0a83a', // Kirghizistan : or
  TJK:'#e8e0d0', // Tadjikistan : blanc
  AFG:'#b8a27a', // Afghanistan : kaki
  MNG:'#3a6fb8', // Mongolie : bleu
  // Asie du Sud
  PAK:'#1f4f2f', // Pakistan : vert profond
  IND:'#e8904a', // Inde : safran
  NPL:'#3a4f9f', // Népal : bleu
  BTN:'#e8d040', // Bhoutan : jaune
  BGD:'#2f7f4f', // Bangladesh : vert
  LKA:'#a83a3a', // Sri Lanka : bordeaux
  MDV:'#c8403a', // Maldives : rouge
  // Asie de l'Est
  CHN:'#c03a2f', // Chine : rouge
  TWN:'#3a5aa8', // Taïwan : bleu
  PRK:'#7a2a4a', // Corée du Nord : rouge sombre
  KOR:'#3a6ab8', // Corée du Sud : bleu
  JPN:'#ece6d8', // Japon : blanc cassé
  // Asie du Sud-Est
  MMR:'#e0c040', // Birmanie : jaune
  THA:'#d8607a', // Thaïlande : rouge rosé
  LAO:'#3a5fb0', // Laos : bleu
  KHM:'#e8e2d6', // Cambodge : blanc
  VNM:'#e0b83a', // Viêt Nam : jaune
  MYS:'#e0c040', // Malaisie : jaune
  BRN:'#e8e8e0', // Brunei : blanc
  SGP:'#d04a4a', // Singapour : rouge
  IDN:'#c8403a', // Indonésie : rouge
  TLS:'#2f2f2f', // Timor oriental : noir
  PHL:'#3a5fb0', // Philippines : bleu
  // Océanie
  AUS:'#4d86a8', // Australie : bleu océan
  NZL:'#2f3f7f', // Nouvelle-Zélande : bleu nuit
  PNG:'#e0a03a', // Papouasie-Nouvelle-Guinée : or
  FJI:'#8fc8e8', // Fidji : bleu ciel
  SLB:'#3f8f5a', // Îles Salomon : vert
  VUT:'#3f8f4f', // Vanuatu : vert
  WSM:'#c8403a', // Samoa : rouge
  TON:'#c8403a', // Tonga : rouge
  KIR:'#c8403a', // Kiribati : rouge
  TUV:'#8fc8e8', // Tuvalu : bleu ciel
  NRU:'#2f4f9f', // Nauru : bleu
  MHL:'#3a5fb0', // Îles Marshall : bleu
  FSM:'#8fc0e8', // Micronésie : bleu ciel
  PLW:'#6ab0e0', // Palaos : bleu
  // Amérique du Nord et centrale
  USA:'#33507f', // États-Unis : bleu marine
  CAN:'#b5574f', // Canada : rouge brique
  MEX:'#5f9e6e', // Mexique : vert
  GTM:'#7fb8e0', // Guatemala : bleu ciel
  BLZ:'#c84a3a', // Belize : rouge
  HND:'#2a4a9a', // Honduras : bleu profond
  SLV:'#e8e8e0', // Salvador : blanc
  NIC:'#8fc0e8', // Nicaragua : bleu clair
  CRI:'#c8403a', // Costa Rica : rouge
  PAN:'#3a5fb0', // Panama : bleu
  // Caraïbes
  CUB:'#3a5fb0', // Cuba : bleu
  HTI:'#2f4f9f', // Haïti : bleu
  DOM:'#c8403a', // République dominicaine : rouge
  JAM:'#3f9f4f', // Jamaïque : vert
  BHS:'#4fa8c8', // Bahamas : aigue-marine
  TTO:'#c8403a', // Trinité-et-Tobago : rouge
  BRB:'#3a5fb0', // Barbade : bleu
  GRD:'#c8403a', // Grenade : rouge
  VCT:'#3f9f4f', // Saint-Vincent : vert
  LCA:'#6ab0e0', // Sainte-Lucie : bleu clair
  DMA:'#3f8f4f', // Dominique : vert
  ATG:'#c8403a', // Antigua-et-Barbuda : rouge
  KNA:'#3f9f4f', // Saint-Christophe-et-Niévès : vert
  // Amérique du Sud
  COL:'#e8c040', // Colombie : jaune
  VEN:'#c8403a', // Venezuela : rouge
  GUY:'#e0a03a', // Guyana : or
  SUR:'#c8403a', // Suriname : rouge
  ECU:'#3a6ab8', // Équateur : bleu
  PER:'#c03a3a', // Pérou : rouge
  BOL:'#e0c040', // Bolivie : jaune
  BRA:'#6fae4a', // Brésil : vert
  PRY:'#c84a4a', // Paraguay : rouge
  URY:'#e8d898', // Uruguay : jaune soleil
  ARG:'#8ec1e3', // Argentine : bleu ciel
  CHL:'#2f4f9f', // Chili : bleu
};

// Territoires dépendants et zones particulières : ils prennent la couleur de leur souverain.
const sovereignOf:Record<string,string>={
  MAF:'FRA',BLM:'FRA',SPM:'FRA',PYF:'FRA',NCL:'FRA',WLF:'FRA',ATF:'FRA',CLP:'FRA',
  SXM:'NLD',CUW:'NLD',ABW:'NLD',
  GIB:'GBR',BMU:'GBR',CYM:'GBR',VGB:'GBR',AIA:'GBR',MSR:'GBR',TCA:'GBR',PCN:'GBR',SHN:'GBR',IOT:'GBR',FLK:'GBR',SGS:'GBR',JEY:'GBR',GGY:'GBR',IMN:'GBR',ESB:'GBR',WSB:'GBR',
  PRI:'USA',VIR:'USA',GUM:'USA',ASM:'USA',MNP:'USA',UMI:'USA',PGA:'USA',USG:'USA',
  GRL:'DNK',FRO:'DNK',ALD:'FIN',HKG:'CHN',MAC:'CHN',
  NFK:'AUS',IOA:'AUS',ATC:'AUS',CSI:'AUS',HMD:'AUS',COK:'NZL',NIU:'NZL',
  KAB:'KAZ',KAS:'IND',SPI:'ARG',BRI:'BRA',CYN:'TUR',BJN:'COL',SER:'COL',SCR:'PHL',
};
for(const [territory,sovereign] of Object.entries(sovereignOf))nationalColors[territory]=nationalColors[sovereign];
nationalColors.CNM='#d8d4c8'; // Zone tampon de l'ONU à Chypre : neutre
nationalColors.BRT='#d8cfb8'; // Bir Tawil : terre sans maître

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
    if(nationalColors[code]){assigned.set(code,nationalColors[code]);continue;}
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
