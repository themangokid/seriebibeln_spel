#!/usr/bin/env rx
//! inputs: spel/PROTOKOLL.md gen/*.rs dev/*.rs dev/checks/*.rs spel/gen/*.rs spel/dev/*.rs spel/design/*.rs spel/examples/*.rs spel/src/*.rs spel/src/bin/*.rs
//! Protokollet stämmer med projektet:
//!   1. varje sökväg i `…` i spel/PROTOKOLL.md finns (utom de som står som "byggs");
//!   2. varje generator, verktyg, kontroll, frö och probe i projektet nämns i protokollet – annars kan ett steg fattas.
let md = read("spel/PROTOKOLL.md")?;
// 1. sökvägar i backticks
let mut saknas = vec![];
for (i, del) in md.split('`').enumerate() {
    if i % 2 == 0 { continue; }
    let ord = del.split_whitespace().find(|w| w.ends_with(".rs") || w.ends_with(".md") || w.ends_with(".tsv")).unwrap_or("");
    if ord.is_empty() { continue; }
    let rad = md.lines().find(|l| l.contains(del)).unwrap_or("");
    if rad.contains("**byggs") && rad.find("**byggs").unwrap() < rad.find(del).unwrap_or(0) { continue; }
    let namn = ord.trim_end_matches(|c| c == ',' || c == ')');
    // mönster med platshållare (BOK, K.V) är inga riktiga filer
    if namn.contains("BOK") || namn.contains("K.V") { continue; }
    let kandidater = [namn.to_string(), format!("spel/{namn}"), format!("../bibel/data/{namn}"), format!("spel/ut/{namn}")];
    let hittad = kandidater.iter().any(|k| exists(k)) || glob(&format!("**/{}", namn.rsplit('/').next().unwrap()))?.len() > 0;
    if !hittad { saknas.push(namn.to_string()); }
}
// 2. projektets verktyg som protokollet inte nämner
let mut onamnda = vec![];
for monster in ["gen/*.rs", "dev/*.rs", "dev/checks/*.rs", "spel/gen/*.rs", "spel/dev/*.rs", "spel/design/*.rs", "spel/examples/*.rs", "spel/src/bin/*.rs"] {
    for p in glob(monster)? {
        let stam = p.stem();
        if !md.contains(&format!("{stam}.rs")) && !md.contains(&format!("verk {stam}")) { onamnda.push(p.s()); }
    }
}
// verk-underkommandon
let verk = read("spel/src/bin/verk.rs")?;
for l in verk.lines().filter(|l| l.starts_with("//!   verk ")) {
    let kmd = l.trim_start_matches("//!   verk ").split_whitespace().next().unwrap_or("");
    if !md.contains(&format!("verk {kmd}")) { onamnda.push(format!("verk {kmd}")); }
}
println!("sökvägar som inte finns ({}): {}", saknas.len(), saknas.join(", "));
println!("verktyg som protokollet inte nämner ({}):\n  {}", onamnda.len(), onamnda.join("\n  "));
check!(saknas.is_empty() && onamnda.is_empty(), "protokollet och projektet går isär");
