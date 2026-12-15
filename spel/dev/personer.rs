#!/usr/bin/env rx
//! Prov: en figur per person (gen/personer.rs → lib/personer.tsv, 2026-12-15). Går genom spelets egen inläsning
//! (`verk manus`: las::plan och las::rader) och kontrollerar verser där svaret är känt ur texten:
//!   Mark 1:4–1:14 – "Johannes" är Johannes döparen, och han står bara en gång i versen (hans skärmbild: två figurer);
//!   Mark 1:19 och 1:29 – "Johannes" är Sebedaios son och förblir "Johannes";
//!   Matt 2:1 – kung Herodes är Herodes den store; Matt 14:1 – Herodes (Antipas) förblir "Herodes";
//!   Apg 8:5 – Filippus är Filippus evangelisten.
//! Ingen vers i någon av böckerna får ha samma rollnamn två gånger.
//! rx dev/personer.rs   (i spel/, efter att verktygen byggts)
need_file("target/snabb/verk")?;
let ut = "/tmp/personprov";
let (k, _, e) = sh_full(&format!("./target/snabb/verk manus MRK MAT LUK JHN ACT ut={ut}"))?;
check!(k == 0, "verk manus:\n{e}");
// vers → figurerna (raden @plats tid figurer efter versens rad)
let figurer = |bok: &str| -> Result<BTreeMap<(u32, u32), Vec<String>>> {
    let mut m = BTreeMap::new(); let mut vers = (0u32, 0u32);
    for l in lines(&format!("{ut}/{bok}.txt"))? {
        if let Some((a, b)) = l.split_once(':') { if let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) { vers = (a, b); continue; } }
        if let Some(r) = l.strip_prefix('@') { let c: Vec<&str> = r.split('\t').collect(); if c.len() >= 3 { m.insert(vers, c[2].split(',').map(|s| s.to_string()).collect()); } }
    }
    Ok(m)
};
let har = |m: &BTreeMap<(u32, u32), Vec<String>>, kv: (u32, u32), namn: &str| m.get(&kv).map(|f| f.iter().any(|x| x == namn)).unwrap_or(false);
let mrk = figurer("MRK")?;
for v in 4..=14 { if let Some(f) = mrk.get(&(1, v)) { check!(!f.iter().any(|x| x == "Johannes"), "Mark 1:{v}: \"Johannes\" ska vara Johannes döparen ({f:?})"); } }
check!(har(&mrk, (1, 4), "Johannes döparen"), "Mark 1:4 saknar Johannes döparen");
check!(har(&mrk, (1, 19), "Johannes") && !har(&mrk, (1, 19), "Johannes döparen"), "Mark 1:19: Johannes är Sebedaios son");
check!(har(&mrk, (1, 29), "Johannes") && !har(&mrk, (1, 29), "Johannes döparen"), "Mark 1:29: Johannes är Sebedaios son");
let mat = figurer("MAT")?;
check!(har(&mat, (2, 1), "Herodes den store"), "Matt 2:1: kung Herodes är Herodes den store");
check!(har(&mat, (14, 1), "Herodes") && !har(&mat, (14, 1), "Herodes den store"), "Matt 14:1: Herodes är Antipas");
let act = figurer("ACT")?;
check!(act.iter().filter(|(kv, _)| kv.0 == 8).any(|(_, f)| f.iter().any(|x| x == "Filippus evangelisten")), "Apg 8: Filippus är Filippus evangelisten");
// ingen vers har samma rollnamn två gånger
let mut dubbel = vec![];
for b in ["MRK", "MAT", "LUK", "JHN", "ACT"] { for ((k, v), f) in figurer(b)? { let mut s = BTreeSet::new(); for x in &f { if !s.insert(x) { dubbel.push(format!("{b} {k}:{v} {x}")); } } } }
check!(dubbel.is_empty(), "samma person två gånger i versen: {dubbel:?}");
println!("en figur per person: Johannes döparen / Sebedaios son, Herodes den store / Antipas, Filippus evangelisten – rätt");
checks_done();
