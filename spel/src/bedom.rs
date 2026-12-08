//! Botens omdöme om en bana (redigeraren): går flaggan att nå från start? Ytorna är marken och blockens tak; mellan två
//! ytor går man (höjdskillnad upp till 0,3 m och kant i kant) eller hoppar. Hoppen räknas med spelets egna tal: tyngden
//! 18 m/s², hopp 6,0 m/s (når 1,0 m) och ur huk 7,2 m/s (når 1,44 m), fart i luften 4,5 m/s (lite under springfarten 5,2).
//! Svaret säger vilka ytor vägen går över och det svåraste hoppet, eller var det tar stopp.

use crate::v3::V3;
use crate::varld::{self, Block};

const G: f32 = 18.0;
const HOPP: f32 = 6.0;
const HUK: f32 = 7.2;
const LUFT: f32 = 4.5;
/// marginal över kanten och för landningen
const MARGINAL: f32 = 0.05;

#[derive(Clone, Debug)]
struct Yta { x0: f32, x1: f32, z0: f32, z1: f32, y: f32, namn: String }

/// Ett hopps längd (m) när man landar `d` meter högre (d < 0: lägre), eller None om hoppet inte når så högt
fn rackvidd(v: f32, d: f32) -> Option<f32> {
    let r = v * v - 2.0 * G * (d + MARGINAL);
    if r < 0.0 { return None; }
    Some(LUFT * (v + r.sqrt()) / G)
}

/// avståndet mellan två ytor på marken (0 om de överlappar)
fn glapp(a: &Yta, b: &Yta) -> f32 {
    let dx = (b.x0 - a.x1).max(a.x0 - b.x1).max(0.0);
    let dz = (b.z0 - a.z1).max(a.z0 - b.z1).max(0.0);
    (dx * dx + dz * dz).sqrt()
}

/// hur man tar sig från a till b: 0 = gå, 1 = hopp, 2 = hopp ur huk, None = går inte
fn steg(a: &Yta, b: &Yta) -> Option<u8> {
    let d = b.y - a.y;
    let g = glapp(a, b);
    if d <= 0.3 && g <= 0.05 { return Some(0); }
    // nedåt: man kliver av kanten (eller hoppar över ett glapp)
    if d < 0.0 && g <= 0.05 { return Some(0); }
    let behov = g + 0.15;
    if rackvidd(HOPP, d).map(|r| r >= behov).unwrap_or(false) { return Some(1); }
    if rackvidd(HUK, d).map(|r| r >= behov).unwrap_or(false) { return Some(2); }
    None
}

/// blocken som ytor, med samma namn som i redigeraren (STEN-1, LADA-1 …); tak som ett annat block står på räknas inte
fn ytor(block: &[Block]) -> Vec<Yta> {
    let mut ut = vec![Yta { x0: -1e4, x1: 1e4, z0: -1e4, z1: 1e4, y: 0.0, namn: "marken".into() }];
    let mut nr = std::collections::HashMap::new();
    for b in block {
        let kod = match b.sort { varld::HUS => "HUS", varld::LADA => "LADA", varld::TRAPPA => "TRAPPSTEG", _ => "STEN" };
        let n = nr.entry(kod).or_insert(0); *n += 1;
        let y = b.c.y + b.h.y;
        let tackt = block.iter().any(|o| o.c.y - o.h.y >= y - 0.05 && o.c.y - o.h.y <= y + 0.05 && (o.c.x - b.c.x).abs() < o.h.x - b.h.x + 0.01 && (o.c.z - b.c.z).abs() < o.h.z - b.h.z + 0.01);
        if tackt { continue; }
        ut.push(Yta { x0: b.c.x - b.h.x, x1: b.c.x + b.h.x, z0: b.c.z - b.h.z, z1: b.c.z + b.h.z, y, namn: format!("{kod}-{n}") });
    }
    ut
}

/// den högsta ytan under en punkt (den man står på)
fn under(y: &[Yta], p: V3) -> usize {
    (0..y.len()).filter(|&i| p.x >= y[i].x0 - 0.05 && p.x <= y[i].x1 + 0.05 && p.z >= y[i].z0 - 0.05 && p.z <= y[i].z1 + 0.05 && y[i].y <= p.y + 0.3)
        .max_by(|&a, &b| y[a].y.total_cmp(&y[b].y)).unwrap_or(0)
}

/// omdömet
#[derive(Clone, Debug)]
pub struct Dom { pub klar: bool, pub hopp: usize, pub huk: usize, pub hogst: f32, pub text: String }
impl Dom {
    /// hur svår banan är (förslagen ordnas efter detta)
    pub fn svarighet(&self) -> f32 { self.hopp as f32 + 2.0 * self.huk as f32 + self.hogst }
}

pub fn bedom(block: &[Block], start: V3, mal: V3) -> Dom {
    let y = ytor(block);
    let (s, m) = (under(&y, start), under(&y, mal + crate::v3::v3(0.0, 0.05, 0.0)));
    if (y[m].y - mal.y).abs() > 0.3 { return Dom { klar: false, hopp: 0, huk: 0, hogst: 0.0, text: format!("Går inte: flaggan står i luften ({:.1} m över {})", mal.y - y[m].y, y[m].namn).replace('.', ",") }; }
    // billigaste vägen: gå 0, hopp 1, hopp ur huk 3 (Dijkstra; ytorna är få)
    let n = y.len();
    let mut kost = vec![u32::MAX; n]; let mut fran = vec![usize::MAX; n]; let mut hur = vec![0u8; n]; let mut klar = vec![false; n];
    kost[s] = 0;
    loop {
        let Some(i) = (0..n).filter(|&i| !klar[i] && kost[i] < u32::MAX).min_by_key(|&i| kost[i]) else { break };
        klar[i] = true;
        for j in 0..n { if j == i || klar[j] { continue; } if let Some(st) = steg(&y[i], &y[j]) { let c = kost[i] + [0, 1, 3][st as usize]; if c < kost[j] { kost[j] = c; fran[j] = i; hur[j] = st; } } }
    }
    if kost[m] < u32::MAX {
        let mut vag = vec![m]; while *vag.last().unwrap() != s { vag.push(fran[*vag.last().unwrap()]); } vag.reverse();
        let hopp = vag[1..].iter().filter(|&&i| hur[i] >= 1).count();
        let huk = vag[1..].iter().filter(|&&i| hur[i] == 2).count();
        let hogst = vag.windows(2).map(|w| y[w[1]].y - y[w[0]].y).fold(0.0, f32::max);
        let mut namn: Vec<&str> = vec![];
        for &i in &vag { let n = if y[i].namn.starts_with("TRAPPSTEG") { "trappan" } else { y[i].namn.as_str() }; if namn.last() != Some(&n) { namn.push(n); } }
        let text = format!("Klarbar: {} ({} hopp{}, högsta {:.1} m)", namn.join(" → "), hopp, if huk > 0 { format!(", {huk} ur huk") } else { String::new() }, hogst).replace('.', ",");
        return Dom { klar: true, hopp, huk, hogst, text };
    }
    // närmast målet av det man når: minst glapp och höjd kvar
    let nar = (0..n).filter(|&i| kost[i] < u32::MAX).min_by(|&a, &b| {
        let f = |i: usize| glapp(&y[i], &y[m]) + (y[m].y - y[i].y - 1.44).max(0.0) * 3.0;
        f(a).total_cmp(&f(b))
    }).unwrap_or(s);
    let (g, d) = (glapp(&y[nar], &y[m]), y[m].y - y[nar].y);
    let varfor = if d > 1.44 - MARGINAL { format!("{:.1} m högre – ett hopp ur huk når 1,4 m", d) } else { format!("glappet {:.1} m är för långt ({:.1} m högre)", g, d) };
    Dom { klar: false, hopp: 0, huk: 0, hogst: 0.0, text: format!("Går inte: {} nås inte. Närmast: {} – {}", y[m].namn, y[nar].namn, varfor.replace('.', ",")) }
}

#[cfg(test)]
mod tester {
    use super::*;
    use crate::v3::v3;
    fn b(c: [f32; 3], h: [f32; 3], sort: u8) -> Block { Block { c: v3(c[0], c[1], c[2]), h: v3(h[0], h[1], h[2]), sort } }
    #[test]
    fn hopp_ur_huk_behovs_for_taket() {
        // sten 0,9, låda 1,4, hus 2,6 (klätterbanan)
        let bl = [b([-1.5, 0.45, -3.2], [0.7, 0.45, 1.0], varld::STEN), b([1.25, 0.7, -3.4], [0.55, 0.7, 0.6], varld::LADA), b([5.0, 1.3, -5.5], [3.1, 1.3, 2.6], varld::HUS)];
        let d = bedom(&bl, v3(-5.0, 0.0, -1.0), v3(5.5, 2.6, -5.5));
        assert!(d.klar, "{}", d.text);
        assert!(d.huk >= 1, "{}", d.text);
    }
    #[test]
    fn for_hogt_gar_inte() {
        let bl = [b([5.0, 1.5, -5.5], [3.1, 1.5, 2.6], varld::HUS)];
        let d = bedom(&bl, v3(-5.0, 0.0, -1.0), v3(5.5, 3.0, -5.5));
        assert!(!d.klar);
        assert!(d.text.contains("HUS-1"), "{}", d.text);
    }
}
