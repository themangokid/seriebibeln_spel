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
