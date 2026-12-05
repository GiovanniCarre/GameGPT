import type {GameSnapshot} from './useGame';

const dictionaries=new WeakMap<GameSnapshot,Map<string,string>>();
function names(game:GameSnapshot){
 let result=dictionaries.get(game);
 if(!result){
  result=new Map<string,string>();
  for(const country of game.nation?.relations||[])result.set(country.code,country.name);
  if(game.country)result.set(game.country.code,game.country.name);
  for(const [code,name] of [['VUT','Vanuatu'],['NRU','Nauru'],['RUS','Russie'],['UKR','Ukraine']] as const)result.set(code,name);
  dictionaries.set(game,result);
 }
 return result;
}
export const countryNameFor=(game:GameSnapshot,code:string)=>names(game).get(code)||code;
export const countryText=(game:GameSnapshot,text:string)=>text.replace(/\b[A-Z]{3}\b/g,code=>countryNameFor(game,code));
