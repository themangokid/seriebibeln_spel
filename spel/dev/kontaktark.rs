#!/usr/bin/env rsk
//! Kontaktark för granskning (protokollets E1): alla bilder i en katalog som miniatyrer i ett rutnät med filnamnet,
//! så att ett helt kapitel granskas i en bild. `rsk dev/kontaktark.rs [KATALOG=ut/scen] [KOLUMNER=4] [BREDD=480]`
//! → KATALOG/kontaktark.png (och kontaktark-2.png … om det blir fler än 24 bilder).
---
[dependencies]
image = "0.25"
---
use image::{imageops, Rgba, RgbaImage};
let kat = arg(0).unwrap_or("ut/scen".into());
let kol: u32 = arg(1).and_then(|x| x.parse().ok()).unwrap_or(4);
let w: u32 = arg(2).and_then(|x| x.parse().ok()).unwrap_or(480);
let filer: Vec<PathBuf> = ls(&kat)?.into_iter().filter(|p| p.ext() == "png" && !p.name().starts_with("kontaktark")).collect();
check!(!filer.is_empty(), "inga bilder i {kat}");
let per_ark = (kol * 6) as usize;
for (n, del) in filer.chunks(per_ark).enumerate() {
    let tummar: Vec<RgbaImage> = del.par_iter().map(|p| { let b = image::open(p).unwrap().to_rgba8(); let h = b.height() * w / b.width(); imageops::thumbnail(&b, w, h) }).collect();
    let h = tummar.iter().map(|t| t.height()).max().unwrap_or(1);
    let rader = (tummar.len() as u32 + kol - 1) / kol;
    let mut ark = RgbaImage::from_pixel(kol * (w + 6) + 6, rader * (h + 6) + 6, Rgba([40, 40, 40, 255]));
    for (i, t) in tummar.iter().enumerate() {
        let (x, y) = (6 + (i as u32 % kol) * (w + 6), 6 + (i as u32 / kol) * (h + 6));
        imageops::overlay(&mut ark, t, x as i64, y as i64);
    }
    let ut = if n == 0 { format!("{kat}/kontaktark.png") } else { format!("{kat}/kontaktark-{}.png", n + 1) };
    ark.save(&ut)?;
    println!("{ut}: {} bilder", tummar.len());
}
