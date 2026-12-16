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
pub const ALLMANNA: &[&str] = &["Folket", "Mannen", "Kvinnan", "Kungen", "Drottningen", "Prästen", "Profeten", "Israel", "Juda", "Egypten", "Efraim", "Edom", "Moab", "Assur", "Babel", "Aram", "Kungens tjänare", "Tjänaren", "Ängeln", "Officeren", "Soldaterna", "Vakten", "Domaren", "Israels barn", "Hären"];
/// ord före ett namn som gör namnet till något annat än subjekt ("ryktet om Salomo, kom hon", "började med Stefanus, kom")
pub const PREPOSITION: &[&str] = &["med", "om", "till", "för", "av", "hos", "mot", "från", "åt", "efter", "på", "i", "över", "under", "genom", "vid", "ur", "kring", "inför", "bland"];
/// nekande mellan verbet och målet: "Samuel kom inte till Gilgal" (1 Sam 13:8)
pub const NEJ: &[&str] = &["inte", "icke", "aldrig", "ej"];
/// ord med stor bokstav som inte är någon okänd person
pub const INTE_PERSON: &[&str] = &["herren", "herrens", "gud", "guds", "ande", "andens", "anden", "israel", "israels", "juda", "judas", "jag"];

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

// ---- var folk är och vart de går (2026-12-16: "låt verktyget också följa var folk är och vart de går … bara som förslag") ----

/// verb för att resa eller gå någonstans; målet står efter "till" ("Abram drog ner till Egypten", "gick han ner till Kapernaum")
pub const RESA: &[&str] = &["gick", "kom", "drog", "for", "reste", "vände", "återvände", "flydde", "begav", "seglade", "vandrade", "färdades", "tågade", "återkom", "flyttade", "red", "kommit", "gått", "dragit", "farit", "rest", "återvänt", "flytt", "begett", "steg", "skyndade", "sprang"];
/// ordet före målet
pub const TILL: &[&str] = &["till"];
/// ord som får stå mellan "till" och platsen ("till staden Samaria", "till landet Moab")
pub const FORE_PLATS: &[&str] = &["staden", "landet", "byn", "berget", "öknen", "trakten", "området", "en", "ett", "stad", "by", "i", "davids", "som", "heter", "kallas"];
/// ord mellan verbet och namnet i omvänd ordföljd ("begav sig också Josef", Luk 2:4)
pub const MELLAN_VERB_NAMN: &[&str] = &["sig", "också", "nu", "då", "åter", "själv"];
/// bisats före huvudsatsen: "Då nu Jesus hörde … vände han tillbaka" (Matt 4:12) – "han" är bisatsens subjekt
pub const BISATS: &[&str] = &["när", "då", "sedan", "efter", "eftersom"];
/// ord som avslutar sökningen efter målet: en ny sats eller handling har börjat
pub const STOPP: &[&str] = &["och", "men", "som", "där", "när", "då", "för", "eftersom", "att", "så"];
/// ord direkt före verbet som gör att namnet efter verbet är den som går ("Så gick Petrus", "Sedan kom Jesus")
pub const INLEDNING: &[&str] = &["så", "då", "sedan", "därefter", "nu", "därifrån", "och", "men", "därför", "senare", "efter", "dagen"];
/// ord mellan namnet och verbet som gör att namnet inte är den som går ("Herodes sände dem till Betlehem")
pub const INTE_SJALV: &[&str] = &["lät", "sände", "skickade", "befallde", "sänt", "skickat", "bad"];
/// avstånd (km) då två orter säger emot varandra: två städer / när en av dem är ett landområde (vars punkt är dess mitt)
pub const AVSTAND_STAD: f64 = 25.0;
pub const AVSTAND_OMRADE: f64 = 150.0;

/// Facit för resorna: (vers, roll, väntad plats eller "ingen", krav)
pub const FACIT_RESOR: &[(&str, &str, &str, bool)] = &[
    ("GEN 12:10", "Abraham", "Egypten", true),      // "Abram drog ner till Egypten"
    ("MAT 2:14", "Josef", "Egypten", true),         // "drog bort till Egypten" – Josef, Marias man
    ("JHN 2:12", "Jesus", "Kapernaum", true),       // "gick han ner till Kapernaum"
    ("MRK 11:11", "Jesus", "Jerusalem", true),      // "Jesus kom in i Jerusalem"
    ("MAT 2:8", "Herodes den store", "ingen", true), // "sände dem till Betlehem" – Herodes går inte själv
    ("2CH 14:9", "Asa", "ingen", true),            // "etiopiern Sera … han kom till Maresa" – Sera, inte Asa
    ("1SA 13:8", "Samuel", "ingen", true),          // "Samuel kom inte till Gilgal"
    ("2CH 9:1", "Salomo", "ingen", true),           // "ryktet om Salomo, kom hon till Jerusalem" – drottningen
    ("ACT 11:19", "Stefanus", "ingen", true),       // "förföljelsen som började med Stefanus, kom ända till Fenicien"
    ("GEN 28:10", "Jakob", "Haran", true),          // "Jakob lämnade Beer-Seba och begav sig till Haran" – Seba är ingen person här
    ("ACT 9:26", "Paulus", "Jerusalem", false),     // "När Saulus kom till Jerusalem"
    ("RUT 1:22", "Noomi", "Betlehem", false),       // "Noomi och hennes sonhustru Rut … kom tillbaka … till Betlehem"
    ("ACT 8:5", "Filippus evangelisten", "Samaria", true), // "Filippus kom ner till en stad i Samarien" – evangelisten, inte aposteln
    ("MAT 4:12", "Jesus", "Galileen", true),       // "drog han sig undan till Galileen"
    ("LUK 2:4", "Josef", "Betlehem", true),        // "gick upp från Galileen … till Davids stad, som heter Betlehem"
];
