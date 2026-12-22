#!/usr/bin/env rx
//! gen: table: rollistan för Nya testamentet – personer.rs + design/roller.rs + talare_ext.tsv → src/gen/rollista.rs + ut/rollista.md
// Varje talare i NT och varje person i personregistret blir en roll med slag (person, grupp, röst utan kropp,
// ande som talar genom någon, djur, sak) och en beskrivning av utseendet som src/utseende.rs läser.
#[path = "../../design/bibel/personer.rs"]
mod personer;
#[path = "../design/roller.rs"]
mod roller;

const NT: &[&str] = &["MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV"];
// de sex första är regissörens fasta roller (Roll(0)..Roll(5)), i den ordningen
const FASTA: &[(&str, &str, &str)] = &[
    ("Jesus", "Person", ""), ("Lärjungarna", "Grupp", "man, skägg"), ("Mannen", "Person", "man, skägg"),
    ("Herdarna", "Grupp", "man, skägg, brun tunika, vit huvudduk"), ("Folket", "Grupp", "man"), ("svin", "Djur", "djur"),
];

struct R { namn: String, slag: String, besk: String, alias: Vec<String>, repl: u32, kon: String, en: BTreeSet<String> }

// talare i NT: antal repliker, kön, engelska id
let mut tal: BTreeMap<String, (u32, BTreeMap<String, u32>, BTreeSet<String>)> = BTreeMap::new();
// boken som spelas just nu (src/gen/manus.rs) räknas med, så att en scen ur GT får sina egna roller
let bok: String = read("src/gen/manus.rs").ok().and_then(|t| t.lines().find_map(|l| l.strip_prefix("pub const BOK: &str = \"").map(|s| s.trim_end_matches("\";").to_string()))).unwrap_or_default();
// hela Bibeln: alla 640 talare blir roller en gång, så att ingen bok behöver en egen rollista
let _ = &bok; let med = |_b: &str| true;
for l in read("../../bibel/data/talare_ext.tsv")?.lines().skip(1) {
    let d: Vec<&str> = l.split('\t').collect();
    // talardatan har några felaktiga talare som är vanliga ord ("Och" i 4 Mos 32:25): de blir inga roller
if d.len() < 9 || !med(d[0]) || d[4].is_empty() || matches!(d[4].to_lowercase().as_str(), "och" | "men" | "då" | "så" | "han" | "hon" | "de") { continue; }
    let e = tal.entry(d[4].to_string()).or_default();
    e.0 += 1; *e.1.entry(d[8].to_string()).or_default() += 1; e.2.insert(d[6].to_string());
}
let person = |namn: &str| personer::PERSONER.iter().find(|p| p.id.eq_ignore_ascii_case(namn) || p.alias.iter().any(|a| a.0 == namn.to_lowercase() && (a.1 == "*" || NT.contains(&a.1))));
let alias_nt = |p: &personer::Person| -> Vec<String> { p.alias.iter().filter(|a| a.1 == "*" || NT.contains(&a.1)).map(|a| a.0.to_string()).collect::<BTreeSet<_>>().into_iter().collect() };
let regel = |namn: &str| -> Option<(&'static str, &'static str)> {
    let l = namn.to_lowercase();
    let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    for (nycklar, slag, besk) in roller::REGLER {
        for n in *nycklar {
            let nw: Vec<&str> = n.split_whitespace().collect();
            if ord.windows(nw.len()).any(|w| w.iter().zip(&nw).all(|(a, b)| a.starts_with(b) && (a.len() == b.len() || a.len() <= b.len() + 2))) { return Some((slag, besk)); }
        }
    }
    None
};
let grupp_namn = |n: &str| n.contains(" och ") || n.contains(" m.fl.") || n.starts_with("De ") || ["arna", "erna", "orna", "rna", "ena"].iter().any(|s| n.ends_with(s)) || ["Folket", "Alla", "Männen", "Bröderna"].contains(&n)
    // "Israels barn", "Davids män": ett folk eller en skara (2026-12-17; förut en enda man)
    || n.ends_with(" barn") || n.ends_with(" män");

// platsernas ord (design/platser.rs): en talare som heter som en plats (Jerusalem, Sion i profeterna) är en
// personifierad röst, ingen man som står i bild
let platsord: std::collections::HashSet<String> = read("design/platser.rs")?.split('"').skip(1).step_by(2).map(|w| w.to_lowercase()).collect();
// platsnamnen ur bibeldatan (gen/bibeldata.rs): Nineve, Sion … är platser, inte personer. Den engelska talar-id:n avgör
// vad namnet står för: platsen själv ("Nineveh", "Babylon (personified …)") → röst, dess folk ("Gilead, elders of",
// "Egyptians") → grupp, en enskild ("Egyptian (slave of Amalekite)") → person.
let bibelplatser: std::collections::HashSet<String> = read("ut/bibeldata/platsnamn.txt").unwrap_or_default().lines().map(|w| w.to_lowercase()).collect();
let plats_som = |en: &std::collections::BTreeSet<String>| -> &'static str {
    let folk = |e: &str| { let h = e.split(" (").next().unwrap_or(e); h.contains(" of") || h.contains("people") || h.ends_with("ians") || h.ends_with("ites") || h.ends_with("ns") };
    let sjalv = |e: &str| { let (h, p) = e.split_once(" (").unwrap_or((e, "")); !h.contains(' ') && !h.contains(',') && !h.ends_with("ian") && !h.ends_with("ite") && !h.ends_with("ians") && (p.is_empty() || p.contains("personified")) };
    if !en.is_empty() && en.iter().all(|e| sjalv(e)) { "Rost" } else if en.iter().any(|e| folk(e)) { "Grupp" } else { "Person" }
};
let mut ut: Vec<R> = vec![];
for (n, s, b) in FASTA {
    let p = person(n);
    let besk = if *n == "Jesus" { p.map(|p| p.utseende.to_string()).unwrap_or_default() } else { b.to_string() };
    let alias = p.map(alias_nt).unwrap_or_else(|| match *n { "Lärjungarna" => vec!["lärjungarna".into(), "lärjungar".into()], "Folket" => vec!["folket".into(), "folkmassan".into()], "Mannen" => vec!["mannen".into()], "Herdarna" => vec!["herdarna".into()], _ => vec![] });
    let (repl, kon, en) = tal.get(*n).map(|t| (t.0, String::new(), t.2.clone())).unwrap_or_default();
    ut.push(R { namn: n.to_string(), slag: s.to_string(), besk, alias, repl, kon, en });
}
for (namn, (repl, kon, en)) in &tal {
    if FASTA.iter().any(|f| f.0 == namn) { continue; }
    let kon = kon.iter().max_by_key(|k| k.1).map(|k| k.0.clone()).unwrap_or_default();
    let p = person(namn);
    let grupp = grupp_namn(namn);
    // engelska id avgör kroppslösa talare även när det svenska namnet är otydligt ("voice from heaven" → Gud)
    let en_rost = en.iter().all(|e| { let l = e.to_lowercase(); l.starts_with("voice") || l.starts_with("god") || l.starts_with("holy spirit") || l.contains("hypothetical") || l.starts_with("saying") || l.starts_with("report") || l.starts_with("scripture") });
    let (slag, besk) = if platsord.contains(&namn.to_lowercase()) {
        ("Rost".to_string(), "röst".to_string())
    } else if bibelplatser.contains(&namn.to_lowercase()) {
        match plats_som(en) { "Rost" => ("Rost".to_string(), "röst".to_string()), s => (s.to_string(), if kon == "Female" { "kvinna" } else { "man" }.to_string()) }
    } else if let Some(p) = p.filter(|_| !grupp) {
        if p.utseende == "gudsljus" { ("Rost".to_string(), "röst".to_string()) } else { ("Person".to_string(), p.utseende.to_string()) }
    } else if en_rost {
        ("Rost".to_string(), "röst".to_string())
    } else if let Some((s, b)) = regel(namn) {
        let s = if s == "Person" && grupp { "Grupp" } else { s };
        let b = if b == "kvinna" || (kon == "Female" && b.starts_with("man")) { "kvinna".to_string() } else { b.to_string() };
        (s.to_string(), b)
    } else if namn.ends_with("(eng)") {
        ("Rost".to_string(), "röst".to_string())
    } else {
        (if grupp { "Grupp" } else { "Person" }.to_string(), if kon == "Female" { "kvinna" } else { "man" }.to_string())
    };
    // ett egennamn känns igen i texten; rollnamn ("Kvinnan", "De äldste") räknas inte som alias här
    let mut alias = p.map(alias_nt).unwrap_or_default();
    if alias.is_empty() && slag == "Person" && !grupp && namn.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && !namn.contains(' ') && en.iter().all(|e| e.chars().next().map(|c| c.is_uppercase()).unwrap_or(false)) { alias.push(namn.to_lowercase()); }
    // rollord i bestämd form känns igen i texten ("hövitsmannen svarade", "fariséerna sa")
    if alias.is_empty() && matches!(slag.as_str(), "Person" | "Grupp" | "Ande" | "Djur") && !namn.contains(" och ") && !namn.contains("m.fl.") && !namn.contains(',') && !namn.contains("(eng)") && !["Fadern", "Sonen", "Modern", "Dottern", "Brodern", "Bröderna", "Hustrun", "Männen", "Någon"].contains(&namn.as_str()) { alias.push(namn.to_lowercase()); }
    ut.push(R { namn: namn.clone(), slag, besk, alias, repl: *repl, kon, en: en.clone() });
}
// personer i registret som inte talar i NT men nämns där (för att känna igen subjektet: "Johannes döparen", "Lasarus")
for p in personer::PERSONER {
    if ut.iter().any(|r| r.namn == p.id) { continue; }
    let a = alias_nt(p);
    if a.is_empty() || !p.alias.iter().any(|x| NT.contains(&x.1)) { continue; }
    let (slag, besk) = if p.utseende == "gudsljus" { ("Rost", "röst".to_string()) } else { ("Person", p.utseende.to_string()) };
    ut.push(R { namn: p.id.to_string(), slag: slag.into(), besk, alias: a, repl: 0, kon: String::new(), en: BTreeSet::new() });
}

// folken som texten låter handla men som aldrig talar ("ammoniterna", "amalekiterna", "israeliterna"): en grupp var, så att
// regissören har någon att rikta striden mot (2026-12-17, "kör vidare"). Ur hela bibeltexten: ord i bestämd form plural på
// -iterna/-eerna/-éerna/-ierna, minst tio gånger. Samma ord med eller utan accent är samma folk: då blir det ett alias till den
// roll som redan finns (fariseerna → Fariséerna), aldrig en ny figur.
{
    let utan_accent = |s: &str| s.replace('é', "e");
    let mut antal: BTreeMap<String, u32> = BTreeMap::new();
    for l in lines("../../bibel/data/verser.tsv")? {
        let Some(t) = l.splitn(4, '\t').nth(3) else { continue };
        for w in t.to_lowercase().split(|c: char| !c.is_alphabetic()) {
            if w.len() > 7 && ["iterna", "eerna", "éerna", "ierna"].iter().any(|s| w.ends_with(s)) { *antal.entry(w.to_string()).or_default() += 1; }
        }
    }
    for (w, n) in antal.iter().filter(|(_, n)| **n >= 10) {
        if let Some(r) = ut.iter_mut().find(|r| r.alias.iter().any(|a| utan_accent(a) == utan_accent(w)) || utan_accent(&r.namn.to_lowercase()) == utan_accent(w)) {
            if !r.alias.contains(w) { r.alias.push(w.clone()); }
            continue;
        }
        // "israeliterna" är samma folk som "Israels barn", som redan talar
        let stam = ["iterna", "éerna", "eerna", "ierna"].iter().find_map(|s| w.strip_suffix(s)).unwrap_or(w).to_string();
        if let Some(r) = ut.iter_mut().find(|r| r.slag == "Grupp" && r.alias.iter().any(|a| *a == format!("{stam}s barn"))) { r.alias.push(w.clone()); continue; }
        let mut namn = w.clone(); namn.replace_range(0..1, &w[0..1].to_uppercase());
        ut.push(R { namn, slag: "Grupp".into(), besk: "man".into(), alias: vec![w.clone()], repl: 0, kon: String::new(), en: BTreeSet::new() });
        let _ = n;
    }
    // "Ammons barn", "Israels män", "Gads barn": ett namn i genitiv + barn/män, med stor bokstav i texten, minst tio gånger.
    // Finns folket redan på -iterna (Ammon → ammoniterna, Ruben → rubeniterna) blir frasen ett alias till den rollen.
    let mut fraser: BTreeMap<String, u32> = BTreeMap::new();
    for l in lines("../../bibel/data/verser.tsv")? {
        let Some(t) = l.splitn(4, '\t').nth(3) else { continue };
        let ord: Vec<&str> = t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
        for w in ord.windows(2) {
            if (w[1] == "barn" || w[1] == "män") && w[0].len() > 3 && w[0].ends_with('s') && w[0].chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && !matches!(w[0], "Guds" | "Herrens" | "Jesu") {
                *fraser.entry(format!("{} {}", w[0].to_lowercase(), w[1])).or_default() += 1;
            }
        }
    }
    for (fras, _) in fraser.iter().filter(|(_, n)| **n >= 10) {
        let stam = fras.split(' ').next().unwrap().trim_end_matches('s').to_string();
        if ut.iter().any(|r| r.alias.contains(fras)) { continue; }
        if let Some(r) = ut.iter_mut().find(|r| r.slag == "Grupp" && r.alias.iter().any(|a| a.starts_with(&stam) && (a.ends_with("iterna") || a.ends_with("eerna") || a.ends_with("ierna")))) {
            r.alias.push(fras.clone()); continue;
        }
        let mut namn = fras.clone(); namn.replace_range(0..1, &fras[0..1].to_uppercase());
        ut.push(R { namn, slag: "Grupp".into(), besk: "man".into(), alias: vec![fras.clone()], repl: 0, kon: String::new(), en: BTreeSet::new() });
    }
}

// sist: de som bara de handlästa scenerna ställer ut (design/roller.rs HAND)
for (n, s, b) in roller::HAND { check!(!ut.iter().any(|r| r.namn == *n), "HAND: {n} finns redan"); ut.push(R { namn: n.to_string(), slag: s.to_string(), besk: b.to_string(), alias: vec![], repl: 0, kon: String::new(), en: BTreeSet::new() }); }

// ---- Rust ----
let q = |s: &str| format!("{s:?}");
let mut rs = String::from("// GENERATED by gen/rollista.rs: do not edit\n//! Rollistan: index = Roll(i). De sex första är regissörens fasta roller.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum RollSlag { Person, Grupp, Rost, Ande, Djur, Sak }\npub struct RollInfo { pub namn: &'static str, pub slag: RollSlag, pub besk: &'static str, pub alias: &'static [&'static str], pub repliker: u32 }\npub const ROLLER: &[RollInfo] = &[\n");
for r in &ut {
    rs.push_str(&format!("    RollInfo {{ namn: {}, slag: RollSlag::{}, besk: {}, alias: &[{}], repliker: {} }},\n", q(&r.namn), r.slag, q(&r.besk), r.alias.iter().map(|a| q(a)).collect::<Vec<_>>().join(", "), r.repl));
}
rs.push_str("];\n");
write("src/gen/rollista.rs", &rs)?;

// ---- rapport ----
let mut md = String::from("# Rollistan (Nya testamentet)\n\n<!-- GENERATED by gen/rollista.rs: do not edit -->\n\n| roll | slag | repliker | utseende | känns igen på | engelska id (Glyssen) |\n|---|---|---|---|---|---|\n");
let mut sorterad: Vec<&R> = ut.iter().collect(); sorterad.sort_by(|a, b| b.repl.cmp(&a.repl).then(a.namn.cmp(&b.namn)));
for r in &sorterad { md.push_str(&format!("| {} | {} | {} | {} | {} | {} |\n", r.namn, r.slag, r.repl, r.besk, r.alias.join(", "), r.en.iter().take(4).cloned().collect::<Vec<_>>().join("; "))); }
write("ut/rollista.md", &md)?;
let mut per: BTreeMap<&str, (usize, u32)> = BTreeMap::new();
for r in &ut { let e = per.entry(r.slag.as_str()).or_default(); e.0 += 1; e.1 += r.repl; }
println!("{} roller: {}", ut.len(), per.iter().map(|(s, (n, r))| format!("{s} {n} ({r} repliker)")).collect::<Vec<_>>().join(", "));
// kontroller: Gud har ingen kropp, Jesus är en person, varje NT-talare finns i listan
let gud = ut.iter().find(|r| r.namn == "Gud");
check!(gud.map(|g| g.slag == "Rost").unwrap_or(false), "Gud måste vara en röst utan kropp");
check!(ut[0].namn == "Jesus" && ut[0].slag == "Person", "Jesus först");
check!(ut.iter().filter(|r| r.namn == "den helige Ande").all(|r| r.slag == "Rost"), "den helige Ande ska vara röst");
for n in tal.keys() { check!(ut.iter().any(|r| &r.namn == n), "saknas: {n}"); }
