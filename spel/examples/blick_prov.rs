//! Prov: ser alla på rätt person? (src/blick.rs) Böckerna spelas utan bild; en sekund in i varje replik: ser den som talar på den hen talar
//! till, ser den tilltalade tillbaka, och ser de andra på den som talar eller på det som händer? Evangelierna är inte med.
//!   blick_prov [BOK …]    MED=1 skriver ut var det är fel
use spel::{blick::Blick, varld::Slag, Spel};
fn main() {
    let bara: Vec<String> = std::env::args().skip(1).collect(); let med = std::env::var("MED").is_ok();
    let bocker: Vec<&str> = if bara.is_empty() { vec!["GEN", "EXO", "RUT", "1SA", "1KI", "EST", "DAN", "JON", "ACT"] } else { bara.iter().map(|s| s.as_str()).collect() };
    let (mut tot, mut fram) = ([0u32; 6], [0u32; 3]);
    for b in &bocker { if spel::regi::evangelium(b) { continue; }
        let mut s = Spel::ur_bok(1280.0, 720.0, b, (0, 0), (u32::MAX, u32::MAX)).unwrap(); s.spelar = true; s.lasfart = 3.0; let mut n = [0u32; 6]; let mut provad = (usize::MAX, usize::MAX); let mut stod = 0.0f32; let mut forra = usize::MAX;
        loop {
            s.tick(1.0 / 30.0, true); if s.k != forra { forra = s.k; stod = 0.0; } stod += 1.0 / 30.0;
            if stod > 60.0 { if s.k + 1 >= s.takter.len() { break; } s.nasta(); continue; }
            if let Some(bub) = s.bubblor.last() { if s.seg_t > 0.9 && provad != (s.k, s.seg) && s.byte.is_none() { provad = (s.k, s.seg);
                let ser = |a: usize, j: usize| { let (x, y) = (&s.v.aktorer[a], &s.v.aktorer[j]); let dx = y.pos.x - x.pos.x; x.blick_ny == Some(Blick::Person(j)) && (dx.abs() < 0.2 || x.vand == dx.signum() || x.sida > 0) };
                if let (Some(t), Some(l)) = (bub.vem, s.tilltal.0) { let still = |a: usize| s.v.aktorer[a].vel.plan().len() < 0.15 && s.v.aktorer[a].ombord.is_none(); if still(t) && still(l) { n[0] += 1; if ser(t, l) { n[1] += 1; } n[2] += 1; if ser(l, t) { n[3] += 1; }
                    if med && !(ser(t, l) && ser(l, t)) { let k = &s.takter[s.k]; let f = |a: usize, j: usize| { let (x, y) = (&s.v.aktorer[a], &s.v.aktorer[j]); format!("{}#{a} {} ser {:?} dx {:.1} dz {:.1} vänd {} sida {} sedan {:.1} {:?} {:?}", x.namn, if ser(a, j) { "ok" } else { "FEL" }, x.blick_ny, y.pos.x - x.pos.x, y.pos.z - x.pos.z, x.vand, x.sida, x.blick_t, x.mal, x.klipp) }; println!("  {b} {}:{} {} | {}", k.kap, k.vers, f(t, l), f(l, t)); } } }
                for a in s.v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person) { n[4] += 1; if a.blick_ny.is_some() { n[5] += 1; } fram[(a.sida as usize).min(2)] += 1; } } }
            if s.k + 1 >= s.takter.len() && s.klar() { break; } }
        println!("{b}: talaren ser på den hen talar till {}/{}, den tilltalade ser tillbaka {}/{}, figurer med något att se på {} %", n[1], n[0], n[3], n[2], 100 * n[5] / n[4].max(1)); for i in 0..6 { tot[i] += n[i]; } }
    println!("blickarna: talaren {:.1} %, den tilltalade {:.1} %, har något att se på {:.1} % (profil {}, framifrån {}, bakifrån {})", 100.0 * tot[1] as f32 / tot[0].max(1) as f32, 100.0 * tot[3] as f32 / tot[2].max(1) as f32, 100.0 * tot[5] as f32 / tot[4].max(1) as f32, fram[0], fram[1], fram[2]);
}
