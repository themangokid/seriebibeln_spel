#!/usr/bin/env rx
//! use: sql
//! gen: probe: källorna mätta (2026-12-16, projektkartan rad 1 "Källorna": "fortsätt med denna nivån") – varje källa
//! i siffror, och talarna i GT för första gången mot ett vittne (TAHOT), som NT mot MACULA. Ingen verstext.
//!   rsk gen/kallor.rs   → ut/kallor/KALLOR.md, ut/kallor/talare_oenighet.tsv, en rad
//! Läser: ../../bibel/data/verser.tsv, talare_ext.tsv, lib/bibeldata.sqlite (talare, konflikt, vers_person, vers_plats, plan)
#[path = "delning.rs"] mod delning;
let data = "../../bibel/data";
let db = sqlite("lib/bibeldata.sqlite")?;
let verser: Vec<String> = lines(&format!("{data}/verser.tsv"))?;
let nycklar: HashSet<String> = verser.iter().filter_map(|l| { let c: Vec<&str> = l.split('\t').collect(); (c.len() > 3).then(|| format!("{} {}:{}", c[0], c[1], c[2])) }).collect();
let nt_start = ["MAT","MRK","LUK","JHN","ACT","ROM","1CO","2CO","GAL","EPH","PHP","COL","1TH","2TH","1TI","2TI","TIT","PHM","HEB","JAS","1PE","2PE","1JN","2JN","3JN","JUD","REV"];
let nt = |nyckel: &str| nt_start.contains(&nyckel.split(' ').next().unwrap_or(""));

// ---- talarna: vår data (engelska namnet) mot vittnet (TAHOT i GT, MACULA i NT), bara där vittnet har ett egennamn ----
let mut var: HashMap<String, Vec<String>> = HashMap::new();
for (i, l) in lines(&format!("{data}/talare_ext.tsv"))?.iter().enumerate() {
    if i == 0 { continue; }
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() < 8 { continue; }
    var.entry(format!("{} {}:{}", c[0], c[1], c[2])).or_default().push(c[6].to_lowercase());
}
// samma talare under olika namn hos källorna: Gud/HERREN, Jesus
let grupp = |n: &str| -> String { let n = n.to_lowercase(); match n.as_str() { "lord" | "god" | "lord god" | "the lord" | "god almighty" | "lord of hosts" | "yahweh" => "gud".into(), _ => n.trim_start_matches("to ").trim_start_matches("of ").trim_start_matches("the ").to_string() } };
// samma talare skrivs olika: "festus, governor of judea", "jacob (israel)", "pharisees, some" – vittnets första ord bland våra ord räcker
let ord_i = |n: &str| -> Vec<String> { n.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(String::from).collect() };
let mut tal: BTreeMap<&str, [usize; 3]> = BTreeMap::new(); // [vittnet har egennamn, vi har talare, samma]
let mut oenig: Vec<String> = vec![];
// sortering av oenigheterna (beslut A 2026-12-16: talaren i ett citat är den som talar nu):
//   citat      – vittnet ger den citerade (Gud i "Herren sa till mig: …"), vi den som talar nu
//   ord_i_tal  – vittnet har läst en plats eller ett folk i talet som talare ("egypt" mot "egyptians", "hebron")
//   samma      – samma person, olika stavning eller namn (Ornan/Araunah i Theographic, Phinehas/Phineas)
//   granska    – resten: läses vers för vers
let platser_en: HashSet<String> = sql_rows(&db, "SELECT lower(namn_en) n FROM plats", [])?.iter().map(|r| r["n"].as_str().unwrap_or("").to_string()).collect();
let mut ocksa: HashMap<String, HashSet<String>> = HashMap::new();
for r in sql_rows(&db, "SELECT lower(namn_en) n, lower(ocksa) o FROM person WHERE ocksa != ''", [])? {
    let n = r["n"].as_str().unwrap_or("").to_string();
    for o in r["o"].as_str().unwrap_or("").split(|c: char| c == ',' || c == ';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()) { ocksa.entry(n.clone()).or_default().insert(o.clone()); ocksa.entry(o).or_default().insert(n.clone()); }
}
let skelett = |s: &str| -> String { s.chars().filter(|c| c.is_alphabetic() && !"aeiouyh".contains(*c)).collect() };
let mut sortering: BTreeMap<(&str, &str), usize> = BTreeMap::new();
// versens text (bara för att se om vittnets person nämns i den – texten skrivs aldrig ut) och svenska namn per engelskt
let text_av: HashMap<String, String> = verser.iter().filter_map(|l| { let c: Vec<&str> = l.splitn(4, '\t').collect(); (c.len() == 4).then(|| (format!("{} {}:{}", c[0], c[1], c[2]), c[3].to_string())) }).collect();
let mut sv_av: HashMap<String, HashSet<String>> = HashMap::new();
for r in sql_rows(&db, "SELECT lower(namn_en) e, namn_sv s FROM person WHERE namn_sv != ''", [])? { sv_av.entry(r["e"].as_str().unwrap_or("").to_string()).or_default().insert(r["s"].as_str().unwrap_or("").to_string()); }
sv_av.entry("gud".into()).or_default().extend(["Gud".to_string(), "HERREN".to_string(), "Herren".to_string()]);
let granne = |nyckel: &str, d: i64| -> String { let (b, kv) = nyckel.split_once(' ').unwrap_or(("", "")); let (k, v) = kv.split_once(':').unwrap_or(("0", "0")); format!("{b} {k}:{}", v.parse::<i64>().unwrap_or(0) + d) };
let mut granska: Vec<String> = vec![];
let mut oenig_namn: BTreeMap<(String, String), usize> = BTreeMap::new();
// alla vittnets talare i versen (också "lärjungarna" utan egennamn): i Joh 16:17 talar lärjungarna och citerar Jesus –
// vittnet ger båda, och vi har rätt om någon av dem är vår
let mut vitt_alla: HashMap<String, Vec<String>> = HashMap::new();
for r in sql_rows(&db, "SELECT nyckel, namn FROM talare", [])? { vitt_alla.entry(r["nyckel"].as_str().unwrap_or("").to_string()).or_default().push(r["namn"].as_str().unwrap_or("").to_string()); }
for r in sql_rows(&db, "SELECT nyckel, namn, kalla FROM talare WHERE egennamn = 1", [])? {
    let nyckel = r["nyckel"].as_str().unwrap_or("").to_string();
    let vitt = grupp(r["namn"].as_str().unwrap_or(""));
    let t = if nt(&nyckel) { "NT (MACULA)" } else { "GT (TAHOT)" };
    let e = tal.entry(t).or_default();
    e[0] += 1;
    let Some(vara) = var.get(&nyckel) else { continue };
    e[1] += 1;
    let vara_g: Vec<String> = vara.iter().map(|n| grupp(n)).collect();
    let forsta = vitt.split(' ').next().unwrap_or("").to_string();
    let ovriga: Vec<String> = vitt_alla.get(&nyckel).map(|v| v.iter().map(|n| grupp(n)).collect()).unwrap_or_default();
    let traff = |v: &str| { let f = v.split(' ').next().unwrap_or("").to_string(); vara_g.iter().any(|n| n == v || ord_i(n).contains(&f) || (f.len() > 4 && ord_i(n).iter().any(|w| w.starts_with(&f[..f.len() - 1])))) };
    if traff(&vitt) || ovriga.iter().any(|o| traff(o)) { e[2] += 1; }
    else {
        *oenig_namn.entry((vitt.clone(), vara_g.join("+"))).or_default() += 1;
        let vara_ord: Vec<String> = vara_g.iter().flat_map(|n| ord_i(n)).collect();
        let i_grannen = [-1i64, 1].iter().any(|d| var.get(&granne(&nyckel, *d)).map(|g| g.iter().any(|n| grupp(n) == vitt || ord_i(&grupp(n)).contains(&vitt.split(' ').next().unwrap_or("").to_string()))).unwrap_or(false));
        let omtalad = sv_av.get(&vitt).map(|s| s.iter().any(|n| text_av.get(&nyckel).map(|t| t.split(|c: char| !c.is_alphanumeric()).any(|w| w == n || w.trim_end_matches('s') == n)).unwrap_or(false))).unwrap_or(false);
        let slag = if i_grannen { "versindelning" }
            else if vitt == "gud" && !vara_g.iter().any(|n| n == "gud") { "citat" }
            else if omtalad { "omtalad" }
            else if platser_en.contains(&vitt) || vara_ord.iter().any(|w| w.len() > 3 && vitt.len() > 3 && (w.starts_with(&vitt[..vitt.len().min(4)]))) && !vara_ord.contains(&vitt) && vitt.chars().count() <= 12 && (platser_en.contains(&vitt) || vara_ord.iter().any(|w| w.ends_with("ites") || w.ends_with("ians") || w.ends_with("ines") || w.ends_with("ite") || w.ends_with("s"))) { "ord_i_tal" }
            else if vara_ord.iter().any(|w| ocksa.get(&vitt).map(|o| o.contains(w)).unwrap_or(false) || (skelett(w) == skelett(&vitt) && !w.is_empty())) { "samma" }
            else { "granska" };
        *sortering.entry((t, slag)).or_default() += 1;
        if slag == "granska" { granska.push(format!("{nyckel}\t{vitt}\t{}", vara_g.join(", "))); }
        oenig.push(format!("{nyckel}\t{slag}\t{vitt}\t{}", vara_g.join(", ")));
    }
}
// ---- repliker utan talare: samma delning som spelet (gen/delning.rs), med rättelserna (lib/talare_rattelser.tsv) ----
let talare_txt = delning::las_talare(data, "lib").map_err(Error::msg)?;
let tal_per = delning::talare_per_vers(&talare_txt);
let (mut n_tal, mut n_tom) = (0usize, 0usize);
let mut tomma: Vec<String> = vec![];
{
    let (mut fort, mut bok_nu): (Option<String>, String) = (None, String::new());
    for l in &verser {
        let c: Vec<&str> = l.splitn(4, '\t').collect(); if c.len() < 4 { continue; }
        if c[0] != bok_nu { bok_nu = c[0].into(); fort = None; }
        let (k, v): (u32, u32) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
        let t = tal_per.get(&(c[0].to_string(), k, v)).cloned().unwrap_or_default();
        let nasta = tal_per.get(&(c[0].to_string(), k, v + 1)).map(|n| n.iter().any(|x| t.contains(x))).unwrap_or(false);
        let (delar, f2) = delning::dela(c[3], &t, fort.as_deref(), nasta); fort = f2;
        for d in &delar { if d.0 == "tal" { n_tal += 1; if d.1.trim().is_empty() { n_tom += 1; tomma.push(format!("{} {}:{}", c[0], k, v)); } } }
    }
}
// ---- seriens plan och bibeldatan: täckning och oenigheter ----
let antal = |q: &str| -> Result<i64> { let v: i64 = sql_one(&db, q, [])?; Ok(v) };
let plan_v = antal("SELECT count(*) FROM plan")?;
let pers_v = antal("SELECT count(DISTINCT nyckel) FROM vers_person")?;
let plats_v = antal("SELECT count(DISTINCT nyckel) FROM vers_plats")?;
let konf: Vec<(String, i64)> = sql_rows(&db, "SELECT typ, count(*) n FROM konflikt GROUP BY typ ORDER BY n DESC", [])?.iter().map(|r| (r["typ"].as_str().unwrap_or("").to_string(), r["n"].as_i64().unwrap_or(0))).collect();
let tot = nycklar.len() as f64;
let pct = |a: f64, b: f64| if b > 0.0 { format!("{:.0} %", 100.0 * a / b) } else { "–".into() };

let mut md = String::from("# Källorna mätta\n\nGENERATED by gen/kallor.rs. Ingen verstext. Bibeltexten är den enda sanningen; allt annat är vittnen.\n\n## Talarna mot ett vittne\n\nBara verser där vittnet har ett egennamn som talare. \"Samma\" = vår talardata har samma talare (Gud/HERREN räknas som en).\n\n| | vittnet har en talare | vi har en talare där | samma | andel samma |\n|---|---|---|---|---|\n");
for (t, e) in &tal { md.push_str(&format!("| {t} | {} | {} | {} | {} |\n", e[0], e[1], e[2], pct(e[2] as f64, e[1] as f64))); }
let mut topp: Vec<_> = oenig_namn.iter().collect(); topp.sort_by(|a, b| b.1.cmp(a.1));
md.push_str(&format!("\nVanligaste oenigheterna (vittnet → vår): {}\n\nAlla i GT: `ut/kallor/talare_oenighet.tsv` ({} verser).\n", topp.iter().take(15).map(|((v, o), n)| format!("{v} → {o} ({n})")).collect::<Vec<_>>().join(", "), oenig.len()));
md.push_str(&format!("\n## Täckning per vers ({} verser)\n\n| källa | verser | andel |\n|---|---|---|\n| seriens plan (plats, tid, figurer) | {plan_v} | {} |\n| bibeldatan: personer i versen | {pers_v} | {} |\n| bibeldatan: platser i versen | {plats_v} | {} |\n| talare (vår data) | {} | {} |\n", nycklar.len(), pct(plan_v as f64, tot), pct(pers_v as f64, tot), pct(plats_v as f64, tot), var.len(), pct(var.len() as f64, tot)));
md.push_str("\n## Oenigheter mellan planen och bibeldatan\n\n| slag | antal |\n|---|---|\n");
for (t, n) in &konf { md.push_str(&format!("| {t} | {n} |\n")); }
md.push_str(&format!("\n## Repliker utan talare\n\nI spelets delning (med `lib/talare_rattelser.tsv`): {n_tom} av {n_tal} repliker saknar talare. Lista: `ut/kallor/repliker_utan_talare.tsv`.\n"));
mkdir("ut/kallor")?;
write("ut/kallor/repliker_utan_talare.tsv", &(tomma.join("\n") + "\n"))?;
write("ut/kallor/KALLOR.md", &md)?;
write("ut/kallor/talare_oenighet.tsv", &(String::from("vers\tslag\tvittnet\tvår\n") + &oenig.join("\n") + "\n"))?;
write("ut/kallor/talare_granska.tsv", &(String::from("vers\tvittnet\tvår\n") + &granska.join("\n") + "\n"))?;
println!("sortering: {}", sortering.iter().map(|((t, s), n)| format!("{t} {s} {n}")).collect::<Vec<_>>().join(" · "));
let gt = tal.get("GT (TAHOT)").copied().unwrap_or_default();
let ntt = tal.get("NT (MACULA)").copied().unwrap_or_default();
println!("källorna: talare GT {} samma av {} ({}), NT {} av {} ({}); planen täcker {}; repliker utan talare {n_tom} av {n_tal}; → ut/kallor/KALLOR.md", gt[2], gt[1], pct(gt[2] as f64, gt[1] as f64), ntt[2], ntt[1], pct(ntt[2] as f64, ntt[1] as f64), pct(plan_v as f64, tot));
