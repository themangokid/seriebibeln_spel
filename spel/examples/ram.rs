//! Felsökning: kamera och folk vid en viss bild i första takten.
fn main() {
    let mut s = spel::Spel::ny(1280.0, 720.0);
    for i in 0..400 { s.tick(spel::DT, false); let _ = s.rita(spel::DT); if i == 387 {
        println!("kam {:?} mål {:?} fokus {:?} bubblor {}", s.kam.pos, s.kam_mal, s.i_fokus, s.bubblor.len());
        for (j, a) in s.v.aktorer.iter().enumerate() { if let Some((x, y, sk)) = s.kam.proj(a.pos) { println!("{j} {} pos=({:.1},{:.1},{:.1}) skärm=({:.0},{:.0}) skala={:.0} ombord={}", a.namn, a.pos.x, a.pos.y, a.pos.z, x, y, sk, a.ombord.is_some()); } }
    } }
}
