//! Förankrat i världen: allt som syns i bakgrunden räknas fram ur världens koordinater, aldrig ur kamerans.
//! Kameran väljer bara *vilka* som syns. Då ger projektionen (v3::Kamera::proj) rätt parallax av sig själv:
//! nära saker glider fort, avlägsna långsamt. Ett mönster fäst vid skärmen ger "duschdörrseffekten"
//! (shower door effect, NPR-litteraturen): figurerna glider över en yta som rör sig fel.
//! Provet längst ned kontrollerar regeln: samma ställe i världen ger samma saker var kameran än står.
use crate::v3::{v3, Kamera, V3};

/// hash av en cell → slumptal (KLAD:s mix64, samma som penseln)
pub fn hash(a: i64, b: i64, salt: u64) -> u64 {
    let mut z = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ salt.wrapping_mul(0x1656_67B1_9E37_79F9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31)
}
pub struct Tal(pub u64);
impl Tal { pub fn f(&mut self) -> f32 { self.0 = hash(self.0 as i64, 7, 3); (self.0 >> 40) as f32 / (1u64 << 24) as f32 } pub fn m(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() } }

/// rutnät i världens x: punkterna x0, x0+steg, … som täcker [a, b] (samma punkter oavsett var a ligger)
pub fn rutnat(a: f32, b: f32, steg: f32) -> impl Iterator<Item = f32> {
    let i0 = (a / steg).floor() as i64; let i1 = (b / steg).ceil() as i64;
    (i0..=i1).map(move |i| i as f32 * steg)
}

// ---------------- markens drag ----------------
/// djupband i världens z (fasta, inte relativa kameran): (z nära, z fjärran, cellstorlek m)
pub const BAND: &[(f32, f32, f32)] = &[(9.0, -4.0, 1.0), (-4.0, -16.0, 2.0), (-16.0, -40.0, 4.0), (-40.0, -100.0, 8.0), (-100.0, -260.0, 16.0)];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Markdrag { pub pos: V3, pub slag: u8, pub storlek: f32, pub vrid: f32 }
/// markens små drag (sten, strå, spricka) i synfältet, z inom [z_min, z_max]; tätheten följer cellstorleken
/// så att det blir ungefär lika många per skärmyta nära som långt bort. `salt` skiljer platserna åt.
pub fn markdrag(k: &Kamera, z_min: f32, z_max: f32, salt: u64, per_cell: f32) -> Vec<Markdrag> {
    let mut ut = vec![];
    for (bi, &(zn, zf, cell)) in BAND.iter().enumerate() {
        let (zn, zf) = (zn.min(z_max), zf.max(z_min));
        if zn <= zf { continue; }
        let d_fjarr = k.djup(v3(0.0, 0.0, zf)); if d_fjarr <= 0.3 { continue; }
        let halv = k.synligt(d_fjarr) / 2.0 + cell * 2.0;
        let (ix0, ix1) = (((k.pos.x - halv) / cell).floor() as i64, ((k.pos.x + halv) / cell).ceil() as i64);
        let (iz0, iz1) = ((zf / cell).floor() as i64, (zn / cell).ceil() as i64);
        for iz in iz0..iz1 { for ix in ix0..ix1 {
            let mut t = Tal(hash(ix, iz, salt ^ (bi as u64 * 0x51ED)));
            let n = (per_cell + t.f()) as usize;
            for _ in 0..n {
                let p = v3((ix as f32 + t.f()) * cell, 0.0, (iz as f32 + t.f()) * cell);
                if p.z > zn || p.z <= zf { continue; }
                ut.push(Markdrag { pos: p, slag: (t.f() * 3.0) as u8, storlek: t.m(0.6, 1.4), vrid: t.m(-1.0, 1.0) });
            }
        } }
    }
    ut
}

// ---------------- markens fläckar ----------------
/// stora ljusare och mörkare fläckar på marken (som en målare blockar in en åker): en eller ingen per cell om
/// 18 m (nära) eller 40 m (långt bort). (mitt, radie i x, radie i z, ljus?) i världen.
pub fn flackar(k: &Kamera, z_min: f32, z_max: f32, salt: u64) -> Vec<(V3, f32, f32, bool)> {
    let mut ut = vec![];
    for (bi, &(zn, zf, cell)) in [(9.0f32, -30.0f32, 18.0f32), (-30.0, -260.0, 40.0)].iter().enumerate() {
        let (zn, zf) = (zn.min(z_max), zf.max(z_min)); if zn <= zf { continue; }
        let d = k.djup(v3(0.0, 0.0, zf)); if d <= 0.3 { continue; }
        let halv = k.synligt(d) / 2.0 + cell * 2.0;
        for iz in (zf / cell).floor() as i64..(zn / cell).ceil() as i64 { for ix in ((k.pos.x - halv) / cell).floor() as i64..((k.pos.x + halv) / cell).ceil() as i64 {
            let mut t = Tal(hash(ix, iz, salt ^ 0xF1AC ^ bi as u64));
            if t.f() < 0.35 { continue; }
            let p = v3((ix as f32 + t.f()) * cell, 0.0, (iz as f32 + t.f()) * cell);
            if p.z > zn || p.z <= zf { continue; }
            ut.push((p, cell * t.m(0.25, 0.5), cell * t.m(0.12, 0.25), t.f() < 0.5));
        } }
    }
    ut
}

// ---------------- moln ----------------
/// molnen ligger i världen och driver med vinden; mönstret upprepas var L:e meter (L större än synfältet
/// på molnens avstånd, så att ett moln aldrig byter plats i bild). (variant, läge, sträckning x, y)
pub const MOLN_L: f32 = 900.0;
pub fn moln(k: &Kamera, tid: f32, storm: f32) -> Vec<(usize, V3, f32, f32)> {
    let mut ut = vec![];
    for i in 0..14u64 {
        let mut t = Tal(hash(i as i64, 0, 0x4D01));
        let (avst, fart) = (t.m(230.0, 430.0), t.m(0.25, 0.9) * (1.0 + storm * 4.0));
        let (x0, y) = (t.m(0.0, MOLN_L), t.m(20.0, 55.0));
        let (bx, by) = (t.m(0.7, 1.5), t.m(0.6, 1.1));
        // världens x: startläge + vind·tid; av upprepningarna väljs den närmast kameran
        let x = x0 + tid * fart;
        let x = x + ((k.pos.x - x) / MOLN_L).round() * MOLN_L;
        ut.push(((i % 8) as usize, v3(x, y, -avst), bx, by));
    }
    ut
}

// ---------------- berg ----------------
pub const BERG_STEG: f32 = 15.0;
/// bergens kontur: höjden i fasta världspunkter (rutnät med steget BERG_STEG), täcker synfältet
pub fn berg(k: &Kamera, z: f32, hojd: impl Fn(f32) -> f32) -> Vec<V3> {
    let halv = k.synligt(k.djup(v3(0.0, 0.0, z))) / 2.0 + 100.0; // fast marginal: hörnen hamnar alltid utanför bild
    let mut p = vec![v3(k.pos.x - halv - BERG_STEG * 2.0, -2.0, z)];
    for x in rutnat(k.pos.x - halv, k.pos.x + halv, BERG_STEG) { p.push(v3(x, hojd(x), z)); }
    p.push(v3(k.pos.x + halv + BERG_STEG * 2.0, -2.0, z));
    p
}

/// vattnets punkter i x på ett djup: ett fast rutnät (förut följde punkterna kameran och skummet gled)
pub fn vatten_x(k: &Kamera, z: f32, n: usize) -> Vec<f32> {
    let bredd = k.synligt(k.djup(v3(0.0, 0.0, z))) * 0.6 + 4.0;
    let steg = (2.0 * bredd / n as f32).max(0.25);
    // steget avrundas till en tvåpotens av 0,25 m så att samma djup alltid ger samma rutnät
    let steg = 0.25 * 2f32.powi((steg / 0.25).log2().ceil() as i32);
    rutnat(k.pos.x - bredd, k.pos.x + bredd, steg).collect()
}

#[cfg(test)]
mod prov {
    use super::*;
    fn kam(x: f32) -> Kamera { let mut k = Kamera::ny(1200.0, 675.0); k.pos.x = x; k }
    /// det som ligger inom [a, b] i x (ett område båda kamerorna ser) ska vara samma, i vilken ordning som helst
    fn lika<T: PartialEq + std::fmt::Debug + Clone>(a: Vec<T>, b: Vec<T>, x: impl Fn(&T) -> f32, fran: f32, till: f32, vad: &str) {
        let f = |v: Vec<T>| { let mut v: Vec<T> = v.into_iter().filter(|t| x(t) > fran && x(t) < till).collect(); v.sort_by(|p, q| x(p).total_cmp(&x(q))); v };
        let (a, b) = (f(a), f(b));
        assert!(!a.is_empty(), "{vad}: inget att jämföra");
        assert_eq!(a, b, "{vad}: världen ändras när kameran flyttar sig");
    }
    #[test]
    fn markdragen_ligger_still_i_varlden() {
        for dx in [0.37f32, 3.0, 9.0] { lika(markdrag(&kam(0.0), -260.0, 9.0, 11, 0.8), markdrag(&kam(dx), -260.0, 9.0, 11, 0.8), |m| m.pos.x, dx / 2.0 - 1.0, dx / 2.0 + 1.0, "markdrag"); }
    }
    #[test]
    fn flackarna_ligger_still_i_varlden() {
        for dx in [0.37f32, 3.0, 9.0] { lika(flackar(&kam(0.0), -260.0, 9.0, 4), flackar(&kam(dx), -260.0, 9.0, 4), |m| m.0.x, dx / 2.0 - 20.0, dx / 2.0 + 20.0, "fläckar"); }
    }
    #[test]
    fn molnen_ligger_still_i_varlden() {
        for dx in [0.37f32, 5.0, 130.0] { lika(moln(&kam(0.0), 12.0, 0.0), moln(&kam(dx), 12.0, 0.0), |m| m.1.x, -150.0, 150.0, "moln"); }
    }
    #[test]
    fn bergen_ligger_still_i_varlden() {
        let h = |x: f32| (x * 0.013).sin() * 30.0 + 40.0;
        for dx in [0.37f32, 30.0, 59.0, 61.0, 200.0] { lika(berg(&kam(0.0), -420.0, h), berg(&kam(dx), -420.0, h), |p| p.x, -100.0, 100.0, "berg"); }
    }
    #[test]
    fn vattnet_ligger_still_i_varlden() {
        for dx in [0.37f32, 3.0, 40.0] { lika(vatten_x(&kam(0.0), -20.0, 30), vatten_x(&kam(dx), -20.0, 30), |x| *x, dx / 2.0 - 5.0, dx / 2.0 + 5.0, "vatten"); }
    }
    #[test]
    fn ett_moln_hoppar_inte_i_bild() {
        // följ kameran i små steg: varje molns skärmläge ändras bara lite (ingen omslagning i bild)
        let mut forra: Option<Vec<f32>> = None;
        for i in 0..400 { let k = kam(i as f32 * 0.5); let nu: Vec<f32> = moln(&k, 0.0, 0.0).iter().map(|m| k.proj(m.1).map(|p| p.0).unwrap_or(0.0)).collect();
            if let Some(f) = &forra { for (a, b) in f.iter().zip(&nu) { let syns = |x: f32| (-250.0..1450.0).contains(&x); if syns(*a) || syns(*b) { assert!((a - b).abs() < 40.0, "ett moln hoppade i bild {a} → {b}"); } } }
            forra = Some(nu); }
    }
}
