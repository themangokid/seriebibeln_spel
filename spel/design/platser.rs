// SEED: platstyper i Nya testamentet. En plats känns igen på ord i berättelsen (gemener, hela ord eller ordbörjan;
// längsta träffen vinner) och gäller tills texten nämner en ny. Terrängen är brus (noise::Fbm) med typens frö,
// höjd och skala, så två platser av samma typ ser lika ut men inte identiska. `bygge` = motorns färdiga byggare
// (tom = byggs generiskt ur tabellen, session 3). "syn i himlen": tronen visas, men aldrig den som sitter på den (Gud).
pub struct PlatsTyp {
    pub namn: &'static str,
    pub ord: &'static [&'static str],
    pub vatten: bool,
    pub inne: bool,
    /// avlägsna bergs höjd (m) och våglängd (m)
    pub berg: (f32, f32),
    pub mark: &'static str,
    pub fro: u32,
    pub saker: &'static [&'static str],
    pub bygge: &'static str,
}
macro_rules! p { ($n:expr, [$($o:expr),*], $v:expr, $i:expr, $b:expr, $m:expr, $f:expr, [$($s:expr),*], $by:expr) => {
    PlatsTyp { namn: $n, ord: &[$($o),*], vatten: $v, inne: $i, berg: $b, mark: $m, fro: $f, saker: &[$($s),*], bygge: $by } } }

/// inomhus: bakväggens färg (dag), om den är murad i skift (sten) och om den har stolpar (bjälklag i trä)
pub const INNEVAGG: &[(&str, (u8, u8, u8), bool, bool)] = &[
    ("fängelse", (0x8a, 0x80, 0x70), true, false), ("hus", (0xc8, 0xb0, 0x88), false, true), ("synagoga", (0xd4, 0xc0, 0x98), true, false),
];
pub fn innevagg(namn: &str) -> ((u8, u8, u8), bool, bool) { INNEVAGG.iter().find(|v| v.0 == namn).map(|v| (v.1, v.2, v.3)).unwrap_or(((0xc8, 0xb0, 0x88), false, true)) }

pub const PLATSER: &[PlatsTyp] = &[
    p!("sjöstrand", ["sjön", "stranden", "strand", "båten", "båt", "fiskare", "näten"], true, false, (46.0, 260.0), "#d8b98a", 1, ["båt", "nät", "vass", "tuva"], "Strand"),
    p!("på sjön", ["for över", "på sjön", "över sjön", "seglade", "rodde"], true, false, (46.0, 260.0), "#d8b98a", 2, ["båt"], "Sjo"),
    p!("gravar vid sjön", ["gravarna", "gadarenernas", "gerasenernas", "gergesenernas"], true, false, (52.0, 200.0), "#b89a6a", 3, ["grav", "klippa"], "Gerasa"),
    p!("berg", ["berget", "bergen", "olivberget", "berg"], false, false, (70.0, 160.0), "#a89a6a", 4, ["sten", "buske", "tuva"], ""),
    p!("öken", ["öknen", "ödemarken", "öde plats", "öde trakt", "ödemark"], false, false, (30.0, 320.0), "#d9c08a", 5, ["sten"], ""),
    // Nilen i Nildeltat (2 Mos 1–2; byts in för "flod" i Egypten av design/region.rs): platt land, papyrus, palmer, lertegelhus och tempel
    p!("nilstrand", ["nilen", "nilens"], true, false, (0.0, 1.0), "#c9b27a", 21, ["papyrus", "palm"], ""),
    // IMPROV-Test (2026-12-10): en egyptisk stad på torrt land, sedd ovanifrån (banor_improv.txt); inga ord i texten väljer den än
    p!("egyptisk stad", [], false, false, (0.0, 1.0), "#d4bd8c", 23, ["palm"], ""),
    p!("flod", ["jordan", "floden", "älven"], true, false, (36.0, 240.0), "#a8a070", 6, ["vass", "tuva", "träd"], ""),
    p!("väg", ["vägen", "vägkanten", "på väg", "landsvägen"], false, false, (40.0, 220.0), "#c8a878", 7, ["sten", "träd", "tuva", "palm"], ""),
    p!("stad", ["staden", "städerna", "byn", "byarna", "gatan", "gatorna", "torget", "torgen", "porten", "stadsporten",
        // städer och byar i NT (namnet med lägesprepositionen före: "in i Kapernaum", "till Jerusalem")
        "kapernaum", "jerusalem", "betlehem", "nasaret", "betania", "jeriko", "samaria", "betsaida", "kana", "nain", "emmaus", "sykar",
        "antiokia", "damaskus", "joppe", "lydda", "cesarea", "filippi", "tessalonike", "berea", "aten", "korint", "efesus", "troas", "ikonium", "lystra", "derbe", "rom", "tyrus", "sidon"], false, false, (30.0, 260.0), "#c8b088", 8, ["hus", "mur"], ""),
    p!("hus", ["huset", "hus", "rummet", "salen", "sal", "övre salen", "övervåningen", "till bords", "taket", "gästrummet"], false, true, (0.0, 1.0), "#9a7a5a", 9, ["bord", "lampa"], ""),
    p!("synagoga", ["synagogan", "synagogor", "synagogorna"], false, true, (0.0, 1.0), "#b8a07a", 10, ["bänk", "skriftrulle"], ""),
    p!("templet", ["templet", "tempelplatsen", "pelarhallen", "helgedomen", "tempelgården"], false, false, (20.0, 300.0), "#e0d0a8", 11, ["pelare", "trappa"], ""),
    p!("palats", ["gården", "gård", "palatset", "pretoriet", "domsätet", "borgen", "kasernen", "landshövdingens"], false, false, (20.0, 300.0), "#c8b898", 12, ["pelare", "eld"], ""),
    p!("örtagård", ["örtagården", "getsemane", "trädgården", "trädgård", "lustgården", "eden"], false, false, (44.0, 180.0), "#7a8a5a", 13, ["olivträd", "tuva", "sten"], ""),
    p!("golgata", ["golgata", "dödskalleplatsen", "korset", "korsfäste", "korsfästa"], false, false, (40.0, 200.0), "#a8946a", 14, ["kors"], ""),
    p!("grav", ["graven", "gravkammaren", "gravöppningen", "stenen från graven"], false, false, (40.0, 200.0), "#a89a7a", 15, ["grav", "sten"], ""),
    p!("fängelse", ["fängelset", "fängelsets", "fängelse", "fängelsedörren", "fängelsevaktaren", "stocken", "i förvar"], false, true, (0.0, 1.0), "#6a6258", 16, ["kedja"], ""),
    p!("havet", ["skeppet", "havet", "fartyget", "seglade", "ankrade"], true, false, (10.0, 400.0), "#c8b08a", 17, ["skepp"], ""),
    p!("syn i himlen", ["tronen", "tronens", "lammet", "de fyra levande väsendena", "himlen öppnad"], false, false, (0.0, 1.0), "#f4ead0", 18, ["moln", "tron"], ""),
    // rymden före och under skapelsen (seriens "rymd", 1 Mos 1): inga ord i texten väljer den, bara seriens plan
    p!("rymd", [], false, false, (0.0, 1.0), "#1d2340", 19, [], ""),
    // landskapen (2026-12-15, täckningens arbetslista: "kör det lätta först"): seriens "ang" (öppet land, 8 914 rutor) och
    // "aker" (975) ritades som väg. Ord i texten bara där de är entydiga: "höjden" är också ett mått ("fem alnar i höjden"),
    // "marken" är också det man faller till – de väljer ingen plats.
    p!("äng", ["ängen", "ängarna", "betesmarken", "betesmarkerna", "i det gröna gräset", "på gräset"], false, false, (36.0, 260.0), "#9aa066", 24, ["tuva", "buske", "träd"], ""),
    p!("åker", ["åkern", "åkrarna", "åkrar", "fältet", "fälten", "sädesfältet", "sädesfälten", "vetefältet", "kornfältet"], false, false, (30.0, 300.0), "#c4a862", 25, ["tuva", "sten"], ""),
    p!("dal", ["dalen", "dalgången", "dalarna", "dalar"], false, false, (95.0, 140.0), "#a89c66", 26, ["buske", "tuva", "sten", "träd"], ""),
    p!("bergsbygd", ["bergsbygden", "bergsbygd", "bergstrakterna", "bergstrakten"], false, false, (80.0, 170.0), "#a6966a", 27, ["sten", "buske", "olivträd", "tuva"], ""),
    p!("offerhöjd", ["offerhöjden", "offerhöjderna", "offerhöjder", "offerkullen"], false, false, (60.0, 160.0), "#a8946a", 28, ["altare", "sten", "träd"], ""),
    // Jordanslätten (1 Mos 19): Sodom långt bort till vänster, Soar till höger dit de flyr; inga ord i texten väljer den, bara läst för hand
    p!("slätten", [], false, false, (30.0, 220.0), "#a8a066", 29, ["träd", "buske"], ""),
];
