//! Verbtabellen (frö): varje verb i Bibelns berättelse → vad det betyder (KJV-ordet, för att kunna jämföra
//! med King James Version när betydelsen är oklar) och vad det blir i spelet (en handling ur en fast uppsättning).
//! Regin tar subjekt och objekt ur satsen; tabellen säger bara vad som händer.
//! Läggs till här – aldrig som specialfall i koden. Kontrolleras av gen/ordlista.rs (täckning) och regi (alla handlingar finns).

/// Spelets handlingar (sluten uppsättning – motorn kan alla)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gor {
    // tal och uppmärksamhet
    TalaTill,   // vänder sig mot objektet och talar (gest)
    Befalla,    // befaller (arm lyft, sträng min)
    Peka,       // visar/pekar
    Lyssna,     // vänder sig mot den som talar, stilla
    Ropa,       // ropar/skriker (huvudet bakåt, armarna ut)
    Undervisa,  // talar med gest, åhörarna sätter sig
    // rörelse
    Ga,         // går (bort från platsen eller vidare)
    Komma,      // kommer till objektet/fokus
    GaBort,     // lämnar bilden
    Folja,      // följer objektet
    Springa,    // springer till objektet
    Fly,        // flyr från objektet
    Samlas,     // samlas kring fokus
    KlivaI,     // kliver i båten
    KlivaUr,    // kliver ur båten
    Fara,       // far med båt
    // kroppsställning
    Sitta, Ligga, Sta, ResaSig, Knaboja, Falla, Sova, Vakna,
    // känslor (ansikte och hållning)
    Radd, Glad, Grata, Forundrad, Arg,
    // händer och saker
    Rora,       // rör vid objektet (går fram, sträcker ut handen)
    Bota,       // rör vid och ljus (helande)
    Ge, Ta, Bara, Kasta, Bryta, Ata, Dricka, Skriva, Lasa,
    // mellan människor
    Gripa,      // griper tag i objektet
    Binda, Sla, Doda, Kyssa, Omfamna, Tvatta, Dopa, Smorja,
    // bön och tillbedjan
    Be,         // ber (knäböjer, händerna knäppta) – "bad" i betydelsen be till Gud
    Bedja,      // ber någon om något (vädjande gest)
    Tillbe,     // faller ner och tillber
    Valsigna,   // välsignar (händerna lyfta)
    // inget synligt: tanke, vetande, känsla inuti (ger ändå ansiktsuttryck/lyssnande)
    Tanka,
}

pub struct Verb { pub former: &'static [&'static str], pub kjv: &'static str, pub gor: Gor }

macro_rules! v { ($g:ident, $kjv:expr, [$($f:expr),* $(,)?]) => { Verb { former: &[$($f),*], kjv: $kjv, gor: Gor::$g } }; }

pub const VERB: &[Verb] = &[
    // ---- tal ----
    v!(TalaTill, "said / spake", ["sa", "sade", "säger", "säga", "sagt", "talade", "talar", "tala", "talat", "sades"]),
    v!(TalaTill, "answered", ["svarade", "svarar", "svara", "svarat"]),
    v!(TalaTill, "asked", ["frågade", "frågar", "fråga", "frågat"]),
    v!(TalaTill, "told / declared", ["berättade", "berätta", "berättar", "förklarade", "förklara", "förkunnade", "förkunna", "förkunnar", "kungjorde"]),
    v!(TalaTill, "exhorted / besought", ["förmanade", "förmanar", "förmana", "uppmanade", "uppmanar", "uppmana", "tröstade", "tröstar", "trösta"]),
    v!(TalaTill, "saluted / greeted", ["hälsade", "hälsar", "hälsa"]),
    v!(TalaTill, "testified / witnessed", ["vittnade", "vittnar", "vittna", "betygade", "bekände", "bekänna", "bekänner"]),
    v!(TalaTill, "called / named", ["kallade", "kallar", "kalla", "kallat"]),
    v!(TalaTill, "sent", ["sände", "sänder", "sända", "sänt", "skickade", "skickar", "skicka", "skickat"]),
    v!(TalaTill, "prophesied", ["profeterade", "profetera", "profeterar"]),
    v!(TalaTill, "judged / condemned", ["dömde", "dömer", "döma", "fördömde", "anklagade", "anklagar", "anklaga"]),
    v!(TalaTill, "rebuked", ["tillrättavisade", "tillrättavisa", "varnade", "varnar", "varna"]),
    v!(TalaTill, "reasoned / disputed", ["diskuterade", "samtalade", "samtalar", "tvistade", "överlade", "resonerade"]),
    v!(TalaTill, "swore / cursed", ["svor", "förbannade", "hädade", "hädar"]),
    v!(Undervisa, "taught", ["undervisade", "undervisa", "undervisar", "lärde"]),
    v!(Undervisa, "preached", ["predikade", "predika", "predikar", "predikat"]),
    v!(Befalla, "commanded / charged", ["befallde", "befaller", "befalla", "befallt", "förbjöd", "förbjuda", "bjöd"]),
    v!(Ropa, "cried / shouted", ["ropade", "ropar", "ropa", "ropat", "skrek", "skriker", "skrika", "jublade", "jublar"]),
    // ---- uppmärksamhet och tanke ----
    v!(Lyssna, "heard / understood", ["hörde", "hör", "höra", "hört", "lyssnade", "lyssnar", "lyssna", "förstod", "förstå", "förstår", "märkte", "insåg"]),
    v!(Lyssna, "saw / beheld / looked", ["såg", "ser", "sett", "såge", "skådade", "betraktade", "blickade"]),
    v!(Lyssna, "turned", ["vände", "vänder", "vända"]),
    v!(Tanka, "knew / believed / thought", ["visste", "vet", "veta", "kände", "känner", "känna", "trodde", "tror", "tänkte", "tänker", "tänka", "mindes", "minns", "hoppas", "hoppades", "menade", "beslöt", "tvivlade"]),
    v!(Tanka, "loved", ["älskade", "älskar", "älska"]),
    v!(Tanka, "waited / tarried", ["väntade", "väntar", "vänta"]),
    // ---- rörelse ----
    v!(Komma, "came", ["kom", "komma", "kommer", "kommit", "närmade", "närmar", "anlände", "återvände", "infann"]),
    v!(Komma, "found", ["fann", "finner", "hittade", "hittar", "funnit"]),
    v!(Ga, "went / departed / walked", ["gick", "går", "gå", "gått", "vandrade", "vandrar", "vandra", "begav", "reste", "for", "farit", "drog", "färdades", "kringvandrade"]),
    v!(Ga, "sought", ["sökte", "söker", "söka"]),
    v!(GaBort, "left / forsook", ["lämnade", "lämnar", "lämna", "övergav", "övergivit", "försvann", "avlägsnade"]),
    v!(Folja, "followed", ["följde", "följer", "följa", "följt", "följdes"]),
    v!(Springa, "ran / hasted", ["sprang", "springer", "springa", "skyndade", "skyndar", "skynda", "rusade"]),
    v!(Fly, "fled", ["flydde", "flyr", "fly", "flytt"]),
    v!(Samlas, "gathered / assembled", ["samlades", "samlade", "samlas", "samla", "församlade", "församlades", "trängdes", "omringade", "flockades"]),
    v!(Fara, "sailed", ["seglade", "segla", "seglar", "rodde"]),
    v!(KlivaI, "entered (the ship)", ["embarkerade"]),
    // ---- kroppsställning ----
    v!(Sitta, "sat", ["satt", "sitter", "sitta", "satte", "sätta", "suttit"]),
    v!(Ligga, "lay / was laid", ["låg", "ligger", "ligga", "legat"]),
    v!(Ligga, "died", ["dog", "dör", "dött", "avled", "insomnade"]),
    v!(Sta, "stood / abode", ["stod", "står", "stå", "stått", "stannade", "stanna", "stannar", "bodde", "bor", "förblev", "uppehöll"]),
    v!(ResaSig, "arose / was raised", ["uppstod", "uppstå", "uppstått", "uppstår", "uppväckte", "uppväcktes", "uppväckt", "steg"]),
    v!(Knaboja, "kneeled", ["knäböjde", "knäböja", "knäböjer", "bugade", "böjde"]),
    v!(Falla, "fell", ["föll", "faller", "falla", "fallit", "snubblade"]),
    v!(Sova, "slept", ["sov", "sover", "sova", "somnade"]),
    v!(Vakna, "awoke / woke", ["vaknade", "väckte", "väcka", "väcker"]),
    // ---- känslor ----
    v!(Radd, "feared / were afraid", ["fruktade", "fruktar", "frukta", "bävade", "darrade", "förfärade", "förskräcktes", "skrämdes"]),
    v!(Glad, "rejoiced", ["gladde", "gläder", "glädjas", "glädjer", "fröjdade", "fröjdas"]),
    v!(Grata, "wept / mourned", ["grät", "gråter", "gråta", "sörjde", "sörjer", "klagade", "jämrade", "suckade"]),
    v!(Forundrad, "marvelled / were amazed", ["förundrade", "förundras", "förvånade", "förvånades", "häpnade", "häpnar", "undrade", "förbluffade"]),
    v!(Arg, "were wroth / murmured", ["vredgades", "förargade", "förargades", "harmades", "knotade", "knotar", "upprördes", "avundades"]),
    // ---- händer och saker ----
    v!(Rora, "touched / laid hands on", ["rörde", "rör", "röra", "lade", "lägger", "lägga", "lagt", "öppnade", "öppnar", "räckte", "sträckte"]),
    v!(Bota, "healed / cleansed", ["botade", "bota", "botar", "helade", "helar", "renade", "renas", "renades", "frälste"]),
    v!(Ge, "gave / delivered / served", ["gav", "ger", "ge", "gett", "givit", "överlämnade", "skänkte", "betalade", "sålde", "tjänade", "tjänar", "tjäna", "offrade", "delade"]),
    v!(Ta, "took / received / bought", ["tog", "tar", "ta", "tagit", "mottog", "köpte", "plockade"]),
    v!(Bara, "bare / carried / lifted", ["bar", "bär", "bära", "burit", "lyfte", "lyfter", "lyfta", "höll", "håller", "hålla", "födde"]),
    v!(Kasta, "cast / threw", ["kastade", "kastar", "kasta", "kastat", "slängde"]),
    v!(Bryta, "brake (bread)", ["bröt", "bryter", "bryta"]),
    v!(Ata, "did eat / supped", ["åt", "äter", "äta", "ätit", "smakade"]),
    v!(Dricka, "drank", ["drack", "dricker", "dricka", "druckit"]),
    v!(Skriva, "wrote", ["skrev", "skriver", "skriva", "skrivit"]),
    v!(Lasa, "read", ["läste", "läser", "läsa", "läst"]),
    v!(Peka, "shewed / pointed", ["visade", "visar", "pekade", "pekar"]),
    // ---- mellan människor ----
    v!(Gripa, "laid hold on / took (captive)", ["grep", "griper", "gripa", "gripit", "fångade", "häktade", "utlämnade", "förrådde"]),
    v!(Binda, "bound", ["band", "binder", "binda", "bundit"]),
    v!(Sla, "smote / scourged", ["slog", "slår", "slå", "piskade", "gisslade", "misshandlade", "spottade", "hånade", "hånar"]),
    v!(Doda, "killed / crucified / stoned", ["dödade", "dödar", "dräpte", "stenade", "korsfäste", "korsfästa", "halshögg"]),
    v!(Kyssa, "kissed", ["kysste", "kyssa", "kysser"]),
    v!(Omfamna, "embraced", ["omfamnade", "omfamnar", "föll honom om halsen"]),
    v!(Tvatta, "washed", ["tvättade", "tvätta", "tvättar"]),
    v!(Dopa, "baptized", ["döpte", "döpa", "döper", "döptes", "döpts", "döpt"]),
    v!(Smorja, "anointed", ["smorde", "smörja", "smort"]),
    // ---- bön och tillbedjan ----
    v!(Bedja, "besought / prayed (asked)", ["bad", "ber", "be", "bett", "bönföll", "vädjade"]),
    v!(Be, "prayed / fasted", ["fastade", "fasta", "fastar"]),
    v!(Tillbe, "worshipped", ["tillbad", "tillber", "tillbe"]),
    // ---- de vanligaste handlingarna som saknades (2026-12-16, examples/verbluckor.rs: "vad folk sa och vad de gjorde
    //      … när de strider, då skulle det bli ett krig") – till rörelser som redan finns; strid utan blod ----
    v!(Sla, "fought / besieged / took / destroyed", ["stred", "strida", "strider", "stridit", "belägrade", "belägra", "intog", "inta", "intagit", "besegrade", "besegra", "förstörde", "förstöra", "förintade", "förinta", "krigade", "kriga", "anföll", "anfalla", "anfallit"]),
    v!(Springa, "pursued / chased", ["förföljde", "förfölja", "förföljer", "jagade", "jaga", "jagar"]),
    v!(Falla, "fell in battle", ["stupade", "stupa", "stupat"]),
    v!(Ga, "led / brought / fetched", ["förde", "föra", "fört", "ledde", "leda", "lett", "hämtade", "hämta", "hämtat"]),
    v!(Komma, "met / reached", ["mötte", "möta", "mött", "träffade", "nådde", "nå"]),
    v!(Bara, "built / worked / buried / dug", ["byggde", "bygga", "byggt", "arbetade", "arbeta", "begravde", "begrava", "begravt", "grävde", "gräva"]),
    v!(Ge, "set / placed / covered", ["ställde", "ställa", "placerade", "täckte", "täcka"]),
    v!(Peka, "numbered", ["mönstrade", "mönstra", "räknade", "räkna"]),
    v!(Ta, "weighed / hid / slaughtered", ["vägde", "gömde", "gömma", "slaktade", "slakta"]),
    v!(Sitta, "rested", ["vilade", "vila"]),
    v!(Befalla, "drove out", ["drev", "driva", "fördrev", "fördriva"]),
    // ---- andra omgången (2026-12-16, "fortsätt med verben"): svansen ur ut/verb/LUCKOR.md, bara det man kan se.
    // Utelämnade för att de också är andra ord: "rädda" (de blev rädda), "fäste" (borg), "rymde" (kärlet rymde), "plåga" (en plåga). ----
    // ---- tredje omgången (2026-12-17): det som syns längst ner på arbetslistan ----
    v!(Fara, "set sail", ["avseglade", "avsegla"]),
    v!(Ga, "drove (a chariot)", ["körde", "köra"]),
    v!(Springa, "rushed", ["störtade", "störta"]),
    v!(Samlas, "thronged / streamed", ["strömmade", "trängde", "tränga"]),
    v!(Sta, "kept watch / lingered", ["vaktade", "vakta", "dröjde", "dröja"]),
    v!(Ge, "sprinkled / shut / overlaid", ["stänkte", "stänka", "stängde", "stänga", "övertäckte", "övertäcka"]),
    v!(Ropa, "played (an instrument)", ["spelade", "spela"]),
    v!(Sla, "hewed / struck / crushed / oppressed", ["högg", "hugga", "huggit", "stötte", "stöta", "stack", "sticka", "krossade", "krossa", "plågade"]),
    v!(Bryta, "tore / cut", ["rev", "riva", "rivit", "skar", "skära", "skurit"]),
    v!(Ropa, "blew (the trumpet) / sang", ["blåste", "blåsa", "sjöng", "sjunga", "sjungit"]),
    v!(Kasta, "shot", ["sköt", "skjuta", "skjutit"]),
    v!(Ge, "kindled / spread / fastened / released", ["tände", "tända", "bredde", "breda", "fästa", "släppte", "släppa", "hängde", "hänga"]),
    v!(Gripa, "seized / rescued / freed", ["ryckte", "rycka", "räddade", "befriade", "befria"]),
    v!(Rora, "helped", ["hjälpte", "hjälpa", "hjälpt"]),
    v!(Ta, "armed / measured", ["beväpnade", "beväpna", "rustade", "rusta", "mätte", "mäta"]),
    v!(Bara, "lifted up", ["höjde", "höja"]),
    v!(Lyssna, "looked", ["tittade", "titta"]),
    v!(Sova, "dreamed", ["drömde", "drömma"]),
    v!(Radd, "shook / trembled", ["skakade", "skaka", "darrade", "darra", "bävade", "bäva"]),
    v!(Arg, "hated", ["hatade", "hata"]),
    v!(Befalla, "oppressed", ["förtryckte", "förtrycka"]),
    v!(Komma, "stepped forth", ["trädde", "träda"]),
    v!(Sitta, "settled", ["bosatte", "bosätta"]),
    v!(Ga, "rode / turned aside", ["red", "rida", "ridit", "vek", "vika"]),
    v!(Valsigna, "blessed / praised / gave thanks", ["välsignade", "välsigna", "välsignar", "prisade", "prisar", "prisa", "lovprisade", "tackade", "tackar", "tacka", "ärade", "äras"]),
];

/// Slår upp en ordform (gemener)
pub fn sla_upp(ord: &str) -> Option<&'static Verb> { VERB.iter().find(|v| v.former.contains(&ord)) }
