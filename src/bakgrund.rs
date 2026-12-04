//! Bakgrunder: varje miljö är en lagerlista (design/miljoer.rs) som ritas bakifrån och fram.
//! Väder och tid läggs som överlägg ovanpå objekten; årstid färgar om mark och träd.
#[path = "../design/miljoer.rs"]
pub mod seed;
use crate::former::moln_svg;
use crate::palett::p;
use crate::svg::{hash, Slump, N};
use seed::{Golvtyp, Lager, Lager::*, Miljo, ARSTIDER, MILJOER, TIDER};
pub use seed::VADER;
use std::fmt::Write;
macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }

pub struct Bakgrund {
    pub svg: String, pub mark_y: f32, pub overlay: String, pub inne: bool, pub vatten_y: Option<f32>,
    /// horisont/ögonhöjd för perspektiv (y i rutan)
    /// årstidens kronfärger för trädobjekt i rutan
    pub krona: &'static [&'static str], pub kala: bool,
    pub horisont: f32,
    /// förgrundslager (ritas framför figurerna) – ger djup
    pub forgrund: String,
    /// staketet ritas mellan bakre raden (hus) och personerna, så att hus står bakom det
    pub mellan: String, pub staket_y: Option<f32>,
    /// solens (månens) sida: 1 = höger, -1 = vänster. Skuggor faller åt andra hållet.
    pub ljus: f32,
    /// möbler och föremål i bakgrunden som står på golvet: (x0, x1, topp-y, fot-y). Ingen får stå ovanpå dem.
    pub hinder: Vec<(f32, f32, f32, f32)>,
}

pub fn finns(miljo: &str) -> bool { MILJOER.iter().any(|m| m.namn == miljo) }
pub fn alla() -> impl Iterator<Item = &'static str> { MILJOER.iter().map(|m| m.namn) }

struct R<'a> { s: String, bw: f32, bh: f32, r: Slump, tid: &'a str, natt: bool, utan_sol: bool, arstid: &'a seed::Arstid, himmel: (&'static str, &'static str), mark_topp: f32, m: &'a Miljo, vader: &'a str, mellan: String, staket_y: Option<f32>, skift: f32, ljus: f32, ort: String, hinder: Vec<(f32, f32, f32, f32)> }

/// En kantig sten: oregelbunden mångkant med ljus ovansida och mörk skuggsida, tunn mörk kant (som stenikonen).
pub fn sten(s: &mut String, x: f32, y: f32, r: f32, fro: f32) {
    let mut rr = Slump::ny(&format!("sten{}", (fro * 1e6) as u32));
    let n = 7;
    let mut pts = Vec::with_capacity(n);
    for i in 0..n {
        let a = std::f32::consts::PI + i as f32 / (n - 1) as f32 * std::f32::consts::PI; // övre halvan, vänster → höger
        let k = 0.75 + rr.f() * 0.35;
        pts.push((x + a.cos() * r * k, y + a.sin() * r * 0.75 * k));
    }
    let mut d = format!("M{} {}", N(x - r), N(y));
    for q in &pts { w!(d, "L{} {}", N(q.0), N(q.1)); }
    w!(d, "L{} {}Z", N(x + r), N(y));
    w!(s, r#"<path d="{d}" fill="{}" stroke="{}" stroke-width="{}" stroke-linejoin="round"/>"#, p("gra"), p("gra_mork"), N((r * 0.12).clamp(0.8, 2.0)));
    // ljus fasett överst till vänster, skugga till höger
    let (a, b, c) = (pts[1], pts[3], (x - r * 0.1, y - r * 0.2));
    w!(s, r#"<path d="M{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(a.0), N(a.1), N(b.0), N(b.1), N(c.0), N(c.1), p("gra_ljus"));
    w!(s, r#"<path d="M{} {}L{} {}L{} {}Z" fill="{}" opacity=".55"/>"#, N(pts[4].0), N(pts[4].1), N(x + r * 0.9), N(y), N(x + r * 0.2), N(y), p("gra_mork"));
}

/// Flod: ett slingrande vattenband från horisonten till förgrunden, smalt långt bort och brett nära (perspektiv),
/// med strandkanter och små vågstreck. Ritat för hand – ingen ikon.
pub fn flod(s: &mut String, bw: f32, bh: f32, topp: f32, fro: &str) {
    let mut r = Slump::ny(&format!("flod{fro}"));
    let (x0, fas, sving) = (bw * (0.35 + r.f() * 0.3), r.f() * 6.0, bw * (0.12 + r.f() * 0.1));
    let n = 9;
    let mut v: Vec<(f32, f32)> = Vec::new(); let mut h: Vec<(f32, f32)> = Vec::new();
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let y = topp + (bh - topp) * t;
        let cx = x0 + (t * 3.2 + fas).sin() * sving * t + (t * t) * bw * 0.05;
        let b = bw * (0.015 + 0.24 * t.powf(1.3));
        v.push((cx - b, y)); h.push((cx + b, y));
    }
    let kant = |pts: &[(f32, f32)]| { let mut d = String::new(); for (i, q) in pts.iter().enumerate() { w!(d, "{}{} {}", if i == 0 { "M" } else { "L" }, N(q.0), N(q.1)); } d };
    let mut d = kant(&v); for q in h.iter().rev() { w!(d, "L{} {}", N(q.0), N(q.1)); } d.push('Z');
    // strandkant (fuktig jord) lite bredare än vattnet, sedan vattnet
    let mut dk = String::new();
    for (i, q) in v.iter().enumerate() { let t = i as f32 / n as f32; w!(dk, "{}{} {}", if i == 0 { "M" } else { "L" }, N(q.0 - 2.0 - t * bw * 0.02), N(q.1)); }
    for (i, q) in h.iter().enumerate().rev() { let t = i as f32 / n as f32; w!(dk, "L{} {}", N(q.0 + 2.0 + t * bw * 0.02), N(q.1)); }
    dk.push('Z');
    w!(s, r#"<path d="{dk}" fill="{}" stroke-linejoin="round"/><path d="{d}" fill="{}" stroke-linejoin="round"/>"#, p("brun_ljus"), p("bla"));
    // ljusare strömfåra i mitten
    let mut dm = String::new();
    for i in 0..=n { let (a, b) = (v[i], h[i]); let (q0, q1) = ((a.0 * 0.7 + b.0 * 0.3), a.1); w!(dm, "{}{} {}", if i == 0 { "M" } else { "L" }, N(q0), N(q1)); }
    for i in (0..=n).rev() { let (a, b) = (v[i], h[i]); w!(dm, "L{} {}", N(a.0 * 0.35 + b.0 * 0.65), N(a.1)); }
    dm.push('Z');
    w!(s, r#"<path d="{dm}" fill="{}" opacity=".55"/>"#, p("bla_ljus"));
    // vågstreck, större närmare
    w!(s, r#"<g stroke="{}" stroke-linecap="round" fill="none" opacity=".85">"#, p("vit"));
    for _ in 0..9 {
        let t = 0.15 + r.f() * 0.8; let i = ((t * n as f32) as usize).min(n - 1);
        let (a, b) = (v[i], h[i]); let x = a.0 + (b.0 - a.0) * (0.2 + r.f() * 0.6); let y = a.1 + (bh - topp) / n as f32 * r.f();
        let l = 3.0 + t * 14.0;
        w!(s, r#"<path d="M{} {}q{} {} {} 0" stroke-width="{}"/>"#, N(x), N(y), N(l / 2.0), N(-l * 0.25), N(l), N(0.8 + t * 1.6));
    }
    s.push_str("</g>");
}

fn gron(f: &str) -> bool { f.starts_with("gron") || f == "lime" || f == "oliv" }

impl R<'_> {
    /// kamerans höjd: skift > 0 lyfter horisonten (ovanifrån), < 0 sänker den (underifrån)
    fn y(&self, a: f32) -> f32 { (a - self.skift) * self.bh }
    /// storlek (höjd, amplitud): följer inte kameran
    fn d(&self, a: f32) -> f32 { a * self.bh }
    fn kontur_linje(&mut self, y: f32, amp: f32, steg: f32) -> String {
        // mjuk profil från vänster till höger
        let mut d = format!("M0 {}", N(y + (self.r.f() - 0.5) * amp));
        let mut x = 0.0;
        while x < self.bw { let nx = (x + steg).min(self.bw + steg); let cy = y + (self.r.f() - 0.5) * 2.0 * amp; w!(d, "Q{} {} {} {}", N(x + steg / 2.0), N(cy), N(nx), N(y + (self.r.f() - 0.5) * amp * 0.6)); x = nx; }
        d
    }
    fn lager(&mut self, l: &Lager) {
        let (bw, bh) = (self.bw, self.bh);
        match *l {
            Himmel(a, b) => self.himmel_lager(a, b),
            Fyllning(f) => { w!(self.s, r#"<rect width="{}" height="{}" fill="{}"/>"#, N(bw), N(bh), p(f)); self.himmel = (f, f); }
            Berg(y, h, f, sno) => {
                let (y0, hh) = (self.y(y), self.d(h));
                let n = 5 + (self.r.f() * 3.0) as usize;
                let mut pts = vec![(0.0, y0 - hh * (0.3 + self.r.f() * 0.3))];
                for i in 0..n { let x = bw * (i as f32 + 0.5 + (self.r.f() - 0.5) * 0.5) / n as f32; pts.push((x, y0 - hh * (0.45 + self.r.f() * 0.55))); pts.push((x + bw / n as f32 * 0.5, y0 - hh * (0.15 + self.r.f() * 0.3))); }
                pts.push((bw, y0 - hh * 0.4));
                let mut d = format!("M0 {}", N(y0));
                for (x, yy) in &pts { w!(d, "L{} {}", N(*x), N(*yy)); }
                w!(d, "L{} {}Z", N(bw), N(y0));
                w!(self.s, r#"<path d="{d}" fill="{}"/>"#, p(f));
                if sno || self.arstid.sno {
                    for (i, (x, yy)) in pts.iter().enumerate() {
                        if i % 2 == 1 && *yy < y0 - hh * 0.6 { let k = hh * 0.16; w!(self.s, r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(x - k * 0.9), N(yy + k), N(*x), N(*yy), N(x + k * 0.9), N(yy + k), N(*x), N(yy + k * 0.7), p("vit")); }
                    }
                }
            }
            Kullar(y, a, f) => { let f = self.sasong(f); let d = self.kontur_linje(self.y(y), self.d(a), bw / 2.5); w!(self.s, r#"<path d="{d}L{} {}L0 {}Z" fill="{}"/>"#, N(bw), N(bh), N(bh), p(f)); }
            Granrad(y, h, f) => {
                let (y0, hh) = (self.y(y), self.d(h));
                let mut x = -hh * 0.2;
                while x < bw + hh * 0.2 { let t = hh * (0.6 + self.r.f() * 0.4); let b = t * 0.32; w!(self.s, r#"<path d="M{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(x - b), N(y0), N(x), N(y0 - t), N(x + b), N(y0), p(f)); if self.arstid.sno { w!(self.s, r#"<path d="M{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(x - b * 0.35), N(y0 - t * 0.65), N(x), N(y0 - t), N(x + b * 0.35), N(y0 - t * 0.65), p("vit")); } x += t * (0.35 + self.r.f() * 0.25); }
                w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}"/>"#, N(y0 - 1.0), N(bw), N(bh - y0 + 1.0), p(f));
            }
            Lovrad(y, h, f) => {
                let (y0, hh) = (self.y(y), self.d(h));
                let mut x = -hh * 0.2;
                while x < bw + hh * 0.3 {
                    let t = hh * (0.6 + self.r.f() * 0.4);
                    let kr = if gron(f) { p(*self.r.val(self.arstid.krona)) } else { p(f) };
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(x - t * 0.04), N(y0 - t * 0.5), N(t * 0.08), N(t * 0.5), p("brun_mork"));
                    if !(self.arstid.kala && gron(f)) || self.r.f() < 0.3 {
                        self.tradart(x, y0, t, kr);
                    }
                    x += t * (0.38 + self.r.f() * 0.25);
                }
                w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}"/>"#, N(y0 - 1.0), N(bw), N(bh - y0 + 1.0), p(if gron(f) { self.sasong("gron_mork") } else { f }));
            }
            Skyline(y, h) => {
                let (y0, hh) = (self.y(y), self.d(h));
                let mut x = -10.0;
                while x < bw {
                    let (hw, ht) = (hh * (0.3 + self.r.f() * 0.35), hh * (0.45 + self.r.f() * 0.55));
                    let c = p(*self.r.val(&["gra_ljus", "sand", "rosa_ljus", "bla_ljus", "gra", "sand_ljus", "turkos_ljus"]));
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{c}"/>"#, N(x), N(y0 - ht), N(hw), N(ht + 2.0));
                    if self.r.f() < 0.3 { w!(self.s, r#"<path d="M{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(x), N(y0 - ht), N(x + hw / 2.0), N(y0 - ht - hw * 0.4), N(x + hw), N(y0 - ht), p("rod_mork")); }
                    let f = p(if self.natt { "gul_ljus" } else { "himmel" });
                    let fs = (hh * 0.06).max(6.0);
                    let mut wy = y0 - ht + fs; while wy < y0 - fs * 2.0 { let mut wx = x + fs * 0.8; while wx < x + hw - fs * 1.4 { if !self.natt || self.r.f() < 0.6 { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{f}"/>"#, N(wx), N(wy), N(fs * 0.8), N(fs)); } wx += fs * 1.8; } wy += fs * 2.0; }
                    x += hw + 3.0;
                }
            }
            Byhus(y, h) => {
                let (y0, hh) = (self.y(y), self.d(h));
                let mut x = self.r.f() * hh;
                while x < bw {
                    let (hw, ht) = (hh * (0.8 + self.r.f() * 0.5), hh * (0.5 + self.r.f() * 0.3));
                    let vagg = p(*self.r.val(&["rod", "gul_ljus", "vit", "bla_ljus", "sand", "rod_mork"]));
                    let tak = p(*self.r.val(&["mork", "rod_mork", "gra_mork", "brun_mork"]));
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{vagg}"/><path d="M{} {}L{} {}L{} {}Z" fill="{tak}"/>"#, N(x), N(y0 - ht), N(hw), N(ht), N(x - hw * 0.08), N(y0 - ht), N(x + hw / 2.0), N(y0 - ht - hh * 0.4), N(x + hw * 1.08), N(y0 - ht));
                    if self.arstid.sno { w!(self.s, r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(x - hw * 0.08), N(y0 - ht), N(x + hw / 2.0), N(y0 - ht - hh * 0.4), N(x + hw * 1.08), N(y0 - ht), N(x + hw / 2.0), N(y0 - ht - hh * 0.3), p("vit")); }
                    let fon = p(if self.natt { "gul_ljus" } else { "himmel" });
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{fon}" stroke="{v}" stroke-width="2"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(x + hw * 0.15), N(y0 - ht * 0.75), N(hw * 0.25), N(ht * 0.3), N(x + hw * 0.58), N(y0 - ht * 0.55), N(hw * 0.22), N(ht * 0.55), p("brun_mork"), v = p("vit"));
                    x += hw * (1.4 + self.r.f() * 0.8);
                }
            }
            Hav(y, y2) => {
                let (y0, y1) = (self.y(y), self.y(y2.min(1.0)));
                w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}"/><rect y="{}" width="{}" height="3" fill="{}" opacity=".7"/>"#, N(y0), N(bw), N(if y2 >= 1.0 { bh - y0 } else { y1 - y0 }), p("bla"), N(y0), N(bw), p("bla_ljus"));
                let mut yy = y0 + 12.0;
                while yy < (if y2 >= 1.0 { bh } else { y1 }) - 4.0 { let off = self.r.f() * 40.0; w!(self.s, r#"<path d="M{} {}h{}" stroke="{}" stroke-width="2.5" stroke-dasharray="{} {}" opacity=".7"/>"#, N(-off), N(yy), N(bw + 40.0), p("bla_ljus"), N(18.0 + (yy - y0) * 0.2), N(30.0 + (yy - y0) * 0.3)); yy += 10.0 + (yy - y0) * 0.25; }
                if self.natt { w!(self.s, r#"<path d="M{} {}h{}M{} {}h{}" stroke="{}" stroke-width="3" opacity=".7"/>"#, N(bw * 0.78), N(y0 + 10.0), N(bw * 0.08), N(bw * 0.76), N(y0 + 22.0), N(bw * 0.12), p("gul_ljus")); }
            }
            Dis(o) => { w!(self.s, r#"<rect width="{}" height="{}" fill="{}" opacity="{}"/>"#, N(bw), N(bh), p(self.himmel.0), o); }
            Mark(y, f1, f2) => {
                let (f1, f2) = (self.sasong(f1), self.sasong_morkt(f2));
                let y0 = self.y(y); self.mark_topp = y0;
                let d = self.kontur_linje(y0, bh * 0.02, bw / 1.5);
                w!(self.s, r#"<path d="{d}L{} {}L0 {}Z" fill="{}"/>"#, N(bw), N(bh), N(bh), p(f1));
                let y2 = y0 + (bh - y0) * 0.55;
                let d2 = self.kontur_linje(y2, bh * 0.015, bw / 1.2);
                w!(self.s, r#"<path d="{d2}L{} {}L0 {}Z" fill="{}" opacity=".45"/>"#, N(bw), N(bh), N(bh), p(f2));
            }
            Vag(y) => { let y0 = self.y(y); w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}"/><path d="M0 {}h{}" stroke="{}" stroke-width="4" stroke-dasharray="30 24"/><rect y="{}" width="{}" height="5" fill="{}"/>"#, N(y0 - bh * 0.07), N(bw), N(bh * 0.14), p("gra_mork"), N(y0), N(bw), p("gul_ljus"), N(y0 - bh * 0.07 - 5.0), N(bw), p("gra")); }
            Stig(f) => {
                let (t, b) = (self.mark_topp + 4.0, bh);
                let mx = bw * (0.35 + self.r.f() * 0.3);
                w!(self.s, r#"<path d="M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z" fill="{}"/>"#, N(mx - 6.0), N(t), N(mx - bw * 0.2), N((t + b) / 2.0), N(bw * 0.3), N(b), N(bw * 0.62), N(b), N(mx + bw * 0.05), N((t + b) / 2.0), N(mx + 6.0), N(t), p(f));
            }
            Gras => {
                // grässtrån i perspektiv: små nära horisonten, större i förgrunden, i små klungor
                let y0 = self.mark_topp;
                w!(self.s, r#"<g stroke="{}" stroke-linecap="round" fill="none">"#, p(self.sasong_morkt("gron")));
                for _ in 0..14 {
                    let (cx, cy) = (self.r.f() * bw, y0 + 6.0 + self.r.f().powf(0.7) * (bh - y0 - 8.0));
                    let k = 0.5 + 1.6 * (cy - y0) / (bh - y0).max(1.0);
                    for _ in 0..(2 + (self.r.f() * 3.0) as usize) {
                        let (x, y) = (cx + (self.r.f() - 0.5) * 14.0 * k, cy + (self.r.f() - 0.5) * 4.0 * k);
                        let hgt = (6.0 + self.r.f() * 6.0) * k;
                        w!(self.s, r#"<path d="M{x} {y}q{} {} {} {}M{x} {y}q{} {} {} {}" stroke-width="{}"/>"#, N(-1.5 * k), N(-hgt * 0.6), N(-3.5 * k), N(-hgt), N(1.0 * k), N(-hgt * 0.7), N(2.5 * k), N(-hgt * 0.9), N((1.2 * k).max(0.8)), x = N(x), y = N(y));
                    }
                }
                self.s.push_str("</g>");
            }
            Blommor(f) => {
                if self.arstid.sno { return; }
                let y0 = self.mark_topp;
                for _ in 0..4 {
                    let (cx, cy) = (self.r.f() * bw, y0 + 10.0 + self.r.f() * (bh - y0 - 14.0));
                    let k = 0.6 + 1.4 * (cy - y0) / (bh - y0).max(1.0);
                    let farg = p(*self.r.val(&[f, "rosa", "vit", "lila_ljus", "gul"]));
                    for _ in 0..(3 + (self.r.f() * 4.0) as usize) {
                        let (x, y) = (cx + (self.r.f() - 0.5) * 22.0 * k, cy + (self.r.f() - 0.5) * 6.0 * k);
                        w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{farg}"/><circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(x), N(y), N(2.4 * k), N(x), N(y), N(0.9 * k), p("gul_mork"));
                    }
                }
            }
            Stenar => {
                // kantiga stenar (inte runda cirklar): större närmare betraktaren
                let y0 = self.mark_topp;
                for _ in 0..4 {
                    let t = 0.3 + self.r.f() * 0.6;
                    let (x, y) = (self.r.f() * bw, y0 + (bh - y0) * t);
                    let r = (4.0 + self.r.f() * 7.0) * (0.6 + t * 1.2);
                    let fro = self.r.f();
                    sten(&mut self.s, x, y, r, fro);
                }
            }
            Staket(y) => {
                let y0 = self.y(y); let h = bh * 0.07; let f = p("brun_ljus"); self.staket_y = Some(y0);
                w!(self.mellan, r#"<g fill="{f}"><rect y="{}" width="{}" height="4"/><rect y="{}" width="{}" height="4"/>"#, N(y0 - h * 0.75), N(bw), N(y0 - h * 0.35), N(bw));
                let mut x = 6.0; while x < bw { w!(self.mellan, r#"<path d="M{} {}V{}l4-5l4 5V{}Z"/>"#, N(x), N(y0), N(y0 - h), N(y0)); x += h * 0.9; }
                self.mellan.push_str("</g>");
            }
            Lyktor => {
                for k in 0..2 {
                    let x = bw * (0.15 + 0.7 * k as f32); let y0 = self.mark_topp + 2.0; let h = bh * 0.38;
                    if self.natt { w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}" opacity=".35"/>"#, N(x), N(y0 - h), N(h * 0.25), p("gul_ljus")); }
                    w!(self.s, r#"<rect x="{}" y="{}" width="5" height="{}" fill="{m}"/><path d="M{} {}h20l-4 12h-12Z" fill="{m}"/><rect x="{}" y="{}" width="10" height="9" fill="{}"/>"#, N(x - 2.5), N(y0 - h), N(h), N(x - 10.0), N(y0 - h - 6.0), N(x - 5.0), N(y0 - h + 6.0), p("gul_ljus"), m = p("mork"));
                }
            }
            Brygga => {
                let y0 = self.m.vatten.map(|v| self.y(v)).unwrap_or(self.y(0.7)); let f = p("brun_ljus");
                w!(self.s, r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{f}"/>"#, N(bw * 0.02), N(y0 + bh * 0.06), N(bw * 0.12), N(y0 - bh * 0.01), N(bw * 0.42), N(y0 - bh * 0.01), N(bw * 0.38), N(y0 + bh * 0.06));
                for x in [0.14, 0.26, 0.38] { w!(self.s, r#"<rect x="{}" y="{}" width="5" height="{}" fill="{}"/>"#, N(bw * x), N(y0), N(bh * 0.08), p("brun_mork")); }
            }
            Aker(f) => {
                let (yt, vp) = (self.mark_topp, bw * 0.5);
                w!(self.s, r#"<g stroke="{}" stroke-width="3" opacity=".7">"#, p(f));
                for i in -8..=8 { w!(self.s, r#"<path d="M{} {}L{} {}"/>"#, N(vp + i as f32 * bw * 0.02), N(yt), N(vp + i as f32 * bw * 0.16), N(bh)); }
                self.s.push_str("</g>");
            }
            Ladugard => {
                let (x, y0, h) = (bw * 0.62, self.mark_topp + 2.0, bh * 0.28); let b = h * 1.1;
                w!(self.s, r#"<path d="M{} {}V{}L{} {}L{} {}V{}Z" fill="{}"/><path d="M{} {}L{} {}L{} {}" stroke="{v}" stroke-width="4" fill="none"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{v}" stroke-width="3"/>"#,
                    N(x), N(y0), N(y0 - h * 0.65), N(x + b / 2.0), N(y0 - h), N(x + b), N(y0 - h * 0.65), N(y0), p("rod_mork"), N(x), N(y0 - h * 0.65), N(x + b / 2.0), N(y0 - h), N(x + b), N(y0 - h * 0.65), N(x + b * 0.32), N(y0 - h * 0.42), N(b * 0.36), N(h * 0.42), p("rod"), v = p("vit"));
            }
            Vass => {
                let y0 = self.m.vatten.map(|v| self.y(v) + bh * 0.05).unwrap_or(self.mark_topp);
                w!(self.s, r#"<g stroke="{}" stroke-width="2.5" stroke-linecap="round">"#, p("oliv"));
                for _ in 0..12 { let x = bw * (0.55 + self.r.f() * 0.45); let h = bh * (0.08 + self.r.f() * 0.08); w!(self.s, r#"<path d="M{} {}q{} {} {} {}"/>"#, N(x), N(y0), N((self.r.f() - 0.5) * 10.0), N(-h / 2.0), N((self.r.f() - 0.5) * 8.0), N(-h)); if self.r.f() < 0.4 { w!(self.s, r#"<rect x="{}" y="{}" width="5" height="12" rx="2.5" fill="{}" stroke="none"/>"#, N(x - 2.5), N(y0 - h * 0.8), p("brun")); } }
                self.s.push_str("</g>");
            }
            Palmer => {
                for k in 0..3 {
                    let x = bw * (0.12 + k as f32 * 0.38 + self.r.f() * 0.08); let y0 = self.y(0.68); let h = bh * (0.35 + self.r.f() * 0.15); let lut = (self.r.f() - 0.5) * h * 0.4;
                    w!(self.s, r#"<path d="M{} {}Q{} {} {} {}" stroke="{}" stroke-width="{}" fill="none" stroke-linecap="round"/>"#, N(x), N(y0), N(x + lut * 0.2), N(y0 - h * 0.5), N(x + lut), N(y0 - h), p("brun"), N(h * 0.06));
                    let (tx, ty) = (x + lut, y0 - h);
                    for a in [-2.6f32, -2.0, -1.2, -0.5, 0.2] { let (dx, dy) = (a.cos() * h * 0.35, a.sin() * h * 0.2); w!(self.s, r#"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="{}"/>"#, N(tx), N(ty), N(tx + dx * 0.5), N(ty + dy - h * 0.12), N(tx + dx), N(ty + dy + h * 0.08), N(tx + dx * 0.5), N(ty + dy * 0.6), N(tx), N(ty), p("gron")); }
                }
            }
            Lianer => { w!(self.s, r#"<g stroke="{}" stroke-width="4" fill="none">"#, p("gron_mork")); for _ in 0..5 { let x = self.r.f() * bw; let l = bh * (0.15 + self.r.f() * 0.3); w!(self.s, r#"<path d="M{} -5q12 {} 0 {}t0 {}"/>"#, N(x), N(l / 4.0), N(l / 2.0), N(l / 2.0)); } self.s.push_str("</g>"); }
            Gravstenar => {
                let y0 = self.mark_topp;
                for k in 0..5 { let x = bw * (0.08 + k as f32 * 0.21) + (self.r.f() - 0.5) * 20.0; let y = y0 + bh * (0.02 + (k % 2) as f32 * 0.04); let h = bh * 0.09;
                    if k % 3 == 1 { w!(self.s, r#"<path d="M{} {}v{}h{}v{}h{}v{}h{}v{}Z" fill="{}"/>"#, N(x - 3.0), N(y), N(-h * 0.7), N(-h * 0.2), N(-h * 0.15), N(h * 0.2), N(-h * 0.25), N(6.0), N(h * 0.25), p("gra")); }
                    else { w!(self.s, r#"<path d="M{} {}v{}a{} {} 0 0 1 {} 0v{}Z" fill="{}"/>"#, N(x - h * 0.3), N(y), N(-h * 0.7), N(h * 0.3), N(h * 0.3), N(h * 0.6), N(h * 0.7), p("gra")); } }
            }
            Tempel(y, h) => {
                // templet: hög fasad med portik (pelare), fris, trappa; tempelhuset av ljus sten med guld
                let (y0, hh) = (self.y(y), self.d(h));
                let (bx, bwid) = (bw * 0.2, bw * 0.6);
                let (sten, sten_m, guld) = (p("sand_ljus"), p("sand"), p("gul"));
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{sten}"/>"#, N(bx), N(y0 - hh), N(bwid), N(hh));
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{guld}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{sten_m}"/>"#, N(bx - 6.0), N(y0 - hh - 8.0), N(bwid + 12.0), N(8.0), N(bx), N(y0 - hh * 0.86), N(bwid), N(hh * 0.05));
                // portöppning med förhänge
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}" opacity=".85"/>"#, N(bw / 2.0 - bwid * 0.12), N(y0 - hh * 0.62), N(bwid * 0.24), N(hh * 0.62), p("mork"), N(bw / 2.0 - bwid * 0.1), N(y0 - hh * 0.6), N(bwid * 0.2), N(hh * 0.6), p("lila"));
                // två stora pelare vid ingången (Jakin och Boas, 1 Kung 7:21)
                for sx in [-0.2f32, 0.2] { let cx = bw / 2.0 + bwid * sx; w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{guld}"/>"#, N(cx - hh * 0.04), N(y0 - hh * 0.8), N(hh * 0.08), N(hh * 0.8), p("gul_mork"), N(cx - hh * 0.06), N(y0 - hh * 0.84), N(hh * 0.12), N(hh * 0.05)); }
                // trappa
                for k in 0..3 { let t = k as f32; w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(bx - 10.0 - t * 12.0), N(y0 - 4.0 + t * 4.0), N(bwid + 20.0 + t * 24.0), N(5.0), p(if k % 2 == 0 { "sand" } else { "sand_ljus" })); }
            }
            Pelare(y, h) => {
                // pelarhall i förgrunden till vänster och höger (ramar in bilden)
                let (y0, hh) = (self.y(y), self.d(h));
                for (x, b) in [(bw * 0.04, hh * 0.09), (bw * 0.96, hh * 0.09)] { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(x - b / 2.0), N(y0 - hh), N(b), N(hh), p("sand_ljus"), N(x - b * 0.7), N(y0 - hh - 6.0), N(b * 1.4), N(8.0), p("sand"), N(x - b * 0.7), N(y0 - 4.0), N(b * 1.4), N(6.0), p("sand")); }
            }
            Tabernakel(y, h) => {
                // förgårdens vita linneförhängen på stolpar, uppenbarelsetältet (mörkt täcke) bakom, port av färgat garn (2 Mos 26–27)
                let (y0, hh) = (self.y(y), self.d(h));
                let ht = hh * 0.95; let tx = bw * 0.36;
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(tx), N(y0 - ht - hh * 0.1), N(bw * 0.28), N(ht), p("brun_mork"), N(tx - 6.0), N(y0 - ht - hh * 0.1), N(tx + bw * 0.14), N(y0 - ht - hh * 0.3), N(tx + bw * 0.28 + 6.0), N(y0 - ht - hh * 0.1), N(tx), N(y0 - ht - hh * 0.1), p("rod_mork"));
                let hl = hh * 0.42;
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(bw * 0.04), N(y0 - hl), N(bw * 0.92), N(hl), p("vit"));
                let mut x = bw * 0.04; while x <= bw * 0.97 { w!(self.s, r#"<rect x="{}" y="{}" width="4" height="{}" fill="{}"/>"#, N(x - 2.0), N(y0 - hl - 3.0), N(hl + 3.0), p("sand")); x += (bw * 0.92 / 10.0).max(8.0); }
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><path d="M{} {}h{}M{} {}h{}" stroke="{}" stroke-width="3"/>"#, N(bw * 0.42), N(y0 - hl), N(bw * 0.16), N(hl), p("bla"), N(bw * 0.42), N(y0 - hl * 0.66), N(bw * 0.16), N(bw * 0.42), N(y0 - hl * 0.33), N(bw * 0.16), p("rod"));
            }
            Vinrader => {
                // vinrankor på stöd i rader mot horisonten
                let y0 = self.mark_topp;
                for rad in 0..5 { let t = rad as f32 / 4.0; let y = y0 + 6.0 + (bh - y0) * t * t * 0.9; let s = 0.4 + t * 1.2; let mut x = (rad % 2) as f32 * 20.0 * s; while x < bw { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><circle cx="{}" cy="{}" r="{}" fill="{}"/><circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(x - s), N(y - 16.0 * s), N(2.0 * s), N(16.0 * s), p("brun"), N(x), N(y - 16.0 * s), N(8.0 * s), p("gron"), N(x + 3.0 * s), N(y - 11.0 * s), N(2.6 * s), p("lila")); x += (42.0 * s).max(6.0); } }
            }
            Stadsvy => self.stadsvy(),
            Synagoga => {
                let (bw, bh) = (self.bw, self.bh);
                let l = self.ljus;
                let vagg_fot = bh * 0.56;
                // varje synagoga är sin egen (ortens frö): väggfärger, antal bänksteg, pelare, lampor, bordets läge, galleri
                let farger = [("orange_mork", "rod_mork"), ("gul_mork", "gron_mork"), ("brun", "bla_mork"), ("rod_mork", "gul_mork"), ("oliv", "orange_mork")];
                let (fa, fb) = farger[(self.r.f() * farger.len() as f32) as usize % farger.len()];
                let steg = 2 + (self.r.f() * 2.0) as usize;
                let pelare = 3 + (self.r.f() * 4.0) as usize;
                let lampor = 2 + (self.r.f() * 3.0) as usize;
                let bord_x = 0.35 + self.r.f() * 0.3;
                let galleri = self.r.f() < 0.4;
                let rosett = self.r.f() < 0.6;
                w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}" opacity=".7"/><rect y="{}" width="{}" height="{}" fill="{}" opacity=".55"/>"#, N(bh * 0.30), N(bw), N(bh * 0.05), p(fa), N(bh * 0.35), N(bw), N(bh * 0.12), p(fb));
                if galleri {
                    // övre galleri med räcke
                    w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}"/><g stroke="{}" stroke-width="2">"#, N(bh * 0.2), N(bw), N(bh * 0.015), p("brun"), p("brun_mork"));
                    let mut x = 0.0; while x < bw { w!(self.s, r#"<path d="M{} {}v{}"/>"#, N(x), N(bh * 0.2), N(-bh * 0.05)); x += bw / 24.0; }
                    w!(self.s, r#"<path d="M0 {}H{}"/></g>"#, N(bh * 0.15), N(bw));
                }
                for k in 0..steg { let y = vagg_fot + k as f32 * bh * 0.045; let ins = k as f32 * bw * 0.0;
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width="1"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(ins), N(y - bh * 0.045), N(bw), N(bh * 0.045), p("gra_ljus"), p("gra"), N(ins), N(y - bh * 0.045), N(bw), N(bh * 0.008), p("vit")); }
                let golv = vagg_fot + bh * 0.09;
                self.hinder.push((0.0, bw, 0.0, golv));
                // mosaikgolv: ljus sten, rutmönster i perspektiv och en rosett
                w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}"/>"#, N(golv), N(bw), N(bh - golv), p("sand"));
                w!(self.s, r#"<g stroke="{}" stroke-width="1.2" opacity=".35">"#, p("brun_ljus"));
                let mut x = -bw * 0.5; while x < bw * 1.5 { w!(self.s, r#"<path d="M{} {}L{} {}"/>"#, N(bw / 2.0 + (x - bw / 2.0) * 0.35), N(golv), N(x), N(bh)); x += bw / 10.0; }
                let mut yy = golv + 6.0; let mut st = 7.0; while yy < bh { w!(self.s, r#"<path d="M0 {}h{}"/>"#, N(yy), N(bw)); yy += st; st *= 1.45; }
                self.s.push_str("</g>");
                let (rx, ry) = (bw * 0.5, golv + (bh - golv) * 0.55);
// mosaik i golvet: liggande ringar (platt i perspektiv), diskret
                if rosett { for (k, f) in [(1.0f32, "rod_mork"), (0.66, "gul_mork"), (0.33, "rod_mork")] { w!(self.s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="none" stroke="{}" stroke-width="{}" opacity=".35"/>"#, N(rx), N(ry), N(bw * 0.12 * k), N(bh * 0.02 * k), p(f), N(bh * 0.006)); } }
                // pelarrader (bakre rad mindre); skuggsida bort från solen/ljuset
                for (rad, y0, h, n) in [(0, vagg_fot, bh * 0.5, pelare), (1, bh * 0.98, bh * 0.98, 2)] {
                    for k in 0..n {
                        let x = if rad == 0 { bw * (0.08 + k as f32 * 0.84 / (n as f32 - 1.0).max(1.0)) } else { bw * if k == 0 { 0.06 } else { 0.94 } };
                        let pw = if rad == 0 { bw * 0.045 } else { bw * 0.09 };
                        w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width="1"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}" opacity=".35"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#,
                            N(x - pw / 2.0), N(y0 - h), N(pw), N(h), p("sand_ljus"), p("brun_ljus"),
                            N(if l > 0.0 { x - pw / 2.0 } else { x + pw * 0.15 }), N(y0 - h), N(pw * 0.35), N(h), p("brun_ljus"),
                            N(x - pw * 0.7), N(y0 - h), N(pw * 1.4), N(h * 0.04), p("sand"), N(x - pw * 0.65), N(y0 - h * 0.03), N(pw * 1.3), N(h * 0.03), p("sand"));
                    }
                }
                // stenbordet i mitten (Magdalastenen): menora i relief, en skriftrulle ovanpå
                let (bx, by, bwd, bhd) = (bw * bord_x, golv + (bh - golv) * 0.06, bw * 0.13, bh * 0.08);
                self.hinder.push((bx - bwd * 0.62, bx + bwd * 0.62, by - bhd * 1.4, by));
                w!(self.s, r#"<path d="M{} {}h{}l{} {}h{}Z" fill="{}" stroke="{}" stroke-width="1.2"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width="1.2"/>"#, N(bx - bwd / 2.0), N(by - bhd), N(bwd), N(bwd * 0.1), N(-bhd * 0.18), N(-bwd * 1.2), p("vit"), p("gra"), N(bx - bwd / 2.0), N(by - bhd), N(bwd), N(bhd), p("gra_ljus"), p("gra"));
                let mx = bx; let my = by - bhd * 0.2;
                w!(self.s, r#"<g stroke="{}" stroke-width="1.6" fill="none"><path d="M{} {}v{}"/>"#, p("brun"), N(mx), N(my), N(-bhd * 0.55));
                for k in 1..4 { let r = k as f32 * bwd * 0.08; w!(self.s, r#"<path d="M{} {}a{} {} 0 0 0 {} 0"/>"#, N(mx - r), N(my - bhd * 0.55), N(r), N(r), N(2.0 * r)); }
                self.s.push_str("</g>");
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}" stroke="{}" stroke-width="1"/><rect x="{}" y="{}" width="{}" height="{}" rx="2" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" rx="2" fill="{}"/>"#,
                    N(bx - bwd * 0.32), N(by - bhd * 1.32), N(bwd * 0.64), N(bhd * 0.14), N(bhd * 0.05), p("sand_ljus"), p("brun_ljus"), N(bx - bwd * 0.38), N(by - bhd * 1.36), N(bwd * 0.08), N(bhd * 0.22), p("brun"), N(bx + bwd * 0.3), N(by - bhd * 1.36), N(bwd * 0.08), N(bhd * 0.22), p("brun"));
                // hängande oljelampor
                for k in 0..lampor { let x = bw * (0.15 + k as f32 * 0.7 / (lampor as f32 - 1.0).max(1.0)); w!(self.s, r#"<path d="M{} 0v{}" stroke="{}" stroke-width="1.2"/><path d="M{} {}q{} {} {} 0z" fill="{}"/><circle cx="{}" cy="{}" r="{}" fill="{}" opacity=".3"/>"#, N(x), N(bh * 0.12), p("mork"), N(x - bw * 0.02), N(bh * 0.12), N(bw * 0.02), N(bh * 0.02), N(bw * 0.04), p("brun"), N(x), N(bh * 0.115), N(bh * 0.03), p("gul_ljus")); }
                // ljus från dörröppningen på solens sida
                w!(self.s, r#"<path d="M{} 0L{} 0L{} {}L{} {}Z" fill="{}" opacity=".12"/>"#, N(bw * (0.5 + l * 0.35)), N(bw * (0.5 + l * 0.5)), N(bw * (0.5 + l * 0.2)), N(bh), N(bw * (0.5 + l * 0.02)), N(bh), p("gul_ljus"));
            }
            Valvrum(fx) => {
                let (bw, bh) = (self.bw, self.bh);
                let gy = self.y(self.m.mark - 0.04);
                self.hinder.push((0.0, self.bw, 0.0, gy));
                // putsade stenblock (få, stora)
                w!(self.s, r#"<g stroke="{}" stroke-width="1.5" opacity=".35" fill="none">"#, p("brun_ljus"));
                let mut y = bh * 0.1; let mut rad = 0;
                while y < gy { let mut x = if rad % 2 == 0 { 0.0 } else { -bw * 0.06 }; while x < bw { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="3"/>"#, N(x), N(y), N(bw * 0.12), N(bh * 0.07)); x += bw * 0.12; } y += bh * 0.07; rad += 1; }
                self.s.push_str("</g>");
                // välvd öppning: utsikt (himmel, kullar), djupt murlivs på skuggsidan
                let fx = (fx + (self.r.f() - 0.5) * 0.5).clamp(0.12, 0.7);
                let (ox, ow, oy, oh) = (bw * fx, bw * (0.14 + self.r.f() * 0.1), bh * (0.14 + self.r.f() * 0.08), bh * (0.26 + self.r.f() * 0.12));
                let sak = (self.r.f() * 3.0) as u8;
                let sx = if fx > 0.4 { bw * 0.06 } else { bw * 0.74 };
                match sak {
                    0 => { // hylla med lerkrukor
                        w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(sx), N(bh * 0.5), N(bw * 0.2), N(bh * 0.012), p("brun_mork"));
                        for k in 0..3 { let kx = sx + bw * (0.03 + k as f32 * 0.065); w!(self.s, r#"<path d="M{} {}q{} {} 0 {}h{}q{} {} 0 {}z" fill="{}" stroke="{}" stroke-width="1"/>"#, N(kx), N(bh * 0.5), N(-bw * 0.02), N(-bh * 0.03), N(-bh * 0.06), N(bw * 0.03), N(bw * 0.02), N(bh * 0.03), N(bh * 0.06), p(if k == 1 { "orange_mork" } else { "brun_ljus" }), p("brun_mork")); }
                    }
                    1 => { // förhänge i en dörröppning
                        w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><path d="M{} {}q{} {} 0 {}M{} {}q{} {} 0 {}" stroke="{}" stroke-width="2" fill="none" opacity=".5"/>"#, N(sx), N(bh * 0.25), N(bw * 0.16), N(bh * 0.55), p("rod_mork"), N(sx + bw * 0.05), N(bh * 0.26), N(bw * 0.02), N(bh * 0.25), N(bh * 0.52), N(sx + bw * 0.11), N(bh * 0.26), N(-bw * 0.02), N(bh * 0.25), N(bh * 0.52), p("brun_mork"));
                    }
                    _ => { // hängande korg och torkade örter
                        w!(self.s, r#"<path d="M{} {}v{}" stroke="{}" stroke-width="1.5"/><path d="M{} {}h{}l{} {}h{}z" fill="{}" stroke="{}" stroke-width="1"/><path d="M{} {}v{}M{} {}v{}" stroke="{}" stroke-width="3"/>"#, N(sx + bw * 0.08), N(bh * 0.07), N(bh * 0.25), p("mork"), N(sx + bw * 0.04), N(bh * 0.32), N(bw * 0.08), N(-bw * 0.012), N(bh * 0.06), N(-bw * 0.056), p("gul_mork"), p("brun_mork"), N(sx + bw * 0.14), N(bh * 0.07), N(bh * 0.1), N(sx + bw * 0.16), N(bh * 0.07), N(bh * 0.08), p("oliv"));
                    }
                }
                let valv = format!("M{} {}V{}A{} {} 0 0 1 {} {}V{}Z", N(ox), N(oy + oh), N(oy + ow * 0.5), N(ow * 0.5), N(ow * 0.5), N(ox + ow), N(oy + ow * 0.5), N(oy + oh));
                w!(self.s, r#"<path d="{valv}" fill="{}"/><path d="M{} {}Q{} {} {} {}V{}H{}Z" fill="{}"/>"#, p(if self.natt { "bla_mork" } else { "himmel" }), N(ox), N(oy + oh * 0.75), N(ox + ow * 0.5), N(oy + oh * 0.6), N(ox + ow), N(oy + oh * 0.72), N(oy + oh), N(ox), p("oliv"));
                let lv = if self.ljus > 0.0 { ox } else { ox + ow - ow * 0.12 };
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" opacity=".5"/><path d="{valv}" fill="none" stroke="{}" stroke-width="6"/>"#, N(lv), N(oy + ow * 0.4), N(ow * 0.12), N(oh - ow * 0.4), p("brun_ljus"), p("sand_ljus"));
                // nisch med oljelampa och sken
                let (nx, ny) = (bw * if fx > 0.5 { 0.16 } else { 0.78 }, bh * 0.36);
                w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}" opacity=".25"/><path d="M{} {}v{}a{} {} 0 0 1 {} 0v{}Z" fill="{}"/><path d="M{} {}q{} {} {} 0z" fill="{}"/><path d="M{} {}q-2-5 0-9q2 4 0 9z" fill="{}"/>"#,
                    N(nx + bw * 0.03), N(ny - bh * 0.03), N(bh * 0.07), p("gul_ljus"), N(nx), N(ny), N(-bh * 0.06), N(bw * 0.03), N(bw * 0.03), N(bw * 0.06), N(bh * 0.06), p("brun_ljus"),
                    N(nx + bw * 0.012), N(ny - 2.0), N(bw * 0.018), N(6.0), N(bw * 0.036), p("brun"), N(nx + bw * 0.03), N(ny - 4.0), p("orange"));
                // takbjälkar
                let nb = 4 + (self.r.f() * 4.0) as usize;
                for k in 0..nb { w!(self.s, r#"<rect x="{}" y="0" width="{}" height="{}" fill="{}"/>"#, N(bw * (k as f32 / nb as f32) + bw * 0.03), N(bw * 0.05), N(bh * 0.06), p("brun_mork")); }
                w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}"/>"#, N(bh * 0.06), N(bw), N(bh * 0.015), p("brun"));
            }
            Flodband => { let t = self.mark_topp; let fro = format!("{}", self.r.f()); flod(&mut self.s, bw, bh, t, &fro); }
            Lerhus(y, h) => {
                let (y0, hh) = (self.y(y), self.d(h));
                let mut x = -self.r.f() * hh * 0.5;
                while x < bw {
                    let (hw, ht) = (hh * (0.7 + self.r.f() * 0.8), hh * (0.45 + self.r.f() * 0.45));
                    let basalt = ["Kapernaum", "Betsaida", "Korasin", "Magdala"].contains(&self.ort.as_str());
                    let vagg = p(*self.r.val(if basalt { &["gra_mork", "mork", "gra_mork", "gra"] } else { &["sand", "sand_ljus", "brun_ljus", "orange_ljus", "gul_ljus"] }));
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{vagg}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(x), N(y0 - ht), N(hw), N(ht + 1.0), N(x - 2.0), N(y0 - ht - hh * 0.05), N(hw + 4.0), N(hh * 0.05), p("brun_ljus"));
                    let d = hh * 0.12;
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"/>"#, N(x + hw * 0.4), N(y0 - d * 2.0), N(d), N(d * 2.0), N(d * 0.5), p("brun_mork"));
                    if self.r.f() < 0.7 { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(x + hw * 0.15), N(y0 - ht * 0.75), N(d * 0.7), N(d * 0.6), p(if self.natt { "gul_ljus" } else { "mork" })); }
                    x += hw * (0.95 + self.r.f() * 0.5);
                }
            }
            Nojesfalt => {
                let (cx, cy, r) = (bw * 0.72, self.y(0.38), bh * 0.26);
                w!(self.s, r#"<g stroke="{}" stroke-width="3" fill="none"><circle cx="{}" cy="{}" r="{}"/>"#, p("gra_mork"), N(cx), N(cy), N(r));
                for k in 0..8 { let a = k as f32 * std::f32::consts::TAU / 8.0; w!(self.s, r#"<path d="M{} {}L{} {}"/>"#, N(cx), N(cy), N(cx + a.cos() * r), N(cy + a.sin() * r)); }
                w!(self.s, r#"<path d="M{} {}L{} {}L{} {}"/></g>"#, N(cx - r * 0.5), N(self.y(0.72)), N(cx), N(cy), N(cx + r * 0.5), N(self.y(0.72)));
                for k in 0..8 { let a = k as f32 * std::f32::consts::TAU / 8.0 + 0.2; w!(self.s, r#"<rect x="{}" y="{}" width="12" height="10" rx="3" fill="{}"/>"#, N(cx + a.cos() * r - 6.0), N(cy + a.sin() * r), p(["rod", "gul", "bla", "gron"][k % 4])); }
                for (k, x) in [0.08f32, 0.3].iter().enumerate() { let (x, y0, h) = (bw * x, self.y(0.72), bh * 0.22); let f = p(["rod", "bla"][k]);
                    w!(self.s, r#"<path d="M{} {}L{} {}L{} {}Z" fill="{f}"/><path d="M{} {}h{}v{}h{}Z" fill="{v}"/><path d="M{} {}h{}v{}h{}Z" fill="{f}"/>"#, N(x), N(y0 - h * 0.55), N(x + h * 0.5), N(y0 - h), N(x + h), N(y0 - h * 0.55), N(x), N(y0 - h * 0.55), N(h), N(h * 0.55), N(-h), N(x + h * 0.35), N(y0 - h * 0.35), N(h * 0.3), N(h * 0.35), N(-h * 0.3), v = p("vit")); }
            }
            Slottsmur(y, h) => {
                let (y0, hh) = (self.y(y), self.d(h)); let mh = hh * 0.55; let st = p("gra");
                w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{st}"/>"#, N(y0 - mh), N(bw), N(mh));
                let mut x = 0.0; while x < bw { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{st}"/>"#, N(x), N(y0 - mh - hh * 0.07), N(hh * 0.07), N(hh * 0.07)); x += hh * 0.14; }
                for tx in [0.15f32, 0.85] { let x = bw * tx; let tb = hh * 0.22;
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><path d="M{} {}L{} {}L{} {}Z" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"/>"#, N(x - tb / 2.0), N(y0 - hh), N(tb), N(hh), p("gra_ljus"), N(x - tb * 0.65), N(y0 - hh), N(x), N(y0 - hh * 1.3), N(x + tb * 0.65), N(y0 - hh), p("bla_mork"), N(x - tb * 0.12), N(y0 - hh * 0.8), N(tb * 0.24), N(tb * 0.4), N(tb * 0.12), p("mork")); }
                w!(self.s, r#"<path d="M{} {}V{}a{} {} 0 0 1 {} 0V{}Z" fill="{}"/>"#, N(bw * 0.43), N(y0), N(y0 - mh * 0.55), N(bw * 0.07), N(bw * 0.07), N(bw * 0.14), N(y0), p("mork"));
            }
            Grotta => {
                let f = p("mork");
                w!(self.s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}" opacity=".35"/>"#, N(bw * 0.5), N(bh * 0.55), N(bw * 0.35), N(bh * 0.35), p("orange_ljus"));
                w!(self.s, r#"<path fill-rule="evenodd" d="M0 0H{bw}V{bh}H0ZM{} {}C{} {} {} {} {} {}Z" fill="{f}"/>"#, N(bw * 0.04), N(bh), N(bw * 0.0), N(-bh * 0.15), N(bw * 1.0), N(-bh * 0.15), N(bw * 0.96), N(bh), bw = N(bw), bh = N(bh));
                for k in 0..7 { let x = bw * (0.15 + k as f32 * 0.12) + (self.r.f() - 0.5) * 20.0; let l = bh * (0.06 + self.r.f() * 0.1); w!(self.s, r#"<path d="M{} {}L{} {}L{} {}Z" fill="{f}"/>"#, N(x - 8.0), N(bh * 0.08), N(x), N(bh * 0.08 + l), N(x + 8.0), N(bh * 0.08)); }
            }
            Undervatten => {
                let gid = format!("u{}", self.r.f().to_bits() % 100000);
                w!(self.s, r#"<defs><linearGradient id="{gid}" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient></defs><rect width="{}" height="{}" fill="url(#{gid})"/>"#, p("turkos_ljus"), p("bla_mork"), N(bw), N(bh));
                for _ in 0..4 { let x = self.r.f() * bw; w!(self.s, r#"<path d="M{} 0L{} 0L{} {}L{} {}Z" fill="{}" opacity=".12"/>"#, N(x), N(x + 30.0), N(x + 90.0), N(bh * 0.8), N(x + 40.0), N(bh * 0.8), p("vit")); }
                let y0 = self.y(self.m.mark - 0.04); self.mark_topp = y0;
                let d = self.kontur_linje(y0, bh * 0.02, bw / 2.0);
                w!(self.s, r#"<path d="{d}L{} {}L0 {}Z" fill="{}"/>"#, N(bw), N(bh), N(bh), p("sand"));
                for _ in 0..6 { let x = self.r.f() * bw; let h = bh * (0.15 + self.r.f() * 0.25); w!(self.s, r#"<path d="M{} {}q-10 {} 0 {}t0 {}" stroke="{}" stroke-width="6" fill="none" stroke-linecap="round"/>"#, N(x), N(y0 + 6.0), N(-h / 4.0), N(-h / 2.0), N(-h / 2.0), p(*self.r.val(&["gron", "gron_mork", "oliv"]))); }
                for _ in 0..12 { w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="none" stroke="{}" stroke-width="1.5" opacity=".7"/>"#, N(self.r.f() * bw), N(self.r.f() * y0), N(2.0 + self.r.f() * 4.0), p("vit")); }
            }
            Planeter => {
                let (x, y, r) = (bw * (0.2 + self.r.f() * 0.2), bh * 0.22, bh * 0.08);
                w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="none" stroke="{}" stroke-width="3" transform="rotate(-15 {} {})"/>"#, N(x), N(y), N(r), p("orange_ljus"), N(x), N(y), N(r * 1.7), N(r * 0.45), p("sand"), N(x), N(y));
                w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/><circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(bw * 0.8), N(bh * 0.14), N(bh * 0.05), p("bla_ljus"), N(bw * 0.8 - bh * 0.015), N(bh * 0.13), N(bh * 0.02), p("gron_ljus"));
            }
            Manyta(y) => {
                let y0 = self.y(y); self.mark_topp = y0;
                let d = self.kontur_linje(y0, bh * 0.03, bw / 2.0);
                w!(self.s, r#"<path d="{d}L{} {}L0 {}Z" fill="{}"/>"#, N(bw), N(bh), N(bh), p("gra_ljus"));
                for _ in 0..6 { let (x, yy, r) = (self.r.f() * bw, y0 + (bh - y0) * (0.2 + self.r.f() * 0.7), 8.0 + self.r.f() * 20.0); w!(self.s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}"/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}"/>"#, N(x), N(yy), N(r), N(r * 0.35), p("gra"), N(x), N(yy + r * 0.06), N(r * 0.8), N(r * 0.25), p("gra_ljus")); }
            }
            // ---- inne ----
            Vagg(f) => { w!(self.s, r#"<rect width="{}" height="{}" fill="{}"/>"#, N(bw), N(bh), p(f)); }
            Tapet(f) => { let mut x = 0.0; w!(self.s, r#"<g fill="{}" opacity=".5">"#, p(f)); while x < bw { w!(self.s, r#"<rect x="{}" width="10" height="{}"/>"#, N(x), N(self.y(self.m.mark))); x += 34.0; } self.s.push_str("</g>"); }
            Golv(y, f, typ) => {
                let y0 = self.y(y); self.mark_topp = y0;
                w!(self.s, r#"<rect y="{}" width="{}" height="{}" fill="{}"/>"#, N(y0), N(bw), N(bh - y0), p(f));
                match typ {
                    Golvtyp::Tra => { let t = (y0 - bh * 0.42) / (bh - bh * 0.42); let mut x = -bw * 0.5; while x < bw * 1.5 { w!(self.s, r#"<path d="M{} {}L{} {}" stroke="{}" stroke-width="2" opacity=".35"/>"#, N(bw / 2.0 + (x - bw / 2.0) * t), N(y0), N(x), N(bh), p("brun")); x += bw / 9.0; } }
                    Golvtyp::Kakel | Golvtyp::Sten => { w!(self.s, r#"<g stroke="{}" stroke-width="2" opacity=".4">"#, p("gra")); let t = (y0 - bh * 0.42) / (bh - bh * 0.42); let mut x = -bw * 0.5; while x < bw * 1.5 { w!(self.s, r#"<path d="M{} {}L{} {}"/>"#, N(bw / 2.0 + (x - bw / 2.0) * t), N(y0), N(x), N(bh)); x += bw / 8.0; } let mut yy = y0; let mut st = 8.0; while yy < bh { w!(self.s, r#"<path d="M0 {}h{}"/>"#, N(yy), N(bw)); yy += st; st *= 1.5; } self.s.push_str("</g>"); }
                    Golvtyp::Matta => { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="8" fill="none" stroke="{}" stroke-width="5" opacity=".5"/>"#, N(bw * 0.1), N(y0 + (bh - y0) * 0.2), N(bw * 0.8), N((bh - y0) * 0.6), p("gul_ljus")); }
                    Golvtyp::Metall => { let mut yy = y0 + 10.0; while yy < bh { w!(self.s, r#"<path d="M0 {}h{}" stroke="{}" stroke-width="2"/>"#, N(yy), N(bw), p("gra_mork")); yy += 16.0; } }
                }
                w!(self.s, r#"<rect y="{}" width="{}" height="8" fill="{}"/>"#, N(y0 - 8.0), N(bw), p("brun"));
            }
            Fonster(x) => {
                let (fx, fy, fw, fh) = (bw * x, bh * 0.14, bw * 0.2, bh * 0.3);
                let ute = p(if self.natt { "bla_mork" } else if self.tid == "kvall" { "orange_ljus" } else { "himmel" });
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{ute}"/>"#, N(fx), N(fy), N(fw), N(fh));
                if self.natt { w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(fx + fw * 0.7), N(fy + fh * 0.3), N(fh * 0.1), p("gul_ljus")); }
                else { w!(self.s, r#"<path d="M{} {}Q{} {} {} {}V{}H{}Z" fill="{}"/>"#, N(fx), N(fy + fh * 0.75), N(fx + fw / 2.0), N(fy + fh * 0.6), N(fx + fw), N(fy + fh * 0.72), N(fy + fh), N(fx), p(self.sasong("gron_ljus"))); }
                if self.vader == "regn" { w!(self.s, r#"<g stroke="{}" stroke-width="1.5">"#, p("bla_ljus")); for _ in 0..8 { let x = fx + self.r.f() * fw; let y = fy + self.r.f() * fh * 0.8; w!(self.s, r#"<path d="M{} {}l-3 8"/>"#, N(x), N(y)); } self.s.push_str("</g>"); }
                w!(self.s, r#"<g fill="none" stroke="{v}"><rect x="{}" y="{}" width="{}" height="{}" stroke-width="8"/><path d="M{} {}v{}M{} {}h{}" stroke-width="6"/></g>"#, N(fx), N(fy), N(fw), N(fh), N(fx + fw / 2.0), N(fy), N(fh), N(fx), N(fy + fh / 2.0), N(fw), v = p("vit"));
            }
            Dorr(x) => { let (dx, dw) = (bw * x, bw * 0.13); let my = self.y(self.m.mark - 0.02); w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width="5"/><circle cx="{}" cy="{}" r="4" fill="{}"/>"#, N(dx), N(my - bh * 0.5), N(dw), N(bh * 0.5), p("brun"), p("brun_mork"), N(dx + dw * 0.82), N(my - bh * 0.25), p("gul_mork")); }
            Skoltavla => { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width="8"/><path d="M{} {}q20-12 40 0t40 0M{} {}h{}" stroke="{}" stroke-width="2.5" fill="none" opacity=".8"/>"#, N(bw * 0.22), N(bh * 0.08), N(bw * 0.56), N(bh * 0.3), p("gron_mork"), p("brun"), N(bw * 0.28), N(bh * 0.18), N(bw * 0.28), N(bh * 0.28), N(bw * 0.25), p("vit")); }
            Bankrader => { let y0 = self.mark_topp; for k in 0..4 { let x = bw * (0.08 + k as f32 * 0.24); w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="8" fill="{}"/><rect x="{}" y="{}" width="5" height="{}" fill="{}"/><rect x="{}" y="{}" width="5" height="{}" fill="{}"/>"#, N(x), N(y0 + 4.0), N(bw * 0.16), p("brun"), N(x + 4.0), N(y0 + 12.0), N(bh * 0.05), p("brun_mork"), N(x + bw * 0.16 - 9.0), N(y0 + 12.0), N(bh * 0.05), p("brun_mork")); } }
            Bokhyllor => {
                let (t, b) = (bh * 0.08, self.y(self.m.mark - 0.04));
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(bw * 0.04), N(t), N(bw * 0.92), N(b - t), p("brun_mork"));
                let hyll = 4; let hh = (b - t) / hyll as f32;
                for i in 0..hyll { let y = t + i as f32 * hh; let mut x = bw * 0.05; while x < bw * 0.94 { let bb = 6.0 + self.r.f() * 8.0; let bt = hh * (0.55 + self.r.f() * 0.35); w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(x), N(y + hh - bt - 4.0), N(bb), N(bt), p(*self.r.val(&["rod", "bla", "gron", "gul_mork", "lila", "orange", "turkos", "rod_mork", "bla_mork"]))); x += bb + 1.5; } w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="5" fill="{}"/>"#, N(bw * 0.04), N(y + hh - 4.0), N(bw * 0.92), p("brun")); }
            }
            Disk(f) => { let y0 = self.y(self.m.mark - 0.08); w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><rect x="{}" y="{}" width="{}" height="8" fill="{}"/>"#, N(bw * 0.45), N(y0 - bh * 0.18), N(bw * 0.55), N(bh * 0.2), p(f), N(bw * 0.43), N(y0 - bh * 0.18 - 6.0), N(bw * 0.57), p("brun_ljus")); }
            Koksskap => {
                let f = p("vit"); let y0 = self.y(self.m.mark - 0.02);
                for k in 0..4 { let x = bw * (0.02 + k as f32 * 0.14); w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{f}" stroke="{g}" stroke-width="2"/><rect x="{}" y="{}" width="{}" height="{}" fill="{f}" stroke="{g}" stroke-width="2"/>"#, N(x), N(bh * 0.06), N(bw * 0.13), N(bh * 0.2), N(x), N(y0 - bh * 0.22), N(bw * 0.13), N(bh * 0.22), g = p("gra")); }
                w!(self.s, r#"<rect x="0" y="{}" width="{}" height="8" fill="{}"/><rect x="{}" y="{}" width="{}" height="6" fill="{}"/>"#, N(y0 - bh * 0.22 - 6.0), N(bw * 0.58), p("gra_mork"), N(bw * 0.3), N(y0 - bh * 0.22 - 10.0), N(bw * 0.1), p("mork"));
            }
            Hyllor => { for k in 0..3 { let y = bh * (0.12 + k as f32 * 0.17); w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="6" fill="{}"/>"#, N(bw * 0.04), N(y + bh * 0.11), N(bw * 0.5), p("gra")); let mut x = bw * 0.05; while x < bw * 0.52 { let bb = 10.0 + self.r.f() * 10.0; w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="2" fill="{}"/>"#, N(x), N(y + bh * 0.11 - bh * 0.08), N(bb), N(bh * 0.08), p(*self.r.val(&["rod", "gul", "bla_ljus", "gron_ljus", "orange", "rosa"]))); x += bb + 3.0; } } }
            Takbalkar => { let f = p("brun_mork"); w!(self.s, r#"<path d="M0 0L{} {}L0 {}Z" fill="{f}"/><path d="M{bw} 0L{} {}L{bw} {}Z" fill="{f}"/>"#, N(bw * 0.3), N(0.0), N(bh * 0.5), N(bw * 0.7), N(0.0), N(bh * 0.5), bw = N(bw)); for k in 1..4 { w!(self.s, r#"<rect x="{}" y="0" width="10" height="{}" fill="{f}" opacity=".6"/>"#, N(bw * k as f32 / 4.0 - 5.0), N(self.y(self.m.mark - 0.02))); } }
            Tagfonster => {
                for k in 0..3 { let (x, y, w0, h0) = (bw * (0.05 + k as f32 * 0.32), bh * 0.16, bw * 0.26, bh * 0.26);
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="12" fill="{}"/><path d="M{} {}h{}v{}h{}Z" fill="{}"/><rect x="{}" y="{}" width="{}" height="{}" rx="12" fill="none" stroke="{}" stroke-width="7"/>"#, N(x), N(y), N(w0), N(h0), p(if self.natt { "bla_mork" } else { "himmel" }), N(x), N(y + h0 * 0.65), N(w0), N(h0 * 0.35), N(-w0), p(self.sasong("gron")), N(x), N(y), N(w0), N(h0), p("gra_mork")); }
                for k in 0..4 { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="8" fill="{}"/>"#, N(bw * (0.02 + k as f32 * 0.25)), N(bh * 0.5), N(bw * 0.2), N(bh * 0.25), p("bla")); }
            }
            Rymdskepp => {
                let (cx, cy, r) = (bw * 0.5, bh * 0.32, bh * 0.2);
                w!(self.s, r#"<circle cx="{cx}" cy="{cy}" r="{}" fill="{}"/><circle cx="{cx}" cy="{cy}" r="{r}" fill="{}"/>"#, N(r + 12.0), p("gra"), p("svart"), cx = N(cx), cy = N(cy), r = N(r));
                for _ in 0..12 { let a = self.r.f() * std::f32::consts::TAU; let d = self.r.f() * r * 0.9; w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(cx + a.cos() * d), N(cy + a.sin() * d), N(1.0 + self.r.f() * 1.5), p("gul_ljus")); }
                for k in 0..6 { w!(self.s, r#"<rect x="{}" y="{}" width="16" height="10" rx="2" fill="{}"/>"#, N(bw * (0.06 + k as f32 * 0.03)), N(bh * 0.5), p(["rod", "gron_ljus", "gul"][k % 3])); }
                w!(self.s, r#"<path d="M0 {}h{}M0 {}h{}" stroke="{}" stroke-width="3"/>"#, N(bh * 0.6), N(bw), N(bh * 0.1), N(bw), p("gra"));
            }
            Tavlor => { for k in 0..2 { let x = bw * (0.5 + k as f32 * 0.22); let f = *self.r.val(&["rod_ljus", "bla_ljus", "gul", "gron_ljus"]); w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width="5"/><path d="M{} {}l{} {}l{} {}Z" fill="{}"/>"#, N(x), N(bh * 0.18), N(bw * 0.12), N(bh * 0.14), p("himmel"), p("brun_mork"), N(x + 3.0), N(bh * 0.32 - 2.0), N(bw * 0.05), N(-bh * 0.08), N(bw * 0.06), N(bh * 0.08), p(f)); } }
        }
    }
    fn himmel_lager(&mut self, a: &'static str, b: &'static str) {
        let t = TIDER.iter().find(|t| t.namn == self.tid).unwrap_or(&TIDER[0]);
        let rymd = a == "svart";
        let (mut lo, mut hi) = if rymd { (a, b) } else { t.himmel.unwrap_or((a, b)) };
        if matches!(self.vader, "regn" | "aska") && !rymd { lo = "gra"; hi = if self.vader == "aska" { "gra_mork" } else { "gra_ljus" }; }
        if self.vader == "dimma" && !rymd { lo = "gra_ljus"; hi = "gra_ljus"; }
        self.himmel = (lo, hi);
        let (bw, bh) = (self.bw, self.bh);
        let gid = format!("h{}", self.r.f().to_bits() % 1_000_000);
        w!(self.s, r#"<defs><linearGradient id="{gid}" x2="0" y2="1"><stop offset="0" stop-color="{}"/><stop offset="1" stop-color="{}"/></linearGradient></defs><rect width="{}" height="{}" fill="url(#{gid})"/>"#, p(hi), p(lo), N(bw), N(bh));
        let natt = self.natt || rymd;
        if natt { w!(self.s, r#"<g fill="{}">"#, p("gul_ljus")); for _ in 0..34 { w!(self.s, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(self.r.f() * bw), N(self.r.f() * bh * 0.6), N(0.8 + self.r.f() * 1.6)); } self.s.push_str("</g>"); }
        let sol = !matches!(self.vader, "regn" | "aska" | "dimma" | "molnigt");
        if self.natt && !rymd { w!(self.s, r#"<circle cx="{}" cy="{}" r="22" fill="{}"/><circle cx="{}" cy="{}" r="20" fill="{}"/>"#, N(bw * (0.5 + self.ljus * 0.32)), N(bh * 0.16), p("gul_ljus"), N(bw * (0.5 + self.ljus * 0.32) + 9.0), N(bh * 0.16 - 5.0), p(hi)); }
        else if !rymd && sol && !self.utan_sol {
            let (r, f) = match self.tid { "kvall" => (34, "orange"), "morgon" => (30, "gul_ljus"), _ => (26, "gul") };
            let y = if self.tid == "kvall" || self.tid == "morgon" { bh * 0.42 } else { bh * 0.15 };
            w!(self.s, r#"<circle cx="{}" cy="{}" r="{r}" fill="{}"/>"#, N(bw * (0.5 + self.ljus * (0.22 + self.r.f() * 0.15))), N(y), p(f));
        }
        if !rymd {
            let (n, grå) = match self.vader { "molnigt" => (6, false), "regn" | "aska" => (7, true), "dimma" => (0, false), _ => (2 + (self.r.f() * 2.0) as usize, false) };
            for i in 0..n {
                let m = moln_svg(&format!("{gid}{i}"), 0.9 + self.r.f() * 0.9);
                let m = if grå { m.replacen(p("vit"), p(if self.vader == "aska" { "gra_mork" } else { "gra" }), 1) } else { m };
                w!(self.s, r#"<g transform="translate({} {})" opacity=".95">{m}</g>"#, N(self.r.f() * bw), N(bh * (0.08 + self.r.f() * 0.2)));
            }
            if self.vader == "klart" || self.vader.is_empty() { if self.r.f() < 0.5 && !natt { // en liten flock i plogform: fåglarna aldrig ovanpå varandra
                let (x0, y0) = (bw * (0.2 + self.r.f() * 0.5), bh * (0.1 + self.r.f() * 0.12)); let n = 2 + (self.r.f() * 3.0) as usize;
                for k in 0..n { let s = 0.8 + self.r.f() * 0.5; let sida = if k % 2 == 0 { 1.0 } else { -1.0 }; let steg = ((k + 1) / 2) as f32; let (x, y) = (x0 + sida * steg * 22.0, y0 + steg * 9.0 + (self.r.f() - 0.5) * 3.0);
                    w!(self.s, r#"<path d="M{} {}q{} {} {} 0q{} {} {} 0" stroke="{}" stroke-width="2" fill="none"/>"#, N(x), N(y), N(4.0 * s), N(-4.0 * s), N(8.0 * s), N(4.0 * s), N(-4.0 * s), N(8.0 * s), p("mork")); } } }
        }
    }
    /// Antik stad på en kulle, sedd lite uppifrån. Hus = kuber: framsida, skuggsida (bort från solen) och platt tak.
    /// Raderna ritas bakifrån och fram; husen krymper uppåt kullen (perspektiv). Få punkter per form.
    fn stadsvy(&mut self) {
        let (bw, bh) = (self.bw, self.bh);
        let l = self.ljus;
        let topp = self.y(0.40);
        let fot = self.y(0.74);
        let kulle_y = |x: f32| { let t = (x - bw * 0.5) / (bw * 0.62); fot - (fot - topp) * (1.0 - t * t).max(0.0) };
        // kullen och marken
        w!(self.s, r#"<path d="M-5 {}Q{} {} {} {}L{} {}L-5 {}Z" fill="{}"/>"#, N(fot + bh * 0.02), N(bw * 0.5), N(topp - (fot - topp) * 0.9), N(bw + 5.0), N(fot + bh * 0.02), N(bw + 5.0), N(bh), N(bh), p("sand"));
        w!(self.s, r#"<path d="M-5 {}Q{} {} {} {}L{} {}L-5 {}Z" fill="{}"/>"#, N(self.y(0.80)), N(bw * 0.5), N(self.y(0.74)), N(bw + 5.0), N(self.y(0.79)), N(bw + 5.0), N(bh), N(bh), p("sand_ljus"));
        let mut r = Slump::ny(&format!("{}", self.r.f()));
        let vaggar = ["sand_ljus", "vit", "gul_ljus", "sand", "orange_ljus"];
        let skuggf = |f: &str| match f { "vit" => "gra_ljus", "sand_ljus" => "sand", "gul_ljus" => "sand", "sand" => "brun_ljus", _ => "brun_ljus" };
        let (my0, my1) = (self.y(0.70), self.y(0.62));
        let mur_y = move |x: f32| my0 - (my0 - my1) * ((x - bw * 0.5) / (bw * 0.5)).powi(2);
        let tempel = (bw * (0.5 + 0.12 * -l), self.y(0.455));
        let mut tempel_ritat = false;
        // husrader från toppen och nedåt
        let mut yb = topp + bh * 0.015;
        while yb < self.y(0.69) {
            let t = ((yb - topp) / (self.y(0.69) - topp)).clamp(0.0, 1.0);
            let sk = bh * (0.022 + 0.03 * t);
            if !tempel_ritat && yb > tempel.1 {
                tempel_ritat = true;
                let (tx, ty, th) = (tempel.0, tempel.1, bh * 0.10);
                // plattform med mur, sedan templet (vit sten och guld)
                w!(self.s, r#"<path d="M{} {}h{}v{}h{}Z" fill="{}" stroke="{}" stroke-width=".8"/>"#, N(tx - th * 1.6), N(ty - th * 0.18), N(th * 3.2), N(th * 0.3), N(-th * 3.2), p("sand_ljus"), p("brun_ljus"));
                let sx = if l > 0.0 { -1.0 } else { 1.0 };
                w!(self.s, r#"<path d="M{} {}l{} {}v{}l{} {}Z" fill="{}"/>"#, N(tx + sx * th * 0.45), N(ty - th * 0.18), N(sx * th * 0.25), N(-th * 0.12), N(-th * 0.75), N(-sx * th * 0.25), N(th * 0.12), p("gra_ljus"));
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width=".8"/>"#, N(tx - th * 0.45), N(ty - th * 0.95), N(th * 0.9), N(th * 0.78), p("vit"), p("gra"));
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(tx - th * 0.5), N(ty - th * 1.0), N(th * 1.0), N(th * 0.08), p("gul"));
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(tx - th * 0.12), N(ty - th * 0.62), N(th * 0.24), N(th * 0.45), p("gul_mork"));
                for k in 0..4 { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" opacity=".5"/>"#, N(tx - th * 0.4 + k as f32 * th * 0.27), N(ty - th * 0.86), N(th * 0.04), N(th * 0.66), p("gra")); }
            }
            let mut x = -r.f() * sk;
            while x < bw {
                let (hw, ht) = (sk * (1.0 + r.f() * 0.9), sk * (0.7 + r.f() * 0.7));
                if yb >= kulle_y(x + hw * 0.5) + sk * 0.4 && yb < mur_y(x + hw * 0.5) && (x + hw * 0.5 - tempel.0).abs() > bh * 0.17 || (yb > tempel.1 + bh * 0.03 && yb >= kulle_y(x + hw * 0.5) + sk * 0.4 && yb < mur_y(x + hw * 0.5)) {
                    let f = *r.val(&vaggar);
                    let sd = hw * 0.28; // sidans bredd
                    let tak = sk * 0.22;
                    // skuggsida bort från solen
                    let (fx, sx) = if l > 0.0 { (x, x - sd) } else { (x, x + hw) };
                    w!(self.s, r#"<path d="M{} {}h{}l{} {}v{}l{} {}Z" fill="{}"/>"#, N(sx.min(fx + hw).max(sx)), N(yb), N(sd), N(0.0), N(-tak), N(-ht), N(-sd), N(tak), p(skuggf(f)));
                    w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width=".6"/>"#, N(fx), N(yb - ht), N(hw), N(ht), p(f), p("brun_ljus"));
                    w!(self.s, r#"<path d="M{} {}l{} {}h{}l{} {}Z" fill="{}" stroke="{}" stroke-width=".5"/>"#, N(fx), N(yb - ht), N(if l > 0.0 { -sd } else { sd }), N(-tak), N(hw), N(if l > 0.0 { sd } else { -sd }), N(tak), p("sand_ljus"), p("brun_ljus"));
                    if r.f() < 0.75 { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(fx + hw * (0.2 + r.f() * 0.5)), N(yb - ht * 0.62), N(sk * 0.14), N(sk * 0.18), p(if self.natt { "gul_ljus" } else { "brun_mork" })); }
                    if r.f() < 0.35 { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"/>"#, N(fx + hw * 0.6), N(yb - sk * 0.36), N(sk * 0.18), N(sk * 0.36), N(sk * 0.09), p("brun_mork")); }
                }
                x += hw * (0.9 + r.f() * 0.35);
            }
            yb += sk * 0.62;
        }
        // muren med torn och port
        let mh = bh * 0.05;
        let mut d = format!("M{} {}", N(0.0), N(mur_y(0.0)));
        let mut x = 0.0; while x <= bw { w!(d, "L{} {}", N(x), N(mur_y(x))); x += bw / 16.0; }
        w!(d, "L{} {}", N(bw), N(mur_y(bw) + mh));
        let mut x = bw; while x >= 0.0 { w!(d, "L{} {}", N(x), N(mur_y(x) + mh)); x -= bw / 16.0; }
        d.push('Z');
        w!(self.s, r#"<path d="{d}" fill="{}" stroke="{}" stroke-width="1"/>"#, p("sand"), p("brun_ljus"));
        // krenelering
        let mut x = 0.0; while x < bw { w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(x), N(mur_y(x) - mh * 0.22), N(mh * 0.28), N(mh * 0.24), p("sand")); x += mh * 0.55; }
        for k in 0..6 {
            let tx = bw * (0.06 + k as f32 * 0.176);
            if (tx - bw * 0.5).abs() < bw * 0.06 { continue; }
            let (tw, th) = (mh * 1.0, mh * 1.9);
            let y0 = mur_y(tx) + mh;
            let sx = if l > 0.0 { tx - tw * 0.5 - tw * 0.25 } else { tx + tw * 0.5 };
            w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(sx), N(y0 - th + 2.0), N(tw * 0.25), N(th - 2.0), p("brun_ljus"));
            w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width=".8"/>"#, N(tx - tw * 0.5), N(y0 - th), N(tw), N(th), p("sand_ljus"), p("brun_ljus"));
            w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"/>"#, N(tx - tw * 0.08), N(y0 - th * 0.7), N(tw * 0.16), N(th * 0.22), N(tw * 0.08), p("brun_mork"));
        }
        let (gx, gy) = (bw * 0.5, mur_y(bw * 0.5) + mh);
        w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width=".8"/><path d="M{} {}v{}a{} {} 0 0 1 {} 0v{}Z" fill="{}"/>"#, N(gx - mh * 1.3), N(gy - mh * 2.1), N(mh * 2.6), N(mh * 2.1), p("sand_ljus"), p("brun_ljus"), N(gx - mh * 0.45), N(gy), N(-mh * 0.9), N(mh * 0.45), N(mh * 0.45), N(mh * 0.9), N(mh * 0.9), p("brun_mork"));
        // vägen ner från porten
        w!(self.s, r#"<path d="M{} {}C{} {} {} {} {} {}L{} {}C{} {} {} {} {} {}Z" fill="{}" opacity=".9"/>"#, N(gx - mh * 0.4), N(gy), N(gx - bw * 0.05), N(self.y(0.82)), N(gx + bw * 0.12), N(self.y(0.88)), N(gx - bw * 0.02), N(bh + 2.0), N(gx + bw * 0.16), N(bh + 2.0), N(gx + bw * 0.2), N(self.y(0.88)), N(gx + bw * 0.02), N(self.y(0.82)), N(gx + mh * 0.4), N(gy), p("gul_ljus"));
        // små vandrare på vägen (växer nedåt)
        for k in 0..6 {
            let t = 0.12 + k as f32 * 0.15 + r.f() * 0.05;
            let (px, py) = (gx + bw * 0.07 * (t * 3.0).sin() + (r.f() - 0.5) * bw * 0.02, gy + (bh - gy) * t);
            let s = 2.2 + t * 9.0;
            let f = *r.val(&["brun", "bla_mork", "rod_mork", "vit", "oliv"]);
            w!(self.s, r#"<path d="M{} {}l{} {}h{}Z" fill="{}"/><circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(px), N(py - s * 2.6), N(-s * 0.55), N(s * 2.6), N(s * 1.1), p(f), N(px), N(py - s * 2.9), N(s * 0.38), p("hud3"));
        }
        // olivlundar utanför muren: rundade kronor med skuggsida
        for _ in 0..34 {
            let x = r.f() * bw;
            let y = self.y(0.74) + r.f() * bh * 0.2;
            if (x - gx).abs() < bw * 0.12 + (y - gy) * 0.2 { continue; }
            let s = bh * (0.012 + 0.03 * ((y - self.y(0.74)) / (bh * 0.2)));
            let s2 = s * 0.62;
            w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/><circle cx="{}" cy="{}" r="{}" fill="{}"/><circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(x - s * 0.12), N(y - s), N(s * 0.24), N(s), p("brun_mork"), N(x), N(y - s * 1.3), N(s), p("oliv"), N(x - l * s * 0.42), N(y - s * 1.15), N(s2), p("gron_mork"));
        }
    }
    /// Ett träd i bakgrunden: ek (rund), oliv (bred och platt, gröngrå), cypress (smal och spetsig) eller fikon
    /// (breda flikar). Skuggsidan bort från solen, en högdager mot solen. 3–6 enkla former per träd.
    fn tradart(&mut self, x: f32, y0: f32, t: f32, kr: &str) {
        let l = self.ljus;
        let mork = p("gron_mork");
        let art = (self.r.f() * 4.0) as u8;
        match art {
            1 => { // oliv
                let k = p("oliv");
                w!(self.s, r#"<path d="M{} {}q{} {} {} {}" stroke="{}" stroke-width="{}" fill="none"/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{k}"/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{k}"/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{mork}" opacity=".35"/>"#,
                    N(x), N(y0 - t * 0.02), N(t * 0.06), N(-t * 0.2), N(-t * 0.02), N(-t * 0.42), p("brun_mork"), N(t * 0.07),
                    N(x), N(y0 - t * 0.55), N(t * 0.4), N(t * 0.2), N(x + l * t * 0.16), N(y0 - t * 0.68), N(t * 0.24), N(t * 0.14), N(x - l * t * 0.16), N(y0 - t * 0.5), N(t * 0.26), N(t * 0.13));
            }
            2 => { // cypress
                w!(self.s, r#"<path d="M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}Z" fill="{mork}"/><path d="M{} {}C{} {} {} {} {} {}" stroke="{}" stroke-width="{}" fill="none" opacity=".5"/>"#,
                    N(x), N(y0 - t * 1.25), N(x + t * 0.2), N(y0 - t * 0.8), N(x + t * 0.16), N(y0 - t * 0.2), N(x), N(y0 - t * 0.12), N(x - t * 0.16), N(y0 - t * 0.2), N(x - t * 0.2), N(y0 - t * 0.8), N(x), N(y0 - t * 1.25),
                    N(x + l * t * 0.06), N(y0 - t * 1.1), N(x + l * t * 0.14), N(y0 - t * 0.8), N(x + l * t * 0.1), N(y0 - t * 0.4), N(x + l * t * 0.04), N(y0 - t * 0.2), p("gron"), N(t * 0.05));
            }
            3 => { // fikon
                for (dx, dy, r) in [(-0.22f32, -0.5f32, 0.2f32), (0.22, -0.52, 0.2), (0.0, -0.7, 0.24), (-0.1, -0.45, 0.18), (0.12, -0.42, 0.17)] { w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{kr}"/>"#, N(x + dx * t), N(y0 + dy * t), N(r * t)); }
                w!(self.s, r#"<circle cx="{}" cy="{}" r="{}" fill="{mork}" opacity=".35"/>"#, N(x - l * t * 0.2), N(y0 - t * 0.46), N(t * 0.18));
            }
            _ => { // ek: rund krona
                w!(self.s, r#"<g fill="{kr}"><circle cx="{}" cy="{}" r="{}"/><circle cx="{}" cy="{}" r="{}"/><circle cx="{}" cy="{}" r="{}"/></g><circle cx="{}" cy="{}" r="{}" fill="{mork}" opacity=".35"/><circle cx="{}" cy="{}" r="{}" fill="{}" opacity=".45"/>"#,
                    N(x), N(y0 - t * 0.7), N(t * 0.3), N(x - t * 0.2), N(y0 - t * 0.5), N(t * 0.22), N(x + t * 0.2), N(y0 - t * 0.52), N(t * 0.22),
                    N(x - l * t * 0.18), N(y0 - t * 0.5), N(t * 0.18), N(x + l * t * 0.1), N(y0 - t * 0.8), N(t * 0.1), p("gron_ljus"));
            }
        }
    }
    /// Ortens kännetecken (efter bilder och arkeologi; inspiration, inte facit), ritade i bakgrunden vid horisonten.
    fn ortdrag(&mut self, hor: f32, vatten: Option<f32>) {
        let (bw, bh, l) = (self.bw, self.bh, self.ljus);
        let ort = self.ort.clone();
        match ort.as_str() {
            // fiskebyar vid Galileiska sjön: båtar på vattnet
            "Kapernaum" | "Betsaida" | "Magdala" | "Korasin" => if let Some(vy) = vatten {
                for k in 0..3 { let x = bw * (0.15 + k as f32 * 0.3 + self.r.f() * 0.1); let s = bh * 0.03;
                    w!(self.s, r#"<path d="M{} {}h{}l{} {}h{}z" fill="{}"/><path d="M{} {}v{}l{} {}z" fill="{}"/>"#, N(x - s), N(vy + s * 0.6), N(s * 2.0), N(-s * 0.4), N(s * 0.5), N(-s * 1.2), p("brun_mork"), N(x), N(vy + s * 0.6), N(-s * 1.8), N(s * 0.9), N(s * 1.5), p("vit")); }
            },
            // Caesarea Filippi: hög klippa med Pans grotta, nischer för statyer och källan vid foten
            "Caesarea" | "Cesarea" => {
                let (x0, w0) = (if l > 0.0 { bw * 0.52 } else { bw * 0.02 }, bw * 0.46);
                w!(self.s, r#"<path d="M{} {}L{} {}L{} {}L{} {}L{} {}Z" fill="{}" stroke="{}" stroke-width="1.5"/>"#, N(x0), N(hor), N(x0 + w0 * 0.05), N(hor - bh * 0.3), N(x0 + w0 * 0.6), N(hor - bh * 0.34), N(x0 + w0), N(hor - bh * 0.26), N(x0 + w0), N(hor), p("sand"), p("brun_ljus"));
                w!(self.s, r#"<path d="M{} {}l{} {}l{} {}M{} {}l{} {}" stroke="{}" stroke-width="1.5" fill="none" opacity=".5"/>"#, N(x0 + w0 * 0.4), N(hor - bh * 0.32), N(w0 * 0.03), N(bh * 0.1), N(-w0 * 0.02), N(bh * 0.08), N(x0 + w0 * 0.8), N(hor - bh * 0.25), N(-w0 * 0.03), N(bh * 0.12), p("brun"));
                w!(self.s, r#"<path d="M{} {}q{} {} {} 0z" fill="{}"/>"#, N(x0 + w0 * 0.12), N(hor), N(w0 * 0.14), N(-bh * 0.2), N(w0 * 0.28), p("mork"));
                for k in 0..4 { let nx = x0 + w0 * (0.5 + k as f32 * 0.11); w!(self.s, r#"<path d="M{} {}v{}a{} {} 0 0 1 {} 0v{}z" fill="{}"/>"#, N(nx), N(hor - bh * 0.06), N(-bh * 0.05), N(w0 * 0.03), N(w0 * 0.03), N(w0 * 0.06), N(bh * 0.05), p("brun_ljus")); }
                w!(self.s, r#"<path d="M{} {}q{} {} {} {}" stroke="{}" stroke-width="{}" fill="none" opacity=".8"/>"#, N(x0 + w0 * 0.26), N(hor), N(-w0 * 0.1), N(bh * 0.03), N(-w0 * 0.3), N(bh * 0.06), p("bla_ljus"), N(bh * 0.012));
            }
            // gerasenernas land: brant sluttning ner mot sjön och gravgrottor i berget
            "Gerasa" | "Gadara" => {
                let x0 = if l > 0.0 { bw * 0.55 } else { 0.0 };
                w!(self.s, r#"<path d="M{} {}C{} {} {} {} {} {}L{} {}Z" fill="{}" stroke="{}" stroke-width="1.5"/>"#, N(x0), N(hor - bh * 0.04), N(x0 + bw * 0.08), N(hor - bh * 0.06), N(x0 + bw * 0.22), N(hor - bh * 0.28), N(x0 + bw * 0.45), N(hor - bh * 0.29), N(x0 + bw * 0.45), N(hor - bh * 0.04), p("oliv"), p("gron_mork"));
                w!(self.s, r#"<path d="M{} {}C{} {} {} {} {} {}" stroke="{}" stroke-width="{}" fill="none" opacity=".5"/>"#, N(x0 + bw * 0.05), N(hor), N(x0 + bw * 0.12), N(hor - bh * 0.03), N(x0 + bw * 0.2), N(hor - bh * 0.18), N(x0 + bw * 0.3), N(hor - bh * 0.24), p("brun_ljus"), N(bh * 0.01));
                for k in 0..3 { let gx = x0 + bw * (0.24 + k as f32 * 0.06); let gy = hor - bh * (0.04 + k as f32 * 0.06); w!(self.s, r#"<path d="M{} {}v{}a{} {} 0 0 1 {} 0v{}z" fill="{}"/>"#, N(gx), N(gy), N(-bh * 0.03), N(bw * 0.012), N(bw * 0.012), N(bw * 0.024), N(bh * 0.03), p("mork")); }
            }
            // Jeriko: palmoas
            "Jeriko" => { for k in 0..7 { let x = bw * (0.05 + k as f32 * 0.14); let h = bh * (0.1 + self.r.f() * 0.06);
                w!(self.s, r#"<path d="M{} {}q{} {} {} {}" stroke="{}" stroke-width="{}" fill="none"/>"#, N(x), N(hor), N(bw * 0.01), N(-h * 0.5), N(0.0), N(-h), p("brun"), N(bh * 0.008));
                for a in [-2.6f32, -2.0, -1.2, -0.6, -0.1] { w!(self.s, r#"<path d="M{} {}q{} {} {} {}" stroke="{}" stroke-width="{}" fill="none" stroke-linecap="round"/>"#, N(x), N(hor - h), N(a.cos() * h * 0.3), N(-h * 0.15), N(a.cos() * h * 0.5), N(a.sin().abs() * h * 0.1), p("gron"), N(bh * 0.01)); } } }
            // Olivberget, Getsemane, Betania, Betfage: lunder av gamla olivträd med knotiga stammar
            "Betania" | "Betfage" | "Getsemane" | "Olivberget" => { for k in 0..6 { let x = bw * (0.08 + k as f32 * 0.17); let s = bh * 0.05;
                w!(self.s, r#"<path d="M{} {}c{} {} {} {} {} {}" stroke="{}" stroke-width="{}" fill="none"/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}"/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}" opacity=".45"/>"#,
                    N(x), N(hor), N(s * 0.3), N(-s * 0.4), N(-s * 0.3), N(-s * 0.8), N(0.0), N(-s * 1.2), p("brun_mork"), N(s * 0.25), N(x), N(hor - s * 1.5), N(s * 1.3), N(s * 0.6), p("oliv"), N(x - l * s * 0.4), N(hor - s * 1.35), N(s * 0.8), N(s * 0.35), p("gron_mork")); } }
            // Tyrus och Sidon: hamn med segelskepp
            "Tyrus" | "Sidon" => { let vy = vatten.unwrap_or(hor);
                for k in 0..2 { let x = bw * (0.3 + k as f32 * 0.35); let s = bh * 0.05;
                    w!(self.s, r#"<path d="M{} {}h{}l{} {}h{}z" fill="{}"/><path d="M{} {}v{}" stroke="{}" stroke-width="2"/><path d="M{} {}h{}v{}h{}z" fill="{}"/>"#, N(x - s * 1.4), N(vy), N(s * 2.8), N(-s * 0.5), N(s * 0.6), N(-s * 1.8), p("brun_mork"), N(x), N(vy), N(-s * 2.2), p("brun_mork"), N(x - s * 0.7), N(vy - s * 2.0), N(s * 1.4), N(s * 1.2), N(-s * 1.4), p("rod_ljus")); } }
            // Nasaret: terrasser på kullen bakom byn
            "Nasaret" => {
                w!(self.s, r#"<path d="M{} {}Q{} {} {} {}Z" fill="{}"/>"#, N(bw * 0.05), N(hor), N(bw * 0.5), N(hor - bh * 0.32), N(bw * 0.95), N(hor), p("oliv"));
                for k in 0..4 { let t = (k as f32 + 1.0) / 5.0; let y = hor - bh * 0.16 * t * 0.95; let hw = bw * 0.45 * (1.0 - t * 0.85);
                    w!(self.s, r#"<path d="M{} {}h{}" stroke="{}" stroke-width="{}" opacity=".7"/>"#, N(bw * 0.5 - hw), N(y), N(hw * 2.0), p("brun_ljus"), N(bh * 0.005)); }
                for k in 0..5 { let x = bw * (0.38 + k as f32 * 0.06); let y = hor - bh * (0.1 + (k % 2) as f32 * 0.03); w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width=".8"/>"#, N(x), N(y), N(bw * 0.04), N(bh * 0.025), p("sand_ljus"), p("brun_ljus")); }
            }
            // Jerusalem på avstånd: muren och templet på kullen
            "Jerusalem" => { let (x0, w0) = (bw * 0.3, bw * 0.4);
                w!(self.s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" opacity=".8"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}" opacity=".85"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, N(x0), N(hor - bh * 0.04), N(w0), N(bh * 0.04), p("sand"), N(x0 + w0 * 0.4), N(hor - bh * 0.1), N(w0 * 0.2), N(bh * 0.06), p("vit"), N(x0 + w0 * 0.4), N(hor - bh * 0.105), N(w0 * 0.2), N(bh * 0.008), p("gul")); }
            _ => {}
        }
    }
    fn sasong(&self, f: &'static str) -> &'static str { match (self.arstid.mark, gron(f)) { (Some((a, _)), true) => a, _ => f } }
    fn sasong_morkt(&self, f: &'static str) -> &'static str { match (self.arstid.mark, gron(f)) { (Some((_, b)), true) => b, _ => f } }
}

fn vader_overlag(s: &mut String, vader: &str, bw: f32, bh: f32, r: &mut Slump) {
    match vader {
        "regn" | "aska" => {
            w!(s, r#"<g stroke="{}" stroke-width="2" opacity=".7" stroke-linecap="round">"#, p("bla_ljus"));
            for _ in 0..(bw * bh / 2500.0) as usize { let (x, y) = (r.f() * (bw + 40.0), r.f() * bh); w!(s, r#"<path d="M{} {}l-6 16"/>"#, N(x), N(y)); }
            s.push_str("</g>");
            w!(s, r#"<rect width="{}" height="{}" fill="{}" opacity=".18"/>"#, N(bw), N(bh), p("bla_mork"));
            if vader == "aska" { let x = bw * (0.2 + r.f() * 0.6); w!(s, r#"<path d="M{} 0L{} {}L{} {}L{} {}L{} {}L{} {}Z" fill="{}" stroke="{}" stroke-width="2"/>"#, N(x), N(x - 18.0), N(bh * 0.2), N(x - 2.0), N(bh * 0.2), N(x - 16.0), N(bh * 0.42), N(x + 14.0), N(bh * 0.15), N(x + 2.0), N(bh * 0.15), p("gul_ljus"), p("gul")); }
        }
        "sno" => { w!(s, r#"<g fill="{}">"#, p("vit")); for _ in 0..(bw * bh / 2200.0) as usize { w!(s, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(r.f() * bw), N(r.f() * bh), N(1.5 + r.f() * 2.5)); } s.push_str("</g>"); }
        "dimma" => {
            // mjuk dimma: genomskinlig upptill, tätast kring marken
            let id = format!("d{}", (r.f() * 1e6) as u32);
            w!(s, r#"<defs><linearGradient id="{id}" x2="0" y2="1"><stop offset="0" stop-color="{v}" stop-opacity=".1"/><stop offset=".65" stop-color="{v}" stop-opacity=".7"/><stop offset="1" stop-color="{v}" stop-opacity=".45"/></linearGradient></defs><rect width="{}" height="{}" fill="url(#{id})"/>"#, N(bw), N(bh), v = p("vit"));
        }
        "blast" => {
            w!(s, r#"<g stroke="{}" stroke-width="2.5" fill="none" opacity=".8" stroke-linecap="round">"#, p("vit"));
            for _ in 0..5 { let (x, y) = (r.f() * bw * 0.8, bh * (0.15 + r.f() * 0.6)); w!(s, r#"<path d="M{} {}h{}q{} 0 {} -{}q0 -{} -{} -{}"/>"#, N(x), N(y), N(bw * 0.15), N(14.0), N(14.0), N(12.0), N(8.0), N(8.0), N(4.0)); }
            s.push_str("</g>");
            for _ in 0..6 { w!(s, r#"<ellipse cx="{}" cy="{}" rx="5" ry="2.5" fill="{}" transform="rotate({} {} {})"/>"#, N(r.f() * bw), N(r.f() * bh * 0.8), p(*r.val(&["orange", "gul_mork", "gron_ljus"])), (r.f() * 180.0) as i32, N(r.f() * bw), N(r.f() * bh)); }
        }
        _ => {}
    }
}

pub fn bakgrund(bw: f32, bh: f32, miljo: &str, tid: &str, vader: &str, arstid: &str, fro: &str, utan_sol: bool) -> Bakgrund { bakgrund_med(bw, bh, miljo, tid, vader, arstid, fro, utan_sol, false, 0.0) }

/// som `bakgrund`, med en egenritad flod genom landskapet
pub fn bakgrund_med(bw: f32, bh: f32, miljo: &str, tid: &str, vader: &str, arstid: &str, fro: &str, utan_sol: bool, med_flod: bool, skift: f32) -> Bakgrund {
    let m = MILJOER.iter().find(|x| x.namn == miljo).unwrap_or(&MILJOER[0]);
    let t = TIDER.iter().find(|x| x.namn == tid).unwrap_or(&TIDER[0]);
    let a = ARSTIDER.iter().find(|x| x.namn == arstid).unwrap_or(&ARSTIDER[0]);
    let mut r = R { s: String::new(), bw, bh, r: Slump::ny(&format!("{fro}{miljo}{}", hash(tid))), tid, natt: t.natt, utan_sol, arstid: a, himmel: ("himmel", "bla_ljus"), mark_topp: bh * (m.mark - skift), m, vader, mellan: String::new(), staket_y: None, skift, ljus: if hash(&format!("{fro}{miljo}ljus")) % 5 < 2 { -1.0 } else { 1.0 }, ort: fro.to_string(), hinder: Vec::new() };
    for l in m.lager { r.lager(l); }
    if med_flod && !m.inne && m.vatten.is_none() { let hz = if m.inne { bh * 0.42 } else { bh * (m.mark - 0.2).max(0.35) }; let t = r.mark_topp - (r.mark_topp - hz) * 0.45; flod(&mut r.s, bw, bh, t, fro); }
    let mut ov = String::new();
    if !m.inne { vader_overlag(&mut ov, vader, bw, bh, &mut Slump::ny(&format!("v{fro}"))); }
    if let Some((c, o)) = t.tona { let o = if m.inne { o * 0.5 } else { o }; w!(ov, r#"<rect width="{}" height="{}" fill="{}" opacity="{}" style="mix-blend-mode:multiply"/>"#, N(bw), N(bh), p(c), o); }
    if a.sno && !m.inne && vader != "sno" { w!(ov, r#"<g fill="{}" opacity=".8">"#, p("vit")); let mut rr = Slump::ny(fro); for _ in 0..20 { w!(ov, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(rr.f() * bw), N(rr.f() * bh * 0.7), N(1.0 + rr.f() * 1.5)); } ov.push_str("</g>"); }
    // förgrund: växter/stenar i ett hörn, ibland en gren uppifrån (inte i varje ruta)
    let mut fg = String::new();
    let mut fr = Slump::ny(&format!("f{fro}{miljo}"));
    let gront = m.lager.iter().any(|l| matches!(l, Lager::Gras));
    let sten = matches!(miljo, "oken" | "oas" | "strand" | "berg" | "fjalltopp" | "grotta" | "manen" | "antik_stad");
    if !m.inne && !matches!(miljo, "vit" | "hav" | "undervatten" | "rymd") && fr.f() < 0.65 {
        let vanster = fr.f() < 0.5;
        let x0 = if vanster { 0.0 } else { bw };
        let dir = if vanster { 1.0 } else { -1.0 };
        let hgt = bh * (0.14 + fr.f() * 0.1);
        if gront && !a.sno {
            let f = p(a.mark.map(|m| m.1).unwrap_or("gron_mork"));
            w!(fg, r#"<g fill="{f}">"#);
            for i in 0..7 { let bx = x0 + dir * (i as f32 * hgt * 0.13); let topp = hgt * (0.55 + fr.f() * 0.5); w!(fg, r#"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z"/>"#, N(bx - 5.0), N(bh), N(bx + dir * (fr.f() * 10.0)), N(bh - topp * 0.6), N(bx + dir * (6.0 + fr.f() * 14.0)), N(bh - topp), N(bx + 4.0), N(bh - topp * 0.5), N(bx + 7.0), N(bh)); }
            fg.push_str("</g>");
        } else if sten || gront {
            let c = p(if a.sno { "vit" } else { "gra_mork" });
            w!(fg, r#"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="{c}"/>"#, N(x0), N(bh), N(x0), N(bh - hgt), N(x0 + dir * hgt * 0.9), N(bh - hgt * 0.55), N(x0 + dir * hgt * 1.5), N(bh - hgt * 0.2), N(x0 + dir * hgt * 1.7), N(bh));
        }
        // gren uppifrån i skog/djungel/park
        if matches!(miljo, "skog" | "skogsstig" | "djungel" | "park") && fr.f() < 0.5 {
            let (gx, f) = (if vanster { bw } else { 0.0 }, p(*a.krona.first().unwrap_or(&"gron_mork")));
            w!(fg, r#"<path d="M{gx} -2Q{} {} {} {}" stroke="{}" stroke-width="6" fill="none"/><g fill="{f}">"#, N(gx - dir * bw * 0.12), N(bh * 0.08), N(gx - dir * bw * 0.22), N(bh * 0.05), p("brun_mork"), gx = N(gx));
            for i in 0..6 { w!(fg, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}"/>"#, N(gx - dir * bw * (0.05 + i as f32 * 0.035)), N(bh * (0.03 + (i % 2) as f32 * 0.04)), N(bh * 0.045), N(bh * 0.025)); }
            fg.push_str("</g>");
        }
    }
    // partiklar i luften: pollen, damm, eldflugor, sand
    let mut pr = Slump::ny(&format!("p{fro}"));
    let (pf, po, n) = match (miljo, t.natt) {
        (_, true) if !m.inne => ("gul_ljus", 0.85, 10),
        ("oken" | "oas" | "antik_stad" | "antik_by", _) => ("sand_ljus", 0.6, 16),
        ("ang" | "park" | "skog" | "skogsstig" | "djungel" | "by" | "bondgard" | "aker", _) => ("gul_ljus", 0.55, 14),
        (_, _) if m.inne => ("vit", 0.35, 8),
        _ => ("vit", 0.0, 0),
    };
    if n > 0 && vader != "regn" && vader != "sno" { w!(ov, r#"<g fill="{}" opacity="{po}">"#, p(pf)); for _ in 0..n { w!(ov, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(pr.f() * bw), N(bh * (0.15 + pr.f() * 0.7)), N(0.8 + pr.f() * 1.4)); } ov.push_str("</g>"); }
    // horisonten: inomhus ögonhöjd, utomhus strax över marklinjen (där kullar/hav möter himlen)
    let horisont = if m.inne { bh * (0.42 - skift) } else { bh * ((m.mark - 0.2).max(0.35) - skift) };
    if !m.inne && miljo != "stadsvy" { let vy = m.vatten.map(|v| v * bh); r.ortdrag(horisont, vy); }
    let svg = format!(r#"<g data-ljus="{}"/>{}"#, r.ljus as i32, r.s);
    Bakgrund { svg, mark_y: bh * (m.mark - skift).min(0.97), overlay: ov, inne: m.inne, vatten_y: m.vatten.map(|v| v * bh), krona: a.krona, kala: a.kala, horisont, forgrund: fg, mellan: r.mellan, staket_y: r.staket_y, ljus: r.ljus, hinder: r.hinder }
}
