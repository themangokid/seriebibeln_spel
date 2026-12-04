//! Följer folket på stranden (felsökning av marken).
fn main() {
    let mut s = spel::Spel::ny(1280.0, 720.0);
    for i in 0..60 * 120 {
        s.tick(spel::DT, true);
        if s.klar() { s.nasta(); }
        if i % 600 == 0 { let a = &s.v.aktorer[s.r.folket[0]]; println!("t={:.0} {} pos=({:.1},{:.2},{:.1}) mark={} synlig={} mal={:?}", s.v.tid, s.rubrik(), a.pos.x, a.pos.y, a.pos.z, a.mark, a.synlig, a.mal); }
    }
}
