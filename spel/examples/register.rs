//! Probe: Versregistret – ett beslut per vers, med kvitto (prompter/PLAN-VERSREGISTER.md, steg 1–3; påbörjat
//! 2026-12-16). Byggt ur samma `las::takter` som spelets manus, så registret visar exakt vad spelet gör – inget
//! beteende ändras. Varje värde har ett kvitto (design/register.rs KALLOR): T texten, D öppna data, P seriens plan,
//! R reserv; ett tomt fält är ärvt (A) från versen före i samma scen.
//!
//! Ut:
//!   register/BOK.tsv – ögonblicksbilden per bok, incheckad: när en regel ändras visar `git diff` vilka verser som ändrades.
//!     Ingen verstext. Värden står bara där ett beslut fattas (ny scen, ny ort …); resten är ärvt.
//!   ut/register/REGISTER.md – källorna per kolumn, reglerna per bok, spärrhaken och facit.
//! Reglerna (design/register.rs REGLER): ett krav måste vara 0, de andra har ett tak (TAK) som bara får gå ner. Facit
//! (lib/register_facit.tsv: bok kap vers kolumn värde) jämförs varje körning. Brister något: exit 1.
//!   cargo run --profile snabb --example register [BOK]
#[path = "../design/register.rs"]
mod regler;
use regler::*;
use spel::regi::{Roll, Takt, H};
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Clone)]
struct Plats { typ: String, lat: f64, lon: f64 }
fn km(a: &Plats, b: &Plats) -> f64 { let (x, y) = ((a.lon - b.lon) * 111.0 * a.lat.to_radians().cos(), (a.lat - b.lat) * 111.0); (x * x + y * y).sqrt() }
fn ord(t: &str) -> Vec<String> { t.to_lowercase().split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| !w.is_empty()).map(String::from).collect() }

/// en bok: raderna i ögonblicksbilden, flaggorna per regel (med de första verserna) och källorna per kolumn
struct Bok { syftar: Vec<usize>, rader: String, flaggor: BTreeMap<&'static str, Vec<String>>, kallor: BTreeMap<(&'static str, char), usize>, verser: usize, scener: usize, varden: HashMap<(u32, u32, &'static str), String> }

fn bok(b: &str, texten: &[((u32, u32), String)], gt: bool, berattande: bool, platser: &HashMap<String, Plats>, ort_d: &HashSet<(String, u32, u32)>, forslag: &[(String, (u32, u32), (u32, u32), String)]) -> Option<Bok> {
    let takter = spel::las::takter(b, (0, 0), (u32::MAX, u32::MAX)).ok()?;
    let plan = spel::las::plan(b);
    // beviset (planen steg 2): spelet läser boken som manus-text (verk manus → ut/manus/BOK.js → Spel::ur_manus) och kör
    // samma regissör på den. Samma text här, samma väg: varje vers ska ge samma plats och samma personer i bild.
    let spelets: Vec<Takt> = {
        let r = spel::las::rader(b, (1, 1), (999, 999)).unwrap_or_default();
        let s = spel::manus::skriv_med_plan(&r, &plan);
        let reserv = spel::plats::ur_namn(spel::plats::bokplats::for_bok(b));
        spel::regi::regional(b, spel::regi::takter_ur_plan(b, spel::manus::las(&s).into_iter(), true, reserv, &spel::manus::las_plan(&s)))
    };
    let mut annat = vec![];
    // grundsanningen, bokstav för bokstav (2026-12-16: "ingenting får bli fel, inte en enda bokstav, inte en enda vers"):
    // texten som spelet visar (spelets väg, delarna ihop) är bibeltexten i verser.tsv, och varje vers finns en gång, i ordning
    let mut bokstav = vec![];
    let mut versfel = vec![];
    let i_spelet: Vec<(u32, u32)> = spelets.iter().map(|t| (t.kap, t.vers)).collect();
    if i_spelet != texten.iter().map(|x| x.0).collect::<Vec<_>>() {
        let har: HashSet<(u32, u32)> = i_spelet.iter().copied().collect();
        let ska: HashSet<(u32, u32)> = texten.iter().map(|x| x.0).collect();
        for (k, v) in texten.iter().map(|x| x.0).filter(|x| !har.contains(x)) { versfel.push(format!("{k}:{v} saknas")); }
        for (k, v) in i_spelet.iter().filter(|x| !ska.contains(x)) { versfel.push(format!("{k}:{v} finns inte i texten")); }
        if versfel.is_empty() { versfel.push("ordningen eller en dubblett".into()); }
    }
    let ska: HashMap<(u32, u32), &String> = texten.iter().map(|(k, t)| (*k, t)).collect();
    for t in &spelets {
        let ihop: String = t.delar.iter().map(|d| d.text.as_str()).collect();
        if ska.get(&(t.kap, t.vers)).map(|s| **s != ihop).unwrap_or(false) { bokstav.push(format!("{}:{}", t.kap, t.vers)); }
    }
    if spelets.len() != takter.len() { annat.push(format!("{} takter i spelet, {} i registret", spelets.len(), takter.len())); }
    for (k, (x, y)) in spelets.iter().zip(&takter).enumerate() {
        let px = x.handlingar.iter().find_map(|h| if let H::Plats(p) = h { Some(*p) } else { None });
        let py = y.handlingar.iter().find_map(|h| if let H::Plats(p) = h { Some(*p) } else { None });
        if (x.kap, x.vers) != (y.kap, y.vers) || px != py || (py.is_some() && spel::regi::scenens_roller(&spelets, k) != spel::regi::scenens_roller(&takter, k)) { annat.push(format!("{}:{}", y.kap, y.vers)); }
    }
    // de bokförda undantagen (design/syftar.rs): hur ofta varje rad används i boken
    let mut syftar = vec![0usize; spel::regi::syftar::SYFTAR.len()];
    for t in &takter { for &i in &t.syftar_anv { syftar[i as usize] += 1; } }
    let mut ut = Bok { syftar, rader: String::from("kap\tvers\tscen\tplats\tk\tort\tk\ttid\tk\ti_bild\tk\ttalare\tsaker\tkommer\tgor\tsubjekt\tforslag\tflaggor\n"), flaggor: BTreeMap::new(), kallor: BTreeMap::new(), verser: takter.len(), scener: 0, varden: HashMap::new() };
    let mut scen = 0;
    let mut i_bild: Vec<Roll> = vec![];
    let (mut ort_forra, mut tid_forra) = (None::<String>, None::<String>);
    let mut ok_forra = ' ';
    for (k, t) in takter.iter().enumerate() {
        let ny_scen = k == 0 || matches!(t.handlingar.first(), Some(H::Plats(_)));
        let mut flagg: Vec<&'static str> = vec![];
        let mut f = |n: &'static str, flagg: &mut Vec<&'static str>| { flagg.push(n); };
        // scen, plats, i bild
        let (mut plats, mut pk, mut ib, mut ik) = (String::new(), String::new(), String::new(), String::new());
        if ny_scen {
            scen += 1;
            let p = t.handlingar.iter().find_map(|h| if let H::Plats(p) = h { Some(*p) } else { None });
            plats = p.map(spel::plats::namn).unwrap_or("?").to_string();
            let kv = t.plats_kvitto.unwrap_or(('R', "första takten"));
            pk = format!("{} {}", kv.0, kv.1);
            *ut.kallor.entry(("plats", kv.0)).or_default() += 1;
            if kv.0 == 'R' { f("plats_reserv", &mut flagg); }
            i_bild = spel::regi::scenens_roller(&takter, k).into_iter().filter(|r| spel::utseende::har_kropp(r.info().besk)).collect();
            let fran_plan = takter[k..].iter().enumerate().take_while(|(j, x)| *j == 0 || !matches!(x.handlingar.first(), Some(H::Plats(_)))).any(|(_, x)| x.med.is_some());
            ib = i_bild.iter().map(|r| r.info().namn).collect::<Vec<_>>().join(",");
            ik = if fran_plan { "P".into() } else { "T".into() };
            *ut.kallor.entry(("i_bild", if fran_plan { 'P' } else { 'T' })).or_default() += 1;
            ut.varden.insert((t.kap, t.vers, "plats"), plats.clone());
            ut.varden.insert((t.kap, t.vers, "i_bild"), ib.clone());
        }
        if i_bild.iter().any(|r| r.info().namn == "Gud") { f("gud_i_bild", &mut flagg); }
        if gt && i_bild.iter().any(|r| r.info().namn == "Jesus") { f("jesus_i_gt", &mut flagg); }
        // ort
        let p = plan.get(&(t.kap, t.vers));
        // planens platshållare ("GEN1", "MRK1": bokens kod och kapitlet) är ingen ort
        let ort_nu = p.map(|p| p.ort.clone()).filter(|o| !spel::las::platshallare(o)).unwrap_or_default();
        let ok = if ort_nu.is_empty() { '-' } else if p.map(|p| p.ort_regel.starts_with("ärvd")).unwrap_or(false) { 'A' } else if ort_nu.starts_with('?') { '?' } else if p.map(|p| p.ort_regel == "bibeldatan").unwrap_or(false) || ort_d.contains(&(b.to_string(), t.kap, t.vers)) { 'D' } else { 'P' };
        *ut.kallor.entry(("ort", ok)).or_default() += 1;
        if ok == '-' { f("ort_saknas", &mut flagg); }
        if ok == '?' { f("ort_osaker", &mut flagg); }
        // orten står där den byts, där scenen börjar och där kvittot byts (en ärvd ort syns i diffen)
        let (ort, ortk) = if Some(&ort_nu) != ort_forra.as_ref() || ny_scen || ok != ok_forra { (ort_nu.clone(), ok.to_string()) } else { (String::new(), String::new()) };
        // hopp på kartan utan att texten säger att någon går
        if let Some(fo) = &ort_forra {
            let a = platser.get(fo.trim_start_matches('?'));
            let c = platser.get(ort_nu.trim_start_matches('?'));
            if let (Some(a), Some(c)) = (a, c) {
                let grans = if a.typ == "City" && c.typ == "City" { HOPP_KM } else { HOPP_KM_OMRADE };
                let rorelse = t.delar.iter().filter(|d| !d.tal).flat_map(|d| ord(&d.text)).any(|w| RORELSE.contains(&w.as_str()));
                // berättaren nämner den nya orten ("I Jerusalem …"): ett platsbyte som texten själv gör, inget hopp
                let ny = ort_nu.trim_start_matches('?');
                let namnd = t.delar.iter().filter(|d| !d.tal).any(|d| d.text.split(|c: char| !(c.is_alphanumeric() || c == '-')).any(|w| !ny.is_empty() && w.starts_with(ny)));
                let rorelse = rorelse || namnd;
                // läst för hand: inom en scen flyttar sig ingen; orten i planen är då den talaren nämner (Stefanus tal, Apg 7)
                if berattande && (t.hand.is_none() || ny_scen) && *fo != ort_nu && km(a, c) > grans && !rorelse { f("ort_hopp", &mut flagg); }
            }
        }
        ort_forra = Some(ort_nu.clone());
        ok_forra = ok;
        // tid
        // tiden som spelet visar (Takt::kvall) och varifrån den kommer (texten, ärvd i scenen, planen, reserv)
        let tk = t.tid_kvitto;
        let tid_nu = match t.kvall { Some(k) if k >= 0.9 => "kväll/natt".to_string(), Some(k) if k > 0.1 => "morgon".to_string(), _ => "dag".to_string() };
        *ut.kallor.entry(("tid", tk)).or_default() += 1;
        let (tid, tidk) = if Some(&tid_nu) != tid_forra.as_ref() || ny_scen { (tid_nu.clone(), tk.to_string()) } else { (String::new(), String::new()) };
        tid_forra = Some(tid_nu);
        // talare och föremål
        let mut talare: Vec<&str> = t.delar.iter().filter(|d| d.tal).map(|d| d.vem.as_str()).collect();
        talare.dedup();
        if t.delar.iter().any(|d| d.tal && d.vem.trim().is_empty()) { f("talare_tom", &mut flagg); }
        if !talare.is_empty() { *ut.kallor.entry(("talare", 'D')).or_default() += 1; }
        let saker = t.saker.iter().map(|(s, n)| format!("{s}*{n}")).collect::<Vec<_>>().join(",");
        // resan: de som kommer gående in i den nya scenen (texten: "X drog till Y")
        let kommer = t.handlingar.iter().filter_map(|h| if let H::Anlander(r) = h { Some(r.info().namn) } else { None }).collect::<Vec<_>>().join(",");
        if !kommer.is_empty() { *ut.kallor.entry(("kommer", 'T')).or_default() += 1; }
        // vad: regissörens handlingar i versen, med rollernas namn (platsen står i egen kolumn)
        let gor = t.handlingar.iter().filter(|h| !matches!(h, H::Plats(_))).map(|h| format!("{h:?}").replace(' ', "")).collect::<Vec<_>>().join(" ");
        let (st, sg, sr) = t.subjekt;
        let (sp, sd) = t.subjekt_pd;
        *ut.kallor.entry(("gor", 'P')).or_default() += sp as usize;
        *ut.kallor.entry(("gor", 'D')).or_default() += sd as usize;
        *ut.kallor.entry(("objekt", 'T')).or_default() += t.objekt_t as usize;
        *ut.kallor.entry(("regelsubjekt", 'T')).or_default() += t.regel_subjekt as usize;
        *ut.kallor.entry(("doda_utan_offer", 'T')).or_default() += t.doda_utan_offer as usize;
        *ut.kallor.entry(("gor", 'A')).or_default() += t.subjekt_arvt as usize;
        *ut.kallor.entry(("gor", 'M')).or_default() += t.subjekt_m as usize;
        *ut.kallor.entry(("relativ_bort", 'T')).or_default() += t.relativ_bort as usize;
        *ut.kallor.entry(("gor", 'T')).or_default() += st as usize;
        *ut.kallor.entry(("gor", 'G')).or_default() += sg as usize;
        *ut.kallor.entry(("gor", 'R')).or_default() += sr as usize;
        let subjekt = if st + sg + sp + sd == 0 { String::new() } else { format!("T{st} P{sp} D{sd} G{sg}{}", t.subjekt_byten.iter().map(|(a, b)| format!(" {}→{}", a.info().namn, b.info().namn)).collect::<String>()) };
        if sr > 0 { f("subjekt_rattat", &mut flagg); }
        if !saker.is_empty() { *ut.kallor.entry(("saker", 'T')).or_default() += 1; }
        // förslag från läget över tiden (inget beslut)
        let fs: Vec<&str> = forslag.iter().filter(|x| x.0 == b && (t.kap, t.vers) >= x.1 && (t.kap, t.vers) <= x.2).map(|x| x.3.as_str()).collect();
        if !fs.is_empty() { f("forslag", &mut flagg); }
        ut.varden.insert((t.kap, t.vers, "ort"), ort_nu.clone());
        ut.varden.insert((t.kap, t.vers, "talare"), talare.join(","));
        for n in &flagg { let e = ut.flaggor.entry(n).or_default(); e.push(format!("{}:{}", t.kap, t.vers)); }
        ut.rader.push_str(&format!("{}\t{}\t{}\t{plats}\t{pk}\t{ort}\t{ortk}\t{tid}\t{tidk}\t{ib}\t{ik}\t{}\t{saker}\t{kommer}\t{gor}\t{subjekt}\t{}\t{}\n", t.kap, t.vers, scen, talare.join(","), fs.join(","), flagg.join(",")));
    }
    ut.scener = scen;
    if !annat.is_empty() { ut.flaggor.insert("spelet_annat", annat); }
    if !bokstav.is_empty() { ut.flaggor.insert("texten_annan", bokstav); }
    if !versfel.is_empty() { ut.flaggor.insert("vers_saknas", versfel); }
    Some(ut)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let start = std::time::Instant::now();
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").expect("verser.tsv");
    let mut bocker: Vec<String> = vec![];
    for l in verser.lines() { let b = l.split('\t').next().unwrap_or(""); if !b.is_empty() && !bocker.iter().any(|x| x == b) { bocker.push(b.to_string()); } }
    let gt: HashSet<String> = bocker.iter().take(39).cloned().collect();
    let mut texten: HashMap<String, Vec<((u32, u32), String)>> = HashMap::new();
    for l in verser.lines() { let c: Vec<&str> = l.splitn(4, '\t').collect(); if c.len() == 4 { texten.entry(c[0].into()).or_default().push(((c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0)), c[3].to_string())); } }
    let mut platser: HashMap<String, Plats> = HashMap::new();
    for l in std::fs::read_to_string("ut/lage/platser.tsv").unwrap_or_default().lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() == 4 { platser.insert(c[0].into(), Plats { typ: c[1].into(), lat: c[2].parse().unwrap_or(0.0), lon: c[3].parse().unwrap_or(0.0) }); }
    }
    let mut ort_d: HashSet<(String, u32, u32)> = HashSet::new();
    for l in std::fs::read_to_string("lib/bibeldata_rattelser.tsv").unwrap_or_default().lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() >= 4 && c[3] == "ort" { ort_d.insert((c[0].into(), c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0))); }
    }
    let kv = |s: &str| -> (u32, u32) { let (k, v) = s.split_once(':').unwrap_or(("0", "0")); (k.parse().unwrap_or(0), v.parse().unwrap_or(0)) };
    let mut forslag: Vec<(String, (u32, u32), (u32, u32), String)> = vec![];
    for l in std::fs::read_to_string("ut/lage/forslag.tsv").unwrap_or_default().lines().skip(1) {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 3 { continue; }
        let Some((b, r)) = c[0].split_once(' ') else { continue };
        let (fr, ti) = r.split_once('–').unwrap_or((r, r));
        let kort = if c[2].starts_with("orten") { "ort" } else if c[2].contains("död") { "död" } else if c[2].contains("fängelse") { "fängelse" } else if c[2].contains("nämnd") { "nämnd" } else { "plats" };
        forslag.push((b.into(), kv(fr), kv(ti), format!("{}:{kort}", c[1])));
    }
    let textslag = std::fs::read_to_string("../design/textslag.rs").unwrap_or_default();
    let berattande: HashSet<String> = bocker.iter().filter(|b| ["Berattelse", "Evangelium", "Lag"].iter().any(|s| textslag.contains(&format!("(\"{b}\", {s})")))).cloned().collect();
    let valda: Vec<String> = bocker.iter().filter(|b| a.first().map(|x| x == *b).unwrap_or(true)).cloned().collect();
    // två trådar (två kärnor), böckerna turvis
    let res: Vec<(String, Option<Bok>)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..2).map(|i| { let (valda, gt, platser, ort_d, forslag, berattande, texten) = (&valda, &gt, &platser, &ort_d, &forslag, &berattande, &texten); s.spawn(move || valda.iter().enumerate().filter(|(j, _)| j % 2 == i).map(|(_, b)| (b.clone(), bok(b, texten.get(b).map(|v| &v[..]).unwrap_or(&[]), gt.contains(b), berattande.contains(b), platser, ort_d, forslag))).collect::<Vec<_>>()) }).collect();
        let mut v: Vec<(String, Option<Bok>)> = h.into_iter().flat_map(|x| x.join().unwrap()).collect();
        v.sort_by_key(|(b, _)| bocker.iter().position(|x| x == b));
        v
    });
    std::fs::create_dir_all("register").unwrap();
    std::fs::create_dir_all("ut/register").unwrap();
    let mut summa: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut kallor: BTreeMap<(&'static str, char), usize> = BTreeMap::new();
    let (mut verser_n, mut scener_n) = (0, 0);
    let mut per_bok = String::new();
    let mut syftar_n = vec![0usize; spel::regi::syftar::SYFTAR.len()];
    let mut varden: HashMap<(String, u32, u32, &'static str), String> = HashMap::new();
    for (b, r) in &res {
        let Some(r) = r else { continue };
        std::fs::write(format!("register/{b}.tsv"), &r.rader).unwrap();
        verser_n += r.verser; scener_n += r.scener;
        for (i, n) in r.syftar.iter().enumerate() { syftar_n[i] += n; }
        for ((k, c), n) in &r.kallor { *kallor.entry((k, *c)).or_default() += n; }
        let mut rad = format!("| {b} | {} | {} |", r.verser, r.scener);
        for (n, _, _) in REGLER { let v = r.flaggor.get(n).map(|x| x.len()).unwrap_or(0); *summa.entry(n).or_default() += v; rad.push_str(&format!(" {} |", if v == 0 { "·".to_string() } else { v.to_string() })); }
        per_bok.push_str(&rad); per_bok.push('\n');
        for ((k, v, c), x) in &r.varden { varden.insert((b.clone(), *k, *v, c), x.clone()); }
    }
    // spärrhaken och kraven
    let hel = a.is_empty();
    let mut fel: Vec<String> = vec![];
    for (n, vad, krav) in REGLER {
        let v = summa.get(n).copied().unwrap_or(0);
        if *krav && v > 0 { fel.push(format!("krav {n} ({vad}): {v}")); }
        if let (Some((_, tak)), true) = (TAK.iter().find(|x| x.0 == *n), hel) { if v > *tak { fel.push(format!("{n} {v} > taket {tak}")); } }
    }
    // de bokförda undantagen: varje rad ska användas (en rad som aldrig används är fel eller gammal) → ut/undantag/UNDANTAG.md
    let mut und = String::from("# Bokförda undantag\n\nGENERATED by examples/register.rs ur design/syftar.rs: ord som i ett avsnitt syftar på en bestämd person. Regissören läser dem som personens namn; texten på skärmen ändras aldrig. Ingen verstext.\n\n| bok | avsnitt | ord | roll | verser | skäl |\n|---|---|---|---|---|---|\n");
    for (i, s) in spel::regi::syftar::SYFTAR.iter().enumerate() {
        und.push_str(&format!("| {} | {}:{}–{}:{} | {} | {} | {} | {} |\n", s.bok, s.fran.0, s.fran.1, s.till.0, s.till.1, s.ord.join(", "), s.roll, syftar_n[i], s.skal));
        if hel && syftar_n[i] == 0 { fel.push(format!("undantaget {} {} ({}) används aldrig", s.bok, s.ord.join("/"), s.roll)); }
        if spel::regi::Roll::ur_namn(s.roll).is_none() { fel.push(format!("undantaget {} pekar på {} som inte finns i rollistan", s.ord.join("/"), s.roll)); }
    }
    und.push_str("\n## Utseende i ett avsnitt\n\n| bok | avsnitt | roll | beskrivning | skäl |\n|---|---|---|---|---|\n");
    for u in spel::regi::syftar::UTSEENDE {
        und.push_str(&format!("| {} | {}:{}–{}:{} | {} | {} | {} |\n", u.bok, u.fran.0, u.fran.1, u.till.0, u.till.1, u.roll, u.besk, u.skal));
        if spel::regi::Roll::ur_namn(u.roll).is_none() { fel.push(format!("utseendet för {} pekar på en roll som inte finns", u.roll)); }
    }
    std::fs::create_dir_all("ut/undantag").ok();
    std::fs::write("ut/undantag/UNDANTAG.md", &und).unwrap();
    *kallor.entry(("undantag", 'U')).or_default() += syftar_n.iter().sum::<usize>();
    // facit
    let mut facit = (0, 0);
    for l in std::fs::read_to_string("lib/register_facit.tsv").unwrap_or_default().lines().skip(1) {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 5 || a.first().map(|x| x != c[0]).unwrap_or(false) { continue; }
        let kol = KOLUMNER.iter().find(|x| x.0 == c[3]).map(|x| x.0).unwrap_or("");
        let fick = varden.get(&(c[0].to_string(), c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0), kol)).cloned().unwrap_or_default();
        facit.1 += 1;
        if fick == c[4] { facit.0 += 1; } else { fel.push(format!("facit {} {}:{} {}: väntat {}, fick {}", c[0], c[1], c[2], c[3], c[4], fick)); }
    }
    // rapporten
    let mut md = format!("# Versregistret\n\nGENERATED by examples/register.rs, reglerna i design/register.rs, planen i prompter/PLAN-VERSREGISTER.md. Ingen verstext.\n\nByggt ur samma `las::takter` som spelets manus: registret visar vad spelet gör i dag, med kvitto. Ögonblicksbilden per bok: `spel/register/BOK.tsv` (incheckad; `git diff` visar vilka verser en ändrad regel påverkar).\n\n{} böcker, {} verser, {} scener på {:.1} s. Facit {}/{}.\n\n## Kvittona\n\n", res.iter().filter(|x| x.1.is_some()).count(), verser_n, scener_n, start.elapsed().as_secs_f64(), facit.0, facit.1);
    for (c, d) in KALLOR { md.push_str(&format!("- **{c}** {d}\n")); }
    md.push_str("\n| kolumn | vad | räknas i dag | kvitton |\n|---|---|---|---|\n");
    for (k, vad, var, kv) in KOLUMNER {
        let fordelning: Vec<String> = kallor.iter().filter(|((kk, _), _)| kk == k).map(|((_, c), n)| format!("{c} {n}")).collect();
        md.push_str(&format!("| {k} | {vad} | `{var}` | {} |\n", if fordelning.is_empty() { kv.to_string() } else { fordelning.join(", ") }));
    }
    md.push_str("\n## Reglerna\n\n| regel | vad | antal | krav/tak |\n|---|---|---|---|\n");
    for (n, vad, krav) in REGLER {
        let tak = TAK.iter().find(|x| x.0 == *n).map(|x| if x.1 == usize::MAX { "–".to_string() } else { x.1.to_string() }).unwrap_or_default();
        md.push_str(&format!("| {n} | {vad} | {} | {} |\n", summa.get(n).copied().unwrap_or(0), if *krav { "krav: 0".to_string() } else { format!("tak {tak}") }));
    }
    md.push_str(&format!("\n## Per bok\n\n| bok | verser | scener | {} |\n|---|---|---|{}\n{per_bok}", REGLER.iter().map(|r| r.0).collect::<Vec<_>>().join(" | "), "---|".repeat(REGLER.len())));
    if !fel.is_empty() { md.push_str(&format!("\n## Brister\n\n{}\n", fel.iter().map(|x| format!("- {x}")).collect::<Vec<_>>().join("\n"))); }
    std::fs::write("ut/register/REGISTER.md", &md).unwrap();
    let kort: Vec<String> = REGLER.iter().map(|(n, _, _)| format!("{n} {}", summa.get(n).copied().unwrap_or(0))).collect();
    println!("registret: {verser_n} verser, {scener_n} scener på {:.1} s – {}; facit {}/{} → ut/register/REGISTER.md", start.elapsed().as_secs_f64(), kort.join(", "), facit.0, facit.1);
    if !fel.is_empty() { for x in &fel { println!("FEL: {x}"); } std::process::exit(1); }
}
