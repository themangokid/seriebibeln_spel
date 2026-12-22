#!/usr/bin/env rsk
//! gen: table: en figur per person – bibeldatan (lib/bibeldata.sqlite: vers_person, person, plan, talare) + rollistan
//!   (src/gen/rollista.rs) → lib/personer.tsv (namn → personens rollnamn, per bok och versintervall) + ut/personer/RAPPORT.md
//! Varför (2026-12-15, hans skärmbild ur Mark 1): "Johannes" och "Johannes döparen" var två figurer fast det är samma
//! person – och "Johannes" i Mark 1:19 är en annan (Sebedaios son). Namnet räcker inte; personen avgörs av texten.
//! För varje bok och varje rollnamn som boken använder (planens figurer och talare, talardatan):
//!   1. personerna med det namnet som nämns i boken (Theographic via vers_person: namnet eller ordet i texten, förnamnet
//!      räcker – "Johannes döparen" → Johannes); finns personen som heter exakt så gäller bara den;
//!   2. vid varje vers är det den av dem som nämns närmast, högst 15 verser bort (annars inget byte); ett namn med
//!      tillnamn gäller den person det oftast används för i boken (nämns två lika nära: den förra, raden i rapporten);
//!   3. varje person får ETT rollnamn i boken bland namnen med samma förnamn: inte ett namn boken använder för flera
//!      personer, namnet med tillnamn först ("Johannes döparen"), sedan rikaste utseendet, sedan vanligast. Riktiga
//!      namnbyten (Abram/Abraham, Saul/Paulus, Jakob/Israel) slås inte ihop – förslag i rapporten. Spelet byter namnet mot rollnamnet när planen och talarna läses
//!      (las::person) – figur, talare och utseende blir samma roll.
//! Säkert först: bara synliga enskilda personer (RollSlag::Person), aldrig Gud, Anden eller Jesus, aldrig grupper
//! eller regissörens fasta roller; nämns ingen person med namnet i boken ändras ingenting.
//! rsk gen/personer.rs   (i spel/)
let db = sqlite("lib/bibeldata.sqlite")?;

// ---- rollistan: namn, slag, beskrivning ----
let rollista = read("src/gen/rollista.rs")?;
let rad = re(r#"RollInfo \{ namn: "([^"]*)", slag: RollSlag::(\w+), besk: "([^"]*)""#);
let roller: HashMap<String, (String, String)> = rollista.lines().filter_map(|l| rad.captures(l).map(|c| (c[1].to_string(), (c[2].to_string(), c[3].to_string())))).collect();
check!(roller.len() > 100, "rollistan kunde inte läsas ({} roller)", roller.len());
const FASTA: &[&str] = &["Jesus", "Lärjungarna", "Mannen", "Herdarna", "Folket", "svin"];
let person_roll = |n: &str| -> bool { roller.get(n).map(|r| r.0 == "Person").unwrap_or(false) && !FASTA.contains(&n) && !n.starts_with("Den ") && !n.starts_with("De ") };

// ---- verserna i ordning, per bok ----
let mut ordning: BTreeMap<String, Vec<(u32, u32)>> = BTreeMap::new();
for r in sql_rows(&db, "select bok, kap, vers from vers order by bok, kap, vers", [])? {
    ordning.entry(r["bok"].as_str().unwrap_or("").to_string()).or_default().push((r["kap"].as_i64().unwrap_or(0) as u32, r["vers"].as_i64().unwrap_or(0) as u32));
}
let nyckel = |s: &str| -> Option<(String, u32, u32)> { let (b, kv) = s.split_once(' ')?; let (k, v) = kv.split_once(':')?; Some((b.to_string(), k.parse().ok()?, v.parse().ok()?)) };

// ---- personerna: svenskt namn, och orden i texten per bok ----
let mut namn_sv: HashMap<String, String> = HashMap::new();
for r in sql_rows(&db, "select id, namn_sv from person", [])? { namn_sv.insert(r["id"].as_str().unwrap_or("").to_string(), r["namn_sv"].as_str().unwrap_or("").to_string()); }
// (bok) → person → (verser där personen nämns, ord i texten)
let mut namns: HashMap<String, HashMap<String, (Vec<(u32, u32)>, BTreeSet<String>)>> = HashMap::new();
let mut ord_antal: HashMap<(String, String), usize> = HashMap::new(); // (person, ord) → antal i hela Bibeln
for r in sql_rows(&db, "select nyckel, id, sv_ord from vers_person", [])? {
    let Some((b, k, v)) = nyckel(r["nyckel"].as_str().unwrap_or("")) else { continue };
    let id = r["id"].as_str().unwrap_or("").to_string();
    if id.starts_with("god_") || id.starts_with("holy_spirit_") || id.starts_with("jesus_") { continue; }
    let e = namns.entry(b).or_default().entry(id.clone()).or_default();
    e.0.push((k, v));
    let ord = r["sv_ord"].as_str().unwrap_or("").to_string();
    if ord.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && ord.chars().count() >= 3 { *ord_antal.entry((id.clone(), ord.clone())).or_default() += 1; e.1.insert(ord); }
}
// BibleData (tredje vittnet, 2026-12-16): varje omnämnande – också titlar som "kungen" och "hans far" – är ett belägg för
// att personen finns i versen, genom bron till samma person i Theographic (gen/bibledata.rs). Inga ord ur BibleData:
// namnen i texten kommer bara ur vår svenska text.
// Säger vittnena emot varandra (BibleData räknar Filippus i Apg 8 som aposteln, Theographic som evangelisten) gäller
// Theographic: BibleData fyller bara luckor – i en vers där Theographic redan har en person med samma namn läggs inget till.
let mut theo_en: HashMap<String, String> = HashMap::new();
for r in sql_rows(&db, "select id, namn_en from person", [])? { theo_en.insert(r["id"].as_str().unwrap_or("").to_string(), r["namn_en"].as_str().unwrap_or("").to_string()); }
let mut th_namn: HashSet<(String, String)> = HashSet::new();
for r in sql_rows(&db, "select nyckel, id from vers_person", [])? { let id = r["id"].as_str().unwrap_or(""); th_namn.insert((r["nyckel"].as_str().unwrap_or("").to_string(), theo_en.get(id).cloned().unwrap_or_default())); }
for r in sql_rows(&db, "select v.nyckel, p.theo from bd_vers_person v join bd_person p on p.id = v.id where p.theo != ''", [])? {
    let n = r["nyckel"].as_str().unwrap_or("").to_string();
    if th_namn.contains(&(n.clone(), theo_en.get(r["theo"].as_str().unwrap_or("")).cloned().unwrap_or_default())) { continue; }
    let Some((b, k, v)) = nyckel(&n) else { continue };
    let id = r["theo"].as_str().unwrap_or("").to_string();
    if id.starts_with("god_") || id.starts_with("holy_spirit_") || id.starts_with("jesus_") { continue; }
    let e = namns.entry(b).or_default().entry(id).or_default();
    if !e.0.contains(&(k, v)) { e.0.push((k, v)); }
}
for m in namns.values_mut() { for e in m.values_mut() { e.0.sort(); } }
// namnen en person kan ha i texten: det svenska namnet och orden (genitiv-s bort: "Simons" → "Simon")
let personnamn = |id: &str, ord: &BTreeSet<String>| -> BTreeSet<String> {
    let ord: BTreeSet<String> = ord.iter().filter(|o| ord_antal.get(&(id.to_string(), o.to_string())).copied().unwrap_or(0) >= 2).cloned().collect();
    let mut s: BTreeSet<String> = ord.iter().map(|o| if o.ends_with('s') && o.chars().count() > 4 { o[..o.len() - 1].to_string() } else { o.clone() }).collect();
    s.extend(ord.iter().cloned());
    if let Some(n) = namn_sv.get(id) { if !n.is_empty() { s.insert(n.clone()); } }
    s
};

// ---- rollnamnen varje bok använder: planens figurer och talare, talardatan ----
let mut anvanda: HashMap<String, HashMap<String, Vec<(u32, u32)>>> = HashMap::new();
for r in sql_rows(&db, "select nyckel, figurer, talare from plan", [])? {
    let Some((b, k, v)) = nyckel(r["nyckel"].as_str().unwrap_or("")) else { continue };
    for f in ["figurer", "talare"] { for n in r[f].as_str().unwrap_or("").split(", ").map(|x| x.trim()).filter(|x| !x.is_empty()) { anvanda.entry(b.clone()).or_default().entry(n.to_string()).or_default().push((k, v)); } }
}
for r in sql_rows(&db, "select nyckel, namn from talare", [])? {
    let Some((b, k, v)) = nyckel(r["nyckel"].as_str().unwrap_or("")) else { continue };
    anvanda.entry(b).or_default().entry(r["namn"].as_str().unwrap_or("").to_string()).or_default().push((k, v));
}

// ---- per bok ----
// ---- namnbytena (design/namnbyten.rs): (bok, kap, vers, namnformerna, roll) ----
let nb_rad = re(r#"Namnbyte \{ bok: "(\w+)", kap: (\d+), vers: (\d+), fran: "[^"]*", till: "[^"]*", namn: &\[([^\]]*)\], roll: "([^"]*)" \}"#);
let namnbyten: Vec<(String, (u32, u32), Vec<String>, String)> = read("design/namnbyten.rs")?.lines().filter_map(|l| nb_rad.captures(l).map(|c| (c[1].to_string(), (c[2].parse().unwrap_or(0), c[3].parse().unwrap_or(0)), c[4].split(", ").map(|s| s.trim_matches('"').to_string()).collect(), c[5].to_string()))).collect();
check!(namnbyten.len() >= 10, "design/namnbyten.rs kunde inte läsas ({} rader)", namnbyten.len());
let mut ut_namnbyten = String::new();
let mut rapport_namnbyten = String::from("\n# Namnbyten (design/namnbyten.rs)\n\nVarje namnform blir rollen där texten handlar om samma person som i namnbytesversen.\n\n");
let mut ut = String::from("# GENERATED by gen/personer.rs: do not edit\n# bok\tnamn\tfrån kap\tfrån vers\ttill kap\ttill vers\trollnamn\tperson\n");
let mut rapport = String::from("# En figur per person (GENERATED by gen/personer.rs: do not edit)\n\nNamn som pekar på samma person blir ett rollnamn i boken (figur, talare och utseende samma roll). Bara synliga enskilda personer; Gud, Anden, Jesus och grupper rörs aldrig.\n\n");
let (mut antal_rader, mut antal_personer, mut likt) = (0, 0, 0);
for (bok, verser) in &ordning {
    let Some(i_bok) = namns.get(bok) else { continue };
    let Some(anv) = anvanda.get(bok) else { continue };
    let pos: HashMap<(u32, u32), usize> = verser.iter().enumerate().map(|(i, kv)| (*kv, i)).collect();
    // varje använt rollnamn → kandidaterna och, vers för vers, den som nämns närmast
    let mut tilldelning: BTreeMap<String, Vec<(usize, usize, String)>> = BTreeMap::new(); // namn → (från, till, person)
    let mut namn_till_person: HashMap<String, HashMap<String, usize>> = HashMap::new(); // person → namn → antal
    let mut lika_rader = vec![];
    for (namn, anv_vers) in anv.iter().filter(|(n, _)| person_roll(n)) {
        // förnamnet räcker ("Johannes döparen" → Johannes) – utom när nästa ord gör det till en annan person ("Herodias dotter")
        // ... eller en grupp kring personen ("Davids fiender", "Paulus reskamrater")
        const SLAKT: &[&str] = &["dotter", "döttrar", "son", "söner", "hustru", "mor", "moder", "far", "fader", "bror", "broder", "bröder", "syster", "systrar", "man", "tjänare", "tjänarinna", "svärmor", "svärfar", "barn", "änka", "folk", "män", "hus",
            "fiender", "fiende", "reskamrater", "vänner", "vän", "följeslagare", "följe", "soldater", "här", "anhängare", "lärjungar", "lärjungarna", "släkt", "släktingar", "familj", "tjänarna", "budbärare", "sändebud", "kvinnor", "hov", "män", "folket"];
        let ord_i_namn: Vec<&str> = namn.split_whitespace().collect();
        let fornamn = if ord_i_namn.len() > 1 && ord_i_namn[1..].iter().any(|o| SLAKT.contains(&o.to_lowercase().as_str())) { namn.clone() } else { ord_i_namn.first().unwrap_or(&"").to_string() };
        let mut kand: Vec<(&String, Vec<usize>, bool)> = i_bok.iter().filter_map(|(id, (vs, ord))| {
            let pn = personnamn(id, ord);
            let exakt = namn_sv.get(id.as_str()).map(|n| n == namn).unwrap_or(false);
            (exakt || pn.contains(&fornamn)).then(|| (id, vs.iter().filter_map(|kv| pos.get(kv).copied()).collect::<Vec<_>>(), exakt))
        }).filter(|k| !k.1.is_empty()).collect();
        kand.sort_by(|a, b| a.0.cmp(b.0)); // alltid samma ordning
        if kand.iter().any(|k| k.2) { kand.retain(|k| k.2); }
        if kand.is_empty() { continue; }
        // vers för vers: närmast nämnda kandidat (intervall)
        let mut fore: Option<(usize, String)> = None; let mut intervall: Vec<(usize, usize, String)> = vec![];
        for i in 0..verser.len() {
            let mut bast: Option<(usize, &String)> = None; let mut tva = false;
            for (id, vs, _) in &kand { let d = vs.iter().map(|&p| p.abs_diff(i)).min().unwrap_or(usize::MAX); match bast { Some((bd, bid)) if d == bd && bid != *id => tva = true, Some((bd, _)) if d >= bd => {}, _ => { bast = Some((d, id)); tva = false; } } }
            // längre än NARA verser från varje omnämnande handlar texten inte om personen: inget byte där
            // ("Israel" i 2 Mos är folket, inte patriarken som nämns i 1:1)
            const NARA: usize = 15;
            let Some((d, id)) = bast.filter(|b| b.0 <= NARA) else { if let Some((s, p)) = fore.take() { intervall.push((s, i - 1, p)); } continue };
            if tva && d == 0 { lika_rader.push(format!("{} {}:{} «{namn}»", bok, verser[i].0, verser[i].1)); }
            match &mut fore { Some((_, p)) if p == id => {}, _ => { if let Some((s, p)) = fore.take() { intervall.push((s, i - 1, p)); } fore = Some((i, id.clone())); } }
        }
        if let Some((s, p)) = fore { intervall.push((s, verser.len() - 1, p)); }
        // ett namn med tillnamn ("Johannes döparen") pekar ut EN person: den det oftast används för, i hela boken –
        // bara ett enkelt förnamn följer den som nämns närmast
        let intervall = if ord_i_namn.len() > 1 {
            let mut rost: HashMap<String, usize> = HashMap::new();
            for kv in anv_vers { let Some(&i) = pos.get(kv) else { continue }; if let Some((_, _, p)) = intervall.iter().find(|(a, b, _)| *a <= i && i <= *b) { *rost.entry(p.clone()).or_default() += 1; } }
            match rost.into_iter().max_by_key(|(p, n)| (*n, std::cmp::Reverse(p.clone()))) { Some((p, _)) => vec![(0, verser.len() - 1, p)], None => intervall }
        } else { intervall };
        // namnet hör till de personer det faktiskt används för (där planen eller talarna har det), räknat per användning
        for kv in anv_vers { let Some(&i) = pos.get(kv) else { continue }; if let Some((_, _, p)) = intervall.iter().find(|(a, b, _)| *a <= i && i <= *b) { *namn_till_person.entry(p.clone()).or_default().entry(namn.clone()).or_default() += 1; } }
        tilldelning.insert(namn.clone(), intervall);
    }
    // rollnamnet per person: rikaste beskrivningen (utseendet), sedan vanligast, sedan längst
    // Bara samma namn med eller utan tillnamn slås ihop ("Johannes" / "Johannes döparen"). Riktiga namnbyten i texten
    // (Abram → Abraham, Saul → Paulus, Simon → Petrus, Jakob → Israel) slås inte ihop automatiskt: skylten ska följa
    // texten, och källan blandar ihop personen och folket (Theographic märker folket Israel som patriarken) – de står
    // som förslag i rapporten.
    let fornamn_av = |n: &str| n.split_whitespace().next().unwrap_or("").to_string();
    let mut rollnamn: HashMap<(String, String), String> = HashMap::new();
    let mut sammanslagna = vec![]; let mut forslag = vec![];
    let mut grupper: HashMap<(String, String), HashMap<String, usize>> = HashMap::new();
    for (p, namnen) in &namn_till_person { for (n, c) in namnen { grupper.entry((p.clone(), fornamn_av(n))).or_default().insert(n.clone(), *c); } }
    for (p, namnen) in &namn_till_person { let f: BTreeSet<String> = namnen.keys().map(|n| fornamn_av(n)).collect(); if f.len() > 1 { let mut alla: Vec<&String> = namnen.keys().collect(); alla.sort(); forslag.push(format!("- {} ({p}): {} – olika namn, inte ihopslagna", namn_sv.get(p).cloned().unwrap_or_default(), alla.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))); } }
    // ett namn som boken använder för flera personer ("Filippus": aposteln och evangelisten) kan inte bli rollnamn –
    // då vinner tillnamnet som skiljer dem åt
    let mut personer_per_namn: HashMap<String, usize> = HashMap::new();
    for namnen in namn_till_person.values() { for n in namnen.keys() { *personer_per_namn.entry(n.clone()).or_default() += 1; } }
    for ((p, f), namnen) in &grupper {
        let entydiga: HashMap<String, usize> = namnen.iter().filter(|(n, _)| personer_per_namn.get(*n).copied().unwrap_or(0) <= 1).map(|(n, c)| (n.clone(), *c)).collect();
        let namnen = if entydiga.is_empty() { namnen.clone() } else { entydiga };
        let alla_namn: Vec<String> = grupper[&(p.clone(), f.clone())].keys().cloned().collect();
        // namnet med tillnamn först (det pekar ut personen i hela Bibeln), sedan rikaste utseendet, sedan vanligast
        let bast = namnen.iter().max_by_key(|&(n, &c)| (n.split_whitespace().count(), roller.get(n.as_str()).map(|r| r.1.split(", ").count()).unwrap_or(0), c, n.chars().count())).map(|x| x.0.clone()).unwrap_or_default();
        if alla_namn.len() > 1 { let mut alla: Vec<&String> = alla_namn.iter().collect(); alla.sort(); sammanslagna.push(format!("- {} ({p}): {} → **{bast}**", namn_sv.get(p).cloned().unwrap_or_default(), alla.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))); }
        rollnamn.insert((p.clone(), f.clone()), bast);
    }
    // namnbytena i boken: personen är den som nämns i namnbytesversen under något av namnen; varje namnform blir rollen
    // där den personen är den med namnet som nämns närmast (högst 15 verser bort) – samma regel som ovan
    for (_, kv, former, roll) in namnbyten.iter().filter(|n| &n.0 == bok) {
        if !roller.contains_key(roll) { rapport_namnbyten.push_str(&format!("- {bok} {}:{}: rollen {roll} finns inte – bara skylten\n", kv.0, kv.1)); continue; }
        let Some(&ri) = pos.get(kv) else { continue };
        let passar = |id: &String, ord: &BTreeSet<String>, n: &str| { let pn = personnamn(id, ord); pn.contains(n) || pn.contains(n.split_whitespace().next().unwrap_or("")) };
        // inom två verser: bibeldatan följer ibland engelsk versnumrering (4 Mos 13:16 där vår text har 13:17)
        // flera kan passa (Mark 3:16: Petrus, och Simon seloten i 3:18): den som har rollens namn går först, sedan den som
        // nämns närmast versen, sedan id – alltid samma val (förut HashMap-ordning: ibland seloten)
        let Some(p) = i_bok.iter().filter_map(|(id, (vs, ord))| {
            let d = vs.iter().filter_map(|x| pos.get(x).map(|&q| q.abs_diff(ri))).min()?;
            (d <= 2 && former.iter().any(|n| passar(id, ord, n))).then(|| (!personnamn(id, ord).contains(roll.as_str()), d, id.clone()))
        }).min().map(|x| x.2) else {
            rapport_namnbyten.push_str(&format!("- {bok} {}:{}: ingen person med namnen nämns i versen – bara skylten\n", kv.0, kv.1)); continue };
        let mut antal = 0;
        for n in former.iter().filter(|n| *n != roll) {
            let kand: Vec<(&String, Vec<usize>)> = i_bok.iter().filter(|(id, (_, ord))| **id == p || passar(id, ord, n)).map(|(id, (vs, _))| (id, vs.iter().filter_map(|x| pos.get(x).copied()).collect::<Vec<_>>())).filter(|k| !k.1.is_empty()).collect();
            let mut start: Option<usize> = None;
            for i in 0..=verser.len() {
                let ar_p = i < verser.len() && kand.iter().map(|(id, vs)| (vs.iter().map(|&q| q.abs_diff(i)).min().unwrap_or(usize::MAX), *id)).filter(|x| x.0 <= 15).min_by_key(|x| (x.0, *x.1 == p)).map(|x| *x.1 == p).unwrap_or(false); // lika nära en annan med namnet: inget byte
                match (ar_p, start) { (true, None) => start = Some(i), (false, Some(s)) => { ut_namnbyten.push_str(&format!("{bok}\t{n}\t{}\t{}\t{}\t{}\t{roll}\t{p}\n", verser[s].0, verser[s].1, verser[i - 1].0, verser[i - 1].1)); antal += 1; start = None; } _ => {} }
            }
        }
        rapport_namnbyten.push_str(&format!("- {bok} {}:{}: {} → {roll} ({p}), {antal} intervall\n", kv.0, kv.1, former.join(", ")));
    }
    // ut: bara där namnet byts
    let mut rader_bok = 0;
    for (namn, intervall) in &tilldelning {
        for (s, e, p) in intervall {
            let Some(r) = rollnamn.get(&(p.clone(), fornamn_av(namn))) else { continue };
            if r == namn { continue; }
            ut.push_str(&format!("{bok}\t{namn}\t{}\t{}\t{}\t{}\t{r}\t{p}\n", verser[*s].0, verser[*s].1, verser[*e].0, verser[*e].1));
            rader_bok += 1;
        }
    }
    if !sammanslagna.is_empty() || !lika_rader.is_empty() || !forslag.is_empty() {
        sammanslagna.sort(); forslag.sort();
        rapport.push_str(&format!("## {bok}\n\n{}\n", sammanslagna.join("\n")));
        if !forslag.is_empty() { rapport.push_str(&format!("\nFörslag att granska (samma person enligt Theographic, olika namn):\n{}\n", forslag.join("\n"))); }
        if !lika_rader.is_empty() { rapport.push_str(&format!("\nTvå personer med samma namn i samma vers (den förra valdes): {}\n", lika_rader.join(", "))); likt += lika_rader.len(); }
        rapport.push('\n');
    }
    antal_rader += rader_bok; antal_personer += sammanslagna.len();
}
// namnbytena först i filen: de går före den allmänna regeln (spelet tar första intervallet som passar)
let ut = { let i = ut.find("\n# bok").map(|i| i + 1 + ut[i + 1..].find('\n').unwrap() + 1).unwrap_or(0); format!("{}{ut_namnbyten}{}", &ut[..i], &ut[i..]) };
rapport.push_str(&rapport_namnbyten);
write("lib/personer.tsv", &ut)?;
mkdir("ut/personer")?;
write("ut/personer/RAPPORT.md", &rapport)?;
println!("{antal_personer} personer med flera namn slås ihop, {antal_rader} namnbyten (intervall), {likt} verser med två personer av samma namn → lib/personer.tsv, ut/personer/RAPPORT.md");
