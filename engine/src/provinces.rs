//! Provinces de jeu simplifiées : les anciennes sauvegardes, qui référencent les
//! subdivisions détaillées de Natural Earth, sont converties au chargement.
//! Chaque province a gardé l’identifiant d’une de ses subdivisions ; les autres
//! identifiants sont remplacés grâce à public/data/region-aliases.json.
use serde_json::Value;
use std::collections::{HashMap, HashSet};

#[derive(serde::Deserialize)]
struct AliasFile { aliases: HashMap<String, u64> }

pub type Aliases = HashMap<u64, u64>;

/// Fichier absent : aucune conversion (anciennes données détaillées).
pub fn load(path: &std::path::Path) -> Aliases {
    let Ok(bytes) = std::fs::read(path) else { return Aliases::new(); };
    let file: AliasFile = serde_json::from_slice(&bytes).expect("invalid region aliases");
    file.aliases.into_iter().filter_map(|(k, v)| k.parse().ok().map(|k| (k, v))).collect()
}

// Clés de la sauvegarde qui contiennent un identifiant de province.
const SINGLE: [&str; 4] = ["region_id", "destination_region", "region", "front"];
const LISTS: [&str; 3] = ["region_ids", "front_regions", "occupied"];
// Listes d’objets qui ne doivent contenir qu’une entrée par province.
const UNIQUE: [&str; 2] = ["controls", "claims"];

fn alias(id: u64, aliases: &Aliases) -> u64 { aliases.get(&id).copied().unwrap_or(id) }

/// Convertit tous les identifiants de province de la sauvegarde. La conversion est
/// idempotente : les identifiants conservés ne sont jamais des alias.
pub fn remap(value: &mut Value, aliases: &Aliases) -> bool {
    if aliases.is_empty() { return false; }
    match value {
        Value::Array(items) => items.iter_mut().fold(false, |changed, item| remap(item, aliases) | changed),
        Value::Object(map) => {
            let mut changed = false;
            for (key, child) in map.iter_mut() {
                let key = key.as_str();
                if SINGLE.contains(&key) {
                    if let Some(id) = child.as_u64() {
                        let new = alias(id, aliases);
                        if new != id { *child = Value::from(new); changed = true; }
                        continue;
                    }
                }
                if LISTS.contains(&key) {
                    if let Some(items) = child.as_array_mut().filter(|items| items.iter().all(|v| v.as_u64().is_some())) {
                        let mut seen = HashSet::new();
                        let mapped: Vec<Value> = items.iter().filter_map(Value::as_u64).map(|id| alias(id, aliases)).filter(|id| seen.insert(*id)).map(Value::from).collect();
                        if mapped != *items { *items = mapped; changed = true; }
                        continue;
                    }
                }
                if UNIQUE.contains(&key) { changed |= dedupe(child, aliases); }
                changed |= remap(child, aliases);
            }
            changed
        }
        _ => false,
    }
}

/// Plusieurs anciennes subdivisions fusionnées : on garde l’entrée de la subdivision
/// qui donne son identifiant à la province, sinon la première rencontrée.
fn dedupe(list: &mut Value, aliases: &Aliases) -> bool {
    let Some(items) = list.as_array_mut() else { return false; };
    let ids: Vec<Option<u64>> = items.iter().map(|v| v.get("region_id").and_then(Value::as_u64)).collect();
    let mut keep: HashMap<u64, usize> = HashMap::new();
    for (i, id) in ids.iter().enumerate() {
        let Some(id) = *id else { continue; };
        let new = alias(id, aliases);
        match keep.get(&new) {
            None => { keep.insert(new, i); }
            Some(&j) if id == new && ids[j] != Some(new) => { keep.insert(new, i); }
            Some(_) => {}
        }
    }
    let before = items.len();
    let mut index = 0;
    items.retain(|_| {
        let kept = ids[index].is_none_or(|id| keep.get(&alias(id, aliases)) == Some(&index));
        index += 1;
        kept
    });
    items.len() != before
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn old_region_ids_are_merged_into_provinces() {
        let aliases: Aliases = [(11, 10), (12, 10)].into_iter().collect();
        let mut save = json!({"nation":{
            "controls":[{"region_id":11,"owner":"A","occupied":true},{"region_id":10,"owner":"B","occupied":false},{"region_id":3,"owner":"C","occupied":false}],
            "operations":{"campaigns":[{"region_id":12,"front_regions":[10,11,12,3],"occupied":[12]}],
                "groups":[{"destination_region":11,"ai_plan":{"region":12}}],
                "treaties":[{"region_ids":[11,12],"claims":[{"region_id":11},{"region_id":12}]}]},
            "military":{"units":[{"front":12}]}}});
        assert!(remap(&mut save, &aliases));
        let n = &save["nation"];
        assert_eq!(n["controls"], json!([{"region_id":10,"owner":"B","occupied":false},{"region_id":3,"owner":"C","occupied":false}]));
        assert_eq!(n["operations"]["campaigns"][0]["front_regions"], json!([10, 3]));
        assert_eq!(n["operations"]["campaigns"][0]["occupied"], json!([10]));
        assert_eq!(n["operations"]["groups"][0]["destination_region"], json!(10));
        assert_eq!(n["operations"]["groups"][0]["ai_plan"]["region"], json!(10));
        assert_eq!(n["operations"]["treaties"][0]["region_ids"], json!([10]));
        assert_eq!(n["operations"]["treaties"][0]["claims"], json!([{"region_id":10}]));
        assert_eq!(n["military"]["units"][0]["front"], json!(10));
        assert!(!remap(&mut save, &aliases), "a converted save is left unchanged");
    }
}
