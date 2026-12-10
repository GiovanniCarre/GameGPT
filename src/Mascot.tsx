import {useEffect,useRef,useState} from 'react';
import * as THREE from 'three';
import {RoomEnvironment} from 'three/examples/jsm/environments/RoomEnvironment.js';
import {playSound} from './sound';
import './mascot.css';

/**
 * Gaston, pigeon diplomatique : mascotte 3D de l’écran titre (three.js).
 * Il vit sa vie (marche en hochant la tête, picore, se lisse les plumes, roucoule,
 * lève les yeux vers le menu) et prend la parole dans une bulle. Plus tard, il servira
 * de guide pour le tutoriel : il suffit de lui passer ses propres messages.
 */
type Action='idle'|'walk'|'peck'|'preen'|'look'|'coo'|'hop';
type Motion={action:Action;start:number;duration:number;from:number;to:number};
const durations:Record<Exclude<Action,'idle'|'walk'>,number>={peck:1.7,preen:2.4,look:2.2,coo:1.6,hop:.9};
const STORAGE='gamegpt-mascot';
export const mascotEnabled=()=>{try{return localStorage.getItem(STORAGE)!=='off';}catch{return true;}};
export const setMascotEnabled=(on:boolean)=>{try{localStorage.setItem(STORAGE,on?'on':'off');}catch{/* stockage indisponible */}};

const defaultMessages=[
  'Bonjour ! Moi c’est Gaston, pigeon diplomatique. Je porte les messages… et bientôt vos premières leçons.',
  'Astuce : la barre d’espace met le monde en pause. Même les guerres attendent.',
  'Il paraît que vingt succès mystères se cachent quelque part. Moi je dis rien.',
  'Une alliance vaut mieux que dix sanctions. C’est un vieux proverbe de pigeon.',
  'Un budget à l’équilibre, c’est comme un pigeon sur un fil : rare et admirable.',
  'Vous pouvez me cliquer dessus. Je ne mords pas. Je picore, nuance.',
];

/** Taille du canevas (px CSS) et largeur du terrain où il se promène (unités 3D). */
const W=380,H=250,RANGE=1.25,SPEED=.75;
const clamp=(v:number,a=0,b=1)=>Math.min(b,Math.max(a,v));
const smooth=(v:number)=>{const x=clamp(v);return x*x*(3-2*x);};
/** Fenêtre douce : monte au début, redescend à la fin d’une action. */
const window01=(u:number,edge=.2)=>smooth(u/edge)*smooth((1-u)/edge);

function buildPigeon(){
  // Matériaux standard (pas de sheen ni d’irisation) : bien moins coûteux à calculer.
  const feather=(color:string)=>new THREE.MeshStandardMaterial({color,roughness:.85});
  const mesh=(geometry:THREE.BufferGeometry,material:THREE.Material,p:[number,number,number]=[0,0,0],s:[number,number,number]=[1,1,1],r:[number,number,number]=[0,0,0])=>{
    const m=new THREE.Mesh(geometry,material);m.position.set(...p);m.scale.set(...s);m.rotation.set(...r);return m;
  };
  const ball=(r:number)=>new THREE.SphereGeometry(r,24,16);
  const grey=feather('#97a5b7'),light=feather('#c3ccd7'),wingMat=feather('#7c899c'),dark=feather('#343b46'),tailMat=feather('#5e6b7d');
  const neckMat=new THREE.MeshStandardMaterial({color:'#5f8c8a',roughness:.35,metalness:.35,emissive:'#2a1a3a',emissiveIntensity:.35});
  const legMat=new THREE.MeshStandardMaterial({color:'#d8756a',roughness:.6});
  const beakMat=new THREE.MeshStandardMaterial({color:'#2a2e35',roughness:.45});
  const gold=new THREE.MeshStandardMaterial({color:'#d4af37',metalness:1,roughness:.28});
  const navy=new THREE.MeshStandardMaterial({color:'#1c2c4a',roughness:.5});

  const root=new THREE.Group();
  // Pattes : pivot à la hanche, trois doigts vers l’avant, un vers l’arrière.
  const legs:THREE.Group[]=[];
  for(const side of [1,-1]){
    const leg=new THREE.Group();leg.position.set(.04,.42,side*.11);
    leg.add(mesh(new THREE.CylinderGeometry(.03,.024,.4,8),legMat,[0,-.2,0]));
    const foot=new THREE.Group();foot.position.y=-.4;
    const toe=new THREE.CapsuleGeometry(.02,.11,2,6);
    for(const yaw of [-.45,0,.45])foot.add(mesh(toe,legMat,[.07*Math.cos(yaw),.02,-.07*Math.sin(yaw)],[1,1,1],[0,yaw,-Math.PI/2]));
    foot.add(mesh(toe,legMat,[-.05,.02,0],[1,.6,1],[0,0,Math.PI/2]));
    leg.add(foot);root.add(leg);legs.push(leg);
  }
  // Corps : pivote aux hanches pour se pencher.
  const body=new THREE.Group();body.position.set(.05,.42,0);root.add(body);
  const torso=mesh(ball(.46),grey,[-.05,.36,0],[1.3,.95,.92]);body.add(torso);
  const breast=mesh(ball(.36),light,[.22,.36,0],[1,1.05,.9]);body.add(breast);
  body.add(mesh(ball(.5),tailMat,[-.7,.3,0],[1,.09,.42],[0,0,.22]));
  body.add(mesh(ball(.5),dark,[-1.08,.21,0],[.24,.095,.4],[0,0,.22]));
  // Ailes : pivot en haut, elles s’écartent du corps pour battre.
  const wings:THREE.Group[]=[];
  for(const side of [1,-1]){
    const wing=new THREE.Group();wing.position.set(.1,.62,side*.31);
    wing.add(mesh(ball(.45),wingMat,[-.38,-.12,0],[1.15,.52,.2],[0,0,.12]));
    const bar=new THREE.CapsuleGeometry(.026,.26,2,6);
    wing.add(mesh(bar,dark,[-.46,-.1,side*.082],[1,1,.6],[0,0,Math.PI/2+.12]));
    wing.add(mesh(bar,dark,[-.38,-.2,side*.08],[1,1,.6],[0,0,Math.PI/2+.12]));
    body.add(wing);wings.push(wing);
  }
  // Cou irisé, tête, bec, yeux orange.
  const neck=new THREE.Group();neck.position.set(.3,.6,0);body.add(neck);
  const neckMesh=mesh(ball(.25),neckMat,[0,.08,0],[.95,1.25,.95]);neck.add(neckMesh);
  const head=new THREE.Group();head.position.set(.04,.32,0);neck.add(head);
  head.add(mesh(ball(.21),grey,[.06,.06,0],[1.05,1,.95]));
  head.add(mesh(new THREE.ConeGeometry(.045,.17,12),beakMat,[.33,.04,0],[1,1,1],[0,0,-Math.PI/2]));
  head.add(mesh(ball(.045),new THREE.MeshStandardMaterial({color:'#ece6da',roughness:.7}),[.27,.08,0],[1.3,.7,.9]));
  const eyes:THREE.Group[]=[];
  for(const side of [1,-1]){
    const eye=new THREE.Group();eye.position.set(.17,.11,side*.15);
    eye.add(mesh(ball(.05),new THREE.MeshStandardMaterial({color:'#e8862f',roughness:.25})));
    eye.add(mesh(ball(.03),new THREE.MeshStandardMaterial({color:'#0b0b0d',roughness:.2}),[.012,0,side*.032]));
    eye.add(mesh(ball(.011),new THREE.MeshBasicMaterial({color:'#ffffff'}),[.03,.022,side*.046]));
    head.add(eye);eyes.push(eye);
  }
  // Nœud papillon marine, nœud doré.
  const tie=new THREE.Group();tie.position.set(.54,.6,0);body.add(tie);
  const bow=new THREE.ConeGeometry(.085,.15,3);
  tie.add(mesh(bow,navy,[0,0,.075],[.45,1,1],[-Math.PI/2,0,0]));
  tie.add(mesh(bow,navy,[0,0,-.075],[.45,1,1],[Math.PI/2,0,0]));
  tie.add(mesh(ball(.035),gold));
  return {root,legs,body,torso,breast,wings,neck,neckMesh,head,eyes,tie};
}

function shadowTexture(){
  const canvas=document.createElement('canvas');canvas.width=canvas.height=128;
  const c=canvas.getContext('2d')!;const g=c.createRadialGradient(64,64,0,64,64,64);
  g.addColorStop(0,'rgba(0,0,0,.55)');g.addColorStop(.6,'rgba(0,0,0,.22)');g.addColorStop(1,'rgba(0,0,0,0)');
  c.fillStyle=g;c.fillRect(0,0,128,128);return new THREE.CanvasTexture(canvas);
}

export function Mascot({messages=defaultMessages}:{messages?:string[]}){
  const host=useRef<HTMLDivElement>(null);
  const bubbleRef=useRef<HTMLParagraphElement>(null);
  const motion=useRef<Motion>({action:'idle',start:0,duration:0,from:0,to:0});
  const position=useRef(-.6);
  const hit=useRef<(x:number,y:number)=>boolean>(()=>false);
  const clock=useRef(()=>performance.now()/1000);
  const [bubble,setBubble]=useState<string|null>(null);
  const [hover,setHover]=useState(false);
  const next=useRef(0);
  const bubbleTimer=useRef(0);
  const reduced=typeof matchMedia!=='undefined'&&matchMedia('(prefers-reduced-motion: reduce)').matches;

  const start=(action:Action,duration:number,to=position.current)=>{motion.current={action,start:clock.current(),duration,from:position.current,to};position.current=to;};
  const say=(text:string,ms=6500)=>{setBubble(text);window.clearTimeout(bubbleTimer.current);bubbleTimer.current=window.setTimeout(()=>setBubble(null),ms);};

  // Scène three.js : rendu continu tant que l’écran titre est affiché.
  useEffect(()=>{
    const el=host.current;if(!el)return;
    let renderer:THREE.WebGLRenderer;
    try{renderer=new THREE.WebGLRenderer({antialias:true,alpha:true,powerPreference:'low-power'});}catch{return;}
    renderer.setPixelRatio(Math.min(devicePixelRatio,1.5));renderer.setSize(W,H);
    renderer.outputColorSpace=THREE.SRGBColorSpace;renderer.toneMapping=THREE.ACESFilmicToneMapping;renderer.toneMappingExposure=1.05;
    el.prepend(renderer.domElement);
    const scene=new THREE.Scene();
    const pmrem=new THREE.PMREMGenerator(renderer);
    const environment=pmrem.fromScene(new RoomEnvironment(),.04).texture;
    scene.environment=environment;scene.environmentIntensity=.35;
    const camera=new THREE.PerspectiveCamera(28,W/H,.1,40);camera.position.set(0,1.35,5.4);camera.lookAt(0,.62,0);
    scene.add(new THREE.HemisphereLight('#c4d6ff','#20160c',1.1));
    const sun=new THREE.DirectionalLight('#ffd49a',2.8);sun.position.set(4,3.5,2.5);scene.add(sun);
    const rim=new THREE.DirectionalLight('#86a9ff',1.6);rim.position.set(-3,2.5,-3);scene.add(rim);

    const pigeon=buildPigeon();pigeon.root.scale.setScalar(.8);scene.add(pigeon.root);
    const shadowMap=shadowTexture();
    const shadow=new THREE.Mesh(new THREE.PlaneGeometry(1.5,.75),new THREE.MeshBasicMaterial({map:shadowMap,transparent:true,depthWrite:false}));
    shadow.rotation.x=-Math.PI/2;shadow.position.y=.005;scene.add(shadow);
    const crumbMat=new THREE.MeshStandardMaterial({color:'#e8d9a8',roughness:.9});
    const crumbs=[0,1,2,3].map(()=>{const m=new THREE.Mesh(new THREE.SphereGeometry(.022,6,4),crumbMat);m.visible=false;scene.add(m);return m;});

    const ray=new THREE.Raycaster(),pointer=new THREE.Vector2();
    hit.current=(x,y)=>{const box=renderer.domElement.getBoundingClientRect();pointer.set((x-box.left)/box.width*2-1,-(y-box.top)/box.height*2+1);ray.setFromCamera(pointer,camera);return ray.intersectObject(pigeon.root,true).length>0;};

    let facing=-.6,lookYaw=0,lookTarget=0,nextGlance=0,frame=0,crumbsUntil=0,last=0;
    const head=new THREE.Vector3();
    const draw=()=>{
      frame=requestAnimationFrame(draw);
      // 30 images par seconde suffisent pour un petit personnage.
      const now=performance.now();if(now-last<32)return;last=now;
      const t=clock.current(),m=motion.current,u=m.duration?clamp((t-m.start)/m.duration):1;
      const action=u>=1&&m.action!=='idle'?'idle':m.action;
      const p=pigeon;
      // Pose de repos, recalculée à chaque image.
      p.root.position.set(action==='walk'?THREE.MathUtils.lerp(m.from,m.to,u):position.current,0,0);
      p.root.scale.set(.8,.8,.8);
      p.body.position.y=.42;p.body.rotation.set(0,0,0);
      p.neck.position.x=.3;p.neck.rotation.set(0,0,0);p.neck.scale.setScalar(1);
      p.head.rotation.set(0,0,0);p.breast.scale.set(1,1.05,.9);
      p.legs.forEach(l=>l.rotation.set(0,0,0));
      p.wings.forEach(w=>w.rotation.set(0,0,0));
      const breathe=reduced?0:Math.sin(t*2.2)*.016;
      p.torso.scale.set(1.3,.95*(1+breathe),.92*(1+breathe*.5));
      const blink=!reduced&&t%4.3<.11;p.eyes.forEach(e=>e.scale.y=blink?.12:1);
      // Petits coups d’œil à droite et à gauche entre deux actions.
      if(t>nextGlance){lookTarget=(Math.random()-.5)*1.1;nextGlance=t+1.4+Math.random()*2.6;}
      lookYaw+=(lookTarget-lookYaw)*.22;
      let targetFacing=facing;
      if(action==='idle'&&!reduced){p.head.rotation.y=lookYaw*.6;p.head.rotation.z=Math.sin(t*.7)*.06;}
      if(action==='walk'){
        targetFacing=m.to<m.from?Math.PI+.6:-.6;
        const phase=t*Math.PI*2*3.2;
        p.legs[0].rotation.z=Math.sin(phase)*.55;p.legs[1].rotation.z=-Math.sin(phase)*.55;
        p.body.position.y=.42+Math.abs(Math.sin(phase))*.025;p.body.rotation.x=Math.sin(phase)*.05;
        const step=(t*3.2)%1;p.neck.position.x=.3+(step<.3?-.05+.13*step/.3:.08-.13*(step-.3)/.7);
      }
      if(action==='peck'){
        const w=window01(u,.18),dip=Math.abs(Math.sin(u*Math.PI*2));
        p.body.rotation.z=-.5*w;p.neck.rotation.z=-.55*w*dip;p.neck.position.x=.3+.06*w*dip;
        if(u<.1)crumbsUntil=t+2.2;
      }
      if(action==='preen'){
        const w=window01(u,.22);
        p.neck.rotation.y=1.9*w;p.neck.rotation.z=-.45*w;p.head.rotation.x=Math.sin(t*20)*.12*w;
        p.wings.forEach((wing,i)=>wing.rotation.x=(i?1:-1)*Math.abs(Math.sin(t*14))*.16*w);
      }
      if(action==='look'){const w=window01(u,.25);p.head.rotation.y=(Math.cos(facing)>0?-.9:.9)*w;p.head.rotation.z=.4*w;p.neck.rotation.z=.12*w;}
      if(action==='coo'){
        const pulse=Math.max(0,Math.sin(u*Math.PI*4))*window01(u,.1);
        p.neck.scale.setScalar(1+.16*pulse);p.breast.scale.set(1+.1*pulse,1.05+.1*pulse,.9+.08*pulse);
        p.head.rotation.z=.22*pulse;p.body.rotation.z=.06*pulse;
      }
      if(action==='hop'){
        const crouch=u<.18?Math.sin(u/.18*Math.PI):u>.8?Math.sin((u-.8)/.2*Math.PI):0;
        const air=clamp((u-.15)/.67);const lift=Math.sin(air*Math.PI);
        p.root.position.y=.55*lift;p.root.scale.set(.8*(1+.08*crouch),.8*(1-.14*crouch),.8*(1+.08*crouch));
        p.wings.forEach((wing,i)=>wing.rotation.x=(i?1:-1)*lift*(.35+.9*Math.abs(Math.sin(t*28))));
        p.legs.forEach(l=>l.rotation.z=-.5*lift);p.head.rotation.z=.15*lift;
      }
      facing+=(targetFacing-facing)*.26;p.root.rotation.y=facing;
      // Ombre au sol, qui rétrécit quand il saute ; miettes devant le bec.
      shadow.position.x=p.root.position.x+Math.cos(facing)*.1;
      const s=1-p.root.position.y*.9;shadow.scale.set(s,s,1);(shadow.material as THREE.MeshBasicMaterial).opacity=.35+.65*s;
      crumbs.forEach((c,i)=>{
        c.visible=t<crumbsUntil;
        if(action==='peck'&&u<.1){const d=.62+i*.06,side=(i%2?1:-1)*(.04+i*.02);c.position.set(p.root.position.x+Math.cos(facing)*d*.8+Math.sin(facing)*side,.015,-Math.sin(facing)*d*.8+Math.cos(facing)*side);}
      });
      renderer.render(scene,camera);
      // La bulle suit la tête.
      if(bubbleRef.current){p.head.getWorldPosition(head).project(camera);bubbleRef.current.style.left=`${(head.x+1)/2*W-24}px`;bubbleRef.current.style.bottom=`${(head.y+1)/2*H+26}px`;}
    };
    draw();
    return()=>{
      cancelAnimationFrame(frame);hit.current=()=>false;
      scene.traverse(o=>{if(o instanceof THREE.Mesh){o.geometry.dispose();(Array.isArray(o.material)?o.material:[o.material]).forEach(x=>x.dispose());}});
      shadowMap.dispose();environment.dispose();pmrem.dispose();renderer.dispose();renderer.domElement.remove();
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  },[reduced]);

  // Bulle : salut après l’entrée, puis une astuce de temps en temps.
  useEffect(()=>{
    const hello=window.setTimeout(()=>{say(messages[0]);next.current=1;},2600);
    const tips=window.setInterval(()=>{say(messages[next.current%messages.length]);next.current++;},24000);
    return()=>{window.clearTimeout(hello);window.clearInterval(tips);window.clearTimeout(bubbleTimer.current);};
    // eslint-disable-next-line react-hooks/exhaustive-deps
  },[messages]);

  // Petite vie autonome : une action au hasard toutes les quelques secondes.
  useEffect(()=>{
    if(reduced)return;
    let timer=0;
    const plan=(delay:number)=>{timer=window.setTimeout(run,delay);};
    const run=()=>{
      const m=motion.current;
      if(m.action!=='idle'&&clock.current()-m.start<m.duration){plan(700);return;}
      const roll=Math.random();
      if(roll<.36){
        const target=(Math.random()*2-1)*RANGE,distance=Math.abs(target-position.current);
        if(distance<.3)start('peck',durations.peck);else start('walk',distance/SPEED,target);
      }else{
        const pick:Exclude<Action,'idle'|'walk'|'hop'>=roll<.56?'peck':roll<.72?'preen':roll<.86?'look':'coo';
        start(pick,durations[pick]);
        if(pick==='coo')setBubble(current=>{if(current)return current;window.clearTimeout(bubbleTimer.current);bubbleTimer.current=window.setTimeout(()=>setBubble(null),1800);return 'Rrrou… rrrou.';});
      }
      plan(2600+Math.random()*3200);
    };
    plan(2400);
    return()=>window.clearTimeout(timer);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  },[reduced]);

  const poke=()=>{
    if(motion.current.action==='walk'&&clock.current()-motion.current.start<motion.current.duration){
      const m=motion.current;position.current=THREE.MathUtils.lerp(m.from,m.to,clamp((clock.current()-m.start)/m.duration));
    }
    start('hop',durations.hop);playSound('notify',.25);
    say(messages[next.current%messages.length]);next.current++;
  };

  return <div className={`mascot${hover?' hover':''}`} ref={host}
    onPointerMove={e=>setHover(hit.current(e.clientX,e.clientY))} onPointerLeave={()=>setHover(false)}
    onClick={e=>{if(hit.current(e.clientX,e.clientY))poke();}}>
    {bubble&&<p className="mascot-bubble" role="status" key={bubble} ref={bubbleRef}>{bubble}</p>}
    <button className="mascot-key" onClick={e=>{e.stopPropagation();poke();}} aria-label="Gaston, pigeon diplomatique : une astuce"/>
  </div>;
}
