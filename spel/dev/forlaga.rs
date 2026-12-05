#!/usr/bin/env rsk
//! Bildoptimering för objekt i Bibeln (spel/BILDOPTIMERING.md): en förlaga (pixlar) → silhuett (vektor) → KLAD målar
//! → jämförelse original | målat | original med vår kontur, och överlappet i siffror (IoU).
//! rsk dev/forlaga.rs BILD X Y B H NAMN [FÄRG]   (rutan X Y B H i bilden; den största mörka formen är föremålet)
//! Ut: ut/forlaga/NAMN.klad, NAMN.png (KLAD), NAMN-jamfor.png (tre bilder i rad).
---
[dependencies]
image = "0.25"
imageproc = "0.25"
geo = "0.29"
---
use geo::{BooleanOps, Simplify, ChaikinSmoothing, Polygon, LineString, MultiPolygon, Rect, coord, BoundingRect};
use image::{GrayImage, Luma, Rgba, RgbaImage, imageops};
const KLAD: &str = "/home/claude/klad_bygg/klad/target/linux/release/klad";
let a = args();
check!(a.len() >= 6, "rsk dev/forlaga.rs BILD X Y B H NAMN [FÄRG]");
let (fil, x, y, b, h, namn) = (a[0].clone(), a[1].parse::<u32>()?, a[2].parse::<u32>()?, a[3].parse::<u32>()?, a[4].parse::<u32>()?, a[5].clone());
let farg = a.get(6).cloned().unwrap_or("#8b7d6b".into());
let ut = "ut/forlaga"; mkdir(ut)?;
// 1. förlagan: rutan, mörka pixlar = föremålet
let bild = image::open(&fil)?.to_rgba8();
let ruta = imageops::crop_imm(&bild, x, y, b, h).to_image();
let mask = GrayImage::from_fn(b, h, |i, j| { let p = ruta.get_pixel(i, j); Luma([if (p[0] as u32 + p[1] as u32 + p[2] as u32) < 300 && p[3] > 128 { 255 } else { 0 }]) });
// 2. silhuetten: största yttre konturen, förenklad, skalad till duken (×S)
let konturer = imageproc::contours::find_contours::<i32>(&mask);
let storst = konturer.iter().filter(|c| c.parent.is_none()).max_by_key(|c| c.points.len()).context("ingen form i rutan")?;
let s = 900.0 / b.max(h) as f64;
let (ox, oy) = (60.0, 60.0);
let ls: LineString<f64> = storst.points.iter().map(|p| coord! { x: ox + p.x as f64 * s, y: oy + p.y as f64 * s }).collect();
// pixeltrappor bort: förenkla, sedan runda av (Chaikin) – en ikon på 100 px blir en mjuk form på 900 px
let kropp = Polygon::new(ls, vec![]).simplify(&2.5).chaikin_smoothing(2);
let br = kropp.bounding_rect().unwrap();
let (bx0, by0, bw, bh) = (br.min().x, br.min().y, br.width(), br.height());
// 3. delarna ur silhuetten (regioner i proportion till formen – samma för alla fyrfota djur i profil)
let snitt = |r: Rect<f64>| -> MultiPolygon<f64> { MultiPolygon::new(vec![kropp.clone()]).intersection(&MultiPolygon::new(vec![r.to_polygon()])) };
let rekt = |fx0: f64, fy0: f64, fx1: f64, fy1: f64| Rect::new(coord! { x: bx0 + fx0 * bw, y: by0 + fy0 * bh }, coord! { x: bx0 + fx1 * bw, y: by0 + fy1 * bh });
let huvud_hoger = { let h1 = snitt(rekt(0.75, 0.0, 1.0, 0.45)); let h0 = snitt(rekt(0.0, 0.0, 0.25, 0.45)); geo::Area::unsigned_area(&h1) > geo::Area::unsigned_area(&h0) };
let sp = |f0: f64, f1: f64| if huvud_hoger { (f0, f1) } else { (1.0 - f1, 1.0 - f0) };
let (m0, m1) = sp(0.9, 1.0);  let mule = snitt(rekt(m0, 0.28, m1, 0.48));
let (o0, o1) = sp(0.75, 0.92); let oron = snitt(rekt(o0, 0.0, o1, 0.1));
let (t0, t1) = sp(0.0, 0.07);  let svans = snitt(rekt(t0, 0.38, t1, 0.62));
let (b0, b1) = sp(0.25, 0.65); let buk = snitt(rekt(b0, 0.58, b1, 0.66));
let hovar = snitt(rekt(0.0, 0.93, 1.0, 1.0));
let (n0, n1) = sp(0.6, 0.8);   let man = snitt(rekt(n0, 0.05, n1, 0.32));
let d = |mp: &MultiPolygon<f64>| mp.0.iter().map(|p| { let pts: Vec<String> = p.exterior().points().map(|q| format!("{:.1} {:.1}", q.x(), q.y())).collect(); format!("M{}Z", pts.join("L")) }).collect::<Vec<_>>().join(" ");
let former = [("kropp", d(&MultiPolygon::new(vec![kropp.clone()]))), ("mule", d(&mule)), ("buk", d(&buk)), ("hovar", d(&hovar)), ("man", d(&man)), ("oron", d(&oron)), ("svans", d(&svans))];
// ögat: en liten ellips på huvudet (andelar av formen, som delarna)
let (ex, ey) = (bx0 + bw * if huvud_hoger { 0.86 } else { 0.14 }, by0 + bh * 0.2);
// 4. KLAD målar: form och ljus, päls (korta drag längs formen), mörkare/ljusare delar, tusch
let bundle = format!("{ut}/{namn}.klad");
let _ = rm(&bundle);
sh!("{KLAD} new {bundle}")?;
let mut rader = vec![r##"{"op":"add","layer":{"kind":"vector","id":"form"}}"##.to_string()];
for l in ["farg", "detalj", "tusch"] { rader.push(format!(r##"{{"op":"add","layer":{{"kind":"paint","id":"{l}"}}}}"##)); }
rader.push(format!(r##"{{"op":"add","node":{{"type":"ellipse","id":"oga","cx":{ex:.1},"cy":{ey:.1},"rx":{:.1},"ry":{:.1},"fill":"#1a1512"}},"in":"form"}}"##, bw * 0.012, bw * 0.014));
for (id, dd) in &former { if !dd.is_empty() { rader.push(format!(r##"{{"op":"add","node":{{"type":"path","id":"{id}","d":"{dd}"}},"in":"form"}}"##)); } }
write(&format!("{ut}/{namn}-former.jsonl"), &(rader.join("\n") + "\n"))?;
sh!("{KLAD} apply {bundle} --file {ut}/{namn}-former.jsonl")?;
let ljus = "[-0.5,-0.8]";
let har = |id: &str| former.iter().any(|f| f.0 == id && !f.1.is_empty());
let mut ops = vec![
    format!(r##"{{"op":"paint","layer":"farg","in":["kropp"],"color":"{farg}","form":"round","light":{ljus},"weight":14,"seed":7}}"##),
    format!(r##"{{"op":"hatch","layer":"detalj","in":["kropp"],"along":true,"spacing":9,"length":[10,22],"weight":1.6,"brush":"ink","color":"#4a4036","opacity":0.35,"seed":3}}"##),
];
if har("buk") { ops.push(r##"{"op":"paint","layer":"detalj","in":["buk"],"color":"#b8ab98","form":"round","light":[-0.5,-0.8],"weight":10,"seed":5}"##.into()); }
if har("mule") { ops.push(r##"{"op":"paint","layer":"detalj","in":["mule"],"color":"#d8cfc2","form":"round","light":[-0.5,-0.8],"weight":6,"seed":6}"##.into()); }
if har("oron") { ops.push(r##"{"op":"paint","layer":"detalj","in":["oron"],"color":"#3a312a","form":"round","light":[-0.5,-0.8],"weight":5,"seed":8}"##.into()); }
if har("svans") { ops.push(r##"{"op":"hatch","layer":"detalj","in":["svans"],"angle":95,"spacing":4,"length":[10,24],"weight":2.4,"brush":"ink","color":"#2e2620","opacity":0.9,"seed":10}"##.into()); }
if har("man") { ops.push(r##"{"op":"hatch","layer":"detalj","in":["man"],"angle":80,"spacing":6,"length":[12,26],"weight":2.2,"brush":"ink","color":"#2e2620","opacity":0.85,"seed":9}"##.into()); }
if har("hovar") { ops.push(r##"{"op":"paint","layer":"detalj","in":["hovar"],"color":"#2b241f","form":"round","light":[-0.5,-0.8],"weight":6,"seed":4}"##.into()); }
ops.push(format!(r##"{{"op":"ink","layer":"tusch","from":["kropp"],"weight":3.2,"light":{ljus},"color":"#1f1a16","seed":2}}"##));
write(&format!("{ut}/{namn}-mala.jsonl"), &(ops.join("\n") + "\n"))?;
let (kod, _, fel) = sh_full(&format!("{KLAD} apply {bundle} --file {ut}/{namn}-mala.jsonl --steps"))?;
check!(kod == 0, "KLAD vägrade: {fel}");
// 5. KLAD renderar; jämförelse i siffror (IoU mot förlagan) och tre bilder i rad
let png = sh!("{KLAD} render {bundle}")?.lines().last().unwrap_or("").trim().to_string();
let malat = image::open(&png)?.to_rgba8();
let ram = imageops::crop_imm(&malat, (bx0 - 10.0).max(0.0) as u32, (by0 - 10.0).max(0.0) as u32, (bw + 20.0) as u32, (bh + 20.0) as u32).to_image();
let var = |p: &Rgba<u8>| p[3] > 128 && (p[0] as u32 + p[1] as u32 + p[2] as u32) < 700;
let (mut snitt_n, mut union_n) = (0u32, 0u32);
for j in 0..h { for i in 0..b {
    let ref_in = mask.get_pixel(i, j)[0] > 0;
    let (mx, my) = ((ox + i as f64 * s) as u32, (oy + j as f64 * s) as u32);
    let vart = mx < malat.width() && my < malat.height() && var(malat.get_pixel(mx, my));
    if ref_in && vart { snitt_n += 1; } if ref_in || vart { union_n += 1; }
} }
let iou = snitt_n as f64 / union_n.max(1) as f64;
let hojd = 300u32;
let skala = |im: &RgbaImage| imageops::resize(im, im.width() * hojd / im.height(), hojd, imageops::FilterType::Triangle);
let (o1, o2) = (skala(&ruta), skala(&ram));
let mut lagd = ruta.clone();
for j in 0..h { for i in 0..b { let (mx, my) = ((ox + i as f64 * s) as u32, (oy + j as f64 * s) as u32); if mx < malat.width() && my < malat.height() && var(malat.get_pixel(mx, my)) { let p = lagd.get_pixel_mut(i, j); p[0] = ((p[0] as u32 + 220) / 2) as u8; p[1] /= 2; p[2] /= 2; } } }
let o3 = skala(&lagd);
let mut ark = RgbaImage::from_pixel(o1.width() * 2 + o2.width() + 40, hojd + 20, Rgba([255, 255, 255, 255]));
let mut px = 10;
for im in [&o1, &o2, &o3] { imageops::overlay(&mut ark, im, px as i64, 10); px += im.width() + 10; }
ark.save(format!("{ut}/{namn}-jamfor.png"))?;
cp(&png, format!("{ut}/{namn}.png"))?;
println!("{namn}: silhuett {} punkter, IoU {:.2}, delar: mule {}, buk {}, man {}, hovar {} → {ut}/{namn}-jamfor.png", kropp.exterior().0.len(), iou, har("mule"), har("buk"), har("man"), har("hovar"));
