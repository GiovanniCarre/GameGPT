import { useEffect, useMemo, useRef, useState, type KeyboardEvent as KeyEvent } from 'react';
import { ArrowLeft, Search, TriangleAlert } from 'lucide-react';
import { leaderTitle, type GameSnapshot, type PlayableCountry } from './useGame';
import { normalized } from './geography';
import { countryFlag } from './countryFlag';
import { CharacterPortrait } from './CharacterPortrait';
import { MODERN_SCENARIO, isHistorical, playableIn, startLabel, type Scenario } from './scenarios';
import './country-picker.css';

const continentNames: Record<string, string> = { Africa: 'Afrique', Asia: 'Asie', Europe: 'Europe', 'North America': 'Amérique du Nord', 'South America': 'Amérique du Sud', Oceania: 'Océanie', 'Seven seas (open ocean)': 'Îles et océans' };
type Briefing = { army?: number; leader?: { name: string; title: string }; stats?: { currency: string; gdp: number; debt_ratio: number; growth: number; unemployment: number; population: number } };

const compact = (value: number) => new Intl.NumberFormat('fr-FR', { notation: 'compact', maximumFractionDigits: 1 }).format(value);
const percent = (value: number, signed = false) => `${signed && value > 0 ? '+' : ''}${new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 1 }).format(value)} %`;

/**
 * Choix du pays : la carte reste visible et la caméra vole vers le pays sélectionné.
 * Un clic sur un pays jouable de la carte le sélectionne aussi.
 */
export function CountryMenu({ countries: allCountries, scenarios, game, busy, error, start, close, home, preview, mapPick }: { countries: PlayableCountry[]; scenarios: Scenario[]; game: GameSnapshot | null; busy: boolean; error: string; start: (country: string, scenario: string) => unknown; close: () => void; home?: () => void; preview?: (code: string) => void; mapPick?: { code: string; name: string } | null }) {
  const [scenarioId, setScenarioId] = useState(MODERN_SCENARIO);
  const scenario = scenarios.find(s => s.id === scenarioId) ?? scenarios[0];
  const historical = isHistorical(scenario);
  const countries = useMemo(() => playableIn(scenario, allCountries), [scenario, allCountries]);
  const [chosen, setChosen] = useState(game?.country?.code || 'FRA');
  // Un pays rattaché à un empire à cette époque n’est pas jouable : retour à la France.
  useEffect(() => { if (countries.length && !countries.some(c => c.code === chosen)) setChosen(countries.some(c => c.code === 'FRA') ? 'FRA' : countries[0].code); }, [countries, chosen]);
  const nameOf = (code: string) => countries.find(c => c.code === code)?.name ?? allCountries.find(c => c.code === code)?.name ?? code;
  const allies = historical ? (scenario?.alliances ?? []).filter(pair => pair.includes(chosen)).map(pair => pair[0] === chosen ? pair[1] : pair[0]) : [];
  const appointments = historical ? (scenario?.wars ?? []).filter(w => w.attacker === chosen || w.defender === chosen).slice(0, 4) : [];
  const dateLabel = (iso: string) => new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'short', year: 'numeric', timeZone: 'UTC' }).format(new Date(`${iso}T00:00:00Z`));
  const [query, setQuery] = useState('');
  const [continent, setContinent] = useState('Tous');
  const [briefing, setBriefing] = useState<Briefing | null>(null);
  const [listOpen, setListOpen] = useState(false);
  const [notice, setNotice] = useState('');
  const list = useRef<HTMLDivElement>(null);
  const selected = countries.find(c => c.code === chosen);
  const continents = useMemo(() => [...new Set(countries.map(c => c.continent))].sort((a, b) => (continentNames[a] || a).localeCompare(continentNames[b] || b, 'fr')), [countries]);
  const choices = useMemo(() => countries.filter(c => (continent === 'Tous' || c.continent === continent) && normalized(c.name).includes(normalized(query))).sort((a, b) => a.name.localeCompare(b.name, 'fr')), [countries, query, continent]);

  // La caméra suit la sélection ; un court délai évite de survoler chaque pays en parcourant la liste au clavier.
  useEffect(() => { const timer = setTimeout(() => preview?.(chosen), 180); return () => clearTimeout(timer); }, [chosen, preview]);
  // Un clic sur la carte choisit le pays ; un territoire non jouable est seulement signalé.
  useEffect(() => {
    if (!mapPick?.code) return;
    if (countries.some(c => c.code === mapPick.code)) { setChosen(mapPick.code); setNotice(''); }
    else setNotice(`${mapPick.name || 'Ce territoire'} n’est pas jouable dans ce scénario${historical ? ' : il appartient à un empire à cette époque' : ''}.`);
    // Seul un nouveau clic sur la carte doit changer la sélection, pas un changement de scénario.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [mapPick]);
  useEffect(() => { if (!notice) return; const timer = setTimeout(() => setNotice(''), 3500); return () => clearTimeout(timer); }, [notice]);
  useEffect(() => { if (query) setListOpen(true); }, [query]);
  useEffect(() => { list.current?.querySelector('.selected')?.scrollIntoView({ block: 'nearest' }); }, [chosen, choices]);
  useEffect(() => {
    const abort = new AbortController(); setBriefing(null);
    const timer = setTimeout(() => { fetch(`/api/countries/${chosen}${historical ? `?scenario=${encodeURIComponent(scenarioId)}` : ''}`, { signal: abort.signal }).then(r => r.ok ? r.json() : null).then(value => { if (!abort.signal.aborted) setBriefing(value); }).catch(() => {}); }, 220);
    return () => { clearTimeout(timer); abort.abort(); };
  }, [chosen, historical, scenarioId]);

  function onKey(event: KeyEvent) {
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp' && event.key !== 'Enter') return;
    if (event.key === 'Enter') { if ((event.target as HTMLElement).closest('input,.picker-choices') && selected && game && !busy) { event.preventDefault(); start(chosen, scenarioId); } return; }
    event.preventDefault();
    const at = choices.findIndex(c => c.code === chosen);
    const next = choices[Math.max(0, Math.min(choices.length - 1, at + (event.key === 'ArrowDown' ? 1 : -1)))];
    if (next) setChosen(next.code);
  }
  useEffect(() => {
    const escape = (event: KeyboardEvent) => { if (event.key === 'Escape') { if (game?.has_game) close(); else home?.(); } };
    window.addEventListener('keydown', escape); return () => window.removeEventListener('keydown', escape);
  }, [game?.has_game, close, home]);

  const stats = briefing?.stats;
  return <div className="country-picker" aria-label="Choix du pays">
    <div className="picker-hint">Cliquez sur un pays de la carte</div>
    {notice && <div className="picker-notice" role="status">{notice}</div>}
    <aside className={`picker-list${listOpen ? '' : ' collapsed'}`} onKeyDown={onKey}>
      <div className="picker-head">
        {home && <button className="picker-link" onClick={home}><ArrowLeft size={14}/> Menu principal</button>}
        <h1>Choix de la nation</h1>
        {scenarios.length > 1 && <nav className="picker-scenarios" role="tablist" aria-label="Scénario">
          {scenarios.map(s => <button key={s.id} role="tab" aria-selected={s.id === scenarioId} className={s.id === scenarioId ? 'active' : ''} onClick={() => setScenarioId(s.id)} title={s.tagline}><b>{s.year}</b><span>{s.name}</span></button>)}
        </nav>}
        {scenario && <p className="picker-scenario-date">{scenario.name} · {startLabel(scenario)}</p>}
        {scenario?.summary && <p className="picker-scenario-summary">{scenario.summary}</p>}
      </div>
      <div className="picker-search"><Search size={15}/><input aria-label="Rechercher un pays jouable" placeholder="Rechercher un pays" value={query} onChange={e => setQuery(e.target.value)}/></div>
      <button className="picker-toggle" onClick={() => setListOpen(v => !v)} aria-expanded={listOpen}><span>{listOpen ? 'Masquer la liste' : 'Tous les pays'}</span><b>{countries.length}</b></button>
      {listOpen && <>
      <nav className="picker-continents" aria-label="Filtrer par continent">{['Tous', ...continents].map(c => <button key={c} className={continent === c ? 'active' : ''} onClick={() => setContinent(c)}>{c === 'Tous' ? 'Tous' : continentNames[c] || c}</button>)}</nav>
      <div className="picker-choices" ref={list} role="listbox" aria-label="Pays jouables">
        {choices.map(c => <button key={c.code} role="option" aria-selected={chosen === c.code} className={chosen === c.code ? 'selected' : ''} onClick={() => setChosen(c.code)} onDoubleClick={() => { if (game && !busy) start(c.code, scenarioId); }}>
          <span className="picker-flag">{countryFlag(c.code) || c.code}</span>
          <span className="picker-name"><strong>{c.name}</strong><small>{continentNames[c.continent] || c.continent}</small></span>
          <span className="picker-pop">{compact(c.population)}</span>
        </button>)}
        {!choices.length && <p>Aucun pays ne correspond à votre recherche.</p>}
      </div>
      <footer>↑ ↓ pour parcourir · Entrée pour commencer</footer>
      </>}
    </aside>

    {selected && <section className="picker-card" key={selected.code} aria-live="polite">
      <div className="picker-card-head">
        <span className="picker-card-flag">{countryFlag(selected.code) || selected.code}</span>
        <span><h2>{selected.name}</h2><em>{continentNames[selected.continent] || selected.continent}</em></span>
      </div>
      <div className="picker-leader">
        <CharacterPortrait name={briefing?.leader?.name || selected.name} size={38}/>
        <span><small>{leaderTitle(briefing?.leader?.title)}</small><strong>{briefing?.leader?.name || '…'}</strong></span>
      </div>
      <dl className="picker-stats">
        <div><dt>Population</dt><dd>{compact(stats?.population ?? selected.population)}</dd></div>
        <div><dt>PIB</dt><dd>{stats ? `${compact(stats.gdp * 1e6)} ${stats.currency}` : '…'}</dd></div>
        <div><dt>Croissance</dt><dd className={stats && stats.growth < 0 ? 'bad' : ''}>{stats ? percent(stats.growth, true) : '…'}</dd></div>
        <div><dt>Dette publique</dt><dd className={stats && stats.debt_ratio > 100 ? 'bad' : ''}>{stats ? `${percent(stats.debt_ratio)} du PIB` : '…'}</dd></div>
        {historical && <div><dt>Armée</dt><dd>{briefing?.army ? compact(briefing.army) : '…'}</dd></div>}
      </dl>
      {allies.length > 0 && <p className="picker-allies"><b>Alliés</b> {allies.map(nameOf).join(', ')}</p>}
      {appointments.length > 0 && <ul className="picker-events" aria-label="Rendez-vous historiques">
        {appointments.map(w => <li key={`${w.date}-${w.attacker}-${w.defender}`}><time>{dateLabel(w.date)}</time><span>{w.attacker === chosen ? `Attaque ${nameOf(w.defender)}` : `Attaqué par ${nameOf(w.attacker)}`}</span></li>)}
      </ul>}
      {error && <p className="picker-error" role="alert"><TriangleAlert size={18} aria-hidden/><span>{error}</span></p>}
      <button className="picker-start" disabled={!game || busy} onClick={() => start(chosen, scenarioId)}>{busy ? 'Préparation…' : `Gouverner ${selected.name.length > 18 ? 'ce pays' : selected.name}`}</button>
      {game?.has_game ? <>
        <p className="picker-note">La partie en cours ({game.country?.name}) reste dans « Charger une partie ».</p>
        <button className="picker-link" onClick={close}>Revenir à {game.country?.name}</button>
      </> : <p className="picker-note">La partie commence en pause.</p>}
    </section>}
  </div>;
}
