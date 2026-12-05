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
    pub fn ur_namn(n: &str) -> Option<Roll> { ROLLER.iter().position(|r| r.namn == n).map(|i| Roll(i as u16)) }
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
}

#[derive(Clone, Debug)]
pub struct Del { pub tal: bool, pub vem: String, pub text: String }
#[derive(Clone, Debug)]
pub struct Takt { pub kap: u32, pub vers: u32, pub delar: Vec<Del>, pub handlingar: Vec<H>,
    /// de som seriens plan har i bild i versen (bibel/manus/bocker); None = ingen plan, rollerna räknas fram ur texten
    pub med: Option<Vec<Roll>>,
    /// seriens tid på dygnet som kvällsljus (dag 0, morgon 0,3, kväll/natt 1); None = ingen plan
    pub kvall: Option<f32> }

/// vem som talar med vilken mun: "De onda andarna" talar genom mannen (Glyssen: demons/man delivered from Legion)
pub fn rost(vem: &str) -> Roll {
    // onda andar talar genom den besatte ("De onda andarna och Mannen", Legion i Mark 5)
    if Roll::ur_namn(vem).map(|r| r.info().slag == RollSlag::Ande).unwrap_or(false) { return Roll::Mannen; }
    Roll::ur_namn(vem).unwrap_or(Roll::Folket)
}

/// Regeltabellen: mönster i meningen (gemener) → handlingar. `sub` är meningens subjekt.
/// `huvud`: scenens huvudperson (Jesus i evangelierna, annars textens första talare)
fn regler(m: &str, sub: Roll, huvud: Roll, ut: &mut Vec<H>) {
    let har = |s: &str| m.contains(s);
    if har("båtar följde") || har("for över") && har("båt") { ut.push(H::Fard(70.0)); }
    if har("sänt iväg folket") { ut.push(H::GaBort(Roll::Folket)); }
    if har("med i båten") || (har("steg") && (har("i båten") || har("i en båt"))) || har("stigit i båten") { ut.push(H::KlivI(sub)); if sub == huvud { ut.push(H::KlivI(Roll::Larjungar)); } }
    if har("ur båten") { ut.push(H::KlivUr(huvud)); ut.push(H::KlivUr(Roll::Larjungar)); }
    if har("storm") { ut.push(H::Storm(1.0)); }
    if har("lade sig vinden") || har("alldeles stilla") { ut.push(H::Storm(0.0)); }
    if har("sov") { ut.push(H::Sova(sub, true)); }
    if har("väckte") { ut.push(H::Over(Roll::Larjungar, Some(Klipp::Vacka))); ut.push(H::Min(Roll::Larjungar, -1)); }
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
    if har("klädd") { ut.push(H::Kla(Roll::Mannen)); ut.push(H::Over(Roll::Mannen, Some(Klipp::SittaMark))); }
    if har("lämna deras område") { ut.push(H::Over(Roll::Folket, Some(Klipp::Be))); }
    if har("gick han sin väg") { ut.push(H::GaBort(sub)); }
    if har("förundrade") { ut.push(H::Min(Roll::Folket, -1)); }
}

/// en nekad sats beskriver något som inte händer
fn nekad(sats: &str) -> bool { [" inte ", " ingen ", " inget ", " inga ", " aldrig ", " ej ", " icke "].iter().any(|n| sats.contains(n)) }
/// Personer och grupper (ord som kan vara subjekt för en människas handling)
const PERSONORD: &[&str] = &["jesus", "han", "hon", "de", "vi", "jag", "du", "ni", "man", "mannen", "männen", "kvinnan", "kvinnorna", "folket", "folk", "lärjungarna", "lärjungar", "fariseerna", "skriftlärda", "översteprästerna", "barnet", "barnen", "soldaterna", "apostlarna", "ängeln", "änglarna", "anden", "andarna", "herden", "herdarna", "alla", "ingen", "någon", "somliga", "många", "judarna", "bröderna", "petrus", "johannes", "jakob", "andreas", "paulus", "pilatus", "herodes", "maria", "marta"];
/// Är subjektet för verbet på plats `i` en sak? Svensk ordföljd: subjektet står strax före verbet ("vågorna slog")
/// eller strax efter (omvänd ordföljd: "Då lade sig vinden"). En bestämd form (‑en, ‑et, ‑na) som inte är en person är en sak.
fn sak_subjekt(ord: &[&str], i: usize) -> bool {
    // "åt" är oftast en preposition ("skrattade åt honom", "tog honom åt sidan", "en båt åt honom"), inte "åt mat"
    if ord[i] == "åt" && ord.get(i + 1).map(|n| matches!(*n, "honom" | "henne" | "dem" | "sig" | "mig" | "oss" | "er" | "dig" | "sidan" | "alla" | "folket" | "jesus" | "var" | "varandra" | "de" | "den" | "det")).unwrap_or(false) { return true; }
    let bestamd_sak = |w: &str| !PERSONORD.contains(&w) && w.len() > 3 && (w.ends_with("en") || w.ends_with("et") || w.ends_with("na")) && crate::verb::sla_upp(w).is_none();
    let fore = if i > 0 { Some(ord[i - 1]) } else { None };
    let efter: Vec<&str> = ord.iter().skip(i + 1).take(2).copied().filter(|w| *w != "sig" && *w != "upp" && *w != "ut").collect();
    match fore {
        Some(w) if PERSONORD.contains(&w) => false,
        Some("den" | "det" | "detta" | "dessa" | "vilket") => true, // "så att den höll på att fyllas"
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
    if let Some(i) = pos(&["andarna", "anden"]) { kand.push((i, Roll::Mannen)); }
    if let Some(i) = pos(&["hjorden", "svinen"]) { kand.push((i, Roll::Svin)); }
    if let Some(i) = pos(&["lärjungar", "lärjungarna"]) { kand.push((i, Roll::Larjungar)); }
    // obestämda grupper ("Då kom några till honom", "många samlades") är folk, inte lärjungarna
    if let Some(i) = pos(&["några", "många", "somliga", "folkskaran", "folkskara", "skaran"]) { kand.push((i, Roll::Folket)); }
    // namn och rollord ur rollistan ("Petrus", "Pilatus", "hövitsmannen", "fariséerna"). "herren" är tvetydigt i NT
    // (Gud eller Jesus) och "jesu" är genitiv ("Jesu lärjungar"): de räknas inte.
    for (ri, r) in ROLLER.iter().enumerate().skip(6) {
        for a in r.alias.iter().filter(|a| !matches!(**a, "herren" | "herre" | "jesu" | "gud herren" | "herren gud")) {
            let aw: Vec<&str> = a.split_whitespace().collect();
            if let Some(i) = ord.windows(aw.len()).position(|w| w == aw.as_slice()) { if !kand.iter().any(|k| k.0 == i) { kand.push((i, Roll(ri as u16))); } }
        }
    }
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
    kand.sort_by_key(|k| k.0);
    kand.first().map(|k| k.1)
}

/// Breven är skrivna av en person till läsare: brevets egen text är författarens röst, inte en berättelse att spela upp.
/// Vid osäkerhet följs KJV:s (Textus Receptus) överskrifter: Hebreerbrevet = "The Epistle of Paul the Apostle to the Hebrews",
/// Judas brev = "The General Epistle of Jude" (Judas, Jakobs bror – inte Iskariot).
pub fn brev(bok: &str) -> Option<&'static str> {
    Some(match bok {
        "ROM" | "1CO" | "2CO" | "GAL" | "EPH" | "PHP" | "COL" | "1TH" | "2TH" | "1TI" | "2TI" | "TIT" | "PHM" | "HEB" => "Paulus",
        "JAS" => "Jakob", "1PE" | "2PE" => "Petrus", "1JN" | "2JN" | "3JN" => "Johannes", "JUD" => "Judas, inte Iskariot",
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
pub fn plats_byte(text: &str) -> Option<Plats> {
    const VERB: &[&str] = &["gick", "kom", "for", "drog", "steg", "begav", "vandrade", "återvände", "seglade", "reste", "rodde", "anlände", "ledde", "förde", "fördes", "leddes", "var", "satt", "låg", "bodde", "stannade", "kommit", "gått", "farit", "följde", "fördes"];
    // den sista platsen berättelsen går till i takten ("kom de till Jerusalem. Och Jesus gick in i templet" → templet)
    let mut sist = None;
    for sats in text.split(|c| matches!(c, ',' | '.' | ':' | ';' | '!' | '?')) {
        let l = sats.to_lowercase();
        // "kvinnor som hade gått upp med honom till Jerusalem" är bakgrund, ingen förflyttning nu
        if l.contains("som hade ") || l.contains("som hade\n") { continue; }
        if l.split(|c: char| !c.is_alphanumeric()).any(|w| VERB.contains(&w)) { if let Some(p) = plats_ur(sats) { sist = Some(p); } }
    }
    sist
}

/// Platsen ur texten: platstabellen (design/platser.rs) → motorns plats.
pub fn plats_ur(text: &str) -> Option<Plats> {
    crate::plats::plats_i(text).and_then(crate::plats::byggare)
}

/// Takter ur vilken text som helst: (kapitel, vers, delar) där del = ("ber"|"tal", talare, text)
pub fn takter_ur(rader: impl Iterator<Item = (u32, u32, Vec<(String, String, String)>)>) -> Vec<Takt> { takter_ur_med(rader, true) }

/// `facit = false` stänger av talardatan som facit, så att proben kan mäta hur bra subjektsupplösningen själv är.
pub fn takter_ur_med(rader: impl Iterator<Item = (u32, u32, Vec<(String, String, String)>)>, facit_pa: bool) -> Vec<Takt> { takter_ur_reserv(rader, facit_pa, Plats::Strand) }
pub fn takter_ur_reserv(rader: impl Iterator<Item = (u32, u32, Vec<(String, String, String)>)>, facit_pa: bool, reserv: Plats) -> Vec<Takt> { takter_ur_plan(rader, facit_pa, reserv, &Default::default()) }
#[path = "../design/serieplats.rs"]
pub mod serieplats;
/// som takter_ur_med, med bokens reservplats (design/bokplats.rs) när texten inte nämner någon plats
/// som takter_ur_reserv, med seriens plan per vers (plats och vilka som är i bild) där den finns
pub fn takter_ur_plan(rader: impl Iterator<Item = (u32, u32, Vec<(String, String, String)>)>, facit_pa: bool, reserv: Plats, plan: &std::collections::HashMap<(u32, u32), crate::manus::Plan>) -> Vec<Takt> {
    let mut serie_forra = String::new();
    // en plats som texten själv flyttar till gäller tills texten flyttar igen (eller kapitlet byts); seriens plan fyller bara i där texten tiger
    let (mut text_plats, mut kap_forra) = (false, 0u32);
    let rader: Vec<_> = rader.collect();
    let berattat = |d: &[(String, String, String)]| d.iter().filter(|x| x.0 == "ber").map(|x| x.2.as_str()).collect::<Vec<_>>().join(" ");
    // texten före den första platsen ("Detta är begynnelsen …") spelas där berättelsen sedan börjar
    let forsta_plats = rader.iter().find_map(|(_, _, d)| plats_byte(&berattat(d)).or_else(|| plats_ur(&berattat(d))));
    let mut nu: Option<Plats> = None;
    let mut ut = vec![];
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
    for (kap, vers, delar) in rader.into_iter() {
        let (kap, vers) = (&kap, &vers);
        let mut h = vec![];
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
                // satser: vid komma och vid " där " ("firade ner bädden där den lame låg": den lame är subjekt i bisatsen)
                let satser: Vec<String> = ml.split(',').flat_map(|s| { let d: Vec<&str> = s.split(" där ").collect(); d.iter().enumerate().map(|(i, x)| if i > 0 { format!(" där {x}") } else { x.to_string() }).collect::<Vec<_>>() }).collect();
                for sats in satser.iter().map(|s| s.as_str()) {
                    let sats = format!(" {} ", sats.trim());
                    // en ny person som kommer in i berättelsen blir den i fokus
                    if sats.contains(" en man ") { f.satt(Roll::Mannen); }
                    // en att-sats ("att han skulle få följa med honom") handlar om föregående sats subjekt
                    let sub = if let Some(t) = facit { t } else if sats.trim_start().starts_with("att ") { f.forra } else { subjekt(&sats, &ml, &f).unwrap_or(f.forra) };
                    // den som sist talade ensam är "han" i nästa mening (5:9 Legion svarar → 5:10 "han bad honom")
                    if facit.is_some() && sub.enskild() { f.satt(sub); }
                    f.forra = sub;
                    if sub.grupp() && !sats.contains(" de ") { f.satt(sub); }
                    if sub.info().besk.starts_with("kvinna") { f.satt(sub); }
                    if sats.starts_with(" ") && sub.enskild() {
                        // den som namnges som subjekt hamnar i fokus
                        if sats.contains(" jesus ") && sub == Roll::Jesus { f.satt(Roll::Jesus); }
                        // den som nämns vid namn (eller som "mannen") blir den i fokus
                        if sub != huvud && !sats.contains(" han ") && !sats.contains(" hon ") { f.satt(sub); }
                    }
                    let fore = h.len();
                    regler(&sats, sub, huvud, &mut h);
                    // verbtabellen: om ingen frasregel gav något, tar verben i satsen över
                    // Sammanhanget avgör: nekade satser ("ingen kunde binda honom") ger ingen handling, och ett verb
                    // vars subjekt är en sak ("vågorna slog in i båten", "vinden lade sig") är ingen människas handling.
                    // en sats som byter plats ("kom över … in i gadarenernas land") är en resa, inte att gå fram till någon
                    if h.len() == fore && !nekad(&sats) && plats_byte(&sats).is_none() {
                        // Jesus talar "till dem" = till gruppen; annars till den andre i samtalet
                        let obj = if sub == huvud { if sats.contains(" dem") { f.grupp } else { f.andra } } else { huvud };
                        let ord: Vec<&str> = sats.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
                        for (i, w) in ord.iter().enumerate() {
                            // "(att Jakob) hade flytt": förfluten bakgrund, ingen handling i scenen nu (som "som hade" för platser)
                            let bakgrund = i > 0 && matches!(ord[i - 1], "hade" | "har");
                            if let Some(vb) = crate::verb::sla_upp(w) { if !bakgrund && !sak_subjekt(&ord, i) { fran_verb(vb.gor, sub, obj, &mut h, &sats, &takt_text, inne); } }
                        }
                    }
                    // en röst utan kropp (Gud) går inte, och ingen går fram till en röst
                    let kropp = |r: &Roll| crate::utseende::har_kropp(r.info().besk) && !matches!(r.info().slag, RollSlag::Rost | RollSlag::Sak);
                    h.retain(|x| match x { H::GaTill(a, b, _, _) => kropp(a) && kropp(b), H::Kom(a) | H::Fly(a) | H::GaBort(a) => kropp(a), _ => true });
                    h.dedup_by(|a, b| format!("{a:?}") == format!("{b:?}"));
                    // en grupp som vänder sig till "honom" (folket, lärjungarna) talar med Jesus: han blir den i fokus
                    if sub.grupp() && sats.contains(" honom ") { f.satt(huvud); }
                    // gruppen uppdateras efter satsen ("sänt iväg folket" gör inte folket till "de" i samma sats)
                    if sats.contains("staden") || sats.contains("de som skötte") { f.grupp = Roll::Folket; }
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
        // platsen: första takten får en plats; sedan byts den bara när berättelsen säger att någon går dit
        // ("gick in i synagogan", "kom till Betania") – inte när en plats bara nämns ("berättade det i staden")
        let byte = plats_byte(&berattat(&delar));
        // seriens plan: platsens sort när den byts (en ny sort = en ny bild), och vilka som är i bild
        let p_plan = plan.get(&(*kap, *vers));
        let serie_p = p_plan.and_then(|p| serieplats::spelplats(&p.plats)).map(crate::plats::ur_namn);
        if *kap != kap_forra { kap_forra = *kap; text_plats = false; }
        if byte.is_some() { text_plats = true; }
        let serie_byte = match p_plan { Some(p) if p.plats != serie_forra => { serie_forra = p.plats.clone(); if text_plats { None } else { serie_p } } _ => None };
        if forsta {
            forsta = false;
            let hela: String = delar.iter().map(|d| d.2.as_str()).collect();
            let p = byte.or(serie_p).or_else(|| plats_ur(&hela)).or(forsta_plats).unwrap_or(reserv);
            h.insert(0, H::Plats(p)); nu = Some(p);
        } else if let Some(p) = byte.or(serie_byte) { if Some(p) != nu { h.insert(0, H::Plats(p)); nu = Some(p); } }
        let med = p_plan.map(|p| { let mut v: Vec<Roll> = vec![]; for n in &p.figurer { if let Some(r) = Roll::ur_namn(n) { if crate::utseende::har_kropp(r.info().besk) && matches!(r.info().slag, RollSlag::Person | RollSlag::Grupp) && !v.contains(&r) { v.push(r); } } } v });
        ut.push(Takt { kap: *kap, vers: *vers, delar: delar.iter().map(|d| Del { tal: d.0 == "tal", vem: d.1.clone(), text: d.2.clone() }).collect(), handlingar: h, med, kvall: p_plan.map(|p| match p.tid.as_str() { "natt" | "kvall" => 1.0, "morgon" => 0.3, _ => 0.0 }) });
    }
    ut
}

// ---------------- rollbesättning ----------------
fn ut(hud: &'static str, har: &'static str, frisyr: Frisyr, skagg: bool, tunika: &'static str, mantel: Option<&'static str>, balte: &'static str) -> Utseende {
    Utseende { hud, har, frisyr, skagg, tunika, mantel, balte, trasor: false, alder: 0.0, huvud: crate::rigg::Huvud::Bar, kvinna: false }
}
/// `bat = usize::MAX` på platser utan båt. `ovriga`: alla andra roller i scenen (Petrus, fariséerna, kvinnan …).
pub struct Rollista { pub jesus: usize, pub larj: Vec<usize>, pub mannen: Option<usize>, pub herdar: Vec<usize>, pub folket: Vec<usize>, pub svin: Vec<usize>, pub bat: usize, pub smabatar: Vec<usize>, pub ovriga: Vec<(Roll, Vec<usize>)> }
impl Rollista { pub fn har_bat(&self) -> bool { self.bat != usize::MAX } }
impl Rollista {
    pub fn alla(&self, r: Roll) -> Vec<usize> {
        match r { Roll::Jesus => vec![self.jesus], Roll::Larjungar => self.larj.clone(), Roll::Mannen => self.mannen.into_iter().collect(), Roll::Herdar => self.herdar.clone(), Roll::Folket => self.folket.clone(), Roll::Svin => self.svin.clone(), _ => self.ovriga.iter().find(|o| o.0 == r).map(|o| o.1.clone()).unwrap_or_default() }
    }
}

/// Alla roller i scenen som börjar vid takt `k` (till nästa platsbyte): de som talar och de som handlar.
pub fn scenens_roller(takter: &[Takt], k: usize) -> Vec<Roll> {
    let mut ut: Vec<Roll> = vec![];
    // seriens plan (hela Bibeln) säger vilka som är i bild: de och ingen annan (1 Mos 1: ingen människa)
    let scen: Vec<&Takt> = takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).map(|x| x.1).collect();
    if scen.iter().any(|t| t.med.is_some()) {
        for t in &scen { for r in t.med.iter().flatten() { if !ut.contains(r) { ut.push(*r); } } }
        // den som talar med egen kropp är alltid med, även om seriens ruta inte visar honom (1 Mos 22:20 budbäraren)
        for t in &scen { for d in t.delar.iter().filter(|d| d.tal) { let r = rost(&d.vem); if crate::utseende::har_kropp(r.info().besk) && matches!(r.info().slag, RollSlag::Person | RollSlag::Grupp) && !ut.contains(&r) { ut.push(r); } } }
        return ut;
    }
    for (j, t) in takter.iter().enumerate().skip(k) {
        if j > k && matches!(t.handlingar.first(), Some(H::Plats(_))) { break; }
        for d in t.delar.iter().filter(|d| d.tal) { ut.push(rost(&d.vem)); }
        // de som berättelsen nämner vid namn eller rollord ("den lame", "Petrus") är med i scenen
        for d in t.delar.iter().filter(|d| !d.tal) {
            let l = d.text.to_lowercase();
            let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
            for (ri, r) in ROLLER.iter().enumerate().skip(6) {
                if !matches!(r.slag, RollSlag::Person | RollSlag::Grupp) { continue; }
                if r.alias.iter().filter(|a| !matches!(**a, "herren" | "herre" | "jesu")).any(|a| { let aw: Vec<&str> = a.split_whitespace().collect(); ord.windows(aw.len()).any(|w| w == aw.as_slice()) }) { ut.push(Roll(ri as u16)); }
            }
        }
        for h in &t.handlingar { match h {
            H::Over(r, _) | H::Sova(r, _) | H::Min(r, _) | H::Kom(r) | H::Fly(r) | H::Kla(r) | H::Bryt(r) | H::Visa(r) | H::GaBort(r) | H::KlivI(r) | H::KlivUr(r) => ut.push(*r),
            // den man går till eller vänder sig mot kommer inte in i scenen bara för det (lärjungarna är inte med vid dopet)
            H::GaTill(a, _, _, _) | H::Vand(a, _) => ut.push(*a),
            H::Hjord => ut.push(Roll::Svin), H::Ande => ut.push(Roll::Mannen),
            _ => {}
        } }
    }
    let mut sett = vec![]; ut.retain(|r| if sett.contains(r) { false } else { sett.push(*r); true });
    // ett allmänt rollord ("kvinnan", "mannen") är ingen ny person när scenen redan har en namngiven av samma slag:
    // "Kvinnan som du gav mig" (1 Mos 3:12) är Eva
    let namngiven = |kv: bool, x: &Roll| x.enskild() && x.info().besk.starts_with(if kv { "kvinna" } else { "man" }) && !matches!(x.info().namn, "Kvinnan" | "Mannen");
    let allmanna: Vec<Roll> = ut.iter().copied().filter(|r| (r.info().namn == "Kvinnan" && ut.iter().any(|x| namngiven(true, x)))).collect(); // "Mannen" är en egen person i Markus (den besatte, 1:23) och slås inte ihop
    ut.retain(|r| !allmanna.contains(r));
    ut
}

/// Bygger platsen och ställer ut rollerna. `roller` = alla som är med i scenen (talare och de som handlar);
/// de som Strand/Gerasa inte redan har ställs ut generiskt med utseende ur rollistan.
/// Seglar scenen som börjar vid takt `k` ut på sjön (en Färd innan nästa platsbyte)?
pub fn scenen_seglar(takter: &[Takt], k: usize) -> bool {
    takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).any(|(_, t)| t.handlingar.iter().any(|h| matches!(h, H::Fard(_))))
}
/// Som bygg_plats, med vetskap om scenen ska ut på sjön.
pub fn bygg_scen(v: &mut Varld, takter: &[Takt], k: usize, plats: Plats) -> Rollista {
    let r = bygg_plats(v, plats, &scenens_roller(takter, k), scenen_seglar(takter, k));
    if let Some(kv) = takter.get(k).and_then(|t| t.kvall) { v.kvall = kv; }
    r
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
            v.aktorer[r.jesus].synlig = roller.contains(&Roll::Jesus);
            if roller.contains(&Roll::Larjungar) { for (i, u) in larj_ut.iter().enumerate() { let a = v.ny_aktor("Lärjungarna", Slag::Person, u.clone(), v3(-4.0 - i as f32 * 1.3, 0.0, -1.2 + (i % 2) as f32 * 1.4)); r.larj.push(a); } }
            if roller.contains(&Roll::Folket) {
                for i in 0..if inne { 4 } else { 7 } { let u = crate::utseende::utseende_ur("man", &format!("Folket#{i}")).unwrap(); let a = v.ny_aktor("Folket", Slag::Person, u, v3(3.0 + i as f32 * 1.4, 0.0, -2.6 - (i % 3) as f32 * 1.1)); r.folket.push(a); }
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
            v.aktorer[r.jesus].synlig = roller.contains(&Roll::Jesus);
            if roller.contains(&Roll::Larjungar) { for (i, u) in larj_ut.iter().enumerate() { let a = v.ny_aktor("Lärjungarna", Slag::Person, u.clone(), v3(-3.0 + i as f32 * 1.4, 0.0, -2.5 - (i % 2) as f32)); r.larj.push(a); } }
            let folk = ["#9a6a4a", "#7a8a5a", "#b89a6a", "#6a5a7a", "#a87a4a", "#8a5a3a", "#5a6a7a"];
            for (i, t) in folk.iter().enumerate() {
                let fr = [Frisyr::Kort, Frisyr::Lockig, Frisyr::Lang][i % 3];
                let a = v.ny_aktor("Folket", Slag::Person, ut(["#c99a72", "#e0b48a", "#b98a62"][i % 3], ["#2a1e14", "#5a3a22", "#7a7a72"][i % 3], fr, i % 2 == 0, t, None, "#3a2a1e"), v3(-9.0 + i as f32 * 2.6, 0.0, 2.0 + (i % 3) as f32 * 1.2));
                r.folket.push(a);
            }
        }
        // ute på sjön: båten ligger still mitt i bild, Jesus och lärjungarna ombord
        Plats::Sjo => {
            v.kvall = 0.3;
            r.bat = v.ny_bat(v3(0.0, 0.0, -6.0), false);
            r.jesus = v.ny_aktor("Jesus", Slag::Person, jesus_ut, v3(0.0, 0.0, -6.0));
            v.aktorer[r.jesus].synlig = roller.contains(&Roll::Jesus);
            for u in larj_ut.iter() { let a = v.ny_aktor("Lärjungarna", Slag::Person, u.clone(), v3(0.0, 0.0, -6.0)); r.larj.push(a); }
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
            let mut man = Utseende { hud: "#b39278", har: "#1e1812", frisyr: Frisyr::Vild, skagg: true, tunika: "#6a5a48", mantel: None, balte: "#2e241a", trasor: true, alder: 0.0, huvud: crate::rigg::Huvud::Bar, kvinna: false };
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
    stall_ut_ovriga(v, &mut r, roller);
    r
}

/// Alla roller med kropp som inte är någon av de sex fasta: personer en och en till höger om mitten, grupper
/// som en flock bakom dem. Utseendet kommer ur rollistan (utseende_ur), samma person ser alltid likadan ut.
fn stall_ut_ovriga(v: &mut Varld, r: &mut Rollista, roller: &[Roll]) {
    let (mut np, mut ng) = (0usize, 0usize);
    // de fasta rollerna som platsens egen byggare inte har (en besatt man vid stranden i Mark 3:11, folk i båten …)
    if roller.contains(&Roll::Mannen) && r.mannen.is_none() { let u = crate::utseende::utseende_ur("man, skägg", "Mannen").unwrap(); let m = v.ny_aktor("Mannen", Slag::Person, u, v3(1.6, 0.0, 0.4)); v.aktorer[m].vand = -1.0; r.mannen = Some(m); np += 1; }
    if roller.contains(&Roll::Folket) && r.folket.is_empty() { for i in 0..6 { let u = crate::utseende::utseende_ur("man", &format!("Folket#{i}")).unwrap(); let a = v.ny_aktor("Folket", Slag::Person, u, v3(3.0 + i as f32 * 1.4, 0.0, -2.6 - (i % 3) as f32 * 1.1)); r.folket.push(a); } ng += 1; }
    if roller.contains(&Roll::Herdar) && r.herdar.is_empty() { for i in 0..3 { let u = crate::utseende::utseende_ur("man, skägg, mantel", &format!("Herdarna#{i}")).unwrap(); let a = v.ny_aktor("Herdarna", Slag::Person, u, v3(6.0 + i as f32 * 1.3, 0.0, -2.0 - (i % 2) as f32 * 1.2)); r.herdar.push(a); } }
    if roller.contains(&Roll::Larjungar) && r.larj.is_empty() { for i in 0..4 { let u = crate::utseende::utseende_ur("man, skägg", &format!("Lärjungarna#{i}")).unwrap(); let a = v.ny_aktor("Lärjungarna", Slag::Person, u, v3(-4.0 - i as f32 * 1.3, 0.0, -1.2 + (i % 2) as f32 * 1.4)); r.larj.push(a); } }
    for &roll in roller {
        if roll.0 < 6 || r.ovriga.iter().any(|o| o.0 == roll) { continue; }
        let info = roll.info();
        let medlemmar = match info.slag { RollSlag::Person => 1, RollSlag::Grupp => 4, _ => 0 };
        if medlemmar == 0 { continue; }
        let mut aktorer = vec![];
        for m in 0..medlemmar {
            let Some(u) = crate::utseende::utseende_ur(info.besk, &if m == 0 { info.namn.to_string() } else { format!("{}#{m}", info.namn) }) else { continue };
            let pos = if medlemmar == 1 { let p = v3(2.2 + np as f32 * 1.6, 0.0, 0.6 - (np % 2) as f32 * 1.2); p } else { v3(6.0 + ng as f32 * 4.5 + m as f32 * 1.1, 0.0, -3.2 - (m % 2) as f32 * 1.0) };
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
