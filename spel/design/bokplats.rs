//! Frö: var en bok utspelar sig när texten inte nämner någon plats (bara som reserv – platsord i texten går först).
//! Grupper av böcker; en bok som inte står här får "väg" (öppet land). Markus börjar vid sjön och nämner den själv.

pub const BOKPLATS: &[(&[&str], &str)] = &[
    (&["GEN"], "väg"),
    (&["EXO", "LEV", "NUM", "DEU"], "öken"),
    (&["JOS", "JDG", "RUT", "1SA", "2SA"], "väg"),
    (&["1KI", "2KI", "1CH", "2CH", "EZR", "NEH", "EST"], "stad"),
    (&["JOB", "PSA", "PRO", "ECC", "SNG"], "berg"),
    (&["ISA", "JER", "LAM", "EZK", "DAN", "HOS", "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL"], "stad"),
    (&["MAT", "MRK", "LUK", "JHN"], "sjöstrand"),
    (&["ACT"], "stad"),
    (&["ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD"], "hus"),
    (&["REV"], "syn i himlen"),
];

/// I GT finns Jesus inte i bild: en talare med det namnet (t.ex. en etikett i Jes 63) blir en röst utan kropp.
pub const GT_ROST: &[&str] = &["Jesus"];
pub fn gamla_testamentet(bok: &str) -> bool {
    let nt = BOKPLATS.iter().position(|(b, _)| b.contains(&"MAT")).unwrap_or(usize::MAX);
    BOKPLATS.iter().position(|(b, _)| b.contains(&bok)).map(|i| i < nt).unwrap_or(false)
}
/// talarens namn i just den här boken (regeln ovan); annars oförändrat
pub fn talare<'a>(bok: &str, namn: &'a str) -> &'a str { if gamla_testamentet(bok) && GT_ROST.contains(&namn) { "Rösten" } else { namn } }

pub fn for_bok(bok: &str) -> &'static str { BOKPLATS.iter().find(|(b, _)| b.contains(&bok)).map(|x| x.1).unwrap_or("väg") }
