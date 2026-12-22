//! Probe: hur mycket kameran rör sig i filmläget (2026-12-16: "kameran hoppar lite mycket … håll den still när det är
//! film"). Spelar några avsnitt ur olika böcker utan spelare och mäter per minut film: hur stor del av tiden kameran rör
//! sig, hur långt den åker och hur många klipp (hopp över 1 m på en bild) den gör.
//!   cargo run --profile snabb --example kamera_prov   → sista raden = summan
fn main() {
    let fall = [("MRK", (1, 1), (1, 45)), ("GEN", (12, 1), (12, 20)), ("ACT", (9, 1), (9, 31)), ("1SA", (17, 1), (17, 54)), ("JHN", (4, 1), (4, 42))];
    let (mut sek, mut rorlig, mut vag, mut klipp, mut scenbyten) = (0.0f32, 0.0f32, 0.0f32, 0usize, 0usize);
    for (b, f, t) in fall {
        let Ok(mut s) = spel::Spel::ur_bok(1280.0, 720.0, b, f, t) else { continue };
        let mut forra = s.kam.pos;
        let mut n = 0;
        let mut forra_k = s.k;
        let mut i_takten = 0usize;
        // högst 8 minuter film per avsnitt
        while n < 60 * 60 * 8 {
            s.tick(spel::DT, false);
            let p = s.kam.pos;
            let d = ((p.x - forra.x).powi(2) + (p.y - forra.y).powi(2) + (p.z - forra.z).powi(2)).sqrt();
            if d > 0.001 { rorlig += spel::DT; vag += d; }
            // ett klipp i samma bild som en ny scen börjar är ett scenbyte, inget hopp
            if s.k != forra_k { i_takten = 0; } else { i_takten += 1; }
            let ny_scen = i_takten < 30 && matches!(s.takter[s.k].handlingar.first(), Some(spel::regi::H::Plats(_)));
            if d > 1.0 { if ny_scen { scenbyten += 1; } else { klipp += 1; if std::env::var("SPAR").is_ok() { println!("  hopp {b} {}:{} {:.1} m (takt {} → {}) från ({:.1},{:.1},{:.1}) till ({:.1},{:.1},{:.1}) mål ({:.1},{:.1},{:.1}) plats {:?}", s.takter[s.k].kap, s.takter[s.k].vers, d, forra_k, s.k, forra.x, forra.y, forra.z, p.x, p.y, p.z, s.kam_mal.x, s.kam_mal.y, s.kam_mal.z, s.v.plats); } } }
            forra_k = s.k;
            forra = p;
            sek += spel::DT;
            n += 1;
            if s.klar() { if s.k + 1 >= s.takter.len() { break; } s.nasta(); }
        }
    }
    let min = sek / 60.0;
    println!("kameran: {:.0} min film – rör sig {:.0} % av tiden, åker {:.0} m per minut, {:.1} hopp per minut (utom {:.1} scenbyten)", min, rorlig / sek * 100.0, vag / min, klipp as f32 / min, scenbyten as f32 / min);
}
