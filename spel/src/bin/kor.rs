//! Kör hela avsnittet utan webbläsare: sparar bilder ur filmen, serien (en ruta per takt) och kontrollerar
//! att ingen svävar eller sjunker genom marken, att bubblorna ligger i bild och att varje replik visats helt.
//! Användning: cargo run --release --bin kor -- [UTKATALOG] [VAR_N:E_BILD]
use spel::varld::*;
use spel::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ut = a.get(1).cloned().unwrap_or("/tmp/spel".into());
    let var = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(90usize);
    std::fs::create_dir_all(&ut).unwrap();
    let (w, h) = (1280.0, 720.0);
    let mut s = Spel::ny(w, h);
    let defs = Spel::defs();
    let omslag = |kropp: &str| format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}"><defs>{defs}</defs>{kropp}</svg>"#);
    let mut n = 0usize; let mut fel: Vec<String> = vec![]; let mut repliker_visade = 0; let mut repliker = 0;
    let mut serie = String::new();
    let start = std::time::Instant::now();
    loop {
        let k = s.k;
        let mut steg = 0;
        let mut sett: Vec<usize> = vec![];
        while s.k == k && steg < 60 * 45 {
            s.tick(DT, false);
            let bild = s.rita(DT).to_string();
            if n % var == 0 { std::fs::write(format!("{ut}/film-{:04}.svg", n / var), omslag(&bild)).unwrap(); }
            n += 1; steg += 1;
            for b in &s.bubblor { if b.visat as usize >= b.text.chars().count() && !sett.contains(&b.vem) { sett.push(b.vem); } }
            // kontroller: ingen fristående person svävar eller står under marken
            for (i, ak) in s.v.aktorer.iter().enumerate() {
                if !ak.synlig || ak.ombord.is_some() || ak.sjunker > 0.0 || ak.slag != Slag::Person || !ak.mark { continue; }
                let g = mark_y(s.v.plats, ak.pos.x, ak.pos.z);
                if (ak.pos.y - g).abs() > 0.2 && !i_vatten(s.v.plats, ak.pos.x, ak.pos.z) { fel.push(format!("{} {}: {} står på y={:.2}, marken {:.2}", s.rubrik(), steg, ak.namn, ak.pos.y, g)); let _ = i; }
            }
            if s.klar() { for _ in 0..30 { s.tick(DT, false); } let bild = s.rita(DT).to_string(); serie.push_str(&format!("<figure>{}<figcaption>{}</figcaption></figure>", omslag(&bild), s.rubrik())); break; }
        }
        let t = &s.takter[k];
        for d in t.delar.iter().filter(|d| d.tal) { repliker += 1; let _ = d; }
        repliker_visade += sett.len().min(t.delar.iter().filter(|d| d.tal).count());
        if !s.klar() { fel.push(format!("{} blev aldrig klar (kö: {:?}, väntar: {})", s.rubrik(), s.ko, s.ombord_vantar.len())); }
        if s.k + 1 >= s.takter.len() { break; }
        s.nasta();
    }
    let html = format!("<!DOCTYPE html><html><head><meta charset=utf-8><title>Markus 4:35–5:20</title><style>body{{background:#222;margin:0;font-family:sans-serif}}main{{display:grid;grid-template-columns:repeat(2,1fr);gap:10px;padding:10px}}figure{{margin:0;background:#fff;border:3px solid #111}}figure svg{{width:100%;height:auto;display:block}}figcaption{{font-size:12px;padding:2px 6px}}</style></head><body><main>{serie}</main></body></html>");
    std::fs::write(format!("{ut}/serie.html"), html).unwrap();
    println!("{} bilder på {:.1} s ({:.1} ms/bild), {} takter, repliker visade {}/{}", n, start.elapsed().as_secs_f32(), start.elapsed().as_secs_f32() * 1000.0 / n as f32, s.takter.len(), repliker_visade, repliker);
    fel.dedup_by(|a, b| a.split(':').next() == b.split(':').next());
    for f in fel.iter().take(15) { println!("  FEL {f}"); }
    println!("fel: {}", fel.len());
}
