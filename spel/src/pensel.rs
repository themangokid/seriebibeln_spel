//! Pensel: målar miljöns motiv ur recept, som en människa målar – stort först, smått sist.
//! 1 blockning: silhuetten och 2–3 valörer som opaka ytor (mörkt först, ljusare ovanpå, förskjutet mot ljuset)
//! 2 accenter: löv/drag bara i silhuetten och där ljus möter skugga, inom en budget per motiv
//! 3 tusch: få långa drag, tyngre på skuggsidan
//! Ljusmodell, färgrymd (OKLab) och slump är tagna från KLAD (crates/core rng.rs, color.rs; cli shapes.rs foliage).
//! Inga beroenden: körs i wasm vid start (recepten i design/recept.rs), och i proven vid bygget.
//! Ut: klad_drag::Motiv (palett + delar) som blir SVG-symboler med klad_drag::motiv_svg.
#[path = "klad_drag.rs"] pub mod drag;
#[path = "saker.rs"] pub mod saker;
use drag::{Del, Motiv};

// ---------------- slump (KLAD core/rng.rs) ----------------
pub struct Rng(u64);
impl Rng {
    pub fn ny(fro: u64) -> Self { Rng(fro ^ 0x6A09_E667_F3BC_C908) }
    fn u64(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let z = (self.0 ^ (self.0 >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31) }
    pub fn f(&mut self) -> f32 { (self.u64() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn s(&mut self) -> f32 { self.f() * 2.0 - 1.0 }
    pub fn m(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    /// en egen ström för det som bara ritas på vissa detaljnivåer: huvudströmmen tar alltid exakt ett steg, så formerna
    /// som ritas efteråt blir desamma på alla nivåer (förut bytte t.ex. ett hus form när man zoomade)
    pub fn gren(&mut self) -> Rng { let s = self.u64(); Rng(s ^ 0xD1B5_4A32_D192_ED03) }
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
/// vårt SVG-bibliotek (gen/svgbibliotek.rs): formerna som penseln målar i spelets stil
#[path = "../design/recept_svg.rs"] pub mod svgbib;
pub struct Valorer { pub skugga: Lab, pub mitt: Lab, pub ljus: Lab, pub glod: Lab }
pub fn valorer(hex: &str) -> Valorer { let m = lab(hex); let d = |s: [f32; 3]| [m[0] + s[0], m[1] + s[1], m[2] + s[2]]; Valorer { skugga: d([-0.13, -0.006, -0.03]), mitt: m, ljus: d([0.15, -0.012, 0.05]), glod: d([0.1, -0.03, 0.09]) } }

// ---------------- duken: palett + delar ----------------
pub type P = (f32, f32);
/// penselns reglage: skalor kring receptets värden (1 = som receptet). Styrs från kommandoraden (verk mala)
/// så att man provar utan att kompilera.
#[derive(Clone, Copy, Debug)]
/// `detalj`: 0 nära (allt), 1 mellan (färre accenter, lite gräs), 2 fjärran (bara blockningen: silhuett och valörer)
pub struct Reglage { pub lov: f32, pub budget: f32, pub gras: f32, pub ojamn: f32, pub detalj: u8 }
impl Default for Reglage { fn default() -> Self { Reglage { lov: 1.0, budget: 1.0, gras: 1.0, ojamn: 1.0, detalj: 0 } } }
pub struct Duk { pub palett: Vec<[u8; 4]>, pub delar: Vec<Del>, pub ljus: P, pub reg: Reglage }
impl Duk {
    pub fn ny(ljus: P) -> Self { let l = (ljus.0 * ljus.0 + ljus.1 * ljus.1).sqrt().max(1e-4); Duk { reg: Reglage::default(), palett: vec![], delar: vec![], ljus: (ljus.0 / l, ljus.1 / l) } }
    /// färger avrundas till ett fåtal steg så paletten (och antalet element) hålls litet
    pub fn farg(&mut self, c: Lab) -> u8 {
        let q = [(c[0] * 40.0).round() / 40.0, (c[1] * 80.0).round() / 80.0, (c[2] * 80.0).round() / 80.0];
        let r = rgb(q);
        match self.palett.iter().position(|p| *p == r) { Some(i) => i as u8, None => { self.palett.push(r); (self.palett.len() - 1) as u8 } }
    }
    /// en tonklass i stället för en färg: scenen sätter färgen (.tN), t.ex. molnens ljus efter himlen
    pub fn ton(&mut self, n: u8) -> u8 { let r = [n, 0, 0, 1]; match self.palett.iter().position(|p| *p == r) { Some(i) => i as u8, None => { self.palett.push(r); (self.palett.len() - 1) as u8 } } }
    pub fn yta_t(&mut self, p: Vec<P>, n: u8) { let f = self.ton(n); self.delar.push(Del::Yta { farg: f, ringar: vec![p] }); }
    /// en yta med flera varv (hål)
    pub fn ytor(&mut self, ringar: Vec<Vec<P>>, c: Lab) { let f = self.farg(c); self.delar.push(Del::Yta { farg: f, ringar }); }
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
    let mut gren = r.gren(); let r = &mut gren;
    let (blad, budget) = (blad * d.reg.lov * if d.reg.detalj == 1 { 1.3 } else { 1.0 }, (budget as f32 * d.reg.budget * if d.reg.detalj == 1 { 0.35 } else { 1.0 }).round() as usize);
    let (x0, x1) = klumpar.iter().flatten().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
    let (y0, y1) = klumpar.iter().flatten().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
    let massa = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let l = d.ljus;
    // 1 blockning, opakt: mörk silhuett, mitten och ljuset som mindre former förskjutna mot ljuset
    for k in klumpar { d.yta(k.clone(), v.skugga); }
    for k in klumpar { let rr = (massa.2 + massa.3) * 0.06; d.yta(krymp(k, 0.82, (l.0 * rr, l.1 * rr)), mix(v.skugga, v.mitt, 0.85)); }
    for k in klumpar { let c = mitt(k); if ton(l, c, massa) > 0.45 { let rr = (massa.2 + massa.3) * 0.16; d.yta(krymp(k, 0.5, (l.0 * rr, l.1 * rr)), mix(v.mitt, v.ljus, 0.7)); } }
    if d.reg.detalj >= 2 { return; }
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
    let mut gren = r.gren(); let r = &mut gren;
    if d.reg.detalj >= 2 { return; }
    let vikt = vikt * if d.reg.detalj == 1 { 1.4 } else { 1.0 };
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
    let mut gren = r.gren(); let r = &mut gren;
    let antal = (antal as f32 * d.reg.gras * [1.0, 0.4, 0.0][d.reg.detalj.min(2) as usize]).round() as usize;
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
                for (j, p) in fr.iter().enumerate().skip(1).step_by([3, 5, 99][d.reg.detalj.min(2) as usize]) {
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
            { let mut r = r.gren(); for _ in 0..[9, 0, 0][d.reg.detalj.min(2) as usize] { let x = if r.f() < 0.5 { sx + r.s() * 40.0 } else { r.s() * b * 0.45 }; let y = -h * r.m(0.05, 0.9); let l = r.m(18.0, 40.0); let c = if r.f() < 0.5 { mix(v.mitt, v.ljus, 0.18) } else { mix(v.skugga, v.mitt, 0.8) }; let dy = r.s() * 1.5; d.band(vec![(x, y, 0.3), (x + l * 0.5, y + dy, r.m(1.2, 2.2)), (x + l, y + dy * 2.0, 0.3)], c); } }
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
        "mur" => {
            let v = valorer(f(0));
            let (b, h) = (r.m(400.0, 700.0), r.m(110.0, 170.0));
            let n = 9; let mut kont = vec![(-b / 2.0, 0.0)];
            for i in 0..=n { kont.push((-b / 2.0 + b * i as f32 / n as f32, -h + r.s() * 7.0)); }
            kont.push((b / 2.0, 0.0));
            d.yta(kont.clone(), v.mitt);
            d.yta(rekt(-b / 2.0, -h * 0.22, b / 2.0, 0.0), mix(v.skugga, v.mitt, 0.55));
            for i in 0..(b / 70.0) as usize { let x = -b / 2.0 + i as f32 * 70.0; let t = rekt(x + 2.0, -h - 6.0 + r.s() * 3.0, x + 68.0, -h + 14.0); d.yta(t.clone(), mix(v.mitt, v.ljus, 0.25 + r.f() * 0.2)); d.yta(rekt(x + 2.0, -h + 9.0, x + 68.0, -h + 14.0), mix(v.skugga, v.mitt, 0.5)); }
            // fogar: några skift och stötfogar, bara på en del av muren (sparsamt)
            let start = d.delar.len();
            let rader = (h / 30.0) as usize;
            for j in 1..rader { let y = -h + 14.0 + j as f32 * (h - 14.0) / rader as f32; let x0 = -b / 2.0 + r.m(0.0, b * 0.3); let x1 = x0 + r.m(b * 0.25, b * 0.6); d.band(vec![(x0, y, 0.3), ((x0 + x1) / 2.0, y + r.s(), 1.4), (x1.min(b / 2.0), y, 0.3)], mix(v.skugga, v.mitt, 0.25));
                for _ in 0..3 { let x = r.m(x0, x1.min(b / 2.0)); let hh = (h - 14.0) / rader as f32; d.band(vec![(x, y, 1.2), (x + r.s() * 2.0, y - hh, 1.0)], mix(v.skugga, v.mitt, 0.25)); } }
            { let mut r = r.gren(); for _ in 0..[9, 4, 0][d.reg.detalj.min(2) as usize] { let x = r.m(-b * 0.48, b * 0.35); let y = -h * r.m(0.25, 0.8); let (sw, sh) = (r.m(34.0, 64.0), r.m(18.0, 26.0)); let ton = r.f(); let c = if ton < 0.5 { mix(v.skugga, v.mitt, 0.55 + ton * 0.5) } else { mix(v.mitt, v.ljus, (ton - 0.5) * 0.5) }; let mut s = klump(&mut r, (x + sw / 2.0, y + sh / 2.0), sw / 2.0, sh / 2.0, 10, 0.05); for q in s.iter_mut() { q.0 = q.0.clamp(x, x + sw); q.1 = q.1.clamp(y, y + sh); } d.yta(s, c); } }
            d.samla(start);
            tusch(&mut d, &mut r, &kont, 2.6, tuschfarg);
            gras(&mut d, &mut r, b * 0.5, 12.0, 10, &marken, 6.0);
        }
        "pelare" => {
            let v = valorer(f(0));
            let (h, w) = (r.m(520.0, 600.0), r.m(60.0, 80.0));
            let skaft = rekt(-w / 2.0, -h + 44.0, w / 2.0, -34.0);
            d.yta(skaft.clone(), v.mitt);
            d.yta(rekt(w * 0.12, -h + 44.0, w / 2.0, -34.0), mix(v.skugga, v.mitt, 0.45));
            d.yta(rekt(-w * 0.38, -h + 44.0, -w * 0.12, -34.0), mix(v.mitt, v.ljus, 0.5));
            if d.reg.detalj == 0 { for i in [-0.25f32, 0.0, 0.25] { d.band(vec![(w * i, -h + 50.0, 1.2), (w * i, -40.0, 1.2)], mix(v.skugga, v.mitt, 0.6)); } }
            let kap = vec![(-w * 0.55, -h + 44.0), (-w * 0.8, -h + 22.0), (w * 0.8, -h + 22.0), (w * 0.55, -h + 44.0)];
            d.yta(kap.clone(), mix(v.mitt, v.ljus, 0.3));
            d.yta(rekt(-w / 2.0, -h + 44.0, w / 2.0, -h + 56.0), v.skugga);
            let abak = rekt(-w * 0.85, -h, w * 0.85, -h + 22.0);
            d.yta(abak.clone(), mix(v.mitt, v.ljus, 0.55));
            let bas = rekt(-w * 0.8, -34.0, w * 0.8, 0.0);
            d.yta(bas.clone(), v.mitt); d.yta(rekt(-w * 0.8, -12.0, w * 0.8, 0.0), mix(v.skugga, v.mitt, 0.5));
            for f in [&skaft, &kap, &abak, &bas] { tusch(&mut d, &mut r, f, 2.2, tuschfarg); }
        }
        "bord" | "bank" => {
            let v = valorer(f(0));
            let bank = sort == "bank";
            let (b, h, t) = if bank { (r.m(180.0, 230.0), r.m(42.0, 50.0), 9.0) } else { (r.m(220.0, 270.0), r.m(70.0, 82.0), 11.0) };
            // bakre ben (mörka), skivan, främre ben
            for x in [-b * 0.38, b * 0.38] { d.yta(rekt(x - 4.0, -h + t, x + 4.0, -3.0), v.skugga); }
            let skiva = rekt(-b / 2.0, -h, b / 2.0, -h + t);
            d.yta(skiva.clone(), v.mitt); d.yta(rekt(-b / 2.0, -h, b / 2.0, -h + t * 0.35), mix(v.mitt, v.ljus, 0.6));
            let mut ben = vec![];
            for x in [-b * 0.44, b * 0.44] { let bn = rekt(x - 5.0, -h + t, x + 5.0, 0.0); d.yta(bn.clone(), mix(v.skugga, v.mitt, 0.6)); d.yta(rekt(x - 5.0, -h + t, x - 1.0, 0.0), v.mitt); ben.push(bn); }
            { let mut r = r.gren(); if d.reg.detalj == 0 { for _ in 0..3 { let y = -h + r.m(3.0, t - 3.0); let x0 = r.m(-b * 0.45, 0.0); d.band(vec![(x0, y, 0.2), (x0 + b * 0.3, y, 0.7), (x0 + b * 0.5, y, 0.2)], mix(v.skugga, v.mitt, 0.5)); } } }
            tusch(&mut d, &mut r, &skiva, 2.0, tuschfarg);
            for bn in &ben { tusch(&mut d, &mut r, bn, 1.6, tuschfarg); }
        }
        // grottan (1 Kung 19:9) är graven utan den rullade stenen
        "grav" | "grotta" => { let sten = sort == "grav";
            let (v, stenv) = (valorer(f(0)), valorer(f(0)));
            let (b, h) = (r.m(420.0, 520.0), r.m(280.0, 340.0));
            let mut klippa = klump(&mut r, (0.0, -h * 0.5), b / 2.0, h * 0.55, 22, 0.1); for q in klippa.iter_mut() { q.1 = q.1.min(2.0); }
            d.yta(klippa.clone(), v.skugga);
            let l = d.ljus;
            d.yta(krymp(&klippa, 0.88, (l.0 * b * 0.04, l.1 * h * 0.05)), v.mitt);
            d.yta(krymp(&klippa, 0.55, (l.0 * b * 0.14, l.1 * h * 0.2)), mix(v.mitt, v.ljus, 0.3));
            // ingången: mörk båge, och den rullade stenen bredvid (Mark 16:3–4)
            let dx = r.m(-b * 0.2, -b * 0.05);
            let mut port = vec![(dx - 38.0, 0.0), (dx - 38.0, -80.0)];
            for i in 0..=6 { let a = 3.14159 * (1.0 - i as f32 / 6.0); port.push((dx + a.cos() * 38.0, -80.0 - a.sin() * 30.0)); }
            port.push((dx + 38.0, 0.0));
            d.yta(port.clone(), lab("#1e1712"));
            let sc = (dx + 120.0, -62.0);
            let skiva = klump(&mut r, sc, 64.0, 64.0, 18, 0.03);
            if sten { d.yta(skiva.clone(), stenv.skugga); d.yta(krymp(&skiva, 0.8, (l.0 * 8.0, l.1 * 8.0)), stenv.mitt); d.yta(krymp(&skiva, 0.35, (l.0 * 18.0, l.1 * 18.0)), mix(stenv.mitt, stenv.ljus, 0.5)); }
            { let mut r = r.gren(); if d.reg.detalj == 0 { for _ in 0..3 { let x = r.s() * b * 0.3; let y = -h * r.m(0.3, 0.7); d.band(vec![(x, y, 0.2), (x + r.s() * 14.0, y + 10.0, 1.2), (x + r.s() * 20.0, y + 22.0, 0.2)], v.skugga); } } }
            tusch(&mut d, &mut r, &klippa, 3.0, tuschfarg); tusch(&mut d, &mut r, &port, 2.2, tuschfarg); if sten { tusch(&mut d, &mut r, &skiva, 2.4, tuschfarg); }
            gras(&mut d, &mut r, b * 0.5, 12.0, 10, &marken, 6.0);
        }
        "eld" => {
            let (stenv, tra) = (valorer("#8a8070"), valorer(f(1)));
            let b = r.m(70.0, 90.0);
            // stenringen bak, vedträn, lågorna (mörk – orange – gul), stenringen fram
            for i in 0..4 { let x = -b * 0.6 + i as f32 * b * 0.4; let s = klump(&mut r, (x, -10.0), 13.0, 9.0, 10, 0.15); d.yta(s, mix(stenv.skugga, stenv.mitt, 0.5)); }
            for (a, c) in [(-0.35f32, tra.skugga), (0.4, tra.mitt), (0.0, mix(tra.skugga, tra.mitt, 0.5))] { let (dx, dy) = (a.cos() * b * 0.5, a.sin() * b * 0.5); d.band(vec![(-dx, -6.0 - dy * 0.3, 5.0), (dx, -6.0 + dy * 0.3, 5.0)], c); }
            let h = r.m(70.0, 100.0);
            d.yta(laga((0.0, -8.0), b * 0.75, h, r.s() * 0.15), lab("#c0441c"));
            d.yta(laga((r.s() * 4.0, -8.0), b * 0.5, h * 0.72, r.s() * 0.2), lab("#ec8a24"));
            d.yta(laga((r.s() * 4.0, -8.0), b * 0.26, h * 0.42, r.s() * 0.2), lab("#ffd65a"));
            { let mut r = r.gren(); if d.reg.detalj == 0 { for _ in 0..4 { let (x, y) = (r.s() * b * 0.4, -h * r.m(0.9, 1.4)); d.blad((x, y), (x + r.s() * 3.0, y - 5.0), 1.4, lab("#ffb040")); } } }
            for i in 0..3 { let x = -b * 0.45 + i as f32 * b * 0.45; let s = klump(&mut r, (x, -4.0), 15.0, 10.0, 10, 0.15); d.yta(s.clone(), stenv.mitt); d.yta(krymp(&s, 0.5, (-4.0, -3.0)), mix(stenv.mitt, stenv.ljus, 0.4)); }
        }
        "trappa" => {
            let v = valorer(f(0));
            let (b, steg, n) = (r.m(500.0, 760.0), r.m(18.0, 24.0), 4 + (r.f() * 2.5) as usize);
            for i in 0..n { let w = b - i as f32 * 36.0; let (y0, y1) = (-(i as f32 + 1.0) * steg, -(i as f32) * steg);
                d.yta(rekt(-w / 2.0, y0, w / 2.0, y1), mix(v.skugga, tuschfarg, 0.3));
                d.yta(rekt(-w / 2.0, y0, w / 2.0, y0 + steg * 0.35), mix(v.mitt, v.ljus, 0.4));
                d.yta(rekt(w / 2.0 - 30.0, y0 + steg * 0.35, w / 2.0, y1), v.skugga);
                tusch(&mut d, &mut r, &rekt(-w / 2.0, y0, w / 2.0, y1), 3.4, tuschfarg); }
        }
        "kors" => {
            let (tra, sten) = (valorer(f(0)), valorer("#9a8a70"));
            let (h, b) = (r.m(330.0, 380.0), r.m(170.0, 200.0));
            let lod = rekt(-11.0, -h, 11.0, 0.0);
            d.yta(lod.clone(), tra.mitt); d.yta(rekt(3.0, -h, 11.0, 0.0), tra.skugga);
            let y = -h * 0.82;
            let tvar = rekt(-b / 2.0, y - 10.0, b / 2.0, y + 10.0);
            d.yta(tvar.clone(), tra.mitt); d.yta(rekt(-b / 2.0, y + 3.0, b / 2.0, y + 10.0), tra.skugga); d.yta(rekt(-b / 2.0, y - 10.0, b / 2.0, y - 6.0), mix(tra.mitt, tra.ljus, 0.5));
            { let mut r = r.gren(); if d.reg.detalj == 0 { for _ in 0..3 { let x = r.m(-8.0, 2.0); let y0 = -h * r.m(0.1, 0.7); d.band(vec![(x, y0, 0.2), (x + r.s(), y0 - 40.0, 0.8), (x, y0 - 80.0, 0.2)], tra.skugga); } } }
            tusch(&mut d, &mut r, &lod, 2.4, tuschfarg); tusch(&mut d, &mut r, &tvar, 2.4, tuschfarg);
            for i in 0..5 { let x = -36.0 + i as f32 * 18.0; let s = klump(&mut r, (x, -8.0), 13.0, 10.0, 10, 0.2); d.yta(s.clone(), sten.mitt); d.yta(krymp(&s, 0.5, (-4.0, -3.0)), mix(sten.mitt, sten.ljus, 0.4)); }
        }
        "kedja" => {
            let v = valorer(f(0));
            let n = 7; let mut y = -160.0;
            d.ytor(ring((0.0, y), 12.0, 12.0, 3.5, 14), v.skugga);
            for i in 0..n { y += 15.0; let x = (i as f32 * 0.5).sin() * 3.0;
                if i % 2 == 0 { let rr = ring((x, y), 7.0, 10.0, 2.6, 12); d.ytor(rr, mix(v.mitt, v.ljus, 0.3)); }
                else { d.yta(rekt(x - 1.8, y - 10.0, x + 1.8, y + 10.0), v.skugga); } }
        }
        "lampa" => {
            let (lera, tra) = (valorer(f(0)), valorer(f(1)));
            let h = r.m(110.0, 140.0);
            d.band(vec![(0.0, 0.0, 3.0), (0.0, -h, 2.4)], tra.skugga);
            for s in [-1.0f32, 1.0] { d.band(vec![(0.0, -12.0, 2.0), (s * 18.0, 0.0, 2.2)], tra.skugga); }
            let kropp = klump(&mut r, (0.0, -h - 6.0), 14.0, 6.0, 12, 0.05);
            d.yta(kropp.clone(), lera.mitt); d.yta(krymp(&kropp, 0.5, (-3.0, -2.0)), mix(lera.mitt, lera.ljus, 0.5));
            d.yta(laga((10.0, -h - 9.0), 7.0, 16.0, 0.1), lab("#ec8a24")); d.yta(laga((10.0, -h - 9.0), 3.5, 9.0, 0.1), lab("#ffe08a"));
            tusch(&mut d, &mut r, &kropp, 1.4, tuschfarg);
        }
        "skriftrulle" => {
            let (perg, tra) = (valorer(f(0)), valorer(f(1)));
            let (b, h) = (r.m(50.0, 60.0), r.m(32.0, 38.0));
            let ark = rekt(-b / 2.0, -h - 4.0, b / 2.0, -4.0);
            d.yta(ark.clone(), perg.mitt);
            if d.reg.detalj == 0 { for j in 0..4 { let y = -h + 4.0 + j as f32 * (h - 10.0) / 4.0; d.band(vec![(-b * 0.38, y, 0.4), (b * 0.38, y, 0.4)], mix(perg.skugga, perg.mitt, 0.3)); } }
            for x in [-b / 2.0, b / 2.0] { let rr = rekt(x - 3.5, -h - 6.0, x + 3.5, -2.0); d.yta(rr.clone(), mix(perg.mitt, perg.skugga, 0.4)); for y in [-h - 9.0, 1.0] { d.yta(klump(&mut r, (x, y), 4.0, 3.0, 8, 0.0), tra.mitt); } d.band(vec![(x, -h - 12.0, 1.5), (x, 4.0, 1.5)], tra.skugga); tusch(&mut d, &mut r, &rr, 1.0, tuschfarg); }
            tusch(&mut d, &mut r, &ark, 1.2, tuschfarg);
        }
        "tron" => {
            let v = valorer(f(0));
            // tronen visas, aldrig den som sitter på den (Gud kan man inte se)
            for i in 0..2 { let w = 260.0 - i as f32 * 40.0; let y0 = -(i as f32 + 1.0) * 22.0; d.yta(rekt(-w / 2.0, y0, w / 2.0, y0 + 22.0), mix(v.skugga, v.mitt, 0.5)); d.yta(rekt(-w / 2.0, y0, w / 2.0, y0 + 6.0), mix(v.mitt, v.ljus, 0.5)); }
            let mut rygg = vec![(-70.0, -100.0), (-70.0, -250.0)];
            for i in 0..=8 { let a = 3.14159 * (1.0 - i as f32 / 8.0); rygg.push((a.cos() * 70.0, -250.0 - a.sin() * 40.0)); }
            rygg.push((70.0, -100.0));
            d.yta(rygg.clone(), v.mitt); d.yta(krymp(&rygg, 0.7, (-6.0, -6.0)), mix(v.mitt, v.ljus, 0.4));
            let sits = rekt(-90.0, -110.0, 90.0, -44.0);
            d.yta(sits.clone(), v.mitt); d.yta(rekt(-90.0, -110.0, 90.0, -98.0), mix(v.mitt, v.ljus, 0.6)); d.yta(rekt(30.0, -98.0, 90.0, -44.0), mix(v.skugga, v.mitt, 0.5));
            { let mut r = r.gren(); if d.reg.detalj == 0 { for (x, y, c) in [(0.0f32, -230.0f32, "#3a6ac0"), (-40.0, -150.0, "#b02a3a"), (40.0, -150.0, "#2a9a5a")] { d.yta(klump(&mut r, (x, y), 7.0, 7.0, 8, 0.0), lab(c)); } } }
            tusch(&mut d, &mut r, &rygg, 2.4, tuschfarg); tusch(&mut d, &mut r, &sits, 2.4, tuschfarg);
        }
        "moln" => {
            // tonklasser t0 skugga (basen), t1 mitt, t2 ljus: scenen färgar efter himlen, kvällen och stormen
            let (b, n) = (r.m(260.0, 520.0), 5 + (r.f() * 4.0) as usize);
            let l = d.ljus;
            let lober: Vec<(P, f32)> = (0..n).map(|i| { let x = -b / 2.0 + b * (i as f32 + 0.5) / n as f32; let mittv = 1.0 - (x / b * 2.0).abs(); let rr = r.m(40.0, 70.0) * (0.6 + mittv); ((x, -rr * r.m(0.3, 0.6)), rr) }).collect();
            let form = |c: P, rr: f32, r: &mut Rng| -> Vec<P> { let mut k = klump(r, c, rr, rr * 0.9, 16, 0.06); for q in k.iter_mut() { q.1 = q.1.min(0.0); } k };
            for (c, rr) in &lober { let f = form(*c, *rr, &mut r); d.yta_t(f, 0); }
            d.yta_t(rekt(-b / 2.0 + 20.0, -18.0, b / 2.0 - 20.0, 0.0), 0);
            for (c, rr) in &lober { let f = form((c.0 + l.0 * rr * 0.2, c.1 + l.1 * rr * 0.28 - 10.0), rr * 0.74, &mut r); d.yta_t(f, 1); }
            for (c, rr) in lober.iter().filter(|x| x.1 > 50.0) { let f = form((c.0 + l.0 * rr * 0.3, c.1 + l.1 * rr * 0.4 - 10.0), rr * 0.5, &mut r); d.yta_t(f, 2); }
            { let mut r = r.gren(); if d.reg.detalj == 0 { for (c, rr) in lober.iter().take(n) { if r.f() < 0.6 { let p = (c.0 + r.s() * rr * 0.5, c.1 - rr * 0.75); let f = form(p, rr * 0.28, &mut r); d.yta_t(f, 2); } } } }
        }
        "vagg" => {
            // innervägg, ett stycke om 6 m: puts i tonklasser t3 mörk, t4 mitt, t5 ljus (följer kvällen); ritas ovanpå väggens grundfärg
            let b = 600.0;
            d.yta_t(rekt(-b / 2.0, -95.0, b / 2.0, -80.0), 3);
            d.yta_t(rekt(-b / 2.0, -80.0, b / 2.0, 0.0), 4);
            if r.f() < 0.5 { let (x, y) = (r.m(-180.0, 120.0), -r.m(170.0, 210.0)); let mut nisch = vec![(x - 35.0, y + 60.0), (x - 35.0, y)]; for i in 0..=6 { let a = 3.14159 * (1.0 - i as f32 / 6.0); nisch.push((x + a.cos() * 35.0, y - a.sin() * 28.0)); } nisch.push((x + 35.0, y + 60.0)); d.yta(nisch.clone(), lab("#3a2a20")); d.yta_t(rekt(x - 40.0, y + 60.0, x + 40.0, y + 68.0), 5); tusch(&mut d, &mut r, &nisch, 2.0, tuschfarg); }
            let start = d.delar.len();
            { let mut r = r.gren(); for _ in 0..[8, 3, 0][d.reg.detalj.min(2) as usize] { let x = r.m(-b * 0.45, b * 0.4); let y = -r.m(110.0, 380.0); let (sw, sh) = (r.m(30.0, 60.0), r.m(16.0, 24.0)); let c = if r.f() < 0.5 { 3 } else { 5 }; d.yta_t(krymp(&rekt(x, y, x + sw, y + sh), 0.9, (0.0, 0.0)), c); } }
            { let mut r = r.gren(); for _ in 0..[6, 2, 0][d.reg.detalj.min(2) as usize] { let x = r.m(-b * 0.45, b * 0.4); let y = -r.m(100.0, 420.0); let l = r.m(20.0, 50.0); let f = d.ton(3); d.delar.push(Del::Band { farg: f, pkt: vec![(x, y, 0.3), (x + l / 2.0, y + r.s() * 2.0, 1.6), (x + l, y, 0.3)] }); } }
            d.samla(start);
        }
        "kruka" => {
            // lerkruka: buk, hals, mynning, två handtag; skugga, mitt mot ljuset, en ljus stråle på buken
            let v = valorer(f(0)); let l = d.ljus;
            let (h, b) = (r.m(36.0, 44.0), r.m(26.0, 32.0));
            let mut kropp = vec![(-b * 0.28, 0.0)];
            for i in 0..=10 { let t = i as f32 / 10.0; let y = -h * t; let w = b * 0.5 * ((t * 3.14 * 0.85).sin() * 0.85 + 0.25) * if t > 0.8 { 0.55 } else { 1.0 }; kropp.push((-w, y)); }
            for i in (0..=10).rev() { let t = i as f32 / 10.0; let y = -h * t; let w = b * 0.5 * ((t * 3.14 * 0.85).sin() * 0.85 + 0.25) * if t > 0.8 { 0.55 } else { 1.0 }; kropp.push((w, y)); }
            kropp.push((b * 0.28, 0.0));
            d.yta(kropp.clone(), v.skugga);
            d.yta(krymp(&kropp, 0.84, (l.0 * 2.5, l.1 * 1.5)), v.mitt);
            d.band(vec![(-b * 0.22, -h * 0.7, 0.3), (-b * 0.27, -h * 0.45, 2.0), (-b * 0.2, -h * 0.22, 0.3)], mix(v.mitt, v.ljus, 0.7));
            d.yta(rekt(-b * 0.16, -h - 1.5, b * 0.16, -h + 1.5), lab("#2a1a12"));
            for s in [-1.0f32, 1.0] { d.band(vec![(s * b * 0.14, -h * 0.9, 2.2), (s * b * 0.42, -h * 0.82, 2.4), (s * b * 0.4, -h * 0.64, 2.2)], mix(v.skugga, v.mitt, 0.5)); }
            if d.reg.detalj == 0 { d.band(vec![(-b * 0.38, -h * 0.55, 0.3), (0.0, -h * 0.5, 0.8), (b * 0.38, -h * 0.55, 0.3)], v.skugga); }
            tusch(&mut d, &mut r, &kropp, 1.4, tuschfarg);
        }
        "korg" => {
            // flätad korg: fyra varv i två toner, några spjälor, ljus kant; ibland bröd i
            let v = valorer(f(0));
            let (b, h) = (r.m(40.0, 50.0), r.m(24.0, 30.0));
            let kropp = vec![(-b * 0.38, 0.0), (-b * 0.5, -h), (b * 0.5, -h), (b * 0.38, 0.0)];
            if r.f() < 0.6 { let br = valorer("#c8904a"); for i in 0..3 { let x = -b * 0.25 + i as f32 * b * 0.25; let k = klump(&mut r, (x, -h - 2.0), 7.0, 5.0, 10, 0.08); d.yta(k.clone(), br.mitt); d.yta(krymp(&k, 0.5, (-1.5, -1.5)), br.ljus); } }
            d.yta(kropp.clone(), v.mitt);
            for j in 0..4 { let y0 = -h * (j as f32 + 1.0) / 4.0; let y1 = y0 + h / 4.0; let w0 = b * (0.38 + 0.12 * (j as f32 + 1.0) / 4.0); let w1 = b * (0.38 + 0.12 * j as f32 / 4.0); d.yta(vec![(-w1, y1), (-w0, y0), (w0, y0), (w1, y1)], if j % 2 == 0 { mix(v.skugga, v.mitt, 0.4) } else { v.mitt }); }
            if d.reg.detalj == 0 { for i in 0..5 { let t = i as f32 / 4.0 - 0.5; d.band(vec![(t * b * 0.8, -h + 1.0, 0.8), (t * b * 0.65, -1.0, 0.8)], v.skugga); } }
            d.yta(rekt(-b * 0.52, -h - 2.0, b * 0.52, -h + 2.0), mix(v.mitt, v.ljus, 0.5));
            tusch(&mut d, &mut r, &kropp, 1.4, tuschfarg);
        }
        "brod" => {
            // runda platta bröd i en hög, med skåror
            let v = valorer(f(0)); let l = d.ljus;
            for i in 0..3 { let y = -4.0 - i as f32 * 5.0; let x = r.s() * 3.0; let k = klump(&mut r, (x, y), 14.0 - i as f32, 5.0, 14, 0.05);
                d.yta(k.clone(), v.skugga); d.yta(krymp(&k, 0.8, (l.0 * 2.0, l.1 * 1.5)), v.mitt); d.yta(krymp(&k, 0.4, (l.0 * 4.0, l.1 * 2.5)), mix(v.mitt, v.ljus, 0.6)); tusch(&mut d, &mut r, &k, 1.0, tuschfarg); }
        }
        "klippa" => {
            let v = valorer(f(0));
            let (b, h) = (r.m(300.0, 560.0), r.m(200.0, 380.0));
            let mut hela: Vec<Vec<P>> = vec![];
            for i in 0..3 { let t = i as f32 - 1.0; let (rx, ry) = (b * r.m(0.25, 0.35), h * r.m(0.35, 0.5)); let mut k = klump(&mut r, (t * b * 0.3, -h * (0.35 + 0.15 * (1.0 - t.abs()))), rx, ry, 18, 0.12); for q in k.iter_mut() { q.1 = q.1.min(2.0); } hela.push(k); }
            let l = d.ljus;
            hela.sort_by(|a, b| mitt(a).1.total_cmp(&mitt(b).1));
            for k in &hela { d.yta(k.clone(), v.skugga); d.yta(krymp(k, 0.86, (l.0 * 10.0, l.1 * 12.0)), v.mitt); d.yta(krymp(k, 0.42, (l.0 * 30.0, l.1 * 40.0)), mix(v.mitt, v.ljus, 0.25)); tusch(&mut d, &mut r, k, 3.0, tuschfarg); }
            { let mut r = r.gren(); if d.reg.detalj == 0 { for _ in 0..4 { let x = r.s() * b * 0.35; let y = -h * r.m(0.2, 0.7); d.band(vec![(x - 40.0, y, 0.3), (x, y + r.s() * 4.0, 1.6), (x + 40.0, y + 2.0, 0.3)], v.skugga); } } }
            gras(&mut d, &mut r, b * 0.5, 12.0, 8, &marken, 6.0);
        }
        _ => if saker::har(sort) { let var = variant_av(sort, fro); saker::mala(sort, &mut d, &mut r, farger, var) }
             else if let Some(delar) = svgbib::motiv(sort) { let var = variant_av(sort, fro); saker::mala_svg(delar, &mut d, &mut r, var) },
    }
    d.motiv(String::new())
}

/// en rektangel (x0, y0) – (x1, y1) som sluten form
pub fn rekt(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<P> { vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)] }
/// en ring (yta med hål): yttre varv åt ena hållet, inre åt andra (fyllregeln nonzero ger hålet)
pub fn ring(c: P, rx: f32, ry: f32, tjock: f32, n: usize) -> Vec<Vec<P>> {
    let yttre: Vec<P> = (0..n).map(|i| { let a = i as f32 / n as f32 * 6.283; (c.0 + a.cos() * rx, c.1 + a.sin() * ry) }).collect();
    let inre: Vec<P> = (0..n).rev().map(|i| { let a = i as f32 / n as f32 * 6.283; (c.0 + a.cos() * (rx - tjock).max(0.5), c.1 + a.sin() * (ry - tjock).max(0.5)) }).collect();
    vec![yttre, inre]
}
/// en låga: droppform från basen (bred) till spetsen, lutar lite
pub fn laga(bas: P, bredd: f32, hojd: f32, lut: f32) -> Vec<P> {
    let n = 10; let mut v = vec![];
    for i in 0..=n { let t = i as f32 / n as f32; let w = bredd * (1.0 - t).powf(0.7) * (t * 3.14).sin().max(0.0).powf(0.3); v.push((bas.0 - w * 0.5 + lut * t * t * hojd, bas.1 - hojd * t)); }
    for i in (0..n).rev() { let t = i as f32 / n as f32; let w = bredd * (1.0 - t).powf(0.7) * (t * 3.14).sin().max(0.0).powf(0.3); v.push((bas.0 + w * 0.5 + lut * t * t * hojd, bas.1 - hojd * t)); }
    v
}

/// alla recept → symboler "p{namn}{i}" (anropas en gång vid start)
pub fn symboler(recept: &[(&str, usize, &[&str])], ljus: P) -> String {
    let mut ut = String::new();
    for (namn, antal, farger) in recept { for i in 0..*antal { for (niva, slut) in ["", "m", "f"].iter().enumerate() {
        let reg = Reglage { detalj: niva as u8, ..Reglage::default() };
        let mut m = mala_med(namn, farger, fro(namn, i), ljus, reg); m.namn = format!("p{namn}{i}{slut}");
        ut.push_str(&format!(r#"<symbol id="{}" overflow="visible">{}</symbol>"#, m.namn, drag::motiv_svg(&m)));
    } } }
    ut
}
/// fröet för ett motiv: namnet och varianten (samma varje gång)
/// receptets index ur fröet (fro(namn, i) → i), så att en sak kan ha tydligt olika varianter
pub fn variant_av(namn: &str, f: u64) -> usize { ((f ^ fro(namn, 0)) / 0x9E37_79B9) as usize }
pub fn fro(namn: &str, i: usize) -> u64 { namn.bytes().fold(1469598103934665603u64, |h, b| (h ^ b as u64).wrapping_mul(1099511628211)) ^ (i as u64 * 0x9E37_79B9) }
