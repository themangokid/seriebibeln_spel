//! serieverk CLI: ett enda program med hela biblioteket inbyggt.
use clap::{Parser, Subcommand};
use rayon::prelude::*;
use serieverk::normalisera::normalisera;
use serieverk::pack::{self, Bibliotek, NyIkon, Set};
use std::path::{Path, PathBuf};
use std::time::Instant;

static PAKET: &[u8] = include_bytes!("../lib/bibliotek.bin");
static TTF: &[u8] = include_bytes!("../lib/comic-neue-700.ttf");
static WOFF2: &[u8] = include_bytes!("../lib/comic-neue-700.woff2");
const EGNA: &str = "lib/egna.bin";

#[derive(Parser)]
#[command(name = "serieverk", about = "Serier och kollage av SVG från svensk text")]
struct Cli { #[command(subcommand)] kommando: Kommando }

#[derive(Subcommand)]
enum Kommando {
    /// Rita ett manus till HTML + SVG (+ PNG)
    Rita { manus: PathBuf, #[arg(long)] ut: Option<PathBuf>, #[arg(long)] png: bool, #[arg(long)] stil: Option<String> },
    /// Visa vilka ikoner ett ord ger
    Sok { ord: Vec<String> },
    /// Rita en katalog (24 träffar) i husstilen
    Katalog { ord: Vec<String> },
    /// Importera egen SVG (normaliseras till husstilen, används före biblioteken)
    Importera { fil: PathBuf, ord: String, #[arg(long)] mono: bool },
    /// Animation: en rörelsecykel som animerad SVG (SMIL, vektor) + ett kontaktark med alla mellanlägen
    Animera { figur: String, #[arg(long, default_value = "ga")] cykel: String, #[arg(long, default_value_t = 6)] mellan: usize, #[arg(long)] png: bool },
    /// Modellblad: figurer i vyer och poser ("Namn = beskrivning"), till ut/modell.svg/.png
    Modell { figurer: Vec<String>, #[arg(long, default_value = "sta@fram,sta@tre,sta@bak,ga,peka,halla,vinka,sitta")] poser: String, #[arg(long, default_value_t = 1600)] bredd: u32, #[arg(long)] png: bool },
}

fn bibliotek() -> Bibliotek {
    let b = pack::las(PAKET).expect("inbyggt paket");
    match std::fs::read(EGNA) { Ok(d) => b.sammanfoga(pack::las(Box::leak(d.into_boxed_slice())).expect("lib/egna.bin")), Err(_) => b }
}

fn b64(d: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { s.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); }
    }
    s
}

fn html(titel: &str, sidor: &[String], licenser: &[String]) -> String {
    use maud::{html, PreEscaped, DOCTYPE};
    let css = format!("@font-face{{font-family:'Comic Neue';font-weight:700;src:url(data:font/woff2;base64,{}) format('woff2')}}\
body{{margin:0;background:#3b332e;font-family:'Comic Neue',sans-serif}}main{{display:flex;flex-direction:column;align-items:center;gap:28px;padding:28px 12px}}\
main svg{{width:min(100%,820px);height:auto;box-shadow:0 6px 24px rgba(0,0,0,.4);border-radius:3px}}footer{{color:#cfc8c0;font-size:13px;text-align:center;padding:0 16px 30px}}", b64(WOFF2));
    html! {
        (DOCTYPE)
        html lang="sv" {
            head { meta charset="utf-8"; meta name="viewport" content="width=device-width,initial-scale=1"; title { (if titel.is_empty() { "Serie" } else { titel }) } style { (PreEscaped(css)) } }
            body {
                main { @for s in sidor { (PreEscaped(s)) } }
                footer { "Grafik: " (licenser.join(" · ")) " — omstilad till gemensam palett. Egna former: serieverk." }
            }
        }
    }.into_string()
}

fn png(svg: &str, bredd: u32) -> Vec<u8> {
    use resvg::{tiny_skia, usvg};
    let mut opt = usvg::Options::default();
    opt.fontdb_mut().load_font_data(TTF.to_vec());
    let tree = usvg::Tree::from_str(svg, &opt).expect("svg");
    let k = bredd as f32 / tree.size().width();
    let mut pm = tiny_skia::Pixmap::new(bredd, (tree.size().height() * k).ceil() as u32).expect("pixmap");
    resvg::render(&tree, tiny_skia::Transform::from_scale(k, k), &mut pm.as_mut());
    pm.encode_png().expect("png")
}

fn main() {
    let cli = Cli::parse();
    match cli.kommando {
        Kommando::Rita { manus, ut, png: med_png, stil } => {
            let t0 = Instant::now();
            let bib = bibliotek();
            let mut text = std::fs::read_to_string(&manus).unwrap_or_else(|e| { eprintln!("kan inte läsa {}: {e}", manus.display()); std::process::exit(1) });
            if let Some(s) = stil { text = format!("stil: {s}\n{text}"); }
            let t1 = Instant::now();
            let serie = serieverk::rendera(&text, &bib);
            let t2 = Instant::now();
            let ut = ut.unwrap_or_else(|| Path::new("ut").join(manus.file_stem().unwrap_or_default()));
            std::fs::create_dir_all(&ut).expect("utmapp");
            for (i, s) in serie.sidor.iter().enumerate() { std::fs::write(ut.join(format!("sida-{:02}.svg", i + 1)), s).expect("svg"); }
            std::fs::write(ut.join("serie.html"), html(&serie.titel, &serie.sidor, &bib.licenser(&serie.anvanda_set))).expect("html");
            if med_png { serie.sidor.par_iter().enumerate().for_each(|(i, s)| std::fs::write(ut.join(format!("sida-{:02}.png", i + 1)), png(s, 1000)).expect("png")); }
            for v in &serie.varningar { eprintln!("varning: {v}"); }
            let (pr, pk) = (serieverk::ruta::PERSPEKTIV_RATTAT.load(std::sync::atomic::Ordering::Relaxed), serieverk::ruta::PERSPEKTIV_KOLLADE.load(std::sync::atomic::Ordering::Relaxed));
            println!("perspektiv: {pk} figurer/föremål på marken, {pr} rättade");
            // seriegranskaren: regelbrott per ruta, värst först, och en sida att bläddra i
            let mut g = serieverk::ruta::GRANSKNING.lock().unwrap().clone();
            g.sort_by(|a, b| b.2.total_cmp(&a.2));
            let mut antal: std::collections::BTreeMap<&str, usize> = Default::default();
            for r in &g { *antal.entry(r.1).or_default() += 1; }
            let rutor_med_fel: std::collections::BTreeSet<&str> = g.iter().map(|r| r.0.as_str()).collect();
            println!("granskning: {} regelbrott i {} rutor: {}", g.len(), rutor_med_fel.len(), antal.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
            let mut tsv = String::from("sida\truta\tregel\tgrad\ttext\n");
            for (fro, regel, grad, text) in &g { let (si, ri) = fro.split_once('-').unwrap_or((fro, "0")); tsv += &format!("{}\t{}\t{regel}\t{grad:.2}\t{text}\n", si.parse::<usize>().unwrap_or(0) + 1, ri.parse::<usize>().unwrap_or(0) + 1); }
            std::fs::write(ut.join("granskning.tsv"), &tsv).ok();
            let mut html = String::from("<!doctype html><meta charset=utf-8><title>Granskning</title><style>body{font-family:sans-serif;background:#eee}figure{display:inline-block;margin:6px;background:#fff;padding:6px;width:420px;vertical-align:top}img{width:100%}</style><h1>De värsta rutorna</h1>");
            for (fro, regel, grad, text) in g.iter().take(100) { let (si, ri) = fro.split_once('-').unwrap_or((fro, "0")); let s = si.parse::<usize>().unwrap_or(0) + 1; html += &format!("<figure><img src=\"sida-{s:02}.svg\"><figcaption><b>{regel}</b> ({grad:.2}) – sida {s}, ruta {}<br><small>{}</small></figcaption></figure>", ri.parse::<usize>().unwrap_or(0) + 1, text.replace('<', "&lt;")); }
            std::fs::write(ut.join("granskning.html"), html).ok();
            let kb = serie.sidor.iter().map(|s| s.len()).sum::<usize>() / 1024;
            println!("{} sidor, {} rutor, {} KB SVG – bibliotek {:.1} ms, ritat {:.1} ms, totalt {:.0} ms -> {}",
                serie.sidor.len(), serie.rutor, kb, (t1 - t0).as_secs_f64() * 1e3, (t2 - t1).as_secs_f64() * 1e3, t0.elapsed().as_secs_f64() * 1e3, ut.display());
        }
        Kommando::Sok { ord } => {
            let bib = bibliotek();
            let b = serieverk::begrepp::sla_upp(&ord.join(" "), &bib);
            println!("sökfraser: {}{}", b.sok.join(", "), b.form.map(|f| format!("  (egen form: {f:?})")).unwrap_or_default());
            if let Some(ik) = serieverk::begrepp::ikon(&b, &bib) { println!("vald:  #{}  {}", bib.nyckel(ik), ik.sv); }
            for ik in serieverk::sok::sok_lista(&bib, &b.sok, 15) { println!("  #{:<38} {:<24} {} B", bib.nyckel(ik), ik.sv, ik.kropp.len()); }
        }
        Kommando::Katalog { ord } => {
            let bib = bibliotek();
            let fras = ord.join(" ");
            let b = serieverk::begrepp::sla_upp(&fras, &bib);
            let lista = serieverk::sok::sok_lista(&bib, &b.sok, 24);
            let (c, kol) = (160.0, 6);
            let rader = lista.len().div_ceil(kol).max(1);
            let mut defs = String::new(); let mut g = String::new();
            for (i, ik) in lista.iter().enumerate() {
                let (x, y) = ((i % kol) as f32 * c, (i / kol) as f32 * c);
                defs += &format!(r#"<symbol id="{}" viewBox="0 0 {} {}">{}</symbol>"#, bib.sym_id(ik), ik.w, ik.h, ik.kropp);
                g += &format!(r##"<g transform="translate({x} {y})"><rect x="4" y="4" width="152" height="152" rx="10" fill="#f3e6c4"/><use href="#{}" x="30" y="16" width="100" height="100" color="#8a5a3a" filter="url(#kontur)"/><text x="80" y="142" font-size="12" text-anchor="middle" font-family="Comic Neue">#{}</text></g>"##, bib.sym_id(ik), serieverk::svg::esc(&bib.nyckel(ik)));
            }
            let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}"><rect width="100%" height="100%" fill="#fff"/><defs><filter id="kontur" x="-15%" y="-15%" width="130%" height="130%"><feMorphology in="SourceAlpha" operator="dilate" radius="2.2" result="d"/><feFlood flood-color="#26201c"/><feComposite in2="d" operator="in" result="k"/><feMerge><feMergeNode in="k"/><feMergeNode in="SourceGraphic"/></feMerge></filter>{defs}</defs>{g}</svg>"##, w = c * kol as f32, h = c * rader as f32);
            std::fs::create_dir_all("ut").ok();
            let f = format!("ut/katalog-{}", fras.replace(' ', "_"));
            std::fs::write(format!("{f}.svg"), &svg).expect("svg");
            std::fs::write(format!("{f}.png"), png(&svg, 960)).expect("png");
            println!("{} träffar -> {f}.svg / .png", lista.len());
        }
        Kommando::Animera { figur, cykel, mellan, png: med_png } => {
            let (namn, besk) = figur.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or((figur.as_str(), ""));
            let mut m = serieverk::manus::figur_mods(besk);
            m.biblisk = true;
            let nyck = serieverk::figur::cykel(&cykel);
            let mut bilder = vec![];
            for i in 0..nyck.len() { for j in 0..mellan { let ps = serieverk::figur::blanda_pose(&nyck[i], &nyck[(i + 1) % nyck.len()], j as f32 / mellan as f32); bilder.push(serieverk::former::figur_pose(namn, &m, &cykel, ps)); } }
            let n = bilder.len();
            let (cw, ch, sk) = (110.0f32, 170.0f32, 1.4f32);
            let dur = n as f32 * 0.06;
            // animationen: alla bilder i samma ruta, var och en synlig 1/n av tiden
            let mut anim = String::new();
            for (i, f) in bilder.iter().enumerate() {
                let vals: Vec<&str> = (0..n).map(|k| if k == i { "inline" } else { "none" }).collect();
                anim += &format!(r#"<g display="{}"><animate attributeName="display" values="{}" dur="{dur}s" repeatCount="indefinite" calcMode="discrete"/><g transform="translate({} {}) scale({sk})">{}</g></g>"#, if i == 0 { "inline" } else { "none" }, vals.join(";"), cw / 2.0, ch - 20.0, f.svg);
            }
            // kontaktark: alla mellanlägen bredvid varandra (för att granska rörelsen)
            let mut ark = String::new();
            for (i, f) in bilder.iter().enumerate() { ark += &format!(r#"<g transform="translate({} {}) scale({sk})">{}</g>"#, cw * (i + 1) as f32 + cw / 2.0, ch - 20.0, f.svg); }
            let w = cw * (n + 1) as f32;
            let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {ch}" width="{w}" height="{ch}"><rect width="100%" height="100%" fill="#f4ead6"/><defs><filter id="kontur" x="-15%" y="-15%" width="130%" height="130%"><feMorphology in="SourceAlpha" operator="dilate" radius="1.6" result="d"/><feFlood flood-color="#26201c"/><feComposite in2="d" operator="in" result="k"/><feMerge><feMergeNode in="k"/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs><path d="M0 {} H{w}" stroke="#b98a5e" stroke-width="2"/><g filter="url(#kontur)">{anim}{ark}</g></svg>"##, ch - 20.0);
            std::fs::create_dir_all("ut").ok();
            let ut = format!("ut/animation-{cykel}.svg");
            std::fs::write(&ut, &svg).expect("svg");
            if med_png { std::fs::write(format!("/tmp/animation-{cykel}.png"), png(&svg, (w * 0.8) as u32)).expect("png"); }
            println!("{n} bilder ({} nyckelposer × {mellan}) -> {ut}", nyck.len());
        }
        Kommando::Modell { figurer, poser, bredd, png: med_png } => {
            // varje rad en figur, varje kolumn en pose; samma kontur-filter som i rutorna
            let poser: Vec<&str> = poser.split(',').collect();
            let (cw, ch, sk) = (130.0f32, 190.0f32, 1.45f32);
            let mut g = String::new();
            for (r, def) in figurer.iter().enumerate() {
                let (namn, besk) = def.split_once('=').map(|(a, b)| (a.trim(), b.trim())).unwrap_or((def.as_str(), ""));
                let mut m = serieverk::manus::figur_mods(besk);
                m.biblisk = true;
                for (c, po) in poser.iter().enumerate() {
                    let (po, ut) = po.split_once(':').unwrap_or((po, "neutral"));
                    let fo = serieverk::former::figur(namn, &m, po, ut);
                    let (x, y) = (c as f32 * cw + cw / 2.0, r as f32 * ch + ch - 22.0);
                    g += &format!(r##"<g filter="url(#kontur)"><g transform="translate({x} {y}) scale({sk})">{}</g></g><text x="{x}" y="{}" font-size="11" text-anchor="middle" font-family="sans-serif" fill="#6b625b">{namn} · {po}</text>"##, fo.svg, y + 16.0);
                }
            }
            let (w, h) = (cw * poser.len() as f32, ch * figurer.len() as f32);
            let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}"><rect width="100%" height="100%" fill="#f4ead6"/><defs><filter id="kontur" x="-15%" y="-15%" width="130%" height="130%"><feMorphology in="SourceAlpha" operator="dilate" radius="1.6" result="d"/><feFlood flood-color="#26201c"/><feComposite in2="d" operator="in" result="k"/><feMerge><feMergeNode in="k"/><feMergeNode in="SourceGraphic"/></feMerge></filter></defs>{g}</svg>"##);
            std::fs::create_dir_all("ut").ok();
            std::fs::write("ut/modell.svg", &svg).expect("svg");
            // vektor är standard; PNG bara på begäran (för att titta), aldrig som lagring
            if med_png { std::fs::write("/tmp/modell.png", png(&svg, bredd)).expect("png"); }
            println!("{} figurer × {} poser -> ut/modell.svg{}", figurer.len(), poser.len(), if med_png { " (+ /tmp/modell.png)" } else { "" });
        }
        Kommando::Importera { fil, ord, mono } => {
            let svg = std::fs::read_to_string(&fil).expect("läs svg");
            let n = normalisera(&svg, mono).unwrap_or_else(|e| { eprintln!("kunde inte normalisera: {e}"); std::process::exit(1) });
            let mut egna: Vec<NyIkon> = std::fs::read(EGNA).ok().and_then(|d| pack::las(Box::leak(d.into_boxed_slice())).ok()).map(|b| b.till_nya()).unwrap_or_default();
            let ordlista: Vec<String> = ord.split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect();
            let mut o: Vec<(String, u8)> = ordlista.iter().map(|w| (w.clone(), 9)).collect();
            for w in &ordlista { for d in w.split_whitespace() { if d != w { o.push((d.into(), 5)); } } }
            println!("importerad \"{}\": {} banor, {} B (före: {} B)", ordlista[0], n.banor, n.kropp.len(), svg.len());
            egna.push(NyIkon { namn: ordlista[0].replace(' ', "-"), sv: ordlista[0].clone(), set: mono as u8, w: n.w, h: n.h, kropp: n.kropp, ord: o });
            // två set: egna färgbilder (eg) och egna siluetter (em, färgas efter manus)
            let set = [Set { id: "egna".into(), kort: "eg".into(), prio: -3, mono: false, licens: "egna".into() }, Set { id: "egna-siluetter".into(), kort: "em".into(), prio: -3, mono: true, licens: "egna".into() }];
            std::fs::create_dir_all("lib").ok();
            std::fs::write(EGNA, pack::skriv(&set, &egna)).expect("skriv egna");
        }
    }
}
