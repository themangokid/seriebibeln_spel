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
    Ord { grund: "stoft", former: &["stoft", "stoftet"], klass: Klass::Amne, status: Status::Granskad },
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
    Ord { grund: "öken", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "höjd", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "betesmark", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "dal", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "bergsbygd", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "fält", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "djup", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "väg", former: &[], klass: Klass::Natur, status: Status::Granskad },
    Ord { grund: "uppenbarelsetält", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "helgedom", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "förgård", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "hus", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "hem", former: &[], klass: Klass::Byggnad, status: Status::Granskad },
    Ord { grund: "arm", former: &[], klass: Klass::Kropp, status: Status::Granskad },
    Ord { grund: "hjärta", former: &[], klass: Klass::Kropp, status: Status::Granskad },
    Ord { grund: "järn", former: &[], klass: Klass::Amne, status: Status::Granskad },
    Ord { grund: "fett", former: &[], klass: Klass::Mat, status: Status::Granskad },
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

pub const VISA: &[Visa] = &[
    // Exempel på formen – hur bilder och liknelser ska illustreras avgörs här, ställe för ställe eller per textslag,
    // och bara användaren bekräftar en tolkning. Granskningskön (spel/ut/foremal/GRANSKA.md) säger vad som påverkar mest.
    Visa { grund: "klippa", var: Var::Slag("Poesi"), visning: Visning::Bild, motiv: "klippan som skydd och fäste", varfor: "Psaltarens bild för Gud som skydd; illustreras som bild, aldrig som en gestalt för Gud", status: Status::Forslag },
];
