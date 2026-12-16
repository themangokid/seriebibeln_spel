// Reglerna för läget över tiden (examples/lage.rs) – en tabell att läsa och ändra (2026-12-16: "se över hela verktyget och
// kritisera det och gör det bättre"). Verktyget ger bara förslag; spelet ändras inte av det. Orden är svenska ord i vår text,
// gemener. Ändras en regel ska facit nedan fortfarande hålla.

/// ord som sätter någon i fängelse (före ordet "fängelse…" i satsen)
pub const IN_I_FANGELSE: &[&str] = &["satt", "sattes", "satte", "kastade", "kastades", "kastat", "satts", "låg", "hölls", "fängslade", "fängslades", "fängslad", "fängslat", "sitter", "spärrades", "spärrade", "kasta", "sätta", "förvarades", "bevakades"];
/// ord som tar någon ut ur fängelset (med "ur"/"från" + fängelse…, eller om den fängslade nämns i satsen)
pub const UT_UR_FANGELSE: &[&str] = &["ur", "släpptes", "släppte", "frigiven", "befriade", "befriades", "lösgjordes", "flydde"];
/// den fängslade går ut: "Petrus gick ut och följde honom" (Apg 12:9) – verbet följt av "ut"
pub const GICK_UT: &[&str] = &["gick", "kom", "fördes", "förde", "togs", "drogs"];
/// dödsord där den döde är subjekt ("Mose dog")
pub const DOG: &[&str] = &["dog", "avled", "dödades", "halshöggs", "stenades", "dödad", "dött"];
/// dödsord där den döde är objekt ("han dödade Jakob", "lät halshugga Johannes", "halshögg honom")
pub const DODADE: &[&str] = &["halshögg", "dödade", "stenade", "dräpte", "halshugga", "döda", "stena"];
/// grundformer som också är annat ("de döda") – bara efter "lät"
pub const BARA_EFTER_LAT: &[&str] = &["döda", "stena", "halshugga"];
/// uppståndelse och liv igen: läget "död" upphör ("Jesus hade uppstått", "Lasaros kom ut")
pub const LEVANDE: &[&str] = &["uppstod", "uppstått", "uppstånden", "uppväcktes", "uppväckte", "uppväckt", "levande"];
/// "gav upp andan" (Mark 15:37) – två ord
pub const GAV_UPP_ANDAN: (&str, &str) = ("upp", "andan");
/// en scen med syn eller uppenbarelse: en död kan synas (Mose och Elia, Mark 9:4; Samuel, 1 Sam 28)
pub const SYN: &[&str] = &["syn", "synen", "visade sig", "uppenbarade sig", "i en dröm", "såg i drömmen"];
/// en scen med kroppen: den döde är där som kropp (begravningen)
pub const KROPP: &[&str] = &["kroppen", "kropp", "liket", "begravde", "graven", "lade honom"];
/// en tillbakablick förklarar något som redan hänt
pub const TILLBAKA: &[&str] = &["hade nämligen", "hade låtit", "hade själv"];
/// titlar, folk och länder är ingen enskild person – deras läge följs aldrig
pub const ALLMANNA: &[&str] = &["Folket", "Mannen", "Kvinnan", "Kungen", "Drottningen", "Prästen", "Profeten", "Israel", "Juda", "Egypten", "Efraim", "Edom", "Moab", "Assur", "Babel", "Aram", "Kungens tjänare", "Tjänaren", "Ängeln", "Officeren", "Soldaterna", "Vakten", "Domaren"];

/// Facit: vad verktyget ska komma fram till i en viss vers – (vers, roll, väntat, krav).
/// väntat: "fangslad", "fri", "dod", "levande" eller "ingen" (ingen händelse för rollen i versen).
/// krav = true: kedjan fäller om det inte håller; false: ett mål som mäts och visas.
pub const FACIT: &[(&str, &str, &str, bool)] = &[
    ("MRK 1:14", "Johannes döparen", "fangslad", true),   // "sedan Johannes hade blivit satt i fängelse"
    ("MAT 4:12", "Jesus", "ingen", true),                 // "när Jesus hörde att Johannes …" – Jesus sätts inte i fängelse
    ("2CH 16:10", "Asa", "ingen", true),                  // "Asa … satte honom i fängelse" – Asa är den som sätter
    ("MAT 14:10", "Johannes döparen", "dod", true),       // "lät halshugga Johannes i fängelset"
    ("DEU 34:5", "Mose", "dod", true),                    // "Mose dog där"
    ("ACT 12:2", "Jakob", "dod", true),                   // "han dödade Jakob"
    ("GEN 41:14", "Josef", "fri", true),                  // "hämtade honom ur fängelsehålan"
    ("MRK 15:44", "Pilatus", "ingen", true),              // "förvånad över att han redan var död" – inte Pilatus
    ("1CH 1:49", "Saul", "ingen", true),                  // kungalängd: en annan Saul
    ("2SA 3:30", "Joab", "ingen", true),                  // "Så dödade Joab … Abner" – Joab dör inte
    ("ACT 4:2", "Jesus", "ingen", true),                  // "uppståndelsen från de döda"
    ("MRK 6:27", "Johannes döparen", "dod", false),       // "halshögg honom i fängelset" – pronomen
    ("ACT 12:9", "Petrus", "fri", false),                 // "Petrus gick ut och följde honom"
    ("MRK 15:37", "Jesus", "dod", false),                 // "gav upp andan"
    ("MRK 16:9", "Jesus", "levande", false),              // "när Jesus hade uppstått"
    ("2SA 3:27", "Abner", "dod", false),                  // "stack honom i magen så att han dog"
    ("JHN 11:44", "Lasaros", "levande", false),           // "den döde kom ut"
];
