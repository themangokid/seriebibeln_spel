//! Kör hela avsnittet utan webbläsare: sparar bilder ur filmen, serien (en ruta per takt) och kontrollerar
//! att ingen svävar eller sjunker genom marken, att bubblorna ligger i bild och att varje replik visats helt.
//! Användning: cargo run --release --bin kor -- [UTKATALOG] [VAR_N:E_BILD] [K:V-K:V | alla]
//! `alla` kör hela boken: kontrollerna görs på var fjärde bild och ingen serie skrivs (den blir för stor).
use spel::varld::*;
use spel::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ut = a.get(1).cloned().unwrap_or("/tmp/spel".into());
    let var = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(90usize);
    std::fs::create_dir_all(&ut).unwrap();
    let (w, h) = (1280.0, 720.0);
    let omr = a.get(3).cloned().unwrap_or("4:35-5:20".into());
    let alla = omr == "alla";
    let glest = if alla { 4 } else { 1 };
    let mut s = if alla { Spel::ny(w, h) } else {
        let (fr, ti) = omr.split_once('-').expect("K:V-K:V");
        let kv = |x: &str| { let (k, v) = x.split_once(':').unwrap(); (k.parse().unwrap(), v.parse().unwrap()) };
        Spel::avsnitt(w, h, kv(fr), kv(ti))
    };
    let defs = Spel::defs();
    let omslag = |kropp: &str| format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}"><defs>{defs}</defs>{kropp}</svg>"#);
    let mut n = 0usize; let mut fel: Vec<String> = vec![]; let mut repliker_visade = 0; let mut repliker = 0;
    let mut serie = String::new();
    let start = std::time::Instant::now();
    loop {
        let k = s.k;
        let mut steg = 0;
        let mut sett: Vec<Option<usize>> = vec![];
        while s.k == k && steg < 60 * 45 {
            s.tick(DT, false);
            if steg % glest != 0 { steg += 1; if s.klar() { break; } continue; }
            let bild = s.rita(DT).to_string();
            if !alla && n % var == 0 { std::fs::write(format!("{ut}/film-{:04}.svg", n / var), omslag(&bild)).unwrap(); }
            n += 1; steg += 1;
            for b in &s.bubblor { if b.visat as usize >= b.text.chars().count() && !sett.contains(&b.vem) { sett.push(b.vem); } }
            // kontroller: ingen fristående person svävar eller står under marken
            for (i, ak) in s.v.aktorer.iter().enumerate() {
                if !ak.synlig || ak.ombord.is_some() || ak.sjunker > 0.0 || ak.slag != Slag::Person || !ak.mark { continue; }
                let g = mark_y(s.v.plats, ak.pos.x, ak.pos.z);
                if (ak.pos.y - g).abs() > 0.2 && !i_vatten(s.v.plats, ak.pos.x, ak.pos.z) { fel.push(format!("{} {}: {} står på y={:.2}, marken {:.2}", s.rubrik(), steg, ak.namn, ak.pos.y, g)); let _ = i; }
            }
            // bildkontroller medan någon talar: talarens huvud syns, och ingen åskådare är mer än dubbelt så stor som talaren
            if let Some(b) = s.bubblor.last() {
                if b.visat > 1.0 && b.vem.is_none() {
                    // en röst utan mun måste vara en röst utan kropp (Gud, rösten, Skriften) – aldrig en person som saknas i scenen
                    let vem = s.takter[s.k].delar.iter().filter(|d| d.tal).find(|d| d.text == b.text).map(|d| d.vem.clone()).unwrap_or_default();
                    let r = spel::regi::rost(&vem);
                    if !matches!(r.info().slag, spel::regi::RollSlag::Rost | spel::regi::RollSlag::Sak) { fel.push(format!("{} {}: {vem} talar men finns inte i scenen", s.rubrik(), steg)); }
                }
                if let (true, Some(bv)) = (b.visat > 1.0, b.vem) {
                    match (huvud_av(&s.v, &s.kam, bv), s.kam.proj(s.v.aktorer[bv].pos)) {
                        (Some((hx, hy, _)), Some((_, _, sk))) => {
                            if hx < 0.0 || hx > w || hy < 0.0 || hy > h { fel.push(format!("{} {}: talaren {} utanför bild", s.rubrik(), steg, s.v.aktorer[bv].namn)); }
                            for (j, o) in s.v.aktorer.iter().enumerate() {
                                if j == bv || !o.synlig || o.slag != Slag::Person { continue; }
                                if let Some((ox, _, so)) = s.kam.proj(o.pos) { if ox > 0.0 && ox < w && so > sk * 2.2 { fel.push(format!("{} {}: {} är {:.1} gånger så stor som talaren (vid {:.1},{:.1}, kamera {:.1},{:.1},{:.1}, talare {:.1},{:.1})", s.rubrik(), steg, o.namn, so / sk, o.pos.x, o.pos.z, s.kam.pos.x, s.kam.pos.y, s.kam.pos.z, s.v.aktorer[bv].pos.x, s.v.aktorer[bv].pos.z)); } }
                            }
                        }
                        _ => fel.push(format!("{} {}: talaren bakom kameran", s.rubrik(), steg)),
                    }
                }
            }
            if s.klar() && alla { break; }
            if s.klar() { for _ in 0..30 { s.tick(DT, false); } let bild = s.rita(DT).to_string(); serie.push_str(&format!("<figure>{}<figcaption>{}</figcaption></figure>", omslag(&bild), s.rubrik())); break; }
        }
        let t = &s.takter[k];
        for d in t.delar.iter().filter(|d| d.tal) { repliker += 1; let _ = d; }
        repliker_visade += sett.len().min(t.delar.iter().filter(|d| d.tal).count());
        if !s.klar() { fel.push(format!("{} blev aldrig klar (kö: {:?}, väntar: {})", s.rubrik(), s.ko, s.ombord_vantar.len())); }
        if s.k + 1 >= s.takter.len() { break; }
        s.nasta();
    }
    // bokstäverna en gång för hela sidan (inbäddade svg i samma dokument delar id)
    let serie = serie.replace(&format!("<defs>{defs}</defs>"), "");
    let serie = format!(r#"<svg width="0" height="0" style="position:absolute"><defs>{defs}</defs></svg>{serie}"#);
    let html = format!("<!DOCTYPE html><html><head><meta charset=utf-8><title>Markus 4:35–5:20</title><style>body{{background:#222;margin:0;font-family:sans-serif}}main{{display:grid;grid-template-columns:repeat(2,1fr);gap:10px;padding:10px}}figure{{margin:0;background:#fff;border:3px solid #111}}figure svg{{width:100%;height:auto;display:block}}figcaption{{font-size:12px;padding:2px 6px}}</style></head><body><main>{serie}</main></body></html>");
    if !alla { std::fs::write(format!("{ut}/serie.html"), html).unwrap(); }
    println!("{} bilder på {:.1} s ({:.1} ms/bild), {} takter, repliker visade {}/{}", n, start.elapsed().as_secs_f32(), start.elapsed().as_secs_f32() * 1000.0 / n as f32, s.takter.len(), repliker_visade, repliker);
    // ett fel per vers (samma fel i många bilder i rad räknas en gång)
    let vers = |f: &str| f.split(' ').take(2).collect::<Vec<_>>().join(" ");
    fel.dedup_by(|a, b| vers(a) == vers(b));
    for f in fel.iter().take(40) { println!("  FEL {f}"); }
    let mut per: std::collections::BTreeMap<String, usize> = Default::default();
    for f in &fel { let typ: String = f.split(": ").nth(1).unwrap_or("").split(|c: char| c.is_ascii_digit()).next().unwrap_or("").chars().take(40).collect(); *per.entry(typ).or_default() += 1; }
    if alla {
        println!("feltyper: {per:?}");
        // sammanfattning för framstegsstaplarna (gen/framsteg.rs)
        std::fs::write("ut/kor_bok.txt", format!("takter {}\nrepliker {repliker_visade}/{repliker}\nfel {}\n", s.takter.len(), fel.len())).unwrap();
    }
    println!("fel: {}", fel.len());
}
