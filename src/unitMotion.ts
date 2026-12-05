import type {Force,Point} from './operations';

type Travel={to:Point;path:Point[];started:number;duration:number};
export const longitudeDelta=(a:number,b:number)=>(b-a+540)%360-180;
export const interpolatePosition=(a:Point,b:Point,f:number):Point=>[
  (a[0]+longitudeDelta(a[0],b[0])*f+540)%360-180,
  a[1]+(b[1]-a[1])*f,
];
export function routeGeometry(a:Point,b:Point):import('geojson').LineString|import('geojson').MultiLineString{
  if(Math.abs(b[0]-a[0])<=180)return {type:'LineString',coordinates:[a,b]};
  const delta=longitudeDelta(a[0],b[0]),edge=delta>0?180:-180;
  if(!delta)return {type:'LineString',coordinates:[a,[a[0],b[1]]]};
  const latitude=a[1]+(b[1]-a[1])*(edge-a[0])/delta;
  return {type:'MultiLineString',coordinates:[[a,[edge,latitude]],[[-edge,latitude],b]]};
}
const samePoint=(a:Point,b:Point)=>a[0]===b[0]&&a[1]===b[1];

// Animate only movement received from the engine; never predict an attack or capture.
export class UnitMotion {
  private trips=new Map<number,Travel>();
  private hour=-1;
  private received=0;
  private player:string|null=null;
  private cadence=500;
  receive(groups:Force[],hour:number,player:string|null,now:number,animate:boolean){
    if(player!==this.player||hour<this.hour){this.trips.clear();this.received=0;this.hour=-1;this.cadence=500;}
    if(hour!==this.hour&&this.received)this.cadence=this.cadence*.35+Math.max(100,Math.min(2000,now-this.received))*.65;
    const duration=animate&&this.received?Math.max(120,Math.min(1100,this.cadence*.9)):0;
    const live=new Set(groups.filter(g=>g.status!=='destroyed').map(g=>g.id));
    for(const id of this.trips.keys())if(!live.has(id))this.trips.delete(id);
    for(const g of groups){
      if(!live.has(g.id))continue;
      const previous=this.trips.get(g.id);
      if(!previous||!animate){
        this.trips.set(g.id,{to:g.position,path:[g.position],started:now,duration:0});
        continue;
      }
      const history=(g.movement_history||[]).filter(p=>p.hour>this.hour);
      if(!history.length&&samePoint(previous.to,g.position))continue;
      const path=[this.point(g.id,now)];
      for(const point of [...history.map(p=>p.position),g.position]){
        if(!samePoint(path[path.length-1],point))path.push(point);
      }
      this.trips.set(g.id,{to:g.position,path,started:now,duration:path.length>1?duration:0});
    }
    if(hour!==this.hour){this.received=now;this.hour=hour;}
    this.player=player;
  }
  point(id:number,now:number):Point{
    const trip=this.trips.get(id);if(!trip)return [0,0];
    if(!trip.duration||now>=trip.started+trip.duration)return trip.to;
    const fraction=Math.max(0,(now-trip.started)/trip.duration);
    const step=fraction*(trip.path.length-1),index=Math.min(trip.path.length-2,Math.floor(step));
    return interpolatePosition(trip.path[index],trip.path[index+1],step-index);
  }
  moving(id:number,now:number){const trip=this.trips.get(id);return !!trip&&now<trip.started+trip.duration;}
}
