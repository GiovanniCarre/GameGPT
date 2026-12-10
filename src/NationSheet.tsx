import {useState} from 'react';
import {Landmark,Users,Vote,ScrollText,ChevronRight,Crown,FileText} from 'lucide-react';
import {leaderTitle,type GameSnapshot} from './useGame';
import {countryAlpha2,countryFlag} from './countryFlag';
import {CharacterPortrait} from './CharacterPortrait';
import {decimal,hourDate,money} from './economy';
import {regimeLabels} from './statecraft';
import {sectors} from './sectors';
import {GameModal} from './GameModal';
import './nation-sheet.css';

/** Drapeau en image (les drapeaux emoji ne s’affichent pas sous Windows), emoji ou code en secours. */
export function FlagImage({code,width=64,className=''}:{code:string;width?:number;className?:string}){
  const [failed,setFailed]=useState(false);
  const a2=countryAlpha2(code).toLowerCase();
  if(!a2||failed)return <span className={`flag-image flag-fallback ${className}`} style={{width,height:Math.round(width*2/3)}}>{countryFlag(code)||code}</span>;
  return <img className={`flag-image ${className}`} src={`https://flagcdn.com/w320/${a2}.png`} width={width} height={Math.round(width*2/3)} alt={`Drapeau ${code}`} onError={()=>setFailed(true)} draggable={false}/>;
}

const nationName=(game:GameSnapshot)=>game.nation?.counterpowers?.country_name||game.country?.name||'';
const regimeOf=(game:GameSnapshot)=>regimeLabels[game.nation?.counterpowers?.regime||'republic']||'République';

/** Petit drapeau collé au coin haut gauche : ouvre la fiche de notre pays. */
export function NationEmblem({game,open}:{game:GameSnapshot;open:()=>void}){
  if(!game.country)return null;
  const popularity=game.nation?.popularity||0,stability=game.nation?.stability||0;
  return <button className="nation-corner" onClick={open} title="Ouvrir la fiche nationale" aria-label={`Fiche nationale de ${nationName(game)}`}>
    <span className="nation-corner-flag"><FlagImage code={game.country.code} width={82}/><i>Fiche</i></span>
    <span className="nation-corner-plate"><strong>{nationName(game)}</strong><small>{regimeOf(game)}</small></span>
    <span className="nation-corner-gauges">
      <span title={`Popularité ${decimal(popularity,0)} %`}><b style={{width:`${Math.max(0,Math.min(100,popularity))}%`}}/></span>
      <span title={`Stabilité ${decimal(stability,0)} %`}><b className="stability" style={{width:`${Math.max(0,Math.min(100,stability))}%`}}/></span>
    </span>
  </button>;
}

export function NationSheet({game,capital,close,openGovernment,openConstitution,openReport}:{game:GameSnapshot;capital:string;close:()=>void;openGovernment:()=>void;openConstitution:()=>void;openReport:()=>void}){
  const n=game.nation,e=game.economy,code=game.country?.code||'';
  const inst=n?.institutions,cp=n?.counterpowers;
  const parties=n?.parties||[];
  const pmParty=parties.find(p=>p.id===inst?.prime_minister_party);
  const coalition=parties.filter(p=>p.coalition);
  const totalSeats=parties.reduce((s,p)=>s+p.seats,0);
  const coalitionSeats=coalition.reduce((s,p)=>s+p.seats,0);
  const removed=inst?.president==='removed';
  const empire=['dictatorship','empire'].includes(cp?.regime||'');
  const leaderName=game.leader?.name||'Président';
  const population=n?.demography.population??e?.profile.population??0;
  const government=removed?'Mandat terminé':empire?(cp?.regime==='empire'?'Exécutif impérial':'Dictature')+' · Assemblée suspendue':inst?.government==='caretaker'?'Gouvernement démissionnaire · affaires courantes':'Gouvernement en fonction';
  const stats:[string,string][]=[
    ['Population',decimal(population,0)],
    ...(e?[['PIB',money(e.gdp,e.profile.currency)] as [string,string],['Dette publique',`${decimal(e.debt_ratio,1)} % du PIB`] as [string,string]]:[]),
    ['Popularité',`${decimal(n?.popularity||0,0)} %`],
    ['Stabilité',`${decimal(n?.stability||0,0)} %`],
    ...(cp?[['Légitimité',`${decimal(cp.legitimacy,0)} / 100`] as [string,string]]:[]),
    ...(inst?[['Libertés',`${decimal(inst.liberties,0)} / 100`] as [string,string],['Intégrité',`${decimal(inst.integrity,0)} / 100`] as [string,string]]:[]),
  ];
  return <GameModal title={`Fiche nationale · ${nationName(game)}`} close={close}>
    <div className="nation-sheet">
      <header className="nation-sheet-head">
        <FlagImage code={code} width={180} className="nation-sheet-flag"/>
        <div>
          <span className="eyebrow">{code} · NOTRE PAYS</span>
          <h2>{nationName(game)}</h2>
          <p><Crown size={14}/>{regimeOf(game)}{capital?<> · <Landmark size={14}/>Capitale : {capital}</>:null}</p>
        </div>
      </header>
      <div className="nation-sheet-grid">
        <section className="nation-sheet-leader">
          <CharacterPortrait name={leaderName} size={150}/>
          <div>
            <span className="eyebrow">CHEF DE L’ÉTAT</span>
            <h3>{cp?.royal_name&&cp.regime!=='republic'?cp.royal_name:leaderName}</h3>
            <strong>{removed?'Destitué':leaderTitle(game.leader?.title)}</strong>
            {game.leader?.description&&!/fictif/i.test(game.leader.description)&&<p>{game.leader.description}</p>}
          </div>
        </section>
        <section className="nation-sheet-government">
          <span className="eyebrow">GOUVERNEMENT</span>
          <h3>{government}</h3>
          {pmParty&&!empire&&<div className="nation-sheet-pm"><CharacterPortrait name={pmParty.leader} size={56}/><span><small>Premier ministre</small><strong>{pmParty.leader}</strong><small>{pmParty.name}</small></span></div>}
          {!empire&&totalSeats>0&&<><div className="nation-sheet-row"><Users size={14}/><span>Coalition</span><strong>{coalitionSeats} / {totalSeats} sièges{coalitionSeats*2>totalSeats?' · majorité':' · minorité'}</strong></div>
            <div className="nation-sheet-seats" aria-label="Répartition des sièges">{parties.map(p=><i key={p.id} className={p.coalition?'in':''} style={{flex:p.seats}} title={`${p.name} · ${p.seats} sièges${p.coalition?' · coalition':''}`}/>)}</div>
            <ul className="nation-sheet-parties">{coalition.map(p=><li key={p.id}><span>{p.name}</span><small>{p.seats} sièges · {p.leader}</small></li>)}</ul></>}
          {inst&&!empire&&<div className="nation-sheet-row"><Vote size={14}/><span>Prochaines élections</span><strong>{hourDate(inst.next_election_hour)}</strong></div>}
        </section>
      </div>
      <section className="nation-sheet-ministers">
        <span className="eyebrow">MINISTRES</span>
        <div>{sectors.map(s=><article key={s.index}><CharacterPortrait name={s.minister} size={38}/><span><strong>{s.minister}</strong><small>{s.title}</small></span></article>)}</div>
      </section>
      <section className="nation-sheet-stats">{stats.map(([label,value])=><article key={label}><span>{label}</span><strong>{value}</strong></article>)}</section>
      <nav className="nation-sheet-actions">
        {!empire&&<button onClick={openGovernment}><Users size={15}/>Gouvernement et Parlement<ChevronRight size={15}/></button>}
        <button onClick={openConstitution}><ScrollText size={15}/>Constitution et régime<ChevronRight size={15}/></button>
        <button onClick={openReport}><FileText size={15}/>Fiche économique détaillée<ChevronRight size={15}/></button>
      </nav>
    </div>
  </GameModal>;
}
