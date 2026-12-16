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
//! Facit (design/lage.rs FACIT) mäts varje körning: ett krav som inte håller fäller kedjan, målen visas.
//! Ut: ut/lage/FORSLAG.md, forslag.tsv, handelser.tsv (status Förslag). Ingen verstext.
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

fn ord(t: &str) -> Vec<String> { t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect() }
fn kvinna(r: Roll) -> bool { r.info().besk.starts_with("kvinna") }
fn person(r: &spel::regi::RollInfo) -> bool { matches!(r.slag, RollSlag::Person) && spel::utseende::har_kropp(r.besk) && !ALLMANNA.contains(&r.namn) }
/// personerna som nämns i en sats, med ordindex – samma alias som regissören, genom versens namnlista
fn namnda(o: &[String], namn: &[(String, String)]) -> Vec<(usize, Roll)> {
    let mut ut = vec![];
    for (ri, r) in ROLLER.iter().enumerate() {
        if !person(r) { continue; }
        for a in r.alias.iter().filter(|a| eget_alias(r, a) && !matches!(**a, "herren" | "herre" | "jesu")) {
            let aw: Vec<&str> = a.split_whitespace().collect();
            if let Some(i) = o.windows(aw.len()).position(|w| w.iter().zip(&aw).all(|(x, y)| x == y)) { ut.push((i, genom_namn(Roll(ri as u16), namn))); break; }
        }
    }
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
            let mut redan: HashMap<Roll, Lage> = HashMap::new();
            for t in scen {
                fokus.nu += 1;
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
                        for (_, r) in &n { fokus.se(*r); }
                    }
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
    // ---- ut ----
    std::fs::create_dir_all("ut/lage").unwrap();
    let mut tsv = String::from("scen\troll\tförslag\tförst nämnd\tkvitto (regel)\tkan förklaras av\tstatus\n");
    for f in &forslag { tsv.push_str(&format!("{}\tFörslag\n", f.join("\t"))); }
    std::fs::write("ut/lage/forslag.tsv", &tsv).unwrap();
    let mut htsv = String::from("bok\tkap\tvers\troll\thändelse\tregel\n");
    for h in &alla_h { htsv.push_str(&format!("{}\t{}\t{}\t{}\t{}\t{}\n", h.0, h.1, h.2, h.3.info().namn, h.4.ord(), h.5)); }
    std::fs::write("ut/lage/handelser.tsv", &htsv).unwrap();
    let mut per: BTreeMap<String, usize> = BTreeMap::new();
    for f in &forslag { *per.entry(f[2].clone()).or_default() += 1; }
    let mut md = format!("# Läget över tiden – förslag\n\nGENERATED by examples/lage.rs, reglerna i design/lage.rs. **Bara förslag:** spelet ändras inte förrän ett förslag är bekräftat. Ingen verstext.\n\n{} händelser (ut/lage/handelser.tsv), {} förslag. Facit: krav {}/{}, mål {}/{}.\n\n| förslag | antal |\n|---|---|\n", alla_h.len(), forslag.len(), krav.0, krav.1, mal.0, mal.1);
    for (s, n) in &per { md.push_str(&format!("| {s} | {n} |\n")); }
    md.push_str("\n## Förslagen\n\n| scen | roll | förslag | först nämnd | kvitto (regel) | kan förklaras av |\n|---|---|---|---|---|---|\n");
    for f in &forslag { md.push_str(&format!("| {} |\n", f.join(" | "))); }
    md.push_str(&format!("\n## Facit (design/lage.rs)\n\n| vers | roll | väntat | fick | | |\n|---|---|---|---|---|---|\n{}\n", facit_rader.join("\n")));
    std::fs::write("ut/lage/FORSLAG.md", &md).unwrap();
    println!("läget: {} händelser, {} förslag på {:.1} s – facit krav {}/{}, mål {}/{} → ut/lage/FORSLAG.md", alla_h.len(), forslag.len(), start.elapsed().as_secs_f64(), krav.0, krav.1, mal.0, mal.1);
    if a.is_empty() && krav.0 < krav.1 { for r in &facit_rader { if r.contains("krav") && r.ends_with("✗ |") { println!("FEL: {r}"); } } std::process::exit(1); }
}
