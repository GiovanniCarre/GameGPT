import type {GameSnapshot} from './useGame';
import {branches,type ArmySnapshot,type Campaign,type WarBriefing,type WarData} from './operations';
import {countryFlag} from './countryFlag';
import {decimal,hourDate} from './economy';
import './war-report.css';

const emptyData=():WarData=>({baseline_a:null,baseline_b:null,equipment_lost_a:[],equipment_lost_b:[],missiles_fired_a:0,missiles_fired_b:0,interceptors_used_a:0,interceptors_used_b:0});
export function liveWarBriefing(game:GameSnapshot,c:Campaign):WarBriefing{
  const o=game.nation!.operations!;
  const snapshot=(code:string):ArmySnapshot=>{
    const groups=o.groups.filter(g=>g.country===code&&g.status!=='destroyed'),stock=o.arsenals.find(a=>a.country===code);
    return {hour:game.elapsed_hours,personnel:groups.reduce((s,g)=>s+g.personnel,0),equipment:Object.keys(branches).map(branch=>({branch,quantity:groups.filter(g=>g.branch===branch).reduce((s,g)=>s+g.equipment,0)})),missiles:stock?.missiles??0,interceptors:stock?.interceptors??0,bases:o.bases.filter(b=>b.country===code&&b.health>0&&b.ready_hour<=game.elapsed_hours).length};
  };
  return {campaign:c.id,a:c.a,b:c.b,from_hour:c.started_hour,to_hour:c.ended_hour??game.elapsed_hours,period_losses_a:0,period_losses_b:0,period_civilians:0,losses_a:c.losses_a,losses_b:c.losses_b,civilians:c.civilians,score:c.score,occupied:c.occupied.length,cities_a:!c.active&&c.war_data?.final_a?(c.war_data.final_cities_a??0):o.cities.filter(v=>v.country===c.b&&(v.controlled_by||v.country)===c.a).length,cities_b:!c.active&&c.war_data?.final_b?(c.war_data.final_cities_b??0):o.cities.filter(v=>v.country===c.a&&(v.controlled_by||v.country)===c.b).length,battles:!c.active?0:(o.battles||[]).filter(b=>b.campaign===c.id&&b.status==='active').length,current_a:(!c.active?c.war_data?.final_a:null)??snapshot(c.a),current_b:(!c.active?c.war_data?.final_b:null)??snapshot(c.b),war_data:c.war_data??emptyData(),suspended:!c.active};
}

const whole=(n:number)=>decimal(n,0);
const day=(hour:number)=>hourDate(hour).split(' à')[0];
type Row={label:string;values:[string,string];sub?:[string,string];better?:'high'|'low';raw:[number,number]};

/** Rapport de guerre resserré : qui gagne, à quel prix ; le détail matériel seulement sur demande. */
export function WarReport({game,briefing:b,live=false,kind="period"}:{game:GameSnapshot;briefing:WarBriefing;live?:boolean;kind?:"period"|"final"|"negotiation"}){
  const player=game.country?.code;
  const name=(code:string)=>player===code?game.country!.name:game.nation?.relations.find(r=>r.code===code)?.name||code;
  const data=b.war_data??emptyData(),campaign=game.nation?.operations?.campaigns.find(c=>c.id===b.campaign);
  const suspended=campaign?!campaign.active:b.suspended;
  const sides=[
    {code:b.a,current:b.current_a,initial:data.baseline_a,losses:b.losses_a,period:b.period_losses_a,civilians:data.civilians_a,material:data.equipment_lost_a,fired:data.missiles_fired_a,intercepts:data.interceptors_used_a,cities:b.cities_a,score:b.score},
    {code:b.b,current:b.current_b,initial:data.baseline_b,losses:b.losses_b,period:b.period_losses_b,civilians:data.civilians_b,material:data.equipment_lost_b,fired:data.missiles_fired_b,intercepts:data.interceptors_used_b,cities:b.cities_b,score:-b.score},
  ];
  // Le joueur toujours à gauche (bleu), l’adversaire à droite (rouge).
  if(sides[1].code===player)sides.reverse();
  const [left,right]=sides;
  type Side=typeof left;
  const ours=(code:string)=>code===player;
  const leader=Math.abs(left.score)<5?null:left.score>0?left:right;
  const verdict=leader?`Avantage ${name(leader.code)}`:'Situation équilibrée';
  const status=kind==='final'?'Paix signée':suspended?'Combats suspendus':'Combats en cours';
  const title=kind==='final'?'Bilan final':kind==='negotiation'?'Bilan à la négociation':live?'Situation du conflit':'Bilan de la quinzaine';
  const periodic=!live&&kind==='period';
  const lost=(side:Side,branch:string)=>side.material.find(v=>v.branch===branch)?.quantity??0;
  // Arrondis du moteur : un reste à peine négatif s'afficherait « -0 ».
  const remaining=(side:Side,branch:string)=>Math.max(0,side.current.equipment.find(v=>v.branch===branch)?.quantity??0);
  const rows:Row[]=[
    {label:'Militaires engagés',values:[whole(left.current.personnel),whole(right.current.personnel)],sub:left.initial&&right.initial?[`sur ${whole(left.initial.personnel)} au départ`,`sur ${whole(right.initial.personnel)} au départ`]:undefined,better:'high',raw:[left.current.personnel,right.current.personnel]},
    periodic
      ?{label:'Pertes (14 jours)',values:[`− ${whole(left.period)}`,`− ${whole(right.period)}`],sub:[`${whole(left.losses)} au total`,`${whole(right.losses)} au total`],better:'low',raw:[left.period,right.period]}
      :{label:'Militaires tués',values:[`− ${whole(left.losses)}`,`− ${whole(right.losses)}`],better:'low',raw:[left.losses,right.losses]},
    {label:'Villes adverses tenues',values:[whole(left.cities),whole(right.cities)],better:'high',raw:[left.cities,right.cities]},
  ];
  if(left.civilians!=null&&right.civilians!=null&&kind!=='period')rows.push({label:'Civils tués',values:[whole(left.civilians),whole(right.civilians)],raw:[left.civilians,right.civilians]});
  const best=(row:Row,index:0|1)=>!!row.better&&row.raw[0]!==row.raw[1]&&((row.better==='high')===(row.raw[index]>row.raw[1-index]));
  const notes=[
    !data.baseline_a||!data.baseline_b?'Ancienne sauvegarde : effectifs et stocks de départ inconnus.':'',
    kind==='final'&&!(data.final_a&&data.final_b)?'Stocks finaux non enregistrés : la situation actuelle est affichée.':'',
  ].filter(Boolean);
  const facts=[
    b.battles>0?`${b.battles} bataille${b.battles>1?'s':''} en cours`:'',
    b.occupied>0?`${b.occupied} province${b.occupied>1?'s':''} occupée${b.occupied>1?'s':''}`:'',
    `${whole(periodic?b.period_civilians:b.civilians)} civils tués${periodic?' en 14 j':''}`,
  ].filter(Boolean);
  return <article className="war-report">
    <header className="war-report-heading">
      <small>{title} · {day(b.from_hour)} → {day(b.to_hour)}</small>
      <span className={`war-status ${suspended?'suspended':''}`}>{status}</span>
    </header>
    <div className="war-versus">
      <div className={`war-team ${ours(left.code)?'us':'them'}`}><span>{countryFlag(left.code)}</span><strong>{name(left.code)}</strong></div>
      <em>contre</em>
      <div className={`war-team right ${ours(right.code)?'us':'them'}`}><strong>{name(right.code)}</strong><span>{countryFlag(right.code)}</span></div>
    </div>
    <div className="war-balance" title={`Rapport territorial : ${decimal(left.score,1)} / 100`}>
      <div className={`war-balance-track ${ours(left.code)?'':'neutral'}`}><i style={{width:`${Math.max(2,Math.min(98,(left.score+100)/2))}%`}}/></div>
      <p><strong>{verdict}</strong>{facts.map(fact=><span key={fact}> · {fact}</span>)}</p>
    </div>
    <table className="war-compare">
      <tbody>{rows.map(row=><tr key={row.label}>
        <td className={best(row,0)?'best':''}><strong>{row.values[0]}</strong>{row.sub&&<small>{row.sub[0]}</small>}</td>
        <th>{row.label}</th>
        <td className={best(row,1)?'best':''}><strong>{row.values[1]}</strong>{row.sub&&<small>{row.sub[1]}</small>}</td>
      </tr>)}</tbody>
    </table>
    <details className="war-material"><summary>Matériel détruit et réserves</summary>
      <table className="war-compare war-stock">
        <thead><tr><td>perdu · restant</td><th/><td>perdu · restant</td></tr></thead>
        <tbody>
          {Object.entries(branches).filter(([branch])=>branch!=='infantry').map(([branch,label])=><tr key={branch}><td><b>− {whole(lost(left,branch))}</b> · {whole(remaining(left,branch))}</td><th>{label}</th><td><b>− {whole(lost(right,branch))}</b> · {whole(remaining(right,branch))}</td></tr>)}
          <tr><td><b>{left.fired+left.intercepts} tirés</b> · {left.current.missiles+left.current.interceptors}</td><th>Missiles</th><td><b>{right.fired+right.intercepts} tirés</b> · {right.current.missiles+right.current.interceptors}</td></tr>
          <tr><td><b>− {whole(lost(left,'base'))}</b> · {left.current.bases}</td><th>Bases</th><td><b>− {whole(lost(right,'base'))}</b> · {right.current.bases}</td></tr>
        </tbody>
      </table>
    </details>
    {notes.length>0&&<footer>{notes.join(' ')}</footer>}
  </article>;
}
