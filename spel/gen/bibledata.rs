#!/usr/bin/env rsk
---
[dependencies]
zip = "2"
---
//! gen: table: BibleData som tredje vittne (Brady Stephenson, CC BY 4.0; användaren 2026-12-16: "du kan nu använda all
//! data som är relevant") — bible-data-main.zip (../../bibel/kalla/oppna) → nya tabeller i lib/bibeldata.sqlite:
//!   bd_person(id, namn_en, unikt, kon, theo, namn_sv, verser)   – personen, och samma person i Theographic (flest gemensamma verser)
//!   bd_vers_person(nyckel, id, etikett, typ)                     – vem varje namn ELLER titel i versen syftar på ("the king" → David)
//!   bd_vers_plats(nyckel, id, etikett)                           – platserna i versen
//!   bd_relation(id1, typ, id2, nyckel)                           – släktskap och band (far, mor, hustru …)
//! + ut/bibeldata/BIBLEDATA.md: hur väl BibleData och Theographic är överens om vilka personer som finns i en vers.
//! Körs efter gen/bibeldata.rs (som bygger om databasen); rör bara sina egna tabeller. Ingen verstext.
//!   rsk gen/bibledata.rs   (i spel/)
let t0 = std::time::Instant::now();
let zipfil = "../../bibel/kalla/oppna/bible-data-main.zip";
let mut a = zip::ZipArchive::new(std::fs::File::open(zipfil)?)?;
let mut las = |fil: &str| -> Result<Vec<IndexMap<String, String>>> {
    let mut s = String::new();
    use std::io::Read;
    a.by_name(&format!("bible-data-main/{fil}"))?.read_to_string(&mut s)?;
    let s = s.trim_start_matches('\u{feff}').to_string();
    let mut r = csv::Reader::from_reader(s.as_bytes());
    let h: Vec<String> = r.headers()?.iter().map(|x| x.trim_start_matches('\u{feff}').to_string()).collect();
    let mut ut = vec![];
    for rec in r.records() { let rec = rec?; ut.push(h.iter().cloned().zip(rec.iter().map(String::from)).collect()); }
    Ok(ut)
};
let personer = las("BibleData-Person.csv")?;
let etiketter = las("BibleData-PersonLabel.csv")?;
let pv = las("BibleData-PersonVerse.csv")?;
let plv = las("BibleData-PlaceVerse.csv")?;
let rel = las("BibleData-PersonRelationship.csv")?;
let etikett_typ: HashMap<String, String> = etiketter.iter().map(|r| (r["person_label_id"].clone(), r["label_type"].clone())).collect();

let db = sqlite("lib/bibeldata.sqlite")?;
// ---- Theographic: personer och deras verser (för bron) ----
let mut theo_namn: HashMap<String, Vec<String>> = HashMap::new(); // namn_en (gemener) → id
let mut theo_sv: HashMap<String, String> = HashMap::new();
for r in sql_rows(&db, "select id, namn_en, namn_sv from person", [])? {
    let id = r["id"].as_str().unwrap_or("").to_string();
    theo_namn.entry(r["namn_en"].as_str().unwrap_or("").to_lowercase()).or_default().push(id.clone());
    theo_sv.insert(id, r["namn_sv"].as_str().unwrap_or("").to_string());
}
let mut theo_vers: HashMap<String, HashSet<String>> = HashMap::new(); // id → verser
let mut vers_theo: HashMap<String, BTreeSet<String>> = HashMap::new(); // vers → id
for r in sql_rows(&db, "select nyckel, id from vers_person", [])? {
    let (n, id) = (r["nyckel"].as_str().unwrap_or("").to_string(), r["id"].as_str().unwrap_or("").to_string());
    theo_vers.entry(id.clone()).or_default().insert(n.clone());
    vers_theo.entry(n).or_default().insert(id);
}
// ---- BibleData: personernas verser ----
let mut bd_vers: HashMap<String, HashSet<String>> = HashMap::new();
for r in &pv { bd_vers.entry(r["person_id"].clone()).or_default().insert(r["reference_id"].clone()); }
// ---- bron: samma engelska namn, flest gemensamma verser (minst en) ----
let mut bro: HashMap<String, String> = HashMap::new();
for p in &personer {
    let id = &p["person_id"];
    let namn = p["person_name"].to_lowercase();
    let Some(kand) = theo_namn.get(&namn) else { continue };
    let mina = bd_vers.get(id).cloned().unwrap_or_default();
    let basta = kand.iter().map(|t| (t, theo_vers.get(t).map(|v| v.intersection(&mina).count()).unwrap_or(0))).max_by_key(|x| x.1);
    if let Some((t, n)) = basta { if n > 0 { bro.insert(id.clone(), t.clone()); } }
}
// ---- skriv ----
db.execute_batch("DROP TABLE IF EXISTS bd_person; DROP TABLE IF EXISTS bd_vers_person; DROP TABLE IF EXISTS bd_vers_plats; DROP TABLE IF EXISTS bd_relation;
CREATE TABLE bd_person(id TEXT PRIMARY KEY, namn_en TEXT, unikt TEXT, kon TEXT, theo TEXT, namn_sv TEXT, verser INT);
CREATE TABLE bd_vers_person(nyckel TEXT, id TEXT, etikett TEXT, typ TEXT);
CREATE TABLE bd_vers_plats(nyckel TEXT, id TEXT, etikett TEXT);
CREATE TABLE bd_relation(id1 TEXT, typ TEXT, id2 TEXT, nyckel TEXT);")?;
db.execute_batch("BEGIN")?;
{
    let mut st = db.prepare("INSERT INTO bd_person VALUES (?1,?2,?3,?4,?5,?6,?7)")?;
    for p in &personer {
        let id = &p["person_id"];
        let theo = bro.get(id).cloned().unwrap_or_default();
        st.execute(rusqlite::params![id, p["person_name"], p["unique_attribute"], p["sex"], theo, theo_sv.get(&theo).cloned().unwrap_or_default(), bd_vers.get(id).map(|v| v.len()).unwrap_or(0) as i64])?;
    }
    let mut st = db.prepare("INSERT INTO bd_vers_person VALUES (?1,?2,?3,?4)")?;
    for r in &pv { st.execute(rusqlite::params![r["reference_id"], r["person_id"], r["person_label"], etikett_typ.get(&r["person_label_id"]).cloned().unwrap_or_default()])?; }
    let mut st = db.prepare("INSERT INTO bd_vers_plats VALUES (?1,?2,?3)")?;
    for r in &plv { st.execute(rusqlite::params![r["reference_id"], r["place_id"], r["place_label"]])?; }
    let mut st = db.prepare("INSERT INTO bd_relation VALUES (?1,?2,?3,?4)")?;
    for r in &rel { st.execute(rusqlite::params![r["person_id_1"], r["relationship_type"], r["person_id_2"], r["reference_id"]])?; }
}
db.execute_batch("COMMIT; CREATE INDEX IF NOT EXISTS bd_vp_n ON bd_vers_person(nyckel); CREATE INDEX IF NOT EXISTS bd_vp_i ON bd_vers_person(id);")?;
// ---- överens per vers: BibleData (genom bron) mot Theographic ----
let mut vers_bd: HashMap<String, BTreeSet<String>> = HashMap::new();
let mut utan_bro = 0usize;
for r in &pv { match bro.get(&r["person_id"]) { Some(t) => { vers_bd.entry(r["reference_id"].clone()).or_default().insert(t.clone()); } None => utan_bro += 1 } }
let (mut bada, mut lika, mut bara_bd, mut bara_theo) = (0usize, 0usize, 0usize, 0usize);
for (v, b) in &vers_bd { if let Some(t) = vers_theo.get(v) { bada += 1; if b == t { lika += 1; } bara_bd += b.difference(t).count(); bara_theo += t.difference(b).count(); } }
let titlar = pv.iter().filter(|r| etikett_typ.get(&r["person_label_id"]).map(|t| t != "proper name").unwrap_or(false)).count();
let pct = |a: usize, b: usize| if b > 0 { format!("{:.0} %", 100.0 * a as f64 / b as f64) } else { "–".into() };
let md = format!("# BibleData – tredje vittnet\n\nGENERATED by gen/bibledata.rs ({:.1} s). Brady Stephenson, BibleData, CC BY 4.0. Ingen verstext.\n\n| mått | värde |\n|---|---|\n| personer | {} |\n| personer kopplade till Theographic (samma namn, flest gemensamma verser) | {} ({}) |\n| omnämnanden person–vers | {} |\n| varav med titel eller omskrivning (\"kungen\", \"hans far\") | {titlar} |\n| omnämnanden utan koppling | {utan_bro} |\n| platser–vers | {} |\n| släktskap och band | {} |\n| verser där båda har personer | {bada} |\n| verser där båda har exakt samma personer | {lika} ({}) |\n| personer bara hos BibleData i en vers (oftast titlar Theographic saknar) | {bara_bd} |\n| personer bara hos Theographic i en vers | {bara_theo} |\n",
    t0.elapsed().as_secs_f64(), personer.len(), bro.len(), pct(bro.len(), personer.len()), pv.len(), plv.len(), rel.len(), pct(lika, bada));
write("ut/bibeldata/BIBLEDATA.md", &md)?;
println!("bibledata: {} personer ({} kopplade till Theographic), {} omnämnanden ({titlar} titlar), {} platser–vers, {} band; samma personer i {} av verserna → lib/bibeldata.sqlite, ut/bibeldata/BIBLEDATA.md", personer.len(), bro.len(), pv.len(), plv.len(), rel.len(), pct(lika, bada));
