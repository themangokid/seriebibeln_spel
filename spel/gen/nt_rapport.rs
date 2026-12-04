#!/usr/bin/env rx
//! gen: probe: hur väl Nya testamentet går att göra till takter – verser.tsv + talare_ext.tsv + src/regi.rs → ut/nt_rapport.md
// Räknar för varje bok: verser, repliker, ordalydelsen oförändrad, repliker som talardatan har men delningen
// missar (förlorade), och hur många verser regeltabellen ger handlingar. Listar de vanligaste verben i berättelsen
// som ingen regel täcker – det är arbetslistan för regeltabellen.
#[path = "delning.rs"] mod delning;
const NT: &[&str] = &["MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV"];
let verser = read("../../bibel/data/verser.tsv")?;
let talare = read("../../bibel/data/talare_ext.tsv")?;
let regi = read("src/regi.rs")?;
let monster: Vec<String> = regi.split("har(\"").skip(1).filter_map(|s| s.split('"').next()).map(|s| s.to_string()).filter(|s| s.len() > 2).collect();
// talare per vers
let mut tal: std::collections::HashMap<(String, u32, u32), Vec<String>> = Default::default();
for r in talare.lines() { let d: Vec<&str> = r.split('\t').collect(); if d.len() > 4 && !d[4].is_empty() { if let (Ok(k), Ok(v)) = (d[1].parse(), d[2].parse()) { tal.entry((d[0].to_string(), k, v)).or_default().push(d[4].to_string()); } } }
let mut rad = String::from("# Nya testamentet som takter – rapport\n\n| bok | verser | repliker | talare | förlorade | ändrad text | verser med handling |\n|---|---|---|---|---|---|---|\n");
let (mut tv, mut tr, mut tf, mut tä, mut th) = (0, 0, 0, 0, 0);
let mut verb: std::collections::HashMap<String, usize> = Default::default();
let mut forlorade_ex: Vec<String> = vec![];
let mut talarnamn: std::collections::BTreeMap<String, usize> = Default::default();
for bok in NT {
    let (mut nv, mut nr, mut nf, mut na, mut nh) = (0, 0, 0, 0, 0);
    let mut fort: Option<String> = None;
    let mut forra_kap = 0;
    for l in verser.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 4 || c[0] != *bok { continue; }
        let (k, v): (u32, u32) = (c[1].parse()?, c[2].parse()?);
        if k != forra_kap { forra_kap = k; }
        let t = tal.get(&(bok.to_string(), k, v)).cloned().unwrap_or_default();
        let nasta = tal.get(&(bok.to_string(), k, v + 1)).map(|n| n.iter().any(|x| t.contains(x))).unwrap_or(false);
        let (delar, f2) = delning::dela(c[3], &t, fort.as_deref(), nasta);
        fort = f2;
        nv += 1;
        let ihop: String = delar.iter().map(|d| d.2.as_str()).collect();
        if ihop != c[3] { na += 1; }
        let repl: Vec<&(String, String, String)> = delar.iter().filter(|d| d.0 == "tal").collect();
        nr += repl.len();
        for d in &repl { *talarnamn.entry(d.1.clone()).or_default() += 1; }
        let unika: std::collections::BTreeSet<&String> = t.iter().collect();
        let fick: std::collections::BTreeSet<&String> = repl.iter().map(|d| &d.1).collect();
        let saknas = unika.difference(&fick).count();
        if saknas > 0 { nf += saknas; if forlorade_ex.len() < 25 { forlorade_ex.push(format!("{bok} {k}:{v} ({}) {}", t.join(", "), c[3].chars().take(110).collect::<String>())); } }
        let ber: String = delar.iter().filter(|d| d.0 == "ber").map(|d| d.2.to_lowercase()).collect::<Vec<_>>().join(" ");
        if monster.iter().any(|m| ber.contains(m.as_str())) { nh += 1; }
        else if !ber.is_empty() {
            for w in ber.split(|ch: char| !ch.is_alphanumeric()) {
                if w.len() > 3 && (w.ends_with("ade") || w.ends_with("de") && !w.ends_with("nde") || w.ends_with("te")) && !["hade", "skulle", "ville", "kunde", "måste", "andre", "inte", "sade", "efte"].contains(&w) { *verb.entry(w.to_string()).or_default() += 1; }
            }
        }
    }
    rad.push_str(&format!("| {bok} | {nv} | {nr} | {} | {nf} | {na} | {nh} ({:.0} %) |\n", tal.keys().filter(|k| k.0 == *bok).count(), nh as f32 * 100.0 / nv.max(1) as f32));
    tv += nv; tr += nr; tf += nf; tä += na; th += nh;
}
rad.push_str(&format!("| **NT** | **{tv}** | **{tr}** | | **{tf}** | **{tä}** | **{th} ({:.0} %)** |\n\n", th as f32 * 100.0 / tv as f32));
let mut vl: Vec<(String, usize)> = verb.into_iter().collect();
vl.sort_by(|a, b| b.1.cmp(&a.1));
rad.push_str("## Vanligaste verben i berättelsen som ingen regel täcker (arbetslista)\n\n");
for (w, n) in vl.iter().take(80) { rad.push_str(&format!("{w} ({n}) · ")); }
rad.push_str("\n\n## Talare (antal repliker)\n\n");
let mut tl: Vec<(&String, &usize)> = talarnamn.iter().collect(); tl.sort_by(|a, b| b.1.cmp(a.1));
for (w, n) in tl.iter().take(60) { rad.push_str(&format!("{w} ({n}) · ")); }
rad.push_str("\n\n## Exempel på förlorade repliker (talardatan har en talare, delningen gav ingen replik)\n\n");
for e in &forlorade_ex { rad.push_str(&format!("- {e}\n")); }
std::fs::create_dir_all("ut")?;
write("ut/nt_rapport.md", &rad)?;
println!("NT: {tv} verser, {tr} repliker, förlorade {tf}, ändrad text {tä}, verser med handling {th} ({:.0} %), {} mönster i regeltabellen", th as f32 * 100.0 / tv as f32, monster.len());
check!(tä == 0, "ordalydelsen ändrades i {tä} verser");
// ---- facit: verser med känd rätt delning (regressionskontroll) ----
let facit: &[(&str, u32, u32, &[(&str, &str)])] = &[
    ("MRK", 4, 39, &[("ber", "Då stod han upp och befallde strängt vinden och sa till sjön:"), ("tal", "Tig! Var stilla!"), ("ber", "Då lade sig vinden och det blev alldeles stilla.")]),
    ("MRK", 5, 9, &[("ber", "Och han frågade honom:"), ("tal", "Vad är ditt namn?"), ("ber", "Och han svarade och sa:"), ("tal", "Mitt namn är Legion, för vi är många.")]),
    // "Och de är nu …": "de" är ett pronomen, inget dåtidsverb – repliken fortsätter (rättat 2026-12-04)
    ("GEN", 47, 1, &[("ber", "Josef kom och berättade detta för farao och sa:"), ("tal", "Min far och mina bröder har kommit från Kanaans land med sina får och sin nötboskap och allt vad de äger. Och de är nu i landet Gosen.")]),
    ("MRK", 4, 38, &[("ber", "Men han själv låg i aktern och sov på en dyna. Då väckte de honom och sa till honom:"), ("tal", "Mästare, bryr du dig inte om att vi går under?")]),
];
let mut facitfel = 0;
for (bok, k, v, vant) in facit {
    let text = verser.lines().map(|l| l.split('\t').collect::<Vec<_>>()).find(|c| c.len() > 3 && c[0] == *bok && c[1] == k.to_string() && c[2] == v.to_string()).map(|c| c[3].to_string()).unwrap_or_default();
    let t = tal.get(&(bok.to_string(), *k, *v)).cloned().unwrap_or_default();
    let fore = tal.get(&(bok.to_string(), *k, v - 1)).and_then(|f| f.last().cloned());
    let nasta = tal.get(&(bok.to_string(), *k, v + 1)).map(|n| n.iter().any(|x| t.contains(x))).unwrap_or(false);
    let (delar, _) = delning::dela(&text, &t, fore.as_deref(), nasta);
    let fick: Vec<(String, String)> = delar.iter().map(|d| (d.0.clone(), d.2.trim().to_string())).collect();
    let ok = fick.len() == vant.len() && fick.iter().zip(vant.iter()).all(|(a, b)| a.0 == b.0 && a.1 == b.1);
    if !ok { facitfel += 1; println!("FACIT FEL {bok} {k}:{v}: {fick:?}"); }
}
println!("facit: {} av {} rätt", facit.len() - facitfel, facit.len());
check!(facitfel == 0, "delningen bryter mot facit");
