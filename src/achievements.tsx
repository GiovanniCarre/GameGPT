import {useEffect,useMemo,useRef,useState,type CSSProperties} from 'react';
import {Atom,Award,Baby,Banknote,Bomb,BookOpen,Briefcase,Building2,CalendarClock,Castle,CircleHelp,Coins,Crown,Eye,Factory,Feather,Flag,FlaskConical,Flame,Gauge,Gavel,Ghost,Gift,GraduationCap,HandCoins,Handshake,HeartHandshake,Hospital,Landmark,Leaf,Lock,Mail,Medal,Megaphone,Microscope,Moon,Mountain,PiggyBank,Plane,Plug,Radar,Receipt,Rocket,Save,Scale,Shield,Siren,Skull,Smile,Snowflake,Sparkles,Star,Swords,Target,TrendingDown,TrendingUp,Trophy,Users,Vote,X,Zap,type LucideIcon} from 'lucide-react';
import type {GameSnapshot} from './useGame';
import {playSound} from './sound';
import {gameTime} from './economy';
import './achievements.css';

/**
 * Succès du joueur : calculés dans l’interface à partir de l’état du jeu,
 * conservés dans le navigateur pour toutes les parties.
 * Chaque succès appartient à une branche et peut suivre un succès parent (`after`) :
 * la vitrine les affiche sous forme d’arbre de progression.
 */
type Check=(g:GameSnapshot,player:string)=>boolean;
export type BranchId='mandat'|'opinion'|'economie'|'finances'|'diplomatie'|'europe'|'guerre'|'armee'|'societe'|'energie'|'science'|'institutions'|'secrets';
export type Achievement={id:string;title:string;description:string;icon:LucideIcon;branch:BranchId;after?:string;secret?:boolean;check:Check};
export const branches:{id:BranchId;label:string;icon:LucideIcon}[]=[
  {id:'mandat',label:'Mandat',icon:CalendarClock},{id:'opinion',label:'Opinion',icon:Smile},{id:'economie',label:'Économie',icon:TrendingUp},
  {id:'finances',label:'Finances',icon:PiggyBank},{id:'diplomatie',label:'Diplomatie',icon:Handshake},{id:'europe',label:'Europe',icon:Star},
  {id:'guerre',label:'Guerre',icon:Swords},{id:'armee',label:'Armée',icon:Shield},{id:'societe',label:'Société',icon:Users},
  {id:'energie',label:'Énergie',icon:Zap},{id:'science',label:'Science',icon:FlaskConical},{id:'institutions',label:'Institutions',icon:Landmark},
  {id:'secrets',label:'Mystères',icon:CircleHelp},
];

const day=24,year=24*365;
const count=<T,>(list:T[]|undefined|null,f:(x:T)=>boolean)=>(list??[]).filter(f).length;
const rel=(g:GameSnapshot)=>g.nation?.relations??[];
const ops=(g:GameSnapshot)=>g.nation?.operations;
const myCampaigns=(g:GameSnapshot,p:string)=>(ops(g)?.campaigns??[]).filter(c=>c.a===p||c.b===p);
const conquests=(g:GameSnapshot,p:string)=>count(g.nation?.controls,c=>c.owner===p&&c.original!==p);
const cities=(g:GameSnapshot,p:string)=>count(ops(g)?.cities,c=>c.controlled_by===p&&c.country!==p);
const debtCut=(g:GameSnapshot,points:number)=>!!g.economy&&g.economy.debt_ratio<=g.economy.profile.debt_ratio-points;
const meetings=(g:GameSnapshot)=>count(g.nation?.meetings,m=>m.status==='completed');
const adoptedBills=(g:GameSnapshot)=>count(g.nation?.bills,b=>b.status==='adopted');
const doneProjects=(g:GameSnapshot)=>count(g.nation?.grid?.projects,p=>p.status==='completed');
const techs=(g:GameSnapshot)=>g.nation?.development?.completed.length??0;
const settledStrikes=(g:GameSnapshot)=>count(g.nation?.society?.strikes,s=>s.status==='settled');
const coalition=(g:GameSnapshot)=>(g.nation?.parties??[]).filter(p=>p.coalition);
/** Date de jeu : le jour de départ du scénario (1er janvier 2026 par défaut) à minuit UTC. */
const gameDate=(g:GameSnapshot)=>new Date(gameTime(g.elapsed_hours));

type Row=[id:string,title:string,description:string,icon:LucideIcon,check:Check,after?:string];
const branch=(id:BranchId,rows:Row[])=>rows.map(([key,title,description,icon,check,after]):Achievement=>({id:key,title,description,icon,check,after,branch:id,secret:id==='secrets'}));

export const achievements:Achievement[]=[
  ...branch('mandat',[
    ['first-step','Premier jour','Commencer une partie.',Flag,g=>!!g.has_game],
    ['week','Bizutage réussi','Tenir une semaine au pouvoir.',CalendarClock,g=>g.elapsed_hours>=day*7,'first-step'],
    ['month','Premier mois','Tenir un mois au pouvoir.',CalendarClock,g=>g.elapsed_hours>=day*30,'week'],
    ['semester','Cap des six mois','Gouverner pendant six mois.',CalendarClock,g=>g.elapsed_hours>=day*182,'month'],
    ['year','Bilan annuel','Gouverner pendant un an.',CalendarClock,g=>g.elapsed_hours>=year,'semester'],
    ['two-years','Mi-mandat','Gouverner pendant deux ans.',CalendarClock,g=>g.elapsed_hours>=year*2,'year'],
    ['five-years','Quinquennat','Gouverner pendant cinq ans.',Landmark,g=>g.elapsed_hours>=year*5,'two-years'],
    ['decade','Décennie au pouvoir','Gouverner pendant dix ans.',Medal,g=>g.elapsed_hours>=year*10,'five-years'],
    ['twenty-years','Vingt ans de règne','Gouverner pendant vingt ans.',Castle,g=>g.elapsed_hours>=year*20,'decade'],
    ['forty-years','Inamovible','Gouverner pendant quarante ans.',Mountain,g=>g.elapsed_hours>=year*40,'twenty-years'],
    ['speed-24','Accélérer l’histoire','Faire défiler une journée par seconde.',Gauge,g=>g.running&&g.speed>=24,'first-step'],
    ['fast-forward','Le temps file','Lancer la simulation à la vitesse maximale.',Gauge,g=>g.running&&g.speed>=168,'speed-24'],
    ['saved','Archiviste','Sauvegarder une partie.',Save,g=>g.saved&&g.last_saved_hour!=null,'first-step'],
    ['big-country','Géant démographique','Gouverner un pays de plus de 100 millions d’habitants.',Users,g=>(g.country?.population??0)>=100e6,'first-step'],
    ['small-country','Petit mais costaud','Gouverner un pays de moins de 5 millions d’habitants.',Feather,g=>!!g.country&&g.country.population<5e6,'first-step'],
  ]),
  ...branch('opinion',[
    ['pop-50','Apprécié','Atteindre 50 % de popularité.',Smile,g=>(g.nation?.popularity??0)>=50],
    ['popular','Chouchou de la nation','Atteindre 70 % de popularité.',Smile,g=>(g.nation?.popularity??0)>=70,'pop-50'],
    ['pop-80','Idole des foules','Atteindre 80 % de popularité.',Star,g=>(g.nation?.popularity??0)>=80,'popular'],
    ['pop-90','Unanimité','Atteindre 90 % de popularité.',Crown,g=>(g.nation?.popularity??0)>=90,'pop-80'],
    ['propaganda','Communication maîtrisée','Lancer une campagne de communication nationale.',Megaphone,g=>!!g.nation?.political?.campaign,'pop-50'],
    ['stab-60','Pays apaisé','Atteindre 60 % de stabilité.',Shield,g=>(g.nation?.stability??0)>=60],
    ['stable','Main de fer, gant de velours','Atteindre 85 % de stabilité.',Shield,g=>(g.nation?.stability??0)>=85,'stab-60'],
    ['stab-95','Roc de stabilité','Atteindre 95 % de stabilité.',Mountain,g=>(g.nation?.stability??0)>=95,'stable'],
    ['trust-70','Confiance retrouvée','Porter la confiance sociale à 70.',HeartHandshake,g=>(g.nation?.society?.trust??0)>=70,'stab-60'],
    ['liberties','Patrie des libertés','Porter l’indice des libertés à 85.',Feather,g=>(g.nation?.institutions?.liberties??0)>=85],
    ['integrity','Mains propres','Porter l’intégrité des institutions à 85.',Scale,g=>(g.nation?.institutions?.integrity??0)>=85,'liberties'],
  ]),
  ...branch('economie',[
    ['growth-2','Reprise','Afficher une croissance d’au moins 2 %.',TrendingUp,g=>(g.economy?.growth??0)>=2],
    ['growth','Les Trente Glorieuses','Afficher une croissance d’au moins 4 %.',TrendingUp,g=>(g.economy?.growth??0)>=4,'growth-2'],
    ['growth-6','Miracle économique','Afficher une croissance d’au moins 6 %.',Rocket,g=>(g.economy?.growth??0)>=6,'growth'],
    ['growth-9','Économie tigre','Afficher une croissance d’au moins 9 %.',Flame,g=>(g.economy?.growth??0)>=9,'growth-6'],
    ['real-10','Décollage','Augmenter le PIB réel de 10 % depuis le début.',TrendingUp,g=>(g.economy?.real_growth_since_start??0)>=10,'growth-2'],
    ['real-25','Émergence','Augmenter le PIB réel de 25 % depuis le début.',TrendingUp,g=>(g.economy?.real_growth_since_start??0)>=25,'real-10'],
    ['real-50','Puissance économique','Augmenter le PIB réel de 50 % depuis le début.',Building2,g=>(g.economy?.real_growth_since_start??0)>=50,'real-25'],
    ['inflation-target','Gardien des prix','Tenir l’inflation entre 1,5 % et 2,5 %.',Target,g=>!!g.economy&&g.economy.inflation>=1.5&&g.economy.inflation<=2.5,'growth-2'],
    ['unemp-7','Embellie sur l’emploi','Faire passer le chômage sous 7 %.',Briefcase,g=>!!g.economy&&g.economy.unemployment<7],
    ['full-employment','Plein emploi','Faire passer le chômage sous 4 %.',Briefcase,g=>!!g.economy&&g.economy.unemployment<4,'unemp-7'],
    ['unemp-2','Pénurie de bras','Faire passer le chômage sous 2 %.',Users,g=>!!g.economy&&g.economy.unemployment<2,'full-employment'],
    ['ppi-110','Pouvoir d’achat','Porter l’indice de pouvoir d’achat à 110.',Coins,g=>(g.economy?.purchasing_power_index??0)>=110,'unemp-7'],
    ['ppi-130','Classe moyenne triomphante','Porter l’indice de pouvoir d’achat à 130.',Coins,g=>(g.economy?.purchasing_power_index??0)>=130,'ppi-110'],
  ]),
  ...branch('finances',[
    ['debt-5','Rigueur','Réduire la dette de 5 points de PIB par rapport au départ.',TrendingDown,g=>debtCut(g,5)],
    ['deleverage','Bon père de famille','Réduire la dette de 10 points de PIB par rapport au départ.',TrendingDown,g=>debtCut(g,10),'debt-5'],
    ['debt-25','Désendettement historique','Réduire la dette de 25 points de PIB par rapport au départ.',TrendingDown,g=>debtCut(g,25),'deleverage'],
    ['debt-30','Finances saines','Ramener la dette sous 30 % du PIB.',PiggyBank,g=>!!g.economy&&g.economy.debt_ratio<=30,'deleverage'],
    ['debt-free','Zéro dette','Ramener la dette sous 5 % du PIB.',PiggyBank,g=>!!g.economy&&g.economy.debt_ratio<=5,'debt-30'],
    ['primary','Solde primaire positif','Dégager un solde primaire positif.',Scale,g=>(g.economy?.accounts.primary_balance??-1)>0],
    ['balance','Budget à l’équilibre','Équilibrer le budget, intérêts compris.',Scale,g=>(g.economy?.accounts.balance??-1)>=0,'primary'],
    ['surplus-year','Exercice excédentaire','Clore une année budgétaire en excédent.',Banknote,g=>(g.economy?.completed_years??[]).some(y=>y.receipts>=y.spending+y.interest),'balance'],
    ['closed-year','Premier budget clos','Clore une première année budgétaire.',Receipt,g=>(g.economy?.completed_years.length??0)>=1],
    ['closed-5','Cinq lois de finances','Clore cinq années budgétaires.',Receipt,g=>(g.economy?.completed_years.length??0)>=5,'closed-year'],
    ['budget-bill','Loi de finances adoptée','Faire adopter un budget par le Parlement.',Vote,g=>adoptedBills(g)>=1],
    ['budget-bills-5','Rodé au budget','Faire adopter cinq budgets par le Parlement.',Vote,g=>adoptedBills(g)>=5,'budget-bill'],
    ['custom-tax','Inventeur fiscal','Créer un impôt sur mesure.',Coins,g=>(g.economy?.policy.custom_taxes.length??0)>=1],
    ['bond','Appel aux marchés','Émettre un emprunt d’État.',HandCoins,g=>(g.nation?.bonds.length??0)>=1],
    ['bond-repaid','Bon payeur','Rembourser un emprunt à échéance.',HandCoins,g=>(g.nation?.bonds??[]).some(b=>b.status==='repaid'),'bond'],
  ]),
  ...branch('diplomatie',[
    ['handshake','Poignée de main','Mener un entretien diplomatique jusqu’au bout.',Handshake,g=>meetings(g)>=1],
    ['meetings-10','Globe-trotter','Mener dix entretiens.',Plane,g=>meetings(g)>=10,'handshake'],
    ['meetings-30','Diplomate chevronné','Mener trente entretiens.',Plane,g=>meetings(g)>=30,'meetings-10'],
    ['trade-1','Premier accord','Signer un accord commercial.',Handshake,g=>count(rel(g),r=>r.trade_agreement)>=1,'handshake'],
    ['trade','Libre-échangiste','Signer trois accords commerciaux.',Handshake,g=>count(rel(g),r=>r.trade_agreement)>=3,'trade-1'],
    ['trade-10','Mondialisation heureuse','Signer dix accords commerciaux.',Handshake,g=>count(rel(g),r=>r.trade_agreement)>=10,'trade'],
    ['ally','Jamais seul','Conclure une alliance.',HeartHandshake,g=>rel(g).some(r=>r.alliance),'handshake'],
    ['bloc','Chef de bloc','Compter cinq alliés.',HeartHandshake,g=>count(rel(g),r=>r.alliance)>=5,'ally'],
    ['ally-10','Hégémon','Compter dix alliés.',Crown,g=>count(rel(g),r=>r.alliance)>=10,'bloc'],
    ['friend','Meilleurs amis','Porter la confiance d’un pays à 90.',Smile,g=>rel(g).some(r=>r.trust>=90),'handshake'],
    ['sanction','Embargo','Imposer des sanctions à un pays.',Gavel,g=>rel(g).some(r=>r.sanctions),'handshake'],
    ['deal','Marchandage','Conclure un marché diplomatique.',Scale,g=>(g.nation?.diplomacy?.deals.length??0)>=1,'handshake'],
    ['deals-5','Maître négociateur','Conclure cinq marchés diplomatiques.',Scale,g=>(g.nation?.diplomacy?.deals.length??0)>=5,'deal'],
    ['pact','Pacte de non-agression','Signer un pacte avec un autre pays.',Feather,(g,p)=>(g.nation?.diplomacy?.pacts??[]).some(x=>x.a===p||x.b===p),'deal'],
    ['summit','Sommet international','Participer à un sommet international.',Users,(g,p)=>(g.nation?.diplomacy?.summits??[]).some(s=>s.participants.includes(p)),'handshake'],
    ['summit-votes','Voix qui compte','Voter cinq résolutions en sommet.',Vote,g=>(g.nation?.diplomacy?.summits??[]).flatMap(s=>s.resolutions).filter(r=>r.player_vote).length>=5,'summit'],
  ]),
  ...branch('europe',[
    ['eu-candidate','Destin européen','Être candidat ou membre de l’Union européenne.',Star,g=>['candidate','member'].includes(g.nation?.europe?.status??'')],
    ['eu-member','Citoyen européen','Être membre de l’Union européenne.',Star,g=>!!g.nation?.europe?.member,'eu-candidate'],
    ['eu-euro','Monnaie unique','Faire partie de la zone euro.',Coins,g=>!!g.nation?.europe?.euro,'eu-member'],
    ['europe','Europhile','Faire adopter un programme européen.',Sparkles,g=>!!g.nation?.europe?.member&&(g.nation.europe.programmes||[]).length>0,'eu-member'],
    ['eu-programmes-3','Pluie de fonds','Obtenir trois programmes européens.',Sparkles,g=>(g.nation?.europe?.programmes.length??0)>=3,'europe'],
    ['eu-net','Bénéficiaire net','Recevoir de l’Union plus que vous ne lui versez.',Banknote,g=>{const e=g.nation?.europe;return !!e&&e.total_receipts>0&&e.total_receipts>e.total_contribution;},'europe'],
    ['eu-lobby','Lobbyiste','Faire pression sur un État membre.',Megaphone,g=>(g.nation?.europe?.members??[]).some(m=>m.lobbying>0),'eu-member'],
    ['eu-influence','Poids lourd de Bruxelles','Porter votre influence européenne à 80.',Building2,g=>(g.nation?.europe?.influence??0)>=80,'eu-lobby'],
    ['eu-proposal','Législateur européen','Faire adopter une proposition au Conseil.',Gavel,g=>(g.nation?.europe?.proposals??[]).some(x=>x.status==='adopted'),'eu-lobby'],
    ['eu-sanctions','Front commun','Obtenir des sanctions européennes communes.',Shield,g=>(g.nation?.europe?.common_sanctions.length??0)>0,'eu-proposal'],
  ]),
  ...branch('guerre',[
    ['war','Le sort des armes','Être engagé dans une guerre.',Swords,(g,p)=>myCampaigns(g,p).some(c=>c.active)],
    ['wars-3','Va-t-en-guerre','Mener trois guerres.',Flame,(g,p)=>myCampaigns(g,p).length>=3,'war'],
    ['conquest','Nouvelle frontière','Contrôler une région étrangère.',Flag,(g,p)=>conquests(g,p)>=1,'war'],
    ['conquest-3','Expansion','Contrôler trois régions étrangères.',Flag,(g,p)=>conquests(g,p)>=3,'conquest'],
    ['conqueror','Conquérant','Contrôler dix régions étrangères.',Trophy,(g,p)=>conquests(g,p)>=10,'conquest-3'],
    ['conquest-25','Empire en marche','Contrôler vingt-cinq régions étrangères.',Castle,(g,p)=>conquests(g,p)>=25,'conqueror'],
    ['conquest-50','Domination continentale','Contrôler cinquante régions étrangères.',Crown,(g,p)=>conquests(g,p)>=50,'conquest-25'],
    ['city','Prise de ville','Prendre le contrôle d’une ville étrangère.',Building2,(g,p)=>cities(g,p)>=1,'war'],
    ['city-5','Preneur de villes','Contrôler cinq villes étrangères.',Building2,(g,p)=>cities(g,p)>=5,'city'],
    ['surrender','Capitulation ennemie','Obtenir la capitulation d’un adversaire.',Flag,(g,p)=>myCampaigns(g,p).some(c=>!!c.capitulated&&c.capitulated!==p),'war'],
    ['strike','Frappe à distance','Lancer une frappe de missiles.',Target,(g,p)=>count(ops(g)?.missions,m=>m.actor===p)>=1,'war'],
    ['strikes-20','Pluie de feu','Lancer vingt frappes de missiles.',Bomb,(g,p)=>count(ops(g)?.missions,m=>m.actor===p)>=20,'strike'],
    ['interception','Bouclier antimissile','Intercepter dix missiles ennemis.',Radar,(g,p)=>(ops(g)?.missions??[]).filter(m=>m.target_country===p).reduce((s,m)=>s+m.intercepted,0)>=10,'war'],
    ['ally-call','Appel aux armes','Obtenir le soutien d’un allié dans une guerre.',HeartHandshake,(g,p)=>(g.nation?.alliances?.calls??[]).some(c=>c.requester===p&&c.status==='accepted'),'war'],
    ['peace','Artisan de paix','Terminer une guerre et revenir à la paix.',Handshake,(g,p)=>{const mine=myCampaigns(g,p);return mine.length>0&&mine.some(c=>!c.active)&&!mine.some(c=>c.active);},'war'],
    ['treaty','Traité de paix','Signer un traité de paix.',Feather,(g,p)=>(ops(g)?.treaties??[]).some(t=>t.status==='accepted'&&(t.a===p||t.b===p)),'peace'],
    ['treaty-land','Paix des vainqueurs','Imposer un traité qui vous cède des territoires.',Scale,(g,p)=>(ops(g)?.treaties??[]).some(t=>t.status==='accepted'&&t.proposer===p&&t.region_ids.length>0),'treaty'],
  ]),
  ...branch('armee',[
    ['army','Premier corps d’armée','Constituer une armée.',Shield,(g,p)=>count(ops(g)?.armies,a=>a.country===p)>=1],
    ['armies-5','État-major','Constituer cinq armées.',Medal,(g,p)=>count(ops(g)?.armies,a=>a.country===p)>=5,'army'],
    ['offensive','En avant !','Lancer une armée à l’offensive.',Swords,(g,p)=>(ops(g)?.armies??[]).some(a=>a.country===p&&!!a.offensive),'army'],
    ['doctrine','Doctrine offensive','Adopter une doctrine militaire agressive.',Flame,g=>g.nation?.military?.policy.doctrine==='aggressive','army'],
    ['reputation','Armée respectée','Porter la réputation militaire à 70.',Medal,g=>(g.nation?.military?.reputation??0)>=70,'army'],
    ['order','Commande d’armement','Passer une commande de matériel militaire.',Factory,g=>(g.nation?.military?.orders.length??0)>=1],
    ['orders-10','Complexe militaro-industriel','Passer dix commandes de matériel.',Factory,g=>(g.nation?.military?.orders.length??0)>=10,'order'],
    ['force-plan','Loi de programmation militaire','Activer un plan de forces.',BookOpen,g=>!!ops(g)?.force_plan?.active,'order'],
    ['factory','Usine d’armement','Faire tourner une usine d’armement.',Factory,(g,p)=>count(ops(g)?.factories,f=>f.country===p&&f.enabled)>=1,'order'],
    ['factories-5','Arsenal de la nation','Faire tourner cinq usines d’armement.',Factory,(g,p)=>count(ops(g)?.factories,f=>f.country===p&&f.enabled)>=5,'factory'],
    ['arms-sale','Marchand d’armes','Livrer des armes à un autre pays.',HandCoins,g=>(ops(g)?.arms_sales??[]).some(s=>s.status==='delivered'),'factory'],
    ['missiles-100','Dissuasion','Disposer de cent missiles.',Rocket,(g,p)=>(ops(g)?.arsenals??[]).some(a=>a.country===p&&a.missiles>=100),'factory'],
  ]),
  ...branch('societe',[
    ['strike-settled','Sortie de crise','Voir une grève se terminer.',Handshake,g=>settledStrikes(g)>=1],
    ['strikes-5','Dialogue social','Voir cinq grèves se terminer.',Users,g=>settledStrikes(g)>=5,'strike-settled'],
    ['reform','Réformateur','Faire adopter une réforme sociale.',Gavel,g=>g.nation?.society?.reform?.status==='adopted'],
    ['hospital','Urgences désengorgées','Ramener l’attente à l’hôpital sous 7 jours.',Hospital,g=>(g.nation?.society?.waiting_days??99)<=7],
    ['hospital-access','Santé pour tous','Porter l’accès aux soins à 95.',Hospital,g=>(g.nation?.society?.hospital_access??0)>=95,'hospital'],
    ['prisons','Prisons apaisées','Ramener l’occupation des prisons sous 95 %.',Scale,g=>{const p=g.nation?.presidency?.prisons;return !!p?.initialized&&p.occupancy>0&&p.occupancy<=95;}],
    ['inbox','Bureau bien tenu','Classer vingt notes de vos conseillers.',Mail,g=>count(g.nation?.presidency?.inbox,i=>i.status==='archived')>=20],
  ]),
  ...branch('energie',[
    ['plant','Premier chantier','Mettre en service une centrale.',Plug,g=>doneProjects(g)>=1],
    ['plants-5','Bâtisseur','Mettre en service cinq centrales.',Building2,g=>doneProjects(g)>=5,'plant'],
    ['plants-15','Grands travaux','Mettre en service quinze centrales.',Building2,g=>doneProjects(g)>=15,'plants-5'],
    ['nuclear','Fils de l’atome','Produire au moins 50 % de l’électricité grâce au nucléaire.',Atom,g=>(g.nation?.energy.nuclear_share??0)>=50,'plant'],
    ['green','Transition verte','Produire au moins 50 % d’électricité renouvelable.',Leaf,g=>(g.nation?.energy.renewable_share??0)>=50,'plant'],
    ['green-80','Pays décarboné','Produire au moins 80 % d’électricité renouvelable.',Leaf,g=>(g.nation?.energy.renewable_share??0)>=80,'green'],
    ['export','Exportateur d’électricité','Vendre de l’électricité à l’étranger.',Zap,g=>(g.nation?.grid?.exports??0)>0,'plant'],
    ['no-blackout','Lumière partout','Passer un an sans aucune coupure de courant.',Zap,g=>g.elapsed_hours>=year&&!!g.nation?.grid?.initialized&&g.nation.grid.blackout_hours===0],
  ]),
  ...branch('science',[
    ['tech-1','Eurêka','Terminer une recherche.',FlaskConical,g=>techs(g)>=1],
    ['tech-5','Laboratoire national','Terminer cinq recherches.',Microscope,g=>techs(g)>=5,'tech-1'],
    ['tech-15','Société du savoir','Terminer quinze recherches.',Microscope,g=>techs(g)>=15,'tech-5'],
    ['tech-30','Avant-garde','Terminer trente recherches.',Rocket,g=>techs(g)>=30,'tech-15'],
    ['tier-3','Technologie de pointe','Terminer une recherche de niveau 3.',Atom,g=>{const d=g.nation?.development;return !!d&&d.catalog.some(t=>t.tier>=3&&d.completed.includes(t.id));},'tech-5'],
    ['branch-done','Spécialiste','Terminer toutes les recherches d’une branche.',Trophy,g=>{const d=g.nation?.development;if(!d)return false;const names=[...new Set(d.catalog.map(t=>t.branch))];return names.some(b=>d.catalog.filter(t=>t.branch===b).every(t=>d.completed.includes(t.id)));},'tier-3'],
    ['education','Excellence scolaire','Porter la qualité de l’enseignement à 80.',GraduationCap,g=>(g.nation?.development?.education.quality??0)>=80],
    ['programs','Grand plan éducatif','Lancer trois programmes éducatifs.',BookOpen,g=>(g.nation?.development?.education.programs.length??0)>=3,'education'],
  ]),
  ...branch('institutions',[
    ['cabinet','Majorité trouvée','Faire investir un gouvernement par le Parlement.',Landmark,g=>g.nation?.institutions?.government==='active'&&g.nation.institutions.president!=='removed'],
    ['confidence','Confiance renouvelée','Obtenir la confiance du Parlement.',Vote,g=>(g.nation?.institutions?.motions??[]).some(m=>m.kind==='confidence'&&m.status==='adopted'),'cabinet'],
    ['censure-beaten','Censure repoussée','Survivre à une motion de censure.',Shield,g=>(g.nation?.institutions?.motions??[]).some(m=>(m.kind==='censure'||m.kind==='executive_censure')&&m.status==='rejected'),'cabinet'],
    ['coalition','Coalition arc-en-ciel','Gouverner avec trois partis en coalition.',Users,g=>coalition(g).length>=3,'cabinet'],
    ['majority','Majorité absolue','Réunir plus de la moitié des sièges dans votre coalition.',Landmark,g=>{const all=(g.nation?.parties??[]).reduce((s,p)=>s+p.seats,0);return all>0&&coalition(g).reduce((s,p)=>s+p.seats,0)*2>all;},'coalition'],
    ['election','Verdict des urnes','Aller au bout d’une élection.',Vote,g=>count(g.nation?.institutions?.elections,e=>e.status==='completed')>=1],
    ['elections-3','Démocrate éprouvé','Aller au bout de trois élections.',Vote,g=>count(g.nation?.institutions?.elections,e=>e.status==='completed')>=3,'election'],
  ]),
  ...branch('secrets',[
    ['crown','Couronnement','Changer de régime pour une monarchie ou un empire.',Crown,g=>['absolute_monarchy','empire'].includes(g.nation?.counterpowers?.regime||'republic')],
    ['removed','Sortie par la petite porte','Être destitué par le Parlement.',Award,g=>g.nation?.institutions?.president==='removed'],
    ['renamed','Nouveau nom, nouvelle ère','Rebaptiser votre pays.',Sparkles,g=>{const name=g.nation?.counterpowers?.country_name;return !!name&&name!==g.country?.name;}],
    ['forced','Passage en force','Imposer un texte sans vote du Parlement.',Gavel,g=>g.nation?.political?.last_force!=null],
    ['eliminate','Accident regrettable','Faire disparaître un opposant.',Skull,g=>(g.nation?.political?.investigations.length??0)>0],
    ['exposed','Pris la main dans le sac','Voir votre propagande dévoilée par la presse.',Eye,g=>!!g.nation?.political?.campaign?.exposed],
    ['big-brother','Big Brother','Faire tomber l’indice des libertés sous 15.',Eye,g=>!!g.nation?.institutions&&g.nation.institutions.liberties<=15],
    ['revolt','Le peuple gronde','Affronter une révolte populaire.',Flame,g=>(g.nation?.counterpowers?.revolts.length??0)>0],
    ['blocked','Pays à l’arrêt','Subir cinq grèves en même temps.',Siren,g=>count(g.nation?.society?.strikes,s=>s.status==='active')>=5],
    ['default','Banqueroute','Faire défaut sur la dette de l’État.',Skull,g=>!!g.economy&&(!!g.economy.credit_blocked||(g.economy.arrears??0)>0)],
    ['debt-200','Cavalerie budgétaire','Laisser la dette dépasser 200 % du PIB.',TrendingDown,g=>(g.economy?.debt_ratio??0)>=200],
    ['hyperinflation','Planche à billets','Laisser l’inflation dépasser 30 %.',Banknote,g=>(g.economy?.inflation??0)>=30],
    ['deflation','Spirale déflationniste','Faire tomber l’inflation sous −1 %.',Snowflake,g=>!!g.economy&&g.economy.inflation<-1],
    ['depression','Grande Dépression','Laisser le chômage dépasser 25 %.',Ghost,g=>(g.economy?.unemployment??0)>=25],
    ['unpopular','Persona non grata','Tomber à 5 % de popularité.',Ghost,g=>!!g.nation&&g.nation.popularity<=5],
    ['blackout','Retour à la bougie','Cumuler 48 heures de coupures de courant.',Moon,g=>(g.nation?.grid?.blackout_hours??0)>=48],
    ['surrendered','Drapeau blanc','Capituler face à un ennemi.',Flag,(g,p)=>myCampaigns(g,p).some(c=>c.capitulated===p)],
    ['lost-land','Amputation','Perdre le contrôle d’une de vos régions.',Mountain,(g,p)=>(g.nation?.controls??[]).some(c=>c.original===p&&c.owner!==p)],
    ['eu-exit','Larguer les amarres','Quitter l’Union européenne.',Plane,g=>g.nation?.europe?.status==='withdrawn'],
    ['baby-boom','Baby-boom','Voir les naissances doubler les décès sur un an.',Baby,g=>{const d=g.nation?.demography;return !!d&&d.annual_deaths>0&&d.annual_births>=d.annual_deaths*2;}],
    ['christmas','Joyeux Noël, Président','Gouverner le jour de Noël.',Gift,g=>{const d=gameDate(g);return g.elapsed_hours>0&&d.getUTCMonth()===11&&d.getUTCDate()===25;}],
    ['night-owl','Insomniaque','Gouverner entre 2 h et 5 h du matin, pour de vrai.',Moon,g=>{const h=new Date().getHours();return g.running&&h>=2&&h<5;}],
  ]),
];

export type Unlocked=Record<string,{at:string;country:string}>;
const STORAGE='gamegpt-achievements';
export function readUnlocked():Unlocked{try{const v=JSON.parse(localStorage.getItem(STORAGE)||'{}');return v&&typeof v==='object'?v:{};}catch{return {};}}
function writeUnlocked(v:Unlocked){try{localStorage.setItem(STORAGE,JSON.stringify(v));}catch{/* stockage indisponible */}}

/** Vérifie les succès à chaque nouvel état du jeu et renvoie ceux qui viennent d’être obtenus. */
export function useAchievements(game:GameSnapshot|null){
  const [fresh,setFresh]=useState<Achievement[]>([]);
  const lastRevision=useRef('');
  useEffect(()=>{
    const player=game?.country?.code;
    if(!game?.has_game||!player)return;
    const key=`${game.engine_id}-${game.revision}-${game.running}-${game.speed}`;
    if(key===lastRevision.current)return;lastRevision.current=key;
    const unlocked=readUnlocked();
    const earned=achievements.filter(a=>!unlocked[a.id]&&(()=>{try{return a.check(game,player);}catch{return false;}})());
    if(!earned.length)return;
    const at=new Date().toISOString();
    for(const a of earned)unlocked[a.id]={at,country:game.country?.name||player};
    writeUnlocked(unlocked);
    playSound('triumph',.7);
    setFresh(list=>[...list,...earned]);
  },[game]);
  const dismiss=(id:string)=>setFresh(list=>list.filter(a=>a.id!==id));
  return {fresh,dismiss};
}

/** Bandeaux « Succès débloqué » empilés en haut de l’écran, retirés automatiquement. */
export function AchievementToasts({fresh,dismiss}:{fresh:Achievement[];dismiss:(id:string)=>void}){
  const shown=fresh.slice(0,3);
  useEffect(()=>{
    const first=shown[0];if(!first)return;
    const timer=setTimeout(()=>dismiss(first.id),5500);return()=>clearTimeout(timer);
  },[shown[0]?.id]);
  if(!shown.length)return null;
  return <div className="achievement-toasts" aria-live="polite">{shown.map(a=>{const Icon=a.icon;return <div key={a.id} className="achievement-toast" role="status">
    <span className="achievement-medal"><Icon size={22}/></span>
    <span><small>{a.secret?'Succès mystère débloqué':'Succès débloqué'}</small><strong>{a.title}</strong><em>{a.description}</em></span>
    <button aria-label="Fermer" onClick={()=>dismiss(a.id)}><X size={15}/></button>
  </div>;})}</div>;
}

const date=(iso:string)=>new Intl.DateTimeFormat('fr-FR',{dateStyle:'medium'}).format(new Date(iso));
const ring=(done:number,total:number)=>({['--p' as string]:total?done/total*100:0}) as CSSProperties;

/* ---- Carte des succès ----
   Toutes les branches sur une même carte, comme un arbre de technologies :
   une ligne par thème, chaque succès est une tuile reliée à celui qui le débloque. */
const COL=132,ROW=104,TILE=54,MYSTERY_COLS=10;
type Spot={a:Achievement;x:number;y:number};
type Lane={id:BranchId;spots:Spot[];links:[Spot,Spot][];cols:number;rows:number};
const depth=(a:Achievement,tree:Map<string,Achievement[]>):number=>1+Math.max(0,...(tree.get(a.id)??[]).map(c=>depth(c,tree)));

/** Disposition d’une branche : la suite la plus longue continue tout droit, les autres successeurs ouvrent une nouvelle ligne. */
function layoutLane(id:BranchId,list:Achievement[]):Lane{
  if(id==='secrets'){const spots=list.map((a,i)=>({a,x:i%MYSTERY_COLS,y:Math.floor(i/MYSTERY_COLS)}));return {id,spots,links:[],cols:Math.min(MYSTERY_COLS,list.length),rows:Math.ceil(list.length/MYSTERY_COLS)};}
  const ids=new Set(list.map(a=>a.id)),tree=new Map<string,Achievement[]>();
  for(const a of list)if(a.after&&ids.has(a.after))tree.set(a.after,[...(tree.get(a.after)??[]),a]);
  const spots:Spot[]=[],links:[Spot,Spot][]=[];let row=0;
  const place=(a:Achievement,x:number):Spot=>{
    const kids=[...(tree.get(a.id)??[])].sort((p,q)=>depth(q,tree)-depth(p,tree));
    if(!kids.length){const s={a,x,y:row++};spots.push(s);return s;}
    const placed=kids.map(k=>place(k,x+1));const s={a,x,y:placed[0].y};spots.push(s);
    for(const k of placed)links.push([s,k]);return s;
  };
  for(const r of list.filter(a=>!a.after||!ids.has(a.after)))place(r,0);
  return {id,spots,links,cols:Math.max(1,...spots.map(s=>s.x+1)),rows:Math.max(1,row)};
}

type State='unlocked'|'available'|'sealed'|'mystery';
const stateOf=(a:Achievement,unlocked:Unlocked):State=>unlocked[a.id]?'unlocked':a.secret?'mystery':a.after&&!unlocked[a.after]&&achievements.some(p=>p.id===a.after&&p.branch===a.branch)?'sealed':'available';

/** Vitrine des succès, ouverte depuis l’écran titre : une carte unique, déplaçable à la souris. */
export function AchievementGallery(){
  const [unlocked]=useState(readUnlocked);
  const [focus,setFocus]=useState<Achievement|null>(null);
  const view=useRef<HTMLDivElement>(null);
  const drag=useRef<{x:number;y:number;left:number;top:number}|null>(null);
  const lanes=useMemo(()=>branches.map(b=>layoutLane(b.id,achievements.filter(a=>a.branch===b.id))),[]);
  const stats=useMemo(()=>Object.fromEntries(branches.map(b=>{const list=achievements.filter(a=>a.branch===b.id);return [b.id,{total:list.length,done:list.filter(a=>unlocked[a.id]).length}];})) as Record<BranchId,{total:number;done:number}>,[unlocked]);
  const count=achievements.filter(a=>unlocked[a.id]).length;
  const go=(id:BranchId)=>{const lane=view.current?.querySelector<HTMLElement>(`[data-lane="${id}"]`);if(lane&&view.current)view.current.scrollTo({top:lane.offsetTop-8,left:0,behavior:'smooth'});};
  const shown=focus??null,shownState=shown?stateOf(shown,unlocked):null,got=shown?unlocked[shown.id]:undefined;
  const parent=shown?.after?achievements.find(a=>a.id===shown.after):undefined;
  return <div className="achievement-gallery">
    <div className="achievement-progress">
      <span><strong>{count}</strong> / {achievements.length} succès<span className="ach-secret-count"><CircleHelp size={13}/> {stats.secrets.done} / {stats.secrets.total} mystères</span></span>
      <i><b style={{width:`${count/achievements.length*100}%`}}/></i>
    </div>
    <nav className="ach-jump" aria-label="Aller à une branche">{branches.map(b=>{const s=stats[b.id];const Icon=b.icon;return <button key={b.id} className={s.done===s.total?'complete':''} onClick={()=>go(b.id)} title={`${b.label} · ${s.done} / ${s.total}`}>
      <span className="ach-ring" style={ring(s.done,s.total)}><Icon size={13}/></span>{b.label}
    </button>;})}</nav>
    <div className="ach-map" ref={view} tabIndex={0} aria-label="Carte des succès"
      onPointerDown={event=>{if(event.button!==0||(event.target as HTMLElement).closest('.ach-tile'))return;const v=view.current!;drag.current={x:event.clientX,y:event.clientY,left:v.scrollLeft,top:v.scrollTop};v.setPointerCapture(event.pointerId);v.classList.add('dragging');}}
      onPointerMove={event=>{const d=drag.current,v=view.current;if(!d||!v)return;v.scrollLeft=d.left-(event.clientX-d.x);v.scrollTop=d.top-(event.clientY-d.y);}}
      onPointerUp={event=>{drag.current=null;view.current?.releasePointerCapture(event.pointerId);view.current?.classList.remove('dragging');}}>
      {lanes.map(lane=>{const info=branches.find(b=>b.id===lane.id)!;const s=stats[lane.id];const Icon=info.icon;const w=lane.cols*COL,h=lane.rows*ROW;
        const center=(p:Spot)=>({x:p.x*COL+COL/2,y:p.y*ROW+TILE/2+10});
        return <section key={lane.id} className={`ach-lane${lane.id==='secrets'?' mystery':''}`} data-lane={lane.id}>
          <header className={`ach-lane-head${s.total&&s.done===s.total?' complete':''}`}><span className="ach-ring" style={ring(s.done,s.total)}><Icon size={16}/></span><span><strong>{info.label}</strong><small>{s.done} / {s.total}</small></span></header>
          <div className="ach-lane-board" style={{width:w,height:h}}>
            <svg className="ach-links" width={w} height={h} aria-hidden>{lane.links.map(([p,c])=>{const a=center(p),b=center(c);const x1=a.x+TILE/2,x2=b.x-TILE/2,mid=(x1+x2)/2;const st=stateOf(c.a,unlocked);
              return <path key={c.a.id} className={st} d={a.y===b.y?`M${x1} ${a.y}H${x2}`:`M${x1} ${a.y}C${mid} ${a.y} ${mid} ${b.y} ${x2} ${b.y}`}/>;})}</svg>
            {lane.spots.map(spot=>{const a=spot.a,st=stateOf(a,unlocked);const Icon=st==='unlocked'?a.icon:st==='sealed'?Lock:st==='mystery'?CircleHelp:a.icon;
              return <button key={a.id} type="button" className={`ach-tile ${st}${focus?.id===a.id?' focused':''}`} style={{left:spot.x*COL,top:spot.y*ROW}}
                onMouseEnter={()=>setFocus(a)} onFocus={()=>setFocus(a)} onClick={()=>setFocus(a)} aria-label={st==='mystery'?'Succès mystère':`${a.title} : ${a.description}`}>
                <span className="ach-tile-icon"><Icon size={22}/></span>
                <span className="ach-tile-name">{st==='mystery'?'???':a.title}</span>
              </button>;})}
          </div>
        </section>;})}
    </div>
    <div className={`ach-detail ${shownState??'empty'}`} aria-live="polite">
      {shown?<><span className="achievement-medal">{(()=>{const Icon=shownState==='mystery'?CircleHelp:shownState==='sealed'?Lock:shown.icon;return <Icon size={20}/>;})()}</span>
        <span><strong>{shownState==='mystery'?'Succès mystère':shown.title}</strong>
          <small>{shownState==='mystery'?'Continuez à jouer pour le découvrir.':shown.description}</small>
          <em>{got?`Obtenu le ${date(got.at)} avec ${got.country}`:shownState==='sealed'?`Débloquez d’abord « ${parent?.title??'le succès précédent'} ».`:shownState==='mystery'?'Caché':'À obtenir'}</em></span></>
        :<span><small>Survolez une tuile pour voir le succès. Faites glisser la carte pour la parcourir.</small></span>}
    </div>
  </div>;
}
