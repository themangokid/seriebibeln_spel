//! Probe: vilken plats varje berättande vers i NT utspelar sig på, ur platstabellen (design/platser.rs).
//! En plats gäller tills texten nämner en ny; ett nytt kapitel börjar utan känd plats.
use spel::plats::{plats_i, PLATSER};
use std::collections::{BTreeMap, HashMap};
#[path = "../gen/delning.rs"]
mod delning;
const BOCKER: &[&str] = &["MAT", "MRK", "LUK", "JHN", "ACT", "REV"];
fn stapel(a: f32) -> String { let n = ((a * 20.0).round() as usize).min(20); format!("{}{} {:>3.0} %", "█".repeat(n), "░".repeat(20 - n), a * 100.0) }
fn main() {
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").unwrap();
    let mut tal: HashMap<(String, u32, u32), Vec<String>> = HashMap::new();
    for r in std::fs::read_to_string("../../bibel/data/talare_ext.tsv").unwrap().lines().skip(1) { let d: Vec<&str> = r.split('\t').collect(); if d.len() > 4 && !d[4].is_empty() { if let (Ok(k), Ok(v)) = (d[1].parse(), d[2].parse()) { tal.entry((d[0].to_string(), k, v)).or_default().push(d[4].to_string()); } } }
    let mut per_typ: BTreeMap<&str, usize> = BTreeMap::new();
    let mut md = String::from("# Platser i NT:s berättande böcker\n\n```\n");
    let (mut alla, mut kanda) = (0, 0);
    let mut byten = vec![];
    for bok in BOCKER {
        let (mut n, mut k, mut nu, mut kap) = (0, 0, None::<usize>, 0);
        let mut fort: Option<String> = None;
        for l in verser.lines() {
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() < 4 || c[0] != *bok { continue; }
            let kk: u32 = c[1].parse().unwrap();
            if kk != kap { kap = kk; nu = None; }
            let vv: u32 = c[2].parse().unwrap();
            let t = tal.get(&(bok.to_string(), kk, vv)).cloned().unwrap_or_default();
            let nasta = tal.get(&(bok.to_string(), kk, vv + 1)).map(|x| x.iter().any(|y| t.contains(y))).unwrap_or(false);
            let (delar, f2) = delning::dela(c[3], &t, fort.as_deref(), nasta); fort = f2;
            let ber: String = delar.iter().filter(|d| d.0 == "ber").map(|d| d.2.as_str()).collect::<Vec<_>>().join(" ");
            if let Some(p) = plats_i(&ber) { if nu != Some(p) && byten.len() < 40 && *bok == "MRK" { byten.push(format!("{bok} {}:{} → {}: {}", c[1], c[2], PLATSER[p].namn, c[3].chars().take(80).collect::<String>())); } nu = Some(p); }
            n += 1; if let Some(p) = nu { k += 1; *per_typ.entry(PLATSER[p].namn).or_default() += 1; }
        }
        let rad = format!("{bok:>4} plats känd {}  ({n} verser)\n", stapel(k as f32 / n as f32));
        print!("{rad}"); md.push_str(&rad);
        alla += n; kanda += k;
    }
    let rad = format!("alla plats känd {}  ({alla} verser)\n", stapel(kanda as f32 / alla as f32));
    print!("{rad}"); md.push_str(&rad);
    md.push_str("```\n\n## Verser per platstyp\n\n");
    let mut v: Vec<_> = per_typ.into_iter().collect(); v.sort_by(|a, b| b.1.cmp(&a.1));
    for (t, n) in &v { md.push_str(&format!("{t} ({n}) · ")); }
    md.push_str("\n\n## Platsbyten i Markus (de första 40) – granska för hand\n\n");
    for b in &byten { md.push_str(&format!("- {b}\n")); }
    std::fs::write("ut/platser.md", md).unwrap();
}
