#!/usr/bin/env rsk
//! gen: table: föremålsregistret för hela Bibeln (2026-12-15) – vår text (../../bibel/data/verser.tsv, den enda sanningen)
//!   + talardatan (talare_ext.tsv: berättare eller replik) + kända ord (../design/bibelord.rs, ../design/ordlista.rs)
//!   + beslutstabellen (../design/foremal.rs: går före allt) + MACULA (bara förslag för NT-ord, inget checkas in)
//!   → ut/foremal/foremal.sqlite (grundform, omnämnande) + ut/foremal/FOREMAL.md (räkningen) + ut/foremal/GRANSKA.md (kön)
//! Användaren: "ALLA scener ska representeras korrekt … ta fram och räkna alla objekt i Bibeln, både manuellt och med
//! generatorer"; "du kan visst ha bilder på det (liknelser), men vi måste manuellt rätta dem för att få den korrekta
//! bibliska representationen". Därför: generatorn FÖRESLÅR (klass och visningssätt), beslutstabellen AVGÖR, och bara det
//! som är bekräftat räknas som facit. Rapporterna har ställen och ord, aldrig verstext (texten är skyddad, repot publikt).
//! Steg: ordförråd → grundformer (böjningar ihop) → klass (beslut, kända ord, MACULA-förslag, annars kön) → varje
//! omnämnande per vers med antal ("tolv korgar"), berättare/replik och textslag → förslag på visningssätt.
//! rsk gen/foremal.rs   (i spel/)
use std::io::Read;

let data = "../../bibel/data";
mkdir("ut/foremal")?;

// ---------- textslag per bok (../design/textslag.rs, läst som text: rsk når inte relativa moduler) ----------
let slag_rad = re(r#"\("(\w+)", (\w+)\)"#);
let textslag: HashMap<String, String> = read("../design/textslag.rs")?.lines().filter(|l| l.trim_start().starts_with("(\"")).flat_map(|l| slag_rad.captures_iter(l).map(|c| (c[1].to_string(), c[2].to_string())).collect::<Vec<_>>()).collect();
check!(textslag.len() == 66, "textslag: {} böcker", textslag.len());

// ---------- beslutstabellen (../design/foremal.rs) ----------
// Ord { grund: "korg", former: &[..], klass: Klass::Foremal, status: Status::Bekraftad }
// Visa { grund: "klippa", var: Var::Slag("Poesi"), visning: Visning::Bild, motiv: "..", varfor: "..", status: Status::Forslag }
let beslut_text = read("../design/foremal.rs").unwrap_or_default();
let ord_rad = re(r#"Ord \{ grund: "([^"]+)", former: &\[([^\]]*)\], klass: Klass::(\w+), status: Status::(\w+) \}"#);
let mut beslut_klass: HashMap<String, (String, String)> = HashMap::new(); // grundform → (klass, status)
let mut beslut_former: HashMap<String, String> = HashMap::new();          // form → grundform
for c in ord_rad.captures_iter(&beslut_text) {
    // ett beslut per ord: en dubblett tyst vinner den sista raden (fett blev mat igen 2026-12-15)
    check!(!beslut_klass.contains_key(&c[1]), "beslutstabellen har två Ord-rader för {}", &c[1]);
    beslut_klass.insert(c[1].to_string(), (c[3].to_string(), c[4].to_string()));
    for f in c[2].split(',').map(|s| s.trim().trim_matches('"')).filter(|s| !s.is_empty()) { beslut_former.insert(f.to_lowercase(), c[1].to_string()); }
}
let visa_rad = re(r#"Visa \{ grund: "([^"]+)", var: Var::(\w+)(?:\(([^)]*)\))?, visning: Visning::(\w+), motiv: "([^"]*)", varfor: "([^"]*)", status: Status::(\w+) \}"#);
struct VisaRegel { grund: String, var: String, arg: String, visning: String, status: String }
let visa_regler: Vec<VisaRegel> = visa_rad.captures_iter(&beslut_text).map(|c| VisaRegel { grund: c[1].to_string(), var: c[2].to_string(), arg: c.get(3).map(|m| m.as_str().to_string()).unwrap_or_default(), visning: c[4].to_string(), status: c[7].to_string() }).collect();

// ---------- kända ord: bibelord (klass ur avsnittets rubrik) och ordlistan ----------
let mut kanda: HashMap<String, String> = HashMap::new(); // form → klass
let mut kand_grund: HashMap<String, String> = HashMap::new(); // form → postens grundform (stympas aldrig)
let mut avsnitt = "Foremal".to_string();
for l in read("../design/bibelord.rs")?.lines() {
    let t = l.trim();
    if let Some(r) = t.strip_prefix("// ") { let r = r.to_lowercase();
        avsnitt = if r.starts_with("djur") { "Djur" } else if r.contains("växt") || r.contains("träd") { "Vaxt" } else if r.contains("himmelsk") { "Inte" } else if r.contains("mat") || r.contains("bröd") { "Mat" } else if r.contains("byggn") || r.contains("hus") { "Byggnad" } else if r.contains("kläd") { "Klader" } else { "Foremal" }.to_string(); }
    if t.starts_with("(&[") { let fs: Vec<String> = re(r#""([^"]+)""#).captures_iter(t.split(']').next().unwrap_or("")).map(|f| f[1].to_lowercase()).collect();
        for f in &fs { kanda.entry(f.clone()).or_insert(avsnitt.clone()); kand_grund.entry(f.clone()).or_insert(f.clone()); } }
}
for l in read("../design/ordlista.rs")?.lines().filter(|l| l.trim_start().starts_with("o!([")) {
    let forsta = l.split("], [").next().unwrap_or("");
    let fs: Vec<String> = re(r#""([^"]+)""#).captures_iter(forsta).map(|f| f[1].to_lowercase()).collect();
    // personposten (människa, kung, präst …): personer räknas för sig (gen/personer.rs), inte som föremål
    let k = if fs.iter().any(|f| f == "människa") { "Person" } else { "Foremal" };
    for f in fs.iter().filter(|f| f.chars().count() >= 3) { kanda.entry(f.clone()).or_insert(k.into()); kand_grund.entry(f.clone()).or_insert(f.clone()); }
}

// ---------- texten: verser, ord, berättare/replik ----------
struct Vers { bok: String, kap: u32, vers: u32, text: String }
let mut verser: Vec<Vers> = vec![];
for l in lines(&format!("{data}/verser.tsv"))? {
    let c: Vec<&str> = l.splitn(4, '\t').collect();
    if c.len() < 4 { continue; }
    let (Ok(k), Ok(v)) = (c[1].parse(), c[2].parse()) else { continue };
    verser.push(Vers { bok: c[0].into(), kap: k, vers: v, text: c[3].into() });
}
let mut har_talare: HashSet<(String, u32, u32)> = HashSet::new();
for l in lines(&format!("{data}/talare_ext.tsv"))?.into_iter().skip(1) {
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() > 4 { if let (Ok(k), Ok(v)) = (c[1].parse(), c[2].parse()) { har_talare.insert((c[0].into(), k, v)); } }
}
let ord_re = re(r"[A-Za-zÅÄÖåäöÉéÜü]+(?:-[A-Za-zÅÄÖåäöÉéÜü]+)*");
// varje ord: (form i gemener, versal?, satsens början?, efter replikens kolon?)
let ord_i = |v: &Vers, tal: bool| -> Vec<(String, bool, bool, bool)> {
    let kolon = if tal { v.text.find(':') } else { None };
    let mut ut = vec![]; let mut forra_slut = 0usize;
    for m in ord_re.find_iter(&v.text) {
        let mellan = &v.text[forra_slut..m.start()];
        let borjan = forra_slut == 0 || mellan.contains(['.', '!', '?', ':']);
        let s = m.as_str();
        ut.push((s.to_lowercase(), s.chars().next().map(|c| c.is_uppercase()).unwrap_or(false), borjan, kolon.map(|k| m.start() > k).unwrap_or(false)));
        forra_slut = m.end();
    }
    ut
};

// ---------- ordförrådet och grundformerna ----------
let tokens: Vec<Vec<(String, bool, bool, bool)>> = verser.iter().map(|v| ord_i(v, har_talare.contains(&(v.bok.clone(), v.kap, v.vers)))).collect();
let mut antal_form: HashMap<String, usize> = HashMap::new();
let mut versal_mitt: HashMap<String, (usize, usize)> = HashMap::new(); // form → (versal mitt i satsen, mitt i satsen)
for t in &tokens { for (f, vers_, borjan, _) in t.iter().cloned() { *antal_form.entry(f.clone()).or_default() += 1; if !borjan { let e = versal_mitt.entry(f).or_default(); e.1 += 1; if vers_ { e.0 += 1; } } } }
// namn: nästan alltid versal mitt i satsen – personer och platser räknas för sig (gen/personer.rs, platserna)
let ar_namn = |f: &str| versal_mitt.get(f).map(|(v, n)| *n >= 2 && *v * 10 >= *n * 8).unwrap_or(false);
// grundform: kortaste formen i texten som formen är en böjning av (korgarna → korg, duvor → duva, husets → hus)
const ANDELSER: &[&str] = &["arnas", "ernas", "ornas", "arna", "erna", "orna", "ens", "ets", "ans", "na", "ar", "er", "or", "en", "et", "n", "s", "t"];
let grund_av = |f: &str| -> String {
    if let Some(g) = beslut_former.get(f) { return g.clone(); }
    // en känd form som själv är en böjning av en annan känd form (korgar → korg) går dit, annars står den kvar
    let n_f = antal_form.get(f).copied().unwrap_or(0);
    let mut bast = f.to_string();
    for a in ANDELSER {
        let Some(s) = f.strip_suffix(a) else { continue };
        // -n, -s, -t bara från ord på minst fyra bokstäver kvar (vin ≠ vi, son ≠ so, barn ≠ bar)
        if s.chars().count() < if a.len() <= 1 { 4 } else { 3 } { continue; }
        for kand in [s.to_string(), format!("{s}e"), format!("{s}a")] {
            let n_k = antal_form.get(&kand).copied().unwrap_or(0);
            // aldrig till ett känt ords grundform som formen inte hör till, och aldrig till ett ord som är mer än 20 gånger vanligare
            if kand == f || n_k == 0 || (n_k > 20 * n_f.max(1) && !kand_grund.contains_key(&kand)) { continue; }
            if kand.chars().count() < bast.chars().count() { bast = kand; }
        }
    }
    bast
};
let mut grund: HashMap<String, String> = HashMap::new();
for f in antal_form.keys() { grund.insert(f.clone(), grund_av(f)); }
let mut former_av: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
for (f, g) in &grund { former_av.entry(g.clone()).or_default().insert(f.clone()); }
let antal_grund = |g: &str| -> usize { former_av.get(g).map(|fs| fs.iter().map(|f| antal_form.get(f).copied().unwrap_or(0)).sum()).unwrap_or(0) };

// ---------- MACULA (NT): vilken grekisk betydelsedomän en svensk grundform står med – bara förslag ----------
// Louw–Nida: 1 geografi, 2 ämnen, 3 växter, 4 djur, 5 mat, 6 redskap, 7 byggnader, 8 kropp
let ln_klass = |d: u32| -> Option<&'static str> { match d { 1 => Some("Natur"), 2 => Some("Amne"), 3 => Some("Vaxt"), 4 => Some("Djur"), 5 => Some("Mat"), 6 => Some("Foremal"), 7 => Some("Byggnad"), 8 => Some("Kropp"), _ => None } };
let mut ln_vers: HashMap<(String, u32, u32), BTreeSet<String>> = HashMap::new(); // vers → LN-koder för substantiv
if let Ok(fil) = std::fs::File::open("../../bibel/kalla/oppna/macula-greek-main.zip") {
    let mut z = zip::ZipArchive::new(fil)?;
    let mut t = String::new();
    z.by_name("macula-greek-main/Nestle1904/tsv/macula-greek-Nestle1904.tsv")?.read_to_string(&mut t)?;
    let mut rubrik: Vec<&str> = vec![];
    for (i, l) in t.lines().enumerate() {
        let c: Vec<&str> = l.split('\t').collect();
        if i == 0 { rubrik = c; continue; }
        let col = |n: &str| rubrik.iter().position(|x| *x == n).and_then(|p| c.get(p)).copied().unwrap_or("");
        if col("class") != "noun" { continue; }
        let (r, ln) = (col("ref"), col("ln"));
        if ln.is_empty() || col("type") == "proper" { continue; }
        let Some((bok, rest)) = r.split_once(' ') else { continue };
        let Some((kv, _)) = rest.split_once('!') else { continue };
        let Some((k, v)) = kv.split_once(':') else { continue };
        let (Ok(k), Ok(v)) = (k.parse(), v.parse()) else { continue };
        for kod in ln.split_whitespace() { ln_vers.entry((bok.to_string(), k, v)).or_default().insert(kod.to_string()); }
    }
}
// för varje grundform i NT: Dice mot varje LN-kod; bästa koden med Dice ≥ 0,4 och minst 3 gemensamma verser
let mut grund_vers_nt: HashMap<String, BTreeSet<usize>> = HashMap::new();
let mut kod_vers: HashMap<String, BTreeSet<usize>> = HashMap::new();
for (i, v) in verser.iter().enumerate() {
    let Some(koder) = ln_vers.get(&(v.bok.clone(), v.kap, v.vers)) else { continue };
    for k in koder { kod_vers.entry(k.clone()).or_default().insert(i); }
    for (f, _, _, _) in &tokens[i] { grund_vers_nt.entry(grund[f].clone()).or_default().insert(i); }
}
let mut ln_forslag: HashMap<String, (String, f64, usize)> = HashMap::new(); // grundform → (kod, dice, gemensamma)
for (g, gv) in &grund_vers_nt {
    if gv.len() < 3 { continue; }
    let mut bast: Option<(String, f64, usize)> = None;
    let mut raknade: HashMap<&String, usize> = HashMap::new();
    for i in gv { if let Some(koder) = ln_vers.get(&(verser[*i].bok.clone(), verser[*i].kap, verser[*i].vers)) { for k in koder { *raknade.entry(k).or_default() += 1; } } }
    for (k, n) in raknade { if n < 3 { continue; } let d = 2.0 * n as f64 / (gv.len() + kod_vers[k].len()) as f64; if bast.as_ref().map(|b| d > b.1).unwrap_or(true) { bast = Some((k.clone(), d, n)); } }
    if let Some(b) = bast.filter(|b| b.1 >= 0.4) { ln_forslag.insert(g.clone(), b); }
}

// ---------- kön klassad (design/foremal.rs GRUNDKLASS, 2026-12-16): grundform → klass, status Förslag ----------
let grundklass_rad = re(r#"\(Klass::(\w+), "([^"]*)"\)"#);
let gk_text = beslut_text.split("pub const GRUNDKLASS").nth(1).unwrap_or("").to_string();
let mut grundklass: HashMap<String, String> = HashMap::new();
for c in grundklass_rad.captures_iter(&gk_text) { for w in c[2].split_whitespace() { check!(grundklass.get(w).map(|k| k == &c[1]).unwrap_or(true), "GRUNDKLASS har {w} i två klasser"); grundklass.insert(w.to_string(), c[1].to_string()); } }

// ---------- källorna (2026-12-16, grundsanningen): bibeldatans namn och folk, och ordets böjning ----------
// Ett ord som böjs som ett verb (plundra, plundrar, plundrat) är inget föremål; ett folk (ammoniter, fariseer) är
// människor; ett plats- eller personnamn ur bibeldatan (Theographic, BibleData) är plats eller person, inte en sak.
let bdb = sqlite("lib/bibeldata.sqlite")?;
let platsnamn: HashSet<String> = sql_rows(&bdb, "select lower(namn_sv) n from plats where namn_sv != ''", [])?.iter().map(|r| r["n"].as_str().unwrap_or("").to_string()).collect();
let personnamn: HashSet<String> = sql_rows(&bdb, "select lower(namn_sv) n from person where namn_sv != '' union select lower(namn_sv) from bd_person where namn_sv != ''", [])?.iter().map(|r| r["n"].as_str().unwrap_or("").to_string()).collect();
let kalla_klass = |g: &str, fs: &BTreeSet<String>| -> Option<(&'static str, &'static str)> {
    let plural_substantiv = fs.iter().any(|f| f.ends_with("erna") || f.ends_with("arna") || f.ends_with("orna") || f.ends_with("ena") && f.len() > g.len() + 2);
    let stam = g.trim_end_matches('a');
    let verbslut = [format!("{stam}ar"), format!("{stam}ade"), format!("{stam}at"), format!("{stam}as"), format!("{stam}er"), format!("{stam}de"), format!("{stam}te"), format!("{g}r"), format!("{g}s"), format!("{g}t")];
    if !plural_substantiv && fs.iter().filter(|f| verbslut.contains(f)).count() >= 2 { return Some(("Inte", "böjs som ett verb")); }
    if ["it", "iter", "eer", "éer", "ier"].iter().any(|s| g.ends_with(s)) && fs.iter().any(|f| f.ends_with("erna") || f.ends_with("iter") || f.ends_with("eer")) { return Some(("Person", "ett folk")); }
    if fs.iter().any(|f| personnamn.contains(f)) { return Some(("Person", "personnamn (bibeldatan)")); }
    if fs.iter().any(|f| platsnamn.contains(f)) { return Some(("Inte", "platsnamn (bibeldatan)")); }
    None
};

// ---------- klass per grundform: beslut → kända ord → MACULA-förslag → källorna → okänd (kön) ----------
struct Grund { klass: String, kalla: String, status: String }
let mut klass: BTreeMap<String, Grund> = BTreeMap::new();
for (g, fs) in &former_av {
    if fs.iter().all(|f| ar_namn(f)) { continue; }
    let k = if let Some((k, s)) = beslut_klass.get(g) { Grund { klass: k.clone(), kalla: "beslut".into(), status: s.clone() } }
        else if let Some(k) = grundklass.get(g) { Grund { klass: k.clone(), kalla: "kön klassad 2026-12-16".into(), status: "Forslag".into() } }
        else if let Some(k) = fs.iter().find_map(|f| kanda.get(f)) { Grund { klass: k.clone(), kalla: "kända ord".into(), status: "Forslag".into() } }
        else if let Some((kod, _, _)) = ln_forslag.get(g) { match kod.split('.').next().and_then(|d| d.parse::<u32>().ok()).and_then(ln_klass) { Some(k) => Grund { klass: k.into(), kalla: format!("MACULA {kod}"), status: "Forslag".into() }, None => Grund { klass: "Inte".into(), kalla: format!("MACULA {kod}"), status: "Forslag".into() } } }
        else if let Some((k, varfor)) = kalla_klass(g, fs) { Grund { klass: k.into(), kalla: format!("källorna: {varfor}"), status: "Forslag".into() } }
        else { Grund { klass: "Okand".into(), kalla: String::new(), status: "Forslag".into() } };
    klass.insert(g.clone(), k);
}
let ar_foremal = |k: &str| !matches!(k, "Inte" | "Okand" | "Person");

// ---------- omnämnanden: varje förekomst av ett föremål, per vers ----------
const TAL: &[(&str, u32)] = &[("en", 1), ("ett", 1), ("två", 2), ("tre", 3), ("fyra", 4), ("fem", 5), ("sex", 6), ("sju", 7), ("åtta", 8), ("nio", 9), ("tio", 10), ("elva", 11), ("tolv", 12), ("tjugo", 20), ("trettio", 30), ("fyrtio", 40), ("femtio", 50), ("sextio", 60), ("sjuttio", 70), ("hundra", 100), ("tusen", 1000)];
let visning_for = |slag: &str, tal: bool| -> &'static str {
    match (slag, tal) {
        ("Berattelse", false) | ("Evangelium", false) => "Scen",
        ("Berattelse", true) | ("Evangelium", true) => "Tal",
        ("Lag", _) => "Foreskrift",
        ("Syn", _) => "Syn",
        _ => "Bild",
    }
};
let db_fil = "ut/foremal/foremal.sqlite";
let _ = std::fs::remove_file(db_fil);
let db = sqlite(db_fil)?;
db.execute_batch("CREATE TABLE grund(grund TEXT PRIMARY KEY, former TEXT, antal INT, klass TEXT, kalla TEXT, status TEXT);
 CREATE TABLE omnamnande(bok TEXT, kap INT, vers INT, grund TEXT, form TEXT, antal INT, del TEXT, slag TEXT, visning TEXT, regel TEXT, status TEXT);")?;
let tx = db.unchecked_transaction()?;
for (g, k) in &klass { tx.execute("INSERT INTO grund VALUES (?1,?2,?3,?4,?5,?6)", rusqlite::params![g, former_av[g].iter().cloned().collect::<Vec<_>>().join(","), antal_grund(g) as i64, k.klass, k.kalla, k.status])?; }
let mut omn = 0usize;
for (vi, v) in verser.iter().enumerate() {
    let slag = textslag.get(&v.bok).cloned().unwrap_or_default();
    let ord = &tokens[vi];
    for (i, (f, _, _, i_tal)) in ord.iter().enumerate() {
        let g = &grund[f];
        let Some(k) = klass.get(g) else { continue };
        if !ar_foremal(&k.klass) { continue; }
        let antal = if i > 0 { TAL.iter().find(|t| t.0 == ord[i - 1].0).map(|t| t.1 as i64) } else { None };
        // visningssätt: beslutstabellen (mest precis vinner: vers > ställe > bok > slag > allt), annars förslaget
        let precision = |r: &VisaRegel| -> Option<u8> { match r.var.as_str() {
            "Vers" => { let a: Vec<&str> = r.arg.trim_matches('"').split([' ', ':']).collect(); (a.len() == 3 && a[0] == v.bok && a[1].parse() == Ok(v.kap) && a[2].parse() == Ok(v.vers)).then_some(4) }
            "Bok" => (r.arg.trim_matches('"') == v.bok).then_some(2),
            "Slag" => (r.arg.trim_matches('"') == slag).then_some(1),
            "Allt" => Some(0),
            _ => None } };
        let regel = visa_regler.iter().filter(|r| &r.grund == g).filter_map(|r| precision(r).map(|p| (p, r))).max_by_key(|x| x.0).map(|x| x.1);
        let (visning, regelnamn, status) = match regel { Some(r) => (r.visning.clone(), format!("{}({})", r.var, r.arg), r.status.clone()), None => (visning_for(&slag, *i_tal).to_string(), "förslag".into(), "Forslag".into()) };
        tx.execute("INSERT INTO omnamnande VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)", rusqlite::params![v.bok, v.kap, v.vers, g, f, antal, if *i_tal { "replik" } else { "berättare" }, slag, visning, regelnamn, status])?;
        omn += 1;
    }
}
tx.commit()?;


// ---------- bron till spelet: src/gen/textsaker.rs (vilka ord ställer ut vilka sorter i scenen) ----------
// Beslutstabellens Rita-rader, och ord vars grundform redan är en av penselns små sorter (recept::motiv_for, svg-biblioteket).
// Landskap och byggnader ställs inte ut ur texten ("Israels hus" är en släkt): de kommer ur platsen (design/platser.rs, mangd.rs).
let rita_rad = re(r#"Rita \{ grund: "([^"]+)", sorter: &\[([^\]]*)\], antal: (\d+),"#);
let mut rita: BTreeMap<String, (Vec<String>, u32)> = BTreeMap::new();
for c in rita_rad.captures_iter(&beslut_text) { check!(!rita.contains_key(&c[1]), "beslutstabellen har två Rita-rader för {}", &c[1]); rita.insert(c[1].to_string(), (re(r#""([^"]+)""#).captures_iter(&c[2]).map(|x| x[1].to_string()).collect(), c[3].parse().unwrap_or(1))); }
let recept_rs = read("design/recept.rs")?;
let motiv_rad = recept_rs.lines().skip_while(|l| !l.contains("pub fn motiv_for")).take_while(|l| !l.starts_with("/// kontaktskuggans")).collect::<Vec<_>>().join("\n");
let mut sma: BTreeSet<String> = re(r#""([a-zåäö]+)""#).captures_iter(&motiv_rad).map(|c| c[1].to_string()).collect();
for c in re(r#"(?m)^\s*\("([a-zåäö_]+)","#).captures_iter(&read("design/recept_svg.rs")?) { sma.insert(c[1].to_string()); }
const INTE_UR_TEXTEN: &[&str] = &["hus", "mur", "port", "portar", "stadsport", "dörr", "dörrar", "klippa", "grav", "trappa", "pelare", "sten", "tuva", "vass", "buske", "palm", "träd", "olivträd", "pylon", "obelisk", "lerhus", "papyrus", "papyrustopp", "motstrand", "villa", "silo", "stand", "pyramid", "lotus", "tron", "skepp", "skeppet", "tält", "stock"];
// former som också är vanliga verb eller andra ord ("han får", "tacka Gud")
const FEL_FORMER: &[&str] = &["får", "tacka", "tackar", "tackade", "tacken", "ko", "mat"];
let mut bro: Vec<(String, Vec<String>, u32)> = vec![];
for (g, fs) in &former_av {
    let Some(k) = klass.get(g) else { continue };
    let (sorter, antal) = if let Some(r) = rita.get(g) { r.clone() } else if sma.contains(g) && !INTE_UR_TEXTEN.contains(&g.as_str()) && ar_foremal(&k.klass) { (vec![g.clone()], 1) } else { continue };
    for f in fs { if !FEL_FORMER.contains(&f.as_str()) && !INTE_UR_TEXTEN.contains(&f.as_str()) { bro.push((f.clone(), sorter.clone(), antal)); } }
}
bro.sort();
let berattande: Vec<&String> = textslag.iter().filter(|(_, s)| matches!(s.as_str(), "Berattelse" | "Evangelium")).map(|(b, _)| b).sorted().collect();
let mut rs = String::from("// GENERATED by gen/foremal.rs: do not edit\n//! Föremålen texten nämner → sorterna som ställs ut i scenen (las::plan, Spel::satt_saker). Ur beslutstabellen\n//! (../design/foremal.rs: Rita) och penselns små sorter. (ordform, sorter turvis, antal när texten inte säger hur många)\n");
rs.push_str(&format!("pub const TEXTSAKER: &[(&str, &[&str], u32)] = &[\n{}];\n", bro.iter().map(|(f, s, n)| format!("    (\"{f}\", &[{}], {n}),\n", s.iter().map(|x| format!("\"{x}\"")).join(", "))).collect::<String>()));
rs.push_str(&format!("/// böcker där berättaren skildrar det som händer (textslag Berättelse och Evangelium): bara där ställs föremål ut\npub const BERATTANDE: &[&str] = &[{}];\n", berattande.iter().map(|b| format!("\"{b}\"")).join(", ")));
rs.push_str(&format!("/// räkneord före föremålet (\"tolv korgar\")\npub const TAL: &[(&str, u32)] = &[{}];\n", TAL.iter().map(|(o, n)| format!("(\"{o}\", {n})")).join(", ")));
let gammal = read("src/gen/textsaker.rs").unwrap_or_default();
if gammal != rs { write("src/gen/textsaker.rs", &rs)?; }
println!("bron till spelet: {} ordformer → {} sorter (src/gen/textsaker.rs)", bro.len(), bro.iter().flat_map(|b| b.1.iter()).collect::<BTreeSet<_>>().len());

// ---------- rapporterna ----------
let n_vers = verser.len();
let rad = |sql: &str| -> Result<Vec<IndexMap<String, serde_json::Value>>> { sql_rows(&db, sql, []) };
let mut md = format!("# Föremålsregistret (GENERATED by gen/foremal.rs: do not edit)\n\nHela Bibeln: {n_vers} verser, {} ordformer, {} grundformer (namn borträknade). Klass och visningssätt är **förslag** tills beslutstabellen (`../design/foremal.rs`) bekräftar dem – bara bekräftat räknas som facit. Inga verstexter här, bara ställen och ord.\n\n", antal_form.len(), klass.len());
md.push_str(&format!("**{omn} omnämnanden av föremål** i {} verser.\n\n## Klasser\n\n| Klass | Grundformer | Omnämnanden | Granskade / bekräftade grundformer |\n|---|---|---|---|\n", sql_one::<i64>(&db, "SELECT count(DISTINCT bok||kap||':'||vers) FROM omnamnande", [])?));
for r in rad("SELECT g.klass, count(DISTINCT g.grund) n, (SELECT count(*) FROM omnamnande o JOIN grund h ON h.grund = o.grund WHERE h.klass = g.klass) o, sum(g.status = 'Granskad') gr, sum(g.status = 'Bekraftad') b FROM grund g GROUP BY g.klass ORDER BY o DESC")? { md.push_str(&format!("| {} | {} | {} | {} / {} |\n", r["klass"].as_str().unwrap_or(""), r["n"], r["o"], r["gr"], r["b"])); }
md.push_str("\n## Visningssätt (förslag eller beslut)\n\n| Visning | Omnämnanden | Granskade | Bekräftade |\n|---|---|---|---|\n");
for r in rad("SELECT visning, count(*) n, sum(status = 'Granskad') gr, sum(status = 'Bekraftad') b FROM omnamnande GROUP BY visning ORDER BY n DESC")? { md.push_str(&format!("| {} | {} | {} | {} |\n", r["visning"].as_str().unwrap_or(""), r["n"], r["gr"], r["b"])); }
md.push_str("\n## De 150 vanligaste föremålen\n\n| Föremål | Klass | Omnämnanden | i scen | i replik | bild/syn/föreskrift | böcker | källa |\n|---|---|---|---|---|---|---|---|\n");
for r in rad("SELECT o.grund, g.klass, g.kalla, count(*) n, sum(o.visning='Scen') s, sum(o.visning='Tal') t, sum(o.visning IN ('Bild','Syn','Foreskrift')) b, count(DISTINCT o.bok) bk FROM omnamnande o JOIN grund g ON g.grund = o.grund GROUP BY o.grund ORDER BY n DESC LIMIT 150")? {
    md.push_str(&format!("| {} | {} | {} | {} | {} | {} | {} | {} |\n", r["grund"].as_str().unwrap_or(""), r["klass"].as_str().unwrap_or(""), r["n"], r["s"], r["t"], r["b"], r["bk"], r["kalla"].as_str().unwrap_or("")));
}
md.push_str("\n## Per bok\n\n| Bok | Slag | Omnämnanden | i scen | Olika föremål |\n|---|---|---|---|---|\n");
for r in rad("SELECT bok, slag, count(*) n, sum(visning='Scen') s, count(DISTINCT grund) d FROM omnamnande GROUP BY bok ORDER BY min(rowid)")? { md.push_str(&format!("| {} | {} | {} | {} | {} |\n", r["bok"].as_str().unwrap_or(""), r["slag"].as_str().unwrap_or(""), r["n"], r["s"], r["d"])); }
write("ut/foremal/FOREMAL.md", &md)?;

// granskningskön: okända grundformer (flest förekomster först) och förslag som påverkar mest – med "Nu:" som gäller tills någon svarar
let mut kö = String::from("# Granska föremålen (GENERATED by gen/foremal.rs: do not edit)\n\nSvara med en mening per rad – det förs in i `../design/foremal.rs` och gäller sedan i hela Bibeln. **Nu:** är det som gäller om ingen svarar. Ställena är exempel (inga verstexter).\n\n## 1. Okända ord, flest förekomster först (är det ett föremål, och vilket slag?)\n\n");
// bara ord som ser ut som substantiv: någon form i bestämd form (korgen, korgarna) – och inga småord
const SMAORD: &[&str] = &["och", "som", "till", "för", "det", "den", "de", "att", "han", "hon", "jag", "inte", "har", "är", "på", "en", "ett", "med", "av", "dem", "du", "så", "var", "men", "från", "när", "där", "här", "hela", "genom", "inför", "mellan", "efter", "under", "över", "utan", "eller", "vara", "bli", "kan", "ska", "skulle", "ingen", "något", "någon", "andra", "egen", "sin", "min", "din", "vår", "er", "hans", "hennes", "deras", "dessa", "denna", "detta", "alla", "allt", "inge", "sedan", "igen", "emot", "mot", "inom", "ovan", "nedan", "ifrån", "sådan", "vilken", "annan"];
let substantivlik = |g: &str| former_av.get(g).map(|fs| fs.iter().any(|f| ["en", "et", "arna", "erna", "orna"].iter().any(|a| f.ends_with(a) && f.chars().count() > a.chars().count() + 2))).unwrap_or(false) && !SMAORD.contains(&g) && g.chars().count() >= 3;
let mut okanda: Vec<(&String, usize)> = klass.iter().filter(|(g, k)| k.klass == "Okand" && substantivlik(g)).map(|(g, _)| (g, antal_grund(g))).filter(|x| x.1 >= 3).collect();
okanda.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
write("ut/foremal/okanda.txt", &okanda.iter().map(|(g, n)| format!("{g} {n}")).collect::<Vec<_>>().join("\n"))?;
let mut exempel_m: HashMap<String, Vec<String>> = HashMap::new();
for (i, v) in verser.iter().enumerate() { for w in &tokens[i] { let e = exempel_m.entry(grund[&w.0].clone()).or_default(); let r = format!("{} {}:{}", v.bok, v.kap, v.vers); if e.len() < 3 && !e.contains(&r) { e.push(r); } } }
let exempel = |g: &str| -> String { exempel_m.get(g).map(|e| e.join(", ")).unwrap_or_default() };
for (g, n) in okanda.iter().take(300) { kö.push_str(&format!("- **{g}** ({n}; {}) – former: {} – Nu: inte ett föremål\n", exempel(g), former_av[*g].iter().take(6).cloned().collect::<Vec<_>>().join(", "))); }
kö.push_str(&format!("\n({} okända ord med minst 3 förekomster, de 300 vanligaste ovan.)\n\n## 2. Föreslagna föremål som inte är bekräftade, flest omnämnanden först (stämmer klassen?)\n\n", okanda.len()));
for r in rad("SELECT o.grund, g.klass, g.kalla, count(*) n FROM omnamnande o JOIN grund g ON g.grund = o.grund WHERE g.status = 'Forslag' GROUP BY o.grund ORDER BY n DESC LIMIT 200")? {
    let g = r["grund"].as_str().unwrap_or("");
    kö.push_str(&format!("- **{g}** ({} omnämnanden; {}) – Nu: {} ({})\n", r["n"], exempel(g), r["klass"].as_str().unwrap_or(""), r["kalla"].as_str().unwrap_or("")));
}
kö.push_str("\n## 3. Visningssätt som är förslag, per föremål och textslag (bild, syn, föreskrift eller replik – hur ska det illustreras?)\n\n");
for r in rad("SELECT grund, slag, visning, count(*) n FROM omnamnande WHERE status = 'Forslag' AND visning != 'Scen' GROUP BY grund, slag, visning ORDER BY n DESC LIMIT 150")? {
    kö.push_str(&format!("- **{}** i {} ({} gånger) – Nu: {}\n", r["grund"].as_str().unwrap_or(""), r["slag"].as_str().unwrap_or(""), r["n"], r["visning"].as_str().unwrap_or("")));
}
write("ut/foremal/GRANSKA.md", &kö)?;
println!("föremålsregistret: {n_vers} verser, {} grundformer, {omn} omnämnanden av föremål ({} okända ord ≥ 3 förekomster i kön) → {db_fil}, ut/foremal/FOREMAL.md, ut/foremal/GRANSKA.md", klass.len(), okanda.len());
