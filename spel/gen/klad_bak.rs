#!/usr/bin/env rx
---
[dependencies]
geo = "0.29"
---
//! gen: probe: facit – KLAD själv målar miljömotiven (löv, gräs, vass, tusch, skraffering, penselmålning) att jämföra penseln med — design/klad_motiv.rs → ut/klad.svg + ut/klad.bin
// Formerna byggs här i Rust. KLAD målar dem i en bundle (klad apply), dragen läses ut (klad strokes --json),
// fyllningarnas snitt räknas med geo, punkterna förenklas, färgerna samlas i en palett per motiv och allt
// packas med src/klad_drag.rs – samma fil som packar upp i wasm. JSON är bara ett mellansteg här.
#[path = "../design/klad_motiv.rs"] mod frö;
#[path = "../src/klad_drag.rs"] mod drag;
use geo::{BooleanOps, Polygon, LineString, MultiPolygon, Simplify};
use geo::orient::{Orient, Direction};
use frö::{S, LJUS, KONTUR};

const KLAD: &str = "/home/claude/klad_bygg/klad/target/linux/release/klad";
const O: (f32, f32) = (1024.0, 1900.0); // symbolens fot på duken

struct Slump(u64);
impl Slump {
    fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 40) as f32 / (1u64 << 24) as f32 }
    fn m(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
/// symbolkoordinat → dukkoordinat
fn d(x: f32, y: f32) -> (f32, f32) { (O.0 + x * S, O.1 + y * S) }
fn poly_d(p: &[(f32, f32)]) -> String { p.iter().enumerate().map(|(i, q)| { let c = d(q.0, q.1); format!("{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, c.0, c.1) }).collect::<String>() + "Z" }
/// klumpig sluten form (polärt brus)
fn klump(s: &mut Slump, cx: f32, cy: f32, rx: f32, ry: f32, n: usize, ojamn: f32) -> Vec<(f32, f32)> {
    let fas: Vec<f32> = (0..3).map(|_| s.m(0.0, 6.283)).collect();
    (0..n).map(|i| { let a = i as f32 / n as f32 * 6.283; let r = 1.0 + ojamn * ((a * 2.0 + fas[0]).sin() * 0.5 + (a * 3.0 + fas[1]).sin() * 0.3 + (a * 5.0 + fas[2]).sin() * 0.2); (cx + a.cos() * rx * r, cy + a.sin() * ry * r) }).collect()
}
/// ett avsmalnande band längs en kvadratisk kurva (gren, palmblad, stam)
fn band(a: (f32, f32), k: (f32, f32), b: (f32, f32), w0: f32, w1: f32, n: usize) -> Vec<(f32, f32)> {
    let pkt = |t: f32| { let u = 1.0 - t; (u * u * a.0 + 2.0 * u * t * k.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * k.1 + t * t * b.1) };
    let (mut v, mut h) = (vec![], vec![]);
    for i in 0..=n { let t = i as f32 / n as f32; let (p, q) = (pkt((t - 0.01).max(0.0)), pkt((t + 0.01).min(1.0))); let (dx, dy) = (q.0 - p.0, q.1 - p.1); let l = (dx * dx + dy * dy).sqrt().max(1e-4); let w = w0 + (w1 - w0) * t; let c = pkt(t); v.push((c.0 - dy / l * w, c.1 + dx / l * w)); h.push((c.0 + dy / l * w, c.1 - dx / l * w)); }
    v.extend(h.into_iter().rev()); v
}
fn ljus() -> String { format!("[{},{}]", LJUS.0, LJUS.1) }

/// ett motiv under bygge: former på vektorlagret, målarlager (fri ordning?) och KLAD-operationer
#[derive(Default)]
struct Bygg { former: Vec<(String, String)>, lager: Vec<(&'static str, bool)>, ops: Vec<String>, egna: Vec<(usize, Ra, [f32; 4])>, klipp: Vec<(&'static str, Vec<Vec<(f32, f32)>>)> }
impl Bygg {
    fn form(&mut self, id: &str, p: &[(f32, f32)]) { self.former.push((id.into(), poly_d(p))); }
    fn lager(&mut self, id: &'static str, fri: bool) -> &'static str { self.lager.push((id, fri)); id }
    fn op(&mut self, s: String) { self.ops.push(s); }
    /// grundmålning: en platt yta i formens färg under penseldragen (som en målares underlag)
    fn grund(&mut self, lager: &'static str, p: &[(f32, f32)], farg: &str) { let i = self.lager.iter().position(|l| l.0 == lager).unwrap_or(0); self.yta(i, p.to_vec(), farg); }
    /// lagrets färg hålls inom formen (penseldrag som går över kanten klipps, som maskering)
    fn klipp(&mut self, lager: &'static str, p: &[(f32, f32)]) { if let Some(k) = self.klipp.iter_mut().find(|k| k.0 == lager) { k.1.push(p.to_vec()); } else { self.klipp.push((lager, vec![p.to_vec()])); } }
    /// en egen yta (t.ex. lövverkets mörka kärna) i symbolenheter
    fn yta(&mut self, lager: usize, p: Vec<(f32, f32)>, farg: &str) { self.egna.push((lager, Ra::Yta(vec![p]), hex(farg, 1.0))); }
}
#[derive(Clone)]
enum Ra { Yta(Vec<Vec<(f32, f32)>>), Band(Vec<(f32, f32, f32)>), Blad((f32, f32), (f32, f32), f32) }

fn hex(h: &str, op: f32) -> [f32; 4] {
    let h = h.trim_start_matches('#'); let k = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255) as f32;
    [k(0), k(2), k(4), if h.len() >= 8 { k(6) * op } else { 255.0 * op }]
}
fn morka(h: &str, f: f32) -> String { let c = hex(h, 1.0); format!("#{:02x}{:02x}{:02x}", (c[0] * f) as u8, (c[1] * f) as u8, (c[2] * f.powf(0.8)) as u8) }

// ---------------- motiven ----------------
fn lovverk(b: &mut Bygg, s: &mut Slump, klumpar: &[Vec<(f32, f32)>], massa: (f32, f32, f32, f32), farg: &str, blad: f32, tathet: f32, karna_lager: usize, lov: &str) {
    let (mx, my, rx, ry) = massa;
    b.form("massa", &klump(s, mx, my, rx, ry, 24, 0.0));
    let mut ids = vec![];
    for (i, k) in klumpar.iter().enumerate() {
        let id = format!("kl{}_{i}", b.former.len()); b.form(&id, k); ids.push(format!("{id:?}"));
        // mörk, något mindre kärna under klumpen (KLAD:s eget råd)
        let (cx, cy) = (k.iter().map(|p| p.0).sum::<f32>() / k.len() as f32, k.iter().map(|p| p.1).sum::<f32>() / k.len() as f32);
        b.yta(karna_lager, k.iter().map(|p| (cx + (p.0 - cx) * 0.9, cy + (p.1 - cy) * 0.9)).collect(), &morka(farg, 0.55));
    }
    b.op(format!(r#"{{"op":"foliage","layer":"{lov}","in":[{}],"color":"{farg}","light":{},"leaf":{:.1},"density":{:.2},"mass":"massa","seed":{}}}"#, ids.join(","), ljus(), blad * S * frö::LOV, tathet * frö::TATHET, (s.f() * 1e6) as u32));
}
fn gras(b: &mut Bygg, s: &mut Slump, lager: &str, bredd: f32, hojd: f32, blad: f32, farg: &str, tathet: f32, vind: f32) {
    let id = format!("fot{}", b.former.len());
    b.form(&id, &[(-bredd, 3.0), (-bredd * 0.9, -hojd), (bredd * 0.9, -hojd), (bredd, 3.0)]);
    b.op(format!(r#"{{"op":"grass","layer":"{lager}","in":["{id}"],"color":"{farg}","light":{},"blade":{:.1},"far":0.75,"edge":1.5,"density":{:.2},"wind":{vind},"seed":{}}}"#, ljus(), blad * S, tathet * frö::GRAS, (s.f() * 1e6) as u32));
}

fn busk(s: &mut Slump, farg: &str) -> Bygg {
    let mut b = Bygg::default();
    let karna = b.lager.len(); b.lager("karna", false); let lov = b.lager("lov", true); let gr = b.lager("gras", true);
    let (r, h) = (s.m(55.0, 90.0), s.m(70.0, 105.0));
    let n = s.m(3.0, 5.99) as usize;
    let klumpar: Vec<Vec<(f32, f32)>> = (0..n).map(|i| { let t = i as f32 / (n - 1) as f32 - 0.5; let ry = h * s.m(0.38, 0.52) * (1.0 - t.abs() * 0.5); let rx = r * s.m(0.38, 0.52); klump(s, t * r * 1.1, -ry * 0.95, rx, ry, 16, 0.12) }).collect();
    lovverk(&mut b, s, &klumpar, (0.0, -h * 0.5, r * 1.05, h * 0.55), farg, 7.0, 1.4, karna, lov);
    gras(&mut b, s, gr, r * 1.15, 6.0, 12.0, "#5a7a3a", 1.2, 6.0);
    b
}
fn trad(s: &mut Slump, oliv: bool, krona: &str, stam: &str) -> Bygg {
    let mut b = Bygg::default();
    let st = b.lager("stam", false); let ink = b.lager("ink", false);
    let karna = b.lager.len(); b.lager("karna", false); let lov = b.lager("lov", true); let gr = b.lager("gras", true);
    let h = if oliv { s.m(260.0, 360.0) } else { s.m(400.0, 540.0) };
    let bx = s.m(-20.0, 20.0) * if oliv { 2.0 } else { 0.6 };
    // stam + grenar som avsmalnande band, målade som cylindrar och tuschade
    let mut stamdelar = vec![band((0.0, 0.0), (bx * 0.3 - if oliv { 18.0 } else { 0.0 }, -h * 0.3), (bx, -h * 0.58), if oliv { 18.0 } else { 14.0 }, 7.0, 10)];
    let n = s.m(3.0, 5.0) as usize;
    let toppar: Vec<(f32, f32)> = (0..n).map(|i| (bx + s.m(-1.0, 1.0) * h * 0.26 + (i as f32 - (n - 1) as f32 / 2.0) * h * 0.1, -h * s.m(0.62, 0.88))).collect();
    for t in &toppar { stamdelar.push(band((bx, -h * 0.56), ((bx + t.0) / 2.0, t.1 * 0.82), *t, 5.0, 2.0, 8)); }
    let mut ids = vec![];
    for (i, p) in stamdelar.iter().enumerate() { let id = format!("st{i}"); b.form(&id, p); b.klipp(st, p); b.grund(st, p, &morka(stam, 0.85)); ids.push(format!("{id:?}")); }
    let ids = ids.join(",");
    b.op(format!(r#"{{"op":"paint","layer":"{st}","in":[{ids}],"color":"{stam}","form":"cylinder","axis":90,"light":{},"weight":{:.1},"seed":{}}}"#, ljus(), frö::STAM * S * frö::PENSEL, (s.f() * 1e6) as u32));
    b.op(format!(r#"{{"op":"hatch","layer":"{st}","in":[{ids}],"along":true,"spacing":{:.1},"length":[{:.0},{:.0}],"weight":{:.1},"brush":"ink","color":"{}","opacity":0.6,"seed":{}}}"#, 5.0 * S * frö::GLES, 8.0 * S, 22.0 * S, 0.8 * S, morka(stam, 0.6), (s.f() * 1e6) as u32));
    b.op(format!(r#"{{"op":"ink","layer":"{ink}","from":[{ids}],"weight":{:.1},"light":{},"color":"{KONTUR}","seed":{}}}"#, 2.2 * S, ljus(), (s.f() * 1e6) as u32));
    let klumpar: Vec<Vec<(f32, f32)>> = toppar.iter().map(|t| { let (rx, ry) = (h * s.m(0.15, 0.22), h * s.m(0.1, 0.15)); klump(s, t.0, t.1, rx, ry, 18, 0.14) }).collect();
    let (cx, cy) = (toppar.iter().map(|t| t.0).sum::<f32>() / n as f32, toppar.iter().map(|t| t.1).sum::<f32>() / n as f32);
    lovverk(&mut b, s, &klumpar, (cx, cy, h * 0.42, h * 0.26), krona, if oliv { 5.5 } else { 8.0 }, 1.3, karna, lov);
    gras(&mut b, s, gr, 36.0, 5.0, 12.0, "#5a7a3a", 1.2, 6.0);
    b
}
fn palm(s: &mut Slump, krona: &str, stam: &str) -> Bygg {
    let mut b = Bygg::default();
    let st = b.lager("stam", false); let ink = b.lager("ink", false);
    let karna = b.lager.len(); b.lager("karna", false); let lov = b.lager("lov", true); let gr = b.lager("gras", true);
    let h = s.m(420.0, 560.0); let bx = s.m(-60.0, 60.0);
    let topp = (bx, -h);
    let sp = band((0.0, 0.0), (bx * 0.2, -h * 0.5), topp, 11.0, 7.0, 14);
    b.form("stamf", &sp); b.klipp(st, &sp); b.grund(st, &sp, &morka(stam, 0.85));
    b.op(format!(r#"{{"op":"paint","layer":"{st}","in":["stamf"],"color":"{stam}","form":"cylinder","axis":90,"light":{},"weight":{:.1},"seed":{}}}"#, ljus(), frö::STAM * S * frö::PENSEL, (s.f() * 1e6) as u32));
    // stammens ringar: korta tvärstreck
    b.op(format!(r#"{{"op":"hatch","layer":"{st}","in":["stamf"],"angle":0,"spacing":{:.1},"length":[{:.0},{:.0}],"weight":{:.1},"brush":"ink","color":"{}","opacity":0.7,"seed":{}}}"#, 9.0 * S * frö::GLES, 8.0 * S, 18.0 * S, 0.9 * S, morka(stam, 0.55), (s.f() * 1e6) as u32));
    b.op(format!(r#"{{"op":"ink","layer":"{ink}","from":["stamf"],"weight":{:.1},"light":{},"color":"{KONTUR}","seed":{}}}"#, 2.2 * S, ljus(), (s.f() * 1e6) as u32));
    // bladen: smala bågar ut från toppen, lövade längs kanten
    let n = 8;
    let blad: Vec<Vec<(f32, f32)>> = (0..n).map(|i| { let a = -3.14159 + (i as f32 + 0.5) / n as f32 * 3.14159 + s.m(-0.15, 0.15); let l = s.m(130.0, 190.0); let slut = (topp.0 + a.cos() * l, topp.1 + a.sin() * l * 0.55 + l * 0.35); let kn = (topp.0 + a.cos() * l * 0.5, topp.1 + a.sin() * l * 0.5 - 30.0); band(topp, kn, slut, 14.0, 2.0, 10) }).collect();
    lovverk(&mut b, s, &blad, (topp.0, topp.1 + 20.0, 200.0, 110.0), krona, 6.0, 1.6, karna, lov);
    gras(&mut b, s, gr, 30.0, 5.0, 12.0, "#5a7a3a", 1.2, 6.0);
    b
}
fn vass(s: &mut Slump, farg: &str, torr: &str) -> Bygg {
    let mut b = Bygg::default();
    let gr = b.lager("vass", true);
    let bredd = s.m(50.0, 80.0);
    let (h1, v1, h2, v2) = (s.m(55.0, 80.0), s.m(-8.0, 10.0), s.m(30.0, 45.0), s.m(-6.0, 6.0));
    gras(&mut b, s, gr, bredd, 12.0, h1, farg, 1.6, v1);
    gras(&mut b, s, gr, bredd * 0.7, 6.0, h2, torr, 1.0, v2);
    b
}
fn tuva(s: &mut Slump, farg: &str) -> Bygg {
    let mut b = Bygg::default();
    let gr = b.lager("gras", true);
    let (br, h, v) = (s.m(26.0, 48.0), s.m(10.0, 18.0), s.m(-8.0, 8.0));
    gras(&mut b, s, gr, br, 5.0, h, farg, 1.3, v);
    b
}
fn sten(s: &mut Slump, farg: &str) -> Bygg {
    let mut b = Bygg::default();
    let m = b.lager("sten", false); let ink = b.lager("ink", false); let gr = b.lager("gras", true);
    let (r, h) = (s.m(30.0, 75.0), s.m(25.0, 55.0));
    let mut p = klump(s, 0.0, -h * 0.5, r, h * 0.55, 20, 0.1);
    for q in p.iter_mut() { q.1 = q.1.min(2.0); } // platt mot marken
    b.form("stenf", &p); b.klipp(m, &p); b.grund(m, &p, &morka(farg, 0.85));
    b.op(format!(r#"{{"op":"paint","layer":"{m}","in":["stenf"],"color":"{farg}","form":"round","light":{},"weight":{:.1},"seed":{}}}"#, ljus(), 4.0 * S * frö::PENSEL, (s.f() * 1e6) as u32));
    b.op(format!(r#"{{"op":"hatch","layer":"{m}","in":["stenf"],"angle":-35,"spacing":{:.1},"length":[{:.0},{:.0}],"weight":{:.1},"brush":"ink","color":"{}","opacity":0.35,"seed":{}}}"#, 7.0 * S * frö::GLES, 5.0 * S, 14.0 * S, 0.7 * S, morka(farg, 0.5), (s.f() * 1e6) as u32));
    b.op(format!(r#"{{"op":"ink","layer":"{ink}","from":["stenf"],"weight":{:.1},"light":{},"color":"{KONTUR}","seed":{}}}"#, 2.4 * S, ljus(), (s.f() * 1e6) as u32));
    gras(&mut b, s, gr, r * 1.1, 4.0, 10.0, "#6a7a3e", 0.9, 6.0);
    b
}
fn hus(s: &mut Slump, vagg: &str) -> Bygg {
    let mut b = Bygg::default();
    let m = b.lager("puts", false); let skugga = b.lager.len(); b.lager("skugga", false); let ink = b.lager("ink", false); let gr = b.lager("gras", true);
    let (bb, h) = (s.m(380.0, 600.0), s.m(260.0, 360.0));
    let vp = [(-bb / 2.0, 0.0), (-bb / 2.0 + 4.0, -h), (bb / 2.0 - 4.0, -h), (bb / 2.0, 0.0)]; b.form("vagg", &vp); b.klipp(m, &vp); b.grund(m, &vp, vagg);
    let varn = [(-bb / 2.0 - 6.0, -h), (-bb / 2.0 - 6.0, -h - 22.0), (bb / 2.0 + 6.0, -h - 22.0), (bb / 2.0 + 6.0, -h)]; b.form("varn", &varn); b.klipp(m, &varn); b.grund(m, &varn, vagg);
    let dx = s.m(-0.3, 0.15) * bb;
    let mut dorr = vec![(dx - 42.0, 0.0), (dx - 42.0, -130.0)];
    for i in 0..=8 { let a = 3.14159 * (1.0 - i as f32 / 8.0); dorr.push((dx + a.cos() * 42.0, -130.0 - a.sin() * 42.0)); }
    dorr.push((dx + 42.0, 0.0));
    b.form("dorr", &dorr); b.klipp(m, &dorr); b.grund(m, &dorr, "#3a2a1c");
    let fonster = s.f() > 0.25;
    if fonster { let (fx, fy) = (dx + 90.0, -h * 0.7); b.form("fonster", &[(fx, fy), (fx + 44.0, fy), (fx + 44.0, fy + 40.0), (fx, fy + 40.0)]); }
    let n = s.m(4.0, 7.0) as usize;
    let mut bjalkar = vec![];
    for i in 0..n { let x = -bb / 2.0 + 30.0 + i as f32 * (bb - 60.0) / (n - 1) as f32; let id = format!("bj{i}"); b.form(&id, &[(x - 5.0, -h + 6.0), (x - 5.0, -h + 18.0), (x + 22.0, -h + 18.0), (x + 22.0, -h + 6.0)]); bjalkar.push(format!("{id:?}")); }
    let bj = bjalkar.join(",");
    let sd = (s.f() * 1e6) as u32;
    b.op(format!(r#"{{"op":"paint","layer":"{m}","in":["vagg","varn"],"color":"{vagg}","form":"flat","facing":[0,0,1],"light":{},"angle":8,"weight":{:.1},"vary":0.15,"seed":{sd}}}"#, ljus(), frö::VAGG * S * frö::PENSEL));
    // puts: glesa korta streck
    b.op(format!(r#"{{"op":"hatch","layer":"{m}","in":["vagg"],"angle":12,"spacing":{:.1},"length":[{:.0},{:.0}],"jitter":0.6,"weight":{:.1},"brush":"ink","color":"{}","opacity":0.25,"seed":{}}}"#, 26.0 * S * frö::GLES, 6.0 * S, 16.0 * S, 0.8 * S, morka(vagg, 0.7), sd + 1));
    b.op(format!(r##"{{"op":"paint","layer":"{m}","in":["dorr"],"color":"#4a3424","form":"flat","facing":[0,0,1],"light":{},"angle":90,"weight":{:.1},"seed":{}}}"##, ljus(), 4.0 * S * frö::PENSEL, sd + 2));
    b.op(format!(r##"{{"op":"hatch","layer":"{m}","in":["dorr"],"angle":90,"spacing":{:.1},"length":[{:.0},{:.0}],"weight":{:.1},"brush":"ink","color":"#2a1e14","opacity":0.8,"seed":{}}}"##, 12.0 * S * frö::GLES, 120.0 * S, 300.0 * S, 1.0 * S, sd + 3));
    if fonster { b.op(format!(r##"{{"op":"paint","layer":"{m}","in":["fonster"],"color":"#2e241a","form":"flat","facing":[0,0,1],"light":{},"weight":{:.1},"seed":{}}}"##, ljus(), 3.0 * S * frö::PENSEL, sd + 4)); }
    b.op(format!(r##"{{"op":"paint","layer":"{m}","in":[{bj}],"color":"#6b4a2b","form":"cylinder","axis":0,"light":{},"weight":{:.1},"seed":{}}}"##, ljus(), 2.5 * S * frö::PENSEL, sd + 5));
    // skuggan under bröstvärnet och på högra delen (egna ytor, halvgenomskinliga)
    b.egna.push((skugga, Ra::Yta(vec![vec![(-bb / 2.0 + 4.0, -h), (bb / 2.0 - 4.0, -h), (bb / 2.0 - 4.0, -h + 16.0), (-bb / 2.0 + 4.0, -h + 10.0)]]), [40.0, 28.0, 20.0, 60.0]));
    b.egna.push((skugga, Ra::Yta(vec![vec![(bb * 0.22, 0.0), (bb * 0.22, -h), (bb / 2.0 - 4.0, -h), (bb / 2.0, 0.0)]]), [40.0, 28.0, 20.0, 30.0]));
    let mut alla = vec!["\"vagg\"".to_string(), "\"varn\"".into(), "\"dorr\"".into()]; if fonster { alla.push("\"fonster\"".into()); }
    b.op(format!(r#"{{"op":"ink","layer":"{ink}","from":[{}],"weight":{:.1},"light":{},"color":"{KONTUR}","seed":{}}}"#, alla.join(","), 2.4 * S, ljus(), sd + 6));
    b.op(format!(r#"{{"op":"ink","layer":"{ink}","from":[{bj}],"weight":{:.1},"light":{},"color":"{KONTUR}","seed":{}}}"#, 1.4 * S, ljus(), sd + 7));
    gras(&mut b, s, gr, bb * 0.55, 5.0, 13.0, "#6a7a3e", 0.8, 6.0);
    b
}

// ---------------- KLAD kör, dragen läses ut ----------------
fn mala(namn: &str, b: &Bygg, dir: &str) -> Result<Vec<Vec<(Ra, [f32; 4])>>> {
    let bundle = format!("{dir}/{namn}.klad");
    rm(&bundle)?;
    sh!("{KLAD} new {bundle}")?;
    let mut rader = vec![r#"{"op":"add","layer":{"kind":"vector","id":"form"}}"#.to_string()];
    for (id, _) in &b.lager { rader.push(format!(r#"{{"op":"add","layer":{{"kind":"paint","id":"{id}"}}}}"#)); }
    for (id, dd) in &b.former { rader.push(format!(r#"{{"op":"add","node":{{"type":"path","id":"{id}","d":"{dd}"}},"in":"form"}}"#)); }
    let fil = format!("{dir}/{namn}.jsonl");
    write(&fil, &(rader.join("\n") + "\n"))?;
    sh!("{KLAD} apply {bundle} --file {fil}")?;
    // målningen: en operation i taget (en del, som paintover, vill ha egen omgång)
    let opfil = format!("{dir}/{namn}_mal.jsonl");
    write(&opfil, &(b.ops.join("\n") + "\n"))?;
    let (kod, _, fel) = sh_full(&format!("{KLAD} apply {bundle} --file {opfil} --steps"))?;
    check!(kod == 0, "{namn}: KLAD vägrade: {fel}");
    let mut ut = vec![vec![]; b.lager.len()];
    for (li, (id, _)) in b.lager.iter().enumerate() {
        let j = parse_json(&sh!("{KLAD} strokes {bundle} {id} --json")?)?;
        for f in j["fills"].as_arr() { if let Some(r) = fyllning(f) { ut[li].push(r); } }
        for st in j["strokes"].as_arr() { if let Some(r) = drag_ur(st) { ut[li].push(r); } }
    }
    for (li, (id, _)) in b.lager.iter().enumerate() {
        let Some((_, former)) = b.klipp.iter().find(|k| k.0 == *id) else { continue };
        let mp = |v: &[(f32, f32)]| Polygon::new(LineString::from(v.iter().map(|p| (p.0 as f64, p.1 as f64)).collect::<Vec<_>>()), vec![]);
        let mut mask = MultiPolygon::new(vec![]);
        for f in former { mask = mask.union(&MultiPolygon::new(vec![mp(f)])); }
        ut[li] = ut[li].drain(..).filter_map(|(r, c)| match r {
            Ra::Band(p) => { let kant = drag::band_kant(&p); if kant.len() < 3 { return None; } let y = MultiPolygon::new(vec![mp(&kant)]).intersection(&mask).simplify(&0.25).orient(Direction::Default); let ringar = ringar_ur(y); if ringar.is_empty() { None } else { Some((Ra::Yta(ringar), c)) } }
            annat => Some((annat, c)),
        }).collect();
    }
    for (li, r, c) in &b.egna { ut[*li].insert(0, (r.clone(), *c)); }
    Ok(ut)
}
fn till(x: f64, y: f64) -> (f32, f32) { ((x as f32 - O.0) / S, (y as f32 - O.1) / S) }
fn pts(j: &Json) -> Vec<(f64, f64, f64)> { j.as_arr().iter().map(|p| { let a = p.as_arr(); (a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0), a.get(2).and_then(|v| v.as_f64()).unwrap_or(1.0)) }).collect() }
fn fyllning(f: &Json) -> Option<(Ra, [f32; 4])> {
    let ring = |p: &[(f64, f64, f64)]| Polygon::new(LineString::from(p.iter().map(|q| (q.0, q.1)).collect::<Vec<_>>()), vec![]);
    let p = pts(&f["polygon"]); if p.len() < 3 { return None; }
    let mut y = MultiPolygon::new(vec![ring(&p)]);
    for c in f["cuts"].as_arr() { let cp = pts(&c["polygon"]); if cp.len() < 3 { continue; } let cm = MultiPolygon::new(vec![ring(&cp)]); y = if c["keep"].text() == "inside" { y.intersection(&cm) } else { y.difference(&cm) }; }
    let y = y.simplify(&(0.6 * S as f64)).orient(Direction::Default);
    let ringar: Vec<Vec<(f32, f32)>> = ringar_ur(y).into_iter().map(|r| r.into_iter().map(|p| till(p.0 as f64, p.1 as f64)).collect()).collect();
    if ringar.is_empty() { return None; }
    let op = f["opacity"].as_f64().unwrap_or(1.0) as f32;
    Some((Ra::Yta(ringar), hex(&f["color"].text(), op)))
}
/// geo-polygoner → ringar (utan den upprepade slutpunkten)
fn ringar_ur(y: MultiPolygon<f64>) -> Vec<Vec<(f32, f32)>> {
    let mut ut = vec![];
    for pg in y.0 { for r in std::iter::once(pg.exterior()).chain(pg.interiors().iter()) { let v: Vec<(f32, f32)> = r.0.iter().map(|c| (c.x as f32, c.y as f32)).collect(); if v.len() >= 4 { ut.push(v[..v.len() - 1].to_vec()); } } }
    ut
}
/// Ramer–Douglas–Peucker på (x, y) med bredden som tredje dimension
fn rdp(p: &[(f32, f32, f32)], tol: f32, ut: &mut Vec<(f32, f32, f32)>) {
    if p.len() < 3 { ut.extend_from_slice(&p[..p.len().saturating_sub(1)]); return; }
    let (a, b) = (p[0], p[p.len() - 1]);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt().max(1e-4);
    let (mut mi, mut md) = (0, 0.0f32);
    for (i, q) in p.iter().enumerate().skip(1).take(p.len() - 2) {
        let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / (l * l)).clamp(0.0, 1.0);
        let avst = ((q.0 - a.0) * dy - (q.1 - a.1) * dx).abs() / l + (q.2 - (a.2 + (b.2 - a.2) * t)).abs();
        if avst > md { md = avst; mi = i; }
    }
    if md > tol { rdp(&p[..=mi], tol, ut); rdp(&p[mi..], tol, ut); } else { ut.push(a); }
}
fn drag_ur(st: &Json) -> Option<(Ra, [f32; 4])> {
    let p = pts(&st["points"]); if p.is_empty() { return None; }
    let storlek = st["size"].as_f64().unwrap_or(4.0) as f32 / S;
    let c = hex(&st["color"].text(), st["opacity"].as_f64().unwrap_or(1.0) as f32);
    if st["brush"].text() == "leaves" {
        let (a, b) = (p[0], p[p.len() - 1]);
        return Some((Ra::Blad(till(a.0, a.1), till(b.0, b.1), storlek * 0.3 * b.2 as f32), c));
    }
    let tp = st["taper"].as_arr();
    let (ti, tu) = (tp.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32, tp.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32);
    // längd längs draget (dukens px) för avsmalningen; KLAD:s taper är i px
    let mut s = vec![0.0f32]; for w in p.windows(2) { let l = (((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)) as f32).sqrt(); s.push(s.last().unwrap() + l); }
    let tot = s.last().copied().unwrap_or(0.0).max(1e-3);
    let ss = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let full: Vec<(f32, f32, f32)> = p.iter().zip(&s).map(|(q, si)| { let mut w = storlek * 0.5 * q.2 as f32; if ti > 0.0 { w *= ss(si / ti); } if tu > 0.0 { w *= ss((tot - si) / tu); } let (x, y) = till(q.0, q.1); (x, y, w.max(0.05)) }).collect();
    let mut ut = vec![]; rdp(&full, 0.3, &mut ut); ut.push(*full.last().unwrap());
    Some((Ra::Band(ut), c))
}

// ---------------- palett (k-medel, deterministisk) och packning ----------------
fn palett(farger: &[[f32; 4]], k: usize) -> (Vec<[u8; 4]>, Vec<u8>) {
    let mut unika: Vec<[f32; 4]> = vec![]; for c in farger { if !unika.contains(c) { unika.push(*c); } }
    let lum = |c: &[f32; 4]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2] + c[3] * 0.05;
    unika.sort_by(|a, b| lum(a).total_cmp(&lum(b)));
    let k = k.min(unika.len()).max(1);
    let mut mitt: Vec<[f32; 4]> = (0..k).map(|i| unika[i * (unika.len() - 1) / (k - 1).max(1)]).collect();
    let avst = |a: &[f32; 4], b: &[f32; 4]| (0..4).map(|i| (a[i] - b[i]).powi(2) * if i == 3 { 2.0 } else { 1.0 }).sum::<f32>();
    let narmast = |c: &[f32; 4], m: &[[f32; 4]]| (0..m.len()).min_by(|&i, &j| avst(c, &m[i]).total_cmp(&avst(c, &m[j]))).unwrap();
    for _ in 0..10 {
        let mut sum = vec![[0.0f32; 5]; k];
        for c in farger { let i = narmast(c, &mitt); for d in 0..4 { sum[i][d] += c[d]; } sum[i][4] += 1.0; }
        for i in 0..k { if sum[i][4] > 0.0 { for d in 0..4 { mitt[i][d] = sum[i][d] / sum[i][4]; } } }
    }
    let idx = farger.iter().map(|c| narmast(c, &mitt) as u8).collect();
    (mitt.iter().map(|c| [c[0].round() as u8, c[1].round() as u8, c[2].round() as u8, c[3].round().clamp(0.0, 255.0) as u8]).collect(), idx)
}

let dir = "/tmp/klad_bak"; mkdir(dir)?;
let mut s = Slump(0x5EED_C0FFEE_1234);
let mut motiv: Vec<drag::Motiv> = vec![];
let mut rapport = vec![];
let mut varianter = vec![];
for m in frö::MOTIV {
    for i in 0..m.varianter {
        let f = |k: usize| m.farger[k % m.farger.len()];
        let b = match m.namn {
            "busk" => busk(&mut s, f(i)),
            "trad" => trad(&mut s, false, f(0), f(1)),
            "oliv" => trad(&mut s, true, f(0), f(1)),
            "palm" => palm(&mut s, f(0), f(1)),
            "vass" => vass(&mut s, f(0), f(1)),
            "tuva" => tuva(&mut s, f(i)),
            "sten" => sten(&mut s, f(0)),
            "hus" | "egyhus" => hus(&mut s, f(i)),
            x => bail!("okänt motiv {x}"),
        };
        let namn = format!("k{}{i}", m.namn);
        let lager = mala(&namn, &b, dir)?;
        // fri ordning (löv, gräs): sortera efter färg så samma färger hamnar i följd (färre paths)
        let alla: Vec<[f32; 4]> = lager.iter().flatten().map(|x| x.1).collect();
        // egna ytor (grundmålning, kärnor, skuggor) får exakta färger; penseldragen delar resten av paletten
        let fasta: Vec<[f32; 4]> = { let mut v: Vec<[f32; 4]> = vec![]; for e in &b.egna { if !v.contains(&e.2) { v.push(e.2); } } v };
        let fria: Vec<[f32; 4]> = alla.iter().filter(|c| !fasta.contains(c)).cloned().collect();
        let (mut pal, fidx) = if fria.is_empty() { (vec![], vec![]) } else { palett(&fria, frö::PALETT.saturating_sub(fasta.len()).max(4)) };
        let bas = pal.len() as u8;
        pal.extend(fasta.iter().map(|c| [c[0] as u8, c[1] as u8, c[2] as u8, c[3] as u8]));
        let mut fi = fidx.into_iter();
        let idx: Vec<u8> = alla.iter().map(|c| match fasta.iter().position(|f| f == c) { Some(p) => bas + p as u8, None => fi.next().unwrap_or(0) }).collect();
        let mut delar = vec![]; let mut n = 0;
        let (mut blad, mut band, mut ytor) = (0, 0, 0);
        for (li, l) in lager.iter().enumerate() {
            let mut d: Vec<drag::Del> = l.iter().map(|(r, _)| { let farg = idx[n]; n += 1; match r { Ra::Yta(v) => { ytor += 1; drag::Del::Yta { farg, ringar: v.clone() } } Ra::Band(v) => { band += 1; drag::Del::Band { farg, pkt: v.clone() } } Ra::Blad(a, bb, w) => { blad += 1; drag::Del::Blad { farg, a: *a, b: *bb, w: *w } } } }).collect();
            if b.lager[li].1 { d.sort_by_key(|x| x.farg()); }
            delar.extend(d);
        }
        let mm = drag::Motiv { namn: namn.clone(), palett: pal, delar };
        let byte = drag::packa(std::slice::from_ref(&mm)).len();
        rapport.push(vec![namn.clone(), blad.to_string(), band.to_string(), ytor.to_string(), byte.to_string(), drag::motiv_svg(&mm).len().to_string()]);
        motiv.push(mm);
    }
    varianter.push(format!("({:?}, {})", m.namn, m.varianter));
}
let bin = drag::packa(&motiv);
// spelets del: de egyptiska husen (IMPROV-Test), packade för wasm
let egy: Vec<drag::Motiv> = motiv.iter().filter(|m| m.namn.starts_with("kegyhus")).cloned().collect();
write("lib/klad_egypten.bin", &drag::packa(&egy))?;
println!("lib/klad_egypten.bin: {} motiv, {} kB", egy.len(), drag::packa(&egy).len() / 1024);
check!(drag::packa(&drag::packa_upp(&bin)) == bin, "packa/packa upp skiljer sig");
write("ut/klad.bin", &bin)?;
write("ut/klad_index.rs", &format!("// GENERATED by gen/klad_bak.rs: do not edit\n//! KLAD-målade motiv, packade (src/klad_drag.rs packar upp dem till SVG-symboler \"k{{namn}}{{i}}\").\npub const BYTE: &[u8] = include_bytes!(\"klad.bin\");\npub const VARIANTER: &[(&str, usize)] = &[{}];\n", varianter.join(", ")))?;
print_table(&["motiv", "löv", "drag", "ytor", "byte", "svg-byte"], &rapport);
let svg = drag::symboler(&bin);
// granskningsark
let mut vy = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2600 1700"><rect width="100%" height="100%" fill="#e8dcc0"/><defs>"##);
vy.push_str(&svg); vy.push_str("</defs>");
for (rad, m) in frö::MOTIV.iter().enumerate() { for i in 0..m.varianter { let sk = match m.namn { "trad" | "palm" => 0.3, "oliv" => 0.4, "hus" => 0.35, _ => 0.9 }; let (x, y) = (200.0 + i as f32 * 400.0 + if rad % 2 == 1 { 1300.0 } else { 0.0 }, 360.0 + (rad / 2) as f32 * 400.0); vy.push_str(&format!(r##"<use href="#k{}{i}" transform="translate({x} {y}) scale({sk})"/>"##, m.namn)); } }
vy.push_str("</svg>");
write("ut/klad.svg", &vy)?;
// närbild: några motiv i bildskala mot himmel och mark
write("ut/klad_nara.svg", &format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1400 520"><rect width="100%" height="100%" fill="#cfdde6"/><rect y="440" width="1400" height="80" fill="#c8b48c"/><defs>{svg}</defs><use href="#kbusk1" transform="translate(180 450) scale(1.6)"/><use href="#ktrad0" transform="translate(470 450) scale(0.8)"/><use href="#khus1" transform="translate(900 450) scale(0.75)"/><use href="#ksten2" transform="translate(1250 450) scale(1.4)"/><use href="#kvass0" transform="translate(1340 450) scale(1.2)"/></svg>"##))?;
println!("{} motiv: {} kB packat (wasm), {} kB som SVG i DOM", motiv.len(), bin.len() / 1024, svg.len() / 1024);
check!(bin.len() < frö::MAX_BYTE, "för stort: {} kB", bin.len() / 1024);
