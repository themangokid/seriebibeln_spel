//! Prov: uppläsningen styr texten (src/lib.rs, folj_ljudet). En låtsasklocka läser Lukas 1–3: rätt vers i bild, orden aldrig före sin tid
//! plus ett ord, hela versen framme när rösten är klar, och efteråt går spelet vidare som vanligt.
use spel::Spel;
fn main() {
    let mut s = Spel::ur_bok(1280.0, 720.0, "LUK", (0, 0), (4, 3)).unwrap(); s.spelar = true; let mut sedda = std::collections::HashSet::new();
    let verser: Vec<(u32, u32, usize)> = s.takter.iter().filter(|t| t.kap <= 3).map(|t| (t.kap, t.vers, t.delar.iter().map(|d| d.text.chars().count()).sum())).collect(); let dubbla = verser.iter().filter(|v| !sedda.insert((v.0, v.1))).count();
    let (mut fel, mut ofull, mut bakat, mut n, mut efter) = (0, 0, 0, 0, 0.0f32);
    for (kap, vers, tecken) in &verser { let sek = *tecken as f32 / 15.0 + 1.0; let mut t = 0.0; let mut forra = 0usize;
        while t < sek { s.folj_ljudet(Some((*kap, *vers, t / sek))); s.tick(1.0 / 60.0, false); t += 1.0 / 60.0; n += 1; if (s.takter[s.k].kap, s.takter[s.k].vers) != (*kap, *vers) { fel += 1; }
            let v = s.synliga_tecken(); if v < forra { bakat += 1; } forra = v; if s.byte.is_some() { efter += 1.0 / 60.0; } }
        for _ in 0..60 { s.folj_ljudet(Some((*kap, *vers, 1.0))); s.tick(1.0 / 60.0, false); } if s.synliga_tecken() < *tecken { ofull += 1; if ofull < 5 { println!("  {kap}:{vers} syns {} av {tecken}", s.synliga_tecken()); } } }
    println!("{} verser ({dubbla} dubbla), {n} bildrutor: fel vers {fel}, text som gick baklänges {bakat}, verser där inte allt kom fram {ofull}, svart vid scenbyten {efter:.1} s", verser.len());
    // hopp framåt och bakåt mitt i uppläsningen (nästa vers, kapitelval)
    for (k, v) in [(1, 26), (3, 15), (2, 7), (1, 1), (3, 38)] { let t = std::time::Instant::now(); s.folj_ljudet(Some((k, v, 0.5))); s.tick(1.0 / 60.0, false); println!("hopp till {k}:{v}: rätt vers {} ({:.0} ms)", (s.takter[s.k].kap, s.takter[s.k].vers) == (k, v), t.elapsed().as_secs_f32() * 1000.0); }
    s.folj_ljudet(None); let k = s.k; for _ in 0..3600 { s.tick(1.0 / 60.0, false); } println!("efter uppläsningen: takt {k} → {} på en minut", s.k);
}
