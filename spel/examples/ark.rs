//! Granskningsark: en bok spelas utan paus och varje scen blir en liten bild, med det proven hittade i scenen under (dev/ark.rs gör arket).
//!   ark BOK MAPP → MAPP/NNN.svg och MAPP/lista.tsv (nr, från, till, plats, fel)
use spel::{varld::Slag, Spel};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (bok, mapp) = (a[0].clone(), a[1].clone()); std::fs::create_dir_all(&mapp).unwrap(); let (w, h) = (1280.0f32, 720.0f32);
    let mut s = Spel::ur_bok(w, h, &bok, (0, 0), (u32::MAX, u32::MAX)).unwrap(); s.spelar = true; s.lasfart = 3.0; let defs = Spel::defs(); let gen = !spel::regi::evangelium(&bok);
    let starter: Vec<usize> = (0..s.takter.len()).filter(|&j| matches!(s.takter[j].handlingar.first(), Some(spel::regi::H::Plats(_)))).collect(); let scen = |k: usize| starter.partition_point(|&j| j <= k).max(1) - 1;
    let (mut forsta, mut reserv) = (usize::MAX, None::<String>); let mut nu = usize::MAX; let mut t = 0.0f32; let mut bild: Option<String> = None; let mut fel: std::collections::BTreeMap<String, u32> = Default::default(); let mut lista = String::new(); let mut n = 0usize; let mut stod = (usize::MAX, 0.0f32); let mut provad = (usize::MAX, usize::MAX); let mut summa: std::collections::BTreeMap<String, u32> = Default::default();
    let spara = |i: usize, n: usize, bild: &Option<String>, fel: &std::collections::BTreeMap<String, u32>, s: &Spel, lista: &mut String| { let sl = starter.get(i + 1).map(|&j| j - 1).unwrap_or(s.takter.len() - 1); let (x, y) = (&s.takter[starter[i]], &s.takter[sl]);
        std::fs::write(format!("{mapp}/{n:03}.svg"), format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}"><defs>{}</defs>{}</svg>"#, "{DEFS}", bild.as_deref().unwrap_or(""))).unwrap();
        lista.push_str(&format!("{n:03}\t{}:{}\t{}:{}\t{}\n", x.kap, x.vers, y.kap, y.vers, fel.iter().map(|(k, v)| format!("{k} ×{v}")).collect::<Vec<_>>().join("; "))); };
    loop {
        let i = scen(s.k); if i != nu { if nu != usize::MAX { spara(nu, n, if bild.is_some() { &bild } else { &reserv }, &fel, &s, &mut lista); n += 1; } nu = i; t = 0.0; bild = None; reserv = None; fel.clear(); }
        s.tick(1.0 / 30.0, true); s.kamera(1.0 / 30.0); s.bara_bubblor(1.0 / 30.0); t += 1.0 / 30.0; if s.k != stod.0 { stod = (s.k, 0.0); } stod.1 += 1.0 / 30.0;
        if s.byte.is_some() { continue; }
        if bild.is_none() && (t > 6.0 && !s.bubblor.is_empty() || t > 14.0) { bild = Some(s.rita_platt(1.0 / 30.0)); }
        if t > 1.0 && forsta != i { forsta = i; reserv = Some(s.rita_platt(1.0 / 30.0)); }
        // en gång per replik: står den som talar i bild, och täcker bubblan eller textrutan ett ansikte?
        if s.seg_t > 1.0 && provad != (s.k, s.seg) { provad = (s.k, s.seg); let mut f = |x: &str| { *fel.entry(x.into()).or_default() += 1; *summa.entry(x.into()).or_default() += 1; };
            let b = s.placerade(); for x in &b { if let Some((hx, hy, _)) = x.huvud { if hx < 0.0 || hx > w || hy < 0.0 || hy > h { f("talaren utanför bild"); } } }
            let ruta = spel::bild::textruta_matt(s.ruta_text(), w, h); let (mut tb, mut tr) = (false, false);
            for (hx, hy, r) in s.huvuden() { let i_ruta = |q: (f32, f32, f32, f32)| hx + r * 0.6 > q.0 && hx - r * 0.6 < q.0 + q.2 && hy + r * 0.6 > q.1 && hy - r * 0.6 < q.1 + q.3; if hx > 0.0 && hx < w && hy > 0.0 && hy < h { for x in &b { let (bw, bh, _, _) = spel::bild::bubbla_matt(&x.text, w, h); if i_ruta((x.lage.0, x.lage.1, bw, bh)) { tb = true; } } if ruta.2 > 0.0 && i_ruta(ruta) { tr = true; } } }
            if tb { f("bubblan täcker ett ansikte"); } if tr { f("textrutan täcker ett ansikte"); }
            let folk = s.v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person).count(); if folk == 0 && s.bubblor.iter().any(|b| !b.himmel) { f("tal men ingen i bild"); } if gen && s.v.aktorer.iter().any(|a| a.synlig && a.namn == "Jesus") && !matches!(bok.as_str(), "ACT" | "REV") { f("Jesus i GT"); } }
        if s.k + 1 >= s.takter.len() && s.klar() { break; } if stod.1 > 60.0 { if s.k + 1 >= s.takter.len() { break; } s.nasta(); }
    }
    spara(nu, n, if bild.is_some() { &bild } else { &reserv }, &fel, &s, &mut lista); std::fs::write(format!("{mapp}/lista.tsv"), &lista).unwrap(); std::fs::write(format!("{mapp}/defs.txt"), &defs).unwrap();
    println!("{bok}: {} scener, {} med fel. {}", n + 1, lista.lines().filter(|l| !l.ends_with('\t')).count(), summa.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(" · "));
}
