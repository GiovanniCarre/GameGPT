import type { PlayableCountry } from './useGame';

/** Scénario jouable, lu dans public/data/scenarios.json (le moteur lit le même fichier). */
export type ScenarioSpec = { name?: string; pop?: number; gdp?: number; army?: number; leader?: string; title?: string; regime?: string; territories?: string[] };
export type ScenarioWar = { date: string; attacker: string; defender: string; text: string };
export type Scenario = { id: string; name: string; year: number; start: string; era?: string; tagline?: string; summary?: string; countries?: Record<string, ScenarioSpec>; alliances?: [string, string][]; wars?: ScenarioWar[] };

export const MODERN_SCENARIO = '2026';
const fallback: Scenario[] = [{ id: MODERN_SCENARIO, name: 'Monde 2026', year: 2026, start: '2026-01-01', era: 'modern', tagline: 'Le monde actuel' }];

export async function loadScenarios(signal?: AbortSignal): Promise<Scenario[]> {
  try {
    const response = await fetch('/data/scenarios.json', { signal, cache: 'no-store' });
    if (!response.ok) return fallback;
    const data = await response.json() as { scenarios?: Scenario[] };
    return data.scenarios?.length ? data.scenarios : fallback;
  } catch { return fallback; }
}

export const isHistorical = (s?: Scenario | null) => !!s && !!s.era && s.era !== 'modern';

/** Pays rattachés en entier à un empire au départ du scénario. */
export function absorbed(s?: Scenario | null) {
  const map = new Map<string, string>();
  if (!isHistorical(s)) return map;
  for (const [owner, spec] of Object.entries(s!.countries ?? {})) for (const t of spec.territories ?? []) if (!t.startsWith('region:') && t !== owner) map.set(t, owner);
  return map;
}

/** Liste des nations jouables à l’époque du scénario : noms et populations d’époque. */
export function playableIn(s: Scenario | null | undefined, countries: PlayableCountry[]): PlayableCountry[] {
  if (!isHistorical(s)) return countries;
  const gone = absorbed(s);
  return countries.filter(c => !gone.has(c.code)).map(c => {
    const spec = s!.countries?.[c.code];
    return spec ? { ...c, name: spec.name ?? c.name, population: spec.pop ? spec.pop * 1e6 : c.population } : c;
  });
}

/** Date lisible du jour de départ : « 28 juin 1914 ». */
export const startLabel = (s: Scenario) => new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${s.start}T00:00:00Z`));
