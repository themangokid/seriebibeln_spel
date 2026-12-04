//! Frö: miljöns motiv som recept (sort, antal varianter, färger). src/pensel.rs målar dem i wasm vid start.
//! Ett recept är några byte; dragen räknas fram, alltid lika för samma frö.

/// ljuset kommer uppifrån vänster (skärmens y nedåt)
pub const LJUS: (f32, f32) = (-0.6, -0.8);

/// (sort, varianter, färger: [huvudfärg, andrafärg …])
pub const RECEPT: &[(&str, usize, &[&str])] = &[
    ("busk", 6, &["#5a7a42", "#6a8a4a", "#7a8a5a"]),
    ("trad", 4, &["#557a3e", "#6b4a2b"]),
    ("oliv", 4, &["#869670", "#6b5a48"]),
    ("palm", 3, &["#5f8a3a", "#7a6040"]),
    ("vass", 4, &["#7a8a4a", "#a89a5a"]),
    ("sten", 6, &["#a8957a"]),
    ("hus", 4, &["#d8c4a0", "#cdb48c", "#e0ceaa"]),
    ("tuva", 6, &["#6a8a44", "#8a8a52"]),
];

/// budgetar per motiv (provet gen/mala.rs stoppar bygget om de överskrids)
pub const MAX_ELEMENT: usize = 40;
pub const MAX_KB: usize = 24;
/// rastrering i normal skala, ms (resvg, en kärna)
pub const MAX_MS: f64 = 1.5;
/// hela ommålningen, ms (alla motiv)
pub const MAX_MALA_MS: f64 = 200.0;
