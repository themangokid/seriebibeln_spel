//! inputs: src/ruta.rs src/scen3d.rs design/ytor.rs dev/ovning/*.txt
//! 2.5D-kontroll: läser scendumpen (data-o) ur renderade SVG-sidor och kontrollerar
//!   djupordning  – av två överlappande fristående saker ska den med lägst fot (närmast) ritas sist
//!   grupp_delad  – inget främmande som överlappar barnet får ritas mellan förälder och barn
//!   utanför      – det som står PÅ eller I en sak ska ha foten inom sakens kontur
//! Användning: rx dev/checks/djup.rs [KATALOG]   (utan katalog: ritar dev/ovning/ovning.txt till /tmp/ov)
//! Utdata: en rad per regel, exempel, och slutsiffran (0 fel = godkänt för övningsscenerna).

#[derive(Clone, Debug)]
struct O { i: usize, x: f32, y: f32, w: f32, h: f32, far: i64, typ: String, flyg: bool, bak: bool }

fn las(s: &str) -> Option<O> {
    let d: Vec<&str> = s.split(',').collect();
    if d.len() < 8 { return None; }
    let f = |k: usize| d[k].parse::<f32>().ok();
    Some(O { i: d[0].parse().ok()?, x: f(1)?, y: f(2)?, w: f(3)?, h: f(4)?, far: d[5].parse().ok()?, typ: d[6].to_string(), flyg: d[7].contains('f'), bak: d[7].contains('b') })
}
fn overlapp(a: &O, b: &O) -> f32 {
    let ox = (a.x + a.w / 2.0).min(b.x + b.w / 2.0) - (a.x - a.w / 2.0).max(b.x - b.w / 2.0);
    let oy = a.y.min(b.y) - (a.y - a.h).max(b.y - b.h);
    if ox <= 0.0 || oy <= 0.0 { 0.0 } else { (ox * oy) / (a.w * a.h).min(b.w * b.h).max(1.0) }
}

let dir = std::env::args().nth(1).unwrap_or_else(|| {
    let _ = sh_full("./target/release/serieverk rita dev/ovning/ovning.txt --ut /tmp/ov");
    "/tmp/ov".to_string()
});
let mut fel: std::collections::BTreeMap<&str, (usize, Vec<String>)> = Default::default();
let mut rutor = 0;
let mut filer: Vec<String> = std::fs::read_dir(&dir)?.filter_map(|e| e.ok()).map(|e| e.path().display().to_string()).filter(|p| p.ends_with(".svg") && p.contains("sida-")).collect();
filer.sort();
for fil in &filer {
    let svg = read(fil)?;
    let namn = fil.rsplit('/').next().unwrap_or(fil).trim_end_matches(".svg").to_string();
    for (r, del) in svg.split("<clipPath id=\"").skip(1).enumerate() {
        rutor += 1;
        let hinder: Vec<Vec<f32>> = del.split("data-h=\"").skip(1).filter_map(|s| s.split('"').next()).map(|s| s.split(',').filter_map(|v| v.parse().ok()).collect::<Vec<f32>>()).filter(|v| v.len() == 4).collect();
        let mark: Vec<f32> = del.split("data-mark=\"").nth(1).and_then(|s| s.split('"').next()).map(|s| s.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default();
        let ob: Vec<O> = del.split("data-o=\"").skip(1).filter_map(|s| s.split('"').next()).filter_map(las).collect();
        let pos = |i: usize| ob.iter().position(|o| o.i == i);
        let mut noter = |regel: &'static str, txt: String| { let e = fel.entry(regel).or_default(); e.0 += 1; if e.1.len() < 6 { e.1.push(format!("{namn} ruta {}: {txt}", r + 1)); } };
        // ättlingar till en rot (för grupper)
        let rot = |mut k: usize| -> usize { for _ in 0..5 { match ob[k].far { m if m >= 0 => match pos(m as usize) { Some(p) => k = p, None => break }, _ => break } } k };
        for (a, oa) in ob.iter().enumerate() {
            // utanför: på/i en sak (inte ryttare på djur, inte det som hålls)
            if matches!(oa.typ.as_str(), "pa" | "i") && oa.far >= 0 {
                if let Some(p) = pos(oa.far as usize) {
                    let f = &ob[p];
                    let inne_x = oa.x >= f.x - f.w / 2.0 - 1.0 && oa.x <= f.x + f.w / 2.0 + 1.0;
                    let inne_y = oa.y <= f.y + 4.0 && oa.y >= f.y - f.h - 2.0;
                    if !(inne_x && inne_y) { noter("utanför", format!("objekt {} ({},{}) utanför förälder {} [{:.0}..{:.0}, {:.0}..{:.0}]", oa.i, oa.x, oa.y, f.i, f.x - f.w / 2.0, f.x + f.w / 2.0, f.y - f.h, f.y)); }
                }
            }
            // grupp_delad: mellan förälder och barn i ritordningen
            if oa.far >= 0 { if let Some(p) = pos(oa.far as usize) {
                let (lo, hi) = (a.min(p), a.max(p));
                for k in lo + 1..hi { if rot(k) != rot(a) && overlapp(&ob[k], oa) > 0.15 { noter("grupp_delad", format!("objekt {} ritas mellan {} och sitt barn {}", ob[k].i, ob[p].i, oa.i)); } }
            } }
            // i_möbel: en fristående person med fötterna inne i en bakgrundsmöbel (står på bänken/bordet)
            if oa.far < 0 && !oa.flyg && oa.typ == "figur" {
                for hh in &hinder { if oa.x > hh[0] && oa.x < hh[1] && oa.y > hh[2] && oa.y < hh[3] { noter("i_möbel", format!("{} står i/på möbel [{:.0}..{:.0}, {:.0}..{:.0}] med fot {:.0}", oa.i, hh[0], hh[1], hh[2], hh[3], oa.y)); } }
            }
            // svävar: en fristående person på marken har foten ovanför horisonten (står i luften)
            if oa.far < 0 && !oa.flyg && oa.typ == "figur" && mark.len() == 3 && oa.y < mark[0] - 3.0 { noter("svävar", format!("{} har foten {:.0} ovanför horisonten {:.0}", oa.i, oa.y, mark[0])); }
            // framför_byggnad: en byggnad i bakre lagret, men någon som står bakom den (högre fot) ritas framför
            if oa.far < 0 && oa.bak && !oa.flyg {
                for ob_ in ob.iter().skip(a + 1) { if ob_.far < 0 && !ob_.bak && !ob_.flyg && overlapp(oa, ob_) > 0.3 && ob_.y < oa.y - 6.0 { noter("framför_byggnad", format!("{} (fot {:.0}) står bakom byggnad {} (fot {:.0}) men ritas framför", ob_.i, ob_.y, oa.i, oa.y)); } }
            }
            // djupordning: bara fristående rötter på marken
            if oa.far >= 0 || oa.flyg || oa.bak { continue; }
            for ob_ in ob.iter().skip(a + 1) {
                if ob_.far >= 0 || ob_.flyg || ob_.bak { continue; }
                if oa.typ == "figur" && ob_.typ == "figur" && (oa.y - ob_.y).abs() < 8.0 && overlapp(oa, ob_) > 0.35 { noter("trängsel", format!("{} och {} står i varandra (fot {:.0})", oa.i, ob_.i, oa.y)); }
                if overlapp(oa, ob_) > 0.08 && oa.y > ob_.y + 4.0 { noter("djupordning", format!("{} (fot {:.0}) ritas före {} (fot {:.0}) fast den står närmare", oa.i, oa.y, ob_.i, ob_.y)); }
            }
        }
    }
}
let mut summa = 0;
for (regel, (n, ex)) in &fel { summa += n; println!("{regel}: {n}"); for e in ex { println!("    {e}"); } }
println!("djup: {} sidor, {rutor} rutor, {summa} fel", filer.len());
