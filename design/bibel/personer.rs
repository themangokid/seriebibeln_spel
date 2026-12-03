// SEED: personregister. Namn och alias (gäller i angivna kapitel), kön för pronomen, utseende som manusrad.
// Framställning av Gud: "gudsljus" – ljus/röst från himlen, aldrig en människogestalt (beslut med användaren).
pub struct Person {
    pub id: &'static str,
    /// alias i texten (gemener jämförs), med giltighet: bok + kapitelintervall ("*" = hela Bibeln)
    pub alias: &'static [(&'static str, &'static str, u32, u32)],
    /// "han" | "hon" | "den" | "de"
    pub pronomen: &'static str,
    /// manus: "gudsljus" eller "figur: Namn = …"-beskrivning (utan "figur: Namn =")
    pub utseende: &'static str,
}
const ALLT: (&str, u32, u32) = ("*", 0, 999);
macro_rules! a { ($t:expr) => { ($t, ALLT.0, ALLT.1, ALLT.2) }; ($t:expr, $b:expr, $k0:expr, $k1:expr) => { ($t, $b, $k0, $k1) }; }

pub const PERSONER: &[Person] = &[
    Person { id: "Gud", pronomen: "han", utseende: "gudsljus", alias: &[a!("herren gud"), a!("gud herren"), a!("herren"), a!("gud"), a!("den allsmäktige"), a!("den högste")] },
    Person { id: "Adam", pronomen: "han", utseende: "man, brunt hår, skägg, sand tunika, barhuvad", alias: &[a!("adam"), a!("mannen", "GEN", 2, 3), a!("människan", "GEN", 2, 3), a!("sin man", "GEN", 3, 3)] },
    Person { id: "Eva", pronomen: "hon", utseende: "kvinna, långt hår, svart hår, sand tunika, barhuvad", alias: &[a!("eva"), a!("kvinnan", "GEN", 2, 3), a!("hans hustru", "GEN", 2, 3), a!("sin hustru", "GEN", 3, 4), a!("hustrus", "GEN", 3, 3)] },
    Person { id: "ormen", pronomen: "han", utseende: "orm", alias: &[a!("ormen", "GEN", 3, 3)] },
    Person { id: "Kain", pronomen: "han", utseende: "man, svart hår, skägg, brun tunika", alias: &[a!("kain")] },
    Person { id: "Abel", pronomen: "han", utseende: "man, brunt hår, vit tunika", alias: &[a!("abel")] },
    Person { id: "Noa", pronomen: "han", utseende: "man, gammal, skägg, brun tunika, vit huvudduk", alias: &[a!("noa")] },
    Person { id: "Abram", pronomen: "han", utseende: "man, gammal, skägg, lila tunika, vit huvudduk", alias: &[a!("abram"), a!("abraham")] },
    Person { id: "Sarai", pronomen: "hon", utseende: "kvinna, blå tunika, vit slöja", alias: &[a!("sarai"), a!("sara"), a!("sarah")] },
    Person { id: "Mose", pronomen: "han", utseende: "man, gammal, skägg, brun tunika, rod mantel, vit huvudduk", alias: &[a!("mose")] },
    Person { id: "Aron", pronomen: "han", utseende: "man, skägg, vit tunika, blå mantel, vit huvudduk", alias: &[a!("aron")] },
    Person { id: "David", pronomen: "han", utseende: "man, rött hår, rod tunika, barhuvad", alias: &[a!("david")] },
    Person { id: "Jesus", pronomen: "han", utseende: "man, långt hår, brunt hår, skägg, vit tunika, blå mantel, barhuvad", alias: &[a!("jesus"), a!("jesu"), a!("mästaren")] },
    Person { id: "Petrus", pronomen: "han", utseende: "man, gammal, skägg, brun tunika, blå mantel, vit huvudduk", alias: &[a!("petrus"), a!("simon petrus"), a!("kefas")] },
    Person { id: "Maria", pronomen: "hon", utseende: "kvinna, blå tunika, vit slöja", alias: &[a!("maria")] },
    Person { id: "Marta", pronomen: "hon", utseende: "kvinna, rod tunika, vit slöja", alias: &[a!("marta")] },
    Person { id: "Goliat", pronomen: "han", utseende: "man, jättestor, skägg, brun tunika, svart mantel", alias: &[a!("goliat"), a!("filistén"), a!("filisteen")] },
    Person { id: "Laglärd", pronomen: "han", utseende: "man, gammal, skägg, lila tunika, grön huvudduk", alias: &[a!("en laglärd"), a!("laglärd")] },
];

/// Talverb i dåtid som inleder en replik (i meningens början). "sagt", "säger" räknas som citat inne i tal.
/// ord som oftast är verb/småord i bibeltexten och inte ska ritas som föremål
pub const TVETYDIGA: &[&str] = &["får", "åt", "var", "vet", "bär", "slog", "lov", "ro", "must", "vad", "rätt", "hjälp", "tål", "jord", "jorden", "marken", "mark", "land", "landet", "himlen", "himmel", "himlens", "hjärta", "hjärtat", "hjärtan", "and", "ande", "anden", "andar", "plan", "djup", "djupet", "torra", "torr", "val", "tåg", "stoft", "stoftet", "present", "penna", "soffa", "spöke", "väska", "ljus", "ljuset", "himlarna", "djur", "djuren", "boll", "koppar", "kopparn", "skenor", "vattnet", "vatten", "vattnen", "berg", "berget", "bergen", "plats"];
pub const TALVERB: &[&str] = &["sa", "sade", "svarade", "frågade", "ropade", "talade", "befallde", "skrek", "bad", "förbannade", "välsignade", "kallade", "fortsatte", "tillade", "viskade", "klagade", "säger", "svarar", "frågar", "ropar"];
/// ord som visar att texten är ett tal (första/andra person) – används för att anta fortsatt tal
pub const TALORD: &[&str] = &["jag", "mig", "min", "mitt", "mina", "du", "dig", "din", "ditt", "dina", "ni", "er", "ert", "era", "vi", "oss", "vår", "vårt", "våra"];
/// plats ur ord i texten (första träff i avsnittet vinner)
pub const PLATSORD: &[(&str, &str)] = &[
    ("lustgård", "ang"), ("trädgård", "ang"), ("eden", "ang"), ("öknen", "oken"), ("öken", "oken"), ("staden", "stad"), ("jerusalem", "stad"),
    ("templet", "tempel"), ("tabernaklet", "tabernakel"), ("uppenbarelsetältet", "tabernakel"), ("tälthyddan", "tabernakel"), ("sinai", "sinai"), ("horeb", "sinai"), ("jordan", "jordan"), ("jordanfloden", "jordan"), ("huset", "rum"), ("hus", "rum"), ("tältet", "ang"), ("berget", "berg"), ("havet", "hav"), ("floden", "ang"), ("arken", "ang"),
    ("båten", "sjo"), ("synagogan", "rum"), ("åkern", "aker"), ("fältet", "aker"), ("marken", "ang"), ("fälten", "aker"), ("betesmarken", "ang"), ("vingården", "vingard"), ("vingård", "vingard"), ("sjön", "galilee"), ("genesarets", "galilee"), ("grav", "grotta"), ("graven", "grotta"),
];
/// tid ur ord i texten
pub const TIDSORD: &[(&str, &str)] = &[("kväll", "kvall"), ("natt", "natt"), ("natten", "natt"), ("mörker", "natt"), ("mörkret", "natt"), ("morgon", "morgon"), ("svalkades", "kvall")];

/// Roller som kan tala eller tilltalas när inget namn står: (ord i texten, id i serien, figurbeskrivning, pronomen).
/// Plural (pronomen "de") ritas som en grupp om tre.
pub const ROLLER: &[(&str, &str, &str, &str)] = &[
    ("kungen", "Kungen", "kung, krona", "han"), ("drottningen", "Drottningen", "kvinna, krona", "hon"),
    ("farao", "Farao", "kung, krona", "han"), ("profeten", "Profeten", "man, gammal, skägg", "han"),
    ("prästen", "Prästen", "man, vit tunika, vit huvudduk, skägg", "han"), ("översteprästen", "Översteprästen", "man, vit tunika, blå mantel, vit huvudduk, skägg", "han"),
    ("ängeln", "Ängeln", "man, vit tunika, barhuvad", "han"), ("herrens ängel", "Ängeln", "man, vit tunika, barhuvad", "han"),
    ("kvinnan", "Kvinnan", "kvinna", "hon"), ("mannen", "Mannen", "man", "han"), ("tjänaren", "Tjänaren", "man", "han"),
    ("tjänarinnan", "Tjänarinnan", "kvinna", "hon"), ("herden", "Herden", "man, herde", "han"), ("hövitsmannen", "Hövitsmannen", "man, röd mantel", "han"),
    ("budbäraren", "Budbäraren", "man", "han"), ("gudsmannen", "Gudsmannen", "man, gammal, skägg", "han"), ("siaren", "Siaren", "man, gammal, skägg", "han"),
    ("folket", "Folket", "man", "de"), ("männen", "Männen", "man", "de"), ("kvinnorna", "Kvinnorna", "kvinna", "de"),
    ("lärjungarna", "Lärjungarna", "man, sand tunika", "de"), ("fariséerna", "Fariséerna", "man, svart mantel, skägg", "de"),
    ("de skriftlärda", "De skriftlärda", "man, gammal, skägg", "de"), ("översteprästerna", "Översteprästerna", "man, vit tunika, skägg", "de"),
    ("de äldste", "De äldste", "man, gammal, skägg", "de"), ("soldaterna", "Soldaterna", "man, röd tunika", "de"), ("bröderna", "Bröderna", "man", "de"),
    ("judarna", "Judarna", "man", "de"), ("israels barn", "Israels barn", "man", "de"), ("hela folket", "Folket", "man", "de"), ("skaran", "Folket", "man", "de"),
    ("tjänarna", "Tjänarna", "man", "de"), ("vakterna", "Vakterna", "man, röd tunika", "de"), ("herdarna", "Herdarna", "man, herde", "de"), ("herdar", "Herdarna", "man, herde", "de"),
    ("lärjungar", "Lärjungarna", "man, sand tunika", "de"), ("präster", "Prästerna", "man, vit tunika, vit huvudduk, skägg", "de"), ("prästerna", "Prästerna", "man, vit tunika, vit huvudduk, skägg", "de"),
    ("soldater", "Soldaterna", "man, röd tunika", "de"),
    ("filistéerna", "Filistéerna", "man, röd tunika, skägg", "de"), ("filisteerna", "Filistéerna", "man, röd tunika, skägg", "de"), ("israeliterna", "Israeliterna", "man, sand tunika", "de"),
    ("israels män", "Israeliterna", "man, sand tunika", "de"), ("egyptierna", "Egyptierna", "man, vit tunika, barhuvad", "de"), ("amalekiterna", "Amalekiterna", "man, svart mantel", "de"),
    ("hären", "Soldaterna", "man, röd tunika", "de"), ("härarna", "Soldaterna", "man, röd tunika", "de"), ("härar", "Soldaterna", "man, röd tunika", "de"), ("kaldéerna", "Kaldéerna", "man, lila mantel, skägg", "de"), ("vise män", "De vise männen", "man, lila mantel, skägg", "de"), ("de vise männen", "De vise männen", "man, lila mantel, skägg", "de"),
];
