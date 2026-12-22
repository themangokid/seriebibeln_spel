#!/usr/bin/env rx
//! use: sql
//! gen: table: personerna i varje vers som text (2026-12-16) – lib/bibeldata.sqlite (Theographic + BibleData genom bron)
//!   → ut/lage/vers_personer.tsv (`bok kap vers namn person`). examples/lage.rs läser den för att skilja två personer med
//!   samma namn (Jakob som dödas i Apg 12:2 är inte Herrens bror Jakob i Apg 15) – spelet har ingen sqlite.
//!   Också platserna: ut/lage/vers_platser.tsv (`bok kap vers ordet i texten plats typ lat lon`) och ut/lage/platser.tsv
//!   (`plats typ lat lon`), så att verktyget kan följa vart folk går ("Abram drog ner till Egypten") och jämföra med scenens ort.
let db = sqlite("lib/bibeldata.sqlite")?;
let mut rader: BTreeSet<String> = BTreeSet::new();
for r in sql_rows(&db, "SELECT v.nyckel, p.namn_sv s, p.id FROM vers_person v JOIN person p ON p.id = v.id WHERE p.namn_sv != '' UNION SELECT v.nyckel, b.namn_sv, b.theo FROM bd_vers_person v JOIN bd_person b ON b.id = v.id WHERE b.namn_sv != '' AND b.theo != ''", [])? {
    let n = r["nyckel"].as_str().unwrap_or("");
    let Some((bok, kv)) = n.split_once(' ') else { continue };
    let Some((k, v)) = kv.split_once(':') else { continue };
    rader.insert(format!("{bok}\t{k}\t{v}\t{}\t{}", r["s"].as_str().unwrap_or(""), r["id"].as_str().unwrap_or("")));
}
mkdir("ut/lage")?;
write("ut/lage/vers_personer.tsv", &(rader.iter().cloned().collect::<Vec<_>>().join("\n") + "\n"))?;
println!("personerna per vers: {} rader → ut/lage/vers_personer.tsv", rader.len());

let mut vp: BTreeSet<String> = BTreeSet::new();
for r in sql_rows(&db, "SELECT v.nyckel, v.sv_ord, p.namn_sv, p.typ, p.lat, p.lon FROM vers_plats v JOIN plats p ON p.id = v.id WHERE v.sv_ord != '' AND p.namn_sv != '' AND p.lat IS NOT NULL", [])? {
    let n = r["nyckel"].as_str().unwrap_or("");
    let Some((bok, kv)) = n.split_once(' ') else { continue };
    let Some((k, v)) = kv.split_once(':') else { continue };
    vp.insert(format!("{bok}\t{k}\t{v}\t{}\t{}\t{}\t{}\t{}", r["sv_ord"].as_str().unwrap_or(""), r["namn_sv"].as_str().unwrap_or(""), r["typ"].as_str().unwrap_or(""), r["lat"], r["lon"]));
}
write("ut/lage/vers_platser.tsv", &(vp.iter().cloned().collect::<Vec<_>>().join("\n") + "\n"))?;
let mut pl: BTreeMap<String, String> = BTreeMap::new();
for r in sql_rows(&db, "SELECT namn_sv, typ, lat, lon, verser FROM plats WHERE namn_sv != '' AND lat IS NOT NULL ORDER BY verser", [])? {
    // samma namn två gånger: den som nämns oftast vinner (sist i ordningen)
    pl.insert(r["namn_sv"].as_str().unwrap_or("").to_string(), format!("{}\t{}\t{}", r["typ"].as_str().unwrap_or(""), r["lat"], r["lon"]));
}
write("ut/lage/platser.tsv", &pl.iter().map(|(k, v)| format!("{k}\t{v}\n")).collect::<String>())?;
println!("platserna per vers: {} rader, {} platser → ut/lage/vers_platser.tsv, platser.tsv", vp.len(), pl.len());
