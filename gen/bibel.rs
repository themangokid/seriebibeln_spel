#!/usr/bin/env rx
//! gen: table: Bibeln från PDF till verser — kalla/srb.pdf (ordrutor via pdftotext -bbox) → bibel/verser.tsv + rubriker.tsv + noter.tsv + rapport
//! use: re
// Signal från typografin (mätt över hela boken):
//   10.4 brödtext · 10.8 "Kapitel N" · 29.5 anfang · 7.0 stycketitel · 6.4 hänvisning/fotnot · 4.7–5.1 fotnotsmarkör
//   8.9 löpande sidhuvud (boknamn) · 7.9 sidfot/sidnummer · 15.8 boktitel
// Garanti: VARJE brödtextord (10.4) hamnar i en vers, som versnummer eller i en redovisad övrig-hink. Annars stoppar generatorn.
need_cmd("pdftotext")?;
let pdf = "../bibel/kalla/srb.pdf";
need_file(pdf)?;
let html = "../bibel/kalla/srb-bbox.html";
if !exists(html) { run!("pdftotext -bbox {} {}", quote(pdf), quote(html))?; }
let t = read(html)?;
let ord_re = re(r#"xMin="([0-9.]+)" yMin="([0-9.]+)" xMax="([0-9.]+)" yMax="([0-9.]+)">([^<]*)<"#);

#[derive(Clone, Debug)]
struct Ord { sida: usize, x: f64, y: f64, x2: f64, h: f64, t: String, kol: u8 }
fn typ(h: f64) -> &'static str {
    if (10.2..10.6).contains(&h) { "brod" } else if (10.6..11.0).contains(&h) { "kapitel" } else if h > 25.0 { "anfang" }
    else if (6.8..7.3).contains(&h) { "rubrik" } else if (6.2..6.6).contains(&h) { "not" } else if h < 5.5 { "markor" }
    else if (8.7..9.1).contains(&h) { "huvud" } else if (15.5..16.2).contains(&h) { "titel" } else { "ovrigt" }
}
fn unescape(s: &str) -> String { s.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'") }

// ---- läs ord per sida, hitta spaltskarven per sida ----
let mut alla: Vec<Ord> = Vec::new();
for (si, sida) in t.split("<page ").skip(1).enumerate() {
    let mut ord: Vec<Ord> = ord_re.captures_iter(sida).map(|c| {
        let (x, y, x2, y2) = (c[1].parse::<f64>().unwrap(), c[2].parse::<f64>().unwrap(), c[3].parse::<f64>().unwrap(), c[4].parse::<f64>().unwrap());
        Ord { sida: si + 1, x, y, x2, h: y2 - y, t: unescape(&c[5]), kol: 0 }
    }).collect();
    // skarven = mitten av största x-intervall utan brödtext nära sidans mitt
    let mut tackt = vec![false; 400];
    for o in ord.iter().filter(|o| typ(o.h) == "brod") { for x in (o.x as usize)..=(o.x2 as usize).min(399) { tackt[x] = true; } }
    let (mut bast, mut bl, mut i) = (198.0, 0usize, 140usize);
    while i < 260 { if !tackt[i] { let s = i; while i < 260 && !tackt[i] { i += 1; } if i - s > bl { bl = i - s; bast = (s + i) as f64 / 2.0; } } else { i += 1; } }
    for o in ord.iter_mut() { o.kol = if (o.x + o.x2) / 2.0 < bast { 0 } else { 1 }; }
    alla.extend(ord);
}
let brod_tot = alla.iter().filter(|o| typ(o.h) == "brod").count();
// boktitlar per sida (15.8 pt), i x-ordning; titelsidor för testamentena räknas inte
let mut titel_per_sida: BTreeMap<usize, String> = BTreeMap::new();
{
    let mut t: Vec<&Ord> = alla.iter().filter(|o| typ(o.h) == "titel").collect();
    t.sort_by(|a, b| (a.sida).cmp(&b.sida).then(a.y.total_cmp(&b.y)).then(a.x.total_cmp(&b.x)));
    for o in t { titel_per_sida.entry(o.sida).and_modify(|s| { s.push(' '); s.push_str(&o.t) }).or_insert(o.t.clone()); }
    titel_per_sida.retain(|_, s| !s.contains("Textus") && !s.contains("King James"));
}
check_eq!(titel_per_sida.len(), 66);

// ---- läsordning: sida, spalt, rad (y), x ----
// baslinje; anfangen (stor bokstav över flera rader) sorteras in på kapitlets första rad
let bas = |o: &Ord| if typ(o.h) == "anfang" { o.y + 10.4 } else { o.y + o.h };
alla.sort_by(|a, b| (a.sida, a.kol).cmp(&(b.sida, b.kol)).then(bas(a).total_cmp(&bas(b))).then(a.x.total_cmp(&b.x)));
// radgruppering för brödtext: samma baslinje (±1.5)
let mut sorterad: Vec<Ord> = Vec::with_capacity(alla.len());
{
    let mut i = 0;
    while i < alla.len() {
        let (s, k, b0) = (alla[i].sida, alla[i].kol, bas(&alla[i]));
        let mut j = i;
        while j < alla.len() && alla[j].sida == s && alla[j].kol == k && (bas(&alla[j]) - b0).abs() < 1.6 { j += 1; }
        let mut rad: Vec<Ord> = alla[i..j].to_vec();
        rad.sort_by(|a, b| a.x.total_cmp(&b.x));
        sorterad.extend(rad);
        i = j.max(i + 1);
    }
}

// ---- tillståndsmaskin ----
let ordlista_kandidater: HashSet<String> = sorterad.iter().filter(|o| typ(o.h) == "brod").map(|o| o.t.to_lowercase()).collect();
struct Vers { bok: String, kap: u32, vers: u32, text: Vec<String>, sida: usize }
let mut verser: Vec<Vers> = Vec::new();
let mut rubriker: Vec<String> = Vec::new();
let mut noter: Vec<String> = Vec::new();
let (mut bok, mut kap) = (String::new(), 0u32);
let mut vantar_kapitel = false;
let mut anfang: Option<String> = None;
let mut hink_ovrigt: Vec<String> = Vec::new();
let mut versnr_tokens = 0usize;
let mut anfang_egna_ord = 0usize;
let mut rubrik_buf: Vec<String> = Vec::new();
let mut i = 0;
let n = sorterad.len();
while i < n {
    let o = sorterad[i].clone();
    match typ(o.h) {
        "kapitel" => {
            if o.t == "Kapitel" || o.t == "Psalm" { vantar_kapitel = true; }
            else if vantar_kapitel {
                if let Ok(k) = o.t.parse::<u32>() {
                    if k == 1 { bok = titel_per_sida.range(..=o.sida).next_back().map(|(_, t)| t.clone()).unwrap_or_default(); }
                    kap = k; vantar_kapitel = false;
                    if !rubrik_buf.is_empty() { rubrik_buf.clear(); }
                }
            }
        }
        "rubrik" => { rubrik_buf.push(o.t.clone()); }
        "anfang" => { anfang = Some(o.t.clone()); }
        "not" | "markor" => {
            if kap > 0 { noter.push(format!("{bok}\t{kap}\t{}\t{}\t{}", verser.last().map(|v| v.vers).unwrap_or(0), typ(o.h), o.t)); }
        }
        "brod" => {
            if kap == 0 { hink_ovrigt.push(o.t.clone()); i += 1; continue; }
            if verser.is_empty() && anfang.is_none() { println!("DBG före vers: sida {} {:?}", o.sida, o.t); }
            // stycketitel före versen sparas med versens plats
            if !rubrik_buf.is_empty() {
                let nasta_vers = match verser.last() { Some(v) if v.kap == kap && v.bok == bok => v.vers + 1, _ => 1 };
                rubriker.push(format!("{bok}\t{kap}\t{nasta_vers}\t{}", rubrik_buf.join(" ")));
                rubrik_buf.clear();
            }
            if let Some(a) = anfang.take() {
                // anfang = första bokstaven: "O"+"ch" -> "Och", men "I" + "begynnelsen" -> två ord
                let ihop = format!("{a}{}", o.t);
                let ny_text = if o.t.chars().next().map(|c| c.is_lowercase()).unwrap_or(false) && ordlista_kandidater.contains(&ihop.to_lowercase()) { vec![ihop] } else { anfang_egna_ord += 1; vec![a, o.t.clone()] };
                verser.push(Vers { bok: bok.clone(), kap, vers: 1, text: ny_text, sida: o.sida });
                i += 1; continue;
            }
            // versnummer: "N." där N = nästa vers i samma kapitel
            if let Some(nr) = o.t.strip_suffix('.').and_then(|s| s.parse::<u32>().ok()) {
                if let Some(v) = verser.last() { if v.kap == kap && v.bok == bok && nr == v.vers + 1 {
                    versnr_tokens += 1;
                    verser.push(Vers { bok: bok.clone(), kap, vers: nr, text: vec![], sida: o.sida });
                    i += 1; continue;
                } }
            }
            match verser.last_mut() { Some(v) => v.text.push(o.t.clone()), None => hink_ovrigt.push(o.t.clone()) }
        }
        _ => {}
    }
    i += 1;
}

// ---- avstavning: "upp-" + "fyll" -> "uppfyll"; "Baal-" + "Peor" behåller bindestreck ----
let mut avstavade = 0;
let mut ord_i_verser = 0usize;
let mut rader = Vec::new();
for v in verser.iter_mut() {
    ord_i_verser += v.text.len();
    let mut ut: Vec<String> = Vec::new();
    for w in v.text.drain(..) {
        if let Some(f) = ut.last_mut() {
            if f.ends_with('-') && f.len() > 1 && w.chars().next().map(|c| c.is_alphabetic()).unwrap_or(false) {
                if w.chars().next().unwrap().is_lowercase() { f.pop(); }
                f.push_str(&w); avstavade += 1; continue;
            }
        }
        ut.push(w);
    }
    // skiljetecken som lossnat efter fotnotsmarkör: "varelse ," -> "varelse,"
    let mut ut2: Vec<String> = Vec::new();
    for w in ut { if [",", ".", ";", ":", "!", "?", ")"].contains(&w.as_str()) { if let Some(f) = ut2.last_mut() { f.push_str(&w); continue; } } ut2.push(w); }
    rader.push(format!("{}\t{}\t{}\t{}", v.bok, v.kap, v.vers, ut2.join(" ")));
    v.text = ut2;
}
mkdir("../bibel/data")?;
write("../bibel/data/verser.tsv", rader.join("\n") + "\n")?;
write("../bibel/data/rubriker.tsv", rubriker.join("\n") + "\n")?;
write("../bibel/data/noter.tsv", noter.join("\n") + "\n")?;

// ---- rapport + kontroller ----
let bocker: Vec<String> = verser.iter().map(|v| v.bok.clone()).collect::<Vec<_>>().into_iter().fold(Vec::new(), |mut a, b| { if a.last() != Some(&b) { a.push(b); } a });
let kapitel: HashSet<(String, u32)> = verser.iter().map(|v| (v.bok.clone(), v.kap)).collect();
// luckor: vers n följs alltid av n+1 eller kapitel-/bokbyte
let mut luckor = Vec::new();
for w in verser.windows(2) { if w[0].bok == w[1].bok && w[0].kap == w[1].kap && w[1].vers != w[0].vers + 1 { luckor.push(format!("{} {}:{}→{}", w[0].bok, w[0].kap, w[0].vers, w[1].vers)); } }
let tomma: Vec<String> = verser.iter().filter(|v| v.text.is_empty()).map(|v| format!("{} {}:{}", v.bok, v.kap, v.vers)).collect();
let ord_tot: usize = verser.iter().map(|v| v.text.len()).sum();
println!("böcker {}  kapitel {}  verser {}  ord {}  (avstavningar ihopfogade {avstavade})", bocker.len(), kapitel.len(), verser.len(), ord_tot);
println!("brödtextord i PDF {brod_tot} + anfanger som egna ord {anfang_egna_ord} = i verser {ord_i_verser} + versnummer {versnr_tokens} + före första kapitlet {}", hink_ovrigt.len());
println!("stycketitlar {}  noter/hänvisningsord {}", rubriker.len(), noter.len());
println!("luckor {}  tomma verser {}", luckor.len(), tomma.len());
for l in luckor.iter().take(10) { println!("  lucka: {l}"); }
for l in tomma.iter().take(10) { println!("  tom: {l}"); }
println!("böcker: {}", bocker.join(", "));
check_eq!(brod_tot + anfang_egna_ord, ord_i_verser + versnr_tokens + hink_ovrigt.len());
for v in verser.iter().filter(|v| v.bok == "Första Moseboken" && v.kap == 1).take(6) { println!("DBG {}:{} {}", v.kap, v.vers, v.text.join(" ").chars().take(110).collect::<String>()); }
check_eq!(bocker.len(), 66);
check_eq!(kapitel.len(), 1189);
check!(luckor.is_empty(), "{} luckor i versnumreringen", luckor.len());
check!(tomma.is_empty(), "{} tomma verser", tomma.len());
checks_done();
