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
use reg::{PERSONER, PLATSORD, TALORD, TALVERB, TIDSORD};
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
fn pronomen(id: &str) -> &'static str { PERSONER.iter().find(|p| p.id == id).map(|p| p.pronomen).unwrap_or("han") }

#[derive(Clone, Debug)]
struct Seg { vers: u32, tal: bool, talare: Option<String>, till: Option<String>, text: String, saker: &'static str, not: String }

let mut noter: Vec<String> = Vec::new();
let mut auto_namn: BTreeSet<String> = BTreeSet::new();
let mut manus_alla = String::new();
let mut per_bok: Vec<(String, String)> = Vec::new(); // (bok, manus) för leverans bok för bok
let mut stat_tal = 0usize; let mut stat_ber = 0usize; let mut stat_rutor = 0usize;
let mut bitar_kontroll: Vec<(String, String)> = Vec::new(); // (ref, exakt text) för ordkontroll
let t0 = std::time::Instant::now();

for ((bok, kap), verser) in &kapitel {
    // ---------- 1. segmentera: berättelse / tal ----------
    let mut segs: Vec<Seg> = Vec::new();
    let mut i_tal: Option<(String, Option<String>)> = None; // pågående tal (talare, mottagare)
    let mut senaste_talare: Option<String> = None;
    let mut senaste_mottagare: Option<String> = None;
    let mut forra_subjekt: Option<String> = None;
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
            if w.iter().any(|x| TALVERB.contains(&x.as_str())) && !w.iter().any(|x| TALORD.contains(&x.as_str())) && !w.iter().any(|x| x == "sagt" || x == "säger") {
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
            if s > 0 { if let Some((_, _, id)) = personer_i(&text[..s], bok, *kap).first() { forra_subjekt = Some(id.to_string()); } }
            let slut = intros.get(n + 1).map(|x| x.0).unwrap_or(text.len());
            // talare: person nära talverbet (före = S-V, efter = V-S); mottagare: "till X"
            let pers = personer_i(klausul, bok, *kap);
            let kl = klausul.to_lowercase();
            let verbpos = ord_pos(&kl);
            let _ = verbpos;
            let objekt = |a0: usize| { let f = format!(" {}", &kl[..a0]); [" till ", " på "].iter().any(|p| f.ends_with(p)) };
            let subj = pers.iter().find(|(a0, _, _)| !objekt(*a0)).map(|(_, _, id)| id.to_string());
            let mottagare = pers.iter().find(|(a0, _, _)| objekt(*a0)).map(|(_, _, id)| id.to_string())
                .filter(|m| Some(m) != subj.as_ref())
                .or_else(|| if [" till honom", " till henne"].iter().any(|p| kl.contains(p)) { pers.iter().map(|(_, _, id)| id.to_string()).find(|id| Some(id) != subj.as_ref()) } else { None });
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
                let pron_sub = kw.iter().take(4).any(|w| w == "han" || w == "hon");
                match explicit {
                    Some(x) if !pron_sub => (Some(x), "hög", String::new()),
                    _ => {
                        // pronomen: ny mottagare => samma talare fortsätter; annars turordning; annars förra meningens subjekt
                        let p = if kl.contains("hon") { "hon" } else { "han" };
                        if mottagare.is_some() && mottagare != senaste_talare && senaste_talare.as_ref().map(|t| pronomen(t) == p).unwrap_or(false) { (senaste_talare.clone(), "medel", format!("\"{}\" = {} (samma talare, ny mottagare)", klausul.trim(), senaste_talare.clone().unwrap_or_default())) }
                        else if let Some(m) = senaste_mottagare.clone().filter(|m| pronomen(m) == p) { (Some(m.clone()), "medel", format!("\"{}\" = {m} (turordning i samtalet)", klausul.trim())) }
                        else if let Some(t) = senaste_talare.clone().filter(|t| pronomen(t) == p) { (Some(t.clone()), "medel", format!("\"{}\" = {t} (senaste talaren)", klausul.trim())) }
                        else if let Some(fs) = forra_subjekt.clone() { (Some(fs.clone()), "låg", format!("\"{}\" = {fs} (förra meningens subjekt)", klausul.trim())) }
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
                if rest.starts_with("och det ") || namn3 { delpunkt = delpunkt.min(st); }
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
        if let Some(&ls) = starter.last() { if let Some((_, _, id)) = personer_i(&text[ls..], bok, *kap).first() { forra_subjekt = Some(id.to_string()); } else if let Some((_, _, id)) = personer_i(text, bok, *kap).first() { forra_subjekt = Some(id.to_string()); } }
    }
    fn ord_pos(kl: &str) -> usize { for v in TALVERB { if let Some(i) = kl.find(&format!(" {v} ")).or_else(|| kl.find(&format!(" {v}:"))).or_else(|| kl.strip_prefix(*v).map(|_| 0)) { return i; } } kl.len() }

    // förlustfri uppdelning: segmenten ihop = kapitlet
    let platt_kap: Vec<String> = verser.iter().flat_map(|(_, t)| t.split_whitespace().map(|w| w.to_string())).collect();
    let platt_seg: Vec<String> = segs.iter().flat_map(|s| s.text.split_whitespace().map(|w| w.to_string())).collect();
    check_eq!(platt_seg, platt_kap);
    for s in segs.iter().filter(|s| s.tal && s.saker != "hög") { noter.push(format!("{bok} {kap}:{}\t{}\t{}", s.vers, s.saker, s.not)); }

    // ---------- 2. rutor ----------
    let kaptext = verser.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>().join(" ").to_lowercase();
    let plats_kap = PLATSORD.iter().find(|(o, _)| kaptext.contains(o)).map(|(_, p)| *p).unwrap_or("ang");
    let mut figurer: BTreeSet<String> = BTreeSet::new();
    let mut m = String::new();
    let mut vi = 0usize;
    let mut forsta_ruta = true;
    let mut forra_med: Vec<String> = Vec::new();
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
        let mut plats = PLATSORD.iter().find(|(o, _)| tl.contains(o)).map(|(_, p)| *p).unwrap_or(plats_kap);
        if *bok == "GEN" && *kap == 1 { plats = if ["vatten", "hav", "valar", "fiskar"].iter().any(|w| tl.contains(w)) { "hav" } else if ["ljus", "mörker"].iter().any(|w| tl.contains(w)) && !tl.contains("jorden frambringa") { "rymd" } else { "ang" }; }
        let tid = TIDSORD.iter().find(|(o, _)| ord(&tl).iter().any(|w| w == o)).map(|(_, t)| *t).unwrap_or("dag");
        // personer: talare, mottagare och nämnda
        let mut med: Vec<String> = Vec::new();
        for s in g { for x in [&s.talare, &s.till] { if let Some(x) = x { if !med.contains(x) { med.push(x.clone()); } } } }
        let berattelse: String = g.iter().filter(|s| !s.tal).map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
        for (_, _, id) in personer_i(&berattelse, bok, *kap) { if !med.contains(&id.to_string()) { med.push(id.to_string()); } }
        let bw = ord(&berattelse);
        if med.iter().all(|x| x == "Gud") && bw.iter().any(|w| ["de", "dem", "han", "hon", "honom", "henne", "sig"].contains(&w.as_str())) {
            for x in &forra_med { if x != "Gud" && !med.contains(x) { med.push(x.clone()); } }
        }
        med.truncate(4);
        forra_med = med.clone();
        let gud = med.iter().any(|x| x == "Gud");
        let synliga: Vec<&String> = med.iter().filter(|x| *x != "Gud").collect();
        // föremål ur ordlistan (berättelsen först), inte personer
        let mut saker: Vec<String> = Vec::new();
        for s in g.iter().filter(|s| !s.tal).chain(g.iter().filter(|s| s.tal)) {
            for w in ord(&s.text) {
                if reg::TVETYDIGA.contains(&w.as_str()) { continue; }
                let Some(gf) = grundform(&w) else { continue };
                let post = ORDLISTA.iter().find(|o| o.sv.contains(&gf.as_str()));
                if post.map(|o| matches!(o.form, Some(BForm::Figur) | Some(BForm::Gudsljus))).unwrap_or(true) { continue; }
                if PERSONER.iter().any(|p| p.alias.iter().any(|(al, _, _, _)| *al == gf)) { continue; }
                if !saker.contains(&gf) && saker.len() < 3 { saker.push(gf); }
            }
        }
        let n_tal = g.iter().filter(|s| s.tal).count();
        let bild = if forsta_ruta { "total" } else if n_tal > 0 && synliga.len() == 1 && saker.is_empty() { "närbild" } else if n_tal > 0 && synliga.len() == 2 { "halvbild" } else { "helbild" };
        forsta_ruta = false;
        stat_rutor += 1;
        m += &format!("\nruta: {plats}, {tid}, {bild}{}\n", if text_g.split_whitespace().count() > 45 { ", bred" } else { "" });
        if bild == "total" { m += &format!("text nere: {} {kap}\n", boknamn.get(bok).cloned().unwrap_or(bok.clone())); }
        if !synliga.is_empty() || !saker.is_empty() {
            let rad: Vec<String> = synliga.iter().map(|x| x.to_string()).chain(saker.iter().cloned()).collect();
            m += &format!("från vänster: {}\n", rad.join(", "));
        }
        for x in &synliga { figurer.insert(x.to_string()); }
        if gud { m += "gudsljus i luften\n"; }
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
                if t.split_whitespace().count() > 40 || s.talare.is_none() || (vem == "Gud" && t.split_whitespace().count() > 28) {
                    m += &format!("text ({}): {vnr2}{t}\n", if s.talare.is_none() { "talare okänd".to_string() } else { vem.clone() });
                } else if vem == "Gud" {
                    m += &format!("gudsljus säger: {t}\n"); har_tal = true;
                    if !vnr2.is_empty() { m = m.replacen(&format!("gudsljus säger: {t}\n"), &format!("text: {vnr2}\ngudsljus säger: {t}\n"), 1); }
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
            // namn utanför registret: allmän biblisk man, utseendet följer namnet (samma namn = samma gubbe)
            None => { let kv = serieverk::former::utseende(f, &serieverk::manus::Mods::default()).kvinna; huvud += &format!("figur: {f} = {}\n", if kv { "kvinna" } else { "man" }); auto_namn.insert(f.clone()); }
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
write(format!("../bibel/manus/{namn}-noter.tsv"), format!("ref\tsäkerhet\tnot\n{}\n", noter.join("\n")))?;
let varn: Vec<&String> = serie.varningar.iter().filter(|v| v.contains("ingen bild")).collect();
println!("{} kapitel, {} verser, {} ord → {} rutor, {} sidor ({} repliker, {} berättardelar)", kapitel.len(), kapitel.iter().map(|(_, v)| v.len()).sum::<usize>(), ord_tot, stat_rutor, serie.sidor.len(), stat_tal, stat_ber);
println!("scenplan {:.0} ms, rendering {:.0} ms, totalt {:.1} s", (t1 - t0).as_secs_f64() * 1e3, rendertid.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64());
println!("noter att granska: {} (medel/låg säkerhet om talare), saknade bilder: {}", noter.len(), varn.len());
for n in noter.iter().take(12) { println!("  {n}"); }
println!("namn utanför registret som fick allmän figur: {} (t.ex. {})", auto_namn.len(), auto_namn.iter().take(12).cloned().collect::<Vec<_>>().join(", "));
println!("saknade textdelar i serien: {}", saknas.len());
for (r, t) in saknas.iter().take(5) { println!("  SAKNAS {r}: {t}"); }
check!(saknas.is_empty(), "bibeltext saknas i serien");
checks_done();
