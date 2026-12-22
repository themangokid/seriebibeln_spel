//! Probe: läget över tiden – bara FÖRSLAG (2026-12-16: "felet kommer av att du inte läser hela stycken eller kapitel …
//! skapa ett verktyg som håller koll på objekt över den tiden" + "bara använda detta för att ge förslag, för annars kan
//! saker komma in som ej sker" + "se över hela verktyget och kritisera det och gör det bättre"). Spelet ändras aldrig av
//! programmet: ett förslag gör något först när användaren har bekräftat det.
//!
//! Tre steg, reglerna i design/lage.rs:
//!   1. händelser – varje berättande bok läses i ordning, sats för sats ur berättarens ord (aldrig ur repliker): någon sätts
//!      i fängelse, kommer ut, dör, lever igen. "han"/"honom" pekar på den senast nämnda personen av rätt kön, aldrig på den
//!      som gör handlingen i samma sats. Varje händelse har sin vers (kvitto) och sin regel.
//!   2. läget – händelserna i ordning; två personer med samma namn skiljs genom bibeldatan (gen/vers_personer.rs).
//!   3. förslag – jämfört med vem regissören ställer i bild: i fängelse, död, bara nämnd. Med versen där personen först
//!      nämns i scenen, regeln och vad som kan förklara det (tillbakablick, syn, kroppen).
//!   4. resorna ("låt verktyget också följa var folk är och vart de går"): "Abram drog ner till Egypten" – målet är en plats
//!      som bibeldatan har i versen (ut/lage/vers_platser.tsv), den som går hittas som för döden (namnet före verbet, omvänd
//!      ordföljd, entydigt pronomen, bisatsens subjekt). Förslag: orten kan vara en annan (planens ort i versen efter resan
//!      säger emot, längre isär än AVSTAND_*), eller personen står i bild på en annan ort än dit hen just gick.
//!      ut/lage/resor.tsv är vem som gick vart – underlag för kamera och vandringar, men bara som förslag.
//! Facit (design/lage.rs FACIT) mäts varje körning: ett krav som inte håller fäller kedjan, målen visas.
//! Ut: ut/lage/FORSLAG.md, forslag.tsv, handelser.tsv, resor.tsv (status Förslag). Ingen verstext.
//!   cargo run --profile snabb --example lage [BOK]
#[path = "../design/lage.rs"]
mod regler;
use regler::*;
use spel::regi::{eget_alias, genom_namn, Roll, RollSlag, Takt, H, ROLLER};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Slag { Fangslad, Fri, Dod, Levande }
impl Slag { fn ord(self) -> &'static str { match self { Slag::Fangslad => "fangslad", Slag::Fri => "fri", Slag::Dod => "dod", Slag::Levande => "levande" } } }
/// läget: vilket, kvittot (versen), vilka personer namnet var där (bibeldatan) och regeln
#[derive(Clone, Debug)]
struct Lage { slag: Slag, kvitto: String, vem: Vec<String>, regel: &'static str }

/// en plats ur bibeldatan: namnet, sorten (City, Region …) och var den ligger
#[derive(Clone, Debug)]
struct Plats { namn: String, typ: String, lat: f64, lon: f64 }
impl Plats {
    fn km(&self, b: &Plats) -> f64 { let (x, y) = ((self.lon - b.lon) * 111.0 * (self.lat.to_radians().cos()), (self.lat - b.lat) * 111.0); (x * x + y * y).sqrt() }
    /// säger två orter emot varandra? Städer längre isär än AVSTAND_STAD, ett landområde (punkten är dess mitt) längre än AVSTAND_OMRADE
    fn emot(&self, b: &Plats) -> bool { self.namn != b.namn && self.km(b) > if self.typ == "City" && b.typ == "City" { AVSTAND_STAD } else { AVSTAND_OMRADE } }
}
/// var en person senast gick: platsen, kvittot (versen), kapitlet och regeln
#[derive(Clone, Debug)]
struct Var { plats: Plats, kvitto: String, kap: u32, regel: &'static str }

fn ord(t: &str) -> Vec<String> { t.to_lowercase().split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| !w.is_empty()).map(String::from).collect() }
fn kvinna(r: Roll) -> bool { r.info().besk.starts_with("kvinna") }
fn person(r: &spel::regi::RollInfo) -> bool { matches!(r.slag, RollSlag::Person) && spel::utseende::har_kropp(r.besk) && !ALLMANNA.contains(&r.namn) }
/// personerna som nämns i en sats, med ordindex – samma alias som regissören, genom versens namnlista
fn namnda(o: &[String], namn: &[(String, String)]) -> Vec<(usize, Roll)> {
    static INDEX: std::sync::OnceLock<spel::regi::AliasIndex> = std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| spel::regi::alias_index(person, |r, a| eget_alias(r, a) && !matches!(a, "herren" | "herre" | "jesu")));
    let o: Vec<&str> = o.iter().map(|w| w.as_str()).collect();
    let mut ut: Vec<(usize, Roll)> = vec![]; let mut forra: Option<Roll> = None;
    for (_, i, _, r) in spel::regi::alias_traffar(index, &o, |_| true) { if forra != Some(r) { forra = Some(r); ut.push((i, genom_namn(r, namn))); } }
    ut.sort_by_key(|x| x.0);
    ut
}
/// de senast nämnda männen och kvinnorna, med versens löpnummer (för "han", "honom", "hon", "henne").
/// Ett pronomen pekar bara ut någon när det är entydigt: exakt en person av rätt kön nämnd i samma eller föregående vers,
/// och ingen person i versen som saknar roll (bibeldatan: Ussa i 2 Sam 6:7 – annars blev "han dog" David).
#[derive(Default)]
struct Fokus { man: Vec<(Roll, u32)>, kvinna: Vec<(Roll, u32)>, nu: u32, okand: bool }
impl Fokus {
    fn se(&mut self, r: Roll) { let nu = self.nu; let l = if kvinna(r) { &mut self.kvinna } else { &mut self.man }; l.retain(|x| x.0 != r); l.push((r, nu)); }
    fn vem(&self, pron: &str, utom: &[Roll]) -> Option<Roll> {
        if self.okand { return None; }
        let l = if matches!(pron, "hon" | "henne") { &self.kvinna } else { &self.man };
        let k: Vec<Roll> = l.iter().filter(|(r, s)| *s + 1 >= self.nu && !utom.contains(r)).map(|x| x.0).collect();
        if k.len() == 1 { Some(k[0]) } else { None }
    }
    fn alla(&self) -> Vec<Roll> { self.man.iter().chain(&self.kvinna).map(|x| x.0).collect() }
}
fn pronomen(w: &str) -> bool { matches!(w, "han" | "hon" | "honom" | "henne") }

/// händelserna i en sats: (roll, slag, regel)
fn handelser(o: &[String], n: &[(usize, Roll)], fokus: &Fokus, lage: &HashMap<Roll, Lage>) -> Vec<(Roll, Slag, &'static str)> {
    let mut ut: Vec<(Roll, Slag, &'static str)> = vec![];
    // två män i samma sats ("Han … till honom … dödade honom", 2 Sam 23:21; "han … hans ansikte, så att han dog", 2 Kung 8:15):
    // pronomenen säger inte vem – ingen gissning (utom i fängelset, där den fängslade är den som avses)
    let tva_man = (o.iter().any(|w| w == "han") && o.iter().any(|w| w == "honom" || w == "hans")) || o.iter().filter(|w| *w == "han").count() > 1;
    let tva_kvinnor = (o.iter().any(|w| w == "hon") && o.iter().any(|w| w == "henne" || w == "hennes")) || o.iter().filter(|w| *w == "hon").count() > 1;
    let entydig = |p: &str| if matches!(p, "hon" | "henne") { !tva_kvinnor } else { !tva_man };
    let fangslade: Vec<Roll> = fokus.alla().into_iter().rev().filter(|r| matches!(lage.get(r), Some(l) if l.slag == Slag::Fangslad)).collect();
    // 1. fängelset
    if let Some(fi) = o.iter().position(|w| w.starts_with("fängelse")) {
        let ut_ur = o.iter().any(|w| UT_UR_FANGELSE.contains(&w.as_str())) || (fi > 0 && o[fi - 1] == "från");
        if ut_ur {
            let mut m: Vec<Roll> = n.iter().map(|x| x.1).collect();
            if m.is_empty() { if let Some(p) = o.iter().find(|w| matches!(w.as_str(), "honom" | "henne")) { m.extend(fokus.vem(p, &[])); } }
            if m.is_empty() { m.extend(fangslade.first().copied()); }
            for r in m { ut.push((r, Slag::Fri, "ut ur fängelset")); }
        } else if let Some(vi) = o[..fi].iter().rposition(|w| IN_I_FANGELSE.contains(&w.as_str())) {
            let fore: Vec<&(usize, Roll)> = n.iter().filter(|(i, _)| *i < vi && vi - *i <= 5).collect();
            if let Some(p) = o.get(vi + 1).filter(|w| matches!(w.as_str(), "honom" | "henne")) {
                // "Asa … satte honom i fängelse": den som sätts är "honom" – senast nämnde, inte den som gör det
                let utom: Vec<Roll> = n.iter().filter(|(i, _)| *i < vi).map(|x| x.1).collect();
                if let Some(r) = fokus.vem(p, &utom).filter(|_| entydig(p)) { ut.push((r, Slag::Fangslad, "pronomen: satte honom i fängelse")); }
            } else if let Some(&(_, r)) = n.iter().find(|(i, _)| *i == vi + 1 && vi > 0 && o[vi - 1] == "så") {
                // omvänd ordföljd: "Så förvarades Petrus i fängelset" (Apg 12:5)
                ut.push((r, Slag::Fangslad, "så + fängelseverb + namnet"));
            } else if let Some(&&(i0, r0)) = fore.last() {
                // namnet närmast före fängelseverbet och de som är bundna till det med "och", utom den som låter göra det
                let mut valda = vec![(i0, r0)];
                let mut j = fore.len() - 1;
                while j > 0 && o.get(fore[j].0.saturating_sub(1)).map(|s| s == "och").unwrap_or(false) { j -= 1; valda.push(*fore[j]); }
                for (i, r) in valda {
                    if o[i + 1..(i + 4).min(fi)].iter().any(|w| matches!(w.as_str(), "lät" | "låtit" | "befallde" | "skickade" | "sände" | "sänt")) { continue; }
                    ut.push((r, Slag::Fangslad, "namnet före fängelseverbet"));
                }
            } else if vi > 0 && matches!(o[vi - 1].as_str(), "han" | "hon") {
                if let Some(r) = fokus.vem(&o[vi - 1], &[]).filter(|_| entydig(&o[vi - 1])) { ut.push((r, Slag::Fangslad, "pronomen: han sattes i fängelse")); }
            }
        }
    }
    // 2. den fängslade går ut ("Petrus gick ut och följde honom")
    for i in 0..o.len().saturating_sub(1) {
        // "Petrus gick ut" och "Så gick Petrus ut" (Apg 12:9): namnet före verbet eller mellan verbet och "ut"
        let mellan = n.iter().find(|(j, _)| *j == i + 1).map(|x| x.1).filter(|_| o.get(i + 2).map(|w| w == "ut").unwrap_or(false));
        if GICK_UT.contains(&o[i].as_str()) && (o[i + 1] == "ut" || mellan.is_some()) {
            let r = mellan.or_else(|| n.iter().filter(|(j, _)| *j < i && i - *j <= 2).map(|x| x.1).last()).or_else(|| if i > 0 && pronomen(&o[i - 1]) { fokus.vem(&o[i - 1], &[]) } else { None });
            if let Some(r) = r.filter(|r| fangslade.contains(r)) { ut.push((r, Slag::Fri, "den fängslade gick ut")); }
        }
    }
    // 3. döden, den döde som subjekt ("Mose dog", "han dog", "gav upp andan")
    let langd = o.windows(3).any(|w| w[0] == "i" && w[1] == "hans" && w[2] == "ställe");
    let mut dog_vid: Vec<usize> = o.iter().enumerate().filter(|(_, w)| DOG.contains(&w.as_str())).map(|(i, _)| i).collect();
    dog_vid.extend(o.windows(3).enumerate().filter(|(_, w)| w[0] == "gav" && w[1] == GAV_UPP_ANDAN.0 && w[2] == GAV_UPP_ANDAN.1).map(|(i, _)| i));
    let andan: Vec<usize> = o.windows(3).enumerate().filter(|(_, w)| w[0] == "gav" && w[1] == GAV_UPP_ANDAN.0 && w[2] == GAV_UPP_ANDAN.1).map(|(i, _)| i).collect();
    for di in dog_vid {
        if langd { continue; }
        // "ropade Jesus med hög röst och gav upp andan" (Mark 15:37): hela satsen före, om bara ett namn står där
        let fonster = if andan.contains(&di) { 8 } else { 3 };
        let fore: Vec<&(usize, Roll)> = n.iter().filter(|(i, _)| *i < di && di - *i <= fonster).collect();
        if andan.contains(&di) && fore.len() > 1 { continue; }
        if let Some(&&(i, r)) = fore.last() {
            if !o[i + 1..di].iter().any(|w| matches!(w.as_str(), "han" | "hon" | "de" | "den" | "det" | "som")) { ut.push((r, Slag::Dod, if andan.contains(&di) { "gav upp andan" } else { "namnet före dödsordet" })); }
        } else if di > 0 && matches!(o[di - 1].as_str(), "han" | "hon") {
            if let Some(r) = fokus.vem(&o[di - 1], &[]).filter(|_| entydig(&o[di - 1])) { ut.push((r, Slag::Dod, "pronomen: han dog")); }
        }
    }
    // 4. döden, den döde som objekt ("han dödade Jakob", "lät halshugga Johannes", "halshögg honom i fängelset")
    for (di, w) in o.iter().enumerate() {
        if !DODADE.contains(&w.as_str()) { continue; }
        let grundform = BARA_EFTER_LAT.contains(&w.as_str());
        if grundform && (di == 0 || o[di - 1] != "lät") { continue; }
        if let Some(p) = o.get(di + 1).filter(|p| matches!(p.as_str(), "honom" | "henne")) {
            // ett pronomen som objekt: i fängelset helst den fängslade, annars senast nämnda utom den som gör det
            let utom: Vec<Roll> = n.iter().filter(|(i, _)| *i < di).map(|x| x.1).collect();
            let r = if o.iter().any(|w| w.starts_with("fängelse")) { fangslade.first().copied() } else { None }.or_else(|| fokus.vem(p, &utom).filter(|_| entydig(p)));
            if let Some(r) = r { ut.push((r, Slag::Dod, "pronomen: dödade honom")); }
        } else if di > 0 && matches!(o[di - 1].as_str(), "han" | "hon" | "de" | "lät") {
            // omvänd ordföljd ("Så dödade Joab … Abner") ger aldrig den som dödar
            if let Some(&(_, r)) = n.iter().find(|(i, _)| *i > di && *i <= di + 2) { ut.push((r, Slag::Dod, "namnet efter dödaverbet")); }
        }
    }
    // 5. liv igen – bara för den som är död ("när Jesus hade uppstått")
    if o.iter().any(|w| LEVANDE.contains(&w.as_str())) {
        // bara namn på någon som är död ("… visade han sig för Maria Magdalena": hon är inte den som uppstod)
        let mut m: Vec<Roll> = n.iter().map(|x| x.1).filter(|r| matches!(lage.get(r), Some(l) if l.slag == Slag::Dod)).collect();
        // "När han hade uppstått" (Mark 16:9): "han" kan bara vara någon som är död – den senast nämnda döda av rätt kön
        if m.is_empty() { if let Some(p) = o.iter().find(|w| pronomen(w)) { let man = !matches!(p.as_str(), "hon" | "henne"); m.extend(fokus.alla().into_iter().rev().find(|r| kvinna(*r) != man && matches!(lage.get(r), Some(l) if l.slag == Slag::Dod))); } }
        for r in m { if matches!(lage.get(&r), Some(l) if l.slag == Slag::Dod) { ut.push((r, Slag::Levande, "uppstod")); } }
    }
    ut
}

/// resorna i en sats: (roll, platsen, regel). Målet är en plats som bibeldatan har i versen, efter "till" (eller "in i"),
/// högst sju ord efter verbet och före nästa sats; platsen efter "från" är varifrån, inte vart. Den som går: namnet strax före
/// verbet (och de som är bundna till det med "och"), namnet direkt efter verbet i omvänd ordföljd ("Så gick Petrus"), eller
/// ett entydigt pronomen ("gick han ner till Kapernaum"). "de" och "vi" säger inte vilka – ingen gissning.
fn resor(o: &[String], n: &[(usize, Roll)], fokus: &Fokus, platser: &[(Vec<String>, Plats)], okand: bool) -> Vec<(Roll, Plats, &'static str)> {
    let mut ut: Vec<(Roll, Plats, &'static str)> = vec![];
    // ett namn som är en plats i versen är ingen person ("från Betel gick den till Lus", Jos 16:2)
    let n: Vec<(usize, Roll)> = n.iter().copied().filter(|(i, _)| !platser.iter().any(|(pw, _)| o[*i..].starts_with(pw))).collect();
    let n = &n[..];
    // två män: "han" och "honom" i samma sats. "han, han och hans mor" (Joh 2:12) är samma man
    let tva_man = o.iter().any(|w| w == "han") && o.iter().any(|w| w == "honom");
    for vi in 0..o.len() {
        if !RESA.contains(&o[vi].as_str()) || (vi > 0 && o[vi - 1] == "att") { continue; }
        // målet
        let mut mal: Option<Plats> = None;
        let mut j = vi + 1;
        while j < o.len() && j <= vi + 12 {
            let w = o[j].as_str();
            if (STOPP.contains(&w) && j > vi + 1) || NEJ.contains(&w) { break; }
            let till = TILL.contains(&w) || (w == "i" && o[j - 1] == "in");
            if till {
                for k in j + 1..(j + 6).min(o.len()) {
                    if k > j + 1 && !FORE_PLATS.contains(&o[k - 1].as_str()) { break; }
                    if let Some((_, p)) = platser.iter().find(|(pw, _)| k + pw.len() <= o.len() && o[k..k + pw.len()] == pw[..]) { mal = Some(p.clone()); break; }
                }
                if let Some(m) = mal.clone() {
                    // en apposition efter målet pekar ut en stad i landet: "till Judeen, till Davids stad, som heter Betlehem"
                    if m.typ != "City" {
                        if let Some(j2) = (j + 2..(j + 4).min(o.len())).find(|&x| o[x] == "till") {
                            for k in j2 + 1..(j2 + 6).min(o.len()) {
                                if k > j2 + 1 && !FORE_PLATS.contains(&o[k - 1].as_str()) { break; }
                                if let Some((_, p)) = platser.iter().find(|(pw, pp)| k + pw.len() <= o.len() && o[k..k + pw.len()] == pw[..] && pp.typ == "City") { mal = Some(p.clone()); break; }
                            }
                        }
                    }
                    break;
                }
            }
            j += 1;
        }
        let Some(mal) = mal else { continue };
        // den som går
        let mut vem: Vec<(Roll, &'static str)> = vec![];
        // rak ordföljd med något före verbet ("Efter detta gick han", Joh 2:12): verbet står inte direkt efter ett subjekt
        let inledd = vi == 0 || INLEDNING.contains(&o[vi - 1].as_str()) || !(n.iter().any(|(i, _)| *i + 1 == vi) || matches!(o[vi - 1].as_str(), "han" | "hon" | "de" | "vi" | "jag" | "du" | "ni" | "som" | "det" | "den"));
        let efter = (vi + 1..(vi + 4).min(o.len())).find(|&x| !MELLAN_VERB_NAMN.contains(&o[x].as_str())).unwrap_or(vi + 1);
        if let Some(&(_, r)) = n.iter().find(|(i, _)| *i == efter).filter(|_| inledd) {
            vem.push((r, "verb + namnet (omvänd ordföljd)"));
        } else if o.get(vi + 1).map(|w| w == "han" || w == "hon").unwrap_or(false) && inledd {
            // efter en bisats med ett enda namn som subjekt är "han" det namnet: "Då nu Jesus hörde, att Johannes …, vände han"
            let bisats = BISATS.contains(&o[0].as_str()) && n.first().map(|(i, r)| *i <= 2 && kvinna(*r) == (o[vi + 1] == "hon")).unwrap_or(false);
            if bisats { vem.push((n[0].1, "bisatsens subjekt: när Jesus hörde …, vände han")); }
            else if !tva_man && !okand { if let Some(r) = fokus.vem(&o[vi + 1], &[]) { vem.push((r, "pronomen: gick han till")); } }
        } else if o.get(vi + 1).map(|w| matches!(w.as_str(), "han" | "hon" | "de" | "vi")).unwrap_or(false) {
            // subjektet står efter verbet och är ett pronomen som inte säger vem ("ryktet om Salomo, kom hon")
        } else {
            let fore: Vec<&(usize, Roll)> = n.iter().filter(|(i, _)| *i < vi && vi - *i <= 3).collect();
            if let Some(&&(i0, r0)) = fore.last().filter(|_| o[vi - 1] != "och") {
                let mellan = &o[i0 + 1..vi];
                if i0 > 0 && PREPOSITION.contains(&o[i0 - 1].as_str()) {} else if !mellan.iter().any(|w| matches!(w.as_str(), "han" | "hon" | "de" | "den" | "det" | "som" | "vi" | "dem" | "honom" | "henne") || INTE_SJALV.contains(&w.as_str())) {
                    vem.push((r0, "namnet före verbet"));
                    let mut k = fore.len() - 1;
                    while k > 0 && o.get(fore[k].0.saturating_sub(1)).map(|s| s == "och").unwrap_or(false) { k -= 1; vem.push((fore[k].1, "namnet före verbet (och)")); }
                }
            } else if vi > 0 && matches!(o[vi - 1].as_str(), "han" | "hon") && !tva_man && !okand {
                if let Some(r) = fokus.vem(&o[vi - 1], &[]) { vem.push((r, "pronomen: han gick till")); }
            } else if vi > 0 && o[vi - 1] == "och" && !o.iter().any(|w| matches!(w.as_str(), "de" | "vi" | "dem")) {
                // samma subjekt som satsens första verb: "Då steg han upp, tog barnet … och drog bort till Egypten" (Matt 2:14) –
                // bara när satsen har ett enda subjekt: ett pronomen och inga namn, eller ett namn och inget pronomen
                let pron: Vec<&String> = o[..vi].iter().filter(|w| matches!(w.as_str(), "han" | "hon")).collect();
                let namn_fore: Vec<Roll> = n.iter().filter(|(i, _)| *i < vi).map(|x| x.1).collect();
                if pron.len() == 1 && namn_fore.is_empty() && !tva_man && !okand { if let Some(r) = fokus.vem(pron[0], &[]) { vem.push((r, "samma subjekt: … och drog till")); } }
                else if pron.is_empty() && namn_fore.len() == 1 && n.first().map(|x| x.0 <= 2).unwrap_or(false) { vem.push((namn_fore[0], "samma subjekt: namnet först i satsen")); }
            }
        }
        for (r, regel) in vem { if !ut.iter().any(|x| x.0 == r) { ut.push((r, mal.clone(), regel)); } }
    }
    ut
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").expect("verser.tsv");
    let mut bocker: Vec<String> = vec![];
    for l in verser.lines() { let b = l.split('\t').next().unwrap_or(""); if !b.is_empty() && !bocker.iter().any(|x| x == b) { bocker.push(b.to_string()); } }
    let start = std::time::Instant::now();
    let mut identitet: HashMap<(String, u32, u32, String), Vec<String>> = HashMap::new();
    for l in std::fs::read_to_string("ut/lage/vers_personer.tsv").unwrap_or_default().lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() == 5 { identitet.entry((c[0].into(), c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0), c[3].into())).or_default().push(c[4].into()); }
    }
    let mut identitet_namn: HashMap<(String, u32, u32), Vec<String>> = HashMap::new();
    for (b, k, v, n) in identitet.keys() { identitet_namn.entry((b.clone(), *k, *v)).or_default().push(n.clone()); }
    let mut vers_platser: HashMap<(String, u32, u32), Vec<(Vec<String>, Plats)>> = HashMap::new();
    for l in std::fs::read_to_string("ut/lage/vers_platser.tsv").unwrap_or_default().lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() != 8 { continue; }
        let p = Plats { namn: c[4].into(), typ: c[5].into(), lat: c[6].parse().unwrap_or(0.0), lon: c[7].parse().unwrap_or(0.0) };
        let e = vers_platser.entry((c[0].into(), c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0))).or_default();
        e.push((ord(c[3]), p));
        e.sort_by_key(|x| std::cmp::Reverse(x.0.len()));
    }
    let mut platser: HashMap<String, Plats> = HashMap::new();
    for l in std::fs::read_to_string("ut/lage/platser.tsv").unwrap_or_default().lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() == 4 { platser.insert(c[0].into(), Plats { namn: c[0].into(), typ: c[1].into(), lat: c[2].parse().unwrap_or(0.0), lon: c[3].parse().unwrap_or(0.0) }); }
    }
    let tom: Vec<(Vec<String>, Plats)> = vec![];
    let mut alla_r: Vec<(String, u32, u32, Roll, Plats, &'static str)> = vec![];
    // resorna mot planens ort i versen efter: samma, nära, emot, osäker, ingen, okänd ort, ny resa
    let mut mot_planen: BTreeMap<&'static str, usize> = BTreeMap::new();
    let textslag = std::fs::read_to_string("../design/textslag.rs").unwrap_or_default();
    let berattande = |b: &str| ["Berattelse", "Evangelium", "Lag"].iter().any(|s| textslag.contains(&format!("(\"{b}\", {s})")));
    let mut forslag: Vec<[String; 6]> = vec![]; // scen, roll, förslag, först nämnd, kvitto (regel), kan förklaras av
    let mut alla_h: Vec<(String, u32, u32, Roll, Slag, &'static str)> = vec![];
    for bok in &bocker {
        if let Some(v) = a.first() { if v != bok { continue; } }
        if !berattande(bok) { continue; }
        let Ok(takter) = spel::las::takter(bok, (0, 0), (u32::MAX, u32::MAX)) else { continue };
        let plan = spel::las::plan(bok);
        let mut lage: HashMap<Roll, Lage> = HashMap::new();
        let mut fokus = Fokus::default();
        let mut var: HashMap<Roll, Var> = HashMap::new();
        // en resa i scenens sista vers gäller nästa scens ort
        let mut fran_forra: Vec<(Roll, Plats, String, &'static str)> = vec![];
        let starter: Vec<usize> = (0..takter.len()).filter(|&k| k == 0 || matches!(takter[k].handlingar.first(), Some(H::Plats(_)))).collect();
        for (si, &k) in starter.iter().enumerate() {
            let slut = starter.get(si + 1).copied().unwrap_or(takter.len());
            let scen: &[Takt] = &takter[k..slut];
            let i_bild: Vec<Roll> = spel::regi::scenens_roller(&takter, k).into_iter().filter(|r| person(r.info())).collect();
            let ref_ = format!("{} {}:{}–{}:{}", bok, scen[0].kap, scen[0].vers, scen[scen.len() - 1].kap, scen[scen.len() - 1].vers);
            let berattelse: String = scen.iter().flat_map(|t| t.delar.iter().filter(|d| !d.tal).map(|d| d.text.to_lowercase())).collect::<Vec<_>>().join(" ");
            let tillbaka = TILLBAKA.iter().any(|s| berattelse.contains(s)) || berattelse.split(|c| c == '.' || c == ';').any(|s| { let s = s.trim_start(); s.starts_with("för ") && s.contains(" hade ") });
            // hela ord: "syn" står också i "synder" (Mark 2:15)
            let hela = |s: &str| { let b = format!(" {} ", ord(&berattelse).join(" ")); b.contains(&format!(" {s} ")) };
            let syn = SYN.iter().any(|s| hela(s));
            let kropp = KROPP.iter().any(|s| hela(s));
            let i_fangelset = scen.iter().any(|t| plan.get(&(t.kap, t.vers)).map(|p| { let s = p.plats.to_lowercase(); s.contains("fang") || s.contains("fäng") || s.contains("vaktgard") }).unwrap_or(false));
            let fore = lage.clone();
            let var_fore = var.clone();
            // scenens ort vers för vers: (platsen om bibeldatan känner den, säker, texten i planen)
            let ort_i = |t: &Takt| -> (Option<Plats>, bool, String) {
                let o = plan.get(&(t.kap, t.vers)).map(|p| p.ort.clone()).unwrap_or_default();
                let osaker = o.starts_with('?');
                let namn = o.trim_start_matches('?').to_string();
                (platser.get(&namn).cloned(), !osaker && !namn.is_empty(), namn)
            };
            let mut resor_i_scen: Vec<(usize, Roll, Plats, String, &'static str)> = fran_forra.drain(..).map(|(r, p, k, g)| (usize::MAX, r, p, k, g)).collect();
            let mut namnda_i_scen: Vec<Roll> = vec![];
            let mut redan: HashMap<Roll, Lage> = HashMap::new();
            for (ti, t) in scen.iter().enumerate() {
                fokus.nu += 1;
                let (ort_nu, ort_saker, _) = ort_i(t);
                let mut reste: Vec<Roll> = vec![];
                // personer i versen enligt bibeldatan som saknar roll gör pronomenen tvetydiga
                let roller_i_versen: Vec<String> = t.delar.iter().flat_map(|d| namnda(&ord(&d.text), &t.namn)).map(|x| x.1.info().namn.to_string()).collect();
                fokus.okand = identitet_namn.get(&(bok.clone(), t.kap, t.vers)).map(|ns| ns.iter().any(|n| !roller_i_versen.iter().any(|r| r == n || r.starts_with(&format!("{n} "))))).unwrap_or(false);
                for d in t.delar.iter().filter(|d| !d.tal) {
                    for sats in d.text.split(|c| c == '.' || c == ';' || c == '!' || c == '?') {
                        let o = ord(sats);
                        if o.is_empty() { continue; }
                        let n = namnda(&o, &t.namn);
                        let kvitto = format!("{bok} {}:{}", t.kap, t.vers);
                        let hade = o.iter().any(|w| w == "hade");
                        for (r, slag, regel) in handelser(&o, &n, &fokus, &lage) {
                            alla_h.push((bok.clone(), t.kap, t.vers, r, slag, regel));
                            let vem = identitet.get(&(bok.clone(), t.kap, t.vers, r.info().namn.to_string())).cloned().unwrap_or_default();
                            match slag {
                                Slag::Fangslad | Slag::Dod => { let l = Lage { slag, kvitto: kvitto.clone(), vem, regel }; if hade { redan.insert(r, l.clone()); } lage.insert(r, l); }
                                Slag::Fri => { if matches!(lage.get(&r), Some(l) if l.slag == Slag::Fangslad) { lage.remove(&r); } redan.remove(&r); }
                                Slag::Levande => { lage.remove(&r); redan.remove(&r); }
                            }
                        }
                        let vp = vers_platser.get(&(bok.clone(), t.kap, t.vers)).unwrap_or(&tom);
                        // en okänd person i satsen ("etiopiern Sera … och han kom till Maresa", 2 Krön 14:9): ord med stor bokstav,
                        // inte först i satsen, som varken är en roll, en plats eller Gud – då pekar inget pronomen ut någon
                        let kanda: Vec<&String> = n.iter().map(|(i, _)| &o[*i]).collect();
                        let okand_i_satsen = sats.split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| !w.is_empty()).skip(1).any(|w| {
                            if !w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) { return false; }
                            let l = w.to_lowercase();
                            !INTE_PERSON.contains(&l.as_str()) && !kanda.iter().any(|k| **k == l || format!("{k}s") == l) && !vp.iter().any(|(pw, _)| pw.contains(&l))
                        });
                        for (r, p, regel) in resor(&o, &n, &fokus, vp, okand_i_satsen || fokus.okand) {
                            alla_r.push((bok.clone(), t.kap, t.vers, r, p.clone(), regel));
                            var.insert(r, Var { plats: p.clone(), kvitto: kvitto.clone(), kap: t.kap, regel });
                            resor_i_scen.push((ti, r, p, kvitto.clone(), regel));
                            reste.push(r);
                        }
                        for (_, r) in &n {
                            fokus.se(*r);
                            if !namnda_i_scen.contains(r) { namnda_i_scen.push(*r); }
                            // nämnd av berättaren i en vers med säker ort: där är personen nu (utom den som just reste)
                            if let (Some(p), true) = (&ort_nu, ort_saker) { if !reste.contains(r) { var.insert(*r, Var { plats: p.clone(), kvitto: kvitto.clone(), kap: t.kap, regel: "nämnd i scenen, orten säker" }); } }
                        }
                    }
                }
            }
            // resorna: orten efter resan
            let mut sagt: Vec<String> = vec![];
            for (ti, r, p, kv, regel) in &resor_i_scen {
                if !i_bild.contains(r) { continue; }
                let (fran, efter) = if *ti == usize::MAX { (0, &scen[..]) } else { (*ti + 1, &scen[(*ti + 1).min(scen.len())..]) };
                let Some(t2) = efter.first() else { if *ti != usize::MAX { fran_forra.push((*r, p.clone(), kv.clone(), *regel)); } continue };
                if sagt.contains(&p.namn) { continue; }
                // reser personen vidare redan i nästa vers ("Jakob begav sig till Suckot" … "kom Jakob till Sikem"), gäller den resan
                let nasta = if *ti == usize::MAX { 0 } else { *ti + 1 };
                if resor_i_scen.iter().any(|x| x.0 == nasta && x.1 == *r && x.0 != usize::MAX) { continue; }
                let (ort, saker, text) = ort_i(t2);
                let del = format!("{} {}:{}–{}:{}", bok, scen[fran].kap, scen[fran].vers, scen[scen.len() - 1].kap, scen[scen.len() - 1].vers);
                // nästa vers berättar själv om en ny resa ("förde honom till Antiokia", Apg 11:26) – den bestämmer, inte vår
                let till_plats = |t: &Takt| { let o: Vec<String> = t.delar.iter().filter(|d| !d.tal).flat_map(|d| ord(&d.text)).collect(); let vp = vers_platser.get(&(bok.clone(), t.kap, t.vers)).unwrap_or(&tom); (1..o.len()).any(|i| o[i - 1] == "till" && vp.iter().any(|(pw, _)| o[i..].starts_with(pw))) };
                let slag: &'static str = if till_plats(t2) { "ny resa i versen efter" } else if text.is_empty() { "planen har ingen ort" } else if !saker { "planens ort osäker" } else if text == p.namn { "samma ort" } else if let Some(o) = &ort { if o.emot(p) { "orten säger emot" } else { "nära (inom avståndet)" } } else { "planens ort okänd för bibeldatan" };
                *mot_planen.entry(slag).or_default() += 1;
                if till_plats(t2) { continue; }
                // nämns resenären inte mer i scenen handlar scenen om andra: då är förslaget om personen, inte om orten
                let namnd_sen = efter.iter().any(|t| t.delar.iter().filter(|d| !d.tal).any(|d| namnda(&ord(&d.text), &t.namn).iter().any(|(_, x)| x == r)));
                if !namnd_sen {
                    if let (Some(o), true) = (&ort, saker) { if o.emot(p) { forslag.push([del, r.info().namn.to_string(), format!("i bild i {} fast hen just gick till {}", o.namn, p.namn), "nämns inte mer i scenen".into(), format!("{kv} ({regel}), {:.0} km", o.km(p)), String::new()]); } }
                    continue;
                }
                let namn = r.info().namn.to_string();
                if !saker && text != p.namn && !ort.as_ref().map(|o| !o.emot(p)).unwrap_or(false) {
                    let nu = if text.is_empty() { "ingen ort".to_string() } else { format!("osäker: {text}") };
                    forslag.push([del, namn, format!("orten kan vara {} (planen: {nu})", p.namn), format!("{}:{}", t2.kap, t2.vers), format!("{kv} ({regel})"), "planens ort saknas eller är osäker".into()]);
                    sagt.push(p.namn.clone());
                } else if let (Some(o), true) = (&ort, saker) {
                    // texten säger att personen just kom hit – planens ort (som kan ha följt med från en tidigare ruta) är troligen fel
                    if o.emot(p) { forslag.push([del, namn, format!("orten kan vara {} (planen: {})", p.namn, o.namn), format!("{}:{}", t2.kap, t2.vers), format!("{kv} ({regel}), {:.0} km isär", o.km(p)), "planens ort är säker – granska".into()]); sagt.push(p.namn.clone()); }
                }
            }
            // personer i bild på en annan ort än dit de senast gick (och som inte nämns här – då säger texten att de är här)
            if let (Some(ort), true, _) = scen.first().map(|t| ort_i(t)).unwrap_or((None, false, String::new())) {
                for r in &i_bild {
                    if namnda_i_scen.contains(r) || resor_i_scen.iter().any(|x| x.1 == *r) { continue; }
                    // scenen berättar om en resa som verktyget inte förstod vems ("Han kom ner till Caesarea … for sedan ner till Antiokia", Apg 18:22) – kanske hans
                    if ord(&berattelse).iter().any(|w| RESA.contains(&w.as_str())) && ord(&berattelse).iter().any(|w| w == "till") { continue; }
                    let Some(v) = var_fore.get(r) else { continue };
                    if v.regel == "nämnd i scenen, orten säker" || scen[0].kap > v.kap + 1 || !v.plats.emot(&ort) { continue; }
                    if fore.get(r).map(|l| l.slag == Slag::Dod).unwrap_or(false) { continue; }
                    forslag.push([ref_.clone(), r.info().namn.to_string(), format!("i bild i {} fast hen senast gick till {}", ort.namn, v.plats.namn), "nämns inte – bara i scenplanen".into(), format!("{} ({}), {:.0} km", v.kvitto, v.regel, ort.km(&v.plats)), String::new()]);
                }
            }
            for r in &i_bild {
                let namn = r.info().namn.to_string();
                let forst = scen.iter().find(|t| t.delar.iter().any(|d| namnda(&ord(&d.text), &t.namn).iter().any(|(_, x)| x == r))).map(|t| format!("{}:{}", t.kap, t.vers)).unwrap_or_else(|| "nämns inte – bara i scenplanen".into());
                let i_scen: Vec<String> = scen.iter().flat_map(|t| identitet.get(&(bok.clone(), t.kap, t.vers, namn.clone())).cloned().unwrap_or_default()).collect();
                let l = fore.get(r).cloned().or_else(|| redan.get(r).cloned()).filter(|l| l.vem.is_empty() || i_scen.is_empty() || i_scen.iter().any(|x| l.vem.contains(x)));
                if let Some(l) = l {
                    if l.slag == Slag::Fangslad && i_fangelset { continue; }
                    let mut forklaring: Vec<&str> = vec![];
                    if tillbaka { forklaring.push("tillbakablick?"); }
                    if syn { forklaring.push("syn?"); }
                    if kropp && l.slag == Slag::Dod { forklaring.push("kroppen?"); }
                    let s = if l.slag == Slag::Dod { "i bild fast död" } else { "i bild fast i fängelse" };
                    forslag.push([ref_.clone(), namn.clone(), s.into(), forst, format!("{} ({})", l.kvitto, l.regel), forklaring.join(", ")]);
                    continue;
                }
                let talar = scen.iter().any(|t| t.delar.iter().any(|d| d.tal && d.vem == namn));
                let i_plan = scen.iter().any(|t| plan.get(&(t.kap, t.vers)).map(|p| p.figurer.iter().any(|f| *f == namn)).unwrap_or(false));
                let i_berattelse = scen.iter().any(|t| t.delar.iter().filter(|d| !d.tal).any(|d| d.text.split(|c| c == '.' || c == ';' || c == ':').filter(|s| { let s = s.to_lowercase(); !(s.contains("skrivet") || s.contains("har sagt") || s.contains("sagt genom")) }).any(|s| namnda(&ord(s), &t.namn).iter().any(|(_, x)| x == r))));
                let i_tal = scen.iter().any(|t| t.delar.iter().filter(|d| d.tal).any(|d| namnda(&ord(&d.text), &t.namn).iter().any(|(_, x)| x == r)));
                if !talar && !i_plan && !i_berattelse && i_tal { forslag.push([ref_.clone(), namn.clone(), "i bild fast bara nämnd".into(), forst, "nämns bara i repliker eller citat".into(), String::new()]); }
            }
        }
    }
    // ---- facit ----
    let mut krav = (0, 0);
    let mut mal = (0, 0);
    let mut facit_rader: Vec<String> = vec![];
    for (vers, roll, vantat, ar_krav) in FACIT {
        let (b, kv) = vers.split_once(' ').unwrap_or(("", ""));
        if let Some(v) = a.first() { if v != b { continue; } }
        let (k, v) = kv.split_once(':').unwrap_or(("0", "0"));
        let (k, v): (u32, u32) = (k.parse().unwrap_or(0), v.parse().unwrap_or(0));
        let fick: Vec<&str> = alla_h.iter().filter(|h| h.0 == b && h.1 == k && h.2 == v && h.3.info().namn == *roll).map(|h| h.4.ord()).collect();
        let ok = if *vantat == "ingen" { fick.is_empty() } else { fick.contains(vantat) };
        let r = if *ar_krav { &mut krav } else { &mut mal };
        r.1 += 1; if ok { r.0 += 1; }
        facit_rader.push(format!("| {vers} | {roll} | {vantat} | {} | {} | {} |", if fick.is_empty() { "ingen".to_string() } else { fick.join(", ") }, if *ar_krav { "krav" } else { "mål" }, if ok { "✓" } else { "✗" }));
    }
    let mut krav_r = (0, 0);
    let mut mal_r = (0, 0);
    for (vers, roll, vantat, ar_krav) in FACIT_RESOR {
        let (b, kv) = vers.split_once(' ').unwrap_or(("", ""));
        if let Some(v) = a.first() { if v != b { continue; } }
        let (k, v) = kv.split_once(':').unwrap_or(("0", "0"));
        let (k, v): (u32, u32) = (k.parse().unwrap_or(0), v.parse().unwrap_or(0));
        let fick: Vec<String> = alla_r.iter().filter(|h| h.0 == b && h.1 == k && h.2 == v && h.3.info().namn == *roll).map(|h| h.4.namn.clone()).collect();
        let ok = if *vantat == "ingen" { fick.is_empty() } else { fick.iter().any(|x| x == vantat) };
        let r = if *ar_krav { &mut krav_r } else { &mut mal_r };
        r.1 += 1; if ok { r.0 += 1; }
        facit_rader.push(format!("| {vers} | {roll} | gick till {vantat} | {} | {} | {} |", if fick.is_empty() { "ingen".to_string() } else { fick.join(", ") }, if *ar_krav { "krav" } else { "mål" }, if ok { "✓" } else { "✗" }));
    }
    krav.0 += krav_r.0; krav.1 += krav_r.1; mal.0 += mal_r.0; mal.1 += mal_r.1;
    let mut rtsv = String::from("bok\tkap\tvers\troll\tgick till\tsort\tregel\n");
    for h in &alla_r { rtsv.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n", h.0, h.1, h.2, h.3.info().namn, h.4.namn, h.4.typ, h.5)); }
    std::fs::create_dir_all("ut/lage").unwrap();
    std::fs::write("ut/lage/resor.tsv", &rtsv).unwrap();
    // ---- ut ----
    std::fs::create_dir_all("ut/lage").unwrap();
    let mut tsv = String::from("scen\troll\tförslag\tförst nämnd\tkvitto (regel)\tkan förklaras av\tstatus\n");
    for f in &forslag { tsv.push_str(&format!("{}\tFörslag\n", f.join("\t"))); }
    std::fs::write("ut/lage/forslag.tsv", &tsv).unwrap();
    let mut htsv = String::from("bok\tkap\tvers\troll\thändelse\tregel\n");
    for h in &alla_h { htsv.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\n", h.0, h.1, h.2, h.3.info().namn, h.4.ord(), h.5)); }
    std::fs::write("ut/lage/handelser.tsv", &htsv).unwrap();
    let mut per: BTreeMap<String, usize> = BTreeMap::new();
    for f in &forslag { let s = if f[2].starts_with("orten kan vara") { format!("orten kan vara en annan ({})", f[5]) } else if f[2].starts_with("i bild i ") { "i bild på en annan ort än dit hen gick".to_string() } else { f[2].clone() }; *per.entry(s).or_default() += 1; }
    let mut md = format!("# Läget över tiden – förslag\n\nGENERATED by examples/lage.rs, reglerna i design/lage.rs. **Bara förslag:** spelet ändras inte förrän ett förslag är bekräftat. Ingen verstext.\n\n{} händelser (ut/lage/handelser.tsv), {} resor (ut/lage/resor.tsv: vem gick vart), {} förslag. Facit: krav {}/{}, mål {}/{}.\n\n| förslag | antal |\n|---|---|\n", alla_h.len(), alla_r.len(), forslag.len(), krav.0, krav.1, mal.0, mal.1);
    for (s, n) in &per { md.push_str(&format!("| {s} | {n} |\n")); }
    md.push_str("\n## Resorna mot planens ort (versen efter resan)\n\n| | antal |\n|---|---|\n");
    for (s, n) in &mot_planen { md.push_str(&format!("| {s} | {n} |\n")); }
    md.push_str("\n## Förslagen\n\n| scen | roll | förslag | först nämnd | kvitto (regel) | kan förklaras av |\n|---|---|---|---|---|---|\n");
    for f in &forslag { md.push_str(&format!("| {} |\n", f.join(" | "))); }
    md.push_str(&format!("\n## Facit (design/lage.rs)\n\n| vers | roll | väntat | fick | | |\n|---|---|---|---|---|---|\n{}\n", facit_rader.join("\n")));
    std::fs::write("ut/lage/FORSLAG.md", &md).unwrap();
    println!("läget: {} händelser, {} resor, {} förslag på {:.1} s – facit krav {}/{}, mål {}/{} → ut/lage/FORSLAG.md", alla_h.len(), alla_r.len(), forslag.len(), start.elapsed().as_secs_f64(), krav.0, krav.1, mal.0, mal.1);
    if a.is_empty() && krav.0 < krav.1 { for r in &facit_rader { if r.contains("krav") && r.ends_with("✗ |") { println!("FEL: {r}"); } } std::process::exit(1); }
}
