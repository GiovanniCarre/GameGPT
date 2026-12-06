import { Pause, Play, SkipForward, ChevronDown,Save,Volume2,VolumeX } from 'lucide-react';
import {useEffect,useState} from 'react';
import {categoryLabels,onSoundSettings,playSound,setSoundSettings,soundSettings,type SoundCategory} from './sound';
function SoundToggle(){
  const [settings,setSettings]=useState(soundSettings());
  const [open,setOpen]=useState(false);
  useEffect(()=>onSoundSettings(()=>setSettings(soundSettings())),[]);
  return <div className="sound-menu" onMouseLeave={()=>setOpen(false)}>
    <button className="save-game-button sound-toggle" aria-expanded={open} aria-label="Réglages du son" title="Son et musique · S pour couper" onClick={()=>setOpen(v=>!v)}>{settings.muted?<VolumeX size={15}/>:<Volume2 size={15}/>}</button>
    {open&&<div className="sound-panel" role="dialog" aria-label="Réglages du son">
      <label className="sound-row"><input type="checkbox" checked={!settings.muted} onChange={event=>{setSoundSettings({muted:!event.target.checked});if(event.target.checked)setTimeout(()=>playSound('notify'),50);}}/>Son activé</label>
      <label className="sound-slider">Bruitages<input type="range" min={0} max={1} step={.05} value={settings.volume} disabled={settings.muted} onChange={event=>setSoundSettings({volume:Number(event.target.value)})} onPointerUp={()=>playSound('notify')}/></label>
      <fieldset disabled={settings.muted}>{(Object.keys(categoryLabels) as SoundCategory[]).map(category=><label key={category} className="sound-row"><input type="checkbox" checked={settings.categories[category]} onChange={event=>setSoundSettings({categories:{...settings.categories,[category]:event.target.checked}})}/>{categoryLabels[category]}</label>)}</fieldset>
      <label className="sound-row"><input type="checkbox" checked={settings.music} disabled={settings.muted} onChange={event=>setSoundSettings({music:event.target.checked})}/>Musique d’ambiance</label>
      <label className="sound-slider">Musique<input type="range" min={0} max={1} step={.05} value={settings.musicVolume} disabled={settings.muted||!settings.music} onChange={event=>setSoundSettings({musicVolume:Number(event.target.value)})}/></label>
      <small>La musique devient plus sombre en temps de guerre.</small>
    </div>}
  </div>;
}
import { speeds, type GameSnapshot } from './useGame';
import {countryFlag} from './countryFlag';
export function GameControls({ game, busy, control, menu }: { game: GameSnapshot | null; busy: boolean; control: (action: string, speed?: number) => unknown; menu: () => void }) {
  const date = new Date(game?.date || '2026-01-01T00:00:00Z');
  const ended=game?.nation?.institutions?.president==='removed';
  const lastSaved=game?.last_saved_hour==null?'Aucune sauvegarde confirmée':`Dernière sauvegarde : ${new Intl.DateTimeFormat('fr-FR',{dateStyle:'short',timeStyle:'short',timeZone:'UTC'}).format(new Date(Date.UTC(2026,0,1)+game.last_saved_hour*3600000))} UTC`;
  return <div className="game-hud">
    <button className="country-menu-button" onClick={menu}><span className="header-country-flag">{countryFlag(game?.country?.code||'')||'🌐'}</span><span>{game?.country?.name || 'Choisir un pays'}<small>PARTIE LOCALE · SCÉNARIO 2026</small></span><ChevronDown size={14}/></button>
    <div className="game-calendar" title="Temps mondial du jeu · UTC"><strong>{new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' }).format(date)}</strong><span><b>{String(date.getUTCHours()).padStart(2, '0')}:00</b><i className={game?.running ? 'clock-running' : ''}/>{ended ? 'Mandat terminé' : game?.running ? 'En cours' : 'En pause'}</span></div>
    <div className="time-controls"><button className="play-button" aria-label={game?.running ? 'Mettre en pause' : 'Reprendre le temps'} disabled={!game?.has_game || busy || ended} onClick={() => control(game?.running ? 'pause' : 'resume')}>{game?.running ? <Pause size={18}/> : <Play size={18}/>}</button><button aria-label="Avancer d’une heure" title="Avancer d’une heure, en pause" disabled={!game?.has_game || game.running || busy || ended} onClick={() => control('step')}><SkipForward size={16}/><span>+1 h</span></button><div className="speed-controls">{speeds.map(speed => <button aria-label={`Vitesse ×${speed}`} key={speed} className={game?.speed === speed ? 'active' : ''} disabled={!game?.has_game || busy || ended} title={`${speed} heure${speed > 1 ? 's' : ''} de jeu par seconde`} onClick={() => control('speed', speed)}>×{speed}</button>)}</div></div>
    <button className="save-game-button" disabled={!game?.has_game||busy||game.saving} onClick={()=>control('save')} title={game?.persistence_error||`${lastSaved} · Automatique tous les 14 jours de jeu · Cliquer pour sauvegarder maintenant`}><Save size={15}/><span>{game?.saving?'Sauvegarde…':game?.persistence_error?'Réessayer':game?.saved?'Enregistré':game?.last_saved_hour!=null?'Auto':'Sauvegarder'}</span></button>
    <SoundToggle/>
  </div>;
}
