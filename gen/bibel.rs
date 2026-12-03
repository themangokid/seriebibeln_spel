#!/usr/bin/env rx
//! gen: table: Bibeln ur USX (huvudkälla) med kontroll mot TeX-källan och den satta PDF:en — bibel/kalla/{usx,tex} + data/kontroll_pdf.tsv → bibel/data/{verser,tillagt,rubriker,noter,bocker}.tsv
//! use: re
---
[dependencies]
quick-xml = "0.37"
---
// Regel: källan ändras aldrig. Vi läser, normaliserar bara blanksteg, och jämför tre oberoende källor ord för ord.
use quick_xml::events::Event;
use quick_xml::Reader;

#[derive(Default, Clone)]
struct Vers { bok: String, kap: u32, vers: u32, text: String, tillagt: Vec<(usize, usize)>, rubrik: Vec<String>, noter: Vec<(String, String)> }
let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");

// ---------- 1. USX ----------
let mut bocker: Vec<(String, String, String)> = Vec::new(); // (kod, namn, förkortning)
let mut verser: Vec<Vers> = Vec::new();
let mut filer: Vec<PathBuf> = ls("../bibel/kalla/usx")?.into_iter().filter(|p| p.ext() == "usx").collect();
// kanonisk ordning ur books.tex-ordningen i USX-kodlistan
const ORDNING: &[&str] = &["GEN","EXO","LEV","NUM","DEU","JOS","JDG","RUT","1SA","2SA","1KI","2KI","1CH","2CH","EZR","NEH","EST","JOB","PSA","PRO","ECC","SNG","ISA","JER","LAM","EZK","DAN","HOS","JOL","AMO","OBA","JON","MIC","NAM","HAB","ZEP","HAG","ZEC","MAL","MAT","MRK","LUK","JHN","ACT","ROM","1CO","2CO","GAL","EPH","PHP","COL","1TH","2TH","1TI","2TI","TIT","PHM","HEB","JAS","1PE","2PE","1JN","2JN","3JN","JUD","REV"];
filer.sort_by_key(|p| ORDNING.iter().position(|k| *k == p.stem()).unwrap_or(999));
check_eq!(filer.len(), 66);
for f in &filer {
    let kod = f.stem();
    let xml = read(f)?;
    let mut r = Reader::from_str(&xml);
    r.config_mut().trim_text(false);
    let (mut namn, mut fork) = (String::new(), String::new());
    let mut stil_stack: Vec<String> = Vec::new();   // para/char-stilar
    let mut i_not = 0usize;                          // djup inne i <note>
    let mut not_typ = String::new();
    let mut not_text = String::new();
    let mut kap = 0u32;
    let mut aktiv: Option<Vers> = None;
    let mut vantande_rubrik: Vec<String> = Vec::new();
    let mut rubrik_buf = String::new();
    let mut tillagt_start: Option<usize> = None;
    loop {
        match r.read_event()? {
            Event::Start(e) | Event::Empty(e) if false => { let _ = e; }
            Event::Start(e) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let stil = e.attributes().flatten().find(|a| a.key.as_ref() == b"style").map(|a| String::from_utf8_lossy(&a.value).to_string()).unwrap_or_default();
                if tag == "note" { i_not += 1; if i_not == 1 { not_typ = stil.clone(); not_text.clear(); } }
                if tag == "char" && stil == "bk" && i_not == 0 { if let Some(v) = &aktiv { tillagt_start = Some(norm(&v.text).len()); } }
                stil_stack.push(format!("{tag}:{stil}"));
            }
            Event::Empty(e) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let attr = |k: &[u8]| e.attributes().flatten().find(|a| a.key.as_ref() == k).map(|a| String::from_utf8_lossy(&a.value).to_string());
                match tag.as_str() {
                    "chapter" => if let Some(n) = attr(b"number") { kap = n.parse()?; },
                    "verse" => {
                        if let Some(n) = attr(b"number") {
                            if let Some(v) = aktiv.take() { verser.push(v); }
                            aktiv = Some(Vers { bok: kod.clone(), kap, vers: n.parse()?, rubrik: std::mem::take(&mut vantande_rubrik), ..Default::default() });
                        } else if attr(b"eid").is_some() {
                            if let Some(v) = aktiv.take() { verser.push(v); }
                        }
                    }
                    _ => {}
                }
            }
            Event::End(e) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let topp = stil_stack.pop().unwrap_or_default();
                if tag == "note" { i_not -= 1; if i_not == 0 { if let Some(v) = aktiv.as_mut() { v.noter.push((not_typ.clone(), norm(&not_text))); } } }
                if topp == "char:bk" && i_not == 0 { if let (Some(s), Some(v)) = (tillagt_start.take(), aktiv.as_mut()) { let t = norm(&v.text); v.tillagt.push((s, t.len())); } }
                if topp == "para:s" { vantande_rubrik.push(norm(&rubrik_buf)); rubrik_buf.clear(); }
                if topp == "para:toc1" { namn = norm(&namn); }
            }
            Event::Text(t) => {
                let s = t.unescape()?.to_string();
                let topp = stil_stack.last().cloned().unwrap_or_default();
                if i_not > 0 {
                    // i hänvisningar: bara själva referenserna (xt), inte "1:1 "-ankaret (xo); i fotnoter: fq + ft
                    if !stil_stack.iter().any(|s| s == "char:xo" || s == "char:fr") { not_text.push_str(&s); }
                } else if topp == "para:toc1" { namn.push_str(&s); }
                else if topp == "para:toc3" { fork.push_str(&s); }
                else if topp == "para:s" { rubrik_buf.push_str(&s); }
                else if let Some(v) = aktiv.as_mut() {
                    // mellanslag mellan delar bevaras; normaliseras när versen är klar
                    if !v.text.is_empty() || !s.trim().is_empty() { v.text.push_str(&s); }
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if let Some(v) = aktiv.take() { verser.push(v); }
    bocker.push((kod.clone(), norm(&namn), norm(&fork)));
}
for v in verser.iter_mut() { v.text = norm(&v.text); }

// ---------- 2. TeX-källan (srb_bibeln/usx/BOK/chNNN.txt) ----------
let xref = re(r"\\srbxref\{[^}]*\}");
let note = re(r"\\srbnote\{(?:[^{}]|\{[^{}]*\})*\}");
let farg = re(r"\\textcolor\{addedtext\}\{([^}]*)\}");
let sec = re(r"\\sechead\{[^}]*\}");
let vnr = re(r"\\versenumber\{(\d+)\}~?");
let mut tex: HashMap<(String, u32, u32), String> = HashMap::new();
for (kod, _, _) in &bocker {
    for fil in ls(format!("../bibel/kalla/tex/{kod}"))? {
        let Some(k) = fil.stem().strip_prefix("ch").and_then(|s| s.parse::<u32>().ok()) else { continue };
        let t = read(&fil)?;
        let t = sec.replace_all(&t, ""); let t = xref.replace_all(&t, ""); let t = note.replace_all(&t, ""); let t = farg.replace_all(&t, "$1");
        let t = t.replace("\\,", "\u{202f}").replace('~', " ");
        let mut delar: Vec<(u32, String)> = vec![(1, String::new())];
        let mut sist = 0;
        for c in vnr.captures_iter(&t) { let m = c.get(0).unwrap(); delar.last_mut().unwrap().1 = t[sist..m.start()].to_string(); delar.push((c[1].parse()?, String::new())); sist = m.end(); }
        delar.last_mut().unwrap().1 = t[sist..].to_string();
        for (v, s) in delar { tex.insert((kod.clone(), k, v), norm(&s)); }
    }
}

// ---------- 3. jämför ----------
let ordlista = |s: &str| s.replace('\u{202f}', " ").replace('\u{a0}', " ").split_whitespace().map(|w| w.to_string()).collect::<Vec<_>>();
let mut olika_tex = Vec::new();
for v in &verser { match tex.get(&(v.bok.clone(), v.kap, v.vers)) { Some(t) if ordlista(t) == ordlista(&v.text) => {}, Some(t) => olika_tex.push(format!("{} {}:{}\n    USX: {}\n    TeX: {}", v.bok, v.kap, v.vers, v.text, t)), None => olika_tex.push(format!("{} {}:{} saknas i TeX", v.bok, v.kap, v.vers)) } }
let extra_tex = tex.len() as i64 - verser.len() as i64;
// PDF: boknamn -> kod via toc1-namn
let namn_till_kod: HashMap<String, String> = bocker.iter().map(|(k, n, _)| (n.clone(), k.clone())).collect();
let mut pdf: HashMap<(String, u32, u32), String> = HashMap::new();
if exists("../bibel/data/kontroll_pdf.tsv") {
    // PDF-titlarna ("Matteusevangeliet") skiljer sig från USX-namnen: koppla via kanonisk ordning
    let mut sedda: Vec<String> = Vec::new();
    for l in lines("../bibel/data/kontroll_pdf.tsv")? { let f: Vec<&str> = l.splitn(4, '\t').collect(); if f.len() == 4 {
        if sedda.last().map(|s| s != f[0]).unwrap_or(true) { sedda.push(f[0].to_string()); }
        let k = ORDNING[sedda.len() - 1].to_string();
        pdf.insert((k, f[1].parse()?, f[2].parse()?), f[3].to_string());
    } }
    let _ = &namn_till_kod;
}
// PDF: avstavning vid radslut och typografiska tecken kan skilja; jämför ord utan skiljetecken och bindestreck
// bokstavsföljden utan mellanrum: kapitäler ("H ERREN") och avstavning påverkar inte
let platt = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
let mut olika_pdf = Vec::new();
for v in &verser { match pdf.get(&(v.bok.clone(), v.kap, v.vers)) { Some(t) if platt(t) == platt(&v.text) => {}, Some(t) => olika_pdf.push(format!("{} {}:{}\n    USX: {}\n    PDF: {}", v.bok, v.kap, v.vers, v.text, t)), None => olika_pdf.push(format!("{} {}:{} saknas i PDF", v.bok, v.kap, v.vers)) } }

// ---------- 4. skriv data (ingen JSON: tabbseparerat, en rad per post) ----------
mkdir("../bibel/data")?;
write("../bibel/data/bocker.tsv", bocker.iter().map(|(k, n, f)| format!("{k}\t{n}\t{f}")).collect::<Vec<_>>().join("\n") + "\n")?;
write("../bibel/data/verser.tsv", verser.iter().map(|v| format!("{}\t{}\t{}\t{}", v.bok, v.kap, v.vers, v.text)).collect::<Vec<_>>().join("\n") + "\n")?;
write("../bibel/data/tillagt.tsv", verser.iter().filter(|v| !v.tillagt.is_empty()).map(|v| format!("{}\t{}\t{}\t{}", v.bok, v.kap, v.vers, v.tillagt.iter().map(|(a, b)| format!("{a}-{b}")).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join("\n") + "\n")?;
write("../bibel/data/rubriker.tsv", verser.iter().flat_map(|v| v.rubrik.iter().map(move |r| format!("{}\t{}\t{}\t{}", v.bok, v.kap, v.vers, r))).collect::<Vec<_>>().join("\n") + "\n")?;
write("../bibel/data/noter.tsv", verser.iter().flat_map(|v| v.noter.iter().map(move |(t, n)| format!("{}\t{}\t{}\t{}\t{}", v.bok, v.kap, v.vers, if t == "x" { "hänvisning" } else { "fotnot" }, n))).collect::<Vec<_>>().join("\n") + "\n")?;
write("../bibel/data/kontroll.txt", format!("USX mot TeX: {} olika\n{}\n\nUSX mot PDF: {} olika\n{}\n", olika_tex.len(), olika_tex.join("\n"), olika_pdf.len(), olika_pdf.join("\n")))?;

let kapitel: HashSet<(String, u32)> = verser.iter().map(|v| (v.bok.clone(), v.kap)).collect();
let ord: usize = verser.iter().map(|v| v.text.split_whitespace().count()).sum();
let tillagda: usize = verser.iter().map(|v| v.tillagt.len()).sum();
let mut luckor = 0; for w in verser.windows(2) { if w[0].bok == w[1].bok && w[0].kap == w[1].kap && w[1].vers != w[0].vers + 1 { luckor += 1; } }
println!("USX: {} böcker, {} kapitel, {} verser, {} ord, {} tillagda ordgrupper, {} rubriker, {} noter", bocker.len(), kapitel.len(), verser.len(), ord, tillagda, verser.iter().map(|v| v.rubrik.len()).sum::<usize>(), verser.iter().map(|v| v.noter.len()).sum::<usize>());
println!("TeX: {} verser ({:+} mot USX), olika ordalydelse: {}", tex.len(), extra_tex, olika_tex.len());
println!("PDF: {} verser, olika bokstavsföljd: {}", pdf.len(), olika_pdf.len());
check_eq!(pdf.len(), 31170);
for d in olika_tex.iter().take(3) { println!("  {d}"); }
for d in olika_pdf.iter().take(5) { println!("  {d}"); }
check_eq!(bocker.len(), 66);
check_eq!(kapitel.len(), 1189);
check_eq!(verser.len(), 31170);
check_eq!(luckor, 0);
check!(verser.iter().all(|v| !v.text.is_empty()), "tom vers");
check!(olika_tex.is_empty(), "USX och TeX skiljer sig i {} verser (se data/kontroll.txt)", olika_tex.len());
checks_done();
