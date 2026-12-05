#!/usr/bin/env rsk
//! Bara för att titta: SVG-filer bredvid varandra i en PNG (spelet använder vektorerna, inte bilden).
//! rsk dev/svgark.rs UT.png FIL.svg [FIL.svg …]
---
[dependencies]
image = "0.25"
resvg = "0.45"
---
use image::{imageops, Rgba, RgbaImage};
let a = args();
let (ut, filer) = (a[0].clone(), &a[1..]);
let kol = filer.len().min(8) as u32;
let rader = (filer.len() as u32 + kol - 1) / kol;
let mut ark = RgbaImage::from_pixel(kol * 250, rader * 250, Rgba([255, 255, 255, 255]));
for (i, f) in filer.iter().enumerate() {
    let tree = resvg::usvg::Tree::from_str(&read(f)?, &resvg::usvg::Options::default())?;
    let mut pm = resvg::tiny_skia::Pixmap::new(240, 240).unwrap(); pm.fill(resvg::tiny_skia::Color::WHITE);
    let s = 240.0 / tree.size().width().max(tree.size().height());
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(s, s), &mut pm.as_mut());
    imageops::overlay(&mut ark, &RgbaImage::from_raw(240, 240, pm.data().to_vec()).unwrap(), (i as u32 % kol * 250) as i64, (i as u32 / kol * 250) as i64);
}
ark.save(&ut)?;
println!("{ut}: {} bilder", filer.len());
