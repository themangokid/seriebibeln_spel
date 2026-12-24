//! Prov: böckerna som är lästa för hand (design/hand). Varje rad ska gå att läsa, varje vers höra till en scen, alla som gör något vara med,
//! den som talar vara i bild när hen talar, Gud aldrig synas och Jesus inte finnas i GT, och texten vara densamma. Ingen verstext skrivs ut.
//!   hand_prov [BOK]
use spel::{hand, regi::{rost, Roll, RollSlag, Takt}, Spel};
fn las(b: &str) -> Vec<Takt> { spel::las::takter(b, (0, 0), (u32::MAX, u32::MAX)).unwrap() }
fn main() {
    let bara = std::env::args().nth(1); let mut fel: Vec<String> = vec![]; let (mut scener, mut verser, mut byten) = (0, 0, 0);
    for (b, sc) in hand::seed::BOCKER {
        if bara.as_ref().map_or(false, |x| x != b) { continue; }
        let gt = !spel::gen::gt_i_nt::NT.contains(b); scener += sc.len(); let mut f = |s: String| fel.push(format!("{b} {s}"));
        let takter = las(b); std::env::set_var("UTAN_HAND", "1"); let utan = las(b); std::env::remove_var("UTAN_HAND");
        verser += takter.len(); if takter.len() != utan.len() { f("antalet verser skiljer".into()); }
        for (x, y) in takter.iter().zip(&utan) {
            let t = |k: &Takt| k.delar.iter().map(|d| d.text.as_str()).collect::<String>();
            if t(x) != t(y) { f(format!("{}:{} texten är inte densamma", x.kap, x.vers)); }
            if x.delar.iter().map(|d| (d.tal, &d.vem)).ne(y.delar.iter().map(|d| (d.tal, &d.vem))) { byten += 1; }
            if x.hand.is_none() && !hand::seed::DELVIS.contains(b) { f(format!("{}:{} hör inte till någon scen", x.kap, x.vers)); }
        }
        let finns = |v: (u32, u32)| takter.iter().any(|t| (t.kap, t.vers) == v);
        for (i, s) in sc.iter().enumerate() {
            let namn = format!("{}:{}", s.fran.0, s.fran.1);
            if i > 0 && sc[i - 1].fran >= s.fran { f(format!("{namn} scenerna står inte i ordning")); }
            if !spel::plats::PLATSER.iter().any(|p| p.namn == s.plats) { f(format!("{namn} okänd plats {}", s.plats)); }
            if hand::ljus(s.tid).is_none() { f(format!("{namn} okänd tid {}", s.tid)); }
            if !finns(s.fran) { f(format!("{namn} finns inte")); }
            if s.med.is_empty() && hand::seed::DELVIS.contains(b) { continue; } let med: Vec<Roll> = match hand::med(s) { Ok(m) => m.iter().map(|x| x.0).collect(), Err(e) => { f(format!("{namn} {e}")); continue } };
            if med.iter().any(|r| r.namn() == "Gud") { f(format!("{namn} Gud i bild")); }
            if gt && med.contains(&Roll::Jesus) { f(format!("{namn} Jesus i GT")); }
            let slut = sc.get(i + 1).map_or((u32::MAX, 0), |n| n.fran);
            for (k, v, rad) in s.verser {
                if (*k, *v) < s.fran || (*k, *v) >= slut || !finns((*k, *v)) { f(format!("{k}:{v} ligger utanför scenen {namn}")); }
                match hand::tolka(rad) {
                    Err(e) => f(format!("{k}:{v} {e}")),
                    Ok(x) => {
                        let saknas = std::cell::RefCell::new(vec![]);
                        for h in &x.h { h.clone().byt_roller(&|r| { if !med.contains(&r) { saknas.borrow_mut().push(r); } r }); }
                        for r in saknas.into_inner() { f(format!("{k}:{v} {} gör något men är inte med", r.namn())); }
                        for (n, _) in &x.saker { if !spel::gen::textsaker::TEXTSAKER.iter().any(|t| t.1.contains(&n.as_str())) { f(format!("{k}:{v} okänd sak {n}")); } }
                    }
                }
            }
        }
        // spelat på riktigt: den som talar syns när orden kommer, och ingen vers fastnar
        let mut s = Spel::ur_bok(1280.0, 720.0, b, (0, 0), (u32::MAX, u32::MAX)).unwrap(); s.spelar = true;
        let mut sedd = std::collections::HashSet::new(); let mut lang = (0usize, 0.0f32); let mut uppe = std::collections::HashSet::new();
        loop {
            s.tick(1.0 / 30.0, true);
            if s.k != lang.0 { lang = (s.k, 0.0); }
            lang.1 += 1.0 / 30.0;
            let (kap, vers) = (s.takter[s.k].kap, s.takter[s.k].vers);
            if lang.1 > 90.0 { f(format!("{kap}:{vers} fastnar")); if s.k + 1 >= s.takter.len() { break; } s.nasta(); continue; }
            // fötterna på marken: ingen står ovanpå någon annan (Joh 21:12)
            for a in s.v.aktorer.iter().filter(|_| s.v.hand) { if a.synlig && a.slag == spel::varld::Slag::Person && a.ombord.is_none() && !a.svavar && a.firas <= 0.0 && a.stiger <= 0.0 && a.under_mal <= 0.0 && a.pos.y > 0.5 && a.pos.x.abs() < 30.0 && s.byte.is_none() && !matches!(s.v.plats, spel::varld::Plats::Gerasa) && uppe.insert((kap, vers, a.namn.clone())) { f(format!("{kap}:{vers} {} står {:.1} m över marken", a.namn, a.pos.y)); } }
            let (k, seg) = (s.k, s.seg);
            if let Some(d) = s.takter[k].delar.get(seg).filter(|d| d.tal).cloned() { if !(hand::seed::DELVIS.contains(b) && s.takter[k].hand.is_none()) && s.byte.is_none() && sedd.insert((k, seg)) {
                let r = rost(&d.vem);
                if !matches!(r.info().slag, RollSlag::Rost | RollSlag::Sak) && r.namn() != "Gud" && d.vem != "ormen" && d.vem != "Åsnan" /* visas som sak (lägg orm), inte som en person */ && !spel::regi::bara_rost(&d.vem, kap, vers) && s.rost_aktor(&d.vem).is_none() { f(format!("{kap}:{vers} {} talar men syns inte", d.vem)); }
            } }
            if s.klar() { if s.k + 1 >= s.takter.len() { break; } s.nasta(); }
        }
    }
    for x in fel.iter().take(60) { println!("  {x}"); }
    println!("läst för hand: {scener} scener, {verser} verser, {byten} verser med rättad talare, {} fel", fel.len());
    if !fel.is_empty() { std::process::exit(1); }
}
