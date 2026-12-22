//! Prov: varje dop i design/dop.rs spelas. Skriver hur många som döptes, om de var ute i vattnet när de sänktes, och om något hände med fel person.
use spel::{dop::seed::DOP, regi::H, Spel};
fn main() { let mut fel = 0; for d in DOP {
    let mut s = match Spel::ur_bok(1280.0, 720.0, d.bok, (0, 0), (u32::MAX, u32::MAX)) { Ok(s) => s, Err(e) => { println!("{e}"); fel += 1; continue } };
    let Some(k) = s.takter.iter().position(|t| (t.kap, t.vers) == (d.kap, d.vers)) else { println!("{} {}:{} saknas", d.bok, d.kap, d.vers); fel += 1; continue };
    let start = (0..=k).rev().find(|&j| matches!(s.takter[j].handlingar.first(), Some(H::Plats(_)))).unwrap_or(0); s.hoppa(start); s.spelar = true;
    let (mut klara, mut torr, mut namn, mut tid, mut nadd) = (0, 0, std::collections::BTreeSet::new(), 0.0f32, false); let mut nere = false; let mut kvar = std::collections::HashMap::<usize, f32>::new(); let (mut fast, mut skymd) = (0, 0.0f32);
    while tid < 260.0 { s.tick(1.0 / 30.0, false); tid += 1.0 / 30.0; if s.k == k { nadd = true; } if nadd && s.k > k + 4 || s.k < start { break; }
        if let Some(x) = &s.v.dop { if x.vatten && nadd { let nu = x.nu.map(|n| n.0); let mitt = s.v.aktorer[x.dopare].pos; let mut fram = false; for (i, a) in s.v.aktorer.iter().enumerate() { if i == x.dopare || Some(i) == nu || a.slag != spel::varld::Slag::Person { continue; } if a.vadar { let t = kvar.entry(i).or_insert(0.0); *t += 1.0 / 30.0; if *t > 8.0 && *t < 8.04 { fast += 1; } } else { kvar.remove(&i); if a.synlig && (a.pos.x - mitt.x).abs() < 0.9 { fram = true; } } } if fram { skymd += 1.0 / 30.0; } }
            if let Some((n, _, 2, t)) = x.nu { let a = &s.v.aktorer[n]; if !nere && t > 0.9 { nere = true; if nadd { klara += 1; namn.insert(a.namn.clone()); if x.vatten && (spel::dop::djup(a) < 1.3 || a.pos.y.abs() > 0.05 || (a.pos - s.v.aktorer[x.dopare].pos).plan().len() > 1.3) { torr += 1; } if d.vid_vatten_till > 0 && !x.vatten { torr += 1; } } } } else { nere = false; } } }
    let ok = klara > 0 && torr == 0 && fast == 0; if !ok { fel += 1; } println!("{} {} {}:{} {} döper {:?}: {klara} döpta, {torr} utan vatten, {fast} fast i vattnet, skymd {skymd:.0} av {tid:.0} s", if ok { "ok " } else { "FEL" }, d.bok, d.kap, d.vers, d.dopare, namn); }
    println!("dopen: {} i tabellen, {fel} fel", DOP.len()); if fel > 0 { std::process::exit(1); } }
