#!/usr/bin/env rsk
//! Bildoptimering för objekt i Bibeln (spel/BILDOPTIMERING.md): en förlaga (pixlar) → silhuett (vektor) → KLAD målar
//! → jämförelse original | målat | original med vår kontur, och överlappet i siffror (IoU).
//! rsk dev/forlaga.rs BILD X Y B H NAMN [FÄRG]   (rutan X Y B H i bilden; den största mörka formen är föremålet)
//! Valfritt (samma bild): huvud=X,Y,B,H (ett huvud i profil ersätter kroppens; hålen blir öga och mun),
//!   farg=X,Y,B,H (en färgikon i samma pose: varje dels färg), ansikte=X,Y,B,H (öronens insida och nosen).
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
let opt = |k: &str| -> Option<(u32, u32, u32, u32)> { a.iter().find_map(|x| x.strip_prefix(&format!("{k}="))).and_then(|v| { let n: Vec<u32> = v.split(',').filter_map(|t| t.parse().ok()).collect(); (n.len() == 4).then(|| (n[0], n[1], n[2], n[3])) }) };
let mut farg = a.get(6).filter(|x| x.starts_with('#')).cloned().unwrap_or("#8b7d6b".into());
let hex = |c: [f64; 3]| format!("#{:02x}{:02x}{:02x}", c[0] as u8, c[1] as u8, c[2] as u8);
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
// formen ur en ruta: största mörka konturen och dess hål (öga, mun), i rutans egna pixlar
let form_ur = |(x, y, b, h): (u32, u32, u32, u32)| -> (Vec<(f64, f64)>, Vec<Vec<(f64, f64)>>, u32, u32) {
    let r = imageops::crop_imm(&bild, x, y, b, h).to_image();
    let m = GrayImage::from_fn(b, h, |i, j| { let p = r.get_pixel(i, j); Luma([if (p[0] as u32 + p[1] as u32 + p[2] as u32) < 300 && p[3] > 128 { 255 } else { 0 }]) });
    let k = imageproc::contours::find_contours::<i32>(&m);
    let (si, st) = k.iter().enumerate().filter(|(_, c)| c.parent.is_none()).max_by_key(|(_, c)| c.points.len()).unwrap();
    let hal: Vec<Vec<(f64, f64)>> = k.iter().filter(|c| c.parent == Some(si) && c.points.len() > 6).map(|c| c.points.iter().map(|p| (p.x as f64, p.y as f64)).collect()).collect();
    (st.points.iter().map(|p| (p.x as f64, p.y as f64)).collect(), hal, b, h)
};
let mut kropp = kropp;
let mut drag_hal: Vec<Vec<(f64, f64)>> = vec![];
let mut andra_ora = String::new();
let d_ut = |mp: &MultiPolygon<f64>| mp.0.iter().map(|p| { let pts: Vec<String> = p.exterior().points().map(|q| format!("{:.1} {:.1}", q.x(), q.y())).collect(); format!("M{}Z", pts.join("L")) }).collect::<Vec<_>>().join(" ");
let hoger = |pts: &[(f64, f64)]| { let (x0, x1) = pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0))); let (y0, y1) = pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1))); let mitt = (x0 + x1) / 2.0; let ovre: Vec<_> = pts.iter().filter(|p| p.1 < y0 + (y1 - y0) * 0.4).collect(); ovre.iter().map(|p| p.0).sum::<f64>() / ovre.len().max(1) as f64 > mitt };
let kropp_hoger = hoger(&kropp.exterior().points().map(|p| (p.x(), p.y())).collect::<Vec<_>>());
if let Some(r) = opt("huvud") {
    // huvudikonens styrka är detaljerna, inte vinkeln: öga och mun (hålen) läggs in i kroppens eget huvud,
    // i samma andelar av huvudet, och ett andra öra läggs bakom det första
    let (pts, hal, hb, hh) = form_ur(r);
    let spegla = hoger(&pts) != kropp_hoger;
    let (hx0, hx1) = if kropp_hoger { (0.72, 1.0) } else { (0.0, 0.28) };
    let huvud_kropp = MultiPolygon::new(vec![kropp.clone()]).intersection(&MultiPolygon::new(vec![Rect::new(coord! { x: bx0 + hx0 * bw, y: by0 }, coord! { x: bx0 + hx1 * bw, y: by0 + 0.5 * bh }).to_polygon()]));
    if let Some(hr) = huvud_kropp.bounding_rect() {
        // ikonens huvud utan hals: den övre högra (eller vänstra) delen av ikonen
        let (ix0, iy0, iw, ih) = if hoger(&pts) { (hb as f64 * 0.3, 0.0, hb as f64 * 0.7, hh as f64 * 0.75) } else { (0.0, 0.0, hb as f64 * 0.7, hh as f64 * 0.75) };
        let t = |p: &(f64, f64)| { let u = ((p.0 - ix0) / iw).clamp(0.0, 1.0); let u = if spegla { 1.0 - u } else { u }; let v = ((p.1 - iy0) / ih).clamp(0.0, 1.0); (hr.min().x + u * hr.width(), hr.min().y + v * hr.height()) };
        drag_hal = hal.iter().filter(|h| h.iter().all(|p| p.0 >= ix0 && p.1 <= iy0 + ih)).map(|h| h.iter().map(t).collect()).collect();
        // andra örat: samma öra, lite bakåt och neråt, bakom det första
        let ora = MultiPolygon::new(vec![kropp.clone()]).intersection(&MultiPolygon::new(vec![Rect::new(coord! { x: hr.min().x, y: hr.min().y }, coord! { x: hr.max().x, y: hr.min().y + hr.height() * 0.38 }).to_polygon()]));
        let dx = if kropp_hoger { -0.06 * hr.width() } else { 0.06 * hr.width() };
        let flyttad = MultiPolygon::new(ora.0.iter().map(|p| Polygon::new(p.exterior().points().map(|q| coord! { x: q.x() + dx, y: q.y() + hr.height() * 0.04 }).collect(), vec![])).collect());
        andra_ora = d_ut(&flyttad);
    }
}
let br = kropp.bounding_rect().unwrap();
let (bx0, by0, bw, bh) = (br.min().x, br.min().y, br.width(), br.height());
// 3. delarna ur silhuetten (regioner i proportion till formen – samma för alla fyrfota djur i profil)
let snitt = |r: Rect<f64>| -> MultiPolygon<f64> { MultiPolygon::new(vec![kropp.clone()]).intersection(&MultiPolygon::new(vec![r.to_polygon()])) };
let rekt = |fx0: f64, fy0: f64, fx1: f64, fy1: f64| Rect::new(coord! { x: bx0 + fx0 * bw, y: by0 + fy0 * bh }, coord! { x: bx0 + fx1 * bw, y: by0 + fy1 * bh });
let huvud_hoger = { let h1 = snitt(rekt(0.75, 0.0, 1.0, 0.45)); let h0 = snitt(rekt(0.0, 0.0, 0.25, 0.45)); geo::Area::unsigned_area(&h1) > geo::Area::unsigned_area(&h0) };
let sp = |f0: f64, f1: f64| if huvud_hoger { (f0, f1) } else { (1.0 - f1, 1.0 - f0) };
let (m0, m1) = sp(0.9, 1.0);  let mule = snitt(rekt(m0, 0.28, m1, 0.48));
let (o0, o1) = sp(0.75, 0.92); let oron = snitt(rekt(o0, 0.0, o1, 0.1));
let (i0, i1) = sp(0.8, 0.88); let oron_inne = snitt(rekt(i0, 0.02, i1, 0.12));
let (q0, q1) = sp(0.94, 1.0); let nos = snitt(rekt(q0, 0.34, q1, 0.46));
let (t0, t1) = sp(0.0, 0.07);  let svans = snitt(rekt(t0, 0.38, t1, 0.62));
let (b0, b1) = sp(0.25, 0.65); let buk = snitt(rekt(b0, 0.58, b1, 0.66));
let hovar = snitt(rekt(0.0, 0.93, 1.0, 1.0));
let (n0, n1) = sp(0.6, 0.8);   let man = snitt(rekt(n0, 0.05, n1, 0.32));
let mut fdel: Vec<(&str, String)> = vec![];
if let Some((x, y, b, h)) = opt("farg") {
    let r = imageops::crop_imm(&bild, x, y, b, h).to_image();
    let inne = |p: &Rgba<u8>| { let s = p[0] as u32 + p[1] as u32 + p[2] as u32; p[3] > 128 && s > 150 && s < 700 };
    let pts: Vec<(f64, f64)> = r.enumerate_pixels().filter(|(_, _, p)| inne(p)).map(|(i, j, _)| (i as f64, j as f64)).collect();
    let (x0, x1) = pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (y0, y1) = pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    let ikon_hoger = hoger(&pts);
    let medel = |fx0: f64, fy0: f64, fx1: f64, fy1: f64| -> Option<String> {
        let (fx0, fx1) = if ikon_hoger == kropp_hoger { (fx0, fx1) } else { (1.0 - fx1, 1.0 - fx0) };
        let mut s = [0.0; 3]; let mut n = 0.0;
        for (i, j, p) in r.enumerate_pixels() { let (u, v) = ((i as f64 - x0) / (x1 - x0), (j as f64 - y0) / (y1 - y0)); if inne(p) && u >= fx0 && u <= fx1 && v >= fy0 && v <= fy1 { for c in 0..3 { s[c] += p[c] as f64; } n += 1.0; } }
        (n > 4.0).then(|| hex([s[0] / n, s[1] / n, s[2] / n]))
    };
    if let Some(c) = medel(0.2, 0.3, 0.7, 0.6) { farg = c; }
    if let Some(c) = medel(0.25, 0.58, 0.65, 0.7) { fdel.push(("buk", c)); }
    if let Some(c) = medel(0.9, 0.25, 1.0, 0.5) { fdel.push(("mule", c)); }
    if let Some(c) = medel(0.6, 0.05, 0.8, 0.32) { fdel.push(("man", c)); }
}
if let Some((x, y, b, h)) = opt("ansikte") {
    let r = imageops::crop_imm(&bild, x, y, b, h).to_image();
    let mut rosa = [0.0; 4];
    let mut nos = [0.0; 4];
    for (_, j, p) in r.enumerate_pixels() { let (rr, g, bb) = (p[0] as f64, p[1] as f64, p[2] as f64); if p[3] < 128 { continue; }
        if rr > g + 30.0 && rr > bb + 10.0 { rosa[0] += rr; rosa[1] += g; rosa[2] += bb; rosa[3] += 1.0; }
        if j as f64 > h as f64 * 0.6 && rr + g + bb < 330.0 && rr + g + bb > 60.0 { nos[0] += rr; nos[1] += g; nos[2] += bb; nos[3] += 1.0; } }
    if rosa[3] > 3.0 { fdel.push(("oron_inne", hex([rosa[0] / rosa[3], rosa[1] / rosa[3], rosa[2] / rosa[3]]))); }
    if nos[3] > 3.0 { fdel.push(("nos", hex([nos[0] / nos[3], nos[1] / nos[3], nos[2] / nos[3]]))); }
}
let fd = |id: &str, std: &str| fdel.iter().find(|x| x.0 == id).map(|x| x.1.clone()).unwrap_or(std.to_string());
let d = |mp: &MultiPolygon<f64>| mp.0.iter().map(|p| { let pts: Vec<String> = p.exterior().points().map(|q| format!("{:.1} {:.1}", q.x(), q.y())).collect(); format!("M{}Z", pts.join("L")) }).collect::<Vec<_>>().join(" ");
let former = [("kropp", d(&MultiPolygon::new(vec![kropp.clone()]))), ("mule", d(&mule)), ("buk", d(&buk)), ("hovar", d(&hovar)), ("man", d(&man)), ("oron", d(&oron)), ("svans", d(&svans)), ("oron_inne", d(&oron_inne)), ("nos", d(&nos))];
let hal_d: Vec<String> = drag_hal.iter().map(|h| format!("M{}Z", h.iter().map(|p| format!("{:.1} {:.1}", p.0, p.1)).collect::<Vec<_>>().join("L"))).collect();
// ögat: en liten ellips på huvudet (andelar av formen, som delarna)
let (ex, ey) = (bx0 + bw * if huvud_hoger { 0.86 } else { 0.14 }, by0 + bh * 0.2);
// 4. KLAD målar: form och ljus, päls (korta drag längs formen), mörkare/ljusare delar, tusch
let bundle = format!("{ut}/{namn}.klad");
let _ = rm(&bundle);
sh!("{KLAD} new {bundle}")?;
let mut rader = vec![r##"{"op":"add","layer":{"kind":"vector","id":"form"}}"##.to_string()];
for l in ["farg", "detalj", "tusch"] { rader.push(format!(r##"{{"op":"add","layer":{{"kind":"paint","id":"{l}"}}}}"##)); }
rader.push(format!(r##"{{"op":"add","node":{{"type":"ellipse","id":"oga","cx":{ex:.1},"cy":{ey:.1},"rx":{:.1},"ry":{:.1},"fill":"#1a1512"}},"in":"form"}}"##, bw * 0.012, bw * 0.014));
if !andra_ora.is_empty() { rader.push(format!(r##"{{"op":"add","node":{{"type":"path","id":"ora2","d":"{andra_ora}"}},"in":"form"}}"##)); }
for (i, dd) in hal_d.iter().enumerate() { rader.push(format!(r##"{{"op":"add","node":{{"type":"path","id":"hal{i}","d":"{dd}"}},"in":"form"}}"##)); }
for (id, dd) in &former { if !dd.is_empty() { rader.push(format!(r##"{{"op":"add","node":{{"type":"path","id":"{id}","d":"{dd}"}},"in":"form"}}"##)); } }
write(&format!("{ut}/{namn}-former.jsonl"), &(rader.join("\n") + "\n"))?;
sh!("{KLAD} apply {bundle} --file {ut}/{namn}-former.jsonl")?;
let ljus = "[-0.5,-0.8]";
let har = |id: &str| former.iter().any(|f| f.0 == id && !f.1.is_empty());
let mut ops = vec![
    format!(r##"{{"op":"paint","layer":"farg","in":["ora2"],"color":"#5f5852","form":"round","light":{ljus},"weight":6,"seed":13}}"##),
    format!(r##"{{"op":"paint","layer":"farg","in":["kropp"],"color":"{farg}","form":"round","light":{ljus},"weight":14,"seed":7}}"##),
    format!(r##"{{"op":"hatch","layer":"detalj","in":["kropp"],"along":true,"spacing":9,"length":[10,22],"weight":1.6,"brush":"ink","color":"#4a4036","opacity":0.35,"seed":3}}"##),
];
if har("buk") { ops.push(format!(r##"{{"op":"paint","layer":"detalj","in":["buk"],"color":"{}","form":"round","light":[-0.5,-0.8],"weight":10,"seed":5}}"##, fd("buk", "#b8ab98"))); }
if har("mule") { ops.push(format!(r##"{{"op":"paint","layer":"detalj","in":["mule"],"color":"{}","form":"round","light":[-0.5,-0.8],"weight":6,"seed":6}}"##, fd("mule", "#d8cfc2"))); }
if har("oron_inne") { ops.push(format!(r##"{{"op":"paint","layer":"detalj","in":["oron_inne"],"color":"{}","form":"round","light":[-0.5,-0.8],"weight":4,"seed":11}}"##, fd("oron_inne", "#c98a8a"))); }
if har("nos") { ops.push(format!(r##"{{"op":"paint","layer":"detalj","in":["nos"],"color":"{}","form":"round","light":[-0.5,-0.8],"weight":4,"seed":12}}"##, fd("nos", "#4a4440"))); }
for (i, _) in drag_hal.iter().enumerate() { ops.push(format!(r##"{{"op":"paint","layer":"tusch","in":["hal{i}"],"color":"#1a1512","form":"round","light":[-0.5,-0.8],"weight":3,"seed":{}}}"##, 20 + i)); }
if har("oron") { ops.push(r##"{"op":"paint","layer":"detalj","in":["oron"],"color":"#3a312a","form":"round","light":[-0.5,-0.8],"weight":5,"seed":8}"##.into()); }
if har("svans") { ops.push(r##"{"op":"hatch","layer":"detalj","in":["svans"],"angle":95,"spacing":4,"length":[10,24],"weight":2.4,"brush":"ink","color":"#2e2620","opacity":0.9,"seed":10}"##.into()); }
if har("man") { ops.push(format!(r##"{{"op":"hatch","layer":"detalj","in":["man"],"angle":80,"spacing":6,"length":[12,26],"weight":2.2,"brush":"ink","color":"{}","opacity":0.85,"seed":9}}"##, fd("man", "#2e2620"))); }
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
