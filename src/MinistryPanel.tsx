import {BookOpen,ShieldCheck,Flag,Heart,Users,Scale,Truck,Lightbulb,Leaf,Info} from 'lucide-react';
import {decimal,money,type Accounts,type EconomicPolicy,type EconomyView} from './economy';
import {PolicySlider} from './PolicySlider';
import {distributePriority,referenceAllocations,sectors,type Sector} from './sectors';
import type {Presidency} from './nation';

export const sectorIcons={education:BookOpen,police:ShieldCheck,military:Flag,health:Heart,social:Users,justice:Scale,infrastructure:Truck,research:Lightbulb,environment:Leaf};

export function MinistryOverview({economy,policy,change,accounts,open}:{economy:EconomyView;policy:EconomicPolicy;change:(next:EconomicPolicy)=>void;accounts:Accounts|null;open:(index:number)=>void}) {
  return <>
    <div className="economy-section-title"><h2>Budgets du gouvernement</h2><span>Neuf portefeuilles · un seul équilibre public</span></div>
    <p className="economy-note">Réglez les enveloppes ici ou ouvrez un domaine pour répartir ses priorités. Tous les changements font partie du même projet de loi et de budget.</p>
    <label className="budget-indexation"><input type="checkbox" checked={policy.index_budgets} onChange={event=>change({...policy,index_budgets:event.target.checked})}/>Indexer les enveloppes sur les prix à la consommation</label>
    <div className="ministry-overview-grid">{sectors.map(sector=>{
      const Icon=sectorIcons[sector.icon];
      const budget=accounts?.ministries[sector.index]??economy.accounts.ministries[sector.index];
      return <article key={sector.index}><div className="ministry-overview-title"><Icon size={21}/><h3>{sector.title}</h3></div><span>{sector.minister} · ministre</span><strong>{money(budget,economy.profile.currency)} <small>/ an</small></strong><PolicySlider label={`Enveloppe ${sector.title}`} value={policy.ministry_multipliers[sector.index]*100} min={25} max={300} step={1} unit="%" change={value=>change({...policy,ministry_multipliers:policy.ministry_multipliers.map((old,i)=>i===sector.index?value/100:old)})}/><small>Capacité actuelle : {decimal(economy.services[sector.index],0)} / 100</small><button onClick={()=>open(sector.index)}>Ouvrir {sector.title} →</button></article>;
    })}</div>
  </>;
}

export function MinistryPanel({sector,economy,policy,change,accounts,estimating,prisons}:{sector:Sector;economy:EconomyView;policy:EconomicPolicy;change:(next:EconomicPolicy)=>void;accounts:Accounts|null;estimating:boolean;prisons?:Presidency['prisons']}) {
  const index=sector.index;
  const Icon=sectorIcons[sector.icon];
  const currency=economy.profile.currency;
  const allocations=policy.sector_allocations[index];
  const reference=economy.sector_reference_allocations?.[index]||referenceAllocations[index];
  const capacities=economy.program_services?.[index]||[economy.services[index],economy.services[index],economy.services[index]];
  const budget=accounts?.ministries[index]??economy.accounts.ministries[index];
  const activeBudget=economy.accounts.ministries[index];
  function setBudget(value:number) {
    change({...policy,ministry_multipliers:policy.ministry_multipliers.map((old,i)=>i===index?value/100:old)});
  }
  function setPriority(program:number,value:number) {
    change({...policy,sector_allocations:policy.sector_allocations.map((old,i)=>i===index?distributePriority(old,program,value):old)});
  }
  return <div className={`ministry-screen ministry-${sector.icon}`}>
    <div className="ministry-screen-heading"><div className="ministry-emblem"><Icon size={29}/></div><div><div className="eyebrow">PORTEFEUILLE · {economy.ministries[index]}</div><h2>{sector.title}</h2><p>{sector.mission}</p></div></div>
    <div className="ministry-minister"><Users size={17}/><div><span>Ministre</span><strong>{sector.minister}</strong></div><span className="ministry-draft-badge">Projet de budget</span></div>
    <div className="ministry-summary"><article><span>Enveloppe du projet / an</span><strong>{money(budget,currency)}</strong><small>{estimating?'Estimation en cours…':`${budget-activeBudget>=0?'+':''}${money(budget-activeBudget,currency)} par rapport à la loi active`}</small></article><article><span>{sector.benchmark}</span><strong>{decimal(economy.services[index],0)} <small>/ 100</small></strong><small>Capacité actuelle · base 100 au départ</small></article></div>
    {index===5&&prisons?.initialized&&<section className="prison-balance"><strong>Situation pénitentiaire de la partie</strong><div><span><small>Détenus</small><b>{decimal(prisons.prisoners,0)}</b></span><span><small>Places disponibles</small><b>{decimal(prisons.capacity,0)}</b></span><span><small>Occupation</small><b>{decimal(prisons.occupancy,1)} %</b></span></div><p>La capacité suit progressivement les moyens du programme Prisons sur trois ans. Les tribunaux influencent les sorties ; emploi et moyens policiers influencent les admissions. Baseline et coefficients sont des paramètres de jeu.</p></section>}
    <section className="ministry-budget"><h3>Financement du ministère</h3><p>Augmentez ou réduisez l’enveloppe totale. Un financement supplémentaire accroît les dépenses du pays ; son effet sur les moyens prend du temps.</p><PolicySlider label={`Budget ${sector.title}`} value={policy.ministry_multipliers[index]*100} min={25} max={300} step={1} unit="% du budget de référence" change={setBudget}/><label className="budget-indexation"><input type="checkbox" checked={policy.index_budgets} onChange={event=>change({...policy,index_budgets:event.target.checked})}/>Indexer tous les budgets sur les prix à la consommation</label></section>
    <div className="economy-section-title"><h2>Répartir les priorités</h2><span>Total : {decimal(allocations.reduce((sum,value)=>sum+value,0),0)} % de l’enveloppe</span></div>
    <p className="ministry-allocation-help">Déplacer un curseur rééquilibre les deux autres. Répartir le même budget ne crée pas de dépenses supplémentaires.</p>
    <div className="ministry-programs">{sector.programs.map((name,program)=>{
      const capacity=capacities[program];
      const currentShare=economy.policy.sector_allocations?.[index]?.[program]??reference[program];
      const delay=economy.program_delays?.[index]?.[program];
      return <article className="ministry-program" key={`${index}-${program}`}>
        <div className="ministry-program-title"><span>PRIORITÉ {program+1}</span><strong className={capacity<70?'capacity-low':''}>{decimal(capacity,0)} <small>/ 100</small></strong></div>
        <h3>{name}</h3><p>{sector.descriptions[program]}</p>
        <div className="ministry-program-budget"><strong>{money(budget*allocations[program]/100,currency)}</strong><small>/ an dans le projet</small></div>
        <PolicySlider label={`Priorité ${name}`} value={allocations[program]} min={5} max={90} step={1} unit="% de l’enveloppe" change={value=>setPriority(program,value)}/>
        <div className="program-current"><span>Loi active : {decimal(currentShare,0)} %</span><span>{delay?`Ajustement : ${decimal(delay*12,0)} mois`:sector.delay}</span></div>
        <div className="program-capacity-track" role="img" aria-label={`Capacité ${name} : ${decimal(capacity,0)} sur 100`}><i style={{width:`${Math.max(0,Math.min(100,capacity/2))}%`}}/></div>
        {capacity<70&&<small className="program-warning">Moyens nettement inférieurs au niveau de départ.</small>}
      </article>;
    })}</div>
    <div className="ministry-impact"><Info size={18}/><div><strong>Conséquences des décisions</strong><p>{sector.impact}</p><small>{sector.delay} Le Parlement vote après 72 heures ; une loi adoptée entre en vigueur au prochain minuit.</small></div></div>
    <p className="ministry-reference-note">Les programmes, parts de référence et indices sont des paramètres du scénario. Les capacités évoluent entre 15 et 200 dans le modèle ; elles ne sont pas des effectifs, des performances observées ou des budgets ministériels officiels.</p>
  </div>;
}
