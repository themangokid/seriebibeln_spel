#!/usr/bin/env rx
//! gen: probe: varje ord i hela Bibeln – verser.tsv + personer + orter + saker + verbtabellen → ut/ordlista.md, ut/ord_*.tsv, FRAMSTEG.md
// Delar varje vers (gen/delning.rs) och räknar orden i berättelsen och i replikerna för sig.
// Varje ord klassas: funktionsord, person (personregistret), ort, sak (sakregistret), verb (verbtabellen) eller okänt.
// Täckningen räknas per förekomst (hur stor del av det som står som systemet vet vad det är) och per vers
// (hur stor del av de berättande verserna i NT som får en handling ur verbtabellen).
#[path = "delning.rs"] mod delning;
#[path = "../src/verb.rs"] mod verb;
const NT: &[&str] = &["MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV"];
const FUNKTION: &[&str] = &["och", "att", "i", "som", "det", "han", "de", "till", "på", "för", "den", "med", "inte", "av", "är", "så", "honom", "var", "om", "en", "dem", "när", "men", "ska", "jag", "du", "er", "ni", "från", "har", "hade", "vi", "sig", "hans", "ett", "skall", "då", "allt", "alla", "oss", "mig", "dig", "min", "din", "sin", "sina", "sitt", "deras", "hon", "henne", "hennes", "ut", "in", "upp", "ner", "över", "under", "efter", "hos", "vid", "mot", "genom", "utan", "eller", "nu", "också", "än", "här", "där", "vad", "vem", "vilka", "vilken", "vilket", "detta", "dessa", "denna", "denne", "mitt", "mina", "dina", "ditt", "era", "ert", "vår", "våra", "vårt", "kunde", "skulle", "ville", "må", "kan", "vill", "måste", "fick", "får", "blev", "blir", "vara", "varit", "bli", "ha", "haft", "inför", "ifrån", "emot", "sedan", "ty", "eftersom", "medan", "innan", "tills", "även", "ingen", "inget", "inga", "någon", "något", "några", "mycket", "mer", "mest", "hela", "själv", "själva", "samma", "andra", "annan", "annat", "varje", "sådan", "sådant", "sådana", "bara", "redan", "igen", "aldrig", "alltid", "ja", "nej", "se", "si", "o", "ej", "ju", "väl", "dock", "ändå", "liksom", "såsom", "både", "varken", "fram", "bort", "hem", "omkring", "tillbaka", "åt", "två", "tre", "fyra", "fem", "sex", "sju", "tio", "tolv", "hundra", "tusen", "första", "andra", "tredje", "dag", "dagen", "dagar", "dagarna", "år", "tid", "tiden", "stor", "stora", "stort", "liten", "lilla", "god", "goda", "gott", "ond", "onda", "ont", "all", "hos"];
let verser = read("../../bibel/data/verser.tsv")?;
let talare = read("../../bibel/data/talare_ext.tsv")?;
let personer = read("../design/bibel/personer.rs")?;
let regi = read("../design/bibel/regi.rs")?;
let saker = read("../design/bibelord.rs")? + &read("../design/bibel/foremal_lista.rs")?;
let alias: std::collections::HashSet<String> = personer.split("a!(\"").skip(1).filter_map(|s| s.split('"').next()).flat_map(|s| s.split(' ').map(|w| w.to_string()).collect::<Vec<_>>()).collect();
let orter: std::collections::HashSet<String> = regi.split("ORTER").nth(1).unwrap_or("").split('"').skip(1).step_by(2).take(400).map(|s| s.to_lowercase()).collect();
let sakord: std::collections::HashSet<String> = saker.split('"').skip(1).step_by(2).map(|s| s.to_lowercase()).filter(|s| s.len() > 2 && !s.contains(' ')).collect();
let verbform: std::collections::HashSet<String> = verb::VERB.iter().flat_map(|v| v.former.iter().map(|f| f.to_string())).collect();
let mut tal: std::collections::HashMap<(String, u32, u32), Vec<String>> = Default::default();
for r in talare.lines() { let d: Vec<&str> = r.split('\t').collect(); if d.len() > 4 && !d[4].is_empty() { if let (Ok(k), Ok(v)) = (d[1].parse(), d[2].parse()) { tal.entry((d[0].to_string(), k, v)).or_default().push(d[4].to_string()); } } }
#[derive(Default)] struct K { totalt: usize, funktion: usize, person: usize, ort: usize, sak: usize, verb: usize }
let (mut gt, mut nt_ber, mut nt_tal) = (K::default(), K::default(), K::default());
let mut okanda_ber: std::collections::HashMap<String, usize> = Default::default();
let mut namn_okanda: std::collections::HashMap<String, usize> = Default::default();
let (mut ber_verser, mut ber_med_handling) = (0usize, 0usize);
let mut fort: Option<String> = None; let mut forra_bok = String::new();
let mut ordform: std::collections::HashSet<String> = Default::default();
for l in verser.lines() {
    let c: Vec<&str> = l.split('\t').collect();
    if c.len() < 4 { continue; }
    let (bok, k, v): (&str, u32, u32) = (c[0], c[1].parse()?, c[2].parse()?);
    if bok != forra_bok { fort = None; forra_bok = bok.to_string(); }
    let ar_nt = NT.contains(&bok);
    let t = tal.get(&(bok.to_string(), k, v)).cloned().unwrap_or_default();
    let nasta = tal.get(&(bok.to_string(), k, v + 1)).map(|n| n.iter().any(|x| t.contains(x))).unwrap_or(false);
    let (delar, f2) = delning::dela(c[3], &t, fort.as_deref(), nasta);
    fort = f2;
    let mut vers_har_ber = false; let mut vers_handling = false;
    for (typ, _, text) in &delar {
        let kat = if !ar_nt { &mut gt } else if typ == "tal" { &mut nt_tal } else { &mut nt_ber };
        let ord: Vec<&str> = text.split(|ch: char| !ch.is_alphanumeric() && ch != '-').filter(|w| !w.is_empty()).collect();
        for (i, w) in ord.iter().enumerate() {
            let lw = w.to_lowercase();
            ordform.insert(lw.clone());
            kat.totalt += 1;
            let stor = w.chars().next().map(|ch| ch.is_uppercase()).unwrap_or(false) && i > 0;
            if FUNKTION.contains(&lw.as_str()) { kat.funktion += 1; }
            else if alias.contains(&lw) { kat.person += 1; }
            else if orter.contains(&lw) { kat.ort += 1; }
            else if verbform.contains(&lw) { kat.verb += 1; if typ == "ber" && ar_nt { vers_handling = true; } }
            else if sakord.contains(&lw) { kat.sak += 1; }
            else if typ == "ber" && ar_nt { if stor { *namn_okanda.entry(w.to_string()).or_default() += 1; } else { *okanda_ber.entry(lw).or_default() += 1; } }
        }
        if typ == "ber" && ar_nt && ord.len() > 2 { vers_har_ber = true; }
    }
    if vers_har_ber { ber_verser += 1; if vers_handling { ber_med_handling += 1; } }
}
let stapel = |andel: f32| { let n = (andel * 20.0).round() as usize; format!("{}{} {:>3.0} %", "█".repeat(n), "░".repeat(20 - n.min(20)), andel * 100.0) };
let rad_k = |namn: &str, k: &K| format!("| {namn} | {} | {:.0} % | {:.1} % | {:.1} % | {:.1} % | {:.1} % | {} |\n", k.totalt, k.funktion as f32 * 100.0 / k.totalt as f32, k.person as f32 * 100.0 / k.totalt as f32, k.ort as f32 * 100.0 / k.totalt as f32, k.sak as f32 * 100.0 / k.totalt as f32, k.verb as f32 * 100.0 / k.totalt as f32, stapel((k.funktion + k.person + k.ort + k.sak + k.verb) as f32 / k.totalt as f32));
let mut md = format!("# Varje ord i Bibeln\n\n{} olika ordformer i hela Bibeln.\n\n| del | ord | funktionsord | personer | orter | saker | verb (tabellen) | känt totalt |\n|---|---|---|---|---|---|---|---|\n", ordform.len());
md.push_str(&rad_k("GT (allt)", &gt)); md.push_str(&rad_k("NT berättelse", &nt_ber)); md.push_str(&rad_k("NT repliker", &nt_tal));
let tackning = ber_med_handling as f32 / ber_verser as f32;
md.push_str(&format!("\n**NT: berättande verser med handling ur verbtabellen: {ber_med_handling} av {ber_verser}** {}\n\n", stapel(tackning)));
let mut ok: Vec<(String, usize)> = okanda_ber.into_iter().collect(); ok.sort_by(|a, b| b.1.cmp(&a.1));
md.push_str("## Okända ord i NT:s berättelse (vanligast först)\n\n");
for (w, n) in ok.iter().take(150) { md.push_str(&format!("{w} {n} · ")); }
let mut nk: Vec<(String, usize)> = namn_okanda.into_iter().collect(); nk.sort_by(|a, b| b.1.cmp(&a.1));
md.push_str("\n\n## Namn i NT:s berättelse som inte finns i person- eller ortregistret\n\n");
for (w, n) in nk.iter().take(120) { md.push_str(&format!("{w} {n} · ")); }
md.push('\n');
std::fs::create_dir_all("ut")?;
write("ut/ordlista.md", &md)?;
write("ut/ord_okanda_nt.tsv", &ok.iter().map(|(w, n)| format!("{w}\t{n}\n")).collect::<String>())?;
write("ut/ord_namn_nt.tsv", &nk.iter().map(|(w, n)| format!("{w}\t{n}\n")).collect::<String>())?;
println!("{} ordformer · NT berättelse känt {:.0} % · NT-verser med handling {} av {} ({:.0} %) · verbtabellen {} verb, {} former",
    ordform.len(), (nt_ber.funktion + nt_ber.person + nt_ber.ort + nt_ber.sak + nt_ber.verb) as f32 * 100.0 / nt_ber.totalt as f32, ber_med_handling, ber_verser, tackning * 100.0, verb::VERB.len(), verbform.len());
