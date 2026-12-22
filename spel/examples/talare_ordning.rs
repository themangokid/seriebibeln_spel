//! Repliker där inledningen i texten ("Samuel sa:", "ropade HERRENS ängel") nämner en annan av versens talare än den som får
//! bubblan (2026-12-22, 1 Mos 22:11: ordningen var omkastad i talardatan). Ingen verstext, bara namnen.
fn main() {
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").unwrap(); let mut b: Vec<String> = vec![];
    for l in verser.lines() { let x = l.split('\t').next().unwrap_or(""); if !x.is_empty() && !b.iter().any(|y| y == x) { b.push(x.to_string()); } }
    const TAL: &[&str] = &["sa", "sade", "svarade", "ropade", "frågade", "talade", "bad", "befallde"];
    let (mut fel, mut koll) = (0, 0);
    for x in &b { let Ok(t) = spel::las::takter(x, (0, 0), (u32::MAX, u32::MAX)) else { continue };
        for k in &t { let vem: Vec<&str> = k.delar.iter().filter(|d| d.tal).map(|d| d.vem.as_str()).collect(); if vem.len() < 2 || vem.iter().all(|v| *v == vem[0]) { continue; }
            let mut i = 0; let mut fore = "";
            for d in &k.delar { if !d.tal { fore = &d.text; continue; }
                let l = fore.to_lowercase(); let sats = l.rsplit(|c| matches!(c, '.' | '!' | '?' | ';')).find(|s| s.split_whitespace().count() > 0).unwrap_or(""); let o: Vec<&str> = sats.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
                let mut funnen = None;
                if let Some(vi) = o.iter().rposition(|w| TAL.contains(w)) { for v in &vem { if let Some(r) = spel::regi::Roll::ur_namn(v) { let al = r.info().alias;
                    let har = |j: usize| o.get(j).map_or(false, |w| al.contains(w) || (*v == "Ängeln" && *w == "ängel"));
                    if har(vi + 1) || (vi > 0 && har(vi - 1)) || (*v == "Ängeln" && har(vi + 2)) { funnen = Some(*v); } } } }
                if let Some(f) = funnen { koll += 1; if f != d.vem { fel += 1; println!("{x}\t{}:{}\treplik {i}\t{} men texten säger {f}\t{vem:?}", k.kap, k.vers, d.vem); } }
                i += 1; fore = ""; }
        } }
    println!("talarnas ordning: {koll} repliker prövade, {fel} fel (tak 4)"); if fel > 4 { std::process::exit(1); }
}
