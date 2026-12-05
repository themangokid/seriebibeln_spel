#!/usr/bin/env rsk
//! gen: table: ikonerna i spelets stil, helt i vektorer och parallellt (ingen KLAD per ikon, inga pixlar)
//!   — kalla/@iconify-json__* + ut/ikoner/grupper.tsv → ut/ikoner/stil/SAMLING/NAMN.svg + sammanfattning
//! Per form: jordigare färg; skugga = formen minus formen flyttad mot ljuset; högdager = formen minus formen flyttad bort;
//! tusch = hela figurens kontur. KLAD är läraren (stickprov), inte målaren.
//! rsk gen/ikonstil.rs [GRUPP=biblisk] [SAMLINGAR=fluent-emoji-flat,noto,twemoji,openmoji] [NAMN …]
---
[dependencies]
usvg = "0.45"
geo = "0.29"
---
use geo::{BooleanOps, MultiPolygon, Polygon, LineString, coord, Translate, Simplify};
let a = args();
let grupp = a.get(0).cloned().unwrap_or("biblisk".into());
let samlingar: Vec<String> = a.get(1).cloned().unwrap_or("fluent-emoji-flat,noto,twemoji,openmoji".into()).split(',').map(String::from).collect();
let bara: Vec<String> = a.iter().skip(2).cloned().collect();
let t = std::time::Instant::now();
// vilka ikoner: gruppen ur grupper.tsv
let rader: Vec<(String, String)> = lines("ut/ikoner/grupper.tsv")?.into_iter().skip(1).filter_map(|l| { let c: Vec<&str> = l.split('\t').collect(); (c.len() >= 5 && c[4] == grupp && samlingar.contains(&c[0].to_string()) && (bara.is_empty() || bara.contains(&c[1].to_string()))).then(|| (c[0].to_string(), c[1].to_string())) }).collect();
let mut jsons = std::collections::HashMap::new();
for s in &samlingar { jsons.insert(s.clone(), read_json(&format!("../kalla/@iconify-json__{s}/icons.json"))?); }
let jordig = |r: f32, g: f32, b: f32, ljus: f32| -> String {
    let gr = (r + g + b) / 3.0;
    let m = |c: f32, t: f32| ((c * 0.78 + gr * 0.22) * t * ljus).clamp(0.0, 255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", m(r, 1.04), m(g, 1.0), m(b, 0.9))
};
let resultat: Vec<(usize, usize)> = rader.par_iter().filter_map(|(s, n)| {
    let j = &jsons[s];
    let ikon = &j["icons"][n.as_str()];
    let body = ikon["body"].as_str()?;
    let (w, h) = (ikon["width"].as_f64().or(j["width"].as_f64()).unwrap_or(16.0) as f32, ikon["height"].as_f64().or(j["height"].as_f64()).unwrap_or(16.0) as f32);
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}">{body}</svg>"#);
    let tree = usvg::Tree::from_str(&svg, &usvg::Options::default()).ok()?;
    // formerna (fyllda vägar) med färg, i ritordning, utplattade till polygoner (transformerna inräknade)
    let mut former: Vec<(MultiPolygon<f64>, [f32; 3])> = vec![];
    fn samla(g: &usvg::Group, ut: &mut Vec<(MultiPolygon<f64>, [f32; 3])>) {
        for n in g.children() { match n {
            usvg::Node::Group(gg) => samla(gg, ut),
            usvg::Node::Path(p) => {
                let Some(fill) = p.fill() else { continue };
                let farg = match fill.paint() { usvg::Paint::Color(c) => [c.red as f32, c.green as f32, c.blue as f32],
                    usvg::Paint::LinearGradient(lg) => { let s = lg.stops(); let n = s.len().max(1) as f32; let mut m = [0.0; 3]; for st in s { m[0] += st.color().red as f32 / n; m[1] += st.color().green as f32 / n; m[2] += st.color().blue as f32 / n; } m }
                    usvg::Paint::RadialGradient(rg) => { let s = rg.stops(); let n = s.len().max(1) as f32; let mut m = [0.0; 3]; for st in s { m[0] += st.color().red as f32 / n; m[1] += st.color().green as f32 / n; m[2] += st.color().blue as f32 / n; } m }
                    _ => continue };
                let tf = p.abs_transform();
                let mut polys = vec![]; let mut cur: Vec<(f64, f64)> = vec![];
                let mut last = (0.0f32, 0.0f32);
                let mut push = |x: f32, y: f32, cur: &mut Vec<(f64, f64)>| { let mut q = usvg::tiny_skia_path::Point::from_xy(x, y); tf.map_point(&mut q); cur.push((q.x as f64, q.y as f64)); };
                for seg in p.data().segments() { match seg {
                    usvg::tiny_skia_path::PathSegment::MoveTo(q) => { if cur.len() > 2 { polys.push(std::mem::take(&mut cur)); } cur.clear(); push(q.x, q.y, &mut cur); last = (q.x, q.y); }
                    usvg::tiny_skia_path::PathSegment::LineTo(q) => { push(q.x, q.y, &mut cur); last = (q.x, q.y); }
                    usvg::tiny_skia_path::PathSegment::QuadTo(c, q) => { for i in 1..=6 { let t = i as f32 / 6.0; let u = 1.0 - t; push(u * u * last.0 + 2.0 * u * t * c.x + t * t * q.x, u * u * last.1 + 2.0 * u * t * c.y + t * t * q.y, &mut cur); } last = (q.x, q.y); }
                    usvg::tiny_skia_path::PathSegment::CubicTo(c1, c2, q) => { for i in 1..=8 { let t = i as f32 / 8.0; let u = 1.0 - t; push(u*u*u*last.0 + 3.0*u*u*t*c1.x + 3.0*u*t*t*c2.x + t*t*t*q.x, u*u*u*last.1 + 3.0*u*u*t*c1.y + 3.0*u*t*t*c2.y + t*t*t*q.y, &mut cur); } last = (q.x, q.y); }
                    usvg::tiny_skia_path::PathSegment::Close => { if cur.len() > 2 { polys.push(std::mem::take(&mut cur)); } }
                } }
                if cur.len() > 2 { polys.push(cur); }
                // jämn–udda: varje delväg blir en egen polygon som läggs ihop (hål i ikonerna är sällsynta i emojier)
                let mp = polys.into_iter().map(|v| MultiPolygon::new(vec![Polygon::new(LineString::from(v), vec![])])).fold(MultiPolygon::new(vec![]), |a, b| a.union(&b));
                ut.push((mp, farg));
            }
            _ => {}
        } }
    }
    samla(tree.root(), &mut former);
    if former.is_empty() { return None; }
    let skala = 512.0 / w.max(h) as f64;
    let d = |mp: &MultiPolygon<f64>| -> String { let mut s = String::new(); for p in &mp.0 { for r in std::iter::once(p.exterior()).chain(p.interiors()) { let pts: Vec<String> = r.points().map(|q| format!("{:.0} {:.0}", q.x() * skala, q.y() * skala)).collect(); if pts.len() > 2 { s.push_str(&format!("M{}Z", pts.join("L"))); } } } s };
    let ljus = (w.max(h) as f64 * 0.035, w.max(h) as f64 * 0.05); // ljuset uppifrån vänster: skuggan nere till höger
    let mut ut = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512">"#);
    let mut helhet = MultiPolygon::new(vec![]);
    for (mp, c) in &former {
        let mp = mp.simplify(&(w.max(h) as f64 * 0.002));
        helhet = helhet.union(&mp);
        ut.push_str(&format!(r#"<path d="{}" fill="{}"/>"#, d(&mp), jordig(c[0], c[1], c[2], 1.0)));
        let skugga = mp.difference(&mp.translate(-ljus.0, -ljus.1));
        let dager = mp.difference(&mp.translate(ljus.0 * 0.6, ljus.1 * 0.6));
        if !skugga.0.is_empty() { ut.push_str(&format!(r#"<path d="{}" fill="{}"/>"#, d(&skugga), jordig(c[0], c[1], c[2], 0.72))); }
        if !dager.0.is_empty() { ut.push_str(&format!(r#"<path d="{}" fill="{}"/>"#, d(&dager), jordig(c[0], c[1], c[2], 1.18))); }
    }
    ut.push_str(&format!(r##"<path d="{}" fill="none" stroke="#1f1a16" stroke-width="9" stroke-linejoin="round"/></svg>"##, d(&helhet)));
    let fil = format!("ut/ikoner/stil/{s}/{n}.svg");
    let _ = std::fs::create_dir_all(format!("ut/ikoner/stil/{s}"));
    std::fs::write(&fil, &ut).ok()?;
    Some((former.len(), ut.len()))
}).collect();
let kb: usize = resultat.iter().map(|r| r.1).sum::<usize>() / 1024;
println!("{} av {} ikoner ({grupp}) i spelets stil på {:.1} s, {} kB SVG ({:.1} kB per ikon) → ut/ikoner/stil/", resultat.len(), rader.len(), t.elapsed().as_secs_f32(), kb, kb as f32 / resultat.len().max(1) as f32);
