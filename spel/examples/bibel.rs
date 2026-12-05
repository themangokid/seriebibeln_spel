//! Probe: hela Bibeln genom kedjan – var går det sönder? Bok för bok, kapitel för kapitel:
//! regissören (fångar panik per kapitel), Jesus i GT (ska vara 0), talare utan roll, platser, och fysiken
//! (de första takterna i varje bok spelas några sekunder). Skriver ut/bibel_prov.md; exit 1 vid panik.
#[path = "../gen/delning.rs"]
mod delning;
use spel::regi::{Roll, Takt, H};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    std::panic::set_hook(Box::new(|_| {})); // paniken räknas, inte skrivs ut
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").expect("verser.tsv");
    let talare = std::fs::read_to_string("../../bibel/data/talare_ext.tsv").expect("talare_ext.tsv");
    let tal = delning::talare_per_vers(&talare);
    let mut bocker: Vec<String> = vec![];
    for l in verser.lines() { let b = l.split('\t').next().unwrap_or(""); if !b.is_empty() && bocker.last().map(|x| x != b).unwrap_or(true) && !bocker.iter().any(|x| x == b) { bocker.push(b.to_string()); } }
    let gt_slut = bocker.iter().position(|b| b == "MAT").unwrap_or(bocker.len());
    let start = std::time::Instant::now();
    let mut md = String::from("# Hela Bibeln genom kedjan\n\n| bok | kapitel | takter | panik regi | panik fysik | Jesus i GT | talare utan roll | vanligaste plats |\n|---|---|---|---|---|---|---|---|\n");
    let (mut tot_panik, mut tot_fysik, mut tot_jesus, mut tot_takter) = (0, 0, 0, 0);
    let mut utan_roll: BTreeMap<String, usize> = BTreeMap::new();
    let mut fel_ex: Vec<String> = vec![];
    for (bi, bok) in bocker.iter().enumerate() {
        let gt = bi < gt_slut;
        // seriens plan för boken (plats och vilka som är i bild per vers)
        let plan_bok = spel::las::plan(bok);
        // raderna: samma delning som spelet (berättelse/replik, ordalydelsen orörd)
        let mut per_kap: BTreeMap<u32, Vec<(u32, u32, Vec<(String, String, String)>)>> = BTreeMap::new();
        let mut fort: Option<String> = None;
        for l in verser.lines() {
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() < 4 || c[0] != bok { continue; }
            let (k, v): (u32, u32) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
            let t = tal.get(&(bok.to_string(), k, v)).cloned().unwrap_or_default();
            let nasta = tal.get(&(bok.to_string(), k, v + 1)).map(|n| n.iter().any(|x| t.contains(x))).unwrap_or(false);
            let (mut delar, f2) = delning::dela(c[3], &t, fort.as_deref(), nasta);
            for d in &mut delar { d.1 = spel::plats::bokplats::talare(bok, &d.1).to_string(); }
            fort = f2;
            let delar = match spel::regi::brev(bok) { Some(f) => spel::regi::som_brev(f, delar), None => delar };
            per_kap.entry(k).or_default().push((k, v, delar));
        }
        let (mut panik, mut jesus, mut n_takter) = (0, 0, 0);
        let mut platser: BTreeMap<String, usize> = BTreeMap::new();
        let mut forsta: Vec<Takt> = vec![];
        for (k, rader) in &per_kap {
            for (_, _, d) in rader { for x in d { if x.0 == "tal" && !x.1.is_empty() && Roll::ur_namn(&x.1).is_none() { *utan_roll.entry(x.1.clone()).or_default() += 1; } } }
            let reserv = spel::plats::ur_namn(spel::plats::bokplats::for_bok(bok));
            let plan = &plan_bok;
            match catch_unwind(AssertUnwindSafe(|| spel::regi::takter_ur_plan(rader.clone().into_iter(), true, reserv, plan))) {
                Ok(takter) => {
                    n_takter += takter.len();
                    for t in &takter { for h in &t.handlingar { if let H::Plats(p) = h { *platser.entry(format!("{p:?}")).or_default() += 1; } } }
                    if gt { let j = takter.iter().filter(|t| format!("{:?}", t.handlingar).contains("Jesus")).count(); if j > 0 && fel_ex.len() < 40 { let t = takter.iter().find(|t| format!("{:?}", t.handlingar).contains("Jesus")).unwrap(); fel_ex.push(format!("{bok} {k}:{}: Jesus i {j} takter – {:?} | {}", t.vers, t.handlingar, t.delar.iter().map(|d| d.text.as_str()).collect::<String>().chars().take(90).collect::<String>())); } jesus += j; }
                    if forsta.is_empty() { forsta = takter.into_iter().take(3).collect(); }
                }
                Err(e) => { panik += 1; let m = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(); if fel_ex.len() < 40 { fel_ex.push(format!("{bok} {k}: regissören panik: {}", m.chars().take(100).collect::<String>())); } }
            }
        }
        // fysiken: bokens första takter spelas fyra sekunder
        let mut fysik = 0;
        if !forsta.is_empty() {
            let r = catch_unwind(AssertUnwindSafe(|| { let mut s = spel::Spel::med_takter(1280.0, 720.0, forsta.clone()); for _ in 0..240 { s.tick(spel::DT, false); } let _ = s.rita(spel::DT).len(); }));
            if let Err(e) = r { fysik = 1; let m = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(); fel_ex.push(format!("{bok}: fysiken panik: {}", m.chars().take(100).collect::<String>())); }
        }
        let vanligast = platser.iter().max_by_key(|x| x.1).map(|x| format!("{} ({})", x.0, x.1)).unwrap_or("–".into());
        let utan = per_kap.values().flatten().flat_map(|r| r.2.iter()).filter(|x| x.0 == "tal" && !x.1.is_empty() && Roll::ur_namn(&x.1).is_none()).count();
        md.push_str(&format!("| {bok} | {} | {n_takter} | {panik} | {fysik} | {} | {utan} | {vanligast} |\n", per_kap.len(), if gt { jesus.to_string() } else { "–".into() }));
        tot_panik += panik; tot_fysik += fysik; tot_jesus += jesus; tot_takter += n_takter;
    }
    let mut topp: Vec<_> = utan_roll.into_iter().collect(); topp.sort_by(|a, b| b.1.cmp(&a.1));
    md.push_str(&format!("\n**Talare utan roll (vanligast):** {}\n\n**Exempel på fel:**\n{}\n", topp.iter().take(25).map(|x| format!("{} ({})", x.0, x.1)).collect::<Vec<_>>().join(", "), fel_ex.iter().map(|f| format!("- {f}\n")).collect::<String>()));
    std::fs::write("ut/bibel_prov.md", &md).unwrap();
    println!("{} böcker, {tot_takter} takter på {:.1} s: panik i regin {tot_panik}, i fysiken {tot_fysik}, Jesus i GT {tot_jesus}, talare utan roll {} namn → ut/bibel_prov.md", bocker.len(), start.elapsed().as_secs_f64(), topp.len());
    for f in fel_ex.iter().take(12) { println!("  {f}"); }
    if tot_panik + tot_fysik > 0 { std::process::exit(1); }
}
