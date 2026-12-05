#!/usr/bin/env rx
---
[dependencies]
itertools = "0.13"
serde_json = "1"
---
//! gen: table: ikonerna i kalla/ grupperade (biblisk, kontrollera, modern, människor, uttryck, symbol) och emojins varianter
//!   — design/ikongrupper.rs + kalla/@iconify-json__* + kalla/emojibase-data/sv → ut/ikoner/{grupper,varianter,arkiv_modern}.tsv + RAPPORT.md
//! Ingen ikon tas bort: moderna listas i arkivet. Körs från spel/: rx gen/ikongrupper.rs
#[path = "../design/ikongrupper.rs"] mod frö;
use itertools::Itertools;
// utomstående JSON (Iconify, emojibase) läses som serde_json::Value
fn rj(p: &str) -> Result<serde_json::Value> { Ok(serde_json::from_str(&read(p)?)?) }
use std::collections::{BTreeMap, HashMap};
let t = std::time::Instant::now();
let ut = "ut/ikoner"; mkdir(ut)?;
// emojibase: hexkod → (svensk etikett, taggar, undergrupp)
let data = rj("../kalla/emojibase-data/sv/data.json")?;
let msg = rj("../kalla/emojibase-data/sv/messages.json")?;
let undergrupp: HashMap<u64, String> = msg["subgroups"].as_array().unwrap().iter().map(|x| (x["order"].as_u64().unwrap_or(999), x["key"].as_str().unwrap_or("").to_string())).collect();
let mut emoji: HashMap<String, (String, Vec<String>, String)> = HashMap::new();
for e in data.as_array().unwrap() {
    let hex = e["hexcode"].as_str().unwrap_or("").to_lowercase();
    let tags: Vec<String> = e["tags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str().map(String::from)).collect()).unwrap_or_default();
    let ug = e["subgroup"].as_u64().and_then(|s| undergrupp.get(&s).cloned()).unwrap_or_default();
    emoji.insert(hex, (e["label"].as_str().unwrap_or("").to_string(), tags, ug));
}
// Bibelns egna ord: en emoji vars svenska namn står i bibeltexten fanns där (björn ja, zebra nej)
let bibelord: std::collections::HashSet<String> = read("../../bibel/data/verser.tsv")?.lines().filter_map(|l| l.split('\t').nth(3)).flat_map(|t| t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() >= 3).map(String::from).collect::<Vec<_>>()).collect();
let i_bibeln = |etikett: &str| -> Option<String> { etikett.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() >= 3).find(|w| bibelord.contains(*w) || ["en", "et", "ar", "er", "na", "arna"].iter().any(|s| bibelord.contains(&format!("{w}{s}"))) || (w.chars().count() > 6 && (4..w.len()).filter(|i| w.is_char_boundary(*i)).any(|i| bibelord.contains(&w[..i]) && i >= 5))).map(String::from) };
let ord_i = |text: &str, lista: &[&str]| -> Option<String> {
    let l = text.to_lowercase();
    let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    lista.iter().find(|w| ord.iter().any(|o| o == *w || (w.len() >= 4 && o.starts_with(*w)))).map(|w| w.to_string())
};
let grupp = |text: &str, ug: &str, etikett: &str| -> (String, String) {
    if let Some((_, g)) = frö::PREFIX.iter().find(|(p, _)| ug.starts_with(p)) { return (g.to_string(), format!("undergrupp {ug}")); }
    if let Some(w) = ord_i(text, frö::MODERNT) { return ("modern".into(), format!("ordet {w}")); }
    let fran_ug = frö::UNDERGRUPP.iter().find(|(u, _)| *u == ug).map(|x| x.1);
    // emojiernas namn prövas mot bibeltexten först
    if !ug.is_empty() && fran_ug != Some("modern") { // bara namnet, inte taggarna: taggar som "frukt" och "hoppa" gör banan och känguru bibliska
        if let Some(w) = i_bibeln(etikett) { return ("biblisk".into(), format!("i Bibeln: {w}")); } }
    match fran_ug {
        Some("biblisk") => ("kontrollera".into(), format!("undergrupp {ug}, inte i bibeltexten")),
        Some("modern") => ("modern".into(), format!("undergrupp {ug}")),
        _ => match ord_i(text, frö::ANTIKT) { Some(w) => ("biblisk".into(), format!("ordet {w}")), None => ("kontrollera".into(), if ug.is_empty() { "inget känt ord".into() } else { format!("undergrupp {ug}") }) },
    }
};
let mut rader = vec!["samling\tikon\themkod\tetikett\tgrupp\tskäl".to_string()];
let mut varianter: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
let mut per: BTreeMap<(String, String), usize> = BTreeMap::new();
for dir in ls("../kalla")?.into_iter().filter(|p| p.name().starts_with("@iconify-json__")) {
    let samling = p_namn(&dir);
    let j = rj(&format!("{}/icons.json", dir.s()))?;
    // emojisamlingar: chars.json säger vilken emoji varje ikon är (kodpunkter → namn)
    let chars: HashMap<String, String> = rj(&format!("{}/chars.json", dir.s())).ok().and_then(|c| c.as_object().map(|o| o.iter().map(|(k, v)| (v.as_str().unwrap_or("").to_string(), k.to_lowercase())).collect())).unwrap_or_default();
    let mut namn: Vec<String> = j["icons"].as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    for n in &namn {
        // hudtonen (1f3fb–1f3ff) är en variant av samma emoji: uppslaget görs på grundformen
        let hex = chars.get(n).cloned().unwrap_or_default();
        let hex = hex.split('-').filter(|d| !matches!(*d, "1f3fb" | "1f3fc" | "1f3fd" | "1f3fe" | "1f3ff")).collect::<Vec<_>>().join("-");
        let (etikett, tags, ug) = emoji.get(&hex).cloned().unwrap_or_else(|| (n.replace('-', " "), vec![], String::new()));
        let text = format!("{} {} {}", etikett, tags.join(" "), n.replace('-', " "));
        let (mut g, mut skal) = grupp(&text, &ug, &etikett);
        if g == "kontrollera" && frö::GRANSSNITT.contains(&samling.as_str()) { g = "gränssnitt".into(); skal = "gränssnittssamling".into(); }
        *per.entry((samling.clone(), g.clone())).or_default() += 1;
        if !hex.is_empty() { varianter.entry(hex.clone()).or_insert_with(|| (etikett.clone(), vec![])).1.push(format!("{samling}:{n}")); }
        rader.push(format!("{samling}\t{n}\t{hex}\t{etikett}\t{g}\t{skal}"));
    }
}
fn p_namn(p: &PathBuf) -> String { p.name().trim_start_matches("@iconify-json__").to_string() }
write(&format!("{ut}/grupper.tsv"), &(rader.join("\n") + "\n"))?;
let arkiv: Vec<&String> = rader.iter().skip(1).filter(|r| r.split('\t').nth(4) == Some("modern")).collect();
write(&format!("{ut}/arkiv_modern.tsv"), &(std::iter::once(&rader[0]).chain(arkiv.iter().copied()).cloned().collect::<Vec<_>>().join("\n") + "\n"))?;
let mut v = vec!["hexkod\tetikett\tantal\tsamlingar".to_string()];
for (hex, (e, s)) in &varianter { v.push(format!("{hex}\t{e}\t{}\t{}", s.len(), s.join(" "))); }
write(&format!("{ut}/varianter.tsv"), &(v.join("\n") + "\n"))?;
// rapport
let grupper = ["biblisk", "kontrollera", "modern", "människor", "uttryck", "symbol", "gränssnitt"];
let samlingar: Vec<String> = Itertools::unique(per.keys().map(|k| k.0.clone())).collect();
let mut md = format!("# Ikonerna i kalla/ grupperade\n\nGenererat av `spel/gen/ikongrupper.rs` ur `spel/design/ikongrupper.rs`. Ingen ikon tas bort; moderna listas i `arkiv_modern.tsv`.\n\n| samling | {} | totalt |\n|---|{}---|\n", grupper.join(" | "), "---|".repeat(grupper.len()));
let mut tot = vec![0usize; grupper.len()];
for s in &samlingar { let n: Vec<usize> = grupper.iter().map(|g| *per.get(&(s.clone(), g.to_string())).unwrap_or(&0)).collect(); for (i, x) in n.iter().enumerate() { tot[i] += x; } md.push_str(&format!("| {s} | {} | {} |\n", n.iter().map(|x| x.to_string()).join(" | "), n.iter().sum::<usize>())); }
md.push_str(&format!("| **alla** | {} | {} |\n\n", tot.iter().map(|x| format!("**{x}**")).join(" | "), tot.iter().sum::<usize>()));
let biblisk_emoji = varianter.iter().filter(|(h, _)| emoji.get(*h).map(|e| { let (g, _) = grupp(&format!("{} {}", e.0, e.1.join(" ")), &e.2, &e.0); g == "biblisk" }).unwrap_or(false)).count();
let fler = varianter.values().filter(|x| x.1.len() >= 3).count();
md.push_str(&format!("## Emojivarianter\n\n{} olika emojier finns i samlingarna; {fler} finns i minst tre samlingar; {biblisk_emoji} av dem är troligen bibliska.\n", varianter.len()));
if let Some((_, (e, s))) = varianter.iter().find(|(h, _)| h.as_str() == "1facf") { md.push_str(&format!("Exempel 🫏 {e}: {}\n", s.join(", "))); }
write(&format!("{ut}/RAPPORT.md"), &md)?;
println!("{} ikoner på {:.1} s: {}", rader.len() - 1, t.elapsed().as_secs_f32(), grupper.iter().zip(&tot).map(|(g, n)| format!("{g} {n}")).join(", "));
