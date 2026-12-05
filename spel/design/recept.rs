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
    ("mur", 3, &["#b8a684"]),
    ("pelare", 2, &["#e8dcc0"]),
    ("bord", 2, &["#8a6a44"]),
    ("bank", 2, &["#8a6a44"]),
    ("grav", 2, &["#b8a07c"]),
    ("eld", 2, &["#e8902a", "#6b4a2b"]),
    ("trappa", 2, &["#d8cbb0"]),
    ("kors", 1, &["#7a5a3a"]),
    ("kedja", 1, &["#8a8a8a"]),
    ("lampa", 2, &["#b0704a", "#6b5a48"]),
    ("skriftrulle", 1, &["#e8dcb8", "#8a6a44"]),
    ("tron", 1, &["#c8a040"]),
    ("klippa", 3, &["#a8957a"]),
    ("moln", 8, &["#ffffff"]),
    ("kruka", 3, &["#b0683a"]),
    ("korg", 3, &["#c8a060"]),
    ("brod", 2, &["#c8904a"]),
    ("vagg", 4, &["#c8b088"]),
];

/// budgetar per motiv (provet gen/mala.rs stoppar bygget om de överskrids)
pub const MAX_ELEMENT: usize = 40;
pub const MAX_KB: usize = 24;
/// rastrering i normal skala, ms (resvg, en kärna)
pub const MAX_MS: f64 = 1.5;
/// hela ommålningen, ms (alla motiv)
pub const MAX_MALA_MS: f64 = 200.0;

/// sakens namn i texten/mängdtabellen → penselns motiv
pub fn motiv_for(sort: &str) -> Option<&'static str> {
    Some(match sort { "buske" => "busk", "vass" => "vass", "träd" => "trad", "olivträd" => "oliv", "palm" => "palm", "tuva" => "tuva", "sten" => "sten", "klippa" => "klippa", "hus" => "hus",
        "mur" => "mur", "pelare" => "pelare", "bord" => "bord", "bänk" => "bank", "grav" => "grav", "eld" => "eld", "trappa" => "trappa", "kors" => "kors", "kedja" => "kedja", "lampa" => "lampa",
        "skriftrulle" => "skriftrulle", "tron" => "tron", "kruka" => "kruka", "korg" => "korg", "bröd" => "brod", _ => return None })
}
/// kontaktskuggans halva bredd i cm (ungefär motivets halva bredd)
pub fn bredd(motiv: &str) -> f32 {
    match motiv { "busk" => 110.0, "trad" => 120.0, "oliv" => 140.0, "palm" => 90.0, "vass" => 70.0, "tuva" => 40.0, "sten" => 70.0, "klippa" => 220.0, "hus" => 330.0, "mur" => 280.0,
        "pelare" => 45.0, "bord" => 125.0, "bank" => 105.0, "grav" => 240.0, "eld" => 50.0, "trappa" => 320.0, "kors" => 95.0, "kedja" => 15.0, "lampa" => 20.0, "skriftrulle" => 30.0, "tron" => 130.0, "kruka" => 16.0, "korg" => 24.0, "brod" => 15.0, _ => 100.0 }
}
/// hur långt bort (m bakom scenen) en sort placeras: små saker syns inte långt bort, där tar markens drag över
pub fn synavstand(sort: &str) -> f32 { match sort { "tuva" => 30.0, "sten" => 55.0, "vass" => 50.0, "buske" => 70.0, _ => 90.0 } }
/// saker smalare än så här (px) ritas inte: en prick (markens drag ger strukturen där)
pub const MIN_PX: f32 = 8.0;
/// detaljnivå efter bredden på skärmen (px): 0 nära, 1 mellan, 2 fjärran
pub fn niva(px: f32) -> usize { if px < 45.0 { 2 } else if px < 130.0 { 1 } else { 0 } }
/// ungefärliga SVG-element per motiv och nivå (gen/mala.rs och verk ark mäter; används för budgeten)
pub fn element(motiv: &str, niva: usize) -> usize {
    let nara = match motiv { "busk" => 17, "trad" => 24, "oliv" => 27, "palm" => 17, "vass" => 12, "sten" | "klippa" => 10, "hus" => 26, "tuva" => 5, "mur" => 12, "grav" => 14, "eld" => 9, _ => 8 };
    [nara, nara * 3 / 4, (nara / 4).max(3)][niva.min(2)]
}
