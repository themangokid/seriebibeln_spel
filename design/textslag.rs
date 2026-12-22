//! Textslag per bok (2026-12-15, föremålsregistret): vilken sorts text boken är, och därmed generatorns FÖRSLAG på hur
//! ett föremål som nämns visas. Förslaget avgör aldrig ensamt – beslutstabellen (design/foremal.rs) går före, och det
//! som inte är bekräftat räknas som förslag. Ett avsnitt kan vara ett annat slag än boken (en syn i Daniel, en sång i
//! 2 Mos 15): det står som ställe i beslutstabellen, inte här.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slag {
    /// berättelse: det berättaren nämner finns i scenen
    Berattelse,
    /// lag och föreskrift: det som ska göras, offras eller byggas (förebild, ritning)
    Lag,
    /// poesi och sång: bilder (Herren är min klippa)
    Poesi,
    /// vishet: ordspråk och liknelser
    Vishet,
    /// profetia: tal, bilder och syner blandat
    Profetia,
    /// evangelium: berättelse, men Jesu tal har liknelser och bilder
    Evangelium,
    /// brev: undervisning, nästan bara bilder
    Brev,
    /// apokalyps: syner
    Syn,
}

pub const TEXTSLAG: &[(&str, Slag)] = {
    use Slag::*;
    &[
        ("GEN", Berattelse), ("EXO", Berattelse), ("LEV", Lag), ("NUM", Berattelse), ("DEU", Lag),
        ("JOS", Berattelse), ("JDG", Berattelse), ("RUT", Berattelse), ("1SA", Berattelse), ("2SA", Berattelse),
        ("1KI", Berattelse), ("2KI", Berattelse), ("1CH", Berattelse), ("2CH", Berattelse), ("EZR", Berattelse),
        ("NEH", Berattelse), ("EST", Berattelse), ("JOB", Poesi), ("PSA", Poesi), ("PRO", Vishet),
        ("ECC", Vishet), ("SNG", Poesi), ("ISA", Profetia), ("JER", Profetia), ("LAM", Poesi),
        ("EZK", Profetia), ("DAN", Berattelse), ("HOS", Profetia), ("JOL", Profetia), ("AMO", Profetia),
        ("OBA", Profetia), ("JON", Berattelse), ("MIC", Profetia), ("NAM", Profetia), ("HAB", Profetia),
        ("ZEP", Profetia), ("HAG", Profetia), ("ZEC", Profetia), ("MAL", Profetia),
        ("MAT", Evangelium), ("MRK", Evangelium), ("LUK", Evangelium), ("JHN", Evangelium), ("ACT", Berattelse),
        ("ROM", Brev), ("1CO", Brev), ("2CO", Brev), ("GAL", Brev), ("EPH", Brev), ("PHP", Brev), ("COL", Brev),
        ("1TH", Brev), ("2TH", Brev), ("1TI", Brev), ("2TI", Brev), ("TIT", Brev), ("PHM", Brev), ("HEB", Brev),
        ("JAS", Brev), ("1PE", Brev), ("2PE", Brev), ("1JN", Brev), ("2JN", Brev), ("3JN", Brev), ("JUD", Brev),
        ("REV", Syn),
    ]
};

pub fn slag(bok: &str) -> Slag { TEXTSLAG.iter().find(|x| x.0 == bok).map(|x| x.1).unwrap_or(Slag::Berattelse) }
