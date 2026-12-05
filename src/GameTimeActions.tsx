import type {GameSnapshot} from './useGame';
export type TimeControl=(action:string,speed?:number)=>Promise<GameSnapshot|null>;