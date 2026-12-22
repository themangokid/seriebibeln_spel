//! Namnbyten i texten (2026-12-15, användaren: "de ska se likadana ut men när de byter namn bör det vara en animation
//! och illustrerat"). En rad per vers där texten ger någon ett nytt namn – kontrollerad mot vår bibeltext (4 Mos 13:17,
//! inte 13:16; Sarai/Sarah; Saulus/Paulus).
//!
//! Hur det används:
//!   - gen/personer.rs: alla namnen (`namn`) blir rollen `roll` där texten handlar om samma person som i versen –
//!     en figur, ett utseende (Simon av Cyrene blir aldrig Petrus: han nämns närmast där).
//!   - spelet (bild::skylt): namnskylten visar det namn texten använder i versen och behåller det tills texten nämner
//!     ett annat (Jakob heter Jakob långt efter 1 Mos 32). I versen här glider det gamla namnet upp och bleknar, det nya
//!     glider upp på plats och en varm ljusring syns runt skylten – ingen överstrykning (det ser ut som en död). Resten av
//!     scenen (minst tre verser) står det gamla namnet inom parentes: "Paulus (Saulus)". Där Gud ger namnet syns bara
//!     ljuset, aldrig en gestalt.

pub struct Namnbyte {
    pub bok: &'static str,
    pub kap: u32,
    pub vers: u32,
    /// namnet före och efter
    pub fran: &'static str,
    pub till: &'static str,
    /// alla former av personens namn som texten (och seriens plan) använder; längst först vinner ("Simon Petrus")
    pub namn: &'static [&'static str],
    /// rollen (rollistan) som personen har i boken – utseendet
    pub roll: &'static str,
}

pub const NAMNBYTEN: &[Namnbyte] = &[
    Namnbyte { bok: "GEN", kap: 17, vers: 5, fran: "Abram", till: "Abraham", namn: &["Abram", "Abraham"], roll: "Abraham" },
    Namnbyte { bok: "GEN", kap: 17, vers: 15, fran: "Sarai", till: "Sarah", namn: &["Sarai", "Sarah", "Sara"], roll: "Sara" },
    Namnbyte { bok: "GEN", kap: 32, vers: 28, fran: "Jakob", till: "Israel", namn: &["Jakob", "Israel"], roll: "Jakob" },
    Namnbyte { bok: "GEN", kap: 35, vers: 10, fran: "Jakob", till: "Israel", namn: &["Jakob", "Israel"], roll: "Jakob" },
    Namnbyte { bok: "GEN", kap: 41, vers: 45, fran: "Josef", till: "Safenat-Panea", namn: &["Josef", "Safenat-Panea"], roll: "Josef" },
    Namnbyte { bok: "NUM", kap: 13, vers: 17, fran: "Hosea", till: "Josua", namn: &["Hosea", "Josua"], roll: "Josua" },
    Namnbyte { bok: "DAN", kap: 1, vers: 7, fran: "Daniel", till: "Beltesassar", namn: &["Daniel", "Beltesassar"], roll: "Daniel" },
    Namnbyte { bok: "DAN", kap: 1, vers: 7, fran: "Hananja", till: "Sadrak", namn: &["Hananja", "Sadrak"], roll: "Hananja" },
    Namnbyte { bok: "DAN", kap: 1, vers: 7, fran: "Misael", till: "Mesak", namn: &["Misael", "Mesak"], roll: "Misael" },
    Namnbyte { bok: "DAN", kap: 1, vers: 7, fran: "Asarja", till: "Abed-Nego", namn: &["Asarja", "Abed-Nego"], roll: "Asarja" },
    Namnbyte { bok: "JHN", kap: 1, vers: 42, fran: "Simon", till: "Kefas", namn: &["Simon Petrus", "Simon", "Kefas", "Petrus"], roll: "Petrus" },
    Namnbyte { bok: "MRK", kap: 3, vers: 16, fran: "Simon", till: "Petrus", namn: &["Simon", "Petrus"], roll: "Petrus" },
    Namnbyte { bok: "MAT", kap: 16, vers: 18, fran: "Simon", till: "Petrus", namn: &["Simon Petrus", "Simon", "Petrus"], roll: "Petrus" },
    Namnbyte { bok: "LUK", kap: 6, vers: 14, fran: "Simon", till: "Petrus", namn: &["Simon Petrus", "Simon", "Petrus"], roll: "Petrus" },
    Namnbyte { bok: "ACT", kap: 13, vers: 9, fran: "Saulus", till: "Paulus", namn: &["Saulus", "Saul", "Paulus"], roll: "Paulus" },
];

/// namnbytena i en bok
pub fn i_bok(bok: &str) -> impl Iterator<Item = &'static Namnbyte> + '_ { NAMNBYTEN.iter().filter(move |n| n.bok == bok) }

/// nämns namnet `n` som ett helt ord i texten (även i genitiv: "Abrahams")?
pub fn i_texten(text: &str, n: &str) -> bool {
    text.match_indices(n).any(|(i, _)| {
        let fore = text[..i].chars().last().map(|c| !c.is_alphanumeric()).unwrap_or(true);
        let mut efter = text[i + n.len()..].chars();
        let e = match efter.next() { None => true, Some(c) if !c.is_alphanumeric() && c != '-' => true, Some('s') => efter.next().map(|c| !c.is_alphanumeric()).unwrap_or(true), _ => false };
        fore && e
    })
}
