#!/usr/bin/env rx
---
[dependencies]
resvg = "0.45"
---
//! gen: probe: penseln målar alla recept – tid, element, kB och ritkostnad (resvg) per motiv mot budgeten — design/recept.rs → tabell + ut/pensel.svg + ut/pensel_nara.svg + ut/pensel.txt
// Samma kod (src/pensel.rs) som wasm kör vid start. Kontaktarket visar alla varianter; närbilden några i bildskala.
// Argument: [ANTAL_FRÖN] målar så många extra frön per sort till ett frö-ark (ut/pensel_fron.svg) att välja ur.
#[path = "../src/pensel.rs"] mod pensel;
use pensel::drag as klad_drag;
#[path = "../design/recept.rs"] mod recept;
use std::time::Instant;
use resvg::{usvg, tiny_skia};

let fron: usize = args().get(0).and_then(|a| a.parse().ok()).unwrap_or(0);
// 1) måla allt, och ta tid
let t0 = Instant::now();
let mut motiv = vec![];
for (namn, antal, farger) in recept::alla() { for i in 0..antal { let mut m = pensel::mala(namn, farger, pensel::fro(namn, i), recept::LJUS); m.namn = format!("p{namn}{i}"); motiv.push((namn.to_string(), m)); } }
let mala_ms = t0.elapsed().as_secs_f64() * 1000.0;
let t1 = Instant::now();
let defs = pensel::symboler(&recept::alla(), recept::LJUS);
let svg_ms = t1.elapsed().as_secs_f64() * 1000.0;

// 2) per motiv: element, kB, ritkostnad i normal skala
// normal storlek i bilden (stora motiv står längre bort än figurerna, aldrig i full skala)
let skala = |n: &str| match n { "trad" | "palm" => 0.5, "oliv" => 0.6, "hus" | "klippa" | "trappa" | "grav" => 0.45, "mur" | "pelare" | "kors" => 0.6, _ => 1.0 };
let mut rader = vec![]; let mut text = String::new(); let mut fel = vec![];
// maskinens hastighet: en fast referensbild (40 cirklar med kontur) ritas varje gång; tiderna räknas om till referensmaskinen,
// så att budgeten inte faller på en långsammare dator (förut: samma motiv 2,0 ms på en maskin, 3,7 ms på nästa)
let referens = {
    let mut s = String::from(r#"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="400">"#);
    for i in 0..40 { s.push_str(&format!(r##"<circle cx="{}" cy="{}" r="{}" fill="#a08060" stroke="#2a211c" stroke-width="3"/>"##, 20 + (i * 37) % 360, 20 + (i * 53) % 360, 18 + i % 25)); }
    s.push_str("</svg>");
    let trad = usvg::Tree::from_str(&s, &usvg::Options::default()).map_err(|e| std::io::Error::other(e.to_string()))?;
    let mut pix = tiny_skia::Pixmap::new(400, 400).unwrap();
    (0..30).map(|_| { let t = Instant::now(); resvg::render(&trad, tiny_skia::Transform::identity(), &mut pix.as_mut()); t.elapsed().as_secs_f64() * 1000.0 }).fold(f64::MAX, f64::min)
};
let faktor = recept::REFERENS_MS / referens;
println!("maskinen: referensbilden {referens:.3} ms (referensmaskinen {:.3} ms) → tiderna × {faktor:.2}", recept::REFERENS_MS);
for (namn, m) in &motiv {
    let inne = klad_drag::motiv_svg(m);
    let element = inne.matches("<path").count();
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="400" height="400" viewBox="-200 -350 400 400"><g transform="scale({})">{inne}</g></svg>"##, skala(namn));
    let trad = usvg::Tree::from_str(&svg, &usvg::Options::default()).map_err(|e| std::io::Error::other(e.to_string()))?;
    let mut pix = tiny_skia::Pixmap::new(400, 400).unwrap();
    // snabbaste av tio: maskinens övriga last ger brus åt ena hållet, minimum är det stabila måttet
    let ms = (0..30).map(|_| { let t = Instant::now(); resvg::render(&trad, tiny_skia::Transform::identity(), &mut pix.as_mut()); t.elapsed().as_secs_f64() * 1000.0 }).fold(f64::MAX, f64::min) * faktor;
    let (lov, band, ytor) = m.delar.iter().fold((0, 0, 0), |a, d| match d { klad_drag::Del::Blad { .. } => (a.0 + 1, a.1, a.2), klad_drag::Del::Band { .. } => (a.0, a.1 + 1, a.2), _ => (a.0, a.1, a.2 + 1) });
    let kb = inne.len() as f64 / 1024.0;
    if element > recept::MAX_ELEMENT { fel.push(format!("{}: {element} element", m.namn)); }
    if kb > recept::MAX_KB as f64 { fel.push(format!("{}: {kb:.1} kB", m.namn)); }
    // tid har brus (±30 % på en delad maskin): varning vid budgeten, fel först en bra bit över (dok/STRATEGI.md: två nivåer)
    if ms > recept::MAX_MS * 1.35 { fel.push(format!("{}: {ms:.2} ms", m.namn)); } else if ms > recept::MAX_MS { println!("varning: {} {ms:.2} ms (budget {})", m.namn, recept::MAX_MS); }
    rader.push(vec![m.namn.clone(), lov.to_string(), band.to_string(), ytor.to_string(), element.to_string(), m.palett.len().to_string(), format!("{kb:.1}"), format!("{ms:.2}")]);
    text.push_str(&format!("{}\t{element}\t{kb:.1}\t{ms:.2}\n", m.namn));
}
print_table(&["motiv", "löv", "drag", "ytor", "element", "färger", "kB", "rita ms"], &rader);
let tot_kb = defs.len() / 1024;
println!("målat {} motiv på {mala_ms:.1} ms (+ SVG {svg_ms:.1} ms), {tot_kb} kB i DOM", motiv.len());
text.push_str(&format!("totalt\t{}\t{tot_kb}\t{mala_ms:.1}\n", motiv.len()));
write("ut/pensel.txt", &text)?;

// 3) kontaktark och närbild
let mut ark = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2400 1700"><rect width="100%" height="100%" fill="#e8dcc0"/><defs>"##);
ark.push_str(&defs); ark.push_str("</defs>");
for (rad, (namn, antal, _)) in recept::alla().into_iter().enumerate() { for i in 0..antal { let (x, y) = (150.0 + i as f32 * 380.0, 190.0 + rad as f32 * 205.0); ark.push_str(&format!(r##"<use href="#p{namn}{i}" transform="translate({x} {y}) scale({})"/>"##, skala(namn) * 0.55)); } }
ark.push_str("</svg>");
write("ut/pensel.svg", &ark)?;
write("ut/pensel_nara.svg", &format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1400 520"><rect width="100%" height="100%" fill="#cfdde6"/><rect y="440" width="1400" height="80" fill="#c8b48c"/><defs>{defs}</defs><use href="#pbusk1" transform="translate(150 450) scale(1.5)"/><use href="#ptrad0" transform="translate(420 450) scale(0.75)"/><use href="#poliv1" transform="translate(640 450) scale(0.9)"/><use href="#phus1" transform="translate(980 450) scale(0.7)"/><use href="#psten2" transform="translate(1230 450) scale(1.3)"/><use href="#pvass0" transform="translate(1330 450) scale(1.1)"/><use href="#ppalm0" transform="translate(1300 450) scale(0.0)"/></svg>"##))?;

// 4) frö-ark: fler förslag per sort att välja bland
if fron > 0 {
    let mut fa = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2400 1700"><rect width="100%" height="100%" fill="#e8dcc0"/>"##);
    for (rad, (namn, _, farger)) in recept::alla().into_iter().enumerate() { for i in 0..fron { let m = pensel::mala(namn, farger, pensel::fro(namn, 1000 + i), recept::LJUS); fa.push_str(&format!(r##"<g transform="translate({} {}) scale({})">{}</g>"##, 150.0 + i as f32 * 2200.0 / fron as f32, 190.0 + rad as f32 * 205.0, skala(namn) * 0.55, klad_drag::motiv_svg(&m))); } }
    fa.push_str("</svg>"); write("ut/pensel_fron.svg", &fa)?;
}
check!(fel.is_empty(), "över budgeten: {}", fel.join(", "));
check!(mala_ms < recept::MAX_MALA_MS, "ommålningen tog {mala_ms:.0} ms");
