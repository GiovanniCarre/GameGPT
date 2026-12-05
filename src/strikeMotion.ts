import type {FeatureCollection} from 'geojson';
import type {Point,StrikeMission} from './operations';
import {interpolatePosition,longitudeDelta,routeGeometry} from './unitMotion';

const flightMs=850;
const pulseMs=1350;
const launchColor='#ffe096';
type Strike={mission:StrikeMission;origin:Point;started?:number};

export class StrikeMotion {
  private hour=-1;
  private player:string|null=null;
  private strikes=new Map<number,Strike>();

  receive(missions:StrikeMission[],origins:Map<number,Point>,hour:number,player:string|null,now:number){
    const continuous=this.hour>=0&&player===this.player&&hour>=this.hour;
    const next=new Map<number,Strike>();
    for(const mission of missions){
      const pending=mission.status==='pending';
      if(!pending&&mission.status!=='completed')continue;
      const previous=continuous?this.strikes.get(mission.id):undefined;
      let started=previous?.started;
      if(!pending&&continuous&&started===undefined&&(previous?.mission.status==='pending'||mission.execute_hour>this.hour)){
        started=now;
      }
      if(!pending&&hour-mission.execute_hour>=24&&(started===undefined||now-started>=flightMs+pulseMs))continue;
      const origin=mission.origin??previous?.origin??origins.get(mission.group)??mission.position;
      next.set(mission.id,{mission,origin,started});
    }
    this.hour=hour;
    this.player=player;
    this.strikes=next;
  }

  draw(now:number):{features:FeatureCollection['features'];animating:boolean}{
    const features:FeatureCollection['features']=[];
    let animating=false;
    for(const {mission,origin,started} of this.strikes.values()){
      const target=mission.position;
      const age=started===undefined?Infinity:Math.max(0,now-started);
      const hasRoute=Math.abs(longitudeDelta(origin[0],target[0]))>1e-6||Math.abs(origin[1]-target[1])>1e-6;
      const priority=mission.actor===this.player||mission.target_country===this.player?0:3;
      if(mission.status==='pending'){
        if(hasRoute)features.push({type:'Feature',geometry:routeGeometry(origin,target),properties:{kind:'planned'}});
        const remaining=Math.max(0,mission.execute_hour-this.hour);
        features.push({type:'Feature',geometry:{type:'Point',coordinates:target},properties:{kind:'target',color:launchColor,priority:priority+1,label:`Salve ×${mission.quantity} · ${remaining} h`}});
        continue;
      }

      const travelTime=hasRoute?flightMs:0;
      if(age<travelTime){
        animating=true;
        const progress=age/travelTime;
        const position=interpolatePosition(origin,target,progress);
        const tail=interpolatePosition(origin,target,Math.max(0,progress-.35));
        const bearing=Math.atan2(longitudeDelta(origin[0],target[0])*Math.cos(position[1]*Math.PI/180),target[1]-origin[1])*180/Math.PI;
        features.push({type:'Feature',geometry:routeGeometry(tail,position),properties:{kind:'trail'}});
        features.push({type:'Feature',geometry:{type:'Point',coordinates:position},properties:{kind:'flight',bearing,color:launchColor,priority,label:`Missiles ×${mission.quantity}`}});
        continue;
      }

      const pulse=(age-travelTime)/pulseMs;
      const hits=mission.quantity-mission.intercepted;
      const color=hits?'#ffc183':'#a8e5ff';
      if(pulse<1){
        animating=true;
        features.push({type:'Feature',geometry:{type:'Point',coordinates:target},properties:{kind:'pulse',color,radius:7+24*pulse,opacity:1-pulse}});
      }
      if(pulse<1||this.hour-mission.execute_hour<24){
        const label=hits?`${hits} impact${hits>1?'s':''}`:'Salve interceptée';
        const interception=hits&&mission.intercepted?` · ${mission.intercepted} intercepté${mission.intercepted>1?'s':''}`:'';
        features.push({type:'Feature',geometry:{type:'Point',coordinates:target},properties:{kind:'result',color,priority:priority+2,label:label+interception}});
      }
    }
    return {features,animating};
  }
}
