#!/usr/bin/env rsk
//! gen: probe: hur mycket av Bibeln ikonerna täcker, och vilket ord som får vilken ikon
//!   — ut/ikoner/grupper.tsv (biblisk + kontrollera) + ../../bibel/data/verser.tsv + design/bibelord.rs + design/bibel/foremal_lista.rs
//!   → ut/ikoner/ordikon.tsv (ordform → begrepp → ikon), ut/ikoner/TACKNING.md
//! Ordet matchar ett begrepp om det är begreppet böjt (åsna → åsnan, åsnor) eller ett sammansatt ord med begreppet sist
//! (fikonträd → träd). Begreppet först räknas inte: krukmakare är ingen kruka, åsnekäke ingen åsna.
use std::collections::{HashMap, HashSet};
let t = std::time::Instant::now();
const STOPP: &[&str] = &["med", "och", "för", "utan", "som", "den", "det", "två", "tre", "upp", "ned", "ner", "sig", "från", "till", "över", "under", "inne", "liten", "stor", "stort", "stora", "lilla", "hel", "halv", "man", "ett", "en", "fyra", "fem", "sex", "sju", "åtta", "nio", "tio", "elva", "tolv", "sida", "bo"];
let verser: Vec<(String, Vec<String>)> = read("../../bibel/data/verser.tsv")?.lines().filter_map(|l| { let c: Vec<&str> = l.split('\t').collect(); (c.len() >= 4).then(|| (c[0].to_string(), c[3].to_lowercase().split(|ch: char| !ch.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect())) }).collect();
let mut ordantal: HashMap<String, usize> = HashMap::new();
for (_, o) in &verser { for w in o { *ordantal.entry(w.clone()).or_default() += 1 } }
// samma stavning, annan betydelse (anden ≠ and, bror ≠ bro, får = verbet, tacka = tacka Gud): de formerna räknas inte
const FEL_FORMER: &[&str] = &["får", "tacka", "tackar", "tackade", "tacken", "and", "anden", "andens", "andar", "andarna", "ande", "andes", "bror", "brors", "skott", "svann", "kronor", "val", "valet", "valen", "lam", "lama", "lame"];
const INTE_SAMMANSATT: &[&str] = &["fruktansvärd", "översten", "överstens", "arvslott", "försvann"];
// emojins namn → det ord Bibeln använder
const ALIAS: &[(&str, &str)] = &[("tacka", "får"), ("vädur", "bagge"), ("dromedar", "kamel"), ("pengapåse", "pengar"), ("diyalampa", "lampa"), ("damsandal", "sko")];
const FORVAL: &[&str] = &["twemoji", "fluent-emoji-flat", "noto", "openmoji", "streamline-emojis"];
// begrepp = huvudordet i emojins svenska namn ("kamel med två pucklar" → kamel, "lejonansikte" → lejon,
// "segelbåt" → segelbåt och båt, "pil och båge" → pil och båge)
let mut begrepp: HashMap<String, (String, String, String, String)> = HashMap::new(); // ord → (grupp, samling, ikon, etikett)
let mut forsta_hand: HashSet<String> = HashSet::new();
let mut foretrade: HashMap<String, u8> = HashMap::new();
// efterleder bara om de är saker projektet redan känner (annars blir "ska", "att", "den" begrepp)
let sakord: HashSet<String> = (read("../design/bibelord.rs")? + &read("../design/bibel/foremal_lista.rs")?).split('"').skip(1).step_by(2).map(|s| s.to_lowercase()).filter(|s| s.chars().count() >= 3 && !s.contains(' ')).collect();
for andra in [false, true] { for l in lines("ut/ikoner/grupper.tsv")?.into_iter().skip(1) {
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() < 5 || !(c[4] == "biblisk" || c[4] == "kontrollera") || c[2].is_empty() || !FORVAL.contains(&c[0]) { continue }
    let et = c[3].to_lowercase();
    if et == c[1].replace('-', " ") { continue } // ingen svensk etikett (engelskt namn)
    let mut ord: Vec<(String, u8)> = vec![]; // (ord, företräde: 0 hela namnet/alias, 1 huvudordet, 3 efterled, 4 andra ledet efter "och")
    for (di, del) in et.split([',', ':']).next().unwrap_or("").split(" och ").enumerate() {
        let del = del.split(" med ").next().unwrap_or("").split(" på ").next().unwrap_or("");
        let Some(h) = del.split_whitespace().filter(|w| !STOPP.contains(w)).last() else { continue };
        let h = h.strip_suffix("ansikte").filter(|x| x.chars().count() >= 2).unwrap_or(h).to_string();
        if !andra { ord.push((h.clone(), if h == et { 0 } else if di == 0 { 1 } else { 4 })) } else {
            // efterleden när den själv står i Bibeln (segelbåt → båt, vindruvor → druvor)
            for (i, _) in h.char_indices().skip(3) { let t = &h[i..]; let fore = &h[..i]; let ar_ord = |x: &str| x.chars().count() >= 3 && ordantal.contains_key(x);
                if t.chars().count() >= 3 && sakord.contains(t) && (ar_ord(fore) || (t.chars().count() >= 4 && fore.strip_suffix('s').map_or(false, |x| ar_ord(x)))) { ord.push((t.to_string(), 3)) } }
        }
        if let Some((_, b)) = ALIAS.iter().find(|(a, _)| *a == h) { if !andra { ord.push((b.to_string(), 0)) } }
    }
    let rang = |s: &str| FORVAL.iter().position(|x| *x == s).unwrap_or(9);
    let ny = (c[4].to_string(), c[0].to_string(), c[1].to_string(), c[3].to_string());
    for (w, p) in ord {
        if w.chars().count() < 2 || (andra && forsta_hand.contains(&w)) { continue }
        if !andra { forsta_hand.insert(w.clone()); }
        let gammal = *foretrade.get(&w).unwrap_or(&9);
        let e = begrepp.entry(w.clone()).or_insert(ny.clone());
        if p < gammal || (p == gammal && ((e.0 != "biblisk" && ny.0 == "biblisk") || (e.0 == ny.0 && rang(&ny.1) < rang(&e.1)))) { *e = ny.clone(); foretrade.insert(w, p); }
    }
} }
// böjningar: åsna → åsn+or/orna/an/ans, träd → träd+et/en/ens …
const ANDELSER: &[&str] = &["", "s", "n", "en", "et", "ens", "ets", "na", "nas", "ar", "arna", "er", "erna", "or", "orna", "an", "ans", "r", "rna", "e", "ne", "ns"];
const STAMANDELSER: &[&str] = &["or", "orna", "ar", "arna", "an", "ans"];
let stam = |w: &str| -> Vec<String> { let mut v = vec![w.to_string()]; if let Some(s) = w.strip_suffix('a').or(w.strip_suffix('e')) { if s.chars().count() >= 2 { v.push(s.to_string()) } } v };
let mut formtill: HashMap<String, String> = HashMap::new();
for b in begrepp.keys() { for (i, s) in stam(b).into_iter().enumerate() { for a in ANDELSER { if FEL_FORMER.contains(&format!("{s}{a}").as_str()) { continue } if i == 1 && !STAMANDELSER.contains(a) { continue }
        if ["n", "na", "nas", "ns", "ne", "r", "rna"].contains(a) && !s.ends_with(['a', 'e', 'i', 'o', 'u', 'y', 'å', 'ä', 'ö']) { continue } formtill.entry(format!("{s}{a}")).or_insert(b.clone()); } } }
let hitta = |ord: &str| -> Option<(String, bool)> {
    if let Some(b) = formtill.get(ord) { return Some((b.clone(), false)) }
    if INTE_SAMMANSATT.iter().any(|x| ord.starts_with(x)) { return None }
    // sammansatt: begreppet sist, minst tre bokstäver före
    let idx: Vec<usize> = ord.char_indices().map(|(i, _)| i).collect();
    for &i in idx.iter().skip(3) { if let Some(b) = formtill.get(&ord[i..]) { let f = &ord[..i]; let ord_i_bibeln = |x: &str| x.chars().count() >= 3 && ordantal.contains_key(x); if b.chars().count() >= 4 && (ord_i_bibeln(f) || f.strip_suffix('s').map_or(false, |x| ord_i_bibeln(x)) || f.strip_suffix('e').map_or(false, |x| ord_i_bibeln(x))) { return Some((b.clone(), true)) } } }
    None
};
// Bibeln
let traff: HashMap<String, (String, bool)> = ordantal.keys().filter_map(|w| hitta(w).map(|t| (w.clone(), t))).collect();
// projektets egna saker (88 bibelord + föremålslistan): har saken en ikon?
let mut saker: Vec<(String, Vec<String>)> = vec![];
for l in read("../design/bibelord.rs")?.lines().filter(|l| l.trim_start().starts_with("(&[")) {
    let ord: Vec<String> = l.split(']').next().unwrap_or("").split('"').skip(1).step_by(2).map(String::from).collect();
    if let Some(f) = ord.first() { saker.push((f.clone(), ord.clone())) }
}
for l in read("../design/bibel/foremal_lista.rs")?.lines().filter(|l| l.trim_start().starts_with("(\"")) {
    if let Some(n) = l.split('"').nth(1) { saker.push((n.replace('_', " "), vec![n.replace('_', "")])) }
}
let sak_ikon: Vec<(String, Option<String>, usize)> = saker.iter().map(|(n, ord)| {
    let ikon = ord.iter().find_map(|w| traff.get(w).filter(|t| !t.1).map(|t| t.0.clone()).or_else(|| formtill.get(w).cloned()));
    (n.clone(), ikon, ord.iter().map(|w| ordantal.get(w).copied().unwrap_or(0)).sum())
}).collect();
let sakar_med = sak_ikon.iter().filter(|s| s.1.is_some()).count();
let (sakforek, sakforek_med) = sak_ikon.iter().fold((0, 0), |(a, b), s| (a + s.2, b + if s.1.is_some() { s.2 } else { 0 }));
// verser med minst en sak som har ikon
let berattande = ["GEN", "EXO", "NUM", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI", "1CH", "2CH", "EZR", "NEH", "EST", "JON", "DAN", "MAT", "MRK", "LUK", "JHN", "ACT"];
let mut v_alla = (0, 0); let mut v_ber = (0, 0);
let mut anvant: HashMap<String, usize> = HashMap::new();
for (bok, o) in &verser {
    let i: Vec<&String> = o.iter().filter_map(|w| traff.get(w).map(|t| &t.0)).collect();
    for b in &i { *anvant.entry((*b).clone()).or_default() += 1 }
    let har = !i.is_empty() as usize;
    v_alla = (v_alla.0 + 1, v_alla.1 + har);
    if berattande.contains(&bok.as_str()) { v_ber = (v_ber.0 + 1, v_ber.1 + har) }
}
let pct = |a: usize, b: usize| 100.0 * b as f64 / a.max(1) as f64;
// ordikon.tsv: varje ordform i Bibeln som får en ikon
let mut tsv = String::from("ordform\tgånger\tbegrepp\tsammansatt\tgrupp\tsamling\tikon\tetikett\n");
for (w, (b, s)) in traff.iter().sorted_by_key(|(w, _)| std::cmp::Reverse(ordantal[*w])) {
    let e = &begrepp[b];
    tsv += &format!("{w}\t{}\t{b}\t{}\t{}\t{}\t{}\t{}\n", ordantal[w], if *s { "ja" } else { "" }, e.0, e.1, e.2, e.3);
}
write("ut/ikoner/ordikon.tsv", &tsv)?;
let bibl_begr = begrepp.values().filter(|e| e.0 == "biblisk").count();
let anv_bibl = anvant.keys().filter(|b| begrepp[*b].0 == "biblisk").count();
let mut md = format!("# Hur mycket av Bibeln ikonerna täcker\n\nGENERATED by gen/ikontackning.rs. Bara emojisamlingarna (svenska namn); game-icons, mdi m.fl. har engelska namn och räknas inte här.\n\n");
md += &format!("| mått | värde |\n|---|---|\n");
md += &format!("| emojibegrepp (biblisk + kontrollera) | {} ({} bibliska) |\n", begrepp.len(), bibl_begr);
md += &format!("| begrepp som faktiskt står i Bibeln | {} ({} bibliska) |\n", anvant.len(), anv_bibl);
md += &format!("| ordformer i Bibeln med ikon | {} av {} |\n", traff.len(), ordantal.len());
md += &format!("| **verser med minst en sak som har ikon, hela Bibeln** | **{:.0} %** ({} av {}) |\n", pct(v_alla.0, v_alla.1), v_alla.1, v_alla.0);
md += &format!("| **samma, berättande böcker** | **{:.0} %** ({} av {}) |\n", pct(v_ber.0, v_ber.1), v_ber.1, v_ber.0);
md += &format!("| projektets egna saker (bibelord + föremålslistan) med ikon | {} av {} ({:.0} %) |\n", sakar_med, sak_ikon.len(), pct(sak_ikon.len(), sakar_med));
md += &format!("| samma, vägt efter hur ofta saken står i Bibeln | {:.0} % |\n\n", pct(sakforek, sakforek_med));
md += "## Vanligaste begreppen i Bibeln\n\n";
md += &anvant.iter().sorted_by_key(|(_, n)| std::cmp::Reverse(**n)).take(60).map(|(b, n)| format!("{b} {n} ({})", begrepp[b].0)).join(", ");
md += "\n\n## Projektets saker utan ikon (vanligast först)\n\n";
md += &sak_ikon.iter().filter(|s| s.1.is_none()).sorted_by_key(|s| std::cmp::Reverse(s.2)).map(|s| format!("{} {}", s.0, s.2)).join(", ");
md += "\n\n## Sammansatta ord, stickprov (begreppet sist)\n\n";
md += &traff.iter().filter(|(_, t)| t.1).sorted_by_key(|(w, _)| std::cmp::Reverse(ordantal[*w])).take(40).map(|(w, t)| format!("{w} → {}", t.0)).join(", ");
md += "\n";
write("ut/ikoner/TACKNING.md", &md)?;
println!("täckning på {:.2} s: verser {:.0} % (berättande {:.0} %), projektets saker {}/{} ({:.0} % vägt), {} begrepp i Bibeln", t.elapsed().as_secs_f64(), pct(v_alla.0, v_alla.1), pct(v_ber.0, v_ber.1), sakar_med, sak_ikon.len(), pct(sakforek, sakforek_med), anvant.len());
