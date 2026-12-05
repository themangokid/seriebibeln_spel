//! Pensel: målar miljöns motiv ur recept, som en människa målar – stort först, smått sist.
//! 1 blockning: silhuetten och 2–3 valörer som opaka ytor (mörkt först, ljusare ovanpå, förskjutet mot ljuset)
//! 2 accenter: löv/drag bara i silhuetten och där ljus möter skugga, inom en budget per motiv
//! 3 tusch: få långa drag, tyngre på skuggsidan
//! Ljusmodell, färgrymd (OKLab) och slump är tagna från KLAD (crates/core rng.rs, color.rs; cli shapes.rs foliage).
//! Inga beroenden: körs i wasm vid start (recepten i design/recept.rs), och i proven vid bygget.
//! Ut: klad_drag::Motiv (palett + delar) som blir SVG-symboler med klad_drag::motiv_svg.
#[path = "klad_drag.rs"] pub mod drag;
use drag::{Del, Motiv};

// ---------------- slump (KLAD core/rng.rs) ----------------
pub struct Rng(u64);
impl Rng {
    pub fn ny(fro: u64) -> Self { Rng(fro ^ 0x6A09_E667_F3BC_C908) }
    fn u64(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31) }
    pub fn f(&mut self) -> f32 { (self.u64() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn s(&mut self) -> f32 { self.f() * 2.0 - 1.0 }
    pub fn m(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}

// ---------------- färg (KLAD core/color.rs, OKLab) ----------------
pub type Lab = [f32; 3];
fn lin(v: f32) -> f32 { if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
fn enc(v: f32) -> f32 { let v = v.clamp(0.0, 1.0); if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } }
pub fn lab(hex: &str) -> Lab {
    let h = hex.trim_start_matches('#'); let k = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f32 / 255.0;
    let (r, g, b) = (lin(k(0)), lin(k(2)), lin(k(4)));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s, 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s, 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s]
}
pub fn rgb(c: Lab) -> [u8; 4] {
    let [l, a, b] = c; let k = |v: f32| v * v * v;
    let (l_, m_, s_) = (k(l + 0.396_337_78 * a + 0.215_803_76 * b), k(l - 0.105_561_346 * a - 0.063_854_17 * b), k(l - 0.089_484_18 * a - 1.291_485_5 * b));
    let q = |v: f32| (enc(v) * 255.0).round() as u8;
    [q(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_), q(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_), q(-0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_), 255]
}
pub fn mix(a: Lab, b: Lab, t: f32) -> Lab { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t] }
/// valörerna ur en mittfärg, som KLAD:s foliage: skugga mörkare och kallare, ljus ljusare och varmare
pub struct Valorer { pub skugga: Lab, pub mitt: Lab, pub ljus: Lab, pub glod: Lab }
pub fn valorer(hex: &str) -> Valorer { let m = lab(hex); let d = |s: [f32; 3]| [m[0] + s[0], m[1] + s[1], m[2] + s[2]]; Valorer { skugga: d([-0.13, -0.006, -0.03]), mitt: m, ljus: d([0.15, -0.012, 0.05]), glod: d([0.1, -0.03, 0.09]) } }

// ---------------- duken: palett + delar ----------------
pub type P = (f32, f32);
/// penselns reglage: skalor kring receptets värden (1 = som receptet). Styrs från kommandoraden (verk mala)
/// så att man provar utan att kompilera.
#[derive(Clone, Copy, Debug)]
pub struct Reglage { pub lov: f32, pub budget: f32, pub gras: f32, pub ojamn: f32 }
impl Default for Reglage { fn default() -> Self { Reglage { lov: 1.0, budget: 1.0, gras: 1.0, ojamn: 1.0 } } }
pub struct Duk { pub palett: Vec<[u8; 4]>, pub delar: Vec<Del>, pub ljus: P, pub reg: Reglage }
impl Duk {
    pub fn ny(ljus: P) -> Self { let l = (ljus.0 * ljus.0 + ljus.1 * ljus.1).sqrt().max(1e-4); Duk { reg: Reglage::default(), palett: vec![], delar: vec![], ljus: (ljus.0 / l, ljus.1 / l) } }
    /// färger avrundas till ett fåtal steg så paletten (och antalet element) hålls litet
    pub fn farg(&mut self, c: Lab) -> u8 {
        let q = [(c[0] * 40.0).round() / 40.0, (c[1] * 80.0).round() / 80.0, (c[2] * 80.0).round() / 80.0];
        let r = rgb(q);
        match self.palett.iter().position(|p| *p == r) { Some(i) => i as u8, None => { self.palett.push(r); (self.palett.len() - 1) as u8 } }
    }
    pub fn yta(&mut self, p: Vec<P>, c: Lab) { let f = self.farg(c); self.delar.push(Del::Yta { farg: f, ringar: vec![p] }); }
    pub fn band(&mut self, p: Vec<(f32, f32, f32)>, c: Lab) { let f = self.farg(c); self.delar.push(Del::Band { farg: f, pkt: p }); }
    pub fn blad(&mut self, a: P, b: P, w: f32, c: Lab) { let f = self.farg(c); self.delar.push(Del::Blad { farg: f, a, b, w }); }
    pub fn motiv(self, namn: String) -> Motiv { Motiv { namn, palett: self.palett, delar: self.delar } }
    /// samma färg i följd blir ett element: sortera delarna från `fran` efter färg (där ordningen är fri)
    pub fn samla(&mut self, fran: usize) { self.delar[fran..].sort_by_key(|d| d.farg()); }
}

// ---------------- former ----------------
/// klumpig sluten form (polärt brus); n punkter
pub fn klump(r: &mut Rng, c: P, rx: f32, ry: f32, n: usize, ojamn: f32) -> Vec<P> {
    let ojamn = ojamn * OJAMN.with(|o| o.get());
    let fas = [r.m(0.0, 6.283), r.m(0.0, 6.283), r.m(0.0, 6.283)];
    (0..n).map(|i| { let a = i as f32 / n as f32 * 6.283; let k = 1.0 + ojamn * ((a * 2.0 + fas[0]).sin() * 0.5 + (a * 3.0 + fas[1]).sin() * 0.3 + (a * 5.0 + fas[2]).sin() * 0.2); (c.0 + a.cos() * rx * k, c.1 + a.sin() * ry * k) }).collect()
}
pub fn mitt(p: &[P]) -> P { let n = p.len() as f32; (p.iter().map(|q| q.0).sum::<f32>() / n, p.iter().map(|q| q.1).sum::<f32>() / n) }
/// krymp mot mitten och flytta (en valörmassa ovanpå: mot ljuset)
pub fn krymp(p: &[P], k: f32, flytt: P) -> Vec<P> { let c = mitt(p); p.iter().map(|q| (c.0 + (q.0 - c.0) * k + flytt.0, c.1 + (q.1 - c.1) * k + flytt.1)).collect() }
pub fn inne(p: &[P], q: P) -> bool { let mut i = false; let mut j = p.len() - 1; for k in 0..p.len() { let (a, b) = (p[k], p[j]); if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 { i = !i; } j = k; } i }
/// avsmalnande band längs en kvadratisk kurva: (x, y, halv bredd), bredden från w0 till w1
pub fn kurva(a: P, k: P, b: P, w0: f32, w1: f32, n: usize) -> Vec<(f32, f32, f32)> {
    (0..=n).map(|i| { let t = i as f32 / n as f32; let u = 1.0 - t; (u * u * a.0 + 2.0 * u * t * k.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * k.1 + t * t * b.1, w0 + (w1 - w0) * t) }).collect()
}
/// band → sluten yta (för stammar som fylls)
pub fn band_yta(b: &[(f32, f32, f32)]) -> Vec<P> { drag::band_kant(b) }

// ---------------- ljuset (KLAD foliage: bulle + lambert) ----------------
/// ton 0..1 för en punkt på en rund massa (cx, cy, rx, ry) med ljuset från `l`
pub fn ton(l: P, p: P, massa: (f32, f32, f32, f32)) -> f32 {
    let (u, v) = ((p.0 - massa.0) / massa.2, (p.1 - massa.1) / massa.3);
    let platt = (u * u + v * v).min(1.0);
    let n = [u * 0.9, v * 0.9, (1.0 - platt).max(0.0).sqrt() + 0.15]; let d = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    let sol = [l.0 * 0.8, l.1 * 0.8, 0.6];
    let lam = (n[0] * sol[0] + n[1] * sol[1] + n[2] * sol[2]) / d;
    (0.42 + 0.7 * lam - (n[1] / d).max(0.0) * 0.4).clamp(0.0, 1.0)
}
fn ton_farg(v: &Valorer, t: f32) -> Lab { if t < 0.5 { mix(v.skugga, v.mitt, t * 2.0) } else { mix(v.mitt, v.ljus, t * 2.0 - 1.0) } }

// ---------------- penseltag ----------------
/// lövverk: blockning (skugga hela formen, mitt och ljus ovanpå mot ljuset) + kantlöv i silhuetten + accentlöv i ljusgränsen
pub fn lovverk(d: &mut Duk, r: &mut Rng, klumpar: &[Vec<P>], v: &Valorer, blad: f32, budget: usize) {
    let (blad, budget) = (blad * d.reg.lov, (budget as f32 * d.reg.budget).round() as usize);
    let (x0, x1) = klumpar.iter().flatten().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (y0, y1) = klumpar.iter().flatten().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    let massa = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let l = d.ljus;
    // 1 blockning, opakt: mörk silhuett, mitten och ljuset som mindre former förskjutna mot ljuset
    for k in klumpar { d.yta(k.clone(), v.skugga); }
    for k in klumpar { let rr = (massa.2 + massa.3) * 0.06; d.yta(krymp(k, 0.82, (l.0 * rr, l.1 * rr)), mix(v.skugga, v.mitt, 0.85)); }
    for k in klumpar { let c = mitt(k); if ton(l, c, massa) > 0.45 { let rr = (massa.2 + massa.3) * 0.16; d.yta(krymp(k, 0.5, (l.0 * rr, l.1 * rr)), mix(v.mitt, v.ljus, 0.7)); } }
    // 2 kantlöv: längs silhuetten (punkter på en klumps kant som inte ligger inne i en annan), mest mot ljuset och himlen
    let start = d.delar.len();
    let mut kant: Vec<(P, P)> = vec![];
    for (i, k) in klumpar.iter().enumerate() {
        let c = mitt(k);
        for (j, p) in k.iter().enumerate() {
            if klumpar.iter().enumerate().any(|(o, q)| o != i && inne(q, *p)) { continue; }
            let q = k[(j + 1) % k.len()]; let _ = q;
            let (dx, dy) = (p.0 - c.0, p.1 - c.1); let n = (dx * dx + dy * dy).sqrt().max(1e-3);
            kant.push((*p, (dx / n, dy / n)));
        }
    }
    let kantbudget = budget * 2 / 3;
    let steg = (kant.len() as f32 / kantbudget.max(1) as f32).max(1.0);
    let mut i = 0.0;
    while (i as usize) < kant.len() {
        let (p, n) = kant[i as usize];
        i += steg * r.m(0.6, 1.4);
        let t = ton(l, p, massa); let upp = (-n.1).max(0.0);
        if r.f() > (0.45 + 0.5 * t + 0.25 * upp).min(1.0) { continue; }
        let glod = t < 0.35 && upp < 0.5 && r.f() > 0.85;
        let c = if glod { v.glod } else { ton_farg(v, (t + r.s() * 0.08).clamp(0.0, 1.0)) };
        lov(d, r, p, n, blad, c);
    }
    // 3 accenter: några löv där ljus möter skugga (gränsen mellan ljusmassan och mitten)
    for _ in 0..budget / 3 {
        let k = &klumpar[(r.f() * klumpar.len() as f32) as usize % klumpar.len()];
        let c = mitt(k); let rr = (massa.2 + massa.3) * 0.16;
        let ljusk = krymp(k, 0.5, (l.0 * rr, l.1 * rr));
        let p = ljusk[(r.f() * ljusk.len() as f32) as usize % ljusk.len()];
        if ton(l, c, massa) <= 0.45 { continue; }
        let n = { let (dx, dy) = (p.0 - c.0, p.1 - c.1); let m = (dx * dx + dy * dy).sqrt().max(1e-3); (dx / m, dy / m) };
        let t = ton(l, p, massa);
        lov(d, r, p, n, blad * 0.9, ton_farg(v, (t + 0.15).min(1.0)));
    }
    d.samla(start);
}
/// ett löv: från strax innanför `p` utåt längs `n` (vridet lite), som KLAD:s leaf
fn lov(d: &mut Duk, r: &mut Rng, p: P, n: P, storlek: f32, c: Lab) {
    let vrid = r.s() * 0.9; let (s, co) = (vrid.sin(), vrid.cos());
    let dd = (n.0 * co - n.1 * s, n.0 * s + n.1 * co);
    let s2 = storlek * r.m(0.75, 1.15); let nå = s2 * (0.3 + 0.2 * (r.s() + 1.0));
    d.blad((p.0 - dd.0 * s2 * 0.3, p.1 - dd.1 * s2 * 0.3), (p.0 + dd.0 * nå, p.1 + dd.1 * nå), s2 * 0.3, c);
}
/// tusch längs en sluten form: avbrutna drag, tyngst på skuggsidan, inga drag på den mest belysta sidan
pub fn tusch(d: &mut Duk, r: &mut Rng, p: &[P], vikt: f32, c: Lab) {
    let m = mitt(p); let l = d.ljus;
    let n = p.len();
    let mut drag: Vec<(f32, f32, f32)> = vec![];
    for i in 0..=n {
        let q = p[i % n];
        let (dx, dy) = (q.0 - m.0, q.1 - m.1); let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        let skugga = (-(dx * l.0 + dy * l.1) / len + 1.0) / 2.0; // 0 mot ljuset, 1 bort
        let w = vikt * (0.25 + 0.9 * skugga);
        if skugga < 0.22 || (r.f() < 0.06 && drag.len() > 3) {
            if drag.len() >= 3 { let k = drag.len(); drag[0].2 = 0.05; drag[k - 1].2 = 0.05; d.band(std::mem::take(&mut drag), c); } else { drag.clear(); }
            continue;
        }
        drag.push((q.0, q.1, w * 0.5));
    }
    if drag.len() >= 3 { let k = drag.len(); drag[0].2 = 0.05; drag[k - 1].2 = 0.05; d.band(drag, c); }
}
/// grässtrån vid foten: från roten (bred) till spetsen, lutar och böjer sig; mörk rot, ljus spets i två toner
pub fn gras(d: &mut Duk, r: &mut Rng, bredd: f32, hojd: f32, antal: usize, v: &Valorer, vind: f32) {
    let antal = (antal as f32 * d.reg.gras).round() as usize;
    let start = d.delar.len();
    for _ in 0..antal {
        let x = r.s() * bredd; let h = hojd * r.m(0.5, 1.2); let lut = (vind + r.s() * 14.0).to_radians();
        let topp = (x + lut.sin() * h, -lut.cos() * h); let knä = (x + lut.sin() * h * 0.3, -h * 0.55);
        let w = (h * r.m(0.08, 0.12)).max(1.2);
        let c = if r.f() < 0.5 { mix(v.skugga, v.mitt, 0.6) } else { mix(v.mitt, v.ljus, r.f()) };
        d.band(kurva((x, 1.0), knä, topp, w, 0.05, 3), c);
    }
    d.samla(start);
}

// ---------------- motiven ----------------
/// ett motiv ur sitt recept; `fro` gör varianterna
std::thread_local! { static OJAMN: std::cell::Cell<f32> = const { std::cell::Cell::new(1.0) }; }
pub fn mala(sort: &str, farger: &[&str], fro: u64, ljus: P) -> Motiv { mala_med(sort, farger, fro, ljus, Reglage::default()) }
/// som `mala`, med reglagen (verk mala sort lov=1.3 budget=0.6 …)
pub fn mala_med(sort: &str, farger: &[&str], fro: u64, ljus: P, reg: Reglage) -> Motiv {
    OJAMN.with(|o| o.set(reg.ojamn));
    let mut r = Rng::ny(fro);
    let mut d = Duk::ny(ljus); d.reg = reg;
    let f = |i: usize| farger[i % farger.len()];
    let tuschfarg = lab("#2a211c");
    let marken = valorer("#6a7a3e");
    match sort {
        "busk" => {
            let v = valorer(f(0));
            let (rr, h) = (r.m(55.0, 90.0), r.m(70.0, 105.0)); let n = r.m(3.0, 5.99) as usize;
            let kl: Vec<Vec<P>> = (0..n).map(|i| { let t = i as f32 / (n - 1) as f32 - 0.5; let ry = h * r.m(0.38, 0.52) * (1.0 - t.abs() * 0.5); let rx = rr * r.m(0.38, 0.52); klump(&mut r, (t * rr * 1.1, -ry * 0.95), rx, ry, 18, 0.12) }).collect();
            lovverk(&mut d, &mut r, &kl, &v, 16.0, 60);
            gras(&mut d, &mut r, rr * 1.1, 14.0, 10, &marken, 6.0);
        }
        "trad" | "oliv" => {
            let oliv = sort == "oliv";
            let (v, stam) = (valorer(f(0)), valorer(f(1)));
            let h = if oliv { r.m(260.0, 360.0) } else { r.m(400.0, 540.0) };
            let bx = r.s() * if oliv { 40.0 } else { 12.0 };
            // stam och grenar: ett drag var (mörk sida ovanpå ljus)
            let n = r.m(3.0, 5.0) as usize;
            let toppar: Vec<P> = (0..n).map(|i| (bx + r.s() * h * 0.22 + (i as f32 - (n - 1) as f32 / 2.0) * h * 0.1, -h * r.m(0.62, 0.86))).collect();
            let stamb = kurva((0.0, 0.0), (bx * 0.3 - if oliv { 18.0 } else { 0.0 }, -h * 0.3), (bx, -h * 0.58), if oliv { 17.0 } else { 13.0 }, 6.0, 6);
            d.yta(band_yta(&stamb), stam.skugga);
            let ljussida: Vec<(f32, f32, f32)> = stamb.iter().map(|p| (p.0 + d.ljus.0 * p.2 * 0.45, p.1, p.2 * 0.45)).collect();
            d.band(ljussida, mix(stam.mitt, stam.ljus, 0.4));
            for t in &toppar { d.band(kurva((bx, -h * 0.56), ((bx + t.0) / 2.0, t.1 * 0.82), *t, 5.0, 1.5, 4), stam.skugga); }
            let kl: Vec<Vec<P>> = toppar.iter().map(|t| { let (rx, ry) = (h * r.m(0.17, 0.24), h * r.m(0.11, 0.16)); klump(&mut r, *t, rx, ry, 20, 0.14) }).collect();
            lovverk(&mut d, &mut r, &kl, &v, if oliv { 13.0 } else { 20.0 }, if oliv { 100 } else { 100 });
            gras(&mut d, &mut r, 30.0, 14.0, 8, &marken, 6.0);
        }
        "palm" => {
            let (v, stam) = (valorer(f(0)), valorer(f(1)));
            let h = r.m(420.0, 540.0); let bx = r.s() * 60.0; let topp = (bx, -h);
            let sb = kurva((0.0, 0.0), (bx * 0.2, -h * 0.5), topp, 10.0, 7.0, 6);
            d.yta(band_yta(&sb), stam.skugga);
            d.band(sb.iter().map(|p| (p.0 + d.ljus.0 * p.2 * 0.45, p.1, p.2 * 0.45)).collect(), stam.mitt);
            // ringarna: korta tvärdrag längs stammen
            for i in 1..12 { let t = i as f32 / 12.0; let p = sb[((t * 6.0) as usize).min(6)]; let y = -h * t; d.band(vec![(p.0 - 9.0, y, 0.2), (p.0, y + 2.0, 1.4), (p.0 + 9.0, y, 0.2)], stam.skugga); }
            // bladen: en mittnerv per blad och småblad längs den, mörka först (bakre), ljusa sist
            let n = 9;
            let mut fronder: Vec<(f32, Vec<(f32, f32, f32)>)> = (0..n).map(|i| {
                let a = -3.0 + (i as f32 + 0.5) / n as f32 * 3.0 + r.s() * 0.12; let l = r.m(180.0, 240.0);
                let slut = (topp.0 + a.cos() * l, topp.1 + a.sin() * l * 0.45 + l * 0.4); let kn = (topp.0 + a.cos() * l * 0.55, topp.1 + a.sin() * l * 0.55 - 25.0);
                (-a.sin(), kurva(topp, kn, slut, 3.0, 0.5, 8))
            }).collect();
            fronder.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (fi, (_, fr)) in fronder.iter().enumerate() {
                let t = fi as f32 / n as f32; let c = ton_farg(&v, 0.2 + t * 0.7);
                let start = d.delar.len();
                d.band(fr.clone(), c);
                for (j, p) in fr.iter().enumerate().skip(1).step_by(2) {
                    let q = fr[j - 1]; let (dx, dy) = (p.0 - q.0, p.1 - q.1); let m = (dx * dx + dy * dy).sqrt().max(1e-3);
                    let lang = 44.0 * (1.0 - j as f32 / fr.len() as f32 * 0.6);
                    for sida in [-1.0f32, 1.0] { let nn = (-dy / m * sida + dx / m * 0.5, dx / m * sida + dy / m * 0.5 + 0.5); d.blad((p.0, p.1), (p.0 + nn.0 * lang, p.1 + nn.1 * lang), 4.5, c); }
                }
                d.samla(start);
            }
            gras(&mut d, &mut r, 26.0, 14.0, 8, &marken, 6.0);
        }
        "vass" => {
            let (v, torr) = (valorer(f(0)), valorer(f(1)));
            let b = r.m(45.0, 75.0);
            let (h1, v1, h2, v2) = (r.m(35.0, 50.0), r.s() * 6.0, r.m(75.0, 110.0), r.s() * 10.0);
            gras(&mut d, &mut r, b * 0.8, h1, 10, &torr, v1);
            gras(&mut d, &mut r, b, h2, 18, &v, v2);
            for _ in 0..4 { let x = r.s() * b * 0.7; let y = -r.m(80.0, 115.0); d.blad((x, y + 6.0), (x + r.s() * 3.0, y - 12.0), 2.6, mix(torr.skugga, torr.mitt, 0.3)); }
        }
        "tuva" => { let v = valorer(f(0)); let (b, h, vind) = (r.m(24.0, 46.0), r.m(14.0, 22.0), r.s() * 8.0); gras(&mut d, &mut r, b, h, (b * 0.35) as usize, &v, vind); }
        "sten" => {
            let v = valorer(f(0));
            let (rr, h) = (r.m(30.0, 75.0), r.m(25.0, 55.0));
            let mut p = klump(&mut r, (0.0, -h * 0.5), rr, h * 0.55, 18, 0.1); for q in p.iter_mut() { q.1 = q.1.min(2.0); }
            d.yta(p.clone(), v.skugga);
            let l = d.ljus;
            d.yta(krymp(&p, 0.86, (l.0 * rr * 0.07, l.1 * h * 0.07)), v.mitt);
            d.yta(krymp(&p, 0.5, (l.0 * rr * 0.25, l.1 * h * 0.3)), mix(v.mitt, v.ljus, 0.6));
            for _ in 0..2 { let x = r.s() * rr * 0.4; let y = -h * r.m(0.3, 0.6); d.band(vec![(x, y, 0.2), (x + r.s() * 10.0, y + 6.0, 1.0), (x + r.s() * 14.0, y + 12.0, 0.2)], v.skugga); }
            tusch(&mut d, &mut r, &p, 3.0, tuschfarg);
            gras(&mut d, &mut r, rr * 1.05, 11.0, 5, &marken, 6.0);
        }
        "hus" => {
            let v = valorer(f(0));
            let (b, h) = (r.m(380.0, 600.0), r.m(260.0, 360.0));
            let vagg = vec![(-b / 2.0, 0.0), (-b / 2.0 + 4.0, -h), (b / 2.0 - 4.0, -h), (b / 2.0, 0.0)];
            d.yta(vagg.clone(), v.mitt);
            // skuggsidan (bort från ljuset) och skuggan under bröstvärnet: opaka, mörkare
            let sx = if d.ljus.0 < 0.0 { b * 0.22 } else { -b * 0.22 };
            let (s0, s1) = if d.ljus.0 < 0.0 { (sx, b / 2.0 - 4.0) } else { (-b / 2.0 + 4.0, sx) };
            d.yta(vec![(s0, 0.0), (s0, -h), (s1, -h), (s1 + if d.ljus.0 < 0.0 { 4.0 } else { 0.0 }, 0.0)], mix(v.skugga, v.mitt, 0.55));
            d.yta(vec![(-b / 2.0 + 4.0, -h), (b / 2.0 - 4.0, -h), (b / 2.0 - 4.0, -h + 14.0), (-b / 2.0 + 4.0, -h + 9.0)], mix(v.skugga, v.mitt, 0.35));
            let varn = vec![(-b / 2.0 - 6.0, -h), (-b / 2.0 - 6.0, -h - 22.0), (b / 2.0 + 6.0, -h - 22.0), (b / 2.0 + 6.0, -h)];
            d.yta(varn.clone(), mix(v.mitt, v.ljus, 0.22));
            // putsens accenter: några korta drag i ljusare och mörkare ton, mest nära skuggkanten och nere vid marken
            let start = d.delar.len();
            for _ in 0..9 { let x = if r.f() < 0.5 { sx + r.s() * 40.0 } else { r.s() * b * 0.45 }; let y = -h * r.m(0.05, 0.9); let l = r.m(18.0, 40.0); let c = if r.f() < 0.5 { mix(v.mitt, v.ljus, 0.18) } else { mix(v.skugga, v.mitt, 0.8) }; let dy = r.s() * 1.5; d.band(vec![(x, y, 0.3), (x + l * 0.5, y + dy, r.m(1.2, 2.2)), (x + l, y + dy * 2.0, 0.3)], c); }
            d.samla(start);
            let dx = r.m(-0.3, 0.15) * b;
            let mut dorr = vec![(dx - 42.0, 0.0), (dx - 42.0, -130.0)];
            for i in 0..=8 { let a = 3.14159 * (1.0 - i as f32 / 8.0); dorr.push((dx + a.cos() * 42.0, -130.0 - a.sin() * 42.0)); }
            dorr.push((dx + 42.0, 0.0));
            let tra = valorer("#5a4030");
            d.yta(dorr.clone(), tra.skugga);
            for i in 0..3 { let x = dx - 21.0 + i as f32 * 21.0; d.band(vec![(x, -4.0, 0.8), (x, -150.0, 0.8)], mix(tra.skugga, tra.mitt, 0.5)); }
            if r.f() > 0.25 { let (fx, fy) = (dx + 90.0, -h * 0.7); d.yta(vec![(fx, fy), (fx + 44.0, fy), (fx + 44.0, fy + 40.0), (fx, fy + 40.0)], lab("#2e241a")); }
            let n = r.m(4.0, 7.0) as usize;
            for i in 0..n { let x = -b / 2.0 + 30.0 + i as f32 * (b - 60.0) / (n - 1) as f32; d.band(vec![(x - 4.0, -h + 12.0, 5.0), (x + 20.0, -h + 12.0, 5.0)], tra.mitt); d.band(vec![(x - 4.0, -h + 15.0, 2.0), (x + 20.0, -h + 15.0, 2.0)], tra.skugga); }
            tusch(&mut d, &mut r, &vagg, 3.0, tuschfarg);
            tusch(&mut d, &mut r, &varn, 2.4, tuschfarg);
            tusch(&mut d, &mut r, &dorr, 2.4, tuschfarg);
            gras(&mut d, &mut r, b * 0.55, 12.0, 14, &marken, 6.0);
        }
        _ => {}
    }
    d.motiv(String::new())
}

/// alla recept → symboler "p{namn}{i}" (anropas en gång vid start)
pub fn symboler(recept: &[(&str, usize, &[&str])], ljus: P) -> String {
    let mut ut = String::new();
    for (namn, antal, farger) in recept { for i in 0..*antal { let mut m = mala(namn, farger, fro(namn, i), ljus); m.namn = format!("p{namn}{i}"); ut.push_str(&format!(r#"<symbol id="{}" overflow="visible">{}</symbol>"#, m.namn, drag::motiv_svg(&m))); } }
    ut
}
/// fröet för ett motiv: namnet och varianten (samma varje gång)
pub fn fro(namn: &str, i: usize) -> u64 { namn.bytes().fold(1469598103934665603u64, |h, b| (h ^ b as u64).wrapping_mul(1099511628211)) ^ (i as u64 * 0x9E37_79B9) }
