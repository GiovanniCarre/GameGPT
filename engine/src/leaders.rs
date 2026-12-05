use serde_json::{Value, json};

// Characters of the scenario, generated from the country code, stable across saves.
// They do not identify or purport to describe real officeholders.
pub fn leader(code: &str, continent: &str) -> Value {
    let fixed = match code {
        "FRA" => Some("Alexandre Varelle"),
        "USA" => Some("Evan Westring"),
        "DEU" => Some("Marta Falkenau"),
        "GBR" => Some("Rowan Ashcombe"),
        "RUS" => Some("Viktor Zorine"),
        "CHN" => Some("Liang Wenhao"),
        "JPN" => Some("Kaito Mizuhara"),
        "BRA" => Some("Rafael Azevante"),
        "IND" => Some("Arjun Devran"),
        _ => None,
    };
    let (first, last): (&[&str], &[&str]) = match continent {
        "Asia" => (&["Amir", "Leila", "Kiran", "Ravi", "Sora", "Mei", "Nadir", "Samira", "Kenji", "Anaya", "Hana", "Rayan"], &["Navarin", "Sahri", "Devran", "Morihara", "Wenhao", "Qarim", "Ramezi", "Kavaren", "Mizuhara", "Hoshida", "Nayari", "Darvani"]),
        "Africa" => (&["Amara", "Kofi", "Amina", "Idris", "Nia", "Malik", "Zola", "Samira", "Kwame", "Layla", "Jabari", "Imani"], &["Ndaré", "Kavuma", "Sambari", "Adeyani", "Bensari", "Mokari", "Diwara", "Tourani", "Kamena", "Okanzi", "Maberi", "Nyaré"]),
        "South America" => (&["Lucía", "Rafael", "Camila", "Diego", "Sofia", "Mateo", "Valentina", "Gabriel", "Isabel", "Tomás", "Marina", "Emilio"], &["Valdora", "Azevante", "Monterra", "Alvarena", "Silveira", "Ferreira", "Castelva", "Montelar", "Ribeira", "Serrante", "Lunera", "Orteva"]),
        "North America" | "Oceania" => (&["Evan", "Maya", "Rowan", "Avery", "Nora", "Julian", "Elena", "Adrian", "Clara", "Marcus", "Amelia", "Luca"], &["Westring", "Ashcombe", "Fairden", "Hartvale", "Monterra", "Valdora", "Caldwick", "Westmere", "Larkwell", "Brookvale", "Ardenfield", "Merrivale"]),
        _ => (&["Alexandre", "Élise", "Marta", "Viktor", "Nora", "Adrian", "Lina", "Hugo", "Sofia", "Emil", "Clara", "Luca"], &["Varelle", "Falkenau", "Solenne", "Zorine", "Belvaux", "Clairmont", "Valcourt", "Montel", "Vermeil", "Doreval", "Ardenfeld", "Rosenvik"]),
    };
    let seed = code.bytes().fold(2166136261_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(16777619));
    let generated = format!("{} {}", first[seed as usize % first.len()], last[(seed.rotate_left(13) as usize) % last.len()]);
    let title = if matches!(code, "FRA" | "USA" | "BRA") { "Président du scénario" } else { "Chef de l’État du scénario" };
    let name = fixed.map(|value| value.to_owned()).unwrap_or(generated);
    json!({"name":name,"title":title,"fictional":true,"description":"Personnage fictif du jeu ; ne représente pas le titulaire réel de cette fonction."})
}
