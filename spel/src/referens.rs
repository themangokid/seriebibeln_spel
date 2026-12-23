//! Referensen (2026-12-23): skriftrullen med en scen i, när någon berättar om en person ur Skriften. Samma bild i ett moln är en riktig dröm. Vad som finns i den: design/referenser.rs.
//! Utseendet, inifrån och ut: drömhimmel (ovalt fönster) · stjärnor eller ljus · kullar och mark · figurerna · dis vid fötterna · en färgslöja ·
//! en mjuk kant som löser upp allt mot molnet · molntussarna som andas · gnistor · ett spår av små moln från den som berättar.
//! Allt är vektorer. Det som rör sig är egna delar som bara flyttas med sin matris, så att inget görs om i grafikkortet varje bildruta.
use serieverk::svg::N; use crate::{bild::DEL, docka, rigg::{Ansikte, Klipp}};
use std::fmt::Write;
#[path = "../design/referenser.rs"] pub mod seed;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Ton { Natt, Gryning, Skymning, Guld }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Mark { Kullar, Berg, Golv, Lund, Hav, Manna, Klippa, Grav }
/// bubblans form: moln (en dröm), eller fyrkantig när det passar bättre – serieruta (något som hände), skriftrulle (det står skrivet), guldram (en gammal bild)
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Form { Moln, Ruta, Rulle, Ram }
pub struct Ref { pub namn: &'static str, pub ton: Ton, pub mark: Mark, pub fig: &'static [(&'static str, &'static str, f32, Klipp, f32)], pub sak: &'static [(&'static str, f32, f32, f32)], pub ljus: Option<f32>, pub form: Form }
pub fn nr(namn: &str) -> Option<u8> { seed::REFERENSER.iter().position(|r| r.namn == namn).map(|i| i as u8) }

/// läget: vilken som visas, hur öppen den är (0–1) och vilken som ska visas
#[derive(Clone, Copy, Default, Debug)] pub struct Lage { pub nu: Option<u8>, pub vill: Option<u8>, pub oppen: f32, pub t: f32, /// den som berättar (aktörens nummer)
    pub vem: Option<usize> }
impl Lage {
    /// öppnas på 1,2 s, stängs på 0,5 s; byts personen stängs den gamla drömmen först
    pub fn steg(&mut self, dt: f32) { if self.nu.is_some() { self.t += dt; } if self.nu == self.vill && self.nu.is_some() { self.oppen = (self.oppen + dt / 1.2).min(1.0); } else if self.oppen > 0.0 { self.oppen = (self.oppen - dt / 0.5).max(0.0); if self.oppen == 0.0 { self.nu = None; } } if self.oppen == 0.0 && self.vill != self.nu { self.nu = self.vill; self.t = 0.0; } }
}
/// fönstrets halva bredd och höjd, och molnets kant utanför (i bildens enheter, 1280 × 720)
pub const A: f32 = 368.0; pub const B: f32 = 182.0; const KANT: f32 = 47.0;
/// bubblans mitt: högt upp på den sida där den som berättar inte står
pub fn mitt(w: f32, h: f32, huvud_x: f32) -> (f32, f32) { let _ = h; (if huvud_x < w * 0.55 { w - A - KANT - 34.0 } else { A + KANT + 34.0 }, B + KANT + 14.0) }
/// ytan som andra bubblor och textrutan ska hålla sig ifrån
pub fn yta(w: f32, h: f32, huvud_x: f32) -> (f32, f32, f32, f32) { let (x, y) = mitt(w, h, huvud_x); (x - A - KANT * 0.8, y - B - KANT * 0.8, 2.0 * A + KANT * 1.6, 2.0 * B + KANT * 1.6) }

/// (himlen uppe, himlen nere, bakre kullen, främre kullen, marken, slöjan, slöjans styrka)
fn farger(t: Ton) -> (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, f32) { match t {
    Ton::Natt => ("#2c2a63", "#a48fd0", "#6d64a8", "#574f93", "#8579b8", "#8f7fe0", 0.20),
    Ton::Gryning => ("#f3a99a", "#fdebc8", "#e2b3bd", "#cf97ab", "#ecc9a8", "#ffd9b0", 0.20),
    Ton::Skymning => ("#7a5fa6", "#f6bda4", "#a57fae", "#8a679c", "#c99ba8", "#e0a0c8", 0.18),
    Ton::Guld => ("#e9bf6c", "#fff3d2", "#e6c98e", "#d8b673", "#ead3a0", "#ffe9b0", 0.22),
} }
/// en fast slump 0–1 per nummer (heltal: samma på alla kort)
fn sl(i: u32, k: u32) -> f32 { let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B); x ^= x >> 15; x = x.wrapping_mul(0x2C1B_3C6D); x ^= x >> 12; (x & 0xFFFF) as f32 / 65535.0 }
/// en egen del med sin plats: bara matrisen ändras när den rör sig
fn del(s: &mut String, x: f32, y: f32, kx: f32, ky: f32, inne: &str) { s.push_str(DEL); let _ = write!(s, r#"<g transform="matrix({:.4} 0 0 {:.4} {} {})">{inne}</g>"#, kx, ky, N(x), N(y)); s.push_str(DEL); }
/// en mjuk molntuss i enheten 1
fn tuss(farg: &str) -> String { format!(r#"<circle cx="0" cy="0" r="1" fill="{farg}"/>"#) }
/// det som syns av marken: under linjen `topp(x)` och innanför fönstret (utan klippning: formen räknas ut)
fn mark_bana(rund: bool, topp: impl Fn(f32) -> f32) -> String {
    let n = 48; let mut d = String::new(); let mut ned = vec![];
    for i in 0..=n { let x = -A + 2.0 * A * i as f32 / n as f32; let e = if rund { B * (1.0 - (x / A).powi(2)).max(0.0).sqrt() } else { B }; let y = topp(x).clamp(-e, e); let _ = write!(d, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(x), N(y)); ned.push((x, e)); }
    for (x, e) in ned.into_iter().rev() { let _ = write!(d, "L{} {}", N(x), N(e)); } d + "Z"
}
/// ellips i fönstrets form, `f` = så stor del
fn oval(rund: bool, f: f32) -> String { if !rund { let (a, b) = (A + (f - 1.0) * 300.0, B + (f - 1.0) * 300.0); return format!("M{} {}H{}V{}H{}Z", N(-a), N(-b), N(a), N(b), N(-a)); } let (a, b) = (A * f, B * f); format!("M{} 0A{a} {b} 0 1 1 {} 0A{a} {b} 0 1 1 {} 0Z", N(-a), N(a), N(-a), a = N(a), b = N(b)) }

/// hela drömmen. `huvud`: den som berättar (x, y, radie på skärmen); `tid`: spelets tid
pub fn rita(s: &mut String, l: &Lage, huvud: (f32, f32, f32), w: f32, h: f32, tid: f32) {
    let Some(r) = l.nu.and_then(|i| seed::REFERENSER.get(i as usize)) else { return }; if l.oppen <= 0.0 { return; }
    let (hx, hy, hr) = huvud; let (mx, my) = mitt(w, h, hx); let sida = if mx > hx { 1.0 } else { -1.0 };
    // öppnandet: spåret av små moln först, sedan växer bubblan ut ur det och fjädrar lite
    let q = ((l.oppen - 0.22) / 0.78).clamp(0.0, 1.0); let e = if q <= 0.0 { 0.0 } else { let u = q - 1.0; 1.0 + 1.9 * u * u * u + 0.9 * u * u }; let e = e.max(0.0);
    let rulle = r.form == Form::Rulle; // rullen växer fram ur handen, drömmen ur huvudet
    let start = if rulle { (hx + sida * hr * 2.6, hy + hr * 2.2) } else { (hx + sida * hr * 1.9, hy - hr * 0.5) }; let andas = 1.0 + 0.008 * (tid * 0.9).sin(); let k = e * andas;
    let (cx, cy) = (start.0 + (mx - start.0) * e.min(1.0), start.1 + (my - start.1) * e.min(1.0) + 3.0 * (tid * 0.6).sin());
    let (h1, h2, k1, k2, m0, sloja, styrka) = farger(r.ton); let tn = r.ton as u8; let rund = r.form == Form::Moln; const VIT: &str = "#fbf7ff"; const LINJE: &str = "#8d7cb8"; const SKUGGA: &str = "#ddd2f0";
    // spåret från den som berättar
    let mal = (mx - sida * (A + KANT) * 0.93, my + B * 0.66);
    for (i, (f, rr)) in [(0.0f32, 7.0f32), (0.42, 12.0), (0.9, 19.0)].into_iter().enumerate() { if rulle { break; } let o = ((l.oppen * 4.0) - i as f32 * 0.6).clamp(0.0, 1.0); if o <= 0.0 { continue; } let (x, y) = (start.0 + (mal.0 - start.0) * f, start.1 + (mal.1 - start.1) * f + 7.0 * (f * std::f32::consts::PI).sin() + 2.5 * (tid * 1.3 + i as f32).sin()); let g = rr * o; del(s, x, y, g + 2.6, g + 2.6, &tuss(LINJE)); del(s, x, y, g, g, &tuss(VIT)); del(s, x - g * 0.25, y - g * 0.28, g * 0.45, g * 0.45, &tuss("#ffffff")); }
    // rullen: gnistor som stiger från handen dit upp medan den öppnas
    if rulle && l.t < 3.2 { for i in 0..12u32 { let f = (l.t * 0.75 - 0.10 * sl(i, 81) * 6.0 * 0.4).clamp(0.0, 1.0); if f <= 0.0 || f >= 1.0 { continue; } let (x, y) = (start.0 + (mal.0 - start.0) * f + 34.0 * (sl(i, 82) - 0.5) * (1.0 + f), start.1 + (mal.1 - start.1) * f + 40.0 * (sl(i, 83) - 0.5) * (1.0 + f)); let g = (4.0 + 6.0 * sl(i, 84)) * (f * std::f32::consts::PI).sin(); if g > 0.4 { del(s, x, y, g, g, GNISTA); } } }
    if e <= 0.01 { return; }
    let p = |x: f32, y: f32| (cx + x * k, cy + y * k);
    // skenet runt om
    s.push_str(DEL); let _ = write!(s, r##"<radialGradient id="refsken{tn}" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="{sloja}" stop-opacity=".75"/><stop offset=".72" stop-color="{sloja}" stop-opacity=".42"/><stop offset="1" stop-color="{sloja}" stop-opacity="0"/></radialGradient><radialGradient id="refkant{tn}" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="{VIT}" stop-opacity="0"/><stop offset=".68" stop-color="{VIT}" stop-opacity="0"/><stop offset=".86" stop-color="{VIT}" stop-opacity=".55"/><stop offset="1" stop-color="{VIT}" stop-opacity="1"/></radialGradient><linearGradient id="refhim{tn}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{h1}"/><stop offset=".62" stop-color="{h2}"/><stop offset="1" stop-color="{h2}"/></linearGradient><radialGradient id="refljus" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#fffbe6" stop-opacity=".95"/><stop offset=".35" stop-color="#fff2c0" stop-opacity=".5"/><stop offset="1" stop-color="#fff2c0" stop-opacity="0"/></radialGradient>"##); s.push_str(DEL);
    let hela = |s: &mut String, f: f32, fyll: &str, extra: &str| del(s, cx, cy, k, k, &format!(r#"<path d="{}" fill="{fyll}"{extra}/>"#, oval(rund, f)));
    { let g = 1.0 + 0.02 * (tid * 0.7).sin(); del(s, cx, cy, k * g, k * g, &format!(r#"<ellipse cx="0" cy="0" rx="{}" ry="{}" fill="url(#refsken{tn})"/>"#, N(A + KANT + 74.0), N(B + KANT + 66.0))); }
    if rund {
    // molnets kant: tussar runt ovalen, var och en andas för sig. Först alla konturer, sedan alla fyllningar, så att molnet blir ett
    let n = 22u32; let tussar: Vec<(f32, f32, f32)> = (0..n).map(|i| { let a = (i as f32 + 0.35 * sl(i, 1)) / n as f32 * std::f32::consts::TAU; let rr = KANT * (0.86 + 0.5 * sl(i, 2)) * (1.0 + 0.035 * (tid * (0.7 + 0.6 * sl(i, 3)) + i as f32 * 1.7).sin()); (a.cos() * (A + 8.0), a.sin() * (B + 6.0), rr) }).collect();
    for &(x, y, rr) in &tussar { let (x, y) = p(x, y); del(s, x, y, (rr + 3.4) * k, (rr + 3.4) * k, &tuss(LINJE)); }
    for &(x, y, rr) in &tussar { let (x, y) = p(x, y); del(s, x, y, rr * k, rr * k, &tuss(SKUGGA)); }
    for &(x, y, rr) in &tussar { let (x, y) = p(x - 2.0, y - rr * 0.13); del(s, x, y, rr * 0.9 * k, rr * 0.88 * k, &tuss(VIT)); }
    hela(s, 1.05, VIT, "");
    } else { kant_bak(s, r.form, cx, cy, k); }
    // fönstret: himlen
    hela(s, 1.0, &format!("url(#refhim{tn})"), "");
    let mark = 104.0f32; // fötternas linje
    match r.ton {
        Ton::Natt => { // vintergatan och stjärnorna; några blinkar
            let mut d = String::new(); for i in 0..90u32 { let (u, v) = (sl(i, 11) * 2.0 - 1.0, sl(i, 12)); let (x, y) = (u * A * 0.9, -B * 0.95 + v * B * 1.25); if rund && (x / A).powi(2) + (y / B).powi(2) > 0.84 || y > 40.0 { continue; } let g = 0.9 + 2.0 * sl(i, 13).powi(3); let _ = write!(d, r##"<circle cx="{}" cy="{}" r="{}" fill="#fffbe8" opacity="{}"/>"##, N(x), N(y), N(g), N(0.45 + 0.5 * sl(i, 14))); } del(s, cx, cy, k, k, &d);
            for i in 0..13u32 { let (x, y) = p((sl(i, 21) * 2.0 - 1.0) * A * 0.74, -B * 0.78 + sl(i, 22) * B * 0.7); let g = (4.0 + 6.0 * sl(i, 23)) * (0.55 + 0.45 * (tid * (1.1 + sl(i, 24)) + i as f32 * 2.1).sin()); del(s, x, y, g.max(0.6) * k, g.max(0.6) * k, GNISTA); }
            let (x, y) = p(-A * 0.56, -B * 0.42); del(s, x, y, 92.0 * k, 92.0 * k, r#"<circle cx="0" cy="0" r="1" fill="url(#refljus)"/>"#); del(s, x, y, 21.0 * k, 21.0 * k, r##"<path d="M.25 -.97A1 1 0 1 0 .25 .97A.8 .8 0 1 1 .25 -.97Z" fill="#fff6d2"/>"##); }
        _ => { let (x, y) = p(if r.ljus.is_some() { 0.0 } else { A * 0.36 }, -B * 0.12); let g = 1.0 + 0.03 * (tid * 0.8).sin(); del(s, x, y, 170.0 * k * g, 130.0 * k * g, r#"<circle cx="0" cy="0" r="1" fill="url(#refljus)"/>"#); }
    }
    // små moln som driver långsamt i drömhimlen
    for i in 0..3u32 { let x = ((tid * (3.0 + 2.0 * i as f32) + sl(i, 31) * 520.0) % 520.0) - 260.0; let (x, y) = p(x, -B * (0.62 - 0.2 * i as f32)); let g = (16.0 + 7.0 * sl(i, 32)) * k; del(s, x, y, g, g, r##"<path d="M-2.4 .5Q-2.5 -.2 -1.6 -.3Q-1.2 -1.1 -.3 -.9Q.4 -1.5 1.1 -.7Q2.2 -.8 2.3 .1Q2.6 .5 2.2 .6L-2.2 .6Q-2.4 .6 -2.4 .5Z" fill="#ffffff" opacity=".42"/>"##); }
    // ljus uppifrån (när Gud talar syns bara ljuset)
    if let Some(lx) = r.ljus { for (i, (dx, b0, b1)) in [(-34.0f32, 9.0f32, 40.0f32), (0.0, 12.0, 54.0), (32.0, 8.0, 36.0)].into_iter().enumerate() { let sv = 5.0 * (tid * 0.5 + i as f32 * 2.0).sin(); del(s, cx, cy, k, k, ""); let (x, y) = p(lx + dx * 0.35 + sv, -B * 0.93); del(s, x, y, k, k, &format!(r##"<path d="M{} 0L{} 0L{} {}L{} {}Z" fill="#fff6cf" opacity=".34"/>"##, N(-b0), N(b0), N(dx + b1), N(B * 0.93 + mark), N(dx - b1), N(B * 0.93 + mark))); } }
    // landskapet
    let mut d = String::new();
    match r.mark {
        Mark::Berg => { let _ = write!(d, r#"<path d="{}" fill="{k1}"/><path d="{}" fill="{k2}"/>"#, mark_bana(rund, |x| 34.0 - 92.0 * (1.0 - ((x + 120.0) / 170.0).abs()).max(0.0) - 60.0 * (1.0 - ((x - 190.0) / 150.0).abs()).max(0.0)), mark_bana(rund, |x| 62.0 - 26.0 * (x * 0.013 + 0.6).sin())); }
        Mark::Golv => { let _ = write!(d, r#"<path d="{}" fill="{k1}"/>"#, mark_bana(rund, |_| 58.0)); for x in [-262.0f32, -205.0, 205.0, 262.0] { let _ = write!(d, r##"<path d="M{} -112h34v10h-5v156h7v10h-38v-10h7v-156h-5Z" fill="#fff4d8"/><path d="M{} -102v156M{} -102v156" stroke="{k2}" stroke-width="2.4" fill="none"/>"##, N(x - 17.0), N(x - 4.0), N(x + 5.0)); } }
        Mark::Kullar | Mark::Lund | Mark::Hav | Mark::Manna | Mark::Klippa | Mark::Grav => { let _ = write!(d, r#"<path d="{}" fill="{k1}"/><path d="{}" fill="{k2}"/>"#, mark_bana(rund, |x| 30.0 - 24.0 * (x * 0.0105 + 1.0).sin() - 9.0 * (x * 0.027).sin()), mark_bana(rund, |x| 58.0 - 17.0 * (x * 0.0125 - 0.9).sin())); }
    }
    let _ = write!(d, r#"<path d="{}" fill="{m0}"/>"#, mark_bana(rund, |x| 80.0 - 5.0 * (x * 0.011).cos()));
    match r.mark {
        // vattnet står som en mur på båda sidor (2 Mos 14:22)
        Mark::Hav => { for v in [-1.0f32, 1.0] { let x = |a: f32| N(v * a); let _ = write!(d, r##"<path d="M{} -118Q{} -138 {} -116Q{} -96 {} -40Q{} 30 {} 96L{} 118L{} 140L{} -118Z" fill="#5b93c4"/><path d="M{} -96Q{} -112 {} -92Q{} -60 {} -10Q{} 50 {} 100L{} 118L{} -96Z" fill="#84b6dc" opacity=".8"/>"##, x(352.0), x(322.0), x(286.0), x(262.0), x(270.0), x(256.0), x(228.0), x(228.0), x(352.0), x(352.0), x(352.0), x(326.0), x(300.0), x(288.0), x(290.0), x(280.0), x(252.0), x(270.0), x(352.0)); for i in 0..5 { let y = -84.0 + 36.0 * i as f32; let _ = write!(d, r##"<path d="M{} {}q{} -9 {} 0t{} 0" stroke="#e6f4ff" stroke-width="3" fill="none" opacity=".75" stroke-linecap="round"/>"##, x(344.0), N(y), x(-14.0), x(-26.0), x(-20.0)); } } }
        Mark::Manna => { for i in 0..70u32 { let _ = write!(d, r##"<circle cx="{}" cy="{}" r="{}" fill="#fffdf2"/>"##, N((sl(i, 91) * 2.0 - 1.0) * 320.0), N(90.0 + 44.0 * sl(i, 92)), N(1.8 + 2.4 * sl(i, 93))); } }
        // vatten ur klippan (2 Mos 17:6)
        Mark::Klippa => d.push_str(r##"<path d="M-62 98L-44 22Q-30 -26 4 -44Q34 -58 58 -34Q92 -12 98 34L112 98Z" fill="#8d7484"/><path d="M-20 98L-6 26Q8 -20 36 -30Q70 -16 78 30L90 98Z" fill="#a88d9a"/><path d="M8 18Q22 8 30 20Q40 56 60 84Q96 100 170 104L172 122Q90 128 24 116Q0 106 10 78Q12 44 8 18Z" fill="#8cc7ea"/><path d="M16 26Q30 66 34 100M24 24Q42 70 74 104M40 112Q90 118 150 112" stroke="#f2fbff" stroke-width="3" fill="none" stroke-linecap="round"/>"##),
        // graven är öppen och tom, stenen bortrullad
        Mark::Grav => d.push_str(r##"<path d="M-190 104Q-196 10 -120 -48Q-50 -104 40 -88Q140 -74 176 6Q196 60 190 104Z" fill="#a98f9c"/><path d="M-150 104Q-150 26 -92 -22Q-30 -70 40 -58Q116 -46 142 20Q154 60 152 104Z" fill="#c3a9ae"/><path d="M-52 104V22Q-48 -26 0 -28Q48 -26 52 22V104Z" fill="#6a5166"/><path d="M-40 104V24Q-36 -14 0 -16Q36 -14 40 24V104Z" fill="#fff3c4"/><circle cx="104" cy="60" r="46" fill="#8f7886" stroke="#5f4c5b" stroke-width="3"/><circle cx="98" cy="54" r="30" fill="#a58e9a"/>"##),
        _ => {}
    }
    if r.mark == Mark::Lund { // trädet mitt i lustgården, med frukten
        d.push_str(r##"<path d="M-9 98Q-4 40 -16 8L-6 12Q-1 -8 2 -12Q6 0 7 14L18 6Q5 44 11 98Z" fill="#7a5560"/><path d="M-66 -12Q-84 -44 -52 -60Q-50 -98 -10 -96Q14 -120 40 -96Q78 -94 72 -58Q96 -34 66 -12Q40 8 6 -4Q-34 10 -66 -12Z" fill="#6fa08a"/><path d="M-52 -30Q-58 -56 -30 -62Q-20 -88 10 -82Q40 -92 50 -62Q64 -44 46 -30Q10 -16 -52 -30Z" fill="#8fbf9c"/>"##);
        for (x, y) in [(-38.0, -34.0), (-12.0, -60.0), (20.0, -44.0), (46.0, -28.0), (30.0, -74.0), (-30.0, -76.0)] { let _ = write!(d, r##"<circle cx="{x}" cy="{y}" r="5.4" fill="#e8736a"/><circle cx="{}" cy="{}" r="1.6" fill="#ffd9c8"/>"##, x - 1.6, y - 1.8); } }
    del(s, cx, cy, k, k, &d);
    // sakerna och figurerna, med en mjuk skugga
    let pm = 1.12f32; docka::prova_lage(); // (bildens enheter per cm)
    let skugga = |s: &mut String, x: f32, b: f32| { let (x, y) = p(x, mark + 1.0); del(s, x, y, b * k, b * 0.16 * k, r##"<circle cx="0" cy="0" r="1" fill="#3d2f66" opacity=".24"/>"##); };
    for &(id, x, y, cm) in r.sak { if y < 40.0 { skugga(s, x, cm * 0.5); } let (sx, sy) = p(x, mark - 4.0 - y); if let Some(d) = docka::sak(id) { docka::rita_sak(s, d, sx, sy, pm * k * cm / 100.0 / d.cm, 1.0, 0.0); } else { docka::rita_djur_still(s, id, sx, sy, pm * k * cm / 100.0 / docka::DJUR.iter().find(|d| d.id == id).map_or(1.0, |d| d.cm), -1.0, tid); } }
    let steg = (tid * 15.0).round() / 15.0;
    for (i, &(id, _, x, klipp, vand)) in r.fig.iter().enumerate() { let Some(d) = docka::person(id) else { continue }; skugga(s, x, 30.0); let (sx, sy) = p(x, mark);
        let blink = (steg * 0.31 + i as f32 * 0.37).fract() < 0.035; let ans = Ansikte { mun: 7, blink, min: 0, sover: false, oga: (0, if klipp == Klipp::BeLyft { 1 } else { 0 }) };
        let hand = if matches!(klipp, Klipp::Sta | Klipp::Tala) { docka::sak(d.sak) } else { None };
        docka::rita(s, d, hand, &crate::rigg::klipp(klipp, steg + i as f32 * 0.9, 0.0), sx, sy, pm * k, vand, &ans, 0.0, steg, 1.15 * k); }
    // diset: tre mjuka stråk som driver förbi fötterna
    for i in 0..4u32 { let x = 60.0 * (tid * (0.16 + 0.05 * i as f32) + i as f32 * 1.9).sin() + (i as f32 - 1.5) * 118.0; let (x, y) = p(x, mark + 2.0 + 9.0 * sl(i, 41)); del(s, x, y, 128.0 * k, 21.0 * k, r##"<circle cx="0" cy="0" r="1" fill="#ffffff" opacity=".2"/>"##); del(s, x + 18.0 * k, y + 3.0 * k, 84.0 * k, 12.0 * k, r##"<circle cx="0" cy="0" r="1" fill="#ffffff" opacity=".26"/>"##); }
    // svävande ljus som stiger långsamt genom drömmen
    for i in 0..9u32 { let f = (tid * (0.035 + 0.03 * sl(i, 61)) + sl(i, 62)).fract(); let x = (sl(i, 63) * 2.0 - 1.0) * A * 0.72 + 14.0 * (tid * 0.5 + i as f32 * 1.7).sin(); let y = mark - f * (mark + B * 0.72); let g = (9.0 + 17.0 * sl(i, 64)) * (f * std::f32::consts::PI).sin(); if g < 0.8 { continue; } let (x, y) = p(x, y); del(s, x, y, g * k, g * k, r##"<circle cx="0" cy="0" r="1" fill="url(#refljus)"/>"##); }
    // slöjan av färg över alltihop, och kanten som löser upp drömmen i molnet
    hela(s, 1.0, sloja, &format!(r#" opacity="{styrka}""#)); if rund { hela(s, 1.045, &format!("url(#refkant{tn})"), ""); } else { kant_fram(s, r.form, cx, cy, k, tid); }
    // namnen: små skyltar i diset
    for &(_, namn, x, _, _) in r.fig { if namn.is_empty() { continue; } let (x, y) = p(x, mark + 27.0); let fs = 15.0; let b = serieverk::text::bredd(namn, fs); let mut t = format!(r##"<rect x="{}" y="-13.5" width="{}" height="19" rx="9.5" fill="{VIT}" opacity=".86"/>"##, N(-b / 2.0 - 9.0), N(b + 18.0)); crate::bild::text_mitt(&mut t, namn, 0.0, 1.2, fs, "#54427e"); del(s, x, y, k, k, &t); }
    // gnistor på molnet
    if matches!(r.form, Form::Moln | Form::Ram) { for i in 0..10u32 { let a = sl(i, 51) * std::f32::consts::TAU; let f = 1.0 + 0.16 * sl(i, 52); let (x, y) = p(a.cos() * (A + 34.0) * f, a.sin() * (B + 34.0) * f - 5.0 * (tid * 0.5 + i as f32).sin()); let g = (4.0 + 5.0 * sl(i, 53)) * (tid * (0.8 + 0.7 * sl(i, 54)) + i as f32 * 1.3).sin().max(0.0); if g > 0.3 { del(s, x, y, g * k, g * k, GNISTA); } } }
}
/// en fyruddig gnista i enheten 1
const GNISTA: &str = r##"<path d="M0 -1.5Q.16 -.16 1.5 0Q.16 .16 0 1.5Q-.16 .16 -1.5 0Q-.16 -.16 0 -1.5Z" fill="#fff8d8"/>"##;

/// de fyrkantiga: det som ligger bakom bilden
fn kant_bak(s: &mut String, form: Form, cx: f32, cy: f32, k: f32) {
    let (a, b) = (A, B); let fyrk = |m: f32| format!("M{} {}H{}V{}H{}Z", N(-a - m), N(-b - m), N(a + m), N(b + m), N(-a - m)); let mut d = String::new();
    match form {
        // serierutan: skugga, tuschram och vit kant
        Form::Ruta => { let _ = write!(d, r##"<path d="{}" transform="translate(9 11)" fill="#241b33" opacity=".3"/><path d="{}" fill="#2a2230"/><path d="{}" fill="#fffdf6"/><path d="{}" fill="#2a2230"/>"##, fyrk(17.0), fyrk(17.0), fyrk(13.0), fyrk(3.6)); }
        // skriftrullen: pergamentet, lite ojämnt i över- och underkanten
        Form::Rulle => { let mut p = String::new(); let n = 40; for i in 0..=n { let x = -a - 26.0 + (2.0 * a + 52.0) * i as f32 / n as f32; let _ = write!(p, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(x), N(-b - 21.0 + 4.0 * sl(i, 71) + 3.0 * (i as f32 * 0.9).sin())); } for i in (0..=n).rev() { let x = -a - 26.0 + (2.0 * a + 52.0) * i as f32 / n as f32; let _ = write!(p, "L{} {}", N(x), N(b + 19.0 + 4.0 * sl(i, 72) - 3.0 * (i as f32 * 0.8).cos())); } p.push('Z');
            let _ = write!(d, r##"<path d="{p}" transform="translate(7 11)" fill="#241b33" opacity=".28"/><path d="{p}" fill="#ecd7a6" stroke="#6b4a26" stroke-width="3" stroke-linejoin="round"/>"##); for i in 0..16u32 { let _ = write!(d, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="#c9a869" opacity=".35"/>"##, N((sl(i, 73) * 2.0 - 1.0) * (a + 10.0)), N(if i % 2 == 0 { -b - 9.0 } else { b + 10.0 }), N(8.0 + 18.0 * sl(i, 74)), N(2.0 + 3.0 * sl(i, 75))); } }
        // guldramen: en ram med fas och små rutor i hörnen
        _ => { let _ = write!(d, r##"<path d="{}" transform="translate(8 11)" fill="#241b33" opacity=".32"/><path d="{}" fill="#5a3c14"/><path d="{}" fill="#c08a2e"/><path d="{}" fill="#edc766"/><path d="{}" fill="#a87422"/><path d="{}" fill="#f6df9a"/>"##, fyrk(31.0), fyrk(31.0), fyrk(28.0), fyrk(23.0), fyrk(9.0), fyrk(5.0));
            for i in 0..21 { let x = -a + 2.0 * a * i as f32 / 20.0; for y in [-b - 16.0, b + 16.0] { let _ = write!(d, r##"<path d="M{} {}l7 -5l7 5l-7 5Z" fill="#b57f27"/>"##, N(x - 7.0), N(y)); } } for i in 1..10 { let y = -b + 2.0 * b * i as f32 / 10.0; for x in [-a - 16.0, a + 16.0] { let _ = write!(d, r##"<path d="M{} {}l5 -7l5 7l-5 7Z" fill="#b57f27"/>"##, N(x - 5.0), N(y)); } } }
    }
    del(s, cx, cy, k, k, &d);
}
/// de fyrkantiga: det som ligger ovanpå bilden (kanten som löser upp drömmen, stavarna, fernissan)
fn kant_fram(s: &mut String, form: Form, cx: f32, cy: f32, k: f32, tid: f32) {
    let (a, b) = if form == Form::Rulle { (A + 1.5, B + 1.5) } else { (A, B) }; let (farg, bred, styrka) = match form { Form::Rulle => ("#ecd7a6", 74.0f32, "1"), Form::Ruta => ("#fff6e4", 34.0, ".55"), _ => ("#5a3c14", 60.0, ".6") };
    // en mjuk kant på varje sida
    s.push_str(DEL); for (id, x1, y1, x2, y2) in [("refv", 0, 0, 1, 0), ("refo", 0, 0, 0, 1), ("refh", 1, 0, 0, 0), ("refn", 0, 1, 0, 0)] { let _ = write!(s, r#"<linearGradient id="{id}{}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"><stop offset="0" stop-color="{farg}" stop-opacity="{styrka}"/><stop offset="1" stop-color="{farg}" stop-opacity="0"/></linearGradient>"#, form as u8); } s.push_str(DEL);
    let f = form as u8; let hojd = bred * 0.62;
    del(s, cx, cy, k, k, &format!(r#"<rect x="{}" y="{}" width="{}" height="{}" fill="url(#refv{f})"/><rect x="{}" y="{}" width="{}" height="{}" fill="url(#refh{f})"/><rect x="{}" y="{}" width="{}" height="{}" fill="url(#refo{f})"/><rect x="{}" y="{}" width="{}" height="{}" fill="url(#refn{f})"/>"#, N(-a), N(-b), N(bred), N(2.0 * b), N(a - bred), N(-b), N(bred), N(2.0 * b), N(-a), N(-b), N(2.0 * a), N(hojd), N(-a), N(b - hojd), N(2.0 * a), N(hojd)));
    if form == Form::Rulle { // stavarna, med det upprullade pergamentet runt; de vilar inte helt stilla
        for v in [-1.0f32, 1.0] { let x = v * (a + 24.0) + 1.2 * (tid * 0.8 + v).sin(); let (px, py) = (cx + x * k, cy); let h = b + 17.0; let mut d = format!(r##"<rect x="-6" y="{}" width="12" height="{}" rx="4" fill="#7a4a22" stroke="#3f2611" stroke-width="2.6"/>"##, N(-h - 27.0), N(2.0 * h + 54.0));
            for y in [-h - 29.0, h + 29.0] { let _ = write!(d, r##"<circle cx="0" cy="{}" r="10" fill="#8d5a2b" stroke="#3f2611" stroke-width="2.6"/><circle cx="-3" cy="{}" r="3" fill="#c08c52"/>"##, N(y), N(y - 3.0)); }
            let _ = write!(d, r##"<rect x="-18" y="{}" width="36" height="{}" rx="8" fill="#e0c68e" stroke="#6b4a26" stroke-width="3"/><rect x="-11" y="{}" width="8" height="{}" fill="#f5e6bf"/><rect x="7" y="{}" width="7" height="{}" fill="#bf9e61"/>"##, N(-h), N(2.0 * h), N(-h + 5.0), N(2.0 * h - 10.0), N(-h + 5.0), N(2.0 * h - 10.0)); del(s, px, py, k, k, &d); } }
    if form == Form::Ram { // ett svagt ljus som glider över bilden, som över en gammal målning
        let t = (tid * 0.11).fract(); let x = -a + 60.0 + (2.0 * a - 200.0) * t; let g = (t * std::f32::consts::PI).sin(); if g > 0.05 { del(s, cx, cy, k, k, ""); del(s, cx + x * k, cy, k * g.max(0.05), k, &format!(r##"<path d="M20 {}H64L24 {}H-20Z" fill="#fff8df" opacity=".09"/>"##, N(-b), N(b))); } }
}
