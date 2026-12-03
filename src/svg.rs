//! Små SVG-hjälpare: kompakta tal, escaping, deterministisk slump.
use std::fmt;

/// Tal med högst en decimal, utan onödiga nollor: 12.0 -> "12", 0.25 -> "0.3"
#[derive(Clone, Copy)]
pub struct N(pub f32);
impl fmt::Display for N {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let v = (self.0 * 10.0).round() / 10.0;
        if v == v.trunc() { write!(f, "{}", v as i64) } else { write!(f, "{v:.1}") }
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
