//! Paletten (från design/palett.rs) + kvantisering i CIELAB.
#[path = "../design/palett.rs"]
mod seed;
pub use seed::{FARGORD, PALETT};

/// Hex-sträng för ett palettnamn ("rod" -> "#d93a3a"). Okänt namn => svart.
pub fn p(namn: &str) -> &'static str {
    HEX.iter().find(|(n, _)| *n == namn).map(|(_, h)| *h).unwrap_or("#26201c")
}

// Hex-strängarna byggs en gång (ingen allokering per anrop).
static HEX: std::sync::LazyLock<Vec<(&'static str, &'static str)>> = std::sync::LazyLock::new(|| {
    PALETT.iter().map(|(n, c)| (*n, &*Box::leak(format!("#{c:06x}").into_boxed_str()))).collect()
});

pub fn fargord(ord: &str) -> Option<&'static str> {
    FARGORD.iter().find(|(o, _)| *o == ord).map(|(_, n)| *n)
}

fn lab(rgb: u32) -> [f32; 3] {
    let f = |c: u32| {
        let c = c as f32 / 255.0;
        if c > 0.04045 { ((c + 0.055) / 1.055).powf(2.4) } else { c / 12.92 }
    };
    let (r, g, b) = (f(rgb >> 16 & 255), f(rgb >> 8 & 255), f(rgb & 255));
    let x = (r * 0.4124 + g * 0.3576 + b * 0.1805) / 0.95047;
    let y = r * 0.2126 + g * 0.7152 + b * 0.0722;
    let z = (r * 0.0193 + g * 0.1192 + b * 0.9505) / 1.08883;
    let t = |v: f32| if v > 0.008856 { v.cbrt() } else { 7.787 * v + 16.0 / 116.0 };
    let (x, y, z) = (t(x), t(y), t(z));
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

static LABS: std::sync::LazyLock<Vec<[f32; 3]>> = std::sync::LazyLock::new(|| PALETT.iter().map(|(_, c)| lab(*c)).collect());

/// Närmaste palettfärg (ljushet viktas lite högre så att skuggning behålls).
pub fn kvantisera(rgb: u32) -> u32 {
    let l = lab(rgb);
    let mut bast = 0;
    let mut bd = f32::MAX;
    for (i, p) in LABS.iter().enumerate() {
        let d = 1.4 * (l[0] - p[0]).powi(2) + (l[1] - p[1]).powi(2) + (l[2] - p[2]).powi(2);
        if d < bd { bd = d; bast = i; }
    }
    PALETT[bast].1
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exakt_palettfarg_ar_sig_sjalv() {
        for (_, c) in PALETT { assert_eq!(kvantisera(*c), *c); }
    }
    #[test]
    fn hex() { assert_eq!(p("rod"), "#d93a3a"); assert_eq!(fargord("blått"), Some("bla")); }
}
