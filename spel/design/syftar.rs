//! Bokförda undantag: ord som i ett visst avsnitt syftar på en bestämd person (2026-12-17, användaren: "Ja, och du kan
//! göra fler sådana undantag så länge de bokförs"). Regissören läser dem som personens namn – bara i sin egen analys;
//! texten på skärmen ändras aldrig. Varje rad har ett skäl och versen som visar det, och registret (`examples/register.rs`)
//! räknar hur ofta raden används: en rad som aldrig används fäller kedjan (den är fel eller gammal).
//!
//! Lägg bara till en rad när texten själv visar vem ordet är (en vers som nämner båda), aldrig efter en gissning.

pub struct Syftar {
    pub bok: &'static str,
    /// avsnittet (kapitel, vers) till och med (kapitel, vers); (0, 0)–(999, 999) = hela boken
    pub fran: (u32, u32),
    pub till: (u32, u32),
    /// orden i texten (gemener, hela ord)
    pub ord: &'static [&'static str],
    /// rollen (namnet i rollistan)
    pub roll: &'static str,
    /// varför, med versen som visar det
    pub skal: &'static str,
}

pub const SYFTAR: &[Syftar] = &[
    Syftar { bok: "1SA", fran: (17, 1), till: (18, 6), ord: &["filistén", "filisténs"], roll: "Goljat",
        skal: "1 Sam 17:4 presenterar Goliat från Gat som filistéernas förkämpe; i resten av berättelsen kallas han \"filistén\" (17:49 träffas filistén i pannan, 18:6 \"efter att ha dödat filistén\")." },
    Syftar { bok: "1SA", fran: (21, 9), till: (22, 10), ord: &["filistén", "filisténs"], roll: "Goljat",
        skal: "1 Sam 21:9 \"Goliat … filistén som du dödade i Terebintdalen\", 22:10 \"filistén Goliats svärd\"." },
    Syftar { bok: "1SA", fran: (0, 0), till: (999, 999), ord: &["goliat", "goliats"], roll: "Goljat",
        skal: "Stavningen: vår text skriver Goliat (1 Sam 17:4, 21:9, 22:10), talardatan Goljat – samma person." },
    // stavningen i vår text mot talardatans namn (hittade 2026-12-17: roller vars namn aldrig står i texten)
    Syftar { bok: "1SA", fran: (0, 0), till: (999, 999), ord: &["abigail", "abigails"], roll: "Abigajil",
        skal: "Stavningen: vår text skriver Abigail (1 Sam 25:3), talardatan Abigajil – Nabals hustru, sedan Davids. Inte 1 Krön 2:16, där Abigail är Davids syster." },
    Syftar { bok: "2SA", fran: (0, 0), till: (999, 999), ord: &["abigail", "abigails"], roll: "Abigajil",
        skal: "Samma Abigail som i 1 Sam 25 (2 Sam 2:2 \"Abigail, karmeliten Nabals änka\")." },
    Syftar { bok: "2SA", fran: (0, 0), till: (999, 999), ord: &["bat-seba", "bat-sebas"], roll: "Batseba",
        skal: "Stavningen: vår text skriver Bat-Seba (2 Sam 11:3), talardatan Batseba – samma person." },
    Syftar { bok: "1KI", fran: (0, 0), till: (999, 999), ord: &["bat-seba", "bat-sebas"], roll: "Batseba",
        skal: "Stavningen: Bat-Seba (1 Kung 1:11), Salomos mor – samma som i 2 Sam 11." },
    Syftar { bok: "2KI", fran: (0, 0), till: (999, 999), ord: &["rab-sake", "rab-sakes"], roll: "Rabsake",
        skal: "Stavningen: vår text skriver Rab-Sake (2 Kung 18:17), talardatan Rabsake – samma person." },
    Syftar { bok: "ISA", fran: (0, 0), till: (999, 999), ord: &["rab-sake", "rab-sakes"], roll: "Rabsake",
        skal: "Samma händelse som 2 Kung 18 (Jes 36:2)." },
];

/// Bokförda undantag för utseendet i ett avsnitt (2026-12-17, "KÖR PÅ DITT FÖRSLAG" – punkt 8: Isak såg vuxen ut i 1 Mos 22,
/// Goljat som de andra filisteerna). Gäller när en scen som börjar i avsnittet byggs; beskrivningen ersätter rollistans.
/// Bara det texten säger, med versen.
pub struct UtseendeAvsnitt {
    pub bok: &'static str,
    pub fran: (u32, u32),
    pub till: (u32, u32),
    pub roll: &'static str,
    pub besk: &'static str,
    pub skal: &'static str,
}

pub const UTSEENDE: &[UtseendeAvsnitt] = &[
    UtseendeAvsnitt { bok: "GEN", fran: (21, 1), till: (22, 24), roll: "Isak", besk: "man, ung, sand tunika, blå mantel, barhuvad",
        skal: "Isak föds i 1 Mos 21:5 och kallas \"pojken\" i 22:5 och 22:12 – inget skägg förrän han är vuxen (1 Mos 24)." },
    UtseendeAvsnitt { bok: "1SA", fran: (17, 1), till: (17, 58), roll: "Goljat", besk: "man, skägg, hjälm, brun tunika, orange mantel",
        skal: "1 Sam 17:5–6: kopparhjälm, fjällpansar och skenor av koppar (kopparfärgad mantel) – han ska synas som förkämpen, inte som en av filisteerna." },
];
