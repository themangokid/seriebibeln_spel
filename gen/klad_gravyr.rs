#!/usr/bin/env rx
//! gen: table: Doré-gravyr för en KLAD-ruta — vektorlagrets JSON (klad show B lN) → klad apply-rader (papper + korsskraffering efter valör + tusch)
// Varje fylld form, bakifrån och fram: täcks först med papper (så det som ligger bakom inte syns igenom),
// sedan 1–3 skrafferingslager vars täthet följer formens mörker. Himlen får vågräta linjer som i gamla gravyrer.
// rx gen/klad_gravyr.rs l4.json LAGER UT.jsonl
let a: Vec<String> = std::env::args().collect();
let j = read_json(&a[1])?;
let lager = &a[2];
let papper = "#f1e9d6";
let black = "#1d1812";

fn hex(s: &str) -> Option<(f64, f64, f64, f64)> {
    let s = s.trim_start_matches('#');
    if s.len() < 6 { return None; }
    let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok().map(|v| v as f64 / 255.0);
    let al = if s.len() >= 8 { p(6)? } else { 1.0 };
    Some((p(0)?, p(2)?, p(4)?, al))
}
fn lum(c: (f64, f64, f64, f64)) -> f64 {
    let l = |v: f64| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    let y = 0.2126 * l(c.0) + 0.7152 * l(c.1) + 0.0722 * l(c.2);
    y.powf(1.0 / 2.2) // perceptuell valör 0..1
}
fn fyllning(n: &Json) -> Option<(f64, bool)> {
    let f = &n["fill"];
    if let Some(s) = f.as_str() {
        let c = hex(s)?;
        if c.3 < 0.05 { return None; }
        return Some((lum(c), false));
    }
    let st = f["linear"]["stops"].as_arr();
    if st.is_empty() { return None; }
    let mut sum = 0.0;
    for s in st { sum += lum(hex(s[1].as_str()?)?); }
    Some((sum / st.len() as f64, true))
}
fn liten(n: &Json) -> bool {
    match n["type"].as_str() {
        Some("ellipse") => n["rx"].as_f64().unwrap_or(0.0) < 3.5,
        Some("rect") => n["w"].as_f64().unwrap_or(0.0) < 4.0 || n["h"].as_f64().unwrap_or(0.0) < 4.0,
        _ => false,
    }
}
fn samla(n: &Json, ut: &mut Vec<(String, f64, bool)>) {
    let ch = n["children"].as_arr();
    if !ch.is_empty() { for c in ch { samla(c, ut); } return; }
    if n["type"].as_str() == Some("group") || liten(n) { return; }
    if let (Some(id), Some((v, grad))) = (n["id"].as_str(), fyllning(n)) { ut.push((id.to_string(), v, grad)); }
}
let mut former = vec![];
for cel in j["cels"].as_arr() {
    for n in cel["nodes"].as_arr() { samla(n, &mut former); }
}
check!(former.len() > 20, "för få former: {}", former.len());

let mut rader: Vec<String> = vec![];
let mut pass = 0;
for (i, (id, v, grad)) in former.iter().enumerate() {
    // täck med papper
    rader.push(format!(r#"{{"op":"paint","layer":"{lager}","in":["{id}"],"color":"{papper}","form":"flat","facing":[0,0,1],"brush":"marker","weight":18,"decisive":0,"hand":0}}"#));
    let morker = (1.0 - v).clamp(0.0, 1.0);
    let seed = i as i64 + 1;
    if *grad {
        // himmel: glesa vågräta linjer
        rader.push(format!(r#"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":0,"spacing":9,"length":[60,160],"jitter":0.15,"weight":1.1,"color":"{black}","seed":{seed}}}"#));
        pass += 1;
        continue;
    }
    if morker < 0.12 { continue; }
    let vrid = ((i * 37) % 30) as f64 - 15.0; // olika vinkel per form, som en gravör
    let sp = 15.0 - 11.0 * morker; // 15 px (ljust) .. 4 px (svart)
    let w = 1.0 + 1.2 * morker;
    rader.push(format!(r#"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":{},"spacing":{sp:.1},"length":[14,40],"jitter":0.25,"weight":{w:.2},"color":"{black}","seed":{seed}}}"#, 40.0 + vrid));
    pass += 1;
    if morker > 0.42 {
        rader.push(format!(r#"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":{},"spacing":{:.1},"length":[12,34],"jitter":0.25,"weight":{w:.2},"color":"{black}","seed":{}}}"#, -50.0 + vrid, sp * 1.25, seed + 500));
        pass += 1;
    }
    if morker > 0.72 {
        rader.push(format!(r#"{{"op":"hatch","layer":"{lager}","in":["{id}"],"angle":{},"spacing":{:.1},"length":[10,26],"jitter":0.3,"weight":{w:.2},"color":"{black}","seed":{}}}"#, 85.0 + vrid, sp * 1.5, seed + 900));
        pass += 1;
    }
}
std::fs::write(&a[3], rader.join("\n") + "\n")?;
println!("{} former → {} skrafferingspass, {} rader → {}", former.len(), pass, rader.len(), a[3]);
