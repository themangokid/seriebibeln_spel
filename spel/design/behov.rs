//! Frö: vad en scen behöver utöver det texten nämner, och vad saker kostar (gen/behov.rs).
//! Användaren 2026-12-09: "a database of what I suppose should be there … numbers on each scene, because then we can also
//! calculate if it lags". Allt här är bedömning tills Mätprov har kalibrerat kostnaderna; ändra här, kör om (några sekunder).

/// liv i bakgrunden per spelplats (design/platser.rs): fåglar, insekter, vardagsfolk (utan repliker), träd/buskar
pub struct Liv { pub plats: &'static str, pub faglar: u32, pub insekter: u32, pub vardagsfolk: u32, pub vaxter: u32 }
pub const LIV: &[Liv] = &[
    Liv { plats: "stad", faglar: 4, insekter: 0, vardagsfolk: 8, vaxter: 4 },
    Liv { plats: "väg", faglar: 3, insekter: 20, vardagsfolk: 2, vaxter: 12 },
    Liv { plats: "öken", faglar: 1, insekter: 10, vardagsfolk: 0, vaxter: 3 },
    Liv { plats: "berg", faglar: 2, insekter: 20, vardagsfolk: 0, vaxter: 10 },
    Liv { plats: "sjöstrand", faglar: 6, insekter: 10, vardagsfolk: 4, vaxter: 6 },
    Liv { plats: "på sjön", faglar: 4, insekter: 0, vardagsfolk: 0, vaxter: 0 },
    Liv { plats: "havet", faglar: 3, insekter: 0, vardagsfolk: 0, vaxter: 0 },
    Liv { plats: "flod", faglar: 4, insekter: 30, vardagsfolk: 2, vaxter: 14 },
    Liv { plats: "örtagård", faglar: 4, insekter: 30, vardagsfolk: 0, vaxter: 20 },
    Liv { plats: "templet", faglar: 6, insekter: 0, vardagsfolk: 12, vaxter: 0 },
    Liv { plats: "palats", faglar: 2, insekter: 0, vardagsfolk: 6, vaxter: 2 },
    Liv { plats: "golgata", faglar: 3, insekter: 10, vardagsfolk: 6, vaxter: 2 },
    Liv { plats: "grav", faglar: 1, insekter: 10, vardagsfolk: 0, vaxter: 6 },
    Liv { plats: "hus", faglar: 0, insekter: 2, vardagsfolk: 2, vaxter: 0 },
    Liv { plats: "synagoga", faglar: 0, insekter: 0, vardagsfolk: 6, vaxter: 0 },
    Liv { plats: "rymd", faglar: 0, insekter: 0, vardagsfolk: 0, vaxter: 0 },
];

/// grupper i seriens plan och hur många de är när texten inte säger ett tal
pub const GRUPPER: &[(&str, u32)] = &[
    ("lärjungarna", 12), ("apostlarna", 12), ("de tolv", 12), ("de elva", 11), ("folket", 20), ("folkmassan", 40),
    ("skaran", 30), ("männen", 4), ("kvinnorna", 4), ("soldaterna", 6), ("fariseerna", 4), ("de skriftlärda", 4),
    ("översteprästerna", 4), ("israeliterna", 40), ("herdarna", 3), ("bröderna", 6), ("tjänarna", 4),
];
/// störst antal av en sort i en bild; mer än så visas som en massa (en folkmassa, en hjord som band, en här som silhuett)
pub const TAK: u32 = 60;

/// räkneord före ett substantiv ("två fiskar", "fem bröd", "tiotusen")
pub const TAL: &[(&str, u32)] = &[
    ("två", 2), ("tre", 3), ("fyra", 4), ("fem", 5), ("sex", 6), ("sju", 7), ("åtta", 8), ("nio", 9), ("tio", 10),
    ("elva", 11), ("tolv", 12), ("tjugo", 20), ("trettio", 30), ("fyrtio", 40), ("femtio", 50), ("hundra", 100),
    ("etthundra", 100), ("tvåhundra", 200), ("trehundra", 300), ("femhundra", 500), ("tusen", 1000), ("tvåtusen", 2000),
    ("femtusen", 5000), ("tiotusen", 10000), ("många", 8), ("några", 3), ("alla", 20),
];

/// kostnad per sort i millisekunder per bild (spel + ritning), grovt: 50 personer ≈ 3 ms enligt Mätprov 2026-12-09
pub const KOSTNAD_MS: &[(&str, f32)] = &[
    ("person", 0.06), ("vardagsfolk", 0.06), ("djur", 0.05), ("sak", 0.004), ("fågel", 0.003), ("insekt", 0.0006), ("växt", 0.002),
];
/// budget per bild: 4 ms ger marginal vid 144 bilder/s; 1,5 ms är målet för 600 (prompter/IDEER-KARTA.md)
pub const BUDGET_MS: f32 = 4.0;
pub const MAL_MS: f32 = 1.5;

/// hur kapitlet visas (förslag, användaren avgör): ord som talar för läsning eller rulle i stället för spel
pub const LASNING_BOCKER: &[&str] = &["LEV", "JOB", "PSA", "PRO", "ECC", "SNG", "LAM", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD"];
/// krig och våld: visas som rulle som läses upp (eller den mildare varianten), inte som spel
pub const VALD: &[&str] = &["slog ihjäl", "dräpte", "dödade", "svärdsegg", "strid", "stred", "krig", "slaktade", "brände upp", "förstörde", "lik "];
/// så många våldsord i ett kapitel innan det föreslås som rulle
pub const VALD_GRANS: usize = 6;
/// släktlistor: läsning ("födde" många gånger i kapitlet)
pub const SLAKT: &[&str] = &["födde", "son till", "söner:", "blev far till", "hans söner"];
/// svenska böjningsändelser som får följa en forms stam när ord i texten känns igen (inga prefix: "ankom" är ingen anka)
pub const ANDELSER: &[&str] = &["", "a", "an", "en", "n", "et", "t", "ar", "arna", "er", "erna", "or", "orna", "na", "s", "ens", "ets", "ns", "es", "e", "ens"];
/// ord som i Bibeln nästan alltid är bildliga eller inte syns som en sak ("hjärta", "jord" = marken finns redan)
pub const INTE_SAKER: &[&str] = &["hjärta", "jord", "flygplan", "bil", "ljus", "själ", "valv"];
/// ord som också är vanliga verb eller andra ord i grundformen: räknas bara böjda ("fåren", inte "han får")
pub const BARA_BOJD: &[&str] = &["får", "val"];
