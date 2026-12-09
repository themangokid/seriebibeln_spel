#!/usr/bin/env rx
//! use: sql re
//! gen: table: scenbehovet för hela Bibeln – vad varje scen rimligen ska ha (personer, djur, saker, liv i bakgrunden),
//!   hur många, om grafiken finns automatiskt eller måste ritas för hand, vad det kostar per bild och hur kapitlet visas.
//!   ../../bibel/data/verser.tsv + ../../bibel/manus/bocker (seriens plan) + lib/bibeldata.sqlite + design/behov.rs
//!   + ../design/ordlista.rs, ../src/gen/uppslag.rs, design/recept.rs, src/saker.rs (vad som redan går att rita)
//!   → ut/behov/behov.sqlite (scen, post) + ut/behov/BEHOV.md (hela Bibeln) + ut/behov/BOK.md
//! Användaren 2026-12-09: inget ritas här, bara siffror – "a database of what I suppose should be there". Tre mängder:
//! A beräknas och ritas automatiskt, B ritas för hand (KLAD/pensel), C visas på ett annat sätt (massa, rulle, ljus, ikon).
#[path = "../design/behov.rs"] mod behov;
use behov::*;
use std::collections::{BTreeMap, HashMap, HashSet};
let t0 = std::time::Instant::now();
fn vika(s: &str) -> String { s.to_lowercase().replace('å', "a").replace('ä', "a").replace('ö', "o") }

// ── vad som redan går att rita ─────────────────────────────────────────────────────────────────────────────────
let recept: Vec<String> = re(r#"(?m)^\s*\("([a-zåäö_]+)","#).captures_iter(&read("design/recept.rs")?).map(|c| c[1].to_string()).collect();
let saker_rs = read("src/saker.rs")?;
let handritat: Vec<String> = re(r#""([a-z]+)""#).captures_iter(saker_rs.lines().find(|l| l.contains("pub fn har(")).unwrap_or("")).map(|c| c[1].to_string()).collect();
let ikon: HashSet<String> = re(r#"\("([^"]+)", "[^"]+"\)"#).captures_iter(&read("../src/gen/uppslag.rs")?).map(|c| c[1].to_string()).collect();
let djurikon: HashMap<String, bool> = re(r#"\("([^"]+)", "([^"]+)"\)"#).captures_iter(&read("../src/gen/uppslag.rs")?).map(|c| (c[1].to_string(), re(r"\b(ewe|donkey|cow|ox|sheep|goat|camel|horse|lion|dog|pig|fish|bird|dove|eagle|snake|ram|lamb|bear|wolf|locust|frog|bee|insect|deer|boar|rooster|chicken|owl|raven|scorpion|spider|worm|whale|ant|mouse|rat|leopard|bat|beetle|butterfly|cricket|fly|mosquito|lizard|crocodile|turtle)\b").is_match(&c[2]))).collect();
// ordlistan: varje post (första ordet = huvudord) och dess former; personposten räknas inte här (personerna räknas för sig)
let mut former: Vec<(String, String)> = vec![]; // (form, huvudord)
for c in re(r#"o!\(\[([^\]]*)\]"#).captures_iter(&read("../design/ordlista.rs")?) {
    let f: Vec<String> = re(r#""([^"]+)""#).captures_iter(&c[1]).map(|x| x[1].to_string()).collect();
    if f.is_empty() || f[0] == "människa" { continue; }
    for x in &f { if x.chars().count() >= 3 && !x.contains(' ') { former.push((x.clone(), f[0].clone())); } }
}
let stam = |f: &str| -> String { let c: Vec<char> = f.chars().collect(); if c.len() > 4 && "aeiouyåäö".contains(c[c.len() - 1]) { c[..c.len() - 1].iter().collect() } else { f.to_string() } };
// både hela formen och stammen (utan slutvokal) prövas med ändelserna
let former: Vec<(String, String, usize)> = former.into_iter().flat_map(|(f, h)| { let s = stam(&f); let n = f.chars().count(); [(f.clone(), h.clone(), n), (s, h, n)] }).collect();
let grafik = |h: &str| -> &'static str {
    let v = vika(h);
    if recept.iter().any(|r| v == *r || (r.len() >= 3 && v.starts_with(r.as_str()))) { "pensel" }
    else if handritat.iter().any(|r| v == *r || (r.len() >= 3 && v.starts_with(r.as_str()))) { "handritad" }
    else if ikon.contains(h) { "ikon" } else { "saknas" }
};
let platsord: Vec<(String, String)> = re(r#"\("([a-z_]+)", "([^"]+)"\)"#).captures_iter(&read("design/serieplats.rs")?).map(|c| (c[1].to_string(), c[2].to_string())).collect();
let spelplats = |sort: &str| platsord.iter().find(|x| x.0 == sort).map(|x| x.1.clone()).unwrap_or_else(|| "väg".into());

// ── seriens plan: per vers platssort, ort och figurer ──────────────────────────────────────────────────────────
struct Plan { sort: String, ort: String, figurer: Vec<String> }
let mut plan: HashMap<(String, u32, u32), Plan> = HashMap::new();
let vers_re = re(r"\[(\d+)\]");
for f in ls("../../bibel/manus/bocker")? {
    let Some(bok) = f.stem().split('-').nth(1).map(String::from) else { continue };
    let (mut kap, mut sort, mut ort, mut fig) = (0u32, String::new(), String::new(), vec![]);
    for l in lines(&f)? {
        if l == "nytt kapitel" { kap += 1; }
        else if let Some(r) = l.strip_prefix("ruta: ") { sort = r.split(',').next().unwrap_or("").trim().to_string(); ort.clear(); fig.clear(); }
        else if let Some(o) = l.strip_prefix("ort: ") { ort = o.trim().to_string(); }
        else if let Some(x) = l.strip_prefix("från vänster: ") { fig = x.split(',').map(|y| y.split('(').next().unwrap_or("").trim().to_string()).filter(|y| !y.is_empty()).collect(); }
        else if l.starts_with("text: ") { for c in vers_re.captures_iter(&l) { let v: u32 = c[1].parse().unwrap_or(0); plan.entry((bok.clone(), kap, v)).or_insert(Plan { sort: sort.clone(), ort: ort.clone(), figurer: fig.clone() }); } }
    }
}

// ── data: namngivna personer per vers (utan Gud: han syns aldrig) och stora platser (landmärken) ──────────────────
let db = sqlite("lib/bibeldata.sqlite")?;
fn st(v: &Json) -> String { v.as_str().map(String::from).unwrap_or_default() }
let mut personer: HashMap<String, Vec<String>> = HashMap::new();
for r in sql_rows(&db, "SELECT vp.nyckel, vp.id FROM vers_person vp JOIN person p ON p.id = vp.id WHERE p.namn_en NOT IN ('God', 'Holy Spirit', 'YHWH', 'Lord')", [])? { personer.entry(st(&r["nyckel"])).or_default().push(st(&r["id"])); }
let landmarken: HashSet<String> = sql_rows(&db, "SELECT namn_sv FROM plats WHERE verser >= 150 AND coalesce(namn_sv,'') <> ''", [])?.iter().map(|r| st(&r["namn_sv"])).collect();
let spel_kap: HashSet<(String, u32)> = read("lib/nivaer.tsv")?.lines().filter_map(|l| { let c: Vec<&str> = l.split('\t').collect(); Some((c.first()?.to_string(), c.get(1)?.parse().ok()?)) }).collect();

// ── verserna → scener ──────────────────────────────────────────────────────────────────────────────────────────
struct Scen { bok: String, kap: u32, v0: u32, v1: u32, plats: String, ort: String, text: String, pers: HashSet<String>, figurer: HashSet<String> }
let mut scener: Vec<Scen> = vec![];
let mut kapiteltext: BTreeMap<(String, u32), String> = BTreeMap::new();
let mut bokordning: Vec<String> = vec![];
for l in lines("../../bibel/data/verser.tsv")? {
    let c: Vec<&str> = l.splitn(4, '\t').collect(); if c.len() < 4 { continue; }
    let (bok, kap, vers, text) = (c[0].to_string(), c[1].parse::<u32>().unwrap_or(0), c[2].parse::<u32>().unwrap_or(0), c[3].to_string());
    if bokordning.last() != Some(&bok) { bokordning.push(bok.clone()); }
    let p = plan.get(&(bok.clone(), kap, vers));
    let (plats, ort) = p.map(|p| (spelplats(&p.sort), p.ort.clone())).unwrap_or_else(|| ("(ingen plan)".into(), String::new()));
    let ny = scener.last().map(|s| s.bok != bok || s.kap != kap || s.plats != plats || s.ort != ort).unwrap_or(true);
    if ny { scener.push(Scen { bok: bok.clone(), kap, v0: vers, v1: vers, plats, ort, text: String::new(), pers: HashSet::new(), figurer: HashSet::new() }); }
    let s = scener.last_mut().unwrap();
    s.v1 = vers; s.text.push(' '); s.text.push_str(&text.to_lowercase());
    for id in personer.get(&format!("{bok} {kap}:{vers}")).into_iter().flatten() { s.pers.insert(id.clone()); }
    if let Some(p) = p { for f in &p.figurer { s.figurer.insert(f.to_lowercase()); } }
    kapiteltext.entry((bok, kap)).or_default().push_str(&format!(" {}", text.to_lowercase()));
}

// ── räkna per scen ─────────────────────────────────────────────────────────────────────────────────────────────
let tal: HashMap<&str, u32> = TAL.iter().copied().collect();
let kostnad: HashMap<&str, f32> = KOSTNAD_MS.iter().copied().collect();
let ord_re = re(r"[a-zåäöé]+");
// (scen, slag, namn, antal, källa, grafik)
let mut poster: Vec<(usize, &'static str, String, u32, &'static str, &'static str)> = vec![];
let mut scen_ms: Vec<f32> = vec![]; let mut scen_massa: Vec<bool> = vec![];
for (si, s) in scener.iter().enumerate() {
    let ord: Vec<&str> = ord_re.find_iter(&s.text).map(|m| m.as_str()).collect();
    // personer: namngivna (data) + grupperna i planen, med räkneord ur texten om det finns
    let mut ms = 0.0f32; let mut massa = false;
    let mut grupp_n = 0u32;
    for (g, std_n) in GRUPPER {
        if !s.figurer.contains(*g) && !s.text.contains(g) { continue; }
        let sista = g.split(' ').last().unwrap_or(g);
        let n = ord.windows(2).filter(|w| w[1] == sista).filter_map(|w| tal.get(w[0]).copied()).max().unwrap_or(*std_n);
        if n > TAK { massa = true; }
        let n = n.min(TAK); grupp_n += n;
        poster.push((si, "grupp", g.to_string(), n, if s.figurer.contains(*g) { "planen" } else { "texten" }, "rigg"));
    }
    let namngivna = s.pers.len() as u32;
    if namngivna > 0 { poster.push((si, "person", "namngivna".into(), namngivna, "data", "rigg")); }
    ms += (grupp_n + namngivna) as f32 * kostnad["person"];
    // djur och saker ur ordlistan; antalet = största räkneordet före ordet i scenen (annars 1)
    let mut hitta: BTreeMap<String, u32> = BTreeMap::new();
    for (i, w) in ord.iter().enumerate() {
        let wl = w.chars().count();
        // ordet = formen, eller formens stam + en svensk böjningsändelse (åsna → åsnan, åsnor; får → fåren)
        let _ = wl;
        let Some((_, h, _)) = former.iter().filter(|(st, _, _)| w.strip_prefix(st.as_str()).map(|rest| if st.chars().count() <= 3 || BARA_BOJD.contains(&st.as_str()) { if BARA_BOJD.contains(&st.as_str()) { !rest.is_empty() && ANDELSER.contains(&rest) } else { rest.is_empty() } } else { ANDELSER.contains(&rest) }).unwrap_or(false)).max_by_key(|x| x.2) else { continue };
        if INTE_SAKER.contains(&h.as_str()) { continue; }
        let n = if i > 0 { tal.get(ord[i - 1]).copied().unwrap_or(1) } else { 1 };
        let e = hitta.entry(h.clone()).or_insert(0); *e = (*e).max(n);
    }
    for (h, n) in hitta {
        let djur = djurikon.get(&h).copied().unwrap_or(false);
        if n > TAK { massa = true; }
        let n2 = n.min(TAK);
        ms += n2 as f32 * kostnad[if djur { "djur" } else { "sak" }];
        poster.push((si, if djur { "djur" } else { "sak" }, h.clone(), n2, "texten", grafik(&h)));
    }
    // liv i bakgrunden ur platsen (regel, inte texten)
    if let Some(l) = LIV.iter().find(|l| l.plats == s.plats) {
        for (slag, n, g) in [("fågel", l.faglar, "generator saknas"), ("insekt", l.insekter, "generator saknas"), ("vardagsfolk", l.vardagsfolk, "rigg"), ("växt", l.vaxter, "pensel")] {
            if n == 0 { continue; }
            ms += n as f32 * kostnad[slag];
            poster.push((si, "liv", slag.to_string(), n, "regel", g));
        }
    }
    // landmärken: en stor plats som ska kännas igen (handritas en gång, används i alla scener där)
    for o in s.ort.split(',').map(str::trim) { if landmarken.contains(o) { poster.push((si, "landmärke", o.to_string(), 1, "planen", "handritas en gång")); } }
    scen_ms.push(ms); scen_massa.push(massa);
}

// ── hur kapitlen visas (förslag) ───────────────────────────────────────────────────────────────────────────────
let mut lage: BTreeMap<(String, u32), &'static str> = BTreeMap::new();
for ((bok, kap), text) in &kapiteltext {
    let vald = VALD.iter().map(|w| text.matches(w).count()).sum::<usize>();
    let slakt = SLAKT.iter().map(|w| text.matches(w).count()).sum::<usize>();
    let l = if LASNING_BOCKER.contains(&bok.as_str()) { "läsning" } else if slakt >= 6 { "läsning (släktlista)" }
        else if vald >= VALD_GRANS { "rulle (våld: läses upp)" } else if spel_kap.contains(&(bok.clone(), *kap)) { "spel" } else { "film" };
    lage.insert((bok.clone(), *kap), l);
}

// ── databasen ──────────────────────────────────────────────────────────────────────────────────────────────────
let fil = "ut/behov/behov.sqlite"; mkdir("ut/behov")?; if exists(fil) { rm(fil)?; }
let ut = sqlite(fil)?;
ut.execute_batch("CREATE TABLE scen(id INT PRIMARY KEY, bok TEXT, kap INT, v0 INT, v1 INT, plats TEXT, ort TEXT, lage TEXT, ms REAL, massa INT);
CREATE TABLE post(scen INT, slag TEXT, namn TEXT, antal INT, kalla TEXT, grafik TEXT); BEGIN;")?;
for (i, s) in scener.iter().enumerate() { ut.execute("INSERT INTO scen VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)", rusqlite::params![i as i64, s.bok, s.kap, s.v0, s.v1, s.plats, s.ort, lage[&(s.bok.clone(), s.kap)], scen_ms[i] as f64, scen_massa[i] as i64])?; }
for p in &poster { ut.execute("INSERT INTO post VALUES (?1,?2,?3,?4,?5,?6)", rusqlite::params![p.0 as i64, p.1, p.2, p.3, p.4, p.5])?; }
ut.execute_batch("COMMIT; CREATE INDEX ps ON post(scen);")?;

// ── rapporten för hela Bibeln ─────────────────────────────────────────────────────────────────────────────────
let n_sc = scener.len();
let i_lage = |l: &str| scener.iter().enumerate().filter(|(_, s)| lage[&(s.bok.clone(), s.kap)].starts_with(l)).count();
let visas = scener.iter().enumerate().filter(|(_, s)| { let l = lage[&(s.bok.clone(), s.kap)]; l == "spel" || l == "film" }).map(|(i, _)| i).collect::<HashSet<_>>();
// mängderna, räknat i förekomster (en sort i en scen = en förekomst) bland scener som ska visas med bild
let mut a = 0usize; let mut b = 0usize; let mut c = 0usize; let mut b_gjort = 0usize;
let mut per_sort: HashMap<String, (usize, &str, &str)> = HashMap::new();
for p in poster.iter().filter(|p| visas.contains(&p.0)) {
    match p.5 { "rigg" | "pensel" => a += 1, "handritad" => { b += 1; b_gjort += 1; } "ikon" => c += 1, _ => b += 1 }
    let e = per_sort.entry(format!("{}\t{}", p.1, p.2)).or_insert((0, p.5, p.1)); e.0 += 1;
}
let tot = (a + b + c).max(1);
let pct = |x: usize| 100.0 * x as f64 / tot as f64;
let mut md = format!("# Scenbehovet – hela Bibeln (gen/behov.rs)\n\nInget ritat, bara siffror. {} scener i {} kapitel (scen = verser i följd med samma plats och ort i seriens plan). Ändra antagandena i `design/behov.rs` och kör om ({:.1} s).\n\n", n_sc, kapiteltext.len(), t0.elapsed().as_secs_f64());
md += &format!("## Hur scenerna visas (förslag)\n\n| Sätt | Scener |\n|---|---|\n| spel | {} |\n| film | {} |\n| rulle (våld, läses upp) | {} |\n| läsning (poesi, brev, lag, släktlistor) | {} |\n\n", i_lage("spel"), i_lage("film"), i_lage("rulle"), i_lage("läsning"));
md += &format!("## De tre mängderna (förekomster i scener med bild: {tot})\n\n| Mängd | Förekomster | Andel | Vad |\n|---|---|---|---|\n| **A** beräknas och ritas automatiskt | {a} | {:.0} % | figurer (riggen), växter, stenar, hus … (penseln) |\n| **B** ritas för hand | {b} | {:.0} % | {b_gjort} redan handritade; resten saknas (landmärken, föremål utan form, fåglar och insekter tills generatorn finns) |\n| **C** visas på ett annat sätt | {c} | {:.0} % | ikon som platshållare tills vidare; massor över {TAK} visas som massa |\n\n", pct(a), pct(b), pct(c));
md += "## Handarbetet: det som saknas, flest scener först\n\nVarje rad ritas en gång och används sedan i alla scener där den behövs.\n\n| Sort | Namn | Scener | Läge |\n|---|---|---|---|\n";
for (k, (n, g, _)) in per_sort.iter().filter(|(_, v)| v.1 != "rigg" && v.1 != "pensel" && v.1 != "handritad").sorted_by(|x, y| y.1.0.cmp(&x.1.0)).into_iter().take(40) { let (s, nm) = k.split_once('\t').unwrap(); md += &format!("| {s} | {nm} | {n} | {g} |\n"); }
let tunga: Vec<usize> = (0..n_sc).filter(|i| visas.contains(i)).sorted_by(|x, y| scen_ms[*y].total_cmp(&scen_ms[*x])).into_iter().take(15).collect();
let over = (0..n_sc).filter(|i| visas.contains(i) && scen_ms[*i] > BUDGET_MS).count();
let over_mal = (0..n_sc).filter(|i| visas.contains(i) && scen_ms[*i] > MAL_MS).count();
md += &format!("\n## Bildtakten (grov modell, kalibreras med Mätprov)\n\n{over} scener över {BUDGET_MS} ms (144 bilder/s med marginal), {over_mal} över {MAL_MS} ms (600 bilder/s). {} scener har en massa över {TAK}.\n\n| Scen | Plats | ms | Massa |\n|---|---|---|---|\n", scen_massa.iter().filter(|x| **x).count());
for i in tunga { let s = &scener[i]; md += &format!("| {} {}:{}–{} | {} {} | {:.2} | {} |\n", s.bok, s.kap, s.v0, s.v1, s.plats, s.ort, scen_ms[i], if scen_massa[i] { "ja" } else { "" }); }
md += "\n## Per bok\n\n| Bok | Scener | spel | film | rulle | läsning | A % | handarbete (förekomster) | tyngsta ms |\n|---|---|---|---|---|---|---|---|---|\n";
for bok in &bokordning {
    let ids: Vec<usize> = (0..n_sc).filter(|i| scener[*i].bok == *bok).collect();
    let l = |x: &str| ids.iter().filter(|i| lage[&(bok.clone(), scener[**i].kap)].starts_with(x)).count();
    let ps: Vec<_> = poster.iter().filter(|p| scener[p.0].bok == *bok && visas.contains(&p.0)).collect();
    let pa = ps.iter().filter(|p| p.5 == "rigg" || p.5 == "pensel").count();
    let pb = ps.iter().filter(|p| !matches!(p.5, "rigg" | "pensel" | "ikon" | "handritad")).count();
    let mx = ids.iter().map(|i| scen_ms[*i]).fold(0.0f32, f32::max);
    md += &format!("| {bok} | {} | {} | {} | {} | {} | {:.0} | {pb} | {:.2} |\n", ids.len(), l("spel"), l("film"), l("rulle"), l("läsning"), 100.0 * pa as f64 / ps.len().max(1) as f64, mx);
}
write("ut/behov/BEHOV.md", &md)?;
// en sida per bok: varje scen med sina siffror
for bok in &bokordning {
    let mut b = format!("# Scenbehovet: {bok} (gen/behov.rs)\n\n| Scen | Plats | Ort | Visas | ms | Behov |\n|---|---|---|---|---|---|\n");
    for (i, s) in scener.iter().enumerate().filter(|(_, s)| s.bok == *bok) {
        let behov = poster.iter().filter(|p| p.0 == i).map(|p| format!("{} {}{}", p.3, p.2, match p.5 { "saknas" | "generator saknas" => "⚠", "ikon" => "°", _ => "" })).join(", ");
        b += &format!("| {}:{}–{} | {} | {} | {} | {:.2} | {} |\n", s.kap, s.v0, s.v1, s.plats, s.ort, lage[&(bok.clone(), s.kap)], scen_ms[i], behov);
    }
    write(&format!("ut/behov/{bok}.md"), &b)?;
}
println!("behov: {n_sc} scener, {} poster · A {:.0} % · B {:.0} % · C {:.0} % · {over} scener över {BUDGET_MS} ms · {:.1} s → ut/behov/BEHOV.md", poster.len(), pct(a), pct(b), pct(c), t0.elapsed().as_secs_f64());
check!(n_sc > 1000, "för få scener");
