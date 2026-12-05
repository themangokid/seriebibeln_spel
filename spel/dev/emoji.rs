#!/usr/bin/env rsk
//! En vektorikon ur de öppna ikonsamlingarna (kalla/@iconify-json__*) → KLAD målar varje del i spelets stil
//! (form och ljus, något jordigare färg, tusch) → original | KLAD bredvid varandra.
//! rsk dev/emoji.rs SAMLING NAMN [UT]   t.ex. rsk dev/emoji.rs fluent-emoji-flat donkey
---
[dependencies]
image = "0.25"
resvg = "0.45"
---
use image::{imageops, Rgba, RgbaImage};
const KLAD: &str = "/home/claude/klad_bygg/klad/target/linux/release/klad";
let (samling, namn) = (arg(0).context("SAMLING")?, arg(1).context("NAMN")?);
let ut = arg(2).unwrap_or(format!("ut/forlaga/{namn}"));
mkdir("ut/forlaga")?;
let j = read_json(&format!("../kalla/@iconify-json__{samling}/icons.json"))?;
let ikon = &j["icons"][namn.as_str()];
check!(ikon.is_object(), "{namn} finns inte i {samling}");
let (w, h) = (ikon["width"].as_f64().or(j["width"].as_f64()).unwrap_or(16.0), ikon["height"].as_f64().or(j["height"].as_f64()).unwrap_or(16.0));
let body = ikon["body"].as_str().unwrap_or("").to_string();
let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="512" height="512">{body}</svg>"#);
write(&format!("{ut}-original.svg"), &svg)?;
// delarna: varje <path> med sin färg (ikonens egen ordning = bakifrån och fram)
let delar: Vec<(String, String)> = re(r"<path[^>]*>").find_iter(&body).filter_map(|m| { let t = m.as_str(); let d = re(r#"\bd="([^"]+)""#).captures(t)?.get(1)?.as_str().to_string(); let f = re(r#"fill="([^"]+)""#).captures(t).and_then(|c| c.get(1)).map(|x| x.as_str().to_string()).unwrap_or("#808080".into()); Some((d, f)) }).collect();
check!(!delar.is_empty(), "inga delar i ikonen");
// ikonsamlingarna utelämnar Z (fyllningen stänger ändå); KLAD vill ha slutna former: varje delväg stängs
let delar: Vec<(String, String)> = delar.into_iter().map(|(d, f)| { let mut ut = String::new(); for (i, c) in d.chars().enumerate() { if (c == 'm' || c == 'M') && i > 0 && !ut.ends_with('z') && !ut.ends_with('Z') { ut.push('z'); } ut.push(c); } if !ut.ends_with('z') && !ut.ends_with('Z') { ut.push('z'); } (ut, f) }).collect();
// spelets färger: lite mindre mättat och lite varmare/jordigare
let jordig = |hex: &str| -> String {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0x808080);
    let (r, g, b) = (((v >> 16) & 255) as f64, ((v >> 8) & 255) as f64, (v & 255) as f64);
    let gr = (r + g + b) / 3.0;
    let m = |c: f64, t: f64| ((c * 0.78 + gr * 0.22) * t).clamp(0.0, 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", m(r, 1.18), m(g, 1.15), m(b, 1.06))
};
let s = 1600.0 / w.max(h);
let bundle = format!("{ut}.klad"); let _ = rm(&bundle);
sh!("{KLAD} new {bundle}")?;
let mut rader = vec![r#"{"op":"add","layer":{"kind":"vector","id":"form","transform":{}}}"#.replace(r#","transform":{}"#, "")];
rader.push(r#"{"op":"add","layer":{"kind":"paint","id":"farg"}}"#.into());
rader.push(r#"{"op":"add","layer":{"kind":"paint","id":"tusch"}}"#.into());
for (i, (d, _)) in delar.iter().enumerate() {
    rader.push(format!(r##"{{"op":"add","node":{{"type":"path","id":"d{i}","d":"{d}","transform":{{"x":200,"y":200,"sx":{s},"sy":{s},"pivot":[0,0]}}}},"in":"form"}}"##));
}
write(&format!("{ut}-former.jsonl"), &(rader.join("\n") + "\n"))?;
let (k, _, e) = sh_full(&format!("{KLAD} apply {bundle} --file {ut}-former.jsonl"))?; check!(k == 0, "former: {e}");
let mut ops = vec![];
for (i, (_, f)) in delar.iter().enumerate() {
    if f == "none" { continue; }
    ops.push(format!(r##"{{"op":"paint","layer":"farg","in":["d{i}"],"color":"{}","form":"round","light":[-0.5,-0.8],"weight":9,"seed":{}}}"##, jordig(f), i + 1));
}
let alla: Vec<String> = (0..delar.len()).map(|i| format!("\"d{i}\"")).collect();
ops.push(format!(r##"{{"op":"ink","layer":"tusch","from":[{}],"weight":3.0,"light":[-0.5,-0.8],"color":"#1f1a16","seed":2}}"##, alla.join(",")));
write(&format!("{ut}-mala.jsonl"), &(ops.join("\n") + "\n"))?;
let (k, _, e) = sh_full(&format!("{KLAD} apply {bundle} --file {ut}-mala.jsonl --steps"))?; check!(k == 0, "målning: {e}");
let png = sh!("{KLAD} render {bundle}")?.lines().last().unwrap_or("").trim().to_string();
// original (resvg) | KLAD, lika stora
let tree = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default())?;
let mut pm = resvg::tiny_skia::Pixmap::new(512, 512).unwrap();
pm.fill(resvg::tiny_skia::Color::WHITE);
resvg::render(&tree, resvg::tiny_skia::Transform::default(), &mut pm.as_mut());
let orig = RgbaImage::from_raw(512, 512, pm.data().to_vec()).unwrap();
let malat = image::open(&png)?.to_rgba8();
let ram = imageops::crop_imm(&malat, 150, 150, 1700, 1700).to_image();
let ram = imageops::resize(&ram, 512, 512, imageops::FilterType::Triangle);
let mut ark = RgbaImage::from_pixel(1044, 512, Rgba([255, 255, 255, 255]));
imageops::overlay(&mut ark, &orig, 0, 0); imageops::overlay(&mut ark, &ram, 532, 0);
ark.save(format!("{ut}-jamfor.png"))?;
println!("{namn} ({samling}): {} delar → {ut}-jamfor.png", delar.len());
