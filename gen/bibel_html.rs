#!/usr/bin/env rx
//! gen: pack: hela Bibeln som serie, en HTML-fil per bok + innehållsförteckning — bibel/manus/bocker/*.txt → ut/bibeln/*.html + ut/Bibeln-serie.zip
//! use: html
// Kör först: rx gen/scenplan.rs ALLA (skriver bokmanusen). Sidorna är privat granskningsmaterial (texten är upphovsrättsskyddad).
use std::path::Path;
need_file("target/release/serieverk")?;
let filer: Vec<String> = { let mut v: Vec<String> = std::fs::read_dir("../bibel/manus/bocker")?.filter_map(|e| e.ok()).map(|e| e.path().display().to_string()).filter(|p| p.ends_with(".txt")).collect(); v.sort(); v };
check_eq!(filer.len(), 66);
let _ = std::fs::remove_dir_all("ut/bibeln");
mkdir("ut/bibeln")?;
let t0 = std::time::Instant::now();
let mut rader: Vec<(String, String, usize)> = Vec::new(); // (fil, titel, sidor)
for f in &filer {
    let stam = Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
    let tmp = format!("/tmp/bibeln-tmp/{stam}");
    let (kod, ut, err) = sh_full(&format!("target/release/serieverk rita {f} --ut {tmp}"))?;
    check!(kod == 0, "{stam}: {err}");
    let sidor: usize = ut.split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let titel = read(f)?.lines().next().unwrap_or("").trim_start_matches("titel: ").to_string();
    std::fs::copy(format!("{tmp}/serie.html"), format!("ut/bibeln/{stam}.html"))?;
    let _ = std::fs::remove_dir_all(&tmp);
    rader.push((format!("{stam}.html"), titel, sidor));
}
let totalt: usize = rader.iter().map(|r| r.2).sum();
let index = maud::html! {
    (maud::DOCTYPE)
    html lang="sv" {
        head { meta charset="utf-8"; title { "Bibeln som serie – granskningsutgåva" }
            style { "body{font-family:sans-serif;background:#3b332e;color:#f3ece4;max-width:760px;margin:auto;padding:24px}a{color:#ffd58a}li{margin:4px 0}small{color:#bbb}" } }
        body {
            h1 { "Bibeln som serie" }
            p { small { "Grovklipp, automatisk scenplan. Svenska Reformationsbibeln 2026 – privat granskning, publiceras inte. " (rader.len()) " böcker, " (totalt) " sidor." } }
            ol { @for (fil, titel, n) in &rader { li { a href=(fil) { (titel) } " " small { "(" (n) " sidor)" } } } }
        }
    }
}.into_string();
write("ut/bibeln/index.html", &index)?;
let _ = std::fs::remove_file("ut/Bibeln-serie.zip");
let (kod, _, err) = sh_full("cd ut && zip -qr -9 Bibeln-serie.zip bibeln")?;
check!(kod == 0, "zip: {err}");
let mb = std::fs::metadata("ut/Bibeln-serie.zip")?.len() as f64 / 1e6;
println!("{} böcker, {totalt} sidor på {:.1} s → ut/Bibeln-serie.zip ({mb:.0} MB)", rader.len(), t0.elapsed().as_secs_f64());
check!(totalt > 5000, "för få sidor: {totalt}");
checks_done();
