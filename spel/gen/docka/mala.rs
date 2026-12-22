//! KLAD målar en docka eller en del av en: varje form får grundfärg, skuggsida, ljuskant och tusch med tryck, i målarordning.
//! `klad new/apply/strokes` körs en gång per ark (många motiv i samma bundle), så att uppstarten inte kostar per motiv.
use super::{svg::{Form, P}, drag::{Del, Motiv}}; use rsk::prelude::*;
pub const KLAD: &str = "/home/claude/klad_bygg/klad/target/linux/release/klad"; pub const TUSCH: &str = "#241C16";
/// bildpunkter på KLAD:s duk per enhet i motivet
const S: f32 = 5.0;
fn d(p: &[P], o: f32, sluten: bool) -> String { let mut s = String::new(); for (i, q) in p.iter().enumerate() { s += &format!("{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, q.0 * S + o, q.1 * S + o); } if sluten { s.push('Z'); } s }
fn hex(h: &str, op: f32) -> [u8; 4] { let h = h.trim_start_matches('#'); let h6: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.into() }; let k = |i: usize| u8::from_str_radix(h6.get(i..i + 2).unwrap_or("00"), 16).unwrap_or(0); [k(0), k(2), k(4), (255.0 * op).round().clamp(2.0, 255.0) as u8] }
fn yta(p: &[P]) -> f32 { let mut s = 0.0; for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); s += a.0 * b.1 - b.0 * a.1; } (s / 2.0).abs() }
pub fn morka(h: &str, f: f32) -> String { let c = hex(h, 1.0); let g = |v: u8| (v as f32 * f).round().clamp(0.0, 255.0) as u8; format!("#{:02x}{:02x}{:02x}", g(c[0]), g(c[1]), g(c[2])) }
pub fn mala(ark: &str, motiv: &[(String, Vec<Form>)], dir: &str) -> Result<Vec<Motiv>> {
    let bundle = format!("{dir}/{ark}.klad"); if exists(&bundle) { rm(&bundle)?; }
    sh!("{KLAD} new {bundle} --width 4600 --height 3400")?;
    let mut bas = vec![r#"{"op":"add","layer":{"kind":"vector","id":"f"}}"#.to_string()]; let mut ops = vec![];
    for l in ["skugga", "ljus", "tusch", "linje"] { bas.push(format!(r#"{{"op":"add","layer":{{"kind":"paint","id":"{l}"}}}}"#)); }
    for (m, (_, former)) in motiv.iter().enumerate() { for (i, f) in former.iter().enumerate() {
        let id = format!("m{m}f{i}");
        if f.linje > 0.0 { bas.push(format!(r#"{{"op":"add","node":{{"type":"path","id":"{id}","d":"{}"}},"in":"f"}}"#, d(&f.p, O, false))); ops.push((m, i, "linje", format!(r#"{{"op":"ink","layer":"linje","from":["{id}"],"weight":{:.1},"light":[-0.6,-0.8],"color":"{}","seed":{}}}"#, f.linje * S * 1.15, nr(m, i), m * 97 + i))); continue; }
        bas.push(format!(r#"{{"op":"add","node":{{"type":"path","id":"{id}","d":"{}"}},"in":"f"}}"#, d(&f.p, O, true)));
        let st = yta(&f.p).sqrt();
        let (bx, by) = f.p.iter().fold(((f32::MAX, f32::MIN), (f32::MAX, f32::MIN)), |a, q| ((a.0.0.min(q.0), a.0.1.max(q.0)), (a.1.0.min(q.1), a.1.1.max(q.1)))); let tunn = (bx.1 - bx.0).min(by.1 - by.0);
        if st > 7.0 && tunn > 2.5 && bx.1 - bx.0 < 420.0 { let dj = (st * 0.16).clamp(1.2, 14.0) * S; ops.push((m, i, "ljus-skugga", format!(r#"{{"op":"light","from":["{id}"],"light":[-0.6,-0.8],"shade":"skugga","rim":"ljus","depth":{dj:.1},"soft":1,"rimWidth":{:.1},"shadeColor":"{}","rimColor":"{}"}}"#, (st * 0.045).clamp(0.6, 3.0) * S, nr(m, i), nr(m, i)))); }
        if f.kontur > 0.0 { ops.push((m, i, "tusch", format!(r#"{{"op":"ink","layer":"tusch","from":["{id}"],"weight":{:.1},"light":[-0.6,-0.8],"color":"{}","seed":{}}}"#, f.kontur * S * 1.1, nr(m, i), m * 97 + i))); }
    } }
    let fil = format!("{dir}/{ark}.jsonl"); write(&fil, bas.join("\n"))?; sh!("{KLAD} apply {bundle} --file {fil}")?;
    // en form som är för tunn för en skuggsida vägrar KLAD: den operationen stryks och arket körs om (formen får bara tusch)
    let mut rader: Vec<String> = ops.iter().map(|o| o.3.clone()).collect(); let of = format!("{dir}/{ark}_m.jsonl"); let mut strukna = 0;
    loop { write(&of, rader.join("\n"))?; let (kod, _, fel) = sh_full(&format!("{KLAD} apply {bundle} --file {of}"))?; if kod == 0 { break; }
        let n = re(r"op (\d+)").captures(&fel).and_then(|c| c[1].parse::<usize>().ok()).unwrap_or(0); strukna += 1; if n == 0 || n > rader.len() || strukna > 60 { bail!("KLAD vägrade {ark}: {fel}"); } rader.remove(n - 1); }
    // läs ut dragen: färgen är formens nummer
    let mut fynd: HashMap<(usize, usize), [Vec<Del>; 3]> = HashMap::new();
    for (k, l) in [(0, "skugga"), (1, "ljus")] { let v = parse_json(&sh!("{KLAD} strokes {bundle} {l} --json")?)?;
        for f in v["fills"].as_array().into_iter().flatten() { let ringar = snitt(f); if !ringar.is_empty() { fynd.entry(fran_nr(f["color"].as_str().unwrap_or(""))).or_default()[k].push(Del::Yta { farg: 0, ringar }); } } }
    for l in ["tusch", "linje"] { let v = parse_json(&sh!("{KLAD} strokes {bundle} {l} --json")?)?;
        for t in v["strokes"].as_array().into_iter().flatten() { if let Some(b) = drag_ur(t) { fynd.entry(fran_nr(t["color"].as_str().unwrap_or(""))).or_default()[2].push(b); } } }
    Ok(motiv.iter().enumerate().map(|(m, (namn, former))| {
        let mut pal: Vec<[u8; 4]> = vec![]; let mut delar = vec![];
        let mut farg = |c: [u8; 4]| -> u8 { match pal.iter().position(|x| *x == c) { Some(i) => i as u8, None if pal.len() < 250 => { pal.push(c); (pal.len() - 1) as u8 } None => 0 } };
        let mix = |a: [u8; 4], b: [u8; 4], t: f32| -> [u8; 4] { let g = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8; [g(0), g(1), g(2), a[3]] };
        for (i, f) in former.iter().enumerate() {
            let c = hex(&f.farg, f.opacitet); let fy = fynd.remove(&(m, i)).unwrap_or_default(); let [sk, lj, tu] = fy;
            if f.linje == 0.0 { delar.push(Del::Yta { farg: farg(c), ringar: vec![glesa(&f.p, 0.12).iter().map(|q| (q.0 * E, q.1 * E)).collect()] }); }
            let s = farg(mix(c, hex(&morka(&f.farg, 0.55), 1.0), 0.45)); let l = farg(mix(c, [255, 241, 204, 255], 0.38)); let t = if f.linje > 0.0 { farg(c) } else { farg(hex(TUSCH, 1.0)) };
            for (v, n) in [(sk, s), (lj, l), (tu, t)] { for d in v { delar.push(match d { Del::Yta { ringar, .. } => Del::Yta { farg: n, ringar }, Del::Band { pkt, .. } => Del::Band { farg: n, pkt }, x => x }); } }
        }
        Motiv { namn: namn.clone(), palett: pal, delar }
    }).collect())
}
/// motivets enheter per förlagsenhet (formatet lagrar halva enheter)
pub const E: f32 = 4.0; const O: f32 = 1200.0;
fn nr(m: usize, i: usize) -> String { format!("#{:06x}", m * 512 + i + 1) }
fn fran_nr(c: &str) -> (usize, usize) { let v = usize::from_str_radix(c.trim_start_matches('#').get(..6).unwrap_or("0"), 16).unwrap_or(0).saturating_sub(1); (v / 512, v % 512) }
fn till(x: f64, y: f64) -> P { ((x as f32 - O) / S * E, (y as f32 - O) / S * E) }
fn glesa(p: &[P], tol: f32) -> Vec<P> { if p.len() < 5 { return p.to_vec(); } let mut v: Vec<(f32, f32, f32)> = p.iter().map(|q| (q.0, q.1, 0.0)).collect(); let h = v.len() / 2; let b = v.split_off(h); v.push(b[0]); let mut b = b; b.push((p[0].0, p[0].1, 0.0)); let mut ut = vec![]; rdp(&v, tol, &mut ut); rdp(&b, tol, &mut ut); ut.iter().map(|q| (q.0, q.1)).collect() }
fn rdp(p: &[(f32, f32, f32)], tol: f32, ut: &mut Vec<(f32, f32, f32)>) {
    if p.len() < 3 { ut.extend_from_slice(&p[..p.len().saturating_sub(1)]); return; }
    let (a, b) = (p[0], p[p.len() - 1]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l2 = (dx * dx + dy * dy).max(1e-6); let (mut mi, mut md) = (0, 0.0f32);
    for (i, q) in p.iter().enumerate().take(p.len() - 1).skip(1) { let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / l2).clamp(0.0, 1.0); let av = (q.0 - a.0 - dx * t).hypot(q.1 - a.1 - dy * t) + (q.2 - (a.2 + (b.2 - a.2) * t)).abs(); if av > md { md = av; mi = i; } }
    if md > tol { rdp(&p[..=mi], tol, ut); rdp(&p[mi..], tol, ut); } else { ut.push(a); }
}
/// en KLAD-fyllning med sina snitt → ringar
fn snitt(f: &Value) -> Vec<Vec<P>> {
    use geo::{BooleanOps, LineString, MultiPolygon, Polygon, Simplify, Area};
    let ring = |v: &Value| -> MultiPolygon<f64> { MultiPolygon::new(vec![Polygon::new(LineString::from(v.as_array().into_iter().flatten().map(|p| (p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0))).collect::<Vec<_>>()), vec![])]) };
    let mut y = ring(&f["polygon"]).simplify(&0.4);
    for c in f["cuts"].as_array().into_iter().flatten() { let k = ring(&c["polygon"]).simplify(&0.4); y = if c["keep"].as_str() == Some("inside") { y.intersection(&k) } else { y.difference(&k) }; }
    let y = y.simplify(&0.7); let mut ut = vec![];
    for p in y.0 { if p.unsigned_area() < 40.0 { continue; } let v: Vec<P> = p.exterior().0.iter().map(|c| till(c.x, c.y)).collect(); if v.len() > 3 { ut.push(v[..v.len() - 1].to_vec()); } for h in p.interiors() { let mut v: Vec<P> = h.0.iter().map(|c| till(c.x, c.y)).collect(); v.pop(); if v.len() > 2 { ut.push(v); } } }
    ut
}
fn drag_ur(t: &Value) -> Option<Del> {
    let p: Vec<(f64, f64, f64)> = t["points"].as_array()?.iter().map(|p| (p[0].as_f64().unwrap_or(0.0), p[1].as_f64().unwrap_or(0.0), p[2].as_f64().unwrap_or(1.0))).collect(); if p.len() < 2 { return None; }
    let st = t["size"].as_f64().unwrap_or(4.0) as f32 / S * E;
    // KLAD:s tryck går ner mot noll i ändarna; linjen behåller minst en tredjedel, så konturen inte bryts där två drag möts
    let v: Vec<(f32, f32, f32)> = p.iter().map(|q| { let (x, y) = till(q.0, q.1); (x, y, st * 0.5 * (q.2 as f32).max(0.42)) }).collect();
    let mut ut = vec![]; rdp(&v, 0.55, &mut ut); ut.push(*v.last()?); Some(Del::Band { farg: 0, pkt: ut })
}
