import {useEffect,useState} from 'react';
import {Landmark,Users,Zap,Shield,BarChart3,GraduationCap} from 'lucide-react';
import {DevelopmentPanel} from './DevelopmentPanel';
import {CounterpowersPanel} from './CounterpowersPanel';
import type {GameSnapshot} from './useGame';
import {decimal,hourDate,money} from './economy';
import {PolicySlider} from './PolicySlider';
import {ElectricityPanel} from './ElectricityPanel';
import {PoliticsPanel} from './PoliticsPanel';
import {type Act,type NationalPolicy,type RegionOption} from './nation';
import {MilitaryPanel} from './MilitaryPanel';
import {SocietyPanel} from './SocietyPanel';
import {PoliticalActions} from './PoliticalActions';
import type {TimeControl} from './GameTimeActions';
export type GovernmentSection='politics'|'population'|'energy'|'defense'|'statistics'|'development';
export function GovernmentPanels({section,page,game,busy,act,onDiplomacy,regions,onMilitaryMap,control,onCabinet,onPeace}:{section:GovernmentSection;page:string;game:GameSnapshot;busy:boolean;act:Act;onDiplomacy:()=>void;regions:RegionOption[];onMilitaryMap:(region?:number)=>void;control:TimeControl;onCabinet:()=>void;onPeace:()=>void}) {
  const e=game.economy!;const n=game.nation!;const cur=e.profile.currency;
  const [draft,setDraft]=useState<NationalPolicy>({...n.policy});const [dirty,setDirty]=useState(false);const [notice,setNotice]=useState('');
  useEffect(()=>{if(!dirty)setDraft({...n.policy});},[n.policy.family,n.policy.immigration_quota,n.policy.integration,n.policy.energy_investment,n.policy.nuclear_share,n.policy.renewable_share,n.policy.electricity_imports,dirty]);
  const edit=(field:keyof NationalPolicy,value:number)=>{setDraft(previous=>({...previous,[field]:value}));setDirty(true);setNotice('');};
  const run=async(value:Parameters<Act>[0],message:string)=>{setNotice('');const result=await act(value);if(result)setNotice(message);return result;};
  const save=async()=>{if(await run({action:'national_policy',policy:{...n.policy,family:draft.family,immigration_quota:draft.immigration_quota,integration:draft.integration}},'Plan enregistré : les effets suivent les heures de jeu.'))setDirty(false);};
  if(section==='development')return <DevelopmentPanel game={game} page={page} busy={busy} act={act} control={control}/>;
  if(section==='defense'&&['forces','recruitment','deployments','fronts','bombardments','operations','enemy_armies'].includes(page))return <MilitaryPanel game={game} page={page} regions={regions} busy={busy} act={act} onMap={onMilitaryMap} onCabinet={onCabinet} onPeace={onPeace}/>;
  const titles={politics:'Parlement et vie politique',population:'Population',energy:'Électricité et transition',defense:'Défense nationale',statistics:'Bilan du mandat',development:'Éducation et recherche'};
  const Icon={politics:Landmark,population:Users,energy:Zap,defense:Shield,statistics:BarChart3,development:GraduationCap}[section];
  const metrics=(items:[string,string,string?][])=> <div className="government-stat-grid">{items.map(([label,value,detail])=><article key={label}><span>{label}</span><strong>{value}</strong>{detail&&<small>{detail}</small>}</article>)}</div>;
  const sliders=(fields:{key:keyof NationalPolicy;label:string;max:number;step?:number;unit?:string}[])=>fields.map(field=><PolicySlider key={field.key} label={field.label} value={draft[field.key]} max={field.max} step={field.step??.05} unit={field.unit??'% du PIB / an'} change={value=>edit(field.key,value)}/>);
  return <section className="government-panel" data-section={section}><div className="section-page-heading"><div><div className="eyebrow">GOUVERNEMENT · {game.country?.name}</div><h1>{section==='population'&&['social_policy','care','employment','family_support'].includes(page)?'Santé, emploi et syndicats':titles[section]}<span>.</span></h1><p>Situation du {hourDate(game.elapsed_hours)}</p></div><Icon size={26}/></div>{notice&&<p className="nation-notice" role="status">{notice}</p>}
    {section==='politics'&&(page==='regime'?<CounterpowersPanel game={game} page={page} busy={busy} act={act} control={control} onMap={onMilitaryMap}/>:page==='power'?<PoliticalActions game={game} busy={busy} act={act} onCabinet={onCabinet} control={control}/>:page==='social'?<SocietyPanel game={game} page={page} busy={busy} act={act} onCabinet={onCabinet}/>:<PoliticsPanel game={game} page={page} busy={busy} act={act} onDiplomacy={onDiplomacy} control={control}/>)}
    {section==='population'&&page!=='revolts'&&(['social_policy','care','employment','family_support'].includes(page)?<SocietyPanel game={game} page={page} busy={busy} act={act} onCabinet={onCabinet}/>:<>{metrics([['Population',decimal(n.demography.population,0)],['Naissances / an',decimal(n.demography.annual_births,0)],['Décès / an',decimal(n.demography.annual_deaths,0)],['Solde migratoire / an',decimal(n.demography.annual_arrivals-n.demography.annual_departures,0)]])}<article className="nation-card"><h2>Politique de population</h2>{sliders([{key:'family',label:'Aides familiales',max:2},{key:'immigration_quota',label:'Quota d’immigration',max:2,unit:'% de la population',step:.05},{key:'integration',label:'Intégration',max:1}])}</article></>)}
    {section==='population'&&page==='revolts'&&<CounterpowersPanel game={game} page={page} busy={busy} act={act} control={control} onMap={onMilitaryMap}/>}
    {section==='energy'&&<ElectricityPanel game={game} page={page} busy={busy} act={act}/>}
    {section==='population'&&page!=='revolts'&&!['social_policy','care','employment','family_support'].includes(page)&&<div className="national-policy-footer"><span>Coût annuel : <strong>{money(n.annual_extra_spending,cur)}</strong></span><button disabled={busy||!dirty} className="nation-action" onClick={()=>void save()}>Appliquer</button><button disabled={busy||!dirty} onClick={()=>{setDraft({...n.policy});setDirty(false);}}>Annuler</button></div>}
    {section==='defense'&&<MilitaryPanel game={game} page={page} regions={regions} busy={busy} act={act} onMap={onMilitaryMap} onCabinet={onCabinet} onPeace={onPeace}/>}
    {section==='statistics'&&<>{page==='events'?<article className="nation-card"><h2>Journal sauvegardé</h2><div className="nation-list">{n.events.slice().reverse().map(event=><div key={event.id}><span><strong>{event.text}</strong><small>{hourDate(event.hour)} UTC · {event.kind}</small></span></div>)}</div></article>:<>{metrics([['PIB nominal',money(e.gdp,cur)],['Croissance réelle',`${decimal(e.growth,2)} %`],['Dette / PIB',`${decimal(e.debt_ratio,1)} %`],['Inflation',`${decimal(e.inflation,2)} %`],['Population',decimal(n.demography.population,0)],['PIB / habitant',`${decimal(e.gdp*1e6/n.demography.population,0)} ${cur}`],['Popularité',`${decimal(n.popularity,1)} / 100`],['Stabilité',`${decimal(n.stability,1)} / 100`]])}<article className="nation-card"><h2>Historique économique mensuel</h2><table className="nation-table"><thead><tr><th>Date UTC</th><th>PIB</th><th>Dette</th><th>Croissance</th><th>Inflation</th></tr></thead><tbody>{e.history.slice().reverse().map(p=><tr key={p.hour}><td>{hourDate(p.hour)}</td><td>{money(p.gdp,cur)}</td><td>{money(p.debt,cur)}</td><td>{decimal(p.growth,2)} %</td><td>{decimal(p.inflation,2)} %</td></tr>)}</tbody></table></article></>}</>}
  </section>;
}


