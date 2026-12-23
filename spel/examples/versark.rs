//! En bild av varje vers i en bok som är läst för hand: versark BOK MAPP → MAPP/KKK-VVV.svg + defs.txt, och en rad per vers med det som är fel
use spel::Spel;
fn main() { let a: Vec<String> = std::env::args().collect(); let (bok, mapp) = (&a[1], &a[2]); std::fs::create_dir_all(mapp).unwrap(); std::fs::write(format!("{mapp}/defs.txt"), Spel::defs()).unwrap();
    let mut s = Spel::ur_bok(1280.0, 720.0, bok, (0, 0), (u32::MAX, u32::MAX)).unwrap(); s.spelar = true; let mut klar = usize::MAX; let mut t = 0.0f32; let mut k0 = usize::MAX; let mut fel = 0;
    loop { s.tick(1.0 / 30.0, false); s.bara_bubblor(1.0 / 30.0); if s.k != k0 { k0 = s.k; t = 0.0; } t += 1.0 / 30.0;
        let (kap, vers) = (s.takter[s.k].kap, s.takter[s.k].vers);
        if klar != s.k && s.byte.is_none() && s.seg + 1 >= s.takter[s.k].delar.len() && s.synliga_tecken() * 10 >= s.takter[s.k].delar.iter().map(|d| d.text.chars().count()).sum::<usize>() * 8 && t > 2.0 { klar = s.k;
            let b = s.placerade(); let hu = s.huvuden(); let (mut tb, mut ute, mut dr) = (0, 0, 0); let r = s.v.referens;
            for x in &b { let (bw, bh, _, _) = spel::bild::bubbla_matt(&x.text, 1280.0, 720.0); for h in &hu { if h.0 > x.lage.0 && h.0 < x.lage.0 + bw && h.1 > x.lage.1 && h.1 < x.lage.1 + bh { tb += 1; } } if let Some(h) = x.huvud { if h.0 < 20.0 || h.0 > 1260.0 || h.1 < 20.0 || h.1 > 700.0 { ute += 1; } if r.oppen > 0.5 { let q = spel::referens::yta(1280.0, 720.0, h.0); if x.lage.0 < q.0 + q.2 - 40.0 && x.lage.0 + bw > q.0 + 40.0 && x.lage.1 + bh > q.1 && x.lage.1 < q.1 + q.3 { dr += 1; } } } }
            let mut dold = 0; if r.oppen > 0.5 { if let Some(h) = b.first().and_then(|x| x.huvud) { let q = spel::referens::yta(1280.0, 720.0, h.0); for i in &hu { if i.0 > q.0 + 30.0 && i.0 < q.0 + q.2 - 30.0 && i.1 > q.1 && i.1 < q.1 + q.3 - 20.0 { dold += 1; } } } }
            let vill = r.vill.is_some() && r.oppen < 0.99; let talar = b.is_empty();
            for (n, x) in [("bubbla över ansikte", tb), ("talaren utanför", ute), ("bubbla över drömmen", dr), ("drömmen döljer någon", dold), ("drömmen inte öppen", vill as i32), ("ingen talar", talar as i32)] { if x > 0 { println!("{kap}:{vers} {n} ×{x}"); fel += 1; } }
            std::fs::write(format!("{mapp}/{kap:03}-{vers:03}.svg"), s.rita_platt(1.0 / 30.0)).unwrap(); }
        if s.k + 1 >= s.takter.len() && s.klar() { break; } if t > 90.0 { println!("{kap}:{vers} fastnade"); s.nasta(); } }
    println!("{bok}: {fel} fel"); }
