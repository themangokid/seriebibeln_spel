#!/usr/bin/env rsk
---
# rsk: features=sql
---
//! Vittnena för ett avsnitt: `rsk tools/vittnen.rs BOK K:V-K:V` (t.ex. MRK 11:1-11) → ut/vittnen/BOK-K.md + en rad per vers
//! på skärmen. Steg 3–5 i arbetsbladet: diff mellan källorna per vers, krockarna sorterade efter sort, resorna ur texten
//! och var de är (med kvitto). Läser ut/vittnen/vittnen.sqlite (gen/vittnen.rs) och vår text; ändrar ingenting.
//! Kvitton: T = texten säger det, A = ärvt från en tidigare vers (texten har inte sagt att de lämnat platsen),
//! P = seriens plan, ? = vet inte (spelet visar en not).
use std::collections::{BTreeSet, HashMap};

let bok = arg(0).context("BOK saknas")?;
let spann = arg(1).unwrap_or("1:1-999:999".into());
let (fran, till) = spann.split_once('-').unwrap_or((&spann, &spann));
let kv = |s: &str| -> (u32, u32) { let (k, v) = s.split_once(':').unwrap_or((s, "0")); (k.parse().unwrap_or(1), v.parse().unwrap_or(0)) };
let till_s = till.to_string();
let (fran, mut till) = (kv(fran), kv(till));
// "11:1-11" = vers 1–11 i kapitel 11
if !till_s.contains(':') { till = (fran.0, till_s.parse().unwrap_or(999)); }
if !spann.contains('-') { till = (fran.0, if fran.1 == 0 { 999 } else { fran.1 }); }

// vår text: hela kapitlen från det första (resorna räknas från kapitlets början, så platsen vid avsnittets start är känd)
let mut verser: Vec<(u32, u32, String)> = vec![];
for l in read("../../bibel/data/verser.tsv")?.lines() {
    let c: Vec<&str> = l.splitn(4, '\t').collect();
    if c.len() == 4 && c[0] == bok { let (k, v) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0)); if k >= fran.0 && (k, v) <= till { verser.push((k, v, c[3].to_string())); } }
}
check!(!verser.is_empty(), "inga verser för {bok} {spann}");

let db = sqlite("ut/vittnen/vittnen.sqlite")?;
let bd = sqlite("lib/bibeldata.sqlite")?;
fn st(v: &Value) -> String { v.as_str().map(String::from).unwrap_or_default() }
// svenska platsnamn (alla former vi har) → engelskt namn, för att känna igen platser i texten
let mut platsnamn: HashMap<String, String> = HashMap::new();
for r in sql_rows(&bd, "SELECT namn_sv, namn_en FROM plats WHERE coalesce(namn_sv,'')<>''", [])? { platsnamn.insert(st(&r["namn_sv"]), st(&r["namn_en"])); }
// rörelser: verb, och vad som följer (till/in i = mål; från/ut ur = ursprung; närmade sig = nära, inte framme)
let rorelse = re(r"(?i)\b(kom närmare|gick|går|kom|kommer|drog|for|begav sig|vandrade|red|seglade|steg|närmade sig|vände tillbaka|återvände|flydde|reste)\b([^.;:!?]*)");
let mal_re = re(r"(?i)\b(till|in i|in till|in genom|upp till|ner till|ut till|mot)\s+((?:[A-ZÅÄÖ][\wåäöé-]+)(?:\s+och\s+[A-ZÅÄÖ][\wåäöé-]+)*)");
let fran_re = re(r"(?i)\b(från|ut ur|ut från)\s+([A-ZÅÄÖ][\wåäöé-]+)");
let nara_re = re(r"(?i)(?:närmade sig|kom närmare|nalkades)\s+([A-ZÅÄÖ][\wåäöé-]+)");
// platssorter ur spelets platstabell (design/platser.rs): "templet", "synagogan", "öknen" … är också mål
let platser_rs = read("design/platser.rs")?;
let mut sort_av: HashMap<String, String> = HashMap::new();
for c in re(r#"p!\("([^"]+)", \[([^\]]*)\]"#).captures_iter(&platser_rs) { for o in re(r#""([^"]+)""#).captures_iter(&c[2]) { if !o[1].contains(' ') { sort_av.insert(o[1].to_string(), c[1].to_string()); } } }
let sort_re = re(r"\b(till|in i|in till|upp till|ner till|ut till|ut i)\s+([a-zåäö]+)");
let vid_re = re(r"(?i)\bvid\s+([A-ZÅÄÖ][\wåäöé-]+)");

struct Rad { kv: String, text: String, resor: Vec<String>, plats: String, kvitto: char, varfor: String, diff: Vec<(String, String)>, krockar: Vec<(String, String)> }
let mut rader: Vec<Rad> = vec![];
let mut har: Option<(String, String)> = None; // (plats, varifrån det vet vi)
let kalla_ordning = ["Theographic", "BibleData", "OpenBible", "MACULA", "TAHOT", "Planen"];
for (k, v, text) in &verser {
    let key = format!("{bok} {k}:{v}");
    // ── resorna (T) ──
    let mut resor = vec![]; let mut ny: Option<(String, String)> = None; let mut steg: Vec<String> = vec![]; let mut vid_ord: Vec<String> = vec![];
    for c in rorelse.captures_iter(text) {
        let (verb, resten) = (c[1].to_lowercase(), c[2].to_string());
        let hel = format!("{} {}", &c[1], resten);
        for f in fran_re.captures_iter(&hel) { if platsnamn.contains_key(&f[2]) { resor.push(format!("{verb} från {}", &f[2])); } }
        if let Some(n) = nara_re.captures(&hel) { if platsnamn.contains_key(&n[1]) {
            let vid = vid_re.captures(&hel).map(|x| x[1].to_string()).filter(|x| platsnamn.contains_key(x));
            resor.push(format!("närmade sig {}{}", &n[1], vid.as_ref().map(|x| format!(" (vid {x})")).unwrap_or_default()));
            if let Some(x) = vid { vid_ord.push(x); }
            ny = Some((format!("på väg mot {}", &n[1]), format!("\"närmare {}\"", &n[1])));
        } }
        for m in mal_re.captures_iter(&hel) {
            let mal: Vec<&str> = m[2].split(" och ").filter(|x| platsnamn.contains_key(*x)).collect();
            if mal.is_empty() { continue; }
            resor.push(format!("{verb} {} {}", &m[1], mal.join(" och ")));
            steg.push(mal.join(" och "));
        }
        for m in sort_re.captures_iter(&hel) { if let Some(s) = sort_av.get(&m[2].to_lowercase()) { resor.push(format!("{verb} {} {} ({s})", &m[1], &m[2])); steg.push(format!("{} [{s}]", &m[2])); } }
        for m in vid_re.captures_iter(&hel) { if platsnamn.contains_key(&m[1]) { vid_ord.push(m[1].to_string()); } }
    }
    if !steg.is_empty() { let p = steg.iter().unique().join(" → "); let fore = ny.as_ref().map(|x| format!(" ({})", x.0)).unwrap_or_default(); ny = Some((format!("{p}{fore}"), format!("\"{}\"", resor.join("; ")))); }
    let (plats, kvitto, varfor) = if let Some((p, varfor)) = ny.clone() { har = ny.clone().map(|x| (x.0, format!("{key} {}", x.1))); (p, 'T', varfor) }
        else if let Some((p, sedan)) = &har { (p.clone(), 'A', format!("ärvt: {sedan}")) }
        else { let plan: Vec<String> = sql_rows(&db, "SELECT namn FROM vittne WHERE nyckel=?1 AND kalla='Planen' AND slag='ort'", [key.as_str()])?.iter().map(|r| st(&r["namn"])).collect();
               if plan.is_empty() { ("?".into(), '?', "texten säger inget och planen har ingen ort".into()) } else { (plan.join(", "), 'P', "seriens plan (texten har inte sagt något än)".into()) } };
    // ── diff: varje namn och vilka källor som har det ──
    let mut per: HashMap<(String, String), BTreeSet<String>> = HashMap::new(); // (slag, jmf) → källor
    let mut visning: HashMap<(String, String), String> = HashMap::new();
    for r in sql_rows(&db, "SELECT kalla, slag, namn, jmf FROM vittne WHERE nyckel=?1", [key.as_str()])? {
        let slag = match st(&r["slag"]).as_str() { "figur" | "person" => "person", "ort" | "plats" => "plats", s => s }.to_string();
        let mut jmf = st(&r["jmf"]); if let Some(f) = jmf.split_whitespace().next() { if slag != "plats" { jmf = f.to_string(); } }
        per.entry((slag.clone(), jmf.clone())).or_default().insert(st(&r["kalla"]));
        visning.entry((slag, jmf)).or_insert(st(&r["namn"]));
    }
    let mut diff = vec![]; let mut krockar = vec![];
    for ((slag, jmf), kallor) in per.iter().sorted_by_key(|x| x.0.clone()) {
        let namn = visning[&(slag.clone(), jmf.clone())].clone();
        let i_text = text.to_lowercase().contains(&namn.to_lowercase()) || text.contains(&namn);
        diff.push((format!("{slag}: {namn}"), kalla_ordning.iter().map(|k| if kallor.contains(*k) { "✓" } else { "·" }).join(" ")));
        let data = kallor.iter().any(|k| k != "Planen");
        let sort = match (slag.as_str(), data, kallor.contains("Planen")) {
            ("talare", true, false) => Some(("talare: bara data", "planen saknar talaren som datan har – ÄKTA KROCK om planen har en annan talare")),
            ("talare", false, true) => Some(("talare: bara planen", "ingen data för talaren (MACULA/TAHOT täcker inte allt) – granska")),
            ("person", true, false) => Some(("nämnd, inte i bild", "olika sorts data: att någon nämns betyder inte att den är på platsen – ingen krock")),
            ("person", false, true) => Some(("i bild, inte nämnd", "planens tolkning (grupper som lärjungarna, folket) – ingen krock")),
            ("plats", true, false) => Some(("plats nämnd, inte planens ort", "olika sorts data: en nämnd plats är inte alltid där de är – ingen krock")),
            ("plats", false, true) if !i_text && !platsnamn.contains_key(&namn) => Some(("planens ort utan stöd", "planens ort står inte i versen och är inget känt platsnamn – granska")),
            _ => None,
        };
        if let Some((s, b)) = sort { krockar.push((s.to_string(), format!("{namn} – {b}"))); }
        // datakällorna sinsemellan: den ena har, den andra inte (täckning, inte krock)
        if slag == "person" && kallor.contains("Theographic") != kallor.contains("BibleData") && data { krockar.push(("täckning".into(), format!("{namn}: bara {}", if kallor.contains("Theographic") { "Theographic" } else { "BibleData" }))); }
    }
    // Theographic och BibleData pekar ut olika personer i samma vers (11:3 "Herren": Jesus eller YHVH?) – kan vara en äkta tolkningsskillnad
    let bara = |a: &str, b: &str| per.iter().filter(|((s, _), k)| s == "person" && k.contains(a) && !k.contains(b)).map(|((_, j), _)| visning[&("person".to_string(), j.clone())].clone()).collect::<Vec<_>>();
    let (th_bara, bd_bara) = (bara("Theographic", "BibleData"), bara("BibleData", "Theographic"));
    if !th_bara.is_empty() && !bd_bara.is_empty() { krockar.push(("ÄKTA KROCK: olika identifiering".into(), format!("Theographic: {} · BibleData: {}", th_bara.join(", "), bd_bara.join(", ")))); }
    // planens ort mot det texten säger (T): det enda som räknas som äkta krock om platsen
    let plan_ort: Vec<String> = sql_rows(&db, "SELECT namn FROM vittne WHERE nyckel=?1 AND kalla='Planen' AND slag='ort'", [key.as_str()])?.iter().map(|r| st(&r["namn"])).collect();
    if kvitto == 'T' && !plan_ort.is_empty() && !plan_ort.iter().any(|o| plats.contains(o.as_str()) || vid_ord.contains(o) || text.contains(o.as_str())) && !plats.starts_with("på väg") {
        krockar.push(("ÄKTA KROCK: ort".into(), format!("texten {varfor}, planen: {}", plan_ort.join(", "))));
    }
    // en figur i planen som är en plats (Olivberget som person)
    for f in sql_rows(&db, "SELECT namn FROM vittne WHERE nyckel=?1 AND kalla='Planen' AND slag='figur'", [key.as_str()])? { let n = st(&f["namn"]); if platsnamn.contains_key(&n) { krockar.push(("FEL I PLANEN: plats som figur".into(), n)); } }
    if (*k, *v) >= fran { rader.push(Rad { kv: format!("{k}:{v}"), text: text.clone(), resor, plats, kvitto, varfor, diff, krockar }); }
}

// ── rapporten ──
let mut md = format!("# Vittnena: {bok} {spann} (tools/vittnen.rs)\n\nTexten är den enda sanningen. Kolumnerna i diffen: {}.\nKvitto för platsen: **T** texten säger det, **A** ärvt (texten har inte sagt att de lämnat platsen), **P** seriens plan, **?** vet inte – spelet visar en not.\n\n", kalla_ordning.join(" · "));
md += "## Var de är, vers för vers\n\n| Vers | Plats | Kvitto | Varför | Resor i texten |\n|---|---|---|---|---|\n";
for r in &rader { md += &format!("| {} | {} | **{}** | {} | {} |\n", r.kv, r.plats, r.kvitto, r.varfor.replace('|', "¦"), r.resor.join("; ")); }
md += "\n## Krockar, sorterade\n\n| Sort | Antal | Exempel |\n|---|---|---|\n";
let alla: Vec<(String, String, String)> = rader.iter().flat_map(|r| r.krockar.iter().map(move |k| (k.0.clone(), r.kv.clone(), k.1.clone()))).collect();
for (sort, grupp) in &alla.iter().sorted_by_key(|x| x.0.clone()).chunk_by(|x| x.0.clone()) {
    let g: Vec<_> = grupp.collect();
    md += &format!("| {sort} | {} | {} |\n", g.len(), g.iter().take(3).map(|x| format!("{}: {}", x.1, x.2)).join("<br>"));
}
md += "\n## Diff per vers\n\n";
for r in &rader {
    md += &format!("### {} {}\n\n> {}\n\n| Namn | {} |\n|---|{}\n", bok, r.kv, r.text, kalla_ordning.join(" | "), "---|".repeat(kalla_ordning.len()));
    for (n, m) in &r.diff { md += &format!("| {n} | {} |\n", m.replace(' ', " | ")); }
    md += "\n";
}
let ut = format!("ut/vittnen/{bok}-{}.md", fran.0);
write(&ut, &md)?;
for r in &rader { println!("{:>6}  {:<28} {}  {}", r.kv, r.plats, r.kvitto, r.krockar.iter().filter(|k| k.0.starts_with("ÄKTA") || k.0.starts_with("FEL")).map(|k| format!("[{}: {}]", k.0, k.1)).join(" ")); }
let sorter = alla.iter().map(|x| x.0.as_str()).counts();
println!("{} verser · krockar: {} → {ut}", rader.len(), sorter.iter().sorted().map(|(k, n)| format!("{k} {n}")).join(", "));
