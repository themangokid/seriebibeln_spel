//! Regi: bibeltexten blir takter (en per vers), och varje takt får handlingar ur en regeltabell (verb → handling).
//! En takt är klar när handlingarna är klara (framme, båten i hamn) och texten är läst – som spelens
//! cutscene-köer som väntar på att något blir klart, inte bara på tid.
use crate::rigg::{Frisyr, Klipp, Utseende};
use crate::v3::*;
use crate::varld::*;

/// En roll är en rad i rollistan (src/gen/rollista.rs, genererad ur personregistret och talardatan).
/// De sex första är regissörens fasta roller; alla andra (Petrus, Herodes, Tjänsteflickan, Fariséerna …) finns
/// med namn, slag och utseende.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Roll(pub u16);
#[allow(non_upper_case_globals)]
impl Roll {
    pub const Jesus: Roll = Roll(0); pub const Larjungar: Roll = Roll(1); pub const Mannen: Roll = Roll(2);
    pub const Herdar: Roll = Roll(3); pub const Folket: Roll = Roll(4); pub const Svin: Roll = Roll(5);
    pub fn info(self) -> &'static RollInfo { &ROLLER[self.0 as usize] }
    pub fn namn(self) -> &'static str { self.info().namn }
    pub fn ur_namn(n: &str) -> Option<Roll> {
        static NAMN: std::sync::OnceLock<std::collections::HashMap<&'static str, u16>> = std::sync::OnceLock::new();
        NAMN.get_or_init(|| { let mut m = std::collections::HashMap::new(); for (i, r) in ROLLER.iter().enumerate() { m.entry(r.namn).or_insert(i as u16); } m }).get(n).map(|i| Roll(*i))
    }
    /// grupper (folket, lärjungarna, fariséerna) blir aldrig "han"
    pub fn grupp(self) -> bool { self.info().slag == RollSlag::Grupp }
    /// en enskild gestalt som kan vara "han"/"hon" i nästa sats
    pub fn enskild(self) -> bool { matches!(self.info().slag, RollSlag::Person | RollSlag::Rost) }
}
impl std::fmt::Debug for Roll { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str(self.namn()) } }
pub use crate::gen::rollista::{RollInfo, RollSlag, ROLLER};

#[derive(Clone, Debug)]
pub enum H {
    Plats(Plats), KlivI(Roll), KlivUr(Roll), Fard(f32), Storm(f32),
    Over(Roll, Option<Klipp>), Sova(Roll, bool), Min(Roll, i8),
    GaTill(Roll, Roll, f32, bool), Kom(Roll), Vand(Roll, Roll), Fly(Roll), Hjord, Ande, Kla(Roll), Bryt(Roll), Visa(Roll), GaBort(Roll),
    /// tas upp till himlen (Apg 1:9, 2 Kung 2:11): stiger, ett moln täcker, lämnar scenen
    Upptas(Roll),
    /// kommer gående in i en ny scen från vänster (texten: "Abram drog ner till Egypten", "Så kom Jesus in i Jerusalem");
    /// resan spelas och kameran följer den som går (Tid och rörelse, 2026-12-16)
    Anlander(Roll),
    /// den första döper de andra, en i taget; sant = ute i vattnet (src/dop.rs, design/dop.rs)
    Dop(Roll, Roll, bool),
    /// Anden kommer ner såsom en duva över någon
    Duva(Roll),
    /// ställer sig på en punkt (src/hand.rs): i scenens första vers står hen där redan, annars går hen dit
    Stall(Roll, f32, f32),
    /// springer till punkten (1 Mos 19:22): framme på riktigt, inte ut ur bilden
    Lop(Roll, f32, f32),
    /// går på vattnet mot båten (Mark 6:48)
    PaVattnet(Roll),
    /// syns inte längre ("såg de ingen annan", Mark 9:8)
    Goms(Roll),
    /// ljuset ändras under scenen (0 dag, 1 natt)
    Ljus(f32),
    /// nästa handling väntar tills hen är framme (högst 6 s), eller n sekunder
    Vanta(Roll), Paus(f32),
    /// sänks ner uppifrån (den lame genom taket, Mark 2:4)
    Firas(Roll),
    /// bär lindebarnet i famnen (Matt 2:11), stjärnan över Betlehem (Matt 2:2), jorden skakar n s (Matt 27:51)
    Famn(Roll, bool), Stjarna(bool), Skaka(f32),
    /// visas som barn (Jesus tolv år, Luk 2:42); sitter uppe i ett träd tills hen sänks ner (Sackeus, Luk 19:4); en sak på en bestämd plats (krubban)
    Barn(Roll), Uppe(Roll), BarKors(Roll, bool), /// märken på kroppen: 1 = törnekrona (Joh 19:2), 2 = såret i sidan (19:34)
    /// 4 = tunga av eld (Apg 2:3), 8 = huggormen vid handen (28:3), 16 = korgen utefter muren (9:25), 32 = blind (9:8), 64 = på en planka (27:44)
    Marke(Roll, u16), Avmarke(Roll, u16), Hojd(Roll, f32), Faller(Roll), /// ljus från himlen över någon (Apg 9:3), släcks
    Himmelsljus(Option<Roll>), Vind(f32), /// skriftrullen med scenen ur Skriften som texten syftar på, medan versen läses (src/referens.rs)
    Referens(crate::referens::Stalle), Stenar(Roll, Roll), /// båten är ett handelsskepp: 1 för segel, 2 seglen nerfirade, 3 aktern bruten (Apg 27)
    Skepp(u8), Simmar(Roll), /// linneduken med djuren: ner, upp (Apg 10:11, 10:16)
    Duk(bool), Boja(Roll), Lagg(&'static str, f32, f32), Undan(&'static str),
    /// kliver ur båten ut på vattnet (Petrus, Matt 14:29); sjunker till bröstet och dras upp (14:30–31)
    UtPaVattnet(Roll), Sjunk(Roll, bool),
}

/// ett alias som är en annan rolls eget namn hör till den rollen ("abraham" står bland Abrams alias, men "Gud sa till
/// Abraham" är Abraham – förut kom Abram också in i bild, 2026-12-16)
pub fn eget_alias(r: &RollInfo, a: &str) -> bool {
    static NAMN: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    let namn = NAMN.get_or_init(|| ROLLER.iter().map(|o| o.namn.to_lowercase()).collect());
    !namn.contains(a) || r.namn.to_lowercase() == a
}
/// en roll genom versens namnlista (manus::Plan::namn): "Johannes" → Johannes döparen där texten handlar om honom
pub fn genom_namn(r: Roll, namn: &[(String, String)]) -> Roll {
    namn.iter().find(|(t, _)| t == r.info().namn).and_then(|(_, n)| Roll::ur_namn(n)).unwrap_or(r)
}
impl H {
    /// varje roll i handlingen genom `f`
    pub fn byt_roller(&mut self, f: &impl Fn(Roll) -> Roll) {
        match self {
            H::Himmelsljus(Some(a)) | H::Avmarke(a, _) | H::Hojd(a, _) | H::Faller(a) | H::Simmar(a) | H::Boja(a) | H::KlivI(a) | H::KlivUr(a) | H::Over(a, _) | H::Sova(a, _) | H::Min(a, _) | H::Kom(a) | H::Fly(a) | H::Kla(a) | H::Bryt(a) | H::Visa(a) | H::GaBort(a) | H::Upptas(a) | H::Anlander(a) | H::Duva(a) | H::Stall(a, _, _) | H::Lop(a, _, _) | H::PaVattnet(a) | H::Goms(a) | H::Vanta(a) | H::Firas(a) | H::Barn(a) | H::Uppe(a) | H::BarKors(a, _) | H::Marke(a, _) | H::Famn(a, _) | H::UtPaVattnet(a) | H::Sjunk(a, _) => *a = f(*a),
            H::GaTill(a, b, _, _) | H::Vand(a, b) | H::Dop(a, b, _) | H::Stenar(a, b) => { *a = f(*a); *b = f(*b); }
            H::Plats(_) | H::Fard(_) | H::Storm(_) | H::Hjord | H::Ande | H::Ljus(_) | H::Paus(_) | H::Stjarna(_) | H::Skaka(_) | H::Lagg(..) | H::Undan(_) | H::Himmelsljus(None) | H::Referens(_) | H::Vind(_) | H::Skepp(_) | H::Duk(_) => {}
        }
    }
}
#[derive(Clone, Debug)]
pub struct Del { pub tal: bool, pub vem: String, pub text: String }
#[derive(Clone, Debug)]
pub struct Takt { pub kap: u32, pub vers: u32, pub delar: Vec<Del>, pub handlingar: Vec<H>,
    /// namnskyltarna i versen (manus::Plan::skyltar): (roll, namnet texten använder om personen)
    pub skyltar: Vec<(String, String)>,
    /// föremålen berättaren nämner i versen (manus::Plan::saker): (sort, antal)
    pub saker: Vec<(String, u32)>,
    /// namnen i versen och vilken roll de är (manus::Plan::namn)
    pub namn: Vec<(String, String)>,
    /// de som seriens plan har i bild i versen (bibel/manus/bocker); None = ingen plan, rollerna räknas fram ur texten
    pub med: Option<Vec<Roll>>,
    /// seriens tid på dygnet som kvällsljus (dag 0, morgon 0,3, kväll/natt 1); None = ingen plan
    pub kvall: Option<f32>,
    /// varför platsen byttes i den här takten (Versregistret, prompter/PLAN-VERSREGISTER.md): källan (T text, P seriens plan,
    /// R reserv) och regeln. None = ingen ny plats här (den ärvs). Ändrar inget beteende, bara kvittot.
    pub plats_kvitto: Option<(char, &'static str)>,
    /// vem som gör vad (2026-12-16): verb vars subjekt texten säger med ett namn, verb där regissören gissar, och hur många
    /// av de förra som skilde sig från gissningen
    pub subjekt: (u16, u16, u16),
    /// verb vars subjekt är ett pronomen som bara kan vara en person (P), och verb vars subjekt talardatan ger (D: meningen som leder in en replik)
    pub subjekt_pd: (u16, u16),
    /// verb vars objekt texten säger med ett namn ("slog Goliat", "gick till Samuel")
    pub objekt_t: u16,
    /// satser där frasreglerna fick subjektet ur texten (namn eller grupp vid första verbet) i stället för gissningen
    pub regel_subjekt: u16,
    /// "dödade"/"slog"/"grep" där den det gäller inte nämns i satsen: bara den som gör det visas (förut lades en gissad person ner)
    pub doda_utan_offer: u16,
    /// verb som ärvde ett säkert subjekt från verbet före i samma sats ("Juda drog ut … och förstörde")
    pub subjekt_arvt: u16,
    /// raderna i design/syftar.rs som användes i versen (index)
    pub syftar_anv: Vec<u16>,
    /// verb där MACULA:s subjekt ersatte regissörens gissning (NT)
    pub subjekt_m: u16,
    /// verb direkt efter "som" om någon som inte är en roll ("alla dem som kom"): visas inte
    pub relativ_bort: u16,
    /// där texten sa någon annan än gissningen: (gissningen, texten)
    pub subjekt_byten: Vec<(Roll, Roll)>,
    /// varifrån tiden på dygnet kommer: 'T' texten i versen, 'A' texten tidigare i scenen, 'P' planen, 'R' ingen (dag)
    pub tid_kvitto: char,
    /// scenen är läst för hand och låst (design/hand, src/hand.rs)
    pub hand: Option<&'static crate::hand::Scen> }

/// En känd person får en pil med namnet över huvudet (användarens beslut 2026-12-05): en enskild person med ett
/// egennamn ("Petrus", "Maria", "Paulus"), inte ett rollord i bestämd form ("Mannen", "Hövitsmannen", "Ängeln").
pub fn kand_person(namn: &str) -> bool {
    let Some(r) = Roll::ur_namn(namn) else { return false };
    if r.info().slag != RollSlag::Person || namn == "Jesus" { return false; }
    if namn == "Djävulen" { return true; } // Jud 1:9: det måste synas vem Mikael strider mot
    let forsta = namn.split_whitespace().next().unwrap_or("");
    let rollord = ["en", "an", "et", "na", "rn", "ln"].iter().any(|s| forsta.ends_with(s) && forsta.len() > 4) || ["Den", "Det", "En", "Ett", "Någon", "Hopen", "Rösten"].contains(&forsta);
    forsta.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && !rollord && !namn.contains(" och ") && !namn.contains("m.fl.")
}
/// vem som talar med vilken mun: "De onda andarna" talar genom mannen (Glyssen: demons/man delivered from Legion)
pub fn rost(vem: &str) -> Roll {
    // onda andar talar genom den besatte ("De onda andarna och Mannen", Legion i Mark 5)
    if Roll::ur_namn(vem).map(|r| r.info().slag == RollSlag::Ande).unwrap_or(false) { return Roll::Mannen; }
    // flera som talar tillsammans ("Jakob och De äldste", "Barnabas och Paulus"): den förste talar, de andra står bredvid
    if let Some((forst, _)) = vem.split_once(" och ") { if let Some(r) = Roll::ur_namn(forst.trim()) { if crate::utseende::har_kropp(r.info().besk) { return r; } } }
    Roll::ur_namn(vem).unwrap_or(Roll::Folket)
}

/// Regeltabellen: mönster i meningen (gemener) → handlingar. `sub` är meningens subjekt.
/// `huvud`: scenens huvudperson (Jesus i evangelierna, annars textens första talare)
fn regler(m: &str, sub: Roll, huvud: Roll, ut: &mut Vec<H>) {
    let har = |s: &str| m.contains(s);
    // "såg de hur han lyftes upp": den som tas upp är "han" (huvudpersonen), inte de som ser på
    if ["lyftes upp", "togs upp", "for upp", "blev upptagen", "upptogs", "fördes upp"].iter().any(|p| har(p)) && ![" dag ", " hade ", " har ", " som "].iter().any(|p| har(p)) { ut.push(H::Upptas(if har(" han ") || sub.grupp() { huvud } else { sub })); return; }
    if har("båtar följde") || har("for över") && har("båt") { ut.push(H::Fard(70.0)); }
    if har("sänt iväg folket") { ut.push(H::GaBort(Roll::Folket)); }
    if har("med i båten") || (har("steg") && (har("i båten") || har("i en båt"))) || har("stigit i båten") { ut.push(H::KlivI(sub)); if sub == huvud { ut.push(H::KlivI(Roll::Larjungar)); } }
    if har("ur båten") { ut.push(H::KlivUr(huvud)); ut.push(H::KlivUr(Roll::Larjungar)); }
    // hela ordet, ingen liknelse: "stormän", "stormade alla emot honom" och "såsom när en storm drar fram" (Apg 2:2) är inget oväder
    if m.split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "storm" | "stormen" | "stormvind" | "stormvinden" | "oväder")) && !["såsom", "liksom", "som en ", "som när"].iter().any(|p| har(p)) { ut.push(H::Storm(1.0)); }
    if har("lade sig vinden") || har("alldeles stilla") { ut.push(H::Storm(0.0)); }
    if har("sov") { ut.push(H::Sova(sub, true)); }
    if har("väckte") { ut.push(H::Over(sub, Some(Klipp::Vacka))); ut.push(H::Min(sub, -1)); }
    if har("stod han upp") || har("stod upp") { ut.push(H::Sova(sub, false)); ut.push(H::Over(sub, None)); }
    if har("befallde") { ut.push(H::Over(sub, Some(Klipp::Befalla))); ut.push(H::Min(sub, 1)); }
    if har("förskräckta") || har("blev rädda") || har("så rädda") { ut.push(H::Over(sub, Some(Klipp::Rad))); ut.push(H::Min(sub, -1)); }
    if har("oren ande") && har("emot honom") { ut.push(H::Visa(Roll::Mannen)); ut.push(H::GaTill(Roll::Mannen, huvud, 4.5, false)); }
    if har("kedjor") && (har("avslitna") || har("brutits")) { ut.push(H::Bryt(Roll::Mannen)); ut.push(H::Over(Roll::Mannen, Some(Klipp::Skrika))); }
    if har("skrek") { ut.push(H::Over(sub, Some(Klipp::Skrika))); }
    if har("sprang") && har("föll ner") { ut.push(H::GaTill(sub, huvud, 1.3, true)); ut.push(H::Over(sub, Some(Klipp::Knaboja))); }
    // föll ner och bad: hur man föll ner står i tabellen över vad som var normalt (på jorden = på ansiktet)
    else if har("föll ner") { ut.push(H::Over(sub, Some(if har(" bad") || har("tillbad") { match sed("be", m, false) { Klipp::BeLyft => Klipp::Knaboja, k => k } } else { Klipp::Knaboja }))); }
    if (har(" bad ") || har("be honom")) && sub != huvud { ut.push(H::Over(sub, Some(Klipp::Be))); }
    if har("följa med") && sub != huvud { ut.push(H::GaTill(sub, huvud, 1.4, false)); }
    if har("svinhjord") { ut.push(H::Visa(Roll::Svin)); ut.push(H::Visa(Roll::Herdar)); }
    if har("andarna ut och in i svinen") { ut.push(H::Ande); }
    if har("hjorden störtade") { ut.push(H::Hjord); }
    if har("skötte svinen flydde") { ut.push(H::Fly(Roll::Herdar)); }
    if har("gick ut för att se") || har("kom till jesus") { ut.push(H::Kom(Roll::Folket)); }
    // bara den som varit besatt (Mark 5:15): förut satte ordet "klädd" in honom i hela Bibeln, också som Johannes döparen (1:6)
    if har("klädd") && har("vid sina sinnen") { ut.push(H::Kla(Roll::Mannen)); ut.push(H::Over(Roll::Mannen, Some(Klipp::SittaMark))); }
    if har("lämna deras område") { ut.push(H::Over(Roll::Folket, Some(Klipp::Be))); }
    if har("gick han sin väg") { ut.push(H::GaBort(sub)); }
    if har("förundrade") { ut.push(H::Min(Roll::Folket, -1)); }
}

/// Fasta uttryck där verbet betyder något annat (2026-12-17): "slog läger" (slog upp tälten, ingen strid), "slog sig ner"
/// (satte sig), "slog sig för bröstet" (sorg). Annars verbet som det står.
fn uttryck(v: &'static crate::verb::Verb, ord: &[&str], i: usize) -> &'static crate::verb::Verb {
    use crate::verb::Gor;
    let efter: Vec<&str> = ord.iter().skip(i + 1).take(4).copied().collect();
    let som = |g: Gor| crate::verb::VERB.iter().find(|x| x.gor == g).unwrap_or(v);
    if matches!(ord[i], "slog" | "slå" | "slår" | "slagit") {
        if efter.contains(&"läger") { return som(Gor::Sitta); }
        // "slog sig ner", "slog de sig för bröstet"
        let sig = efter.iter().take(2).any(|w| *w == "sig");
        if sig && efter.contains(&"ner") { return som(Gor::Sitta); }
        if sig && efter.contains(&"bröstet") { return som(Gor::Radd); }
    }
    v
}
/// Vittnet ur MACULA (NT): de namngivna subjekten i versen. Är gissningen en av dem, eller finns inget vittne: None.
/// Annars den enda av dem som är en person med kropp (genom versens namnlista), aldrig Gud och aldrig ett val mellan två.
/// en roll som bara de handlästa scenerna ställer ut (design/roller.rs HAND): den gör inget namn tvetydigt i de andra böckerna
fn bara_hand(r: &RollInfo) -> bool { r.alias.is_empty() && r.repliker == 0 }
pub fn macula_roll(bok: &str, kap: u32, vers: u32, gissning: Roll, namn_nu: &[(String, String)], regel: bool) -> Option<Roll> {
    let m = crate::gen::macula_subjekt::subjekt_i(bok, kap as u16, vers as u16);
    if m.is_empty() { return None; }
    let ror = |n: &str| -> Option<Roll> {
        if let Some(r) = namn_nu.iter().find(|x| x.0 == n && x.1 != n).and_then(|x| Roll::ur_namn(&x.1)) { return Some(r); }
        // ett namn som flera roller bär (Johannes / Johannes döparen, Filippus / Filippus evangelisten): vittnet säger inte vem
        if ROLLER.iter().any(|x| x.namn.starts_with(&format!("{n} ")) && x.slag == RollSlag::Person && !bara_hand(x)) { return None; }
        let r = Roll::ur_namn(n).or_else(|| ROLLER.iter().position(|x| x.alias.iter().any(|a| *a == n.to_lowercase())).map(|i| Roll(i as u16)))?;
        Some(genom_namn(r, namn_nu))
    };
    // "Petrus|Simon": samma person med flera möjliga svenska namn – en roll per subjekt, den första som finns
    let roller: Vec<Roll> = m.iter().filter_map(|n| n.split('|').find_map(|x| ror(x))).collect();
    let gn = gissning.info().namn;
    // vittnet känner bara namngivna: är gissningen en namnlös ("mannen", "kvinnan", en grupp) kan den vara rätt fast MACULA
    // inte nämner den ("han bad honom enträget", Mark 5:10, är mannen, inte Jesus) – då gäller inte vittnet
    let namngiven = gissning.info().slag == RollSlag::Person && gissning.info().alias.iter().any(|a| crate::gen::egennamn::ar_namn(a.split_whitespace().next().unwrap_or("")));
    // gäller när gissningen kommer ur en regel (pronomen, arv); en ren gissning får vittnet ersätta ändå
    if regel && !namngiven { return None; }
    if roller.contains(&gissning) || m.iter().flat_map(|n| n.split('|')).any(|n| gn == n || gn.starts_with(&format!("{n} "))) { return None; }
    let kandidater: Vec<Roll> = roller.into_iter().filter(|r| r.info().slag == RollSlag::Person && crate::utseende::har_kropp(r.info().besk)).collect();
    // en ren gissning får ersättas av den förste av flera som MACULA låter handla ("de lämnade näten" = Simon och Andreas);
    // en regel (pronomen, arv) bara av en enda
    if kandidater.len() == 1 || (!regel && !kandidater.is_empty()) { Some(kandidater[0]) } else { None }
}
/// Var en bisats med eget subjekt börjar: "som" följt av ett namn, ett pronomen eller Gud ("som Jakob gav", "som hon hade fött",
/// "som Herren hade befallt"). "männen som var med honom" är ingen sådan – där gör männen något och är med.
pub fn bisats_med_subjekt(o: &[&str]) -> Option<usize> {
    o.windows(2).position(|w| w[0].trim_matches(|c: char| !c.is_alphanumeric()) == "som" && { let n = w[1].trim_matches(|c: char| !c.is_alphanumeric()); crate::gen::egennamn::ar_namn(n) || matches!(n, "han" | "hon" | "de" | "vi" | "jag" | "ni" | "du" | "herren" | "gud") })
}
#[path = "../design/syftar.rs"]
pub mod syftar;
/// Bokförda undantag (design/syftar.rs) för en vers: berättarens ord som i avsnittet syftar på en bestämd person byts mot
/// personens namn i regissörens kopia av texten. Svarar med kopian och vilka rader som användes.
pub fn syftar_i(bok: &str, kap: u32, vers: u32, delar: Vec<(String, String, String)>) -> (Vec<(String, String, String)>, Vec<u16>) {
    let rader: Vec<(usize, &syftar::Syftar)> = syftar::SYFTAR.iter().enumerate().filter(|(_, s)| s.bok == bok && (kap, vers) >= s.fran && (kap, vers) <= s.till).collect();
    if rader.is_empty() || std::env::var("UTAN_SYFTAR").is_ok() { return (delar, vec![]); }
    let mut anv: Vec<u16> = vec![];
    let ut = delar.into_iter().map(|(slag, vem, text)| {
        if slag != "ber" { return (slag, vem, text); }
        let mut ny = String::with_capacity(text.len());
        let mut ord = String::new();
        let mut spola = |ord: &mut String, ny: &mut String| {
            if !ord.is_empty() {
                let l = ord.to_lowercase();
                if let Some((i, s)) = rader.iter().find(|(_, s)| s.ord.contains(&l.as_str())) { ny.push_str(s.roll); if !anv.contains(&(*i as u16)) { anv.push(*i as u16); } } else { ny.push_str(ord); }
                ord.clear();
            }
        };
        for c in text.chars() { if c.is_alphanumeric() || c == '-' { ord.push(c); } else { spola(&mut ord, &mut ny); ny.push(c); } }
        spola(&mut ord, &mut ny);
        (slag, vem, ny)
    }).collect();
    (ut, anv)
}
/// Rollen vars alias är just det här ordet ("änka", "änkan", "lärjungarna", "petrus")
fn roll_ur_ord(w: &str) -> Option<Roll> {
    ROLLER.iter().enumerate().find(|(_, r)| crate::utseende::har_kropp(r.besk) && r.alias.iter().any(|a| *a == w)).map(|(i, _)| Roll(i as u16))
}
/// Ord som kan vara en ny handlande mellan två verb: pronomen, "som"/"vilka" (en bisats om någon annan), och varje ord
/// som är (början på) en rolls alias. Står inget sådant emellan gör samma person nästa verb.
fn bryter_arv(w: &str) -> bool {
    static ALIAS: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    let a = ALIAS.get_or_init(|| ROLLER.iter().flat_map(|r| r.alias.iter().filter_map(|a| a.split_whitespace().next().map(|s| s.to_string()))).collect());
    matches!(w, "han" | "hon" | "de" | "den" | "det" | "jag" | "vi" | "ni" | "du" | "man" | "som" | "vilka" | "vilken" | "vem" | "dessa" | "denne" | "alla" | "var" | "när" | "medan" | "tills" | "innan")
        || a.contains(w) || crate::gen::egennamn::ar_namn(w) || (w.len() > 4 && (w.ends_with("arna") || w.ends_with("erna") || w.ends_with("orna") || w.ends_with("aren") || w.ends_with("mannen") || w.ends_with("männen")))
}
/// en nekad sats beskriver något som inte händer
fn nekad(sats: &str) -> bool { [" inte ", " ingen ", " inget ", " inga ", " aldrig ", " ej ", " icke "].iter().any(|n| sats.contains(n)) }
/// Personer och grupper (ord som kan vara subjekt för en människas handling)
const PERSONORD: &[&str] = &["jesus", "han", "hon", "de", "vi", "jag", "du", "ni", "man", "mannen", "männen", "kvinnan", "kvinnorna", "folket", "folk", "lärjungarna", "lärjungar", "fariseerna", "skriftlärda", "översteprästerna", "barnet", "barnen", "soldaterna", "apostlarna", "ängeln", "änglarna", "anden", "andarna", "herden", "herdarna", "alla", "ingen", "någon", "somliga", "många", "judarna", "bröderna", "petrus", "johannes", "jakob", "andreas", "paulus", "pilatus", "herodes", "maria", "marta"];
/// Är subjektet för verbet på plats `i` en sak? Svensk ordföljd: subjektet står strax före verbet ("vågorna slog")
/// eller strax efter (omvänd ordföljd: "Då lade sig vinden"). En bestämd form (‑en, ‑et, ‑na) som inte är en person är en sak.
fn sak_subjekt(ord: &[&str], i: usize) -> bool {
    // "åt" är oftast en preposition ("skrattade åt honom", "tog honom åt sidan", "en båt åt honom"), inte "åt mat"
    if ord[i] == "åt" && ord.get(i + 1).map(|n| matches!(*n, "honom" | "henne" | "dem" | "sig" | "mig" | "oss" | "er" | "dig" | "sidan" | "alla" | "folket" | "jesus" | "var" | "varandra" | "de" | "den" | "det" | "herren" | "gud" | "sina" | "sin" | "sitt" | "dina" | "din" | "mina" | "min" | "städerna")).unwrap_or(false) { return true; }
    // "åt" är bara verbet äta när den som äter står direkt före ("de åt", "Jakob åt") eller satsen slutar ("och åt");
    // "gav åt Esau", "vägde upp åt Efron" är prepositionen (2026-12-17)
    if ord[i] == "åt" {
        let fore_ok = i > 0 && (matches!(ord[i - 1], "han" | "hon" | "de" | "vi" | "ni" | "jag" | "man" | "och" | "alla" | "folket") || crate::gen::egennamn::ar_namn(ord[i - 1]));
        let efter_ok = ord.get(i + 1).map(|n| matches!(*n, "och" | "av" | "bröd" | "kött" | "upp" | "sig")).unwrap_or(true);
        if !(fore_ok && efter_ok) && !(i > 0 && ord[i - 1] == "och") { return true; }
    }
    let bestamd_sak = |w: &str| !PERSONORD.contains(&w) && w.len() > 3 && (w.ends_with("en") || w.ends_with("et") || w.ends_with("na")) && crate::verb::sla_upp(w).is_none();
    let fore = if i > 0 { Some(ord[i - 1]) } else { None };
    let efter: Vec<&str> = ord.iter().skip(i + 1).take(2).copied().filter(|w| *w != "sig" && *w != "upp" && *w != "ut").collect();
    match fore {
        Some(w) if PERSONORD.contains(&w) => false,
        Some("den" | "det" | "detta" | "dessa" | "vilket") => true, // "så att den höll på att fyllas"
        // naturen handlar inte som en människa: "en molnsky tog honom", "en stark vind fyllde huset"
        Some("molnsky" | "moln" | "vind" | "storm" | "eld" | "jordbävning" | "ljus" | "blixt") => true,
        // "(berget) som ligger nära Jerusalem", "(platsen) som heter": ett läge, ingen handling
        Some("som") if matches!(ord[i], "ligger" | "låg" | "heter" | "hette" | "kallas" | "kallades") => true,
        Some(w) if bestamd_sak(w) => true,
        _ => efter.first().map(|w| bestamd_sak(w) && !PERSONORD.contains(w)).unwrap_or(false) && i <= 2,
    }
}

/// Verbtabellens handling → spelets handlingar (närmaste rörelse som motorn kan; se src/verb.rs)
#[path = "../design/normalt.rs"]
mod normalt;
/// Kroppsställningen för en handling ur tabellen över vad som var normalt (design/normalt.rs, med källor):
/// första raden vars ord finns i takten (eller "inne" när platsen är inomhus) gäller.
pub fn sed(handling: &str, text: &str, inne: bool) -> Klipp {
    let t = text.to_lowercase();
    let rad = normalt::SEDER.iter().filter(|s| s.handling == handling).find(|s| s.nar.is_empty() || s.nar.iter().any(|n| if *n == "inne" { inne } else { t.contains(n) }));
    match rad.map(|r| r.pose).unwrap_or("Sta") {
        "LiggaTillBords" => Klipp::LiggaTillBords, "SittaAta" => Klipp::Ata, "AtaSta" => Klipp::AtaSta, "Prostrera" => Klipp::Prostrera,
        "Knaboja" => Klipp::Knaboja, "BeLyft" => Klipp::BeLyft, "Be" => Klipp::Be, "BaraHuvud" => Klipp::BaraHuvud, "BaraAxel" => Klipp::BaraAxel,
        "Bara" => Klipp::Bara, _ => Klipp::Sta,
    }
}
/// "bad" är tvetydigt: "bad honom" (vädjade till någon) eller "gick upp på berget för att be" (bön till Gud)
fn vadjar(sats: &str) -> bool {
    let o: Vec<&str> = sats.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    o.windows(2).any(|w| matches!(w[0], "bad" | "ber" | "bönföll" | "vädjade") && matches!(w[1], "honom" | "henne" | "dem" | "jesus" | "mig" | "oss"))
}

fn fran_verb(g: crate::verb::Gor, sub: Roll, obj: Roll, ut: &mut Vec<H>, sats: &str, takt: &str, inne: bool) {
    use crate::verb::Gor::*;
    let over = |k: Klipp| H::Over(sub, Some(k));
    // Jesus och lärjungarna är redan tillsammans: att han "kom" eller "gick" är inte att gå fram till dem
    let tillsammans = (sub == Roll::Jesus && obj == Roll::Larjungar) || (sub == Roll::Larjungar && obj == Roll::Jesus && matches!(g, Ga | Folja));
    if tillsammans && matches!(g, Komma | Folja | Ga) { ut.push(H::Vand(sub, obj)); return; }
    let tillagg: Vec<H> = match g {
        TalaTill | Lyssna | Tanka => vec![H::Vand(sub, obj)],
        Undervisa => vec![H::Vand(sub, obj), over(Klipp::Tala)],
        Befalla => vec![over(Klipp::Befalla), H::Min(sub, 1)],
        Peka => vec![H::Vand(sub, obj), over(Klipp::Peka)],
        Ropa => vec![over(Klipp::Skrika)],
        Komma | Folja => vec![H::GaTill(sub, obj, 1.8, false)],
        Ga => vec![H::GaTill(sub, obj, 2.5, false)],
        Springa => vec![H::GaTill(sub, obj, 1.3, true)],
        GaBort => vec![H::GaBort(sub)],
        Fly => vec![H::Fly(sub)],
        Samlas => vec![H::Kom(sub)],
        KlivaI => vec![H::KlivI(sub)],
        KlivaUr => vec![H::KlivUr(sub)],
        Fara => vec![H::Fard(40.0)],
        Sitta => vec![over(Klipp::SittaMark)],
        Ligga => vec![over(Klipp::Ligga)],
        Sta => vec![H::Over(sub, None)],
        ResaSig => vec![H::Sova(sub, false), H::Over(sub, None)],
        Knaboja | Falla | Tillbe => vec![H::GaTill(sub, obj, 1.2, false), over(Klipp::Knaboja)],
        Sova => vec![H::Sova(sub, true)],
        Vakna => vec![H::Sova(sub, false)],
        Radd => vec![over(Klipp::Rad), H::Min(sub, -1)],
        Glad => vec![H::Min(sub, 2)],
        Grata | Forundrad => vec![H::Min(sub, -1)],
        Arg => vec![H::Min(sub, 1)],
        Rora | Bota | Smorja | Tvatta | Dopa => vec![H::GaTill(sub, obj, 0.8, false), over(Klipp::Rora)],
        Ge => vec![H::GaTill(sub, obj, 0.9, false), over(Klipp::Ge)],
        Kyssa | Omfamna => vec![H::GaTill(sub, obj, 0.5, false), over(Klipp::Ge)],
        Ta | Skriva => vec![over(Klipp::Ta)],
        Bara => vec![over(sed("bära", takt, inne))],
        Lasa => vec![over(Klipp::Bara)],
        Bryta => vec![over(Klipp::Ge)],
        Kasta | Sla => vec![H::GaTill(sub, obj, 0.9, false), over(Klipp::Befalla)],
        Ata | Dricka => vec![over(sed("äta", takt, inne))],
        Gripa | Binda => vec![H::GaTill(sub, obj, 0.7, true)],
        Doda => vec![H::Over(obj, Some(Klipp::Ligga))],
        Bedja if vadjar(sats) => vec![over(sed("vädja", takt, inne))],
        Bedja => vec![over(sed("be", takt, inne))],
        // fasta är ingen kroppsställning
        Be => vec![],
        Valsigna => vec![over(Klipp::Befalla)],
    };
    // samma subjekt får inte gå till sig självt
    for t in tillagg { if !matches!(t, H::GaTill(a, b, _, _) | H::Vand(a, b) if a == b) { ut.push(t); } }
}

/// Vem texten talar om just nu: den i fokus (den senast namngivna personen som gör något), den andra personen
/// i samtalet, och gruppen som "de" syftar på.
struct Fokus { fokus: Roll, andra: Roll, grupp: Roll, forra: Roll, hon: Roll }
impl Fokus {
    /// en kvinna i fokus blir "hon", en man "han"; en namngiven grupp blir "de"
    fn satt(&mut self, r: Roll) {
        if r.info().besk.starts_with("kvinna") { self.hon = r; return; }
        // en grupp som heter som en ort ("Aroer", "Gaza" – talare i profetiorna) blir inte "de" för att orten nämns
        if r.grupp() && crate::gen::karta::PLATS_NAMN.contains(&r.info().namn) { return; }
        if r.grupp() { self.grupp = r; return; }
        if r.enskild() && r != self.fokus { self.andra = self.fokus; self.fokus = r; }
    }
}
/// Subjektet i en sats (meningen delad vid komma): namn och roller först i satsen, sedan pronomen.
/// "han" = den i fokus, men den andra om Jesus nämns i samma mening ("När han fick se Jesus …, sprang han fram").
/// En sats utan subjekt ("och skrek med hög röst") ärver föregående sats subjekt.
fn subjekt(sats: &str, mening: &str, f: &Fokus) -> Option<Roll> {
    let ord: Vec<&str> = sats.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let pos = |w: &[&str]| ord.iter().position(|o| w.contains(o));
    if sats.contains("som skötte svinen") { return Some(Roll::Herdar); }
    if sats.contains("som hade varit besatt") { return Some(Roll::Mannen); }
    let mut kand: Vec<(usize, Roll)> = vec![];
    if let Some(i) = pos(&["jesus"]) { kand.push((i, Roll::Jesus)); }
    if let Some(i) = pos(&["mannen", "man"]) { kand.push((i, Roll::Mannen)); }
    // den orena anden handlar genom mannen den besatt. Anden (den Helige, Mark 1:12) är aldrig någon i bild (2026-12-22)
    if ["oren", "onda", "stum"].iter().any(|w| mening.contains(w)) { if let Some(i) = pos(&["andarna", "anden"]) { kand.push((i, Roll::Mannen)); } }
    if let Some(i) = pos(&["hjorden", "svinen"]) { kand.push((i, Roll::Svin)); }
    if let Some(i) = pos(&["lärjungar", "lärjungarna"]) { kand.push((i, Roll::Larjungar)); }
    // obestämda grupper ("Då kom några till honom", "många samlades") är folk, inte lärjungarna
    if let Some(i) = pos(&["några", "många", "somliga", "folkskaran", "folkskara", "skaran"]) { kand.push((i, Roll::Folket)); }
    // namn och rollord ur rollistan ("Petrus", "Pilatus", "hövitsmannen", "fariséerna"). "herren" är tvetydigt i NT
    // (Gud eller Jesus) och "jesu" är genitiv ("Jesu lärjungar"): de räknas inte.
    static INDEX: std::sync::OnceLock<AliasIndex> = std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| alias_index(|r| !ROLLER[..6].iter().any(|x| std::ptr::eq(x, r)), |r, a| !matches!(a, "herren" | "herre" | "jesu" | "gud herren" | "herren gud") && eget_alias(r, a)));
    {
        let mut forra_nr = u32::MAX;
        for (nr, i, _, roll) in alias_traffar(index, &ord, |_| true) {
            // bara aliasets första plats i satsen räknas
            if nr == forra_nr { continue; }
            forra_nr = nr;
            let r = roll.info();
            {
                // "det jordstycke som Jakob gav": någon i en bisats handlar inte nu (Joh 4:5–7; 2026-12-17, mätt mot MACULA).
                // Anföranden ("hos profeten Jesaja") räknas fortfarande här – Mark 1:2 behöver någon i bild; pronomenregeln hoppar över dem.
                if i > 0 && ord[i - 1] == "som" { continue; }
                // den man talar om ("talade … om Johannes döparen") är varken den som gör något eller den det riktas mot
                if i > 0 && ord[i - 1] == "om" && std::env::var("UTAN_OM_NAMN").is_err() { continue; }
                // och allt efter "som" i satsen ("som Jakob gav åt sin son Josef")
                if bisats_med_subjekt(&ord).map(|s| i > s).unwrap_or(false) && std::env::var("UTAN_BISATS_UT").is_err() { continue; }
                // en person som heter som en ort på kartan, efter en preposition eller "heter/kallas", är orten ("en stad som heter Efraim")
                if i > 0 && crate::gen::karta::PLATS_NAMN.contains(&r.namn) && matches!(ord[i - 1], "heter" | "kallas" | "i" | "till" | "från" | "mot" | "vid" | "ur") { continue; }
                if !kand.iter().any(|k| k.0 == i) { kand.push((i, roll)); }
            }
        }
    }
    // "en samaritisk kvinna kom": en obestämd kvinna är Kvinnan
    if let Some(i) = ord.iter().position(|w| *w == "kvinna") { if (i.saturating_sub(3)..i).any(|k| ord[k] == "en") { if let Some(r) = Roll::ur_namn("Kvinnan") { kand.push((i, r)); } } }
    if let Some(i) = pos(&["han"]) {
        let jesus_namns = mening.split(|c: char| !c.is_alphanumeric()).any(|w| w == "jesus");
        let mut r = if jesus_namns { if f.fokus == Roll::Jesus { f.andra } else { f.fokus } } else { f.fokus };
        // den som talar till en hel grupp ("han sa till dem", "kallade till sig folket") är i evangelierna nästan alltid Jesus
        if !jesus_namns && r != Roll::Jesus && f.andra == Roll::Jesus && (sats.contains(" till dem") || sats.contains("till sig folket") || sats.contains("till sig de tolv") || sats.contains("sina lärjungar")) { r = Roll::Jesus; }
        // den som namnges efter en preposition i satsen ("sa till Petrus", "föll ner för Jesus") är objekt, inte "han"
        let objekt: Vec<Roll> = kand.iter().filter(|k| k.0 > 0 && matches!(ord[k.0 - 1], "till" | "åt" | "för" | "mot" | "med" | "om" | "på")).map(|k| k.1).collect();
        if objekt.contains(&r) { r = if r == f.fokus { f.andra } else { f.fokus }; }
        kand.push((i, r));
    }
    if let Some(i) = pos(&["hon"]) { kand.push((i, f.hon)); }
    // "en röst ur skyn/från himlen" är Gud (som aldrig syns); en annan röst är Rösten
    if let Some(i) = pos(&["röst"]) { if ord.get(i.wrapping_sub(1)).map(|w| *w == "en").unwrap_or(false) { let himmel = ["skyn", "himlen", "molnet"].iter().any(|w| mening.contains(w)); kand.push((i, Roll::ur_namn(if himmel { "Gud" } else { "Rösten" }).unwrap_or(Roll::Folket))); } }
    // "de" är pronomen, inte artikel ("de onda andarna", "de som …")
    if let Some(i) = ord.iter().enumerate().position(|(j, o)| *o == "de" && !ord.get(j + 1).map(|n| ["onda", "orena", "andra", "tolv"].contains(n)).unwrap_or(false)) { kand.push((i, f.grupp)); }
    // objekt ("för honom", "till jesus") är inte subjekt: bara ord före verbet räknas när satsen börjar med en bisats
    // efter en preposition står inget subjekt ("genom många säkra bevis", "åt apostlarna") – utom pronomenen som redan valts
    const PREP: &[&str] = &["genom", "av", "med", "till", "för", "om", "på", "i", "från", "åt", "mot", "efter", "hos", "bland", "under", "över", "utan", "inför"];
    let fore = kand.clone();
    kand.retain(|k| k.0 == 0 || !PREP.contains(&ord[k.0 - 1]) || matches!(ord[k.0], "han" | "hon" | "de"));
    // står den enda kandidaten efter en preposition är satsens subjekt underförstått (föregående sats subjekt)
    if kand.is_empty() && fore.iter().any(|k| k.0 > 0 && ord[k.0 - 1] != "genom") { kand = fore; }
    kand.sort_by_key(|k| k.0);
    kand.first().map(|k| k.1)
}

/// Breven är skrivna av en person till läsare: brevets egen text är författarens röst, inte en berättelse att spela upp.
/// Hebreerbrevet säger inte vem som skrev det: en namnlös brevskrivare (hans beslut 2026-12-24; förut Paulus efter KJV:s överskrift).
/// Annars följs KJV:s (Textus Receptus) överskrifter:
/// Judas brev = "The General Epistle of Jude" (Judas, Jakobs bror, 1:1; varken Iskariot eller aposteln Judas i Joh 14:22: brevet skiljer honom från apostlarna, 1:17).
pub fn brev(bok: &str) -> Option<&'static str> {
    Some(match bok {
        "ROM" | "1CO" | "2CO" | "GAL" | "EPH" | "PHP" | "COL" | "1TH" | "2TH" | "1TI" | "2TI" | "TIT" | "PHM" => "Paulus",
        "HEB" => "Brevskrivaren",
        "JAS" => "Jakob Herrens bror", // samma man som i Apg 15; aposteln Jakob dödas i Apg 12:2
        "1PE" | "2PE" => "Petrus", "1JN" | "2JN" | "3JN" => "Johannes", "JUD" => "Judas Jakobs bror",
        _ => return None,
    })
}
/// Ett brevs delar: berättande text blir författarens replik (ordalydelsen är densamma, bara rösten byts).
/// Repliker i brevet (citat, tänkta invändningar) behåller sin talare.
pub fn som_brev(forfattare: &str, delar: Vec<(String, String, String)>) -> Vec<(String, String, String)> {
    delar.into_iter().map(|(typ, vem, text)| if typ == "ber" { ("tal".to_string(), forfattare.to_string(), text) } else { (typ, vem, text) }).collect()
}

#[path = "../design/dramatik.rs"]
mod dramatik_tab;
/// Extra paus (s) för en takt när spelet går av sig självt (design/dramatik.rs): den största träffen gäller.
pub fn dramatik(t: &Takt) -> f32 {
    let text: String = t.delar.iter().map(|d| d.text.to_lowercase()).collect::<Vec<_>>().join(" ");
    dramatik_tab::DRAMATIK.iter().filter(|(o, _)| text.contains(o)).map(|x| x.1).fold(0.0, f32::max)
}

pub fn takter() -> Vec<Takt> {
    takter_ur(crate::gen::manus::TAKTER.iter().map(|(k, v, d)| (*k, *v, d.iter().map(|x| (x.0.to_string(), x.1.to_string(), x.2.to_string())).collect())))
}

/// Platsbyte: en sats med ett rörelse- eller lägesverb och en plats ("gick in i synagogan", "var i öknen",
/// "kom över … in i gadarenernas land"). Satser utan sådant verb ("höll till uppe i bergen", "störtade ner i sjön")
/// byter inte plats, så en scen ligger kvar där den är.
/// Att gå i land: från sjön till stranden (Mark 6:34 "när Jesus steg i land", 6:54 "steg ur båten", Joh 21:9, Apg 27:44).
/// En förflyttning (verb i samma sats) och ett av uttrycken för land; "han var ensam på land" (Mark 6:47) är ingen.
pub fn i_land(text: &str) -> bool {
    const VERB: &[&str] = &["steg", "gick", "klev", "kom", "kommit", "rodde", "drog", "tog", "simmade", "räddades", "räddade", "hoppade", "kastade", "lade"];
    const LAND: &[&str] = &["i land", "på land", "till land", "ur båten", "ur båtarna", "ur skeppet", "till stranden", "upp på stranden", "i hamn"];
    text.split(|c| matches!(c, ',' | '.' | ':' | ';' | '!' | '?')).any(|s| { let l = s.to_lowercase(); let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).collect(); ord.iter().any(|w| VERB.contains(w)) && LAND.iter().any(|x| ord.windows(x.split(' ').count()).any(|w| w.join(" ") == *x)) })
}
pub fn plats_byte(text: &str) -> Option<Plats> {
    const VERB: &[&str] = &["gick", "kom", "for", "drog", "steg", "begav", "vandrade", "återvände", "vände", "tillbaka", "seglade", "reste", "rodde", "anlände", "ledde", "förde", "fördes", "leddes", "var", "satt", "låg", "bodde", "stannade", "kommit", "gått", "farit", "följde", "fördes",
        // att sättas eller hållas någonstans är också en plats för scenen ("satte honom i fängelse", "förvarades i fängelset", Apg 12)
        "satte", "satt", "kastade", "kastades", "förvarades", "hölls", "sov", "stod", "samlade", "samlades", "församlade", "utsänd", "sändes"];
    // den sista platsen berättelsen går till i takten ("kom de till Jerusalem. Och Jesus gick in i templet" → templet)
    let mut sist = None;
    for sats in text.split(|c| matches!(c, ',' | '.' | ':' | ';' | '!' | '?')) {
        let l = sats.to_lowercase();
        // "kvinnor som hade gått upp med honom till Jerusalem" är bakgrund, ingen förflyttning nu
        if l.contains("som hade ") || l.contains("som hade\n") { continue; }
        // "sedan Johannes hade blivit satt i fängelse, kom Jesus till Galileen", "att Johannes var satt i fängelse": något som redan hänt (Mark 1:14)
        { let o: Vec<&str> = l.split_whitespace().collect(); if o.contains(&"satt") && ((o.contains(&"sedan") && o.contains(&"hade")) || (o.first() == Some(&"att") && o.contains(&"var"))) { continue; } }
        // målet, inte utgångspunkten: "vände tillbaka till Jerusalem från det berg som heter Olivberget" → Jerusalem
        if l.split(|c: char| !c.is_alphanumeric()).any(|w| VERB.contains(&w)) { if let Some(p) = plats_ur(&utan_fran(sats)) { sist = Some(p); } }
    }
    sist
}
/// Orten en förflyttning går till ("drog vi upp till Jerusalem", "kom till Cesarea"): ett egennamn ur platstabellens
/// ord. Två städer är två scener även när platstypen är densamma (Cesarea → Jerusalem, Apg 21).
pub fn ort_byte(text: &str) -> Option<String> {
    const VERB: &[&str] = &["gick", "kom", "for", "drog", "steg", "begav", "vandrade", "återvände", "vände", "seglade", "reste", "anlände", "kommit", "farit", "gått"];
    let mut sist = None;
    for sats in text.split(|c| matches!(c, ',' | '.' | ':' | ';' | '!' | '?')) {
        if sats.to_lowercase().contains("som hade ") { continue; }
        let mal = { let l = sats.to_lowercase(); match l.find(" från ") { Some(i) => sats[..i.min(sats.len())].to_string(), None => sats.to_string() } };
        let ord: Vec<&str> = mal.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
        if !ord.iter().any(|w| VERB.contains(&w.to_lowercase().as_str())) { continue; }
        for w in &ord { if w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) { let l = w.to_lowercase(); if crate::plats::PLATSER.iter().any(|p| p.ord.contains(&l.as_str())) { sist = Some(l); } } }
    }
    sist
}
/// en sats där någon reser till en plats: ett rörelseverb och sedan "till"/"in i" och en plats eller ort som spelet känner
/// (plats_byte, ort_byte) – "Abram begav sig ner till Egypten", "Så kom Jesus in i Jerusalem". Aldrig nekande ("kom inte till").
pub fn reser(sats: &str) -> bool {
    let l = sats.to_lowercase();
    let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    const RESA: &[&str] = &["gick", "kom", "drog", "for", "reste", "vände", "återvände", "flydde", "begav", "seglade", "vandrade", "tågade", "anlände"];
    let Some(vi) = ord.iter().position(|w| RESA.contains(w)) else { return false };
    if ord.iter().any(|w| matches!(*w, "inte" | "icke" | "aldrig")) || (vi > 0 && ord[vi - 1] == "att") { return false; }
    let efter = ord[vi..].join(" ");
    (efter.contains(" till ") || efter.contains(" in i ")) && (plats_byte(sats).is_some() || ort_byte(sats).is_some())
}
/// vem som reser i satsen – bara när texten säger det med ett namn (aldrig ett pronomen eller "de"; stickprov 2026-12-16:
/// regissörens vanliga subjekt gav fel person varannan gång): namnet direkt före verbet ("Abram begav sig", "när Petrus
/// kom"), inte efter en preposition ("ryktet om Salomo, kom hon"), eller direkt efter verbet i omvänd ordföljd ("Så kom
/// Jesus", "Därefter gick Jesus"). Bara enskilda personer med kropp.
pub fn resenarer_i(sats: &str, namn_nu: &[(String, String)]) -> Vec<Roll> {
    if !reser(sats) { return vec![]; }
    let l = sats.to_lowercase();
    let o: Vec<&str> = l.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).collect();
    const RESA: &[&str] = &["gick", "kom", "drog", "for", "reste", "vände", "återvände", "flydde", "begav", "seglade", "vandrade", "tågade", "anlände"];
    let Some(vi) = o.iter().position(|w| RESA.contains(w)) else { return vec![] };
    strikt_subjekt(&o, vi, namn_nu).into_iter().collect()
}
/// egennamnen i en sats (gemener, ord för ord): (första ordet, efter sista ordet, roll). Bara enskilda personer med kropp
/// och egennamn; namn som också är ett folk ("hela Israel") och namn efter "hela" räknas inte.
/// namn som också är ett folk ("hela Israel", "Israel blev slaget")
pub const FOLK: &[&str] = &["Israel", "Juda", "Edom", "Moab", "Efraim", "Benjamin", "Manasse", "Dan", "Assur", "Aram", "Egypten"];
/// Den sista gruppen (eller det folk) som är subjekt längre in i satsen, efter "och"/"men" och direkt före ett verb
/// (2026-12-17, "kör på det naturliga steget": "Så stred filisteerna och Israel blev slaget, och de flydde" – de som flydde
/// är Israel, inte filisteerna, som regissören förut gissade). Den blir "de" i nästa sats.
pub fn grupp_som_subjekt_inne(o: &[&str]) -> Option<Roll> {
    let mut kand: Vec<(usize, usize, Roll)> = grupper_i_sats(o);
    for (ri, r) in ROLLER.iter().enumerate() {
        if !FOLK.contains(&r.namn) { continue; }
        for a in r.alias.iter() { if let Some(i) = o.iter().position(|w| w == a) { kand.push((i, i + 1, Roll(ri as u16))); } }
    }
    kand.into_iter().filter(|(i, e, _)| *i >= 1 && matches!(o[i - 1], "och" | "men") && *e < o.len() && (crate::verb::sla_upp(o[*e]).is_some() || matches!(o[*e], "blev" | "var" | "hade" | "måste" | "kunde" | "ville")))
        .max_by_key(|x| x.0).map(|x| x.2)
}
/// En sats med två subjekt efter varandra delas där det andra börjar (2026-12-17): "så stred filisteerna och israel blev slaget"
/// → "så stred filisteerna" + "och israel blev slaget", så att varje verb får sitt eget subjekt. Bara när "och"/"men" följs
/// av ett namn, en grupp eller ett folk direkt före ett verb, och delen före redan har ett verb ("Petrus och Johannes gick" delas inte).
pub fn dela_vid_nytt_subjekt(sats: &str, namn_nu: &[(String, String)]) -> Vec<String> {
    if std::env::var("UTAN_DELNING").is_ok() { return vec![sats.to_string()]; }
    let ord: Vec<&str> = sats.split(' ').collect();
    let rena: Vec<String> = ord.iter().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).collect();
    let o: Vec<&str> = rena.iter().map(|s| s.as_str()).collect();
    let mut kand: Vec<(usize, usize)> = namn_i_sats(&o, namn_nu).iter().map(|x| (x.0, x.1)).chain(grupper_i_sats(&o).iter().map(|x| (x.0, x.1))).collect();
    for r in ROLLER.iter().filter(|r| FOLK.contains(&r.namn)) { for a in r.alias.iter() { for (i, w) in o.iter().enumerate() { if w == a { kand.push((i, i + 1)); } } } }
    let verb = |w: &str| crate::verb::sla_upp(w).is_some() || matches!(w, "blev" | "var");
    let mut snitt: Vec<usize> = kand.into_iter().filter(|(i, e)| *i >= 1 && matches!(o[i - 1], "och" | "men") && *e < o.len() && verb(o[*e]) && (0..i - 1).any(|j| verb(o[j]))).map(|x| x.0 - 1).collect();
    snitt.sort(); snitt.dedup();
    if snitt.is_empty() { return vec![sats.to_string()]; }
    let mut ut = vec![]; let mut fran = 0;
    for s in snitt { ut.push(ord[fran..s].join(" ")); fran = s; }
    ut.push(ord[fran..].join(" "));
    ut
}
/// Alias → roll, uppslaget på aliasets första ord (2026-12-22, "optimera kedjan"): förut jämfördes varje alias i hela rollistan
/// med varje ord i varje sats, och det var halva regissörens tid. Ordningen (roll, alias, plats i satsen) är densamma som förut.
pub type AliasIndex = std::collections::HashMap<&'static str, Vec<(u32, Vec<&'static str>, Roll)>>;
pub fn alias_index(med: impl Fn(&'static RollInfo) -> bool, alias_ok: impl Fn(&'static RollInfo, &'static str) -> bool) -> AliasIndex {
    let mut ut = AliasIndex::new(); let mut nr = 0;
    for (ri, r) in ROLLER.iter().enumerate() {
        if !med(r) { continue; }
        for a in r.alias.iter().filter(|a| alias_ok(r, a)) {
            let aw: Vec<&'static str> = a.split_whitespace().collect();
            if let Some(w) = aw.first() { ut.entry(*w).or_default().push((nr, aw.clone(), Roll(ri as u16))); nr += 1; }
        }
    }
    ut
}
/// träffarna i satsen: (aliasets nummer, från, till, roll), i aliasens ordning och sedan från vänster
pub fn alias_traffar(index: &AliasIndex, o: &[&str], ok: impl Fn(usize) -> bool) -> Vec<(u32, usize, usize, Roll)> {
    let mut ut: Vec<(u32, usize, usize, Roll)> = vec![];
    for (i, w) in o.iter().enumerate() {
        let Some(l) = index.get(w) else { continue };
        for (nr, aw, r) in l { if o[i..].starts_with(aw) && ok(i) { ut.push((*nr, i, i + aw.len(), *r)); } }
    }
    ut.sort_by_key(|x| (x.0, x.1));
    ut
}
fn alias_i_sats(index: &AliasIndex, o: &[&str], ok: impl Fn(usize) -> bool) -> Vec<(usize, usize, Roll)> { alias_traffar(index, o, ok).into_iter().map(|x| (x.1, x.2, x.3)).collect() }
pub fn namn_i_sats(o: &[&str], _namn_nu: &[(String, String)]) -> Vec<(usize, usize, Roll)> {
    static INDEX: std::sync::OnceLock<AliasIndex> = std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| alias_index(|r| {
        if !matches!(r.slag, RollSlag::Person) || !crate::utseende::har_kropp(r.besk) || r.namn == "Gud" || FOLK.contains(&r.namn) { return false; }
        // bara egennamn ur bibeldatan ("Jonatan" är ett namn, "Ängeln" ett rollord) – och Jesus
        let forsta = r.namn.split_whitespace().next().unwrap_or("").trim_end_matches(',').to_lowercase();
        // en roll som ett bokfört undantag pekar på är en känd person, också när bibeldatan stavar namnet annorlunda (Goliat/Goljat)
        r.namn == "Jesus" || crate::gen::egennamn::ar_namn(&forsta) || syftar::SYFTAR.iter().any(|s| s.roll == r.namn)
    }, |r, a| eget_alias(r, a) && !matches!(a, "jesu" | "herren" | "herre") && a.chars().next().map(|c| c.is_alphabetic()).unwrap_or(false)));
    alias_i_sats(index, o, |i| !(i > 0 && o[i - 1] == "hela"))
}
/// Vem som gör verbet på plats `vi` – bara när texten säger det med ett namn (2026-12-16, "fokusera på regissören"):
/// namnet direkt före verbet ("Petrus svarade", "när Jesus kom"), inte efter en preposition ("ryktet om Salomo, kom
/// hon"), eller direkt efter verbet i omvänd ordföljd ("Då svarade Petrus", "Så gick Jesus", "begav sig också Josef").
/// Aldrig ett pronomen: där gissar regissören som förut. Stickprov på resorna: alla rätt.
pub fn strikt_subjekt(o: &[&str], vi: usize, namn_nu: &[(String, String)]) -> Option<Roll> {
    const PREP: &[&str] = &["med", "om", "till", "för", "av", "hos", "mot", "från", "åt", "efter", "på", "i", "över", "under", "genom", "vid", "ur", "inför", "bland"];
    // "och"/"men" före verbet är ett andra verb med samma subjekt ("och kallade Simei"), ingen omvänd ordföljd
    const INLEDNING: &[&str] = &["så", "då", "sedan", "därefter", "nu", "därifrån", "därför", "senare"];
    if vi >= o.len() { return None; }
    let namn = namn_i_sats(o, namn_nu);
    // namnet före verbet bara i satsens början ("hämta David sa hon": David är objekt till hämta)
    const SATSBORJAN: &[&str] = &["och", "men", "när", "då", "sedan", "att", "så", "eftersom", "medan", "innan", "där", "som", "nu", "också"];
    if let Some((i, _, r)) = namn.iter().filter(|(_, s, _)| *s == vi).max_by_key(|x| x.1 - x.0) {
        // "Mose och Aron sa": båda gör det, den förste är subjektet
        let (mut i, mut r) = (*i, *r);
        while i >= 2 && o[i - 1] == "och" { if let Some((j, _, q)) = namn.iter().filter(|(_, s, _)| *s == i - 1).max_by_key(|x| x.1 - x.0) { i = *j; r = *q; } else { break; } }
        let (i, r) = (&i, &r);
        return if *i == 0 || (SATSBORJAN.contains(&o[i - 1]) && !PREP.contains(&o[i - 1])) { Some(*r) } else { None }; }
    // omvänd ordföljd bara efter ett inledande ord ("Då svarade Petrus"); "Ornan svarade David" är David objekt
    const TIDSORD: &[&str] = &["detta", "det", "dagen", "natten", "morgonen", "kvällen", "tid", "dag", "år", "timmen", "stund"];
    // en sats som börjar med verbet (efter ett kommatecken: "…, svarade Paulus och sa") säger inte om namnet är subjekt
    let inledd = vi > 0 && (INLEDNING.contains(&o[vi - 1]) || TIDSORD.contains(&o[vi - 1]));
    let efter = (vi + 1..(vi + 3).min(o.len())).find(|&x| !matches!(o[x], "sig" | "också" | "nu" | "åter")).unwrap_or(vi + 1);
    if inledd { if let Some((_, _, r)) = namn.iter().filter(|(i, _, _)| *i == efter).max_by_key(|x| x.1 - x.0) { return Some(*r); } }
    // "Så stred filisteerna": en grupp i omvänd ordföljd efter samma inledande ord
    if inledd { if let Some((_, _, r)) = grupper_i_sats(o).into_iter().filter(|(i, _, _)| *i == efter).max_by_key(|x| x.1 - x.0) { return Some(r); } }
    // en grupp först i satsen direkt före verbet (2026-12-17, verben omgång 3: "Och filisteerna drog upp", "men hela folket
    // svarade"); bara rak ordföljd – efter verbet är en grupp lika ofta objekt
    if let Some((i, _, r)) = grupper_i_sats(o).into_iter().filter(|(_, s, _)| *s == vi).max_by_key(|x| x.1 - x.0) {
        let i = if i > 0 && matches!(o[i - 1], "hela" | "alla") { i - 1 } else { i };
        if i == 0 || (SATSBORJAN.contains(&o[i - 1]) && !PREP.contains(&o[i - 1])) {
            if std::env::var("SPAR_OBJEKT").is_ok() { eprintln!("SUBJ {:?} <- {}", r, o[i.saturating_sub(2)..(vi + 2).min(o.len())].join(" ")); }
            return Some(r);
        }
    }
    None
}
/// Vem "han", "hon" eller "de" vid verbet är (2026-12-16, "fortsätt med han och de"). Nominativ är alltid subjekt
/// ("han sa", "sa han"; objektet heter "honom"). Bara när det är säkert: exakt en person av rätt kön (en grupp för "de")
/// nämns i meningen före eller tidigare i samma mening, och ingen okänd person (ett namn med stor bokstav som varken är en
/// roll eller en plats) står där. Annars gissar regissören som förut.
pub fn pronomen_subjekt(o: &[&str], vi: usize, fore_meningen: &str, fore_satsen: &str, okand: bool, namn_nu: &[(String, String)], fortsatt: (Option<Roll>, Option<Roll>), scenens: (Option<Roll>, Option<Roll>)) -> Option<Roll> {
    if okand || vi >= o.len() { return None; }
    let nom = |w: &str| matches!(w, "han" | "hon" | "de");
    let (pi, p) = if vi >= 1 && nom(o[vi - 1]) { (vi - 1, o[vi - 1]) } else if vi + 1 < o.len() && nom(o[vi + 1]) { (vi + 1, o[vi + 1]) } else { return None };
    // det som stått före pronomenet: meningen före, satserna före i meningen och satsen fram till pronomenet
    let text = format!("{fore_meningen} {fore_satsen} {}", o[..pi.min(vi)].join(" "));
    // står samma pronomen redan där ("Han ställde … Rakel och Josef sist. Själv gick han") fortsätter berättelsen om
    // någon som nämndes tidigare, och namnen däremellan är objekt: inte säkert
    // – utom när den som pronomenet säkert var i meningen före är den ende av sitt kön som nämns ("Jesus gick … Han sa")
    let upprepat = format!(" {text} ").split(|c: char| !c.is_alphanumeric()).any(|w| w == p);
    // den ende mannen (kvinnan) som nämnts i hela scenen hittills ("Jesus började undervisa vid sjön … Och han lärde dem")
    let ensam = match p { "han" => scenens.0, "hon" => scenens.1, _ => None };
    let fortsatt = match p { "han" => fortsatt.0, "hon" => fortsatt.1, _ => None }.or(ensam);
    if upprepat && fortsatt.is_none() { return None; }
    let ow: Vec<&str> = text.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).collect();
    // ett namn som anförs ("genom profeten Jesaja", "skrivet hos Mose") är ingen som är med och handlar (Matt 8:17–18; 2026-12-17)
    let anford = |i: usize| i > 0 && matches!(ow[i - 1], "profeten" | "profeterna" | "genom" | "hos" | "psalmisten");
    let mut personer: Vec<Roll> = namn_i_sats(&ow, namn_nu).into_iter().filter(|x| !anford(x.0)).map(|x| genom_namn(x.2, namn_nu)).collect();
    personer.sort_by_key(|r| r.0); personer.dedup();
    if p == "de" {
        let mut grupper: Vec<Roll> = vec![];
        for (ri, r) in ROLLER.iter().enumerate() {
            if !matches!(r.slag, RollSlag::Grupp) || !crate::utseende::har_kropp(r.besk) { continue; }
            // gruppen räknas bara som subjekt, inte efter en preposition ("började han med Mose och alla profeterna")
            const PREP: &[&str] = &["med", "till", "för", "av", "om", "åt", "hos", "mot", "i", "på", "bland", "ur", "alla", "och"];
            if r.alias.iter().any(|a| { let aw: Vec<&str> = a.split_whitespace().collect(); !aw.is_empty() && ow.windows(aw.len()).enumerate().any(|(i, w)| w == aw.as_slice() && !(i > 0 && PREP.contains(&ow[i - 1]))) }) { grupper.push(Roll(ri as u16)); }
        }
        // ett folk som handlar ("och Israel blev slaget, och de flydde") kan också vara "de": då är det inte säkert
        // (2026-12-17; förut blev "de" filisteerna i 1 Sam 4:10)
        const RIKTIG_PREP: &[&str] = &["med", "till", "för", "av", "om", "åt", "hos", "mot", "i", "på", "bland", "ur", "hela"];
        for (ri, r) in ROLLER.iter().enumerate().filter(|(_, r)| FOLK.contains(&r.namn)) {
            if r.alias.iter().any(|a| ow.iter().enumerate().any(|(i, w)| w == a && !(i > 0 && RIKTIG_PREP.contains(&ow[i - 1])))) && !grupper.contains(&Roll(ri as u16)) { grupper.push(Roll(ri as u16)); }
        }
        return if grupper.len() == 1 && personer.len() <= 1 { Some(grupper[0]) } else { None };
    }
    let kvinna = p == "hon";
    // en plats är ingen person ("I Betel fann han honom")
    personer.retain(|r| { let l = r.info().namn.to_lowercase(); !crate::plats::PLATSER.iter().any(|x| x.ord.contains(&l.as_str())) });
    let k: Vec<Roll> = personer.into_iter().filter(|r| r.info().besk.starts_with("kvinna") == kvinna).collect();
    // andra som kan vara "han"/"hon" utan att vara ett namn: Gud ("han bad till HERREN. Och han svarade honom") och rollord
    // ("bli kvar hos mannen, och han gav") – står ett sådant ord där är det inte säkert vem som avses
    const HAN: &[&str] = &["herren", "herre", "gud", "mannen", "man", "kungen", "kung", "prästen", "profeten", "sonen", "son", "brodern", "bror", "tjänaren", "tjänare", "ängeln", "ängel", "herden", "fadern", "far", "farao", "hövitsmannen", "officeren", "budbäraren", "gubben", "ynglingen", "pojken", "barnet", "hjälten", "domaren", "fursten", "överstepräst", "översteprästen", "fången", "vakten", "den", "en"];
    const HON: &[&str] = &["kvinnan", "kvinna", "dotter", "dottern", "hustru", "hustrun", "mor", "modern", "syster", "systern", "tjänarinnan", "tjänstekvinnan", "flickan", "änkan", "drottningen", "jungfrun", "slavinnan", "svärmor", "svärdottern", "barnmorskan"];
    // ett namn som ingen roll har ("Eleasar" i 2 Sam 23:9–10) kan också vara den som avses
    let roll_ord: Vec<usize> = namn_i_sats(&ow, namn_nu).iter().flat_map(|x| x.0..x.1).collect();
    let okant_namn = ow.iter().enumerate().any(|(i, w)| crate::gen::egennamn::ar_namn(w) && !roll_ord.contains(&i));
    // ett rollord ur rollistan av samma kön ("återlösaren sa till Boas … Och han tog av sig sin sandal")
    let rollord = ROLLER.iter().any(|r| matches!(r.slag, RollSlag::Person) && r.namn != "Jesus" && !crate::gen::egennamn::ar_namn(&r.namn.split_whitespace().next().unwrap_or("").to_lowercase()) && r.besk.starts_with("kvinna") == kvinna && r.alias.iter().any(|a| { let aw: Vec<&str> = a.split_whitespace().collect(); !aw.is_empty() && ow.windows(aw.len()).any(|w| w == aw.as_slice()) }));
    // ett ord för en man i bestämd form ("återlösaren", "väktaren", "tjänaren") kan också vara "han"
    let agent = !kvinna && ow.iter().any(|w| w.ends_with("aren") && w.chars().count() > 5);
    let annan = okant_namn || rollord || agent || if kvinna { HON.iter().any(|w| ow.contains(w)) } else { HAN.iter().any(|w| ow.contains(w)) };
    if upprepat { let r = fortsatt?; return if k.iter().all(|x| *x == r) && !annan { Some(r) } else { None }; }
    if k.len() == 1 && !annan { Some(k[0]) } else if k.is_empty() && !annan { ensam } else { None }
}
/// ett namn med stor bokstav i berättarens mening (inte först) som varken är en roll, en plats eller Gud: en okänd person
pub fn okand_person(m: &str) -> bool {
    const INTE: &[&str] = &["herren", "herrens", "gud", "guds", "ande", "andens", "anden", "jag", "herre", "fader", "faderns", "son", "sonen", "människosonen"];
    m.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).skip(1).any(|w| {
        if !w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) { return false; }
        let l = w.to_lowercase();
        let bas = l.trim_end_matches('s');
        if INTE.contains(&l.as_str()) || w.chars().all(|c| c.is_uppercase()) { return false; }
        let roll = ROLLER.iter().any(|r| r.alias.iter().any(|a| a.split_whitespace().any(|x| x == l || x == bas)));
        let plats = crate::plats::PLATSER.iter().any(|p| p.ord.iter().any(|x| *x == l || *x == bas));
        !roll && !plats
    })
}
/// Vem handlingen riktas till – bara när texten säger det: "till NAMN" eller "fram till NAMN" (högst ett rollord emellan:
/// "till prästen Ahimelek") inom fem ord efter verbet.
/// grupperna i en sats ("filisteerna", "prästerna", "amalekiterna"): roller av slaget grupp med kropp, ur deras egna alias
pub fn grupper_i_sats(o: &[&str]) -> Vec<(usize, usize, Roll)> {
    static INDEX: std::sync::OnceLock<AliasIndex> = std::sync::OnceLock::new();
    alias_i_sats(INDEX.get_or_init(|| alias_index(|r| matches!(r.slag, RollSlag::Grupp) && crate::utseende::har_kropp(r.besk), eget_alias)), o, |_| true)
}
pub fn strikt_objekt(o: &[&str], vi: usize, namn_nu: &[(String, String)]) -> Option<Roll> {
    let namn = namn_i_sats(o, namn_nu);
    // målet kan också vara en grupp (2026-12-16, verben omgång 3: "David slog filisteerna", "stred mot amoreerna");
    // subjektet räknas bara ur namnen, så "filisteerna slog" gör inte filisteerna till mål
    // och folken ("till strid mot Israel"), som namn_i_sats inte räknar som personer
    let folk: Vec<(usize, usize, Roll)> = ROLLER.iter().enumerate().filter(|(_, r)| FOLK.contains(&r.namn)).flat_map(|(ri, r)| r.alias.iter().flat_map(move |a| o.iter().enumerate().filter(move |(_, w)| *w == a).map(move |(i, _)| (i, i + 1, Roll(ri as u16))))).collect();
    let mal: Vec<(usize, usize, Roll)> = namn.iter().copied().chain(grupper_i_sats(o)).chain(folk).collect();
    // rak ordföljd med subjektet före verbet ("David slog filistén", "han dödade Abner"): namnet direkt efter verbet
    // (efter en partikel som "ner", "ut", "ihjäl") är den som handlingen riktas mot. Efter "Då slog David" är David subjekt.
    // "sa NAMN" är alltid omvänd ordföljd ("När Ahab fick se Elia sa Ahab"): den man talar till står efter "till"
    let subjekt_fore = vi > 0 && !matches!(o[vi], "sa" | "säger" | "frågade") && (namn.iter().any(|x| x.1 == vi) || matches!(o[vi - 1], "han" | "hon" | "de" | "och"));
    // "… och slog ammoniterna": efter "och" fortsätter samma subjekt, och namnet efter verbet är målet (2026-12-17)
    if subjekt_fore {
        let mut j = vi + 1;
        while j < o.len() && matches!(o[j], "ner" | "ut" | "upp" | "ihjäl" | "bort" | "genast" | "också" | "åter") { j += 1; }
        if let Some((_, _, r)) = mal.iter().filter(|(i, _, _)| *i == j).max_by_key(|x| x.1 - x.0) {
            if std::env::var("SPAR_OBJEKT").is_ok() { eprintln!("OBJ {:?} <- {}", r, o[vi.saturating_sub(3)..(j + 1).min(o.len())].join(" ")); }
            return Some(*r);
        }
    }
    let slut = (vi + 6).min(o.len());
    for j in vi + 1..slut {
        // "till NAMN" (vem det riktas till) och "mot NAMN/GRUPP" ("drog ut till strid mot filisteerna")
        if !matches!(o[j], "till" | "mot") { continue; }
        // "sönerna till Josef" är släkt, ingen riktning
        if matches!(o[j - 1], "son" | "söner" | "sönerna" | "dotter" | "döttrar" | "döttrarna" | "bror" | "bröder" | "bröderna" | "far" | "fader" | "mor" | "hustru" | "syster" | "systrar" | "tjänare" | "tjänarna") { continue; }
        // en person med samma namn som en stad ("bakhåll mot Sikem") är staden efter "mot"
        let stad = |r: &Roll| crate::gen::karta::PLATS_NAMN.contains(&r.info().namn);
        let lista: Vec<(usize, usize, Roll)> = if o[j] == "mot" { mal.iter().copied().filter(|x| !stad(&x.2)).collect() } else { namn.clone() };
        for k in [j + 1, j + 2] { if let Some((_, _, r)) = lista.iter().filter(|(i, _, _)| *i == k).max_by_key(|x| x.1 - x.0) {
            if std::env::var("SPAR_OBJEKT").is_ok() { eprintln!("OBJ {:?} <- {}", r, o[vi.saturating_sub(3)..(k + 1).min(o.len())].join(" ")); }
            return Some(*r);
        } }
    }
    None
}
/// berättarens inledning till en replik säger att den ropas eller skriks ("ropade med hög röst:", "skrek:"): bara
/// de sista orden före repliken räknas, så att ett rop tidigare i versen inte gör nästa replik till ett rop
pub fn rop(inledning: &str) -> bool {
    let l = inledning.to_lowercase();
    let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let slut = &ord[ord.len().saturating_sub(8)..];
    slut.iter().any(|w| matches!(*w, "ropade" | "ropar" | "skrek" | "skriker" | "utropade" | "skriade" | "vrålade" | "ropa")) || l.contains("med hög röst")
}
/// satsen utan "från …"-delen (fram till nästa riktningsord)
fn utan_fran(sats: &str) -> String {
    let l = sats.to_lowercase();
    match l.find(" från ") { Some(i) => { let rest = &l[i + 6..]; let slut = [" till ", " in i ", " upp till ", " ner till "].iter().filter_map(|m| rest.find(m)).min().map(|j| i + 6 + j).unwrap_or(l.len()); format!("{}{}", &l[..i], &l[slut..]) } None => l }
}
/// utgångspunkten i en förflyttning ("från det berg som heter Olivberget" → berg): där förra scenen var
pub fn plats_fran(text: &str) -> Option<Plats> {
    for sats in text.split(|c| matches!(c, '.' | ':' | ';' | '!' | '?')) {
        let l = sats.to_lowercase();
        let Some(i) = l.find(" från ") else { continue };
        let rest = &l[i + 6..];
        let slut = [" till ", " in i ", ","].iter().filter_map(|m| rest.find(m)).min().unwrap_or(rest.len());
        if let Some(p) = plats_ur(&rest[..slut]) { return Some(p); }
    }
    None
}

/// Platsen ur texten: platstabellen (design/platser.rs) → motorns plats.
pub fn plats_ur(text: &str) -> Option<Plats> {
    crate::plats::plats_i(text).and_then(crate::plats::byggare)
}

/// Takter ur vilken text som helst: (kapitel, vers, delar) där del = ("ber"|"tal", talare, text)
pub fn takter_ur(rader: impl Iterator<Item = (u32, u32, Vec<(String, String, String)>)>) -> Vec<Takt> { takter_ur_med(rader, true) }

/// `facit = false` stänger av talardatan som facit, så att proben kan mäta hur bra subjektsupplösningen själv är.
pub fn takter_ur_med(rader: impl Iterator<Item = (u32, u32, Vec<(String, String, String)>)>, facit_pa: bool) -> Vec<Takt> { takter_ur_reserv(rader, facit_pa, Plats::Strand) }
/// regionen avgör hur platsen ser ut (design/region.rs): "floden" i 2 Mos 2 är Nilen
pub fn regional(bok: &str, mut takter: Vec<Takt>) -> Vec<Takt> {
    for t in takter.iter_mut().filter(|t| t.hand.is_none()) { let kap = t.kap; let kv = &mut t.plats_kvitto; for h in t.handlingar.iter_mut() { if let H::Plats(p) = h { if let Plats::Typ(i) = *p {
        let namn = crate::plats::PLATSER[i as usize].namn;
        if let Some(r) = crate::region::REGION.iter().find(|r| r.0 == bok && kap >= r.1 && kap <= r.2 && r.3 == namn) { *p = crate::plats::ur_namn(r.4); if let Some(k) = kv.as_mut() { k.1 = match k.0 { 'T' => "texten, regional variant", 'P' => "planen, regional variant", _ => "reserv, regional variant" }; } }
    } } } }
    takter
}
pub fn takter_ur_reserv(rader: impl Iterator<Item = (u32, u32, Vec<(String, String, String)>)>, facit_pa: bool, reserv: Plats) -> Vec<Takt> { takter_ur_plan("", rader, facit_pa, reserv, &Default::default()) }
#[path = "../design/serieplats.rs"]
pub mod serieplats;
/// som takter_ur_med, med bokens reservplats (design/bokplats.rs) när texten inte nämner någon plats
/// som takter_ur_reserv, med seriens plan per vers (plats och vilka som är i bild) där den finns
pub fn takter_ur_plan(bok: &str, rader: impl Iterator<Item = (u32, u32, Vec<(String, String, String)>)>, facit_pa: bool, reserv: Plats, plan: &std::collections::HashMap<(u32, u32), crate::manus::Plan>) -> Vec<Takt> {
    if !bok.is_empty() { BOK_NU.with(|b| *b.borrow_mut() = bok.to_string()); }
    let mut serie_forra = String::new();
    // en plats som texten själv flyttar till gäller tills texten flyttar igen (eller kapitlet byts); seriens plan fyller bara i där texten tiger
    let (mut text_plats, mut kap_forra) = (false, 0u32);
    // var den pågående scenens plats står (index i ut) och om texten själv gav den
    let (mut scen_idx, mut scen_fran_text) = (0usize, false);
    let mut ort_nu: Option<String> = None;
    let rader: Vec<_> = rader.collect();
    let berattat = |d: &[(String, String, String)]| d.iter().filter(|x| x.0 == "ber").map(|x| x.2.as_str()).collect::<Vec<_>>().join(" ");
    // texten före den första platsen ("Detta är begynnelsen …") spelas där berättelsen sedan börjar
    let forsta_plats = rader.iter().find_map(|(_, _, d)| plats_byte(&berattat(d)).or_else(|| plats_ur(&berattat(d))));
    let mut nu: Option<Plats> = None;
    let mut ut = vec![];
    // den som nyss träffades av ett slag eller kast ("träffade filistén i pannan. Och han föll"): "han föll" är den personen
    let mut traffad: Option<(Roll, u32, u32)> = None;
    // en träff mot någon som inte är en roll ("träffade filistén" när filistén inte känns igen som Goljat): "han föll" visas då inte
    let mut traffad_okand: Option<(u32, u32)> = None;
    let mut f = Fokus { fokus: Roll::Jesus, andra: Roll::Larjungar, grupp: Roll::Larjungar, forra: Roll::Jesus, hon: Roll::ur_namn("Kvinnan").unwrap_or(Roll::Folket) };
    // scenens huvudperson: Jesus när han nämns, annars textens första talare (de andra vänder sig till honom)
    let mut huvud = Roll::Jesus;
    // nämns Jesus aldrig (t.ex. 1 Mos), börjar fokus på textens egna talare, inte på Jesus och lärjungarna
    if !rader.iter().any(|(_, _, d)| d.iter().any(|x| x.1 == "Jesus" || x.2.contains("Jesus"))) {
        let mut talare: Vec<Roll> = vec![];
        for (_, _, d) in rader.iter() { for x in d.iter().filter(|x| x.0 == "tal") { if let Some(r) = Roll::ur_namn(&x.1) { if !matches!(r.info().slag, RollSlag::Rost) && !talare.contains(&r) { talare.push(r); } } } }
        // seriens plan: de som är i bild i avsnittets verser (i ordning) räknas med efter talarna
        for (k, v, _) in rader.iter() { for n in plan.get(&(*k, *v)).map(|p| p.figurer.clone()).unwrap_or_default() { if let Some(r) = Roll::ur_namn(&n) { if matches!(r.info().slag, RollSlag::Person) && !talare.contains(&r) { talare.push(r); } } } }
        // utan talare (1 Mos 1: bara berättelse) blir huvudpersonen en vanlig man – aldrig Jesus utanför hans egna texter
        let a = talare.first().copied().unwrap_or(Roll::Mannen); let b = *talare.get(1).unwrap_or(&a);
        // "de" är textens egna personer (Adam och Eva), inte en folkmassa som ingen nämnt
        f = Fokus { fokus: a, andra: b, grupp: b, forra: a, hon: b }; huvud = a;
    }
    let mut forsta = true;
    // de som tagits upp (H::Upptas) är inte längre huvudperson eller fokus
    let mut borta: Vec<Roll> = vec![];
    let mut lamnade: Vec<Roll> = vec![]; let bokens_huvud = huvud;
    // gruppernas ordning ("de"): går den nuvarande gruppen bort (änglarna i Apg 1) är "de" gruppen före
    let mut grupper: Vec<Roll> = vec![f.grupp];
    let alla_berattat: Vec<(u32, u32, String)> = rader.iter().map(|(k, v, d)| (*k, *v, d.iter().filter(|x| x.0 == "ber").map(|x| x.2.to_lowercase()).collect::<Vec<_>>().join(" "))).collect();
    let alla_talare: Vec<(u32, u32, Roll)> = rader.iter().flat_map(|(k, v, d)| d.iter().filter(|x| x.0 == "tal").map(move |x| (*k, *v, rost(&x.1)))).collect();
    // "han"/"hon"/"de": vilka som nämndes i meningen före (berättarens ord, original och gemener)
    let (mut forra_m, mut forra_ml) = (String::new(), String::new());
    // den som "han"/"hon" säkert var (namn eller säkert pronomen) i meningen före, och i meningen nu
    let (mut fort_han, mut fort_hon): (Option<Roll>, Option<Roll>) = (None, None);
    // alla personer (namn ur texten och de som talar) i scenen hittills; nollställs vid ny scen och nytt kapitel
    let mut i_scenen: Vec<Roll> = vec![];
    let mut scen_kap = 0u32;
    let mut gud_i_scenen = false;
    let (mut nu_han, mut nu_hon): (Option<Option<Roll>>, Option<Option<Roll>>) = (None, None);
    // ett tyst folk ("amoreerna") är "de" bara i versen där det nämns och versen efter; sedan gäller gruppen före
    // (2026-12-17: förut bröt amoreerna från 4 Mos 32 upp från Raamses i 4 Mos 33:3)
    let mut tyst_grupp: Option<(Roll, Roll, u8)> = None;
    for (kap, vers, delar) in rader.into_iter() {
        // bokförda undantag (design/syftar.rs): ord som i avsnittet syftar på en bestämd person läses som personens namn –
        // bara i regissörens analys; texten på skärmen (delar_visa) ändras aldrig
        let delar_visa = delar.clone();
        let (delar, syftar_anv) = syftar_i(bok, kap, vers, delar);
        if let Some((folk, fore, n)) = tyst_grupp { if f.grupp == folk { if n >= 1 { f.grupp = fore; tyst_grupp = None; } else { tyst_grupp = Some((folk, fore, n + 1)); } } else { tyst_grupp = None; } }
        let grupp_vid_start = f.grupp;
        let mut namn_nu: Vec<(String, String)> = plan.get(&(kap, vers)).map(|p| p.namn.clone()).unwrap_or_default();
        // bokförda personer (design/syftar.rs) som också är en egen roll under namnet i texten ("Saul" → Paulus): samma väg som planens namn
        for s in syftar::SYFTAR.iter().filter(|s| s.bok == bok && (kap, vers) >= s.fran && (kap, vers) <= s.till) { if let Some(r) = ROLLER.iter().find(|r| r.namn != s.roll && s.ord.contains(&r.namn.to_lowercase().as_str())) { namn_nu.insert(0, (r.namn.to_string(), s.roll.to_string())); } }
        let ny_scen = plats_byte(&berattat(&delar)).is_some();
        if ny_scen && !borta.contains(&huvud) {
            let narmast: Vec<(u32, u32, Roll)> = alla_talare.iter().filter(|(k, v, _)| (*k, *v) >= (kap, vers) && (*k, *v) < (kap, vers + 10)).copied().collect();
            // huvudpersonen behålls om texten nämner honom i de närmaste verserna (Jesus i evangelierna), vem det än är
            let namns = alla_berattat.iter().filter(|(k, v, _)| (*k, *v) >= (kap, vers) && (*k, *v) < (kap, vers + 10)).any(|(_, _, t)| { let ord: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).collect(); ord.contains(&huvud.info().namn.to_lowercase().as_str()) || huvud.info().alias.iter().any(|a| ord.contains(a)) });
            if !narmast.is_empty() && !narmast.iter().any(|x| x.2 == huvud) && !namns { borta.push(huvud); if huvud == bokens_huvud { lamnade.push(huvud); } }
        }
        if grupper.last() != Some(&f.grupp) { grupper.push(f.grupp); }
        if ny_scen && borta.contains(&f.grupp) || borta.contains(&f.grupp) && ny_scen { while grupper.len() > 1 && borta.contains(grupper.last().unwrap()) { grupper.pop(); } f.grupp = *grupper.last().unwrap(); }
        // huvudpersonen som texten lämnade en stund (Mark 6:14 Herodes) är det igen när han talar; förut var han borta resten av boken och
        // alla vände sig mot fel person (2026-12-22). Den som tagits upp till himlen kommer inte tillbaka.
        if let Some(i) = lamnade.iter().position(|r| delar.iter().any(|d| d.0 == "tal" && Roll::ur_namn(&d.1) == Some(*r))) { let r = lamnade.remove(i); borta.retain(|x| *x != r); huvud = r; f.satt(r); }
        if borta.contains(&huvud) {
            let nasta = alla_talare.iter().find(|(k, v, r)| (*k, *v) >= (kap, vers) && !borta.contains(r) && crate::utseende::har_kropp(r.info().besk) && !matches!(r.info().slag, RollSlag::Rost)).map(|x| x.2);
            if let Some(n) = nasta { huvud = n; if n.grupp() { f.fokus = n; } else { f.satt(n); } f.forra = n; }
        }
        let (kap, vers) = (&kap, &vers);
        let mut h = vec![];
        // de som texten låter resa till en plats i den här takten ("X drog till Y"): kommer gående in om scenen byts
        let mut resenarer: Vec<Roll> = vec![];
        if ny_scen || *kap != scen_kap { i_scenen.clear(); scen_kap = *kap; gud_i_scenen = false; }
        // de som talar i versen är där ("Petrus svarade" gör Petrus till en man i scenen)
        for d in delar.iter().filter(|d| d.0 == "tal") { if let Some(r) = Roll::ur_namn(&d.1) { if r.info().slag == RollSlag::Person && !i_scenen.contains(&r) { i_scenen.push(r); } } }
        // vem som gör vad: hur många verb fick sitt subjekt ur texten (namn vid verbet), hur många gissades, och hur många
        // gånger texten sa någon annan än regissörens gissning (Versregistrets kvitto)
        let (mut subjekt_t, mut subjekt_g, mut subjekt_rattat, mut subjekt_p, mut subjekt_d) = (0u16, 0u16, 0u16, 0u16, 0u16);
        let mut subjekt_byten: Vec<(Roll, Roll)> = vec![];
        // verb vars objekt (vem det riktas mot) texten säger med ett namn
        let mut objekt_t = 0u16;
        // frasregler som fick textens subjekt i stället för gissningen
        let mut regel_subjekt = 0u16;
        // verb som ärvde ett säkert subjekt från verbet före i samma sats
        let mut subjekt_arvt = 0u16;
        // verb där MACULA:s subjekt ersatte gissningen
        let mut subjekt_m = 0u16;
        // verb direkt efter "som" om någon som inte är en roll: visas inte
        let mut relativ_bort = 0u16;
        // "dödade" utan att offret nämns i satsen: ingen läggs ner
        let mut doda_utan_offer = 0u16;
        // hela taktens text och om platsen är inomhus: tabellen över vad som är normalt läser dem (sed)
        let takt_text: String = delar.iter().map(|d| d.2.as_str()).collect::<Vec<_>>().join(" ");
        let inne = matches!(plats_byte(&berattat(&delar)).or(nu), Some(Plats::Typ(t)) if crate::plats::PLATSER[t as usize].inne);
        for (di, d) in delar.iter().enumerate().filter(|d| d.1.0 == "ber") {
            // talardatan är facit: meningen som leder in en replik ("…och sa:") har repliken talare som subjekt
            let leder_in = delar.get(di + 1).filter(|n| n.0 == "tal").map(|n| rost(&n.1));
            let antal = d.2.split_inclusive(|c| matches!(c, '.' | ':' | '!' | '?')).count();
            for (mi, m) in d.2.split_inclusive(|c| matches!(c, '.' | ':' | '!' | '?')).enumerate() {
                let facit = if facit_pa && mi + 1 == antal && m.trim_end().ends_with(':') { leder_in } else { None };
                let ml = format!(" {} ", m.to_lowercase());
                // meningen före och om någon okänd person (stort namn som inte är en roll eller plats) står i den eller i denna
                let (fore_ml, okand) = (std::mem::replace(&mut forra_ml, ml.clone()), okand_person(m) || okand_person(&std::mem::replace(&mut forra_m, m.to_string())));
                let mut tidigare = String::new();
                // namnen i meningen läggs till scenens personer (efter att meningens pronomen räknats ut, se nedan)
                let meningens: Vec<Roll> = { let ow: Vec<&str> = ml.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).collect(); namn_i_sats(&ow, &namn_nu).into_iter().map(|x| genom_namn(x.2, &namn_nu)).collect() };
                let ensam = |kvinna: bool, lista: &Vec<Roll>| -> Option<Roll> { let k: Vec<&Roll> = lista.iter().filter(|r| r.info().besk.starts_with("kvinna") == kvinna).collect(); if k.len() == 1 { Some(*k[0]) } else { None } };
                // scenens personer före den här meningen (namn längre fram i meningen är ofta objekt: "… som Salomo hade gjort");
                // nämns Gud i scenen kan "han" vara Gud – då gäller inte regeln för män
                if [" herren ", " herrens ", " gud ", " guds ", " herre "].iter().any(|w| ml.contains(w)) { gud_i_scenen = true; }
                let scenens = (if gud_i_scenen { None } else { ensam(false, &i_scenen) }, ensam(true, &i_scenen));
                for r in &meningens { if !i_scenen.contains(r) { i_scenen.push(*r); } }
                // meningen före lämnar vem "han"/"hon" var; en mening utan säkert subjekt lämnar inget
                fort_han = nu_han.take().flatten(); fort_hon = nu_hon.take().flatten();
                // satser: vid komma och vid " där " ("firade ner bädden där den lame låg": den lame är subjekt i bisatsen)
                let satser: Vec<String> = ml.split(',').flat_map(|s| { let d: Vec<&str> = s.split(" där ").collect(); d.iter().enumerate().map(|(i, x)| if i > 0 { format!(" där {x}") } else { x.to_string() }).collect::<Vec<_>>() }).into_iter().flat_map(|x| dela_vid_nytt_subjekt(&x, &namn_nu)).collect();
                for sats in satser.iter().map(|s| s.as_str()) {
                    let sats = format!(" {} ", sats.trim());
                    let fore_satsen = tidigare.clone();
                    tidigare.push_str(&sats);
                    // en ny person som kommer in i berättelsen blir den i fokus
                    if sats.contains(" en man ") { f.satt(Roll::Mannen); }
                    // en att-sats ("att han skulle få följa med honom") handlar om föregående sats subjekt
                    let sub = if let Some(t) = facit { t } else if sats.trim_start().starts_with("att ") { f.forra } else { subjekt(&sats, &ml, &f).unwrap_or(f.forra) };
                    let sub = genom_namn(sub, &namn_nu);
                    for r in resenarer_i(&sats, &namn_nu) { let r = genom_namn(r, &namn_nu); if !resenarer.contains(&r) { resenarer.push(r); } }
                    // den som sist talade ensam är "han" i nästa mening (5:9 Legion svarar → 5:10 "han bad honom")
                    if facit.is_some() && sub.enskild() { f.satt(sub); }
                    f.forra = sub;
                    if sub.grupp() && !sats.contains(" de ") { f.satt(sub); }
                    { let ord: Vec<&str> = sats.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
                      if let Some(g) = grupp_som_subjekt_inne(&ord) { if std::env::var("UTAN_GRUPP_INNE").is_err() { f.grupp = genom_namn(g, &namn_nu); } } }
                    if sub.info().besk.starts_with("kvinna") { f.satt(sub); }
                    if sats.starts_with(" ") && sub.enskild() {
                        // den som namnges som subjekt hamnar i fokus
                        if sats.contains(" jesus ") && sub == Roll::Jesus { f.satt(Roll::Jesus); }
                        // den som nämns vid namn (eller som "mannen") blir den i fokus
                        if sub != huvud && !sats.contains(" han ") && !sats.contains(" hon ") { f.satt(sub); }
                    }
                    if std::env::var("REGI_SPAR").is_ok() { eprintln!("{kap}:{vers} sub={} fokus={} andra={} grupp={} huvud={} |{}", sub.info().namn, f.fokus.info().namn, f.andra.info().namn, f.grupp.info().namn, huvud.info().namn, sats.trim()); }
                    let fore = h.len();
                    // frasreglerna får också textens subjekt (2026-12-17, verben omgång 3): namnet eller gruppen vid satsens
                    // första verb ("Och filisteerna ställde upp sig") går före regissörens gissning, som i verbtabellen nedan
                    let sub_r = if facit.is_some() || std::env::var("UTAN_REGELSUBJEKT").is_ok() { sub } else {
                        let ord: Vec<&str> = sats.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
                        ord.iter().position(|w| crate::verb::sla_upp(w).is_some()).and_then(|i| strikt_subjekt(&ord, i, &namn_nu)).map(|r| genom_namn(r, &namn_nu)).unwrap_or(sub)
                    };
                    regler(&sats, sub_r, huvud, &mut h);
                    if sub_r != sub && h.len() > fore { regel_subjekt += 1; }
                    // "tas upp" bara till himlen (Apg 1:9, 2 Kung 2:11), inte "togs upp död" (Apg 20:9) eller "drog upp till Jerusalem"
                    { let himmel = ["himlen", "molnsky", "skyn", "himmelen", "stormvinden"].iter().any(|w| takt_text.to_lowercase().contains(w)); if !himmel { let mut i = 0; h.retain(|x| { i += 1; i <= fore || !matches!(x, H::Upptas(_)) }); } }
                    if let Some(sist) = borta.last().copied() { for x in h[fore..].iter_mut() { if let H::Upptas(r) = x { if !borta.contains(r) && sats.contains(" han ") { *r = sist; } } } }
                    if h[fore..].iter().any(|x| matches!(x, H::Upptas(r) if *r == huvud)) { borta.push(huvud); }
                    // verbtabellen: om ingen frasregel gav något, tar verben i satsen över
                    // Sammanhanget avgör: nekade satser ("ingen kunde binda honom") ger ingen handling, och ett verb
                    // vars subjekt är en sak ("vågorna slog in i båten", "vinden lade sig") är ingen människas handling.
                    // en sats som byter plats ("kom över … in i gadarenernas land") är en resa, inte att gå fram till någon
                    if h.len() == fore && !nekad(&sats) && plats_byte(&sats).is_none() {
                        // Jesus talar "till dem" = till gruppen; annars till den andre i samtalet
                        let obj = if sub == huvud { if sats.contains(" dem") { f.grupp } else { f.andra } } else { huvud };
                        let ord: Vec<&str> = sats.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
                        // ett säkert subjekt gäller också nästa verb i satsen så länge ingen ny möjlig handlande står emellan
                        // ("Juda drog ut … och slog … och förstörde"; 2026-12-17, "fortsätt med detta")
                        let mut arvt: Option<(Roll, usize)> = None;
                        for (i, w) in ord.iter().enumerate() {
                            // "(att Jakob) hade flytt": förfluten bakgrund, ingen handling i scenen nu (som "som hade" för platser)
                            let bakgrund = i > 0 && matches!(ord[i - 1], "hade" | "har");
                            // "och HERREN slog folket": Gud gör det, och Gud syns aldrig – ingen människa får hans handling (2026-12-17)
                            let bakgrund = bakgrund || (i > 0 && matches!(ord[i - 1], "herren" | "gud") && std::env::var("UTAN_GUDS_HANDLING").is_err());
                            // "(det jordstycke) som Jakob gav": en bisats med eget subjekt berättar om något annat, ingen handling i scenen nu
                            let bakgrund = bakgrund || (i >= 2 && ord[i - 2] == "som" && (crate::gen::egennamn::ar_namn(ord[i - 1]) || matches!(ord[i - 1], "han" | "hon" | "de" | "vi" | "jag" | "ni" | "du")));
                            if let Some(vb) = crate::verb::sla_upp(w).map(|v| uttryck(v, &ord, i)) { if !bakgrund && !sak_subjekt(&ord, i) {
                                // texten säger vem (namn vid verbet) går före regissörens gissning; likaså vem det riktas till
                                // meningen som leder in en replik har replikens talare som subjekt (talardatan); den går före namnet i texten –
                                // "David säger ju själv i Psaltaren:" (Luk 20:42) är Jesus som citerar, inte David som talar
                                let st = if facit.is_some() { None } else { strikt_subjekt(&ord, i, &namn_nu).map(|r| genom_namn(r, &namn_nu)) };
                                let so = strikt_objekt(&ord, i, &namn_nu).map(|r| genom_namn(r, &namn_nu));
                                let s2 = st.unwrap_or(sub);
                                let mut o2 = so.unwrap_or(obj);
                                if o2 == s2 { o2 = if sub != s2 { sub } else { obj }; }
                                // "han"/"hon"/"de" vid verbet: den enda som kan avses (meningen före och det som stått före i meningen)
                                let sp = if st.is_none() && facit.is_none() { pronomen_subjekt(&ord, i, &fore_ml, &fore_satsen, okand, &namn_nu, (fort_han, fort_hon), scenens).map(|r| genom_namn(r, &namn_nu)) } else { None };
                                // samma person under ett kortare namn ("Johannes" i versen före, "Johannes döparen" nu): regissörens roll gäller
                                let sp = sp.map(|r| { let (a, b) = (r.info().namn, sub.info().namn); if b.starts_with(&format!("{a} ")) || a.starts_with(&format!("{b} ")) { sub } else { r } });
                                let s2 = sp.unwrap_or(s2);
                                // "en fattig änka som lade dit": verbet direkt efter "som" görs av ordet före "som" – en roll, annars ingen
                                // i scenen ("alla dem som kom till honom", "de kananeer som bodde"): då visas verbet inte (2026-12-17)
                                let relativ = st.is_none() && sp.is_none() && facit.is_none() && i >= 2 && ord[i - 1] == "som" && std::env::var("UTAN_RELATIV").is_err();
                                let rel_roll = if relativ { roll_ur_ord(ord[i - 2]).map(|r| genom_namn(r, &namn_nu)) } else { None };
                                if relativ && rel_roll.is_none() { relativ_bort += 1; continue; }
                                let s2 = rel_roll.unwrap_or(s2);
                                let sa = if rel_roll.is_some() { rel_roll } else if st.is_none() && sp.is_none() && facit.is_none() && std::env::var("UTAN_ARV").is_err() { arvt.filter(|(_, j)| (j + 1..i).all(|k| !bryter_arv(ord[k]))).map(|x| x.0) } else { None };
                                let s2 = sa.unwrap_or(s2);
                                // "och han föll till jorden" direkt efter ett slag mot någon (samma vers eller versen före): den träffade faller (1 Sam 17:49; 2026-12-17)
                                let fall = vb.gor == crate::verb::Gor::Falla && st.is_none() && facit.is_none() && (ord.get(i.wrapping_sub(1)) == Some(&"han") || ord.get(i + 1) == Some(&"han")) && std::env::var("UTAN_FALL").is_err();
                                let fall_roll = if fall { traffad.filter(|x| x.0 != s2 && x.1 == *kap && (x.2 == *vers || x.2 + 1 == *vers)).map(|x| x.0) } else { None };
                                // ingen känd träffad men en okänd: hellre ingen som faller än fel person (1 Sam 17:49 i hela boken)
                                if fall && fall_roll.is_none() && traffad_okand.map(|x| x.0 == *kap && (x.1 == *vers || x.1 + 1 == *vers)).unwrap_or(false) { continue; }
                                let sa = if fall_roll.is_some() { fall_roll } else { sa };
                                let s2 = fall_roll.unwrap_or(s2);
                                // MACULA (NT) säger vem som gör verben i versen: där regissören annars bara gissar och gissningen inte är
                                // en av dem, gäller vittnet – en enda person i scenens namn eller i rollistan (2026-12-17)
                                // (2026-12-17, "fortsätt med NT"): också över pronomenregeln och arvet – MACULA är handgranskad, de är våra regler;
                                // ett namn vid verbet (T) och talardatan (D) går fortfarande före
                                let sm = if st.is_none() && facit.is_none() && rel_roll.is_none() && std::env::var("UTAN_MACULA").is_err() && (std::env::var("MACULA_BARA_G").is_err() || (sp.is_none() && sa.is_none())) { macula_roll(bok, *kap, *vers, s2, &namn_nu, sp.is_some() || sa.is_some()) } else { None };
                                // "flydde de": ett plural-pronomen är aldrig en ensam person ur vittnet (1 Sam 17:51 – det var filisteerna som flydde)
                                let sm = sm.filter(|_| !(ord.get(i.wrapping_sub(1)) == Some(&"de") || ord.get(i + 1) == Some(&"de")));
                                let s2 = sm.unwrap_or(s2);
                                let mut o2 = o2;
                                // nämner satsen precis en annan namngiven person ("ställde sig på filistén" = Goljat), är det den handlingen
                                // riktas mot – inte en gissning ur samtalet (1 Sam 17:51)
                                if so.is_none() && std::env::var("UTAN_SATSENS_NAMN").is_err() { let andra: Vec<Roll> = namn_i_sats(&ord, &namn_nu).into_iter().filter(|x| !(x.0.saturating_sub(2)..x.0).any(|k| ord[k] == "om")).map(|x| genom_namn(x.2, &namn_nu)).filter(|r| *r != s2).collect::<Vec<_>>().into_iter().fold(vec![], |mut v, r| { if !v.contains(&r) { v.push(r); } v }); if andra.len() == 1 { o2 = andra[0]; } }
                                // "och dödade honom" efter en träff: "honom" är den träffade (1 Sam 17:50–51), inte den andre i samtalet
                                if so.is_none() && ord.iter().skip(i + 1).take(3).any(|w| *w == "honom") && std::env::var("UTAN_FALL").is_err() { if let Some((r, k, v)) = traffad { if r != s2 && k == *kap && (v == *vers || v + 1 == *vers) { o2 = r; } } }
                                if o2 == s2 { o2 = if sub != s2 { sub } else { obj }; }
                                // vem "han"/"hon" är efter den här satsen: ett säkert subjekt, eller osäkert om ett pronomen stod obestämt
                                let pron = ord.get(i.wrapping_sub(1)).copied().filter(|w| matches!(*w, "han" | "hon")).or(ord.get(i + 1).copied().filter(|w| matches!(*w, "han" | "hon")));
                                if let Some(r) = st.or(sp).or(sa).or(if facit.is_some() { Some(sub) } else { None }) { if r.info().slag == RollSlag::Person { if r.info().besk.starts_with("kvinna") { nu_hon = Some(Some(r)); } else { nu_han = Some(Some(r)); } } }
                                else if pron == Some("han") { nu_han = Some(None); } else if pron == Some("hon") { nu_hon = Some(None); }
                                if so.is_some() { objekt_t += 1; }
                                // ett subjekt i en bisats ("som Mose sa till honom och stred") gäller inte verbet efter
                                let bisats = (i.saturating_sub(4)..i).any(|k| matches!(ord[k], "som" | "vad" | "vilket" | "vilka" | "innan" | "eftersom" | "tills" | "medan"));
                                arvt = if !bisats && (st.is_some() || sp.is_some() || sa.is_some() || facit.is_some()) { Some((s2, i)) } else { None };
                                if st.is_some() { subjekt_t += 1; } else if facit.is_some() { subjekt_d += 1; } else if sm.is_some() { subjekt_m += 1; subjekt_rattat += 1; subjekt_byten.push((sub, s2)); } else if sp.is_some() { subjekt_p += 1; } else if sa.is_some() { subjekt_arvt += 1; if std::env::var("SPAR_GISSNING").is_ok() { eprintln!("ARV {kap}:{vers}\t{:?}\t{}\t{}", s2, w, sats.trim()); } if sa != Some(sub) { subjekt_rattat += 1; subjekt_byten.push((sub, s2)); } } else {
                                    subjekt_g += 1;
                                    // stickprov på gissningarna: SPAR_GISSNING=1 skriver gissad roll, verbet och satsen
                                    if std::env::var("SPAR_GISSNING").is_ok() { eprintln!("GISS {kap}:{vers}\t{:?}\t{}\t{}", s2, w, sats.trim()); }
                                }
                                if (st.is_some() || sp.is_some()) && s2 != sub { subjekt_rattat += 1; subjekt_byten.push((sub, s2)); }
                                // att döda, slå eller gripa någon som texten inte nämner i satsen ("de dödade omkring fyratusen man" – en gissning som
                                // förut lade scenens huvudperson död, 1 Sam 4:2): bara den som dödar visas, ingen läggs ner (2026-12-17)
                                // ett pronomen ("slog hans huvud", "grep honom") pekar på någon i scenen: då gäller gissningen som förut
                                if (matches!(vb.gor, crate::verb::Gor::Sla | crate::verb::Gor::Kasta) || matches!(*w, "träffade" | "träffa")) && so.is_none() && ord.get(i + 1).map(|n| !matches!(*n, "honom" | "henne" | "dem")).unwrap_or(false) { traffad_okand = Some((*kap, *vers)); }
                                let namnd = so.is_some() || ord.iter().skip(i + 1).take(4).any(|w| matches!(*w, "honom" | "hans" | "henne" | "hennes" | "dem" | "deras")) || o2.info().alias.iter().any(|a| { let aw: Vec<&str> = a.split_whitespace().collect(); !aw.is_empty() && ord.windows(aw.len()).any(|w| w == aw.as_slice()) });
                                // "slog dem": målet är en grupp – den senaste gruppen i scenen om det inte är den som slår, annars ingen
                                // (förut lades en ensam kung ner för "dem", Jos 10:10; 2026-12-17)
                                let flera = so.is_none() && ord.iter().skip(i + 1).take(4).any(|w| matches!(*w, "dem" | "deras"));
                                let (o2, namnd) = if flera && !o2.grupp() && matches!(vb.gor, crate::verb::Gor::Doda | crate::verb::Gor::Sla | crate::verb::Gor::Gripa) { if f.grupp != s2 && f.grupp.grupp() { (f.grupp, true) } else { (o2, false) } } else { (o2, namnd) };
                                if matches!(vb.gor, crate::verb::Gor::Doda | crate::verb::Gor::Sla | crate::verb::Gor::Gripa) && !namnd && std::env::var("UTAN_DODA_VAKT").is_err() { h.push(H::Over(s2, Some(Klipp::Befalla))); doda_utan_offer += 1; }
                                // den träffade faller till marken – går inte fram till den som slog
                                else if fall_roll.is_some() { h.push(H::Over(s2, Some(Klipp::Ligga))); }
                                else {
                                    fran_verb(vb.gor, s2, o2, &mut h, &sats, &takt_text, inne);
                                    // "träffade" står som att mötas i verbtabellen, men följt av ett fall är det en träff
                                    if (matches!(vb.gor, crate::verb::Gor::Sla | crate::verb::Gor::Kasta) || matches!(*w, "träffade" | "träffa")) && o2 != s2 && o2.info().slag == RollSlag::Person && (so.is_some() || namnd) { traffad = Some((o2, *kap, *vers)); }
                                }
                            } }
                        }
                    }
                    // en röst utan kropp (Gud) går inte, och ingen går fram till en röst
                    let kropp = |r: &Roll| crate::utseende::har_kropp(r.info().besk) && !matches!(r.info().slag, RollSlag::Rost | RollSlag::Sak);
                    h.retain(|x| match x { H::GaTill(a, b, _, _) => kropp(a) && kropp(b), H::Kom(a) | H::Fly(a) | H::GaBort(a) => kropp(a), _ => true });
                    h.dedup_by(|a, b| format!("{a:?}") == format!("{b:?}"));
                    // en grupp som vänder sig till "honom" (folket, lärjungarna) talar med Jesus: han blir den i fokus
                    if sub.grupp() && sats.contains(" honom ") { f.satt(huvud); }
                    // gruppen uppdateras efter satsen ("sänt iväg folket" gör inte folket till "de" i samma sats)
                    // "de" blir folket först när folk kommer ur staden (Mark 5:14), inte när en stad bara nämns (Apg 1)
                    if sats.contains("i staden") && sats.contains("berättade") || sats.contains("de som skötte") { f.grupp = Roll::Folket; }
                    // en grupp som nämns (även som objekt: "för sina lärjungar förklarade han") blir "de" i nästa sats –
                    // utom den som skickas iväg ("när de hade sänt iväg folket, tog de honom med i båten")
                    {
                        let ow: Vec<&str> = sats.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
                        for (i, w) in ow.iter().enumerate() {
                            let g = match *w { "lärjungar" | "lärjungarna" | "apostlarna" | "de tolv" => Some(Roll::Larjungar), "folket" | "folkskaran" | "folkmassan" | "skaran" => Some(Roll::Folket), _ => None };
                            let iväg = ow[i.saturating_sub(3)..i].iter().any(|x| matches!(*x, "iväg" | "bort" | "lämnat" | "lämnade" | "skickat"));
                            if let (Some(g), false) = (g, iväg) { if sub != g { f.grupp = g; } }
                        }
                    }
                }
            }
        }
        // "som det står skrivet hos profeterna": de som citeras är inte där, så "de" i nästa vers är folket (Mark 1:5; 2026-12-22)
        if f.grupp.info().namn.starts_with("Profet") && delar.iter().any(|d| d.0 != "tal" && d.2.contains("skrivet")) { f.grupp = Roll::Folket; }
        // platsen: första takten får en plats; sedan byts den bara när berättelsen säger att någon går dit
        // ("gick in i synagogan", "kom till Betania") – inte när en plats bara nämns ("berättade det i staden")
        let mut plats_kv: Option<(char, &'static str)> = None;
        let mut byte = plats_byte(&berattat(&delar));
        // på sjön och texten säger att de går i land: stranden (planen kan stå kvar på sjön, Mark 6:34–44)
        if byte.is_none() && nu == Some(Plats::Sjo) && i_land(&berattat(&delar)) { byte = Some(crate::plats::ur_namn("sjöstrand")); }
        // "lyste i rummet" i ett fängelse är samma rum: ett allmänt rumsord byter inte från en plats inomhus till ett hus
        if let (Some(b), Some(n)) = (byte, nu) { let l = berattat(&delar).to_lowercase(); let inne = |p: Plats| matches!(p, Plats::Typ(i) if crate::plats::PLATSER.get(i as usize).map_or(false, |x| x.inne)); if b != n && inne(n) && inne(b) && !l.contains("huset") && !l.contains("hus ") && !l.contains("salen") { byte = None; } }
        if let (Some(fp), false) = (plats_fran(&berattat(&delar)), scen_fran_text) {
            if Some(fp) != nu && byte.is_some() { if let Some(t) = ut.get_mut(scen_idx) { let t: &mut Takt = t; if let Some(H::Plats(p)) = t.handlingar.iter_mut().find(|x| matches!(x, H::Plats(_))) { *p = fp; nu = Some(fp); t.plats_kvitto = Some(('T', "texten: varifrån de kom")); } } }
        }
        // seriens plan: platsens sort när den byts (en ny sort = en ny bild), och vilka som är i bild
        let p_plan = plan.get(&(*kap, *vers));
        let serie_p = p_plan.and_then(|p| serieplats::spelplats(&p.plats)).map(crate::plats::ur_namn);
        if *kap != kap_forra { kap_forra = *kap; text_plats = false; }
        // en ny händelse börjar: textens förra plats binder inte längre, planen får säga var den här är (Luk 1:26 är inte i templet)
        if text_plats && *vers > 1 && p_plan.map_or(false, |p| p.plats != "ang") && crate::gen::handelser::borjar(bok, *kap, *vers) { text_plats = false; serie_forra = String::new(); }
        if byte.is_some() { text_plats = true; }
        let serie_byte = match p_plan { // samma händelse som i versen före, och bara planen säger äng, öken eller stad: ingen har gått någonstans (2026-12-22, gen/handelser.rs);
            // serie_forra står kvar, så att platsen byts när nästa händelse börjar
            Some(_) if !forsta && byte.is_none() && crate::gen::handelser::samma(bok, *kap, *vers) && (berattat(&delar).trim().is_empty() || serie_p.map_or(false, |x| ["äng", "öken", "stad"].iter().any(|n| x == crate::plats::ur_namn(n)) && plats_ur(&berattat(&delar)) != Some(x))) => None,
            Some(p) if p.plats != serie_forra => { serie_forra = p.plats.clone(); if text_plats { None } else { serie_p } } _ => None };
        if forsta {
            forsta = false;
            let hela: String = delar.iter().map(|d| d.2.as_str()).collect();
            let ur = plats_ur(&hela);
            plats_kv = Some(if byte.is_some() { ('T', "texten: någon går dit") } else if serie_p.is_some() { ('P', "planens platssort") } else if ur.is_some() { ('T', "ett platsord i versen") } else if forsta_plats.is_some() { ('R', "avsnittets första plats") } else { ('R', "bokens plats") });
            let p = byte.or(serie_p).or(ur).or(forsta_plats).unwrap_or(reserv);
            h.insert(0, H::Plats(p)); nu = Some(p); scen_idx = ut.len(); scen_fran_text = byte.is_some();
            ort_nu = ort_byte(&berattat(&delar)).or_else(|| Some(String::new()));
        } else if let Some(p) = byte.or(serie_byte) {
            let ort = ort_byte(&berattat(&delar));
            let ny_ort = ort.is_some() && ort != ort_nu && ort_nu.is_some();
            if let Some(o) = ort { ort_nu = Some(o); }
            if Some(p) != nu || ny_ort { plats_kv = Some(if byte.is_some() { ('T', if Some(p) != nu { "texten: någon går dit" } else { "texten: ny ort, samma sort" }) } else { ('P', if Some(p) != nu { "planens platssort byts" } else { "planen: ny ort, samma sort" }) }); h.insert(0, H::Plats(p)); nu = Some(p); scen_idx = ut.len(); scen_fran_text = byte.is_some(); }
        }
        if matches!(plats_kv, Some(('T', _))) && h.iter().any(|x| matches!(x, H::Plats(_))) { for r in &resenarer { h.push(H::Anlander(*r)); } }
        let med = p_plan.map(|p| { let mut v: Vec<Roll> = vec![]; for n in &p.figurer { if let Some(r) = Roll::ur_namn(n) { if crate::utseende::har_kropp(r.info().besk) && matches!(r.info().slag, RollSlag::Person | RollSlag::Grupp) && !v.contains(&r) { v.push(r); } } } v });
        for x in h.iter_mut() { x.byt_roller(&|r| genom_namn(r, &namn_nu)); }
        // den som bara är en röst här (design/syftar.rs BARA_ROST) kan inte göra något: den MACULA låter handla gör det ("han föll till marken", Apg 9:4)
        if let Some(x) = syftar::BARA_ROST.iter().find(|x| x.0 == bok && (*kap, *vers) >= x.1 && (*kap, *vers) <= x.2) { let ror = Roll::ur_namn(x.3); if let Some(m) = macula_roll(bok, *kap, *vers, Roll::Folket, &namn_nu, false) { for a in h.iter_mut() { a.byt_roller(&|r| if Some(r) == ror { m } else { r }); } } }
        if f.grupp != grupp_vid_start && tyst_folk(f.grupp.info()) && std::env::var("UTAN_TYST_SLUT").is_err() { tyst_grupp = Some((f.grupp, grupp_vid_start, 0)); }
        ut.push(Takt { kap: *kap, vers: *vers, hand: None, syftar_anv: syftar_anv.clone(), delar: delar_visa.iter().map(|d| Del { tal: d.0 == "tal", vem: d.1.clone(), text: d.2.clone() }).collect(), handlingar: h, med, skyltar: p_plan.map(|p| p.skyltar.clone()).unwrap_or_default(), saker: p_plan.map(|p| p.saker.clone()).unwrap_or_default(), namn: namn_nu.clone(), kvall: p_plan.map(|p| match p.tid.as_str() { "natt" | "kvall" => 1.0, "morgon" => 0.3, _ => 0.0 }), plats_kvitto: plats_kv, subjekt: (subjekt_t, subjekt_g, subjekt_rattat), subjekt_pd: (subjekt_p, subjekt_d), objekt_t, regel_subjekt, doda_utan_offer, subjekt_arvt, subjekt_m, relativ_bort, subjekt_byten, tid_kvitto: if p_plan.map(|p| !p.tid.is_empty()).unwrap_or(false) { 'P' } else { 'R' } });
    }
    tid_ur_texten(&mut ut);
    nya_handelser(bok, &mut ut);
    en_angel(&mut ut);
    ankomster(&mut ut);
    crate::dop::i_regin(bok, &mut ut);
    ensam_scen(bok, &mut ut);
    mal_som_kommit(&mut ut);
    crate::hand::i_regin(bok, &mut ut);
    ut
}

/// är talaren bara en röst här (design/syftar.rs BARA_ROST)?
/// Scener där bara vissa är med (design/syftar.rs ENSAMMA): en enda scen från början till slut, och det som fanns före fortsätter efteråt.
fn ensam_scen(bok: &str, ut: &mut Vec<Takt>) {
    for x in syftar::ENSAMMA.iter().filter(|x| x.0 == bok) {
        let Some(a) = ut.iter().position(|t| (t.kap, t.vers) == x.1) else { continue }; let mut sista = None;
        for t in ut.iter_mut().skip(a + 1).take_while(|t| (t.kap, t.vers) <= x.2) { while let Some(i) = t.handlingar.iter().position(|h| matches!(h, H::Plats(_))) { if let H::Plats(p) = t.handlingar.remove(i) { sista = Some(p); } } }
        if let (Some(p), Some(e)) = (sista, ut.iter().position(|t| (t.kap, t.vers) > x.2)) { if !matches!(ut[e].handlingar.first(), Some(H::Plats(_))) { ut[e].handlingar.insert(0, H::Plats(p)); ut[e].plats_kvitto = Some(('F', "efter scenen där några är ensamma")); } }
    }
}
/// boken som scenerna byggs i just nu (reglerna för rösten, folket och utseendet beror på den); ger den förra
pub fn satt_bok(bok: &str) -> String { BOK_NU.with(|b| std::mem::replace(&mut *b.borrow_mut(), bok.to_string())) }
pub fn bara_rost(vem: &str, kap: u32, vers: u32) -> bool { BOK_NU.with(|b| { let b = b.borrow(); syftar::BARA_ROST.iter().any(|x| x.0 == b.as_str() && (kap, vers) >= x.1 && (kap, vers) <= x.2 && x.3 == vem) }) }
/// En ny händelse (gen/handelser.rs) med helt andra namngivna personer än scenen hittills är en ny scen, också när platsen är av samma
/// sort (Apg 9:1: Saul på väg till Damaskus, inte Filippus stad; 2026-12-22).
fn nya_handelser(bok: &str, takter: &mut [Takt]) {
    // övergrepp och samliv visas aldrig: i de verserna gör ingen något, de står bara där före och efter (2026-12-23, inte evangelierna)
    if !evangelium(bok) { const TYST: &[&str] = &["låg med", "låg hos", "lade sig med", "lade sig hos", "ligga med", "ligga hos", "lägg dig med", "gick in till henne", "gå in till henne", "kände sin hustru", "kränkte", "våldförde"];
        for t in takter.iter_mut().filter(|t| t.hand.is_none()) { let l = t.delar.iter().map(|d| d.text.to_lowercase()).collect::<Vec<_>>().join(" "); if TYST.iter().any(|x| l.contains(x)) { t.handlingar.retain(|h| matches!(h, H::Plats(_) | H::Paus(_))); } } }
    let personer = |t: &Takt| -> Vec<Roll> { let l: String = t.delar.iter().filter(|d| !d.tal).map(|d| d.text.to_lowercase()).collect::<Vec<_>>().join(" "); let o: Vec<&str> = l.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).collect();
        let mut v: Vec<Roll> = namn_i_sats(&o, &t.namn).into_iter().map(|x| genom_namn(x.2, &t.namn)).collect(); v.extend(t.delar.iter().filter(|d| d.tal).filter_map(|d| Roll::ur_namn(&d.vem)).filter(|r| !r.grupp())); v };
    let mut plats: Option<Plats> = None; let mut sedda: Vec<Roll> = vec![]; let utom_ev = !evangelium(bok); let mut borjan = 0usize;
    // texten går vidare (2026-12-23, inte evangelierna): ny händelse, nytt kapitel eller någon ger sig av, och minst två av dem som varit med
    // nämns inte längre – då är det en ny scen utan dem (1 Mos 28:10: Jakob är ensam, Isak och Rebecka är kvar hemma)
    const GAR: &[&str] = &["gav sig", "gick ut från", "begav sig", "drog ut", "drog bort", "drog upp", "drog ner", "drog vidare", "reste till", "flydde", "lämnade", "vände tillbaka", "en tid därefter", "efter dessa händelser", "någon tid"];
    for j in 0..takter.len() {
        if let Some(H::Plats(p)) = takter[j].handlingar.first() { plats = Some(*p); sedda.clear(); borjan = j; }
        else if utom_ev && takter[j].hand.is_none() && j >= borjan + 3 && plats.is_some() && (takter[j].kap != takter[j - 1].kap || crate::gen::handelser::borjar(bok, takter[j].kap, takter[j].vers) || { let l = takter[j].delar.iter().filter(|d| !d.tal).map(|d| d.text.to_lowercase()).collect::<Vec<_>>().join(" "); GAR.iter().any(|g| l.contains(g)) }) && {
            let nya: Vec<Roll> = takter[j..].iter().enumerate().take_while(|(i, t)| *i < 9 && (*i == 0 || !matches!(t.handlingar.first(), Some(H::Plats(_))))).flat_map(|(_, t)| personer(t)).collect();
            let mut borta: Vec<Roll> = vec![]; for r in &sedda { if !nya.contains(r) && !borta.contains(r) { borta.push(*r); } } !nya.is_empty() && borta.len() >= 2 } {
            takter[j].handlingar.insert(0, H::Plats(plats.unwrap())); if takter[j].plats_kvitto.is_none() { takter[j].plats_kvitto = Some(('D', "texten går vidare med andra personer")); } sedda.clear(); borjan = j;
        }
        else if !sedda.is_empty() && crate::gen::handelser::borjar(bok, takter[j].kap, takter[j].vers) {
            // de som är med i händelsens första verser
            let kap = takter[j].kap; let nya: Vec<Roll> = takter[j..].iter().take_while(|t| t.kap == kap).take(4).flat_map(|t| personer(t)).collect();
            if let (Some(p), true) = (plats, !nya.is_empty() && !nya.iter().any(|r| sedda.contains(r))) { takter[j].handlingar.insert(0, H::Plats(p)); if takter[j].plats_kvitto.is_none() { takter[j].plats_kvitto = Some(('D', "ny händelse med andra personer")); } sedda.clear(); }
        }
        let v = personer(&takter[j]); sedda.extend(v);
    }
}
/// Den som kommer längre fram i scenen (H::Anlander) kan ingen gå till eller vända sig mot än: då menar texten den som redan handlar
/// ("de gick ut till honom", Mark 1:5: Johannes, inte Jesus som kommer i 1:9; 2026-12-22).
fn mal_som_kommit(takter: &mut [Takt]) {
    let mut a = 0;
    while a < takter.len() {
        let e = (a + 1..takter.len()).find(|&j| matches!(takter[j].handlingar.first(), Some(H::Plats(_)))).unwrap_or(takter.len());
        let kommer: Vec<(usize, Roll)> = (a..e).flat_map(|j| takter[j].handlingar.iter().filter_map(move |h| match h { H::Anlander(r) => Some((j, *r)), _ => None })).collect();
        for (j2, r) in kommer { let mut nu: Option<Roll> = takter[..a].iter().rev().take(3).flat_map(|t| t.namn.iter().rev()).filter_map(|n| Roll::ur_namn(&n.1)).find(|x| !x.grupp() && *x != r);
            for t in &mut takter[a..j2] { if let Some(x) = t.namn.iter().filter_map(|n| Roll::ur_namn(&n.1)).find(|x| !x.grupp() && *x != r) { nu = Some(x); }
                t.handlingar.retain_mut(|h| match h { H::GaTill(s, m, ..) | H::Vand(s, m) if *m == r => match nu { Some(x) if x != *s => { *m = x; true } _ => false }, _ => true }); } }
        a = e;
    }
}
/// "ängeln" är Gabriel (eller Mikael) när texten namnger honom i scenen: en figur, inte två (Luk 1; 2026-12-22)
fn en_angel(takter: &mut [Takt]) {
    let (Some(ang), Some(gab)) = (Roll::ur_namn("Ängeln"), Roll::ur_namn("Gabriel")) else { return };
    let mut a = 0;
    while a < takter.len() {
        let e = (a + 1..takter.len()).find(|&j| matches!(takter[j].handlingar.first(), Some(H::Plats(_)))).unwrap_or(takter.len());
        if takter[a..e].iter().any(|t| t.delar.iter().any(|d| d.text.contains("Gabriel"))) { for t in &mut takter[a..e] {
            for h in t.handlingar.iter_mut() { h.byt_roller(&|r| if r == ang { gab } else { r }); }
            for d in t.delar.iter_mut() { if d.tal && d.vem == "Ängeln" { d.vem = "Gabriel".into(); } }
            if let Some(m) = &mut t.med { for r in m.iter_mut() { if *r == ang { *r = gab; } } let mut s: Vec<Roll> = vec![]; for r in m.iter() { if !s.contains(r) { s.push(*r); } } *m = s; }
            for n in t.namn.iter_mut() { if n.1 == "Ängeln" { n.1 = "Gabriel".into(); } }
        } }
        a = e;
    }
}
/// Den som kommer mitt i en scen står inte där från början (2026-12-22, Mark 1:9: Jesus stod i folket vid Jordan fyra verser innan han
/// kom): nämns personen första gången i scenen med ett verb för att komma, är hen osynlig till dess (bygg_scen) och går då in i bild.
/// Änglar syns från versen där de först nämns eller talar.
fn ankomster(takter: &mut [Takt]) {
    const RESA: &[&str] = &["kom", "gick", "trädde", "steg", "drog", "begav", "återvände", "vände", "red", "sprang", "reste"];
    let namnd = |t: &Takt, r: Roll| t.namn.iter().any(|(_, n)| Roll::ur_namn(n) == Some(r)) || t.delar.iter().any(|d| if d.tal { Roll::ur_namn(&d.vem) == Some(r) } else { let l = d.text.to_lowercase(); l.split(|c: char| !c.is_alphanumeric()).any(|w| r.info().alias.contains(&w)) });
    let mut start = 0;
    for j in 0..takter.len() {
        if matches!(takter[j].handlingar.first(), Some(H::Plats(_))) { start = j; }
        if j == start { continue; }
        let mut nya: Vec<H> = vec![];
        let t = &takter[j];
        for d in t.delar.iter().filter(|d| !d.tal) { for sats in d.text.split(|c| matches!(c, ',' | '.' | ':' | ';' | '!' | '?')) {
            let l = sats.to_lowercase(); if l.contains(" hade ") { continue; }
            let o: Vec<&str> = l.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).collect();
            let Some(vi) = o.iter().position(|w| RESA.contains(w)) else { continue };
            // "då kom Johannes lärjungar": lärjungarna kommer, inte Johannes (Matt 9:14)
            if o.iter().skip(vi + 1).take(3).any(|w| matches!(*w, "lärjungar" | "tjänare" | "män" | "söner" | "son" | "mor" | "bröder" | "folk" | "budbärare" | "hustru")) { continue; }
            if let Some(r) = strikt_subjekt(&o, vi, &t.namn).map(|r| genom_namn(r, &t.namn)) { if !r.grupp() && crate::utseende::har_kropp(r.info().besk) && !(start..j).any(|i| namnd(&takter[i], r)) { if !nya.iter().chain(&t.handlingar).any(|h| matches!(h, H::Anlander(x) if *x == r)) { nya.push(H::Anlander(r)); } } }
        } }
        for r in [Roll::ur_namn("Ängeln"), Roll::ur_namn("Änglarna")].into_iter().flatten() { if namnd(t, r) && !(start..j).any(|i| namnd(&takter[i], r)) && !nya.iter().chain(&t.handlingar).any(|h| matches!(h, H::Anlander(x) | H::Visa(x) if *x == r)) { nya.push(H::Visa(r)); } }
        for h in nya.into_iter().rev() { takter[j].handlingar.insert(0, h); }
    }
}

/// Tiden på dygnet ur berättarens ord (2026-12-16, Tid och rörelse; Versregistret steg 4: texten före planen):
/// "på kvällen", "när det blev kväll", "om natten" → kväll/natt; "tidigt på morgonen", "i gryningen" → morgon; "mitt på
/// dagen" → dag. Gäller versen och resten av scenen tills texten säger en annan tid eller scenen byts. Repliker räknas
/// inte ("i natt ska ni …" är inte nu).
pub fn tid_i(berattat: &str) -> Option<f32> {
    // sats för sats, hela ord ("under nattens timmar" är inte "under natten"); en bisats om något som hänt förut eller
    // brukar hända ("han som kom till honom om natten", "om natten syntes det alltid") säger inget om tiden nu
    let mut sist = None;
    for sats in berattat.to_lowercase().split(|c| matches!(c, ',' | '.' | ';' | ':' | '!' | '?')) {
        let l = format!(" {} ", sats.split_whitespace().collect::<Vec<_>>().join(" "));
        let fore_ord = |w: &str| l.find(&format!("{w} ")).map(|i| l[..i].contains(" som ") || l.contains(" hade ") || l.contains(" alltid ") || l.contains(" varje ")).unwrap_or(true);
        if let Some(k) = tid_i_sats(&l, &fore_ord) { sist = Some(k); }
    }
    sist
}
fn tid_i_sats(l: &str, bisats: &dyn Fn(&str) -> bool) -> Option<f32> {
    const KVALL: &[&str] = &[" på kvällen", " när det blev kväll", " när det hade blivit kväll", " när det blivit kväll", " när kvällen kom", " när solen gick ner", " när solen hade gått ner", " om kvällen", " vid kvällen", " samma kväll", " när det var kväll"];
    const NATT: &[&str] = &[" om natten", " samma natt", " under natten", " på natten", " vid midnatt", " mitt i natten", " den natten", " hela natten", " när det blev natt", " i nattväkten", " på natten"];
    const MORGON: &[&str] = &[" tidigt på morgonen", " på morgonen", " i gryningen", " när det blev morgon", " när det ljusnade", " vid soluppgången", " när solen gick upp", " tidigt nästa morgon", " följande morgon", " nästa morgon", " om morgonen"];
    const DAG: &[&str] = &[" mitt på dagen", " vid middagstid", " den sjätte timmen", " mitt på ljusa dagen"];
    let har = |lista: &[&str]| lista.iter().any(|w| l.contains(&format!("{w} ")) && !bisats(w));
    if har(MORGON) { return Some(0.3); }
    if har(NATT) || har(KVALL) { return Some(1.0); }
    if har(DAG) { return Some(0.0); }
    None
}
fn tid_ur_texten(takter: &mut [Takt]) {
    let mut nu: Option<f32> = None;
    for t in takter.iter_mut() {
        if matches!(t.handlingar.first(), Some(H::Plats(_))) { nu = None; }
        let ber: String = t.delar.iter().filter(|d| !d.tal).map(|d| d.text.as_str()).collect::<Vec<_>>().join(" ");
        if let Some(k) = tid_i(&ber) { nu = Some(k); t.kvall = Some(k); t.tid_kvitto = 'T'; }
        else if let Some(k) = nu { t.kvall = Some(k); t.tid_kvitto = 'A'; }
    }
}

// ---------------- rollbesättning ----------------
fn ut(hud: &'static str, har: &'static str, frisyr: Frisyr, skagg: bool, tunika: &'static str, mantel: Option<&'static str>, balte: &'static str) -> Utseende {
    Utseende { hud, har, frisyr, skagg, tunika, mantel, balte, trasor: false, alder: 0.0, huvud: crate::rigg::Huvud::Bar, kvinna: false, docka: Default::default(), storlek: 1.0 }
}
/// `bat = usize::MAX` på platser utan båt. `ovriga`: alla andra roller i scenen (Petrus, fariséerna, kvinnan …).
pub struct Rollista { pub jesus: usize, pub larj: Vec<usize>, pub mannen: Option<usize>, pub herdar: Vec<usize>, pub folket: Vec<usize>, pub svin: Vec<usize>, pub bat: usize, pub smabatar: Vec<usize>, pub ovriga: Vec<(Roll, Vec<usize>)> }
impl Rollista { pub fn har_bat(&self) -> bool { self.bat != usize::MAX } }
impl Rollista {
    pub fn alla(&self, r: Roll) -> Vec<usize> {
        match r { Roll::Jesus => vec![self.jesus], Roll::Larjungar => self.larj.clone(), Roll::Mannen => self.mannen.into_iter().collect(), Roll::Herdar => self.herdar.clone(), Roll::Folket => self.folket.clone(), Roll::Svin => self.svin.clone(), _ => self.ovriga.iter().find(|o| o.0 == r).map(|o| o.1.clone()).unwrap_or_default() }
    }
}

/// Ett folk ur texten som aldrig talar (gen/rollista.rs: "ammoniterna", "amalekiterna")
pub fn tyst_folk(r: &RollInfo) -> bool { matches!(r.slag, RollSlag::Grupp) && r.repliker == 0 }
/// Alla roller i scenen som börjar vid takt `k` (till nästa platsbyte): de som talar och de som handlar.
pub fn scenens_roller(takter: &[Takt], k: usize) -> Vec<Roll> {
    if let Some(m) = takter.get(k).and_then(|t| t.hand).and_then(|s| crate::hand::med(s).ok()) { return m.iter().map(|x| x.0).collect(); }
    let mut ut = namnda_roller(takter, k);
    representera(takter, k, &mut ut);
    // dopen är bestämda för hand: de som är med i dem är med i scenen
    for t in takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).map(|x| x.1) { for h in &t.handlingar { if let H::Dop(a, b, _) = h { for r in [a, b] { if !ut.contains(r) { ut.push(*r); } } } } }
    let (kap, vers) = takter.get(k).map(|t| (t.kap, t.vers)).unwrap_or((0, 0));
    BOK_NU.with(|b| { let b = b.borrow(); ut.retain(|r| !syftar::BARA_ROST.iter().any(|x| x.0 == b.as_str() && (kap, vers) >= x.1 && (kap, vers) <= x.2 && x.3 == r.info().namn)); });
    BOK_NU.with(|b| { let b = b.borrow(); if let Some(x) = syftar::ENSAMMA.iter().find(|x| x.0 == b.as_str() && (kap, vers) >= x.1 && (kap, vers) <= x.2) { ut.retain(|r| x.3.contains(&r.info().namn)); } });
    // samma folk med två stavningar (Filisteerna, Filistéerna): en grupp
    let namn: Vec<String> = ut.iter().map(|r| r.info().namn.replace('é', "e")).collect();
    let mut i = 0; ut.retain(|_| { i += 1; !namn[..i - 1].contains(&namn[i - 1]) });
    ut
}
/// början på scenen före den som börjar vid takt `k`
fn scenen_fore(takter: &[Takt], k: usize) -> Option<usize> { (0..k).rev().find(|&j| j == 0 || matches!(takter[j].handlingar.first(), Some(H::Plats(_)))) }
/// Alla som texten menar ska synas, också de den inte namnger just här (2026-12-22: "Allt måste ju vara representerat … om Jesus är med
/// i bild, då ska han vara med"). En representation, inget nytt i texten:
/// 1. "han/honom/hon/henne" innan scenen har nämnt någon = den som handlade sist i scenen före ("de gick ut till honom", Mark 1:5);
/// 2. den som predikar, undervisar eller döper, eller talar utan att någon annan är i bild, har folket omkring sig.
/// Bara berättande böcker och lagen: i psalmer, profetior och brev finns ingen scen att fylla.
/// de fyra evangelierna: generella ändringar gäller inte dem ("ändra inte på något av evangelierna", 2026-12-23)
pub fn evangelium(bok: &str) -> bool { matches!(bok, "MAT" | "MRK" | "LUK" | "JHN") }
fn representera(takter: &[Takt], k: usize, ut: &mut Vec<Roll>) {
    if std::env::var("UTAN_REPR").is_ok() { return; }
    let bok = BOK_NU.with(|b| b.borrow().clone());
    if !(crate::gen::textsaker::BERATTANDE.contains(&bok.as_str()) || matches!(bok.as_str(), "LEV" | "DEU")) { return; }
    let scen: Vec<&Takt> = takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).map(|x| x.1).collect();
    let ber: String = scen.iter().flat_map(|t| t.delar.iter()).filter(|d| !d.tal).map(|d| d.text.to_lowercase()).collect::<Vec<_>>().join(" ");
    let ord: Vec<&str> = ber.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let kropp = |r: Roll| r.info().slag == RollSlag::Person && crate::utseende::har_kropp(r.info().besk);
    let kvinna = |r: Roll| r.info().besk.starts_with("kvinna") || r.info().besk.starts_with("drottning");
    // de som MACULA låter handla i berättelsen, också när texten bara säger "han" (datan vet vem): med i scenen. Står namnet i texten
    // har namnda_roller redan avgjort det (en bisats, "talade om …") och då gäller det
    let handlar = datans_handlande(takter, k, &bok);
    // GT-personer i NT och profeter som citeras är inte där ("som det står skrivet hos profeterna", Mark 1:2; hans ord 2026-12-22) –
    // utom när de handlar i berättelsen (Mose och Elia på berget, profeterna i Antiokia)
    // släktleden (Matt 1, Luk 3) räknar upp dem och visar dem led för led (hans beslut 2026-12-15): de är kvar
    let slaktled = ord.iter().filter(|w| matches!(**w, "födde" | "son")).count() >= 4 && (ord.iter().filter(|w| **w == "födde").count() >= 4 || ber.matches("son till").count() >= 4 || ber.matches(", son").count() >= 4 || ber.matches("s son").count() >= 4);
    if crate::gen::gt_i_nt::NT.contains(&bok.as_str()) && !slaktled {
        let citat = ["skrivet", "skrift", "skriften", "talat", "sagts", "uppfyllas", "uppfylldes"].iter().any(|w| ord.contains(w));
        // berättaren säger att han är där ("två män talade med honom, och det var Mose och Elia", Luk 9:30): namnet står utan "genom", "hos",
        // "att" … framför och är ingen genitiv eller lag
        let pa_plats = |r: &Roll| r.info().alias.iter().any(|a| ord.iter().enumerate().any(|(i, w)| w == a && !ord[i.saturating_sub(3)..i].iter().any(|x| matches!(*x, "genom" | "hos" | "enligt" | "om" | "att" | "som" | "från" | "av" | "till" | "profeten" | "i" | "när" | "vad")) && !ord.get(i + 1).map(|x| matches!(*x, "lag" | "bok" | "son" | "stol" | "säger")).unwrap_or(false)));
        ut.retain(|r| handlar.contains(r) || pa_plats(r) || !(crate::gen::gt_i_nt::GT_I_NT.contains(&r.info().namn) || citat && r.info().namn.starts_with("Profet")));
    }
    // samma person under två namn i boken (Ananias säger "Saul" till Paulus, Apg 9:17): en figur
    if crate::gen::gt_i_nt::NT.contains(&bok.as_str()) { if let Some(i) = ut.iter().position(|r| r.info().namn == "Saul") { if let Some(p) = Roll::ur_namn("Paulus") { if ut.contains(&p) { ut.remove(i); } else { ut[i] = p; } } } }
    // den som bara nämns i genitiv ("sin svärfar Jetros får", "Abrahams Gud") är inte där (2026-12-22, 2 Mos 3:1) – om hen inte handlar, talar
    // eller någon går till hen. Namn som själva slutar på s (Moses, Johannes) går inte att skilja och rörs inte.
    { let gor = |r: &Roll| handlar.contains(r) || scen.iter().any(|t| t.delar.iter().any(|d| d.tal && Roll::ur_namn(&d.vem) == Some(*r)) || t.handlingar.iter().any(|h| match h { H::GaTill(a, b, ..) | H::Vand(a, b) => a == r || b == r, H::Over(a, _) | H::Sova(a, _) | H::Min(a, _) | H::Kom(a) | H::Fly(a) | H::Visa(a) | H::Anlander(a) | H::GaBort(a) => a == r, _ => false }));
      ut.retain(|r| { if r.grupp() || !kropp(*r) || slaktled { return true; } let namn: Vec<&str> = r.info().alias.iter().copied().filter(|a| !a.contains(' ') && !a.ends_with('s')).collect(); if namn.is_empty() { return true; }
          let sjalv = ord.iter().any(|w| r.info().alias.contains(w) && !namn.iter().any(|n| w.strip_suffix('s') == Some(*n))); let genitiv = ord.iter().any(|w| namn.iter().any(|n| w.strip_suffix('s') == Some(*n)));
          sjalv || !genitiv || gor(r) }); }
    for r in &handlar { if !ut.contains(r) && !r.info().alias.iter().any(|a| ord.contains(a) || ord.iter().any(|w| w.strip_suffix('s') == Some(*a))) { ut.push(*r); } }
    // ingen alls i bild: de som seriens plan har där (Mark 1:1 visar Jesus)
    if !ut.iter().any(|r| kropp(*r) || r.grupp()) { for r in scen.iter().flat_map(|t| t.med.iter().flatten()) { if kropp(*r) && *r != Roll::Mannen && !crate::gen::gt_i_nt::GT_I_NT.contains(&r.info().namn) && !ut.contains(r) { ut.push(*r); } } }
    for (pron, kv) in [(&["han", "honom", "hans"][..], false), (&["hon", "henne", "hennes"][..], true)] {
        let Some(p) = ord.iter().position(|w| pron.contains(w)) else { continue };
        // nämns någon av samma kön före pronomenet är det den personen
        if ut.iter().any(|r| kropp(*r) && kvinna(*r) == kv && r.info().alias.iter().any(|a| { let aw: Vec<&str> = a.split_whitespace().collect(); !aw.is_empty() && ord[..p].windows(aw.len()).any(|w| w == aw.as_slice()) })) { continue; }
        // "HERREN sa … hans": Gud är den som menas, och han syns aldrig
        if ord[..p].iter().any(|w| matches!(*w, "herren" | "gud" | "herrens" | "guds")) { continue; }
        let mut j = k;
        for _ in 0..3 {
            let Some(f) = scenen_fore(takter, j) else { break };
            let namnda = namnda_roller(takter, f);
            let sist = takter[f..j].iter().rev().flat_map(|t| t.handlingar.iter().rev()).find_map(|h| match h { H::GaTill(a, ..) | H::Vand(a, _) | H::Over(a, _) | H::Kom(a) | H::Fly(a) | H::Anlander(a) | H::Sova(a, _) | H::Min(a, _) if kropp(*a) && *a != Roll::Mannen && kvinna(*a) == kv && namnda.contains(a) => Some(*a), _ => None });
            // två vittnen: den som handlade sist, och seriens plan som har honom i scenen (utan planen blev en död kung kvar, 2 Krön 26:10)
            if let Some(r) = sist { if !ut.contains(&r) && (ut.is_empty() || scen.iter().any(|t| t.med.iter().flatten().any(|m| *m == r))) { ut.push(r); } break; }
            j = f;
        }
    }
    // bara de som texten, datan eller planen har där: den som regin bara har gissat ur ett verb kommer inte med (2026-12-23)
    let gammal = std::env::var("UTAN_STRANG").is_ok();
    if !evangelium(&bok) && !gammal {
        let stod = |r: &Roll| handlar.contains(r) || r.info().alias.iter().any(|a| { let aw: Vec<&str> = a.split_whitespace().collect(); !aw.is_empty() && ord.windows(aw.len()).any(|w| w == aw.as_slice()) }) || scen.iter().any(|t| t.delar.iter().any(|d| d.tal && (d.vem == r.info().namn || rost(&d.vem) == *r || d.vem.contains(r.info().namn))) || t.med.iter().flatten().any(|m| m == r) || t.namn.iter().any(|n| n.1 == r.info().namn));
        // folkmassan: ordet ska stå i berättelsen, eller folket talar
        const FOLK: &[&str] = &["folket", "folkskaran", "folkskaror", "folkmassan", "folkmassa", "folkskara", "skaran", "skaror", "menigheten", "församlingen", "folk", "invånarna", "männen", "israeliterna", "skarorna", "krigsfolket", "hären"];
        // ingen folkmassa innan det finns människor, och ingen på stranden när floden täcker jorden (1 Mos 1–2, 7–8)
        let tomt = bok == "GEN" && scen.first().map_or(false, |t| matches!(t.kap, 1 | 2 | 7 | 8));
        let folk = ord.iter().any(|w| FOLK.contains(w)) || scen.iter().any(|t| t.delar.iter().any(|d| d.tal && Roll::ur_namn(&d.vem) == Some(Roll::Folket)));
        let kvar: Vec<Roll> = ut.iter().copied().filter(|r| *r != Roll::Folket || folk && !tomt).filter(|r| !matches!(r.info().slag, RollSlag::Person | RollSlag::Grupp) || stod(r)).collect();
        if tomt || kvar.iter().any(|r| kropp(*r) || r.grupp()) { *ut = kvar; }
    }
    let grupp = ut.iter().any(|r| r.grupp());
    let enskilda = ut.iter().filter(|r| kropp(**r)).count();
    const TILL_FOLKET: &[&str] = &["predikade", "predika", "undervisade", "undervisa", "lärde", "förkunnade", "döpte", "döptes", "döpas"];
    let infor_folk = ord.iter().any(|w| TILL_FOLKET.contains(w));
    // den som talar till Gud, eller Gud som talar till en ensam (Mose på berget), har inga åhörare
    let med_gud = ord.iter().any(|w| matches!(*w, "herren" | "gud" | "bad" | "bön" | "tänkte")) || scen.iter().any(|t| t.delar.iter().any(|d| d.tal && Roll::ur_namn(&d.vem).map(|r| !crate::utseende::har_kropp(r.info().besk)).unwrap_or(true)));
    let ensam_talare = enskilda == 1 && !med_gud && scen.iter().any(|t| t.delar.iter().any(|d| d.tal));
    // utanför evangelierna kommer folket bara när texten har dem där (ordet står där, eller någon undervisar): inte som åhörare åt den som är ensam
    if !grupp && enskilda >= 1 && ((infor_folk && enskilda <= 3) || ensam_talare && (evangelium(&bok) || gammal)) { ut.push(Roll::Folket); }
}
/// de i scenen som inte nämns och som datan inte heller säger handlar: gissade, en representation (de får en liten ring ovanför sig)
pub fn gissade_roller(takter: &[Takt], k: usize) -> Vec<Roll> {
    if let Some(m) = takter.get(k).and_then(|t| t.hand).and_then(|s| crate::hand::med(s).ok()) { return m.iter().filter(|x| x.1).map(|x| x.0).collect(); }
    let namnda = namnda_roller(takter, k); let bok = BOK_NU.with(|b| b.borrow().clone());
    let handlar = datans_handlande(takter, k, &bok);
    scenens_roller(takter, k).into_iter().filter(|r| !namnda.contains(r) && !handlar.contains(r)).collect()
}
/// Markus 4–5-byggarna (Strand, Sjo, Gerasa) ställer alltid ut Jesus; han syns bara när han är med i scenen
fn visa_huvudpersonen(v: &mut Varld, r: &Rollista, roller: &[Roll]) { v.aktorer[r.jesus].synlig = roller.contains(&Roll::Jesus); }
/// De som datan låter handla i scenen: MACULA säger att "han"/"hon" i berättarens ord är personen, och ett vittne till har hen där –
/// seriens plan i scenen, eller berättelsen i scenen före. Står namnet i en replik i versen är det den man talar om (Elia vid korset).
fn datans_handlande(takter: &[Takt], k: usize, bok: &str) -> Vec<Roll> {
    let scen: Vec<&Takt> = takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).map(|x| x.1).collect();
    let fore = scenen_fore(takter, k).map(|f| namnda_roller(takter, f)).unwrap_or_default();
    let mut ut: Vec<Roll> = vec![];
    for t in &scen {
        let ord_i = |tal: bool| -> Vec<String> { t.delar.iter().filter(|d| d.tal == tal).flat_map(|d| d.text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect::<Vec<_>>()).collect() };
        let (ber, tal) = (ord_i(false), ord_i(true));
        for r in macula_roller(bok, t.kap, t.vers, &t.namn) {
            let namnd = |o: &[String]| r.info().alias.iter().any(|a| o.iter().any(|w| w == a || w.strip_suffix('s') == Some(*a)));
            let ensam = r == Roll::Jesus || crate::gen::gt_i_nt::GT_I_NT.contains(&r.info().namn); // "de" är aldrig bara han
            let pron = ber.iter().any(|w| matches!(w.as_str(), "han" | "hon") || !ensam && w == "de");
            // Jesus och de gamla (Mose i Stefanus tal, Apg 7) bara om de var med i scenen före eller nämns här
            if ensam && !namnd(&ber) && !fore.contains(&r) { continue; }
            if (namnd(&ber) || (pron && !namnd(&tal))) && !ut.contains(&r) && (scen.iter().any(|x| x.med.iter().flatten().any(|m| *m == r)) || fore.contains(&r)) { ut.push(r); }
        }
    }
    ut
}
/// rollerna som MACULA låter handla i versen (berättarens tredje person)
fn macula_roller(bok: &str, kap: u32, vers: u32, namn_nu: &[(String, String)]) -> Vec<Roll> {
    crate::gen::macula_subjekt::subjekt_i(bok, kap as u16, vers as u16).iter().filter_map(|n| n.split('|').find_map(|x| {
        // ett namn som flera roller bär säger inte vem (Johannes / Johannes döparen)
        if ROLLER.iter().any(|o| o.slag == RollSlag::Person && !bara_hand(o) && o.namn.len() > x.len() && o.namn.starts_with(x) && o.namn.as_bytes()[x.len()] == b' ') { return None; }
        // samma person under ett annat namn i boken (MACULA:s Saul i Apostlagärningarna är Paulus)
        let bytt = crate::namnbyten::i_bok(bok).find(|n| n.roll != x && n.namn.iter().any(|y| y.starts_with(x))).map(|n| n.roll).unwrap_or(x);
        Roll::ur_namn(bytt).map(|r| genom_namn(r, namn_nu))
    })).filter(|r| r.info().slag == RollSlag::Person && crate::utseende::har_kropp(r.info().besk)).collect()
}
/// rollerna som texten nämner vid namn eller rollord, som talar eller som handlar (grunden, utan representationen ovan)
fn namnda_roller(takter: &[Takt], k: usize) -> Vec<Roll> {
    let mut ut: Vec<Roll> = vec![];
    let scen: Vec<&Takt> = takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).map(|x| x.1).collect();
    let med_plan = scen.iter().any(|t| t.med.is_some());
    for (j, t) in takter.iter().enumerate().skip(k) {
        if j > k && matches!(t.handlingar.first(), Some(H::Plats(_))) { break; }
        for d in t.delar.iter().filter(|d| d.tal) { ut.push(rost(&d.vem)); if let Some((_, resten)) = d.vem.split_once(" och ") { for del in resten.split(" och ") { if let Some(r) = Roll::ur_namn(del.trim()) { ut.push(r); } } } }
        // de som berättelsen nämner vid namn eller rollord ("den lame", "Petrus") är med i scenen
        for d in t.delar.iter().filter(|d| !d.tal) {
            // den som bara nämns i en bisats ("nära det jordstycke som Jakob gav åt sin son Josef") är inte med i scenen
            // (Joh 4:5–7: förut stod Josef vid brunnen i stället för kvinnan; 2026-12-17). Delen efter "som" stryks, satsdel för satsdel.
            let l: String = d.text.to_lowercase().split(|c| matches!(c, ',' | '.' | ';' | ':' | '!' | '?')).map(|del| { let o: Vec<&str> = del.split_whitespace().collect(); match bisats_med_subjekt(&o) { Some(i) if std::env::var("UTAN_BISATS_UT").is_err() => o[..i].join(" "), _ => del.to_string() } }).collect::<Vec<_>>().join(" . ");
            let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
            // ett folk som aldrig talar ("amoreerna, hetiterna, perisseerna …") kommer in i bild bara när det handlar eller
            // när någon går mot det, inte för att det räknas upp (2026-12-17)
            static INDEX: std::sync::OnceLock<AliasIndex> = std::sync::OnceLock::new();
            let index = INDEX.get_or_init(|| alias_index(|r| !ROLLER[..6].iter().any(|x| std::ptr::eq(x, r)) && matches!(r.slag, RollSlag::Person | RollSlag::Grupp) && !tyst_folk(r), |r, a| !matches!(a, "herren" | "herre" | "jesu") && eget_alias(r, a)));
            // den man talar om ("han talade till dem om Johannes döparen", Matt 17:13) är inte med i scenen (2026-12-17)
            let med_om = std::env::var("UTAN_OM_NAMN").is_err();
            let mut forra: Option<Roll> = None;
            for (_, _, _, r) in alias_traffar(index, &ord, |i| !(med_om && (i.saturating_sub(2)..i).any(|k| ord[k] == "om"))) {
                if forra != Some(r) { forra = Some(r); ut.push(genom_namn(r, &t.namn)); }
            }
        }
        for h in &t.handlingar { match h {
            H::Over(r, _) | H::Sova(r, _) | H::Min(r, _) | H::Kom(r) | H::Fly(r) | H::Kla(r) | H::Bryt(r) | H::Visa(r) | H::GaBort(r) | H::KlivI(r) | H::KlivUr(r) | H::Upptas(r) | H::Anlander(r) => ut.push(*r),
            // den man går till eller vänder sig mot kommer inte in i scenen bara för det (lärjungarna är inte med vid dopet)
            H::GaTill(a, b, _, _) => { ut.push(*a); if tyst_folk(b.info()) { ut.push(*b); } }
            H::Vand(a, _) => ut.push(*a),
            H::Hjord => ut.push(Roll::Svin), H::Ande => ut.push(Roll::Mannen),
            _ => {}
        } }
    }
    // texten bestämmer vilka som är i bild; seriens plan lägger bara till grupper som texten inte räknar upp
    // (en person som bara nämns – "Jesu mor", Jesus i Petrus tal – kommer inte in i bild för att serien ritade honom)
    if med_plan {
        let kropp = |r: &Roll| crate::utseende::har_kropp(r.info().besk) && matches!(r.info().slag, RollSlag::Person | RollSlag::Grupp);
        ut.retain(kropp);
        for t in &scen { for r in t.med.iter().flatten() { if r.grupp() && !ut.contains(r) { ut.push(*r); } } }
        // ingen alls i texten och ingen i planen (1 Mos 1): ingen i bild
        if scen.iter().all(|t| t.med.as_ref().map(|m| m.is_empty()).unwrap_or(false)) && scen.iter().all(|t| !t.delar.iter().any(|d| d.tal && kropp(&rost(&d.vem)))) { ut.clear(); }
    }
    let mut sett = vec![]; ut.retain(|r| if sett.contains(r) { false } else { sett.push(*r); true });
    // två roller med samma alias är samma person (Bartolomeus = Natanael): den vars namn står i texten behålls
    let scen_ord: Vec<String> = scen.iter().flat_map(|t| t.delar.iter().flat_map(|d| d.text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect::<Vec<_>>())).collect();
    let talare_i_scen: Vec<Roll> = scen.iter().flat_map(|t| t.delar.iter().filter(|d| d.tal).map(|d| rost(&d.vem))).collect();
    let dubbel: Vec<Roll> = ut.iter().copied().filter(|a| a.enskild() && !talare_i_scen.contains(a) && ut.iter().any(|b| b != a && b.enskild() && !a.info().alias.is_empty() && a.info().alias == b.info().alias && !scen_ord.contains(&a.info().namn.to_lowercase()) && scen_ord.contains(&b.info().namn.to_lowercase()))).collect();
    ut.retain(|r| !dubbel.contains(r));
    // räknar texten själv upp lärjungarna vid namn (Apg 1:13) är de gruppen; ingen namnlös lärjungaskara därtill
    if ut.iter().filter(|r| kand_person(r.info().namn)).count() >= 4 && !talare_i_scen.contains(&Roll::Larjungar) { ut.retain(|r| *r != Roll::Larjungar); }
    // ett allmänt rollord ("kvinnan", "mannen") är ingen ny person när scenen redan har en namngiven av samma slag:
    // "Kvinnan som du gav mig" (1 Mos 3:12) är Eva
    let namngiven = |kv: bool, x: &Roll| x.enskild() && x.info().besk.starts_with(if kv { "kvinna" } else { "man" }) && !matches!(x.info().namn, "Kvinnan" | "Mannen");
    let allmanna: Vec<Roll> = ut.iter().copied().filter(|r| (r.info().namn == "Kvinnan" && ut.iter().any(|x| namngiven(true, x)))).collect(); // "Mannen" är en egen person i Markus (den besatte, 1:23) och slås inte ihop
    // den som talar tas aldrig bort, inte ens som "allmänt rollord" (Kvinnan i Ordspråksboken talar själv)
    ut.retain(|r| !allmanna.contains(r) || talare_i_scen.contains(r));
    ut
}

/// Bygger platsen och ställer ut rollerna. `roller` = alla som är med i scenen (talare och de som handlar);
/// de som Strand/Gerasa inte redan har ställs ut generiskt med utseende ur rollistan.
/// Seglar scenen som börjar vid takt `k` ut på sjön (en Färd innan nästa platsbyte)?
pub fn scenen_seglar(takter: &[Takt], k: usize) -> bool {
    // läst för hand: Jesus sitter i båten från början när han kliver i den i scenens första vers (Mark 4:1), annars kliver han i när det står
    if takter[k].hand.is_some() { return takter[k].handlingar.iter().any(|h| matches!(h, H::KlivI(r) if *r == Roll::Jesus)); }
    takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).any(|(_, t)| t.handlingar.iter().any(|h| matches!(h, H::Fard(_))))
}
/// Som bygg_plats, med vetskap om scenen ska ut på sjön.
pub fn bygg_scen(v: &mut Varld, takter: &[Takt], k: usize, plats: Plats) -> Rollista {
    if let Some(t) = takter.get(k) { SCEN_VERS.with(|s| s.set((t.kap, t.vers))); }
    let roller = scenens_roller(takter, k);
    if std::env::var("REGI_SPAR").is_ok() { eprintln!("scen {}:{} roller: {}", takter[k].kap, takter[k].vers, roller.iter().map(|r| r.info().namn).collect::<Vec<_>>().join(", ")); }
    // gruppernas storlek ur texten ("två män i vita kläder", "de elva"): sätts innan rollerna ställs ut
    let scen_text: String = takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).flat_map(|(_, t)| t.delar.iter().filter(|d| !d.tal).map(|d| d.text.to_lowercase())).collect::<Vec<_>>().join(" ");
    GRUPPSTORLEK.with(|g| *g.borrow_mut() = roller.iter().filter(|r| r.grupp()).filter_map(|r| antal_i_text(&scen_text, *r).map(|n| (*r, n))).collect());
    let hand = takter.get(k).and_then(|t| t.hand); HAND.with(|h| h.set(hand.is_some()));
    if let Some(m) = hand.and_then(|s| crate::hand::med(s).ok()) { GRUPPSTORLEK.with(|g| { let mut g = g.borrow_mut(); for (r, _, n) in m { if let Some(n) = n { g.retain(|x| x.0 != r); g.push((r, n)); } } }); }
    let mut r = bygg_plats(v, plats, &roller, scenen_seglar(takter, k));
    // Jesus går på vattnet i scenen: han är inte i båten från början
    for (j, t) in takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))) { let _ = j; for h in &t.handlingar { if let H::PaVattnet(x) = h { for a in r.alla(*x) { v.aktorer[a].ombord = None; v.aktorer[a].synlig = false; } } } }
    // de som har en plats i scenens första vers står där från början
    v.hand = hand.is_some();
    if hand.is_some() { bygg_skepp(v, &r, &takter[k].handlingar); }
    if hand.is_some() { for h in &takter[k].handlingar { if let H::Stall(x, px, pz) = h { stall_vid(v, &r.alla(*x), *px, *pz); } if let H::Marke(x, m) = h { for a in r.alla(*x) { v.aktorer[a].marke |= m; } } if let H::Barn(x) = h { for a in r.alla(*x) { v.aktorer[a].ut.docka = crate::docka::barn(); } } } }
    let r = { let _ = &mut r; r };
    // den som kommer längre fram i scenen syns inte än (ankomster)
    let mut handlat: Vec<Roll> = vec![];
    for (j, t) in takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))) { for h in &t.handlingar { match h {
        H::Anlander(x) | H::Visa(x) | H::Firas(x) | H::Simmar(x) if j > k && !handlat.contains(x) => { for &a in &r.alla(*x) { v.aktorer[a].synlig = false; } handlat.push(*x); }
        H::GaTill(x, ..) | H::Over(x, _) | H::Kom(x) | H::Fly(x) => handlat.push(*x), _ => {} } } }
    crate::dop::stall_ut(v, takter, k, &|x| r.alla(x));
    // gissade: en ring över personen; över en grupp bara över den första
    for g in gissade_roller(takter, k) { if let Some(&a) = r.alla(g).first() { v.aktorer[a].gissad = true; } }
    GRUPPSTORLEK.with(|g| g.borrow_mut().clear());
    if let Some(kv) = takter.get(k).and_then(|t| t.kvall) { v.kvall = kv; }
    // kläder som texten beskriver går före rollens vanliga ("två män i vita kläder", "en ung man klädd i en vit lång klädnad")
    let scen: Vec<&Takt> = takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).map(|x| x.1).collect();
    for roll in &roller {
        if let Some(farg) = klader_i_text(&scen, *roll) { for a in v.aktorer.iter_mut().filter(|a| a.namn == roll.info().namn) { a.ut.tunika = farg; a.ut.mantel = None; } }
    }
    r
}
/// Apg 13, 20–21, 27–28: står det "skepp" i scenens första vers är båten ett handelsskepp. Ute på havet står alla ombord från början (ställ = läget på
/// däcket, annars mitt på); vid stranden ligger det en bit ut och bara de som kliver i är ombord.
fn bygg_skepp(v: &mut Varld, r: &Rollista, h: &[H]) {
    let Some(n) = h.iter().find_map(|x| if let H::Skepp(n) = x { Some(*n) } else { None }) else { return }; if !r.har_bat() { return; }
    v.gor_skepp(r.bat, n);
    if v.plats == Plats::Strand { v.batar[r.bat].pos = if n == 3 { v3(1.0, 0.0, -19.0) } else { v3(3.0, 0.0, -12.0) }; return; }
    let y = v.bat_plats(r.bat, 0).y; let mut nr = 0;
    for a in 0..v.aktorer.len() { if !v.aktorer[a].synlig || v.aktorer[a].slag != Slag::Person { continue; } let l = v.bat_plats(r.bat, nr); nr += 1; v.aktorer[a].ombord = Some((r.bat, l)); }
    for x in h { if let H::Stall(q, x, z) = x { for (n, a) in r.alla(*q).into_iter().enumerate() { let p = grupp_punkt(*x, *z, n); v.aktorer[a].ombord = Some((r.bat, v3(p.x, y, p.z.clamp(-1.5, 1.5)))); } } }
}
// boken som regissören senast läste (takter_ur_plan) – för utseendet per avsnitt (design/syftar.rs UTSEENDE)
// versen där scenen som byggs börjar (bygg_scen) – för utseendet per avsnitt
thread_local! { static SCEN_VERS: std::cell::Cell<(u32, u32)> = const { std::cell::Cell::new((0, 0)) }; }
thread_local! { static BOK_NU: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) }; }
/// beskrivningen för en roll i scenen som börjar vid (kap, vers): ett bokfört undantag, annars rollistans
pub fn besk_i(namn: &str, besk: &'static str, kap: u32, vers: u32) -> &'static str {
    BOK_NU.with(|b| { let b = b.borrow(); syftar::UTSEENDE.iter().find(|u| u.roll == namn && u.bok == b.as_str() && (kap, vers) >= u.fran && (kap, vers) <= u.till).map(|u| u.besk).unwrap_or(besk) })
}
/// bygger scenen en som är läst för hand? Då ställs bara de ut som står i den
thread_local! { static HAND: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
fn stall_vid(v: &mut Varld, alla: &[usize], x: f32, z: f32) { for (n, &a) in alla.iter().enumerate() { if v.aktorer[a].ombord.is_none() { let p = grupp_punkt(x, z, n); v.flytta(a, p); v.aktorer[a].hem = Some(p); } } }
/// n:te i gruppen kring (x, z): två rader
pub fn grupp_punkt(x: f32, z: f32, n: usize) -> crate::v3::V3 { let s = if n % 2 == 0 { 1.0 } else { -1.0 } * ((n + 1) / 2) as f32; v3(x + s * 0.95, 0.0, z - (n % 2) as f32 * 0.55 - (n / 4) as f32 * 0.4) }
thread_local! { static GRUPPSTORLEK: std::cell::RefCell<Vec<(Roll, usize)>> = const { std::cell::RefCell::new(Vec::new()) }; }
/// Hur många en grupp är enligt texten: ett räkneord direkt före gruppens ord ("två män", "tolv apostlar", "de elva").
/// Högst tolv ställs ut (större skaror är en folkmassa); None = gruppens vanliga storlek.
fn antal_i_text(text: &str, r: Roll) -> Option<usize> {
    const TAL: &[(&str, usize)] = &[("två", 2), ("tre", 3), ("fyra", 4), ("fem", 5), ("sex", 6), ("sju", 7), ("åtta", 8), ("nio", 9), ("tio", 10), ("elva", 11), ("tolv", 12)];
    let namn = r.info().namn.to_lowercase();
    let stam = ["arna", "erna", "orna", "na", "en", "et"].iter().find_map(|s| namn.strip_suffix(s).map(String::from)).unwrap_or(namn.clone()).replace("änn", "än");
    let ord: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    for (i, w) in ord.iter().enumerate() {
        let Some((_, n)) = TAL.iter().find(|(t, _)| t == w) else { continue };
        let nasta = ord.get(i + 1).copied().unwrap_or("");
        let grupp_ord = nasta.starts_with(&stam) || r.info().alias.iter().any(|a| nasta == *a || a.starts_with(nasta) && nasta.len() > 3);
        // "de elva"/"de tolv" utan substantiv = apostlarna
        let apostlar = r == Roll::Larjungar && i > 0 && ord[i - 1] == "de" && (nasta.is_empty() || !nasta.chars().all(|c| c.is_alphabetic()) || matches!(nasta, "och" | "när" | "som"));
        if grupp_ord || apostlar { return Some((*n).min(12)); }
    }
    None
}
/// Kläder som berättelsen ger en roll i scenen: en mening som nämner rollen (namn, alias eller rollordet utan
/// bestämd form: "männen" → "män") och en färg på kläderna. Färgerna ur en liten tabell; None = rollens vanliga.
fn klader_i_text(scen: &[&Takt], r: Roll) -> Option<&'static str> {
    const FARG: &[(&str, &str)] = &[("vit", "#f2f0ea"), ("vita", "#f2f0ea"), ("vitt", "#f2f0ea"), ("purpur", "#6a2a5a"), ("scharlakan", "#a8262a"), ("säck", "#5a4a36")];
    let namn = r.info().namn.to_lowercase();
    let stam = ["arna", "erna", "orna", "na", "en", "et"].iter().find_map(|s| namn.strip_suffix(s).map(String::from)).unwrap_or(namn.clone());
    let stam = stam.replace("änn", "än");
    for t in scen { for d in t.delar.iter().filter(|d| !d.tal) {
        for mening in d.text.split(|c| matches!(c, '.' | ';' | '!' | '?')) {
            let m = mening.to_lowercase();
            let ord: Vec<&str> = m.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
            let nämns = ord.iter().any(|w| *w == namn || *w == stam || r.info().alias.contains(w));
            let kläder = ord.iter().any(|w| w.starts_with("kläd") || w.starts_with("klädnad") || *w == "klädd" || *w == "mantel" || *w == "dräkt");
            if nämns && kläder { if let Some((_, f)) = FARG.iter().find(|(o, _)| ord.contains(o)) { return Some(f); } }
        }
    } }
    None
}
pub fn bygg_plats(v: &mut Varld, plats: Plats, roller: &[Roll], seglar: bool) -> Rollista {
    let jesus_ut = ut("#e0b48a", "#5a3a22", Frisyr::Lang, true, "#f3efe4", Some("#3d63a8"), "#b08a4a");
    let larj_ut = [
        ut("#c99a72", "#9a9a92", Frisyr::Kort, true, "#8a6a44", Some("#c8913a"), "#4a3424"),   // Petrus
        ut("#d4a47c", "#3a2a1e", Frisyr::Lockig, true, "#6f7f4a", None, "#3a2a1e"),            // Andreas
        ut("#b98a62", "#24180f", Frisyr::Kort, true, "#a8553a", Some("#7a5a3a"), "#2e1e14"),   // Jakob
        ut("#e2b892", "#6a3f20", Frisyr::Lockig, false, "#d9c79a", Some("#5a7f8a"), "#6a4a2a"), // Johannes
    ];
    let mut r = Rollista { jesus: 0, larj: vec![], mannen: None, herdar: vec![], folket: vec![], svin: vec![], bat: usize::MAX, smabatar: vec![], ovriga: vec![] };
    match plats {
        Plats::Typ(t) => {
            v.kvall = 0.0;
            let inne = crate::plats::PLATSER[t as usize].inne;
            // Jesus finns alltid som aktör (kameran och lyssnarna utgår från honom) men syns bara om han är med i scenen
            r.jesus = v.ny_aktor("Jesus", Slag::Person, jesus_ut, v3(-1.5, 0.0, 0.0));
            visa_huvudpersonen(v, &r, roller);
            if roller.contains(&Roll::Larjungar) { for (i, u) in larj_ut.iter().enumerate() { let a = v.ny_aktor("Lärjungarna", Slag::Person, u.clone(), v3(-4.0 - i as f32 * 1.3, 0.0, -1.2 + (i % 2) as f32 * 1.4)); r.larj.push(a); } }
            if roller.contains(&Roll::Folket) {
                r.folket = stall_ut_folket(v, inne);
            }
            if roller.contains(&Roll::Mannen) { let u = crate::utseende::utseende_ur("man, skägg", "Mannen").unwrap(); let m = v.ny_aktor("Mannen", Slag::Person, u, v3(1.6, 0.0, 0.4)); v.aktorer[m].vand = -1.0; r.mannen = Some(m); }
        }
        Plats::Strand => {
            v.kvall = 1.0;
            r.bat = v.ny_bat(v3(0.0, 0.0, -8.0), false);
            for (i, x) in [-14.0f32, 10.0, 22.0].iter().enumerate() { let b = v.ny_bat(v3(*x, 0.0, -13.0 - i as f32 * 4.0), true); r.smabatar.push(b); }
            // Jesus sitter i båten bara när scenen ska ut på sjön (Mark 4:35–36); annars står han på stranden
            r.jesus = v.ny_aktor("Jesus", Slag::Person, jesus_ut, if seglar { v3(0.0, 0.0, -8.0) } else { v3(-1.5, 0.0, -1.0) });
            if seglar { v.aktorer[r.jesus].ombord = Some((r.bat, v.bat_plats(r.bat, 0))); }
            visa_huvudpersonen(v, &r, roller);
            if roller.contains(&Roll::Larjungar) { for (i, u) in larj_ut.iter().enumerate() { let a = v.ny_aktor("Lärjungarna", Slag::Person, u.clone(), v3(-3.0 + i as f32 * 1.4, 0.0, -2.5 - (i % 2) as f32)); r.larj.push(a); } }
            let folk = ["#9a6a4a", "#7a8a5a", "#b89a6a", "#6a5a7a", "#a87a4a", "#8a5a3a", "#5a6a7a"];
            if HAND.with(|h| h.get()) { if roller.contains(&Roll::Folket) { r.folket = stall_ut_folket(v, false); } }
            else if !BOK_NU.with(|b| { let b = b.borrow(); b.is_empty() || evangelium(&b) }) { if roller.contains(&Roll::Folket) { r.folket = stall_ut_folket(v, false); } }
            else { for (i, t) in folk.iter().enumerate() {
                let fr = [Frisyr::Kort, Frisyr::Lockig, Frisyr::Lang][i % 3];
                let a = v.ny_aktor("Folket", Slag::Person, ut(["#c99a72", "#e0b48a", "#b98a62"][i % 3], ["#2a1e14", "#5a3a22", "#7a7a72"][i % 3], fr, i % 2 == 0, t, None, "#3a2a1e"), v3(-9.0 + i as f32 * 2.6, 0.0, 2.0 + (i % 3) as f32 * 1.2));
                r.folket.push(a);
            } }
        }
        // ute på sjön: båten ligger still mitt i bild, Jesus och lärjungarna ombord
        Plats::Sjo => {
            v.kvall = 0.3;
            r.bat = v.ny_bat(v3(0.0, 0.0, -6.0), false);
            r.jesus = v.ny_aktor("Jesus", Slag::Person, jesus_ut, v3(0.0, 0.0, -6.0));
            visa_huvudpersonen(v, &r, roller);
            for u in larj_ut.iter().filter(|_| !HAND.with(|h| h.get()) || roller.contains(&Roll::Larjungar)) { let a = v.ny_aktor("Lärjungarna", Slag::Person, u.clone(), v3(0.0, 0.0, -6.0)); r.larj.push(a); }
            let mut alla = vec![r.jesus]; alla.extend(r.larj.iter());
            for (n, a) in alla.iter().enumerate() { let p = v.bat_plats(r.bat, if n == 0 { 0 } else { n + 1 }); v.aktorer[*a].ombord = Some((r.bat, p)); }
        }
        Plats::Gerasa => {
            v.kvall = 0.0;
            r.bat = v.ny_bat(v3(-34.0, 0.0, 0.0), false);
            v.batar[r.bat].mal_x = Some((-6.2, 0.0));
            r.jesus = v.ny_aktor("Jesus", Slag::Person, jesus_ut, v3(-34.0, 0.0, 0.0));
            for (i, u) in larj_ut.iter().enumerate() { let a = v.ny_aktor("Lärjungarna", Slag::Person, u.clone(), v3(-34.0, 0.0, 0.0)); r.larj.push(a); }
            let mut alla = vec![r.jesus]; alla.extend(r.larj.iter());
            for (n, a) in alla.iter().enumerate() { let p = v.bat_plats(r.bat, if n == 0 { 0 } else { n + 1 }); v.aktorer[*a].ombord = Some((r.bat, p)); }
            let mut man = Utseende { hud: "#b39278", har: "#1e1812", frisyr: Frisyr::Vild, skagg: true, tunika: "#6a5a48", mantel: None, balte: "#2e241a", trasor: true, alder: 0.0, huvud: crate::rigg::Huvud::Bar, kvinna: false, docka: Default::default(), storlek: 1.0 };
            man.alder = 0.0;
            let m = v.ny_aktor("Mannen", Slag::Person, man, v3(13.5, 0.0, -1.2));
            v.aktorer[m].besatt = 1.0; v.aktorer[m].synlig = false; v.aktorer[m].vand = -1.0;
            v.ge_kedjor(m);
            r.mannen = Some(m);
            let mut s = Slump::ny("svinhjorden");
            for i in 0..30 {
                let a = v.ny_aktor("svin", Slag::Svin, ut("#3b302b", "#000", Frisyr::Kort, false, "#3b302b", None, "#000"), v3(4.0 + s.mellan(0.0, 14.0), 9.0, -24.5 - s.mellan(0.0, 6.0) - (i % 3) as f32));
                v.aktorer[a].vand = if s.f() < 0.5 { -1.0 } else { 1.0 }; v.aktorer[a].synlig = false;
                r.svin.push(a);
            }
            for (i, x) in [19.0f32, 21.0].iter().enumerate() {
                let a = v.ny_aktor("herde", Slag::Person, ut("#c99a72", ["#3a2a1e", "#7a6a5a"][i], Frisyr::Kort, true, ["#7a6040", "#5a6a4a"][i], None, "#3a2a1e"), v3(*x, 9.0, -26.0 - i as f32));
                v.aktorer[a].synlig = false; r.herdar.push(a);
            }
            let folk = ["#9a6a4a", "#7a8a5a", "#b89a6a", "#6a5a7a", "#a87a4a", "#8a5a3a"];
            for (i, t) in folk.iter().enumerate() {
                let fr = [Frisyr::Kort, Frisyr::Lockig, Frisyr::Lang][i % 3];
                let a = v.ny_aktor("Folket", Slag::Person, ut(["#c99a72", "#e0b48a", "#b98a62"][i % 3], ["#2a1e14", "#5a3a22", "#7a7a72"][i % 3], fr, i % 2 == 0, t, None, "#3a2a1e"), v3(44.0 + i as f32 * 1.3, 0.0, 1.0 + (i % 3) as f32 * 1.4));
                v.aktorer[a].synlig = false; r.folket.push(a);
            }
        }
    }
    let (kap, vers) = SCEN_VERS.with(|s| s.get());
    stall_ut_ovriga(v, &mut r, roller, kap, vers);
    r
}

/// Alla roller med kropp som inte är någon av de sex fasta: personer en och en till höger om mitten, grupper
/// som en flock bakom dem. Utseendet kommer ur rollistan (utseende_ur), samma person ser alltid likadan ut.
/// Folket: män, kvinnor och barn i en båge bakom dem det händer kring, vända mot mitten (2026-12-22: "kvinnor och barn och män") –
/// 13 ute, 7 inne. Förut sju män på rad åt höger, vända bort.
fn stall_ut_folket(v: &mut Varld, inne: bool) -> Vec<usize> {
    const MITT: f32 = 0.8;
    (0..if inne { 7 } else { 13 }).map(|i| {
        let besk = match i % 5 { 0 => "man, skägg", 1 | 3 => "kvinna", 2 => "man", _ => "man, barn" };
        let u = crate::utseende::utseende_ur(besk, &if BOK_NU.with(|b| { let b = b.borrow(); b.is_empty() || evangelium(&b) }) { format!("Folket#{i}") } else { let (k, vs) = SCEN_VERS.with(|s| s.get()); format!("Folket#{i}.{}", (k * 7 + vs) % 23) }).unwrap(); // andra ansikten i varje scen
        // turvis höger och vänster, tre rader djupt; barnen ett steg framför
        let (sida, j) = (if i % 2 == 0 { 1.0 } else { -1.0 }, (i / 2) as f32);
        let p = v3(MITT + sida * (1.9 + j * 0.62), 0.0, -1.9 - (i / 2 % 3) as f32 * 0.8 + if i % 5 == 4 { 0.7 } else { 0.0 });
        let a = v.ny_aktor("Folket", Slag::Person, u, p); v.aktorer[a].vand = -sida; v.aktorer[a].vand_vis = -sida; a
    }).collect()
}
fn stall_ut_ovriga(v: &mut Varld, r: &mut Rollista, roller: &[Roll], kap: u32, vers: u32) {
    let (mut np, mut ng) = (0usize, 0usize);
    // gruppernas medlemmar i ett block bakom de namngivna (rader om sex), inte en lång rad per grupp
    let mut gm = 0usize;
    // blocket blir bredare i stället för djupare: högst fyra rader (annars står talande grupper för långt bort)
    let tot_g: usize = roller.iter().filter(|r| r.0 >= 6 && r.grupp()).map(|r| GRUPPSTORLEK.with(|g| g.borrow().iter().find(|x| x.0 == *r).map(|x| x.1)).unwrap_or(4)).sum();
    let kol = 6usize.max((tot_g + 3) / 4).min(10);
    // de fasta rollerna som platsens egen byggare inte har (en besatt man vid stranden i Mark 3:11, folk i båten …)
    if roller.contains(&Roll::Mannen) && r.mannen.is_none() { let u = crate::utseende::utseende_ur("man, skägg", "Mannen").unwrap(); let m = v.ny_aktor("Mannen", Slag::Person, u, v3(1.6, 0.0, 0.4)); v.aktorer[m].vand = -1.0; r.mannen = Some(m); np += 1; }
    if roller.contains(&Roll::Folket) && r.folket.is_empty() { r.folket = stall_ut_folket(v, true); ng += 1; }
    if roller.contains(&Roll::Herdar) && r.herdar.is_empty() { for i in 0..3 { let u = crate::utseende::utseende_ur("man, skägg, mantel", &format!("Herdarna#{i}")).unwrap(); let a = v.ny_aktor("Herdarna", Slag::Person, u, v3(6.0 + i as f32 * 1.3, 0.0, -2.0 - (i % 2) as f32 * 1.2)); r.herdar.push(a); } }
    if roller.contains(&Roll::Larjungar) && r.larj.is_empty() { for i in 0..GRUPPSTORLEK.with(|g| g.borrow().iter().find(|x| x.0 == Roll::Larjungar).map(|x| x.1)).unwrap_or(4) { let u = crate::utseende::utseende_ur("man, skägg", &format!("Lärjungarna#{i}")).unwrap(); let a = v.ny_aktor("Lärjungarna", Slag::Person, u, v3(-4.0 - i as f32 * 1.3, 0.0, -1.2 + (i % 2) as f32 * 1.4)); r.larj.push(a); } }
    for &roll in roller {
        if roll.0 < 6 || r.ovriga.iter().any(|o| o.0 == roll) { continue; }
        let info = roll.info();
        let medlemmar = match info.slag { RollSlag::Person => GRUPPSTORLEK.with(|g| g.borrow().iter().find(|x| x.0 == roll).map(|x| x.1)).unwrap_or(1), RollSlag::Grupp => GRUPPSTORLEK.with(|g| g.borrow().iter().find(|x| x.0 == roll).map(|x| x.1)).unwrap_or(4), _ => 0 };
        if medlemmar == 0 { continue; }
        if std::env::var("REGI_SPAR").is_ok() { eprintln!("  ställer ut {} ({medlemmar})", info.namn); }
        let mut aktorer = vec![];
        for m in 0..medlemmar {
            let besk = crate::region::drakt(info.namn, besk_i(info.namn, info.besk, kap, vers));
            let Some(u) = crate::utseende::utseende_ur(&besk, &if m == 0 { info.namn.to_string() } else { format!("{}#{m}", info.namn) }) else { continue };
            let pos = if medlemmar == 1 { let p = v3(2.2 + (np % 5) as f32 * 1.5 + (np / 5 % 2) as f32 * 0.75, 0.0, 0.6 - (np / 5) as f32 * 1.3 - (np % 2) as f32 * 0.3); p } else { let p = v3(4.0 + (gm % kol) as f32 * 1.45 + (gm / kol % 2) as f32 * 0.7, 0.0, -3.0 - (gm / kol) as f32 * 1.35 - (gm % 2) as f32 * 0.25); gm += 1; let _ = (ng, m); p };
            let mut u = u; // de två på korsen är två olika män (2026-12-23)
            if info.namn == "Förbrytaren" { if let Some(i) = crate::docka::PERSONER.iter().position(|p| p.id == ["disciple", "cain"][m % 2]) { u.docka = crate::docka::Docka::Film(i as u16); } }
            let a = v.ny_aktor(info.namn, Slag::Person, u, pos);
            v.aktorer[a].vand = -1.0;
            aktorer.push(a);
        }
        if medlemmar == 1 { np += 1; } else { ng += 1; }
        r.ovriga.push((roll, aktorer));
    }
}

/// Kamerans mål för en takt: vad ska synas, hur nära
#[derive(Clone, Copy, Debug)]
pub struct Bildmal { pub fokus: V3, pub avstand: f32, pub hojd: f32 }
