//! Förslag till design/hand/BOK.rs ur dagens regi: BOK. Skrivs till skärmen, läses och rättas för hand (sedan är boken låst). Ingen verstext.
use spel::{hand, regi::{gissade_roller, scenens_roller, H}};
fn rad(h: &H) -> Option<String> { Some(match h {
    H::Plats(_) => return None,
    H::Hjord => "hjord".into(), H::Ande => "ande".into(), H::KlivI(a) => format!("i_båten {a:?}"), H::KlivUr(a) => format!("ur_båten {a:?}"), H::Fard(x) => format!("fard {x}"), H::Storm(x) => format!("storm {x}"),
    H::Over(a, None) => format!("fri {a:?}"), H::Over(a, Some(k)) => format!("{} {a:?}", format!("{k:?}").to_lowercase()), H::Sova(a, x) => format!("{} {a:?}", if *x { "sover" } else { "vaken" }), H::Min(a, m) => format!("{} {a:?}", match m { 1 => "arg", -1 => "rädd", _ => "lugn" }),
    H::GaTill(a, b, d, spring) => format!("{} {a:?}>{b:?}", if *spring { "springer" } else if *d < 1.3 { "nära" } else if *d < 2.2 { "går" } else { "långt" }), H::Kom(a) => format!("går {a:?}>Jesus"),
    H::Vand(a, b) => format!("mot {a:?}>{b:?}"), H::Fly(a) => format!("flyr {a:?}"), H::Kla(a) => format!("klä {a:?}"), H::Bryt(a) => format!("bryt {a:?}"), H::Visa(a) => format!("syns {a:?}"), H::GaBort(a) => format!("bort {a:?}"), H::Upptas(a) => format!("upp {a:?}"), H::Anlander(a) => format!("kommer {a:?}"),
    H::Undan(s) => format!("undan {s}"), H::Avmarke(..) | H::Hojd(..) | H::Faller(_) | H::Himmelsljus(_) | H::Vind(_) | H::Stenar(..) | H::Skepp(_) | H::Simmar(_) | H::Duk(_) | H::Boja(_) => String::new(), H::Marke(a, m) => format!("{} {a:?}", if *m == 1 { "törnekrona" } else { "sidan" }), H::BarKors(a, _) => format!("bär_korset {a:?}"), H::Barn(a) => format!("barn {a:?}"), H::Uppe(a) => format!("uppe {a:?}"), H::Lagg(s, x, z) => format!("lägg {s} {x},{z}"),
    H::Dop(a, b, _) => format!("dop {a:?}>{b:?}"), H::Duva(a) => format!("duva {a:?}"), H::Stall(a, x, z) => format!("ställ {a:?} {x},{z}"), H::Lop(a, x, z) => format!("löper {a:?} {x},{z}"), H::PaVattnet(a) => format!("på_vattnet {a:?}"), H::Goms(a) => format!("göms {a:?}"), H::Ljus(_) => return None, H::Vanta(a) => format!("vänta {a:?}"), H::Paus(x) => format!("paus {x}"), H::Firas(a) => format!("firas {a:?}"), H::Famn(a, b) => format!("{} {a:?}", if *b { "famn" } else { "ur_famn" }), H::Stjarna(b) => format!("stjärna {}", *b as u8), H::Skaka(x) => format!("skaka {x}"), H::UtPaVattnet(a) => format!("ut_på_vattnet {a:?}"), H::Sjunk(a, b) => format!("{} {a:?}", if *b { "sjunker" } else { "tas_upp" }) }) }
fn main() { let b = std::env::args().nth(1).expect("BOK"); if hand::bok(&b).is_some() { eprintln!("{b} är redan läst och låst"); std::process::exit(1); }
    let t = spel::las::takter(&b, (0, 0), (u32::MAX, u32::MAX)).unwrap(); println!("// FÖRSLAG ur regin, inte läst än. Formatet: src/hand.rs. Ingen verstext.\nuse crate::hand::{{s, Scen}};\npub const SCENER: &[Scen] = &[");
    let mut forsta = true;
    for (k, x) in t.iter().enumerate() {
        if let Some(H::Plats(p)) = x.handlingar.first() { let g = gissade_roller(&t, k); let med = scenens_roller(&t, k).iter().map(|r| format!("{}{r:?}", if g.contains(r) { "~" } else { "" })).collect::<Vec<_>>().join(", ");
            let tid = match x.kvall { Some(v) if v >= 0.9 => "natt", Some(v) if v > 0.1 => "morgon", _ => "dag" }; if !forsta { println!("]),"); } forsta = false; print!("s({},{}, \"{}\", \"{tid}\", \"{med}\", &[", x.kap, x.vers, spel::plats::namn(*p)); }
        let mut r: Vec<String> = x.handlingar.iter().filter_map(rad).collect(); r.dedup(); if !x.saker.is_empty() { r.push(format!("sak {}", x.saker.iter().map(|s| format!("{}*{}", s.0, s.1)).collect::<Vec<_>>().join(","))); }
        if !r.is_empty() { print!("({},{},\"{}\"),", x.kap, x.vers, r.join("; ")); } }
    println!("]),\n];"); }
