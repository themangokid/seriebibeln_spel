#!/usr/bin/env rsk
//! gen: pack: ikonerna före och efter spelets stil, att granska i webbläsaren
//!   — ut/ikoner/stil/SAMLING/NAMN.svg + kalla/@iconify-json__* + ut/ikoner/grupper.tsv + ut/ikoner/ordikon.tsv
//!   → ut/ikoner/galleri_urval.html (100 vanligaste sakerna i Bibeln) + ut/ikoner/galleri_alla.html
//! rsk gen/ikongalleri.rs [ANTAL_I_URVAL=100]
---
[dependencies]
maud = "0.26"
---
use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::collections::HashMap;
let antal: usize = arg(0).and_then(|s| s.parse().ok()).unwrap_or(100);
let t = std::time::Instant::now();
// svensk etikett per ikon
let mut etikett: HashMap<(String, String), String> = HashMap::new();
for l in lines("ut/ikoner/grupper.tsv")?.into_iter().skip(1) { let c: Vec<&str> = l.split('\t').collect(); if c.len() >= 4 { etikett.insert((c[0].into(), c[1].into()), c[3].into()); } }
// hur ofta ikonens begrepp står i Bibeln (ordikon: ordform, gånger, begrepp, …, samling, ikon)
let mut ganger: HashMap<String, usize> = HashMap::new(); // begrepp → gånger
let mut begrepp_ikon: HashMap<String, (String, String)> = HashMap::new();
for l in lines("ut/ikoner/ordikon.tsv")?.into_iter().skip(1) {
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() < 7 { continue }
    *ganger.entry(c[2].into()).or_default() += c[1].parse::<usize>().unwrap_or(0);
    begrepp_ikon.insert(c[2].into(), (c[5].into(), c[6].into()));
}
// varje stiliserad ikon: (samling, namn, stil-svg, original-svg)
let mut jsons = HashMap::new();
let mut ikoner: Vec<(String, String, String, String)> = vec![];
for sd in ls("ut/ikoner/stil")? {
    let s = sd.name();
    if !jsons.contains_key(&s) { jsons.insert(s.clone(), read_json(&format!("../kalla/@iconify-json__{s}/icons.json"))?); }
    let j = &jsons[&s];
    for f in ls(&sd)? {
        let n = f.stem();
        let ikon = &j["icons"][n.as_str()];
        let Some(body) = ikon["body"].as_str() else { continue };
        let (w, h) = (ikon["width"].as_f64().or(j["width"].as_f64()).unwrap_or(16.0), ikon["height"].as_f64().or(j["height"].as_f64()).unwrap_or(16.0));
        ikoner.push((s.clone(), n, read(&f)?, format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}">{body}</svg>"#)));
    }
}
let uri = |svg: &str| format!("data:image/svg+xml;base64,{}", b64(svg));
let kort = |(s, n, stil, orig): &(String, String, String, String), not: String| -> Markup { html! {
    figure {
        div.par { img src=(uri(orig)) alt="original" title="original"; img src=(uri(stil)) alt="spelets stil" title="spelets stil"; }
        figcaption { b { (etikett.get(&(s.clone(), n.clone())).cloned().unwrap_or(n.clone())) } br; small { (s) " · " (n) (not) } }
    }
} };
let sida = |titel: &str, intro: &str, kort: Vec<Markup>| -> String { html! {
    (DOCTYPE) html lang="sv" { head { meta charset="utf-8"; title { (titel) }
        style { (PreEscaped("body{font-family:system-ui,sans-serif;background:#f4ecd8;color:#3b2f22;margin:1.5rem}h1{font-size:1.4rem}p{max-width:60rem}main{display:grid;grid-template-columns:repeat(auto-fill,minmax(210px,1fr));gap:.8rem}figure{margin:0;background:#fffaf0;border:1px solid #d8c9a8;border-radius:8px;padding:.5rem}.par{display:flex;gap:.4rem;justify-content:center}.par img{width:96px;height:96px}.par img:first-child{opacity:.85}figcaption{text-align:center;font-size:.85rem;margin-top:.3rem}small{color:#7a6a55}")) } }
    body { h1 { (titel) } p { (intro) } main { @for k in kort { (k) } } } }
}.into_string() };
// urval: de vanligaste begreppen i Bibeln, en ikon var (den samling ordikon valt)
let index: HashMap<(String, String), usize> = ikoner.iter().enumerate().map(|(i, x)| ((x.0.clone(), x.1.clone()), i)).collect();
let urval: Vec<Markup> = ganger.iter().sorted_by_key(|(b, g)| (std::cmp::Reverse(**g), (*b).clone()))
    .filter_map(|(b, g)| begrepp_ikon.get(b).and_then(|k| index.get(k)).map(|i| kort(&ikoner[*i], format!(" · {b}, {g} gånger i Bibeln"))))
    .take(antal).collect();
let n_urval = urval.len();
write("ut/ikoner/galleri_urval.html", &sida(&format!("{n_urval} vanligaste sakerna i Bibeln: original → spelets stil"), "Vänster: ikonen som den är. Höger: samma vektorformer i spelets stil (jordigare färg, skugga, ljus, tusch). Allt är SVG.", urval))?;
let alla: Vec<Markup> = ikoner.iter().sorted_by_key(|x| (x.1.clone(), x.0.clone())).map(|x| kort(x, String::new())).collect();
let n_alla = alla.len();
write("ut/ikoner/galleri_alla.html", &sida(&format!("Alla {n_alla} bibliska emojier: original → spelets stil"), "Sorterade på namn, samma emoji i alla samlingar efter varandra (fluent, noto, openmoji, twemoji).", alla))?;
println!("galleri på {:.2} s: urval {n_urval}, alla {n_alla}, {} kB + {} kB", t.elapsed().as_secs_f64(), fs::metadata("ut/ikoner/galleri_urval.html")?.len() / 1024, fs::metadata("ut/ikoner/galleri_alla.html")?.len() / 1024);
