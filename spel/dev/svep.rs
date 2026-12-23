#!/usr/bin/env rx
//! Kedja: kör det färdigbyggda verktyget `verk mala` för varje sort (eller en) med samma reglage,
//! ett kontaktark per sort i /tmp/ark/. Ingenting kompileras mellan körningarna (dok/STRATEGI.md, avsnitt 4).
//!   rx dev/svep.rs [SORT|alla] [fro=A..B] [lov= budget= gras= ojamn= farg=…]
//!   rx dev/svep.rs alla lov=1.2 budget=0.8
need_file("target/snabb/verk")?;
let a = args();
let vad = a.get(0).cloned().unwrap_or("alla".into());
let reglage = a.iter().skip(1).cloned().collect::<Vec<_>>().join(" ");
let fro = if reglage.contains("fro=") { String::new() } else { "fro=0..12".into() };
let sorter: Vec<String> = if vad == "alla" { ["busk", "trad", "oliv", "palm", "vass", "sten", "hus", "tuva"].iter().map(|s| s.to_string()).collect() } else { vec![vad] };
mkdir("/tmp/ark")?;
let t = std::time::Instant::now();
for s in &sorter {
    let ut = sh!("target/snabb/verk mala {s} {fro} {reglage} ut=/tmp/ark/{s}.svg")?;
    let el: Vec<usize> = ut.lines().filter_map(|l| l.split(':').nth(1)?.split_whitespace().next()?.parse().ok()).collect();
    println!("{s:<5} {} frön, element {}–{}  → /tmp/ark/{s}.svg", el.len(), el.iter().min().unwrap_or(&0), el.iter().max().unwrap_or(&0));
}
println!("{} sorter på {:.0} ms", sorter.len(), t.elapsed().as_secs_f64() * 1000.0);
