//! Textmätning med riktiga teckenbredder (genererade från typsnittet) och radbrytning.
mod gen { include!("gen/bredder.rs"); }
pub use gen::TYPSNITT;

pub fn bredd_em(c: char) -> f32 {
    match gen::BREDD.binary_search_by(|(k, _)| k.cmp(&c)) {
        Ok(i) => gen::BREDD[i].1 as f32 / 1000.0,
        Err(_) => gen::SNITT as f32 / 1000.0,
    }
}
pub fn bredd(t: &str, fs: f32) -> f32 { t.chars().map(bredd_em).sum::<f32>() * fs }

/// Bryter text så att ingen rad blir bredare än `max` (px). Långa ord bryts inte.
pub fn radbryt(t: &str, fs: f32, max: f32) -> Vec<String> {
    let mut rader = Vec::new();
    let mut r = String::new();
    for w in t.split_whitespace() {
        let prov = if r.is_empty() { w.to_string() } else { format!("{r} {w}") };
        if bredd(&prov, fs) > max && !r.is_empty() { rader.push(std::mem::take(&mut r)); r = w.to_string(); } else { r = prov; }
    }
    if !r.is_empty() { rader.push(r); }
    rader
}

/// Hittar bredden som ger en ungefär "rund" bubbla (inte en lång rad).
pub fn balanserad(t: &str, fs: f32, max: f32) -> Vec<String> {
    let total = bredd(t, fs);
    // bredd ≈ 2,2 × höjd ger en behaglig bubbla
    let mut mal = max.min((total * fs * 1.18 * 2.2).sqrt().max(fs * 7.0));
    loop {
        let r = radbryt(t, fs, mal);
        if r.len() <= 6 || mal >= max { return r; }
        mal = (mal * 1.2).min(max);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bryter() {
        let r = radbryt("Det var en gång en trädgård med en orm", 20.0, 120.0);
        assert!(r.len() >= 3);
        for x in &r { assert!(bredd(x, 20.0) <= 120.0 || !x.contains(' ')); }
        let tabeller_sorterade = gen::BREDD.windows(2).all(|w| w[0].0 < w[1].0);
        assert!(tabeller_sorterade);
    }
}
