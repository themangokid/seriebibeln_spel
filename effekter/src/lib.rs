//! Effektprovet (2026-12-22): tio effekter med verklig rörelse, var och en på en egen sida. Världen är 16 × 9 meter, y uppåt.
//! Allt som ritas är trianglar (T) och formade rutor (P: glöd, puff, låga, streck, glimt); inga bilder. Version 0 = som i spelet i dag.
#![allow(static_mut_refs, clippy::too_many_arguments, dead_code, unused_imports)]
mod fysik; mod tyg; mod tva;
use fysik::Fys;
pub type F2 = (f32, f32);
#[derive(Clone, Copy)] pub struct Rgb(pub f32, pub f32, pub f32);
pub const fn hex(h: u32) -> Rgb { Rgb((h >> 16 & 255) as f32 / 255.0, (h >> 8 & 255) as f32 / 255.0, (h & 255) as f32 / 255.0) }
pub fn bl(a: Rgb, b: Rgb, t: f32) -> Rgb { let t = t.clamp(0.0, 1.0); Rgb(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t) }
pub fn h(i: u32, k: u32) -> f32 { let mut x = i.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B); x ^= x >> 15; x = x.wrapping_mul(0x2C1B_3C6D); x ^= x >> 12; x = x.wrapping_mul(0x297A_2D39); x ^= x >> 15; (x & 0xFF_FFFF) as f32 / 16_777_216.0 }
/// mjukt brus, 0–1
pub fn brus(x: f32, k: u32) -> f32 { let i = x.floor(); let f = x - i; let f = f * f * (3.0 - 2.0 * f); let g = |j: f32| h(j as i32 as u32, k); g(i) + (g(i + 1.0) - g(i)) * f }
const KANT: Rgb = hex(0x2a2018);
pub const GLOD: f32 = 0.0; pub const PUFF: f32 = 1.0; pub const LAGA: f32 = 2.0; pub const STRECK: f32 = 3.0; pub const GLIMT: f32 = 4.0; pub const AX: f32 = 7.0; pub const POL: f32 = 8.0; pub const RING: f32 = 9.0;
/// det som ritas: hörn (x y r g b a, förmultiplicerat), rutor (x y b h rot r g b a sort) och ordningen (sort, från, antal)
#[derive(Default)] pub struct Duk { pub t: Vec<f32>, pub p: Vec<f32>, pub o: Vec<u32>, pub u: Vec<f32> }
impl Duk {
    fn lagg(&mut self, sort: u32, fran: usize, n: usize) { let l = self.o.len(); if l >= 3 && self.o[l - 3] == sort && self.o[l - 2] + self.o[l - 1] == fran as u32 { self.o[l - 1] += n as u32; } else { self.o.extend([sort, fran as u32, n as u32]); } }
    /// en triangel med egen färg i varje hörn; `add` = ljus läggs på i stället för att täcka
    pub fn tri(&mut self, p: [F2; 3], c: [(Rgb, f32); 3], add: bool) { let n = self.t.len() / 6; for i in 0..3 { let (k, a) = c[i]; self.t.extend([p[i].0, p[i].1, k.0 * a, k.1 * a, k.2 * a, if add { 0.0 } else { a }]); } self.lagg(0, n, 3); }
    pub fn fyr(&mut self, p: [F2; 4], c: [(Rgb, f32); 4], add: bool) { self.tri([p[0], p[1], p[2]], [c[0], c[1], c[2]], add); self.tri([p[0], p[2], p[3]], [c[0], c[2], c[3]], add); }
    pub fn yta(&mut self, p: &[F2], c: Rgb) { for i in 1..p.len().max(2) - 1 { self.tri([p[0], p[i], p[i + 1]], [(c, 1.0); 3], false); } }
    pub fn linje(&mut self, a: F2, b: F2, br: f32, c: Rgb) { let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = dx.hypot(dy).max(1e-4); let (nx, ny) = (-dy / l * br * 0.5, dx / l * br * 0.5); self.yta(&[(a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), (b.0 - nx, b.1 - ny), (a.0 - nx, a.1 - ny)], c); }
    pub fn skiva(&mut self, m: F2, rx: f32, ry: f32, c: Rgb) { let p: Vec<F2> = (0..18).map(|i| { let a = i as f32 / 18.0 * 6.2832; (m.0 + a.cos() * rx, m.1 + a.sin() * ry) }).collect(); self.yta(&p, c); }
    /// en kropp med mörk kontur
    pub fn kapsel(&mut self, a: F2, b: F2, br: f32, c: Rgb) { for (x, k) in [(0.045, KANT), (0.0, c)] { self.linje(a, b, br + x * 2.0, k); self.skiva(a, br / 2.0 + x, br / 2.0 + x, k); self.skiva(b, br / 2.0 + x, br / 2.0 + x, k); } }
    pub fn kont(&mut self, p: &[F2], c: Rgb) { self.yta(p, c); for i in 0..p.len() { self.linje(p[i], p[(i + 1) % p.len()], 0.05, KANT); self.skiva(p[i], 0.025, 0.025, KANT); } }
    pub fn ruta(&mut self, x: f32, y: f32, b: f32, hj: f32, rot: f32, c: Rgb, a: f32, add: bool, sort: f32) { let n = self.p.len() / 10; self.p.extend([x, y, b, hj, rot, c.0 * a, c.1 * a, c.2 * a, if add { 0.0 } else { a }, sort]); self.lagg(1, n, 1); }
    /// partiklar som räknas i grafikkortet, och en yta som räknas punkt för punkt
    pub fn gpu(&mut self, effekt: u32, n: u32) { self.o.extend([2, effekt, n]); }
    pub fn hel(&mut self, fx: u32) { self.o.extend([3, fx, 0]); }
    fn himmel(&mut self, topp: Rgb, bas: Rgb, y: f32) { self.fyr([(0.0, y), (16.0, y), (16.0, 9.0), (0.0, 9.0)], [(bas, 1.0), (bas, 1.0), (topp, 1.0), (topp, 1.0)], false); }
    fn mark(&mut self, c: Rgb, y: f32) { let m = bl(c, KANT, 0.25); self.fyr([(0.0, 0.0), (16.0, 0.0), (16.0, y), (0.0, y)], [(m, 1.0), (m, 1.0), (c, 1.0), (c, 1.0)], false); }
    fn berg(&mut self, y: f32, c: Rgb) { for i in 0..32 { let g = |x: f32| y + 0.5 + brus(x * 0.35, 3) * 1.6 + brus(x, 4) * 0.4; let (a, b) = (i as f32 * 0.5, i as f32 * 0.5 + 0.5); self.yta(&[(a, y), (b, y), (b, g(b)), (a, g(a))], c); } }
    pub fn person(&mut self, x: f32, y: f32, k: f32, vand: f32, c: Rgb, upp: bool) { let q = |a: f32, b: f32| (x + a * k * vand, y + b * k);
        self.ruta(x, y + 0.02, 1.1 * k, 0.28 * k, 0.0, hex(0), 0.35, false, GLOD);
        self.kont(&[q(-0.3, 0.06), q(0.32, 0.06), q(0.18, 1.35), q(-0.16, 1.35)], c); self.linje(q(-0.2, 0.86), q(0.24, 0.86), 0.09 * k, bl(c, KANT, 0.5));
        let hud = hex(0xc99a72); if upp { self.kapsel(q(0.12, 1.24), q(0.42, 1.72), 0.13 * k, c); self.skiva(q(0.45, 1.8), 0.075 * k, 0.075 * k, hud); } else { self.kapsel(q(0.08, 1.24), q(0.16, 0.8), 0.14 * k, c); self.skiva(q(0.17, 0.7), 0.075 * k, 0.075 * k, hud); }
        self.skiva(q(0.0, 1.6), 0.24 * k, 0.25 * k, KANT); self.skiva(q(0.0, 1.6), 0.2 * k, 0.21 * k, hud); self.yta(&[q(-0.22, 1.56), q(-0.2, 1.74), q(-0.05, 1.86), q(0.14, 1.82), q(0.2, 1.7), q(-0.04, 1.68), q(-0.1, 1.52)], hex(0x3a2a1e)); self.skiva(q(0.12, 1.61), 0.025 * k, 0.03 * k, KANT); }
}
#[derive(Clone, Copy)] pub struct Pk { pub x: f32, pub y: f32, pub vx: f32, pub vy: f32, pub t: f32, pub l: f32, pub r: f32, pub s: u8 }
pub const DROPPE: u8 = 0; pub const DAMM: u8 = 1; pub const SKUM: u8 = 2;
pub struct Sc { pub e: u32, pub v: u32, pub n: u32, pub t: f32, pub d: Duk, pub f: Fys, pub tyg: tyg::Tyg, pub pk: Vec<Pk>, pub vat: Vec<F2>, pub mus: F2, pub ner: bool, pub klick: bool, fro: u32, nasta: f32, brott: bool }
/// stormens vågor (Gerstner), räknade ur platsen och tiden
pub fn vag(x: f32, t: f32) -> f32 { 2.7 + 0.62 * (x * 0.55 - t * 1.25).sin() + 0.26 * (x * 1.1 - t * 1.9 + 1.0).sin() + 0.09 * (x * 2.7 - t * 3.1).sin() }
impl Sc {
    fn ny(e: u32, v: u32, n: u32) -> Sc { let mut s = Sc { e, v, n, t: 0.0, d: Duk::default(), f: Fys::ny(), tyg: tyg::Tyg::ny(v), pk: vec![], vat: vec![(0.0, 0.0); 200], mus: (8.0, 4.0), ner: false, klick: false, fro: 1, nasta: 0.4, brott: false };
        match e { 5 => s.f.skepp(), 7 => s.f.rep(), 8 => s.f.mur(), 9 => s.f.docka(), _ => {} } s }
    fn r(&mut self) -> f32 { self.fro = self.fro.wrapping_add(1); h(self.fro, 77) }
    fn mell(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.r() }
    fn puffa(&mut self, x: f32, y: f32, n: usize, kraft: f32) { for _ in 0..n { let (a, v) = (self.mell(0.1, 3.04), self.mell(0.2, 1.0) * kraft); let p = Pk { x, y, vx: a.cos() * v, vy: a.sin() * v * 0.6, t: 0.0, l: self.mell(0.6, 1.5), r: self.mell(0.12, 0.34), s: DAMM }; self.pk.push(p); } }
    fn plask(&mut self, x: f32, y: f32, n: usize, kraft: f32) { for _ in 0..n { let a = self.mell(0.9, 2.24); let v = self.mell(0.35, 1.0) * kraft; let p = Pk { x: x + self.mell(-0.25, 0.25), y, vx: a.cos() * v, vy: a.sin() * v, t: 0.0, l: 3.0, r: self.mell(0.03, 0.09), s: DROPPE }; self.pk.push(p); } }
    fn yta_vid(&self, x: f32) -> f32 { if self.e == 5 { vag(x, self.t) } else { let i = (x / 16.0 * 199.0).clamp(0.0, 198.9); let k = i as usize; 3.4 + self.vat[k].0 + (self.vat[k + 1].0 - self.vat[k].0) * i.fract() } }
    fn steg(&mut self, dt: f32) {
        self.t += dt; let t = self.t; self.nasta -= dt;
        match self.e {
            4 => { if self.v > 0 { // ytan: fjädrar som drar i varandra
                    for _ in 0..3 { for i in 0..200 { let (l, r) = (self.vat[i.max(1) - 1].0, self.vat[(i + 1).min(199)].0); let (y, v) = self.vat[i]; self.vat[i].1 = (v + ((l + r - 2.0 * y) * 900.0 - y * 5.0) * dt / 3.0) * (1.0 - 0.35 * dt); } for p in &mut self.vat { p.0 += p.1 * dt / 3.0; } } }
                if self.klick { let x = self.mus.0; self.f.sten(x, self.mus.1.max(4.6), 0.0, -2.0, 0.3); self.nasta = 3.0; } else if self.nasta < 0.0 { let x = self.mell(3.0, 13.0); self.f.sten(x, 9.0, 0.0, -1.0, 0.32); self.nasta = 2.4; }
                for i in 0..self.f.st.len() { let (p, v, r) = self.f.lage(self.f.st[i]); let y = self.yta_vid(p.0); let ned = y - (p.1 - r); if ned > 0.0 { let d = (ned / (2.0 * r)).min(1.0); if !self.f.vat[i] { self.f.vat[i] = true; if self.v > 0 { self.plask(p.0, y, 90, 6.5); let k = (p.0 / 16.0 * 199.0) as i32; for j in -9i32..=9 { let q = (k + j).clamp(0, 199) as usize; self.vat[q].1 -= 7.0 * (1.0 - (j as f32 / 10.0).powi(2)); } } } self.f.kraft(self.f.st[i], (-v.0 * 2.6 * d, (9.8 * 0.72 - v.1 * 3.0) * d)); } } self.f.stega(dt); }
            5 => { if self.klick && !self.brott { self.brott = true; self.f.bryt(); } let (tt, br) = (t, self.brott); self.f.flyt(|x| vag(x, tt), br); self.f.stega(dt);
                if self.v > 0 { let (p, v, _) = self.f.lage(self.f.kr[0]); if v.1 < -0.5 && self.r() < dt * 14.0 { let x = p.0 + self.mell(1.6, 2.8); self.plask(x, vag(x, t) + 0.1, 9, 4.6); }
                  if self.r() < dt * 40.0 { let x = self.mell(0.0, 16.0); let y = vag(x, t); if y > 3.05 { let p = Pk { x, y: y + 0.03, vx: 1.1, vy: 0.5, t: 0.0, l: 1.1, r: 0.06, s: SKUM }; self.pk.push(p); } } } }
            6 => { let m = if self.ner { Some(self.mus) } else { None }; if self.v > 0 { self.tyg.steg(dt, t, m); } }
            7 => { if self.ner { self.f.dra(self.mus); } if self.klick && self.v == 2 { self.f.kapa(); } let w = (brus(t * 0.5, 9) - 0.5) * 3.2; self.f.vind(w); self.f.stega(dt); if self.v == 2 && self.nasta < -6.0 { self.f.kapa(); } if self.nasta < -11.0 { self.f = Fys::ny(); self.f.rep(); self.nasta = 0.4; } }
            8 => { if self.klick || self.nasta < 0.0 { let (vx, vy) = if self.klick { let (dx, dy) = (self.mus.0 - 2.0, self.mus.1 - 2.7); let tt = (dx / 13.0).max(0.15); (dx / tt, dy / tt + 4.9 * tt) } else { (self.mell(10.0, 14.0), self.mell(2.0, 5.0)) }; self.f.sten(2.0, 2.7, vx, vy, 0.22); self.nasta = 1.3; }
                let fore = self.f.farter(); self.f.stega(dt); let efter = self.f.farter(); if self.v > 0 { for (a, b) in fore.iter().zip(&efter) { let s = (a.1 .0 - b.1 .0).hypot(a.1 .1 - b.1 .1); if s > 1.6 { self.puffa(b.0 .0, b.0 .1 - 0.1, (s * 2.0).min(14.0) as usize, (s * 0.25).min(2.0)); } } } if self.f.st.len() > 14 { self.f = Fys::ny(); self.f.mur(); } }
            9 => { if self.klick || self.nasta < -5.5 { self.f = Fys::ny(); self.f.docka(); self.nasta = 0.5; } if self.nasta < 0.0 { let fore = self.f.farter(); self.f.slapp(); self.f.lemmar(dt); self.f.stega(dt); if self.v > 0 { let e = self.f.farter(); for (a, b) in fore.iter().zip(&e) { let s = (a.1 .1 - b.1 .1).abs(); if s > 2.2 && b.0 .1 < 1.9 { self.puffa(b.0 .0, 1.25, 5, 1.3); } } } } }
            _ => {}
        }
        // partiklarna som minns var de är: droppar faller och slår ner, damm bromsas och svävar
        let mut nere = vec![]; for p in &mut self.pk { p.t += dt; match p.s { DROPPE => p.vy -= 9.8 * dt, DAMM => { let b = 1.0 - 3.0 * dt; p.vx *= b; p.vy = p.vy * b + 0.35 * dt; } _ => p.vy -= 2.0 * dt } p.x += p.vx * dt; p.y += p.vy * dt; }
        for i in 0..self.pk.len() { let p = self.pk[i]; if p.s == DROPPE && p.vy < 0.0 && p.y < self.yta_vid(p.x) { nere.push(p.x); self.pk[i].t = 99.0; } }
        if self.e == 4 { for x in nere { let k = (x / 16.0 * 199.0).clamp(0.0, 199.0) as usize; self.vat[k].1 -= 0.35; } }
        self.pk.retain(|p| p.t < p.l); let l = self.pk.len(); if l > 3000 { self.pk.drain(0..l - 3000); }
        self.klick = false;
    }
    fn rita(&mut self) {
        let mut d = std::mem::take(&mut self.d); d.t.clear(); d.p.clear(); d.o.clear(); let (t, v, n) = (self.t, self.v, self.n);
        match self.e {
            0 => { d.himmel(hex(0x4f93cf), hex(0xb9d6ea), 2.6); d.berg(2.6, hex(0xa9b6c6)); d.mark(hex(0xa89a6a), 2.6);
                if v == 0 { for (b, a) in [(1.9, 0.16), (1.25, 0.2), (0.7, 0.24)] { let c = hex(0xfff6cf); d.fyr([(8.0 - b, 1.3), (8.0 + b, 1.3), (8.4 + b * 0.45, 9.0), (8.4 - b * 0.45, 9.0)], [(c, a); 4], false); } }
                if v == 1 { // strimmor med mjuka kanter: ljusast i mitten, noll i kanten, var och en i sin egen takt
                    for i in 0..16u32 { let g = h(i, 1); let x = 8.0 + (g - 0.5) * 3.0 + (t * 0.13 + g * 9.0).sin() * 0.25; let b = 0.25 + h(i, 2) * 0.55; let a = 0.05 + 0.2 * brus(t * (0.3 + h(i, 3) * 0.5) + g * 40.0, i + 5); let topp = 8.5 + (x - 8.0) * 0.35; let c = hex(0xffefb4);
                        for s in [-1.0f32, 1.0] { d.fyr([(x, 1.3), (x + s * b, 1.3), (topp + s * b * 0.35, 9.2), (topp, 9.2)], [(c, a * 0.8), (c, 0.0), (c, 0.0), (c, a * 1.5)], false); } } }
                if v == 2 { d.hel(0); }
                if v > 0 { d.ruta(8.0, 1.3, 5.6, 1.5, 0.0, hex(0xffe9a6), 0.5 + 0.12 * (t * 1.7).sin(), true, GLOD); }
                d.person(8.0, 1.3, 1.25, 1.0, hex(0xefe9da), true); d.person(4.0, 1.0, 1.15, 1.0, hex(0x7a5230), true); d.person(12.2, 1.0, 1.15, -1.0, hex(0x2f7f86), true);
                if v == 1 { for i in 0..n { self.stat(&mut d, i); } } if v == 2 { d.gpu(0, n); }
                if v > 0 { d.ruta(8.0, 2.9, 3.4, 4.4, 0.0, hex(0xffe9ac), 0.13 + 0.04 * (t * 2.3).sin(), true, GLOD); } }
            1 => { d.himmel(hex(0x12182c), hex(0x3a3450), 2.4); d.berg(2.4, hex(0x232338)); d.mark(hex(0x5a4634), 2.4); let g = 0.85 + 0.25 * brus(t * 7.0, 2);
                if v > 0 { d.ruta(8.0, 1.4, 13.0 * g, 3.6 * g, 0.0, hex(0xd8681c), 0.55, true, GLOD); }
                d.person(4.2, 1.2, 1.2, 1.0, bl(hex(0x5a4030), hex(0xd89050), if v > 0 { g * 0.5 } else { 0.3 }), false); d.person(11.8, 1.2, 1.2, -1.0, bl(hex(0x2f4a5a), hex(0xd89050), if v > 0 { g * 0.45 } else { 0.3 }), false);
                for (a, b) in [((7.1, 1.25), (8.8, 1.65)), ((8.9, 1.25), (7.2, 1.65))] { d.kapsel(a, b, 0.26, hex(0x6a4526)); }
                if v == 0 { for (c, k) in [(hex(0xd9441c), 1.0f32), (hex(0xf08a24), 0.7), (hex(0xffd75e), 0.4)] { let s = (t * 3.0).sin() * 0.12; d.yta(&[(8.0 - 0.75 * k, 1.5), (8.0 + 0.75 * k, 1.5), (8.0 + 0.55 * k + s * 0.3, 2.3 * k + 0.6), (8.0 + s, 1.5 + 2.5 * k), (8.0 - 0.6 * k + s * 0.3, 2.2 * k + 0.6)], c); } }
                if v == 1 { for i in 0..n { self.stat(&mut d, i); } } if v == 2 { d.gpu(1, n); } }
            2 => { d.himmel(hex(0x5a9bd4), hex(0xcfe3ef), 1.8); d.berg(1.8, hex(0xa2b2c0)); d.mark(hex(0x93a05e), 1.8);
                if v == 0 { for (cx, cy, k) in [(4.0, 6.8, 1.0f32), (11.5, 7.2, 0.8)] { let x = cx + t * 0.12; for (a, b, r) in [(-1.2, 0.0, 0.5), (-0.5, 0.25, 0.75), (0.4, 0.2, 0.65), (1.1, 0.0, 0.5)] { d.skiva((x + a * k, cy + b * k), r * k * 1.2, r * k * 0.8, hex(0xffffff)); } } for i in 0..5 { d.skiva((8.0 + i as f32 * 0.25, 2.6 + i as f32 * 0.7), 0.3 + i as f32 * 0.12, 0.25 + i as f32 * 0.1, hex(0xb8b4ae)); } }
                else { // molnen: många puffar, skuggade underifrån, som växer och krymper i egen takt
                    for m in 0..3u32 { let x = ((h(m, 1) * 20.0 + t * (0.16 + 0.08 * h(m, 2))) % 24.0) - 4.0; let y = 6.3 + h(m, 3) * 1.6; for i in 0..26u32 { let q = m * 100 + i; let a = h(q, 4) * 2.0 - 1.0; let b = h(q, 5) * (1.0 - a * a); let r = (1.0 + 0.9 * h(q, 6)) * (1.15 - a.abs() * 0.6) * (1.0 + 0.07 * (t * 0.7 + h(q, 7) * 6.0).sin()); d.ruta(x + a * 2.1, y + b * 0.95, r * 1.5, r * 1.15, 0.0, bl(hex(0xd4dfe9), hex(0xffffff), 0.35 + b), 0.95, false, PUFF); } } }
                d.kont(&[(7.4, 1.0), (8.9, 1.0), (8.7, 2.2), (7.6, 2.2)], hex(0xa89878)); d.kont(&[(7.3, 2.2), (9.0, 2.2), (9.0, 2.45), (7.3, 2.45)], hex(0xc0b08c)); d.person(5.0, 0.9, 1.1, 1.0, hex(0xe9e2d0), true); d.person(11.4, 0.9, 1.1, -1.0, hex(0x7a5230), true);
                if v == 1 { for i in 0..n { self.stat(&mut d, i); } } if v == 2 { d.gpu(2, n); } }
            3 => { d.himmel(hex(0x39424e), hex(0x7a8794), 2.4); d.berg(2.4, hex(0x596470)); d.mark(hex(0x6e6552), 2.4);
                if v > 0 { for m in 0..40u32 { let x = ((h(m, 1) * 22.0 + t * 0.5) % 22.0) - 3.0; d.ruta(x, 8.6 - h(m, 2) * 1.1, 3.4, 1.7, 0.0, bl(hex(0x39424e), hex(0x66727e), h(m, 3)), 0.8, false, PUFF); } }
                for k in 0..5u32 { let x = 2.0 + k as f32 * 3.1; d.ruta(x, 0.7 + h(k, 9), 2.4, 0.4, 0.0, hex(0x9db0c0), 0.4, false, GLOD); }
                d.person(5.6, 1.2, 1.2, 1.0, hex(0x7a5230), false); d.person(9.8, 1.2, 1.2, -1.0, hex(0x2f7f86), false);
                if v == 0 { for i in 0..220u32 { let q = (t * 1.3 + h(i, 1)).fract(); let x = h(i, 2) * 18.0 - q * 1.4; let y = 9.5 - q * 9.5; d.linje((x, y), (x + 0.05, y + 0.34), 0.018, hex(0xc8d4dc)); } }
                if v == 1 { for i in 0..n { self.stat(&mut d, i); } } if v == 2 { d.gpu(3, n); }
                let bl = brus(t * 2.2, 12); if v > 0 && bl > 0.93 && brus(t * 0.31, 13) > 0.5 { d.ruta(8.0, 6.0, 40.0, 30.0, 0.0, hex(0xdfeaff), (bl - 0.93) * 6.0, true, GLOD); } }
            4 => { d.himmel(hex(0x4f93cf), hex(0xc6deed), 0.0); d.berg(2.6, hex(0x9fb1c4)); self.rita_stenar(&mut d); let y = |s: &Sc, x: f32| if s.v == 0 { 3.4 + 0.1 * (x * 1.4 - t * 1.5).sin() } else { s.yta_vid(x) + 0.03 * (x * 2.1 + t * 1.6).sin() + 0.02 * (x * 5.0 - t * 2.3).sin() };
                for i in 0..160 { let (a, b) = (i as f32 * 0.1, i as f32 * 0.1 + 0.1); let (ya, yb) = (y(self, a), y(self, b)); let (u, n) = (hex(0x3f8fc4), hex(0x123a5e)); d.fyr([(a, 0.0), (b, 0.0), (b, yb), (a, ya)], [(n, 0.97), (n, 0.97), (u, 0.8), (u, 0.8)], false);
                    if v > 0 { let lut = ((yb - ya) * 6.0).clamp(-1.0, 1.0); d.linje((a, ya - 0.05), (b, yb - 0.05), 0.09 + lut.abs() * 0.06, bl(hex(0x8cc8e6), hex(0xffffff), 0.3 + lut)); for j in 1..4 { let f = j as f32; let g = 0.5 + 0.5 * (a * (1.3 + f * 0.4) + t * (0.5 + f * 0.2) + f * 2.0).sin(); d.linje((a, ya - f * 0.7), (b, yb - f * 0.7), 0.035 * g, hex(0x6fb6dc)); } } else { d.linje((a, ya), (b, yb), 0.05, hex(0xdff0f8)); } } self.rita_pk(&mut d); }
            5 => { d.himmel(hex(0x2c333c), hex(0x6d7682), 2.0); if v > 0 { for m in 0..34u32 { let x = ((h(m, 1) * 24.0 + t * 1.1) % 24.0) - 4.0; d.ruta(x, 8.7 - h(m, 2) * 1.5, 3.8, 1.8, 0.0, bl(hex(0x2c333c), hex(0x56616d), h(m, 3)), 0.8, false, PUFF); } }
                for k in 0..2 { let k = k as f32; for i in 0..80 { let g = |x: f32| vag(x + 5.0 - k * 2.0, t * 0.8) * 0.6 + 1.9 - k * 0.45; let (a, b) = (i as f32 * 0.2, i as f32 * 0.2 + 0.2); d.yta(&[(a, 0.0), (b, 0.0), (b, g(b)), (a, g(a))], bl(hex(0x33434f), hex(0x26343f), k)); } }
                self.rita_skepp(&mut d);
                for i in 0..160 { let (a, b) = (i as f32 * 0.1, i as f32 * 0.1 + 0.1); let (ya, yb) = (vag(a, t) - 0.12, vag(b, t) - 0.12); let (u, n) = (hex(0x2f5468), hex(0x0f1f2a)); d.fyr([(a, 0.0), (b, 0.0), (b, yb), (a, ya)], [(n, 1.0), (n, 1.0), (u, if v > 0 { 0.88 } else { 1.0 }), (u, if v > 0 { 0.88 } else { 1.0 })], false); if v > 0 { let s = ((ya - 2.75) * 1.3).clamp(0.0, 1.0); d.linje((a, ya), (b, yb), 0.03 + s * 0.13, bl(hex(0x5d8698), hex(0xf2f8f8), s)); } }
                self.rita_pk(&mut d); if v == 0 { for i in 0..200u32 { let q = (t * 1.3 + h(i, 1)).fract(); let x = h(i, 2) * 18.0 - q * 1.4; d.linje((x, 9.5 - q * 9.5), (x + 0.05, 9.84 - q * 9.5), 0.018, hex(0xc8d4dc)); } } else { d.gpu(3, n.min(6000)); } }
            6 => { d.himmel(hex(0x5a9bd4), hex(0xd4e5ef), 1.6); d.berg(1.6, hex(0xa9b6c6)); d.mark(hex(0xc0a878), 1.6); self.tyg.rita(&mut d, v, t); d.person(1.9, 0.8, 1.3, 1.0, hex(0x2f7f86), true); }
            7 => { d.himmel(hex(0x2a2850), hex(0xc77a5c), 1.4); d.mark(hex(0x8a664c), 1.4); let sten = hex(0x8f7a62); for r in 0..14 { for k in 0..9 { let y = r as f32 * 0.55 + 0.6; let x = k as f32 * 0.95 - if r % 2 == 0 { 0.0 } else { 0.45 }; if x > 6.4 { continue; } let c = bl(sten, hex(0x6e5c4a), h((r * 20 + k) as u32, 3)); d.yta(&[(x, y), (x + 0.91, y), (x + 0.91, y + 0.51), (x, y + 0.51)], c); } }
                if v == 0 { let y = 6.0 - (t * 0.8) % 4.4; d.linje((9.0, 9.0), (9.0, y + 1.0), 0.07, hex(0x6a5232)); self.rita_korg(&mut d, (9.0, y), 0.0); } else { self.rita_rep(&mut d); } }
            8 => { d.himmel(hex(0x5a9bd4), hex(0xd4e5ef), 1.2); d.berg(1.2, hex(0xa9b6c6)); d.mark(hex(0xc4a676), 1.2); d.person(1.7, 1.1, 1.2, 1.0, hex(0x7a5230), true); for i in 0..self.f.kr.len() { let p = self.f.horn(self.f.kr[i]); d.kont(&p, bl(hex(0xb39a78), hex(0x8f7758), h(i as u32, 4))); } self.rita_stenar(&mut d); self.rita_pk(&mut d); }
            _ => { d.himmel(hex(0x39345c), hex(0x8a6a70), 1.2); d.mark(hex(0x9a7656), 1.2); let c = hex(0xc8b088); d.kont(&[(1.0, 1.2), (5.4, 1.2), (5.4, 9.2), (1.0, 9.2)], c); d.kont(&[(3.5, 5.2), (5.0, 5.2), (5.0, 7.4), (3.5, 7.4)], hex(0x2a1f1a)); d.kont(&[(3.3, 4.95), (6.2, 4.95), (6.2, 5.2), (3.3, 5.2)], hex(0xe0cfa4)); self.rita_docka(&mut d); self.rita_pk(&mut d); d.person(12.6, 1.0, 1.2, -1.0, hex(0x7a5230), true); }
        }
        self.d = d;
    }
    fn rita_pk(&self, d: &mut Duk) { for p in &self.pk { let q = p.t / p.l; match p.s { DROPPE => { let f = p.vx.hypot(p.vy); let k = 1.0 + f * 0.16; d.ruta(p.x, p.y, p.r * 2.4, p.r * 2.4 * k, p.vy.atan2(p.vx) - 1.5708, hex(0xe4f3fb), 0.9, false, STRECK); } DAMM => { let r = p.r * (1.0 + 3.6 * q.sqrt()); d.ruta(p.x, p.y, r * 2.0, r * 1.7, 0.0, hex(0xfff0d2), 0.6 * (1.0 - q) * (q * 12.0).min(1.0), false, PUFF); } _ => d.ruta(p.x, p.y, p.r * 3.0, p.r * 2.2, 0.0, hex(0xffffff), 0.8 * (1.0 - q), false, GLOD) } } }
    fn rita_stenar(&self, d: &mut Duk) { for (i, b) in self.f.st.iter().enumerate() { let (p, _, r) = self.f.lage(*b); let a0 = self.f.vinkel(*b); let q: Vec<F2> = (0..8).map(|j| { let a = a0 + j as f32 * 0.7854; let k = r * (0.86 + 0.24 * h(i as u32 * 9 + j, 6)); (p.0 + a.cos() * k, p.1 + a.sin() * k) }).collect(); d.kont(&q, hex(0x8a8378)); d.ruta(p.0 - r * 0.25, p.1 + r * 0.3, r, r * 0.8, 0.0, hex(0xffffff), 0.25, false, GLOD); } }
    fn rita_korg(&self, d: &mut Duk, m: F2, a: f32) { let (s, c) = a.sin_cos(); let q = |x: f32, y: f32| (m.0 + x * c - y * s, m.1 + x * s + y * c); d.linje(q(-0.6, 0.35), q(0.0, 1.55), 0.05, hex(0x6a5232)); d.linje(q(0.6, 0.35), q(0.0, 1.55), 0.05, hex(0x6a5232)); d.kont(&[q(-0.24, 0.1), q(0.24, 0.1), q(0.15, 0.85), q(-0.15, 0.85)], hex(0xa04030)); let hv = q(0.0, 1.08); d.skiva(hv, 0.24, 0.25, KANT); d.skiva(hv, 0.2, 0.21, hex(0xc99a72)); d.kont(&[q(-0.45, -0.4), q(0.45, -0.4), q(0.62, 0.35), q(-0.62, 0.35)], hex(0xb98a4c)); for j in 0..3 { let y = -0.2 + j as f32 * 0.2; d.linje(q(-0.5 - j as f32 * 0.045, y), q(0.5 + j as f32 * 0.045, y), 0.03, hex(0x7e5a2c)); } }
    fn rita_rep(&self, d: &mut Duk) { let kedja = self.v == 2; let n = self.f.kr.len(); for i in 0..n - 1 { let (a, b) = self.f.andar(self.f.kr[i], 0.2); if kedja { d.kapsel(a, b, 0.09, hex(0x8a8f96)); } else { d.linje(a, b, 0.1, KANT); d.skiva(a, 0.05, 0.05, KANT); d.linje(a, b, 0.065, hex(0xb08a52)); } } let k = self.f.kr[n - 1]; let (p, _, _) = self.f.lage(k); self.rita_korg(d, p, self.f.vinkel(k)); }
    fn rita_docka(&self, d: &mut Duk) { let c = [hex(0xe9e2d0), hex(0xc99a72), hex(0xe9e2d0), hex(0xe9e2d0), hex(0xc99a72), hex(0xc99a72), hex(0xe9e2d0), hex(0xe9e2d0), hex(0xc99a72), hex(0xc99a72)]; if self.v == 0 { let q = (self.nasta.min(0.0).abs()).min(1.2); let y = (5.3 - 4.9 * q * q).max(1.2); d.person(5.6, y, 1.2, 1.0, c[0], false); return; }
        for i in [2, 4, 6, 8, 9, 7, 0, 3, 5] { let b = self.f.kr[i]; let (a, e) = self.f.andar(b, fysik::DEL[i].2); d.kapsel(a, e, fysik::DEL[i].3 * 2.0, c[i]); } let (p, _, _) = self.f.lage(self.f.kr[1]); d.skiva(p, 0.3, 0.3, KANT); d.skiva(p, 0.255, 0.255, c[1]); let a = self.f.vinkel(self.f.kr[1]); let har: Vec<F2> = (0..8).map(|i| { let b = a + 0.5 + i as f32 * 0.37; (p.0 + b.cos() * 0.27, p.1 + b.sin() * 0.27) }).collect(); d.yta(&har, hex(0x3a2a1e)); }
    fn rita_skepp(&self, d: &mut Duk) { let ritade: usize = if self.brott { 2 } else { 2 };
        let st = |b, p: &[F2]| -> Vec<F2> { let (m, _, _) = self.f.lage(b); let (s, c) = if self.v == 0 { (0.0, 1.0) } else { self.f.vinkel(b).sin_cos() }; p.iter().map(|q| (m.0 + q.0 * c - q.1 * s, m.1 + q.0 * s + q.1 * c)).collect() };
        let (bog, akt) = (self.f.kr[0], self.f.kr[1]); let tra = hex(0x8a5a34); let w = brus(self.t * 1.4, 3) * 0.5;
        if !self.f.fallen { let m = st(bog, &[(-0.75, 0.6), (-0.6, 0.6), (-0.65, 5.2), (-0.72, 5.2)]); d.kont(&m, hex(0x5e4026)); let mut s = vec![]; for i in 0..=8 { let q = i as f32 / 8.0; s.push((-2.3 + 3.2 * q, 4.7)); } for i in 0..=8 { let q = 1.0 - i as f32 / 8.0; s.push((-2.2 + 3.0 * q + 0.35 + w, 1.9 - (q * 3.14).sin() * (0.25 + w * 0.5))); } if self.v > 0 { let a = st(bog, &s); let nn = a.len(); for i in 0..8 { let g = 0.75 + 0.25 * ((i as f32 * 0.9 + self.t * 5.0).sin() * 0.5 + 0.5); d.yta(&[a[i], a[i + 1], a[nn - 2 - i], a[nn - 1 - i]], bl(hex(0x9a927e), hex(0xf0e6cc), g)); } for i in 0..nn { d.linje(a[i], a[(i + 1) % nn], 0.05, KANT); } } else { d.kont(&st(bog, &[(-2.3, 4.7), (0.9, 4.7), (0.8, 1.9), (-2.2, 1.9)]), hex(0xe9dfc4)); } }
        d.kont(&st(akt, &[(-1.6, 0.75), (-2.0, 1.7), (-1.75, 1.75), (-1.2, 0.6)]), hex(0x7a4e2c)); d.kont(&st(akt, &[(-1.3, -0.55), (1.35, -0.6), (1.35, 0.5), (-1.7, 0.8)]), tra); d.kont(&st(bog, &[(-1.75, -0.6), (1.5, -0.5), (2.5, 0.95), (-1.75, 0.5)]), tra);
        for y in [-0.2f32, 0.15] { let a = st(bog, &[(-1.7, y), (1.9, y + 0.1)]); d.linje(a[0], a[1], 0.03, hex(0x4e321c)); let a = st(akt, &[(-1.45, y), (1.3, y)]); d.linje(a[0], a[1], 0.03, hex(0x4e321c)); } for i in ritade..self.f.kr.len() { d.kont(&self.f.horn(self.f.kr[i]), bl(tra, hex(0xb07a48), h(i as u32, 8))); } }
    /// partiklar utan minne: läget räknas ur numret och tiden. Samma formler står i grafikkortets skuggare (gen/sidor.rs)
    fn stat(&self, d: &mut Duk, i: u32) { let t = self.t; let (a, b, c, e) = (h(i, 1), h(i, 2), h(i, 3), h(i, 4));
        match self.e {
            0 => { let q = (t * (0.03 + 0.04 * a) + b).fract(); let y = 1.3 + q * 7.7; let x = 8.0 + (c - 0.5) * (3.6 - q * 1.6) + (t * 0.4 + e * 40.0).sin() * 0.3 + q * 0.4; let bl = (0.5 + 0.5 * (t * (1.5 + 3.0 * a) + e * 60.0).sin()).powi(6); let s = 0.05 + 0.32 * bl * a; d.ruta(x, y, s, s, 0.0, hex(0xfff3c8), (0.25 + 0.75 * bl) * (q * 8.0).min(1.0) * ((1.0 - q) * 5.0).min(1.0), true, if a > 0.55 { GLIMT } else { GLOD }); }
            1 => { let lv = 0.8 + 0.6 * a; let q = (t / lv + b).fract(); let vi = (t * 0.9 + q * 1.4).sin() * 0.35 + (t * 2.3 + q * 3.0).sin() * 0.15;
                if i % 12 == 0 { let q = (t / 3.4 + b).fract(); let x = 8.0 + (c - 0.5) * 0.6 + (t * 0.5 + e * 6.0).sin() * 0.3 * q + q * q * 1.6; let r = 0.5 + 2.2 * q; d.ruta(x, 3.0 + q * 5.6, r, r, 0.0, bl(hex(0x4a3a38), hex(0x5e6070), q), 0.2 * (1.0 - q) * (q * 6.0).min(1.0), false, PUFF); }
                else if i % 7 == 0 { let q = (t / (1.6 + a) + b).fract(); let x = 8.0 + (c - 0.5) * 0.9 + (t * 3.0 + e * 50.0).sin() * 0.35 * q + vi * q * 2.0; d.ruta(x, 1.7 + q * (3.0 + 3.0 * e), 0.09, 0.09, 0.0, hex(0xffb044), (1.0 - q) * (0.6 + 0.4 * (t * 30.0 + e * 90.0).sin()), true, GLOD); }
                else { let x = 8.0 + (c - 0.5) * 1.5 * (1.0 - q * 0.75) + vi * q + (t * 6.0 + e * 40.0).sin() * 0.07 * q; let r = (0.75 * (1.0 - q).powf(0.7) + 0.08) * (0.7 + 0.6 * e); let k = if q < 0.35 { bl(hex(0xffe9a0), hex(0xff9a28), q / 0.35) } else { bl(hex(0xff9a28), hex(0xa0200c), (q - 0.35) / 0.65) }; let tat = (190.0 / self.n as f32).clamp(0.05, 1.0); d.ruta(x, 1.55 + q * (1.9 + 1.0 * a) * (1.15 - (c - 0.5).abs()), r, r * 1.7, -vi * 0.5, k, 0.42 * (1.0 - q) * (q * 9.0).min(1.0) * tat * 1.7, true, LAGA); let l = d.p.len(); d.p[l - 2] = d.p[l - 4].max(d.p[l - 5]) * 0.8; } }
            2 => { let q = (t / (6.0 + 2.0 * a) + b).fract(); let x = 8.15 + (c - 0.5) * 0.5 + q * q * 4.2 + ((t * 0.6 + e * 6.0).sin() * 0.45 + (t * 0.23 + q * 4.0).sin() * 0.4) * q; let r = 0.45 + 2.0 * q; let tat = (260.0 / self.n as f32).clamp(0.06, 1.0); d.ruta(x, 2.55 + q * 5.6, r, r * 0.92, 0.0, bl(hex(0x8d8882), hex(0xe2e0dc), q + (e - 0.5) * 0.3), 0.5 * (1.0 - q) * (q * 10.0).min(1.0) * tat, false, PUFF); }
            _ => { let z = 0.35 + 0.65 * a; let mark = 0.3 + (1.0 - z) * 2.6; let q = (t * (1.1 + 0.5 * z) + b).fract(); let vi = 0.16 + 0.05 * (t * 0.6).sin(); if i % 5 == 0 { let x = c * 16.0; let y = 0.2 + e * 2.0; let q = (t * 2.4 + b).fract(); d.ruta(x, y, 0.12 + q * 0.5, 0.04 + q * 0.14, 0.0, hex(0xdceaf2), 0.5 * (1.0 - q), false, GLOD); } else { let y = 9.6 - q * (9.6 - mark); let x = c * 19.0 - 0.5 - (9.6 - y) * vi; d.ruta(x, y, 0.035 * z, 0.95 * z, -vi, hex(0xd6e4ee), 0.42 * z, false, STRECK); } }
        } }
}
// två samlingar ur samma källa: utan `tva` det första galleriet (med Rapier), med `tva` Effekter 2 (utan fysikmotorn, så att sidorna blir små)
#[cfg(not(feature = "tva"))] type Scen = Sc; #[cfg(feature = "tva")] type Scen = tva::Tva;
static mut S: Option<Scen> = None;
fn sc() -> &'static mut Scen { unsafe { S.as_mut().unwrap() } }
#[no_mangle] pub extern "C" fn starta(e: u32, v: u32, n: u32) { unsafe { S = Some(Scen::ny(e, v, n)); } }
#[no_mangle] pub extern "C" fn antal(n: u32) { sc().n = n; }
#[no_mangle] pub extern "C" fn mus(x: f32, y: f32, ner: u32) { let s = sc(); s.mus = (x, y); if ner > 0 && !s.ner { s.klick = true; } s.ner = ner > 0; }
#[no_mangle] pub extern "C" fn steg(dt: f32) { let s = sc(); let mut k = dt.min(0.05); while k > 1e-4 { let d = k.min(1.0 / 60.0); s.steg(d); k -= d; } }
#[no_mangle] pub extern "C" fn rita() { sc().rita(); }
#[no_mangle] pub extern "C" fn tid() -> f32 { sc().t }
#[no_mangle] pub extern "C" fn tp() -> *const f32 { sc().d.t.as_ptr() }
#[no_mangle] pub extern "C" fn tn() -> usize { sc().d.t.len() }
#[no_mangle] pub extern "C" fn pp() -> *const f32 { sc().d.p.as_ptr() }
#[no_mangle] pub extern "C" fn pn() -> usize { sc().d.p.len() }
#[no_mangle] pub extern "C" fn op() -> *const u32 { sc().d.o.as_ptr() }
#[no_mangle] pub extern "C" fn on() -> usize { sc().d.o.len() }
#[no_mangle] pub extern "C" fn up() -> *const f32 { sc().d.u.as_ptr() }
#[no_mangle] pub extern "C" fn un() -> usize { sc().d.u.len() }
/// alla sexton, alla versioner: inget blir oändligt, och processorn hinner långt under en bild
#[cfg(test)] mod prov2 { use super::*; #[test] fn alla() { for e in 0..16 { for v in 0..3 { let mut s = tva::Tva::ny(e, v, 1000); let (mut tung, mut sum) = (0.0f64, 0.0); for i in 0..1100 { if i == 500 { s.klick = true; s.mus = (6.0, 3.0); } let a = std::time::Instant::now(); s.steg(1.0 / 60.0); s.rita(); let b = a.elapsed().as_secs_f64() * 1e3; sum += b; tung = b.max(tung); assert!(s.d.t.iter().chain(&s.d.p).chain(&s.d.u).all(|x| x.is_finite() && x.abs() < 500.0), "{e} {v} bild {i}"); } println!("{e:2} v{v}: {:.3} ms i snitt, {tung:.2} som mest, {} trianglar, {} rutor", sum / 1100.0, s.d.t.len() / 18, s.d.p.len() / 10); } } } }
#[cfg(test)] mod prov { use super::*;
    #[test] fn alla() { for e in 0..10 { for v in 0..3 { let mut s = Sc::ny(e, v, 2000); let t = std::time::Instant::now(); for i in 0..1200 { if i % 200 == 199 { s.klick = true; } s.steg(1.0 / 60.0); s.rita(); for f in s.d.t.iter().chain(&s.d.p) { assert!(f.is_finite(), "effekt {e} version {v} bild {i}"); } } println!("{e} v{v}: {:.2} ms per bild, {} trianglar, {} rutor", t.elapsed().as_secs_f32() / 1.2, s.d.t.len() / 18, s.d.p.len() / 10); } } } }
#[cfg(test)] #[test] fn dockan() { let mut s = Sc::ny(9, 1, 0); for i in 0..330 { let t = std::time::Instant::now(); s.steg(1.0 / 60.0); if i % 25 == 0 { let v: Vec<String> = [0usize, 1, 8, 9].iter().map(|k| { let l = s.f.lage(s.f.kr[*k]); format!("{:.1},{:.1} v{:.0}", l.0 .0, l.0 .1, l.1 .0.hypot(l.1 .1)) }).collect(); println!("{i}: {} {:.2} ms", v.join(" | "), t.elapsed().as_secs_f32() * 1e3); } } }
