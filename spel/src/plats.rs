//! Platstabellen (design/platser.rs): vilken sorts plats texten är på, och terrängen som brus.
#[path = "../design/platser.rs"]
mod seed;
pub use seed::{PlatsTyp, PLATSER, innevagg};
#[path = "../design/mangd.rs"]
pub mod mangd;
#[path = "../design/bokplats.rs"]
pub mod bokplats;
/// en plats ur sitt namn ("öken", "sjöstrand" …): platsens egen byggare om den har en, annars den generiska
pub fn ur_namn(namn: &str) -> crate::varld::Plats { let t = PLATSER.iter().position(|p| p.namn == namn).unwrap_or(0); byggare(t).unwrap_or(crate::varld::Plats::Typ(t as u8)) }
/// platsens namn ur tabellen (omvändningen av ur_namn); byggarna har sina tabellnamn
pub fn namn(p: crate::varld::Plats) -> &'static str {
    use crate::varld::Plats::*;
    let byggare = |b: &str| PLATSER.iter().find(|x| x.bygge == b).map(|x| x.namn).unwrap_or("?");
    match p { Typ(i) => PLATSER.get(i as usize).map(|x| x.namn).unwrap_or("?"), Strand => byggare("Strand"), Sjo => byggare("Sjo"), Gerasa => byggare("Gerasa") }
}
use noise::{Fbm, MultiFractal, NoiseFn, Perlin};

/// Platstypen som en text nämner: den plats som nämns sist ("kom in i Jerusalem och i templet" → templet:
/// målet står sist), vid samma ställe det längsta nyckelordet. Hela ord, ordbörjan räcker för böjningar.
/// None om texten inte nämner någon plats – då gäller den förra.
pub fn plats_i(text: &str) -> Option<usize> {
    // ord som bara liknar en böjning av ett platsord (mätt mot hela bibelns ordlista 2026-12-22: "sjöng" är ingen sjö, Kanaan inte Kana)
    const INTE: &[&str] = &["sjönk", "sjöng", "kanaan", "kanané", "husam", "husim", "husot", "husai", "salem", "salva", "salt", "salu", "salka", "salma", "sallu", "saliv", "salig", "salal", "salta", "salim", "vägra", "vägde", "väga", "vägda", "vägg", "vägts", "vägd", "väger", "vägas", "vägt", "förvara", "förvaras", "överge", "övergå", "överta"];
    let l = text.to_lowercase();
    let ord: Vec<&str> = l.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut bast: Option<(usize, usize, usize)> = None; // (typ, slutposition, längd)
    for (i, p) in PLATSER.iter().enumerate() {
        for n in p.ord {
            let nw: Vec<&str> = n.split_whitespace().collect();
            // en plats är där något händer: en lägespreposition står strax före ("i synagogan", "upp på berget", "utmed sjön").
            // "från andra sidan Jordan" och "berättade om vägen" byter inte plats.
            const LAGE: &[&str] = &["i", "in", "till", "på", "vid", "utmed", "längs", "upp", "ner", "ut", "över", "genom", "utanför", "framför", "inne", "fyllde", "heter", "kallas"];
            let traff = ord.windows(nw.len()).enumerate().filter(|&(s, w)| w.iter().zip(&nw).enumerate().all(|(j, (a, b))| if j + 1 == nw.len() { a.starts_with(b) && a.len() <= b.len() + 2 && !INTE.contains(a) } else { a == b })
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
/// var sakerna står: z-spannet (inne vid bakväggen, vid vatten på stranden, annars ute på marken)
/// z-spannet för en viss sort: aldrig längre bort än sortens synavstånd
pub fn sakernas_z_for(t: &PlatsTyp, sort: &str) -> (f32, f32) { if let Some(z) = crate::recept::djup(sort) { return z; } let (za, zb) = sakernas_z(t); (za.max(-crate::recept::synavstand(sort)), zb) }
pub fn sakernas_z(t: &PlatsTyp) -> (f32, f32) { if t.inne { (-9.0, -7.0) } else if t.vatten { (-12.0, -4.0) } else { (-90.0, -5.0) } }

/// saker på en generisk plats inom [x0, x1]: (sort, x, z, storlek), ur mängdtabellen (design/mangd.rs).
/// Täthet: världen delas i celler om 12 m, varje cell får sina saker ur sitt eget frö (samma ställe ser alltid
/// likadant ut, världen tar aldrig slut); aldrig mitt i scenen (|x| < 7 m). Antal: nära mitten, ur platsens frö.
/// Rad: jämnt avstånd längs bakkanten.
pub fn saker(typ: usize, x0: f32, x1: f32) -> Vec<(&'static str, f32, f32, f32)> {
    use crate::forankrat::{hash, rutnat, Tal};
    use mangd::Hur;
    const CELL: f32 = 12.0;
    let t = &PLATSER[typ];
    let mut ut = vec![];
    for (ri, r) in mangd::MANGD.iter().enumerate().filter(|r| r.1.plats == t.namn) {
        let (za, zb) = sakernas_z_for(t, r.sort);
        match r.hur {
            Hur::Tathet(_, per_ha, _) => {
                let per_cell = per_ha * CELL * (zb - za) / 10_000.0;
                for c in ((x0 / CELL).floor() as i64)..((x1 / CELL).ceil() as i64) {
                    let mut s = Tal(hash(c, typ as i64, 0x5A4E ^ ri as u64));
                    let n = (per_cell + s.f()) as usize;
                    for _ in 0..n {
                        let (x, z, st) = ((c as f32 + s.f()) * CELL, s.m(za, zb), s.m(0.8, 1.3));
                        if x.abs() >= 7.0 && x >= x0 && x < x1 { ut.push((r.sort, x, z, st)); }
                    }
                }
            }
            Hur::Antal(_, n, _) => {
                let mut s = Tal(hash(typ as i64, ri as i64, 0xA27A));
                for _ in 0..n {
                    let x = { let x = s.m(-16.0, 16.0); if x.abs() < 4.0 { x + 4.0 * x.signum() } else { x } };
                    let (z, st) = (s.m(za, zb), s.m(0.9, 1.1));
                    if x >= x0 && x < x1 { ut.push((r.sort, x, z, st)); }
                }
            }
            Hur::Rad(steg) => for x in rutnat(x0, x1, steg) { if x >= x0 && x < x1 { ut.push((r.sort, x, za, 1.0)); } },
            Hur::Fast(x, z) => if x >= x0 && x < x1 { ut.push((r.sort, x, z, 1.0)); },
        }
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
