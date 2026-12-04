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
