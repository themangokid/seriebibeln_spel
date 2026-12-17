#!/usr/bin/env rsk
---
# rsk: features=sql,archive
---
//! gen: bridge: vem som gör verben i NT enligt MACULA (2026-12-17, "Ja, gör det. Men se till att inte glömma GT sen") –
//!   macula-greek (Nestle1904, subjref + referent) + lib/bibeldata.sqlite (engelska → svenska namn) → src/gen/macula_subjekt.rs
//!   (`MACULA_SUBJEKT`: bok, kapitel, vers, de namngivna subjekten på svenska). Ett vittne, inte texten: regissören använder
//!   det bara där den annars gissar, och `examples/macula_prov.rs` mäter hur ofta regissören håller med.
//!   Inga MACULA-koder sparas, bara namnen. GT väntar på macula-hebrew (filen är en LFS-pekare här; hämtas när användaren vill).
use std::io::Read;
const KALLA: &str = "../../bibel/kalla/oppna";
let mut a = zip::ZipArchive::new(std::fs::File::open(format!("{KALLA}/macula-greek-main.zip"))?)?;
let mut s = String::new();
a.by_name("macula-greek-main/Nestle1904/tsv/macula-greek-Nestle1904.tsv")?.read_to_string(&mut s)?;
// MACULA:s bokförkortningar är desamma som våra (MAT, MRK, … REV)
struct T { gloss: String, referent: String, subjref: String }
let mut tok: HashMap<String, T> = HashMap::new();
let mut verb: Vec<(String, String)> = vec![];
for l in s.lines().skip(1) {
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() < 27 { continue; }
    let vers = c[1].split('!').next().unwrap_or("").to_string();
    tok.insert(c[0].to_string(), T { gloss: c[7].to_string(), referent: c[26].to_string(), subjref: c[25].to_string() });
    // bara berättarens tredje person och particip: "kom och lägg händerna på henne" (imperativ, andra person) är någon som
    // talar, och då är den som ska göra det inte den som handlar i versen (Mark 5:23)
    if c[3] == "verb" && !c[25].is_empty() && !matches!(c[14], "first" | "second") && c[20] != "imperative" { verb.push((vers, c[25].to_string())); }
}
// följ referenterna till ett egennamn (glossan börjar med stor bokstav och är inget pronomen)
const INTE: &[&str] = &["Him", "He", "I", "You", "They", "Them", "Lord", "Son", "Master", "Teacher", "Rabbi", "Father", "Spirit", "Christ"];
let namn = |mut id: String| -> Option<String> {
    for _ in 0..8 {
        let t = tok.get(&id)?;
        let g = t.gloss.trim_matches(|c: char| !c.is_alphabetic()).to_string();
        if g.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && !INTE.contains(&g.as_str()) && !g.contains(' ') { return Some(g); }
        // pronomen pekar med referent; ett substantiverat particip ("den som förrådde") med sitt eget subjekt
        let nasta = if !t.referent.is_empty() { &t.referent } else { &t.subjref };
        id = nasta.split_whitespace().next()?.to_string();
    }
    None
};
// engelska → svenska ur bibeldatan (första ordet i det svenska namnet; samma engelska namn kan ge flera svenska)
let db = sqlite("lib/bibeldata.sqlite")?;
let mut sv: HashMap<String, BTreeSet<String>> = HashMap::new();
for r in sql_rows(&db, "SELECT namn_en e, namn_sv s FROM person WHERE namn_sv != '' UNION SELECT namn_en, namn_sv FROM bd_person WHERE namn_sv != ''", [])? {
    let (Some(e), Some(s)) = (r["e"].as_str(), r["s"].as_str()) else { continue };
    // "Pontius Pilate" nås både som Pontius och Pilate
    let s = s.split_whitespace().last().filter(|w| w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)).unwrap_or(s.split_whitespace().next().unwrap_or("")).to_string();
    for e in e.split(|c: char| !c.is_alphabetic()).filter(|w| w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)) {
        if !s.is_empty() { sv.entry(e.to_string()).or_default().insert(s.clone()); }
    }
}
// talarnas engelska id (Glyssen) → det svenska talarnamnet, för dem bibeldatan saknar svenskt namn för (Pilate → Pilatus)
for l in lines("../../bibel/data/talare_ext.tsv")? {
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() < 7 { continue; }
    // "Peter (Simon)" → Peter
    let (s, e) = (c[4].trim(), c[6].split(" (").next().unwrap_or("").trim());
    if s.contains(' ') || e.contains(' ') || s.is_empty() || !e.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) { continue; }
    sv.entry(e.to_string()).or_insert_with(|| [s.to_string()].into());
}
sv.insert("God".into(), ["Gud".to_string()].into());
sv.insert("Jesus".into(), ["Jesus".to_string()].into());
let mut per: BTreeMap<(String, u16, u16), BTreeSet<String>> = BTreeMap::new();
let mut utan = 0; let mut med = 0;
for (v, ids) in &verb {
    let Some((bok, kv)) = v.split_once(' ') else { continue };
    let Some((k, vv)) = kv.split_once(':') else { continue };
    let (Ok(k), Ok(vv)) = (k.parse::<u16>(), vv.parse::<u16>()) else { continue };
    for id in ids.split_whitespace() {
        match namn(id.to_string()).and_then(|e| sv.get(&e).cloned()) {
            // flera svenska namn för samma engelska (Peter → Petrus, Simon): alla som alternativ, "Petrus|Simon"
            Some(n) if !n.is_empty() && n.len() <= 4 => { per.entry((bok.to_string(), k, vv)).or_default().insert(n.into_iter().collect::<Vec<_>>().join("|")); med += 1; }
            _ => utan += 1,
        }
    }
}
let mut rs = String::from("// GENERATED by gen/macula_subjekt.rs: do not edit\n//! Vem som gör verben i NT enligt MACULA: (bok, kapitel, vers, namngivna subjekt på svenska; \"A|B\" = samma person med flera möjliga svenska namn). Ett vittne – se gen/macula_subjekt.rs.\npub const MACULA_SUBJEKT: &[(&str, u16, u16, &[&str])] = &[\n");
for ((b, k, v), n) in &per { rs.push_str(&format!("    ({b:?}, {k}, {v}, &[{}]),\n", n.iter().map(|x| format!("{x:?}")).collect::<Vec<_>>().join(", "))); }
rs.push_str("];\n/// De namngivna subjekten i en vers enligt MACULA (tom lista: inget vittne)\npub fn subjekt_i(bok: &str, kap: u16, vers: u16) -> &'static [&'static str] {\n    MACULA_SUBJEKT.binary_search_by(|x| (x.0, x.1, x.2).cmp(&(bok, kap, vers))).map(|i| MACULA_SUBJEKT[i].3).unwrap_or(&[])\n}\n");
write("src/gen/macula_subjekt.rs", &rs)?;
println!("macula: {} verb med subjekt, {med} med ett namn vi känner, {utan} utan; {} verser → src/gen/macula_subjekt.rs", verb.len(), per.len());
