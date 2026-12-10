//! KLAD-drag: KLAD:s penseldrag och fyllningar som packade byte.
//! Samma fil packar (gen/klad_bak.rs, vid bygget) och packar upp (wasm, en gång vid start),
//! så de två sidorna kan aldrig vara oense. Inga pixlar: allt blir SVG-ytor.
//!
//! Format (alla heltal varint, koordinater zigzag-delta i halva enheter):
//!   fil    = antal motiv, motiv*
//!   motiv  = namn (längd + byte), palett (antal + rgba*), delar (antal + del*)
//!   del    = slag (0 yta, 1 band, 2 blad), färgindex, ringar/punkter …
//!   yta    = antal ringar, per ring: antal punkter, punkter (x,y)
//!   band   = antal punkter, per punkt (x, y, halv bredd i kvartsenheter)
//!   blad   = två punkter + halv bredd

pub const Q: f32 = 2.0; // koordinater i halva enheter
pub const QB: f32 = 4.0; // bredder i kvartsenheter

#[derive(Clone, Debug, PartialEq)]
pub enum Del {
    /// fylld yta: yttre ring + hål (motsatt varvriktning, fyllregel nonzero)
    Yta { farg: u8, ringar: Vec<Vec<(f32, f32)>> },
    /// avsmalnande penseldrag: punkter med halv bredd
    Band { farg: u8, pkt: Vec<(f32, f32, f32)> },
    /// ett löv: från bas till spets, halv bredd på mitten
    Blad { farg: u8, a: (f32, f32), b: (f32, f32), w: f32 },
}
impl Del { pub fn farg(&self) -> u8 { match self { Del::Yta { farg, .. } | Del::Band { farg, .. } | Del::Blad { farg, .. } => *farg } } }

#[derive(Clone, Debug, PartialEq)]
pub struct Motiv { pub namn: String, pub palett: Vec<[u8; 4]>, pub delar: Vec<Del> }

// ---------------- förenkla (för spelet: färre hörn, samma bild på avstånd) ----------------
fn dp(p: &[(f32, f32)], tol: f32) -> Vec<(f32, f32)> {
    if p.len() < 4 { return p.to_vec(); }
    let mut behall = vec![false; p.len()]; behall[0] = true; *behall.last_mut().unwrap() = true;
    let mut st = vec![(0usize, p.len() - 1)];
    while let Some((a, b)) = st.pop() {
        let (dx, dy) = (p[b].0 - p[a].0, p[b].1 - p[a].1); let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        let (mut mi, mut md) = (0, 0.0f32);
        for i in a + 1..b { let d = ((p[i].0 - p[a].0) * dy - (p[i].1 - p[a].1) * dx).abs() / l; if d > md { md = d; mi = i; } }
        if md > tol { behall[mi] = true; st.push((a, mi)); st.push((mi, b)); }
    }
    p.iter().zip(behall).filter(|x| x.1).map(|x| *x.0).collect()
}
/// ett motiv med färre hörn: ringar och drag förenklas (tolerans i motivets enhet), delar mindre än `minst` tas bort
pub fn forenkla(m: &Motiv, tol: f32, minst: f32) -> Motiv {
    let storlek = |p: &mut dyn Iterator<Item = (f32, f32)>| { let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN); for (x, y) in p { x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y); } (x1 - x0).max(y1 - y0) };
    let mut delar = vec![];
    for d in &m.delar { match d {
        Del::Yta { farg, ringar } => {
            let r: Vec<Vec<(f32, f32)>> = ringar.iter().filter(|r| storlek(&mut r.iter().copied()) >= minst).map(|r| dp(r, tol)).filter(|r| r.len() >= 3).collect();
            if !r.is_empty() { delar.push(Del::Yta { farg: *farg, ringar: r }); }
        }
        Del::Band { farg, pkt } => {
            if storlek(&mut pkt.iter().map(|p| (p.0, p.1))) < minst { continue; }
            let mut ut: Vec<(f32, f32, f32)> = vec![pkt[0]];
            for p in &pkt[1..] { let s = ut.last().unwrap(); if ((p.0 - s.0).powi(2) + (p.1 - s.1).powi(2)).sqrt() >= tol * 2.0 { ut.push(*p); } }
            if ut.len() < 2 { ut.push(*pkt.last().unwrap()); }
            delar.push(Del::Band { farg: *farg, pkt: ut });
        }
        annat => delar.push(annat.clone()),
    } }
    Motiv { namn: m.namn.clone(), palett: m.palett.clone(), delar }
}

// ---------------- packa ----------------
fn uv(ut: &mut Vec<u8>, mut v: u64) { loop { let b = (v & 0x7f) as u8; v >>= 7; if v == 0 { ut.push(b); break; } ut.push(b | 0x80); } }
fn iv(ut: &mut Vec<u8>, v: i64) { uv(ut, ((v << 1) ^ (v >> 63)) as u64); }
fn q(v: f32, s: f32) -> i64 { (v * s).round() as i64 }

pub fn packa(motiv: &[Motiv]) -> Vec<u8> {
    let mut ut = vec![];
    uv(&mut ut, motiv.len() as u64);
    for m in motiv {
        uv(&mut ut, m.namn.len() as u64); ut.extend_from_slice(m.namn.as_bytes());
        uv(&mut ut, m.palett.len() as u64); for c in &m.palett { ut.extend_from_slice(c); }
        uv(&mut ut, m.delar.len() as u64);
        let mut sist = (0i64, 0i64);
        let mut punkt = |ut: &mut Vec<u8>, x: f32, y: f32| { let (a, b) = (q(x, Q), q(y, Q)); iv(ut, a - sist.0); iv(ut, b - sist.1); sist = (a, b); };
        for d in &m.delar {
            match d {
                Del::Yta { farg, ringar } => { ut.push(0); ut.push(*farg); uv(&mut ut, ringar.len() as u64); for r in ringar { uv(&mut ut, r.len() as u64); for p in r { punkt(&mut ut, p.0, p.1); } } }
                Del::Band { farg, pkt } => { ut.push(1); ut.push(*farg); uv(&mut ut, pkt.len() as u64); for p in pkt { punkt(&mut ut, p.0, p.1); uv(&mut ut, q(p.2, QB).max(0) as u64); } }
                Del::Blad { farg, a, b, w } => { ut.push(2); ut.push(*farg); punkt(&mut ut, a.0, a.1); punkt(&mut ut, b.0, b.1); uv(&mut ut, q(*w, QB).max(0) as u64); }
            }
        }
    }
    ut
}

// ---------------- packa upp ----------------
struct Las<'a> { b: &'a [u8], i: usize }
impl Las<'_> {
    fn u(&mut self) -> u64 { let (mut v, mut s) = (0u64, 0); loop { let b = self.b[self.i]; self.i += 1; v |= ((b & 0x7f) as u64) << s; if b & 0x80 == 0 { return v; } s += 7; } }
    fn i(&mut self) -> i64 { let u = self.u(); ((u >> 1) as i64) ^ -((u & 1) as i64) }
    fn byte(&mut self) -> u8 { self.i += 1; self.b[self.i - 1] }
}

pub fn packa_upp(b: &[u8]) -> Vec<Motiv> {
    let mut l = Las { b, i: 0 };
    let n = l.u() as usize;
    let mut alla = Vec::with_capacity(n);
    for _ in 0..n {
        let nl = l.u() as usize; let namn = String::from_utf8_lossy(&b[l.i..l.i + nl]).into_owned(); l.i += nl;
        let np = l.u() as usize; let palett = (0..np).map(|_| [l.byte(), l.byte(), l.byte(), l.byte()]).collect();
        let nd = l.u() as usize;
        let mut sist = (0i64, 0i64);
        let mut delar = Vec::with_capacity(nd);
        for _ in 0..nd {
            let slag = l.byte(); let farg = l.byte();
            let mut punkt = |l: &mut Las| { sist.0 += l.i(); sist.1 += l.i(); (sist.0 as f32 / Q, sist.1 as f32 / Q) };
            delar.push(match slag {
                0 => { let nr = l.u() as usize; Del::Yta { farg, ringar: (0..nr).map(|_| { let k = l.u() as usize; (0..k).map(|_| punkt(&mut l)).collect() }).collect() } }
                1 => { let k = l.u() as usize; Del::Band { farg, pkt: (0..k).map(|_| { let p = punkt(&mut l); (p.0, p.1, l.u() as f32 / QB) }).collect() } }
                _ => { let a = punkt(&mut l); let bb = punkt(&mut l); Del::Blad { farg, a, b: bb, w: l.u() as f32 / QB } }
            });
        }
        alla.push(Motiv { namn, palett, delar });
    }
    alla
}

// ---------------- till SVG ----------------
/// tal med högst en decimal, utan onödiga nollor
fn t(v: f32) -> String { let r = (v * 10.0).round() / 10.0; if r == r.trunc() { format!("{}", r as i64) } else { format!("{r:.1}") } }

/// ett avsmalnande band som en sluten yta: vänster kant fram, höger kant tillbaka
pub fn band_kant(pkt: &[(f32, f32, f32)]) -> Vec<(f32, f32)> {
    let n = pkt.len();
    if n < 2 { return vec![]; }
    let normal = |i: usize| { let (a, b) = (pkt[i.saturating_sub(1)], pkt[(i + 1).min(n - 1)]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt().max(1e-3); (-dy / l, dx / l) };
    let mut v: Vec<(f32, f32)> = (0..n).map(|i| { let (nx, ny) = normal(i); (pkt[i].0 + nx * pkt[i].2, pkt[i].1 + ny * pkt[i].2) }).collect();
    v.extend((0..n).rev().map(|i| { let (nx, ny) = normal(i); (pkt[i].0 - nx * pkt[i].2, pkt[i].1 - ny * pkt[i].2) }));
    v
}

fn band_d(pkt: &[(f32, f32, f32)], d: &mut String) {
    if pkt.len() < 2 { if let Some(p) = pkt.first() { let r = p.2.max(0.3); d.push_str(&format!("M{} {}a{} {} 0 1 0 0.1 0z", t(p.0 - r), t(p.1), t(r), t(r))); } return; }
    let n = pkt.len();
    let normal = |i: usize| { let (a, b) = (pkt[i.saturating_sub(1)], pkt[(i + 1).min(n - 1)]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt().max(1e-3); (-dy / l, dx / l) };
    let kant: Vec<(f32, f32, f32, f32)> = (0..n).map(|i| { let (nx, ny) = normal(i); let p = pkt[i]; (p.0 + nx * p.2, p.1 + ny * p.2, p.0 - nx * p.2, p.1 - ny * p.2) }).collect();
    let (mut x, mut y) = (kant[0].0, kant[0].1);
    d.push_str(&format!("M{} {}", t(x), t(y)));
    let mut steg = |nx: f32, ny: f32, d: &mut String| { d.push_str(&format!("l{} {}", t(nx - x), t(ny - y))); x = nx; y = ny; };
    for k in &kant[1..] { steg(k.0, k.1, d); }
    // rund ände vid spetsen (halv bredd), sedan tillbaka längs andra kanten
    for k in kant.iter().rev() { steg(k.2, k.3, d); }
    d.push('z');
}

fn blad_d(a: (f32, f32), b: (f32, f32), w: f32, d: &mut String) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt().max(1e-3);
    let (nx, ny) = (-dy / l * w * 2.0, dx / l * w * 2.0); // kontrollpunkten dubbelt så långt ut ger halva bredden
    let (mx, my) = (dx / 2.0, dy / 2.0);
    d.push_str(&format!("M{} {}q{} {} {} {}q{} {} {} {}z", t(a.0), t(a.1), t(mx + nx), t(my + ny), t(dx), t(dy), t(-mx - nx), t(-my - ny), t(-dx), t(-dy)));
}

/// ett motiv som SVG-innehåll: följande delar med samma färg slås ihop till en path
pub fn motiv_svg(m: &Motiv) -> String {
    let mut ut = String::new();
    let mut i = 0;
    while i < m.delar.len() {
        let f = m.delar[i].farg();
        let mut d = String::new();
        while i < m.delar.len() && m.delar[i].farg() == f {
            match &m.delar[i] {
                Del::Yta { ringar, .. } => for r in ringar { for (j, p) in r.iter().enumerate() { d.push_str(&format!("{}{} {}", if j == 0 { "M" } else { "L" }, t(p.0), t(p.1))); } d.push('z'); },
                Del::Band { pkt, .. } => band_d(pkt, &mut d),
                Del::Blad { a, b, w, .. } => blad_d(*a, *b, *w, &mut d),
            }
            i += 1;
        }
        let c = m.palett.get(f as usize).copied().unwrap_or([0, 0, 0, 255]);
        // tonklass (alfa 1): färgen sätts av scenen varje bild (.tN i en <style>), som ett justeringslager
        if c[3] == 1 { ut.push_str(&format!(r##"<path class="t{}" d="{d}"/>"##, c[0])); continue; }
        let op = if c[3] < 250 { format!(r#" fill-opacity="{:.2}""#, c[3] as f32 / 255.0) } else { String::new() };
        ut.push_str(&format!(r##"<path fill="#{:02x}{:02x}{:02x}"{op} d="{d}"/>"##, c[0], c[1], c[2]));
    }
    ut
}

/// motivets bredd åt sidorna från fotpunkten (största |x| i alla delar, med penseldragens bredd), i motivets enheter
pub fn halv_bredd(m: &Motiv) -> f32 {
    let mut b: f32 = 0.0;
    for d in &m.delar { match d {
        Del::Yta { ringar, .. } => for r in ringar { for p in r { b = b.max(p.0.abs()); } },
        Del::Band { pkt, .. } => for p in pkt { b = b.max(p.0.abs() + p.2); },
        Del::Blad { a, b: c, w, .. } => { b = b.max(a.0.abs() + w).max(c.0.abs() + w); }
    } }
    b
}

/// alla motiv som <symbol id="namn"> för <defs>
pub fn symboler(b: &[u8]) -> String {
    packa_upp(b).iter().map(|m| format!(r#"<symbol id="{}" overflow="visible">{}</symbol>"#, m.namn, motiv_svg(m))).collect()
}

#[cfg(test)]
mod prov {
    use super::*;
    #[test]
    fn packa_och_packa_upp_ar_samma() {
        let m = vec![Motiv { namn: "kbusk0".into(), palett: vec![[10, 20, 30, 255], [1, 2, 3, 128]], delar: vec![
            Del::Yta { farg: 0, ringar: vec![vec![(0.0, 0.0), (10.5, -3.0), (4.0, -20.0)], vec![(3.0, -5.0), (4.0, -6.0), (5.0, -5.0)]] },
            Del::Band { farg: 1, pkt: vec![(1.0, 1.0, 0.25), (5.5, -2.0, 1.5), (9.0, -8.0, 0.0)] },
            Del::Blad { farg: 0, a: (-4.0, -2.0), b: (-10.0, -12.5), w: 2.25 },
        ] }];
        assert_eq!(packa_upp(&packa(&m)), m);
        let s = motiv_svg(&m[0]);
        assert!(s.contains("fill=\"#0a141e\"") && s.contains("fill-opacity"), "{s}");
    }
}
