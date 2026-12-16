//! Delar en vers i berättelse och repliker, ordagrant (delarna tillsammans är exakt versens text).
//! Bibeltexten saknar citattecken, så gränserna sätts av:
//! - en inledning som slutar med kolon ("…och sa:") – sedan replik av nästa talare för versen (talare_ext.tsv);
//! - en vers som har en talare men ingen inledning (repliken fortsätter från förra versen, t.ex. Bergspredikan)
//!   börjar som replik;
//! - repliken slutar vid nästa inledning eller vid en berättande mening (Då/Och/Men/Sedan + verb i dåtid,
//!   utan jag/du/vi/ni …).
pub const PRON: &[&str] = &["jag", "du", "vi", "ni", "mig", "dig", "oss", "er", "min", "din", "vår", "mitt", "ditt", "mina", "dina", "era", "våra", "ert", "vårt"];

pub fn berattande(m: &str) -> bool {
    let ord: Vec<String> = m.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()).collect();
    if ord.len() < 3 || !["då", "och", "men", "sedan"].contains(&ord[0].as_str()) { return false; }
    // "Och de förde honom …": efter ett subjektspronomen står verbet på tredje plats ("de" är inget dåtidsverb)
    let v = if ["han", "hon", "de", "den", "det", "man"].contains(&ord[1].as_str()) { &ord[2] } else { &ord[1] };
    let datid = v.ends_with("de") || v.ends_with("te") || ["blev", "kom", "gick", "lade", "stod", "sa", "for", "var", "såg", "tog", "drog", "steg", "sprang", "föll"].contains(&v.as_str());
    datid && !ord.iter().any(|w| PRON.contains(&w.as_str()))
}

/// meningar med sitt avslutande tecken och mellanrum kvar
pub fn meningar(t: &str) -> Vec<String> {
    let mut ut = Vec::new(); let mut cur = String::new();
    let tecken: Vec<char> = t.chars().collect();
    for (i, c) in tecken.iter().enumerate() {
        cur.push(*c);
        if matches!(c, '.' | '!' | '?' | ':') && tecken.get(i + 1).map(|n| *n == ' ').unwrap_or(true) { ut.push(std::mem::take(&mut cur)); }
    }
    if !cur.is_empty() { ut.push(cur); }
    ut
}

/// En mening som slutar med kolon men talar direkt till någon ("Hycklare, Jesaja profeterade rätt om er när han sa:")
/// är en del av repliken, inte en berättande inledning.
pub fn tilltal(m: &str) -> bool { m.split(|c: char| !c.is_alphanumeric()).any(|w| PRON.contains(&w.to_lowercase().as_str())) }

/// (delar, talare som fortsätter in i nästa vers). `tal` = versens talare i ordning.
/// `nasta_samma`: nästa vers har samma talare – då är en lång replik (t.ex. en liknelse i dåtid) inte slut i den här versen.
pub fn dela(text: &str, tal: &[String], fortsatter: Option<&str>, nasta_samma: bool) -> (Vec<(String, String, String)>, Option<String>) {
    let mut kvar: Vec<String> = tal.iter().rev().cloned().collect();
    let ms = meningar(text);
    let har_inledning = ms.iter().any(|m| m.trim().ends_with(':'));
    let mut delar: Vec<(String, String, String)> = Vec::new();
    let mut i_tal: Option<String> = None;
    // en lång replik som fortsätter: samma talare som i förra versen, i den här versen och i nästa
    let fortsatt_tal = nasta_samma && fortsatter.map(|f| tal.first().map(|t| t == f).unwrap_or(false)).unwrap_or(false);
    // repliken fortsätter från förra versen, eller versen är en ren replik (talare men ingen inledning)
    if let Some(forsta) = ms.first() {
        let ft = forsta.trim();
        let inledning = ft.ends_with(':') && !tilltal(ft);
        if !kvar.is_empty() && (fortsatt_tal || !berattande(ft)) && !inledning && (fortsatter.is_some() || !har_inledning || ft.ends_with(':')) {
            i_tal = kvar.pop();
        }
    }
    for m in ms {
        let mt = m.trim();
        if let Some(vem) = &i_tal {
            if (fortsatt_tal || !berattande(mt)) && !(mt.ends_with(':') && !kvar.is_empty() && !tilltal(mt)) {
                if let Some(d) = delar.last_mut().filter(|d| d.0 == "tal" && &d.1 == vem) { d.2.push_str(&m); } else { delar.push(("tal".into(), vem.clone(), m.clone())); }
                continue;
            }
        }
        i_tal = None;
        if let Some(d) = delar.last_mut().filter(|d| d.0 == "ber") { d.2.push_str(&m); } else { delar.push(("ber".into(), String::new(), m.clone())); }
        if mt.ends_with(':') { if let Some(vem) = kvar.pop() { i_tal = Some(vem); } }
    }
    (delar, i_tal)
}

/// Rättelser till talardatan (2026-12-16, grundsanningen): `lib/talare_rattelser.tsv` (gen/talare_ratt.rs) –
/// `bok kap vers ordning talare kvitto`. Raden med samma bok, kapitel, vers och ordning får rättelsens talare; källfilen
/// rörs aldrig. Allt som läser talarna går genom den här (spelet, manus, proven).
pub fn med_rattelser(tsv: &str, ratt: &str) -> String {
    let mut r: std::collections::HashMap<(String, String, String, String), String> = std::collections::HashMap::new();
    for l in ratt.lines().filter(|l| !l.starts_with('#') && !l.starts_with("bok\t")) { let c: Vec<&str> = l.split('\t').collect(); if c.len() >= 5 { r.insert((c[0].into(), c[1].into(), c[2].into(), c[3].into()), c[4].into()); } }
    if r.is_empty() { return tsv.to_string(); }
    tsv.lines().map(|l| { let mut c: Vec<String> = l.split('\t').map(String::from).collect(); if c.len() > 4 { if let Some(t) = r.get(&(c[0].clone(), c[1].clone(), c[2].clone(), c[3].clone())) { c[4] = t.clone(); } } c.join("\t") }).collect::<Vec<_>>().join("\n") + "\n"
}
/// talardatan med rättelserna: `data` = ../bibel/data, `lib` = spel/lib
pub fn las_talare(data: &str, lib: &str) -> Result<String, String> {
    let t = std::fs::read_to_string(format!("{data}/talare_ext.tsv")).map_err(|e| format!("talare_ext.tsv: {e}"))?;
    Ok(med_rattelser(&t, &std::fs::read_to_string(format!("{lib}/talare_rattelser.tsv")).unwrap_or_default()))
}
/// Talarna per vers ur talare_ext.tsv, i ordning. Glyssens osäkra tolkningar ("Rare", "Potential": t.ex. att
/// herdarnas berättelse i Mark 5:14 skulle vara en replik) räknas inte – annars blir berättelse en replik.
/// Samma läsare används av alla generatorer och prober, så regeln finns på ett ställe.
pub fn talare_per_vers(tsv: &str) -> std::collections::HashMap<(String, u32, u32), Vec<String>> {
    let mut m: std::collections::HashMap<(String, u32, u32), Vec<String>> = std::collections::HashMap::new();
    for r in tsv.lines().skip(1) {
        let d: Vec<&str> = r.split('\t').collect();
        if d.len() < 6 || d[4].is_empty() || matches!(d[5], "Rare" | "Potential") { continue; }
        if let (Ok(k), Ok(v)) = (d[1].parse(), d[2].parse()) { m.entry((d[0].to_string(), k, v)).or_default().push(d[4].to_string()); }
    }
    // "Potential" räknas när samma talare redan talar i versen före (ett tal som fortsätter, t.ex. Joh 3:16–21,
    // som KJV:s rödtextutgåvor ger åt Jesus); ensam är den bara en möjlig tolkning och räknas inte.
    let mut pot: Vec<(String, u32, u32, String)> = vec![];
    for r in tsv.lines().skip(1) { let d: Vec<&str> = r.split('\t').collect(); if d.len() >= 6 && d[5] == "Potential" && !d[4].is_empty() { if let (Ok(k), Ok(v)) = (d[1].parse(), d[2].parse()) { pot.push((d[0].to_string(), k, v, d[4].to_string())); } } }
    pot.sort_by_key(|p| (p.0.clone(), p.1, p.2));
    for (b, k, v, vem) in pot { if m.get(&(b.clone(), k, v.wrapping_sub(1))).map(|f| f.contains(&vem)).unwrap_or(false) { let e = m.entry((b, k, v)).or_default(); if !e.contains(&vem) { e.push(vem); } } }
    m
}
