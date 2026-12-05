#!/usr/bin/env rx
//! Städa: storleken på byggkataloger och utdata mot budgeten (STRATEGI.md, avsnitt 2).
//!   rx dev/stada.rs          rapport (varning/fel), inget tas bort
//!   rx dev/stada.rs rensa    tar bort det som kedjan inte använder: debug-byggen, spelets release-bygge,
//!                            och rx-cachen om den är över 1 GB (den byggs upp igen av de skript som används)
let rensa = args().get(0).map(|a| a == "rensa").unwrap_or(false);
let mb = |p: &str| -> u64 { if !exists(p) { return 0; } sh!("du -sb {p}").ok().and_then(|s| s.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) / 1_000_000 };
let hem = std::env::var("HOME").unwrap_or("/root".into());
let rx = format!("{hem}/.rx");
// (namn, sökväg, varning MB, fel MB)
let poster = [("byggen kärnan", "target".to_string(), 1000, 2000), ("byggen spelet", "spel/target".into(), 1200, 2500), ("rx-cachen", rx.clone(), 800, 1500), ("ut/ (genererat)", "ut".into(), 500, 2000), ("repo (.git)", ".git".into(), 200, 1000)];
let mut summa = 0;
for (namn, p, varn, fel) in &poster {
    let m = mb(p); summa += m;
    println!("{namn:<16} {m:>6} MB  {}", if m > *fel { "FEL (över budget)" } else if m > *varn { "varning" } else { "ok" });
}
println!("{:<16} {summa:>6} MB", "totalt");
if rensa {
    for p in ["target/debug", "spel/target/debug", "spel/target/release"] { if exists(p) { let m = mb(p); rm(p)?; println!("tog bort {p} ({m} MB)"); } }
    if mb(&rx) > 1000 { sh!("rx clean")?; println!("rensade rx-cachen"); }
}
