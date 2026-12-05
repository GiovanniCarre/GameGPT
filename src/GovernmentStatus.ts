import type {GameSnapshot} from './useGame';
import type {Party} from './nation';
import {hourDate} from './economy';
import {motionLabels} from './governance';
export function confidenceScore(party:Party,game:GameSnapshot){
  const n=game.nation!,e=game.economy!;
  return party.relation+(party.coalition?35:-25)+(n.popularity-50)*.6-Math.max(0,e.unemployment-10)*1.5-n.energy.shortage*80-(n.society?.strikes.filter(s=>s.status==='active').length||0)*4;
}
export function cabinetBlock(game:GameSnapshot){
  const state=game.nation?.institutions;
  if(state?.president==='removed')return 'Votre mandat est terminé.';
  const motion=state?.motions.find(m=>m.status==='pending');
  if(motion)return `${motionLabels[motion.kind]} en cours : résultat le ${hourDate(motion.vote_hour)} UTC, dans ${Math.max(0,motion.vote_hour-game.elapsed_hours)} h de jeu.`;
  const election=state?.elections.find(v=>v.status==='campaign');
  if(election)return `Campagne législative en cours : nomination après le ${hourDate(election.vote_hour)} UTC, dans ${Math.max(0,election.vote_hour-game.elapsed_hours)} h de jeu.`;
  return '';
}
export function forceBlock(game:GameSnapshot,method:'49_3'|'decree'){
  const n=game.nation;
  if(n?.institutions?.president==='removed')return 'Votre mandat est terminé.';
  if(n?.political?.procedure?.status==='pending')return `Un 49.3 attend sa censure : résultat dans ${Math.max(0,n.political.procedure.deadline-game.elapsed_hours)} h de jeu.`;
  const last=n?.political?.last_force;
  if(last!=null&&game.elapsed_hours-last<168)return `Nouveau passage en force possible dans ${168-(game.elapsed_hours-last)} h de jeu (délai de sept jours).`;
  if(method==='49_3'){
    const blocked=cabinetBlock(game);if(blocked)return blocked;
    if(n?.institutions?.government!=='active')return 'Le gouvernement attend la confiance du Parlement. Ouvrez Gouvernement pour négocier les soutiens et nommer un Premier ministre.';
  }
  return '';
}
