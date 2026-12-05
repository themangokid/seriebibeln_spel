#!/usr/bin/env rx
//! Kedja: en ny scen ur valfri bok, från noll. Manus ur bibeltexten → bygge (profil snabb) → bilder → PNG,
//! och sedan tillbaka till Markus (spelets ordinarie manus). Tid per steg skrivs ut.
//!   rx dev/scen.rs BOK K:V-K:V [STEG=500]     t.ex. rx dev/scen.rs GEN 3:8-3:13
let a = args();
check!(a.len() >= 2, "rx dev/scen.rs BOK K:V-K:V [STEG]");
let (bok, omr, steg) = (a[0].clone(), a[1].clone(), a.get(2).cloned().unwrap_or("500".into()));
let t0 = std::time::Instant::now();
let mut tid = |namn: &str, t: &mut std::time::Instant| { println!("{namn:<22} {:>5.1} s", t.elapsed().as_secs_f64()); *t = std::time::Instant::now(); };
let mut t = std::time::Instant::now();
sh!("rx gen/manus.rs {bok} {omr}")?; sh!("rx gen/rollista.rs")?; tid("manus och roller", &mut t);
let (kod, _, fel) = sh_full("cargo build -q --profile snabb --bin verk")?; check!(kod == 0, "{fel}"); tid("bygge (snabb)", &mut t);
sh!("rm -f /tmp/scen-*.svg")?;
let ut = sh!("target/snabb/verk scen {omr} {steg}")?; tid("scenen spelas", &mut t);
mkdir("ut/scen")?;
let mut png = vec![];
for (i, rad) in ut.lines().enumerate() {
    let f = format!("/tmp/scen-{i:03}.svg");
    if !exists(&f) { continue; }
    let p = format!("ut/scen/{bok}-{i:02}-{}.png", rad.split_whitespace().rev().nth(1).unwrap_or("").replace(':', "_"));
    sh!("rsvg-convert -w 1200 {f} -o {p}")?; png.push(p);
    println!("  {rad}");
}
tid("bilder (PNG)", &mut t);
sh!("rx gen/manus.rs MRK 1:1-16:20")?;
let (kod, _, fel) = sh_full("cargo build -q --profile snabb --bins")?; check!(kod == 0, "{fel}"); tid("tillbaka till Markus", &mut t);
println!("{} bilder i ut/scen/ på {:.1} s", png.len(), t0.elapsed().as_secs_f64());
