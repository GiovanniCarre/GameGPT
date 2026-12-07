// Emplacements de sauvegarde : une partie par fichier, plus un petit fichier de description
// (nom, pays, date) lu pour lister les parties sans charger chaque sauvegarde complète.
use crate::clock::{Country, Game, MAP_VERSION};
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

/// L’emplacement historique `save.json` reste une sauvegarde comme les autres.
pub const MAIN_SLOT: &str = "main";
const ACTIVE_SLOT: &str = "active-slot.txt";

pub fn valid_slot(id: &str) -> bool {
    id == MAIN_SLOT
        || (!id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}
pub fn slot_file(main: &Path, dir: &Path, id: &str) -> PathBuf {
    if id == MAIN_SLOT { main.to_path_buf() } else { dir.join("saves").join(format!("{id}.json")) }
}
fn meta_file(path: &Path) -> PathBuf {
    path.with_extension("meta.json")
}
pub fn new_slot_id() -> String {
    format!("partie-{}", chrono::Utc::now().timestamp_millis())
}
pub fn default_name(game: &Game) -> String {
    match &game.country {
        Some(c) => format!("{} · {}", c.name, chrono::Local::now().format("%d/%m/%Y %H:%M")),
        None => "Partie sans pays".into(),
    }
}
pub fn read_active(dir: &Path) -> Option<String> {
    fs::read_to_string(dir.join(ACTIVE_SLOT)).ok().map(|s| s.trim().to_owned()).filter(|s| valid_slot(s))
}
pub fn write_active(dir: &Path, id: &str) {
    let _ = fs::create_dir_all(dir);
    let _ = fs::write(dir.join(ACTIVE_SLOT), id);
}

type Failure = Box<dyn std::error::Error>;
/// Écrit dans un fichier temporaire puis le renomme : un arrêt brutal ne laisse jamais de fichier à moitié écrit.
fn replace_file(path: &Path, write: impl FnOnce(&mut std::io::BufWriter<fs::File>) -> Result<(), Failure>) -> Result<(), Failure> {
    use std::io::Write;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    let file = fs::File::create(&temp)?;
    let mut writer = std::io::BufWriter::new(file);
    write(&mut writer)?;
    writer.flush()?;
    writer.get_ref().sync_all()?;
    drop(writer);
    // Windows peut verrouiller brièvement la destination pendant sa lecture.
    for attempt in 0..5 {
        match fs::rename(&temp, path) {
            Ok(()) => return Ok(()),
            Err(_) if attempt < 4 => std::thread::sleep(Duration::from_millis(50)),
            Err(err) => return Err(err.into()),
        }
    }
    Ok(())
}
pub fn meta_value(game: &Game, name: &str, saved_at: &str) -> Value {
    json!({"name":name,"country":game.country,"date":game.date(),"elapsed_hours":game.elapsed_hours,"saved_at":saved_at,"map_version":game.map_version})
}
pub fn write_save(path: &Path, game: &Game, name: &str) -> Result<(), Failure> {
    replace_file(path, |w| {
        serde_json::to_writer(w, game)?;
        Ok(())
    })?;
    let meta = meta_value(game, name, &chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
    replace_file(&meta_file(path), |w| {
        serde_json::to_writer(w, &meta)?;
        Ok(())
    })
}
pub fn read_meta(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(meta_file(path)).ok()?).ok()
}
pub fn delete(path: &Path) -> std::io::Result<()> {
    fs::remove_file(path)?;
    let _ = fs::remove_file(meta_file(path));
    Ok(())
}
fn modified(path: &Path) -> Option<String> {
    let time = fs::metadata(path).ok()?.modified().ok()?;
    Some(chrono::DateTime::<chrono::Utc>::from(time).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}
fn describe(path: &Path, id: &str) -> Option<Value> {
    if !path.exists() {
        return None;
    }
    // Les anciennes sauvegardes n’ont pas de description : on lit alors le fichier complet une fois.
    let mut meta = read_meta(path).or_else(|| {
        let v: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
        let mut game = Game::default();
        game.elapsed_hours = v["elapsed_hours"].as_u64().unwrap_or(0);
        game.country = serde_json::from_value::<Option<Country>>(v["country"].clone()).ok().flatten();
        game.map_version = v["map_version"].as_u64().unwrap_or(0) as u32;
        let name = game.country.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| "Sauvegarde".into());
        Some(meta_value(&game, &name, ""))
    })?;
    if meta["country"].is_null() {
        return None;
    }
    meta["id"] = json!(id);
    // Les parties d’une ancienne version restent listées mais ne peuvent plus être chargées.
    meta["compatible"] = json!(meta["map_version"].as_u64() == Some(MAP_VERSION as u64));
    if meta["saved_at"].as_str().is_none_or(str::is_empty) {
        meta["saved_at"] = json!(modified(path));
    }
    Some(meta)
}
pub fn list(main: &Path, dir: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    if let Some(m) = describe(main, MAIN_SLOT) {
        out.push(m);
    }
    if let Ok(entries) = fs::read_dir(dir.join("saves")) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(id) = path.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_suffix(".json")) else { continue };
            if id == MAIN_SLOT || !valid_slot(id) {
                continue;
            }
            if let Some(m) = describe(&path, id) {
                out.push(m);
            }
        }
    }
    out
}
