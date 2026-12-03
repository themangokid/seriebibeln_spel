#!/usr/bin/env rx
//! gen: table: målar en serieruta i KLAD i en vald stil — vektorlagrets JSON (klad show B lN) + STIL → klad apply-rader
// Formerna målas bakifrån och fram på ETT lager: varje form får först sin färg (eller papper), sedan
// eventuell skraffering och sist sin tuschkontur. Det som ligger framför täcker alltså både färg och
// linjer bakom sig, så inga dolda linjer syns (problemet med att tuscha alla former på en gång).
// Stilar: akvarell | olja | krita | gravyr, och bara linjer: tusch | blyerts (radera det bakom formen, tuscha formen),
// som läggs på ett eget lager ovanpå en paintover-färgning.
// rx gen/klad_stil.rs STIL l4.json LAGER UT.jsonl [BREDD HÖJD]
let a: Vec<String> = std::env::args().collect();
check!(a.len() >= 5, "rx gen/klad_stil.rs STIL l4.json LAGER UT.jsonl [BREDD HÖJD]");
let stil = a[1].as_str();
let j = read_json(&a[2])?;
let lager = &a[3];
let (bw, bh): (f64, f64) = if a.len() >= 7 { (a[5].parse()?, a[6].parse()?) } else { (932.0, 1346.0) };

struct Stil { pensel: &'static str, vikt: f64, tusch: f64, tuschpensel: &'static str, tuschfarg: &'static str, papper: Option<&'static str>, skraff: Option<&'static str>, vary: f64, bara_linjer: bool }
let s = match stil {
    "akvarell" => Stil { pensel: "wet", vikt: 18.0, tusch: 2.8, tuschpensel: "ink", tuschfarg: "#2a2018", papper: None, skraff: None, vary: 0.03, bara_linjer: false },
    "olja" => Stil { pensel: "oil-load", vikt: 14.0, tusch: 1.6, tuschpensel: "round-bristle", tuschfarg: "#3a2618", papper: None, skraff: None, vary: 0.04, bara_linjer: false },
    "krita" => Stil { pensel: "chalk", vikt: 11.0, tusch: 2.2, tuschpensel: "pencil", tuschfarg: "#2e2620", papper: None, skraff: Some("pencil"), vary: 0.03, bara_linjer: false },
    "gravyr" => Stil { pensel: "marker", vikt: 18.0, tusch: 2.4, tuschpensel: "ink", tuschfarg: "#1d1812", papper: Some("#f1e9d6"), skraff: Some("ink"), vary: 0.0, bara_linjer: false },
    "tusch" => Stil { pensel: "ink", vikt: 0.0, tusch: 3.0, tuschpensel: "ink", tuschfarg: "#231a12", papper: None, skraff: None, vary: 0.0, bara_linjer: true },
    "blyerts" => Stil { pensel: "pencil", vikt: 0.0, tusch: 2.4, tuschpensel: "pencil", tuschfarg: "#2e2620", papper: None, skraff: None, vary: 0.0, bara_linjer: true },
    _ => { check!(false, "okänd stil {stil}"); unreachable!() }
};

fn hex(s: &str) -> Option<(f64, f64, f64, f64)> {
    let s = s.trim_start_matches('#');
    if s.len() < 6 { return None; }
    let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok().map(|v| v as f64 / 255.0);
    let al = if s.len() >= 8 { p(6)? } else { 1.0 };
    Some((p(0)?, p(2)?, p(4)?, al))
}
fn valor(c: (f64, f64, f64, f64)) -> f64 {
    let l = |v: f64| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    (0.2126 * l(c.0) + 0.7152 * l(c.1) + 0.0722 * l(c.2)).powf(1.0 / 2.2)
}
fn blanda(a: &str, b: &str, t: f64) -> String {
    let (x, y) = (hex(a).unwrap(), hex(b).unwrap());
    let m = |p: f64, q: f64| ((p + (q - p) * t) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", m(x.0, y.0), m(x.1, y.1), m(x.2, y.2))
}
enum Del { Yta { id: String, farg: String, rect: bool }, Himmel { id: String, stopp: Vec<String> }, Linje { id: String, farg: String, bredd: f64 } }
fn liten(n: &Json) -> bool {
    match n["type"].as_str() {
        Some("ellipse") => n["rx"].as_f64().unwrap_or(0.0) < 3.5,
        Some("rect") => n["w"].as_f64().unwrap_or(0.0) < 4.0 || n["h"].as_f64().unwrap_or(0.0) < 4.0,
        _ => false,
    }
}
fn samla(n: &Json, ut: &mut Vec<Del>) {
    let ch = n["children"].as_arr();
    if !ch.is_empty() { for c in ch { samla(c, ut); } return; }
    if n["type"].as_str() == Some("group") || liten(n) { return; }
    let Some(id) = n["id"].as_str() else { return };
    let id = id.to_string();
    let f = &n["fill"];
    if let Some(fs) = f.as_str() {
        if hex(fs).map(|c| c.3 > 0.05).unwrap_or(false) {
            ut.push(Del::Yta { id, farg: fs[..7].to_string(), rect: n["type"].as_str() == Some("rect") });
            return;
        }
    } else {
        let st = f["linear"]["stops"].as_arr();
        if !st.is_empty() {
            ut.push(Del::Himmel { id, stopp: st.iter().filter_map(|s| s[1].as_str().map(|x| x.to_string())).collect() });
            return;
        }
    }
    if let Some(p) = n["stroke"]["paint"].as_str() {
        let w = n["stroke"]["width"].as_f64().unwrap_or(1.0);
        if w >= 1.0 { ut.push(Del::Linje { id, farg: p[..7].to_string(), bredd: w }); }
    }
}
let mut delar = vec![];
for cel in j["cels"].as_arr() { for n in cel["nodes"].as_arr() { samla(n, &mut delar); } }
check!(delar.len() > 20, "för få former: {}", delar.len());

let ljus = "[1,-1]"; // solen står uppe till höger i rutan
let mut rader: Vec<String> = vec![];
let mut tal = (0, 0, 0);
for (i, d) in delar.iter().enumerate() {
    let seed = i + 1;
    match d {
        Del::Himmel { .. } if s.bara_linjer => {}
        Del::Himmel { id, stopp } => {
            // gradienten som band, så stilen får sin egen himmel
            let band = if s.papper.is_some() { 0 } else { 8 };
            if let Some(p) = s.papper { rader.push(format!(r#"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":0,"spacing":5,"length":[300,900],"jitter":0,"hand":0,"weight":12,"brush":"marker","color":"{p}","seed":{seed}}}"#)); }
            for b in 0..band {
                let (y0, y1) = (bh * b as f64 / band as f64, bh * (b + 1) as f64 / band as f64 + 6.0);
                let t = (b as f64 + 0.5) / band as f64;
                let farg = s.papper.map(|p| p.to_string()).unwrap_or_else(|| blanda(&stopp[0], stopp.last().unwrap(), t));
                rader.push(format!(r#"{{"op":"paint","layer":"{lager}","polygon":[[-4,{y0:.0}],[{:.0},{y0:.0}],[{:.0},{y1:.0}],[-4,{y1:.0}]],"color":"{farg}","form":"flat","facing":[0,0,1],"angle":4,"brush":"{}","weight":{},"decisive":0,"vary":{},"seed":{seed}}}"#, bw + 4.0, bw + 4.0, s.pensel, s.vikt * 1.6, s.vary));
            }
            if s.skraff.is_some() {
                rader.push(format!(r#"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":0,"spacing":10,"length":[60,170],"jitter":0.15,"weight":1.0,"brush":"{}","color":"{}","opacity":0.8,"seed":{seed}}}"#, s.skraff.unwrap(), s.tuschfarg));
            }
            tal.0 += 1;
        }
        Del::Yta { id, .. } if s.bara_linjer => {
            rader.push(format!(r##"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":0,"spacing":4,"length":[300,900],"jitter":0,"hand":0,"weight":10,"brush":"eraser","color":"#000000","seed":{seed}}}"##));
            rader.push(format!(r#"{{"op":"ink","layer":"{lager}","from":["{id}"],"weight":{},"light":{ljus},"brush":"{}","color":"{}","wobble":0.8,"seed":{seed}}}"#, s.tusch, s.tuschpensel, s.tuschfarg));
            tal.2 += 1;
        }
        Del::Linje { id, bredd, .. } if s.bara_linjer => {
            rader.push(format!(r##"{{"op":"ink","layer":"{lager}","from":["{id}"],"weight":{:.1},"brush":"eraser","color":"#000000","wobble":0,"seed":{seed}}}"##, bredd * 1.3));
        }
        Del::Yta { id, farg, rect } => {
            if let Some(p) = s.papper {
                rader.push(format!(r#"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":0,"spacing":5,"length":[300,900],"jitter":0,"hand":0,"weight":12,"brush":"marker","color":"{p}","seed":{seed}}}"#));
            }
            let farg_ut = farg;
            let form = if *rect { r#""form":"flat","facing":[0,0,1]"# } else { r#""form":"round""# };
            let dec = if s.papper.is_some() { 0 } else { 1 };
            if s.papper.is_none() { rader.push(format!(r#"{{"op":"paint","layer":"{lager}","in":["{id}"],"color":"{farg_ut}",{form},"light":{ljus},"brush":"{}","weight":{},"decisive":{dec},"vary":{},"seed":{seed}}}"#, s.pensel, s.vikt, s.vary)); }
            tal.0 += 1;
            if let Some(sb) = s.skraff {
                // täthet efter formens mörker; i krita bara skuggsidan av mörka former
                let m = 1.0 - valor(hex(farg).unwrap());
                let min = if stil == "krita" { 0.45 } else { 0.12 };
                if m > min {
                    let vrid = ((i * 37) % 30) as f64 - 15.0;
                    let sp = 15.0 - 11.0 * m;
                    let w = if stil == "krita" { 1.4 } else { 1.0 + 1.2 * m };
                    let mut pass = vec![(40.0 + vrid, sp, 0)];
                    if m > 0.42 { pass.push((-50.0 + vrid, sp * 1.25, 500)); }
                    if m > 0.72 { pass.push((85.0 + vrid, sp * 1.5, 900)); }
                    for (ang, spc, ds) in pass {
                        rader.push(format!(r#"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":{ang:.0},"spacing":{spc:.1},"length":{},"jitter":{},"weight":{w:.2},"brush":"{sb}","color":"{}","opacity":{},"seed":{}}}"#, if stil == "gravyr" { "[30,90]" } else { "[12,38]" }, if stil == "gravyr" { 0.12 } else { 0.25 }, s.tuschfarg, if stil == "krita" { 0.55 } else { 1.0 }, seed + ds));
                        tal.1 += 1;
                    }
                }
            }
            rader.push(format!(r#"{{"op":"ink","layer":"{lager}","from":["{id}"],"weight":{},"light":{ljus},"brush":"{}","color":"{}","wobble":0.8,"seed":{seed}}}"#, s.tusch, s.tuschpensel, s.tuschfarg));
            tal.2 += 1;
        }
        Del::Linje { id, farg, bredd } => {
            // linjer som är kroppsdelar (armar, ränder): måla dem med sin färg och bredd
            let (c, b) = match s.papper { Some(p) => (blanda(s.tuschfarg, p, valor(hex(farg).unwrap()).powf(0.7)), *bredd), None => (farg.clone(), *bredd) };
            rader.push(format!(r#"{{"op":"ink","layer":"{lager}","from":["{id}"],"weight":{b:.1},"light":{ljus},"brush":"{}","color":"{c}","wobble":0.6,"seed":{seed}}}"#, if s.papper.is_some() { "ink" } else { s.pensel }));
            tal.2 += 1;
        }
    }
}
std::fs::write(&a[4], rader.join("\n") + "\n")?;
println!("{stil}: {} former → {} målade ytor, {} skrafferingspass, {} linjer; {} rader → {}", delar.len(), tal.0, tal.1, tal.2, rader.len(), a[4]);
