//! Felsökning: en figur i stor skala i flera rörelser (för att se leder och lager på nära håll). Skriver /tmp/narbild.svg.
use spel::rigg::*;
fn main() {
    let u = spel::utseende::utseende_ur("man, skägg, grön tunika, barhuvad", "nar").unwrap();
    let a = Ansikte { mun: 7, blink: false, min: 0, sover: false };
    let mut s = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2400 800"><rect width="100%" height="100%" fill="#e8dcc0"/>"##);
    for (i, (k, t, f)) in [(Klipp::Sta, 0.0, 0.0), (Klipp::Ga, 0.0, 0.1), (Klipp::Ga, 0.0, 0.35), (Klipp::Ga, 0.0, 0.6), (Klipp::Tala, 0.4, 0.0), (Klipp::Peka, 0.0, 0.0), (Klipp::Befalla, 0.0, 0.0), (Klipp::Be, 0.0, 0.0)].iter().enumerate() {
        rita_person(&mut s, &u, &klipp(*k, *t, *f), 150.0 + i as f32 * 290.0, 760.0, 3.6, 1.0, &a, 0.0, 3.0);
    }
    s.push_str("</svg>");
    std::fs::write("/tmp/narbild.svg", s).unwrap();
}
