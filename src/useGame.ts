import { useCallback, useEffect, useRef, useState } from 'react';
import {setGameStart,type EconomicPolicy,type EconomyView} from './economy';
import type {NationView,NationAction} from './nation';
export type PlayableCountry = { code: string; name: string; continent: string; population: number; feature_id: number };
export type Leader = {name:string;title:string;fictional:boolean;description:string};
/** Titre affiché du dirigeant, sans la mention « du scénario » des anciens moteurs. */
export const leaderTitle=(title?:string|null)=>(title||'Chef de l’État').replace(/\s+du scénario$/,'');
export type GameSnapshot = { engine_id: string; has_game: boolean;start_date?: string; country: PlayableCountry | null;leader?:Leader|null; date: string; elapsed_hours: number; running: boolean; speed: number; revision: number; saved: boolean;saving?:boolean;last_saved_hour?:number|null; persistence_error: string | null; idle_paused: boolean;save_slot?:{id:string;name:string};economy:EconomyView|null;nation?:NationView|null };
export const speeds = [1, 6, 24, 168];
/** Une partie enregistrée : description légère renvoyée par le moteur, sans l’état complet. */
export type SaveEntry = { id: string; name: string; country: PlayableCountry | null; date: string; elapsed_hours: number; saved_at: string | null; active?: boolean; compatible?: boolean };
async function saveList(response: Response) {
  const result = await readApiJson(response);
  if (!response.ok) throw new Error(typeof result.error === 'string' ? result.error : `Sauvegardes indisponibles (HTTP ${response.status}).`);
  return (Array.isArray(result.saves) ? result.saves : []) as SaveEntry[];
}
export const listSaves = async () => saveList(await fetch('/api/saves', { cache: 'no-store' }));
const postSaves = async (path: string, body: object) => saveList(await fetch(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) }));
export const copySave = (name?: string) => postSaves('/api/saves/copy', name ? { name } : {});
export const deleteSave = (id: string) => postSaves('/api/saves/delete', { id });
async function readApiJson(response: Response) {
  const body = await response.text();
  try { return body ? JSON.parse(body) as Record<string, unknown> : {}; }
  catch {
    const detail = response.status ? ` (HTTP ${response.status})` : '';
    throw new Error(`Le moteur local a renvoyé une réponse invalide${detail}. Vérifiez son démarrage et relancez le jeu.`);
  }
}
export function useGame() {
  const [game, setGame] = useState<GameSnapshot | null>(null);
  const [error, setError] = useState('');
  const [connectionError, setConnectionError] = useState('');
  const [busy, setBusy] = useState(false);
  const latest = useRef(-1);
  const engine = useRef('');
  const etag=useRef('');
  const accept = useCallback((next: GameSnapshot) => {
    if (next.engine_id !== engine.current) { engine.current = next.engine_id; latest.current = -1; }
    if (next.revision >= latest.current) { latest.current = next.revision; setGameStart(next.start_date); setGame(previous=>previous?.engine_id===next.engine_id&&previous.revision===next.revision&&previous.saved===next.saved&&previous.saving===next.saving&&previous.last_saved_hour===next.last_saved_hour&&previous.persistence_error===next.persistence_error&&previous.idle_paused===next.idle_paused?previous:next); }
  }, []);
  useEffect(() => {
    const abort = new AbortController(); let timer: ReturnType<typeof setTimeout>;
    async function poll() {
      try {
        const response = await fetch('/api/game', { cache: 'no-store', signal: abort.signal,headers:etag.current?{'If-None-Match':etag.current}:{} });
        if(response.status===304){setConnectionError('');return;}
        const result = await readApiJson(response);
        if (!response.ok) throw new Error(typeof result.error === 'string' ? result.error : `Le moteur local est indisponible (HTTP ${response.status}).`);
        etag.current=response.headers.get('ETag')||'';accept(result as unknown as GameSnapshot);setConnectionError('');
      } catch (e) { if (!abort.signal.aborted) setConnectionError(e instanceof Error ? e.message : 'Connexion au moteur interrompue.'); }
      finally {if (!abort.signal.aborted) timer = setTimeout(poll, document.hidden ? 3000 : 500);}
    }
    void poll();
    return () => { abort.abort(); clearTimeout(timer); };
  }, [accept]);
  const request = useCallback(async (path: string, body: object) => {
    setBusy(true);setError('');etag.current='';
    try {
      const response = await fetch(path, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) });
      const result = await readApiJson(response);
      if (!response.ok) throw new Error(typeof result.error === 'string' ? result.error : `La commande a échoué (HTTP ${response.status}).`);
      // L’état renvoyé porte la même étiquette que le sondage : le prochain sondage répond 304 au lieu de tout retélécharger.
      etag.current=response.headers.get('ETag')||'';
      accept(result as unknown as GameSnapshot);setError(''); return result as unknown as GameSnapshot;
    } catch (e) { setError(e instanceof Error ? e.message : 'La commande a échoué.'); return null; }
    finally { setBusy(false); }
  }, [accept]);
  const control=useCallback((action:string,speed?:number)=>request('/api/game/control',{action,speed}),[request]);
  const newGame=useCallback((country:string,scenario?:string)=>request('/api/game/new',{country,scenario}),[request]);
  const enact=useCallback((policy:EconomicPolicy,expected_version:number)=>request('/api/economy/policy',{policy,expected_version}),[request]);
  const act=useCallback((action:NationAction)=>request('/api/nation/action',action),[request]);
  const loadSave=useCallback((id:string)=>request('/api/saves/load',{id}),[request]);
  return { game, error:connectionError||error, busy, control,newGame,enact,act,loadSave };
}
