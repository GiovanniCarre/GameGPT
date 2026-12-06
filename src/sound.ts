// Bruitages synthétisés à la volée (Web Audio) : aucun fichier audio à charger ni à licencier.
export type SoundName='explosion'|'gunfire'|'bombardment'|'launch'|'war'|'peace'|'triumph'|'defeat'|'unrest'|'production'|'notify'|'alert';

const STORAGE='gamegpt-sound';
type Settings={muted:boolean;volume:number};
const read=():Settings=>{try{const v=JSON.parse(localStorage.getItem(STORAGE)||'{}');return {muted:!!v.muted,volume:typeof v.volume==='number'?Math.max(0,Math.min(1,v.volume)):.6};}catch{return {muted:false,volume:.6};}};
let settings=read();
const listeners=new Set<()=>void>();
export const soundSettings=()=>settings;
export function setSoundSettings(next:Partial<Settings>){
  settings={...settings,...next};
  try{localStorage.setItem(STORAGE,JSON.stringify(settings));}catch{/* stockage indisponible */}
  if(master&&ctx)master.gain.setTargetAtTime(settings.muted?0:settings.volume,ctx.currentTime,.05);
  listeners.forEach(l=>l());
}
export const onSoundSettings=(listener:()=>void)=>{listeners.add(listener);return()=>{listeners.delete(listener);};};

let ctx:AudioContext|null=null,master:GainNode|null=null,noiseBuffer:AudioBuffer|null=null;
function audio(){
  if(ctx)return ctx;
  const Ctor=window.AudioContext||(window as unknown as {webkitAudioContext?:typeof AudioContext}).webkitAudioContext;
  if(!Ctor)return null;
  ctx=new Ctor();
  const compressor=ctx.createDynamicsCompressor();compressor.threshold.value=-14;compressor.ratio.value=6;compressor.connect(ctx.destination);
  master=ctx.createGain();master.gain.value=settings.muted?0:settings.volume;master.connect(compressor);
  noiseBuffer=ctx.createBuffer(1,ctx.sampleRate*2,ctx.sampleRate);
  const data=noiseBuffer.getChannelData(0);for(let i=0;i<data.length;i++)data[i]=Math.random()*2-1;
  return ctx;
}
// Les navigateurs n’autorisent le son qu’après un geste de l’utilisateur.
if(typeof window!=='undefined'){const unlock=()=>{audio()?.resume();};window.addEventListener('pointerdown',unlock,{passive:true});window.addEventListener('keydown',unlock);}

function envelope(c:AudioContext,t:number,peak:number,attack:number,decay:number,out:AudioNode){
  const g=c.createGain();g.gain.setValueAtTime(0.0001,t);g.gain.exponentialRampToValueAtTime(Math.max(.0002,peak),t+attack);g.gain.exponentialRampToValueAtTime(.0001,t+attack+decay);g.connect(out);return g;
}
function noise(c:AudioContext,out:AudioNode,t:number,o:{dur:number;gain:number;type?:BiquadFilterType;from:number;to?:number;q?:number;attack?:number}){
  const src=c.createBufferSource();src.buffer=noiseBuffer;src.loop=true;
  const f=c.createBiquadFilter();f.type=o.type||'lowpass';f.Q.value=o.q??.8;f.frequency.setValueAtTime(o.from,t);if(o.to)f.frequency.exponentialRampToValueAtTime(o.to,t+o.dur);
  src.connect(f);f.connect(envelope(c,t,o.gain,o.attack??.005,o.dur,out));
  src.start(t,Math.random());src.stop(t+o.dur+(o.attack??.005)+.05);
}
function tone(c:AudioContext,out:AudioNode,t:number,o:{freq:number;to?:number;dur:number;gain:number;type?:OscillatorType;attack?:number;cutoff?:number}){
  const osc=c.createOscillator();osc.type=o.type||'sine';osc.frequency.setValueAtTime(o.freq,t);if(o.to)osc.frequency.exponentialRampToValueAtTime(o.to,t+o.dur);
  let node:AudioNode=osc;
  if(o.cutoff){const f=c.createBiquadFilter();f.type='lowpass';f.frequency.value=o.cutoff;osc.connect(f);node=f;}
  node.connect(envelope(c,t,o.gain,o.attack??.01,o.dur,out));
  osc.start(t);osc.stop(t+o.dur+(o.attack??.01)+.05);
}
const boom=(c:AudioContext,out:AudioNode,t:number,size=1)=>{
  tone(c,out,t,{freq:95,to:32,dur:.7*size,gain:.9*size});
  noise(c,out,t,{dur:1.3*size,gain:.85*size,from:1400,to:120});
  noise(c,out,t+.02,{dur:.25,gain:.25*size,type:'bandpass',from:2600,q:.6});
};
const drum=(c:AudioContext,out:AudioNode,t:number,gain=.8)=>{tone(c,out,t,{freq:80,to:42,dur:.45,gain});noise(c,out,t,{dur:.18,gain:gain*.4,from:400,to:120});};
const chord=(c:AudioContext,out:AudioNode,t:number,freqs:number[],dur:number,gain:number,type:OscillatorType='triangle',cutoff?:number,attack=.04)=>freqs.forEach(freq=>tone(c,out,t,{freq,dur,gain:gain/freqs.length,type,cutoff,attack}));

const recipes:Record<SoundName,(c:AudioContext,out:AudioNode,t:number)=>void>={
  explosion:(c,out,t)=>{boom(c,out,t);boom(c,out,t+.18+Math.random()*.2,.45);},
  gunfire:(c,out,t)=>{let at=t;const shots=5+Math.floor(Math.random()*6);for(let i=0;i<shots;i++){noise(c,out,at,{dur:.07,gain:.55,type:'bandpass',from:1100+Math.random()*900,q:.7,attack:.002});tone(c,out,at,{freq:160,to:60,dur:.06,gain:.3});at+=.06+Math.random()*.13;}},
  bombardment:(c,out,t)=>{tone(c,out,t,{freq:1500,to:380,dur:1.15,gain:.13,attack:.2});boom(c,out,t+1.2,1);boom(c,out,t+1.55,.6);boom(c,out,t+1.9,.4);},
  launch:(c,out,t)=>{noise(c,out,t,{dur:1.4,gain:.45,type:'bandpass',from:260,to:1500,q:1.2,attack:.12});tone(c,out,t,{freq:55,to:90,dur:1.2,gain:.35,attack:.1});},
  war:(c,out,t)=>{[0,.32,.64,1.1].forEach(d=>drum(c,out,t+d));chord(c,out,t+1.1,[146.8,174.6,220,293.7],1.9,.5,'sawtooth',1100,.25);},
  peace:(c,out,t)=>{[523.3,659.3,784,1046.5].forEach((freq,i)=>tone(c,out,t+i*.16,{freq,dur:2.2,gain:.22,type:'sine',attack:.02}));chord(c,out,t+.6,[261.6,329.6,392],2.4,.25,'triangle',1800,.4);},
  triumph:(c,out,t)=>{drum(c,out,t,.6);[392,523.3,659.3,784].forEach((freq,i)=>tone(c,out,t+i*.14,{freq,dur:.22,gain:.3,type:'square',cutoff:2200}));drum(c,out,t+.62,.8);chord(c,out,t+.62,[523.3,659.3,784,1046.5],1.7,.55,'square',2400,.03);},
  defeat:(c,out,t)=>{[440,349.2,293.7].forEach((freq,i)=>tone(c,out,t+i*.45,{freq,dur:.5,gain:.28,type:'sawtooth',cutoff:900,attack:.06}));chord(c,out,t+1.35,[146.8,174.6,220],2.6,.45,'sawtooth',600,.3);drum(c,out,t+1.35,.5);},
  unrest:(c,out,t)=>{
    for(let i=0;i<3;i++){const src=c.createBufferSource();src.buffer=noiseBuffer;src.loop=true;const f=c.createBiquadFilter();f.type='bandpass';f.frequency.value=380+i*260;f.Q.value=1.4;const g=envelope(c,t,.32,.5,2.4,out);const lfo=c.createOscillator();const depth=c.createGain();lfo.frequency.value=2.5+i*1.7;depth.gain.value=.12;lfo.connect(depth);depth.connect(g.gain);src.connect(f);f.connect(g);src.start(t,Math.random());src.stop(t+3.1);lfo.start(t);lfo.stop(t+3.1);}
    [.5,1.3,2].forEach(d=>tone(c,out,t+d,{freq:260+Math.random()*120,to:200,dur:.35,gain:.07,type:'sawtooth',cutoff:1200,attack:.05}));
  },
  production:(c,out,t)=>{[0,.24,.48].forEach(d=>{[420,1130,1870,2650].forEach((freq,i)=>tone(c,out,t+d,{freq,dur:.3/(i+1),gain:.18/(i+1),attack:.002}));noise(c,out,t+d,{dur:.05,gain:.2,type:'highpass',from:3000,attack:.001});});noise(c,out,t+.75,{dur:.5,gain:.12,type:'bandpass',from:700,to:300,q:2});},
  notify:(c,out,t)=>{tone(c,out,t,{freq:880,dur:.25,gain:.15});tone(c,out,t+.12,{freq:1318.5,dur:.4,gain:.13});},
  alert:(c,out,t)=>{[0,.22].forEach(d=>tone(c,out,t+d,{freq:660,dur:.14,gain:.18,type:'square',cutoff:1500}));},
};
// Temps minimal entre deux occurrences du même bruitage (ms), pour ne jamais saturer.
const cooldown:Record<SoundName,number>={explosion:1200,gunfire:2500,bombardment:2500,launch:2000,war:5000,peace:5000,triumph:5000,defeat:5000,unrest:5000,production:15000,notify:1500,alert:2500};
const last=new Map<SoundName,number>();
let recent:number[]=[];

export function playSound(name:SoundName,volume=1){
  if(settings.muted||settings.volume<=0)return;
  const c=audio();if(!c||!master||c.state!=='running')return;
  const now=performance.now();
  if(now-(last.get(name)??-Infinity)<cooldown[name])return;
  recent=recent.filter(at=>now-at<1000);if(recent.length>=3)return;
  last.set(name,now);recent.push(now);
  const out=c.createGain();out.gain.value=volume;out.connect(master);
  recipes[name](c,out,c.currentTime+.02);
  setTimeout(()=>out.disconnect(),6000);
}
