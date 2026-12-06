import {useEffect,useState} from 'react';
import type {GameSnapshot} from './useGame';
import type {Act} from './nation';
import {socialSectors,type SocialPolicy,type SectorPolicy,type SocialDecision} from './society';
import {PolicySlider} from './PolicySlider';
import {decimal,hourDate,money} from './economy';
import {forceBlock,cabinetBlock} from './GovernmentStatus';
export function SocietyPanel({game,busy,act,page='social',onCabinet,industryOnly=false}:{game:GameSnapshot;busy:boolean;act:Act;page?:string;onCabinet:()=>void;industryOnly?:boolean}){
  const n=game.nation!,e=game.economy!,s=n.society;
  const [draft,setDraft]=useState<SocialPolicy|null>(s?structuredClone(s.policy):null),[dirty,setDirty]=useState(false),[notice,setNotice]=useState('');
  const [sector,setSector]=useState(page==='industry'?0:page==='care'||page==='social_policy'?1:page==='employment'?2:3);
  const [forceMethod,setForceMethod]=useState<'49_3'|'decree'|null>(null);
  useEffect(()=>{if(s&&!dirty)setDraft(structuredClone(s.reform&&['pending','executive_pending'].includes(s.reform.status)?s.reform.policy:s.policy));},[s?.policy,s?.reform,dirty]);
  useEffect(()=>setSector(page==='industry'?0:page==='care'||page==='social_policy'?1:page==='employment'?2:3),[page]);
  if(!s||!draft)return <article className="nation-card"><h2>Politique sociale et industrielle</h2><p>Relancez le jeu pour charger le nouveau moteur.</p></article>;
  const ended=n.institutions?.president==='removed',locked=busy||ended,pending=s.reform!=null&&['pending','executive_pending'].includes(s.reform.status);
  const reason49=forceBlock(game,'49_3'),reasonDecree=forceBlock(game,'decree');
  const blockedReason=pending?`La réforme attend ${s.reform?.status==='executive_pending'?'la censure du 49.3':'son vote'} le ${hourDate(s.reform!.vote_hour)} UTC.`:n.institutions?.government!=='active'?`${cabinetBlock(game)||'Le cabinet assure les affaires courantes.'}`:!dirty?'':'';
  async function force(){if(!forceMethod||!draft)return;const decision=s?.reform?.status==='pending'?{kind:'force' as const,scope:'social' as const,method:forceMethod}:{kind:'force_social' as const,policy:draft,method:forceMethod};if(await act({action:'political',decision})){setForceMethod(null);setDirty(false);setNotice('Décision enregistrée.');}}
  const set=(key:'bargaining'|'minimum_wage'|'childcare',value:number)=>{setDraft({...draft,[key]:value});setDirty(true);};
  const edit=(key:keyof SectorPolicy,value:number)=>{setDraft({...draft,sectors:draft.sectors.map((v,i)=>i===sector?{...v,[key]:value}:v)});setDirty(true);};
  const run=async(decision:SocialDecision,text:string)=>{setNotice('');const result=await act({action:'society',decision});if(result)setNotice(text);return !!result;};
  const previewSubsidy=e.gdp*(draft.sectors.reduce((sum,v)=>sum+v.subsidy,0)+draft.childcare)/100;
  const previewCredits=draft.sectors.reduce((sum,v,i)=>sum+e.gdp*[.03,.12,.30,.05][i]*(.18*e.policy.corporate/100*v.tax_relief/100+.5*e.policy.payroll/100*v.payroll_relief/100),0);
  const active=s.strikes.filter(v=>v.status==='active');
  return <div className="politics-workspace">
    {notice&&<p className="nation-notice" role="status">{notice}</p>}
    <div className="government-stat-grid">{[['Production militaire',`${decimal(s.production_rate*100,1)} %`],['Accès aux soins',`${decimal(s.hospital_access,1)} / 100`],['Attente moyenne',`${decimal(s.waiting_days,1)} jours`],['Effet sur le chômage',`${decimal(s.unemployment_effect,2)} pt / an`],['Confiance syndicale',`${decimal(s.trust,1)} / 100`]].filter((_,i)=>!industryOnly||i===0).map(([label,value])=><article key={label}><span>{label}</span><strong>{value}</strong></article>)}</div>
    <article className="nation-card"><h2>Soutien aux secteurs</h2><nav className="governance-tabs" aria-label="Secteur économique">{socialSectors.map((v,i)=>(!industryOnly||i===0)&&<button key={v.id} className={sector===i?'active':''} onClick={()=>setSector(i)}>{v.label}</button>)}</nav>
      <div className="nation-data-row"><span>Capacité actuelle du secteur</span><strong>{decimal(s.capacity[sector],1)} / 100</strong></div>
      <div className="nation-data-row"><span>Pression sociale</span><strong>{decimal(s.pressure[sector],1)} / 100</strong></div>
      <fieldset className="plain-fieldset" disabled={locked||pending}>
        <PolicySlider label="Subventions annuelles supplémentaires" value={draft.sectors[sector].subsidy} max={2} step={.05} unit="% du PIB" change={v=>edit('subsidy',v)}/>
        <PolicySlider label="Allègement de l’impôt sur les sociétés" value={draft.sectors[sector].tax_relief} max={100} step={1} unit="% de remise" change={v=>edit('tax_relief',v)}/>
        <PolicySlider label="Allègement des cotisations employeurs" value={draft.sectors[sector].payroll_relief} max={100} step={1} unit="% de remise" change={v=>edit('payroll_relief',v)}/>
        <PolicySlider label="Protections et contrôles du secteur" value={draft.sectors[sector].regulation} max={100} step={1} unit="/ 100" change={v=>edit('regulation',v)}/>
      </fieldset>
          </article>
    <article className="nation-card"><h2>{industryOnly?'Adopter la politique industrielle':'Dialogue social et familles'}</h2>{!industryOnly&&<fieldset className="plain-fieldset" disabled={locked||pending}><PolicySlider label="Dialogue et garanties syndicales" value={draft.bargaining} max={100} step={1} unit="/ 100" change={v=>set('bargaining',v)}/><PolicySlider label="Salaire minimum réel" value={draft.minimum_wage} min={50} max={150} step={1} unit="indice initial 100" change={v=>set('minimum_wage',v)}/><PolicySlider label="Crèches et accueil de la petite enfance" value={draft.childcare} max={1} step={.05} unit="% du PIB / an" change={v=>set('childcare',v)}/></fieldset>}
      <div className="nation-data-row"><span>Coût du projet / an</span><strong>{money(previewSubsidy+previewCredits,e.profile.currency)}</strong></div>
      <div className="nation-action-grid"><button disabled={locked||pending||!dirty||n.institutions?.government!=='active'} onClick={()=>void run({kind:'reform',policy:draft},n.counterpowers?.regime==='empire'?'Réforme adoptée par décision.':'Réforme déposée : vote dans 72 heures.').then(ok=>{if(ok)setDirty(false);})}>{n.counterpowers?.regime==='empire'?'Appliquer la réforme':'Soumettre la réforme au Parlement'}</button><button disabled={locked||pending} onClick={()=>{setDraft(structuredClone(s.policy));setDirty(false);}}>Revenir à la politique active</button></div>
      {blockedReason&&<p className="vote-explanation" role="status">{blockedReason}</p>}{n.counterpowers?.regime!=='empire'&&<div className="nation-action-grid"><button disabled={locked||(!dirty&&s.reform?.status!=='pending')||s.reform?.status==='executive_pending'||Boolean(reason49)} onClick={()=>setForceMethod('49_3')}>Engager le 49.3</button><button disabled={locked||(!dirty&&s.reform?.status!=='pending')||s.reform?.status==='executive_pending'||Boolean(reasonDecree)} onClick={()=>setForceMethod('decree')}>Imposer par décret</button></div>}{reason49&&n.counterpowers?.regime!=='empire'&&<p className="vote-explanation">49.3 : {reason49}</p>}{reasonDecree&&n.counterpowers?.regime!=='empire'&&<p className="vote-explanation">Décret : {reasonDecree}</p>}{n.counterpowers?.regime!=='empire'&&<button className="government-link-button" onClick={onCabinet}>Gouvernement et votes →</button>}{forceMethod&&<div className="political-confirm" role="alertdialog" aria-label="Conséquences"><strong>{forceMethod==='49_3'?'Engagement de responsabilité':'Adoption par décret'}</strong><p>{forceMethod==='49_3'?'Vote de censure dans 48 heures : le gouvernement et la réforme tombent si la motion est adoptée.':'Intégrité −20, libertés −10, popularité −8, stabilité −8. Syndicats et partis se durcissent ; la réforme est imposée immédiatement.'}</p><button disabled={busy} onClick={()=>void force()}>Confirmer</button><button disabled={busy} onClick={()=>setForceMethod(null)}>Annuler</button></div>}{s.reform&&<p role="status">Dernière réforme : {s.reform.status==='pending'?`vote le ${hourDate(s.reform.vote_hour)} UTC · dans ${Math.max(0,s.reform.vote_hour-game.elapsed_hours)} heures de jeu`:s.reform.status==='executive_pending'?`49.3, censure le ${hourDate(s.reform.vote_hour)} UTC · dans ${Math.max(0,s.reform.vote_hour-game.elapsed_hours)} heures de jeu`:s.reform.status==='adopted'&&s.reform.yes===0&&s.reform.no===0?'adoptée par voie exécutive, mesures actives':s.reform.status==='withdrawn'?'retirée':`${s.reform.status==='adopted'?'adoptée':'rejetée'} · ${s.reform.yes} pour / ${s.reform.no} contre`}.</p>}
    </article>
    <article className="nation-card"><h2>Syndicats et grèves · {active.length} mouvement(s)</h2>{active.length?active.map(v=><div className="institution-motion" key={v.id}><strong>{v.union}</strong><p>{v.demand} · depuis le {hourDate(v.start_hour)} UTC.</p><p>Participation {decimal(v.participation,1)} %</p><div className="nation-action-grid"><button disabled={locked||(v.last_talk!==null&&game.elapsed_hours-v.last_talk<72)} onClick={()=>void run({kind:'negotiate',strike:v.id},'Rencontre syndicale terminée.')}>Négocier · {money(e.gdp*.00005,e.profile.currency)}</button><button disabled={locked||s.policy.bargaining<30||(v.last_talk!==null&&game.elapsed_hours-v.last_talk<72)} onClick={()=>void run({kind:'mediate',strike:v.id},'Médiation indépendante organisée.')}>Médiation · {money(e.gdp*.00015,e.profile.currency)}</button></div></div>):<p>Aucune grève en cours.</p>}<details><summary>Historique des mouvements</summary>{s.strikes.filter(v=>v.status!=='active').slice().reverse().map(v=><p key={v.id}>{v.union} · {hourDate(v.start_hour)} → {hourDate(v.end_hour??game.elapsed_hours)} UTC · mouvement terminé</p>)}</details></article>
  </div>;
}



