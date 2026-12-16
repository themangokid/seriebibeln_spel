#!/usr/bin/env rsk
---
# rsk: features=sql,archive
---
//! gen: table: bibeldata offline (prompt 3 i prompter/PLAN-2027.md) — fyra öppna dataset (zip i ../../bibel/kalla/oppna:
//!   Theographic, STEPBible TIPNR, OpenBible geokodning, MACULA grekiska) + vår svenska text + seriens plan
//!   → lib/bibeldata.sqlite (uppslag: rsk tools/vers.rs) + ut/bibeldata/{RAPPORT.md, konflikter.tsv, FORLAGOR.md, KALLOR.md, scener/BOK.md}
//! Tre datapunkter per vers: Theographic, TIPNR och seriens plan (min egen läsning), plus MACULA för vem som talar i NT.
//! Svenska namn kopplas till källornas id genom att de står i samma vers (samförekomst), inte genom en handskriven lista.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
let t0 = std::time::Instant::now();
const KALLA: &str = "../../bibel/kalla/oppna";
fn ur_zip(zip: &str, fil: &str) -> Result<String> {
    let mut a = zip::ZipArchive::new(std::fs::File::open(format!("{KALLA}/{zip}"))?)?;
    let mut e = a.by_name(fil)?; let mut s = String::new(); e.read_to_string(&mut s)?;
    Ok(s.trim_start_matches('\u{feff}').to_string())
}
fn csv_rader(s: &str) -> Result<Vec<HashMap<String, String>>> {
    let mut r = csv::ReaderBuilder::new().flexible(true).from_reader(s.as_bytes());
    let h: Vec<String> = r.headers()?.iter().map(|x| x.trim_start_matches('\u{feff}').to_string()).collect();
    let mut ut = vec![];
    for rec in r.records() { let rec = rec?; ut.push(h.iter().cloned().zip(rec.iter().map(String::from)).collect()); }
    Ok(ut)
}
fn lista(s: &str) -> Vec<String> { s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect() }
fn vika(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'å' | 'ä' | 'á' | 'à' => 'a', 'ö' | 'ó' => 'o', 'é' | 'è' | 'ë' => 'e', 'ü' => 'u', 'í' | 'ï' => 'i', c => c }).filter(|c| c.is_alphanumeric()).collect() }
fn likhet(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (vika(a).chars().collect(), vika(b).chars().collect());
    if a.is_empty() || b.is_empty() { return 0.0 }
    let mut d: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() { let mut prev = d[0]; d[0] = i; for j in 1..=b.len() { let t = d[j]; d[j] = (d[j] + 1).min(d[j - 1] + 1).min(prev + if a[i - 1] == b[j - 1] { 0 } else { 1 }); prev = t; } }
    1.0 - d[b.len()] as f64 / a.len().max(b.len()) as f64
}
let nyckel = |bok: &str, k: u32, v: u32| format!("{bok} {k}:{v}");

// ── 1. vår text och böckerna ────────────────────────────────────────────────────────────────────────────────
let mut vara: Vec<(String, u32, u32, String)> = vec![]; // (bok, kap, vers, text)
for l in read("../../bibel/data/verser.tsv")?.lines() {
    let c: Vec<&str> = l.splitn(4, '\t').collect();
    if c.len() == 4 { vara.push((c[0].into(), c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0), c[3].into())); }
}
let mut bocker: Vec<String> = vec![]; for v in &vara { if bocker.last() != Some(&v.0) { bocker.push(v.0.clone()); } }
let mut tb = csv_rader(&ur_zip("theographic-bible-metadata-master.zip", "theographic-bible-metadata-master/CSV/Books.csv")?)?;
tb.sort_by_key(|r| r["bookOrder"].parse::<u32>().unwrap_or(0));
check!(tb.len() == 66 && bocker.len() == 66, "66 böcker väntades: theographic {}, vår {}", tb.len(), bocker.len());
let osis_till: HashMap<String, String> = tb.iter().zip(&bocker).map(|(r, b)| (r["osisName"].clone(), b.clone())).collect();
let fran_osis = |o: &str| -> Option<String> { let mut p = o.split('.'); let b = osis_till.get(p.next()?)?; Some(format!("{b} {}:{}", p.next()?, p.next()?)) };

// ── 2. Theographic ──────────────────────────────────────────────────────────────────────────────────────────
let th = |f: &str| ur_zip("theographic-bible-metadata-master.zip", &format!("theographic-bible-metadata-master/CSV/{f}.csv"));
struct Person { namn: String, ocksa: String, kon: String, vers: usize }
struct Plats { namn: String, typ: String, undertyp: String, lat: Option<f64>, lon: Option<f64>, vers: usize, bild: String, kredit: String }
let mut alt: HashMap<String, Vec<String>> = HashMap::new(); // id → engelska namnformer
let mut personer: HashMap<String, Person> = HashMap::new();
for r in csv_rader(&th("People")?)? { alt.insert(r["personLookup"].clone(), [r["name"].as_str(), r["displayTitle"].as_str()].into_iter().map(String::from).chain(lista(&r["alsoCalled"])).collect()); personer.insert(r["personLookup"].clone(), Person { namn: r["name"].clone(), ocksa: r["alsoCalled"].clone(), kon: r["gender"].clone(), vers: r["verseCount"].parse().unwrap_or(0) }); }
let mut platser: HashMap<String, Plats> = HashMap::new();
for r in csv_rader(&th("Places")?)? { alt.insert(r["placeLookup"].clone(), [r["displayTitle"].as_str(), r["kjvName"].as_str(), r["esvName"].as_str()].into_iter().map(String::from).chain(lista(&r["aliases"])).collect()); platser.insert(r["placeLookup"].clone(), Plats { namn: r["displayTitle"].clone(), typ: r["featureType"].clone(), undertyp: r["featureSubType"].clone(), lat: r["latitude"].parse().ok(), lon: r["longitude"].parse().ok(), vers: r["verseCount"].parse().unwrap_or(0), bild: String::new(), kredit: String::new() }); }
let mut th_vers: HashMap<String, (Vec<String>, Vec<String>, String, Vec<String>)> = HashMap::new(); // nyckel → (personer, platser, händelse, grupper)
for r in csv_rader(&th("Verses")?)? { if let Some(k) = fran_osis(&r["osisRef"]) { th_vers.insert(k, (lista(&r["people"]), lista(&r["places"]), r["event"].clone(), lista(&r["peopleGroups"]))); } }
let mut handelser: HashMap<String, (String, Vec<String>, Vec<String>)> = HashMap::new(); // titel → (start, platser, deltagare)
for r in csv_rader(&th("Events")?)? { handelser.insert(r["title"].clone(), (r["startDate"].clone(), lista(&r["locations"]), lista(&r["participants"]))); }

// ── 3. OpenBible geokodning: bild och typ per plats (kopplas på namn + gemensamma verser) ─────────────────────
let mut bildinfo: HashMap<String, (String, u64, String)> = HashMap::new(); // bild-id → (licens, bredd, upphov)
for l in ur_zip("Bible-Geocoding-Data-main.zip", "Bible-Geocoding-Data-main/data/image.jsonl")?.lines() { let Ok(d) = parse_json(l) else { continue }; bildinfo.insert(d["id"].as_str().unwrap_or("").to_string(), (d["license"].as_str().unwrap_or("").to_string(), d["width"].as_u64().unwrap_or(0), d["author"].as_str().unwrap_or("").to_string())); }
let mut geo_n = 0;
for l in ur_zip("Bible-Geocoding-Data-main.zip", "Bible-Geocoding-Data-main/data/ancient.jsonl")?.lines() {
    let Ok(d) = parse_json(l) else { continue };
    let namn = d["friendly_id"].as_str().unwrap_or("").to_string();
    let vers: HashSet<String> = d["verses"].as_array().map(|a| a.iter().filter_map(|v| v["usx"].as_str().map(String::from)).collect()).unwrap_or_default();
    let extra = parse_json(d["extra"].as_str().unwrap_or("{}")).unwrap_or_default();
    let tn = &extra["associations"][0]["thumbnail"];
    let (kredit_url, kredit0) = (tn["credit_url"].as_str().unwrap_or(""), tn["credit"].as_str().unwrap_or(""));
    let (lic, bredd, _) = bildinfo.get(tn["image_id"].as_str().unwrap_or("")).cloned().unwrap_or_default();
    let fri = lic == "PD" || lic.starts_with("CC") || lic == "GFDL";
    let kredit = format!("{kredit0}; {lic}; {bredd} px; {}", if lic == "sentinel" { "satellitbild" } else if fri { "får kopieras med upphov" } else if lic == "copyright" { "bara inspiration, får inte kopieras" } else { "licens okänd: bara inspiration" });
    let kredit = kredit.as_str();
    if kredit_url.is_empty() { continue }
    // bästa Theographic-plats med samma namn och flest gemensamma verser
    let mut bast: Option<(String, usize)> = None;
    for (id, p) in &platser { if vika(&p.namn) == vika(&namn) || vika(&p.namn) == vika(namn.split(' ').next().unwrap_or("")) {
        let gem = th_vers.iter().filter(|(k, v)| vers.contains(*k) && v.1.contains(id)).count();
        if bast.as_ref().map_or(true, |b| gem > b.1) { bast = Some((id.clone(), gem)); } } }
    if let Some((id, _)) = bast { let p = platser.get_mut(&id).unwrap(); if p.bild.is_empty() { p.bild = kredit_url.to_string(); p.kredit = kredit.to_string(); geo_n += 1; } }
}

// ── 4. STEPBible TIPNR: andra källan för vem som är vem (samma namn, olika individer) ──────────────────────────
let tipnr = ur_zip("STEPBible-Data-master.zip", "STEPBible-Data-master/Proper Nouns/TIPNR - Translators Individualised Proper Names with all References - STEPBible.org CC BY.txt")?;
let mut ti: HashMap<String, (String, String, HashSet<String>)> = HashMap::new(); // unikt namn → (namn, slag, verser)
let mut slag = String::new(); let mut aktuell = String::new();
let huvud = re(r"^([^\t@–$#]+)@([0-9A-Za-z]+\.[0-9]+\.[0-9]+)[^\t]*=");
for l in tipnr.lines() {
    if l.starts_with("$====") { slag = if l.contains("PERSON") { "person" } else if l.contains("PLACE") { "plats" } else { "annat" }.into(); continue }
    if let Some(c) = huvud.captures(l) { aktuell = format!("{}@{}", c[1].trim(), &c[2]); ti.entry(aktuell.clone()).or_insert((c[1].trim().to_string(), slag.clone(), HashSet::new())); continue }
    if (l.starts_with("– Named") || l.starts_with("– Total")) && !aktuell.is_empty() {
        let f: Vec<&str> = l.split('\t').collect();
        let refs = f.get(4).copied().unwrap_or("");
        let (mut bok, mut kap) = (String::new(), 0u32);
        for tok in refs.split([';', ',']).map(|x| x.trim()).filter(|x| !x.is_empty()) {
            let tok = tok.split('-').next().unwrap_or("");
            let p: Vec<&str> = tok.split('.').collect();
            let v = match p.len() { 3 => { bok = p[0].to_uppercase(); kap = p[1].parse().unwrap_or(0); p[2] } 2 => { kap = p[0].parse().unwrap_or(0); p[1] } 1 => p[0], _ => continue };
            let v: String = v.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let (false, Ok(v)) = (bok.is_empty(), v.parse::<u32>()) { if let Some(e) = ti.get_mut(&aktuell) { e.2.insert(nyckel(&bok, kap, v)); } }
        }
    }
}
// Theographic-person → TIPNR-individ med samma namn och mest gemensamma verser
let mut th_verser_av: HashMap<String, HashSet<String>> = HashMap::new();
for (k, v) in &th_vers { for id in v.0.iter().chain(v.1.iter()) { th_verser_av.entry(id.clone()).or_default().insert(k.clone()); } }
let mut ti_namn: HashMap<String, Vec<String>> = HashMap::new(); for (u, (n, _, _)) in &ti { ti_namn.entry(vika(n)).or_default().push(u.clone()); }
let mut koppling: HashMap<String, String> = HashMap::new(); // theographic id → tipnr unikt
for (id, vs) in &th_verser_av {
    let n = personer.get(id).map(|p| p.namn.clone()).or_else(|| platser.get(id).map(|p| p.namn.clone())).unwrap_or_default();
    let slag_id = if personer.contains_key(id) { "person" } else { "plats" };
    if let Some(kand) = ti_namn.get(&vika(&n)).map(|l| l.iter().filter(|u| ti[*u].1 == slag_id).cloned().collect::<Vec<_>>()) { if let Some(b) = kand.iter().max_by_key(|u| ti[*u].2.intersection(vs).count()) { if ti[b].2.intersection(vs).count() > 0 { koppling.insert(id.clone(), b.clone()); } } }
}

// ── 5. MACULA: vem som talar i NT (subjektet för verb som säga, svara, ropa; följer referenter till ett egennamn) ─
let macula = ur_zip("macula-greek-main.zip", "macula-greek-main/Nestle1904/tsv/macula-greek-Nestle1904.tsv")?;
struct Nod { vers: String, klass: String, typ: String, glosa: String, lemma: String, ram: String, referent: String, berattande: bool }
let mut noder: HashMap<String, Nod> = HashMap::new(); let mut ordning: Vec<String> = vec![];
for l in macula.lines().skip(1) {
    let f: Vec<&str> = l.split('\t').collect(); if f.len() < 27 { continue }
    let vers = f[1].split('!').next().unwrap_or("").to_string();
    noder.insert(f[0].into(), Nod { vers, klass: f[3].into(), typ: f[4].into(), glosa: f[7].into(), lemma: f[10].into(), ram: f[24].into(), referent: f[26].into(), berattande: f[20] == "indicative" && (f[18] == "aorist" || f[18] == "imperfect") && f[14] == "third" });
    ordning.push(f[0].into());
}
const SAGA: &[&str] = &["λέγω", "φημί", "λαλέω", "ἀποκρίνομαι", "κράζω", "φωνέω", "προσφωνέω", "ἐπερωτάω", "ἐρωτάω", "κηρύσσω", "ἀπαγγέλλω", "παρακαλέω", "ἐντέλλομαι"];
let mut talare_nt: BTreeMap<String, Vec<(String, bool)>> = BTreeMap::new(); // vers → (namn eller beskrivning, egennamn)
for id in &ordning {
    let n = &noder[id]; if n.klass != "verb" || !SAGA.contains(&n.lemma.as_str()) { continue }
    for a0 in n.ram.split_whitespace().filter_map(|x| x.strip_prefix("A0:")) { for start in a0.split([',', ';']) {
        let mut nod = start.to_string(); let mut svar = None;
        for _ in 0..8 { let Some(m) = noder.get(&nod) else { break };
            if m.klass == "noun" && m.typ == "proper" { svar = Some((m.glosa.trim_start_matches("the ").to_string(), true)); break }
            if !m.referent.is_empty() { nod = m.referent.split_whitespace().next().unwrap_or("").to_string(); continue }
            if m.klass == "noun" { svar = Some((m.glosa.clone(), false)); } break }
        if let Some(s) = svar { let e = talare_nt.entry(n.vers.clone()).or_default(); if !e.contains(&s) { e.push(s); } }
    } }
}

// den som gör något i versen (subjekt för vilket verb som helst) är på plats, inte bara nämnd
let mut agerar: HashMap<String, HashSet<String>> = HashMap::new(); // vers → engelskt namn (NT) eller TIPNR-id (GT)
for id in &ordning {
    let n = &noder[id]; if n.klass != "verb" || !n.berattande || SAGA.contains(&n.lemma.as_str()) { continue }
    for a0 in n.ram.split_whitespace().filter_map(|x| x.strip_prefix("A0:")) { for start in a0.split([',', ';']) {
        let mut nod = start.to_string();
        for _ in 0..8 { let Some(m) = noder.get(&nod) else { break };
            if m.klass == "noun" && m.typ == "proper" { agerar.entry(n.vers.clone()).or_default().insert(m.glosa.trim_start_matches("the ").to_string()); break }
            if !m.referent.is_empty() { nod = m.referent.split_whitespace().next().unwrap_or("").to_string(); continue } break }
    } }
}

// ── 5b. STEPBible TAHOT: vem som talar i GT. Hebreiskan sätter oftast subjektet direkt efter verbet ("och-sa Mose …"):
//    ett verb för att säga/svara/ropa/fråga, sedan första substantivet som inte styrs av en preposition. Egennamn bär
//    TIPNR:s unika id (»Abraham@Gen.11.26), så samma Abraham som i resten av datan.
const SAGA_H: &[&str] = &["H0559", "H1696", "H6030", "H6817", "H2199", "H7592"];
let mut gt_talare = 0usize;
for fil in ["Gen-Deu", "Jos-Est", "Job-Sng", "Isa-Mal"] {
    let s = ur_zip("STEPBible-Data-master.zip", &format!("STEPBible-Data-master/Translators Amalgamated OT+NT/TAHOT {fil} - Translators Amalgamated Hebrew OT - STEPBible.org CC BY.txt"))?;
    // (vers, strongs, grammatik, översättning, utökade taggar) i ordning
    let mut ord: Vec<(String, String, String, String, String)> = vec![];
    for l in s.lines() {
        let f: Vec<&str> = l.split('\t').collect(); if f.len() < 12 { continue }
        let Some((ref_, rest)) = f[0].split_once('#') else { continue };
        if rest.contains("=K") { continue } // ketiv: läsningen (qere) räcker
        let ref_ = ref_.split('(').next().unwrap_or(ref_);
        let p: Vec<&str> = ref_.split('.').collect(); if p.len() != 3 { continue }
        let (Ok(k), Ok(v)) = (p[1].parse::<u32>(), p[2].parse::<u32>()) else { continue };
        ord.push((nyckel(&p[0].to_uppercase(), k, v), f[4].into(), f[5].into(), f[3].into(), f[11].into()));
    }
    for i in 0..ord.len() {
        // varje berättande verb ("och han gick", wayyiqtol) med ett egennamn direkt efter: den personen agerar i versen
        if ord[i].2.trim_start_matches('H').split('/').any(|d| d.starts_with("Vqw") || d.starts_with("Vpw") || d.starts_with("Vhw") || d.starts_with("Vnw")) && i + 1 < ord.len() && ord[i + 1].0 == ord[i].0 {
            let (_, st, gram, _, tagg) = &ord[i + 1];
            let delar: Vec<&str> = gram.trim_start_matches('H').split('/').collect();
            if !delar.iter().any(|d| d.starts_with('R') || d.starts_with("Sp")) && delar.iter().any(|d| d.starts_with("Np")) && !st.contains("H0136") {
                if let Some(n) = tagg.split('»').nth(1).and_then(|x| x.split('-').next()).filter(|x| x.contains('@')) { agerar.entry(ord[i].0.clone()).or_default().insert(n.to_string()); }
            }
        }
        if !SAGA_H.iter().any(|h| ord[i].1.contains(h)) || !ord[i].2.trim_start_matches('H').split('/').any(|d| d.starts_with("Vqw") || d.starts_with("Vpw") || d.starts_with("Vhw")) { continue }
        let mut efter_prep = false; let mut svar: Option<(String, bool)> = None;
        for j in i + 1..(i + 2).min(ord.len()) {
            let (vers, _, gram, overs, tagg) = &ord[j];
            if *vers != ord[i].0 { break }
            let delar: Vec<&str> = gram.trim_start_matches('H').split('/').collect();
            if delar.iter().any(|d| d.starts_with('V')) { break } // nästa verb: inget subjekt efter verbet
            let prep = delar.iter().any(|d| d.starts_with('R'));
            let subst = delar.iter().any(|d| d.starts_with('N'));
            if prep && !subst { efter_prep = true; continue }
            if !subst { continue }
            if prep || efter_prep { efter_prep = false; continue } // \"till kvinnan\": den som tilltalas
            if delar.iter().any(|d| d.starts_with("Sp")) { break }
            if ord[j].1.contains("H0136") { break } // \"Herre (Adonai), …\": tilltal i början av repliken, inte den som talar // \"din röst\": redan inne i det som sägs
            if let Some(n) = tagg.split('»').nth(1).and_then(|x| x.split('-').next()).filter(|x| x.contains('@')) {
                svar = Some((n.split('@').next().unwrap_or("").to_string() + "@" + n.split('@').nth(1).unwrap_or(""), true));
            } else { svar = Some((overs.split('/').last().unwrap_or("").trim().trim_start_matches("the ").trim_start_matches("[the] ").to_string(), false)); }
            break
        }
        if let Some(s) = svar { let e = talare_nt.entry(ord[i].0.clone()).or_default(); if !e.contains(&s) { e.push(s); gt_talare += 1; } }
    }
}
// TIPNR-id → Theographic-id (omvänd koppling); HERREN/Gud är god_1324
let fran_tipnr: HashMap<String, String> = koppling.iter().map(|(a, b)| (b.clone(), a.clone())).collect();

// ── 6. svenska namn ↔ id genom samförekomst i samma vers ───────────────────────────────────────────────────
let stora = |t: &str| -> Vec<String> { t.split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 2 && w.chars().next().map_or(false, |c| c.is_uppercase())).map(String::from).collect() };
let mut alla_stora: HashSet<String> = HashSet::new(); for v in &vara { for w in stora(&v.3) { alla_stora.insert(w); } }
// ingen genitivstrykning: Judas ≠ Juda, Jesus/Jesu kopplas ändå genom likheten
let bas = |w: &str| -> String { let _ = &alla_stora; w.to_string() };
let mut n_ord: HashMap<String, usize> = HashMap::new(); let mut n_id: HashMap<String, usize> = HashMap::new(); let mut par: HashMap<(String, String), usize> = HashMap::new();
for v in &vara {
    let k = nyckel(&v.0, v.1, v.2); let Some(d) = th_vers.get(&k) else { continue };
    let ord: HashSet<String> = stora(&v.3).iter().map(|w| bas(w)).collect();
    let ids: HashSet<&String> = d.0.iter().chain(d.1.iter()).collect();
    for w in &ord { *n_ord.entry(w.clone()).or_default() += 1; }
    for i in &ids { *n_id.entry((*i).clone()).or_default() += 1; }
    for w in &ord { for i in &ids { *par.entry((w.clone(), (*i).clone())).or_default() += 1; } }
}
let engelskt = |id: &str| personer.get(id).map(|p| p.namn.clone()).or_else(|| platser.get(id).map(|p| p.namn.clone())).unwrap_or_default();
let lik_id = |w: &str, id: &str| -> f64 { alt.get(id).into_iter().flatten().flat_map(|n| [n.clone(), n.split_whitespace().next().unwrap_or("").to_string()]).map(|n| likhet(w, &n)).fold(likhet(w, &engelskt(id)), f64::max) };
let poang = |w: &str, id: &str| -> f64 { let co = *par.get(&(w.to_string(), id.to_string())).unwrap_or(&0) as f64; if co < 1.0 { return 0.0 }
    let lik = lik_id(w, id); if co < 3.0 && lik < 0.5 { return 0.0 }
    let dice = 2.0 * co / (*n_ord.get(w).unwrap_or(&1) as f64 + *n_id.get(id).unwrap_or(&1) as f64); dice + 0.35 * lik };
const TROSKEL: f64 = 0.45;
const GRUPPORD: &[&str] = &["män", "fiender", "folk", "folket", "söner", "döttrar", "tjänare", "soldater", "hustrur", "bröder", "barn", "släkt", "här", "härar", "vänner", "lärjungar", "invånare", "präster", "äldste"];
// per vers: varje svenskt ord → bästa id bland versens id (ett id får flera ord: Petrus, Kefas, Simon)
let mut sv_namn: HashMap<String, HashMap<String, usize>> = HashMap::new(); // id → svenskt ord → gånger
let mut vers_koppl: HashMap<String, Vec<(String, String)>> = HashMap::new(); // nyckel → (id, svenskt ord)
for v in &vara {
    let k = nyckel(&v.0, v.1, v.2); let Some(d) = th_vers.get(&k) else { continue };
    let mut ut = vec![];
    for w in stora(&v.3).iter().map(|w| bas(w)).collect::<HashSet<_>>() {
        let lika: Vec<&String> = d.0.iter().chain(d.1.iter()).filter(|i| lik_id(&w, i) >= 0.7).collect();
        if let Some((id, p)) = d.0.iter().chain(d.1.iter()).map(|i| (i.clone(), if lika.len() == 1 && lika[0] == i { poang(&w, i).max(TROSKEL) } else { poang(&w, i) })).max_by(|a, b| a.1.total_cmp(&b.1)) { if p >= TROSKEL { ut.push((id.clone(), w.clone())); *sv_namn.entry(id).or_default().entry(w).or_default() += 1; } }
    }
    vers_koppl.insert(k, ut);
}
let sv_for = |id: &str| -> String { sv_namn.get(id).and_then(|m| m.iter().max_by(|a, b| (*a.1 as f64 * (0.3 + lik_id(a.0, id))).total_cmp(&(*b.1 as f64 * (0.3 + lik_id(b.0, id))))).map(|(w, _)| w.clone())).unwrap_or_default() };
// globalt: svenskt namn → bästa person- och platskandidat (för seriens plan, där namnet inte alltid står i versen)
let mut global: HashMap<String, (Option<(String, f64)>, Option<(String, f64)>)> = HashMap::new();
for ((w, id), _) in &par { let p = poang(w, id); if p < TROSKEL { continue }
    let e = global.entry(w.clone()).or_insert((None, None));
    let plats = platser.contains_key(id); let slot = if plats { &mut e.1 } else { &mut e.0 };
    if slot.as_ref().map_or(true, |s| p > s.1) { *slot = Some((id.clone(), p)); } }

// ── 7. seriens plan (min egen tidigare läsning): ort, figurer och talare per vers ───────────────────────────────
#[derive(Default, Clone)] struct PlanV { ort: HashSet<String>, figurer: HashSet<String>, talare: HashSet<String>, sort: HashSet<String> }
let mut plan: HashMap<String, PlanV> = HashMap::new();
let platshallare = re(r"^[A-Z0-9]{3}\d+$");
let mut definierade: HashSet<String> = HashSet::new(); // "figur: X = …" i planen: X är en gestalt
for f in ls("../../bibel/manus/bocker")? {
    let fil = f.name(); let Some(bok) = fil.get(3..6).map(String::from) else { continue };
    let (mut kap, mut vers) = (0u32, 0u32);
    let mut ruta = PlanV::default(); let mut rutans_vers: Vec<u32> = vec![];
    let mut spara = |plan: &mut HashMap<String, PlanV>, ruta: &PlanV, vs: &[u32], kap: u32| { for v in vs { let e = plan.entry(nyckel(&bok, kap, *v)).or_default(); e.ort.extend(ruta.ort.iter().cloned()); e.figurer.extend(ruta.figurer.iter().cloned()); e.talare.extend(ruta.talare.iter().cloned()); e.sort.extend(ruta.sort.iter().cloned()); } };
    for l in read(&f)?.lines() {
        if l == "nytt kapitel" { spara(&mut plan, &ruta, &rutans_vers, kap); ruta = PlanV::default(); rutans_vers.clear(); kap += 1; vers = 0; continue }
        if let Some(r) = l.strip_prefix("ruta: ") { spara(&mut plan, &ruta, &rutans_vers, kap); ruta = PlanV::default(); rutans_vers.clear(); ruta.sort.insert(r.split(',').next().unwrap_or("").trim().to_string()); continue }
        if let Some(x) = l.strip_prefix("figur: ") { definierade.insert(x.split('=').next().unwrap_or("").trim().to_string()); }
        if let Some(o) = l.strip_prefix("ort: ") { if !platshallare.is_match(o.trim()) { ruta.ort.insert(o.trim().to_string()); } }
        else if let Some(fv) = l.strip_prefix("från vänster: ") { for del in fv.split(',') { let d = del.trim().split('(').next().unwrap_or("").trim(); let d = d.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' '); if d.chars().next().map_or(false, |c| c.is_uppercase()) { ruta.figurer.insert(d.to_string()); } } }
        else if let Some(t) = l.strip_prefix("text: ") { for c in re(r"\[(\d+)\]").captures_iter(t) { vers = c[1].parse().unwrap_or(vers); rutans_vers.push(vers); } if !t.contains('[') && vers > 0 { rutans_vers.push(vers); } }
        else if let Some(i) = l.find(" säger:") { let n = &l[..i]; if !n.contains(':') && n.chars().next().map_or(false, |c| c.is_uppercase()) { ruta.talare.insert(n.to_string()); } }
        if rutans_vers.is_empty() && vers > 0 { rutans_vers.push(vers); }
    }
    spara(&mut plan, &ruta, &rutans_vers, kap);
}
// ett namn ur planen → id, helst bland versens egna id
let till_id = |namn: &str, k: &str, plats: bool| -> Option<String> {
    let ord: Vec<String> = stora(namn).iter().map(|w| bas(w)).collect();
    if let Some(d) = th_vers.get(k) { let kand: Vec<&String> = if plats { d.1.iter().collect() } else { d.0.iter().collect() };
        let godkand = |w: &str, i: &str| lik_id(w, i) >= 0.5 || global.get(w).and_then(|g| if plats { g.1.clone() } else { g.0.clone() }).map_or(false, |g| g.0 == i);
        if let Some((id, p)) = kand.iter().flat_map(|i| ord.iter().filter(|w| godkand(w, i)).map(move |w| ((*i).clone(), poang(w, i)))).max_by(|a, b| a.1.total_cmp(&b.1)) { if p >= TROSKEL { return Some(id) } } }
    ord.iter().filter_map(|w| global.get(w).and_then(|g| if plats { g.1.clone() } else { g.0.clone() })).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
};

// ── 8. jämförelsen: källorna mot varandra och mot planen ─────────────────────────────────────────────────────
// alla platser i ett kapitel (versernas och händelsernas): en ort som kapitlet själv nämner är inte fel
let mut kap_platser: HashMap<String, HashSet<String>> = HashMap::new();
for (k, d) in &th_vers { let kap = k.split(':').next().unwrap_or("").to_string(); let e = kap_platser.entry(kap).or_default(); e.extend(d.1.iter().cloned()); if let Some(h) = handelser.get(&d.2) { e.extend(h.1.iter().cloned()); } }
let mut konflikter: Vec<(String, &str, String, String)> = vec![]; // (vers, typ, plan/källa A, data/källa B)
let mut rattelser: Vec<String> = vec![];
let stamfader: HashSet<String> = csv_rader(&th("PeopleGroups")?)?.iter().filter_map(|r| r["groupName"].strip_prefix("Tribe of ").or(r["groupName"].strip_prefix("Nation of ")).map(vika)).chain(["ephraim", "manasseh", "jacob"].map(String::from)).collect();
let handelse_len: HashMap<String, usize> = th_vers.values().map(|d| d.2.clone()).filter(|t| !t.is_empty()).counts();
const OSYNLIGA: &[&str] = &["god_1324", "holy_spirit_7400"]; // Gud kan man inte se
let presenteras = re(r"(?:som hette|vid namn|med namnet) ([A-ZÅÄÖ][a-zåäöé]+)");
let rollista_text = read("src/gen/rollista.rs").unwrap_or_default();
let rollnamn: HashSet<String> = re(r#"namn: "([^"]+)", slag: RollSlag::(?:Person|Grupp)"#).captures_iter(&rollista_text).map(|c| c[1].to_string()).collect();
// talardatan som spelet läser: vers → (svenskt namn, engelskt id)
let mut talardata: HashMap<String, Vec<(String, String)>> = HashMap::new();
for l in read("../../bibel/data/talare_ext.tsv")?.lines().skip(1) { let c: Vec<&str> = l.split('\t').collect(); if c.len() >= 7 { if let (Ok(kk), Ok(vv)) = (c[1].parse::<u32>(), c[2].parse::<u32>()) { talardata.entry(nyckel(c[0], kk, vv)).or_default().push((c[4].to_string(), c[6].to_string())); } } }
let id_for_en = |en: &str, personer_i: &[String]| -> Option<String> { let e = vika(en.split([',', '(']).next().unwrap_or(en).trim().trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ')); if e == "god" || e == "lord" || e == "thelord" { return Some("god_1324".into()) } personer_i.iter().find(|i| vika(&engelskt(i)) == e || alt.get(*i).into_iter().flatten().any(|n| vika(n) == e)).cloned() };
let id_for_kalla = |t: &str, personer_i: &[String]| -> Option<String> { if t.starts_with("LORD@") || t.starts_with("God@") { Some("god_1324".to_string()) } else if t.contains('@') { fran_tipnr.get(t).cloned() } else { id_for_en(t, personer_i) } };
// planens platssort per vers ("ruta: berg, …")
let plan_sort: HashMap<String, String> = plan.iter().filter(|(_, p)| p.sort.len() == 1).map(|(k, p)| (k.clone(), p.sort.iter().next().unwrap().clone())).collect();
let mut saknas_i_th = 0; let mut bara_vara = 0;
for v in &vara {
    let k = nyckel(&v.0, v.1, v.2);
    let Some(d) = th_vers.get(&k) else { bara_vara += 1; continue };
    // a) samma namn, olika individ: Theographic och TIPNR pekar ut olika personer i samma vers
    for id in d.0.iter().chain(d.1.iter()) { if let Some(u) = koppling.get(id) { if !ti[u].2.contains(&k) {
        let namn = vika(&engelskt(id)); if let Some(annan) = ti_namn.get(&namn).and_then(|l| l.iter().find(|x| *x != u && ti[*x].1 == ti[u].1 && ti[*x].2.contains(&k))) {
            konflikter.push((k.clone(), "olika individ", format!("Theographic: {id}"), format!("TIPNR: {annan}"))); } } } }
    // f) talare: källorna (MACULA i NT, TAHOT i GT) mot talardatan som spelet faktiskt använder (talare_ext.tsv)
    if let Some(ts) = talare_nt.get(&k) {
        let kalla_ids: HashSet<String> = ts.iter().filter(|t| t.1).filter_map(|t| id_for_kalla(&t.0, &d.0)).collect();
        let data_ids: HashSet<String> = talardata.get(&k).into_iter().flatten().filter_map(|(sv, en)| id_for_en(en, &d.0).or_else(|| till_id(sv, &k, false))).collect();
        if !kalla_ids.is_empty() && !data_ids.is_empty() && kalla_ids.is_disjoint(&data_ids) {
            konflikter.push((k.clone(), "talare", format!("talardatan: {}", talardata[&k].iter().map(|x| x.0.clone()).join(", ")), format!("{}: {}", if bocker.iter().position(|b| k.starts_with(&format!("{b} "))).unwrap_or(0) >= 39 { "MACULA" } else { "TAHOT" }, kalla_ids.iter().map(|i| engelskt(i)).sorted().join(", ")))); }
    }
    // närvarande enligt källorna: agerar i versen, eller presenteras med namn ("en tjänsteflicka som hette Rode")
    let mut narvarande: HashSet<String> = agerar.get(&k).into_iter().flatten().filter_map(|n| id_for_kalla(n, &d.0)).collect();
    for c in presenteras.captures_iter(&v.3) { if let Some((id, _)) = vers_koppl.get(&k).into_iter().flatten().find(|(_, w)| w == &c[1]) { narvarande.insert(id.clone()); } }
    narvarande.retain(|i| personer.contains_key(i) && !OSYNLIGA.contains(&i.as_str()) && !(i == "jesus_905" && bocker.iter().position(|b| k.starts_with(&format!("{b} "))).unwrap_or(0) < 39));
    let Some(p) = plan.get(&k) else { continue };
    // b) orten i planen mot händelsens platser och versens platser
    let hand: HashSet<String> = handelser.get(&d.2).map(|h| h.1.iter().cloned().collect()).unwrap_or_default();
    let data_ort: HashSet<String> = if !hand.is_empty() { hand } else if d.1.len() <= 3 { d.1.iter().cloned().collect() } else { HashSet::new() };
    // nära är inte fel: Kapernaum vid Galileiska sjön, pelarhallen i Jerusalem (≤ 15 km; en region ≤ 150 km från sin mitt)
    let nara = |a: &str, b: &str| -> bool { match (platser.get(a), platser.get(b)) { (Some(x), Some(y)) => match (x.lat, x.lon, y.lat, y.lon) {
        (Some(la1), Some(lo1), Some(la2), Some(lo2)) => { let (p1, p2) = (la1.to_radians(), la2.to_radians()); let dl = (lo2 - lo1).to_radians();
            let km = 6371.0 * (p1.sin() * p2.sin() + p1.cos() * p2.cos() * dl.cos()).clamp(-1.0, 1.0).acos(); km <= if y.typ == "Region" || x.typ == "Region" { 150.0 } else { 15.0 } }
        _ => false }, _ => false } };
    let i_kapitlet = kap_platser.get(k.split(':').next().unwrap_or("")).cloned().unwrap_or_default();
    for o in &p.ort { if let Some(id) = till_id(o, &k, true) { if !data_ort.is_empty() && !data_ort.contains(&id) && !i_kapitlet.contains(&id) && !data_ort.iter().any(|d| nara(&id, d)) {
        konflikter.push((k.clone(), "ort", format!("planen: {o} ({id})"), format!("data: {}", data_ort.iter().map(|x| engelskt(x)).sorted().join(", ")))); } } }
    // c) en plats som figur (Nineve som person), d) två figurer som är samma person
    let mut sett: HashMap<String, String> = HashMap::new();
    for f in &p.figurer {
        if f.split_whitespace().any(|w| GRUPPORD.contains(&w)) { continue }
        let w = bas(f.split_whitespace().next().unwrap_or(f));
        if !(definierade.contains(f) || p.talare.contains(f)) { continue }
        if let Some(g) = global.get(&w) { if let (Some(pl), pe) = (&g.1, &g.0) { if likhet(&w, &engelskt(&pl.0)) >= 0.5 && pe.as_ref().map_or(true, |x| pl.1 > x.1 + 0.15) { konflikter.push((k.clone(), "plats som figur", format!("planen: {f}"), format!("data: {} är en plats ({})", engelskt(&pl.0), platser[&pl.0].typ))); } } }
        if let Some(id) = till_id(f, &k, false) { if let Some(annan) = sett.insert(id.clone(), f.clone()) { if annan != *f { konflikter.push((k.clone(), "samma person två gånger", format!("planen: {annan} + {f}"), format!("data: {id}"))); } } }
    }
    // e) nämnd i texten (båda källorna) men inte med i planen
    for (id, w) in vers_koppl.get(&k).into_iter().flatten() { if personer.contains_key(id) && koppling.get(id).map_or(false, |u| ti[u].2.contains(&k)) && id != "god_1324" {
        let med = p.figurer.iter().chain(p.talare.iter()).any(|f| till_id(f, &k, false).as_deref() == Some(id.as_str()) || f.contains(w.as_str()));
        if !med { konflikter.push((k.clone(), "nämnd men inte i planen", format!("texten: {w}"), format!("data: {id}"))); } } }
    // g) rättelser som spelet läser (lib/bibeldata_rattelser.tsv, src/las.rs): bara det som källorna är säkra på
    let (bok, kv) = k.split_once(' ').unwrap_or(("", "")); let (kap_s, vers_s) = kv.split_once(':').unwrap_or(("", ""));
    let mut ratta = |typ: &str, varde: String, skal: String| { rattelser.push(format!("{bok}\t{kap_s}\t{vers_s}\t{typ}\t{varde}\t{skal}")); };
    // – en närvarande person som planen saknar läggs till, med ett namn som finns i rollistan
    for id in &narvarande {
        let med = p.figurer.iter().chain(p.talare.iter()).any(|f| till_id(f, &k, false).as_deref() == Some(id.as_str()));
        if med { continue }
        // stamfäder som oftast betyder sin stam eller sitt folk ("Juda drog upp" i Domarboken, "Israel såg"): inte en figur
        if stamfader.contains(&vika(&engelskt(id))) { continue }
        if (44..=64).contains(&bocker.iter().position(|b| k.starts_with(&format!("{b} "))).unwrap_or(0)) { continue } // breven: ingen scen att fylla
        let kand: Vec<String> = vers_koppl.get(&k).into_iter().flatten().filter(|(i, _)| i == id).map(|(_, w)| w.clone()).collect();
        if let Some(n) = kand.iter().find(|n| rollnamn.contains(n.as_str())) { ratta("figur+", n.clone(), format!("agerar i versen ({id})")); }
    }
    // – samma person två gånger i planen: namnet som versen själv använder behålls
    let mut per_id: HashMap<String, Vec<String>> = HashMap::new();
    for f in &p.figurer { if f.split_whitespace().any(|w| GRUPPORD.contains(&w)) { continue } if let Some(id) = till_id(f, &k, false) { per_id.entry(id).or_default().push(f.clone()); } }
    for (id, namn) in per_id.iter().filter(|(_, n)| n.len() > 1) {
        let behall = namn.iter().find(|n| v.3.contains(n.as_str())).unwrap_or(&namn[0]).clone();
        for n in namn.iter().filter(|n| **n != behall) { ratta("figur-", n.clone(), format!("samma person som {behall} ({id})")); }
    }
    // – händelsen sker på ett berg eller vid en flod men planen säger stad/äng: platsens sort rättas
    if let Some(h) = handelser.get(&d.2) { for l in &h.1 { if let Some(pl) = platser.get(l) {
        let ny = match pl.typ.as_str() { "Mountain" => Some("berg"), "Water" if pl.undertyp.contains("River") => Some("jordan"), _ => None };
        let kort = handelse_len.get(&d.2).map_or(false, |n| *n <= 12);
        if !(kort || d.1.contains(l)) { continue }
        if let (Some(ny), Some(nu)) = (ny, plan_sort.get(&k)) { if ["stad", "stadsvy", "ang", "aker"].contains(&nu.as_str()) { ratta("plats", ny.to_string(), format!("händelsen sker vid {} ({l})", pl.namn)); } }
    } } }
    // – orten (för senare: samma ort ser likadan ut): den rätta staden när planens ort är fel
    for o in &p.ort { if konflikter.iter().rev().take(8).any(|c| c.0 == k && c.1 == "ort" && c.2.contains(o.as_str())) {
        let stader: Vec<&String> = data_ort.iter().filter(|x| platser.get(*x).map_or(false, |p| p.typ == "City")).collect();
        let ratt = if let Some(s) = stader.first() { Some((*s).clone()) } else { i_kapitlet.iter().filter(|c| platser.get(*c).map_or(false, |p| p.typ == "City") && data_ort.iter().any(|d| nara(c, d))).max_by_key(|c| platser[*c].vers).cloned() };
        if let Some(r) = ratt { ratta("ort", { let s = sv_for(&r); if s.is_empty() { engelskt(&r) } else { s } }, format!("planen: {o}")); }
    } }

}
let vara_n: HashSet<String> = vara.iter().map(|v| nyckel(&v.0, v.1, v.2)).collect();
for k in th_vers.keys() { if !vara_n.contains(k) { saknas_i_th += 1; } }
let platsnamn: Vec<String> = global.iter().filter(|(w, g)| g.1.as_ref().map_or(false, |pl| likhet(w, &engelskt(&pl.0)) >= 0.5 && g.0.is_none())).map(|(w, _)| w.clone()).sorted().collect();
let rollista = read("src/gen/rollista.rs").unwrap_or_default();
for c in re(r#"namn: "([^"]+)", slag: RollSlag::Person"#).captures_iter(&rollista) { if platsnamn.contains(&c[1].to_string()) { konflikter.push(("rollistan".into(), "plats i rollistan", format!("spelet: {} som person", &c[1]), format!("data: en plats"))); } }

// ── 9. databasen ──────────────────────────────────────────────────────────────────────────────────────────────
let dbfil = "lib/bibeldata.sqlite"; mkdir("lib")?; let _ = std::fs::remove_file(dbfil);
let db = rusqlite::Connection::open(dbfil)?;
db.execute_batch(r#"
CREATE TABLE vers(nyckel TEXT PRIMARY KEY, bok TEXT, kap INT, vers INT, handelse TEXT);
CREATE TABLE person(id TEXT PRIMARY KEY, namn_en TEXT, namn_sv TEXT, ocksa TEXT, kon TEXT, verser INT, tipnr TEXT);
CREATE TABLE plats(id TEXT PRIMARY KEY, namn_en TEXT, namn_sv TEXT, typ TEXT, undertyp TEXT, lat REAL, lon REAL, verser INT, bild TEXT, kredit TEXT);
CREATE TABLE handelse(titel TEXT PRIMARY KEY, start TEXT, platser TEXT, deltagare TEXT);
CREATE TABLE vers_person(nyckel TEXT, id TEXT, sv_ord TEXT);
CREATE TABLE vers_plats(nyckel TEXT, id TEXT, sv_ord TEXT);
CREATE TABLE vers_grupp(nyckel TEXT, grupp TEXT);
CREATE TABLE talare(nyckel TEXT, namn TEXT, egennamn INT, kalla TEXT);
CREATE TABLE plan(nyckel TEXT PRIMARY KEY, ort TEXT, figurer TEXT, talare TEXT);
CREATE TABLE konflikt(nyckel TEXT, typ TEXT, a TEXT, b TEXT);
"#)?;
let tx = db.unchecked_transaction()?;
{
    let mut s = tx.prepare("INSERT INTO vers VALUES (?1,?2,?3,?4,?5)")?;
    for v in &vara { let k = nyckel(&v.0, v.1, v.2); s.execute(rusqlite::params![k, v.0, v.1, v.2, th_vers.get(&k).map(|d| d.2.clone()).unwrap_or_default()])?; }
    let mut s = tx.prepare("INSERT INTO person VALUES (?1,?2,?3,?4,?5,?6,?7)")?;
    for (id, p) in &personer { s.execute(rusqlite::params![id, p.namn, sv_for(id), p.ocksa, p.kon, p.vers as i64, koppling.get(id).cloned().unwrap_or_default()])?; }
    let mut s = tx.prepare("INSERT INTO plats VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)")?;
    for (id, p) in &platser { s.execute(rusqlite::params![id, p.namn, sv_for(id), p.typ, p.undertyp, p.lat, p.lon, p.vers as i64, p.bild, p.kredit])?; }
    let mut s = tx.prepare("INSERT INTO handelse VALUES (?1,?2,?3,?4)")?;
    for (t, h) in &handelser { s.execute(rusqlite::params![t, h.0, h.1.join(","), h.2.join(",")])?; }
    let (mut sp, mut sl, mut sg) = (tx.prepare("INSERT INTO vers_person VALUES (?1,?2,?3)")?, tx.prepare("INSERT INTO vers_plats VALUES (?1,?2,?3)")?, tx.prepare("INSERT INTO vers_grupp VALUES (?1,?2)")?);
    for (k, d) in &th_vers {
        let sv: HashMap<&String, &String> = vers_koppl.get(k).map(|v| v.iter().map(|(i, w)| (i, w)).collect()).unwrap_or_default();
        for id in &d.0 { sp.execute(rusqlite::params![k, id, sv.get(id).map(|x| x.to_string()).unwrap_or_default()])?; }
        for id in &d.1 { sl.execute(rusqlite::params![k, id, sv.get(id).map(|x| x.to_string()).unwrap_or_default()])?; }
        for g in &d.3 { sg.execute(rusqlite::params![k, g])?; }
    }
    let mut s = tx.prepare("INSERT INTO talare VALUES (?1,?2,?3,?4)")?;
    for (k, ts) in &talare_nt { let kalla = if bocker.iter().position(|b| k.starts_with(&format!("{b} "))).unwrap_or(0) >= 39 { "MACULA" } else { "TAHOT" }; for (n, e) in ts { s.execute(rusqlite::params![k, n.split('@').next().unwrap_or(n), *e as i64, kalla])?; } }
    let mut s = tx.prepare("INSERT INTO plan VALUES (?1,?2,?3,?4)")?;
    for (k, p) in &plan { s.execute(rusqlite::params![k, p.ort.iter().sorted().join(", "), p.figurer.iter().sorted().join(", "), p.talare.iter().sorted().join(", ")])?; }
    let mut s = tx.prepare("INSERT INTO konflikt VALUES (?1,?2,?3,?4)")?;
    for c in &konflikter { s.execute(rusqlite::params![c.0, c.1, c.2, c.3])?; }
}
tx.commit()?;
db.execute_batch("CREATE INDEX vp ON vers_person(nyckel); CREATE INDEX vl ON vers_plats(nyckel); CREATE INDEX vg ON vers_grupp(nyckel); CREATE INDEX tn ON talare(nyckel); CREATE INDEX kn ON konflikt(nyckel); VACUUM;")?;

// ── 10. rapporter ─────────────────────────────────────────────────────────────────────────────────────────────
mkdir("ut/bibeldata/scener")?;
write("lib/bibeldata_rattelser.tsv", &(String::from("bok\tkap\tvers\ttyp\tvärde\tskäl\n") + &rattelser.join("\n") + "\n"))?; // läses av src/las.rs
write("ut/bibeldata/platsnamn.txt", &(platsnamn.join("\n") + "\n"))?; // läses av gen/rollista.rs: platser blir röster, inte personer
let mut tsv = String::from("vers\ttyp\ta\tb\n"); for c in &konflikter { tsv += &format!("{}\t{}\t{}\t{}\n", c.0, c.1, c.2, c.3); }
write("ut/bibeldata/konflikter.tsv", &tsv)?;
let typer: Vec<&str> = konflikter.iter().map(|c| c.1).unique().sorted().collect();
let mut md = format!("# Bibeldata offline: rapport\n\nGENERATED by gen/bibeldata.rs ({:.1} s). Databas: `lib/bibeldata.sqlite`, uppslag: `rsk tools/vers.rs BOK K:V[-K:V]`.\n\n", t0.elapsed().as_secs_f64());
md += &format!("| mått | värde |\n|---|---|\n| verser i vår text | {} |\n| verser som också finns i Theographic | {} |\n| bara i vår text / bara i Theographic (versindelning) | {} / {} |\n| personer / platser / händelser (Theographic) | {} / {} / {} |\n| individer i TIPNR / kopplade till Theographic | {} / {} |\n| platser med foto (OpenBible) | {} |\n| verser med talare ur MACULA (NT) och TAHOT (GT) | {} |\n| svenska namn kopplade till ett id | {} |\n| verser i seriens plan | {} |\n| rättelser som spelet läser (`lib/bibeldata_rattelser.tsv`) | {} |\n\n",
    vara.len(), vara.len() - bara_vara, bara_vara, saknas_i_th, personer.len(), platser.len(), handelser.len(), ti.len(), koppling.len(), geo_n, talare_nt.len(), sv_namn.len(), plan.len(), rattelser.iter().map(|r| r.split('\t').nth(3).unwrap_or("").to_string()).counts().into_iter().sorted().map(|(t, n)| format!("{t} {n}")).join(", "));
md += "## Oenigheter per slag\n\n| slag | antal | vad det betyder |\n|---|---|---|\n";
let betyder = |t: &str| match t { "ort" => "planens ort finns inte bland händelsens eller versens platser, och nämns inte alls i kapitlet", "plats som figur" => "planen har en plats som person", "samma person två gånger" => "två namn i planen är samma person", "nämnd men inte i planen" => "båda källorna har personen i versen, planen inte – ofta bara nämnd (en far, en förfader); att granska, inte ett fel", "talare" => "planens talare skiljer sig från MACULA – oftast ett citat i talet (\"Mose har sagt …\"), där MACULA ger den citerade: granska", "plats i rollistan" => "spelet har en plats som person", "olika individ" => "Theographic och TIPNR menar olika personer med samma namn", _ => "" };
for t in &typer { md += &format!("| {t} | {} | {} |\n", konflikter.iter().filter(|c| c.1 == *t).count(), betyder(t)); }
md += "\n## Per bok\n\n| bok | "; md += &typer.join(" | "); md += " |\n|---|"; md += &typer.iter().map(|_| "---|").join(""); md += "\n";
for b in &bocker { md += &format!("| {b} | {} |\n", typer.iter().map(|t| konflikter.iter().filter(|c| c.1 == *t && c.0.starts_with(&format!("{b} "))).count().to_string()).join(" | ")); }
md += "\n## Stickprov (de tre första av varje slag i varje testamente; alla finns i konflikter.tsv och scener/BOK.md)\n\n";
for t in &typer { md += &format!("### {t}\n\n"); for nt in [false, true] { for c in konflikter.iter().filter(|c| c.1 == *t && (bocker.iter().position(|b| c.0.starts_with(b.as_str())).unwrap_or(0) >= 39) == nt).take(3) { md += &format!("- {} — {} · {}\n", c.0, c.2, c.3); } } md += "\n"; }
md += "## Svenska namn → id (de 60 vanligaste, för att granska kopplingen)\n\n";
md += &sv_namn.iter().map(|(id, m)| (id, m.values().sum::<usize>())).sorted_by_key(|x| std::cmp::Reverse(x.1)).take(60).map(|(id, n)| format!("{} → {} ({id}, {n})", sv_for(id), engelskt(id))).join(" · ");
md += "\n";
write("ut/bibeldata/RAPPORT.md", &md)?;
// scener per bok: per vers personer, platser, händelse, talare, oenigheter
let mut per_vers: HashMap<String, Vec<&(String, &str, String, String)>> = HashMap::new(); for c in &konflikter { per_vers.entry(c.0.clone()).or_default().push(c); }
for b in &bocker {
    let mut s = format!("# {b}: data per vers\n\nGENERATED by gen/bibeldata.rs. Personer och platser: Theographic (svenska namn kopplade), talare: MACULA (NT) och TAHOT (GT), plan: seriens plan. ⚠ = oenighet.\n");
    let mut kap = 0;
    for v in vara.iter().filter(|v| &v.0 == b) {
        if v.1 != kap { kap = v.1; s += &format!("\n## Kapitel {kap}\n\n"); }
        let k = nyckel(&v.0, v.1, v.2); let Some(d) = th_vers.get(&k) else { continue };
        let pers = d.0.iter().map(|i| { let sv = sv_for(i); if sv.is_empty() { engelskt(i) } else { sv } }).join(", ");
        let pl = d.1.iter().map(|i| format!("{} ({})", { let sv = sv_for(i); if sv.is_empty() { engelskt(i) } else { sv } }, platser.get(i).map(|p| p.typ.clone()).unwrap_or_default())).join(", ");
        let tal = talare_nt.get(&k).map(|t| t.iter().map(|x| x.0.split('@').next().unwrap_or(&x.0).to_string()).join(", ")).unwrap_or_default();
        let fel = per_vers.get(&k).into_iter().flatten().map(|c| format!("⚠ {}: {} / {}", c.1, c.2, c.3)).join("; ");
        s += &format!("- **{}:{}** {}{}{}{}{}\n", v.1, v.2, if pers.is_empty() { String::new() } else { format!("personer: {pers}. ") }, if pl.is_empty() { String::new() } else { format!("platser: {pl}. ") }, if d.2.is_empty() { String::new() } else { format!("händelse: {}. ", d.2) }, if tal.is_empty() { String::new() } else { format!("talar: {tal}. ") }, fel);
    }
    write(&format!("ut/bibeldata/scener/{b}.md"), &s)?;
}
// förlagor: platserna som förekommer mest, efter typ, med foto att utgå från
let mut f = String::from("# Förlagor som behövs (ur bibeldatan)\n\nGENERATED by gen/bibeldata.rs. Platserna i Bibeln som förekommer i flest verser, efter typ. Foto (OpenBible) när det finns, med upphov, licens och bredd. Fotot får kopieras om licensen tillåter (PD, CC BY, CC BY-SA – med upphov), annars bara inspiration. **Bedöm fotot först:** suddiga bilder och dåliga motiv (moderna hus, satellitbilder, fel vinkel) används inte.\n\n");
for typ in platser.values().map(|p| p.typ.clone()).filter(|t| !t.is_empty()).unique().sorted() {
    let lista: Vec<(&String, &Plats)> = platser.iter().filter(|(_, p)| p.typ == typ).sorted_by_key(|(_, p)| std::cmp::Reverse(p.vers)).take(15).collect();
    if lista.is_empty() { continue }
    f += &format!("## {}\n\n", typ.to_uppercase());
    for (id, p) in lista { f += &format!("- **{}** ({} verser{}){}\n", { let sv = sv_for(id); if sv.is_empty() { p.namn.to_uppercase() } else { sv.to_uppercase() } }, p.vers, if p.undertyp.is_empty() { String::new() } else { format!(", {}", p.undertyp) }, if p.bild.is_empty() { String::new() } else { format!(" — foto: {} ({})", p.bild, p.kredit) }); }
    f += "\n";
}
write("ut/bibeldata/FORLAGOR.md", &f)?;
// alla platser: färdig data för varje ställe i Bibeln
let mut pl = String::from("# Alla platser i Bibeln\n\nGENERATED by gen/bibeldata.rs. Svenskt namn (när det kunde kopplas), engelskt, typ, koordinater, antal verser, foto.\n\n| svenska | engelska | typ | lat, lon | verser | foto |\n|---|---|---|---|---|---|\n");
for (id, p) in platser.iter().sorted_by_key(|(_, p)| std::cmp::Reverse(p.vers)) { pl += &format!("| {} | {} ({id}) | {} {} | {} | {} | {} |\n", sv_for(id), p.namn, p.typ, p.undertyp, p.lat.zip(p.lon).map(|(a, b)| format!("{a:.3}, {b:.3}")).unwrap_or_default(), p.vers, if p.bild.is_empty() { String::new() } else { format!("[{}]({})", p.kredit, p.bild) }); }
write("ut/bibeldata/PLATSER.md", &pl)?;
let kallor = "# Källor och licenser för bibeldatan\n\n- **Theographic Bible Metadata**, Robert Rouse m.fl. – CC BY-SA 4.0. Tabellerna `person`, `plats`, `handelse`, `vers_person`, `vers_plats`, `vers_grupp` i `lib/bibeldata.sqlite` bygger på den och delas under samma licens.\n- **STEPBible Data** (TIPNR, och TAHOT för talare i GT), Tyndale House Cambridge, STEPBible.org – CC BY 4.0.\n- **OpenBible.info Bible Geocoding Data** – CC BY 4.0. Fotona har var sitt upphov (kolumnen `kredit`).\n- **MACULA Greek Linguistic Datasets**, Biblica / Clear Bible – CC BY 4.0 (talare i NT, tabellen `talare_nt`).\n\nZip-filerna ligger utanför repot (`../../bibel/kalla/oppna`); allt här byggs om av `rsk gen/bibeldata.rs`.\n";
write("ut/bibeldata/KALLOR.md", kallor)?; write("lib/bibeldata-KALLOR.md", kallor)?; // licensen följer med databasen
println!("bibeldata på {:.1} s: {} verser, {} personer, {} platser, {} verser med talare (MACULA + TAHOT), {} oenigheter ({}), databas {} kB",
    t0.elapsed().as_secs_f64(), vara.len(), personer.len(), platser.len(), talare_nt.len(), konflikter.len(),
    typer.iter().map(|t| format!("{t} {}", konflikter.iter().filter(|c| c.1 == *t).count())).join(", "), std::fs::metadata(dbfil)?.len() / 1024);

// BibleData (tredje vittnet, 2026-12-16) läggs till i samma databas – annars försvinner dess tabeller när den byggs om
println!("{}", sh!("rsk gen/bibledata.rs")?);
