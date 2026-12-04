//! Platstabellen (design/platser.rs): vilken sorts plats texten är på, och terrängen som brus.
#[path = "../design/platser.rs"]
mod seed;
pub use seed::{PlatsTyp, PLATSER};
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

/// Platstypen som en text nämner: den plats som nämns sist ("kom in i Jerusalem och i templet" → templet:
/// målet står sist), vid samma ställe det längsta nyckelordet. Hela ord, ordbörjan räcker för böjningar.
/// None om texten inte nämner någon plats – då gäller den förra.
pub fn plats_i(text: &str) -> Option<usize> {
    let l = text.to_lowercase();
    let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut bast: Option<(usize, usize, usize)> = None; // (typ, slutposition, längd)
    for (i, p) in PLATSER.iter().enumerate() {
        for n in p.ord {
            let nw: Vec<&str> = n.split_whitespace().collect();
            // en plats är där något händer: en lägespreposition står strax före ("i synagogan", "upp på berget", "utmed sjön").
            // "från andra sidan Jordan" och "berättade om vägen" byter inte plats.
            const LAGE: &[&str] = &["i", "in", "till", "på", "vid", "utmed", "längs", "upp", "ner", "ut", "över", "genom", "utanför", "framför", "inne", "heter", "kallas"];
            let traff = ord.windows(nw.len()).enumerate().filter(|&(s, w)| w.iter().zip(&nw).enumerate().all(|(j, (a, b))| if j + 1 == nw.len() { a.starts_with(b) && a.len() <= b.len() + 2 } else { a == b })
                && { let fore = &ord[s.saturating_sub(3)..s]; LAGE.contains(&nw[0]) || fore.iter().any(|f| LAGE.contains(f)) && !fore.last().map(|f| matches!(*f, "från" | "ur" | "om")).unwrap_or(false) }).map(|(s, _)| s + nw.len()).max();
            if let Some(slut) = traff { if bast.map(|b| (slut, n.len()) > (b.1, b.2)).unwrap_or(true) { bast = Some((i, slut, n.len())); } }
        }
    }
    bast.map(|b| b.0)
}
/// motorns plats för en platstyp: en färdig byggare (Strand, Sjo, Gerasa) eller den generiska Typ(i)
pub fn byggare(typ: usize) -> Option<crate::varld::Plats> {
    use crate::varld::Plats;
    Some(match PLATSER[typ].bygge { "Strand" => Plats::Strand, "Sjo" => Plats::Sjo, "Gerasa" => Plats::Gerasa, _ => Plats::Typ(typ as u8) })
}
/// saker på en generisk plats: (sort, x, z, storlek), alltid samma för samma platstyp (frö), aldrig mitt i scenen
pub fn saker(typ: usize) -> Vec<(&'static str, f32, f32, f32)> {
    let t = &PLATSER[typ];
    let mut s = crate::v3::Slump::ny(t.namn);
    let mut ut = vec![];
    if t.saker.is_empty() { return ut; }
    let n = if t.inne { 5 } else { 14 };
    for i in 0..n {
        let sort = t.saker[i % t.saker.len()];
        let x = { let x = s.mellan(-34.0, 34.0); if x.abs() < 7.0 { x.signum() * 7.0 + x } else { x } };
        let z = if t.inne { s.mellan(-9.0, -7.0) } else if t.vatten { s.mellan(-12.0, -4.0) } else { s.mellan(-30.0, -5.0) };
        ut.push((sort, x, z, s.mellan(0.8, 1.3)));
    }
    ut
}
pub fn typ_for(p: crate::varld::Plats) -> usize {
    if let crate::varld::Plats::Typ(t) = p { return t as usize; }
    let n = format!("{p:?}");
    PLATSER.iter().position(|t| t.bygge == n).unwrap_or(0)
}
/// avlägsna bergs höjd vid världens x för lager 0 (längst bort) och 1: fraktalt Perlinbrus med typens frö
/// bruset byggs en gång per bild (`berg_brus`) och läses för varje punkt
pub fn berg_brus(typ: usize) -> Fbm<Perlin> { Fbm::<Perlin>::new(PLATSER[typ].fro).set_octaves(4) }
pub fn berg_hojd(brus: &Fbm<Perlin>, typ: usize, x: f32, lager: u32) -> f32 {
    let t = &PLATSER[typ];
    let topp = t.berg.0 * (1.0 - lager as f32 * 0.3);
    let b = brus.get([x as f64 / t.berg.1 as f64, lager as f64 * 9.7]) as f32;
    (6.0 + (b * 0.5 + 0.5) * (topp - 6.0)).clamp(0.0, topp.max(0.0))
}
