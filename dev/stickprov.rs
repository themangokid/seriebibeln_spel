//! Stickprov: ritar valda kapitel ur bokmanusen och sparar de första sidorna som PNG i ut/stickprov/.
//! rx dev/stickprov.rs BOK:KAP[:SIDOR] ...     KAP = "stad" tar första kapitlet med en etableringsbild (stadsvy)
//! Ex: rx dev/stickprov.rs 01-GEN:3:2 10-2SA:stad:2 20-PRO:1:1 41-MRK:11:2
let a: Vec<String> = std::env::args().skip(1).collect();
let bin = "target/release/serieverk";
let ut = "ut/stickprov";
let _ = std::fs::remove_dir_all(ut);
std::fs::create_dir_all(ut)?;
let mut gjort = vec![];
for arg in &a {
    let d: Vec<&str> = arg.split(':').collect();
    let (bok, kap) = (d[0], d.get(1).copied().unwrap_or("1"));
    let n_sidor: usize = d.get(2).and_then(|x| x.parse().ok()).unwrap_or(2);
    let text = std::fs::read_to_string(format!("../bibel/manus/bocker/{bok}.txt"))?;
    let delar: Vec<&str> = text.split("nytt kapitel").collect();
    let huvud = delar[0];
    let k = if kap == "stad" { (1..delar.len()).find(|&i| delar[i].contains("stadsvy")).unwrap_or(1) } else { kap.parse::<usize>()? };
    check!(k < delar.len(), "{bok} har inte kapitel {k}");
    let fil = format!("/tmp/stickprov-{bok}-{k}.txt");
    // etableringsbilden först på sidan om kapitlet har en
    let kapitel = delar[k];
    std::fs::write(&fil, format!("{huvud}nytt kapitel{kapitel}"))?;
    let mapp = format!("/tmp/stickprov-{bok}-{k}");
    let (c, _, e) = sh_full(&format!("{bin} rita {fil} --ut {mapp} --png"))?;
    check!(c == 0, "{bok} {k}: {e}");
    // sidor med etableringsbild prioriteras, annars de första
    // stickproven sparas som SVG (vektor); PNG finns bara i /tmp för att titta
    let mut sidor: Vec<String> = std::fs::read_dir(&mapp)?.filter_map(|e| e.ok()).map(|e| e.path().display().to_string()).filter(|p| p.ends_with(".svg")).collect();
    sidor.sort();
    let stad: Vec<String> = sidor.iter().filter(|p| std::fs::read_to_string(p.replace(".png", ".svg")).map(|s| s.contains("data-ljus") && s.matches("<rect").count() > 0 && kap == "stad" && s.contains("#f3e6c4") ).unwrap_or(false)).cloned().collect();
    let _ = stad;
    for (i, p) in sidor.iter().take(n_sidor).enumerate() {
        let namn = format!("{ut}/{bok}-kap{k}-sida{}.svg", i + 1);
        std::fs::copy(p, &namn)?;
        gjort.push(namn);
    }
}
println!("{} sidor -> {ut}", gjort.len());
for g in &gjort { println!("  {g}"); }
