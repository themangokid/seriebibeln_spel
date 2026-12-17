#!/usr/bin/env rx
//! Hämtar de öppna källorna (vittnena) till ../bibel/kalla/oppna – samma zip-filer som finns lokalt, direkt från
//! källornas egna GitHub-repon (2026-12-17, "kan du göra en github action för detta?"). Används av GitHub Actions och
//! när projektet sätts upp på en ny dator. Hoppar över det som redan finns. Otrustad data: läses bara av generatorerna.
//! macula-hebrew (GT) står med men hämtas bara med HEBREISKA=1 – användaren säger till när (CLAUDE.md, "GT – glöm inte").
const KALLOR: &[(&str, &str, &str)] = &[
    // (fil, adress, licens)
    ("macula-greek-main.zip", "https://github.com/Clear-Bible/macula-greek/archive/refs/heads/main.zip", "CC BY 4.0"),
    ("STEPBible-Data-master.zip", "https://github.com/STEPBible/STEPBible-Data/archive/refs/heads/master.zip", "CC BY 4.0"),
    ("theographic-bible-metadata-master.zip", "https://github.com/robertrouse/theographic-bible-metadata/archive/refs/heads/master.zip", "CC BY-SA 4.0"),
    ("bible-data-main.zip", "https://github.com/BradyStephenson/bible-data/archive/refs/heads/main.zip", "CC BY 4.0"),
    ("Bible-Geocoding-Data-main.zip", "https://github.com/openbibleinfo/Bible-Geocoding-Data/archive/refs/heads/main.zip", "CC BY 4.0"),
];
const HEBREISKA: (&str, &str) = ("macula-hebrew-main.zip", "https://github.com/Clear-Bible/macula-hebrew/archive/refs/heads/main.zip");
need_cmd("curl")?;
let rot = PathBuf::from("../bibel/kalla/oppna");
mkdir(&rot)?;
let mut lista: Vec<(&str, &str)> = KALLOR.iter().map(|k| (k.0, k.1)).collect();
if env("HEBREISKA").is_some() { lista.push(HEBREISKA); }
for (fil, url) in lista {
    let mal = rot.join(fil);
    if exists(&mal) { println!("{fil:<40} finns"); continue; }
    run!("curl -sfL --retry 3 -o {} {}", quote(&mal.s()), quote(url))?;
    let storlek = std::fs::metadata(&mal)?.len();
    check!(storlek > 100_000, "{fil}: bara {storlek} byte – fel adress?");
    println!("{fil:<40} {:.0} MB", storlek as f64 / 1e6);
}
