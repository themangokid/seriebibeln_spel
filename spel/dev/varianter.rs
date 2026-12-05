#!/usr/bin/env rsk
//! Samma emoji ur alla samlingar bredvid varandra (bara för att titta, spelet använder vektorerna):
//! rsk dev/varianter.rs NAMN [NAMN …]  → ut/ikoner/varianter-NAMN.png. Hittar ikonen på namnet i varje samling.
---
[dependencies]
image = "0.25"
resvg = "0.45"
---
use image::{imageops, Rgba, RgbaImage};
for namn in args() {
    let mut bilder = vec![];
    for dir in ls("../kalla")?.into_iter().filter(|p| p.name().starts_with("@iconify-json__")) {
        let j = read_json(&format!("{}/icons.json", dir.s()))?;
        let ikon = &j["icons"][namn.as_str()];
        let Some(body) = ikon["body"].as_str() else { continue };
        let (w, h) = (ikon["width"].as_f64().or(j["width"].as_f64()).unwrap_or(16.0), ikon["height"].as_f64().or(j["height"].as_f64()).unwrap_or(16.0));
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="240" height="240">{body}</svg>"#);
        let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default())?;
        let mut pm = resvg::tiny_skia::Pixmap::new(240, 240).unwrap();
        pm.fill(resvg::tiny_skia::Color::WHITE);
        resvg::render(&tree, resvg::tiny_skia::Transform::default(), &mut pm.as_mut());
        bilder.push(RgbaImage::from_raw(240, 240, pm.data().to_vec()).unwrap());
        println!("{namn}: {}", dir.name().trim_start_matches("@iconify-json__"));
    }
    let mut ark = RgbaImage::from_pixel(bilder.len().max(1) as u32 * 250, 240, Rgba([255, 255, 255, 255]));
    for (i, b) in bilder.iter().enumerate() { imageops::overlay(&mut ark, b, i as i64 * 250, 0); }
    ark.save(format!("ut/ikoner/varianter-{namn}.png"))?;
}
