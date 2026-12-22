//! Probe: hur mycket av Nya testamentet den riktiga regissören (regi::takter_ur) gör till handling.
//! Läser verser.tsv + talare_ext.tsv, delar varje vers med gen/delning.rs, kör regissören bok för bok
//! och räknar verser med handling – berättande böcker och brev var för sig – samt vilka handlingar som används.
//! Skriver ut/tackning.md och en rad per bok med en laddstapel.
#[path = "../gen/delning.rs"]
mod delning;
use spel::regi::{takter_ur, takter_ur_med, H};
use std::collections::{BTreeMap, HashMap};

const BERATTANDE: &[&str] = &["MAT", "MRK", "LUK", "JHN", "ACT", "REV"];
const BREV: &[&str] = &["ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD"];

fn stapel(andel: f32) -> String {
    let n = (andel * 20.0).round() as usize;
    format!("{}{} {:>3.0} %", "█".repeat(n.min(20)), "░".repeat(20 - n.min(20)), andel * 100.0)
}

fn namn(h: &H) -> &'static str {
    match h {
        H::Undan(_) => "en sak tas bort", H::Avmarke(..) => "ett märke tas bort", H::Hojd(..) => "står högt uppe", H::Faller(_) => "faller", H::Himmelsljus(_) => "ljus från himlen", H::Vind(_) => "stormvind", H::Stenar(..) => "kastar sten", H::Skepp(_) => "ett skepp", H::Simmar(_) => "simmar i land", H::Duk(_) => "linneduken", H::Boja(_) => "kedjor", H::Marke(..) => "törnekronan, sidan", H::BarKors(..) => "bär korset", H::Barn(_) => "som barn", H::Uppe(_) => "uppe i trädet", H::Lagg(..) => "en sak läggs ut",
        H::Upptas(_) => "tas upp", H::Dop(..) => "dop", H::Duva(_) => "duvan", H::Stall(..) => "ställer sig", H::Lop(..) => "springer", H::PaVattnet(_) => "på vattnet", H::Goms(_) => "göms", H::Ljus(_) => "ljuset", H::Vanta(_) | H::Paus(_) => "väntar", H::Firas(_) => "firas ner", H::Famn(..) => "famn", H::Stjarna(_) => "stjärnan", H::Skaka(_) => "jorden skakar", H::UtPaVattnet(_) => "ut på vattnet", H::Sjunk(..) => "sjunker",
        H::Anlander(_) => "kommer gående (resa)",
        H::Plats(_) => "Plats", H::KlivI(_) => "KlivI", H::KlivUr(_) => "KlivUr", H::Fard(_) => "Fard", H::Storm(_) => "Storm",
        H::Over(..) => "Over", H::Sova(..) => "Sova", H::Min(..) => "Min", H::GaTill(..) => "GaTill", H::Kom(_) => "Kom",
        H::Vand(..) => "Vand", H::Fly(_) => "Fly", H::Hjord => "Hjord", H::Ande => "Ande", H::Kla(_) => "Kla",
        H::Bryt(_) => "Bryt", H::Visa(_) => "Visa", H::GaBort(_) => "GaBort",
    }
}

fn k_prov(k: u32, v: u32) -> bool { (k * 31 + v) % 53 == 0 }

/// kroppslig = något syns röra sig (inte bara att någon vänder sig mot den som talar)
fn kroppslig(h: &H) -> bool { !matches!(h, H::Plats(_) | H::Vand(..)) }

fn main() {
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").expect("verser.tsv");
    let talare = std::fs::read_to_string("../../bibel/data/talare_ext.tsv").expect("talare_ext.tsv");
    let tal = delning::talare_per_vers(&talare);
    let mut md = String::from("# Täckning: regissören över Nya testamentet\n\nVerser med berättelse (inte bara replik) där regissören ger minst en handling. *Kroppslig* = något mer än plats/vända sig.\n\n| bok | slag | verser m. berättelse | någon handling | kroppslig handling |\n|---|---|---|---|---|\n");
    let mut sum: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    let mut histo: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut utan: HashMap<String, usize> = HashMap::new();
    let mut prov: Vec<String> = vec![];
    let (mut blind_ok, mut blind_n) = (0usize, 0usize);
    let mut blind_ex: Vec<String> = vec![];
    let mut blind_fel: BTreeMap<String, usize> = BTreeMap::new();
    // talarkontroll: regissörens talare (Vand(a, _)) mot talardatan, bara för Jesus (enda rollen som finns i hela NT)
    let (mut ratt, mut fel, mut fel_ex) = (0usize, 0usize, vec![]);
    // exakt: regissörens talare är samma roll som talardatans (Petrus = Petrus, inte bara "inte Jesus")
    let (mut exakt, mut exakt_n, mut exakt_ex) = (0usize, 0usize, vec![]);
    for bok in BERATTANDE.iter().chain(BREV) {
        let slag = if BERATTANDE.contains(bok) { "berättelse" } else { "brev" };
        let mut rader = vec![];
        let mut fort: Option<String> = None;
        for l in verser.lines() {
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() < 4 || c[0] != *bok { continue; }
            let (k, v): (u32, u32) = (c[1].parse().unwrap(), c[2].parse().unwrap());
            let t = tal.get(&(bok.to_string(), k, v)).cloned().unwrap_or_default();
            let nasta = tal.get(&(bok.to_string(), k, v + 1)).map(|n| n.iter().any(|x| t.contains(x))).unwrap_or(false);
            let (delar, f2) = delning::dela(c[3], &t, fort.as_deref(), nasta);
            fort = f2;
            // breven: författarens röst (regi::brev), ordalydelsen oförändrad
            let delar = match spel::regi::brev(bok) { Some(f) => spel::regi::som_brev(f, delar), None => delar };
            rader.push((k, v, delar));
        }
        let blind = takter_ur_med(rader.clone().into_iter(), false);
        let takter = takter_ur(rader.into_iter());
        // subjektsupplösningen ensam (utan talardatan): stämmer den som leder in repliken med datan?
        for t in &blind {
            let vem: Vec<&str> = t.delar.iter().filter(|d| d.tal).map(|d| d.vem.as_str()).collect();
            if let (Some(H::Vand(a, _)), false) = (t.handlingar.iter().find(|x| matches!(x, H::Vand(..))), vem.is_empty()) {
                blind_n += 1; if vem.iter().any(|v| spel::regi::rost(v) == *a || (v.contains(" och ") && v.split(" och ").any(|d| d == a.namn()))) { blind_ok += 1; } else { *blind_fel.entry(format!("{:?} → {}", a, vem[0])).or_default() += 1; if blind_ex.len() < 40 && (t.kap * 7 + t.vers) % 5 == 0 { blind_ex.push(format!("{bok} {}:{} gissade {:?}, data {:?}: {}", t.kap, t.vers, a, vem, t.delar.iter().filter(|d| !d.tal).map(|d| d.text.as_str()).collect::<Vec<_>>().join(" ").chars().take(100).collect::<String>())); } }
            }
        }
        let (mut n, mut nh, mut nk) = (0, 0, 0);
        for (i, t) in takter.iter().enumerate() {
            let ber: String = t.delar.iter().filter(|d| !d.tal).map(|d| d.text.as_str()).collect::<Vec<_>>().join(" ");
            if ber.trim().is_empty() && slag != "brev" { continue; }
            n += 1;
            // första taktens plats är satt av regissören själv, räknas inte
            let h: Vec<&H> = t.handlingar.iter().filter(|h| !(i == 0 && matches!(h, H::Plats(_)))).collect();
            if !h.is_empty() { nh += 1; }
            if h.iter().any(|h| kroppslig(h)) { nk += 1; } else if slag == "berättelse" {
                for w in ber.to_lowercase().split(|c: char| !c.is_alphanumeric()) {
                    if w.len() > 3 && (w.ends_with("ade") || w.ends_with("de") && !w.ends_with("nde") || w.ends_with("te") || w.ends_with("tt")) { *utan.entry(w.to_string()).or_default() += 1; }
                }
            }
            if slag == "berättelse" && (k_prov(t.kap, t.vers)) { prov.push(format!("{bok} {}:{} {:?}\n    {}", t.kap, t.vers, h, ber.chars().take(160).collect::<String>())); }
            let vem: Vec<&str> = t.delar.iter().filter(|d| d.tal).map(|d| d.vem.as_str()).collect();
            if let Some(H::Vand(a, _)) = h.iter().find(|x| matches!(x, H::Vand(..))) { if !vem.is_empty() {
                let jesus_talar = vem.contains(&"Jesus");
                exakt_n += 1;
                if vem.iter().any(|v| spel::regi::rost(v) == *a) { exakt += 1 } else if exakt_ex.len() < 15 { exakt_ex.push(format!("{bok} {}:{} regi {:?}, data {:?}: {}", t.kap, t.vers, a, vem, ber.chars().take(90).collect::<String>())); }
                if (*a == spel::regi::Roll::Jesus) == jesus_talar { ratt += 1 } else { fel += 1; if fel_ex.len() < 12 { fel_ex.push(format!("{bok} {}:{} regi {:?}, data {:?}: {}", t.kap, t.vers, a, vem, ber.chars().take(90).collect::<String>())); } }
            } }
            for x in h { *histo.entry(namn(x)).or_default() += 1; }
        }
        let e = sum.entry(slag).or_default(); e.0 += n; e.1 += nh; e.2 += nk;
        md.push_str(&format!("| {bok} | {slag} | {n} | {nh} ({:.0} %) | {nk} ({:.0} %) |\n", nh as f32 * 100.0 / n.max(1) as f32, nk as f32 * 100.0 / n.max(1) as f32));
        println!("{bok:>4} {slag:<10} kropp {}", stapel(nk as f32 / n.max(1) as f32));
    }
    md.push_str("\n## Summa\n\n```\n");
    for (slag, (n, nh, nk)) in &sum {
        let rad = format!("{slag:<10} handling {}   kroppslig {}   ({n} verser)\n", stapel(*nh as f32 / *n as f32), stapel(*nk as f32 / *n as f32));
        print!("{rad}"); md.push_str(&rad);
    }
    let rad = format!("talare (Jesus/inte Jesus) {}   ({fel} fel av {})\n", stapel(ratt as f32 / (ratt + fel).max(1) as f32), ratt + fel);
    print!("{rad}"); md.push_str(&rad);
    let rad = format!("talare (exakt roll)        {}   ({} fel av {exakt_n})\n", stapel(exakt as f32 / exakt_n.max(1) as f32), exakt_n - exakt);
    print!("{rad}"); md.push_str(&rad);
    let rad = format!("subjekt utan talardata     {}   ({blind_ok} av {blind_n}: hur väl \"han\", namn och rollord löses ensamma)\n", stapel(blind_ok as f32 / blind_n.max(1) as f32));
    print!("{rad}"); md.push_str(&rad);
    md.push_str("```\n\n## Subjektsupplösningen utan talardata: vanligaste förväxlingar\n\n");
    let mut bf: Vec<_> = blind_fel.iter().collect(); bf.sort_by(|a, b| b.1.cmp(a.1));
    for (k, n) in bf.iter().take(25) { md.push_str(&format!("{k} ({n}) · ")); }
    md.push_str("\n\n"); for e in &blind_ex { md.push_str(&format!("- {e}\n")); }
    md.push_str("\n```\n\nFel roll (exakt), exempel:\n\n");
    for e in &exakt_ex { md.push_str(&format!("- {e}\n")); }
    md.push_str("\nFel talare (Jesus/annan), exempel:\n\n");
    for e in &fel_ex { md.push_str(&format!("- {e}\n")); }
    md.push_str("\n## Handlingar som används\n\n");
    let mut hl: Vec<_> = histo.into_iter().collect(); hl.sort_by(|a, b| b.1.cmp(&a.1));
    for (h, n) in &hl { md.push_str(&format!("{h} ({n}) · ")); }
    md.push_str("\n\n## Vanligaste dåtidsord i berättande verser utan kroppslig handling (arbetslista)\n\n");
    let mut ul: Vec<_> = utan.into_iter().collect(); ul.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (w, n) in ul.iter().take(120) { md.push_str(&format!("{w} ({n}) · ")); }
    md.push_str("\n\n## Stickprov (var 53:e vers i berättande böcker) – granska för hand\n\n```\n");
    for p in &prov { md.push_str(p); md.push('\n'); }
    md.push_str("```\n");
    std::fs::create_dir_all("ut").unwrap();
    std::fs::write("ut/tackning.md", md).unwrap();
}
