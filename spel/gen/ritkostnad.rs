#!/usr/bin/env rx
---
[dependencies]
resvg = "0.45"
---
//! gen: probe: vad kostar det att rita SVG? samma bild i olika former, tolkning + rastrering mätt med resvg — inga indata → tabell + ut/ritkostnad.txt
// Frågan: är det antalet element, antalet punkter, kurvor mot raka linjer eller överlappande yta (overdraw) som kostar?
// resvg rastrerar på CPU som en webbläsare utan GPU. Webbläsaren har dessutom en kostnad per DOM-nod (räknas här som element).
use std::time::Instant;
use resvg::{usvg, tiny_skia};

struct Slump(u64);
impl Slump { fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 40) as f32 / (1u64 << 24) as f32 } }

fn svg(inne: &str) -> String { format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600" viewBox="0 0 800 600">{inne}</svg>"##) }
fn blad(x: f32, y: f32, a: f32, l: f32) -> String { let (dx, dy) = (a.cos() * l, a.sin() * l); let (nx, ny) = (-dy * 0.35, dx * 0.35); format!("M{x:.1} {y:.1}q{:.1} {:.1} {dx:.1} {dy:.1}q{:.1} {:.1} {:.1} {:.1}z", dx / 2.0 + nx, dy / 2.0 + ny, -dx / 2.0 - nx, -dy / 2.0 - ny, -dx, -dy) }

/// (namn, svg, element, punkter)
fn fall() -> Vec<(String, String, usize, usize)> {
    let mut s = Slump(7);
    let mut ut = vec![];
    // 1) 1000 löv, var sitt element
    let lov: Vec<String> = (0..1000).map(|_| blad(200.0 + s.f() * 400.0, 150.0 + s.f() * 300.0, s.f() * 6.28, 14.0)).collect();
    ut.push(("1000 löv, 1000 element".into(), svg(&lov.iter().map(|d| format!(r##"<path fill="#4a7a3a" d="{d}"/>"##)).collect::<String>()), 1000, 3000));
    // 2) samma 1000 löv i ett element
    ut.push(("1000 löv, 1 element".into(), svg(&format!(r##"<path fill="#4a7a3a" d="{}"/>"##, lov.concat())), 1, 3000));
    // 3) samma löv i 10 färger (10 element) – så som klad_drag gör
    let mut g = vec![String::new(); 10]; for (i, d) in lov.iter().enumerate() { g[i % 10].push_str(d); }
    ut.push(("1000 löv, 10 element".into(), svg(&g.iter().enumerate().map(|(i, d)| format!(r##"<path fill="#{:x}a{:x}a3a" d="{d}"/>"##, 3 + i % 6, 4 + i % 5)).collect::<String>()), 10, 3000));
    // 4) blockning: samma yta som 3 klumpar (3 valörer) + 120 kantlöv
    let klump = |cx: f32, cy: f32, r: f32| { let mut d = String::new(); for i in 0..=16 { let a = i as f32 / 16.0 * 6.283; let rr = r * (1.0 + 0.12 * (a * 3.0).sin()); d.push_str(&format!("{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, cx + a.cos() * rr * 1.3, cy + a.sin() * rr)); } d + "z" };
    let kant: String = (0..120).map(|i| { let a = i as f32 / 120.0 * 6.283; blad(400.0 + a.cos() * 260.0, 300.0 + a.sin() * 160.0, a, 16.0) }).collect();
    ut.push(("blockning: 3 klumpar + 120 kantlöv".into(), svg(&format!(r##"<path fill="#2e4a26" d="{}"/><path fill="#4a7a3a" d="{}"/><path fill="#7aa04a" d="{}"/><path fill="#5a8a42" d="{kant}"/>"##, klump(400.0, 300.0, 200.0), klump(380.0, 280.0, 150.0), klump(340.0, 240.0, 80.0))), 4, 51 + 360));
    // 5) ett långt drag: 1000 raka segment mot 30 kurvsegment (samma linje)
    let mut l = String::from("M50 300"); for i in 1..=1000 { let x = 50.0 + i as f32 * 0.7; l.push_str(&format!("L{x:.1} {:.1}", 300.0 + (x / 40.0).sin() * 120.0)); }
    ut.push(("långt drag, 1000 linjesegment".into(), svg(&format!(r##"<path fill="none" stroke="#2a211c" stroke-width="6" d="{l}"/>"##)), 1, 1000));
    let mut c = String::from("M50 300"); for i in 1..=30 { let (x0, x1) = (50.0 + (i - 1) as f32 * 700.0 / 30.0, 50.0 + i as f32 * 700.0 / 30.0); let y = |x: f32| 300.0 + (x / 40.0).sin() * 120.0; let k = |x: f32| (x / 40.0).cos() * 3.0; let h = (x1 - x0) / 3.0; c.push_str(&format!("C{:.1} {:.1} {:.1} {:.1} {x1:.1} {:.1}", x0 + h, y(x0) + k(x0) * h, x1 - h, y(x1) - k(x1) * h, y(x1))); }
    ut.push(("långt drag, 30 kurvsegment".into(), svg(&format!(r##"<path fill="none" stroke="#2a211c" stroke-width="6" d="{c}"/>"##)), 1, 30));
    // 6) överlapp: samma antal element, stora ytor ovanpå varandra
    let stora: String = (0..40).map(|i| format!(r##"<rect x="{}" y="{}" width="600" height="400" fill="#{:02x}7a3a" fill-opacity=".5"/>"##, 100 + i % 5, 100 + i % 7, 60 + i * 4)).collect();
    ut.push(("överlapp: 40 stora halvgenomskinliga ytor".into(), svg(&stora), 40, 160));
    let sma: String = (0..40).map(|i| format!(r##"<rect x="{}" y="{}" width="60" height="40" fill="#{:02x}7a3a" fill-opacity=".5"/>"##, 100 + (i % 8) * 70, 100 + (i / 8) * 60, 60 + i * 4)).collect();
    ut.push(("40 små halvgenomskinliga ytor".into(), svg(&sma), 40, 160));
    ut
}

let mut rader = vec![];
let mut text = String::new();
for (namn, s, el, pkt) in fall() {
    let n = 20;
    let t0 = Instant::now();
    let mut trad = None; for _ in 0..n { trad = Some(usvg::Tree::from_str(&s, &usvg::Options::default()).map_err(|e| std::io::Error::other(e.to_string()))?); }
    let tolka = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
    let trad = trad.unwrap();
    let mut pix = tiny_skia::Pixmap::new(800, 600).unwrap();
    let t1 = Instant::now();
    for _ in 0..n { pix.fill(tiny_skia::Color::WHITE); resvg::render(&trad, tiny_skia::Transform::identity(), &mut pix.as_mut()); }
    let rita = t1.elapsed().as_secs_f64() * 1000.0 / n as f64;
    rader.push(vec![namn.clone(), el.to_string(), pkt.to_string(), format!("{}", s.len() / 1024), format!("{tolka:.2}"), format!("{rita:.2}")]);
    text.push_str(&format!("{namn}\t{el}\t{pkt}\t{tolka:.2}\t{rita:.2}\n"));
}
print_table(&["fall", "element", "punkter", "kB", "tolka ms", "rita ms"], &rader);
write("ut/ritkostnad.txt", &text)?;
