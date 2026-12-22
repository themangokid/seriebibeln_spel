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

/// Den som inledningen säger talar ("Då sa Samuel:", "ropade HERRENS ängel till honom … och sa:"), om det är en av versens talare.
/// Aldrig den som talet riktas till ("frågade Jesus" efter "de" eller "och", "sa till Petrus").
pub fn inledd<'a>(m: &str, tal: &'a [String]) -> Option<&'a String> {
    const TAL: &[&str] = &["sa", "sade", "säger", "svarade", "ropade", "frågade", "talade", "bad", "befallde", "genmälde", "utropade"];
    const EJ: &[&str] = &["till", "åt", "för", "mot", "med", "om", "på", "hos", "av", "från", "efter", "att", "honom", "henne", "dem"];
    const LEDER: &[&str] = &["då", "och", "men", "sedan", "så", "därefter", "nu", "därför"];
    let l = m.to_lowercase(); let o: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    // talarens namn på plats j: hela namnet ("de skriftlärda" räcker med sista ordet) eller obestämd form ("ängel" för Ängeln)
    let ar = |j: usize| -> Option<&'a String> { let w = *o.get(j)?; if w.chars().count() < 3 { return None; } tal.iter().find(|t| { let n = t.to_lowercase();
        n.split(|c: char| !c.is_alphanumeric()).filter(|x| x.chars().count() > 2 && !matches!(*x, "och" | "den" | "män" | "kung" | "gud")).any(|x| x == w || (w.chars().count() > 4 && x.strip_prefix(w).map_or(false, |r| matches!(r, "n" | "en" | "et" | "na" | "a")))) || (n == "jesus" && w == "herren" && !tal.iter().any(|x| x == "Gud")) || (n == "gud" && matches!(w, "herren" | "gud") && !o.get(j + 1).map_or(false, |x| x.starts_with("ängel"))) }) };
    let verb: Vec<usize> = (0..o.len()).filter(|&i| TAL.contains(&o[i])).collect();
    for &v in verb.iter().rev() {
        // "Samuel sa", "Jesus svarade"
        if v > 0 { if let Some(t) = ar(v - 1) { if v < 2 || !EJ.contains(&o[v - 2]) && !(v > 2 && TAL.contains(&o[v - 2])) { return Some(t); } } }
        // "sa Samuel", "svarade översteprästerna", "ropade HERRENS ängel" – men inte "de frågade Jesus", "kom fram och frågade Jesus"
        let fore = if v > 0 { o[v - 1] } else { "" };
        if matches!(fore, "han" | "hon" | "de" | "som" | "jag") || (fore == "och" && matches!(o[v], "frågade" | "bad" | "befallde" | "svarade")) { continue; }
        for j in v + 1..(v + 3).min(o.len()) { if EJ.contains(&o[j]) || matches!(o[j], "han" | "hon" | "de") { break; } if let Some(t) = ar(j) { return Some(t); } }
    }
    // "Men Petrus tog honom avsides och sa:", "Då gick Petrus fram och sa:": namnet först i meningen eller direkt efter dess första verb
    let j0 = o.iter().take_while(|w| LEDER.contains(w)).count();
    if verb.is_empty() { return None; }
    if let Some(t) = ar(j0) { return Some(t); }
    if j0 > 0 && o.get(j0).map_or(false, |w| !matches!(*w, "han" | "hon" | "de" | "den" | "det" | "när" | "att" | "i" | "på") && !EJ.contains(w)) { if let Some(t) = ar(j0 + 1) { return Some(t); } }
    None
}
/// Talarna i textens ordning (2026-12-22, 1 Mos 22:11: talardatan följer den engelska textens ordning, 75 av 187 prövbara repliker satt
/// på fel person): den som inledningen nämner får repliken, de andra talarna i versen får resten i datans ordning.
fn i_textens_ordning(delar: &mut [(String, String, String)], tal: &[String], fortsatter: Option<&str>) {
    if tal.iter().all(|t| *t == tal[0]) { return; }
    let nr: Vec<usize> = (0..delar.len()).filter(|&i| delar[i].0 == "tal").collect();
    // en enda replik utan inledning (profeterna): datans talare gäller, utom när repliken själv säger det ("säger HERREN": Gud;
    // "Så säger HERREN": den som bär fram det) eller Gud redan talar sedan versen före
    if nr.len() == 1 && nr[0] == 0 {
        let l = delar[0].2.to_lowercase(); let gud = tal.iter().find(|t| *t == "Gud"); let annan = tal.iter().find(|t| *t != "Gud");
        let vem = if l.trim_start().starts_with("så säger h") { annan } else if l.contains("säger herren") || fortsatter == Some("Gud") { gud } else { None };
        if let Some(v) = vem { delar[0].1 = v.clone(); }
        return;
    }
    let sagt: Vec<Option<String>> = nr.iter().map(|&i| if i == 0 { fortsatter.filter(|f| tal.iter().any(|t| t == f)).map(String::from) } else { meningar(&delar[i - 1].2).last().and_then(|m| inledd(m, tal)).cloned() }).collect();
    if sagt.iter().all(|s| s.is_none()) { return; }
    let mut pool: Vec<String> = tal.to_vec();
    for s in sagt.iter().flatten() { if let Some(p) = pool.iter().position(|t| t == s) { pool.remove(p); } }
    let mut forra: Option<String> = None;
    for (n, &i) in nr.iter().enumerate() {
        let vem = match &sagt[n] { Some(s) => s.clone(), None => {
            let nasta = sagt.get(n + 1).cloned().flatten();
            let p = pool.iter().position(|t| Some(t) != forra.as_ref() && Some(t) != nasta.as_ref()).or(if pool.is_empty() { None } else { Some(0) });
            match p { Some(p) => pool.remove(p), None => tal.iter().find(|t| Some(*t) != forra.as_ref()).cloned().unwrap_or_else(|| delar[i].1.clone()) } } };
        delar[i].1 = vem.clone(); forra = Some(vem);
    }
}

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
        if mt.ends_with(':') { if let Some(vem) = kvar.pop() { i_tal = Some(vem); } else if let (true, Some(vem)) = (tal.len() > 1, inledd(mt, tal)) { i_tal = Some(vem.clone()); } }
    }
    i_textens_ordning(&mut delar, tal, fortsatter);
    // den som fortsätter i nästa vers är den som talade sist, inte den som stod sist i datan
    if i_tal.is_some() { if let Some(d) = delar.last().filter(|d| d.0 == "tal") { i_tal = Some(d.1.clone()); } }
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
