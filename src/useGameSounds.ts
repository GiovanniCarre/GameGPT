import {useEffect,useRef} from 'react';
import type {GameSnapshot} from './useGame';
import {playSound,setMusicActive,setMusicMood,type SoundName} from './sound';

type Seen={engine:string;country:string;inbox:number;campaigns:Map<number,boolean>;missions:Map<number,string>;battles:Set<number>;cities:Map<number,string>;revolts:Set<number>;produced:number};

// Le sujet d’une notification du moteur dit quel bruitage lui correspond.
function notificationSound(topic:string,severity:string):SoundName|null{
  if(topic.startsWith('operation-war-'))return 'war';
  if(topic.startsWith('peace-result-'))return 'peace';
  if(topic.startsWith('military-strike-result-'))return 'explosion';
  if(topic.startsWith('military-strike-'))return 'bombardment';
  if(topic.startsWith('social-strike-')||topic.startsWith('regional-revolt-'))return 'unrest';
  if(topic.startsWith('factory-ready-')||topic.startsWith('military-delivery-')||topic.startsWith('arms-sale-'))return 'production';
  if(topic.startsWith('world-war-'))return null; // traité à part : guerre ou paix à l’étranger
  return severity==='urgent'?'alert':'notify';
}

/** Compare deux états successifs du jeu et joue les bruitages des événements nouveaux. */
export function useGameSounds(game:GameSnapshot|null){
  const seen=useRef<Seen|null>(null);
  const lastAmbient=useRef(0);
  useEffect(()=>{
    const nation=game?.nation,player=game?.country?.code;
    setMusicActive(!!game?.has_game&&!!player);
    if(!game?.has_game||!nation||!player){seen.current=null;return;}
    setMusicMood((nation.operations?.campaigns||[]).some(c=>c.active&&(c.a===player||c.b===player))?'war':'peace');
    const o=nation.operations,inbox=nation.presidency?.inbox||[];
    const involves=(a:string,b:string)=>a===player||b===player;
    const next:Seen={
      engine:game.engine_id,country:player,
      inbox:inbox.reduce((max,m)=>Math.max(max,m.id),0),
      campaigns:new Map((o?.campaigns||[]).map(c=>[c.id,c.active])),
      missions:new Map((o?.missions||[]).map(m=>[m.id,m.status])),
      battles:new Set((o?.battles||[]).map(b=>b.id)),
      cities:new Map((o?.cities||[]).map(c=>[c.id,c.controlled_by||c.country])),
      revolts:new Set((nation.counterpowers?.revolts||[]).filter(r=>r.status==='active').map(r=>r.id)),
      produced:(o?.factories||[]).filter(f=>f.country===player).reduce((sum,f)=>sum+f.produced,0),
    };
    const prev=seen.current;seen.current=next;
    // Premier état ou partie rechargée : on mémorise sans rien jouer.
    if(!prev||prev.engine!==next.engine||prev.country!==next.country)return;

    // Fin d’une guerre du joueur : triomphe, défaite ou simple paix selon l’issue.
    for(const c of o?.campaigns||[]){
      if(!involves(c.a,c.b))continue;
      const before=prev.campaigns.get(c.id);
      if(before===undefined&&c.active)playSound('war');
      else if(before&&!c.active){
        const enemy=c.a===player?c.b:c.a,score=c.a===player?c.score:-c.score;
        playSound(c.capitulated===player?'defeat':c.capitulated===enemy?'triumph':score>15?'triumph':score<-15?'defeat':'peace');
      }
    }
    // Frappes : départ de nos missiles, arrivée de missiles ennemis, impacts.
    for(const m of o?.missions||[]){
      if(!involves(m.actor,m.target_country))continue;
      const before=prev.missions.get(m.id);
      if(before===undefined&&m.status==='pending')playSound(m.actor===player?'launch':'bombardment',m.actor===player?.7:1);
      else if(before==='pending'&&m.status==='completed')playSound('explosion',m.target_country===player?1:.7);
    }
    // Nouveaux assauts et provinces qui changent de mains.
    for(const b of o?.battles||[])if(!prev.battles.has(b.id)&&involves(b.attacker,b.defender))playSound('gunfire');
    for(const c of o?.cities||[]){
      const before=prev.cities.get(c.id),now=c.controlled_by||c.country;
      if(before&&before!==now&&(now===player||before===player))playSound(now===player?'triumph':'explosion',now===player?.5:1);
    }
    for(const r of nation.counterpowers?.revolts||[])if(r.status==='active'&&!prev.revolts.has(r.id))playSound('unrest');
    if(next.produced>prev.produced+.5)playSound('production',.6);
    // Notifications reçues depuis le dernier état.
    for(const m of inbox.filter(m=>m.id>prev.inbox).slice(-3)){
      if(m.topic.startsWith('world-war-')){
        const decision=nation.world?.decisions.find(d=>d.id===Number(m.topic.slice(10)));
        if(decision?.kind==='war')playSound('war',.5);else if(decision?.kind==='peace')playSound('peace',.5);
        continue;
      }
      const sound=notificationSound(m.topic,m.severity);if(sound)playSound(sound,sound==='notify'?.8:1);
    }
    // Ambiance de front : tirs lointains tant qu’un de nos assauts est en cours et que le temps s’écoule.
    const fighting=(o?.battles||[]).some(b=>b.status==='active'&&involves(b.attacker,b.defender));
    if(fighting&&game.running&&performance.now()-lastAmbient.current>9000+Math.random()*8000){
      lastAmbient.current=performance.now();
      playSound(Math.random()<.75?'gunfire':'explosion',.3);
    }
  },[game]);
}
