import type {EconomicPolicy} from './economy';

export const referenceAllocations:number[][]=[
  [65,25,10],[60,20,20],[35,35,30],[50,25,25],[55,30,15],
  [45,40,15],[45,35,20],[45,35,20],[45,35,20],
];
export function policyDraft(policy:EconomicPolicy):EconomicPolicy {
  return {...structuredClone(policy),custom_taxes:structuredClone(policy.custom_taxes||[]),sector_allocations:structuredClone(policy.sector_allocations||referenceAllocations)};
}
export type Sector = {
  index:number;title:string;minister:string;icon:'education'|'police'|'military'|'health'|'social'|'justice'|'infrastructure'|'research'|'environment';
  mission:string;programs:[string,string,string];descriptions:[string,string,string];
  impact:string;delay:string;benchmark:string;
};
export const sectors:Sector[]=[
  {index:2,title:'Éducation',minister:'Hugo Clairmont',icon:'education',mission:'Préparer les compétences et les générations futures.',
    programs:['Écoles primaires','Enseignement secondaire','Enseignement supérieur'],
    descriptions:['Enseignement de base, bâtiments scolaires et moyens pédagogiques.','Collèges, lycées, formation professionnelle et équipements.','Universités, formation avancée et capacités scientifiques.'],
    impact:'Les capacités éducatives contribuent progressivement à la productivité. Réduire un programme affaiblit ses moyens, même si le budget total reste stable.',delay:'Ajustement des capacités : 2 à 3,5 ans selon le programme.',benchmark:'Capacité éducative'},
  {index:4,title:'Police',minister:'Adrien Solenne',icon:'police',mission:'Répartir les moyens de sécurité et de protection civile.',
    programs:['Police de terrain','Enquêtes et renseignement','Secours et protection civile'],
    descriptions:['Présence locale, patrouilles et moyens d’intervention.','Investigation, formation spécialisée et équipements d’enquête.','Secours, réponse aux urgences et prévention des risques.'],
    impact:'Les trois capacités de sécurité suivent les moyens alloués. Ces indices représentent des moyens de service ; ils ne sont pas des taux de criminalité observés.',delay:'Ajustement des capacités : environ 4 à 9 mois.',benchmark:'Capacité de sécurité'},
  {index:3,title:'Militaire',minister:'Nora Belvaux',icon:'military',mission:'Choisir les priorités des forces armées.',
    programs:['Forces terrestres','Forces navales','Forces aériennes'],
    descriptions:['Formation, disponibilité du matériel et soutien des forces au sol.','Maintenance, préparation et soutien des moyens navals.','Entraînement, maintenance et disponibilité des moyens aériens.'],
    impact:'Les capacités militaires dépendent du financement de chaque branche. Elles représentent les moyens préparés dans le scénario ; elles influencent les campagnes territoriales et leurs pertes dans le modèle.',delay:'Ajustement des capacités : 9 à 18 mois.',benchmark:'Capacité militaire'},
  {index:1,title:'Santé',minister:'Maya Delcourt',icon:'health',mission:'Organiser les moyens de soins et de prévention.',
    programs:['Hôpitaux','Soins de proximité','Prévention'],
    descriptions:['Moyens hospitaliers, équipements et soins spécialisés.','Soins de première ligne, accès local et coordination.','Prévention, dépistage et actions de santé publique.'],
    impact:'Le financement agit sur les capacités de soins. La capacité du secteur contribue à la productivité dans le modèle.',delay:'Ajustement des capacités : environ 6 mois.',benchmark:'Capacité de soins'},
  {index:0,title:'Social',minister:'Émile Varenne',icon:'social',mission:'Financer la solidarité et les moyens de protection sociale.',
    programs:['Retraites','Allocations et solidarité','Accompagnement vers l’emploi'],
    descriptions:['Enveloppe fonctionnelle du système de retraite.','Enveloppe des aides sociales et de la solidarité.','Moyens d’accompagnement, de formation et d’insertion.'],
    impact:'Les dépenses entrent dans le budget public et la demande. Les allocations liées au chômage restent aussi soumises au stabilisateur automatique. Ces réglages ne changent pas un âge légal de retraite.',delay:'Ajustement des capacités : environ 6 mois.',benchmark:'Capacité de protection sociale'},
  {index:5,title:'Justice',minister:'Lina Vermeil',icon:'justice',mission:'Répartir les moyens du service public de la justice.',
    programs:['Tribunaux','Administration pénitentiaire','Accès au droit'],
    descriptions:['Fonctionnement des juridictions et traitement des dossiers.','Moyens des établissements, formation et accompagnement.','Aide juridique, accueil et accès aux démarches.'],
    impact:'Les capacités de chaque programme évoluent avec leur financement. Le programme Prisons fait évoluer les places du modèle sur trois ans ; les tribunaux influencent les sorties. Les chiffres pénitentiaires sont des hypothèses de jeu.',delay:'Ajustement des capacités : environ 6 mois.',benchmark:'Capacité judiciaire'},
  {index:6,title:'Infrastructures',minister:'Théo Montel',icon:'infrastructure',mission:'Entretenir et développer les réseaux de transport.',
    programs:['Routes et ouvrages','Réseau ferroviaire','Ports et aéroports'],
    descriptions:['Entretien des routes, ponts et ouvrages publics.','Maintenance et capacités du réseau ferroviaire.','Moyens des plateformes portuaires et aéroportuaires.'],
    impact:'Les capacités d’infrastructure contribuent à la productivité. Leur financement est comptabilisé dans les dépenses, avec effet sur le déficit et la dette.',delay:'Ajustement des capacités : environ 6 mois.',benchmark:'Capacité des réseaux'},
  {index:7,title:'Recherche',minister:'Inès Valcourt',icon:'research',mission:'Soutenir les capacités scientifiques et industrielles.',
    programs:['Recherche publique','Innovation industrielle','Formation et transfert technologique'],
    descriptions:['Laboratoires, recherche de long terme et moyens scientifiques.','Projets d’innovation, moyens industriels et développement.','Diffusion des connaissances et compétences techniques.'],
    impact:'Les capacités de recherche contribuent progressivement à la productivité. Les programmes s’ajustent sur plusieurs années.',delay:'Ajustement des capacités : 1,5 à 3 ans.',benchmark:'Capacité d’innovation'},
  {index:8,title:'Écologie',minister:'Sacha Doreval',icon:'environment',mission:'Choisir les priorités de transition et de protection du milieu.',
    programs:['Énergies renouvelables','Efficacité énergétique','Eau et biodiversité'],
    descriptions:['Moyens de développement et de soutien des renouvelables.','Rénovation et moyens d’amélioration de l’efficacité énergétique.','Gestion de l’eau, protection des milieux et biodiversité.'],
    impact:'Les moyens de chaque programme suivent les budgets. Les indices décrivent des capacités de politique publique ; l’efficacité énergétique agit sur la demande électrique, et les émissions sont calculées à partir du mix de production.',delay:'Ajustement des capacités : environ 6 mois.',benchmark:'Capacité environnementale'},
];
export function sectorTab(index:number) {const position=sectors.findIndex(sector=>sector.index===index);return position<0?2:7+position;}

export function distributePriority(values:number[],program:number,value:number):number[] {
  const next=Math.max(5,Math.min(90,Math.round(value)));
  const others=[0,1,2].filter(index=>index!==program);
  const available=100-next;
  const total=values[others[0]]+values[others[1]];
  const first=Math.max(5,Math.min(available-5,Math.round(available*(total>0?values[others[0]]/total:0.5))));
  const result=[...values];result[program]=next;result[others[0]]=first;result[others[1]]=available-first;
  return result;
}
