#!/usr/bin/env rx
//! use: sql
//! gen: table: personerna i varje vers som text (2026-12-16) – lib/bibeldata.sqlite (Theographic + BibleData genom bron)
//!   → ut/lage/vers_personer.tsv (`bok kap vers namn person`). examples/lage.rs läser den för att skilja två personer med
//!   samma namn (Jakob som dödas i Apg 12:2 är inte Herrens bror Jakob i Apg 15) – spelet har ingen sqlite.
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
