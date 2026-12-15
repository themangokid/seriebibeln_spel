#!/usr/bin/env rx
//! Prov: föremålen texten nämner står i scenen (föremålsregistret → src/gen/textsaker.rs → las::plan → Spel::satt_saker).
//! Antalet ur texten ("tolv korgar", "tio kameler"), en blandad hjord för "boskap", inget på öppet vatten, inget ur repliker.
//! rx dev/textsaker.rs   (i spel/; verk byggs av kedjan)
let scen = |bok: &str, st: &str| -> Result<Vec<String>> { Ok(sh!("./target/release/verk scen {} {}", bok, st)?.lines().map(String::from).collect()) };
let saker_i = |rad: &str| -> String { rad.split(" || ").nth(1).unwrap_or("").to_string() };
// Mark 6: berättaren nämner bröden och fiskarna (6:41) och korgarna (6:43); i 6:38 står de bara i repliken
let m = scen("MRK", "6:38-6:44")?;
let v638 = m.iter().find(|l| l.contains(" 6:38 ")).cloned().unwrap_or_default();
check!(saker_i(&v638).is_empty(), "6:38 är replik, inget ska ställas ut: {v638}");
// planen lägger bespisningen på sjön (känt fel i seriens plan): då ställs inget ut alls, i stället för flytande korgar
let sjo = m.iter().any(|l| l.contains(" Sjo"));
let v643 = m.iter().find(|l| l.contains(" 6:43 ")).cloned().unwrap_or_default();
if sjo { check!(saker_i(&v643).is_empty(), "på sjön ska inget flyta: {v643}"); }
// texten utan sjön: antalet följer orden direkt (las::saker_i, samma funktion som planen använder)
let g = scen("GEN", "24:10-24:11")?;
let v2411 = g.last().cloned().unwrap_or_default();
check!(saker_i(&v2411).contains("kamel×10"), "1 Mos 24:10 \"tio kameler\": {v2411}");
let h = scen("GEN", "13:1-13:7")?;
let v136 = h.iter().rev().find(|l| l.contains(" 13:6 ")).cloned().unwrap_or_default();
for s in ["oxe", "tacka", "get"] { check!(saker_i(&v136).contains(s), "1 Mos 13:2 boskap → blandad hjord ({s}): {v136}"); }
// bara berättande böcker: i Psaltaren ställs ingenting ut
let p = scen("PSA", "23:1-23:6")?;
check!(p.iter().all(|l| saker_i(l).is_empty()), "Psaltaren är poesi, inget ska ställas ut");
println!("föremålen ur texten: Mark 6 utan saker i repliken{}, 1 Mos 24 tio kameler, 1 Mos 13 en blandad hjord, Psaltaren tom", if sjo { " och inget på sjön" } else { "" });
