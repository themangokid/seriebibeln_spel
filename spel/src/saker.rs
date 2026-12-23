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
pub fn har(sort: &str) -> bool { matches!(sort, "port" | "dorr" | "skepp" | "altare" | "svard" | "pengar" | "brev" | "bojor" | "frukt" | "sang" | "talt" | "sandal" | "stol" | "ankare" | "orm" | "fonster" | "fackla" | "pylon" | "obelisk" | "lerhus" | "papyrus" | "papyrustopp" | "papyrskorg" | "motstrand" | "villa" | "silo" | "stand" | "pyramid"
    | "vagn" | "brunn" | "bagare" | "skal" | "rokelsekar" | "lott" | "basun" | "oljehorn" | "spjut" | "stav" | "lyra" | "cymbal" | "ok" | "sigill" | "ugn" | "sad" | "avgud" | "tamburin" | "grashoppa" | "skold" | "sack" | "krona" | "bage" | "torn"
    | "lejon" | "varg" | "bjorn" | "rav" | "kvarnsten" | "skara" | "yxa" | "vinpress" | "kista" | "tyg" | "hydda" | "alabaster" | "gren" | "blomma" | "stentavlor" | "guldkalv") }

/// Fyrfotadjur från sidan (nivå 1 i ritprotokollet: en kropp, många djur): längd och höjd i cm, man (lejon), spetsiga öron
/// (varg, räv), svansens tjocklek och tofs. Huvudet åt höger.
struct Fyrfota { l: f32, h: f32, man: bool, spetsora: bool, svans: f32, tofs: bool, tung: bool }
fn fyrfota(d: &mut Duk, r: &mut Rng, v: &Valorer, f: Fyrfota, var: usize) {
    let (l, h) = (f.l * r.m(0.95, 1.05), f.h * r.m(0.95, 1.05));
    let ben = h * if f.tung { 0.38 } else { 0.5 };
    let (bx0, bx1) = (-l * 0.45, l * 0.3);
    // ben (bortre mörkare), sedan kroppen
    for (x, mork) in [(bx0 + 4.0, true), (bx1 - 4.0, true), (bx0 + 12.0, false), (bx1 + 4.0, false)] {
        let fot = if var % 2 == 1 && !mork { x + 6.0 } else { x };
        d.band(vec![(x, -ben - 4.0, h * 0.07), (fot, 0.0, h * 0.055)], if mork { v.skugga } else { v.mitt });
    }
    let kropp = klump(r, ((bx0 + bx1) / 2.0, -ben - h * 0.22), (bx1 - bx0) / 2.0 + 6.0, h * if f.tung { 0.3 } else { 0.22 }, 20, 0.04);
    block(d, r, &kropp, v, 1.2);
    // svans
    let sv = vec![(bx0 - 2.0, -ben - h * 0.32, f.svans), (bx0 - l * 0.18, -ben - h * 0.12, f.svans * 0.9), (bx0 - l * 0.24, -ben + h * 0.05, f.svans * 0.7)];
    d.band(sv, v.skugga);
    if f.tofs { d.yta(ellips((bx0 - l * 0.24, -ben + h * 0.07), f.svans * 1.6, f.svans * 1.6, 8), lab(MORKT)); }
    // hals och huvud
    let (hx, hy) = (bx1 + l * 0.14, -ben - h * if f.tung { 0.45 } else { 0.55 });
    // halsen från bringan upp till huvudet
    d.band(vec![(bx1 - 2.0, -ben - h * 0.25, h * 0.13), (hx - h * 0.02, hy + h * 0.02, h * 0.1)], v.mitt);
    if f.man { let m = klump(r, (bx1 + l * 0.06, hy + h * 0.05), h * 0.26, h * 0.3, 18, 0.12); block(d, r, &m, &valorer("#8a5a2a"), 1.0); }
    let huvud = vec![(hx - h * 0.12, hy - h * 0.12), (hx + h * 0.08, hy - h * 0.1), (hx + h * 0.24, hy + h * 0.02), (hx + h * 0.22, hy + h * 0.08), (hx + h * 0.02, hy + h * 0.12), (hx - h * 0.12, hy + h * 0.08)];
    block(d, r, &huvud, v, 0.9);
    d.yta(ellips((hx + h * 0.22, hy + h * 0.04), h * 0.03, h * 0.03, 6), lab(MORKT));
    d.yta(ellips((hx + h * 0.04, hy - h * 0.03), h * 0.022, h * 0.022, 6), lab(MORKT));
    let ora = if f.spetsora { vec![(hx - h * 0.1, hy - h * 0.1), (hx - h * 0.06, hy - h * 0.26), (hx + h * 0.0, hy - h * 0.1)] } else { ellips((hx - h * 0.05, hy - h * 0.12), h * 0.05, h * 0.05, 8) };
    platt(d, r, ora, v.skugga, 0.5);
}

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
        // ── femte omgången (2026-12-15): gren, blomma, stentavlor ──
        "gren" => {
            // 0 palmkvist (Joh 12:13), 1 lövgren, 2 en hög avbrutna kvistar
            let gron = valorer(f(0)); let tra = lab("#7a5a3a");
            match var % 3 {
                0 => { d.band(vec![(0.0, 0.0, 1.0), (10.0, -60.0, 0.8)], tra); for i in 0..9 { let t = 0.25 + i as f32 * 0.08; let (x, y) = (10.0 * t, -60.0 * t); for s in [-1.0f32, 1.0] { d.band(vec![(x, y, 0.8), (x + s * 14.0, y + 4.0, 0.3)], gron.mitt); } } }
                1 => { d.band(vec![(0.0, 0.0, 1.4), (6.0, -40.0, 1.0), (2.0, -70.0, 0.6)], tra); for (x, y) in [(6.0f32, -30.0f32), (2.0, -50.0), (4.0, -66.0), (-6.0, -42.0)] { let k = klump(r, (x, y), 9.0, 6.0, 10, 0.1); block(d, r, &k, &gron, 0.5); } }
                _ => { for i in 0..5 { let x = -20.0 + i as f32 * 9.0; d.band(vec![(x, -2.0, 1.2), (x + 18.0 + r.s() * 4.0, -6.0 - i as f32, 1.0)], tra); } }
            }
        }
        "blomma" => {
            // vilda blommor och liljor (Matt 6:28): 0 en tuva med blommor, 1 en lilja, 2 spridda
            let stjalk = lab("#5a7a3a"); let kron = valorer(f(0));
            let n = match var % 3 { 1 => 1, 0 => 5, _ => 8 };
            for i in 0..n { let x = if n == 1 { 0.0 } else { -24.0 + i as f32 * 48.0 / n as f32 + r.s() * 3.0 }; let h = r.m(18.0, 34.0);
                d.band(vec![(x, 0.0, 0.5), (x + r.s() * 3.0, -h, 0.4)], stjalk); let b = vec![(x - 3.0, -h + 1.0), (x - 2.0, -h - 5.0), (x, -h - 2.0), (x + 2.0, -h - 5.0), (x + 3.0, -h + 1.0)]; block(d, r, &b, &kron, 0.3); }
        }
        "stentavlor" => {
            // två stentavlor med rundad överkant (2 Mos 31:18, 34:1), skrivna på båda sidor; 1 sönderslagna (32:19)
            let sten = valorer(f(0));
            if var % 2 == 0 { for x in [-13.0f32, 13.0] { let t = { let mut v = valv(x, 11.0, 34.0); v.reverse(); v }; block(d, r, &t, &sten, 0.8); if d.reg.detalj == 0 { for k in 0..5 { let y = -10.0 - k as f32 * 6.0; d.band(vec![(x - 7.0, y, 0.4), (x + 7.0, y, 0.4)], sten.skugga); } } } }
            else { for (x, y, a) in [(-14.0f32, -6.0f32, 1.0f32), (2.0, -4.0, -1.0), (16.0, -5.0, 1.0)] { let k = vec![(x - 8.0, y + 4.0), (x - 6.0 * a, y - 9.0), (x + 7.0, y - 6.0), (x + 8.0, y + 4.0)]; block(d, r, &k, &sten, 0.6); } }
        }
        "guldkalv" => {
            // den gjutna kalven (2 Mos 32:4) på ett stenfundament: bibliotekets oxe, mindre och i guld rakt igenom
            let sten = valorer("#b8a684"); block(d, r, &[(-58.0, 0.0), (-52.0, -34.0), (52.0, -34.0), (58.0, 0.0)], &sten, 1.4);
            if let Some(delar) = crate::pensel::svgbib::motiv("oxe") { let bredd = delar.iter().flat_map(|x| x.1.iter()).map(|p| p.0.abs()).fold(1.0f32, f32::max); let q = 56.0 / bredd;
                let guld: Vec<(&str, Vec<(f32, f32)>)> = delar.iter().enumerate().map(|(i, x)| ([f(0), "#c98f22", "#e6ba4a"][i % 3], x.1.iter().map(|p| (p.0 * q, p.1 * q - 33.0)).collect())).collect();
                let lan: Vec<(&str, &[(f32, f32)])> = guld.iter().map(|x| (x.0, x.1.as_slice())).collect(); mala_svg(&lan, d, r, var); }
        }
        // ── fjärde omgången (2026-12-15): vilda djur ur en kropp, redskap och hushåll ──
        "lejon" => fyrfota(d, r, &valorer(f(0)), Fyrfota { l: 190.0, h: 100.0, man: true, spetsora: false, svans: 3.0, tofs: true, tung: false }, var),
        "varg" => fyrfota(d, r, &valorer(f(0)), Fyrfota { l: 130.0, h: 80.0, man: false, spetsora: true, svans: 6.0, tofs: false, tung: false }, var),
        "bjorn" => fyrfota(d, r, &valorer(f(0)), Fyrfota { l: 170.0, h: 110.0, man: false, spetsora: false, svans: 2.0, tofs: false, tung: true }, var),
        "rav" => fyrfota(d, r, &valorer(f(0)), Fyrfota { l: 80.0, h: 42.0, man: false, spetsora: true, svans: 6.0, tofs: false, tung: false }, var),
        "kvarnsten" => {
            // 0 handkvarn: liggande underliggare och löpare (2 Mos 11:5), 1 stor rund kvarnsten (dras av åsna, Mark 9:42), 2 stående kvarnsten
            let sten = valorer(f(0));
            match var % 3 {
                0 => { let u = vec![(-30.0, 0.0), (-34.0, -10.0), (30.0, -14.0), (34.0, 0.0)]; block(d, r, &u, &sten, 1.0); let lop = klump(r, (0.0, -18.0), 14.0, 6.0, 12, 0.05); block(d, r, &lop, &sten, 0.8); }
                1 => { let e = ellips((0.0, -14.0), 60.0, 14.0, 24); block(d, r, &e, &sten, 1.4); d.yta(ellips((0.0, -16.0), 10.0, 3.0, 12), lab(MORKT)); }
                _ => { let e = ellips((0.0, -55.0), 14.0, 55.0, 24); block(d, r, &e, &sten, 1.4); d.yta(ellips((2.0, -55.0), 3.0, 9.0, 10), lab(MORKT)); }
            }
        }
        "skara" => {
            // skära med skaft av trä och böjd egg (5 Mos 16:9); 0 liggande, 1 med en kärve bredvid
            let jarn = valorer("#8a8480"); let tra = lab(f(0));
            d.band(vec![(-16.0, -2.0, 1.6), (-4.0, -3.0, 1.6)], tra);
            let egg = kurva((-4.0, -3.0), (10.0, -14.0), (16.0, -2.0), 1.6, 1.0, 10); d.yta(band_yta(&egg), jarn.mitt); tusch(d, r, &band_yta(&egg), 0.4, lab(TUSCH));
            if var % 2 == 1 { let k = vec![(24.0, 0.0), (28.0, -30.0), (22.0, -55.0), (40.0, -55.0), (34.0, -30.0), (38.0, 0.0)]; block(d, r, &k, &valorer("#d8b860"), 0.8); }
        }
        "yxa" => {
            // yxa med skaft och blad av järn eller brons; 0 liggande, 1 i en stubbe
            let jarn = valorer("#7a7470"); let tra = lab(f(0));
            if var % 2 == 0 { d.band(vec![(-28.0, -2.0, 1.8), (20.0, -3.0, 1.8)], tra); let b = vec![(14.0, -3.0), (16.0, -14.0), (26.0, -16.0), (26.0, 6.0), (16.0, 4.0)]; block(d, r, &b, &jarn, 0.6); }
            else { let st = rekt(-22.0, -24.0, 22.0, 0.0); block(d, r, &st, &valorer("#8a6a44"), 1.0); d.yta(ellips((0.0, -24.0), 22.0, 5.0, 14), lab("#c8a070")); d.band(vec![(0.0, -26.0, 1.8), (18.0, -64.0, 1.6)], tra); let b = vec![(-2.0, -24.0), (-12.0, -34.0), (-6.0, -40.0), (4.0, -30.0)]; block(d, r, &b, &jarn, 0.5); }
        }
        "vinpress" => {
            // vinpress uthuggen i berget: ett grunt trampkar och ett lägre uppsamlingskar (Jes 5:2); 1 med druvor i karet
            let sten = valorer(f(0));
            let kar = vec![(-90.0, 0.0), (-90.0, -28.0), (20.0, -28.0), (20.0, 0.0)]; block(d, r, &kar, &sten, 1.4);
            d.yta(ellips((-35.0, -28.0), 52.0, 8.0, 18), if var % 2 == 1 { lab("#6a2a4a") } else { lab(MORKT) });
            let lag = vec![(30.0, 0.0), (30.0, -16.0), (80.0, -16.0), (80.0, 0.0)]; block(d, r, &lag, &sten, 1.0); d.yta(ellips((55.0, -16.0), 22.0, 4.0, 12), lab("#4a1a2a"));
            d.band(vec![(20.0, -24.0, 1.6), (32.0, -16.0, 1.4)], sten.skugga);
        }
        "kista" => {
            // 0 kista av trä med lock, 1 fotpall, 2 offerkista med ett hål i locket (2 Kung 12:9)
            let tra = valorer(f(0));
            match var % 3 {
                1 => { let t = rekt(-24.0, -14.0, 24.0, -8.0); block(d, r, &t, &tra, 0.8); for x in [-18.0f32, 18.0] { d.band(vec![(x, -8.0, 1.8), (x, 0.0, 1.8)], tra.skugga); } }
                _ => { let k = rekt(-30.0, -36.0, 30.0, 0.0); block(d, r, &k, &tra, 1.2); let lock = rekt(-32.0, -42.0, 32.0, -36.0); block(d, r, &lock, &tra, 0.8);
                       d.band(vec![(-30.0, -18.0, 1.0), (30.0, -18.0, 1.0)], valorer("#8a8070").skugga); if var % 3 == 2 { d.yta(ellips((0.0, -42.0), 6.0, 1.4, 8), lab(MORKT)); } }
            }
        }
        "tyg" => {
            // tyg: 0 vikt linne, 1 en rulle, 2 ett utbrett klädesplagg
            let v = valorer(f(0));
            match var % 3 {
                0 => { for i in 0..3 { let y = -4.0 - i as f32 * 4.0; let t = rekt(-20.0 + i as f32, y - 4.0, 20.0 - i as f32, y); block(d, r, &t, &v, 0.5); } }
                1 => { let e = rekt(-26.0, -14.0, 26.0, 0.0); block(d, r, &e, &v, 0.7); d.yta(ellips((26.0, -7.0), 3.0, 7.0, 10), v.skugga); }
                _ => { let k = vec![(-40.0, 0.0), (-34.0, -4.0), (-10.0, -3.0), (10.0, -5.0), (36.0, -3.0), (40.0, 0.0)]; block(d, r, &k, &v, 0.7); }
            }
        }
        "hydda" => {
            // lövhydda av stänger och grenar (3 Mos 23:42, Neh 8:15, Jona 4:5): fyra stolpar, ett tak av löv
            let tra = lab(f(0)); let lov = valorer("#6a8a44");
            for x in [-70.0f32, -40.0, 40.0, 70.0] { d.band(vec![(x, 0.0, 2.4), (x * 0.95, -170.0, 2.2)], tra); }
            let tak = klump(r, (0.0, -180.0), 90.0, 22.0, 22, 0.12); block(d, r, &tak, &lov, 1.4);
            if d.reg.detalj == 0 { for _ in 0..6 { let x = r.m(-80.0, 80.0); d.band(vec![(x, -170.0, 2.0), (x + r.s() * 10.0, -140.0, 1.2)], lov.mitt); } }
        }
        "alabaster" => {
            // alabasterflaska med smal hals (Mark 14:3); 0 hel, 1 med avbruten hals (hon bröt flaskan)
            let v = valorer(f(0));
            let k = vec![(-3.0, 0.0), (-5.0, -6.0), (-4.5, -13.0), (-1.6, -16.0), (-1.4, -20.0), (1.4, -20.0), (1.6, -16.0), (4.5, -13.0), (5.0, -6.0), (3.0, 0.0)];
            let k: Vec<P> = if var % 2 == 1 { k.into_iter().map(|p: P| (p.0, p.1.max(-17.0f32))).collect() } else { k };
            block(d, r, &k, &v, 0.4);
            if var % 2 == 1 { d.yta(ellips((7.0, -1.0), 2.0, 1.0, 6), v.mitt); }
        }
        // ── tredje omgången (2026-12-15): det som syns som ikon i flest scener ──
        "skold" => {
            // 0 rund sköld av läder på trä med bronsbuckla, 1 stor avlång sköld (bärs framför spjutkämpen), 2 liggande rund
            let lader = valorer(f(0)); let brons = valorer("#b08a4a");
            match var % 3 {
                1 => { let s = vec![(-28.0, 0.0), (-30.0, -100.0), (-20.0, -115.0), (20.0, -115.0), (30.0, -100.0), (28.0, 0.0)]; block(d, r, &s, &lader, 1.4); d.band(vec![(0.0, -110.0, 1.4), (0.0, -4.0, 1.4)], lader.skugga); }
                2 => { let e = ellips((0.0, -6.0), 34.0, 8.0, 20); block(d, r, &e, &lader, 1.0); d.yta(ellips((0.0, -8.0), 8.0, 2.4, 10), brons.ljus); }
                _ => { let e = ellips((0.0, -34.0), 34.0, 34.0, 24); block(d, r, &e, &lader, 1.2); d.ytor(ring((0.0, -34.0), 34.0, 34.0, 3.0, 24), brons.skugga); d.yta(ellips((0.0, -34.0), 9.0, 9.0, 12), brons.ljus); }
            }
        }
        "sack" => {
            // säck av säckväv eller skinn, knuten upptill; 0 stående, 1 två stående, 2 liggande
            let v = valorer(f(0));
            let sack = |d: &mut Duk, r: &mut Rng, x: f32, h: f32| { let k = vec![(x - 22.0, 0.0), (x - 26.0, -h * 0.5), (x - 14.0, -h * 0.85), (x - 6.0, -h), (x + 6.0, -h), (x + 14.0, -h * 0.85), (x + 26.0, -h * 0.5), (x + 22.0, 0.0)]; block(d, r, &k, &v, 1.0); d.band(vec![(x - 7.0, -h * 0.88, 1.4), (x + 7.0, -h * 0.88, 1.4)], v.skugga); };
            match var % 3 { 0 => sack(d, r, 0.0, 60.0), 1 => { sack(d, r, -18.0, 55.0); sack(d, r, 20.0, 62.0); } _ => { let k = klump(r, (0.0, -14.0), 34.0, 14.0, 18, 0.06); let mut k2 = k.clone(); for q in &mut k2 { if q.1 > 0.0 { q.1 = 0.0; } } block(d, r, &k2, &v, 1.0); } }
        }
        "krona" => {
            // 0 diadem (ett band av guld), 1 krona med uddar (kungens, 2 Sam 12:30), 2 lagerkrans
            match var % 3 {
                2 => { d.ytor(ring((0.0, -4.0), 10.0, 3.5, 1.6, 16), lab("#6a8a44")); }
                1 => { let g = valorer("#d8b040"); let k = vec![(-10.0, 0.0), (-11.0, -8.0), (-7.0, -5.0), (-3.5, -10.0), (0.0, -5.0), (3.5, -10.0), (7.0, -5.0), (11.0, -8.0), (10.0, 0.0)]; block(d, r, &k, &g, 0.5); d.yta(ellips((0.0, -3.0), 1.6, 1.6, 6), lab("#a03030")); }
                _ => { let g = valorer("#d8b040"); d.ytor(ring((0.0, -3.0), 10.0, 3.0, 1.4, 16), g.mitt); d.yta(ellips((0.0, -5.0), 1.4, 1.4, 6), lab("#3a6aa0")); }
            }
        }
        "bage" => {
            // 0 båge (sammansatt, svängd) med koger och pilar, 1 bara båge, 2 pilar i ett koger
            let tra = lab(f(0)); let kog = valorer("#8a5a32");
            if var % 3 != 2 { d.band(vec![(0.0, -2.0, 1.6), (-8.0, -30.0, 2.0), (-4.0, -50.0, 2.0), (4.0, -62.0, 1.6)], tra); d.band(vec![(0.0, -2.0, 0.3), (4.0, -62.0, 0.3)], lab("#e8dcc0")); }
            if var % 3 != 1 { let x = if var % 3 == 2 { 0.0 } else { 16.0 }; let k = vec![(x - 5.0, 0.0), (x - 6.0, -40.0), (x + 6.0, -40.0), (x + 5.0, 0.0)]; block(d, r, &k, &kog, 0.7); for i in 0..4 { let px = x - 4.0 + i as f32 * 2.6; d.band(vec![(px, -40.0, 0.5), (px + 1.0, -52.0, 0.5)], tra); d.yta(ellips((px + 1.0, -53.0), 1.2, 2.2, 6), lab("#e8e0d0")); } }
        }
        "torn" => {
            // vakttorn av sten (i vingården, Jes 5:2; på muren); 0 runt, 1 fyrkantigt med lövhydda ovanpå
            let sten = valorer(f(0));
            let (b, h) = (r.m(110.0, 140.0), r.m(320.0, 400.0));
            let k = if var % 2 == 0 { vec![(-b / 2.0, 0.0), (-b * 0.42, -h), (b * 0.42, -h), (b / 2.0, 0.0)] } else { rekt(-b / 2.0, -h, b / 2.0, 0.0) };
            block(d, r, &k, &sten, 2.2); skift(d, r, -b / 2.0, b / 2.0, -h, 0.0, 26.0, mix(sten.skugga, sten.mitt, 0.3));
            d.yta(valv(0.0, 40.0, 70.0), lab(MORKT));
            if var % 2 == 1 { let tak = vec![(-b * 0.5, -h), (0.0, -h - 50.0), (b * 0.5, -h)]; block(d, r, &tak, &valorer("#8a7a4a"), 1.0); }
            else { for i in 0..4 { let x = -b * 0.4 + i as f32 * b * 0.27; d.yta(rekt(x - 8.0, -h - 18.0, x + 8.0, -h), sten.mitt); } }
        }
        // ── andra omgången (2026-12-15): säd, avgud, tamburin, gräshoppa ──
        "sad" => {
            // 0 kärve bunden med halm (1 Mos 37:7), 1 stående strån med ax på åkern, 2 en hög tröskad säd
            let halm = valorer(f(0)); let ax = lab("#c89a3a");
            match var % 3 {
                0 => { let k = vec![(-14.0, 0.0), (-8.0, -40.0), (-16.0, -78.0), (16.0, -78.0), (8.0, -40.0), (14.0, 0.0)]; block(d, r, &k, &halm, 1.2);
                       d.band(vec![(-9.0, -42.0, 2.0), (9.0, -40.0, 2.0)], halm.skugga);
                       if d.reg.detalj == 0 { for i in 0..7 { let x = -14.0 + i as f32 * 4.6; d.band(vec![(x * 0.6, -60.0, 0.6), (x, -88.0, 1.4)], ax); } } }
                1 => { for i in 0..11 { let x = -30.0 + i as f32 * 6.0 + r.s() * 2.0; let top = -r.m(80.0, 100.0); let b = x + r.s() * 6.0; d.band(vec![(x, 0.0, 0.8), (b, top, 0.7)], halm.skugga); d.yta(ellips((b, top - 6.0), 1.8, 7.0, 8), ax); } }
                _ => { let k = klump(r, (0.0, -14.0), 40.0, 15.0, 20, 0.05); let mut k2 = k.clone(); for q in &mut k2 { if q.1 > 0.0 { q.1 = 0.0; } } block(d, r, &k2, &valorer("#c8a050"), 1.2); }
            }
        }
        "avgud" => {
            // 0 liten gudabild av brons på en sockel (kanaaneisk statyett), 1 rest sten (massebah), 2 Asherapåle av trä
            match var % 3 {
                0 => { let sockel = rekt(-10.0, -8.0, 10.0, 0.0); block(d, r, &sockel, &valorer("#b8a684"), 0.8); let brons = valorer(f(0));
                       let kropp = vec![(-4.0, -8.0), (-5.0, -30.0), (-3.0, -36.0), (3.0, -36.0), (5.0, -30.0), (4.0, -8.0)]; block(d, r, &kropp, &brons, 0.7);
                       d.yta(ellips((0.0, -40.0), 3.2, 4.0, 10), brons.mitt); platt(d, r, vec![(-3.0, -43.0), (0.0, -52.0), (3.0, -43.0)], brons.skugga, 0.5);
                       d.band(vec![(4.0, -32.0, 1.4), (9.0, -40.0, 1.2), (8.0, -47.0, 1.0)], brons.skugga); d.band(vec![(-4.0, -32.0, 1.4), (-8.0, -24.0, 1.2)], brons.skugga); }
                1 => { let s = vec![(-20.0, 0.0), (-22.0, -90.0), (-12.0, -120.0), (8.0, -122.0), (20.0, -95.0), (18.0, 0.0)]; block(d, r, &s, &valorer("#a89a84"), 1.6); }
                _ => { let tra = valorer("#7a5a3a"); d.band(vec![(0.0, 0.0, 9.0), (0.0, -200.0, 7.0)], tra.skugga); d.band(vec![(1.0, -2.0, 5.0), (1.0, -198.0, 4.0)], tra.mitt);
                       if d.reg.detalj == 0 { for y in [-150.0f32, -110.0, -70.0] { d.band(vec![(-5.0, y, 1.0), (5.0, y - 4.0, 1.0)], tra.skugga); } } d.yta(ellips((0.0, -205.0), 9.0, 8.0, 10), lab("#6a8a44")); }
            }
        }
        "tamburin" => {
            // handtrumma (2 Mos 15:20, Mirjam): ram med skinn; 0 stående, 1 liggande
            let ram = valorer(f(0)); let skinn = valorer("#e0cca0");
            if var % 2 == 0 { let e = ellips((0.0, -16.0), 5.0, 16.0, 20); block(d, r, &e, &ram, 0.8); d.yta(ellips((1.5, -16.0), 2.6, 13.0, 16), skinn.mitt); }
            else { let e = ellips((0.0, -3.0), 16.0, 4.5, 20); block(d, r, &e, &ram, 0.8); d.yta(ellips((0.0, -4.0), 13.0, 3.0, 16), skinn.mitt); }
        }
        "grashoppa" => {
            // gräshoppa: kropp, huvud, långa bakben
            let v = valorer(f(0));
            let k = vec![(-6.0, -2.0), (4.0, -3.0), (6.0, -2.0), (4.0, -1.0), (-6.0, -1.0)]; block(d, r, &k, &v, 0.3);
            d.yta(ellips((6.5, -2.4), 1.4, 1.2, 8), v.skugga);
            d.band(vec![(-2.0, -2.5, 0.4), (-5.0, -5.5, 0.4), (-8.0, 0.0, 0.3)], v.skugga); d.band(vec![(2.0, -1.0, 0.3), (3.0, 0.0, 0.3)], v.skugga);
        }
        // ── femton vardagsföremål (2026-12-15, täckningens arbetslista; förlagor: tabun/tannur = stympad kon av lera med öppning
        //    upptill, ~1 m; kinnor = smal asymmetrisk lyra med tvärok, ~9 strängar (Megiddo-elfenbenet); stridsvagn med sexekrade
        //    hjul (18:e dyn. och framåt), oxkärra med skivhjul; brunn med stor sten över öppningen, 1 Mos 29:2) ──
        "vagn" => {
            // 0 oxkärra med skivhjul, 1 lätt stridsvagn med sexekrade hjul och dissel, 2 kärra lastad med säckar
            let tra = valorer(f(0)); let morkt_tra = valorer("#5a3a22");
            let hjul = |d: &mut Duk, r: &mut Rng, cx: f32, rh: f32, ekrar: usize| {
                let e = ellips((cx, -rh), rh, rh, 24);
                if ekrar == 0 { block(d, r, &e, &morkt_tra, 1.6); d.yta(ellips((cx, -rh), rh * 0.25, rh * 0.25, 10), morkt_tra.skugga); }
                else { d.ytor(ring((cx, -rh), rh, rh, rh * 0.12, 24), morkt_tra.skugga); for i in 0..ekrar { let a = i as f32 / ekrar as f32 * 6.283; d.band(vec![(cx, -rh, 2.2), (cx + a.cos() * rh * 0.9, -rh + a.sin() * rh * 0.9, 2.0)], morkt_tra.skugga); } d.yta(ellips((cx, -rh), rh * 0.18, rh * 0.18, 10), morkt_tra.mitt); }
            };
            if var % 3 == 1 {
                let korg = vec![(-50.0, -40.0), (-50.0, -95.0), (-20.0, -110.0), (30.0, -100.0), (40.0, -40.0)];
                d.band(vec![(30.0, -50.0, 4.0), (140.0, -80.0, 3.5), (190.0, -95.0, 3.0)], tra.skugga);
                block(d, r, &korg, &valorer("#a86a3a"), 1.6); hjul(d, r, -5.0, 45.0, 6);
            } else {
                let lada = rekt(-110.0, -95.0, 110.0, -55.0); block(d, r, &lada, &tra, 1.8);
                if d.reg.detalj == 0 { for j in 1..5 { let x = -110.0 + 44.0 * j as f32; d.band(vec![(x, -94.0, 0.8), (x, -56.0, 0.8)], tra.skugga); } }
                d.band(vec![(100.0, -70.0, 5.0), (230.0, -60.0, 4.0)], tra.skugga);
                if var % 3 == 2 { for (x, c) in [(-60.0f32, "#c8b898"), (-5.0, "#b8a888"), (50.0, "#c8b898")] { let k = klump(r, (x, -112.0), 28.0, 20.0, 16, 0.08); block(d, r, &k, &valorer(c), 1.0); } }
                hjul(d, r, 0.0, 55.0, 0);
            }
        }
        "brunn" => {
            // 0 stenring med en stor sten över öppningen (1 Mos 29:2–3), 1 öppen med rep och kruka, 2 låg med vattenho bredvid
            let sten = valorer(f(0));
            let (b, h) = (r.m(150.0, 180.0), if var % 3 == 2 { 45.0 } else { 70.0 });
            let ring_ = rekt(-b / 2.0, -h, b / 2.0, 0.0); block(d, r, &ring_, &sten, 2.0);
            skift(d, r, -b / 2.0, b / 2.0, -h, 0.0, 22.0, mix(sten.skugga, sten.mitt, 0.3));
            let topp = ellips((0.0, -h), b / 2.0, b * 0.12, 24); block(d, r, &topp, &sten, 1.6);
            if var % 3 == 0 { let lock = klump(r, (0.0, -h - 14.0), b * 0.42, 16.0, 20, 0.06); block(d, r, &lock, &valorer("#a89a80"), 1.6); }
            else { d.yta(ellips((0.0, -h), b * 0.36, b * 0.08, 20), lab(MORKT)); }
            if var % 3 == 1 { d.band(vec![(0.0, -h, 1.2), (5.0, -h - 30.0, 1.0), (b * 0.55, -h - 10.0, 1.0)], lab("#6a5a3a")); let k = klump(r, (b * 0.55 + 10.0, -14.0), 13.0, 14.0, 14, 0.05); block(d, r, &k, &valorer("#b0683a"), 1.0); }
            if var % 3 == 2 { let ho = vec![(b / 2.0 + 10.0, -28.0), (b / 2.0 + 150.0, -28.0), (b / 2.0 + 140.0, 0.0), (b / 2.0 + 20.0, 0.0)]; block(d, r, &ho, &sten, 1.4); d.yta(rekt(b / 2.0 + 20.0, -26.0, b / 2.0 + 140.0, -20.0), lab("#5a7a8a")); }
        }
        "bagare" => {
            // 0 bägare på fot (metall), 1 lerkopp med öra, 2 enkel skålformad bägare
            let v = valorer(if var % 3 == 0 { "#b8b0a0" } else { f(0) });
            if var % 3 == 0 { let skal_ = vec![(-7.0, -16.0), (7.0, -16.0), (5.0, -9.0), (1.2, -7.5), (1.2, -2.0), (5.0, 0.0), (-5.0, 0.0), (-1.2, -2.0), (-1.2, -7.5), (-5.0, -9.0)]; block(d, r, &skal_, &v, 0.8); }
            else if var % 3 == 1 { let k = vec![(-5.0, -11.0), (5.0, -11.0), (4.5, 0.0), (-4.5, 0.0)]; d.ytor(ring((6.5, -6.0), 3.0, 3.5, 1.2, 10), v.skugga); block(d, r, &k, &v, 0.8); }
            else { let k = vec![(-7.0, -9.0), (7.0, -9.0), (4.0, -1.0), (2.5, 0.0), (-2.5, 0.0), (-4.0, -1.0)]; block(d, r, &k, &v, 0.8); }
            d.yta(ellips((0.0, if var % 3 == 1 { -11.0 } else if var % 3 == 0 { -16.0 } else { -9.0 }), if var % 3 == 1 { 5.0 } else { 7.0 }, 1.2, 12), v.skugga);
        }
        "skal" => {
            // 0 lerskål med rödbrun slip, 1 bronsskål (offerskål), 2 flatt fat med bröd
            let v = valorer(if var % 3 == 1 { "#b08a4a" } else { f(0) });
            let (b, h) = if var % 3 == 2 { (40.0, 5.0) } else { (30.0, 10.0) };
            let k = vec![(-b / 2.0, -h), (b / 2.0, -h), (b * 0.32, -h * 0.2), (b * 0.2, 0.0), (-b * 0.2, 0.0), (-b * 0.32, -h * 0.2)];
            block(d, r, &k, &v, 1.0); d.yta(ellips((0.0, -h), b / 2.0, 2.0, 16), v.skugga);
            if var % 3 == 0 && d.reg.detalj == 0 { d.band(vec![(-b * 0.45, -h * 0.75, 1.0), (b * 0.45, -h * 0.75, 1.0)], lab("#e8d8b8")); }
            if var % 3 == 2 { for x in [-8.0f32, 6.0] { let br = ellips((x, -h - 3.0), 9.0, 3.0, 12); block(d, r, &br, &valorer("#c8904a"), 0.6); } }
        }
        "rokelsekar" => {
            // 0 bronspanna med skaft och glöd, 1 litet stenaltare för rökelse med fyra horn (Arad, Megiddo), 2 panna med rök
            let brons = valorer(f(0)); let glod = lab("#e0602a");
            if var % 3 == 1 {
                let a = rekt(-20.0, -50.0, 20.0, 0.0); block(d, r, &a, &valorer("#c8b898"), 1.4);
                for x in [-18.0f32, 18.0] { platt(d, r, vec![(x - 4.0, -50.0), (x, -58.0), (x + 4.0, -50.0)], valorer("#c8b898").mitt, 0.8); }
                d.yta(ellips((0.0, -51.0), 12.0, 2.5, 10), glod);
            } else {
                d.band(vec![(10.0, -5.0, 2.4), (55.0, -14.0, 2.0)], brons.skugga);
                let p = vec![(-14.0, -8.0), (14.0, -8.0), (10.0, 0.0), (-10.0, 0.0)]; block(d, r, &p, &brons, 0.9);
                for _ in 0..5 { d.yta(ellips((r.m(-9.0, 9.0), -9.0), 2.4, 1.4, 8), glod); }
            }
            if var % 3 != 0 && d.reg.detalj == 0 { let y0 = if var % 3 == 1 { -55.0 } else { -12.0 }; d.band(vec![(0.0, y0, 2.0), (6.0, y0 - 18.0, 3.0), (-3.0, y0 - 38.0, 4.0), (4.0, y0 - 60.0, 2.0)], lab("#d8d4cc")); }
        }
        "lott" => {
            // 0 ett par slätstenar (ljus och mörk), 1 en handfull småstenar, 2 en liten påse med stenarna bredvid
            let ljus = valorer("#d8d0c0"); let mork = valorer("#4a4440");
            match var % 3 {
                0 => { for (x, v) in [(-4.0f32, &ljus), (4.0, &mork)] { let e = ellips((x, -2.0), 3.2, 2.0, 10); block(d, r, &e, v, 0.6); } }
                1 => { for i in 0..6 { let e = ellips((-10.0 + i as f32 * 4.0, -1.6), r.m(1.4, 2.2), 1.2, 8); block(d, r, &e, if i % 2 == 0 { &ljus } else { &mork }, 0.5); } }
                _ => { let k = klump(r, (-4.0, -5.0), 5.0, 5.0, 14, 0.06); block(d, r, &k, &valorer(f(0)), 0.8); for x in [5.0f32, 9.0] { let e = ellips((x, -1.6), 2.0, 1.4, 8); block(d, r, &e, &ljus, 0.5); } }
            }
        }
        "basun" => {
            // 0 shofar: ett vridet baggehorn, 1 rak silvertrumpet med utsvängd klocka (4 Mos 10:2), 2 två trumpeter
            if var % 3 == 0 {
                let horn = kurva((-22.0, -3.0), (0.0, -2.0), (24.0, -16.0), 2.2, 7.0, 12);
                d.yta(band_yta(&horn), valorer(f(0)).mitt); tusch(d, r, &band_yta(&horn), 0.7, lab(TUSCH));
                if d.reg.detalj == 0 { for i in 1..5 { let t = i as f32 / 5.0; let x = -22.0 + 46.0 * t; d.band(vec![(x, -3.0 - 13.0 * t * t, 0.5), (x + 1.5, -0.5 - 13.0 * t * t, 0.5)], valorer(f(0)).skugga); } }
            } else {
                let silver = valorer("#c8c8c0");
                for k in 0..(if var % 3 == 2 { 2 } else { 1 }) { let y = -2.5 - k as f32 * 6.0; let dx = k as f32 * 6.0;
                    d.band(vec![(dx - 30.0, y, 1.6), (dx + 22.0, y, 1.8)], silver.skugga);
                    let klocka = vec![(dx + 22.0, y - 1.0), (dx + 30.0, y - 4.5), (dx + 30.0, y + 4.5), (dx + 22.0, y + 1.0)]; block(d, r, &klocka, &silver, 0.6); }
            }
        }
        "oljehorn" => {
            // 0 horn med propp (1 Sam 16:13), 1 med bärsnöre
            let v = valorer(f(0));
            let horn = kurva((-12.0, -2.0), (2.0, -3.0), (12.0, -14.0), 1.6, 5.0, 10);
            d.yta(band_yta(&horn), v.mitt); tusch(d, r, &band_yta(&horn), 0.6, lab(TUSCH));
            d.yta(ellips((12.0, -15.0), 2.6, 1.6, 8), lab("#6a4a2a"));
            if var % 2 == 1 { d.band(vec![(-8.0, -3.0, 0.5), (0.0, -14.0, 0.5), (8.0, -10.0, 0.5)], lab("#5a4a3a")); }
        }
        "spjut" => {
            // 0 långt spjut lutat (skaft av ask, bladformad spets av järn, sko i änden), 1 kastspjut, 2 nedstucket i marken
            let skaft = lab(f(0)); let jarn = valorer("#7a7470");
            let (l, lut) = match var % 3 { 1 => (170.0f32, 0.35f32), 2 => (240.0, 0.0), _ => (260.0, 0.28) };
            let (x1, y1) = (l * lut, -l * (1.0 - lut * lut).sqrt());
            d.band(vec![(0.0, 0.0, 2.4), (x1, y1, 2.0)], skaft);
            let (ux, uy) = (x1 / l, y1 / l); let (nx, ny) = (-uy, ux);
            let spets = vec![(x1, y1), (x1 + ux * 10.0 + nx * 4.0, y1 + uy * 10.0 + ny * 4.0), (x1 + ux * 28.0, y1 + uy * 28.0), (x1 + ux * 10.0 - nx * 4.0, y1 + uy * 10.0 - ny * 4.0)];
            block(d, r, &spets, &jarn, 0.6);
            if var % 3 != 2 { d.band(vec![(0.0, 0.0, 2.6), (ux * 8.0, uy * 8.0, 2.4)], jarn.skugga); }
        }
        "stav" => {
            // 0 herdestav med krok, 1 rak stav med knopp, 2 mandelstav med knoppar och blad (4 Mos 17:8)
            let tra = lab(f(0));
            d.band(vec![(0.0, 0.0, 2.6), (2.0, -90.0, 2.4), (1.0, -165.0, 2.2)], tra);
            match var % 3 {
                0 => d.band(vec![(1.0, -165.0, 2.2), (5.0, -180.0, 2.2), (14.0, -178.0, 2.0), (15.0, -168.0, 1.8)], tra),
                1 => d.yta(ellips((1.0, -168.0), 4.0, 4.0, 10), tra),
                _ => { for (y, s) in [(-150.0f32, 1.0f32), (-125.0, -1.0), (-100.0, 1.0)] { d.yta(ellips((2.0 + s * 5.0, y), 4.0, 2.0, 8), lab("#6a8a44")); d.yta(ellips((2.0 - s * 3.0, y - 6.0), 2.2, 2.2, 8), lab("#f0e0e8")); } }
            }
        }
        "lyra" => {
            // kinnor: ljudlåda, två armar av olika längd som svänger utåt, snett tvärok, nio strängar; 0 brun, 1 ljus med inläggningar
            let tra = valorer(if var % 2 == 1 { "#c8a070" } else { f(0) });
            let lada = vec![(-16.0, -14.0), (18.0, -14.0), (16.0, 0.0), (-14.0, 0.0)]; block(d, r, &lada, &tra, 1.0);
            let vanster = kurva((-13.0, -14.0), (-22.0, -40.0), (-15.0, -62.0), 3.0, 2.4, 8); let hoger = kurva((15.0, -14.0), (22.0, -32.0), (16.0, -50.0), 3.0, 2.4, 8);
            for a in [&vanster, &hoger] { d.yta(band_yta(a), tra.mitt); tusch(d, r, &band_yta(a), 0.6, lab(TUSCH)); }
            d.band(vec![(-17.0, -63.0, 2.6), (19.0, -49.0, 2.6)], tra.skugga);
            if d.reg.detalj == 0 { for i in 0..9 { let t = (i as f32 + 0.5) / 9.0; let (xa, ya) = (-14.0 + 30.0 * t, -61.0 + 13.0 * t); d.band(vec![(xa, ya, 0.35), (-11.0 + 24.0 * t, -3.0, 0.35)], lab("#e8dcc0")); } }
            if var % 2 == 1 && d.reg.detalj == 0 { for x in [-8.0f32, 0.0, 8.0] { d.yta(ellips((x, -7.0), 1.6, 1.6, 6), lab("#e8e0d0")); } }
        }
        "cymbal" => {
            // två bronscymbaler med knopp och band; 0 liggande par, 1 en stående, en liggande
            let brons = valorer(f(0));
            let lig = |d: &mut Duk, r: &mut Rng, x: f32| { let e = ellips((x, -2.5), 11.0, 3.0, 18); block(d, r, &e, &brons, 0.7); d.yta(ellips((x, -4.5), 3.0, 1.6, 8), brons.ljus); };
            lig(d, r, -10.0);
            if var % 2 == 0 { lig(d, r, 13.0); } else { let e = ellips((14.0, -11.0), 4.0, 11.0, 18); block(d, r, &e, &brons, 0.7); d.yta(ellips((15.0, -11.0), 1.4, 3.0, 8), brons.ljus); d.band(vec![(-10.0, -5.0, 0.6), (14.0, -11.0, 0.6)], lab("#6a4a2a")); }
        }
        "ok" => {
            // ok för två oxar: bom av trä med två halsbågar; 0 på marken, 1 med dragstång (dissel)
            let tra = valorer(f(0));
            let bom = rekt(-75.0, -42.0, 75.0, -32.0); block(d, r, &bom, &tra, 1.2);
            for x in [-40.0f32, 40.0] { d.band(vec![(x - 14.0, -32.0, 2.4), (x - 14.0, -14.0, 2.2), (x, -6.0, 2.2), (x + 14.0, -14.0, 2.2), (x + 14.0, -32.0, 2.4)], tra.skugga); }
            if var % 2 == 1 { d.band(vec![(0.0, -37.0, 4.0), (0.0, -2.0, 4.0), (-110.0, 0.0, 3.5)], tra.skugga); }
        }
        "sigill" => {
            // 0 stämpelsigill (skarabéformat) på snöre, 1 sigillring, 2 cylindersigill med avtryck i lera
            let sten = valorer(f(0));
            match var % 3 {
                0 => { d.band(vec![(-6.0, -1.0, 0.4), (0.0, -6.0, 0.4), (6.0, -1.0, 0.4)], lab("#6a5a3a")); let e = ellips((0.0, -2.0), 3.2, 2.0, 10); block(d, r, &e, &sten, 0.5); }
                1 => { d.ytor(ring((0.0, -2.5), 2.6, 2.4, 0.8, 12), valorer("#c8a040").mitt); let e = ellips((0.0, -5.0), 1.6, 1.0, 8); block(d, r, &e, &sten, 0.4); }
                _ => { let c = rekt(-2.0, -5.0, 2.0, 0.0); block(d, r, &c, &sten, 0.4); let t = ellips((7.0, -1.0), 5.0, 1.4, 12); block(d, r, &t, &valorer("#b8946a"), 0.4); }
            }
        }
        "ugn" => {
            // tabun/tannur: stympad kon av lera, ~1 m; 0 med öppning och rök, 1 med lock och bröd bredvid, 2 med eldhål nertill och glöd
            let lera = valorer(f(0));
            let (h, b0, b1) = (r.m(80.0, 100.0), r.m(48.0, 56.0), r.m(24.0, 30.0));
            let kon = vec![(-b0, 0.0), (-b1, -h), (b1, -h), (b0, 0.0)]; block(d, r, &kon, &lera, 1.8);
            if d.reg.detalj == 0 { for k in 1..4 { let t = k as f32 / 4.0; let w = b0 + (b1 - b0) * t; d.band(vec![(-w + 2.0, -h * t, 0.7), (w - 2.0, -h * t + 1.0, 0.7)], lera.skugga); } }
            let topp = ellips((0.0, -h), b1, 5.0, 16);
            if var % 3 == 1 { block(d, r, &ellips((0.0, -h - 2.0), b1 + 3.0, 5.0, 16), &valorer("#8a7a6a"), 0.8); for x in [b0 + 18.0, b0 + 36.0] { let br = ellips((x, -2.0), 9.0, 2.2, 12); block(d, r, &br, &valorer("#c8904a"), 0.5); } }
            else { d.yta(topp, lab(MORKT)); }
            if var % 3 == 0 && d.reg.detalj == 0 { d.band(vec![(0.0, -h - 4.0, 3.0), (6.0, -h - 30.0, 5.0), (-4.0, -h - 60.0, 3.0)], lab("#d8d4cc")); }
            if var % 3 == 2 { let hal = valv(0.0, 12.0, 6.0); d.yta(hal.clone(), lab(MORKT)); d.yta(ellips((0.0, -4.0), 7.0, 2.5, 10), lab("#e0602a")); }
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
