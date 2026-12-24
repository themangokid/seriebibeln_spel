//! Spelbara stunder i hela Bibeln: några få mallar, var och en med orden i texten som väcker den. Generatorn
//! (gen/nivaer.rs) läser hela bibeltexten och skriver ut var mallarna passar; spelet bygger nivån ur mallen,
//! platsen och figurerna i takten. Spelet ändrar aldrig utgången: nivån är en paus i takten, texten går vidare
//! när målet är nått (eller när man trycker Nästa).

/// hur nivån spelas: nå en plats, eller bära saker dit
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Satt { Na, Bara }

pub struct Mall {
    pub namn: &'static str,
    pub satt: Satt,
    /// målet som det står för spelaren
    pub mal: &'static str,
    /// ord i versen (gemener, ordbörjan) som väcker mallen
    pub ord: &'static [&'static str],
    /// sakerna att bära (Satt::Bara), och hur många
    pub sak: &'static str, pub antal: u8,
    /// vakter: står man upp nära en vakt (3 m) börjar man om – huka eller ligg och smyg förbi
    pub vakter: bool,
    /// meter till målet (åt höger)
    pub langd: f32,
    /// bara i dessa kapitel (tomt = hela Bibeln)
    pub kapitel: &'static [(&'static str, u32)],
    /// klätterbygget (Mark 2:1-4): stenblock, en låda, ett hus med platt tak och en trappa, folket framför dörren; målet är uppe på taket
    pub bygge: bool,
    /// nivån spelas utomhus på den här platsen ("" = där takten är)
    pub plats: &'static str,
}

pub const MALLAR: &[Mall] = &[
    // Mark 2:4 "tog de bort taket": upp på taket via stenblock och en låda (huka och hoppa för det högsta steget). Test: ett kapitel.
    Mall { namn: "klättra", satt: Satt::Bara, mal: "Folket står för dörren. Bär bädden (E) upp på taket: trappan till höger, eller hoppa (J, huka C)", ord: &["taket"], sak: "bädd", antal: 1, vakter: false, langd: 12.0, kapitel: &[("MRK", 2)], bygge: true, plats: "stad" },
    Mall { namn: "vandra", satt: Satt::Na, mal: "Gå till målet", ord: &["gav sig i väg", "vandrade till", "vandrade genom", "drog vidare", "drog upp till", "drog ner till", "reste till", "gick upp till", "gick ner till", "begav sig"], sak: "", antal: 0, vakter: false, langd: 28.0, kapitel: &[], bygge: false, plats: "" },
    Mall { namn: "fly", satt: Satt::Na, mal: "Fly undan – spring till målet", ord: &["flydde", "flyr", "fly till", "rymde"], sak: "", antal: 0, vakter: false, langd: 34.0, kapitel: &[], bygge: false, plats: "" },
    Mall { namn: "smyga", satt: Satt::Na, mal: "Smyg förbi vakterna (huka: C, ligg: Z)", ord: &["i hemlighet", "smög", "vakterna", "väktarna", "spejare", "spejarna"], sak: "", antal: 0, vakter: true, langd: 30.0, kapitel: &[], bygge: false, plats: "" },
    Mall { namn: "följa", satt: Satt::Na, mal: "Följ efter", ord: &["följde honom", "följde efter", "följ mig", "följde jesus"], sak: "", antal: 0, vakter: false, langd: 22.0, kapitel: &[], bygge: false, plats: "" },
    Mall { namn: "samla", satt: Satt::Bara, mal: "Samla och bär till målet (E)", ord: &["samlade", "plockade", "samla in", "skördade", "fyllde tolv korgar", "fyllde korgar"], sak: "korg", antal: 4, vakter: false, langd: 10.0, kapitel: &[], bygge: false, plats: "" },
    Mall { namn: "bära", satt: Satt::Bara, mal: "Bär sakerna till målet (E)", ord: &["bar fram", "bar dit", "bar ut", "bar in", "bar upp", "hämtade vatten", "bar vatten", "bar stenar"], sak: "kruka", antal: 3, vakter: false, langd: 10.0, kapitel: &[], bygge: false, plats: "" },
    Mall { namn: "bygga", satt: Satt::Bara, mal: "Bär stenarna till bygget (E)", ord: &["byggde ett altare", "byggde där ett altare", "byggde staden", "byggde upp", "byggde huset", "byggde muren", "reste ett altare", "murarna", "muren", "lade grunden"], sak: "sten", antal: 5, vakter: false, langd: 9.0, kapitel: &[], bygge: false, plats: "" },
    // banorna ur text (övningsbanorna, redigeraren): bara upp till flaggan; inga ord, så den väcks aldrig av en vers
    Mall { namn: "taken", satt: Satt::Na, mal: "Upp på taket! Hoppa på stenarna (mellanslag/J), huka först (C) för högre hopp", ord: &[], sak: "", antal: 0, vakter: false, langd: 12.0, kapitel: &[], bygge: false, plats: "stad" },
];

/// böcker som inte är berättelse (poesi, profetior i tal, brev): inga nivåer där tills vidare
pub const INTE: &[&str] = &["JOB", "PSA", "PRO", "ECC", "SNG", "LAM", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", /* 2026-12-23: profeternas tal och synerna */ "ISA", "EZK", "HOS", "JOL", "AMO", "OBA", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL", "REV"];

/// passar uppdraget i versen? (2026-12-23, inte evangelierna) Mallen, orden där något av dem måste stå i versen, och orden som inte får stå där:
/// "samlade" är oftast folk som samlas (ingen korg att bära), "muren" nämns ofta utan att någon bygger, och "fly" i ett tal är inget som händer
pub const PASSAR: &[(&str, &[&str], &[&str])] = &[
    ("samla", &["manna", "säd", "ax", "frukt", "ved", "kvistar", "silver", "guld", "smulor", "stenar", "strå", "halm", "vaktlar", "bröd", "druvor", "olja", "örter", "hö", "skörda", "plocka", "byte"], &["samlade sig", "samlades", "samlade folket", "samlade alla", "samlade israel"]),
    ("bygga", &["bygg", "reste ett altare", "lade grunden", "lade sten"], &["byggde inte"]),
    ("fly", &["flydde", "rymde"], &["fåglar", "flydde inte"]),
    ("bära", &[], &["bar honom", "bar henne", "bar fram honom", "döda", "kroppen"]),
    ("följa", &["följde"], &["följde inte", "herren", "gudar"]),
];

/// ställen som tagits bort för hand (bok, kapitel, vers) – en rad här räcker, generatorn hoppar över dem
pub const STRUKNA: &[(&str, u32, u32)] = &[("GEN", 4, 3), ("GEN", 14, 18), ("GEN", 27, 31), ("GEN", 27, 33), ("JOS", 2, 1), ("JDG", 7, 19), ("JDG", 7, 21), ("1KI", 17, 19), ("1KI", 18, 45), ("NUM", 22, 22), ("EXO", 14, 27), ("NUM", 16, 25), ("NUM", 16, 34), /* scenerna är lästa för hand och går inte att spela så */ ("GEN", 12, 4), ("GEN", 12, 5), ("GEN", 12, 7), ("EXO", 24, 4), ("DEU", 27, 15), ("DEU", 27, 24) /* lästa för hand: figuren "Du" tog bilden från Abram och Mose */, ("ACT", 7, 41) /* offret till kalven, i Stefanus tal */, ("EXO", 32, 6) /* offret till guldkalven ska ingen spela */, ("GEN", 19, 26) /* "följ efter" när Lots hustru blir en saltstod */];

/// samma mall väcks inte igen förrän så här många verser senare (en nivå per stund, inte per vers)
pub const AVSTAND: u32 = 6;
