import {useState} from 'react';
import type {GameSnapshot} from './useGame';
import type {Act} from './nation';
import {cabinetBlock,confidenceScore} from './GovernmentStatus';
import type {TimeControl} from './GameTimeActions';
import {CharacterPortrait} from './CharacterPortrait';
import {decimal,hourDate,money} from './economy';
export function CabinetPanel({game,busy,act,control}:{game:GameSnapshot;busy:boolean;act:Act;control:TimeControl}){
  const n=game.nation!,state=n.institutions!,e=game.economy!;
  const [nominee,setNominee]=useState(state.prime_minister_party),[notice,setNotice]=useState('');
  if(['dictatorship','empire'].includes(n.counterpowers?.regime||''))return <article className="nation-card"><h2>Gouvernement en place</h2><p>L’Assemblée est suspendue et le parti dirigeant reste au pouvoir. Le budget et les réformes sociales sont décidés par l’exécutif.</p></article>;
  const ended=state.president==='removed',locked=busy||ended;
  const total=n.parties.reduce((s,p)=>s+p.seats,0),majority=Math.floor(total/2)+1;
  const support=n.parties.filter(p=>confidenceScore(p,game)>=20).reduce((s,p)=>s+p.seats,0);
  const candidate=n.parties.find(p=>p.id===nominee)||n.parties[0];
  const blocked=cabinetBlock(game),candidateBlocked=candidate&&!candidate.coalition&&candidate.relation<15;
  const pending=state.motions.find(m=>m.status==='pending'),last=state.motions.filter(m=>m.kind==='confidence'&&m.status!=='pending').at(-1);
  async function run(action:Parameters<Act>[0],message:string){setNotice('');if(await act(action))setNotice(message);}
  return <article className="nation-card cabinet-panel"><h2>Gouvernement : négocier, nommer, obtenir la confiance</h2>
    <p>{state.government==='active'?'Votre gouvernement est en fonction. Vous pouvez déposer un budget ; le 49.3 reste soumis aux scrutins et aux délais.':pending?.kind==='confidence'?'Le nouveau cabinet attend le vote de confiance. Sa nomination est enregistrée, mais son investiture dépend du scrutin.':'Le gouvernement assure les affaires courantes. Préparez une coalition, choisissez son Premier ministre, puis laissez avancer les 72 heures du vote.'}</p>
    <div className="cabinet-steps"><span>1 · Négocier les groupes</span><span>2 · Nommer le Premier ministre</span><span>3 · Attendre la confiance</span></div>
    {notice&&<p className="nation-notice" role="status">{notice}</p>}
    <p className="vote-explanation"><strong>{support} voix favorables estimées / {majority} nécessaires.</strong> {support>=majority?'Une majorité semble prête à investir le cabinet.':'Il manque des soutiens : améliorez les relations et invitez des groupes dans la coalition.'} L’estimation évolue avec la popularité, le chômage, les grèves et l’électricité jusqu’au vote.</p>
    <div className="cabinet-groups">{n.parties.map(p=>{
      const lastTalk=state.negotiations?.find(([id])=>id===p.id)?.[1],wait=lastTalk==null?0:Math.max(0,24-(game.elapsed_hours-lastTalk));
      const backs=confidenceScore(p,game)>=20;
      return <article key={p.id}><CharacterPortrait name={p.leader} size={42}/><div><strong>{p.name} · {p.seats} sièges</strong><small>{p.leader} · relation {decimal(p.relation,0)} · {p.coalition?'Coalition':'Opposition'}</small><small>{backs?'Confiance estimée favorable':'Soutien à renforcer'}{wait>0?` · nouvel entretien dans ${wait} h`:''}</small><div className="nation-action-grid"><button disabled={locked||wait>0||p.relation>=100} onClick={()=>void run({action:'institution',decision:{kind:'negotiate_support',party:p.id}},'Dialogue conclu : relation +20. Les soutiens estimés sont actualisés.')}>Négocier · {money(e.gdp*.00005,e.profile.currency)}</button><button disabled={locked||(!p.coalition&&p.relation<15)} onClick={()=>void run({action:'coalition',party:p.id,join:!p.coalition},'Composition de la coalition actualisée.')}>{p.coalition?'Retirer':'Inviter dans la coalition'}</button></div>{!p.coalition&&p.relation<15&&<small>Invitation possible à partir de +15 de relation.</small>}</div></article>;
    })}</div>
    <label>Premier ministre<select disabled={locked||!!blocked} value={candidate?.id||''} onChange={ev=>setNominee(ev.target.value)}>{n.parties.map(p=><option key={p.id} value={p.id}>{p.leader} · {p.name}{!p.coalition&&p.relation<15?' · accord à négocier':''}</option>)}</select></label>
    <p>Vous pouvez choisir un groupe déjà allié ou un groupe à partir de +15 de relation. Dans ce dernier cas, sa nomination le fait rejoindre la coalition.</p>
    <button className="nation-action" disabled={locked||!!blocked||!candidate||candidateBlocked} onClick={()=>candidate&&void run({action:'institution',decision:{kind:'form_government',party:candidate.id}},'Premier ministre nommé. Vote de confiance dans 72 heures de jeu : utilisez le bandeau du haut pour avancer.')}>Nommer le Premier ministre et déposer la confiance</button>
    {(blocked||candidateBlocked)&&<p className="vote-explanation" role="status">{blocked||'Ce groupe refuse encore de gouverner : négociez jusqu’à +15 de relation.'}</p>}
    {last&&<p>Dernier vote de confiance : {last.status==='adopted'?'cabinet investi':'confiance refusée'} · {last.yes} pour / {last.no} contre · {hourDate(last.vote_hour)} UTC.</p>}
    
  </article>;
}
