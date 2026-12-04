//! Felsökning: kör ett avsnitt och skriver var aktörerna står vid varje takts början (för att hitta den som sjunker).
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (fr, ti) = a[1].split_once('-').unwrap();
    let kv = |x: &str| { let (k, v) = x.split_once(':').unwrap(); (k.parse().unwrap(), v.parse().unwrap()) };
    let mut s = spel::Spel::avsnitt(1280.0, 720.0, kv(fr), kv(ti));
    let namn: Option<&str> = a.get(2).map(|x| x.as_str());
    loop {
        println!("{} plats {:?}", s.rubrik(), s.v.plats);
        for ak in s.v.aktorer.iter().filter(|x| x.synlig && namn.map(|n| x.namn == n).unwrap_or(true)) { println!("   {} ({:.1},{:.2},{:.1}) mål {:?}", ak.namn, ak.pos.x, ak.pos.y, ak.pos.z, ak.mal); }
        let k = s.k; let mut n = 0;
        while s.k == k && n < 60 * 45 { s.tick(spel::DT, false); if s.klar() { s.nasta(); } n += 1; }
        if s.k == k { break; }
    }
}
