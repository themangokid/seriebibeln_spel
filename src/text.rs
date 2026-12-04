//! Textmätning med riktiga teckenbredder (genererade från typsnittet) och radbrytning.
mod gen { include!("gen/bredder.rs"); }
mod glyf { include!("gen/glyfer.rs"); }

/// Bibeltext som former: en rad ritas med bokstävernas konturer (`<use>` av glyfer som sidan definierar en gång),
/// så att den ser exakt likadan ut och har exakt den uppmätta bredden i alla visare, även utan typsnittet.
/// `mitten`: x är radens mitt. `kursiv`: lutad 12° (samma bredd). None om något tecken saknar kontur.
pub fn kontur_rad(rad: &str, x: f32, y: f32, fs: f32, mitten: bool, kursiv: bool) -> Option<String> {
    let mut delar = String::new();
    let mut cum: u32 = 0;
    for c in rad.chars() {
        let i = glyf::GLYFER.binary_search_by(|(k, _, _)| k.cmp(&c)).ok()?;
        let (_, adv, d) = glyf::GLYFER[i];
        if !d.is_empty() { delar.push_str(&format!(r##"<use href="#q{:x}" x="{cum}"/>"##, c as u32)); }
        cum += adv as u32;
    }
    let s = fs / 1000.0;
    let x0 = if mitten { x - cum as f32 * s / 2.0 } else { x };
    Some(format!(r#"<g transform="translate({} {}) scale({}){}">{delar}</g>"#, crate::svg::N(x0), crate::svg::N(y), (s * 100000.0).round() / 100000.0, if kursiv { " skewX(-12)" } else { "" }))
}

/// Definitionerna för de glyfer som sidan använder (läggs i sidans <defs>).
pub fn glyf_defs(svg: &str) -> String {
    let mut ids: Vec<u32> = svg.match_indices("href=\"#q").filter_map(|(i, _)| { let r = &svg[i + 8..]; u32::from_str_radix(&r[..r.find('"')?], 16).ok() }).collect();
    ids.sort(); ids.dedup();
    let mut ut = String::new();
    for id in ids { if let Some(c) = char::from_u32(id) { if let Ok(i) = glyf::GLYFER.binary_search_by(|(k, _, _)| k.cmp(&c)) { ut.push_str(&format!(r#"<path id="q{:x}" d="{}"/>"#, id, glyf::GLYFER[i].2)); } } }
    ut
}
/// Alla glyfers definitioner (för spelet, som ritar text i varje bild och definierar bokstäverna en gång).
pub fn alla_glyf_defs() -> String { glyf::GLYFER.iter().filter(|g| !g.2.is_empty()).map(|(c, _, d)| format!(r#"<path id="q{:x}" d="{}"/>"#, *c as u32, d)).collect() }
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
