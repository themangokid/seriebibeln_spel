//! Prov: var hackar det? Boken spelas som i sidan (144 bilder/s, WebGL-vägen) och tiden för varje bildrutas arbete mäts: spelet + bilden +
//! formerna till grafikkortet. Skriver medianen, hur många bildrutor som är tyngre än GRANS ms, och de värsta med vers och tid i scenen.
//!   hack_prov BOK [FRÅN K:V] [SEKUNDER]     GRANS=6.9
use spel::Spel;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let bok = a.get(0).cloned().unwrap_or("GEN".into()); let fran = a.get(1).and_then(|v| { let (k, v) = v.split_once(':')?; Some((k.parse().ok()?, v.parse().ok()?)) }).unwrap_or((0u32, 0u32));
    let sek: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(60.0); let grans: f64 = std::env::var("GRANS").ok().and_then(|s| s.parse().ok()).unwrap_or(6.9);
    spel::init(1280.0, 720.0); let mut s = Spel::ur_bok(1280.0, 720.0, &bok, fran, (u32::MAX, u32::MAX)).unwrap(); spel::bild::gl_lage(1); spel::referens::ladda_alla(&s.takter); s.spelar = true; s.lasfart = 3.0; spel::satt_spel(s); spel::bild::gl_lage(1); let g = spel::webgl::global();
    let mut alla: Vec<(f64, f64, f64, u32, u32, f32, f32)> = vec![]; let mut t = 0.0f32; let mut plats = usize::MAX; let mut start = 0.0;
    let lika = std::env::var("LIKA").is_ok(); // LIKA=1: kontrollsumma av det som ritas i grafikkortet, för att jämföra två versioner
    let mut del = (0.0, 0.0, 0.0); let mut lag = [0.0f64; 16];
    while t < sek { let t0 = std::time::Instant::now(); let (tt, tx) = spel::tick_delat(1000.0 / 144.0, 0); let ts = t0.elapsed().as_secs_f64() * 1000.0; let t1 = std::time::Instant::now(); g.bygg(&spel::text_rs()); let tg = t1.elapsed().as_secs_f64() * 1000.0;
        if lika && alla.len() % 60 == 0 { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); g.som_svg(1280.0, 720.0).hash(&mut h); eprintln!("LIKA {} {:x}", alla.len(), h.finish()); } del.0 += tt; del.1 += tx; del.2 += tg; for (i, x) in spel::bild::tider().iter().enumerate() { if i < 16 { lag[i] += *x as f64; } } let s = spel::spel_rs(); let st = (0..=s.k).rev().find(|&j| matches!(s.takter[j].handlingar.first(), Some(spel::regi::H::Plats(_)))).unwrap_or(0); if st != plats { plats = st; start = t; }
        alla.push((ts + tg, ts, tg, s.takter[s.k].kap as u32, s.takter[s.k].vers as u32, t - start, t)); t += 1.0 / 144.0; if s.k + 1 >= s.takter.len() && s.klar() { break; } }
    alla.drain(..30.min(alla.len())); let mut m: Vec<f64> = alla.iter().map(|x| x.0).collect(); m.sort_by(|a, b| a.total_cmp(b)); let p = |q: f64| m[((m.len() - 1) as f64 * q) as usize];
    println!("{bok}: {} bildrutor, median {:.2} ms, 99 % {:.2}, 99,9 % {:.2}, värst {:.2}; tyngre än {grans}: {}", m.len(), p(0.5), p(0.99), p(0.999), p(1.0), m.iter().filter(|x| **x > grans).count());
    let w = g.arbete(3.0); println!("  grafikkortet i sista bildrutan: {} trianglar ({} under en skärmpunkt), varje bildpunkt målas {:.1} gånger, tyngsta delarna {:?}", w.0, w.1, w.2, w.3);
    let n = m.len() as f64; println!("  medel: tick {:.2} ms, bild {:.2} ms, former {:.2} ms; lagren {:?}", del.0 / n, del.1 / n, del.2 / n, lag.iter().map(|x| (x / n * 100.0).round() / 100.0).collect::<Vec<_>>());
    let mut v = alla.clone(); v.sort_by(|a, b| b.0.total_cmp(&a.0)); for x in v.iter().take(12) { println!("  {:.1} ms (spelet {:.1}, former {:.1}) {}:{} {:.2} s in i scenen", x.0, x.1, x.2, x.3, x.4, x.5); }
}
