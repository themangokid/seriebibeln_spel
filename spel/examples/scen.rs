//! Felsökning: kör ett avsnitt (K:V-K:V) och sparar var N:e bild som /tmp/scen-NNN.svg med takt och plats.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let omr = a.get(1).cloned().unwrap_or("2:1-2:5".into());
    let var: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(300);
    let (fr, ti) = omr.split_once('-').unwrap();
    let kv = |x: &str| { let (k, v) = x.split_once(':').unwrap(); (k.parse().unwrap(), v.parse().unwrap()) };
    let mut s = spel::Spel::avsnitt(1280.0, 720.0, kv(fr), kv(ti));
    let defs = spel::Spel::defs();
    let mut n = 0;
    for t in &s.takter { println!("{}:{} {:?}", t.kap, t.vers, t.handlingar); }
    loop {
        s.tick(spel::DT, false);
        let b = s.rita(spel::DT).to_string();
        if n % var == 0 { std::fs::write(format!("/tmp/scen-{:03}.svg", n / var), format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 720"><defs>{defs}</defs>{b}</svg>"#)).unwrap(); println!("bild {} {} plats {:?}", n / var, s.rubrik(), s.v.plats); }
        n += 1;
        if s.klar() { if s.k + 1 >= s.takter.len() { break; } s.nasta(); }
        if n > 60 * 400 { break; }
    }
}
