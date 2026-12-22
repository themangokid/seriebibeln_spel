//! Utseende ur en beskrivning i ord ("man, gammal, skägg, sand tunika, brun mantel, vit huvudduk") och ett frö.
//! Det som beskrivningen inte säger (hudton, hårfärg, frisyr, bälte) väljs av fröet, så samma person ser
//! likadan ut överallt och två okända personer ser olika ut. Beskrivningar utan kropp ("gudsljus", "röst",
//! "ande", "sak") ger inget utseende: Gud syns aldrig i bild.
use crate::rigg::{Frisyr, Huvud, Utseende};

/// Färgord → färg. Samma ord som i personer.rs ("rod" och "röd" är samma).
pub fn farg(ord: &str) -> Option<&'static str> {
    Some(match ord {
        "sand" => "#d9c79a", "brun" => "#8a6a44", "vit" => "#f3efe4", "blå" => "#3d63a8", "röd" | "rod" => "#a8443a",
        "lila" => "#6a4a8a", "grön" => "#5a7f4a", "orange" => "#c8813a", "turkos" => "#3a8a8a", "gul" => "#d8b040",
        "svart" => "#2e2a2a", "grå" => "#8a8a86", _ => return None,
    })
}
const HUD: [&str; 5] = ["#e0b48a", "#c99a72", "#b98a62", "#d4a47c", "#a87a58"];
const HAR: [&str; 4] = ["#24180f", "#3a2a1e", "#5a3a22", "#1e1812"];
const GRATT: &str = "#9a9a92";
const BALTE: [&str; 3] = ["#4a3424", "#6a4a2a", "#3a2a1e"];
const TUNIKA: [&str; 6] = ["#9a6a4a", "#7a8a5a", "#b89a6a", "#6a5a7a", "#a87a4a", "#5a6a7a"];

/// FNV-1a: ett stabilt tal ur en text (samma i wasm och på värden)
pub fn fro(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }

/// Har beskrivningen en kropp som får synas?
/// djur utan egen ritning (ormen i 1 Mos 3) får ingen kropp än – hellre ingen figur än en människa i dess ställe
pub fn har_kropp(besk: &str) -> bool { !matches!(besk.split(',').next().unwrap_or("").trim(), "gudsljus" | "röst" | "ande" | "sak" | "orm") }

/// figurens längd mot en vuxen
pub fn langd(u: &Utseende) -> f32 { if let Some(l) = crate::docka::langd(u) { return l; } if (0.01..0.1).contains(&u.alder) { 0.62 } else { 1.0 } }

pub fn utseende_ur(besk: &str, namn: &str) -> Option<Utseende> {
    if !har_kropp(besk) { return None; }
    let f = fro(namn);
    let valj = |n: usize, salt: u64| ((f ^ salt).wrapping_mul(0x9E3779B97F4A7C15) >> 33) as usize % n;
    let delar: Vec<&str> = besk.split(',').map(|d| d.trim()).collect();
    let har_ord = |w: &str| delar.iter().any(|d| *d == w);
    let kvinna = har_ord("kvinna") || har_ord("drottning");
    let gammal = har_ord("gammal");
    let mut u = Utseende {
        docka: Default::default(), storlek: 1.0,
        hud: HUD[valj(HUD.len(), 1)], har: if gammal { GRATT } else { HAR[valj(HAR.len(), 2)] },
        frisyr: if kvinna { Frisyr::Lang } else { [Frisyr::Kort, Frisyr::Lockig, Frisyr::Kort][valj(3, 3)] },
        skagg: false, tunika: TUNIKA[valj(TUNIKA.len(), 4)], mantel: None, balte: BALTE[valj(BALTE.len(), 5)],
        trasor: har_ord("trasor"), alder: if gammal { 0.8 } else { 0.3 }, huvud: Huvud::Bar, kvinna,
    };
    for d in &delar {
        let ord: Vec<&str> = d.split_whitespace().collect();
        match ord.as_slice() {
            ["skägg"] => u.skagg = true,
            // "ung": en pojke eller ung man (Isak i 1 Mos 22) – yngre ansikte
            ["ung"] => u.alder = 0.12,
            // ett barn: samma skelett, kortare (langd)
            ["barn"] => u.alder = 0.05,
            ["långt", "hår"] => u.frisyr = Frisyr::Lang,
            ["lockigt", "hår"] => u.frisyr = Frisyr::Lockig,
            ["vilt", "hår"] => u.frisyr = Frisyr::Vild,
            [c, "hår"] => u.har = match *c { "svart" => "#1e1812", "brunt" => "#5a3a22", "rött" => "#a8542a", "vitt" | "grått" => GRATT, _ => u.har },
            [c, "tunika"] => if let Some(x) = farg(c) { u.tunika = x },
            [c, "mantel"] => u.mantel = farg(c),
            [c, "huvudduk"] => u.huvud = Huvud::Duk(farg(c).unwrap_or("#f3efe4")),
            [c, "slöja"] => u.huvud = Huvud::Sloja(farg(c).unwrap_or("#f3efe4")),
            ["krona"] => u.huvud = Huvud::Krona,
            ["hjälm"] => u.huvud = Huvud::Hjalm,
            ["barhuvad"] => u.huvud = Huvud::Bar,
            _ => {}
        }
    }
    // kvinnor utan angiven huvudbonad bär slöja (bibliskt bruk), utom med krona
    if kvinna && u.huvud == Huvud::Bar && !har_ord("barhuvad") { u.huvud = Huvud::Sloja(["#f3efe4", "#3d63a8", "#8a6a44"][valj(3, 6)]); }
    if kvinna { u.skagg = false; }
    Some(u)
}
