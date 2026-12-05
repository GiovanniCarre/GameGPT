export const scenarioParties=[
  {name:'Alliance civique',leader:'Élise Marval',line:'Centre et institutions'},
  {name:'Union sociale',leader:'Noé Vallier',line:'Solidarité et services publics'},
  {name:'Mouvement des territoires',leader:'Mina Corbel',line:'Autonomie et souveraineté'},
  {name:'Écologie populaire',leader:'Léon Serevin',line:'Transition et cadre de vie'},
];
function hash(text:string) {return [...text].reduce((value,char)=>(value*31+char.charCodeAt(0))>>>0,7);}
export function partyRelation(country:string,party:string) {return hash(`${country}:${party}:relation`)%101-50;}
export function partySupport(country:string,party:string) {return Math.max(8,Math.min(68,Math.round(25+(hash(`${country}:${party}:support`)%101-50)*.55)));}
