import {useEffect,useState} from 'react';
import {CalendarDays,UserRound,X,RefreshCw,Landmark} from 'lucide-react';
import {decimal,money} from './economy';
import type {Place} from './geography';
import {leaderTitle,type GameSnapshot,type Leader,type PlayableCountry} from './useGame';
import {countryFlag} from './countryFlag';
import {CharacterPortrait} from './CharacterPortrait';
import {relationScore,type Relation} from './nation';
import {branches,troopCount} from './operations';

type CountryReport = {
  country:PlayableCountry;
  leader:Leader;
  military?:{personnel:number;population_share:number;reserves:number|null;bases:number;missiles:number;interceptors:number;branches:{branch:string;personnel:number;equipment:number}[]}|null;
  kind:'simulation'|'world_simulation'|'historical_reference';
  relation?:Relation|null;
  date:string|null;
  stats:{currency:string;gdp:number;debt:number;debt_ratio:number;growth:number;inflation:number;unemployment:number;population:number;revenue:number;spending:number;balance:number;balance_ratio:number;interest:number};
  sources:{field:string;year:number;source:string;url:string}[];
  assumptions:string[];
};

export function CountryReportPanel({place,game,capital,close,requestMeeting}:{place:Place;game:GameSnapshot|null;capital:string;close:()=>void;requestMeeting:(target:{code:string;name:string;leader:string})=>void}) {
  const code=String(place.feature.properties?.ADM0_A3||'');
  const [report,setReport]=useState<CountryReport|null>(null);
  const [error,setError]=useState('');
  const [retry,setRetry]=useState(0);
  const [loading,setLoading]=useState(true);
  const own=code===game?.country?.code;
  const engineId=game?.engine_id;
  useEffect(()=>{
    const abort=new AbortController();let timer:ReturnType<typeof setTimeout>;
    setReport(null);setError('');setLoading(true);
    async function read() {
      try {
        const response=await fetch(`/api/countries/${encodeURIComponent(code)}`,{cache:'no-store',signal:abort.signal});
        if(!response.ok) {
          const body=await response.json().catch(()=>null);
          throw Error(body?.error||(response.status===404?'Fiche pays indisponible.':'Le moteur local est indisponible.'));
        }
        const next=await response.json() as CountryReport;
        if(abort.signal.aborted)return;
        setReport(next);setError('');setLoading(false);
      } catch(err) {if(!abort.signal.aborted){setError(err instanceof Error?err.message:'Fiche indisponible.');setLoading(false);}}
      if(!abort.signal.aborted)timer=setTimeout(read,3000);
    }
    void read();
    return()=>{abort.abort();clearTimeout(timer);};
  },[code,engineId,own,retry]);
  useEffect(()=>{const escape=(event:KeyboardEvent)=>{if(event.key==='Escape')close();};window.addEventListener('keydown',escape);return()=>window.removeEventListener('keydown',escape);},[close]);

  const s=report?.stats;
  // The player uses the authoritative game snapshot; foreign countries use labelled references.
  const e=own?game?.economy:null;
  const currency=s?.currency||e?.profile.currency||'USD';
  const population=(own?game?.nation?.demography.population:undefined)??s?.population??e?.profile.population;
  const relation=game?.nation?.relations.find(r=>r.code===code)||report?.relation;
  const atlasPopulation=Number(place.feature.properties?.POP_EST)||0;
  const atlasGdp=Number(place.feature.properties?.GDP_MD)||0;
  const leader=(own?game?.leader:null)||report?.leader;
  const impact=game?.nation?.operations?.territorial_impacts?.find(v=>v.country===code);
  const regions=(game?.nation?.operations?.regional_impacts||[]).filter(v=>v.country===code).sort((a,b)=>b.devastation-a.devastation||a.name.localeCompare(b.name));
  const rows=s?[
    ['Dette publique',money(e?.debt??s.debt,currency),`${decimal(e?.debt_ratio??s.debt_ratio)} % du PIB`],
    ['PIB nominal total',money(e?.gdp??s.gdp,currency),'Production annuelle avant effet de l’occupation'],
    ...(impact&&impact.occupation+impact.damage>0?[[
      'Production disponible',money(Math.max(0,(e?.gdp??s.gdp)-impact.unavailable_output),currency),'Estimation après occupation et dégâts'
    ]]:[]),
    ['PIB par habitant',`${decimal((e?.gdp??s.gdp)*1_000_000/Math.max(1,population||s.population),0)} ${currency==='EUR'?'€':'USD'}`,'PIB total / population totale'],
    ['Population totale',decimal(population??s.population,0),report?.kind==='historical_reference'?'Estimation de la source':'Y compris habitants des territoires occupés'],
    ...(impact&&impact.occupation>0?[[
      'Population sous contrôle',decimal(Math.max(0,(population??s.population)-impact.unavailable_population),0),'Estimation hors territoires occupés'
    ]]:[]),
    ['Solde public',`${decimal(e?e.accounts.balance/e.gdp*100:s.balance_ratio,2)} % du PIB`,`${money(e?.accounts.balance??s.balance,currency)} / an`],
    ['Croissance réelle',`${decimal(e?.growth??s.growth,2)} %`,'Rythme annuel du PIB total'],
    ['Inflation',`${decimal(e?.inflation??s.inflation,2)} %`,'Prix à la consommation'],
    ['Chômage',`${decimal(e?.unemployment??s.unemployment,2)} %`,'Population active'],
  ]:[];
  return <aside className="country-report" role="dialog" aria-modal="false" aria-label={`Fiche du pays ${place.name}`}>
    <div className="country-report-top"><span><b className="country-report-flag">{countryFlag(code)||'🌐'}</b>FICHE PAYS</span><button onClick={close} aria-label="Fermer la fiche pays"><X size={18}/></button></div>
    <h2>{place.name}</h2><p className="country-report-code">{code}{own?' · Votre pays':''} · Clic droit sur un autre pays pour changer de fiche</p>
    <div className="country-capital"><Landmark size={16}/><span>Capitale répertoriée</span><strong>{capital||'Non renseignée dans l’atlas local'}</strong></div>
    {loading&&<p role="status">Chargement des finances et du dirigeant…</p>}
    {error&&<div className="country-report-error" role="alert"><p>{error}</p><button onClick={()=>setRetry(n=>n+1)}><RefreshCw size={14}/>Réessayer</button></div>}
    {leader&&<section className="country-leader"><CharacterPortrait name={leader.name} size={55}/><div><span>{leaderTitle(leader.title)}</span><strong>{leader.name}</strong></div></section>}
    {!report&&Boolean(atlasPopulation||atlasGdp)&&<><div className="country-report-basis"><Landmark size={14}/>Indicateurs cartographiques Natural Earth · années propres à chaque donnée</div><div className="country-stat-grid">{atlasGdp>0&&<article><span>PIB nominal</span><strong>{money(atlasGdp,'USD')}</strong><small>Référence {place.feature.properties?.GDP_YEAR||'historique'} · millions USD</small></article>}{atlasPopulation>0&&<article><span>Population</span><strong>{decimal(atlasPopulation,0)}</strong><small>Estimation {place.feature.properties?.POP_YEAR||'historique'}</small></article>}{atlasGdp>0&&atlasPopulation>0&&<article><span>PIB par habitant</span><strong>{decimal(atlasGdp*1_000_000/atlasPopulation,0)} USD</strong><small>Calculé à partir des deux données Natural Earth</small></article>}</div></>}
    {report&&<>
      {!own&&<div className="country-report-basis">{report.kind==='world_simulation'?'Économie actuelle':'Références historiques · 2024 ou antérieures'}</div>}
      {impact&&impact.occupation+impact.damage>0&&<section className="country-report-basis"><span>Occupation : {decimal(impact.occupation*100,1)} % · dégâts urbains : {decimal(impact.damage*100,1)} %<br/>{decimal(impact.unavailable_population,0)} habitants hors de l’administration nationale · {money(impact.unavailable_output,currency)} de production indisponible par an.</span></section>}<div className="country-stat-grid">{rows.map(([label,value,detail])=><article key={label}><span>{label}</span><strong>{value}</strong><small>{detail}</small></article>)}</div>
      {regions.length>0&&<details className="country-report-basis"><summary>Dévastation des régions ({regions.length})</summary><p>Estimations locales : les habitants déplacés restent comptés dans la population nationale. Les dégâts sont reconstruits progressivement.</p>{regions.map(v=><div className="nation-data-row" key={v.region_id}><span>{v.name} · dévastation {decimal(v.devastation*100,1)} % · occupation {decimal(v.occupation*100,1)} %</span><span>{decimal(v.population_estimate,0)} habitants estimés · {decimal(v.displaced_estimate,0)} déplacés · {money(v.production_loss,currency)} de production indisponible / an</span></div>)}</details>}
      {report.military&&<section className="country-military"><h3>Forces armées du pays</h3><div className="country-stat-grid"><article><span>Militaires actifs</span><strong>{troopCount(report.military.personnel)}</strong><small>{decimal(report.military.population_share,2)} % des habitants</small></article><article><span>Bases opérationnelles</span><strong>{report.military.bases}</strong></article><article><span>Réserve de missiles</span><strong>{report.military.missiles+report.military.interceptors}</strong></article>{report.military.reserves!==null&&<article><span>Réserves</span><strong>{troopCount(report.military.reserves)}</strong></article>}</div>{report.military.branches.map(b=><div className="nation-data-row" key={b.branch}><span>{branches[b.branch]}</span><strong>{troopCount(b.personnel)} soldats{b.branch!=='infantry'?` · ${decimal(b.equipment,0)} engins`:''}</strong></div>)}</section>}
      <dl className="country-report-accounts">
        <div><dt>Recettes publiques</dt><dd>{money(e?.accounts.revenue??report.stats.revenue,currency)} / an</dd></div>
        <div><dt>Dépenses publiques</dt><dd>{money(e?.accounts.spending??report.stats.spending,currency)} / an</dd></div>
        <div><dt>Charge d’intérêts</dt><dd>{money(e?.accounts.interest??report.stats.interest,currency)} / an</dd></div>
        <div><dt>Population de référence</dt><dd>{population!==undefined?decimal(population,0):'Non renseignée'}</dd></div>
      </dl>
      
    </>}
    {relation&&<div className="country-diplomatic-state"><strong>Relation diplomatique : {decimal(relationScore(relation),0)} / 100</strong><small>{relation.trade_agreement?'Accord commercial · ':''}{relation.alliance?'Pacte de défense · ':''}{relation.sanctions?'Sanctions actives':'Échanges autorisés'}</small></div>}
    {!own&&<button className="country-meeting-button" onClick={()=>requestMeeting({code,name:place.name,leader:leader?.name||'Dirigeant'})}><CalendarDays size={16}/>Demander un rendez-vous</button>}
  </aside>;
}

