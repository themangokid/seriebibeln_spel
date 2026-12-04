//! Internt verktyg: en sak per underkommando, delar byggcache med spelet (startar på millisekunder när inget ändrats).
//!   verk scen K:V-K:V [VAR]     rendera var VAR:e bild av ett avsnitt till /tmp/scen-NNN.svg (+ plats per bild)
//!   verk led                    närbild av en figur i alla rörelser → /tmp/led.svg, och lagerkontroll
//!   verk takt K:V-K:V [REF]     regissörens handlingar per vers; med REF: diff mot en sparad referens (fel → exit 1)
//!   verk spara K:V-K:V [NAMN]   var aktörerna står vid varje takts början (för den som sjunker eller driver iväg)
use spel::rigg::*;

fn omrade(s: &str) -> ((u32, u32), (u32, u32)) {
    let (fr, ti) = s.split_once('-').expect("K:V-K:V");
    let kv = |x: &str| { let (k, v) = x.split_once(':').expect("K:V"); (k.parse().unwrap(), v.parse().unwrap()) };
    (kv(fr), kv(ti))
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.first().map(|s| s.as_str()) {
        Some("scen") => {
            let (f, t) = omrade(&a[1]);
            let var: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(300);
            let mut s = spel::Spel::avsnitt(1280.0, 720.0, f, t);
            let defs = spel::Spel::defs();
            let mut n = 0;
            loop {
                s.tick(spel::DT, false);
                let b = s.rita(spel::DT).to_string();
                if n % var == 0 { std::fs::write(format!("/tmp/scen-{:03}.svg", n / var), format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 720"><defs>{defs}</defs>{b}</svg>"#)).unwrap(); println!("{:03} {} {:?}", n / var, s.rubrik(), s.v.plats); }
                n += 1;
                if s.klar() { if s.k + 1 >= s.takter.len() { break; } s.nasta(); }
                if n > 60 * 600 { break; }
            }
        }
        Some("led") => {
            let u = spel::utseende::utseende_ur("man, skägg, grön tunika, brun mantel, barhuvad", "led").unwrap();
            let an = Ansikte { mun: 7, blink: false, min: 0, sover: false };
            let poser = [(Klipp::Sta, 0.0), (Klipp::Ga, 0.1), (Klipp::Ga, 0.6), (Klipp::Springa, 0.3), (Klipp::Tala, 0.0), (Klipp::Peka, 0.0), (Klipp::Befalla, 0.0),
                (Klipp::Sitta, 0.0), (Klipp::SittaMark, 0.0), (Klipp::Knaboja, 0.0), (Klipp::BeLyft, 0.0), (Klipp::Prostrera, 0.0), (Klipp::LiggaTillBords, 0.0), (Klipp::BaraAxel, 0.0)];
            let mut s = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2100 1700"><rect width="100%" height="100%" fill="#e8dcc0"/>"##);
            for (i, (k, f)) in poser.iter().enumerate() {
                let (x, y) = (150.0 + (i % 7) as f32 * 290.0, 800.0 + (i / 7) as f32 * 850.0);
                rita_person(&mut s, &u, &klipp(*k, 0.3, *f), x, y, 3.4, 1.0, &an, 0.0, 3.0);
                s.push_str(&format!(r#"<text x="{x}" y="{}" font-size="28" text-anchor="middle" font-family="sans-serif">{k:?}</text>"#, y + 40.0));
            }
            s.push_str("</svg>");
            std::fs::write("/tmp/led.svg", &s).unwrap();
            println!("/tmp/led.svg: {} poser, {} kB", poser.len(), s.len() / 1024);
        }
        Some("takt") => {
            let (f, t) = omrade(&a[1]);
            let s = spel::Spel::avsnitt(1280.0, 720.0, f, t);
            let ut: String = s.takter.iter().map(|t| format!("{}:{} {:?}\n", t.kap, t.vers, t.handlingar)).collect();
            match a.get(2) {
                Some(r) => {
                    let ref_text = std::fs::read_to_string(r).unwrap_or_default();
                    let mut fel = 0;
                    for (x, y) in ref_text.lines().zip(ut.lines()) { if x != y { fel += 1; println!("- {x}\n+ {y}"); } }
                    if ref_text.lines().count() != ut.lines().count() { fel += 1; println!("olika antal takter"); }
                    println!("{} takter, {fel} skillnader mot {r}", s.takter.len());
                    if fel > 0 { std::process::exit(1); }
                }
                None => print!("{ut}"),
            }
        }
        Some("spara") => {
            let (f, t) = omrade(&a[1]);
            let mut s = spel::Spel::avsnitt(1280.0, 720.0, f, t);
            let namn = a.get(2).cloned();
            loop {
                println!("{} plats {:?}", s.rubrik(), s.v.plats);
                for ak in s.v.aktorer.iter().filter(|x| x.synlig && namn.as_ref().map(|n| &x.namn == n).unwrap_or(true)) { println!("   {} ({:.1},{:.2},{:.1}) {:?}", ak.namn, ak.pos.x, ak.pos.y, ak.pos.z, ak.mal); }
                let k = s.k; let mut n = 0;
                while s.k == k && n < 60 * 45 { s.tick(spel::DT, false); if s.klar() { s.nasta(); } n += 1; }
                if s.k == k { break; }
            }
        }
        _ => { eprintln!("verk scen|led|takt|spara – se början av src/bin/verk.rs"); std::process::exit(2); }
    }
}
