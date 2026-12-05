#!/usr/bin/env rsk
//! gen: table: ritkön för en bok (RITPROTOKOLL.md) — ut/protokoll/BOK.md (saker ur seriens plan) + bokens text
//!   (ordikon: saker med ikon) + design/mangd.rs (hur många samtidigt) + design/recept.rs (vad penseln redan målar)
//!   + design/bibel/regi.rs ORTER → ut/ritko/BOK.md och ut/ritko/BOK.tsv
//! Nivå: 1 generator (ofta i hela Bibeln och många samtidigt), 2 handgjord familj, 3 ikonbas tills vidare. Nivå 0 (unikt) är ett frö.
//! rsk gen/ritko.rs BOK
use std::collections::{BTreeMap, HashMap};
let bok = arg(0).unwrap_or("ACT".into());
let t = std::time::Instant::now();
// nivå 0: bestämda saker i en berättelse (frö, utökas per bok)
const UNIKT: &[(&str, &str)] = &[("ACT", "tungor av eld"), ("ACT", "duken från himlen"), ("ACT", "skeppet till Rom"), ("ACT", "altaret åt en okänd gud"), ("ACT", "Dianatemplet i Efesos"), ("ACT", "Salomos pelarhall"), ("ACT", "Sköna porten")];
const MANGA_SAMTIDIGT: usize = 5;
// miljön (himmel, terräng, vatten: src/bakgrund.rs, design/platser.rs) och material (färg, inte form) ritas inte som saker
const MILJO: &[&str] = &["natt", "sol", "måne", "stjärna", "stjärnor", "moln", "vind", "berg", "vatten", "flod", "våg", "hav", "öken", "olivberget"];
const MATERIAL: &[&str] = &["guld", "silver", "koppar", "järn"];
const SAMMA: &[(&str, &str)] = &[("hem", "hus"), ("portar", "port"), ("änglar", "ängel"), ("oxar", "oxe"), ("lampor", "lampa"), ("bädd", "säng"), ("stjärnor", "stjärna"), ("kedjor", "bojor")];
// saker ur bokprotokollet: | sak | först | verser här | böcker | ställen | slag | motiv |
let proto = read(&format!("ut/protokoll/{bok}.md"))?;
let mut saker: BTreeMap<String, (usize, usize, usize, String)> = BTreeMap::new(); // sak → (verser här, böcker, ställen, källa)
let mut i_tabell = false;
for l in proto.lines() {
    if l.starts_with("## Föremål och djur") { i_tabell = true; continue }
    if i_tabell && l.starts_with("## ") { break }
    let c: Vec<&str> = l.split('|').map(|x| x.trim()).collect();
    if !i_tabell || c.len() < 8 || c[1] == "sak" || c[1].starts_with("---") { continue }
    let n = |s: &str| s.parse::<usize>().unwrap_or(0);
    saker.insert(c[1].to_string(), (n(c[3]), n(c[4]), n(c[5]), "seriens plan".into()));
}
// bokens text: varje ordform som har en sak i ordikon räknas mot saken (begreppet)
let original: Vec<String> = read("../../bibel/data/verser.tsv")?.lines().filter(|l| l.starts_with(&format!("{bok}\t"))).filter_map(|l| l.split('\t').nth(3).map(String::from)).collect();
let verser: Vec<String> = original.iter().map(|s| s.to_lowercase()).collect();
let mut ordikon: HashMap<String, (String, String, String)> = HashMap::new(); // ordform → (begrepp, samling, ikon)
let mut hela: HashMap<String, usize> = HashMap::new(); // begrepp → gånger i Bibeln
for l in lines("ut/ikoner/ordikon.tsv")?.into_iter().skip(1) {
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() < 7 { continue }
    ordikon.insert(c[0].into(), (c[2].into(), c[5].into(), c[6].into()));
    *hela.entry(c[2].into()).or_default() += c[1].parse::<usize>().unwrap_or(0);
}
let mut i_boken: HashMap<String, usize> = HashMap::new();
for v in &verser { let mut sett = std::collections::HashSet::new(); for w in v.split(|c: char| !c.is_alphanumeric()) { if let Some((b, _, _)) = ordikon.get(w) { if sett.insert(b.clone()) { *i_boken.entry(b.clone()).or_default() += 1 } } } }
for (a, b) in SAMMA { if let Some(x) = saker.remove(*a) { let e = saker.entry(b.to_string()).or_insert((0, 0, 0, x.3.clone())); e.0 += x.0; e.1 = e.1.max(x.1); e.2 += x.2; } }
let miljo: Vec<String> = saker.keys().filter(|s| MILJO.contains(&s.as_str()) || MATERIAL.contains(&s.as_str())).cloned().collect();
for s in &miljo { saker.remove(s); }
for (b, n) in &i_boken { if MILJO.contains(&b.as_str()) || MATERIAL.contains(&b.as_str()) || SAMMA.iter().any(|(a, _)| a == b) { continue } saker.entry(b.clone()).or_insert((*n, 0, hela.get(b).copied().unwrap_or(0), "texten (ordikon)".into())); }
// hur många samtidigt: mangd.rs typvärde (Antal) eller täthet per hektar räknat på en bild (~0,1 ha)
let mangd = read("design/mangd.rs")?;
let mut samtidigt: HashMap<String, usize> = HashMap::new();
for l in mangd.lines().filter(|l| l.trim_start().starts_with("m(\"")) {
    let c: Vec<&str> = l.split('"').collect();
    let sort = c.get(3).copied().unwrap_or("");
    let tal: Vec<f32> = l.split(|ch: char| !(ch.is_ascii_digit() || ch == '.')).filter_map(|x| x.parse().ok()).collect();
    let typ = if l.contains("Antal(") { tal.get(1).copied().unwrap_or(1.0) } else if l.contains("Tathet(") { tal.get(1).copied().unwrap_or(0.0) * 0.1 } else { 8.0 };
    let e = samtidigt.entry(sort.to_string()).or_default(); *e = (*e).max(typ.round() as usize);
}
// vad penseln redan målar
let recept = read("design/recept.rs")?;
let motiv_for: HashMap<String, String> = recept.split("Some(match sort {").nth(1).unwrap_or("").split("_ =>").next().unwrap_or("").split(',').filter_map(|p| { let q: Vec<&str> = p.split('"').collect(); (q.len() >= 4).then(|| (q[1].to_string(), q[3].to_string())) }).collect();
let stam = |s: &str| -> String { s.trim_end_matches("arna").trim_end_matches("orna").trim_end_matches("erna").trim_end_matches("ar").trim_end_matches("or").trim_end_matches("er").to_string() };
struct Rad { sak: String, har: usize, bocker: usize, stallen: usize, kalla: String, niva: u8, varianter: usize, status: String, vikt: f64 }
let mut rader: Vec<Rad> = saker.iter().map(|(s, (har, bocker, stallen, kalla))| {
    let manga = samtidigt.iter().filter(|(k, _)| stam(k) == stam(s)).map(|(_, v)| *v).max().unwrap_or(1);
    let vanlig = *stallen >= 300 || *bocker >= 20;
    let niva = if vanlig && manga >= MANGA_SAMTIDIGT { 1 } else if vanlig || *stallen >= 30 || *har >= 5 { 2 } else { 3 };
    let varianter = match niva { 1 => ((manga as f64 * 1.5).ceil() as usize).max(20), 2 => ((manga as f64 * 1.5).ceil() as usize).clamp(3, 5), _ => 1 };
    let status = if let Some(m) = motiv_for.get(s.as_str()).or_else(|| motiv_for.iter().find(|(k, _)| stam(k) == stam(s)).map(|(_, v)| v)) { format!("penseln: {m}") }
        else if let Some((_, sam, ik)) = ordikon.get(s.as_str()) { format!("ikon: {sam}/{ik}") } else { "saknas".into() };
    let vikt = *stallen as f64 * (1.0 + *har as f64 / 10.0);
    Rad { sak: s.clone(), har: *har, bocker: *bocker, stallen: *stallen, kalla: kalla.clone(), niva, varianter, status, vikt }
}).collect();
for (b, u) in UNIKT { if *b == bok { rader.push(Rad { sak: u.to_string(), har: 0, bocker: 1, stallen: 0, kalla: "frö (unikt)".into(), niva: 0, varianter: 1, status: "saknas".into(), vikt: 1e9 }) } }
rader.sort_by(|a, b| a.niva.cmp(&b.niva).then(b.vikt.total_cmp(&a.vikt)));
// orter i boken
let regi = read("../design/bibel/regi.rs")?;
let orter: Vec<String> = regi.split("ORTER").nth(1).unwrap_or("").split("];").next().unwrap_or("").split('"').skip(1).step_by(2).map(String::from).collect();
let mut ort_n: Vec<(String, usize)> = orter.iter().map(|o| (o.clone(), original.iter().filter(|v| v.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(o.as_str()) && w.len() <= o.len() + 2)).count())).filter(|x| x.1 > 0).collect();
ort_n.sort_by_key(|x| std::cmp::Reverse(x.1));
// ut
let mut tsv = String::from("nivå\tsak\tverser_här\tböcker\tställen_i_bibeln\tvarianter\tstatus\tkälla\n");
for r in &rader { tsv += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", r.niva, r.sak, r.har, r.bocker, r.stallen, r.varianter, r.status, r.kalla); }
write(&format!("ut/ritko/{bok}.tsv"), &tsv)?;
let mut md = format!("# Ritkön: {bok}\n\nGENERATED by gen/ritko.rs. Ordning: nivå, sedan behov (ställen i Bibeln × hur ofta här). RITPROTOKOLL.md förklarar nivåerna.\n\n");
let per_niva = |n: u8| rader.iter().filter(|r| r.niva == n).count();
md += &format!("Nivå 0 unikt: {} · nivå 1 generator: {} · nivå 2 handgjord familj: {} · nivå 3 ikonbas tills vidare: {} · orter: {}\n\n", per_niva(0), per_niva(1), per_niva(2), per_niva(3), ort_n.len());
for n in 0..=3u8 {
    md += &format!("## Nivå {n}\n\n| sak | verser här | böcker | ställen i Bibeln | varianter | status | källa |\n|---|---|---|---|---|---|---|\n");
    for r in rader.iter().filter(|r| r.niva == n) { md += &format!("| {} | {} | {} | {} | {} | {} | {} |\n", r.sak, r.har, r.bocker, r.stallen, r.varianter, r.status, r.kalla); }
    md += "\n";
}
md += &format!("## Miljö och material (inte saker: himmel, terräng, vatten, färg)\n\n{}\n\n", miljo.join(", "));
md += "## Orter i boken (verser)\n\n";
md += &ort_n.iter().map(|(o, n)| format!("{o} {n}")).join(", ");
md += "\n";
write(&format!("ut/ritko/{bok}.md"), &md)?;
println!("ritkö {bok} på {:.2} s: nivå 0 {}, 1 {}, 2 {}, 3 {}, orter {}", t.elapsed().as_secs_f64(), per_niva(0), per_niva(1), per_niva(2), per_niva(3), ort_n.len());
