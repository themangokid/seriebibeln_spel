//! Bokprotokollet (protokollets steg A, för vilken bok som helst): läser bokens text, talardata och seriens plan och
//! skriver arbetslistan – kapitlens sort, scener, roller, platser, föremål (återanvändbart eller unikt, ur hela
//! Bibeln), verser utan handling och svåra ställen. Det som saknas står som rader med [ ]; inget skrivs för hand.
use crate::regi::{self, Roll, RollSlag, H};
use std::collections::{BTreeMap, BTreeSet};

/// ett namn ur seriens figurlista som inte är en roll: stor bokstav = person eller ort (hör till B1/B2), annars föremål
pub fn ar_namn(f: &str) -> bool { f.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) }
/// böjd form → grundform: "bojorna" → "bojor", "båten" → "båt", "kedjorna" → "kedjor" (den kortaste formen som finns)
pub fn grundform(f: &str, alla: &BTreeMap<String, (BTreeSet<String>, usize)>) -> String {
    for suf in ["orna", "arna", "erna", "na", "en", "et", "n", "t"] {
        if let Some(stam) = f.strip_suffix(suf) { if stam.len() >= 2 && alla.contains_key(stam) { return stam.to_string(); } }
    }
    f.to_string()
}
/// föremål i seriens plan för alla böcker: grundform → (böcker, antal ställen)
pub fn foremal_i_bibeln() -> BTreeMap<String, (BTreeSet<String>, usize)> {
    let rå = foremal_ra();
    let mut ut: BTreeMap<String, (BTreeSet<String>, usize)> = BTreeMap::new();
    for (f, (b, n)) in &rå { let e = ut.entry(grundform(f, &rå)).or_default(); e.0.extend(b.iter().cloned()); e.1 += n; }
    ut
}
fn foremal_ra() -> BTreeMap<String, (BTreeSet<String>, usize)> {
    let mut ut: BTreeMap<String, (BTreeSet<String>, usize)> = BTreeMap::new();
    let bocker: Vec<String> = include_str!("../../../bibel/data/bocker.tsv").lines().filter_map(|l| l.split('\t').next()).map(String::from).collect();
    for b in &bocker {
        for p in crate::las::plan(b).values() {
            for f in p.figurer.iter().filter(|f| Roll::ur_namn(f).is_none() && !ar_namn(f)) {
                let e = ut.entry(f.to_string()).or_default();
                e.0.insert(b.clone()); e.1 += 1;
            }
        }
    }
    ut
}

/// seriens figurbeskrivningar för boken ("figur: Petrus = man, gammal, skägg …")
fn seriens_figurer(bok: &str) -> BTreeMap<String, String> {
    let kat = format!("{}/../manus/bocker", crate::las::DATA);
    let text = std::fs::read_dir(&kat).ok().and_then(|d| d.flatten().map(|e| e.path()).find(|p| p.to_string_lossy().ends_with(&format!("-{bok}.txt"))))
        .and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    text.lines().filter_map(|l| l.strip_prefix("figur: ")).filter_map(|l| l.split_once(" = ")).map(|(n, b)| (n.trim().to_string(), b.trim().to_string())).collect()
}

const TECKEN: &[&str] = &["molnsky", "moln", "tungor", "eld", "vinddrag", "ljus från himlen", "ett ljus", "syn", "ängel", "uppenbarelse", "jordbävning", "himlen öppnad", "upptagen", "lyftes upp", "for upp"];

pub fn skriv(bok: &str, bibeln: &BTreeMap<String, (BTreeSet<String>, usize)>) -> Result<String, String> {
    let rader = crate::las::rader(bok, (1, 1), (999, 999))?;
    let plan = crate::las::plan(bok);
    let reserv = crate::plats::ur_namn(crate::plats::bokplats::for_bok(bok));
    let takter = regi::regional(bok, regi::takter_ur_plan(bok, rader.clone().into_iter(), true, reserv, &plan));
    let namn = include_str!("../../../bibel/data/bocker.tsv").lines().find(|l| l.starts_with(&format!("{bok}\t"))).and_then(|l| l.split('\t').nth(1)).unwrap_or(bok).to_string();
    let mut md = format!("# Bokprotokoll: {namn} ({bok})\n\nGenererat av `verk bok {bok}` ur verser.tsv, talare_ext.tsv och seriens plan. [ ] = saknas, [x] = finns.\n\n");

    // ── kapitlen ──
    let kroppslig = |h: &H| !matches!(h, H::Vand(..) | H::Plats(_) | H::Min(..));
    let mut kap: BTreeMap<u32, (usize, usize, usize, usize, usize)> = BTreeMap::new(); // verser, med tal, berättande, med kroppslig handling, platsbyten
    for t in &takter {
        let e = kap.entry(t.kap).or_default();
        e.0 += 1;
        if t.delar.iter().any(|d| d.tal) { e.1 += 1; }
        if t.delar.iter().any(|d| !d.tal) { e.2 += 1; }
        if t.handlingar.iter().any(kroppslig) { e.3 += 1; }
        if t.handlingar.iter().any(|h| matches!(h, H::Plats(_))) { e.4 += 1; }
    }
    let sort = |e: &(usize, usize, usize, usize, usize)| -> &'static str {
        let (n, tal, _, kropp, byten) = (e.0 as f32, e.1 as f32, e.2, e.3 as f32, e.4);
        if kropp / n >= 0.15 || byten >= 2 { "berättelse" } else if tal / n >= 0.5 { "tal" } else { "bara text" }
    };
    md.push_str("## Kapitlen\n\n| kap | verser | med tal | med kroppslig handling | platsbyten | sort |\n|---|---|---|---|---|---|\n");
    for (k, e) in &kap { md.push_str(&format!("| {k} | {} | {} | {} | {} | {} |\n", e.0, e.1, e.3, e.4, sort(e))); }
    let antal = |s: &str| kap.values().filter(|e| sort(e) == s).count();
    md.push_str(&format!("\n{} berättelse · {} tal · {} bara text\n\n", antal("berättelse"), antal("tal"), antal("bara text")));

    // ── scener ──
    md.push_str("## Scener (platsbyten)\n\n");
    let platsnamn = |p: &crate::varld::Plats| crate::plats::namn(*p);
    let scener: Vec<String> = takter.iter().flat_map(|t| t.handlingar.iter().filter_map(move |h| if let H::Plats(p) = h { Some(format!("{}:{} {}", t.kap, t.vers, platsnamn(p))) } else { None })).collect();
    md.push_str(&format!("{} scener: {}\n\n", scener.len(), scener.join(" · ")));

    // ── roller ──
    let figurer = seriens_figurer(bok);
    let mut talare: BTreeMap<String, usize> = BTreeMap::new();
    let mut i_bild: BTreeMap<String, usize> = BTreeMap::new();
    for (_, _, d) in &rader { for x in d.iter().filter(|x| x.0 == "tal") { *talare.entry(x.1.clone()).or_default() += 1; } }
    for p in plan.values() { for f in p.figurer.iter().filter(|f| Roll::ur_namn(f).is_some()) { *i_bild.entry(f.clone()).or_default() += 1; } }
    md.push_str("## Roller\n\n| roll | repliker | i bild (verser) | sort | utseende | seriens figur |\n|---|---|---|---|---|---|\n");
    let alla: BTreeSet<String> = talare.keys().chain(i_bild.keys()).cloned().collect();
    for n in &alla {
        let r = Roll::ur_namn(n);
        let (slag, utseende) = match r {
            Some(r) => (format!("{:?}", r.info().slag), if !crate::utseende::har_kropp(r.info().besk) { "– (ingen kropp)".to_string() } else if crate::utseende::utseende_ur(r.info().besk, n).is_some() { "[x]".into() } else { "[ ]".into() }),
            None => ("[ ] ingen roll".into(), "[ ]".into()),
        };
        md.push_str(&format!("| {n} | {} | {} | {slag} | {utseende} | {} |\n", talare.get(n).unwrap_or(&0), i_bild.get(n).unwrap_or(&0), figurer.get(n).map(|s| s.as_str()).unwrap_or("")));
    }
    let utan_roll: Vec<&String> = alla.iter().filter(|n| Roll::ur_namn(n).is_none()).collect();
    md.push_str(&format!("\n{} roller, {} utan roll{}\n\n", alla.len(), utan_roll.len(), if utan_roll.is_empty() { String::new() } else { format!(": {}", utan_roll.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")) }));

    // ── platser ──
    let mut sorter: BTreeMap<String, usize> = BTreeMap::new();
    for p in plan.values() { *sorter.entry(p.plats.clone()).or_default() += 1; }
    md.push_str("## Platser i seriens plan\n\n");
    for (s, n) in &sorter { md.push_str(&format!("- {} {s} ({n} verser){}\n", if regi::serieplats::spelplats(s).is_some() { "[x]" } else { "[ ]" }, regi::serieplats::spelplats(s).map(|p| format!(" → {p}")).unwrap_or_default())); }
    md.push('\n');

    // ── föremål ──
    let mut har: BTreeMap<String, (u32, u32, usize)> = BTreeMap::new();
    let mut namn_utan_roll: BTreeMap<String, (u32, u32, usize)> = BTreeMap::new();
    for t in &takter { if let Some(p) = plan.get(&(t.kap, t.vers)) { for f in p.figurer.iter().filter(|f| Roll::ur_namn(f).is_none()) {
        let e = if ar_namn(f) { namn_utan_roll.entry(f.clone()).or_insert((t.kap, t.vers, 0)) } else { har.entry(grundform(f, bibeln)).or_insert((t.kap, t.vers, 0)) };
        e.2 += 1; } } }
    md.push_str(&format!("## Namn i seriens plan utan roll (person till B1, ort till B2)\n\n{}\n\n", namn_utan_roll.iter().map(|(n, (k, v, c))| format!("[ ] {n} ({k}:{v}, {c} verser)")).collect::<Vec<_>>().join(" · ")));
    md.push_str("## Föremål och djur (seriens plan)\n\n| sak | först | verser här | böcker i Bibeln | ställen i Bibeln | slag | motiv |\n|---|---|---|---|---|---|---|\n");
    for (f, (k, v, n)) in &har {
        let (b, tot) = bibeln.get(f).map(|x| (x.0.len(), x.1)).unwrap_or((1, *n));
        let slag = if b >= 3 || tot >= 10 { "återanvändbar → generator" } else { "unik → recept" };
        md.push_str(&format!("| {f} | {k}:{v} | {n} | {b} | {tot} | {slag} | {} |\n", if crate::recept::motiv_for(f).is_some() { "[x]" } else { "[ ]" }));
    }
    md.push('\n');

    // ── berättande verser utan kroppslig handling ──
    let utan: Vec<String> = takter.iter().filter(|t| t.delar.iter().any(|d| !d.tal) && !t.handlingar.iter().any(kroppslig) && t.med.as_ref().map(|m| !m.is_empty()).unwrap_or(true)).map(|t| format!("{}:{}", t.kap, t.vers)).collect();
    let berattande = takter.iter().filter(|t| t.delar.iter().any(|d| !d.tal)).count();
    md.push_str(&format!("## Berättande verser utan kroppslig handling\n\n{} av {berattande}: {}\n\n", utan.len(), utan.join(" ")));

    // ── svåra ställen ──
    md.push_str("## Svåra ställen\n\n");
    let mut svara = vec![];
    for t in &takter {
        let text: String = t.delar.iter().map(|d| d.text.to_lowercase()).collect::<Vec<_>>().join(" ");
        let mut vad = vec![];
        if regi::dramatik(t) > 0.0 { vad.push("död/våld: två varianter (som texten, och mildare)"); }
        if TECKEN.iter().any(|w| text.contains(w)) { vad.push("tecken: bara det texten beskriver"); }
        if t.delar.iter().any(|d| d.tal && Roll::ur_namn(&d.vem).map(|r| r.info().slag == RollSlag::Rost).unwrap_or(false)) { vad.push("röst utan kropp"); }
        if !vad.is_empty() { svara.push(format!("- {}:{} {}", t.kap, t.vers, vad.join("; "))); }
    }
    md.push_str(&if svara.is_empty() { "inga\n".to_string() } else { svara.join("\n") + "\n" });
    Ok(md)
}
