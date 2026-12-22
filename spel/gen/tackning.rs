#!/usr/bin/env rsk
//! gen: probe: hur mycket av Bibeln som är representerat i spelet och hur mycket som är kvar (2026-12-15)
//!   ut/foremal/foremal.sqlite (gen/foremal.rs: vad texten nämner) + ut/behov/behov.sqlite (gen/behov.rs: scenerna och deras läge)
//!   + design/recept.rs, src/saker.rs, ut/ikoner/ordikon.tsv (vad som redan går att rita)
//!   → ut/tackning/TACKNING.md (typer, omnämnanden, scener, per bok, arbetslistan) + en rad på skärmen
//! Användaren: "se över scenerna, samt se hur mycket som vi behöver göra tills dess att vi får allting representerat".
//! Fyra steg per föremål: målat (pensel/recept) > handritat > ikon (platshållare) > saknas. Och klassen: bara
//! granskade/bekräftade räknas som rätt tolkade. Riktmärke för antalet olika saker i Bibeln: ~1 000 (546 i ACAI är golvet;
//! research 2026-12-15), så räkningen av typer jämförs med det, inte bara med det vi har hittat.
use std::collections::{HashMap, HashSet, BTreeMap};
mkdir("ut/tackning")?;
let vika = |s: &str| s.to_lowercase().replace('å', "a").replace('ä', "a").replace('ö', "o");
// ── vad som går att rita (samma regler som gen/behov.rs) ──
let recept: Vec<String> = re(r#"(?m)^\s*\("([a-zåäö_]+)","#).captures_iter(&read("design/recept.rs")?).map(|c| c[1].to_string()).collect();
let saker_rs = read("src/saker.rs")?;
let handritat: Vec<String> = re(r#""([a-z]+)""#).captures_iter(saker_rs.lines().find(|l| l.contains("pub fn har(")).unwrap_or("")).map(|c| c[1].to_string()).collect();
let mut ikon: HashMap<String, String> = HashMap::new(); // ordform → begrepp
for l in lines("ut/ikoner/ordikon.tsv")?.into_iter().skip(1) { let c: Vec<&str> = l.split('\t').collect(); if c.len() > 2 && !c[2].is_empty() { ikon.insert(c[0].to_string(), c[2].to_string()); } }
// bron till spelet (src/gen/textsaker.rs): ord som spelet ställer ut i scenen med penselns sorter
let bro: HashSet<String> = re(r#"(?m)^    \("([^"]+)", &\["#).captures_iter(&read("src/gen/textsaker.rs").unwrap_or_default()).map(|c| c[1].to_string()).collect();
let traff = |lista: &Vec<String>, v: &str| lista.iter().any(|r| v == r || (r.len() >= 3 && v.starts_with(r.as_str())));
// miljön: platstyperna (design/platser.rs: namn, ord och det som hör till platsen) och seriens platssorter; mark och himmel finns i varje bana
let platser_rs = read("design/platser.rs")?;
let mut miljo: HashSet<String> = ["land", "jord", "mark", "himmel", "väg", "stad", "hus", "hem", "ingång", "rum", "tempel", "tabernakel", "tabernaklet", "förgård", "landsbygden", "stig", "höjd", "djup", "regn", "sand", "vingård", "vatten", "sol", "stjärna", "källa", "vattenkälla", "uppenbarelsetält", "fästning", "måne", "rök", "pelargång", "branten", "hemstad", "himlavalv", "sky", "lada", "domstol", "byggnad"].iter().map(|x| x.to_string()).collect();
for l in platser_rs.lines().filter(|l| l.trim_start().starts_with("p!(")) { for c in re(r#""([a-zåäö ]+)""#).captures_iter(l) { miljo.insert(c[1].to_string()); } }
for c in re(r#"\("[a-z_]+", "([^"]+)"\)"#).captures_iter(&read("design/serieplats.rs")?) { miljo.insert(c[1].to_string()); }
let grafik_for = |grund: &str, former: &[String], klass: &str| -> &'static str {
    let v = vika(grund);
    // kroppsdelar och kläder ritar figuren (leder, tunika, mantel, hår, skägg)
    if klass == "Kropp" || klass == "Klader" || matches!(grund, "mantel" | "livklädnad" | "bälte" | "säcktyg") { "figuren" }
    else if miljo.contains(grund) || former.iter().any(|f| miljo.contains(f)) { "miljön" }
    else if traff(&recept, &v) || bro.contains(grund) || former.iter().any(|f| bro.contains(f)) { "målat" } else if traff(&handritat, &v) { "handritat" }
    else if ikon.contains_key(grund) || former.iter().any(|f| ikon.contains_key(f)) { "ikon" } else { "saknas" }
};
// bäst först; figuren och miljön ritar det själva (kroppsdelar, mark, himmel, platstypernas saker)
const NIVAER: &[&str] = &["figuren", "miljön", "målat", "handritat", "ikon", "saknas"];

// ── föremålen ──
let fdb = sqlite("ut/foremal/foremal.sqlite").context("kör först: rsk gen/foremal.rs")?;
struct Typ { klass: String, status: String, antal: i64, grafik: &'static str }
let mut typer: BTreeMap<String, Typ> = BTreeMap::new();
for r in sql_rows(&fdb, "SELECT grund, former, klass, status, (SELECT count(*) FROM omnamnande o WHERE o.grund = g.grund) n FROM grund g WHERE klass NOT IN ('Okand','Inte','Person')", [])? {
    let g = r["grund"].as_str().unwrap_or("").to_string();
    let former: Vec<String> = r["former"].as_str().unwrap_or("").split(',').map(String::from).collect();
    let n = r["n"].as_i64().unwrap_or(0);
    if n == 0 { continue; }
    typer.insert(g.clone(), Typ { klass: r["klass"].as_str().unwrap_or("").into(), status: r["status"].as_str().unwrap_or("").into(), antal: n, grafik: grafik_for(&g, &former, r["klass"].as_str().unwrap_or("")) });
}
let okanda: String = re(r"\((\d+) okända ord").captures(&read("ut/foremal/GRANSKA.md")?).map(|c| c[1].to_string()).unwrap_or("?".into());
// ── scenerna: varje scen i scenbehovet, med föremålen texten nämner i dess verser ──
let bdb = sqlite("ut/behov/behov.sqlite").context("kör först: rx gen/behov.rs")?;
struct Scen { bok: String, kap: i64, v0: i64, v1: i64, lage: String }
let scener: Vec<Scen> = sql_rows(&bdb, "SELECT bok, kap, v0, v1, lage FROM scen ORDER BY id", [])?.into_iter().map(|r| Scen { bok: r["bok"].as_str().unwrap_or("").into(), kap: r["kap"].as_i64().unwrap_or(0), v0: r["v0"].as_i64().unwrap_or(0), v1: r["v1"].as_i64().unwrap_or(0), lage: r["lage"].as_str().unwrap_or("").into() }).collect();
let mut i_vers: HashMap<(String, i64, i64), Vec<(String, String)>> = HashMap::new(); // vers → (grund, visning)
for r in sql_rows(&fdb, "SELECT bok, kap, vers, grund, visning FROM omnamnande", [])? {
    i_vers.entry((r["bok"].as_str().unwrap_or("").into(), r["kap"].as_i64().unwrap_or(0), r["vers"].as_i64().unwrap_or(0))).or_default().push((r["grund"].as_str().unwrap_or("").into(), r["visning"].as_str().unwrap_or("").into()));
}
// en scen är "representerad" när varje föremål den visar (Scen) kan ritas; "med ikoner" om det räcker med platshållare
const KOLUMNER: &[&str] = &["inga föremål", "figuren", "miljön", "målat", "handritat", "ikon", "saknas"];
let mut sc_niva: BTreeMap<(String, &'static str), usize> = BTreeMap::new(); // (läge, sämsta nivå) → scener
let mut sc_per_bok: BTreeMap<String, [usize; 8]> = BTreeMap::new(); // bok → [scener, utan föremål, figuren … saknas]
let mut saknas_i_scen: HashMap<String, HashSet<usize>> = HashMap::new();
let mut ikon_i_scen: HashMap<String, HashSet<usize>> = HashMap::new(); // grund → scener där den bara är en ikon // grund → scener där den saknas
let mut bokordning: Vec<String> = vec![];
for (si, s) in scener.iter().enumerate() {
    if !bokordning.contains(&s.bok) { bokordning.push(s.bok.clone()); }
    let mut sammast: Option<usize> = None;
    for v in s.v0..=s.v1 {
        for (g, vis) in i_vers.get(&(s.bok.clone(), s.kap, v)).cloned().unwrap_or_default() {
            if vis != "Scen" { continue; }
            let Some(t) = typer.get(&g) else { continue };
            let n = NIVAER.iter().position(|x| *x == t.grafik).unwrap_or(5);
            sammast = Some(sammast.map(|m: usize| m.max(n)).unwrap_or(n));
            if t.grafik == "saknas" && matches!(s.lage.as_str(), "spel" | "film") { saknas_i_scen.entry(g.clone()).or_default().insert(si); }
            if t.grafik == "ikon" && matches!(s.lage.as_str(), "spel" | "film") { ikon_i_scen.entry(g.clone()).or_default().insert(si); }
        }
    }
    let kol = sammast.map(|m| m + 1).unwrap_or(0); // 0 = inga föremål i scenen
    *sc_niva.entry((s.lage.clone(), KOLUMNER[kol])).or_default() += 1;
    let e = sc_per_bok.entry(s.bok.clone()).or_default();
    if matches!(s.lage.as_str(), "spel" | "film") { e[0] += 1; e[1 + kol] += 1; }
}

// ── rapporten ──
let n_typer = typer.len();
let typer_niva = |niva: &str| typer.values().filter(|t| t.grafik == niva).count();
let omn_niva = |niva: &str| typer.values().filter(|t| t.grafik == niva).map(|t| t.antal).sum::<i64>();
let omn_alla: i64 = typer.values().map(|t| t.antal).sum();
let rattade = typer.values().filter(|t| t.status != "Forslag").count();
let pct = |a: f64, b: f64| if b > 0.0 { 100.0 * a / b } else { 0.0 };
let riktmarke = 1000usize;
let mut md = String::from("# Täckningen: hur mycket av Bibeln spelet kan visa (GENERATED by gen/tackning.rs: do not edit)\n\n");
md.push_str("Steg per föremål: **figuren** (kroppsdelar) och **miljön** (mark, himmel, platstypernas saker) ritas av banan; sedan **målat** (penselns recept) > **handritat** > **ikon** (platshållare i husstilen) > **saknas**. Allt ska ritas till slut (ritprotokollet); ikonen är ordningen, inte slutbetyget. Klassen räknas som rätt först när den är granskad eller bekräftad i `../design/foremal.rs`.\n\n");
md.push_str(&format!("## Olika saker (typer)\n\nRiktmärke: ~{riktmarke} olika saker att rita i hela Bibeln (ACAI 546 som golv; UBS realia 500+, ~100–130 djur, ~100–130 växter, 150–250 natur och ämnen). Registret har hittat **{n_typer}** hittills; {okanda} okända ord med minst tre förekomster väntar i granskningskön.\n\n| Steg | Typer | Andel av hittade | Andel av riktmärket | Omnämnanden | Andel av omnämnandena |\n|---|---|---|---|---|---|\n"));
for niva in NIVAER { let t = typer_niva(niva); let o = omn_niva(niva); md.push_str(&format!("| {niva} | {t} | {:.0} % | {:.0} % | {o} | {:.0} % |\n", pct(t as f64, n_typer as f64), pct(t as f64, riktmarke as f64), pct(o as f64, omn_alla as f64))); }
md.push_str(&format!("| **ej hittade än** (riktmärket − hittade) | ~{} | | {:.0} % | | |\n\nKlassen granskad/bekräftad: {rattade} av {n_typer} typer.\n\n", riktmarke.saturating_sub(n_typer), pct(riktmarke.saturating_sub(n_typer) as f64, riktmarke as f64)));
md.push_str("## Per klass\n\n| Klass | Typer | figuren | miljön | målat | handritat | ikon | saknas | Omnämnanden |\n|---|---|---|---|---|---|---|---|---|\n");
let mut per_klass: BTreeMap<String, [i64; 8]> = BTreeMap::new();
for t in typer.values() { let e = per_klass.entry(t.klass.clone()).or_default(); e[0] += 1; e[1 + NIVAER.iter().position(|x| *x == t.grafik).unwrap()] += 1; e[7] += t.antal; }
for (k, e) in per_klass.iter().sorted_by_key(|(_, e)| -e[7]) { md.push_str(&format!("| {k} | {} | {} | {} | {} | {} | {} | {} | {} |\n", e[0], e[1], e[2], e[3], e[4], e[5], e[6], e[7])); }
md.push_str("\n## Scenerna (scenbehovet, gen/behov.rs)\n\nEn scen räknas efter det sämsta föremålet den visar (bara det berättaren nämner; repliker, bilder och syner är inte saker i scenen). Figuren och miljön: kroppsdelar, mark, himmel och platstypernas saker ritas redan av figurerna och banan.\n\n| Läge | Scener | inga föremål | figuren | miljön | allt målat | sämst handritat | sämst ikon | något saknas |\n|---|---|---|---|---|---|---|---|---|\n");
let lagen: Vec<String> = scener.iter().map(|s| s.lage.clone()).unique().collect();
let mut sc_tot = [0usize; 8];
for l in &lagen {
    let r: Vec<usize> = KOLUMNER.iter().map(|n| sc_niva.get(&(l.clone(), *n)).copied().unwrap_or(0)).collect();
    let s: usize = r.iter().sum();
    if matches!(l.as_str(), "spel" | "film") { sc_tot[0] += s; for i in 0..7 { sc_tot[1 + i] += r[i]; } }
    md.push_str(&format!("| {l} | {s} | {} | {} | {} | {} | {} | {} | {} |\n", r[0], r[1], r[2], r[3], r[4], r[5], r[6]));
}
let visas_ritat = sc_tot[1] + sc_tot[2] + sc_tot[3] + sc_tot[4] + sc_tot[5];
let visas = visas_ritat + sc_tot[6];
md.push_str(&format!("\nSpel och film: {} scener. **Visas redan, med ikoner som platshållare: {visas} ({:.0} %)**. Utan ikoner (bara figuren, miljön, målat och handritat): {visas_ritat} ({:.0} %). Något föremål saknas helt: {} ({:.0} %).\n\n", sc_tot[0], pct(visas as f64, sc_tot[0] as f64), pct(visas_ritat as f64, sc_tot[0] as f64), sc_tot[7], pct(sc_tot[7] as f64, sc_tot[0] as f64)));
md.push_str("## Arbetslistan: det som saknas helt, flest scener först\n\nAtt rita en sak här låser upp scenerna där den är det enda som saknas – och gör alla andra bättre.\n\n| Föremål | Klass | Scener där den saknas | Omnämnanden |\n|---|---|---|---|\n");
let lista: Vec<(&String, usize)> = saknas_i_scen.iter().map(|(g, s)| (g, s.len())).sorted_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0))).collect();
for (g, n) in lista.iter().take(100) { let t = &typer[*g]; md.push_str(&format!("| {g} | {} | {n} | {} |\n", t.klass, t.antal)); }
let alla_saknade: HashSet<usize> = saknas_i_scen.values().flatten().copied().collect();
let upplast = |k: usize| -> usize { let ritade: HashSet<&String> = lista.iter().take(k).map(|x| x.0).collect(); alla_saknade.iter().filter(|s| !saknas_i_scen.iter().any(|(g, ss)| !ritade.contains(g) && ss.contains(*s))).count() };
md.push_str(&format!("\nScener där inget längre saknas om listan ritas uppifrån: de 20 första → {}, de 50 första → {}, de 100 första → {}, alla {} → {}.\n\n", upplast(20), upplast(50), upplast(100), lista.len(), upplast(lista.len())));
md.push_str("## Ikoner som ska ritas, flest scener först\n\nSyns redan, men som platshållare i husstilen. Att rita dem höjer scenerna från ikon till målat.\n\n| Föremål | Klass | Scener | Omnämnanden |\n|---|---|---|---|\n");
for (g, n) in ikon_i_scen.iter().map(|(g, s)| (g, s.len())).sorted_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0))).take(60) { let t = &typer[g]; md.push_str(&format!("| {g} | {} | {n} | {} |\n", t.klass, t.antal)); }
md.push_str("\n");
md.push_str("## Per bok (spel och film)\n\n| Bok | Scener | inga föremål | figuren/miljön | målat/handritat | sämst ikon | något saknas |\n|---|---|---|---|---|---|---|\n");
for b in &bokordning { if let Some(e) = sc_per_bok.get(b) { if e[0] > 0 { md.push_str(&format!("| {b} | {} | {} | {} | {} | {} | {} |\n", e[0], e[1], e[2] + e[3], e[4] + e[5], e[6], e[7])); } } }
write("ut/tackning/TACKNING.md", &md)?;
println!("täckningen: {n_typer} typer (riktmärke ~{riktmarke}): figuren {} · miljön {} · målat {} · handritat {} · ikon {} · saknas {}; scener (spel+film) {}: visas {visas} ({:.0} %), något saknas {} → ut/tackning/TACKNING.md", typer_niva("figuren"), typer_niva("miljön"), typer_niva("målat"), typer_niva("handritat"), typer_niva("ikon"), typer_niva("saknas"), sc_tot[0], pct(visas as f64, sc_tot[0] as f64), sc_tot[7]);
