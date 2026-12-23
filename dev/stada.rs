#!/usr/bin/env rx
//! Städa: storleken på byggkataloger och utdata mot budgeten (dok/STRATEGI.md, avsnitt 2).
//!   rx dev/stada.rs          rapport (varning/fel), inget tas bort
//!   rx dev/stada.rs rensa    tar bort det som kedjan inte använder: debug-byggen, spelets release-bygge,
//!                            och rx-cachen om den är över 1 GB (den byggs upp igen av de skript som används)
//!   rx dev/stada.rs auto     (i kedjan) över totalbudgetens varning → rensa + gamla dubbletter i deps/
let lage = args().get(0).cloned().unwrap_or_default();
let mut rensa = lage == "rensa";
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
// totalt (dok/STRATEGI.md: gigabyte data är oacceptabelt): varning 1,8 GB, fel 3 GB
let (tot_varn, tot_fel) = (1800, 3000);
println!("{:<16} {summa:>6} MB  {}", "totalt", if summa > tot_fel { "FEL (över budget)" } else if summa > tot_varn { "varning" } else { "ok" });
if lage == "auto" && summa > tot_varn { rensa = true; }
if rensa {
    // samma crate i flera versioner i deps/: de som är mer än ett dygn äldre än den nyaste är rester av gamla bygg
    let mut bort = 0u64;
    for d in ["target/release/deps", "spel/target/snabb/deps", "spel/target/wasm32-unknown-unknown/wasm/deps", "target/wasm32-unknown-unknown/wasm/deps"] {
        if !exists(d) { continue; }
        let mut per: std::collections::HashMap<String, Vec<(std::time::SystemTime, std::path::PathBuf, u64)>> = Default::default();
        for e in std::fs::read_dir(d)?.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let Some((stam, rest)) = n.rsplit_once('-') else { continue };
            let ext = rest.split_once('.').map(|x| x.1).unwrap_or("");
            let md = e.metadata()?;
            per.entry(format!("{stam}.{ext}")).or_default().push((md.modified()?, e.path(), md.len()));
        }
        for (_, mut v) in per { if v.len() < 2 { continue; } v.sort_by_key(|x| std::cmp::Reverse(x.0));
            let ny = v[0].0;
            for (t, p, n) in v.into_iter().skip(1) { if ny.duration_since(t).map(|x| x.as_secs() > 86_400).unwrap_or(false) { std::fs::remove_file(&p)?; bort += n; } }
        }
    }
    println!("gamla dubbletter i deps/: {} MB borttagna", bort / 1_000_000);
    // serien finns två gånger: ut/bibeln/ (344 MB html) och ut/Bibeln-serie.zip (52 MB, det som lämnas). Är zip:en
    // nyare behövs inte katalogen – `rx gen/bibel_html.rs` gör båda igen.
    let ny = |p: &str| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    if let (Some(z), Some(k)) = (ny("ut/Bibeln-serie.zip"), ny("ut/bibeln/index.html")) { if z >= k { let m = mb("ut/bibeln"); rm("ut/bibeln")?; println!("tog bort ut/bibeln ({m} MB; zip:en finns)"); } }
    for p in ["target/debug", "spel/target/debug", "spel/target/release"] { if exists(p) { let m = mb(p); rm(p)?; println!("tog bort {p} ({m} MB)"); } }
    if mb(&rx) > 1000 { sh!("rx clean")?; println!("rensade rx-cachen"); }
}
