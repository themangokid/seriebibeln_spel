#!/usr/bin/env rx
//! gen: pack: litet bibliotek för webbläsaren — lib/bibliotek.bin + src/gen/uppslag.rs → lib/lite.bin (twemoji + alla förlänkade ikoner)
---
[dependencies]
serieverk = { path = ".." }
---
let data: &'static [u8] = Box::leak(read_bytes("lib/bibliotek.bin")?.into_boxed_slice());
let bib = serieverk::pack::las(data).map_err(|e| std::io::Error::other(e))?;
// förlänkade nycklar läses ur den genererade tabellen (samma källa som kärnan kompileras med)
let uppslag = read("src/gen/uppslag.rs")?;
// rader: ("ord", "kort:namn"),
let mut behall: std::collections::BTreeSet<String> = uppslag.lines().filter_map(|l| l.trim().strip_prefix("(\"")).filter_map(|r| r.split("\", \"").nth(1)).map(|k| k.trim_end_matches("\"),").to_string()).collect();
check!(behall.len() > 100, "för få förlänkade ikoner: {}", behall.len());
behall.insert("tw:light-bulb".into());
let alla = bib.till_nya();
let valda: Vec<serieverk::pack::NyIkon> = alla.into_iter().enumerate()
    .filter(|(i, n)| { let ik = &bib.ikoner[*i]; bib.kort(ik) == "tw" || behall.contains(&format!("{}:{}", bib.kort(ik), n.namn)) })
    .map(|(_, n)| n).collect();
let bin = serieverk::pack::skriv(&bib.set, &valda);
write("lib/lite.bin", bin.as_slice())?;
let lite = serieverk::pack::las(Box::leak(bin.clone().into_boxed_slice())).map_err(|e| std::io::Error::other(e))?;
let saknas: Vec<&String> = behall.iter().filter(|k| { let (a, b) = k.split_once(':').unwrap(); lite.hitta(a, b).is_none() }).collect();
println!("lib/lite.bin: {} ikoner, {:.2} MB", valda.len(), bin.len() as f64 / 1e6);
check!(saknas.is_empty(), "förlänkade ikoner saknas i lite: {saknas:?}");
