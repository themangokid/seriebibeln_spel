//! Föremålsregistrets beslutstabell (2026-12-15) – det manuella lagret. Går före generatorn (spel/gen/foremal.rs) i hela
//! Bibeln: ett beslut här gäller överallt där regeln passar. Användaren: "vi måste manuellt rätta till dem för att få den
//! korrekta bibliska representationen/tolkningen/illustrationen".
//!
//! Två sorters rader:
//!   Ord  – vilka former som hör till en grundform (oregelbundna plural: händer → hand) och vad det är (klass).
//!   Visa – hur ett föremål visas, på olika nivåer; den mest precisa vinner: Vers > Bok > Slag (textslaget) > Allt.
//! Status: Forslag (generatorn), Granskad (Claude har läst ställena och rättat), Bekraftad (användaren har sagt ja).
//! Facit räknar Granskad och Bekraftad, var för sig. Skriv varför – särskilt för bilder och syner (vilken tolkning,
//! vilken bildtradition, eller texten själv: Upp 1:20 säger vad ljusstakarna är).
//!
//! Generatorn läser raderna som text: håll en rad per post och formen nedan exakt.

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Klass { Foremal, Djur, Vaxt, Mat, Byggnad, Klader, Kropp, Natur, Amne, Person, Inte }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Visning {
    /// finns i scenen
    Scen,
    /// nämns i en replik – kan finnas i scenen eller vara en bild (avgörs per ställe)
    Tal,
    /// bild eller liknelse: illustreras (t.ex. en inramad bild bredvid den som talar), inte som en sak i scenen
    Bild,
    /// syn eller dröm: visas som syn (ljus ram, övertoning)
    Syn,
    /// föreskrift: det som ska göras, byggas eller offras (förebild, ritning)
    Foreskrift,
    /// minne: något som hänt förut (tillbakablick)
    Minne,
    /// visas inte som bild, bara texten
    BaraText,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Status { Forslag, Granskad, Bekraftad }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Var { Allt, Slag(&'static str), Bok(&'static str), Vers(&'static str) }

/// vad som ritar ett föremål i spelet: penselns sorter (design/recept.rs, recept_svg.rs, src/saker.rs), turvis när
/// det är flera (en hjord: oxar, får och getter), och hur många som visas när texten inte säger ett antal
pub struct Rita { pub grund: &'static str, pub sorter: &'static [&'static str], pub antal: u8, pub varfor: &'static str, pub status: Status }
pub struct Ord { pub grund: &'static str, pub former: &'static [&'static str], pub klass: Klass, pub status: Status }
pub struct Visa { pub grund: &'static str, pub var: Var, pub visning: Visning, pub motiv: &'static str, pub varfor: &'static str, pub status: Status }

pub const ORD: &[Ord] = &[
    // oregelbundna plural och former som generatorn slog ihop fel (granskat ur topplistan 2026-12-15)
    Ord { grund: "hand", former: &["hand", "handen", "händer", "händerna", "handens", "händernas", "hands"], klass: Klass::Kropp, status: Status::Granskad },
    Ord { grund: "fot", former: &["fot", "foten", "fötter", "fötterna", "fotens", "fötternas"], klass: Klass::Kropp, status: Status::Granskad },
    Ord { grund: "öga", former: &["öga", "ögat", "ögon", "ögonen", "ögats", "ögonens"], klass: Klass::Kropp, status: Status::Granskad },
    Ord { grund: "öra", former: &["öra", "örat", "öron", "öronen"], klass: Klass::Kropp, status: Status::Granskad },
    Ord { grund: "himmel", former: &["himmel", "himlen", "himlar", "himlarna", "himlens", "himmelen", "himlarnas", "himmelens"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "jord", former: &["jord", "jorden", "jordens"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "land", former: &["land", "landet", "länder", "länderna", "landets", "ländernas"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "mark", former: &["mark", "marken", "markens"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "stoft", former: &["stoft", "stoftet"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "kläder", former: &["kläder", "kläderna", "klädnad", "klädnaden", "klädnader", "klädnaderna", "klädesplagg"], klass: Klass::Klader, status: Status::Granskad },
    Ord { grund: "gata", former: &["gata", "gatan", "gator", "gatorna"], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "by", former: &["by", "byn", "byar", "byarna"], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "dörr", former: &["dörr", "dörren", "dörrar", "dörrarna", "dörrens"], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "torn", former: &["torn", "tornet", "tornen", "tornets"], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "klippa", former: &["klippa", "klippan", "klippor", "klipporna", "klippans"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "sol", former: &["sol", "solen", "solens"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "måne", former: &["måne", "månen", "månens"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "stjärna", former: &["stjärna", "stjärnan", "stjärnor", "stjärnorna", "stjärnornas"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "moln", former: &["moln", "molnet", "molnen", "molnets", "molnsky", "molnskyn"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "regn", former: &["regn", "regnet"], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "orm", former: &["orm", "ormen", "ormar", "ormarna", "ormens"], klass: Klass::Djur, status: Status::Granskad },
    Ord { grund: "träd", former: &["träd", "trädet", "träden", "trädets"], klass: Klass::Vaxt, status: Status::Granskad },
    Ord { grund: "fikonträd", former: &["fikonträd", "fikonträdet", "fikonträden"], klass: Klass::Vaxt, status: Status::Granskad },
    Ord { grund: "olivträd", former: &["olivträd", "olivträdet", "olivträden"], klass: Klass::Vaxt, status: Status::Granskad },
    // bröder är inte bröd (2026-12-15: "bröder" ställde ut bröd i 500 verser – grundformen slog ihop dem)
    Ord { grund: "bror", former: &["bror", "brodern", "broder", "bröder", "bröderna", "broderns", "bröders", "brödernas", "brors"], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "bröd", former: &["bröd", "brödet", "bröden", "brödets", "brödens"], klass: Klass::Mat, status: Status::Granskad },
    Ord { grund: "oljehorn", former: &["oljehorn", "oljehornet"], klass: Klass::Foremal, status: Status::Granskad },
    // ord som såg ut som böjningar av föremål (granskning av bron 2026-12-15): fruktar ≠ frukt, fåror ≠ får, koret ≠ kor, stolt ≠ stol, vinna ≠ vin
    Ord { grund: "fruktar", former: &["fruktar"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fruktade", former: &["fruktade"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fruktan", former: &["fruktan"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fruktans", former: &["fruktans"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fåror", former: &["fåror"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fårorna", former: &["fårorna"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "korer", former: &["korer"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "koret", former: &["koret"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "korets", former: &["korets"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "stolt", former: &["stolt"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "stolta", former: &["stolta"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "vinna", former: &["vinna"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "vann", former: &["vann"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "vunnit", former: &["vunnit"], klass: Klass::Inte, status: Status::Granskad },
    // tredje granskningen (arbetslistan 2026-12-15): ord som oftast är abstrakta eller material, inget att ställa ut
    Ord { grund: "damm", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "bild", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "måltid", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "trä", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "järn", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "dödsrike", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "helvetet", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "hörntofs", former: &[], klass: Klass::Inte, status: Status::Granskad },
    // tredje omgången (2026-12-15): ljus är ljuset (dagen, Guds ljus), horn oftast altarets horn eller bild, fett och ättika följer offret och svampen
    Ord { grund: "ljus", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "horn", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fett", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "grop", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "kräldjur", former: &[], klass: Klass::Djur, status: Status::Granskad },
    Ord { grund: "fästning", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "källa", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "vattenkälla", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "vatten", former: &[], klass: Klass::Natur, status: Status::Granskad },
    // fjärde omgången: böjningar och verb som inte är föremål; måne och rök ritar himlen och elden
    Ord { grund: "gödda", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "förneka", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "förkastade", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "spills", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "bered", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "rök", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "pelargång", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    // inte föremål: ord som generatorn felaktigt kopplade till ett föremål (verb, räkneord)
    Ord { grund: "hände", former: &["hände"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fött", former: &["fött", "födde", "födda"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "tio", former: &["tio"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "klädde", former: &["klädde", "klädd", "klädda"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "slår", former: &["slår", "slå", "slog"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "igenom", former: &["igenom"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "skaka", former: &["skaka", "skakade", "skakar"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "torka", former: &["torka", "torkade", "torkar"], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "utför", former: &["utför"], klass: Klass::Inte, status: Status::Granskad },
    // första granskningen av topplistan och kön (2026-12-15): personord är personer (räknas i gen/personer.rs),
    // tid, händelser och abstrakta ord är inte föremål. Tom formlista: grundformens egna böjningar.
    Ord { grund: "levit", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "furste", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "fiende", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "främling", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "invånare", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "ledare", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "filisteer", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "egyptier", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "israelit", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "dåre", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "vakt", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "befäl", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "ättling", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "hednafolk", former: &[], klass: Klass::Person, status: Status::Granskad },
    Ord { grund: "tid", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "mycket", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "sida", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "vilka", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "håll", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "gång", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "grund", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "rätt", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "offra", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "sannerligen", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "tal", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "slag", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "del", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "skriv", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "sak", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "sätta", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "stadga", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "verk", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "varken", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fall", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "rop", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "ställ", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "rik", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "nöd", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "lite", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "rest", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "orda", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "lägre", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "verklig", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "förlåt", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "blick", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "vaka", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "tag", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "tusen", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "inta", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "led", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "fång", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "ordning", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "strid", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "krig", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "gräns", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "morgon", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "kväll", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "område", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "våld", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "stycke", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "tionde", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "vattna", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "tack", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "plan", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "höjd", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "betesmark", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "dal", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "bergsbygd", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "fält", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "djup", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "väg", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "helgedom", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "förgård", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "hus", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "hem", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "arm", former: &[], klass: Klass::Kropp, status: Status::Granskad },
    Ord { grund: "hjärta", former: &[], klass: Klass::Kropp, status: Status::Granskad },
    Ord { grund: "offergåva", former: &[], klass: Klass::Foremal, status: Status::Granskad },
    Ord { grund: "stad", former: &["stad", "staden", "städer", "städerna", "stadens", "städernas"], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "öken", former: &["öken", "öknen", "öknar", "öknarna", "öknens"], klass: Klass::Natur, status: Status::Granskad },
    // andra granskningen (täckningens arbetslista, 2026-12-15): verb och adjektiv som såg ut som föremål
    Ord { grund: "fyllde", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "brast", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "raka", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "svepte", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "förleda", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "lättare", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "torra", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "välluktande", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "osyrade", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "silvret", former: &[], klass: Klass::Inte, status: Status::Granskad },
    Ord { grund: "byggnadsarbetare", former: &[], klass: Klass::Person, status: Status::Granskad },
];

/// Det lätta först (2026-12-15, användaren: "kör det lätta först"): sådant som är många av en sort eller ett material
/// ritas med det som redan finns. Ord vars grundform redan är en av penselns sorter (korg, bröd, åsna …) behöver ingen rad.
pub const RITA: &[Rita] = &[
    // hjordar och flockar ur djurmotiven (svg-biblioteket): turvis, så en hjord blandas som texten säger "får och getter"
    Rita { grund: "boskap", sorter: &["oxe", "tacka", "get"], antal: 6, varfor: "boskap = nötkreatur, får och getter (1 Mos 13:2, 30:43)", status: Status::Granskad },
    Rita { grund: "hjord", sorter: &["tacka", "get"], antal: 6, varfor: "hjord: småboskap i första hand (1 Mos 29:2)", status: Status::Granskad },
    Rita { grund: "får", sorter: &["tacka"], antal: 4, varfor: "", status: Status::Granskad },
    Rita { grund: "lamm", sorter: &["tacka"], antal: 1, varfor: "lammet ritas som ett får tills ett eget motiv finns", status: Status::Forslag },
    Rita { grund: "bagge", sorter: &["tacka"], antal: 1, varfor: "baggen ritas som ett får tills ett eget motiv (horn) finns", status: Status::Forslag },
    Rita { grund: "get", sorter: &["get"], antal: 2, varfor: "", status: Status::Granskad },
    Rita { grund: "bock", sorter: &["get"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "killing", sorter: &["get"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "oxe", sorter: &["oxe"], antal: 2, varfor: "", status: Status::Granskad },
    Rita { grund: "oxar", sorter: &["oxe"], antal: 2, varfor: "", status: Status::Granskad },
    Rita { grund: "tjur", sorter: &["oxe"], antal: 1, varfor: "tjuren ritas som en oxe tills ett eget motiv finns", status: Status::Forslag },
    Rita { grund: "kalv", sorter: &["oxe"], antal: 1, varfor: "kalven ritas som en oxe tills ett eget motiv finns", status: Status::Forslag },
    Rita { grund: "ko", sorter: &["oxe"], antal: 2, varfor: "", status: Status::Forslag },
    Rita { grund: "kor", sorter: &["oxe"], antal: 3, varfor: "", status: Status::Forslag },
    Rita { grund: "åsna", sorter: &["åsna"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "kamel", sorter: &["kamel"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "fåglar", sorter: &["duva", "örn"], antal: 5, varfor: "fåglar utan art: småfåglar som duvor, en rovfågel bland dem", status: Status::Forslag },
    Rita { grund: "duva", sorter: &["duva"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "örn", sorter: &["örn"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "fisk", sorter: &["fisk"], antal: 2, varfor: "", status: Status::Granskad },
    Rita { grund: "groda", sorter: &["groda"], antal: 6, varfor: "grodorna i Egypten (2 Mos 8)", status: Status::Granskad },
    // fjärde omgången (2026-12-15)
    Rita { grund: "föl", sorter: &["åsna"], antal: 1, varfor: "fölet Jesus red på (Mark 11:2) var en åsnefåle", status: Status::Granskad },
    Rita { grund: "vilddjur", sorter: &["lejon", "varg", "björn"], antal: 2, varfor: "vilda djur utan art: lejon, varg och björn (Davids lejon och björn, 1 Sam 17:34)", status: Status::Forslag },
    Rita { grund: "salt", sorter: &["skål"], antal: 1, varfor: "", status: Status::Forslag },
    Rita { grund: "sikel", sorter: &["pengar"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "druva", sorter: &["frukt"], antal: 2, varfor: "druvor ritas som frukt tills de har ett eget motiv", status: Status::Forslag },
    Rita { grund: "vinstock", sorter: &["buske"], antal: 2, varfor: "vinstockar ritas som buskar tills vinstocken har ett eget motiv", status: Status::Forslag },
    Rita { grund: "plagg", sorter: &["tyg"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "ört", sorter: &["tuva"], antal: 4, varfor: "", status: Status::Forslag },
    Rita { grund: "domarsätet", sorter: &["stol"], antal: 1, varfor: "domarsätet (Matt 27:19) ritas som en stol tills tronen har ett eget motiv", status: Status::Forslag },
    // tredje omgången (2026-12-15)
    Rita { grund: "djur", sorter: &["oxe", "tacka", "get", "åsna"], antal: 4, varfor: "djur utan art i berättelsen är oftast boskap (offer, Noas ark, flocken); vilda djur ritas när texten säger vilka", status: Status::Forslag },
    Rita { grund: "boskapsdjur", sorter: &["oxe", "tacka"], antal: 4, varfor: "", status: Status::Granskad },
    Rita { grund: "kräldjur", sorter: &["orm"], antal: 2, varfor: "kräldjur: ormar och ödlor; ormen tills ödlan har ett motiv", status: Status::Forslag },
    Rita { grund: "törnbuske", sorter: &["buske"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "ättika", sorter: &["kruka"], antal: 1, varfor: "en kruka med surt vin (Mark 15:36)", status: Status::Forslag },
    Rita { grund: "offergåva", sorter: &["skål", "säd"], antal: 2, varfor: "offergåvor: mjöl i skålar och säd; djuroffer ritas som djuren", status: Status::Forslag },
    Rita { grund: "kaka", sorter: &["tunnbröd"], antal: 2, varfor: "kakor = bröd (osyrade kakor)", status: Status::Granskad },
    Rita { grund: "bok", sorter: &["rulle"], antal: 1, varfor: "böcker var rullar (Jer 36, Luk 4:17)", status: Status::Granskad },
    Rita { grund: "bokrulle", sorter: &["rulle"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "skinnsäckar", sorter: &["säck"], antal: 2, varfor: "skinnsäckar för vin (Jos 9:4)", status: Status::Forslag },
    // andra omgången (2026-12-15): det som går att rita med sorter som redan finns, och fyra nya (säd, avgud, tamburin, gräshoppa)
    Rita { grund: "getter", sorter: &["get"], antal: 3, varfor: "", status: Status::Granskad },
    Rita { grund: "påskalamm", sorter: &["tacka"], antal: 1, varfor: "påskalammet ritas som ett får tills lammet har ett eget motiv", status: Status::Forslag },
    Rita { grund: "kärl", sorter: &["kruka", "amfora"], antal: 2, varfor: "kärl: lerkrukor och förvaringskrukor", status: Status::Forslag },
    Rita { grund: "mjölk", sorter: &["kruka"], antal: 1, varfor: "mjölk i en lerkruka eller ett skinn", status: Status::Forslag },
    Rita { grund: "dryck", sorter: &["bägare"], antal: 1, varfor: "", status: Status::Forslag },
    Rita { grund: "krydda", sorter: &["skål"], antal: 1, varfor: "kryddor i små skålar", status: Status::Forslag },
    Rita { grund: "rökelse", sorter: &["rökelsekar"], antal: 1, varfor: "rökelse bränns i rökelsekaret", status: Status::Granskad },
    Rita { grund: "törne", sorter: &["buske"], antal: 2, varfor: "törnbuskar", status: Status::Forslag },
    Rita { grund: "fikonträd", sorter: &["träd"], antal: 1, varfor: "fikonträdet (Mark 11:13) ritas som ett träd tills fikonträdet har ett eget motiv", status: Status::Forslag },
    Rita { grund: "boja", sorter: &["bojor"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "vete", sorter: &["säd"], antal: 2, varfor: "", status: Status::Granskad },
    Rita { grund: "korn", sorter: &["säd"], antal: 2, varfor: "korn (sädesslaget)", status: Status::Granskad },
    Rita { grund: "ax", sorter: &["säd"], antal: 2, varfor: "", status: Status::Granskad },
    Rita { grund: "kärve", sorter: &["säd"], antal: 3, varfor: "kärvar (1 Mos 37:7, Rut 2:15)", status: Status::Granskad },
    Rita { grund: "gräshoppa", sorter: &["gräshoppa"], antal: 12, varfor: "gräshopporna kommer i svärmar (2 Mos 10)", status: Status::Granskad },
    // material och förråd: det som görs av dem, i det kärl man bar dem i
    Rita { grund: "gräs", sorter: &["tuva"], antal: 10, varfor: "\"satte sig i det gröna gräset\" (Mark 6:39): grästuvor där folket sitter", status: Status::Granskad },
    Rita { grund: "vin", sorter: &["amfora"], antal: 1, varfor: "vin förvarades i amforor och lerkrukor", status: Status::Granskad },
    Rita { grund: "olja", sorter: &["amfora"], antal: 1, varfor: "olivolja i krukor och amforor", status: Status::Granskad },
    Rita { grund: "mat", sorter: &["tunnbröd", "kruka"], antal: 2, varfor: "mat: bröd och en kruka", status: Status::Forslag },
    Rita { grund: "guld", sorter: &["pengar"], antal: 1, varfor: "guld i berättelsen är oftast betalning eller gåva; ritas som pung/mynt tills föremål av guld har egna motiv", status: Status::Forslag },
    Rita { grund: "silver", sorter: &["pengar"], antal: 1, varfor: "silver = pengar (1 Mos 23:16, \"400 siklar silver\")", status: Status::Granskad },
    Rita { grund: "siklar", sorter: &["pengar"], antal: 1, varfor: "", status: Status::Granskad },
    Rita { grund: "talent", sorter: &["pengar"], antal: 1, varfor: "", status: Status::Forslag },
    Rita { grund: "denar", sorter: &["pengar"], antal: 1, varfor: "", status: Status::Granskad },
];

pub const VISA: &[Visa] = &[
    // Exempel på formen – hur bilder och liknelser ska illustreras avgörs här, ställe för ställe eller per textslag,
    // och bara användaren bekräftar en tolkning. Granskningskön (spel/ut/foremal/GRANSKA.md) säger vad som påverkar mest.
    Visa { grund: "klippa", var: Var::Slag("Poesi"), visning: Visning::Bild, motiv: "klippan som skydd och fäste", varfor: "Psaltarens bild för Gud som skydd; illustreras som bild, aldrig som en gestalt för Gud", status: Status::Forslag },
];
