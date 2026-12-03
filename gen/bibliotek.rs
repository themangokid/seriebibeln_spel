#!/usr/bin/env rx
//! gen: pack: normaliserar alla nedladdade SVG-set till husstilen — kalla/*/icons.json + emoji-namn (sv/en) → lib/bibliotek.bin
//! use: json par re
---
[dependencies]
serieverk = { path = ".." }
---
use serieverk::normalisera::{normalisera, SET};
use serieverk::pack::{skriv, NyIkon, Set};
use std::collections::HashMap;

let rot = cwd();
let kalla = rot.join("kalla");
need_file(kalla.join("@iconify-json__twemoji/icons.json").s())?;

// emoji: slug(engelskt namn) -> (en, en-taggar, sv, sv-taggar)
let en: Value = from_json(&read(kalla.join("emojibase-data/en/data.json"))?)?;
let sv: Value = from_json(&read(kalla.join("emojibase-data/sv/data.json"))?)?;
let mut sv_av: HashMap<String, (String, Vec<String>)> = HashMap::new();
for e in sv.as_array().context("sv")? {
    let tags = e["tags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect()).unwrap_or_default();
    sv_av.insert(e["hexcode"].as_str().unwrap_or("").to_string(), (e["label"].as_str().unwrap_or("").to_string(), tags));
}
fn slug(s: &str) -> String {
    let mut o = String::new();
    for c in s.to_lowercase().chars() { if c.is_ascii_alphanumeric() { o.push(c) } else if !o.ends_with('-') { o.push('-') } }
    o.trim_matches('-').to_string()
}
let mut emoji: HashMap<String, (String, Vec<String>, String, Vec<String>)> = HashMap::new();
for e in en.as_array().context("en")? {
    let label = e["label"].as_str().unwrap_or("").to_string();
    let tags: Vec<String> = e["tags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str().map(|s| s.to_string())).collect()).unwrap_or_default();
    let (svl, svt) = sv_av.get(e["hexcode"].as_str().unwrap_or("")).cloned().unwrap_or_default();
    emoji.insert(slug(&label), (label, tags, svl, svt));
}

let skip = re(r"(skin-tone|^flag-|regional-indicator|^keycap|^1st-|^2nd-|^3rd-|-button|^family-|-outline$|-outlined$|-negative$)");
let mut ikoner: Vec<NyIkon> = Vec::new();
let mut rapport = Vec::new();
let mut fel_tot: HashMap<String, usize> = HashMap::new();
let t0 = std::time::Instant::now();
for (si, s) in SET.iter().enumerate() {
    let data: Value = from_json(&read(kalla.join(format!("@iconify-json__{}/icons.json", s.id)))?)?;
    let (dw, dh) = (data["width"].as_f64().unwrap_or(16.0), data["height"].as_f64().unwrap_or(16.0));
    let poster: Vec<(String, Value)> = data["icons"].as_object().context("icons")?.iter()
        .filter(|(n, _)| !skip.is_match(n))
        .filter(|(n, _)| match s.id { "ph" => n.ends_with("-fill"), "mdi" => !re(r"-(outline|box|circle|variant)$").is_match(n) || n.split('-').count() <= 2, _ => true })
        .map(|(n, v)| (n.clone(), v.clone())).collect();
    let res: Vec<(String, Result<serieverk::normalisera::Normaliserad, String>)> = poster.par_iter().map(|(namn, ik)| {
        let w = ik["width"].as_f64().unwrap_or(dw); let h = ik["height"].as_f64().unwrap_or(dh);
        let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="{} {} {w} {h}" color="#000">{}</svg>"##,
            ik["left"].as_f64().unwrap_or(0.0), ik["top"].as_f64().unwrap_or(0.0), ik["body"].as_str().unwrap_or(""));
        (namn.clone(), normalisera(&svg, s.mono))
    }).collect();
    let (mut ok, mut fel, mut bytes, mut banor) = (0, 0, 0usize, 0usize);
    for (namn, r) in res {
        let n = match r { Ok(n) => n, Err(e) => { fel += 1; *fel_tot.entry(e).or_default() += 1; continue } };
        let bas = if s.id == "ph" { namn.trim_end_matches("-fill").to_string() } else { namn.clone() };
        let emo = if s.mono { None } else { emoji.get(&bas) };
        // sökord med vikt
        let mut ord: HashMap<String, u8> = HashMap::new();
        let mut lagg = |txt: &str, vikt: u8| {
            let t = txt.to_lowercase();
            if t.is_empty() { return; }
            let e = ord.entry(t.clone()).or_default(); *e = (*e).max(vikt + 2);
            for w in t.split(|c: char| !c.is_alphanumeric()) { if w.chars().count() > 1 { let e = ord.entry(w.to_string()).or_default(); *e = (*e).max(vikt); } }
        };
        lagg(&bas.replace('-', " "), 6);
        let mut svn = String::new();
        if let Some((enl, ent, svl, svt)) = emo {
            lagg(enl, 6); lagg(svl, 7); for t in ent { lagg(t, 3) } for t in svt { lagg(t, 3) } svn = svl.clone();
        }
        bytes += n.kropp.len(); banor += n.banor; ok += 1;
        ikoner.push(NyIkon { namn: bas, sv: svn, set: si as u8, w: n.w, h: n.h, kropp: n.kropp, ord: ord.into_iter().collect() });
    }
    rapport.push(vec![s.id.to_string(), ok.to_string(), fel.to_string(), format!("{:.1}", bytes as f64 / 1e6), format!("{:.1}", banor as f64 / ok.max(1) as f64)]);
}
let set: Vec<Set> = SET.iter().map(|s| Set { id: s.id.into(), kort: s.kort.into(), prio: s.prio, mono: s.mono, licens: s.licens.into() }).collect();
let bin = skriv(&set, &ikoner);
write("lib/bibliotek.bin", bin.as_slice())?;
print_table(["set", "ikoner", "avvisade", "MB", "banor/ikon"], rapport);
println!("avvisade, orsak: {:?}", fel_tot);
println!("lib/bibliotek.bin: {} ikoner, {:.1} MB, {:.1} s", ikoner.len(), bin.len() as f64 / 1e6, t0.elapsed().as_secs_f64());
check!(ikoner.len() > 15000, "för få ikoner: {}", ikoner.len());
check!(serieverk::pack::las(Box::leak(bin.into_boxed_slice())).is_ok());
