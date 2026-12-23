//! Alla skriftrullar (src/referens.rs) ur en bok: referens_ark BOK MAPP → en bild (SVG) per ställe, 6 s in i scenen
use spel::{referens::{self, Lage}, regi::H, Spel};
fn main() { let a: Vec<String> = std::env::args().collect(); std::fs::create_dir_all(&a[2]).unwrap(); let s = Spel::ur_bok(1280.0, 720.0, &a[1], (0, 0), (u32::MAX, u32::MAX)).unwrap(); let mut sedda = vec![];
    std::fs::write(format!("{}/defs.txt", a[2]), Spel::defs()).unwrap();
    for (k, t) in s.takter.iter().enumerate() { for h in &t.handlingar { let H::Referens(st) = h else { continue }; if sedda.contains(st) { continue; } sedda.push(*st);
        let l = Lage { nu: Some(*st), vill: Some(*st), oppen: 1.0, t: 6.0, vem: Some(0) }; let t0 = std::time::Instant::now(); referens::spela(&Lage::default(), &s.takter, k, 0.0); let gor = t0.elapsed().as_secs_f64() * 1000.0;
        for _ in 0..std::env::var("STEG").ok().and_then(|s| s.parse().ok()).unwrap_or(720) { referens::spela(&l, &s.takter, k, 1.0 / 120.0); }
        let mut u = format!(r##"<style>{}</style><rect width="1280" height="720" fill="#b99f78"/>"##, spel::bild::toner_dag()); /* utan ljusets färger blir molnen svarta på arket */ referens::rita(&mut u, &l, (300.0, 330.0, 26.0), 1280.0, 720.0, 6.0); println!("{}:{} → {} · görs i ordning på {gor:.1} ms · {} kB", t.kap, t.vers, st.rubrik(), u.len() / 1024);
        std::fs::write(format!("{}/{:03}-{:03}_{}_{}-{}.svg", a[2], t.kap, t.vers, st.bok(), st.kap, st.vers), u).unwrap(); } } }
