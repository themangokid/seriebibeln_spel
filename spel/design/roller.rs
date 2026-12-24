// SEED: hur en talare utan egen beskrivning i personer.rs ska synas. Första regel vars nyckelord finns i namnet
// (gemener, hela ord eller ordbörjan) gäller. Slag: Person, Grupp, Rost (ingen kropp: Gud, röster, skrifter,
// rykten, hypotetiska talare i breven), Ande (talar genom den besatte), Djur, Sak (bildspråk: örat, foten).
// Beskrivningen läses av src/utseende.rs. Gud och den helige Ande är aldrig en människogestalt.
pub const REGLER: &[(&[&str], &str, &str)] = &[
    (&["onda andarna", "orena anden", "onda anden", "onda andar"], "Ande", "ande"),
    (&["gud", "rösten", "rösterna", "den helige ande", "anden"], "Rost", "röst"),
    (&["skriften", "ordet", "ryktet", "brevet", "budet", "förkunnelsen", "inskriften", "stadgarna", "invändningen", "svaret", "varje tunga", "allt skapat"], "Rost", "röst"),
    (&["någon", "alla", "var och en", "den som hör", "den som kan läsa", "den som inte kan läsa", "den otroende"], "Rost", "röst"),
    // första människorna: unga; före 1 Mos 3:21 har de inga kläder – ritas med höftskynke
    (&["ormen"], "Djur", "orm"),
    (&["adam"], "Person", "man, ung, brunt hår, skägg, trasor"),
    (&["eva"], "Person", "kvinna, ung, långt hår, trasor"),
    (&["satan", "djävulen"], "Person", "man, svart hår, svart tunika, svart mantel, barhuvad"),
    (&["tuppen", "örnen", "åsnan", "ormen"], "Djur", "djur"),
    (&["örat", "ögat", "foten", "huvudet", "altaret", "det formade", "bjälken", "träden", "babylon"], "Sak", "sak"),
    (&["det levande väsendet"], "Sak", "sak"),
    (&["ängeln", "änglarna", "gabriel", "mikael", "den himmelska härskaran"], "Person", "man, vit tunika, barhuvad"),
    (&["översteprästen", "översteprästerna", "kaifas", "ananias", "prästen", "prästerna", "leviterna", "rådet", "de äldste"], "Person", "man, gammal, skägg, vit tunika, blå mantel, vit huvudduk"),
    (&["fariséerna", "farisén"], "Person", "man, skägg, blå tunika, vit mantel, vit huvudduk"),
    (&["de skriftlärda", "den laglärde", "de laglärda"], "Person", "man, gammal, skägg, brun tunika, vit mantel, vit huvudduk"),
    (&["sadducéerna"], "Person", "man, skägg, lila tunika, vit huvudduk"),
    (&["soldaterna", "soldaten", "hövitsmannen", "befälhavaren", "befälhavarna", "vakterna", "fångvaktaren"], "Person", "man, röd tunika, hjälm"),
    (&["kung", "kungen", "kungarna", "herodes", "agrippa"], "Person", "kung, svart hår, skägg, lila tunika, röd mantel, krona"),
    (&["pilatus", "festus", "felix", "gallio", "sergius", "ståthållaren", "stadsskrivaren", "ämbetsmannen"], "Person", "man, vit tunika, röd mantel, barhuvad"),
    (&["herdarna", "herden"], "Person", "man, skägg, brun tunika, vit huvudduk"),
    (&["den spetälske", "de spetälska", "den blinde", "de blinda", "den lame"], "Person", "man, skägg, grå tunika, trasor"),
    (&["johannes döparen"], "Person", "man, långt hår, svart hår, skägg, brun tunika, barhuvad"),
    (&["kvinnan", "modern", "änkan", "flickan", "tjänsteflickan", "hustru", "dottern", "barnmorskan", "skökan", "drottningen", "bruden", "den kananeiska kvinnan"], "Person", "kvinna"),
];

// Namngivna personer som inte talar i texten men handlar i böcker som är lästa för hand (design/hand): (namn, slag, utseende). Läggs sist i
// rollistan, utan alias: regissören letar aldrig efter dem i texten, bara de lästa raderna ställer ut dem.
pub const HAND: &[(&str, &str, &str)] = &[
    ("Silas", "Person", "man, skägg, grön tunika, brun mantel"), ("Timoteus", "Person", "man, ung, blå tunika, barhuvad"), ("Johannes Markus", "Person", "man, ung, brun tunika, vit mantel, barhuvad"),
    ("Mattias", "Person", "man, skägg, grå tunika, blå mantel"), ("Barsabbas", "Person", "man, skägg, brun tunika"), ("Judas Barsabbas", "Person", "man, skägg, brun tunika, blå mantel"),
    ("Tabita", "Person", "kvinna, blå tunika, vit huvudduk"), ("Eneas", "Person", "man, skägg, grå tunika"), ("Simon garvaren", "Person", "man, gammal, skägg, brun tunika"),
    ("Agabus", "Person", "man, gammal, skägg, brun tunika, vit mantel"), ("Elymas", "Person", "man, svart hår, skägg, lila tunika, svart mantel"),
    ("Jason", "Person", "man, skägg, orange tunika"), ("Akvila", "Person", "man, skägg, brun tunika, vit mantel"), ("Priscilla", "Person", "kvinna, grön tunika, vit huvudduk"),
    ("Krispus", "Person", "man, gammal, skägg, vit tunika, blå mantel"), ("Sostenes", "Person", "man, skägg, grå tunika, vit mantel"), ("Apollos", "Person", "man, skägg, vit tunika, grön mantel, barhuvad"),
    ("Gajus", "Person", "man, skägg, brun tunika"), ("Aristarkus", "Person", "man, skägg, blå tunika"), ("Alexander", "Person", "man, skägg, vit tunika, blå mantel"),
    ("Eutykus", "Person", "man, ung, vit tunika, barhuvad"), ("Dionysius", "Person", "man, gammal, skägg, vit tunika"), ("Damaris", "Person", "kvinna, lila tunika"),
    ("Drusilla", "Person", "kvinna, lila tunika, vit mantel"), ("Bernice", "Person", "kvinna, röd tunika, vit mantel"), ("Julius", "Person", "man, röd tunika, hjälm"),
    ("Publius", "Person", "man, vit tunika, röd mantel, barhuvad"), ("Publius far", "Person", "man, gammal, skägg, vit tunika"), ("Kaptenen", "Person", "man, gammal, skägg, blå tunika"),
    ("Översteprästen", "Person", "man, gammal, skägg, vit tunika, blå mantel, vit huvudduk"), ("Hannas", "Person", "man, gammal, skägg, vit tunika, blå mantel, vit huvudduk"), ("Ananias, Safiras man", "Person", "man, skägg, brun tunika, orange mantel"),
    ("Jakob Herrens bror", "Person", "man, gammal, skägg, vit tunika, brun mantel"), ("Jakob Alfeus son", "Person", "man, skägg, grå tunika"), ("Simon seloten", "Person", "man, skägg, grön tunika"),
    ("Maria, Markus mor", "Person", "kvinna, brun tunika, vit huvudduk"), ("Blastus", "Person", "man, vit tunika, blå mantel, barhuvad"), ("Den besatte", "Person", "man, skägg, grå tunika"),
    ("Domarna", "Grupp", "man, vit tunika, röd mantel, barhuvad"), ("Rättstjänarna", "Grupp", "man, röd tunika"), ("Officerarna", "Grupp", "man, röd tunika, hjälm"),
    // Romarbrevet: hälsningarna i kapitel 16, och de som bilderna i brevet talar om
    ("Febe", "Person", "kvinna, lila tunika, vit huvudduk"), ("Epenetus", "Person", "man, skägg, grön tunika, vit mantel"), ("Maria i Rom", "Person", "kvinna, grå tunika, blå huvudduk"),
    ("Andronikus", "Person", "man, gammal, skägg, blå tunika, brun mantel"), ("Junias", "Person", "man, skägg, brun tunika, grön mantel"), ("Amplias", "Person", "man, vit tunika, barhuvad"),
    ("Urbanus", "Person", "man, skägg, orange tunika"), ("Stakys", "Person", "man, ung, grön tunika, barhuvad"), ("Apelles", "Person", "man, gammal, skägg, grå tunika, röd mantel"),
    ("Aristobulus hus", "Grupp", "man, brun tunika"), ("Herodion", "Person", "man, skägg, lila tunika"), ("Narcissus hus", "Grupp", "man, vit tunika"),
    ("Tryfena", "Person", "kvinna, orange tunika, vit huvudduk"), ("Tryfosa", "Person", "kvinna, blå tunika, orange huvudduk"), ("Persis", "Person", "kvinna, brun tunika, vit huvudduk"),
    ("Rufus", "Person", "man, skägg, röd tunika, vit mantel"), ("Rufus mor", "Person", "kvinna, gammal, grå tunika, vit huvudduk"), ("Asynkritus", "Person", "man, skägg, vit tunika, grön mantel"),
    ("Flegon", "Person", "man, brun tunika, barhuvad"), ("Hermas", "Person", "man, skägg, blå tunika, vit mantel"), ("Patrobas", "Person", "man, gammal, skägg, grön tunika"), ("Hermes", "Person", "man, ung, orange tunika, barhuvad"),
    ("Filologus", "Person", "man, gammal, skägg, vit tunika, brun mantel"), ("Julia", "Person", "kvinna, röd tunika, vit huvudduk"), ("Nereus", "Person", "man, skägg, grå tunika, blå mantel"), ("Nereus syster", "Person", "kvinna, grön tunika, brun huvudduk"), ("Olympas", "Person", "man, skägg, brun tunika, orange mantel"),
    ("Lucius", "Person", "man, skägg, svart hår, grön tunika"), ("Sosipater", "Person", "man, skägg, blå tunika, röd mantel"), ("Erastus", "Person", "man, vit tunika, blå mantel, barhuvad"), ("Kvartus", "Person", "man, ung, brun tunika, barhuvad"),
    ("Krukmakaren", "Person", "man, skägg, brun tunika"), ("Odlaren", "Person", "man, gammal, skägg, grön tunika"), ("Ovännen", "Person", "man, svart hår, skägg, röd tunika"), ("Den svage", "Person", "man, ung, grå tunika, barhuvad"), ("En annan man", "Person", "man, skägg, blå tunika"),
    // Första Korintierbrevet
    ("Skrivaren", "Person", "man, skägg, vit tunika, blå mantel"), ("Stefanus i Korint", "Person", "man, gammal, skägg, grön tunika, brun mantel"), ("Fortunatus", "Person", "man, skägg, orange tunika"), ("Akaikus", "Person", "man, ung, blå tunika, barhuvad"),
    ("Kloes folk", "Grupp", "man, ung, brun tunika, barhuvad"), ("Löparna", "Grupp", "man, ung, vit tunika, barhuvad"), ("Byggmästaren", "Person", "man, skägg, grå tunika"), ("Försäljaren", "Person", "man, skägg, röd tunika"), ("Musikanten", "Person", "man, ung, lila tunika, barhuvad"),
    // Andra Korintierbrevet
    ("Titus", "Person", "man, skägg, grön tunika, vit mantel"), ("Brodern", "Person", "man, ung, blå tunika, barhuvad"), ("Den andre brodern", "Person", "man, skägg, grå tunika"),
    ("De styrande", "Grupp", "man, vit tunika, röd mantel, barhuvad"),
    ("Fångarna", "Grupp", "man, skägg, grå tunika"), ("Änkorna", "Grupp", "kvinna, gammal, grå tunika"), ("De sjuka", "Grupp", "man, grå tunika"),
    // 1 Mos 19
    ("Lots hustru", "Person", "kvinna, röd tunika"), ("Sodoms män", "Grupp", "man"),
    // GT:s ställen som breven visar i skriftrullen
    ("Manasse", "Person", "man, ung, grön tunika, barhuvad"), ("Arons söner", "Grupp", "man, skägg, vit tunika, blå mantel, vit huvudduk"), ("Psalmisten", "Person", "man, skägg, vit tunika, brun mantel"),
    ("Den rättfärdige", "Person", "man, gammal, skägg, blå tunika, vit mantel"), ("De fattiga", "Grupp", "man, grå tunika"), ("Byggnadsarbetarna", "Grupp", "man, brun tunika"), ("Noas hustru", "Person", "kvinna, brun tunika, vit huvudduk"), ("Noas sonhustrur", "Grupp", "kvinna, blå tunika"), ("Den fattige", "Person", "man, skägg, grå tunika"), ("De föräldralösa", "Grupp", "man, grå tunika"), ("En broder", "Person", "man, skägg, grå tunika"), ("En syster", "Person", "kvinna, grå tunika"), ("Arbetarna", "Grupp", "man, brun tunika"), ("Den sjuke", "Person", "man, skägg, vit tunika"), ("Den villfarne", "Person", "man, ung, grön tunika"), ("Jobs bröder", "Grupp", "man, skägg, brun tunika"), ("Jobs systrar", "Grupp", "kvinna, blå tunika"), ("Epafroditus", "Person", "man, skägg, röd tunika, sand mantel"), ("Evodia", "Person", "kvinna, blå tunika, vit huvudduk"), ("Syntyke", "Person", "kvinna, grön tunika, sand huvudduk"), ("Klemens", "Person", "man, skägg, vit tunika, brun mantel"), ("Medhjälparen", "Person", "man, skägg, brun tunika, blå mantel"), ("De äldre männen", "Grupp", "man, gammal, skägg, brun tunika"), ("En äldre kvinna", "Person", "kvinna, gammal, grå tunika, vit huvudduk"), ("Mormodern", "Person", "kvinna, gammal, brun tunika, vit huvudduk"), ("De unga männen", "Grupp", "man, ung, vit tunika, barhuvad"), ("Noas söner", "Grupp", "man, brun tunika"), ("De från Italien", "Grupp", "man, vit tunika, röd mantel"), ("De svaga", "Grupp", "man, grå tunika"), ("Hanok", "Person", "man, gammal, skägg, vit tunika"), ("Abel", "Person", "man, ung, grön tunika"), ("Moses mor", "Person", "kvinna, blå tunika, vit huvudduk"), ("Moses far", "Person", "man, skägg, brun tunika"), ("Hebreerna", "Grupp", "man, brun tunika"), ("Egyptiern", "Person", "man, vit tunika, barhuvad"), ("Rådsherrarna", "Grupp", "man, skägg, vit tunika, blå mantel"), ("Josefs bröder", "Grupp", "man, skägg, brun tunika"), ("Kungen i Sodom", "Person", "man, skägg, lila tunika, krona"), ("Kungen i Jeriko", "Person", "man, skägg, röd tunika, krona"), ("Sadrak", "Person", "man, blå tunika"), ("Mesak", "Person", "man, grön tunika"), ("Abed-Nego", "Person", "man, brun tunika"), ("Pojken", "Person", "man, ung, brun tunika"), ("Brevskrivaren", "Person", "man, skägg, vit tunika, blå mantel"), ("Artemas", "Person", "man, skägg, blå tunika"), ("Senas", "Person", "man, skägg, vit tunika, blå mantel"), ("Lois", "Person", "kvinna, gammal, grå tunika, vit huvudduk"), ("Eunice", "Person", "kvinna, blå tunika, vit huvudduk"), ("Onesiforus", "Person", "man, skägg, grön tunika"), ("Onesiforus familj", "Grupp", "man, blå tunika"), ("Priska", "Person", "kvinna, grön tunika, vit huvudduk"), ("Krescens", "Person", "man, skägg, grå tunika"), ("Karpus", "Person", "man, skägg, brun tunika"), ("Trofimus", "Person", "man, blå tunika"), ("Eubulus", "Person", "man, skägg, grön tunika"), ("Pudens", "Person", "man, vit tunika, blå mantel"), ("Linus", "Person", "man, skägg, brun tunika, vit mantel"), ("Klaudia", "Person", "kvinna, lila tunika, vit huvudduk"), ("Jordbrukaren", "Person", "man, skägg, brun tunika"), ("Trollkarlarna", "Grupp", "man, vit tunika, barhuvad"), ("Kora", "Person", "man, skägg, blå tunika, vit mantel"), ("Församlingsledaren", "Person", "man, gammal, skägg, blå tunika, vit mantel"), ("Församlingstjänarna", "Grupp", "man, skägg, vit tunika"), ("En äldre man", "Person", "man, gammal, skägg, grå tunika"), ("Husbonden", "Person", "man, skägg, röd tunika, vit mantel"), ("Den rike", "Person", "man, skägg, lila tunika, gul mantel"), ("Den laglöse", "Person", "man, skägg, lila tunika, krona"), ("Silvanus", "Person", "man, skägg, grön tunika, brun mantel"), ("Tjuven", "Person", "man, skägg, svart tunika, svart huvudduk"), ("De insomnade", "Grupp", "man, vit tunika"), ("De sörjande", "Grupp", "man, grå tunika"), ("De modfällda", "Grupp", "man, grå tunika"), ("Filemon", "Person", "man, skägg, blå tunika, sand mantel"), ("Appfia", "Person", "kvinna, röd tunika, vit huvudduk"), ("Epafras", "Person", "man, skägg, grön tunika, brun mantel"), ("Onesimus", "Person", "man, ung, grå tunika, barhuvad"), ("Justus", "Person", "man, gammal, skägg, sand tunika, vit huvudduk"), ("Lukas", "Person", "man, skägg, vit tunika, blå mantel"), ("Demas", "Person", "man, skägg, brun tunika"), ("Nymfas", "Person", "man, gammal, skägg, blå tunika, vit mantel"), ("Arkippus", "Person", "man, skägg, röd tunika"), ("Tykikus", "Person", "man, skägg, brun tunika, grön mantel"), ("Uppfostraren", "Person", "man, gammal, skägg, grå tunika, brun mantel"), ("Gomer", "Person", "kvinna, grön tunika, vit huvudduk"), ("Den anklagade", "Person", "man, ung, grå tunika, barhuvad"),
];
