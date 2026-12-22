//! Vem som säger varje replik, vers för vers (för att jämföra två versioner; skriver bara namn och replikens första ord till skärmen).
fn main() { let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").unwrap(); let mut b: Vec<String> = vec![];
    for l in verser.lines() { let x = l.split('\t').next().unwrap_or(""); if !x.is_empty() && !b.iter().any(|y| y == x) { b.push(x.to_string()); } }
    for x in &b { let Ok(t) = spel::las::takter(x, (0, 0), (u32::MAX, u32::MAX)) else { continue };
        for k in &t { println!("{x} {}:{}\t{}", k.kap, k.vers, k.delar.iter().filter(|d| d.tal).map(|d| format!("{}: {}…", d.vem, d.text.trim().chars().take(26).collect::<String>())).collect::<Vec<_>>().join(" | ")); } } }
