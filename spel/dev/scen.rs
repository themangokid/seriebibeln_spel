#!/usr/bin/env rx
//! Kedja: en ny scen ur valfri bok, från noll – inget kompileras (manuset läses ur bibeltexten vid körning).
//!   rx dev/scen.rs BOK K:V-K:V [STEG=500]     t.ex. rx dev/scen.rs GEN 3:8-3:13
need_file("target/snabb/verk")?;
let a = args();
check!(a.len() >= 2, "rx dev/scen.rs BOK K:V-K:V [STEG]");
let (bok, omr, steg) = (a[0].clone(), a[1].clone(), a.get(2).cloned().unwrap_or("500".into()));
let t0 = std::time::Instant::now();
sh!("rm -f /tmp/scen-*.svg")?;
let ut = sh!("target/snabb/verk scen {bok} {omr} {steg}")?;
let spelat = t0.elapsed().as_secs_f64();
mkdir("ut/scen")?;
let mut n = 0;
for (i, rad) in ut.lines().enumerate() {
    let f = format!("/tmp/scen-{i:03}.svg");
    if !exists(&f) { continue; }
    let vers = rad.split_whitespace().rev().nth(1).unwrap_or("").replace(':', "_");
    sh!("rsvg-convert -w 1200 {f} -o ut/scen/{bok}-{i:02}-{vers}.png")?; n += 1;
    println!("  {rad}");
}
println!("{n} bilder i ut/scen/ på {:.1} s (spelat {spelat:.1} s, inget kompilerat)", t0.elapsed().as_secs_f64());
