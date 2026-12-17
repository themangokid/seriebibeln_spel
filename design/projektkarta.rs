// Fröt till projektkartan (2026-12-16: "gör en hemsida som jag kan redigera och anteckna på … allting ska vara
// representerat … visa hur mycket som är klart och inte klart och vad som borde göras … ge mig äldre prompts").
// Handskrivna beslut: delarna, deras läge och de frågor jag inte kan avgöra själv. Siffror och prompter läser
// gen/projektkarta.rs ur rapporterna och LOGG.md, så kartan kan göras om när projektet ändras.

/// Läge: fyra märken på hela tavlan (Klart grön, Delvis gul, Saknas/fel rosa, Fråga till dig blå)
#[derive(Clone, Copy, PartialEq)]
pub enum Lage { Klart, Delvis, Saknas }

/// en del av projektet: (namn, läge, en rad om läget, var den finns)
pub struct Del { pub namn: &'static str, pub lage: Lage, pub nu: &'static str, pub fil: &'static str }

/// raderna i kartan, uppifrån och ner: varje rad läser den ovanför
pub const RADER: &[(&str, &[Del])] = &[
    ("1. Grundsanningen (källorna)", &[
        Del { namn: "Bibeltexten", lage: Lage::Klart, nu: "31 170 verser, ordalydelsen orörd (100 %)", fil: "bibel/data/verser.tsv" },
        Del { namn: "Talarna", lage: Lage::Klart, nu: "92 % samma som vittnet i GT och NT, resten sorterat; 0 repliker utan talare", fil: "talare_ext.tsv (MACULA, TAHOT)" },
        Del { namn: "Seriens plan", lage: Lage::Klart, nu: "rättad: plats som figur 234 avgjorda, orten 753 säkra och 468 märkta osäkra", fil: "bibel/manus/bocker" },
        Del { namn: "Bibeldatan (vittnen)", lage: Lage::Klart, nu: "fem vittnen + BibleData: 3 009 personer, 7 923 titlar, släktskap", fil: "spel/lib/bibeldata.sqlite" },
        Del { namn: "Personer och namnbyten", lage: Lage::Klart, nu: "en figur per person, BibleData fyller luckor; tvetydiga verser 72 → 13", fil: "lib/personer.tsv, design/namnbyten.rs" },
        Del { namn: "Föremålsregistret", lage: Lage::Klart, nu: "kön tom: alla 1 171 okända ord klassade; 765 typer hittade", fil: "gen/foremal.rs, design/foremal.rs" },
    ]),
    ("2. Besluten per vers (vem, var, när, vad)", &[
        Del { namn: "Manus", lage: Lage::Klart, nu: "texten delad i berättare/repliker + planen per vers, 66 böcker", fil: "src/las.rs, ut/manus/BOK.js" },
        Del { namn: "Regissören", lage: Lage::Delvis, nu: "vem gör vad: säkert i 6 713 verb (namn vid verbet 838, han/hon/de där bara en kan avses 241, talardatan 5 634); 11 256 gissas fortfarande – syns i registret", fil: "src/regi.rs" },
        Del { namn: "Tid och rörelse", lage: Lage::Delvis, nu: "resor spelas: den som texten låter resa (namnet entydigt) kommer gående in från vänster i nya scenen, kameran följer (39 verser); tiden på dygnet ur texten där den sägs (196 verser, ärvs i scenen), annars planen", fil: "spel/src/regi.rs resenarer_i, H::Anlander" },
        Del { namn: "Versregistret", lage: Lage::Delvis, nu: "steg 1–4 av 8: kvitto per värde, bevisat lika med spelet, bokstav för bokstav; ordningen texten → data → plan → arv för plats, ort, tid och vem som gör vad; vad (handlingarna) per vers", fil: "spel/examples/register.rs, spel/register/BOK.tsv" },
    ]),
    ("3. Spelet (världen som ritas)", &[
        Del { namn: "Världen och fysiken", lage: Lage::Klart, nu: "Rapier; alla böcker provas i rotation; klätterövningen klaras igen (felet satt i provet, inte fysiken)", fil: "spel/src/varld.rs (Rapier)" },
        Del { namn: "Figurerna och rörelserna", lage: Lage::Delvis, nu: "skelett, 13+ rörelser, kläder per roll; ropbubblor där texten säger att någon ropar (16 dec); titta åt håll och skor saknas", fil: "src/rigg.rs, src/utseende.rs" },
        Del { namn: "Miljöer och föremål", lage: Lage::Delvis, nu: "26 platstyper, penseln, KLAD, SVG-biblioteket; 364 av ~1 000 typer", fil: "src/pensel.rs, src/saker.rs" },
        Del { namn: "Nivåer och spelbara stunder", lage: Lage::Delvis, nu: "624 stunder ur 7 mallar; få riktiga banor (Mark 2:4)", fil: "design/nivaer.rs, design/banor.rs" },
    ]),
    ("4. Ut till dig", &[
        Del { namn: "Bilden (WebGL)", lage: Lage::Klart, nu: "144 bilder/s upp till ~800 delar; budget för delar saknas", fil: "src/bild.rs, src/webgl.rs" },
        Del { namn: "Sidan och kontrollerna", lage: Lage::Delvis, nu: "meny, kapitel, karta, pekläge, figur, textstorlek; se UI-LISTA", fil: "gen/spelare.rs, UI-LISTA.md" },
        Del { namn: "Kedjan och proven", lage: Lage::Klart, nu: "57 steg, ~5 min, spärrhakar; inga dolda fel", fil: "dev/make.rs, dev/checks" },
        Del { namn: "Leverans", lage: Lage::Saknas, nu: "zip till dig; GitHub Pages och Actions inte gjorda", fil: "ut/spelet.zip" },
    ]),
];

/// pilarna mellan raderna (från rad, till rad, vad pilen bär)
pub const PILAR: &[(usize, usize, &str)] = &[(0, 1, "läses in per vers"), (1, 2, "ställer ut vem, var, vad"), (2, 3, "ritas och lämnas ut")];

/// det jag tror att jag har missat: (rubrik, förklaring med exempel, frågan till dig)
pub const MISSAT: &[(&str, &str, &str)] = &[
    ("En sanning per vers (Versregistret)",
     "Varje beslut (plats, vem som är i bild, talare, föremål) räknas fram på flera ställen. Namnfelet idag var precis det: planen sa Johannes döparen, regissören läste \"Johannes\" ur texten.",
     "Ska jag bygga Versregistret nu – en rad per vers med kvitto – och låta spelet bara läsa det?"),
    ("På plats eller bara nämnd",
     "Regissören ställer i bild den som nämns: Johannes i fängelset (Mark 1:14), döparen i Matt 17:13, \"profeterna\" ur ett citat (Mark 1:5). Granskningen: 355 scener med någon i bild utan stöd.",
     "Ska bara de som är på plats stå i bild – aldrig den som nämns i ett citat, ett minne eller en bön?"),
    ("Tid och rörelse",
     "En scen är i dag en plats. 1 Mos 10:1–13:11 blir EN scen. \"Han gick till Kapernaum\" byter bild i stället för att visa vandringen, och kameran följer inte.",
     "Ska en scen vara en händelse i tid, där resan mellan platserna spelas och kameran följer den som går?"),
    ("Orten, inte bara platssorten",
     "Spelet vet \"stad\" eller \"öken\", men inte att det är Jerusalem. 753 rätta orter ur bibeldatan används inte. Kartan och bilden hänger inte ihop.",
     "Ska varje ort ha ett eget, igenkännbart utseende som återkommer (Jerusalem ser alltid likadant ut)?"),
    ("Vem styr: texten eller spelaren",
     "Spelet går av sig självt och du kan ta en figur. Det finns inga regler för vad som händer när spelaren går iväg från berättelsen.",
     "Ska berättelsen vänta på spelaren, gå vidare utan, eller ska spelaren bara få styra i de spelbara stunderna?"),
];

/// mitt förslag på ordning framåt, med vad som talar för och emot
pub const NASTA: &[&str] = &[
    "1. **Versregistret** – en sanning per vers, granskningen läser det. För: tar bort hela klassen av fel som namnfelet. Emot: ~2–3 omgångar innan spelet märker skillnad.",
    "2. **På plats eller nämnd** i regissören, mätt med granskningen (355 → nära 0). För: syns direkt i varje bok.",
    "3. **Tid och rörelse**: resor som spelas, kameran följer. För: det du saknar mest. Emot: kräver 1 och 2 först, annars spelas fel resor.",
    "Alternativ: fortsätt med gränssnittet (UI-LISTA) först – snabbt, men felen i datan finns kvar.",
];

/// dina tolv prompter (prompter/PLAN-2027.md) och läget idag: (nr, namn, läge, kvar)
pub const PROMPTER_2027: &[(&str, &str, Lage, &str)] = &[
    ("1", "Buggar som stör läsningen", Lage::Delvis, "det mesta gjort; resten i UI-LISTA"),
    ("2", "Prestanda 120–240 fps", Lage::Klart, "144 i mätprovet; budget för delar per bild"),
    ("3", "Bibeldata offline", Lage::Klart, "BibleData (fråga först)"),
    ("4", "Film, spel eller text för varje kapitel", Lage::Saknas, "själva tabellen"),
    ("5", "Ritprompter (eget ritspråk)", Lage::Saknas, "ritprompter/"),
    ("6", "Miljöerna snyggare", Lage::Delvis, "träd med löv, moln, tegel, regn enligt texten"),
    ("7", "Figurerna", Lage::Delvis, "Jona på rygg, titta åt håll, ropbubblor"),
    ("8", "Kontroller och kamera", Lage::Klart, "vänster = kamera, E = använd (15 dec)"),
    ("9", "Speldesigndokument", Lage::Delvis, "samla två forskningsdokument"),
    ("10", "Testarena", Lage::Delvis, "effektscener: sand, vind, partiklar"),
    ("11", "GitHub Actions", Lage::Saknas, "kontroll vid push"),
    ("12", "App med grafikkort", Lage::Klart, "överspelad: WebGL i webbläsaren"),
];

/// läget för en rad i loggen, när orden visar det: (ord i raden, läge, text)
pub const LOGG_LAGE: &[(&str, Lage, &str)] = &[
    ("Versregist", Lage::Saknas, "Plan, ej byggd"),
    ("350 specifika frågor", Lage::Delvis, "Väntar på dina svar"),
    ("plan för GitHub Actions", Lage::Saknas, "Plan, ej byggd"),
    ("tills användaren", Lage::Delvis, "På prov"),
    ("utanför main", Lage::Delvis, "På prov"),
    ("ångrat", Lage::Delvis, "Ångrat"),
    ("Tänk först, koda ej", Lage::Delvis, "Plan (12 prompter)"),
    ("samtal utan kod", Lage::Klart, "Samtal"),
];

/// rad 1 i detalj (2026-12-16, "fortsätt med denna nivån"): (källa, vad som är kontrollerat, siffran, vad som är kvar).
/// Siffrorna kommer ur spel/ut/kallor/KALLOR.md (spel/gen/kallor.rs) och bibeldatans rapport.
pub const KALLOR_DETALJ: &[(&str, &str, &str, &str)] = &[
    ("Bibeltexten", "ordalydelsen mot källan varje körning", "31 170 verser, 0 ändrade", "klar – versindelningen mot vittnena i ut/vittnen/VERSINDELNING.md"),
    ("Talarna", "mot vittnena, varje oenighet sorterad; tomma talare rättade (gen/talare_ratt.rs)", "92 % samma; 0 repliker utan talare", "klar – 74 osäkra visas som berättelse (lib/talare_rattelser.tsv)"),
    ("Seriens plan", "mot bibeldatan per vers; rättelser (gen/plan_ratt.rs)", "234 + 1 221 krockar avgjorda", "klar – 224 bort, 7 folket, 3 personer; 753 orter, 468 osäkra"),
    ("Bibeldatan", "Theographic, TIPNR, OpenBible, MACULA, TAHOT, BibleData", "personer 53 %, platser 16 % av verserna", "klar – BibleData i samma databas (gen/bibledata.rs)"),
    ("Personer och namnbyten", "figurerna i alla scener (granskningen) + BibleData", "samma person två gånger: 2", "klar – Matt 17 hör till rad 2 (på plats eller nämnd)"),
    ("Föremålsregistret", "varje ord, med källorna och en klass per ord", "765 typer, 37 549 omnämnanden", "klar – klasserna är Förslag tills du bekräftar (design/foremal.rs)"),
];

/// frågorna på rad 1 som bara du kan avgöra: (rubrik, vad jag hittat, frågan, mitt förslag)
pub const KALLOR_FRAGOR: &[(&str, &str, &str, &str)] = &[
    ("A. Talaren i ett citat – beslutat 16 dec",
     "När Mose säger \"Herren sa till mig: …\" räknar vittnet Gud som talare, vår data Mose (14 verser i 5 Mos; också Jesus som citerar David).",
     "Vem står vid bubblan: den som talar nu, eller den som citeras?",
     "Den som talar nu (Mose), och citatet märks inne i bubblan."),
    ("B. En plats som figur (234 verser) – beslutat 16 dec",
     "Planen har en plats som person: \"Salthavet\", \"Egyptens\". Men \"Edom drog ut mot honom\" och \"Gileads män\" är folk, och Saba i 1 Mos 10:7 är en person (3 sådana, där bibeldatan har personen i versen).",
     "Ska jag ta bort platserna, eller göra dem till folket från platsen där texten låter dem handla?",
     "Folket från platsen där texten låter dem handla, annars bort; de 3 personerna behålls."),
    ("C. Orten (1 221 krockar, 753 säkra) – beslutat 16 dec",
     "Planens ort finns inte i kapitlet i 1 221 verser; för 753 vet bibeldatan säkert rätt ort. Spelet använder inte orten än.",
     "Ska orten ur bibeldatan gälla där den är säker, och ska spelet börja visa orten?",
     "Ja, via Versregistret, med kvitto per vers."),
    ("D. BibleData som tredje vittne – beslutat 16 dec (du: använd all data)",
     "Du sa \"vänta, men fråga när vi kommer dit\". Den behövs för att skilja den som är på plats från den som bara nämns.",
     "Ska BibleData in nu?",
     "Ja – det är den källa som saknas för \"på plats eller nämnd\"."),
];

/// nästa steg just nu, kort (översikten, gen/oversikt.rs) – det som gör de gula korten gröna
pub const NASTA_NU: &[&str] = &[
    "Regissören: \"de\" och \"han\" där varken meningen före eller scenen avgör (~11 100 verb gissas) – MACULA-provet visar vilka regler som hjälper.",
    "Tid och rörelse: resor med \"de\" och att gå därifrån utan att scenen byts.",
    "Versregistret steg 6–8: vad varje scen ska ladda, en granskningssida där du skriver facit, ritkön ur registret.",
    "Spelet: figurerna (titta åt håll, skor, kläder för kungar), fler föremål från arbetslistan, fler riktiga banor.",
    "Sedan: motorn – level editor och granskning utan AI.",
];

/// den senaste omgången i siffror (översikten, \"Den här omgången\"): (vad, före, efter, enhet, bättre när, mätt med)
pub const OMGANGEN: &[(&str, f64, f64, &str, &str, &str)] = &[
    ("GT: regissörens namngivna handlande som MACULA håller med om", 75.6, 88.5, "%", "upp", "examples/macula_prov.rs"),
    ("Gissningar som MACULA rättade (NT + GT)", 391.0, 1520.0, "st", "upp", "examples/register.rs"),
    ("Verb där regissören gissar vem som gör det", 11120.0, 10001.0, "st", "ner", "examples/register.rs"),
];
/// omgångens ändringar i en mening var
pub const OMGANGEN_GJORT: &[&str] = &[
    "GT har nu samma vittne som NT: macula-hebrew (hämtad ur Git LFS vid en låst incheckning, CC BY 4.0) säger för ~37 000 verb vem som gör dem; bara de öppna fälten läses (inte SIL-glossorna eller UBS-domänerna).",
    "Hebreiska versnummer följer WLC: 71 kapitel där versindelningen skiljer sig från vår text (Joel, Malaki, psalmrubriker …) hoppas över i stället för att gissas.",
    "Mätprovet mäter nu också GT-berättelsen (1 Mos – Ester): 75,6 % med bara våra regler, 88,5 % med vittnet.",
    "Ur skärmbilderna: den som bara nämns i en bisats (\"som Jakob gav åt sin son Josef\") kommer inte längre i bild – i Joh 4:7 står kvinnan vid brunnen, inte Josef.",
    "\"Och han föll\" efter en träff är den träffade (Goljat ligger, inte David); träffas någon okänd faller ingen.",
    "Bokförda undantag (design/syftar.rs, med skäl och vers): \"filistén\" = Goljat i 1 Sam 17 och 21–22, och stavningarna Goliat, Abigail, Bat-Seba, Rab-Sake – 1 Sam 17:49–51 går nu rätt i hela boken. Registret räknar varje rad; en rad som aldrig används fäller kedjan.",
];
