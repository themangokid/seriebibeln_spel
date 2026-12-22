//! Frö: platser som ser annorlunda ut i en viss region (bok och kapitel). Texten säger "floden" – i Egypten är det Nilen.
//! (bok, första kapitel, sista kapitel, platstyp i texten, platstyp i bild) – regi::regional byter efter regin.
/// dräkt efter vem man är (namnet, gemener, innehåller ordet): Faraos hov bär vitt linne och svart hår (peruk), utan slöja
pub const DRAKT: &[(&str, &str)] = &[
    ("farao", "vit tunika, svart hår, barhuvad"),
    ("egypt", "vit tunika, svart hår, barhuvad"),
    ("hovdam", "vit tunika, svart hår, barhuvad"),
];
pub fn drakt(namn: &str, besk: &str) -> String { let n = namn.to_lowercase(); match DRAKT.iter().find(|d| n.contains(d.0)) { Some(d) => format!("{besk}, {}", d.1), None => besk.to_string() } }
pub const REGION: &[(&str, u32, u32, &str, &str)] = &[
    ("GEN", 39, 50, "flod", "nilstrand"),
    ("EXO", 1, 12, "flod", "nilstrand"),
    // plågorna (2026-12-22: "vi har inte ritat upp Egypten alls här"): staden med lertegelhus, port och obelisker i stället för en gräsäng
    ("EXO", 7, 11, "äng", "egyptisk stad"), ("EXO", 7, 11, "öken", "egyptisk stad"), ("EXO", 7, 11, "åker", "egyptisk stad"), ("EXO", 7, 11, "havet", "egyptisk stad"),
];
