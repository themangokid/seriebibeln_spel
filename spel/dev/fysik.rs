#!/usr/bin/env rx
//! Fysikprov för hela böcker i rotation: `rx dev/fysik.rs [N] [BOK …]` kör `kor … BOK alla` för N böcker
//! (de som aldrig provats eller provades med äldre kod först, sedan de äldsta) och skriver ut/fysik_bocker.tsv:
//! bok, datum, kodens hash, takter, fel, sekunder, första felet. En rad skrivs efter varje bok (avbrott tappar inget).
//! Fel och krascher fäller inte körningen: de står i tabellen och i FRAMSTEG.md (en krasch som "krasch" + sista raden).
use std::collections::BTreeMap;
let a = args();
let n: usize = a.get(0).and_then(|x| x.parse().ok()).unwrap_or(4);
let valda: Vec<String> = a.iter().skip(1).cloned().collect();
need_file("target/snabb/kor")?;
// kodens hash: samma kod + samma bok = samma resultat, så en bok behöver bara provas om när koden ändrats
let kod = {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut filer: Vec<String> = glob("src/**/*.rs")?.into_iter().chain(glob("design/*.rs")?).map(|p| p.s()).collect();
    filer.sort();
    for f in &filer { f.hash(&mut h); read(f)?.hash(&mut h); }
    format!("{:08x}", h.finish() as u32)
};
let bocker: Vec<String> = read("../../bibel/data/bocker.tsv")?.lines().filter_map(|l| l.split('\t').next()).map(String::from).collect();
let fil = "ut/fysik_bocker.tsv";
let rubrik = "bok\tdatum\tkod\ttakter\tfel\tsekunder\tforsta_fel\tfeltyper";
let mut tab: BTreeMap<String, Vec<String>> = read(fil).unwrap_or_default().lines().skip(1)
    .map(|l| l.split('\t').map(String::from).collect::<Vec<_>>()).filter(|c| c.len() >= 6).map(|c| (c[0].clone(), c)).collect();
// ordning: aldrig provad → provad med äldre kod → äldst datum
let mut ko: Vec<String> = if valda.is_empty() { bocker.clone() } else { valda.clone() };
ko.sort_by_key(|b| match tab.get(b) { None => (0, String::new()), Some(c) if c[2] != kod => (1, c[1].clone()), Some(c) => (2, c[1].clone()) });
let antal = if valda.is_empty() { n } else { ko.len() };
let idag = sh("date '+%F %H:%M'")?.trim().to_string();
let skriv = |tab: &BTreeMap<String, Vec<String>>| -> Result<()> {
    let mut s = format!("{rubrik}\n");
    for b in &bocker { if let Some(c) = tab.get(b) { s.push_str(&c.join("\t")); s.push('\n'); } }
    write(fil, &s)
};
let mut summa_fel = 0;
for bok in ko.into_iter().take(antal) {
    let t = std::time::Instant::now();
    let (kodut, ut, fel) = sh_full(&format!("./target/snabb/kor /tmp/spel 90 {bok} alla"))?;
    // en krasch blir en rad i tabellen (inte ett fel här: rx skulle då lägga tillbaka tabellen och allt provat gå förlorat)
    let krasch = if kodut != 0 { fel.lines().filter(|l| !l.trim().is_empty()).last().unwrap_or("krasch").replace('\t', " ") } else { String::new() };
    let takter = ut.lines().find(|l| l.contains(" takter")).and_then(|l| l.split(", ").find(|x| x.ends_with(" takter")).map(|x| x.trim_end_matches(" takter").trim().to_string())).unwrap_or("?".into());
    let antal_fel = if krasch.is_empty() { ut.lines().find_map(|l| l.strip_prefix("fel: ")).unwrap_or("?").trim().to_string() } else { "krasch".into() };
    let forsta = if !krasch.is_empty() { krasch.clone() } else { ut.lines().find(|l| l.trim_start().starts_with("FEL ")).map(|l| l.trim().trim_start_matches("FEL ").to_string()).unwrap_or_default() };
    let sek = format!("{:.0}", t.elapsed().as_secs_f64());
    println!("{bok:<4} {takter:>5} takter  {antal_fel:>3} fel  {sek:>4} s  {forsta}");
    summa_fel += antal_fel.parse::<usize>().unwrap_or(0);
    let typer = ut.lines().find_map(|l| l.strip_prefix("feltyper: ")).unwrap_or("").replace('\t', " ");
    tab.insert(bok.clone(), vec![bok, idag.clone(), kod.clone(), takter, antal_fel, sek, forsta, typer]);
    skriv(&tab)?;
}
let provade = tab.len();
let utan = tab.values().filter(|c| c[4] == "0").count();
let aktuella = tab.values().filter(|c| c[2] == kod).count();
println!("{provade}/66 böcker provade, {utan} utan fel, {aktuella} med dagens kod; denna körning {summa_fel} fel");
