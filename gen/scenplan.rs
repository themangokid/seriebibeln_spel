#!/usr/bin/env rx
//! gen: table: automatisk scenplan ur verserna — bibel/data/verser.tsv + design/bibel/personer.rs → bibel/manus/BOK-KKK.txt + noter + serie (ordkontroll)
//! use: re
---
[dependencies]
serieverk = { path = ".." }
---
// Användning: rx gen/scenplan.rs GEN 1 3      (bok, första och sista kapitel)
//             rx gen/scenplan.rs ALLA         (hela Bibeln: manus + kontroll, ingen PNG)
#[path = "../design/bibel/personer.rs"]
mod reg;
#[path = "../design/bibel/rattelser.rs"]
mod ratt;
#[path = "../design/bibel/regi.rs"]
mod regi;
#[path = "../design/handlingar.rs"]
mod handlingar;
// samma regel för var en replik slutar som spelet använder (spel/gen/delning.rs, kontrollerad mot facit i nt_rapport)
#[path = "../spel/gen/delning.rs"]
mod delning;
use reg::{PERSONER, PLATSORD, ROLLER, TALORD, TALVERB, TIDSORD};
use serieverk::begrepp::{grundform, ORDLISTA, Form as BForm};

let a = args();
let alla = a.first().map(|s| s == "ALLA").unwrap_or(false);
let (bok0, k0, k1) = if alla { (String::new(), 0, 999) } else { (a.first().cloned().unwrap_or("GEN".into()), a.get(1).and_then(|s| s.parse().ok()).unwrap_or(1u32), a.get(2).and_then(|s| s.parse().ok()).unwrap_or(1u32)) };

// ---------- data ----------
let mut kapitel: Vec<((String, u32), Vec<(u32, String)>)> = Vec::new();
for l in lines("../bibel/data/verser.tsv")? {
    let f: Vec<&str> = l.splitn(4, '\t').collect();
    if f.len() < 4 { continue; }
    let (b, k, v): (String, u32, u32) = (f[0].into(), f[1].parse()?, f[2].parse()?);
    if !alla && (b != bok0 || k < k0 || k > k1) { continue; }
    if kapitel.last().map(|(id, _)| *id != (b.clone(), k)).unwrap_or(true) { kapitel.push(((b.clone(), k), Vec::new())); }
    kapitel.last_mut().unwrap().1.push((v, f[3].to_string()));
}
let boknamn: HashMap<String, String> = lines("../bibel/data/bocker.tsv")?.iter().filter_map(|l| { let f: Vec<&str> = l.split('\t').collect(); (f.len() >= 2).then(|| (f[0].to_string(), f[1].to_string())) }).collect();
check!(!kapitel.is_empty(), "inga kapitel valda");

// ---------- hjälp ----------
// alla ord som någon gång skrivs med liten bokstav: de är inte egennamn
thread_local! { static SMA_ORD: HashSet<String> = lines("../bibel/data/verser.tsv").unwrap_or_default().iter().flat_map(|l| l.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().next().map(|c| c.is_lowercase()).unwrap_or(false)).map(|w| w.to_string()).collect::<Vec<_>>()).collect(); }
fn ord(s: &str) -> Vec<String> { s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect() }
/// personer i en text (längsta alias först), giltiga i bok/kapitel: (start, slut, id)
fn personer_i(t: &str, bok: &str, kap: u32) -> Vec<(usize, usize, &'static str)> {
    let l = t.to_lowercase();
    let mut alias: Vec<(&str, &str)> = PERSONER.iter().flat_map(|p| p.alias.iter().filter(|(_, b, a0, a1)| (*b == "*" || *b == bok) && kap >= *a0 && kap <= *a1).map(move |(al, _, _, _)| (*al, p.id))).collect();
    alias.sort_by_key(|(al, _)| std::cmp::Reverse(al.len()));
    let mut ut: Vec<(usize, usize, &str)> = Vec::new();
    for (al, id) in alias {
        let mut fran = 0;
        while let Some(i) = l[fran..].find(al) {
            let s = fran + i; let e = s + al.len();
            let fore = l[..s].chars().last().map(|c| !c.is_alphanumeric()).unwrap_or(true);
            let efter = l[e..].chars().next().map(|c| !c.is_alphanumeric()).unwrap_or(true);
            if fore && efter && !ut.iter().any(|(a0, a1, _)| s < *a1 && e > *a0) { ut.push((s, e, id)); }
            fran = e;
        }
    }
    ut.sort(); ut
}
/// Ord med stor bokstav som inte är namn (meningsstart, Gud, folkslag i plural …)
const STOPP: &[&str] = &["Då", "Och", "Men", "Så", "När", "Sedan", "Därför", "Herren", "HERREN", "Gud", "Han", "Hon", "De", "Till", "Jag", "Det", "Den", "Alla", "Hela", "Israels", "Se", "Ve", "Om", "Ty", "Var", "Vem", "Vad", "Hur", "Ja", "Nej", "Dessa", "Detta", "Efter", "Men", "Eller", "Vi", "Ni", "Du", "Mitt", "Min", "Mina", "Ack", "Amen", "Halleluja", "Selah", "Sabbaten", "Anden", "Ande", "Fadern", "Sonen", "Kristus", "Messias", "Herre", "Mästare", "Rabbi"];
/// alla aktörer i en text i ordning: registerpersoner, egennamn och roller (start, id)
fn aktorer(t: &str, bok: &str, kap: u32) -> Vec<(usize, String)> {
    let mut ut: Vec<(usize, usize, String)> = personer_i(t, bok, kap).into_iter().map(|(a, b, id)| (a, b, id.to_string())).collect();
    let l = t.to_lowercase();
    let mut roller: Vec<&(&str, &str, &str, &str)> = ROLLER.iter().collect();
    roller.sort_by_key(|r| std::cmp::Reverse(r.0.len()));
    for r in roller {
        let mut fran = 0;
        while let Some(i) = l[fran..].find(r.0) {
            let s = fran + i; let e = s + r.0.len(); fran = e;
            let fore = l[..s].chars().last().map(|c| !c.is_alphanumeric()).unwrap_or(true);
            let efter = l[e..].chars().next().map(|c| !c.is_alphanumeric()).unwrap_or(true);
            // "kungen Rehabeam" / "profeten Jeremia": namnet tar över
            let namn_efter = t[e..].trim_start().split(|c: char| !c.is_alphanumeric()).next().map(|w| ar_namn(w)).unwrap_or(false);
            if fore && efter && !namn_efter && !ut.iter().any(|(a0, a1, _)| s < *a1 && e > *a0) { ut.push((s, e, r.1.to_string())); }
        }
    }
    let mut pos = 0;
    for w in t.split(|c: char| !c.is_alphanumeric()) {
        let s = t[pos..].find(w).map(|i| pos + i).unwrap_or(pos); pos = s + w.len();
        if w.is_empty() || !ar_namn(w) { continue; }
        if !ut.iter().any(|(a0, a1, _)| s < *a1 && s + w.len() > *a0) { ut.push((s, s + w.len(), w.to_string())); }
    }
    ut.sort(); ut.into_iter().map(|(a, _, id)| (a, id)).collect()
}
thread_local! { static NAMN: HashSet<String> = lines("../bibel/data/verser.tsv").unwrap_or_default().iter().flat_map(|l| l.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)).map(|w| w.to_string()).collect::<Vec<_>>()).collect(); }
/// Personnamn: namn som oftare används som person ("X sa", "X födde", "son till X") än som plats ("i X", "från X", "staden X").
thread_local! { static PERSONNAMN: HashSet<String> = {
    let pv = ["sa", "sade", "svarade", "frågade", "ropade", "talade", "gick", "kom", "tog", "såg", "födde", "fick", "gjorde", "blev", "steg", "reste", "dog", "levde", "hade", "grät", "bad", "lät", "sände", "skickade", "hörde", "visste", "älskade", "slog", "byggde", "regerade", "flydde", "satte", "lyfte", "kallade", "befallde", "välsignade", "kysste", "log", "somnade", "vaknade", "åt", "drack", "sov", "knäböjde", "föll", "vände", "svor", "gav"];
    let pre_person = ["son", "dotter", "söner", "döttrar", "hustru", "bror", "syster", "far", "fader", "mor", "kung", "kungen", "profeten", "prästen", "tjänare", "herr"];
    let pre_plats = ["i", "från", "vid", "mot", "staden", "landet", "berget", "floden", "öknen", "dalen", "genom", "över", "nära", "bäcken", "porten"];
    let mut p: HashMap<String, (u32, u32)> = HashMap::new();
    for l in lines("../bibel/data/verser.tsv").unwrap_or_default() {
        let t = l.splitn(4, '\t').nth(3).unwrap_or("").to_string();
        let w: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).collect();
        for i in 0..w.len() {
            if !w[i].chars().next().map(|c| c.is_uppercase()).unwrap_or(false) { continue; }
            let e = p.entry(w[i].to_string()).or_default();
            if w.get(i + 1).map(|n| pv.contains(n)).unwrap_or(false) || (i > 0 && pre_person.contains(&w[i - 1])) || (i > 1 && w[i - 1] == "till" && pre_person.contains(&w[i - 2])) { e.0 += 1; }
            if i > 0 && pre_plats.contains(&w[i - 1]) { e.1 += 1; }
        }
    }
    p.into_iter().filter(|(_, (a, b))| *a >= 1 && a >= b).map(|(k, _)| k).collect()
}; }
fn ar_namn(w: &str) -> bool {
    if !PERSONNAMN.with(|p| p.contains(w)) { return false; }
    let grund = w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && w.chars().skip(1).all(|c| c.is_lowercase()) && w.chars().count() > 1 && !STOPP.contains(&w) && !SMA_ORD.with(|s| s.contains(&w.to_lowercase()));
    // genitiv ("Josefs") är inte en egen person
    grund && !(w.ends_with('s') && NAMN.with(|n| n.contains(&w[..w.len() - 1])))
}
fn pronomen(id: &str) -> &'static str {
    if let Some(p) = PERSONER.iter().find(|p| p.id == id) { return p.pronomen; }
    if let Some(r) = ROLLER.iter().find(|r| r.1 == id) { return r.3; }
    if serieverk::former::utseende(id, &serieverk::manus::Mods::default()).kvinna { "hon" } else { "han" }
}

#[derive(Clone, Debug)]
struct Seg { vers: u32, tal: bool, talare: Option<String>, till: Option<String>, text: String, saker: &'static str, not: String }

let mut noter: Vec<String> = Vec::new();
// talare ur öppna källor (SIL Glyssen + Clear Bible), se gen/talare_ext.rs: (talare, typ, metod, kön)
let mut ext: HashMap<(String, u32, u32), Vec<(String, String, String, String)>> = HashMap::new();
for l in lines("../bibel/data/talare_ext.tsv").unwrap_or_default().iter().skip(1) {
    let f: Vec<&str> = l.split('\t').collect(); if f.len() < 9 { continue; }
    let (Ok(k), Ok(v)) = (f[1].parse::<u32>(), f[2].parse::<u32>()) else { continue };
    ext.entry((f[0].to_string(), k, v)).or_default().push((f[4].to_string(), f[5].to_string(), f[7].to_string(), f[8].to_string()));
}
let ext_bocker: HashSet<String> = ext.keys().map(|k| k.0.clone()).collect();
let mut ext_kon: HashMap<String, String> = HashMap::new();
for v in ext.values() { for (t, _, _, k) in v { if !k.is_empty() { ext_kon.entry(t.clone()).or_insert(k.clone()); } } }
let mut stat_ext: BTreeMap<&str, usize> = BTreeMap::new();
let mut implisita_tot = 0usize;
let mut andringar: Vec<String> = Vec::new();
let mut auto_namn: BTreeSet<String> = BTreeSet::new();
let mut manus_alla = String::new();
let mut per_bok: Vec<(String, String)> = Vec::new(); // (bok, manus) för leverans bok för bok
let mut stat_rattade = 0usize;
let mut stat_skott: BTreeMap<String, usize> = BTreeMap::new();
let mut stat_tal = 0usize; let mut stat_ber = 0usize; let mut stat_rutor = 0usize;
let mut bitar_kontroll: Vec<(String, String)> = Vec::new(); // (ref, exakt text) för ordkontroll
let t0 = std::time::Instant::now();

// etableringsbilder: senaste kapitel per bok där en stad visades som helsida
let mut etablerad: HashMap<String, u32> = HashMap::new();
let mut ort_nu = String::new();
let mut ort_bok = String::new();
// databas: vem gör vad mot vem (bok, kap, vers, a, handling, b)
let mut handlingsdb: Vec<String> = vec!["bok\tkap\tvers\ta\thandling\tb".into()];
let mut stat_etablering = 0usize;
for ((bok, kap), verser) in &kapitel {
    // ---------- 1. segmentera: berättelse / tal ----------
    let mut segs: Vec<Seg> = Vec::new();
    let mut i_tal: Option<(String, Option<String>)> = None; // pågående tal (talare, mottagare)
    let mut senaste_talare: Option<String> = None;
    let mut senaste_mottagare: Option<String> = None;
    let mut forra_subjekt: Option<String> = None;
    let mut nyligen: Vec<String> = Vec::new();
    for (v, text) in verser {
        // meningsstarter
        let mut starter = vec![0usize];
        let b = text.as_bytes();
        for i in 1..text.len() { if (b[i - 1] == b' ') && i >= 2 && matches!(b[i - 2], b'.' | b'!' | b'?') && text[i..].chars().next().map(|c| c.is_uppercase()).unwrap_or(false) { starter.push(i); } }
        // repliker: mening som innehåller talverb i dåtid före ett kolon, utan jag/du i inledningen
        let mut intros: Vec<(usize, usize)> = Vec::new(); // (meningsstart, efter kolon)
        for (si, &s) in starter.iter().enumerate() {
            let slut = starter.get(si + 1).copied().unwrap_or(text.len());
            let Some(k) = text[s..slut].find(':') else { continue };
            let klausul = &text[s..s + k];
            let w = ord(klausul);
            let sista_talverb = w.iter().rposition(|x| TALVERB.contains(&x.as_str()));
            let sista_sagt = w.iter().rposition(|x| x == "sagt");
            let nastlat = match (sista_sagt, sista_talverb) { (Some(a), Some(b)) => a > b, (Some(_), None) => true, _ => false };
            if sista_talverb.is_some() && !w.iter().any(|x| TALORD.contains(&x.as_str())) && !nastlat {
                intros.push((s, s + k + 1));
            }
        }
        // text före första inledningen: fortsatt tal eller berättelse?
        let forsta = intros.first().map(|x| x.0).unwrap_or(text.len());
        let fore = &text[..forsta];
        if !fore.trim().is_empty() {
            let fw = ord(fore);
            let forra_slut = segs.last().filter(|s| s.tal).map(|s| s.text.trim_end().ends_with(',') || s.text.trim_end().ends_with(';')).unwrap_or(false);
            let talsignal = fw.iter().take(40).any(|x| TALORD.contains(&x.as_str())) || ["ska", "må", "låt", "varde"].contains(&fw.get(1).map(|s| s.as_str()).unwrap_or("")) || ["låt", "må"].contains(&fw.first().map(|s| s.as_str()).unwrap_or(""));
            let berattarstart = ["och det", "när ", "då ", "sedan ", "efter ", "så drev", "därför "].iter().any(|p| fore.to_lowercase().starts_with(p));
            match (&i_tal, forra_slut || (talsignal && !berattarstart)) {
                (Some((t, m)), true) => segs.push(Seg { vers: *v, tal: true, talare: Some(t.clone()), till: m.clone(), text: fore.to_string(), saker: if forra_slut { "hög" } else { "medel" }, not: if forra_slut { String::new() } else { format!("talet antas fortsätta från förra versen ({t})") } }),
                _ => { i_tal = None; segs.push(Seg { vers: *v, tal: false, talare: None, till: None, text: fore.to_string(), saker: "hög", not: String::new() }); }
            }
        }
        for (n, &(s, e)) in intros.iter().enumerate() {
            let klausul = &text[s..e];
            if s > 0 { for (_, id) in aktorer(&text[..s], bok, *kap) { nyligen.retain(|x| *x != id); nyligen.push(id); } if let Some((_, id)) = aktorer(&text[..s], bok, *kap).first() { forra_subjekt = Some(id.clone()); } }
            let slut = intros.get(n + 1).map(|x| x.0).unwrap_or(text.len());
            // talare: person nära talverbet (före = S-V, efter = V-S); mottagare: "till X"
            let pers: Vec<(usize, usize, String)> = aktorer(klausul, bok, *kap).into_iter().map(|(a, id)| (a, a + 1, id)).collect();
            let kl = klausul.to_lowercase();
            let verbpos = ord_pos(&kl);
            let _ = verbpos;
            let objekt = |a0: usize| { let f = format!(" {}", &kl[..a0]); [" till ", " på "].iter().any(|p| f.ends_with(p)) };
            let subj = pers.iter().find(|(a0, _, _)| !objekt(*a0)).map(|(_, _, id)| id.clone());
            let mottagare = pers.iter().find(|(a0, _, _)| objekt(*a0)).map(|(_, _, id)| id.clone())
                .filter(|m| Some(m) != subj.as_ref())
                .or_else(|| if [" till honom", " till henne"].iter().any(|p| kl.contains(p)) { pers.iter().map(|(_, _, id)| id.clone()).find(|id| Some(id) != subj.as_ref()) } else { None });
            let (talare, saker, not): (Option<String>, &str, String) = {
                let explicit = subj.clone().or_else(|| {
                    let w: Vec<&str> = klausul.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
                    let stopp = ["Då", "Och", "Men", "Så", "När", "Sedan", "Därför", "Herren", "HERREN", "Gud", "Han", "Hon", "De", "Till", "Jag", "Det", "Den", "Alla", "Hela", "Israels", "Israel"];
                    (0..w.len()).find(|&i| {
                        let ok = w[i].chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && w[i].chars().skip(1).all(|c| c.is_lowercase()) && !stopp.contains(&w[i]) && !SMA_ORD.with(|s| s.contains(&w[i].to_lowercase()));
                        let intill = (i > 0 && TALVERB.contains(&w[i - 1].to_lowercase().as_str())) || w.get(i + 1).map(|n| TALVERB.contains(&n.to_lowercase().as_str())).unwrap_or(false);
                        ok && intill && !(i > 0 && ["till", "på"].contains(&w[i - 1].to_lowercase().as_str()))
                    }).map(|i| w[i].to_string())
                });
                let kw = ord(klausul);
                let pron_sub = kw.iter().take(4).any(|w| w == "han" || w == "hon" || w == "de" || w == "dessa");
                match explicit {
                    Some(x) if !pron_sub => (Some(x), "hög", String::new()),
                    _ => {
                        // pronomen: ny mottagare => samma talare fortsätter; annars turordning; annars förra meningens subjekt
                        let p = if kw.iter().take(4).any(|w| w == "hon") { "hon" } else if kw.iter().take(4).any(|w| w == "de" || w == "dessa") { "de" } else { "han" };
                        if mottagare.is_some() && mottagare != senaste_talare && senaste_talare.as_ref().map(|t| pronomen(t) == p).unwrap_or(false) { (senaste_talare.clone(), "medel", format!("\"{}\" = {} (samma talare, ny mottagare)", klausul.trim(), senaste_talare.clone().unwrap_or_default())) }
                        else if let Some(m) = senaste_mottagare.clone().filter(|m| pronomen(m) == p) { (Some(m.clone()), "medel", format!("\"{}\" = {m} (turordning i samtalet)", klausul.trim())) }
                        else if let Some(t) = senaste_talare.clone().filter(|t| pronomen(t) == p) { (Some(t.clone()), "medel", format!("\"{}\" = {t} (senaste talaren)", klausul.trim())) }
                        else if let Some(fs) = forra_subjekt.clone().filter(|x| pronomen(x) == p) { (Some(fs.clone()), "låg", format!("\"{}\" = {fs} (förra meningens subjekt)", klausul.trim())) }
                        else if let Some(x) = nyligen.iter().rev().find(|x| pronomen(x) == p && Some(*x) != mottagare.as_ref()).cloned() { (Some(x.clone()), "låg", format!("\"{}\" = {x} (senast nämnda som passar)", klausul.trim())) }
                        else { (None, "låg", format!("\"{}\": vet inte vem som talar – rätta mig", klausul.trim())) }
                    }
                }
            };
            // berättande inledning (inkl. kolon) + talet fram till nästa inledning
            let tal_text = &text[e..slut];
            // inne i talet: mening som börjar "Och det …" / talarens namn i tredje person => berättelse igen
            let mut delpunkt = tal_text.len();
            for st in tal_text.match_indices(". ").map(|(i, _)| i + 2).chain(tal_text.match_indices("! ").map(|(i, _)| i + 2)).chain(tal_text.match_indices("? ").map(|(i, _)| i + 2)) {
                let rest = tal_text[st..].to_lowercase();
                let namn3 = talare.as_ref().map(|t| PERSONER.iter().find(|p| p.id == t).map(|p| p.alias.iter().any(|(al, _, _, _)| rest.starts_with(&format!("och {al} ")) || rest.starts_with(&format!("{al} såg")))).unwrap_or(false)).unwrap_or(false);
                let mening: String = rest.split(|c| c == '.' || c == ':' || c == '?' || c == '!').next().unwrap_or("").to_string();
                let mw = ord(&mening);
                let datid = mw.iter().any(|x| TALVERB.contains(&x.as_str()) || ["var", "hade", "blev", "vågade", "gick", "kom", "såg", "visste", "förstod"].contains(&x.as_str()) || (x.len() > 4 && (x.ends_with("ade") || x.ends_with("dde") || x.ends_with("tte"))));
                // "Och Mose återvände …": Och + ett namn (inte talaren) = berättelse
                let orig: Vec<&str> = tal_text[st..].split_whitespace().take(2).collect();
                let namn_efter_och = orig.len() == 2 && orig[0] == "Och" && (ar_namn(orig[1].trim_matches(|c: char| !c.is_alphanumeric())) || PERSONER.iter().any(|p| p.id == orig[1])) && talare.as_deref() != Some(orig[1]);
                let berattande = (rest.starts_with("och ") && !mw.iter().any(|x| TALORD.contains(&x.as_str())) && datid && mw.len() >= 4) || namn_efter_och;
                // "Då lade sig vinden …" (Mark 4:39): Då/Och/Men/Sedan + verb i dåtid utan jag/du = berättelse igen
                let mening_orig: String = delning::meningar(&tal_text[st..]).into_iter().next().unwrap_or_default();
                if rest.starts_with("och det ") || namn3 || berattande || delning::berattande(&mening_orig) { delpunkt = delpunkt.min(st); }
            }
            if s > 0 && segs.last().map(|x| x.vers == *v && !x.tal).unwrap_or(false) && forsta == s && fore.trim().is_empty() { }
            segs.push(Seg { vers: *v, tal: false, talare: None, till: None, text: klausul.to_string(), saker: "hög", not: String::new() });
            segs.push(Seg { vers: *v, tal: true, talare: talare.clone(), till: mottagare.clone(), text: tal_text[..delpunkt].to_string(), saker, not });
            if delpunkt < tal_text.len() { segs.push(Seg { vers: *v, tal: false, talare: None, till: None, text: tal_text[delpunkt..].to_string(), saker: "hög", not: String::new() }); i_tal = None; }
            else { i_tal = talare.clone().map(|t| (t, mottagare.clone())); }
            // samtalet: den som tilltalades svarar oftast härnäst
            if talare.is_some() { senaste_mottagare = mottagare.clone().or(senaste_talare.clone()).filter(|m| Some(m) != talare.as_ref()); senaste_talare = talare.clone(); }
        }
        // förra meningens subjekt: första personen i sista meningen i versen
        let berattat: String = segs.iter().filter(|s| s.vers == *v && !s.tal).map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
        for (_, id) in aktorer(&berattat, bok, *kap) { nyligen.retain(|x| *x != id); nyligen.push(id); }
        if nyligen.len() > 12 { nyligen.drain(..nyligen.len() - 12); }
        if let Some(&ls) = starter.last() { if let Some((_, id)) = aktorer(&text[ls..], bok, *kap).first() { forra_subjekt = Some(id.clone()); } else if let Some((_, id)) = aktorer(text, bok, *kap).first() { forra_subjekt = Some(id.clone()); } }
    }
    fn ord_pos(kl: &str) -> usize { for v in TALVERB { if let Some(i) = kl.find(&format!(" {v} ")).or_else(|| kl.find(&format!(" {v}:"))).or_else(|| kl.strip_prefix(*v).map(|_| 0)) { return i; } } kl.len() }

    // förlustfri uppdelning: segmenten ihop = kapitlet
    let platt_kap: Vec<String> = verser.iter().flat_map(|(_, t)| t.split_whitespace().map(|w| w.to_string())).collect();
    let platt_seg: Vec<String> = segs.iter().flat_map(|s| s.text.split_whitespace().map(|w| w.to_string())).collect();
    check_eq!(platt_seg, platt_kap);
    // talare ur källorna: bekräfta, ändra, eller gör "Implicit"-verser till talarens ord
    let mut implisita: HashSet<usize> = HashSet::new();
    let versnr: Vec<u32> = verser.iter().map(|(v, _)| *v).collect();
    for v in versnr {
        let Some(rad) = ext.get(&(bok.clone(), *kap, v)) else {
            // källorna har ingen talare här: en replik som bara antogs fortsätta från förra versen är berättelse
            if ext_bocker.contains(bok.as_str()) { let forsta = (0..segs.len()).find(|&i| segs[i].vers == v); for i in forsta.into_iter() { if segs[i].tal { segs[i].tal = false; segs[i].talare = None; segs[i].not.clear(); segs[i].saker = "hög"; *stat_ext.entry("fortsatt tal → berättelse (ingen talare i källorna)").or_default() += 1; } } }
            continue;
        };
        let anvandbar = |m: &str| m != "okänd";
        let huvud: Vec<&(String, String, String, String)> = rad.iter().filter(|r| !matches!(r.1.as_str(), "Alternate" | "Potential" | "Rare") && anvandbar(&r.2)).collect();
        let alla: Vec<&String> = rad.iter().filter(|r| anvandbar(&r.2)).map(|r| &r.0).collect();
        let tal_idx: Vec<usize> = (0..segs.len()).filter(|&i| segs[i].vers == v && segs[i].tal).collect();
        if tal_idx.is_empty() {
            // hela versen är en persons tal utan anföring (profetior, Jobs tal …)
            if let Some(r) = huvud.iter().find(|r| r.1.starts_with("Implicit")) {
                let idx: Vec<usize> = (0..segs.len()).filter(|&i| segs[i].vers == v).collect();
                for i in idx { segs[i].tal = true; segs[i].talare = Some(r.0.clone()); segs[i].saker = "implicit"; segs[i].not.clear(); implisita.insert(i); }
                *stat_ext.entry("implicit: hela versen är talarens ord").or_default() += 1;
            }
            continue;
        }
        // samtal mellan två (Dialogue): replikerna växlar; ett namn i anföringssatsen avgör, "han" i en bisats efter den andres namn = den andre
        let par: Vec<String> = { let mut v: Vec<String> = Vec::new(); for r in &huvud { if !v.contains(&r.0) && !r.0.contains(" och ") { v.push(r.0.clone()); } } v };
        if par.len() == 2 && tal_idx.len() >= 2 && huvud.iter().any(|r| r.1 == "Dialogue" || r.1 == "Normal") {
            let mut vantad = 0usize; // index i par för nästa replik
            for &i in &tal_idx {
                let intro = if i > 0 && !segs[i - 1].tal && segs[i - 1].vers == v { segs[i - 1].text.clone() } else { String::new() };
                let l = intro.to_lowercase();
                let mut delar: Vec<&str> = vec![l.as_str()];
                for sep in [" att ", " som ", " när ", " eftersom "] { if let Some(sista) = delar.last().copied() { if let Some(p) = sista.rfind(sep) { delar.pop(); delar.push(&sista[..p]); delar.push(&sista[p + sep.len()..]); } } }
                let subjekt_i = |t: &str| -> Option<String> { let a = aktorer(t, bok, *kap); a.iter().find(|(pos, id)| { let f = format!(" {}", &t[..*pos]); par.contains(id) && ![" till ", " på "].iter().any(|p| f.ends_with(p)) }).map(|(_, id)| id.clone()) };
                let sista = delar.last().copied().unwrap_or("");
                let vald = if let Some(x) = subjekt_i(sista) { Some(x) }
                    else if delar.len() > 1 && (sista.contains("han ") || sista.contains("hon ")) { delar[..delar.len() - 1].iter().find_map(|d| subjekt_i(d)).map(|x| if x == par[0] { par[1].clone() } else { par[0].clone() }) }
                    else { None };
                let t = vald.unwrap_or_else(|| par[vantad % 2].clone());
                if segs[i].talare.as_deref() == Some(t.as_str()) { *stat_ext.entry("bekräftad av källorna").or_default() += 1; } else {
                    andringar.push(format!("{bok} {kap}:{v}\t{}\t{}\t{}", segs[i].talare.clone().unwrap_or_else(|| "okänd".into()), t, segs[i].text.split_whitespace().take(10).collect::<Vec<_>>().join(" ")));
                    *stat_ext.entry("ändrad enligt källorna (samtal)").or_default() += 1;
                }
                vantad = if t == par[0] { 1 } else { 0 };
                segs[i].talare = Some(t); segs[i].saker = "hög"; segs[i].not.clear();
            }
            continue;
        }
        let mut anvanda: Vec<String> = Vec::new();
        for &i in &tal_idx {
            let var = segs[i].talare.clone();
            if var.as_ref().map(|t| alla.contains(&t)).unwrap_or(false) { segs[i].saker = "hög"; segs[i].not.clear(); anvanda.push(var.unwrap()); *stat_ext.entry("bekräftad av källorna").or_default() += 1; continue; }
            if let Some(r) = huvud.iter().find(|r| !anvanda.contains(&r.0)).or(huvud.first()) {
                segs[i].talare = Some(r.0.clone()); segs[i].saker = "hög";
                andringar.push(format!("{bok} {kap}:{v}\t{}\t{}\t{}", var.clone().unwrap_or_else(|| "okänd".into()), r.0, segs[i].text.split_whitespace().take(10).collect::<Vec<_>>().join(" ")));
                segs[i].not = format!("ändrad enligt Glyssen/Clear (gissning var: {})", var.unwrap_or_else(|| "okänd".into()));
                anvanda.push(r.0.clone());
                *stat_ext.entry("ändrad enligt källorna").or_default() += 1;
                // flera som talar tillsammans ("Orpa och Rut") visas som textruta med båda namnen
                if r.0.contains(" och ") || r.0.contains(" m.fl.") { segs[i].saker = "implicit"; implisita.insert(i); }
            } else { *stat_ext.entry("källan har bara osäkra/okända talare").or_default() += 1; }
        }
    }
    implisita_tot += implisita.len();
    // rättelser från granskningen går före gissningarna
    let mut rattade = 0usize;
    for s in segs.iter_mut().filter(|s| s.tal) {
        let r = format!("{bok} {kap}:{}", s.vers);
        let borjan = s.text.split_whitespace().take(5).collect::<Vec<_>>().join(" ");
        if let Some((_, _, t)) = ratt::RATTELSER.iter().find(|(rr, b, _)| *rr == r && borjan.starts_with(b.trim())) {
            if *t == "berättare" { s.tal = false; s.talare = None; } else { s.talare = Some(t.to_string()); }
            s.saker = "hög"; s.not.clear(); rattade += 1;
        }
    }
    stat_rattade += rattade;
    for (i, s) in segs.iter().enumerate().filter(|(_, s)| s.tal && s.saker != "hög" && s.saker != "implicit") {
        let inledning = if i > 0 && !segs[i - 1].tal && segs[i - 1].vers == s.vers { segs[i - 1].text.trim().to_string() } else { String::new() };
        let borjan = s.text.split_whitespace().take(12).collect::<Vec<_>>().join(" ");
        let skal = if s.not.contains("fortsätta") { "talet fortsätter från förra versen" } else if s.not.contains("turordning") { "turordning i samtalet" } else if s.not.contains("samma talare") { "samma talare, ny mottagare" } else if s.not.contains("senaste talaren") { "senaste talaren" } else if s.not.contains("förra meningens") { "förra meningens subjekt" } else if s.not.contains("senast nämnda") { "senast nämnda person" } else { "vet inte" };
        let saker = if s.talare.is_none() { "okänd" } else { s.saker };
        noter.push(format!("{bok} {kap}:{}\t{saker}\t{}\t{skal}\t{inledning}\t{borjan}", s.vers, s.talare.clone().unwrap_or_default()));
    }

    // ---------- 2. rutor ----------
    let kaptext = verser.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" ").to_lowercase();
    // plats ur hela ord i textens ordning; "hus" bara när någon är i/går in i huset
    fn plats_ur(t: &str) -> Option<&'static str> {
        let w = ord(t);
        for i in 0..w.len() {
            let Some((_, p)) = PLATSORD.iter().find(|(o, _)| *o == w[i]) else { continue };
            if matches!(w[i].as_str(), "hus" | "huset" | "tältet" | "synagogan" | "templet") && !(i > 0 && ["i", "in", "till", "inne"].contains(&w[i - 1].as_str())) { continue; }
            // en stad är platsen bara när någon är i, går till eller kommer in i den ("de från Jerusalem" är folk, inte plats)
            if *p == "stad" && !(i > 0 && ["i", "in", "till", "mot", "inne", "utanför", "närmare", "nära"].contains(&w[i - 1].as_str())) { continue; }
            return Some(*p);
        }
        None
    }
    let plats_kap = plats_ur(&kaptext).unwrap_or("ang");
    let mut forra_plats = plats_kap;
    let mut figurer: BTreeSet<String> = BTreeSet::new();
    let mut m = String::new();
    let mut vi = 0usize;
    let mut forsta_ruta = true;
    let mut forra_med: Vec<String> = Vec::new();
    // regissörens minne: tidigare skott, plats och samtal i scenen
    let mut skott: Vec<(String, String)> = Vec::new();
    let mut regi_plats = String::new();
    let mut helsida_anvand = false;
    let mut kap_rubrik = false;
    // ortens namn bärs med genom kapitlen tills en ny ort nämns
    if ort_nu.is_empty() { ort_nu = format!("{bok}{kap}"); }
    let mut sned_anvand = false;
    // pågående liknelse (Jesus berättar, inga namngivna personer i texten) och dess huvudperson
    let mut liknelse_pagar = false;
    let mut liknelse_vem = String::from("Mannen");
    let mut liknelse_plats: &str = "antik_by";
    // besatta i kapitlet: skuggskenet följer personen tills anden far ut
    let mut besatta: Vec<String> = Vec::new();
    let mut forsta_ruta_i_kap = true;
    let mut samtal: Option<(String, String)> = None;
    // gruppera segment per vers (korta berättarverser utan tal slås ihop två och två)
    let mut grupper: Vec<Vec<Seg>> = Vec::new();
    for (v, _) in verser {
        let g: Vec<Seg> = segs.iter().filter(|s| s.vers == *v).cloned().collect();
        let kort = g.iter().all(|s| !s.tal) && g.iter().map(|s| s.text.split_whitespace().count()).sum::<usize>() < 18;
        match grupper.last_mut() { Some(f) if kort && f.iter().all(|s| !s.tal) && f.iter().map(|s| s.text.split_whitespace().count()).sum::<usize>() < 18 && f.iter().map(|s| s.vers).collect::<BTreeSet<_>>().len() < 2 => f.extend(g), _ => grupper.push(g) }
    }
    for g in &grupper {
        vi += 1;
        let text_g = g.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
        let tl = { let b: String = g.iter().filter(|s| !s.tal).map(|s| s.text.as_str()).collect::<Vec<_>>().join(" "); if b.trim().is_empty() { String::new() } else { b.to_lowercase() } };
        // plats och tid ur texten
        let mut plats = plats_ur(&tl).unwrap_or(forra_plats);
        if ort_bok != *bok { ort_bok = bok.to_string(); ort_nu = format!("{bok}{kap}"); }
        {
            let w: Vec<&str> = g.iter().filter(|s| !s.tal).map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ").leak().split(|c: char| !c.is_alphanumeric() && c != '-').filter(|s| !s.is_empty()).collect();
            for i in 1..w.len() {
                if regi::ORTER.contains(&w[i]) && ["i", "till", "in", "mot", "vid", "nära", "utanför", "på", "heter", "kallas", "kallades"].contains(&w[i - 1].to_lowercase().as_str()) { ort_nu = w[i].to_string(); }
            }
            if w.iter().any(|x| x.starts_with("gerasenernas") || x.starts_with("gadarenernas")) { ort_nu = "Gerasa".into(); }
            // Jesu hemstad nämns ofta utan namn
            if ["MAT", "MRK", "LUK", "JHN"].contains(&bok.as_str()) && w.iter().any(|x| x.starts_with("hemstad") || x.starts_with("fädernestad")) { ort_nu = "Nasaret".into(); }
        }
        // poesi, vishet och brev: bildspråk ("graven", "havet") byter inte plats; talaren sitter i en passande miljö
        if let Some((_, p)) = regi::FAST_PLATS.iter().find(|(b, _)| *b == bok.as_str()) { plats = p; }
        // syndafloden (1 Mos 6–9): vatten och regn, ingen flod
        let mut vader_extra = "";
        let syndaflod = *bok == "GEN" && (6..=9).contains(kap);
        if syndaflod && ["floden", "vattnet", "vattnen", "regn", "regnet", "arken"].iter().any(|x| ord(&tl).iter().any(|y| y == x)) { plats = "hav"; if ord(&tl).iter().any(|y| y == "regn" || y == "regnet" || y == "floden") { vader_extra = ", regn"; } }
        if *bok == "GEN" && *kap == 1 { plats = if ["vatten", "hav", "valar", "fiskar"].iter().any(|w| tl.contains(w)) { "hav" } else if ["ljus", "mörker"].iter().any(|w| tl.contains(w)) && !tl.contains("jorden frambringa") { "rymd" } else { "ang" }; }
        forra_plats = plats;
        let tid = TIDSORD.iter().find(|(o, _)| ord(&tl).iter().any(|w| w == o)).map(|(_, t)| *t).unwrap_or("dag");
        // personer: talare, mottagare och nämnda
        let mut med: Vec<String> = Vec::new();
        for s in g { for x in [&s.talare, &s.till] { if let Some(x) = x { if !med.contains(x) { med.push(x.clone()); } } } }
        let berattelse: String = g.iter().filter(|s| !s.tal).map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
        for (_, id) in aktorer(&berattelse, bok, *kap) { if !med.contains(&id) { med.push(id); } }
        let bw = ord(&berattelse);
        // i en pågående liknelse syftar "han/hon" på liknelsens person, inte på folket runt Jesus
        if liknelse_pagar && med.iter().all(|x| x == "Gud") && ["MAT", "MRK", "LUK", "JHN"].contains(&bok.as_str()) && bw.iter().any(|w| ["han", "hon", "honom", "henne", "sig"].contains(&w.as_str())) { med.push(liknelse_vem.clone()); }
        if med.iter().all(|x| x == "Gud") && bw.iter().any(|w| ["de", "dem", "han", "hon", "honom", "henne", "sig"].contains(&w.as_str())) {
            for x in &forra_med { if x != "Gud" && !med.contains(x) { med.push(x.clone()); } }
        }
        // ---------- ingen tom ruta: någon ska alltid finnas i bild ----------
        // 1) någon berättar en liknelse/bild (tal av en person som inte syns): liknelsens folk i en egen bildvärld
        // 2) poesi, vishet, profeter och brev: bokens talare
        // 3) berättelse som nämner folk: folket
        let mut liknelse = liknelse_pagar && med.len() == 1 && med[0] == liknelse_vem;
        if med.iter().all(|x| x == "Gud") {
            let tal_av_osynlig = g.iter().any(|s| s.tal && s.talare.as_deref().map(|t| t != "Gud").unwrap_or(false));
            // hela rutans text (även tal), gemener: lagtexter och liknelser är tal, inte berättelse
            let hel = g.iter().map(|s| s.text.to_lowercase()).collect::<Vec<_>>().join(" ");
            let evangelium = ["MAT", "MRK", "LUK", "JHN"].contains(&bok.as_str());
            if evangelium && (tal_av_osynlig || liknelse_pagar || forra_med.iter().any(|x| x == "Jesus")) {
                if let Some(v) = regi::LIKNELSEFOLK.iter().find(|(o, _)| hel.contains(o)).map(|x| x.1) { liknelse_vem = v.to_string(); }
                med.push(liknelse_vem.clone());
                liknelse = true;
            } else if ["EXO", "LEV", "NUM"].contains(&bok.as_str()) && ["herren", "gud", "offer", "präst", "altar", "du ska", "ni ska"].iter().any(|w| hel.contains(w)) {
                // lagtexterna: den som tar emot (Mose) eller den som utför (prästen vid altaret), aldrig lösa föremål
                med.push(if ["präst", "offer", "altar", "brännoffer", "rökelse"].iter().any(|w| hel.contains(w)) { "Prästen".to_string() } else { "Mose".to_string() });
            } else if let Some((_, t)) = regi::BOKTALARE.iter().find(|(b, _)| *b == bok.as_str()) {
                med.push(t.to_string());
                // den som tilltalas: "min son" (Ordspråksboken), "bröder" (breven)
                if hel.contains("min son") || hel.contains("mina söner") { med.push("Sonen".to_string()); }
                else if hel.contains("bröder") { med.push("Församlingen".to_string()); }
            } else if ord(&hel).iter().any(|w| regi::FOLKORD.contains(&w.as_str())) {
                med.push("Folket".to_string());
            }
        }
        if liknelse {
            let w = ord(&tl);
            let har = |l: &[&str]| w.iter().any(|x| l.iter().any(|y| x.starts_with(y)));
            plats = if har(&["så", "sådd", "jord", "åker", "skörd", "säd", "senapskorn", "törne"]) { "aker" } else if har(&["vingård", "vinträd"]) { "vingard" } else if har(&["får", "herde", "hjord"]) { "ang" } else if har(&["hus", "lampa", "ljus", "mynt", "drachm"]) { "rum" } else if har(&["fisk", "nät", "hav"]) { "galilee" } else if liknelse_pagar { liknelse_plats } else { "antik_by" };
            liknelse_plats = plats;
        }
        if !liknelse { liknelse_vem = String::from("Mannen"); }
        // "sa en liknelse" / "lärde dem i liknelser": de följande rutorna utan namn är liknelsens värld
        liknelse_pagar = liknelse || (tl.contains("liknelse") && !tl.contains("frågade"));
        med.truncate(4);
        // liknelsens folk är inte "de förra" i berättelsen: Jesus står kvar som den som talar
        if !liknelse { forra_med = med.clone(); }
        let gud = med.iter().any(|x| x == "Gud");
        let synliga: Vec<&String> = med.iter().filter(|x| *x != "Gud").collect();
        // föremål ur ordlistan (berättelsen först), inte personer
        let mut saker: Vec<String> = Vec::new();
        for s in g.iter().filter(|s| !s.tal).chain(g.iter().filter(|s| s.tal)) {
            let ordlista_s = ord(&s.text);
            for (wi, w) in ordlista_s.iter().enumerate() {
                let w = w.clone();
                // "får" är oftast ett verb; som djur står det efter ägare/räkneord ("sina får", "tusen får")
                let fore = if wi > 0 { ordlista_s[wi - 1].as_str() } else { "" };
                let ar_djuret = w == "får" && ["ett", "sina", "sitt", "hans", "hennes", "deras", "mina", "dina", "era", "våra", "alla", "många", "tusen", "hundra", "två", "tre", "fyra", "fem", "sex", "sju", "tio", "bland", "oxar", "nötkreatur", "getter", "lamm"].contains(&fore);
                if !ar_djuret && (reg::TVETYDIGA.contains(&w.as_str()) || grundform(&w).map(|g| reg::TVETYDIGA.contains(&g.as_str())).unwrap_or(false)) { continue; }
                // bibliska föremål och djur (egenritade) går före ordlistan; "arken" i 1 Mos är Noaks ark
                if let Some(_) = serieverk::begrepp::bibelord::bibelord(&w) {
                    let ny = if (w == "arken") && bok == "GEN" { "arkbåt".to_string() } else { w.clone() };
                    if !saker.contains(&ny) && saker.len() < 3 { saker.push(ny); }
                    continue;
                }
                if *bok == "GEN" && (6..=9).contains(kap) && (w.starts_with("flod") || w.starts_with("vatt")) { continue; }
                let Some(gf) = grundform(&w) else { continue };
                let post = ORDLISTA.iter().find(|o| o.sv.contains(&gf.as_str()));
                if post.map(|o| matches!(o.form, Some(BForm::Figur) | Some(BForm::Gudsljus))).unwrap_or(true) { continue; }
                if PERSONER.iter().any(|p| p.alias.iter().any(|(al, _, _, _)| *al == gf)) { continue; }
                if !saker.contains(&gf) && saker.len() < 3 { saker.push(gf); }
            }
        }
        let n_tal = g.iter().filter(|s| s.tal).count();
        // ---------- regi: skott, vinkel, effekt ----------
        let har = |l: &[&str]| { let t = format!(" {tl} "); l.iter().any(|w| t.contains(&format!(" {w}"))) };
        let ny_scen = forsta_ruta || plats != regi_plats;
        let gud_talar = g.iter().any(|s| s.tal && s.talare.as_deref() == Some("Gud"));
        let talare_i_rutan: Vec<String> = g.iter().filter(|s| s.tal).filter_map(|s| s.talare.clone()).collect();
        let tvasamtal = n_tal > 0 && synliga.len() == 2 && !gud_talar;
        // bildspråk i poesi och brev: inga landmärken (grav, berg, båt …) inne i talarens rum
        if regi::FAST_PLATS.iter().any(|(b, _)| *b == bok.as_str()) { saker.retain(|s| serieverk::begrepp::bibelord::bibelord(s).map(|(_, h, _)| h < 1.6).unwrap_or(true)); }
        // solen finns redan på himlen; ett äpple i en sädesåker är fel bild
        saker.retain(|s| !s.starts_with("sol") && !(plats == "aker" && s.starts_with("frukt")));
        let ge_insert = n_tal == 0 && synliga.len() <= 1 && saker.iter().any(|s| serieverk::begrepp::bibelord::bibelord(s).map(|(_, h, _)| h < 2.5).unwrap_or(false)) && har(regi::GE);
        let (mut bild, mut vinkel, mut fx): (&str, &str, Vec<&str>) = ("helbild", "", Vec::new());
        if ny_scen && n_tal > 0 { bild = "helbild"; }
        else if ny_scen { bild = "total"; if !matches!(plats, "rum" | "grotta") && synliga.len() <= 3 { vinkel = "ovanifrån"; } }
        // snett perspektiv bara en gång per kapitel, vid det första våldsamma ögonblicket
        // våld: helbild, rak kamera (sneda bilder används inte)
        else if har(regi::VALD) { bild = "helbild"; let _ = &mut sned_anvand; }
        else if har(regi::MAKT) { bild = if synliga.len() <= 2 { "halvbild" } else { "helbild" }; vinkel = "underifrån"; if har(regi::UPPENBARELSE) { fx.push("fokus"); } }
        else if har(regi::ODMJUK) && !synliga.is_empty() { bild = "helbild"; vinkel = "ovanifrån"; }
        else if gud_talar && !synliga.is_empty() { bild = if synliga.len() == 1 { "halvbild" } else { "helbild" }; vinkel = "ovanifrån"; }
        else if ge_insert && skott.last().map(|s| s.1 != "detalj").unwrap_or(true) { bild = "helbild"; vinkel = "detalj"; }
        else if tvasamtal {
            let par = { let mut p = vec![synliga[0].to_string(), synliga[1].to_string()]; p.sort(); (p[0].clone(), p[1].clone()) };
            // samma par fortsätter prata: skott/motskott över axeln
            if samtal.as_ref() == Some(&par) { bild = "halvbild"; vinkel = "överaxel"; } else { bild = "halvbild"; }
            samtal = Some(par);
        }
        else if n_tal > 0 && synliga.len() == 1 { bild = "närbild"; }
        else if n_tal > 0 { bild = "halvbild"; }
        // berättelse utan repliker: växla avstånd; resa sig/stå = underifrån, förflyttning = helbild
        else if !synliga.is_empty() {
            if har(&["stod upp", "reste sig", "steg fram", "stod ", "trädde fram"]) && synliga.len() <= 2 { bild = "halvbild"; vinkel = "underifrån"; }
            else if har(&["gick", "kom ", "drog", "vandrade", "for ", "flydde", "sprang"]) { bild = "helbild"; }
            else if synliga.len() <= 2 { bild = ["halvbild", "närbild", "helbild"][skott.len() % 3]; }
        }
        if !tvasamtal { samtal = None; }
        if (har(regi::NATT) && har(regi::ELD)) && skott.last().map(|s| !s.1.contains("siluett")).unwrap_or(true) && !synliga.is_empty() { fx.push("siluett"); }
        // variation: aldrig tre likadana skott i rad
        let nu = (bild.to_string(), format!("{vinkel}{}", fx.join("")));
        if skott.len() >= 2 && skott[skott.len() - 1] == nu && skott[skott.len() - 2] == nu {
            bild = match bild { "närbild" => "halvbild", "halvbild" => if synliga.len() == 1 { "närbild" } else { "helbild" }, "helbild" => "halvbild", b => b };
            if vinkel == "överaxel" { vinkel = ""; }
        }
        // talaren i närbild/över axeln ska synas: inga bubblor från någon som inte är med
        let _ = &talare_i_rutan;
        skott.push((bild.to_string(), format!("{vinkel}{}", fx.join(""))));
        regi_plats = plats.to_string();
        *stat_skott.entry(format!("{bild}{}{}", if vinkel.is_empty() { String::new() } else { format!("+{vinkel}") }, fx.iter().map(|x| format!("+{x}")).collect::<String>())).or_default() += 1;
        forsta_ruta = false;
        stat_rutor += 1;
        let extra = [vinkel].iter().filter(|v| !v.is_empty()).map(|v| format!(", {v}")).chain(fx.iter().map(|x| format!(", {x}"))).collect::<String>();
        // rutans storlek: vändpunkter som helsida (högst en per kapitel), öppning och uppenbarelse som halvsida,
        // höga motiv (jätte, kors, ensam figur underifrån) som hög ruta, detaljer som små rutor
        let vandpunkt = har(&["korsfäste", "uppstått", "uppstod", "havet klövs", "delade havet", "skapade gud människan", "ordet blev kött", "togs upp till himlen", "for upp till himlen", "himlen öppnades"]);
        let storlek = if vandpunkt && !helsida_anvand { helsida_anvand = true; Some("helsida") }
            else if (forsta_ruta_i_kap || fx.contains(&"fokus")) && n_tal == 0 { Some("halvsida") }
            else if (vinkel == "underifrån" && synliga.len() == 1) || saker.iter().any(|s| matches!(s.as_str(), "kors" | "korset" | "spjut" | "stege")) || synliga.iter().any(|x| PERSONER.iter().any(|p| p.id == x.as_str() && p.utseende.contains("jättestor"))) { Some("hög") }
            else if vinkel == "detalj" { Some("liten") }
            else { None };
        forsta_ruta_i_kap = false;
        let bred = storlek.is_none() && (ny_scen || text_g.split_whitespace().count() > 45 || fx.contains(&"fokus"));
        // ny plats = en stad: först en helsida över hela staden (utan text), sedan in till personerna.
        // Högst var fjärde kapitel per bok, så att samma stad inte etableras om och om igen.
        if ny_scen && plats == "stad" && etablerad.get(bok.as_str()).map(|k| *kap >= k + 4).unwrap_or(true) {
            etablerad.insert(bok.to_string(), *kap);
            stat_etablering += 1;
            m += &format!("\nruta: stadsvy, {tid}, total, helsida\n");
        }
        // totalbild i en stad: hela staden bakom personerna i stället för en tom gata
        let plats_ut = if bild == "total" && plats == "stad" { "stadsvy" } else { plats };
        m += &format!("\nruta: {plats_ut}, {tid}, {bild}{vader_extra}{extra}{}{}{}\n", if liknelse { ", liknelse" } else { "" }, if bred { ", bred" } else { "" }, storlek.map(|s| format!(", {s}")).unwrap_or_default());
        m += &format!("ort: {ort_nu}\n");
        // pose och uttryck för den som handlar (första personen) ur verben och känslorna i berättelsen
        let pose = regi::POSE.iter().find(|(w, _)| har(&[*w])).map(|(_, p)| *p);
        let kansla = regi::KANSLA.iter().find(|(w, _)| har(&[*w])).map(|(_, k)| *k);
        if bild == "total" && !kap_rubrik { kap_rubrik = true; m += &format!("text nere: {} {kap}\n", boknamn.get(bok).cloned().unwrap_or(bok.clone())); }
        if !synliga.is_empty() || !saker.is_empty() {
            let rad: Vec<String> = synliga.iter().enumerate().map(|(i, x)| {
                let mut mods: Vec<&str> = if i == 0 { pose.iter().chain(kansla.iter()).copied().collect() } else { kansla.filter(|_| i < 2 && n_tal == 0).into_iter().collect() };
                // jättar (Goliat) ritas större
                if PERSONER.iter().any(|p| p.id == x.as_str() && p.utseende.contains("jättestor")) { mods.push("jättestor"); }
                let namn = if pronomen(x) == "de" { format!("3 {x}") } else { x.to_string() };
                if mods.is_empty() { namn } else { format!("{namn} ({})", mods.join(", ")) }
            }).chain(saker.iter().cloned()).collect();
            m += &format!("från vänster: {}\n", rad.join(", "));
        }
        for x in &synliga { figurer.insert(x.to_string()); }
        // ---------- handlingar: vem talar till vem, vem gör vad mot vem ----------
        {
            let vers0 = g.first().map(|s| s.vers).unwrap_or(0);
            let syns = |x: &str| synliga.iter().any(|y| y.as_str() == x);
            let mut rader_h: Vec<(String, &str, String)> = Vec::new();
            // tal: mottagaren är den som nämns efter "till" i anföringen, annars den andra synliga personen
            for s in g.iter().filter(|s| s.tal) {
                let Some(t) = s.talare.clone() else { continue };
                if !syns(&t) { continue; }
                let mot = aktorer(&berattelse, bok, *kap).into_iter().map(|(_, id)| id).find(|id| *id != t && syns(id) && berattelse.to_lowercase().contains(&format!("till {}", id.to_lowercase())))
                    .or_else(|| synliga.iter().map(|x| x.to_string()).find(|x| *x != t && synliga.len() == 2));
                if let Some(m) = mot { if !rader_h.iter().any(|r| r.0 == t && r.1 == "talar till") { rader_h.push((t, "talar till", m)); } }
            }
            // handlingar i berättelsen: person före verbet gör, person efter är målet
            let bl = berattelse.to_lowercase();
            let pers = aktorer(&berattelse, bok, *kap);
            for (ord, klass) in handlingar::UPPTACK {
                let Some(pos) = bl.find(ord) else { continue };
                let a = pers.iter().filter(|(p, id)| *p < pos && syns(id)).last().map(|x| x.1.clone());
                let b = pers.iter().filter(|(p, id)| *p > pos && syns(id)).next().map(|x| x.1.clone());
                let Some(a) = a else { continue };
                let fras = handlingar::HANDLINGAR.iter().find(|h| h.klass == *klass).map(|h| h.fraser[0]).unwrap_or("");
                if let Some(b) = b.filter(|b| *b != a) { rader_h.push((a, fras, b)); } else if matches!(*klass, "fly") { rader_h.push((a, fras, String::new())); }
                break;
            }
            // besatt: personen närmast före ordet (inte Jesus)
            if let Some(pos) = handlingar::BESATT.iter().find_map(|w| tl.find(w)).filter(|_| !["makt att", "drivit ut", "hade drivit", "hade varit", "blivit botade", "botats", "befriad", "farit ut", "for ut"].iter().any(|x| tl.contains(x))) {
                // en enskild människa (inte en grupp, inte anden själv); hittas ingen sådan lämnas det hellre ospecificerat
                let ok = |id: &str| id != "Jesus" && id != "Satan" && pronomen(id) != "de" && !id.to_lowercase().contains("and");
                if let Some(a) = pers.iter().filter(|(p, id)| *p <= pos + 30 && syns(id) && ok(id)).last().map(|x| x.1.clone()) { rader_h.push((a, "är besatt", String::new())); }
                // "en man med en oren ande" utan namn: mannen ställs in i rutan
                else if ["en man", "en kvinna", "en pojke", "en flicka"].iter().any(|x| tl[..pos.min(tl.len())].rfind(x).map(|q| pos - q < 40).unwrap_or(false)) {
                    let vem = if tl.contains("en kvinna") { "Kvinnan" } else if tl.contains("en pojke") { "Pojken" } else if tl.contains("en flicka") { "Flickan" } else { "Mannen" };
                    figurer.insert(vem.to_string());
                    rader_h.push((vem.to_string(), "är besatt", String::new()));
                }
            }
            for (a, v, _) in &rader_h { if *v == "är besatt" && !besatta.contains(a) { besatta.push(a.clone()); } }
            for b in besatta.clone() { if syns(&b) && !rader_h.iter().any(|r| r.0 == b && r.1 == "är besatt") { rader_h.push((b, "är besatt", String::new())); } }
            if ["for ut ur", "far ut ur", "farit ut", "for ut", "blev ren", "blev frisk"].iter().any(|x| tl.contains(x)) { besatta.clear(); }
            for (a, v, b) in &rader_h {
                m += &format!("handling: {a} {v}{}\n", if b.is_empty() { String::new() } else { format!(" {b}") });
                handlingsdb.push(format!("{bok}\t{kap}\t{vers0}\t{a}\t{v}\t{b}"));
            }
        }
        // Gud syns aldrig i bild: hans ord blir berättarröst (textruta med namnet), aldrig en figur eller ett ljus
        let _ = gud;
        // i arken: personerna står på däck
        if saker.iter().any(|s| s == "arkbåt") && (tl.contains("i arken") || tl.contains("ur arken") || plats == "hav") { for x in &synliga { m += &format!("{x} på arkbåt\n"); } }
        else if plats == "hav" && !synliga.is_empty() && syndaflod { if let Some(i) = m.rfind("\nruta: hav,") { m.replace_range(i..i + "\nruta: hav,".len(), "\nruta: strand,"); } }
        // grupper ur texten (2.5D): "steg i båten", "red på åsnan", "satt på tronen", "låg på bädden" → personen hör till saken
        {
            const BARARE: &[&str] = &["båt", "skepp", "åsn", "häst", "kamel", "tron", "bädd", "bår", "säng", "bänk", "stol", "vagn"];
            const LAGESVERB: &[&str] = &["steg", "stiger", "satt", "sitter", "satte sig", "red", "rider", "låg", "ligger", "lade sig", "gick ombord", "var"];
            let berattelse: String = g.iter().filter(|s| !s.tal).map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
            for mening in berattelse.split(|c: char| matches!(c, '.' | ';' | ':' | '!' | '?')) {
                let ml = format!(" {}", mening.to_lowercase());
                for sak in saker.iter().filter(|s| BARARE.iter().any(|b| s.starts_with(b))) {
                    for (prep, rel) in [("i", "i"), ("på", "på")] {
                        let Some(p) = ["", "en ", "ett "].iter().find_map(|art| ml.find(&format!(" {prep} {art}{sak}"))) else { continue };
                        // subjektet och verbet ska stå i samma sats som platsen: inget kommatecken och ingen bisats ("en som satt på tronen") emellan
                        let samma_sats = |fran: usize| { let k = &ml[fran.min(p)..p]; !k.contains(',') && !k.contains(" som ") && LAGESVERB.iter().any(|v| k.contains(&format!(" {v}"))) };
                        let mut vem: Vec<String> = aktorer(mening, bok, *kap).into_iter().filter(|(pos, id)| pos + 1 < p && samma_sats(pos + 1) && synliga.iter().any(|s| *s == id)).map(|(_, id)| id).collect();
                        // "han steg i båten": bara om exakt en synlig person passar pronomenet (annars vet vi inte vem)
                        if vem.is_empty() { if let Some((hp, h)) = [" han ", " hon "].iter().filter_map(|h| ml[..p].rfind(h).map(|i| (i, h.trim()))).max() { if samma_sats(hp) {
                            let passar: Vec<&&String> = synliga.iter().filter(|s| pronomen(s) == h).collect();
                            if passar.len() == 1 { vem.push(passar[0].to_string()); }
                        } } }
                        vem.dedup();
                        for x in vem.iter().take(3) { let rad = format!("{x} {rel} {sak}\n"); if !m.contains(&rad) { m += &rad; } }
                    }
                }
            }
        }
        // text och repliker i läsordning (berättelse efter tal => ny ruta med samma scen)
        let scen_huvud = m.rsplit("\nruta: ").next().unwrap_or("").to_string();
        let mut har_tal = false;
        for s in g {
            let t = s.text.trim();
            if t.is_empty() { continue; }
            bitar_kontroll.push((format!("{bok} {kap}:{}", s.vers), t.to_string()));
            let vnr = if !s.tal && (verser.iter().find(|(v, _)| *v == s.vers).map(|(_, vt)| vt.trim_start().starts_with(t.split_whitespace().next().unwrap_or("")) ).unwrap_or(false)) && !m.contains(&format!("[{}] ", s.vers)) { format!("[{}] ", s.vers) } else { String::new() };
            if !s.tal {
                stat_ber += 1;
                if har_tal { m += &format!("\nruta: {scen_huvud}"); if !m.ends_with('\n') { m.push('\n'); } har_tal = false; stat_rutor += 1; }
                m += &format!("text: {vnr}{t}\n");
            } else {
                stat_tal += 1;
                let vem = s.talare.clone().unwrap_or_else(|| "okänd".into());
                let vnr2 = if !m.contains(&format!("[{}] ", s.vers)) { format!("[{}] ", s.vers) } else { String::new() };
                // långt tal eller okänd talare: textruta med talarens namn (alltid tydligt vem som talar)
                // bubbla bara från någon som syns i rutan; Gud, Anden, grupper och de som inte är med får en textruta med namnet
                let syns = synliga.iter().any(|x| x.as_str() == vem.as_str());
                if s.saker == "implicit" || t.split_whitespace().count() > 40 || s.talare.is_none() || vem == "Gud" || !syns {
                    m += &format!("text ({}): {vnr2}{t}\n", if s.talare.is_none() { "talare okänd".to_string() } else { vem.clone() });
                } else {
                    if !vnr2.is_empty() { m += &format!("text: {}\n", vnr2.trim()); }
                    m += &format!("{vem} säger: {t}\n"); har_tal = true;
                }
            }
        }
        let _ = vi;
    }
    // manus för kapitlet: rubrik + figurer
    let mut huvud = format!("titel: {} {kap}\nepok: biblisk\nrutor per sida: 6\n", boknamn.get(bok).cloned().unwrap_or(bok.clone()));
    for f in &figurer {
        match PERSONER.iter().find(|p| p.id == f.as_str()) {
            Some(p) => if p.utseende != "gudsljus" { huvud += &format!("figur: {} = {}\n", p.id, p.utseende); },
            None if ROLLER.iter().any(|r| r.1 == f.as_str()) => { let r = ROLLER.iter().find(|r| r.1 == f.as_str()).unwrap(); huvud += &format!("figur: {} = {}\n", r.1, r.2); }
            // namn utanför registret: allmän biblisk man, utseendet följer namnet (samma namn = samma gubbe)
            None => { let kv = match ext_kon.get(f).map(|s| s.as_str()) { Some("Female") => true, Some("Male") => false, _ => serieverk::former::utseende(f, &serieverk::manus::Mods::default()).kvinna }; huvud += &format!("figur: {f} = {}\n", if kv { "kvinna" } else { "man" }); auto_namn.insert(f.clone()); }
        }
    }
    let manus = format!("{huvud}{m}");
    if !alla { mkdir("../bibel/manus")?; write(format!("../bibel/manus/{bok}-{kap:03}.txt"), &manus)?; }
    let kap_manus = format!("\nnytt kapitel\n{}", manus.lines().filter(|l| !l.starts_with("titel: ")).collect::<Vec<_>>().join("\n"));
    manus_alla += &kap_manus;
    if per_bok.last().map(|(b, _)| b != bok).unwrap_or(true) { per_bok.push((bok.clone(), format!("titel: {}\n", boknamn.get(bok).cloned().unwrap_or(bok.clone())))); }
    per_bok.last_mut().unwrap().1 += &kap_manus;
}

// ---------- 3. rendera allt och kontrollera ord för ord ----------
let data: &'static [u8] = Box::leak(read_bytes("lib/bibliotek.bin")?.into_boxed_slice());
let bib = serieverk::pack::las(data).map_err(std::io::Error::other)?;
let t1 = std::time::Instant::now();
let serie = serieverk::rendera(&manus_alla, &bib);
let rendertid = t1.elapsed();
let tspan = re(r#"<tspan[^>]*>([^<]*)</tspan>"#);
let mut renderad = String::new();
for s in &serie.sidor { for c in tspan.captures_iter(s) { renderad.push(' '); renderad.push_str(&c[1]); } }
let renderad = renderad.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"");
let utan_nr: String = renderad.split_whitespace().filter(|w| !(w.starts_with('[') && w.ends_with(']') && w[1..w.len() - 1].parse::<u32>().is_ok())).collect::<Vec<_>>().join(" ");
// i ordning: sök framåt från förra träffen (bubblor och textrutor i samma ruta kan byta plats, så backa lite)
let mut pek = 0usize;
let mut saknas: Vec<&(String, String)> = Vec::new();
for b in &bitar_kontroll {
    let t = b.1.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut fr = pek.saturating_sub(4000);
    while !utan_nr.is_char_boundary(fr) { fr -= 1; }
    match utan_nr[fr..].find(&t) { Some(i) => pek = pek.max(fr + i), None => saknas.push(b) }
}
let ord_tot: usize = kapitel.iter().flat_map(|(_, v)| v.iter()).map(|(_, t)| t.split_whitespace().count()).sum();
mkdir("../bibel/manus")?;
if alla { mkdir("../bibel/manus/bocker")?; for (i, (b, m)) in per_bok.iter().enumerate() { write(format!("../bibel/manus/bocker/{:02}-{b}.txt", i + 1), m)?; } }
let namn = if alla { "ALLA".to_string() } else { format!("{bok0}-{k0}-{k1}") };
write(format!("../bibel/manus/{namn}.txt"), &manus_alla)?;
write(format!("../bibel/manus/{namn}-noter.tsv"), format!("ref\tsäkerhet\tförslag\tskäl\tinledning\ttalets början\n{}\n", noter.join("\n")))?;
if alla { write("../bibel/manus/ALLA-andrade-talare.tsv", format!("ref\tmin gissning\tenligt källorna\ttalets början\n{}\n", andringar.join("\n")))?; }
let varn: Vec<&String> = serie.varningar.iter().filter(|v| v.contains("ingen bild")).collect();
println!("etableringsbilder (stadsvy): {stat_etablering}");
std::fs::write("../bibel/data/handlingar.tsv", handlingsdb.join("\n") + "\n")?;
println!("handlingar (vem gör vad mot vem): {} rader -> ../bibel/data/handlingar.tsv", handlingsdb.len() - 1);
println!("{} kapitel, {} verser, {} ord → {} rutor, {} sidor ({} repliker, {} berättardelar)", kapitel.len(), kapitel.iter().map(|(_, v)| v.len()).sum::<usize>(), ord_tot, stat_rutor, serie.sidor.len(), stat_tal, stat_ber);
println!("scenplan {:.0} ms, rendering {:.0} ms, totalt {:.1} s", (t1 - t0).as_secs_f64() * 1e3, rendertid.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64());
println!("noter att granska: {} (medel/låg säkerhet om talare), saknade bilder: {}", noter.len(), varn.len());
for n in noter.iter().take(12) { println!("  {n}"); }
println!("talare ur öppna källor (Glyssen/Clear): {stat_ext:?}, segment som blev talarens ord/gruppens textruta: {implisita_tot}");
{ let mut v: Vec<(&String, &usize)> = stat_skott.iter().collect(); v.sort_by(|a, b| b.1.cmp(a.1)); println!("skott: {}", v.iter().take(14).map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")); }
println!("rättelser från granskningen använda: {stat_rattade} av {}", ratt::RATTELSER.len());
println!("namn utanför registret som fick allmän figur: {} (t.ex. {})", auto_namn.len(), auto_namn.iter().take(12).cloned().collect::<Vec<_>>().join(", "));
println!("saknade textdelar i serien: {}", saknas.len());
for (r, t) in saknas.iter().take(5) { println!("  SAKNAS {r}: {t}"); }
check!(saknas.is_empty(), "bibeltext saknas i serien");
checks_done();
