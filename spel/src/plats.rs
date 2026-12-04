//! Platstabellen (design/platser.rs): vilken sorts plats texten är på, och terrängen som brus.
#[path = "../design/platser.rs"]
mod seed;
pub use seed::{PlatsTyp, PLATSER};
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

/// Platstypen som en text nämner: längsta nyckelordet som finns som hela ord (ordbörjan räcker för böjningar
/// som "stadens" när nyckeln är "staden"). None om texten inte nämner någon plats – då gäller den förra.
pub fn plats_i(text: &str) -> Option<usize> {
    let l = text.to_lowercase();
    let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut bast: Option<(usize, usize)> = None;
    for (i, p) in PLATSER.iter().enumerate() {
        for n in p.ord {
            let nw: Vec<&str> = n.split_whitespace().collect();
            // en plats är där något händer: en lägespreposition står strax före ("i synagogan", "upp på berget", "utmed sjön").
            // "från andra sidan Jordan" och "berättade om vägen" byter inte plats.
            const LAGE: &[&str] = &["i", "in", "till", "på", "vid", "utmed", "längs", "upp", "ner", "ut", "över", "genom", "utanför", "framför", "inne"];
            let traff = ord.windows(nw.len()).enumerate().any(|(s, w)| w.iter().zip(&nw).enumerate().all(|(j, (a, b))| if j + 1 == nw.len() { a.starts_with(b) && a.len() <= b.len() + 2 } else { a == b })
                && { let fore = &ord[s.saturating_sub(3)..s]; fore.iter().any(|f| LAGE.contains(f)) && !fore.last().map(|f| matches!(*f, "från" | "ur" | "om")).unwrap_or(false) });
            if traff && bast.map(|b| n.len() > b.1).unwrap_or(true) { bast = Some((i, n.len())); }
        }
    }
    bast.map(|b| b.0)
}
/// motorns färdiga byggare för en platstyp, om den finns
pub fn byggare(typ: usize) -> Option<crate::varld::Plats> {
    use crate::varld::Plats;
    match PLATSER[typ].bygge { "Strand" => Some(Plats::Strand), "Sjo" => Some(Plats::Sjo), "Gerasa" => Some(Plats::Gerasa), _ => None }
}
pub fn typ_for(p: crate::varld::Plats) -> usize {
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
