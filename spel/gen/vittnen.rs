#!/usr/bin/env rsk
---
# rsk: features=sql,archive
---
//! gen: table: vittnena – varje öppen källa rå, per vers, utan att slå ihop något. Bibeltexten är den enda sanningen;
//!   källorna är vittnen som kopplas till versnyckeln (`BOK K:V`, vår svenska text).
//!   ../../bibel/kalla/oppna/*.zip + ../../bibel/data/verser.tsv + lib/bibeldata.sqlite (talare, seriens plan)
//!   → ut/vittnen/vittnen.sqlite (vittne, versantal, inventering) + ut/vittnen/{INVENTERING.md, VERSINDELNING.md}
//! Steg 1 (inventering), 2 (versindelningen mot vår text) och underlaget för 3–5 (tools/vittnen.rs BOK K:V-K:V).
//! Hela Bibeln på några sekunder; körs om bara när källorna eller detta program ändras.
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
const KALLA: &str = "../../bibel/kalla/oppna";
let t0 = std::time::Instant::now();

fn ur_zip(zip: &str, fil: &str) -> Result<String> {
    let mut a = zip::ZipArchive::new(std::fs::File::open(format!("{KALLA}/{zip}"))?)?;
    let mut e = a.by_name(fil)?; let mut s = String::new(); e.read_to_string(&mut s)?;
    Ok(s.trim_start_matches('\u{feff}').to_string())
}
fn csv_rader(s: &str) -> Result<Vec<HashMap<String, String>>> {
    let mut r = csv::ReaderBuilder::new().flexible(true).from_reader(s.as_bytes());
    let h: Vec<String> = r.headers()?.iter().map(|x| x.trim_start_matches('\u{feff}').to_string()).collect();
    let mut ut = vec![];
    for rec in r.records() { let rec = rec?; ut.push(h.iter().cloned().zip(rec.iter().map(String::from)).collect()); }
    Ok(ut)
}
fn lista(s: &str) -> Vec<String> { s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect() }
/// jämförelsenyckel för ett engelskt namn: gemener, utan diakritik och utan det som står efter första ordet
/// ("Jesus Christ" → "jesus", "Mount of Olives" → "mount of olives" behålls hel om den är en plats)
fn vika(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'ä' | 'å' => 'a', 'é' | 'è' | 'ë' => 'e', 'ö' | 'ó' => 'o', 'ü' => 'u', _ => c }).filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>().trim().to_string() }

// ── 1. inventering: varje fil i varje arkiv, rader och kolumner ──────────────────────────────────────────────
let mut inv = String::from("# Inventering av källorna (gen/vittnen.rs)\n\nVarje datafil i arkiven i `../bibel/kalla/oppna`: storlek, rader och första raden (kolumnerna).\n\n| Arkiv | Fil | kB | Rader | Första raden |\n|---|---|---|---|---|\n");
let mut inv_rader: Vec<(String, String, u64, usize, String)> = vec![];
for z in ls(KALLA)? {
    if z.ext() != "zip" { continue; }
    let mut a = zip::ZipArchive::new(std::fs::File::open(&z)?)?;
    for i in 0..a.len() {
        let mut e = a.by_index(i)?;
        let namn = e.name().to_string();
        let ok = [".csv", ".tsv", ".txt", ".jsonl"].iter().any(|x| namn.ends_with(x)) && e.size() < 120_000_000;
        if !ok { continue; }
        let mut s = String::new(); if e.read_to_string(&mut s).is_err() { continue; }
        let forsta = s.lines().map(|l| l.trim_start_matches('\u{feff}')).find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(140).collect::<String>().replace('|', "¦");
        inv_rader.push((z.name(), namn.split_once('/').map(|x| x.1.to_string()).unwrap_or(namn.clone()), e.size() / 1024, s.lines().count(), forsta));
    }
}
for r in &inv_rader { inv += &format!("| {} | `{}` | {} | {} | `{}` |\n", r.0, r.1, r.2, r.3, r.4); }
write("ut/vittnen/INVENTERING.md", &inv)?;

// ── vår text: verser per kapitel ──────────────────────────────────────────────────────────────────────────────
let mut vara: BTreeMap<(usize, u32), u32> = BTreeMap::new(); // (bokens ordning, kap) → antal verser
let mut bocker: Vec<String> = vec![];
for l in read("../../bibel/data/verser.tsv")?.lines() {
    let c: Vec<&str> = l.splitn(4, '\t').collect(); if c.len() < 3 { continue; }
    if bocker.last().map(|b| b != c[0]).unwrap_or(true) { bocker.push(c[0].to_string()); }
    let (k, v): (u32, u32) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
    let e = vara.entry((bocker.len() - 1, k)).or_insert(0); *e = (*e).max(v);
}
let bok_nr: HashMap<String, usize> = bocker.iter().enumerate().map(|(i, b)| (b.clone(), i)).collect();

// ── Theographic ──────────────────────────────────────────────────────────────────────────────────────────────
let th = |f: &str| ur_zip("theographic-bible-metadata-master.zip", &format!("theographic-bible-metadata-master/CSV/{f}.csv"));
let mut tb = csv_rader(&th("Books")?)?; tb.sort_by_key(|r| r["bookOrder"].parse::<u32>().unwrap_or(0));
let osis_till: HashMap<String, String> = tb.iter().zip(&bocker).map(|(r, b)| (r["osisName"].clone(), b.clone())).collect();
let fran_osis = |o: &str| -> Option<(String, u32, u32)> { let mut p = o.split('.'); let b = osis_till.get(p.next()?)?; Some((b.clone(), p.next()?.parse().ok()?, p.next()?.parse().ok()?)) };
let mut namn_av: HashMap<String, String> = HashMap::new();
for r in csv_rader(&th("People")?)? { namn_av.insert(r["personLookup"].clone(), r["name"].clone()); }
for r in csv_rader(&th("Places")?)? { namn_av.insert(r["placeLookup"].clone(), r["displayTitle"].clone()); }
// rad i vittnestabellen: (nyckel, källa, slag, id, namn, jämförelsenyckel)
let mut vittne: Vec<(String, &str, &str, String, String, String)> = vec![];
let mut antal: HashMap<&str, BTreeMap<(usize, u32), u32>> = HashMap::new(); // källa → verser per kapitel
for r in csv_rader(&th("Verses")?)? {
    let Some((b, k, v)) = fran_osis(&r["osisRef"]) else { continue };
    let key = format!("{b} {k}:{v}");
    if let Some(&bn) = bok_nr.get(&b) { let e = antal.entry("Theographic").or_default().entry((bn, k)).or_insert(0); *e = (*e).max(v); }
    for id in lista(&r["people"]) { let n = namn_av.get(&id).cloned().unwrap_or_default(); vittne.push((key.clone(), "Theographic", "person", id, n.clone(), vika(&n))); }
    for id in lista(&r["places"]) { let n = namn_av.get(&id).cloned().unwrap_or_default(); vittne.push((key.clone(), "Theographic", "plats", id, n.clone(), vika(&n))); }
}

// ── BibleData (Brady Stephenson, CC BY 4.0): personer och platser per vers, samma bokkoder som vi (USX) ─────────
let bd = |f: &str| ur_zip("bible-data-main.zip", &format!("bible-data-main/{f}.csv"));
let mut bd_namn: HashMap<String, String> = HashMap::new();
for r in csv_rader(&bd("BibleData-Person")?)? { bd_namn.insert(r["person_id"].clone(), r["person_name"].clone()); }
for r in csv_rader(&bd("BibleData-Place")?)? { bd_namn.insert(r["place_id"].clone(), r["place_name"].clone()); }
for r in csv_rader(&bd("BibleData-Reference")?)? {
    let (Some(&bn), Ok(k), Ok(v)) = (bok_nr.get(&r["usx_code"]), r["chapter"].parse::<u32>(), r["verse"].parse::<u32>()) else { continue };
    let e = antal.entry("BibleData").or_default().entry((bn, k)).or_insert(0); *e = (*e).max(v);
}
for (fil, slag, idk) in [("BibleData-PersonVerse", "person", "person_id"), ("BibleData-PlaceVerse", "plats", "place_id")] {
    for r in csv_rader(&bd(fil)?)? {
        let id = r[idk].clone(); if id == "NA" || id.is_empty() { continue; } // NA = ingen person i versen
        let mut n = bd_namn.get(&id).cloned().unwrap_or_else(|| r.get(if slag == "person" { "person_label" } else { "place_label" }).cloned().unwrap_or_default());
        // BibleData har ETT id (YHVH_1) för både Gud och Jesus; ordet i versen (person_label) skiljer dem. Viktigt: Gud syns aldrig, Jesus gör det.
        if id == "YHVH_1" { let l = r["person_label"].to_lowercase(); n = if ["jesus", "christ", "son of man", "son of david", "rabbi", "teacher", "master", "messiah"].iter().any(|x| l.contains(x)) { "Jesus".into() } else { "God".into() }; }
        vittne.push((r["reference_id"].clone(), "BibleData", slag, id, n.clone(), vika(&n)));
    }
}

// ── OpenBible.info geokodning: forntida platser och deras verser ───────────────────────────────────────────────
for l in ur_zip("Bible-Geocoding-Data-main.zip", "Bible-Geocoding-Data-main/data/ancient.jsonl")?.lines() {
    let Ok(v) = parse_json(l) else { continue };
    let (id, n) = (v["id"].as_str().unwrap_or("").to_string(), v["friendly_id"].as_str().unwrap_or("").to_string());
    for vr in v["verses"].as_array().cloned().unwrap_or_default() {
        let Some(usx) = vr["usx"].as_str() else { continue };
        vittne.push((usx.to_string(), "OpenBible", "plats", id.clone(), n.clone(), vika(&n)));
    }
}

// ── talare (MACULA i NT, TAHOT i GT) och seriens plan, ur bibeldatan ──────────────────────────────────────────
let db = sqlite("lib/bibeldata.sqlite")?;
fn st(v: &Value) -> String { v.as_str().map(String::from).unwrap_or_default() }
let sv_en: HashMap<String, String> = sql_rows(&db, "SELECT namn_sv, namn_en FROM person WHERE coalesce(namn_sv,'')<>'' UNION ALL SELECT namn_sv, namn_en FROM plats WHERE coalesce(namn_sv,'')<>''", [])?.iter().map(|r| (st(&r["namn_sv"]), st(&r["namn_en"]))).collect();
let till_en = |sv: &str| sv_en.get(sv).cloned().unwrap_or_else(|| sv.to_string());
for r in sql_rows(&db, "SELECT nyckel, namn, kalla FROM talare", [])? {
    let n = st(&r["namn"]); let k: &str = if st(&r["kalla"]).contains("MACULA") { "MACULA" } else { "TAHOT" };
    vittne.push((st(&r["nyckel"]), k, "talare", String::new(), n.clone(), vika(&till_en(&n))));
}
for r in sql_rows(&db, "SELECT nyckel, ort, figurer, talare FROM plan", [])? {
    let key = st(&r["nyckel"]);
    for o in st(&r["ort"]).split(',').map(str::trim).filter(|x| !x.is_empty()) { vittne.push((key.clone(), "Planen", "ort", String::new(), o.to_string(), vika(&till_en(o)))); }
    for f in st(&r["figurer"]).split(',').map(str::trim).filter(|x| !x.is_empty()) { vittne.push((key.clone(), "Planen", "figur", String::new(), f.to_string(), vika(&till_en(f)))); }
    for t in st(&r["talare"]).split(',').map(str::trim).filter(|x| !x.is_empty()) { vittne.push((key.clone(), "Planen", "talare", String::new(), t.to_string(), vika(&till_en(t)))); }
}

// ── 2. versindelningen: kapitel där en källa har ett annat antal verser än vår text ───────────────────────────
let mut vi = String::from("# Versindelningen (gen/vittnen.rs)\n\nKapitel där en källa har ett annat antal verser än vår svenska text. Där kan en källas vers N vara vår vers N±1, så jämförelser per vers i de kapitlen måste läsas med det i åtanke (översättningstabellen kommer från STEPBible TVTMS när den behövs).\n\n| Källa | Kapitel som skiljer | Exempel (bok kap: vår/källans) |\n|---|---|---|\n");
let mut avvik: Vec<(String, String, u32, u32, u32)> = vec![];
for (kalla, m) in antal.iter().sorted_by_key(|x| x.0) {
    let mut ex = vec![];
    for ((bn, k), &n) in &vara { let o = m.get(&(*bn, *k)).copied().unwrap_or(0); if o != n { avvik.push((kalla.to_string(), bocker[*bn].clone(), *k, n, o)); ex.push(format!("{} {}: {}/{}", bocker[*bn], k, n, o)); } }
    vi += &format!("| {kalla} | {} | {} |\n", ex.len(), ex.iter().take(30).join(", "));
}
write("ut/vittnen/VERSINDELNING.md", &vi)?;

// ── databasen ─────────────────────────────────────────────────────────────────────────────────────────────────
let fil = "ut/vittnen/vittnen.sqlite"; if exists(fil) { rm(fil)?; }
let mut ut = sqlite(fil)?;
ut.execute_batch("CREATE TABLE vittne(nyckel TEXT, kalla TEXT, slag TEXT, id TEXT, namn TEXT, jmf TEXT);
CREATE TABLE versantal(kalla TEXT, bok TEXT, kap INT, vara INT, kallans INT);
CREATE TABLE inventering(arkiv TEXT, fil TEXT, kb INT, rader INT, forsta TEXT);")?;
{ let tx = ut.transaction()?;
  { let mut s = tx.prepare("INSERT INTO vittne VALUES (?1,?2,?3,?4,?5,?6)")?; for r in &vittne { s.execute(rusqlite::params![r.0, r.1, r.2, r.3, r.4, r.5])?; } }
  { let mut s = tx.prepare("INSERT INTO versantal VALUES (?1,?2,?3,?4,?5)")?; for r in &avvik { s.execute(rusqlite::params![r.0, r.1, r.2, r.3, r.4])?; } }
  { let mut s = tx.prepare("INSERT INTO inventering VALUES (?1,?2,?3,?4,?5)")?; for r in &inv_rader { s.execute(rusqlite::params![r.0, r.1, r.2 as i64, r.3 as i64, r.4])?; } }
  tx.commit()?; }
ut.execute_batch("CREATE INDEX vn ON vittne(nyckel);")?;
let per: BTreeMap<String, usize> = vittne.iter().map(|r| format!("{} {}", r.1, r.2)).counts().into_iter().collect();
println!("vittnen: {} rader ({}) · {} filer inventerade · versindelning: {} · {:.1} s",
    vittne.len(), per.iter().map(|(k, n)| format!("{k} {n}")).join(", "), inv_rader.len(),
    antal.keys().sorted().map(|k| format!("{k} {} kapitel skiljer", avvik.iter().filter(|a| a.0 == *k).count())).join(", "), t0.elapsed().as_secs_f64());
check!(vittne.len() > 100_000, "för få vittnesrader");
checks_done();
