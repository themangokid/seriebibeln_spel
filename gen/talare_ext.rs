#!/usr/bin/env rx
//! gen: table: talare per vers ur öppna källor — SIL Glyssen CharacterVerse (MIT) + Clear Bible speaker-quotations (CC BY 4.0) + eng.vrs → bibel/data/talare_ext.tsv
// Källor (hämtas med dev/hamta.rs till ../kallor_ext):
//   Glyssen/GlyssenCharacters/Resources/CharacterVerse.txt, CharacterDetail.txt  © SIL LSDev & Faith Comes By Hearing, MIT
//   speaker-quotations/tsv/Clear-Aligned-Projections.tsv  "MACULA Quotation and Speaker Data, © 2023 Clear Bible, Inc", CC BY 4.0
//   libpalaso/SIL.Scripture/Resources/eng.vrs.txt (versifikation)
#[path = "../design/bibel/talare_en_sv.rs"]
mod tab;
let ext = "../kallor_ext";

// ---------- SRB: verser, versantal, egennamn per kapitel ----------
let mut srb_antal: HashMap<(String, u32), u32> = HashMap::new();
let mut namn_kap: HashMap<(String, u32), BTreeSet<String>> = HashMap::new();
let mut finns: HashSet<(String, u32, u32)> = HashSet::new();
for l in lines("../bibel/data/verser.tsv")? {
    let f: Vec<&str> = l.splitn(4, '\t').collect(); if f.len() < 4 { continue; }
    let (b, k, v): (String, u32, u32) = (f[0].into(), f[1].parse()?, f[2].parse()?);
    let e = srb_antal.entry((b.clone(), k)).or_default(); *e = (*e).max(v);
    finns.insert((b.clone(), k, v));
    for w in f[3].split(|c: char| !c.is_alphanumeric() && c != '-') { if w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && w.chars().skip(1).any(|c| c.is_lowercase()) { namn_kap.entry((b.clone(), k)).or_default().insert(w.to_string()); } }
}

// ---------- versifikation: engelsk → SRB där SRB följer den hebreiska ----------
let mut eng_antal: HashMap<(String, u32), u32> = HashMap::new();
let mut eng_till_org: HashMap<(String, u32, u32), (String, u32, u32)> = HashMap::new();
let ref_del = |s: &str| -> Option<(String, u32, u32, u32)> { let (b, r) = s.trim().split_once(' ')?; let (k, v) = r.split_once(':')?; let (v0, v1) = v.split_once('-').unwrap_or((v, v)); Some((b.to_string(), k.parse().ok()?, v0.parse().ok()?, v1.parse().ok()?)) };
for l in lines(&format!("{ext}/libpalaso/SIL.Scripture/Resources/eng.vrs.txt"))? {
    if l.starts_with('#') || l.trim().is_empty() { continue; }
    if let Some((a, o)) = l.split_once('=') {
        let (Some(a), Some(o)) = (ref_del(a), ref_del(o)) else { continue };
        if a.3 - a.2 == o.3 - o.2 { for i in 0..=(a.3 - a.2) { eng_till_org.insert((a.0.clone(), a.1, a.2 + i), (o.0.clone(), o.1, o.2 + i)); } }
        continue;
    }
    let mut it = l.split_whitespace(); let Some(b) = it.next() else { continue };
    for (i, c) in it.enumerate() { if let Some((_, n)) = c.split_once(':') { eng_antal.insert((b.to_string(), (i + 1) as u32), n.parse().unwrap_or(0)); } }
}
// ett kapitel räknas om bara där SRB inte har den engelska indelningen
let till_srb = |b: &str, k: u32, v: u32| -> (String, u32, u32) {
    let key = (b.to_string(), k);
    if srb_antal.get(&key) != eng_antal.get(&key) { if let Some(o) = eng_till_org.get(&(b.to_string(), k, v)) { return o.clone(); } }
    (b.to_string(), k, v)
};

// ---------- talardetaljer (kön, ålder) ----------
let mut detalj: HashMap<String, (String, String)> = HashMap::new();
for l in lines(&format!("{ext}/Glyssen/GlyssenCharacters/Resources/CharacterDetail.txt"))? {
    if l.starts_with('#') { continue; }
    let f: Vec<&str> = l.split('\t').collect(); if f.len() < 4 { continue; }
    detalj.insert(f[0].to_string(), (f[2].to_string(), f[3].to_string()));
}

// ---------- ordning inom versen: Clear Bible (konsensus) ----------
let mut clear_ordning: HashMap<(String, u32, u32), Vec<String>> = HashMap::new();
for l in lines(&format!("{ext}/speaker-quotations/tsv/Clear-Aligned-Projections.tsv"))?.iter().skip(1) {
    let f: Vec<&str> = l.split('\t').collect(); if f.len() < 4 { continue; }
    let Some((b, k, v, _)) = ref_del(f[1]) else { continue };
    let r = till_srb(&b, k, v);
    let l = clear_ordning.entry(r).or_default(); if !l.contains(&f[3].to_string()) { l.push(f[3].to_string()); }
}

// ---------- namn: engelska → SRB ----------
fn norm(s: &str) -> String {
    let mut t = s.to_lowercase().replace("ph", "f").replace("th", "t").replace("ch", "k").replace('c', "k").replace('z', "s").replace('w', "v").replace('y', "j").replace('q', "k").replace('x', "ks").replace("ee", "e").replace("ou", "u");
    if t.ends_with("ah") { t.truncate(t.len() - 1); }
    let mut ut = String::new(); let mut forra = ' ';
    for c in t.chars() { if c != forra && c.is_alphanumeric() { ut.push(c); } forra = c; }
    ut
}
fn lev(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() { let mut p = d[0]; d[0] = i; for j in 1..=b.len() { let t = d[j]; d[j] = (d[j] + 1).min(d[j - 1] + 1).min(p + if a[i - 1] == b[j - 1] { 0 } else { 1 }); p = t; } }
    d[b.len()]
}
let oversatt = |id: &str, b: &str, k: u32| -> (String, &'static str) {
    if id.starts_with("Needs Review") || id.trim().is_empty() { return (String::new(), "okänd"); }
    // "Moses/Aaron" – flera talar tillsammans
    let delar: Vec<&str> = id.split('/').collect();
    let mut ut: Vec<String> = Vec::new(); let mut metod = "tabell";
    for d in &delar {
        let bas = d.split(',').next().unwrap_or(d).trim();
        // huvudfrasen: det som står före första bestämningen ("servant girl at high priest's courtyard" → "servant girl",
        // "Jews who had believed Jesus" → "Jews"). Rollord matchas bara här – förr matchades de var som helst i hela id:t,
        // så tjänsteflickan blev "Översteprästen" och "Jews, the" blev "Jesus" (stavningslikhet).
        let huvud = {
            // parenteser tas bort, inte allt efter dem ("Canaanite (Syrophoenician) mother of …" → "Canaanite mother")
            let mut h = String::new(); let mut djup = 0;
            for c in bas.chars() { match c { '(' => djup += 1, ')' => djup -= 1, _ if djup == 0 => h.push(c), _ => {} } }
            let mut h = h.split_whitespace().collect::<Vec<_>>().join(" ");
            let hel = h.to_lowercase();
            for sep in [" at ", " of ", " in ", " from ", " on ", " with ", " who ", " to ", " for ", " about ", " concerning ", " before ", " near ", " crying ", " standing ", " coming ", " flying ", " praying ", " like ", " without ", " told "] { if let Some(i) = h.find(sep) { h.truncate(i); } }
            let l = h.to_lowercase();
            let l = ["a ", "the ", "another ", "some ", "other "].iter().fold(l, |l, p| l.strip_prefix(p).map(|s| s.to_string()).unwrap_or(l));
            (l.trim().to_string(), ["a ", "the ", "another ", "some ", "other "].iter().fold(hel.clone(), |l, p| l.strip_prefix(p).map(|s| s.to_string()).unwrap_or(l)))
        };
        let (huvud, hel) = huvud;
        // rollord som hela ord i huvudfrasen; det som slutar sist (huvudordet står sist på engelska), sedan det längsta
        let roll_i_huvud = || -> Option<&'static str> {
            // först nycklar som hela frasen börjar med ("teachers of religious law", "man of god", "daughter of zion"), längst först
            if let Some((_, sv)) = tab::ROLL_EN_SV.iter().filter(|(n, _)| n.contains(' ') && hel.starts_with(n) && hel[n.len()..].chars().next().map(|c| !c.is_alphanumeric()).unwrap_or(true)).max_by_key(|(n, _)| n.len()) { return Some(sv); }
            let ord: Vec<&str> = huvud.split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| !w.is_empty()).collect();
            let mut bast: Option<(usize, usize, &'static str)> = None;
            for (nyck, sv) in tab::ROLL_EN_SV.iter() {
                let n: Vec<&str> = nyck.split_whitespace().collect();
                if n.is_empty() || n.len() > ord.len() { continue; }
                for i in 0..=ord.len() - n.len() { if ord[i..i + n.len()] == n[..] { let slut = i + n.len(); if bast.map(|b| (slut, n.len()) > (b.0, b.1)).unwrap_or(true) { bast = Some((slut, n.len(), *sv)); } } }
            }
            bast.map(|b| b.2)
        };
        // "Job's wife", "Pharaoh's servants", "Jairus' wife": ägare + relation → "Jobs hustru", "Faraos tjänare"
        let agarform = bas.split_once("'s ").or_else(|| bas.split_once("' "));
        if let Some((agare, rel)) = agarform {
            const REL: &[(&str, &str)] = &[("wife", "hustru"), ("servants", "tjänare"), ("servant", "tjänare"), ("chief servant", "främste tjänare"), ("mother", "mor"), ("father", "far"), ("brothers", "bröder"), ("brother", "bror"), ("sons", "söner"), ("son", "son"), ("daughters", "döttrar"), ("daughter", "dotter"), ("men", "män"), ("messengers", "budbärare"), ("messenger", "budbärare"), ("officials", "ämbetsmän"), ("officers", "befälhavare"), ("army", "här"), ("friends", "vänner"), ("friend", "vän"), ("family", "familj"), ("disciples", "lärjungar"), ("enemies", "fiender"), ("supporters", "anhängare"), ("companion", "följeslagare"), ("advisers", "rådgivare"), ("concubine", "bihustru"), ("mother-in-law", "svärmor"), ("father-in-law", "svärfar"), ("traveling companions", "reskamrater"), ("wife", "hustru")];
            let rel_l = rel.to_lowercase();
            if let Some((_, sv_rel)) = REL.iter().find(|(e, _)| rel_l.starts_with(e)) {
                // ägaren är ett namn ("Job") eller en roll ("high priest" → Översteprästen)
                let agare_sv = tab::NAMN_EN_SV.iter().find(|(e, _)| *e == agare).map(|(_, s)| s.to_string())
                    .or_else(|| tab::ROLL_EN_SV.iter().find(|(e, _)| *e == agare.to_lowercase()).map(|(_, s)| s.to_string()))
                    .unwrap_or_else(|| agare.to_string());
                let gen = if agare_sv == "Jesus" { "Jesu".to_string() } else if agare_sv.ends_with('s')|| agare_sv.ends_with('x') || agare_sv.ends_with('z') { agare_sv.clone() } else { format!("{agare_sv}s") };
                ut.push(format!("{gen} {sv_rel}")); if metod == "tabell" { metod = "roll"; } continue;
            }
        }
        let utan_par = bas.split('(').next().unwrap_or(bas).trim();
        if let Some((_, sv)) = tab::NAMN_EN_SV.iter().find(|(en, _)| *en == d.trim()) { ut.push(sv.to_string()); continue; }
        let lc = id.to_lowercase();
        if let Some((_, sv)) = tab::NAMN_EN_SV.iter().find(|(en, _)| *en == bas || *en == utan_par) { ut.push(sv.to_string()); continue; }
        if let Some((_, sv)) = tab::NAMN_EN_SV.iter().find(|(en, _)| utan_par.split_whitespace().next() == Some(*en) && en.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)) { ut.push(sv.to_string()); continue; }
        // roller och grupper före stavningslikheten: "Jews" är inte "Jesus", "Greeks" är en grupp
        if let Some(sv) = roll_i_huvud() { ut.push(sv.to_string()); if metod == "tabell" { metod = "roll"; } continue; }
        // egennamn: jämför med namnen i kapitlet (och grannkapitlen)
        // första ordet ("Bildad the Shuhite" → Bildad, "Jairus (synagogue leader)" → Jairus)
        let utan_par = utan_par.split_whitespace().next().unwrap_or(utan_par).trim_end_matches("'s");
        if utan_par.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && !utan_par.ends_with("ites") {
            let mut bast: Option<(f32, String)> = None;
            let alla_kap: Vec<u32> = (1..=150).collect();
            for (runda, kapl) in [vec![k, k.saturating_sub(1), k + 1], alla_kap].into_iter().enumerate() { if bast.is_some() { break; } let _ = runda; for kk in kapl { if let Some(ns) = namn_kap.get(&(b.to_string(), kk)) { for n in ns { let (a, c) = (norm(utan_par), norm(n)); let s = 1.0 - lev(&a, &c) as f32 / a.len().max(c.len()).max(1) as f32; if s >= 0.6 && bast.as_ref().map(|x| s > x.0).unwrap_or(true) { bast = Some((s, n.clone())); } } } } }
            if let Some((_, n)) = bast { ut.push(n); metod = "likhet"; continue; }
        }
        let _ = &lc;
        // folkgrupper i plural ("Ammonites", "Greeks", "Danites"): en grupp
        if bas.ends_with('s') || bas.contains("ites") { ut.push("Männen".to_string()); if metod == "tabell" { metod = "roll"; } continue; }
        ut.push(format!("{utan_par} (eng)")); metod = "okänd";
    }
    ut.dedup();
    if ut.len() > 3 { return (format!("{} m.fl.", ut[0]), metod); }
    (ut.join(" och "), metod)
};

// ---------- Glyssen: talare per vers ----------
let mut rader: Vec<String> = Vec::new();
let mut per_vers: BTreeMap<(String, u32, u32), Vec<(String, String, String, String, String)>> = BTreeMap::new(); // (sv, typ, en, metod, kön)
let mut stat: BTreeMap<&str, usize> = BTreeMap::new();
let mut likheter: BTreeMap<String, String> = BTreeMap::new();
for l in lines(&format!("{ext}/Glyssen/GlyssenCharacters/Resources/CharacterVerse.txt"))? {
    if l.starts_with('#') || l.starts_with("Control") { continue; }
    let f: Vec<&str> = l.split('\t').collect(); if f.len() < 7 { continue; }
    let typ = f[6];
    if matches!(typ, "Indirect" | "Quotation" | "Interruption") || f[3].starts_with("narrator") { continue; }
    let (Ok(k), Ok(v)) = (f[1].parse::<u32>(), f[2].parse::<u32>()) else { continue };
    let r = till_srb(f[0], k, v);
    if !finns.contains(&r) { *stat.entry("vers finns inte i SRB").or_default() += 1; continue; }
    let (sv, metod) = oversatt(f[3], &r.0, r.1);
    if metod == "likhet" { likheter.insert(f[3].split(',').next().unwrap_or("").to_string(), sv.clone()); }
    *stat.entry(metod).or_default() += 1;
    let (kon, _alder) = detalj.get(f[3]).cloned().unwrap_or_default();
    per_vers.entry(r).or_default().push((sv, typ.to_string(), f[3].to_string(), metod.to_string(), kon));
}
// ordna inom versen efter Clear; alternativa talare sist
for ((b, k, v), lista) in per_vers.iter_mut() {
    let ordning = clear_ordning.get(&(b.clone(), *k, *v)).cloned().unwrap_or_default();
    lista.sort_by_key(|(_, typ, en, _, _)| (typ == "Alternate" || typ == "Potential" || typ == "Rare", ordning.iter().position(|x| x == en).unwrap_or(99)));
    for (i, (sv, typ, en, metod, kon)) in lista.iter().enumerate() { rader.push(format!("{b}\t{k}\t{v}\t{i}\t{sv}\t{typ}\t{en}\t{metod}\t{kon}")); }
}
write("../bibel/data/talare_ext.tsv", format!("bok\tkap\tvers\tordning\ttalare\ttyp\tengelska\tmetod\tkön\n{}\n", rader.join("\n")))?;
println!("{} talarrader i {} verser", rader.len(), per_vers.len());
println!("översättning: {stat:?}");
println!("exempel på namn matchade mot SRB-texten: {}", likheter.iter().take(25).map(|(a, b)| format!("{a}→{b}")).collect::<Vec<_>>().join(", "));
let okanda: BTreeSet<String> = per_vers.values().flatten().filter(|x| x.3 == "okänd").map(|x| x.2.clone()).collect();
println!("ej översatta ({}): {}", okanda.len(), okanda.iter().take(40).cloned().collect::<Vec<_>>().join(" | "));
check!(rader.len() > 15000, "för få rader");
checks_done();
