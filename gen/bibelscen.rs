#!/usr/bin/env rx
//! use: re
//! gen: table: scenplan + bibeltext → manus + serie, med ordkontroll — design/bibel/luk10.rs + bibel/data/verser.tsv → exempel/luk10.txt + ut/luk10/
---
[dependencies]
serieverk = { path = ".." }
resvg = "0.45"
---
#[path = "../design/bibel/luk10.rs"]
mod plan;
use plan::Del;

// ---- 1. hämta exakt bibeltext för avsnittet ----
let mut verser: Vec<(u32, String)> = Vec::new();
for l in lines("../bibel/data/verser.tsv")? {
    let f: Vec<&str> = l.splitn(4, '\t').collect();
    if f.len() == 4 && f[0] == plan::BOK && f[1].parse::<u32>()? == plan::KAPITEL {
        let v: u32 = f[2].parse()?;
        if (plan::VERSER.0..=plan::VERSER.1).contains(&v) { verser.push((v, f[3].to_string())); }
    }
}
check_eq!(verser.len() as u32, plan::VERSER.1 - plan::VERSER.0 + 1);
// platt text med versgränser: (vers, startindex)
let mut platt = String::new();
let mut start: Vec<(u32, usize)> = Vec::new();
for (v, t) in &verser { if !platt.is_empty() { platt.push(' '); } start.push((*v, platt.len())); platt.push_str(t); }

// ---- 2. skär ut varje del: från dess början till nästa dels början ----
struct Bit { ruta: usize, typ: &'static str, vem: String, text: String, p0: usize, p1: usize }
let mut ankare: Vec<(usize, usize, &'static str, String)> = Vec::new(); // (ruta, pos, typ, vem)
let mut pos = 0usize;
for (ri, r) in plan::RUTOR.iter().enumerate() {
    for d in r.delar {
        let (typ, vem, v, borjan) = match d { Del::Ber(v, b) => ("ber", String::new(), *v, *b), Del::Tal(w, v, b) => ("tal", w.to_string(), *v, *b), Del::Las(w, v, b) => ("las", w.to_string(), *v, *b) };
        let vs = start.iter().find(|(x, _)| *x == v).context("vers saknas")?.1;
        let fran = vs.max(pos);
        let hit = platt[fran..].find(borjan).with_context(|| format!("hittar inte \"{borjan}\" i vers {v} efter tidigare delar"))? + fran;
        check!(!ankare.is_empty() || hit == 0, "avsnittet måste börja med första delen, inte \"{borjan}\"");
        ankare.push((ri, hit, typ, vem));
        pos = hit + borjan.len();
    }
}
let mut bitar: Vec<Bit> = Vec::new();
for (i, (ri, p0, typ, vem)) in ankare.iter().enumerate() {
    let p1 = ankare.get(i + 1).map(|a| a.1).unwrap_or(platt.len());
    let text = platt[*p0..p1].trim().to_string();
    bitar.push(Bit { ruta: *ri, typ, vem: vem.clone(), text, p0: *p0, p1 });
}
// förlustfri uppdelning: bitarna ihop = hela avsnittet
let ihop = bitar.iter().map(|b| b.text.as_str()).collect::<Vec<_>>().join(" ");
check_eq!(ihop.split_whitespace().collect::<Vec<_>>(), platt.split_whitespace().collect::<Vec<_>>());

// ---- 3. skriv manus (kan redigeras för hand efteråt) ----
let mut m = format!("titel: {}\nepok: biblisk\nrutor per sida: 5\n{}\n", plan::TITEL, plan::FIGURER);
// versnummer [25] sätts in där en vers börjar (inte bibeltext – ordkontrollen räknar bort dem)
let versnr = |b: &Bit| -> String {
    let mut t = String::new();
    let mut sista = b.p0;
    for (v, s) in start.iter().filter(|(_, s)| *s >= b.p0 && *s < b.p1) { t.push_str(&platt[sista..*s]); t.push_str(&format!("[{v}] ")); sista = *s; }
    t.push_str(&platt[sista..b.p1]);
    t.split_whitespace().collect::<Vec<_>>().join(" ")
};
let mut extra_rutor = 0;
for (ri, r) in plan::RUTOR.iter().enumerate() {
    m += &format!("\nruta: {}\n{}\n", r.spec, r.scen);
    let mut har_tal = false;
    for b in bitar.iter().filter(|b| b.ruta == ri) {
        // läsordning: berättartext efter en replik => ny ruta med samma scen
        if b.typ != "tal" && har_tal { m += &format!("\nruta: {}\n{}\n", r.spec, r.scen); har_tal = false; extra_rutor += 1; }
        if b.typ == "tal" { har_tal = true; }
        match b.typ {
            "ber" => m += &format!("text: {}\n", versnr(b)),
            "las" => m += &format!("text ({}): {}\n", b.vem, versnr(b)),
            _ => m += &format!("{} säger: {}\n", b.vem, b.text),
        }
    }
}
write("exempel/luk10.txt", &m)?;

// ---- 4. rendera och kontrollera att varje bit finns ordagrant i serien ----
let data: &'static [u8] = Box::leak(read_bytes("lib/bibliotek.bin")?.into_boxed_slice());
let bib = serieverk::pack::las(data).map_err(std::io::Error::other)?;
let serie = serieverk::rendera(&m, &bib);
let tspan = re(r#"<tspan[^>]*>([^<]*)</tspan>"#);
let mut renderad = String::new();
for s in &serie.sidor { for c in tspan.captures_iter(s) { renderad.push(' '); renderad.push_str(&c[1]); } }
let renderad = renderad.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"");
let utan_nr: String = renderad.split_whitespace().filter(|w| !(w.starts_with('[') && w.ends_with(']') && w[1..w.len() - 1].parse::<u32>().is_ok())).collect::<Vec<_>>().join(" ");
let mut saknas = Vec::new();
for b in &bitar { let t = b.text.split_whitespace().collect::<Vec<_>>().join(" "); if !utan_nr.contains(&t) { saknas.push(t); } }
for v in &serie.varningar { println!("varning: {v}"); }
println!("{} verser, {} ord, {} delar i {} rutor (+{extra_rutor} för läsordning), {} sidor — saknade delar: {}", verser.len(), platt.split_whitespace().count(), bitar.len(), plan::RUTOR.len(), serie.sidor.len(), saknas.len());
for s in &saknas { println!("  SAKNAS: {s}"); }
check!(saknas.is_empty(), "bibeltext saknas i serien");
// PNG för granskning
let mut opt = resvg::usvg::Options::default();
opt.fontdb_mut().load_font_data(read_bytes("lib/comic-neue-700.ttf")?);
mkdir("ut/luk10")?;
for (i, svg) in serie.sidor.iter().enumerate() {
    let tree = resvg::usvg::Tree::from_str(svg, &opt)?;
    let mut pm = resvg::tiny_skia::Pixmap::new(1000, 1414).context("pixmap")?;
    resvg::render(&tree, resvg::tiny_skia::Transform::default(), &mut pm.as_mut());
    pm.save_png(format!("ut/luk10/sida-{:02}.png", i + 1))?;
}
checks_done();
