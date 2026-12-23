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
    ("grav", 2, &["#b8a07c"]), ("grotta", 2, &["#b8a07c"]),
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
    // ritkön, Apostlagärningarna (src/saker.rs): handritade baser, varianterna tydligt olika
    ("port", 4, &["#c8b48c"]), ("dorr", 4, &["#7a5232"]), ("skepp", 3, &["#7a5a3a"]), ("altare", 3, &["#b8a684"]), ("svard", 3, &["#6b4a2b"]),
    ("pengar", 3, &["#8a5a32"]), ("brev", 3, &["#e6d8b0"]), ("bojor", 3, &["#5a5550"]), ("frukt", 3, &["#5a3a6a"]), ("sang", 3, &["#c8b898"]),
    ("talt", 3, &["#2e2824"]), ("sandal", 3, &["#8a5a32"]), ("stol", 3, &["#8a6a44"]), ("ankare", 3, &["#4a4440"]), ("orm", 3, &["#8a7a4a"]),
    ("fonster", 3, &["#7a5232"]), ("fackla", 2, &["#6b4a2b"]),
    // femton vardagsföremål (2026-12-15, src/saker.rs)
    ("vagn", 3, &["#8a6a44"]), ("brunn", 3, &["#b8a684"]), ("bagare", 3, &["#a8643a"]), ("skal", 3, &["#a8643a"]), ("rokelsekar", 3, &["#9a7a3a"]),
    ("lott", 3, &["#8a6a44"]), ("basun", 3, &["#d8c8a0"]), ("oljehorn", 2, &["#c8b088"]), ("spjut", 3, &["#8a6a44"]), ("stav", 3, &["#7a5a3a"]),
    ("lyra", 2, &["#8a5a32"]), ("cymbal", 2, &["#b08a4a"]), ("ok", 2, &["#8a6a44"]), ("sigill", 3, &["#6a5a4a"]), ("ugn", 3, &["#b88a5a"]),
    ("gren", 3, &["#6a8a44"]), ("blomma", 3, &["#e8e0f0"]), ("stentavlor", 2, &["#b8b0a0"]), ("guldkalv", 2, &["#dba62e"]),
    ("lejon", 2, &["#c89a5a"]), ("varg", 2, &["#8a8278"]), ("bjorn", 2, &["#6a4a30"]), ("rav", 2, &["#b8642a"]), ("kvarnsten", 3, &["#9a9284"]), ("skara", 2, &["#7a5a3a"]),
    ("yxa", 2, &["#7a5a3a"]), ("vinpress", 2, &["#b8a684"]), ("kista", 3, &["#8a6a44"]), ("tyg", 3, &["#e0d8c4"]), ("hydda", 1, &["#7a5a3a"]), ("alabaster", 2, &["#e8e0d0"]),
    ("skold", 3, &["#8a5a32"]), ("sack", 3, &["#b8a07a"]), ("krona", 3, &["#d8b040"]), ("bage", 3, &["#7a5a3a"]), ("torn", 2, &["#c0ae8a"]),
    ("sad", 3, &["#d8b860"]), ("avgud", 3, &["#9a7a3a"]), ("tamburin", 2, &["#8a6a44"]), ("grashoppa", 2, &["#8a8a44"]),
    // Egypten (2 Mos 2, arbetsbladet 2026-12-10): generatorer i src/saker.rs – arkitekturen är geometri, den ritas inte för hand
    ("pylon", 2, &["#e6dcc4", "#b5482f", "#2f6ea3"]), ("obelisk", 2, &["#b5604a", "#d4a63a"]), ("lerhus", 4, &["#c8a274", "#a8835a"]),
    ("papyrus", 4, &["#5f8a3a", "#8aa04a"]), ("papyrustopp", 2, &["#5f8a3a", "#8aa04a"]), ("papyrskorg", 2, &["#b89a5a", "#2a2018"]),
    ("motstrand", 2, &["#c9b27a", "#4f7a3a"]), ("villa", 2, &["#ece2cc", "#b8a070"]), ("silo", 2, &["#c09a6a"]), ("stand", 3, &["#8a6a44"]), ("pyramid", 2, &["#dcc79a"]),
];
/// vårt SVG-bibliotek (gen/svgbibliotek.rs): former ur öppna samlingar, målade av penseln
#[path = "recept_svg.rs"] pub mod svg;
/// KLAD-målade kulisser (gen/klad_bak.rs → lib/klad_egypten.bin, symbolerna "k{namn}{variant}"), namn i banornas text
pub const KLAD_KULISS: &[&str] = &["klad:egyhus"];
/// alla recept: de skrivna här och bibliotekets
pub fn alla() -> Vec<(&'static str, usize, &'static [&'static str])> { RECEPT.iter().copied().chain(svg::RECEPT_SVG.iter().copied()).collect() }

/// budgetar per motiv (provet gen/mala.rs stoppar bygget om de överskrids)
pub const MAX_ELEMENT: usize = 40;
pub const MAX_KB: usize = 24;
/// rastrering i normal skala, ms (resvg, en kärna)
pub const MAX_MS: f64 = 1.5;
/// referensbildens tid (gen/mala.rs) på maskinen där budgetarna sattes; tiderna räknas om med den
pub const REFERENS_MS: f64 = 2.7; // uppskattad: samma motiv tog 1,8 gånger så lång tid efter maskinbytet 2026-12-08 (4,83 ms här)
/// hela ommålningen, ms (alla motiv)
pub const MAX_MALA_MS: f64 = 200.0;

/// sakens namn i texten/mängdtabellen → penselns motiv
pub fn motiv_for(sort: &str) -> Option<&'static str> {
    Some(match sort { "buske" => "busk", "vass" => "vass", "träd" => "trad", "olivträd" => "oliv", "palm" => "palm", "tuva" => "tuva", "sten" => "sten", "klippa" => "klippa", "hus" => "hus",
        "mur" => "mur", "pelare" => "pelare", "bord" => "bord", "bänk" => "bank", "grav" => "grav", "grotta" => "grotta", "eld" => "eld", "trappa" => "trappa", "kors" => "kors", "kedja" => "kedja", "lampa" => "lampa",
        "skriftrulle" => "skriftrulle", "tron" => "tron", "kruka" => "kruka", "korg" => "korg", "bröd" => "brod",
        "port" | "portar" | "stadsport" => "port", "dörr" | "dörrar" => "dorr", "skepp" | "skeppet" => "skepp", "altare" | "altaret" => "altare", "svärd" | "svärdet" => "svard",
        "pengar" | "mynt" | "silvermynt" | "pung" => "pengar", "brev" | "brevet" => "brev", "bojor" | "fotbojor" | "stock" => "bojor", "frukt" | "druvor" | "fikon" | "granatäpple" => "frukt",
        "säng" | "bädd" | "bår" => "sang", "tält" | "talt" => "talt", "sko" | "skor" | "sandal" | "sandaler" => "sandal", "stol" | "domarsäte" => "stol", "ankare" => "ankare", "orm" | "huggorm" => "orm", "fönster" | "fonster" => "fonster", "fackla" | "facklor" => "fackla", "dorr" => "dorr", "sang" => "sang",
        "pylon" | "obelisk" | "lerhus" | "papyrus" | "papyrustopp" | "papyrskorg" | "motstrand" | "villa" | "silo" | "stand" | "pyramid" => return ["pylon", "obelisk", "lerhus", "papyrus", "papyrustopp", "papyrskorg", "motstrand", "villa", "silo", "stand", "pyramid"].into_iter().find(|x| *x == sort),
        "vagn" | "vagnen" | "vagnar" | "vagnarna" | "kärra" | "kärran" | "stridsvagn" | "stridsvagnen" | "stridsvagnar" | "stridsvagnarna" => "vagn", "brunn" | "brunnen" | "brunnar" => "brunn",
        "bägare" | "bägaren" | "bägarna" => "bagare", "skål" | "skålen" | "skålar" | "skålarna" | "fat" | "fatet" => "skal", "rökelsekar" | "rökelsekaret" | "fyrfat" | "fyrfatet" => "rokelsekar",
        "lott" | "lotten" | "lotter" | "lotterna" => "lott", "basun" | "basunen" | "basuner" | "basunerna" | "trumpet" | "trumpeten" | "trumpeter" | "trumpeterna" => "basun", "oljehorn" | "oljehornet" => "oljehorn",
        "spjut" | "spjutet" | "spjuten" | "lans" | "lansen" => "spjut", "stav" | "staven" | "stavar" | "herdestav" => "stav", "lyra" | "lyran" | "lyror" | "harpa" | "harpan" | "harpor" => "lyra",
        "cymbal" | "cymbaler" | "cymbalerna" => "cymbal", "ok" | "oket" => "ok", "sigill" | "sigillet" | "sigillring" | "sigillringen" => "sigill", "ugn" | "ugnen" | "ugnar" => "ugn",
        "säd" | "säden" | "kärve" | "kärvar" | "kärvarna" | "vete" | "vetet" | "ax" | "axen" => "sad", "avgud" | "avgudar" | "avgudarna" | "avgudabild" | "avgudabilder" | "gudabild" | "gudabilden" => "avgud",
        "tamburin" | "tamburiner" | "puka" | "pukor" => "tamburin",
        "gren" | "grenen" | "grenar" | "grenarna" | "kvist" | "kvistar" | "kvistarna" | "palmkvist" | "palmkvistar" | "palmblad" => "gren", "blomma" | "blomman" | "blommor" | "blommorna" | "lilja" | "liljor" | "liljorna" => "blomma",
        "tavla" | "tavlan" | "tavlor" | "tavlorna" | "stentavla" | "stentavlor" | "stentavlorna" => "stentavlor", "guldkalv" => "guldkalv",
        "lejon" | "lejonet" | "lejonen" | "lejonets" | "lejoninna" | "lejonunge" => "lejon", "varg" | "vargen" | "vargar" | "vargarna" => "varg", "björn" | "björnen" | "björnar" | "björnarna" => "bjorn", "räv" | "räven" | "rävar" | "rävarna" => "rav",
        "kvarnsten" | "kvarnstenen" | "kvarnstenar" | "kvarn" | "kvarnen" => "kvarnsten", "skära" | "skäran" | "skäror" => "skara", "yxa" | "yxan" | "yxor" | "yxorna" => "yxa", "vinpress" | "vinpressen" | "vinpressar" | "presskar" | "presskaret" => "vinpress",
        "kista" | "kistan" | "kistor" | "offerkista" | "offerkistan" | "fotpall" | "fotpallen" => "kista", "tyg" | "tyget" | "linnetyg" | "linnetyget" | "duk" | "duken" | "linneduk" | "linneduken" => "tyg", "hydda" | "hyddan" | "hyddor" | "lövhydda" | "lövhyddor" | "lövhyddorna" => "hydda",
        "alabasterflaska" | "alabasterflaskan" => "alabaster",
        "sköld" | "skölden" | "sköldar" | "sköldarna" => "skold", "säck" | "säcken" | "säckar" | "säckarna" => "sack", "krona" | "kronan" | "kronor" | "diadem" | "diademet" => "krona",
        "båge" | "bågen" | "bågar" | "bågarna" | "pil" | "pilar" | "pilarna" | "koger" => "bage", "torn" | "tornet" | "vakttorn" | "vakttornet" => "torn", "gräshoppa" | "gräshoppor" | "gräshopporna" => "grashoppa",
        _ => return svg::MOTIV.iter().find(|m| m.0 == sort).map(|m| m.0) })
}
/// kontaktskuggans halva bredd i cm (ungefär motivets halva bredd)
pub fn bredd(motiv: &str) -> f32 {
    match motiv { "busk" => 110.0, "trad" => 120.0, "oliv" => 140.0, "palm" => 90.0, "vass" => 70.0, "tuva" => 40.0, "sten" => 70.0, "klippa" => 220.0, "hus" => 330.0, "mur" => 280.0,
        "pelare" => 45.0, "bord" => 125.0, "bank" => 105.0, "grav" | "grotta" => 240.0, "eld" => 50.0, "trappa" => 320.0, "kors" => 95.0, "kedja" => 15.0, "lampa" => 20.0, "skriftrulle" => 30.0, "tron" => 130.0, "kruka" => 16.0, "korg" => 24.0, "brod" => 15.0,
        "vagn" => 120.0, "brunn" => 90.0, "bagare" => 7.0, "skal" => 18.0, "rokelsekar" => 25.0, "lott" => 10.0, "basun" => 30.0, "oljehorn" => 12.0, "spjut" => 20.0, "stav" => 10.0, "lyra" => 20.0, "cymbal" => 22.0, "ok" => 80.0, "sigill" => 6.0, "ugn" => 55.0, "gren" => 25.0, "blomma" => 25.0, "stentavlor" => 26.0, "guldkalv" => 62.0, "lejon" => 100.0, "varg" => 70.0, "bjorn" => 90.0, "rav" => 40.0, "kvarnsten" => 40.0, "skara" => 16.0, "yxa" => 22.0, "vinpress" => 90.0, "kista" => 32.0, "tyg" => 30.0, "hydda" => 90.0, "alabaster" => 5.0, "skold" => 34.0, "sack" => 26.0, "krona" => 11.0, "bage" => 12.0, "torn" => 70.0, "sad" => 30.0, "avgud" => 22.0, "tamburin" => 16.0, "grashoppa" => 6.0,
        "pylon" => 1200.0, "obelisk" => 110.0, "lerhus" => 300.0, "papyrus" => 80.0, "papyrustopp" => 30.0, "motstrand" => 1600.0, "villa" => 500.0, "silo" => 420.0, "stand" => 200.0, "pyramid" => 1150.0, "papyrskorg" => 45.0, "port" => 400.0, "dorr" => 70.0, "skepp" => 1300.0, "altare" => 75.0, "svard" => 40.0, "pengar" => 15.0, "brev" => 13.0, "bojor" => 40.0, "frukt" => 15.0, "sang" => 95.0, "talt" => 330.0, "sandal" => 18.0, "stol" => 28.0, "ankare" => 50.0, "orm" => 40.0, "fonster" => 45.0, "fackla" => 12.0, _ => svg::halv_bredd(motiv).unwrap_or(100.0) }
}
/// hur långt bort (m bakom scenen) en sort placeras: små saker syns inte långt bort, där tar markens drag över
pub fn synavstand(sort: &str) -> f32 { match sort { "pylon" | "obelisk" | "motstrand" | "pyramid" => 200.0, "tuva" => 30.0, "sten" => 55.0, "vass" => 50.0, "buske" => 70.0, _ => 90.0 } }
/// byggnader som står långt bort (tempel på andra stranden): deras eget djup i stället för platsens remsa
/// vattnet börjar vid z = -14 (varld.rs): papyrus och lotus står i vattenbrynet, ankor simmar, hägrar vadar
pub fn djup(sort: &str) -> Option<(f32, f32)> { match sort { "motstrand" => Some((-62.0, -62.0)), "papyrus" => Some((-15.5, -12.0)), "lotus" => Some((-22.0, -15.0)), "anka" => Some((-34.0, -16.0)), "häger" => Some((-16.0, -13.5)), _ => None } }
/// saker smalare än så här (px) ritas inte: en prick (markens drag ger strukturen där)
pub const MIN_PX: f32 = 8.0;
/// detaljnivå efter bredden på skärmen (px): 0 nära, 1 mellan, 2 fjärran
pub fn niva(px: f32) -> usize { if px < 45.0 { 2 } else if px < 130.0 { 1 } else { 0 } }
/// ungefärliga SVG-element per motiv och nivå (gen/mala.rs och verk ark mäter; används för budgeten)
pub fn element(motiv: &str, niva: usize) -> usize {
    let nara = match motiv { "busk" => 17, "trad" => 24, "oliv" => 27, "palm" => 17, "vass" => 12, "sten" | "klippa" => 10, "hus" => 26, "tuva" => 5, "mur" => 12, "grav" | "grotta" => 14, "eld" => 9, _ => 8 };
    [nara, nara * 3 / 4, (nara / 4).max(3)][niva.min(2)]
}
