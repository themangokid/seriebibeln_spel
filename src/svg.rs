//! Små SVG-hjälpare: kompakta tal, escaping, deterministisk slump.
use std::fmt;

/// Tal med högst en decimal, utan onödiga nollor: 12.0 -> "12", 0.25 -> "0.3"
#[derive(Clone, Copy)]
pub struct N(pub f32);
impl fmt::Display for N {
    // med heltal i stället för flyttalsformatering (2026-12-08: figurerna skrivs varje bild, och talen var det dyraste);
    // samma text som förut: tiondelar avrundade, ingen nolla efter punkten
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let t = (self.0 * 10.0).round();
        if !t.is_finite() || t.abs() > 9.0e15 { let v = t / 10.0; return if v == v.trunc() { write!(f, "{}", v as i64) } else { write!(f, "{v:.1}") }; }
        let t = t as i64;
        let (neg, a) = (t < 0, t.unsigned_abs());
        let mut buf = [0u8; 24]; let mut i = buf.len();
        let (hel, dec) = (a / 10, a % 10);
        if dec != 0 { i -= 1; buf[i] = b'0' + dec as u8; i -= 1; buf[i] = b'.'; }
        let mut h = hel; loop { i -= 1; buf[i] = b'0' + (h % 10) as u8; h /= 10; if h == 0 { break; } }
        if neg { i -= 1; buf[i] = b'-'; }
        f.write_str(unsafe { std::str::from_utf8_unchecked(&buf[i..]) })
    }
}

pub fn esc(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

pub fn hash(s: &str) -> u32 {
    let mut h: u32 = 2166136261;
    for b in s.bytes() { h ^= b as u32; h = h.wrapping_mul(16777619); }
    h
}

/// Liten deterministisk slumpgenerator (samma frö => samma bild)
pub struct Slump(u32);
impl Slump {
    pub fn ny(fro: &str) -> Slump { Slump(hash(fro).max(1)) }
    pub fn f(&mut self) -> f32 {
        let mut s = self.0; s ^= s << 13; s ^= s >> 17; s ^= s << 5; self.0 = s;
        (s as f32) / (u32::MAX as f32)
    }
    pub fn val<'a, T>(&mut self, v: &'a [T]) -> &'a T { &v[((self.f() * v.len() as f32) as usize).min(v.len() - 1)] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tal() { assert_eq!(N(12.0).to_string(), "12"); assert_eq!(N(0.26).to_string(), "0.3"); assert_eq!(N(-3.04).to_string(), "-3"); }
}

#[cfg(test)]
mod n_prov { use super::N; #[test] fn som_forut() { for (x, s) in [(12.0, "12"), (0.25, "0.3"), (-0.04, "0"), (-0.05, "-0.1"), (-0.5, "-0.5"), (-12.34, "-12.3"), (1234.96, "1235"), (0.0, "0"), (-0.0, "0"), (99.95, "100")] { let v = (x * 10.0f32).round() / 10.0; let gammal = if v == v.trunc() { format!("{}", v as i64) } else { format!("{v:.1}") }; assert_eq!(N(x).to_string(), gammal, "{x}"); let _ = s; } let mut r = 1u32; for _ in 0..100000 { r ^= r << 13; r ^= r >> 17; r ^= r << 5; let x = (r as f32 / u32::MAX as f32 - 0.5) * 4000.0; let v = (x * 10.0).round() / 10.0; let gammal = if v == v.trunc() { format!("{}", v as i64) } else { format!("{v:.1}") }; assert_eq!(N(x).to_string(), gammal, "{x}"); } } }

/// Tal med högst fyra decimaler (vridningar, skalor i transformer), snabbt: samma text som format!("{:.4}") utan
/// avslutande nollor tas inte bort (samma som förut).
#[derive(Clone, Copy)]
pub struct N4(pub f32);
impl fmt::Display for N4 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let t = (self.0 as f64 * 10000.0).round();
        if !t.is_finite() || t.abs() > 9.0e15 { return write!(f, "{:.4}", self.0); }
        let t = t as i64;
        let (neg, a) = (t < 0, t.unsigned_abs());
        let mut buf = [0u8; 28]; let mut i = buf.len();
        let (hel, dec) = (a / 10000, a % 10000);
        let mut d = dec; for _ in 0..4 { i -= 1; buf[i] = b'0' + (d % 10) as u8; d /= 10; }
        i -= 1; buf[i] = b'.';
        let mut h = hel; loop { i -= 1; buf[i] = b'0' + (h % 10) as u8; h /= 10; if h == 0 { break; } }
        if neg && a != 0 { i -= 1; buf[i] = b'-'; }
        f.write_str(unsafe { std::str::from_utf8_unchecked(&buf[i..]) })
    }
}
