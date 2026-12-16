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
    ("1. Källorna (vad som är sant)", &[
        Del { namn: "Bibeltexten", lage: Lage::Klart, nu: "31 170 verser, ordalydelsen orörd (100 %)", fil: "bibel/data/verser.tsv" },
        Del { namn: "Talarna", lage: Lage::Delvis, nu: "NT 98–99 % rätt mot facit; GT aldrig mätt mot facit", fil: "talare_ext.tsv (MACULA, TAHOT)" },
        Del { namn: "Seriens plan", lage: Lage::Delvis, nu: "plats, tid och figurer per vers; grov (fel ort 1 221, plats som figur 234)", fil: "bibel/manus/bocker" },
        Del { namn: "Bibeldatan (vittnen)", lage: Lage::Delvis, nu: "personer, platser, koordinater; 753 rätta orter oanvända; BibleData väntar", fil: "spel/lib/bibeldata.sqlite" },
        Del { namn: "Personer och namnbyten", lage: Lage::Delvis, nu: "en figur per person; idag: namnen ur texten går också genom tabellen", fil: "lib/personer.tsv, design/namnbyten.rs" },
        Del { namn: "Föremålsregistret", lage: Lage::Delvis, nu: "alla föremål per vers med antal; ~1 000 typer att rita", fil: "gen/foremal.rs, design/foremal.rs" },
    ]),
    ("2. Besluten per vers (vem, var, när, vad)", &[
        Del { namn: "Manus", lage: Lage::Klart, nu: "texten delad i berättare/repliker + planen per vers, 66 böcker", fil: "src/las.rs, ut/manus/BOK.js" },
        Del { namn: "Regissören", lage: Lage::Delvis, nu: "vem som är i bild, platsbyten, handlingar – räknas fram ur texten med regler; många fel", fil: "src/regi.rs" },
        Del { namn: "Tid och rörelse", lage: Lage::Saknas, nu: "en scen = en plats; resor och vandringar spelas inte; kameran följer inte handlingen", fil: "(finns inte som del)" },
        Del { namn: "Versregistret", lage: Lage::Saknas, nu: "planerat 9 dec: ETT beslut per vers med kvitto – aldrig byggt", fil: "prompter/PLAN-VERSREGISTER.md" },
    ]),
    ("3. Spelet (världen som ritas)", &[
        Del { namn: "Världen och fysiken", lage: Lage::Klart, nu: "Rapier; alla böcker provas i rotation; känt fel: klättring", fil: "spel/src/varld.rs (Rapier)" },
        Del { namn: "Figurerna och rörelserna", lage: Lage::Delvis, nu: "skelett, 13+ rörelser, kläder per roll; titta åt håll, skor, ropbubblor saknas", fil: "src/rigg.rs, src/utseende.rs" },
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
