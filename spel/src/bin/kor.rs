//! Kör hela avsnittet utan webbläsare: sparar bilder ur filmen, serien (en ruta per takt) och kontrollerar
//! att ingen svävar eller sjunker genom marken, att bubblorna ligger i bild och att varje replik visats helt.
//! Användning: kor [UTKATALOG] [VAR_N:E_BILD] [BOK] [K:V-K:V | alla]   (BOK, t.ex. GEN: läses vid körning; utan BOK: Markus)
//! `alla` kör hela boken som prov: kapitlen delas på processorkärnorna (en tråd per kärna), texten läses
//! dubbelt så fort (personerna går ändå i fysikens tid; fyra gånger gav falska fel), kontrollerna görs på var fjärde bild, och bilden
//! byggs inte (kontrollerna behöver bara lägen och bubblor). Ingen serie skrivs (den blir för stor).
use spel::varld::*;
use spel::*;

struct Resultat { n: usize, fel: Vec<String>, visade: usize, repliker: usize, serie: String, takter: usize }

/// ett avsnitt till slutet: film (var `var`:e bild), serie och kontroller
fn kor(mut s: Spel, prov: bool, var: usize, ut: &str, omslag: &dyn Fn(&str) -> String, (w, h): (f32, f32)) -> Resultat {
    let glest = if prov { 4 } else { 1 };
    let mut r = Resultat { n: 0, fel: vec![], visade: 0, repliker: 0, serie: String::new(), takter: s.takter.len() };
    loop {
        let k = s.k;
        let mut steg = 0;
        let mut sett: Vec<Option<usize>> = vec![];
        while s.k == k && steg < 60 * 45 {
            s.tick(DT, false);
            if steg % glest != 0 { steg += 1; if s.klar() { break; } continue; }
            if prov { s.bara_bubblor(DT); } else {
                let bild = s.rita(DT).to_string();
                if r.n % var == 0 { std::fs::write(format!("{ut}/film-{:04}.svg", r.n / var), omslag(&bild)).unwrap(); }
            }
            r.n += 1; steg += 1;
            for b in &s.bubblor { if b.visat as usize >= b.text.chars().count() && !sett.contains(&b.vem) { sett.push(b.vem); } }
            // kontroller: ingen fristående person svävar eller står under marken
            for ak in s.v.aktorer.iter() {
                if !ak.synlig || ak.ombord.is_some() || ak.sjunker > 0.0 || ak.stiger > 0.0 || ak.slag != Slag::Person || !ak.mark { continue; }
                let g = mark_y(s.v.plats, ak.pos.x, ak.pos.z);
                if (ak.pos.y - g).abs() > 0.2 && !i_vatten(s.v.plats, ak.pos.x, ak.pos.z) { r.fel.push(format!("{} {}: {} står på y={:.2}, marken {:.2}", s.rubrik(), steg, ak.namn, ak.pos.y, g)); }
            }
            // bildkontroller medan någon talar: talarens huvud syns, och ingen åskådare är mer än dubbelt så stor som talaren
            if let Some(b) = s.bubblor.last() {
                if b.visat > 1.0 && b.vem.is_none() {
                    // en röst utan mun måste vara en röst utan kropp (Gud, rösten, Skriften) – aldrig en person som saknas i scenen
                    let vem = s.takter[s.k].delar.iter().filter(|d| d.tal).find(|d| d.text == b.text).map(|d| d.vem.clone()).unwrap_or_default();
                    let rr = spel::regi::rost(&vem);
                    // utan kropp med avsikt: röster, ting, och djur som ännu saknar ritning (ormen) – annars är det ett fel
                    if !matches!(rr.info().slag, spel::regi::RollSlag::Rost | spel::regi::RollSlag::Sak) && spel::utseende::har_kropp(rr.info().besk) { r.fel.push(format!("{} {}: {vem} talar men finns inte i scenen", s.rubrik(), steg)); }
                }
                if let (true, Some(bv)) = (b.visat > 1.0, b.vem) {
                    match (huvud_av(&s.v, &s.kam, bv), s.kam.proj(s.v.aktorer[bv].pos)) {
                        (Some((hx, hy, _)), Some((_, _, sk))) => {
                            if hx < 0.0 || hx > w || hy < 0.0 || hy > h { r.fel.push(format!("{} {}: talaren {} utanför bild", s.rubrik(), steg, s.v.aktorer[bv].namn)); }
                            for (j, o) in s.v.aktorer.iter().enumerate() {
                                if j == bv || !o.synlig || o.slag != Slag::Person { continue; }
                                if let Some((ox, _, so)) = s.kam.proj(o.pos) { if ox > 0.0 && ox < w && so > sk * 2.2 { r.fel.push(format!("{} {}: {} är {:.1} gånger så stor som talaren (vid {:.1},{:.1}, kamera {:.1},{:.1},{:.1}, talare {:.1},{:.1})", s.rubrik(), steg, o.namn, so / sk, o.pos.x, o.pos.z, s.kam.pos.x, s.kam.pos.y, s.kam.pos.z, s.v.aktorer[bv].pos.x, s.v.aktorer[bv].pos.z)); } }
                            }
                        }
                        _ => r.fel.push(format!("{} {}: talaren bakom kameran", s.rubrik(), steg)),
                    }
                }
            }
            if s.klar() && prov { break; }
            if s.klar() { for _ in 0..30 { s.tick(DT, false); } let bild = s.rita(DT).to_string(); r.serie.push_str(&format!("<figure>{}<figcaption>{}</figcaption></figure>", omslag(&bild), s.rubrik())); break; }
        }
        let t = &s.takter[k];
        r.repliker += t.delar.iter().filter(|d| d.tal).count();
        r.visade += sett.len().min(t.delar.iter().filter(|d| d.tal).count());
        if !s.klar() { r.fel.push(format!("{} blev aldrig klar (kö: {:?}, väntar: {})", s.rubrik(), s.ko, s.ombord_vantar.len())); }
        if s.k + 1 >= s.takter.len() { break; }
        s.nasta();
    }
    r
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ut = a.get(1).cloned().unwrap_or("/tmp/spel".into());
    let var = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(90usize);
    std::fs::create_dir_all(&ut).unwrap();
    let (w, h) = (1280.0, 720.0);
    // valfri bok före området: läses ur bibeltexten vid körning (ingen omkompilering)
    let bok: Option<String> = a.get(3).filter(|s| s.len() == 3 && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())).cloned();
    let omr = a.get(if bok.is_some() { 4 } else { 3 }).cloned().unwrap_or("4:35-5:20".into());
    let avsnitt = |f: (u32, u32), t: (u32, u32)| match &bok { Some(b) => Spel::ur_bok(w, h, b, f, t).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }), None => Spel::avsnitt(w, h, f, t) };
    let alla = omr == "alla";
    let defs = Spel::defs();
    let omslag = |kropp: &str| format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}"><defs>{defs}</defs>{kropp}</svg>"#);
    let start = std::time::Instant::now();
    let delar: Vec<Resultat> = if alla {
        // kapitlen delas i lika stora högar (efter antal takter), en per kärna; varje hög börjar från kapitlets början
        let hela = match &bok { Some(_) => avsnitt((1, 0), (999, 999)), None => Spel::ny(w, h) };
        let kap_n = hela.takter.iter().map(|t| t.kap).max().unwrap_or(1);
        let per_kap: Vec<usize> = (1..=kap_n).map(|k| hela.takter.iter().filter(|t| t.kap == k).count()).collect();
        let tradar = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).min(kap_n as usize);
        let mal = hela.takter.len() as f32 / tradar as f32;
        let mut hogar: Vec<(u32, u32)> = vec![]; let (mut fran, mut sum) = (1u32, 0usize);
        for k in 1..=kap_n { sum += per_kap[k as usize - 1]; if sum as f32 >= mal * (hogar.len() + 1) as f32 && hogar.len() + 1 < tradar { hogar.push((fran, k)); fran = k + 1; } }
        if fran <= kap_n { hogar.push((fran, kap_n)); }
        std::thread::scope(|sc| {
            let jobb: Vec<_> = hogar.iter().map(|&(k0, k1)| { let (ut, omslag) = (&ut, &omslag); sc.spawn(move || { let mut s = avsnitt((k0, 0), (k1, 999)); s.lasfart = 2.0; kor(s, true, var, ut, omslag, (w, h)) }) }).collect();
            jobb.into_iter().map(|j| j.join().unwrap()).collect()
        })
    } else {
        let (fr, ti) = omr.split_once('-').expect("K:V-K:V");
        let kv = |x: &str| { let (k, v) = x.split_once(':').unwrap(); (k.parse().unwrap(), v.parse().unwrap()) };
        vec![kor(avsnitt(kv(fr), kv(ti)), false, var, &ut, &omslag, (w, h))]
    };
    let (n, takter, visade, repliker) = delar.iter().fold((0, 0, 0, 0), |a, r| (a.0 + r.n, a.1 + r.takter, a.2 + r.visade, a.3 + r.repliker));
    let mut fel: Vec<String> = delar.iter().flat_map(|r| r.fel.clone()).collect();
    if !alla {
        // bokstäverna en gång för hela sidan (inbäddade svg i samma dokument delar id)
        let serie = delar[0].serie.replace(&format!("<defs>{defs}</defs>"), "");
        let serie = format!(r#"<svg width="0" height="0" style="position:absolute"><defs>{defs}</defs></svg>{serie}"#);
        let html = format!("<!DOCTYPE html><html><head><meta charset=utf-8><title>Markus 4:35–5:20</title><style>body{{background:#222;margin:0;font-family:sans-serif}}main{{display:grid;grid-template-columns:repeat(2,1fr);gap:10px;padding:10px}}figure{{margin:0;background:#fff;border:3px solid #111}}figure svg{{width:100%;height:auto;display:block}}figcaption{{font-size:12px;padding:2px 6px}}</style></head><body><main>{serie}</main></body></html>");
        std::fs::write(format!("{ut}/serie.html"), html).unwrap();
    }
    println!("{} bilder på {:.1} s ({:.2} ms/bild, {} trådar), {} takter, repliker visade {}/{}", n, start.elapsed().as_secs_f32(), start.elapsed().as_secs_f32() * 1000.0 / n as f32, delar.len(), takter, visade, repliker);
    // ett fel per vers (samma fel i många bilder i rad räknas en gång)
    let vers = |f: &str| f.split(' ').take(2).collect::<Vec<_>>().join(" ");
    fel.dedup_by(|a, b| vers(a) == vers(b));
    for f in fel.iter().take(40) { println!("  FEL {f}"); }
    let mut per: std::collections::BTreeMap<String, usize> = Default::default();
    for f in &fel { let typ: String = f.split(": ").nth(1).unwrap_or("").split(|c: char| c.is_ascii_digit()).next().unwrap_or("").chars().take(40).collect(); *per.entry(typ).or_default() += 1; }
    if alla {
        println!("feltyper: {per:?}");
        // sammanfattning för framstegsstaplarna (gen/framsteg.rs)
        if bok.is_none() { std::fs::write("ut/kor_bok.txt", format!("takter {takter}\nrepliker {visade}/{repliker}\nfel {}\n", fel.len())).unwrap(); }
    }
    println!("fel: {}", fel.len());
}
