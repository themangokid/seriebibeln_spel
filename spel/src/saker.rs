//! Föremålen ur ritkön (RITPROTOKOLL.md), handritade som penselmotiv: varje sak är en bas och dess varianter
//! (variant = receptets index, så varianterna blir tydligt olika och inte bara slump). Mått i cm, foten i (0, 0), y uppåt negativt.
//! Samma målarordning som resten av penseln: skugga, mitt förskjuten mot ljuset, ljus kant, tusch.
use super::*;

const TUSCH: &str = "#2a211c";
const MORKT: &str = "#2a1c14";

/// en form i tre valörer + tusch (formen mörk, mitten mot ljuset, en ljus kant)
fn block(d: &mut Duk, r: &mut Rng, p: &[P], v: &Valorer, vikt: f32) {
    let (x0, x1, y0, y1) = p.iter().fold((f32::MAX, f32::MIN, f32::MAX, f32::MIN), |a, q| (a.0.min(q.0), a.1.max(q.0), a.2.min(q.1), a.3.max(q.1)));
    let s = (x1 - x0).min(y1 - y0).max(2.0) * 0.06; let l = d.ljus;
    d.yta(p.to_vec(), v.skugga);
    d.yta(krymp(p, 0.9, (l.0 * s, l.1 * s)), v.mitt);
    if d.reg.detalj == 0 { d.yta(krymp(p, 0.55, (l.0 * s * 3.0, l.1 * s * 3.0)), mix(v.mitt, v.ljus, 0.45)); }
    tusch(d, r, p, vikt, lab(TUSCH));
}
/// platt yta + tusch (för smådelar)
fn platt(d: &mut Duk, r: &mut Rng, p: Vec<P>, c: Lab, vikt: f32) { d.yta(p.clone(), c); if vikt > 0.0 { tusch(d, r, &p, vikt, lab(TUSCH)); } }
/// valv: rak del upp till `rak`, halvcirkel ovanpå (foten på y = 0)
fn valv(cx: f32, halv: f32, rak: f32) -> Vec<P> {
    let mut v = vec![(cx - halv, 0.0), (cx - halv, -rak)];
    for i in 1..12 { let a = 3.14159 * i as f32 / 12.0; v.push((cx - a.cos() * halv, -rak - a.sin() * halv)); }
    v.push((cx + halv, -rak)); v.push((cx + halv, 0.0)); v
}
/// stenskift: vågräta fogar och några lodräta, bara nära
fn skift(d: &mut Duk, r: &mut Rng, x0: f32, x1: f32, y0: f32, y1: f32, hojd: f32, c: Lab) {
    let mut gren = r.gren(); let r = &mut gren; // fogarna finns bara nära: egen slumpström (formen efteråt lika på alla nivåer)
    if d.reg.detalj > 0 { return; }
    let mut y = y1 - hojd; let mut rad = 0;
    while y > y0 + 2.0 {
        d.band(vec![(x0 + 2.0, y, 0.4), ((x0 + x1) / 2.0, y + r.s() * 0.8, 0.9), (x1 - 2.0, y, 0.4)], c);
        let mut x = x0 + if rad % 2 == 0 { hojd * 1.2 } else { hojd * 0.4 };
        while x < x1 - 4.0 { d.band(vec![(x, y, 0.6), (x, y + hojd * 0.9, 0.6)], c); x += hojd * r.m(1.8, 2.6); }
        y -= hojd; rad += 1;
    }
}
fn ellips(c: P, rx: f32, ry: f32, n: usize) -> Vec<P> { let n = n.max(18); (0..n).map(|i| { let a = i as f32 / n as f32 * 6.283; (c.0 + a.cos() * rx, c.1 + a.sin() * ry) }).collect() }

/// sant om sorten finns här
pub fn har(sort: &str) -> bool { matches!(sort, "port" | "dorr" | "skepp" | "altare" | "svard" | "pengar" | "brev" | "bojor" | "frukt" | "sang" | "talt" | "sandal" | "stol" | "ankare" | "orm" | "fonster" | "fackla" | "pylon" | "obelisk" | "lerhus" | "papyrus" | "papyrustopp" | "papyrskorg" | "motstrand" | "villa" | "silo" | "stand" | "pyramid") }

pub fn mala(sort: &str, d: &mut Duk, r: &mut Rng, farger: &[&str], var: usize) {
    let f = |i: usize| farger[i % farger.len()];
    let morkt = lab(MORKT);
    match sort {
        "port" => {
            // stadsport: 0 två torn, 1 valv i muren med krenelering, 2 öppna träportar, 3 tempelport med pelare
            let sten = valorer(f(0)); let tra = valorer("#7a5232");
            let (b, h) = (r.m(520.0, 600.0), r.m(560.0, 640.0));
            let mur = rekt(-b / 2.0, -h, b / 2.0, 0.0);
            block(d, r, &mur, &sten, 2.6);
            skift(d, r, -b / 2.0, b / 2.0, -h, 0.0, 64.0, mix(sten.skugga, sten.mitt, 0.3));
            if var % 4 == 0 { for s in [-1.0f32, 1.0] { let t = rekt(s * b / 2.0 - 90.0, -h - 120.0, s * b / 2.0 + 90.0, 0.0); block(d, r, &t, &sten, 2.6); skift(d, r, t[0].0, t[1].0, -h - 120.0, 0.0, 64.0, mix(sten.skugga, sten.mitt, 0.3)); platt(d, r, rekt(s * b / 2.0 - 14.0, -h + 20.0, s * b / 2.0 + 14.0, -h - 40.0), morkt, 0.0); } }
            if var % 4 != 3 { for i in 0..5 { let x = -b / 2.0 + 10.0 + i as f32 * (b - 60.0) / 4.0; platt(d, r, rekt(x, -h - 45.0, x + 50.0, -h + 2.0), mix(sten.mitt, sten.ljus, 0.3), 1.4); } }
            let oppning = valv(0.0, b * 0.2, h * 0.45);
            platt(d, r, oppning.clone(), morkt, 2.2);
            let bage = valv(0.0, b * 0.24, h * 0.45);
            if d.reg.detalj == 0 { d.band(bage[1..bage.len() - 1].iter().map(|q| (q.0, q.1, 3.0)).collect(), mix(sten.mitt, sten.ljus, 0.5)); }
            if var % 4 == 2 { for s in [-1.0f32, 1.0] { let x0 = s * b * 0.2; let x1 = s * b * 0.36; let blad = vec![(x0, 0.0), (x0, -h * 0.5), (x1, -h * 0.46), (x1, 6.0)]; block(d, r, &blad, &tra, 1.6); if d.reg.detalj == 0 { for j in 1..4 { let t = j as f32 / 4.0; d.band(vec![(x0 + (x1 - x0) * t, -h * 0.49, 0.8), (x0 + (x1 - x0) * t, 2.0, 0.8)], tra.skugga); } } } }
            else if var % 4 == 0 { let g = rekt(-b * 0.2, -h * 0.45, b * 0.2, -h * 0.05); for j in 0..7 { let x = g[0].0 + j as f32 * b * 0.4 / 6.0; d.band(vec![(x, -h * 0.6, 2.5), (x, -h * 0.05, 2.5)], lab("#3a3430")); } }
            if var % 4 == 3 { for s in [-1.0f32, 1.0] { for k in [0.3f32, 0.42] { let x = s * b * k; let p = rekt(x - 18.0, -h + 30.0, x + 18.0, 0.0); block(d, r, &p, &valorer("#e8dcc0"), 1.6); } } let tak = vec![(-b / 2.0 - 20.0, -h), (0.0, -h - 110.0), (b / 2.0 + 20.0, -h)]; block(d, r, &tak, &valorer("#e8dcc0"), 2.4); }
        }
        "dorr" => {
            // dörr i karm: 0 plankor, 1 rundad överdel, 2 pardörr med beslag, 3 på glänt
            let tra = valorer(f(0)); let karm = valorer("#c8b48c");
            let (b, h) = (r.m(95.0, 115.0), r.m(195.0, 215.0));
            let ram = if var % 4 == 1 { valv(0.0, b / 2.0 + 18.0, h - b / 2.0) } else { rekt(-b / 2.0 - 18.0, -h - 18.0, b / 2.0 + 18.0, 0.0) };
            block(d, r, &ram, &karm, 2.0);
            let blad = if var % 4 == 1 { valv(0.0, b / 2.0, h - b / 2.0) } else { rekt(-b / 2.0, -h, b / 2.0, 0.0) };
            if var % 4 == 3 { platt(d, r, blad.clone(), morkt, 1.6); let gl = vec![(-b / 2.0, 0.0), (-b / 2.0, -h), (-b * 0.05, -h - 10.0), (-b * 0.05, 8.0)]; block(d, r, &gl, &tra, 1.6); }
            else { block(d, r, &blad, &tra, 1.8); if d.reg.detalj == 0 { let n = if var % 4 == 2 { 6 } else { 5 }; for j in 1..n { let x = -b / 2.0 + b * j as f32 / n as f32; d.band(vec![(x, -h + 4.0, 0.8), (x, -3.0, 0.8)], tra.skugga); } } }
            if var % 4 == 2 { d.band(vec![(0.0, -h, 1.6), (0.0, 0.0, 1.6)], morkt); for y in [-h * 0.8, -h * 0.25] { d.yta(rekt(-b / 2.0 + 4.0, y - 4.0, b / 2.0 - 4.0, y + 4.0), lab("#4a4440")); for x in [-b * 0.35, -b * 0.15, b * 0.15, b * 0.35] { d.yta(ellips((x, y), 2.5, 2.5, 6), lab("#8a8478")); } } }
            if var % 4 != 3 { d.yta(ellips((b * 0.3, -h * 0.5), 4.0, 4.0, 8), lab("#4a4440")); }
            d.yta(rekt(-b / 2.0 - 24.0, -4.0, b / 2.0 + 24.0, 4.0), mix(karm.skugga, karm.mitt, 0.5));
        }
        "skepp" => {
            // handelsskepp (Apg 27): skrov med uppåtböjd akter (svanhals), mast, råsegel; 0 seglet fyllt, 1 seglet beslaget, 2 med förmast (artemon)
            let tra = valorer(f(0)); let segel = valorer("#e6dcc2"); let rep = lab("#4a3a2a");
            let (b, h) = (r.m(2300.0, 2700.0), r.m(330.0, 380.0));
            let mut skrov = vec![];
            for i in 0..=14 { let t = i as f32 / 14.0; let u = t * 2.0 - 1.0; skrov.push((-b * 0.5 + b * t, -h * (1.0 + 0.18 * u * u + 0.06 * u))); }
            for i in (0..=14).rev() { let t = i as f32 / 14.0; let u = t * 2.0 - 1.0; let x = -b * 0.47 + b * 0.92 * t; skrov.push((x, -h * 0.95 * u.abs().powf(2.6))); }
            skrov.push((-b * 0.53, -h * 0.55)); skrov.push((-b * 0.5, -h * 1.0));
            // akterns svanhals
            let hals = kurva((b * 0.46, -h * 0.95), (b * 0.6, -h * 1.5), (b * 0.5, -h * 1.85), 40.0, 14.0, 10);
            d.yta(band_yta(&hals), tra.skugga);
            block(d, r, &skrov, &tra, 4.0);
            for k in 0..3 { let y = -h * (0.82 - k as f32 * 0.18); d.band(vec![(-b * 0.47, y, 3.0), (0.0, y + h * 0.08, 6.0), (b * 0.47, y - h * 0.02, 3.0)], mix(tra.skugga, tra.mitt, 0.3)); }
            d.band(vec![(-b * 0.5, -h * 0.97, 10.0), (b * 0.5, -h * 1.02, 10.0)], mix(tra.mitt, tra.ljus, 0.5));
            // styråra
            d.band(vec![(b * 0.38, -h * 1.1, 10.0), (b * 0.45, -h * 0.2, 14.0), (b * 0.47, h * 0.05, 26.0)], tra.skugga);
            let mast_h = h * 4.2;
            d.band(vec![(0.0, -h * 0.9, 18.0), (0.0, -mast_h, 12.0)], tra.skugga);
            let ra = -mast_h + h * 0.4;
            d.band(vec![(-b * 0.3, ra, 8.0), (b * 0.3, ra - 10.0, 8.0)], tra.skugga);
            if var % 3 == 1 {
                let bunt = vec![(-b * 0.3, ra - 8.0), (b * 0.3, ra - 18.0), (b * 0.29, ra + 30.0), (-b * 0.29, ra + 38.0)];
                block(d, r, &bunt, &segel, 2.0);
            } else {
                let mut s = vec![(-b * 0.29, ra)]; for i in 0..=8 { let t = i as f32 / 8.0; s.push((-b * 0.29 + b * 0.58 * t, ra - 8.0 + (t * 3.14).sin() * -12.0 - t * 10.0)); }
                s.push((b * 0.27, -h * 1.5)); for i in (0..=8).rev() { let t = i as f32 / 8.0; s.push((-b * 0.27 + b * 0.54 * t, -h * 1.45 + (t * 3.14).sin() * 60.0 - t * 10.0)); }
                block(d, r, &s, &segel, 2.6);
                if d.reg.detalj == 0 { for j in 1..4 { let x = -b * 0.29 + b * 0.58 * j as f32 / 4.0; d.band(vec![(x, ra, 1.0), (x * 0.95, -h * 1.45 + 30.0, 1.4)], segel.skugga); } }
            }
            for s in [-1.0f32, 1.0] { d.band(vec![(0.0, -mast_h, 1.6), (s * b * 0.45, -h * 1.0, 1.6)], rep); }
            if var % 3 == 2 { d.band(vec![(-b * 0.4, -h * 1.0, 10.0), (-b * 0.52, -h * 2.4, 8.0)], tra.skugga); let fs = vec![(-b * 0.55, -h * 2.3), (-b * 0.4, -h * 2.4), (-b * 0.38, -h * 1.5), (-b * 0.5, -h * 1.4)]; block(d, r, &fs, &segel, 2.0); }
        }
        "altare" => {
            // 0 israelitiskt stenaltare med fyra horn, 1 runt grekiskt altare med inskrift (åt en okänd gud), 2 hög av ohuggna stenar
            let sten = valorer(f(0));
            match var % 3 {
                0 => { let (b, h) = (r.m(120.0, 150.0), r.m(95.0, 110.0)); let k = rekt(-b / 2.0, -h, b / 2.0, 0.0); block(d, r, &k, &sten, 2.2); skift(d, r, -b / 2.0, b / 2.0, -h, 0.0, 22.0, sten.skugga);
                       for x in [-b / 2.0, b / 2.0 - 18.0] { let horn = vec![(x, -h), (x + 2.0, -h - 20.0), (x + 9.0, -h - 26.0), (x + 18.0, -h - 18.0), (x + 18.0, -h)]; block(d, r, &horn, &sten, 1.4); }
                       for _ in 0..3 { let x = r.m(-b * 0.3, b * 0.3); d.yta(laga((x, -h), 18.0, r.m(30.0, 45.0), 0.1), lab("#ec8a24")); d.yta(laga((x, -h), 8.0, 22.0, 0.1), lab("#ffe08a")); } }
                1 => { let (b, h) = (r.m(80.0, 95.0), r.m(100.0, 115.0)); let marmor = valorer("#e6dcc8");
                       let fot = rekt(-b / 2.0 - 10.0, -14.0, b / 2.0 + 10.0, 0.0); let kropp = rekt(-b / 2.0, -h + 14.0, b / 2.0, -14.0); let topp = rekt(-b / 2.0 - 10.0, -h, b / 2.0 + 10.0, -h + 14.0);
                       for p in [&fot, &kropp, &topp] { block(d, r, p, &marmor, 1.8); }
                       if d.reg.detalj == 0 { for j in 0..3 { let y = -h * 0.65 + j as f32 * 12.0; let w = b * (0.35 - j as f32 * 0.05); d.band(vec![(-w, y, 0.8), (-w * 0.3, y + 1.0, 1.2), (w * 0.2, y, 1.2), (w, y + 1.0, 0.8)], marmor.skugga); } d.band(vec![(-b * 0.4, -h * 0.35, 1.0), (0.0, -h * 0.4, 3.0), (b * 0.4, -h * 0.35, 1.0)], mix(marmor.skugga, lab("#6a7a3e"), 0.4)); } }
                _ => { let mut y = 0.0; for rad in 0..4 { let n = 4 - rad; let w = n as f32 * 34.0; for i in 0..n { let x = -w / 2.0 + 17.0 + i as f32 * 34.0 + r.s() * 4.0; let (rx, ry) = (r.m(16.0, 20.0), r.m(12.0, 15.0)); let k = klump(r, (x, y - 14.0), rx, ry, 10, 0.18); block(d, r, &k, &sten, 1.2); } y -= 26.0; } }
            }
        }
        "svard" => {
            // på marken, lutat: 0 gladius, 1 långt svärd, 2 dolk; klinga, parerstång, fäste, knapp
            let stal = valorer("#b8bcc0"); let fast = valorer(f(0));
            let len = [70.0, 95.0, 38.0][var % 3]; let bred = [6.0, 5.0, 4.5][var % 3];
            let a = -0.22f32; let (c, s) = (a.cos(), a.sin());
            let rot = |x: f32, y: f32| (x * c - y * s - len * 0.45, x * s + y * c - 4.0);
            let klinga = vec![rot(0.0, -bred / 2.0), rot(len * 0.82, -bred / 2.0), rot(len, 0.0), rot(len * 0.82, bred / 2.0), rot(0.0, bred / 2.0)];
            block(d, r, &klinga, &stal, 1.0);
            d.band(vec![(rot(2.0, 0.0).0, rot(2.0, 0.0).1, 0.6), (rot(len * 0.85, 0.0).0, rot(len * 0.85, 0.0).1, 0.6)], stal.ljus);
            let stang = vec![rot(-2.0, -bred * 1.6), rot(2.0, -bred * 1.6), rot(2.0, bred * 1.6), rot(-2.0, bred * 1.6)]; platt(d, r, stang, fast.skugga, 0.8);
            let grepp = vec![rot(-14.0, -2.2), rot(-2.0, -2.2), rot(-2.0, 2.2), rot(-14.0, 2.2)]; platt(d, r, grepp, fast.mitt, 0.8);
            let k = rot(-17.0, 0.0); d.yta(ellips(k, 3.6, 3.6, 8), fast.skugga);
        }
        "pengar" => {
            // 0 pung med snöre, 1 myntstaplar, 2 pung och spillda mynt
            let lader = valorer(f(0)); let mynt = valorer("#c8a040"); let silver = valorer("#b8b8b0");
            let mynt_ut = |d: &mut Duk, r: &mut Rng, n: usize| { for _ in 0..n { let x = r.m(-14.0, 16.0); let v = if r.f() < 0.5 { &mynt } else { &silver }; let e = ellips((x, -1.2), 2.4, 1.1, 8); d.yta(e.clone(), v.skugga); d.yta(krymp(&e, 0.7, (-0.3, -0.3)), v.ljus); } };
            if var % 3 != 1 { let k = klump(r, (0.0, -7.0), 9.0, 7.5, 22, 0.06); let hals = vec![(-3.0, -13.0), (-5.0, -16.0), (-3.5, -17.5), (-1.5, -16.2), (0.0, -18.0), (1.5, -16.2), (3.5, -17.5), (5.0, -16.0), (3.0, -13.0)]; block(d, r, &k, &lader, 1.0); platt(d, r, hals, lader.skugga, 0.8); d.band(vec![(-5.0, -14.0, 0.7), (6.0, -14.5, 0.7), (9.0, -11.0, 0.5)], lab("#3a2a1a")); }
            if var % 3 == 1 { for (x, n) in [(-6.0f32, 5), (3.0, 3), (10.0, 6)] { for i in 0..n { let e = ellips((x, -1.0 - i as f32 * 1.6), 3.0, 1.1, 8); d.yta(e.clone(), mynt.skugga); d.yta(krymp(&e, 0.75, (-0.4, -0.3)), mynt.mitt); } } }
            if var % 3 == 2 { mynt_ut(d, r, 7); }
        }
        "brev" => {
            // 0 vikt papyrus med sigill, 1 hoprullat med snöre, 2 två brev
            let pap = valorer(f(0)); let sigill = lab("#9a2a22");
            for n in 0..(if var % 3 == 2 { 2 } else { 1 }) { let dx = n as f32 * 9.0 - if var % 3 == 2 { 4.0 } else { 0.0 }; let dy = -(n as f32) * 3.0;
                if var % 3 == 1 { let rulle = rekt(-12.0, -6.0, 12.0, 0.0); block(d, r, &rulle, &pap, 0.8); for x in [-12.0f32, 12.0] { d.yta(ellips((x, -3.0), 1.4, 3.0, 8), pap.skugga); } d.band(vec![(-2.0, -6.5, 0.8), (-2.5, 0.5, 0.8)], lab("#6a4a2a")); }
                else { let ark = vec![(dx - 12.0, dy), (dx - 11.0, dy - 2.0), (dx + 12.0, dy - 2.5), (dx + 13.0, dy)]; let flik = vec![(dx - 11.0, dy - 2.0), (dx + 1.0, dy - 1.0), (dx + 12.0, dy - 2.5)]; block(d, r, &ark, &pap, 0.8); platt(d, r, flik, pap.ljus, 0.0); if var % 3 == 0 { d.yta(ellips((dx + 1.0, dy - 1.4), 1.8, 0.9, 8), sigill); } }
            }
        }
        "bojor" => {
            // 0 fotbojor med kedja, 1 stock för fötterna (Apg 16:24), 2 handbojor på kedja
            let jarn = valorer("#5a5550");
            match var % 3 {
                1 => { let tra = valorer("#7a5232"); for (y0, y1) in [(-40.0f32, -22.0f32), (-22.0, -4.0)] { let b = rekt(-90.0, y0, 90.0, y1); block(d, r, &b, &tra, 1.6); } for x in [-45.0f32, 45.0] { d.yta(ellips((x, -22.0), 7.0, 6.0, 10), lab(MORKT)); } for x in [-80.0f32, 80.0] { platt(d, r, rekt(x - 5.0, -4.0, x + 5.0, 0.0), tra.skugga, 0.6); } }
                v => { let (rx, avst) = if v == 0 { (6.0, 30.0) } else { (4.5, 22.0) }; for s in [-1.0f32, 1.0] { d.ytor(ring((s * avst / 2.0, -rx - 1.0), rx, rx * 0.55, 1.8, 14), jarn.mitt); }
                       let mut x = -avst / 2.0 + rx; while x < avst / 2.0 - rx { let l = ring((x + 2.0, -1.5), 2.2, 1.3, 0.8, 8); d.ytor(l, jarn.skugga); x += 3.6; } }
            }
        }
        "frukt" => {
            // 0 druvklase, 1 granatäpplen, 2 fikon på ett fat
            match var % 3 {
                0 => { let v = valorer("#5a3a6a"); for rad in 0..5 { for i in 0..(5 - rad) { let x = (i as f32 - (4 - rad) as f32 / 2.0) * 3.2; let y = -2.0 - rad as f32 * 2.8; let e = ellips((x, -14.0 + rad as f32 * 2.6 + y * 0.0), 1.8, 1.8, 8); d.yta(e.clone(), v.skugga); d.yta(krymp(&e, 0.6, (-0.4, -0.5)), v.mitt); } } d.band(vec![(0.0, -15.0, 0.6), (1.0, -19.0, 0.6), (3.0, -20.0, 0.4)], lab("#5a4a2a")); d.blad((1.0, -18.0), (8.0, -21.0), 3.0, valorer("#5a7a42").mitt); }
                1 => { let v = valorer("#a8323a"); for (x, rr) in [(-6.0f32, 5.0f32), (4.0, 5.5), (-1.0, 4.5)] { let y = if rr < 5.0 { -10.0 } else { -rr }; let k = ellips((x, y), rr, rr * 0.92, 12); block(d, r, &k, &v, 0.8); d.yta(vec![(x - 1.2, y - rr), (x, y - rr - 2.0), (x + 1.2, y - rr)], v.skugga); } }
                _ => { let fat = valorer("#b0683a"); let f0 = vec![(-16.0, -3.0), (16.0, -3.0), (12.0, 0.0), (-12.0, 0.0)]; block(d, r, &f0, &fat, 0.8); let v = valorer("#6a4a5a"); for i in 0..5 { let x = -10.0 + i as f32 * 5.0; let k = klump(r, (x, -6.0 - (i % 2) as f32 * 2.0), 2.6, 3.0, 16, 0.05); d.yta(k.clone(), v.skugga); d.yta(krymp(&k, 0.6, (-0.5, -0.6)), v.mitt); } }
            }
        }
        "sang" => {
            // 0 matta/bädd på golvet, 1 låg träsäng med filt, 2 hoprullad bädd
            let tyg = valorer(f(0)); let tra = valorer("#7a5232"); let filt = valorer("#9a6a4a");
            match var % 3 {
                0 => { let m = vec![(-95.0, 0.0), (-92.0, -12.0), (92.0, -12.0), (95.0, 0.0)]; block(d, r, &m, &tyg, 1.4); let k = klump(r, (-72.0, -16.0), 18.0, 7.0, 10, 0.05); block(d, r, &k, &valorer("#e8dcc0"), 1.0); let f1 = vec![(-40.0, -11.0), (-30.0, -18.0), (80.0, -16.0), (92.0, -10.0)]; block(d, r, &f1, &filt, 1.2); }
                1 => { for x in [-90.0f32, 84.0] { platt(d, r, rekt(x, -38.0, x + 8.0, 0.0), tra.skugga, 1.0); } let ram = rekt(-95.0, -38.0, 95.0, -28.0); block(d, r, &ram, &tra, 1.4); let m = rekt(-92.0, -48.0, 92.0, -38.0); block(d, r, &m, &tyg, 1.2); let f1 = vec![(-30.0, -40.0), (-20.0, -52.0), (85.0, -50.0), (92.0, -38.0), (88.0, -26.0), (-28.0, -30.0)]; block(d, r, &f1, &filt, 1.2); }
                _ => { let rulle = rekt(-40.0, -26.0, 40.0, 0.0); block(d, r, &rulle, &tyg, 1.2); for x in [-40.0f32, 40.0] { let e = ellips((x, -13.0), 6.0, 13.0, 12); d.yta(e.clone(), tyg.skugga); if d.reg.detalj == 0 { d.ytor(ring((x, -13.0), 4.0, 9.0, 1.0, 10), tyg.mitt); } } for x in [-18.0f32, 18.0] { d.band(vec![(x, -27.0, 1.4), (x, 1.0, 1.4)], lab("#5a3a22")); } }
            }
        }
        "talt" => {
            // tält av svart gethår (Apg 18:3 tältmakare): 0 långt och lågt, framsidan uppslagen, 1 spetsigt, 2 med förhänge
            let hår = valorer(f(0)); let stang = valorer("#7a5232");
            let (b, h) = (r.m(520.0, 640.0), r.m(170.0, 210.0));
            let tak = if var % 3 == 1 { vec![(-b * 0.4, 0.0), (0.0, -h * 1.35), (b * 0.4, 0.0)] } else { let mut t = vec![(-b / 2.0, -h * 0.35)]; for i in 0..=6 { let x = -b * 0.4 + b * 0.8 * i as f32 / 6.0; t.push((x, -h + if i % 2 == 0 { 0.0 } else { h * 0.12 })); } t.push((b / 2.0, -h * 0.35)); t.push((b / 2.0, -h * 0.2)); t.push((-b / 2.0, -h * 0.2)); t };
            block(d, r, &tak, &hår, 2.4);
            if d.reg.detalj == 0 && var % 3 != 1 { for j in 1..6 { let x = -b / 2.0 + b * j as f32 / 6.0; d.band(vec![(x, -h * 0.98, 0.8), (x * 1.02, -h * 0.25, 0.8)], hår.skugga); } }
            let oppning = if var % 3 == 1 { vec![(-b * 0.12, 0.0), (0.0, -h * 0.8), (b * 0.12, 0.0)] } else { rekt(-b * 0.12, -h * 0.62, b * 0.22, 0.0) };
            // tältduken: våder av gethår, ljusare ränder
            if var % 3 != 1 { let duk = rekt(-b * 0.42, -h * 0.8, b * 0.42, 0.0); block(d, r, &duk, &hår, 2.0); if d.reg.detalj == 0 { for j in 0..4 { let y = -h * 0.75 + j as f32 * h * 0.2; d.band(vec![(-b * 0.41, y, 1.5), (b * 0.41, y + 2.0, 1.5)], mix(hår.mitt, hår.ljus, 0.6)); } } }
            platt(d, r, oppning, lab(MORKT), 1.6);
            if var % 3 != 1 { for x in [-b * 0.12, b * 0.22] { d.band(vec![(x, -h * 0.9, 4.0), (x, 0.0, 5.0)], stang.mitt); } }
            if var % 3 == 2 { let f1 = vec![(-b * 0.12, -h * 0.64), (b * 0.22, -h * 0.64), (b * 0.12, -h * 0.25), (-b * 0.12, -h * 0.3)]; block(d, r, &f1, &valorer("#8a6a4a"), 1.4); }
            for s in [-1.0f32, 1.0] { d.band(vec![(s * b / 2.0, -h * 0.3, 0.8), (s * (b / 2.0 + 80.0), 0.0, 0.8)], lab("#5a4a3a")); }
        }
        "sandal" => {
            // ett par: sula, remmar; 0 enkla, 1 med remmar runt vristen, 2 slitna
            let lader = valorer(f(0));
            for (dx, dy) in [(-7.0f32, 0.0f32), (6.0, -2.0)] { let sula = vec![(dx - 11.0, dy), (dx - 12.0, dy - 2.0), (dx + 10.0, dy - 2.5), (dx + 12.0, dy - 1.0), (dx + 10.0, dy)]; block(d, r, &sula, &lader, 0.7);
                d.band(vec![(dx + 6.0, dy - 2.0, 0.8), (dx + 3.0, dy - 6.0, 0.9), (dx - 2.0, dy - 2.0, 0.8)], lader.skugga);
                if var % 3 == 1 { d.band(vec![(dx - 8.0, dy - 2.0, 0.7), (dx - 6.0, dy - 9.0, 0.7), (dx - 3.0, dy - 2.0, 0.7)], lader.skugga); }
                if var % 3 == 2 && d.reg.detalj == 0 { d.yta(ellips((dx + 4.0, dy - 1.4), 2.0, 0.6, 6), lab(MORKT)); } }
        }
        "stol" => {
            // 0 pall, 1 stol med rygg, 2 korsbenspall (romersk ämbetsstol, Apg 25:6)
            let tra = valorer(f(0));
            match var % 3 {
                0 => { let s = rekt(-24.0, -46.0, 24.0, -40.0); for x in [-20.0f32, 15.0] { platt(d, r, rekt(x, -40.0, x + 5.0, 0.0), tra.skugga, 0.8); } block(d, r, &s, &tra, 1.0); }
                1 => { for x in [-22.0f32, 17.0] { platt(d, r, rekt(x, -46.0, x + 5.0, 0.0), tra.skugga, 0.8); } for x in [-22.0f32, 17.0] { platt(d, r, rekt(x, -100.0, x + 5.0, -46.0), tra.mitt, 0.9); } for y in [-96.0f32, -76.0] { platt(d, r, rekt(-20.0, y, 20.0, y + 6.0), tra.mitt, 0.8); } let s = rekt(-26.0, -50.0, 26.0, -44.0); block(d, r, &s, &tra, 1.0); }
                _ => { let elfenben = valorer("#e6dcc0"); for (a, b) in [((-24.0f32, 0.0f32), (22.0f32, -44.0f32)), ((24.0, 0.0), (-22.0, -44.0))] { d.band(vec![(a.0, a.1, 3.5), (b.0, b.1, 3.5)], elfenben.skugga); } let s = vec![(-28.0, -46.0), (0.0, -40.0), (28.0, -46.0), (26.0, -42.0), (0.0, -36.0), (-26.0, -42.0)]; block(d, r, &s, &valorer("#8a2a2a"), 1.0); }
            }
        }
        "ankare" => {
            // järnankare med trästock (Apg 27:29): skaft, armar, flyn, stock; 0 stående, 1 liggande, 2 med tåg
            let jarn = valorer(f(0)); let tra = valorer("#7a5232");
            let h = 150.0; let lig = var % 3 == 1;
            let p = |x: f32, y: f32| if lig { (y + h * 0.5, -6.0 - x * 0.15 - 4.0) } else { (x, y) };
            let skaft: Vec<(f32, f32, f32)> = vec![(p(0.0, -h).0, p(0.0, -h).1, 4.0), (p(0.0, -10.0).0, p(0.0, -10.0).1, 5.0)];
            d.band(skaft, jarn.skugga);
            let arm: Vec<(f32, f32, f32)> = (0..=8).map(|i| { let t = i as f32 / 8.0; let a = 3.14 * (0.15 + 0.7 * t); let q = p(-a.cos() * 45.0, -10.0 - a.sin() * -25.0 - 25.0); (q.0, q.1, 4.5) }).collect();
            d.band(arm, jarn.mitt);
            for s in [-1.0f32, 1.0] { let a = p(s * 45.0, -40.0); let b = p(s * 52.0, -56.0); let c = p(s * 34.0, -50.0); d.yta(vec![a, b, c], jarn.skugga); }
            let st = [p(-38.0, -h + 6.0), p(38.0, -h + 6.0), p(38.0, -h + 16.0), p(-38.0, -h + 16.0)].to_vec(); block(d, r, &st, &tra, 1.2);
            let o = p(0.0, -h - 6.0); d.ytor(ring(o, 7.0, 7.0, 2.4, 12), jarn.skugga);
            if var % 3 == 2 { d.band(vec![(o.0, o.1, 2.6), (o.0 + 30.0, o.1 - 40.0, 2.6), (o.0 + 20.0, o.1 - 90.0, 2.6)], lab("#a8905a")); }
        }
        "orm" => {
            // huggorm (Apg 28:3): ringlad kropp, huvud upp; 0 ringlad, 1 slingrande, 2 kring en kvist
            let v = valorer(f(0));
            let kropp: Vec<(f32, f32, f32)> = match var % 3 {
                1 => (0..=24).map(|i| { let t = i as f32 / 24.0; (-45.0 + t * 80.0, -3.0 - (t * 12.0).sin() * 6.0, 1.2 + 3.0 * (t * 3.14).sin()) }).collect(),
                _ => (0..=30).map(|i| { let t = i as f32 / 30.0; let a = t * 9.5; let rr = 14.0 - t * 9.0; (a.cos() * rr, -4.0 - a.sin() * rr * 0.35 - t * 14.0, 1.4 + 2.8 * (1.0 - t * 0.6)) }).collect(),
            };
            if var % 3 == 2 { d.band(vec![(-40.0, -2.0, 2.5), (40.0, -10.0, 2.0)], valorer("#6b4a2b").mitt); }
            d.band(kropp.clone(), v.skugga);
            let ljus: Vec<(f32, f32, f32)> = kropp.iter().map(|q| (q.0 - 0.6, q.1 - 0.8, q.2 * 0.45)).collect(); d.band(ljus, v.mitt);
            if d.reg.detalj == 0 { for q in kropp.iter().step_by(3) { d.yta(ellips((q.0, q.1), q.2 * 0.5, q.2 * 0.35, 6), mix(v.skugga, lab(MORKT), 0.5)); } }
            let hq = *kropp.last().unwrap(); let huvud = ellips((hq.0 + 3.0, hq.1 - 2.0), 4.2, 2.8, 10); block(d, r, &huvud, &v, 0.6);
            d.yta(ellips((hq.0 + 4.5, hq.1 - 3.2), 0.7, 0.7, 6), lab("#e8c040"));
        }
        "fonster" => {
            // högt i väggen (foten på golvet, gluggen 2,2–2,8 m upp): 0 glugg med järngaller (fängelse), 1 öppen glugg med ljus, 2 träluckor
            let ram = valorer("#a89878"); let tra = valorer(f(0));
            let (b, y0, y1) = (r.m(60.0, 80.0), -285.0, -225.0);
            let karm = rekt(-b / 2.0 - 8.0, y0 - 8.0, b / 2.0 + 8.0, y1 + 8.0); block(d, r, &karm, &ram, 1.4);
            let hal = rekt(-b / 2.0, y0, b / 2.0, y1);
            match var % 3 {
                0 => { platt(d, r, hal, lab("#1c1612"), 0.0); for j in 0..5 { let x = -b / 2.0 + b * (j as f32 + 0.5) / 5.0; d.band(vec![(x, y0, 2.2), (x, y1, 2.2)], lab("#3a3430")); } d.band(vec![(-b / 2.0, (y0 + y1) / 2.0, 2.0), (b / 2.0, (y0 + y1) / 2.0, 2.0)], lab("#3a3430")); }
                1 => { platt(d, r, hal, lab("#f4e2a8"), 0.0); d.yta(vec![(-b / 2.0, y1), (b / 2.0, y1), (b * 0.9, y1 + 160.0), (-b * 0.1, y1 + 160.0)], [0.97, 0.01, 0.06]); }
                _ => { platt(d, r, hal, lab("#2a1c14"), 0.0); for s2 in [-1.0f32, 1.0] { let l = rekt(s2 * b / 2.0, y0, s2 * (b / 2.0 + b * 0.42), y1); block(d, r, &l, &tra, 1.0); } }
            }
        }
        "fackla" => {
            // facklor på väggen: järnhållare, träskaft, låga (1,7 m upp); 0 en, 1 med sotfläck
            let tra = valorer(f(0)); let y = -175.0;
            if var % 2 == 1 { d.yta(ellips((0.0, y - 60.0), 16.0, 40.0, 18), [0.2, 0.0, 0.0]); }
            d.band(vec![(0.0, y + 20.0, 1.8), (6.0, y + 6.0, 1.8)], lab("#3a3430"));
            let skaft = vec![(-3.0, y), (3.0, y), (2.0, y + 28.0), (-2.0, y + 28.0)]; block(d, r, &skaft, &tra, 0.8);
            d.yta(laga((0.0, y), 12.0, 30.0, 0.15), lab("#ec8a24")); d.yta(laga((0.0, y), 6.0, 18.0, 0.15), lab("#ffe08a"));
        }
        "pylon" => {
            // tempelport (2 Mos 2, Nildeltat): två torn med lutande väggar, hålkälslist och rundstav, port i mitten, reliefband,
            // flaggstänger i nischer. Mått i cm (24 × 18 m). Variant 1: smalare och lägre.
            let k = if var == 1 { 0.8 } else { 1.0 };
            let (b, h, lut) = (1200.0 * k, 1800.0 * k, 110.0 * k);
            let sten = valorer(f(0)); let ockra = lab(f(1)); let bla = lab(f(2));
            // terrassen den står på: andra stranden, kaj med trappa ner i vattnet
            let terr = valorer("#c9b27a");
            block(d, r, &vec![(-b * 1.6, 160.0), (b * 1.6, 160.0), (b * 1.5, 0.0), (-b * 1.5, 0.0)], &terr, 2.0);
            if d.reg.detalj == 0 { let mut trappa = vec![]; for i in 0..4 { let s = i as f32; trappa.push((-260.0 + s * 30.0, 160.0 - s * 40.0)); trappa.push((-260.0 + s * 30.0, 120.0 - s * 40.0)); } for i in (0..4).rev() { let s = i as f32; trappa.push((260.0 - s * 30.0, 120.0 - s * 40.0)); trappa.push((260.0 - s * 30.0, 160.0 - s * 40.0)); } d.yta(trappa, mix(terr.mitt, terr.ljus, 0.3)); }
            for s in [-1.0f32, 1.0] {
                let (yt, in_) = (b * s, 160.0 * k * s);
                let torn = vec![(yt, 0.0), (in_, 0.0), (in_ + lut * 0.2 * s, -h), (yt - lut * s, -h)];
                block(d, r, &torn, &sten, 3.0);
                // hålkälslisten överst och rundstaven längs kanten
                platt(d, r, vec![(yt - lut * s - 30.0 * s, -h), (in_ + lut * 0.2 * s - 10.0 * s, -h), (in_ + lut * 0.2 * s - 10.0 * s, -h - 70.0 * k), (yt - lut * s - 40.0 * s, -h - 70.0 * k)], mix(sten.mitt, sten.ljus, 0.4), 1.6);
                if d.reg.detalj < 2 {
                    // tre reliefband: rader av figurer (pinnar och ovaler) i ockra och blått
                    // reliefband: en rad stående figurer som ett sicksackdrag per färg (ett element per rad och färg)
                    for (i, yy) in [0.34f32, 0.66].iter().enumerate() {
                        let y = -h * yy; let (xa, xb) = (yt.min(in_) + lut * 0.6, yt.max(in_) - lut * 0.6);
                        d.band(vec![(xa, y + 40.0, 1.2), (xb, y + 40.0, 1.2)], mix(sten.skugga, sten.mitt, 0.3));
                        if d.reg.detalj == 0 { for (j, c) in [ockra, bla].into_iter().enumerate() { let mut zz = vec![]; let mut x = xa + 40.0 + j as f32 * 45.0 + i as f32 * 20.0; while x < xb - 40.0 { zz.push((x, y + 30.0, 3.0)); zz.push((x + 4.0, y - 80.0 + r.s() * 6.0, 4.0)); zz.push((x + 8.0, y + 30.0, 3.0)); x += 90.0; } if zz.len() > 2 { d.band(zz, c); } } }
                    }
                    // flaggstång i nisch med röd vimpel
                    let x = (yt + in_) / 2.0 + 120.0 * s;
                    d.yta(rekt(x - 22.0, 0.0, x + 22.0, -h * 0.98), sten.skugga);
                    d.band(vec![(x, 0.0, 3.0), (x, -h * 1.12, 2.0)], lab("#6b4a2b"));
                    d.yta(vec![(x, -h * 1.12), (x + 120.0 * s, -h * 1.08), (x, -h * 1.04)], ockra);
                }
            }
            // porten: lägre, med list, öppningen mörk
            let port = rekt(-160.0 * k, 0.0, 160.0 * k, -h * 0.62);
            block(d, r, &port, &sten, 2.4);
            platt(d, r, rekt(-80.0 * k, 0.0, 80.0 * k, -h * 0.42), lab(MORKT), 1.0);
            platt(d, r, rekt(-180.0 * k, -h * 0.62, 180.0 * k, -h * 0.66), mix(sten.mitt, sten.ljus, 0.4), 1.2);
            platt(d, r, vec![(-120.0 * k, -h * 0.58), (0.0, -h * 0.6), (120.0 * k, -h * 0.58), (0.0, -h * 0.56)], lab("#d4a63a"), 0.6); // solskivan med vingar
        }
        "obelisk" => {
            // röd granit, förgylld pyramidion, hieroglyfkolumn (streck); 20 m (variant 1: 15 m)
            let h = if var == 1 { 1000.0 } else { 1300.0 };
            let g = valorer(f(0)); let guld = valorer(f(1));
            let (bot, top) = (110.0 * h / 2000.0, 70.0 * h / 2000.0);
            block(d, r, &vec![(-260.0, 120.0), (260.0, 120.0), (240.0, 0.0), (-240.0, 0.0)], &valorer("#c9b27a"), 1.4); // sockel på stranden
            block(d, r, &vec![(-bot, 0.0), (bot, 0.0), (top, -h), (-top, -h)], &g, 2.2);
            block(d, r, &vec![(-top, -h), (top, -h), (0.0, -h - top * 1.6)], &guld, 1.6);
            if d.reg.detalj == 0 { let mut y = -h * 0.08; while y > -h * 0.9 { d.band(vec![(-12.0, y, 1.5), (12.0, y, 1.5)], g.skugga); y -= 45.0 + r.s() * 8.0; } }
        }
        "lerhus" => {
            // hus av soltorkat tegel (2 Mos 1:14): platt tak med bröstvärn, liten dörr, små fönster, trappa upp på taket
            let (b, h) = ([520.0, 640.0, 440.0, 700.0][var % 4], [300.0, 360.0, 280.0, 420.0][var % 4]);
            let v = valorer(f(var % 2));
            let kropp = vec![(-b / 2.0, 0.0), (b / 2.0, 0.0), (b / 2.0 - 8.0, -h), (-b / 2.0 + 6.0, -h)];
            block(d, r, &kropp, &v, 2.2);
            platt(d, r, rekt(-b / 2.0 - 10.0, -h, b / 2.0 + 10.0, -h - 30.0), mix(v.mitt, v.ljus, 0.3), 1.4);
            platt(d, r, valv(-b * 0.2, 45.0, 130.0), lab(MORKT), 1.0);
            if d.reg.detalj < 2 { for x in [b * 0.15, b * 0.33] { platt(d, r, rekt(x - 20.0, -h * 0.72, x + 20.0, -h * 0.58), lab(MORKT), 0.8); } }
            if var % 2 == 0 && d.reg.detalj < 2 { for i in 0..5 { let s = i as f32; platt(d, r, rekt(b / 2.0 + s * 30.0, -h + s * h / 5.0, b / 2.0 + 30.0 + s * 30.0, -h + (s + 1.0) * h / 5.0), v.skugga, 0.8); } }
            if d.reg.detalj == 0 { skift(d, r, -b / 2.0, b / 2.0, -h, 0.0, 22.0, v.skugga); }
        }
        "papyrus" => {
            // papyrus i vattenbrynet: 7–12 stjälkar, 2–4 m, med solfjäderlika toppar
            let v = valorer(f(0)); let topp = valorer(f(1));
            let n = 7 + var * 2; let mut toppar: Vec<Vec<P>> = vec![];
            for i in 0..n {
                let x = (i as f32 - n as f32 / 2.0) * 9.0 + r.s() * 6.0; let h = r.m(150.0, 300.0); let lut = r.s() * 30.0;
                d.band(vec![(x, 0.0, 2.4), (x + lut * 0.5, -h * 0.5, 2.0), (x + lut, -h, 1.4)], if i % 2 == 0 { v.mitt } else { v.skugga });
                let (tx, ty) = (x + lut, -h);
                let mut sol = vec![(tx, ty)]; for j in 0..9 { let a = -2.6 + j as f32 * 0.65 + r.s() * 0.08; sol.push((tx + a.cos() * 20.0, ty + a.sin() * 18.0 - 5.0)); }
                let _ = (&sol, &topp);
            }
            // tuschen sist: slumpen för formen är då redan dragen, så formen blir densamma på alla nivåer
            let _ = &toppar;
        }
        "motstrand" => {
            // andra stranden av Nilen (en lång låg remsa med palmkronor och hus i siluett): floden blir en flod, inte ett hav
            let sand = valorer(f(0)); let gron = valorer(f(1));
            let b = 1600.0;
            let mut strand = vec![(-b, 0.0)]; for i in 0..=16 { let x = -b + i as f32 * b / 8.0; strand.push((x, -90.0 - r.m(0.0, 40.0))); } strand.push((b, 0.0));
            block(d, r, &strand, &sand, 1.6);
            for i in 0..9 { let x = -b + 120.0 + i as f32 * (2.0 * b - 240.0) / 8.0 + r.s() * 60.0; let h = r.m(300.0, 520.0);
                d.band(vec![(x, -100.0, 5.0), (x + r.s() * 20.0, -h, 3.5)], lab("#6b5a40"));
                let k = klump(r, (x, -h), 70.0, 30.0, 12, 0.35); d.yta(k, if i % 2 == 0 { gron.mitt } else { gron.skugga }); }
            for i in 0..3 { let x = -b * 0.6 + i as f32 * b * 0.55; platt(d, r, rekt(x - 120.0, -100.0, x + 120.0, -240.0), mix(sand.mitt, sand.ljus, 0.4), 1.0); platt(d, r, rekt(x - 20.0, -100.0, x + 20.0, -160.0), lab(MORKT), 0.0); }
        }
        "villa" => {
            // förnämt hus i två våningar: vit puts, takterrass med skärmtak på stolpar, fönsterband, trädgårdsmur med port
            let v = valorer(f(0)); let tak = valorer(f(1));
            let (b, h) = ([800.0, 960.0][var % 2], [560.0, 640.0][var % 2]);
            block(d, r, &vec![(-b / 2.0, 0.0), (b / 2.0, 0.0), (b / 2.0 - 6.0, -h), (-b / 2.0 + 6.0, -h)], &v, 2.2);
            platt(d, r, rekt(-b / 2.0 - 12.0, -h, b / 2.0 + 12.0, -h - 28.0), mix(v.mitt, v.ljus, 0.4), 1.4);
            for x in [-b * 0.3, -b * 0.1, b * 0.1, b * 0.3] { platt(d, r, rekt(x - 22.0, -h * 0.8, x + 22.0, -h * 0.7), lab(MORKT), 0.8); }
            platt(d, r, valv(0.0, 55.0, 160.0), lab(MORKT), 1.0);
            // skärmtaket på taket (vass på stolpar)
            for x in [-b * 0.35, b * 0.05] { d.band(vec![(x, -h - 28.0, 3.0), (x, -h - 200.0, 3.0)], lab("#6b4a2b")); }
            block(d, r, &vec![(-b * 0.42, -h - 200.0), (b * 0.12, -h - 200.0), (b * 0.15, -h - 230.0), (-b * 0.45, -h - 230.0)], &tak, 1.2);
            // trädgårdsmuren framför
            platt(d, r, rekt(-b / 2.0 - 160.0, 0.0, -b / 2.0, -160.0), mix(v.mitt, v.skugga, 0.4), 1.2);
        }
        "silo" => {
            // spannmålsmagasin: tre kupoler av lertegel på en plattform, stege, liten lucka högt upp (som i gravmålningarna)
            let v = valorer(f(0));
            platt(d, r, rekt(-420.0, 0.0, 420.0, -80.0), mix(v.mitt, v.skugga, 0.4), 1.4);
            for (i, x) in [-260.0f32, 0.0, 260.0].iter().enumerate() { let h = [380.0, 440.0, 360.0][i];
                let mut k = vec![(x - 130.0, -80.0)]; for j in 0..=12 { let a = 3.14159 * j as f32 / 12.0; k.push((x - a.cos() * 130.0, -80.0 - (h - 80.0) * a.sin().powf(0.7))); } k.push((x + 130.0, -80.0));
                block(d, r, &k, &v, 2.0); platt(d, r, rekt(x - 18.0, -h * 0.85, x + 18.0, -h * 0.75), lab(MORKT), 0.6); }
            d.band(vec![(430.0, 0.0, 3.0), (300.0, -330.0, 3.0)], lab("#6b4a2b"));
        }
        "stand" => {
            // marknadsstånd: skärmtak av randigt tyg på fyra stolpar, ett bord med korgar och krukor
            let tyg = lab(["#b5482f", "#2f6ea3", "#c8a040"][var % 3]); let ljust = lab("#efe6d2"); let tra = valorer("#8a6a44");
            for x in [-160.0f32, 160.0] { d.band(vec![(x, 0.0, 4.0), (x, -230.0, 4.0)], tra.skugga); }
            let tak = vec![(-200.0, -230.0), (200.0, -230.0), (180.0, -270.0), (-180.0, -270.0)];
            d.yta(tak.clone(), ljust); for i in 0..5 { let x = -200.0 + i as f32 * 80.0; d.yta(vec![(x, -230.0), (x + 40.0, -230.0), (x + 38.0, -270.0), (x - 2.0, -270.0)], tyg); }
            tusch(d, r, &tak, 1.0, lab(TUSCH));
            block(d, r, &rekt(-170.0, 0.0, 170.0, -90.0), &tra, 1.2);
            for x in [-110.0f32, -30.0, 60.0, 120.0] { let k = klump(r, (x, -112.0), 26.0, 22.0, 10, 0.1); platt(d, r, k, lab(if x < 0.0 { "#c8a060" } else { "#b0683a" }), 0.8); }
        }
        "pyramid" => {
            // pyramid i fjärran (bara i IMPROV-provet: vid Nildeltats städer syns inga pyramider), ljus sida och skuggsida
            let v = valorer(f(0));
            let (b, h) = (2300.0 * if var == 1 { 0.7 } else { 1.0 }, 1460.0 * if var == 1 { 0.7 } else { 1.0 });
            d.yta(vec![(-b / 2.0, 0.0), (b * 0.1, 0.0), (0.0, -h)], v.ljus);
            d.yta(vec![(b * 0.1, 0.0), (b / 2.0, 0.0), (0.0, -h)], v.skugga);
            tusch(d, r, &vec![(-b / 2.0, 0.0), (b / 2.0, 0.0), (0.0, -h)], 2.0, lab(TUSCH));
        }
        "papyrustopp" => {
            // papyrustoppen för sig (användaren 2026-12-10: stråna på land, toppen som ett eget motiv): en solfjäder av blad
            let topp = valorer(f(1));
            let mut sol = vec![(0.0, 0.0)]; for j in 0..11 { let a = -2.9 + j as f32 * 0.58 + r.s() * 0.06; sol.push((a.cos() * 30.0, -12.0 + a.sin() * 28.0)); }
            block(d, r, &sol, &topp, 1.0);
        }
        "papyrskorg" => {
            // arken av papyrus, bestruken med jordbeck och tjära (2 Mos 2:3): avlång korg med lock, flätade band, svart botten
            let v = valorer(f(0)); let beck = lab(f(1));
            let kropp = vec![(-45.0, -6.0), (-40.0, -26.0), (40.0, -26.0), (45.0, -6.0), (36.0, 0.0), (-36.0, 0.0)];
            block(d, r, &kropp, &v, 1.6);
            platt(d, r, vec![(-44.0, -8.0), (44.0, -8.0), (36.0, 0.0), (-36.0, 0.0)], beck, 1.0);
            platt(d, r, vec![(-42.0, -26.0), (-30.0, -40.0), (30.0, -40.0), (42.0, -26.0)], mix(v.mitt, v.ljus, 0.3), 1.4);
            if d.reg.detalj == 0 { for i in 0..7 { let x = -36.0 + i as f32 * 12.0; d.band(vec![(x, -9.0, 0.8), (x + 2.0, -25.0, 0.8)], v.skugga); } }
        }
        _ => {}
    }
}

/// ett motiv ur vårt SVG-bibliotek (design/recept_svg.rs, gen/svgbibliotek.rs): formen är källans, målningen spelets –
/// de stora delarna i tre valörer med tusch (block), de små platta; längre bort faller småbitarna bort. Varianten skiftar valören.
pub fn mala_svg(delar: &[(&str, &[(f32, f32)])], d: &mut Duk, r: &mut Rng, var: usize) {
    let yta = |p: &[(f32, f32)]| { let mut s = 0.0; for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); s += a.0 * b.1 - b.0 * a.1; } (s / 2.0).abs() };
    let storst = delar.iter().map(|(_, p)| yta(p)).fold(1.0f32, f32::max);
    let skift = [0.0f32, 0.05, -0.04][var % 3];
    for (c, p) in delar {
        let a = yta(p) / storst;
        if (d.reg.detalj >= 2 && a < 0.08) || (d.reg.detalj == 1 && a < 0.02) { continue; }
        let mut v = valorer(c); for x in [&mut v.skugga, &mut v.mitt, &mut v.ljus] { x[0] += skift; }
        let vikt = (yta(p).sqrt() * 0.025).clamp(0.7, 3.0);
        if a > 0.15 { block(d, r, p, &v, vikt); } else { platt(d, r, p.to_vec(), v.mitt, if a > 0.04 { vikt * 0.6 } else { 0.0 }); }
    }
}
