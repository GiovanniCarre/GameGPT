import { useEffect, useMemo, useRef, useState, type KeyboardEvent as KeyEvent } from 'react';
import { ArrowLeft, ArrowUpRight, CalendarDays, Play, Search, Users, Landmark, TrendingUp, Wallet, Briefcase, List, MousePointerClick, ChevronUp } from 'lucide-react';
import type { GameSnapshot, PlayableCountry } from './useGame';
import { normalized } from './geography';
import { countryFlag } from './countryFlag';
import { CharacterPortrait } from './CharacterPortrait';
import './country-picker.css';

const continentNames: Record<string, string> = { Africa: 'Afrique', Asia: 'Asie', Europe: 'Europe', 'North America': 'Amérique du Nord', 'South America': 'Amérique du Sud', Oceania: 'Océanie', 'Seven seas (open ocean)': 'Îles et océans' };
type Briefing = { leader?: { name: string; title: string }; stats?: { currency: string; gdp: number; debt_ratio: number; growth: number; unemployment: number; population: number } };

const compact = (value: number) => new Intl.NumberFormat('fr-FR', { notation: 'compact', maximumFractionDigits: 1 }).format(value);
const percent = (value: number, signed = false) => `${signed && value > 0 ? '+' : ''}${new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 1 }).format(value)} %`;

/**
 * Choix du pays : la carte reste visible et la caméra vole vers le pays sélectionné.
 * Un clic sur un pays jouable de la carte le sélectionne aussi.
 */
export function CountryMenu({ countries, game, busy, error, start, close, home, preview, mapPick }: { countries: PlayableCountry[]; game: GameSnapshot | null; busy: boolean; error: string; start: (country: string) => unknown; close: () => void; home?: () => void; preview?: (code: string) => void; mapPick?: { code: string; name: string } | null }) {
  const [chosen, setChosen] = useState(game?.country?.code || 'FRA');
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
    else setNotice(`${mapPick.name || 'Ce territoire'} n’est pas jouable dans ce scénario.`);
  }, [mapPick, countries]);
  useEffect(() => { if (!notice) return; const timer = setTimeout(() => setNotice(''), 3500); return () => clearTimeout(timer); }, [notice]);
  useEffect(() => { if (query) setListOpen(true); }, [query]);
  useEffect(() => { list.current?.querySelector('.selected')?.scrollIntoView({ block: 'nearest' }); }, [chosen, choices]);
  useEffect(() => {
    const abort = new AbortController(); setBriefing(null);
    const timer = setTimeout(() => { fetch(`/api/countries/${chosen}`, { signal: abort.signal }).then(r => r.ok ? r.json() : null).then(value => { if (!abort.signal.aborted) setBriefing(value); }).catch(() => {}); }, 220);
    return () => { clearTimeout(timer); abort.abort(); };
  }, [chosen]);

  function onKey(event: KeyEvent) {
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp' && event.key !== 'Enter') return;
    if (event.key === 'Enter') { if ((event.target as HTMLElement).closest('input,.picker-choices') && selected && game && !busy) { event.preventDefault(); start(chosen); } return; }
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
    <div className="picker-hint"><MousePointerClick size={16}/> Cliquez sur un pays de la carte pour le découvrir et le choisir</div>
    {notice && <div className="picker-notice" role="status">{notice}</div>}
    <aside className={`picker-list${listOpen ? '' : ' collapsed'}`} onKeyDown={onKey}>
      <header>
        {home && <button className="picker-link" onClick={home}><ArrowLeft size={15}/> Menu principal</button>}
        <small>Nouvelle partie</small>
        <h1>Choisissez votre nation</h1>
        <p><CalendarDays size={14}/> Mandat à partir du 1er janvier 2026</p>
      </header>
      <div className="picker-search"><Search size={16}/><input aria-label="Rechercher un pays jouable" placeholder="Rechercher un pays…" value={query} onChange={e => setQuery(e.target.value)}/></div>
      <button className="picker-toggle" onClick={() => setListOpen(v => !v)} aria-expanded={listOpen}>{listOpen ? <><ChevronUp size={15}/> Masquer la liste</> : <><List size={15}/> Parcourir la liste des {countries.length} pays</>}</button>
      {listOpen && <>
      <nav className="picker-continents" aria-label="Filtrer par continent">{['Tous', ...continents].map(c => <button key={c} className={continent === c ? 'active' : ''} onClick={() => setContinent(c)}>{c === 'Tous' ? 'Tous' : continentNames[c] || c}</button>)}</nav>
      <div className="picker-choices" ref={list} role="listbox" aria-label="Pays jouables">
        {choices.map(c => <button key={c.code} role="option" aria-selected={chosen === c.code} className={chosen === c.code ? 'selected' : ''} onClick={() => setChosen(c.code)} onDoubleClick={() => { if (game && !busy) start(c.code); }}>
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
        <span className="picker-card-flag">{countryFlag(selected.code) || '🌐'}</span>
        <span><small>Vous incarnerez</small><h2>{selected.name}</h2><em>{continentNames[selected.continent] || selected.continent}</em></span>
      </div>
      <div className="picker-leader">
        <CharacterPortrait name={briefing?.leader?.name || selected.name} size={44}/>
        <span><strong>{briefing?.leader?.name || '…'}</strong><small>{briefing?.leader?.title || 'Chef de l’État'} · personnage fictif</small></span>
      </div>
      <dl className="picker-stats">
        <div><dt><Users size={14}/> Population</dt><dd>{compact(stats?.population ?? selected.population)}</dd></div>
        <div><dt><Landmark size={14}/> PIB</dt><dd>{stats ? `${compact(stats.gdp * 1e6)} ${stats.currency}` : '…'}</dd></div>
        <div><dt><TrendingUp size={14}/> Croissance</dt><dd className={stats && stats.growth < 0 ? 'bad' : 'good'}>{stats ? percent(stats.growth, true) : '…'}</dd></div>
        <div><dt><Wallet size={14}/> Dette / PIB</dt><dd className={stats && stats.debt_ratio > 100 ? 'bad' : ''}>{stats ? percent(stats.debt_ratio) : '…'}</dd></div>
        <div><dt><Briefcase size={14}/> Chômage</dt><dd className={stats && stats.unemployment > 10 ? 'bad' : ''}>{stats ? percent(stats.unemployment) : '…'}</dd></div>
      </dl>
      {error && <p className="picker-error" role="alert">{error}</p>}
      <button className="picker-start" disabled={!game || busy} onClick={() => start(chosen)}>{busy ? 'Préparation de la partie…' : 'Commencer mon mandat'}<ArrowUpRight size={18}/></button>
      {game?.has_game ? <>
        <p className="picker-note">Votre partie actuelle ({game.country?.name}) reste disponible dans « Charger une partie ».</p>
        <button className="picker-link" onClick={close}><Play size={14}/> Revenir à {game.country?.name}</button>
      </> : <p className="picker-note">La partie démarre en pause : prenez le temps de découvrir votre pays.</p>}
    </section>}
  </div>;
}
