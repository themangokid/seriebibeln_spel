//! Scener lästa för hand (design/hand/BOK.rs): låsta beslut som går före allt regissören räknar ut. En scen = var den börjar, platsen, tiden,
//! vilka som är med och vad som händer i varje vers. En vers som inte står där har ingen handling (den är läst: inget händer).
//! Samma väg i spelet, registret och proven: `i_regin` körs sist i regi::takter_ur_plan. Provet: examples/hand_prov.rs. Ändra: dev/andra.rs.
//!
//! MED: "Jesus, Lärjungarna, Folket, ~Herdarna, Männen*4" – ~ = inte nämnd i texten (liten ring), *n = så många.
//! I versen, skilda med ";":
//!   går A>B · nära A>B · långt A>B · springer A>B      A går till B (1,8 · 0,8 · 2,5 m ifrån · springer, 1,3 m)
//!   mot A>B                                            A vänder sig mot B
//!   kommer A · syns A · göms A · bort A · flyr A       in från vänster · dyker upp · försvinner · går ut åt höger · springer ut
//!   ställ A x,z                                        A står (i scenens första vers) eller går till punkten; x åt höger, z mot kameran
//!   löper A x,z                                       A springer till punkten och är framme där
//!   <pose> A · fri A                                   rigg::Klipp med små bokstäver: knaboja, sittamark, ligga, skrika, befalla, rora, ge, ta …
//!   sover A · vaken A · arg A · rädd A · lugn A · glad A
//!   i_båten A · ur_båten A · fard n · storm n · på_vattnet A · duva A · dop A>B · upp A · hjord · ande · klä A · bryt A
//!   vänta A · paus n · firas A                         tills A är framme · n sekunder · sänks ner uppifrån (Mark 2:4)
//!   tid dag|morgon|kväll|natt                                ljuset ändras härifrån · sak bröd*5,fisk*2 = föremål i versen
//!   famn A · ur_famn A · stjärna 1|0 · skaka n         bär lindebarnet · Betlehemsstjärnan · jorden skakar n sekunder
//!   barn A · uppe A · lägg sak x,z · bär_korset A      visas som barn (Luk 2:42) · sitter i trädet tills "firas" (19:4) · sak på bestämd plats, även "krubba med barnet" · 23:26
//!   undan sak                                          det som lades ut försvinner (stenen för graven, Joh 11:41)
//!   törnekrona A · sidan A                            kronan på huvudet (Joh 19:2) · såret i sidan, bara på korset (19:34)
//!   eldstunga A · himmelsljus A|bort · vind n         tunga av eld (Apg 2:3) · ljus från himlen (9:3) · stormdån, n sekunder
//!   referens EXO 14:22                                skriftrullen med den versens egen scen ur spelet, medan versen läses (src/referens.rs)
//!   blind A · seende A · boja A (bryt A)               blundar (9:8) · kedjor vid händerna, bryt lossar dem (12:7)
//!   läser A · läser_inte A                             håller en skriftrulle i båda händerna (5:27); `rad` är förskräckt, inte läsa
//!   korgen A · ur_korgen A · höjd A y · faller A       i en korg med rep (9:25) · uppe på y meter · faller ner därifrån (20:9)
//!   strålar A (strålar_inte A) · täckelse A (utan_täckelse A)   ansiktet strålar · tyget hänger för ansiktet, 2 Mos 34:29–35
//!   stenar A>B · huggorm A · utan_huggorm A · duken ner|upp   kastar sten (7:58) · 28:3 · linneduken med djuren (10:11)
//!   skepp [1|2|3] · simmar A · planka A                båten är ett handelsskepp: segel, utan segel, bruten akter · från skeppet i land (27:43–44)
//!   ut_på_vattnet A · sjunker A · tas_upp A · korsfast A   ur båten ut på sjön · till bröstet · upp igen · på korset (Jesus först, sedan de andra)
//!   talare A>B                                         repliken som datan ger A är B:s (två rader = de byter plats)
//!   tal ber 4 | Jesus -3 | ber                         vem som säger vad, i ordning: antal ord; -3 = fram till de tre sista; utan tal = resten
use crate::{plats, regi::{Del, Roll, Takt, H}, rigg::{Klipp, ALLA_KLIPP}};
#[path = "../design/hand/mod.rs"] pub mod seed;
#[derive(Debug)]
pub struct Scen { pub fran: (u32, u32), pub plats: &'static str, pub tid: &'static str, pub med: &'static str, pub verser: &'static [(u32, u32, &'static str)] }
pub const fn s(kap: u32, vers: u32, plats: &'static str, tid: &'static str, med: &'static str, verser: &'static [(u32, u32, &'static str)]) -> Scen { Scen { fran: (kap, vers), plats, tid, med, verser } }

pub fn bok(b: &str) -> Option<&'static [Scen]> { seed::BOCKER.iter().find(|x| x.0 == b).map(|x| x.1) }
/// scenen som versen hör till
/// (en bok kan vara läst till en del, seed::DELVIS: en scen utan personer = härifrån är den inte läst)
pub fn scen(b: &str, kap: u32, vers: u32) -> Option<&'static Scen> { bok(b)?.iter().rev().find(|s| s.fran <= (kap, vers)).filter(|s| !s.med.is_empty() || !seed::DELVIS.contains(&b)) }
pub fn ljus(t: &str) -> Option<f32> { Some(match t { "dag" => 0.0, "morgon" => 0.3, "kväll" => 0.55, "natt" => 1.0, _ => return None }) }
/// en person i scenen: (rollen, gissad, antal)
pub fn med(s: &Scen) -> Result<Vec<(Roll, bool, Option<usize>)>, String> {
    dela(s.med).into_iter().map(|n| { let (g, n) = n.strip_prefix('~').map_or((false, n), |x| (true, x)); let (n, a) = n.rsplit_once('*').map_or((n, None), |(n, a)| (n, a.parse().ok())); let a = a.or(if n == "Maria Magdalena" { Some(1) } else { None }); // rollistan har henne som grupp ("Maria Magdalena och …")
        Roll::ur_namn(n).map(|r| (r, g, a)).ok_or(format!("okänd person {n:?}")) }).collect()
}
/// "Maria Magdalena och Maria, Jakobs mor och Salome" är ett namn med komma: längsta namnet i rollistan vinner
fn dela(t: &'static str) -> Vec<&'static str> {
    let d: Vec<&str> = t.split(", ").collect(); let mut ut = vec![]; let mut i = 0;
    while i < d.len() { if d[i].is_empty() { i += 1; continue; } let mut n = 1; let bas = d[i].as_ptr() as usize - t.as_ptr() as usize;
        for m in 2..=3 { if i + m <= d.len() { let slut = d[i + m - 1].as_ptr() as usize - t.as_ptr() as usize + d[i + m - 1].len(); let hel = t[bas..slut].trim_start_matches('~'); let hel = hel.rsplit_once('*').filter(|x| x.1.parse::<u32>().is_ok()).map_or(hel, |x| x.0); if Roll::ur_namn(hel).is_some() { n = m; } } }
        let slut = d[i + n - 1].as_ptr() as usize - t.as_ptr() as usize + d[i + n - 1].len(); ut.push(&t[bas..slut]); i += n; }
    ut
}
pub struct Vers { pub h: Vec<H>, pub saker: Vec<(String, u32)>, pub tal: Option<Vec<(Option<String>, Option<i32>)>>, pub tid: Option<f32>, pub talare: Vec<(String, String)> }
/// versens rad → handlingar; fel = vad som inte gick att läsa
pub fn tolka(rad: &str) -> Result<Vers, String> {
    let mut v = Vers { h: vec![], saker: vec![], tal: None, tid: None, talare: vec![] };
    for del in rad.split(';').map(str::trim).filter(|d| !d.is_empty()) {
        let (verb, arg) = del.split_once(' ').unwrap_or((del, "")); let arg = arg.trim();
        let roll = |n: &str| Roll::ur_namn(n.trim()).ok_or(format!("okänd person {:?} i {del:?}", n.trim()));
        let par = || -> Result<(Roll, Roll), String> { let (a, b) = arg.split_once('>').ok_or(format!("{del:?} saknar >"))?; Ok((roll(a)?, roll(b)?)) };
        let tal = |t: &str| t.trim().parse::<f32>().map_err(|_| format!("inget tal i {del:?}"));
        v.h.push(match verb {
            "går" => { let (a, b) = par()?; H::GaTill(a, b, 1.8, false) } "nära" => { let (a, b) = par()?; H::GaTill(a, b, 0.8, false) }
            "långt" => { let (a, b) = par()?; H::GaTill(a, b, 2.5, false) } "springer" => { let (a, b) = par()?; H::GaTill(a, b, 1.3, true) }
            "mot" => { let (a, b) = par()?; H::Vand(a, b) } "dop" => { let (a, b) = par()?; H::Dop(a, b, true) }
            "kommer" => H::Anlander(roll(arg)?), "syns" => H::Visa(roll(arg)?), "göms" => H::Goms(roll(arg)?), "bort" => H::GaBort(roll(arg)?), "flyr" => H::Fly(roll(arg)?),
            "ställ" => { let (n, p) = arg.rsplit_once(' ').ok_or(format!("{del:?} saknar x,z"))?; let (x, z) = p.split_once(',').ok_or(format!("{del:?} saknar x,z"))?; H::Stall(roll(n)?, tal(x)?, tal(z)?) }
            "löper" => { let (n, p) = arg.rsplit_once(' ').ok_or(format!("{del:?} saknar x,z"))?; let (x, z) = p.split_once(',').ok_or(format!("{del:?} saknar x,z"))?; H::Lop(roll(n)?, tal(x)?, tal(z)?) }
            "fri" => H::Over(roll(arg)?, None), "sover" => H::Sova(roll(arg)?, true), "vaken" => H::Sova(roll(arg)?, false),
            "arg" => H::Min(roll(arg)?, 1), "rädd" => H::Min(roll(arg)?, -1), "lugn" | "glad" => H::Min(roll(arg)?, 0),
            "i_båten" => H::KlivI(roll(arg)?), "ur_båten" => H::KlivUr(roll(arg)?), "fard" => H::Fard(tal(arg)?), "storm" => H::Storm(tal(arg)?),
            "vänta" => H::Vanta(roll(arg)?), "paus" => H::Paus(tal(arg)?), "firas" => H::Firas(roll(arg)?),
            "barn" => H::Barn(roll(arg)?), "uppe" => H::Uppe(roll(arg)?), "törnekrona" => H::Marke(roll(arg)?, 1), "eldstunga" => H::Marke(roll(arg)?, 4), "huggorm" => H::Marke(roll(arg)?, 8), "utan_huggorm" => H::Avmarke(roll(arg)?, 8), "korgen" => H::Marke(roll(arg)?, 16), "ur_korgen" => H::Avmarke(roll(arg)?, 16),
            "strålar" => H::Marke(roll(arg)?, 128), "strålar_inte" => H::Avmarke(roll(arg)?, 128), "läser" => H::Marke(roll(arg)?, 1024), "läser_inte" => H::Avmarke(roll(arg)?, 1024), "täckelse" => H::Marke(roll(arg)?, 256), "utan_täckelse" => H::Avmarke(roll(arg)?, 256),
            "blind" => H::Marke(roll(arg)?, 32), "seende" => H::Avmarke(roll(arg)?, 32), "planka" => H::Marke(roll(arg)?, 64), "utan_planka" => H::Avmarke(roll(arg)?, 64),
            "höjd" => { let (n, y) = arg.rsplit_once(' ').ok_or(format!("{del:?} saknar höjd"))?; H::Hojd(roll(n)?, tal(y)?) } "faller" => H::Faller(roll(arg)?), "himmelsljus" => H::Himmelsljus(if arg == "bort" { None } else { Some(roll(arg)?) }),
            "referens" => H::Referens(crate::referens::Stalle::las(arg).ok_or(format!("okänd referens {arg:?} (BOK K:V)"))?), "vind" => H::Vind(tal(arg)?), "stenar" => { let (a, b) = par()?; H::Stenar(a, b) } "skepp" => H::Skepp(if arg.is_empty() { 1 } else { tal(arg)? as u8 }), "simmar" => H::Simmar(roll(arg)?), "duken" => H::Duk(arg != "upp"), "boja" => H::Boja(roll(arg)?), "sidan" => H::Marke(roll(arg)?, 2), "bär_korset" => H::BarKors(roll(arg)?, true), "lägger_korset" => H::BarKors(roll(arg)?, false),
            "undan" => H::Undan(sort(arg).ok_or(format!("okänd sak i {del:?}"))?),
            "lägg" => { let (n, p) = arg.rsplit_once(' ').ok_or(format!("{del:?} saknar x,z"))?; let (x, z) = p.split_once(',').ok_or(format!("{del:?} saknar x,z"))?; H::Lagg(sort(n).ok_or(format!("okänd sak {n:?} i {del:?}"))?, tal(x)?, tal(z)?) }
            "famn" => H::Famn(roll(arg)?, true), "ur_famn" => H::Famn(roll(arg)?, false), "stjärna" => H::Stjarna(tal(arg)? > 0.0), "skaka" => H::Skaka(tal(arg)?),
            "ut_på_vattnet" => H::UtPaVattnet(roll(arg)?), "sjunker" => H::Sjunk(roll(arg)?, true), "tas_upp" => H::Sjunk(roll(arg)?, false),
            "på_vattnet" => H::PaVattnet(roll(arg)?), "duva" => H::Duva(roll(arg)?), "upp" => H::Upptas(roll(arg)?), "hjord" => H::Hjord, "ande" => H::Ande, "klä" => H::Kla(roll(arg)?), "bryt" => H::Bryt(roll(arg)?),
            "tid" => { let l = ljus(arg).ok_or(format!("okänd tid {arg:?}"))?; v.tid = Some(l); H::Ljus(l) }
            "sak" => { for s in arg.split(',') { let (n, a) = s.trim().split_once('*').unwrap_or((s.trim(), "1")); v.saker.push((n.to_string(), a.parse().map_err(|_| format!("fel antal i {del:?}"))?)); } continue }
            "talare" => { let (a, b) = arg.split_once('>').ok_or(format!("{del:?} saknar >"))?; roll(a)?; roll(b)?; v.talare.push((a.trim().into(), b.trim().into())); continue }
            "tal" => { let mut ut = vec![]; for x in arg.split('|').map(str::trim) { let (n, a) = match x.rsplit_once(' ') { Some((n, a)) if a.parse::<i32>().is_ok() => (n, a.parse().ok()), _ => (x, None) }; if n != "ber" { roll(n)?; } ut.push((if n == "ber" { None } else { Some(n.to_string()) }, a)); } v.tal = Some(ut); continue }
            _ => H::Over(roll(arg)?, Some(pose(verb).ok_or(format!("okänt ord {verb:?} i {del:?}"))?)),
        });
    }
    Ok(v)
}
/// sakerna som kan läggas ut: textens, och krubban (tom eller med barnet)
fn sort(n: &str) -> Option<&'static str> { ["krubba", "krubba med barnet", "grav", "sten", "dorr", "port", "talt", "grotta", "buske", "guldkalv", "noas ark"].into_iter().chain(crate::gen::textsaker::TEXTSAKER.iter().flat_map(|x| x.1.iter().copied())).find(|s| *s == n) }
pub fn pose(n: &str) -> Option<Klipp> { ALLA_KLIPP.iter().copied().find(|k| format!("{k:?}").to_lowercase() == n) }
/// versens ord delas om mellan berättaren och dem som talar; texten är densamma bokstav för bokstav
fn dela_om(delar: &[Del], tal: &[(Option<String>, Option<i32>)]) -> Vec<Del> {
    let hela: String = delar.iter().map(|d| d.text.as_str()).collect();
    let mut start: Vec<usize> = vec![]; let mut fore = true; for (i, c) in hela.char_indices() { if !c.is_whitespace() && fore { start.push(i); } fore = c.is_whitespace(); }
    let (mut ut, mut a) = (vec![], 0usize); let n = start.len();
    for (j, (vem, antal)) in tal.iter().enumerate() {
        let b = if j + 1 == tal.len() { n } else { match antal { Some(x) if *x >= 0 => a + *x as usize, Some(x) => n.saturating_sub((-x) as usize), None => n } }.clamp(a, n);
        if a == b { continue; } let (i, e) = (if a == 0 { 0 } else { start[a] }, if b == n { hela.len() } else { start[b] });
        ut.push(Del { tal: vem.is_some(), vem: vem.clone().unwrap_or_default(), text: hela[i..e].to_string() }); a = b;
    }
    if ut.is_empty() { delar.to_vec() } else { ut }
}
/// de låsta besluten ersätter regissörens i de böcker som är lästa
pub fn i_regin(b: &str, takter: &mut [Takt]) {
    if bok(b).is_none() || std::env::var("UTAN_HAND").is_ok() { return; }
    let mut forra: Option<*const Scen> = None; let mut kv = 0.0;
    for t in takter.iter_mut() {
        // efter en läst del börjar en ny scen i regin, så att de lästa personerna inte blir kvar
        let Some(sc) = scen(b, t.kap, t.vers) else { if forra.take().is_some() && !matches!(t.handlingar.first(), Some(H::Plats(_))) { let p = bok(b).and_then(|l| l.iter().rev().find(|s| s.fran <= (t.kap, t.vers))).map_or("berg", |s| s.plats); t.handlingar.insert(0, H::Plats(plats::ur_namn(p))); t.plats_kvitto = Some(('F', "efter en läst del")); } continue }; let rad = sc.verser.iter().find(|r| (r.0, r.1) == (t.kap, t.vers)).map_or("", |r| r.2);
        let Ok(v) = tolka(rad) else { continue }; // provet fäller en rad som inte går att läsa
        let ny = forra != Some(sc as *const Scen); forra = Some(sc as *const Scen);
        t.handlingar = v.h; t.saker = v.saker; t.hand = Some(sc); t.plats_kvitto = None; t.tid_kvitto = 'F';
        if ny { kv = ljus(sc.tid).unwrap_or(0.0); t.handlingar.insert(0, H::Plats(plats::ur_namn(sc.plats))); t.plats_kvitto = Some(('F', "läst för hand")); }
        if let Some(l) = v.tid { kv = l; } t.kvall = Some(kv);
        t.med = med(sc).ok().map(|m| m.iter().map(|x| x.0).collect());
        for d in t.delar.iter_mut().filter(|d| d.tal) { if let Some((_, b)) = v.talare.iter().find(|x| x.0 == d.vem) { d.vem = b.clone(); } }
        if let Some(x) = &v.tal { t.delar = dela_om(&t.delar, x); }
        t.subjekt = (0, 0, 0); t.subjekt_pd = (0, 0); t.objekt_t = 0; t.regel_subjekt = 0; t.doda_utan_offer = 0; t.subjekt_arvt = 0; t.subjekt_m = 0; t.relativ_bort = 0; t.subjekt_byten.clear();
    }
}
