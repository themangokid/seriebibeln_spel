//! Vektorer, slump och kameran (nålhålskamera som i src/scen3d.rs). Världen i meter: x åt höger, y uppåt, z mot kameran.
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v3(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v3(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, k: f32) -> V3 { v3(self.x * k, self.y * k, self.z * k) } }
impl V3 {
    pub fn len(self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
    pub fn plan(self) -> V3 { v3(self.x, 0.0, self.z) }
    pub fn norm(self) -> V3 { let l = self.len(); if l > 1e-6 { self * (1.0 / l) } else { V3::default() } }
    pub fn lerp(self, o: V3, t: f32) -> V3 { self + (o - self) * t }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn jamn(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// närmar sig målet med en tidskonstant (oberoende av bildfrekvens)
pub fn mot(v: f32, mal: f32, tau: f32, dt: f32) -> f32 { v + (mal - v) * (1.0 - (-dt / tau.max(1e-3)).exp()) }

/// Deterministisk slump (xorshift) – samma frö ger samma värld, inget brus sparas.
#[derive(Clone)]
pub struct Slump(u64);
impl Slump {
    pub fn ny(s: &str) -> Slump { let mut h: u64 = 1469598103934665603; for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(1099511628211); } Slump(h | 1) }
    pub fn u(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    pub fn f(&mut self) -> f32 { (self.u() >> 40) as f32 / (1u64 << 24) as f32 }
    pub fn mellan(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}

/// Kameran: position (x, ögonhöjd y, avstånd z), brännvidd f i px, bildens storlek och horisontens y.
#[derive(Clone, Debug)]
pub struct Kamera { pub pos: V3, pub f: f32, pub w: f32, pub h: f32, pub hor: f32, pub skak: (f32, f32) }
impl Kamera {
    pub fn ny(w: f32, h: f32) -> Kamera { Kamera { pos: v3(0.0, 1.7, 12.0), f: w * 0.95, w, h, hor: h * 0.44, skak: (0.0, 0.0) } }
    /// skärmläge och skala (px per meter) för en världspunkt; None bakom kameran
    pub fn proj(&self, p: V3) -> Option<(f32, f32, f32)> {
        let d = self.pos.z - p.z;
        if d < 0.25 { return None; }
        let s = self.f / d;
        Some((self.w / 2.0 + (p.x - self.pos.x) * s + self.skak.0, self.hor - (p.y - self.pos.y) * s + self.skak.1, s))
    }
    pub fn djup(&self, p: V3) -> f32 { self.pos.z - p.z }
    /// tillbaka från bilden: punkten på marken (y = 0) under en skärmpunkt; None ovanför horisonten
    pub fn mot_marken(&self, sx: f32, sy: f32) -> Option<V3> {
        let ner = sy - self.skak.1 - self.hor;
        if ner < 1.0 || self.pos.y <= 0.0 { return None; }
        let d = self.pos.y * self.f / ner;
        Some(v3(self.pos.x + (sx - self.skak.0 - self.w / 2.0) * d / self.f, 0.0, self.pos.z - d))
    }
    /// rutans bredd i meter på ett visst avstånd
    pub fn synligt(&self, d: f32) -> f32 { self.w * d / self.f }
}
