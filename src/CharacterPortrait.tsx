import {memo,useId} from 'react';

// Portraits peints générés à partir du nom : même nom, même tableau.
// Chaque tableau combine une posture, un décor, une tenue et un visage tirés au sort.

function random(seedText:string){
  let a=[...seedText].reduce((v,c)=>Math.imul(v^c.charCodeAt(0),16777619)>>>0,2166136261);
  return ()=>{a=(a+0x6d2b79f5)>>>0;let t=a;t=Math.imul(t^(t>>>15),t|1);t^=t+Math.imul(t^(t>>>7),t|61);return ((t^(t>>>14))>>>0)/4294967296;};
}
const shade=(hex:string,f:number)=>{const n=parseInt(hex.slice(1),16);const c=[n>>16,(n>>8)&255,n&255].map(v=>Math.max(0,Math.min(255,Math.round(f<1?v*f:v+(255-v)*(f-1)))));return `#${c.map(v=>v.toString(16).padStart(2,'0')).join('')}`;};

const SKINS=['#f4d6bf','#ecc3a0','#e0ac86','#cf9873','#b97f5a','#9c6644','#7d4f33','#5e3a25'];
const HAIR=['#1f1a17','#2f241d','#4a3426','#6b4a30','#8a5a32','#a3743f','#c9a15f','#7a3d24'];
const EYES=['#3b2618','#5a3a22','#6b5a2f','#3f6c8c','#4f7a5a','#6f7a80'];
const BACKDROPS=[['#5b4a3a','#2a2119'],['#3e4a5a','#1b2129'],['#5a3b36','#26191a'],['#4a5240','#1f231b'],['#6a5c46','#2f281d'],['#38404a','#16191e']];
const SUITS=['#1f2a3d','#2b2d33','#16181d','#3a3128','#4a4d55','#24323a','#3b2a2e'];
const TIES=['#8b2b2b','#2b4a8b','#6b5a2b','#2b6b4a','#5a2b6b','#a5793a','#40464f'];
type Pose='front'|'left'|'right'|'chin'|'crossed';
const POSES:Pose[]=['front','left','right','chin','crossed','left','right'];

export const CharacterPortrait=memo(function CharacterPortrait({name,size=80}:{name:string;size?:number}){
  const uid='p'+useId().replace(/[^a-zA-Z0-9]/g,'');
  const r=random(name||'?');
  const pick=<T,>(list:readonly T[])=>list[Math.floor(r()*list.length)];
  const pose=pick(POSES);
  const turn=pose==='left'?-1:pose==='right'?1:pose==='chin'?(r()<.5?-.6:.6):(r()-.5)*.5;
  const tilt=(r()-.5)*8+(pose==='chin'?turn*4:0);
  const presentation=r()<.5?'a':'b';
  const age=r(); // 0 jeune · 1 âgé
  const skin=pick(SKINS),skinShadow=shade(skin,.72),skinLight=shade(skin,1.12);
  let hair=pick(HAIR);if(age>.72)hair=r()<.5?'#9a9590':'#d8d4cc';else if(age>.55&&r()<.5)hair=shade(hair,1.35);
  const eye=pick(EYES);
  const [bgLight,bgDark]=pick(BACKDROPS);
  const backdrop=pick(['plain','curtain','books','column','window','plain']);
  const outfit=pick(['suit','suit','suit','uniform','open','turtleneck','royal']);
  const suit=outfit==='uniform'?pick(['#4b5232','#3d4a3a','#5a4e34','#2f3a4a']):pick(SUITS);
  const tie=pick(TIES),shirt=pick(['#f1eee6','#e6ecf2','#efe8dc','#dde3ea']);
  const hairStyle=presentation==='a'?pick(['long','bob','bun','long','side','curly']):pick(age>.6?['bald','receding','side','slick','short']:['side','slick','short','curly','receding','buzz']);
  const facial=presentation==='b'?pick(['none','none','mustache','beard','goatee','stubble']):'none';
  const glasses=r()<.28?pick(['round','rect','half']):'none';
  const mouth=pick(['neutral','smile','serious','smile']);
  const brow=presentation==='b'?1.7+r():1.1+r()*.6;
  const lips=presentation==='a'?shade(skin,.68):shade(skin,.8);

  // Géométrie de la tête, décalée selon la rotation.
  const cx=50+turn*2,cy=44,w=17.5+r()*2.5,h=23+r()*2;
  const wl=w*(1+.12*turn),wr=w*(1-.12*turn);
  const fx=cx+turn*4.5; // axe des traits du visage
  const jaw=r()*.25+.55;
  const face=`M${cx-wl} ${cy-3}C${cx-wl} ${cy+h*jaw} ${cx-wl*.45} ${cy+h} ${fx} ${cy+h+1}C${cx+wr*.45} ${cy+h} ${cx+wr} ${cy+h*jaw} ${cx+wr} ${cy-3}C${cx+wr} ${cy-h-2} ${cx-wl} ${cy-h-2} ${cx-wl} ${cy-3}Z`;
  const eyeY=cy-1,eyeGap=7.2,ex1=fx-eyeGap*(1-.15*turn),ex2=fx+eyeGap*(1+.15*turn);
  const eyeW1=3.6*(1+.2*Math.min(0,turn)),eyeW2=3.6*(1-.2*Math.max(0,turn));
  const id=(k:string)=>`${uid}${k}`;

  const shoulders=pose==='crossed'?44:41;
  const bodyTop=79;
  const jacket=`M${50-shoulders} 112C${50-shoulders} ${bodyTop+10} ${42-12} ${bodyTop+1} ${43} ${bodyTop-2}L57 ${bodyTop-2}C${58+12} ${bodyTop+1} ${50+shoulders} ${bodyTop+10} ${50+shoulders} 112Z`;

  const hairFront=()=>{
    const top=cy-h-2,L=cx-wl-1,R=cx+wr+1;
    switch(hairStyle){
      case 'bald':return <path d={`M${L+1} ${cy-2}C${L} ${cy-12} ${L+3} ${cy-14} ${L+4} ${cy-12}M${R-1} ${cy-2}C${R} ${cy-12} ${R-3} ${cy-14} ${R-4} ${cy-12}`} stroke={hair} strokeWidth={3} fill="none" opacity={.8}/>;
      case 'receding':return <path d={`M${L} ${cy-1}C${L-1} ${top+4} ${cx-8} ${top-3} ${fx} ${top-2}C${cx+8} ${top-3} ${R+1} ${top+4} ${R} ${cy-1}L${R-2} ${cy-8}C${R-4} ${top+8} ${fx+5} ${top+4} ${fx} ${top+5}C${fx-5} ${top+4} ${L+4} ${top+8} ${L+2} ${cy-8}Z`} fill={hair}/>;
      case 'buzz':return <path d={`M${L} ${cy-4}C${L-1} ${top} ${R+1} ${top} ${R} ${cy-4}C${R-3} ${top+7} ${L+3} ${top+7} ${L} ${cy-4}Z`} fill={hair} opacity={.85}/>;
      case 'slick':return <path d={`M${L-1} ${cy-1}C${L-3} ${top-4} ${cx} ${top-9} ${R+2} ${top+3}C${R+2} ${cy-8} ${R} ${cy-4} ${R} ${cy-1}C${R-2} ${top+9} ${cx} ${top+4} ${L+2} ${top+9}C${L+1} ${cy-6} ${L} ${cy-3} ${L-1} ${cy-1}Z`} fill={hair}/>;
      case 'curly':return <g fill={hair}>{Array.from({length:13},(_,i)=>{const a=Math.PI*(1.05+i/12*.9);return <circle key={i} cx={cx+Math.cos(a)*(w+1)} cy={cy-4+Math.sin(a)*(h+1)} r={4.6}/>;})}</g>;
      case 'short':return <path d={`M${L} ${cy-2}C${L-2} ${top-3} ${R+2} ${top-3} ${R} ${cy-2}C${R-2} ${top+6} ${fx+2} ${top+3} ${fx-3} ${top+5}C${L+5} ${top+6} ${L+2} ${cy-8} ${L} ${cy-2}Z`} fill={hair}/>;
      case 'side':return <path d={`M${L-1} ${cy+1}C${L-3} ${top-5} ${R+3} ${top-6} ${R+1} ${cy+1}C${R-1} ${top+8} ${fx+4} ${top+6} ${fx-4} ${top+4}C${fx-9} ${top+9} ${L+3} ${top+10} ${L-1} ${cy+1}Z`} fill={hair}/>;
      case 'bun':return <><circle cx={cx+turn*3} cy={top-3} r={7} fill={hair}/><path d={`M${L} ${cy}C${L-2} ${top-4} ${R+2} ${top-4} ${R} ${cy}C${R-3} ${top+7} ${L+3} ${top+7} ${L} ${cy}Z`} fill={hair}/></>;
      case 'bob':return <path d={`M${L-3} ${cy+12}C${L-6} ${top-6} ${R+6} ${top-6} ${R+3} ${cy+12}L${R-2} ${cy+10}C${R-1} ${top+10} ${fx+6} ${top+4} ${fx} ${top+6}C${fx-8} ${top+8} ${L+2} ${top+12} ${L+2} ${cy+10}Z`} fill={hair}/>;
      default:return <path d={`M${L-2} ${cy+6}C${L-4} ${top-6} ${R+4} ${top-6} ${R+2} ${cy+6}L${R-1} ${cy}C${R-2} ${top+10} ${fx+5} ${top+5} ${fx-1} ${top+6}C${fx-7} ${top+8} ${L+3} ${top+11} ${L+1} ${cy}Z`} fill={hair}/>;
    }
  };
  const hairBack=hairStyle==='long'?<path d={`M${cx-wl-4} ${cy-6}C${cx-wl-9} ${cy+20} ${cx-wl-7} ${cy+38} ${cx-wl+2} ${cy+42}L${cx+wr-2} ${cy+42}C${cx+wr+7} ${cy+38} ${cx+wr+9} ${cy+20} ${cx+wr+4} ${cy-6}Z`} fill={shade(hair,.85)}/>:hairStyle==='bob'?<path d={`M${cx-wl-4} ${cy-4}L${cx-wl-4} ${cy+16}L${cx+wr+4} ${cy+16}L${cx+wr+4} ${cy-4}Z`} fill={shade(hair,.85)}/>:null;

  const facialHair=()=>{
    const mY=cy+h*.52;
    const col=shade(hair,.95);
    switch(facial){
      case 'mustache':return <path d={`M${fx-6.5} ${mY+1.5}C${fx-4} ${mY-1.8} ${fx-1} ${mY-1} ${fx} ${mY-.2}C${fx+1} ${mY-1} ${fx+4} ${mY-1.8} ${fx+6.5} ${mY+1.5}C${fx+3} ${mY+.6} ${fx-3} ${mY+.6} ${fx-6.5} ${mY+1.5}Z`} fill={col}/>;
      case 'goatee':return <><path d={`M${fx-5.5} ${mY+1}C${fx-3} ${mY-1.5} ${fx+3} ${mY-1.5} ${fx+5.5} ${mY+1}C${fx+3} ${mY+.4} ${fx-3} ${mY+.4} ${fx-5.5} ${mY+1}Z`} fill={col}/><path d={`M${fx-4} ${cy+h*.78}C${fx-4} ${cy+h+3} ${fx+4} ${cy+h+3} ${fx+4} ${cy+h*.78}C${fx+2} ${cy+h*.86} ${fx-2} ${cy+h*.86} ${fx-4} ${cy+h*.78}Z`} fill={col}/></>;
      case 'beard':return <path d={`M${cx-wl+.5} ${cy+2}C${cx-wl} ${cy+h*.9} ${fx-6} ${cy+h+5} ${fx} ${cy+h+5}C${fx+6} ${cy+h+5} ${cx+wr} ${cy+h*.9} ${cx+wr-.5} ${cy+2}C${cx+wr-3} ${cy+h*.55} ${fx+7} ${mY-2} ${fx} ${mY-1}C${fx-7} ${mY-2} ${cx-wl+3} ${cy+h*.55} ${cx-wl+.5} ${cy+2}Z M${fx-4} ${mY+2.6}C${fx-2} ${mY+4.5} ${fx+2} ${mY+4.5} ${fx+4} ${mY+2.6}C${fx+2} ${mY+2} ${fx-2} ${mY+2} ${fx-4} ${mY+2.6}Z`} fill={col} fillRule="evenodd" opacity={.95}/>;
      case 'stubble':return <path d={`M${cx-wl+1} ${cy+4}C${cx-wl} ${cy+h*.9} ${fx-6} ${cy+h+1} ${fx} ${cy+h+1}C${fx+6} ${cy+h+1} ${cx+wr} ${cy+h*.9} ${cx+wr-1} ${cy+4}C${cx+wr-4} ${cy+h*.55} ${fx+6} ${mY-2} ${fx} ${mY-1}C${fx-6} ${mY-2} ${cx-wl+4} ${cy+h*.55} ${cx-wl+1} ${cy+4}Z`} fill={col} opacity={.22}/>;
      default:return null;
    }
  };

  const mouthY=cy+h*.62;
  const mouthW=5.2+r()*1.2;
  const mouthPath=mouth==='smile'?`M${fx-mouthW} ${mouthY-.6}Q${fx} ${mouthY+3.4} ${fx+mouthW} ${mouthY-.6}`:mouth==='serious'?`M${fx-mouthW} ${mouthY+.6}Q${fx} ${mouthY-.4} ${fx+mouthW} ${mouthY+.6}`:`M${fx-mouthW} ${mouthY}Q${fx} ${mouthY+1.2} ${fx+mouthW} ${mouthY}`;

  const backdropArt=()=>{
    switch(backdrop){
      case 'curtain':{const side=turn>0?-1:1,x=side>0?70:0;return <g opacity={.85}><path d={`M${x} 0H${x+30}V110H${x}Z`} fill={shade(pick(['#6b1f24','#2c3f5c','#4b5a2a','#5a3d1f']),1)}/>{[0,1,2,3].map(i=><path key={i} d={`M${x+4+i*7} 0C${x+1+i*7} 40 ${x+8+i*7} 70 ${x+4+i*7} 110`} stroke="rgba(0,0,0,.35)" strokeWidth={2} fill="none"/>)}</g>;}
      case 'books':return <g opacity={.45}>{[14,40].map(y=><g key={y}><rect x={0} y={y+18} width={100} height={3} fill="#2a1d12"/>{Array.from({length:16},(_,i)=><rect key={i} x={i*6.4} y={y+2+(i*7%5)} width={5} height={16-(i*7%5)} fill={pick(['#6b2b22','#2c4a3a','#3a3f5c','#7a5a2a','#4a2f3a'])}/>)}</g>)}</g>;
      case 'column':{const x=turn>0?8:78;return <g opacity={.5}><rect x={x} y={0} width={14} height={110} fill={shade(bgLight,1.25)}/>{[3,7,11].map(d=><rect key={d} x={x+d} y={0} width={1} height={110} fill="rgba(0,0,0,.18)"/>)}</g>;}
      case 'window':{const x=turn>0?6:66;return <g opacity={.42}><rect x={x} y={8} width={28} height={44} fill="#c9d4d8"/><path d={`M${x+14} 8V52M${x} 30H${x+28}`} stroke={bgDark} strokeWidth={2}/></g>;}
      default:return null;
    }
  };

  const clothes=()=>{
    const neckBase=bodyTop-2;
    if(outfit==='turtleneck')return <><path d={jacket} fill={suit}/><path d={`M43 ${neckBase-6}H57V${neckBase+4}H43Z`} fill={shade(suit,1.15)}/></>;
    if(outfit==='open')return <><path d={jacket} fill={suit}/><path d={`M41 ${neckBase}L50 ${neckBase+20}L59 ${neckBase}Z`} fill={shirt}/><path d={`M44 ${neckBase+1}L50 ${neckBase+14}L56 ${neckBase+1}`} fill={shade(skin,.92)}/><path d={`M40 ${neckBase}L48 ${neckBase+26}L36 ${neckBase+30}ZM60 ${neckBase}L52 ${neckBase+26}L64 ${neckBase+30}Z`} fill={shade(suit,.8)}/></>;
    if(outfit==='uniform')return <><path d={jacket} fill={suit}/><path d={`M43 ${neckBase-3}L50 ${neckBase+8}L57 ${neckBase-3}V${neckBase+3}L50 ${neckBase+12}L43 ${neckBase+3}Z`} fill={shade(suit,.75)}/><rect x={9} y={bodyTop+6} width={17} height={4} rx={1} fill="#c9a24a"/><rect x={74} y={bodyTop+6} width={17} height={4} rx={1} fill="#c9a24a"/>{[0,1,2].map(i=><rect key={i} x={26+i*4} y={bodyTop+17} width={3.4} height={5} fill={['#8b2b2b','#2b4a8b','#c9a24a'][i]}/>)}<circle cx={50} cy={bodyTop+20} r={1.2} fill="#c9a24a"/><circle cx={50} cy={bodyTop+27} r={1.2} fill="#c9a24a"/></>;
    if(outfit==='royal')return <><path d={jacket} fill={suit}/><path d={`M43 ${neckBase-1}L50 ${neckBase+18}L57 ${neckBase-1}Z`} fill={shirt}/><path d={`M30 ${bodyTop+4}L72 112H62L24 ${bodyTop+12}Z`} fill={pick(['#2f5aa0','#a02f3a','#3a7a4a'])} opacity={.92}/><path d={`M66 ${bodyTop+16}l2 4 4 .5-3 3 .8 4-3.8-2-3.8 2 .8-4-3-3 4-.5Z`} fill="#e3c26a"/></>;
    return <><path d={jacket} fill={suit}/><path d={`M42 ${neckBase-1}L50 ${neckBase+22}L58 ${neckBase-1}Z`} fill={shirt}/><path d={`M48.2 ${neckBase+3}L51.8 ${neckBase+3}L53 ${neckBase+24}L50 ${neckBase+28}L47 ${neckBase+24}Z`} fill={tie}/><path d={`M48 ${neckBase+1}L52 ${neckBase+1}L51.6 ${neckBase+4.5}L48.4 ${neckBase+4.5}Z`} fill={shade(tie,.8)}/><path d={`M40 ${neckBase}L47 ${neckBase+26}L35 ${neckBase+30}ZM60 ${neckBase}L53 ${neckBase+26}L65 ${neckBase+30}Z`} fill={shade(suit,.78)}/></>;
  };

  const hands=()=>{
    const sleeve=shade(suit,.9);
    if(pose==='crossed')return <><path d="M14 100C24 93 48 95 70 99L72 108C50 104 28 104 16 110Z" fill={sleeve}/><path d="M86 100C76 93 52 95 30 99L28 108C50 104 72 104 84 110Z" fill={shade(suit,.82)}/><ellipse cx={70} cy={101} rx={5} ry={3.6} fill={skin}/><ellipse cx={30} cy={102} rx={5} ry={3.6} fill={skinShadow}/></>;
    if(pose==='chin'){const s=turn>0?-1:1,hx=fx+s*6;return <><path d={`M${50+s*30} 112C${50+s*26} 100 ${hx+s*8} ${cy+h+12} ${hx+s*3} ${cy+h+6}L${hx-s*3} ${cy+h+9}C${hx+s*2} ${cy+h+18} ${50+s*14} 104 ${50+s*16} 112Z`} fill={sleeve}/><path d={`M${hx-s*4} ${cy+h+6}C${hx-s*5} ${cy+h-1} ${hx+s*1} ${cy+h-3} ${hx+s*4} ${cy+h+1}C${hx+s*5} ${cy+h+6} ${hx} ${cy+h+10} ${hx-s*4} ${cy+h+6}Z`} fill={skin}/><path d={`M${hx-s*2} ${cy+h-1}v4M${hx} ${cy+h-2}v4.5M${hx+s*2} ${cy+h-1.5}v4`} stroke={skinShadow} strokeWidth={.5}/></>;}
    return null;
  };

  const glassesArt=()=>{
    if(glasses==='none')return null;
    const frame=pick(['#1d1d1d','#6b4a2a','#9a8a6a','#3a3a40']);
    const lens=(x:number,wd:number)=>glasses==='round'?<circle cx={x} cy={eyeY} r={wd+1.4} fill="rgba(220,230,240,.08)" stroke={frame} strokeWidth={.8}/>:glasses==='half'?<path d={`M${x-wd-1.6} ${eyeY}H${x+wd+1.6}V${eyeY+1.5}Q${x} ${eyeY+5} ${x-wd-1.6} ${eyeY+1.5}Z`} fill="rgba(220,230,240,.08)" stroke={frame} strokeWidth={.8}/>:<rect x={x-wd-1.8} y={eyeY-3.2} width={(wd+1.8)*2} height={6.2} rx={1.4} fill="rgba(220,230,240,.08)" stroke={frame} strokeWidth={.8}/>;
    return <g>{lens(ex1,eyeW1)}{lens(ex2,eyeW2)}<path d={`M${ex1+eyeW1+1.4} ${eyeY-.5}Q${fx} ${eyeY-2} ${ex2-eyeW2-1.4} ${eyeY-.5}`} stroke={frame} strokeWidth={.8} fill="none"/></g>;
  };

  const eyeArt=(x:number,wd:number,far:boolean)=><g>
    <path d={`M${x-wd} ${eyeY}Q${x} ${eyeY-2.6} ${x+wd} ${eyeY}Q${x} ${eyeY+2} ${x-wd} ${eyeY}Z`} fill="#efe9df"/>
    <circle cx={x+turn*.9} cy={eyeY-.1} r={1.55} fill={eye}/><circle cx={x+turn*.9} cy={eyeY-.1} r={.7} fill="#120d0a"/><circle cx={x+turn*.9-.5} cy={eyeY-.7} r={.35} fill="#fff" opacity={.85}/>
    <path d={`M${x-wd-.3} ${eyeY+.1}Q${x} ${eyeY-3} ${x+wd+.3} ${eyeY-.2}`} stroke={shade(skin,.45)} strokeWidth={.8} fill="none"/>
    {age>.45&&<path d={`M${x-wd*.8} ${eyeY+2.2}Q${x} ${eyeY+3.4} ${x+wd*.8} ${eyeY+2}`} stroke={skinShadow} strokeWidth={.4} fill="none" opacity={.7}/>}
    <path d={`M${x-wd-1} ${eyeY-4.6+(far?.3:0)}Q${x} ${eyeY-6.4} ${x+wd+1.2} ${eyeY-4.4}`} stroke={shade(hair==='#d8d4cc'?'#a09a92':hair,.9)} strokeWidth={brow} strokeLinecap="round" fill="none"/>
  </g>;

  const earX=turn<=0?cx+wr-.5:cx-wl+.5,earSide=turn<=0?1:-1;
  return <svg className="character-portrait" width={size} height={size} viewBox="0 0 100 110" role="img" aria-label={`Portrait de ${name}`}>
    <defs>
      <clipPath id={id('c')}><rect width="100" height="110" rx="14"/></clipPath>
      <radialGradient id={id('bg')} cx={turn>0?'.3':'.7'} cy=".3" r=".9"><stop offset="0" stopColor={bgLight}/><stop offset="1" stopColor={bgDark}/></radialGradient>
      <radialGradient id={id('sk')} cx={turn>0?'.38':'.62'} cy=".35" r=".75"><stop offset="0" stopColor={skinLight}/><stop offset=".6" stopColor={skin}/><stop offset="1" stopColor={skinShadow}/></radialGradient>
      <linearGradient id={id('cl')} x1="0" x2="1" y1="0" y2="1"><stop offset="0" stopColor="#fff" stopOpacity=".16"/><stop offset=".5" stopColor="#000" stopOpacity="0"/><stop offset="1" stopColor="#000" stopOpacity=".35"/></linearGradient>
      <radialGradient id={id('vg')} cx=".5" cy=".45" r=".75"><stop offset=".55" stopColor="#000" stopOpacity="0"/><stop offset="1" stopColor="#000" stopOpacity=".55"/></radialGradient>
      <filter id={id('paint')} x="-5%" y="-5%" width="110%" height="110%"><feTurbulence type="fractalNoise" baseFrequency=".9" numOctaves="2" seed={Math.floor(r()*99)}/><feDisplacementMap in="SourceGraphic" scale="1.3"/></filter>
      <filter id={id('canvas')}><feTurbulence type="fractalNoise" baseFrequency="1.4" numOctaves="3" seed="7"/><feColorMatrix values="0 0 0 0 .5  0 0 0 0 .42  0 0 0 0 .3  0 0 0 .5 0"/></filter>
    </defs>
    <g clipPath={`url(#${id('c')})`}>
      <rect width="100" height="110" fill={`url(#${id('bg')})`}/>
      {backdropArt()}
      <g filter={`url(#${id('paint')})`}>
        {hairBack}
        <path d={`M${fx-6} ${cy+h-6}L${fx-6.5} ${bodyTop+1}Q50 ${bodyTop+6} ${fx+6.5} ${bodyTop+1}L${fx+6} ${cy+h-6}Z`} fill={skinShadow}/>
        {clothes()}
        <path d={jacket} fill={`url(#${id('cl')})`}/>
        <g transform={`rotate(${tilt} 50 ${cy+h+6})`}>
          {turn!==0&&<path d={`M${earX} ${cy-3}c${earSide*3.5} -1.5 ${earSide*4.2} 6 ${earSide*.8} 9`} fill={skin} stroke={skinShadow} strokeWidth={.5}/>}
          <path d={face} fill={`url(#${id('sk')})`}/>
          <path d={`M${turn>0?cx+wr:cx-wl} ${cy-3}C${turn>0?cx+wr-3:cx-wl+3} ${cy+10} ${turn>0?cx+wr-4:cx-wl+4} ${cy+16} ${fx+(turn>0?6:-6)} ${cy+h}`} stroke={skinShadow} strokeWidth={4} opacity={.35} fill="none"/>
          <ellipse cx={fx-9} cy={cy+8} rx={3.6} ry={2.2} fill="#d06a5a" opacity={presentation==='a'?.16:.08}/>
          <ellipse cx={fx+9} cy={cy+8} rx={3.6} ry={2.2} fill="#d06a5a" opacity={presentation==='a'?.16:.08}/>
          {eyeArt(ex1,eyeW1,turn>0)}{eyeArt(ex2,eyeW2,turn<0)}
          <path d={`M${fx+turn*.6} ${eyeY+1}C${fx+turn*2.2} ${cy+7} ${fx+turn*3.5} ${cy+10} ${fx+turn*2.6} ${cy+12.2}`} stroke={skinShadow} strokeWidth={.8} fill="none" opacity={.8}/>
          <path d={`M${fx-2.4} ${cy+12.4}Q${fx} ${cy+13.8} ${fx+2.4} ${cy+12.4}`} stroke={shade(skin,.55)} strokeWidth={.8} fill="none"/>
          <ellipse cx={fx+turn*1.2} cy={cy+10.4} rx={2.4} ry={1.4} fill={skinLight} opacity={.35}/>
          {age>.5&&<path d={`M${fx-5} ${cy+12}Q${fx-7.5} ${cy+16} ${fx-6.5} ${mouthY+1}M${fx+5} ${cy+12}Q${fx+7.5} ${cy+16} ${fx+6.5} ${mouthY+1}`} stroke={skinShadow} strokeWidth={.5} fill="none" opacity={.6}/>}
          {age>.65&&<path d={`M${fx-6} ${cy-h*.62}Q${fx} ${cy-h*.68} ${fx+6} ${cy-h*.62}M${fx-5} ${cy-h*.52}Q${fx} ${cy-h*.57} ${fx+5} ${cy-h*.52}`} stroke={skinShadow} strokeWidth={.4} fill="none" opacity={.55}/>}
          <path d={`${mouthPath}`} stroke={shade(lips,.7)} strokeWidth={1} fill="none" strokeLinecap="round"/>
          <path d={`M${fx-mouthW*.8} ${mouthY+.5}Q${fx} ${mouthY+(mouth==='smile'?3.6:2.4)} ${fx+mouthW*.8} ${mouthY+.5}`} stroke={lips} strokeWidth={1.3} fill="none" opacity={.75}/>
          {facialHair()}
          {hairFront()}
          {glassesArt()}
          {presentation==='a'&&r()<.4&&<circle cx={turn<=0?cx-wl+.5:cx+wr-.5} cy={cy+8} r={1.1} fill="#e3c26a"/>}
        </g>
        {hands()}
      </g>
      <rect width="100" height="110" filter={`url(#${id('canvas')})`} opacity=".35" style={{mixBlendMode:'multiply'}}/>
      <rect width="100" height="110" fill={`url(#${id('vg')})`}/>
      <rect x="2.5" y="2.5" width="95" height="105" rx="12" fill="none" stroke="#c9a24a" strokeOpacity=".55" strokeWidth="1.2"/>
    </g>
  </svg>;
});
