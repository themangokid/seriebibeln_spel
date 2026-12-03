// SEED: bibliska ord → egenritade former (src/bibliskt.rs). Används när manuset har `epok: biblisk`
// och går före ordlistans (moderna) ikoner. (ord, form, verklig höjd i meter, placering)
use super::seed::Plats::{self, *};
pub const BIBELORD: &[(&[&str], &str, f32, Plats)] = &[
    // djur
    (&["får", "fåren", "fårhjord", "hjord", "hjorden", "hjordar", "tackor"], "far", 0.9, Mark),
    (&["lamm", "lammet", "lammen", "lammunge"], "lamm", 0.6, Mark),
    (&["bagge", "baggar", "baggen", "vädur", "vädurar", "väduren"], "bagge", 1.0, Mark),
    (&["get", "getter", "getterna", "bock", "bockar", "bocken", "killing", "killingar"], "get", 0.9, Mark),
    (&["oxe", "oxar", "oxen", "oxarna", "tjur", "tjurar", "tjuren", "boskap", "boskapen", "nötkreatur", "boskapsdjur", "kreatur"], "oxe", 1.6, Mark),
    (&["ko", "kor", "kon", "korna"], "ko", 1.5, Mark),
    (&["kalv", "kalven", "kalvar", "kalvarna", "guldkalven"], "kalv", 1.0, Mark),
    (&["åsna", "åsnan", "åsnor", "åsnorna", "åsnefölet", "åsnefåle", "lastdjur", "lastdjuret"], "asna", 1.4, Mark),
    (&["häst", "hästar", "hästen", "hästarna"], "hast", 1.9, Mark),
    (&["kamel", "kameler", "kamelen", "kamelerna"], "kamel", 2.3, Mark),
    (&["lejon", "lejonet", "lejonen", "lejoninna"], "lejon", 1.2, Mark),
    (&["hund", "hundar", "hunden", "hundarna"], "hund", 0.7, Mark),
    (&["varg", "vargar", "vargen", "vargarna"], "varg", 0.8, Mark),
    (&["svin", "svinen", "gris", "grisar"], "gris", 0.8, Mark),
    (&["björn", "björnar", "björnen"], "bjorn", 1.4, Mark),
    (&["duva", "duvan", "duvor", "turturduva", "turturduvor"], "duva", 0.3, Pinne),
    (&["korp", "korpen", "korpar"], "korp", 0.4, Pinne),
    (&["sparv", "sparvar", "fågel", "fåglar", "fåglarna", "fågeln"], "sparv", 0.25, Pinne),
    (&["fisk", "fiskar", "fiskarna", "fisken", "fiskarnas"], "fisk", 0.3, Vatten),
    // himmelska väsen (som texten beskriver dem)
    (&["ängel", "ängeln", "änglar", "änglarna", "änglarnas"], "angel", 1.8, Mark),
    (&["kerub", "keruber", "keruberna", "keruben", "serafer"], "kerub", 2.0, Mark),
    // föremål
    (&["eld", "elden", "brasa", "lägereld", "lågor", "lågan"], "eld", 0.7, Mark),
    (&["svärd", "svärdet", "svärden"], "svard", 1.0, Mark),
    (&["spjut", "spjutet", "spjuten", "lans"], "spjut", 2.2, Mark),
    (&["båge", "bågen", "pilbåge", "pilar", "pilen"], "bage", 1.2, Mark),
    (&["sköld", "skölden", "sköldar"], "skold", 0.9, Mark),
    (&["stav", "staven", "herdestav", "käpp", "käppen", "stavar"], "stav", 1.6, Mark),
    (&["bröd", "brödet", "bröden", "kakor", "brödkakor"], "brod", 0.25, Mark),
    (&["bägare", "bägaren", "kopp", "koppen", "kalk", "vin", "vinet"], "bagare", 0.2, Mark),
    (&["kruka", "krukan", "krukor", "krus", "kruset", "olja", "oljan", "vattenkruka", "vattenkrukor", "amfora"], "kruka", 0.6, Mark),
    (&["lampa", "lampan", "lampor", "lamporna", "oljelampa"], "oljelampa", 0.15, Mark),
    (&["tält", "tältet", "tälten", "tälthyddan"], "talt", 2.2, Mark),
    (&["altare", "altaret", "altarna"], "altare", 1.0, Mark),
    (&["bok", "boken", "bokrulle", "bokrullen", "rulle", "rullen", "skriftrulle", "brev", "brevet", "breven"], "skriftrulle", 0.25, Mark),
    (&["tavla", "tavlor", "tavlorna", "stentavlor", "stentavlorna", "lagtavlor", "stentavla"], "stentavlor", 0.6, Mark),
    (&["bord", "bordet", "borden"], "bord", 0.7, Mark),
    (&["säng", "sängen", "bädd", "bädden", "bår", "båren", "liggbädd"], "sang", 0.5, Mark),
    (&["stol", "stolen", "pall", "stolar"], "pall", 0.5, Mark),
    (&["båt", "båten", "båtar", "båtarna", "fiskebåt"], "bat", 1.8, Flyter),
    (&["skepp", "skeppet", "skeppen", "fartyg", "fartyget"], "skepp", 4.0, Flyter),
    (&["arkbåt"], "arkbat", 7.0, Flyter),
    (&["förbundsarken", "förbundsark", "arken", "nådastolen"], "forbundsark", 1.0, Mark),
    (&["horn", "hornet", "basun", "basunen", "basuner", "basunerna", "vädurshorn"], "horn", 0.4, Mark),
    (&["harpa", "harpor", "lyra", "lyror", "psaltare", "cittra"], "harpa", 0.8, Mark),
    (&["kors", "korset"], "kors", 3.5, Mark),
    (&["grav", "graven", "gravar", "gravarna", "klippgrav"], "grav", 3.0, Mark),
    (&["brunn", "brunnen", "brunnar", "källa", "källan"], "brunn", 0.9, Mark),
    (&["tron", "tronen", "troner"], "tron", 1.6, Mark),
    (&["port", "porten", "portar", "portarna", "stadsporten"], "stadsport", 4.0, Mark),
    (&["mur", "muren", "murar", "murarna", "stadsmur"], "mur", 3.0, Mark),
    (&["guld", "guldet", "guldmynt"], "guldmynt", 0.1, Mark),
    (&["silver", "silvret", "silvermynt", "denar", "denarer", "sikel", "siklar", "talent", "talenter"], "silvermynt", 0.1, Mark),
    (&["pengar", "pengarna", "pung", "penningpung"], "pung", 0.3, Mark),
    (&["krubba", "krubban"], "krubba", 0.7, Mark),
    (&["kärve", "kärvar", "kärvarna", "sädeskärve", "sädeskärvar", "vete", "vetet", "korn", "ax", "axen"], "kare", 0.8, Mark),
];
/// slå upp ett ord (exakt, sedan grundform)
pub fn bibelord(ord: &str) -> Option<(&'static str, f32, Plats)> {
    let l = ord.to_lowercase();
    BIBELORD.iter().find(|(v, _, _, _)| v.contains(&l.as_str())).map(|(_, f, h, p)| (*f, *h, *p))
}
