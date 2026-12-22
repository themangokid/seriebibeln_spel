//! Manus som data: en boks rader (vers → delar: berättelse/replik, talare, ordagrann text) i ett enkelt textformat,
//! så att spelet i webbläsaren kan ladda vilken bok som helst utan att den kompileras in.
//! Format: en rad "K:V" per vers, sedan en rad per del: TAB slag TAB talare TAB text (radbrytning i texten som \n).
//! Texten passerar oförändrad (fram och tillbaka ger exakt samma sträng; testet nedan).

pub type Rad = (u32, u32, Vec<(String, String, String)>);

/// Seriens plan för en vers (bibel/manus/bocker/NN-BOK.txt, gjord av gen/scenplan.rs för hela Bibeln):
/// platsens sort ("ang", "rymd", "stad" …), tiden ("dag", "natt" …) och de som är med i rutorna (namn ur "från vänster").
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Plan { pub plats: String, pub tid: String, pub figurer: Vec<String>,
    /// namnskyltar i versen för roller som byter namn (design/namnbyten.rs): (roll, namnet texten använder om just den
    /// personen) – räknas nativt med persontabellen (las::plan) och följer med i manus till webbläsaren
    pub skyltar: Vec<(String, String)>,
    /// föremålen berättaren nämner i versen och hur många (src/gen/textsaker.rs, ur föremålsregistret): (sort, antal)
    pub saker: Vec<(String, u32)>,
    /// namnen texten använder i versen och vilken roll de är (2026-12-16: "Johannes" i Mark 1:4 blev en egen figur bredvid
    /// Johannes döparen – regissören läste namnet ur texten förbi persontabellen): (namnet i rollistan, personens rollnamn).
    /// Räknas nativt med persontabellen (las::plan); regissören byter varje roll den hittar i texten genom listan.
    pub namn: Vec<(String, String)>,
    /// orten ("Jerusalem", "Babel"): seriens "ort:", rättad med bibeldatans säkra ort (beslut C 2026-12-16, lib/bibeldata_rattelser.tsv);
    /// "?" före namnet = planens ort som bibeldatan inte hittar i kapitlet och inte kan ersätta (osäker). Tom = ingen ort.
    pub ort: String,
    /// varför orten ändrades vid läsningen (Versregistrets kvitto; skrivs inte i manus): "" = planen eller en rättelse
    pub ort_regel: &'static str }

pub fn skriv_med_plan(rader: &[Rad], plan: &std::collections::HashMap<(u32, u32), Plan>) -> String {
    let mut s = String::new();
    for r in rader {
        let en = skriv(std::slice::from_ref(r));
        let (huvud, resten) = en.split_once('\n').unwrap_or((&en, ""));
        s.push_str(huvud); s.push('\n');
        if let Some(p) = plan.get(&(r.0, r.1)) {
            let sa = if p.saker.is_empty() { String::new() } else { format!("\t{}", p.saker.iter().map(|(s, n)| format!("{s}*{n}")).collect::<Vec<_>>().join(",")) };
            // fälten 4–6 (skyltar, föremål, namn) skrivs bara när något av dem eller ett senare finns
            let or = if p.ort.is_empty() { String::new() } else { format!("\t{}", p.ort) };
            let na = if p.namn.is_empty() && or.is_empty() { String::new() } else { format!("\t{}", p.namn.iter().map(|(t, r)| format!("{t}>{r}")).collect::<Vec<_>>().join(",")) } + &or;
            let sa = if sa.is_empty() && !na.is_empty() { "\t".to_string() } else { sa } + &na;
            let sk = if p.skyltar.is_empty() && sa.is_empty() { String::new() } else { format!("\t{}", p.skyltar.iter().map(|(r, n)| format!("{r}={n}")).collect::<Vec<_>>().join(",")) } + &sa;
            s.push_str(&format!("@{}\t{}\t{}{sk}\n", p.plats, p.tid, p.figurer.join(",")));
        }
        s.push_str(resten);
    }
    s
}
pub fn las_plan(text: &str) -> std::collections::HashMap<(u32, u32), Plan> {
    let mut ut = std::collections::HashMap::new();
    let mut nu = (0, 0);
    for l in text.lines() {
        if let Some(p) = l.strip_prefix('@') {
            let c: Vec<&str> = p.split('\t').collect();
            ut.insert(nu, Plan { plats: c.first().unwrap_or(&"").to_string(), tid: c.get(1).unwrap_or(&"").to_string(), figurer: c.get(2).map(|f| f.split(',').filter(|x| !x.is_empty()).map(String::from).collect()).unwrap_or_default(), skyltar: c.get(3).map(|f| f.split(',').filter_map(|x| x.split_once('=')).map(|(r, n)| (r.to_string(), n.to_string())).collect()).unwrap_or_default(), saker: c.get(4).map(|f| f.split(',').filter_map(|x| x.split_once('*')).map(|(s, n)| (s.to_string(), n.parse().unwrap_or(1))).collect()).unwrap_or_default(), namn: c.get(5).map(|f| f.split(',').filter_map(|x| x.split_once('>')).map(|(t, r)| (t.to_string(), r.to_string())).collect()).unwrap_or_default(), ort: c.get(6).unwrap_or(&"").to_string(), ort_regel: "" });
        } else if !l.starts_with('\t') {
            if let Some((k, v)) = l.split_once(':') { if let (Ok(k), Ok(v)) = (k.trim().parse(), v.trim().parse()) { nu = (k, v); } }
        }
    }
    ut
}

/// Läser seriens manus för en bok: varje "ruta:" gäller verserna vars [N] står i rutans text; utan [N] fortsätter
/// rutan föregående vers. "nytt kapitel" byter kapitel. Figurer: "3 Folket" → "Folket", "Adam (går)" → "Adam".
pub fn las_serie(text: &str) -> std::collections::HashMap<(u32, u32), Plan> {
    let mut ut: std::collections::HashMap<(u32, u32), Plan> = std::collections::HashMap::new();
    let (mut kap, mut vers) = (0u32, 0u32);
    let (mut plats, mut tid, mut fig) = (String::new(), String::new(), Vec::<String>::new());
    let mut ort_nu = String::new();
    let lagg = |k: u32, v: u32, plats: &str, tid: &str, ort: &str, fig: &[String], ut: &mut std::collections::HashMap<(u32, u32), Plan>| {
        let e = ut.entry((k, v)).or_insert_with(|| Plan { plats: plats.into(), tid: tid.into(), figurer: vec![], skyltar: vec![], saker: vec![], namn: vec![], ort: ort.into(), ort_regel: "" });
        for f in fig { if !e.figurer.contains(f) { e.figurer.push(f.clone()); } }
    };
    for l in text.lines() {
        if l == "nytt kapitel" { kap += 1; vers = 0; continue; }
        if let Some(r) = l.strip_prefix("ruta: ") { let mut c = r.split(',').map(str::trim); plats = c.next().unwrap_or("").into(); tid = c.next().unwrap_or("").into(); fig.clear(); continue; }
        if let Some(o) = l.strip_prefix("ort: ") { ort_nu = o.trim().to_string(); continue; }
        if let Some(f) = l.strip_prefix("från vänster: ") {
            // komman inom parentes hör till stämningen ("Paulus (går, arg)"), inte till listan
            let mut delar = vec![]; let (mut djup, mut nu) = (0, String::new());
            for c in f.chars() { match c { '(' => { djup += 1; nu.push(c) } ')' => { djup -= 1; nu.push(c) } ',' if djup == 0 => delar.push(std::mem::take(&mut nu)), _ => nu.push(c) } }
            delar.push(nu);
            fig = delar.iter().map(|x| { let x = x.trim(); let x = x.split(" (").next().unwrap_or(x); x.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ').to_string() }).filter(|x| !x.is_empty()).collect();
            if vers > 0 { lagg(kap, vers, &plats, &tid, &ort_nu, &fig, &mut ut); }
            continue;
        }
        // versnummer i rutans text: "[12] Adam sa:"
        let mut rest = l;
        while let Some(i) = rest.find('[') {
            let n: String = rest[i + 1..].chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(v) = n.parse::<u32>() { if rest[i + 1 + n.len()..].starts_with(']') { vers = v; lagg(kap, vers, &plats, &tid, &ort_nu, &fig, &mut ut); } }
            rest = &rest[i + 1..];
        }
    }
    ut
}

pub fn skriv(rader: &[Rad]) -> String {
    let mut s = String::new();
    for (k, v, delar) in rader {
        s.push_str(&format!("{k}:{v}\n"));
        for (slag, vem, text) in delar {
            assert!(!text.contains('\\') && !text.contains('\t') && !vem.contains('\t'), "{k}:{v}: tecken som formatet inte bär");
            s.push_str(&format!("\t{slag}\t{vem}\t{}\n", text.replace('\n', "\\n")));
        }
    }
    s
}

pub fn las(text: &str) -> Vec<Rad> {
    let mut ut: Vec<Rad> = vec![];
    for l in text.lines() {
        if let Some(d) = l.strip_prefix('\t') {
            let mut c = d.splitn(3, '\t');
            let (slag, vem, txt) = (c.next().unwrap_or(""), c.next().unwrap_or(""), c.next().unwrap_or(""));
            if let Some(r) = ut.last_mut() { r.2.push((slag.into(), vem.into(), txt.replace("\\n", "\n"))); }
        } else if let Some((k, v)) = l.split_once(':') {
            if l.starts_with('@') { continue; }
            if let (Ok(k), Ok(v)) = (k.trim().parse(), v.trim().parse()) { ut.push((k, v, vec![])); }
        }
    }
    ut
}

#[cfg(test)]
mod test {
    #[test]
    fn fram_och_tillbaka() {
        let r = vec![(1, 1, vec![("ber".to_string(), String::new(), "I begynnelsen\nskapade".to_string())]), (3, 12, vec![("tal".into(), "Adam".into(), "Kvinnan som du gav mig".into())])];
        assert_eq!(super::las(&super::skriv(&r)), r);
    }
}
