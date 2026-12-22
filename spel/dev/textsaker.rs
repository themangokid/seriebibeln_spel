#!/usr/bin/env rx
//! Prov: föremålen texten nämner står i scenen (föremålsregistret → src/gen/textsaker.rs → las::plan → Spel::satt_saker).
//! Antalet ur texten ("tolv korgar", "tio kameler"), en blandad hjord för "boskap", inget på öppet vatten, inget ur repliker.
//! rx dev/textsaker.rs   (i spel/; verk byggs av kedjan)
// UTAN_HAND: provet gäller föremålen som räknas ur texten; de handlästa böckerna bestämmer sina egna (Mark 6:38 visar bröden)
let scen = |bok: &str, st: &str| -> Result<Vec<String>> { Ok(sh!("UTAN_BILD=1 UTAN_HAND=1 ./target/snabb/verk scen {} {}", bok, st)?.lines().map(String::from).collect()) };
let saker_i = |rad: &str| -> String { rad.split(" || ").nth(1).unwrap_or("").to_string() };
// Mark 6: berättaren nämner bröden och fiskarna (6:41) och korgarna (6:43); i 6:38 står de bara i repliken.
// 6:32 de far i båten, 6:34 "när Jesus steg i land" → stranden (regi::i_land), 6:47 "ensam på land" byter inte, båten är på sjön
let m = scen("MRK", "6:30-6:50")?;
let rad = |v: &str| m.iter().rev().find(|l| l.contains(&format!(" {v} "))).cloned().unwrap_or_default();
check!(saker_i(&rad("6:38")).is_empty(), "6:38 är replik, inget ska ställas ut: {}", rad("6:38"));
check!(rad("6:32").contains(" Sjo"), "6:32 i båten på sjön: {}", rad("6:32"));
check!(rad("6:34").contains(" Strand"), "6:34 \"steg i land\" → stranden: {}", rad("6:34"));
check!(saker_i(&rad("6:43")).contains("korg×12"), "6:43 tolv korgar på stranden: {}", rad("6:43"));
check!(rad("6:48").contains(" Sjo"), "6:47–48 båten mitt ute på sjön: {}", rad("6:48"));
check!(saker_i(&rad("6:48")).is_empty(), "på sjön står inga föremål: {}", rad("6:48"));
let sjo = true;
// texten utan sjön: antalet följer orden direkt (las::saker_i, samma funktion som planen använder)
let g = scen("GEN", "24:10-24:11")?;
let v2411 = g.last().cloned().unwrap_or_default();
check!(saker_i(&v2411).contains("kamel×10"), "1 Mos 24:10 \"tio kameler\": {v2411}");
let h = scen("GEN", "13:1-13:7")?;
let v136 = h.iter().rev().find(|l| l.contains(" 13:6 ")).cloned().unwrap_or_default();
for s in ["oxe", "tacka", "get"] { check!(saker_i(&v136).contains(s), "1 Mos 13:2 boskap → blandad hjord ({s}): {v136}"); }
// 1 Sam 16:13 "Samuel tog oljehornet": oljehornet, och "bröder" är aldrig bröd (felet 2026-12-15)
let s = scen("1SA", "16:12-16:13")?;
let v1613 = s.last().cloned().unwrap_or_default();
check!(saker_i(&v1613).contains("oljehorn×1") && !saker_i(&v1613).contains("bröd"), "1 Sam 16:13: {v1613}");
let bro = read("src/gen/textsaker.rs")?;
for fel in ["bröder", "fruktar", "fåror", "stolt", "vinna"] { check!(!bro.contains(&format!("(\"{fel}\"")), "{fel} är inget föremål"); }
// bara berättande böcker: i Psaltaren ställs ingenting ut
let p = scen("PSA", "23:1-23:6")?;
check!(p.iter().all(|l| saker_i(l).is_empty()), "Psaltaren är poesi, inget ska ställas ut");
println!("föremålen ur texten: Mark 6 på stranden efter \"steg i land\", tolv korgar, inget i repliken{}, 1 Mos 24 tio kameler, 1 Mos 13 en blandad hjord, 1 Sam 16:13 oljehornet, Psaltaren tom", if sjo { " och inget på sjön" } else { "" });
