//! Probe (2026-12-16, "du har missat att byta namn … gå igenom all data för att se om det är något liknande fel"):
//! varje scen i hela Bibeln, utan att rita, med samma regissör som spelet (las::takter → regi::scenens_roller).
//! Fyra slags fel per scen:
//!   dubbel   – samma person två gånger (ett namn är början på ett annat: "Johannes" + "Johannes döparen",
//!              eller persontabellen gör två namn till samma roll i scenen)
//!   utan_stod – en person/grupp i bild som varken texten (berättare, talare) eller seriens plan nämner i scenen
//!   saknas   – planen har en person i bild i versen och texten nämner personen, men regissören ställer inte ut den
//!   jesus_gt – Jesus i bild i GT
//! Skriver ut/granskning/FIGURER.md (antal per bok och slag, exempel som vers + roller – aldrig verstext) och en rad.
//!   cargo run --profile snabb --example granska_figurer [BOK [K:V-K:V]]   (med bok och avsnitt: scen för scen)
use spel::regi::{Roll, RollSlag, Takt, H};
use std::collections::BTreeMap;

fn ord(t: &str) -> Vec<String> { t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect() }
fn nämns(namn: &str, alias: &[&str], text: &[String]) -> bool {
    let mut former: Vec<String> = vec![namn.to_lowercase()]; former.extend(alias.iter().map(|a| a.to_string()));
    // grupper: "Lärjungarna" nämns också som "lärjungar"; ett namn med tillnamn räknas när huvudnamnet står där
    if let Some(f) = namn.split_whitespace().next() { former.push(f.to_lowercase()); }
    former.iter().any(|f| { let w: Vec<&str> = f.split_whitespace().collect(); !w.is_empty() && text.windows(w.len()).any(|x| x.iter().zip(&w).all(|(a, b)| a == b || (b.chars().count() > 5 && a.starts_with(&b.chars().take(b.chars().count() - 2).collect::<String>())))) })
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").expect("verser.tsv");
    let mut bocker: Vec<String> = vec![];
    for l in verser.lines() { let b = l.split('\t').next().unwrap_or(""); if !b.is_empty() && !bocker.iter().any(|x| x == b) { bocker.push(b.to_string()); } }
    let gt_slut = bocker.iter().position(|b| b == "MAT").unwrap_or(bocker.len());
    let visa = a.first().cloned();
    let omr = a.get(1).and_then(|s| { let (f, t) = s.split_once('-').unwrap_or((s, s)); let p = |x: &str| x.split_once(':').and_then(|(k, v)| Some((k.parse::<u32>().ok()?, v.parse::<u32>().ok()?))); Some((p(f)?, p(t)?)) });
    let start = std::time::Instant::now();
    let slag = ["dubbel", "utan_stod", "saknas", "jesus_gt"];
    let mut per_bok: BTreeMap<usize, (String, [usize; 4], usize)> = BTreeMap::new();
    let mut exempel: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut vanligast: BTreeMap<(&str, String), usize> = BTreeMap::new();
    for (bi, bok) in bocker.iter().enumerate() {
        if let Some(v) = &visa { if v != bok { continue; } }
        let (fran, till) = omr.unwrap_or(((0, 0), (u32::MAX, u32::MAX)));
        let Ok(takter) = spel::las::takter(bok, fran, till) else { continue };
        let gt = bi < gt_slut;
        let plan = spel::las::plan(bok);
        let mut n = [0usize; 4];
        let mut scener = 0;
        let mut folkmassor = 0;
        let starter: Vec<usize> = (0..takter.len()).filter(|&k| k == 0 || matches!(takter[k].handlingar.first(), Some(H::Plats(_)))).collect();
        for (si, &k) in starter.iter().enumerate() {
            let slut = starter.get(si + 1).copied().unwrap_or(takter.len());
            let scen: &[Takt] = &takter[k..slut];
            // läst för hand: vilka som är med är redan bestämt
            if scen[0].hand.is_some() { continue; }
            let roller = spel::regi::scenens_roller(&takter, k);
            scener += 1;
            let ref_ = format!("{bok} {}:{}–{}:{}", scen[0].kap, scen[0].vers, scen[scen.len() - 1].kap, scen[scen.len() - 1].vers);
            // med de bokförda undantagen (design/syftar.rs): "filistén" i 1 Sam 17 nämner Goljat
            let text: Vec<String> = scen.iter().flat_map(|t| { let d: Vec<(String, String, String)> = t.delar.iter().map(|d| ((if d.tal { "tal" } else { "ber" }).to_string(), d.vem.clone(), d.text.clone())).collect(); spel::regi::syftar_i(bok, t.kap, t.vers, d).0.into_iter().flat_map(|x| ord(&x.2)).collect::<Vec<_>>() }).collect();
            let talare: Vec<String> = scen.iter().flat_map(|t| t.delar.iter().filter(|d| d.tal).map(|d| d.vem.clone())).collect();
            let i_plan: Vec<String> = scen.iter().flat_map(|t| plan.get(&(t.kap, t.vers)).map(|p| p.figurer.clone()).unwrap_or_default()).collect();
            let i_bild: Vec<Roll> = roller.iter().copied().filter(|r| matches!(r.info().slag, RollSlag::Person | RollSlag::Grupp) && spel::utseende::har_kropp(r.info().besk)).collect();
            if roller.iter().any(|r| r.info().namn == "Folket") { folkmassor += 1; }
            let namn_i_bild: Vec<&str> = i_bild.iter().map(|r| r.info().namn).collect();
            let mut fel: Vec<(usize, String)> = vec![];
            // dubbel
            for x in &i_bild { for y in &i_bild {
                let (xn, yn) = (x.info().namn, y.info().namn);
                if x.info().slag == RollSlag::Person && y.info().slag == RollSlag::Person && xn != yn && yn.starts_with(&format!("{xn} ")) && !yn[xn.len() + 1..].split_whitespace().any(|w| matches!(w, "hustru" | "dotter" | "son" | "söner" | "mor" | "far" | "bror" | "bröder" | "syster" | "reskamrater" | "tjänare" | "tjänarna" | "män" | "folk" | "hus")) { fel.push((0, format!("{xn} + {yn}"))); }
            } }
            for t in scen { for (tn, rn) in &t.namn { if namn_i_bild.contains(&tn.as_str()) && namn_i_bild.contains(&rn.as_str()) { fel.push((0, format!("{tn} = {rn}"))); } } }
            // utan stöd: varken nämnd i scenens text, talare eller i planen
            for r in &i_bild {
                let i = r.info();
                if nämns(i.namn, i.alias, &text) || talare.iter().any(|t| t == i.namn) || i_plan.iter().any(|p| p == i.namn) { continue; }
                if matches!(i.namn, "Folket" | "Mannen" | "Kvinnan") { continue; } // allmänna rollord: regissörens "de", "en man"
                fel.push((1, i.namn.to_string()));
            }
            // saknas: planen har personen i versen och versens text nämner den, men ingen i bild
            for t in scen {
                let Some(p) = plan.get(&(t.kap, t.vers)) else { continue };
                // bara berättarens text: "visa dig för prästen" i en replik ställer ingen präst i bild
                let vt: Vec<String> = t.delar.iter().filter(|d| !d.tal).flat_map(|d| ord(&d.text)).collect();
                for f in &p.figurer {
                    let Some(r) = Roll::ur_namn(f) else { continue };
                    if !matches!(r.info().slag, RollSlag::Person) || !spel::utseende::har_kropp(r.info().besk) { continue; }
                    if gt && f == "Jesus" { continue; }
                    if nämns(f, r.info().alias, &vt) && !i_bild.contains(&r) { fel.push((2, format!("{f} ({}:{})", t.kap, t.vers))); }
                }
            }
            if gt && i_bild.iter().any(|r| r.info().namn == "Jesus") { fel.push((3, "Jesus".into())); }
            fel.sort(); fel.dedup();
            for (s, f) in &fel {
                n[*s] += 1;
                let nyckel = f.split(" (").next().unwrap_or(f).to_string();
                *vanligast.entry((slag[*s], nyckel)).or_default() += 1;
                let e = exempel.entry(slag[*s]).or_default(); if e.len() < 25 { e.push(format!("{ref_}: {f}")); }
            }
            if std::env::var("SPARA").is_ok() { for t in scen { let s = format!("{:?} {:?}", t.handlingar, t.delar.iter().filter(|d| d.tal).map(|d| d.vem.as_str()).collect::<Vec<_>>()); if s.contains(&std::env::var("SPARA").unwrap()) { println!("  {}:{} {s} namn={:?}", t.kap, t.vers, t.namn); } } }
            if visa.is_some() { println!("{ref_} | i bild: {} | {}", namn_i_bild.join(", "), fel.iter().map(|(s, f)| format!("{} {f}", slag[*s])).collect::<Vec<_>>().join("; ")); }
        }
        if std::env::var("FOLK").is_ok() { println!("FOLK {bok} {folkmassor} {scener}"); }
        per_bok.insert(bi, (bok.clone(), n, scener));
    }
    let tot: [usize; 4] = per_bok.values().fold([0; 4], |mut a, (_, n, _)| { for i in 0..4 { a[i] += n[i]; } a });
    let scener: usize = per_bok.values().map(|x| x.2).sum();
    let mut md = format!("# Figurerna i hela Bibeln – granskning\n\nGenererad av `examples/granska_figurer.rs` (samma regissör som spelet, ingen verstext). {scener} scener.\n\n| slag | scener | vad det betyder |\n|---|---|---|\n| dubbel | {} | samma person två gånger i bild |\n| utan_stod | {} | i bild utan att texten eller planen nämner den i scenen |\n| saknas | {} | planen och texten har personen i versen, men den står inte i bild |\n| jesus_gt | {} | Jesus i bild i GT (får aldrig hända) |\n\n## Per bok\n\n| bok | scener | dubbel | utan stöd | saknas | Jesus i GT |\n|---|---|---|---|---|---|\n", tot[0], tot[1], tot[2], tot[3]);
    for (b, n, s) in per_bok.values() { md.push_str(&format!("| {b} | {s} | {} | {} | {} | {} |\n", n[0], n[1], n[2], n[3])); }
    for s in slag {
        let mut v: Vec<_> = vanligast.iter().filter(|((x, _), _)| *x == s).map(|((_, n), c)| (n.clone(), *c)).collect(); v.sort_by(|a, b| b.1.cmp(&a.1));
        md.push_str(&format!("\n## {s}: vanligast\n\n{}\n\nExempel:\n{}\n", v.iter().take(30).map(|(n, c)| format!("{n} ({c})")).collect::<Vec<_>>().join(", "), exempel.get(s).map(|e| e.iter().map(|x| format!("- {x}\n")).collect::<String>()).unwrap_or_default()));
    }
    std::fs::create_dir_all("ut/granskning").unwrap();
    std::fs::write("ut/granskning/FIGURER.md", &md).unwrap();
    // spärrhakar (2026-12-16): dubbletter får inte bli fler (kvar: Matt 17, döparen nämnd men inte där – "nämnd men inte
    // närvarande" är en egen uppgift), Jesus i GT aldrig. Hela Bibeln bara (med en bok räknas inget).
    const TAK_DUBBEL: usize = 0; // 2026-12-17: Matt 17 rättad (den man talar om är inte med), spärrhaken nere på noll
    if visa.is_none() && (tot[0] > TAK_DUBBEL || tot[3] > 0) { println!("FEL: dubbel {} (tak {TAK_DUBBEL}), Jesus i GT {}", tot[0], tot[3]); std::process::exit(1); }
    println!("figurerna: {scener} scener på {:.1} s – dubbel {}, utan stöd {}, saknas {}, Jesus i GT {} → ut/granskning/FIGURER.md", start.elapsed().as_secs_f64(), tot[0], tot[1], tot[2], tot[3]);
}
