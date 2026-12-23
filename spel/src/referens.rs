//! Referensen (2026-12-23): den stora drömbubblan när någon berättar om en person ur Skriften. Vad som finns i den: design/referenser.rs.
//! Utseendet, inifrån och ut: drömhimmel (ovalt fönster) · stjärnor eller ljus · kullar och mark · figurerna · dis vid fötterna · en färgslöja ·
//! en mjuk kant som löser upp allt mot molnet · molntussarna som andas · gnistor · ett spår av små moln från den som berättar.
//! Allt är vektorer. Det som rör sig är egna delar som bara flyttas med sin matris, så att inget görs om i grafikkortet varje bildruta.
use serieverk::svg::N; use crate::{bild::DEL, docka, rigg::{Ansikte, Klipp}};
use std::fmt::Write;
#[path = "../design/referenser.rs"] pub mod seed;
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Ton { Natt, Gryning, Skymning, Guld }
#[derive(Clone, Copy, PartialEq, Debug)] pub enum Mark { Kullar, Berg, Golv, Lund }
pub struct Ref { pub namn: &'static str, pub ton: Ton, pub mark: Mark, pub fig: &'static [(&'static str, &'static str, f32, Klipp, f32)], pub sak: &'static [(&'static str, f32, f32, f32)], pub ljus: Option<f32> }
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
fn mark_bana(topp: impl Fn(f32) -> f32) -> String {
    let n = 48; let mut d = String::new(); let mut ned = vec![];
    for i in 0..=n { let x = -A + 2.0 * A * i as f32 / n as f32; let e = B * (1.0 - (x / A).powi(2)).max(0.0).sqrt(); let y = topp(x).clamp(-e, e); let _ = write!(d, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(x), N(y)); ned.push((x, e)); }
    for (x, e) in ned.into_iter().rev() { let _ = write!(d, "L{} {}", N(x), N(e)); } d + "Z"
}
/// ellips i fönstrets form, `f` = så stor del
fn oval(f: f32) -> String { let (a, b) = (A * f, B * f); format!("M{} 0A{a} {b} 0 1 1 {} 0A{a} {b} 0 1 1 {} 0Z", N(-a), N(a), N(-a), a = N(a), b = N(b)) }

/// hela drömmen. `huvud`: den som berättar (x, y, radie på skärmen); `tid`: spelets tid
pub fn rita(s: &mut String, l: &Lage, huvud: (f32, f32, f32), w: f32, h: f32, tid: f32) {
    let Some(r) = l.nu.and_then(|i| seed::REFERENSER.get(i as usize)) else { return }; if l.oppen <= 0.0 { return; }
    let (hx, hy, hr) = huvud; let (mx, my) = mitt(w, h, hx); let sida = if mx > hx { 1.0 } else { -1.0 };
    // öppnandet: spåret av små moln först, sedan växer bubblan ut ur det och fjädrar lite
    let q = ((l.oppen - 0.22) / 0.78).clamp(0.0, 1.0); let e = if q <= 0.0 { 0.0 } else { let u = q - 1.0; 1.0 + 1.9 * u * u * u + 0.9 * u * u }; let e = e.max(0.0);
    let start = (hx + sida * hr * 1.9, hy - hr * 0.5); let andas = 1.0 + 0.008 * (tid * 0.9).sin(); let k = e * andas;
    let (cx, cy) = (start.0 + (mx - start.0) * e.min(1.0), start.1 + (my - start.1) * e.min(1.0) + 3.0 * (tid * 0.6).sin());
    let (h1, h2, k1, k2, m0, sloja, styrka) = farger(r.ton); let tn = r.ton as u8; const VIT: &str = "#fbf7ff"; const LINJE: &str = "#8d7cb8"; const SKUGGA: &str = "#ddd2f0";
    // spåret från den som berättar
    let mal = (mx - sida * (A + KANT) * 0.93, my + B * 0.66);
    for (i, (f, rr)) in [(0.0f32, 7.0f32), (0.42, 12.0), (0.9, 19.0)].into_iter().enumerate() { let o = ((l.oppen * 4.0) - i as f32 * 0.6).clamp(0.0, 1.0); if o <= 0.0 { continue; } let (x, y) = (start.0 + (mal.0 - start.0) * f, start.1 + (mal.1 - start.1) * f + 7.0 * (f * std::f32::consts::PI).sin() + 2.5 * (tid * 1.3 + i as f32).sin()); let g = rr * o; del(s, x, y, g + 2.6, g + 2.6, &tuss(LINJE)); del(s, x, y, g, g, &tuss(VIT)); del(s, x - g * 0.25, y - g * 0.28, g * 0.45, g * 0.45, &tuss("#ffffff")); }
    if e <= 0.01 { return; }
    let p = |x: f32, y: f32| (cx + x * k, cy + y * k);
    // skenet runt om
    s.push_str(DEL); let _ = write!(s, r##"<radialGradient id="refsken{tn}" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="{sloja}" stop-opacity=".75"/><stop offset=".72" stop-color="{sloja}" stop-opacity=".42"/><stop offset="1" stop-color="{sloja}" stop-opacity="0"/></radialGradient><radialGradient id="refkant{tn}" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="{VIT}" stop-opacity="0"/><stop offset=".68" stop-color="{VIT}" stop-opacity="0"/><stop offset=".86" stop-color="{VIT}" stop-opacity=".55"/><stop offset="1" stop-color="{VIT}" stop-opacity="1"/></radialGradient><linearGradient id="refhim{tn}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{h1}"/><stop offset=".62" stop-color="{h2}"/><stop offset="1" stop-color="{h2}"/></linearGradient><radialGradient id="refljus" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#fffbe6" stop-opacity=".95"/><stop offset=".35" stop-color="#fff2c0" stop-opacity=".5"/><stop offset="1" stop-color="#fff2c0" stop-opacity="0"/></radialGradient>"##); s.push_str(DEL);
    let hela = |s: &mut String, f: f32, fyll: &str, extra: &str| del(s, cx, cy, k, k, &format!(r#"<path d="{}" fill="{fyll}"{extra}/>"#, oval(f)));
    { let g = 1.0 + 0.02 * (tid * 0.7).sin(); del(s, cx, cy, k * g, k * g, &format!(r#"<ellipse cx="0" cy="0" rx="{}" ry="{}" fill="url(#refsken{tn})"/>"#, N(A + KANT + 74.0), N(B + KANT + 66.0))); }
    // molnets kant: tussar runt ovalen, var och en andas för sig. Först alla konturer, sedan alla fyllningar, så att molnet blir ett
    let n = 22u32; let tussar: Vec<(f32, f32, f32)> = (0..n).map(|i| { let a = (i as f32 + 0.35 * sl(i, 1)) / n as f32 * std::f32::consts::TAU; let rr = KANT * (0.86 + 0.5 * sl(i, 2)) * (1.0 + 0.035 * (tid * (0.7 + 0.6 * sl(i, 3)) + i as f32 * 1.7).sin()); (a.cos() * (A + 8.0), a.sin() * (B + 6.0), rr) }).collect();
    for &(x, y, rr) in &tussar { let (x, y) = p(x, y); del(s, x, y, (rr + 3.4) * k, (rr + 3.4) * k, &tuss(LINJE)); }
    for &(x, y, rr) in &tussar { let (x, y) = p(x, y); del(s, x, y, rr * k, rr * k, &tuss(SKUGGA)); }
    for &(x, y, rr) in &tussar { let (x, y) = p(x - 2.0, y - rr * 0.13); del(s, x, y, rr * 0.9 * k, rr * 0.88 * k, &tuss(VIT)); }
    hela(s, 1.05, VIT, "");
    // fönstret: himlen
    hela(s, 1.0, &format!("url(#refhim{tn})"), "");
    let mark = 104.0f32; // fötternas linje
    match r.ton {
        Ton::Natt => { // vintergatan och stjärnorna; några blinkar
            let mut d = String::new(); for i in 0..90u32 { let (u, v) = (sl(i, 11) * 2.0 - 1.0, sl(i, 12)); let (x, y) = (u * A * 0.9, -B * 0.95 + v * B * 1.25); if (x / A).powi(2) + (y / B).powi(2) > 0.84 { continue; } let g = 0.9 + 2.0 * sl(i, 13).powi(3); let _ = write!(d, r##"<circle cx="{}" cy="{}" r="{}" fill="#fffbe8" opacity="{}"/>"##, N(x), N(y), N(g), N(0.45 + 0.5 * sl(i, 14))); } del(s, cx, cy, k, k, &d);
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
        Mark::Berg => { let _ = write!(d, r#"<path d="{}" fill="{k1}"/><path d="{}" fill="{k2}"/>"#, mark_bana(|x| 34.0 - 92.0 * (1.0 - ((x + 120.0) / 170.0).abs()).max(0.0) - 60.0 * (1.0 - ((x - 190.0) / 150.0).abs()).max(0.0)), mark_bana(|x| 62.0 - 26.0 * (x * 0.013 + 0.6).sin())); }
        Mark::Golv => { let _ = write!(d, r#"<path d="{}" fill="{k1}"/>"#, mark_bana(|_| 58.0)); for x in [-262.0f32, -205.0, 205.0, 262.0] { let _ = write!(d, r##"<path d="M{} -112h34v10h-5v156h7v10h-38v-10h7v-156h-5Z" fill="#fff4d8"/><path d="M{} -102v156M{} -102v156" stroke="{k2}" stroke-width="2.4" fill="none"/>"##, N(x - 17.0), N(x - 4.0), N(x + 5.0)); } }
        Mark::Kullar | Mark::Lund => { let _ = write!(d, r#"<path d="{}" fill="{k1}"/><path d="{}" fill="{k2}"/>"#, mark_bana(|x| 30.0 - 24.0 * (x * 0.0105 + 1.0).sin() - 9.0 * (x * 0.027).sin()), mark_bana(|x| 58.0 - 17.0 * (x * 0.0125 - 0.9).sin())); }
    }
    let _ = write!(d, r#"<path d="{}" fill="{m0}"/>"#, mark_bana(|x| 80.0 - 5.0 * (x * 0.011).cos()));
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
    hela(s, 1.0, sloja, &format!(r#" opacity="{styrka}""#)); hela(s, 1.045, &format!("url(#refkant{tn})"), "");
    // namnen: små skyltar i diset
    for &(_, namn, x, _, _) in r.fig { if namn.is_empty() { continue; } let (x, y) = p(x, mark + 27.0); let fs = 15.0; let b = serieverk::text::bredd(namn, fs); let mut t = format!(r##"<rect x="{}" y="-13.5" width="{}" height="19" rx="9.5" fill="{VIT}" opacity=".86"/>"##, N(-b / 2.0 - 9.0), N(b + 18.0)); crate::bild::text_mitt(&mut t, namn, 0.0, 1.2, fs, "#54427e"); del(s, x, y, k, k, &t); }
    // gnistor på molnet
    for i in 0..10u32 { let a = sl(i, 51) * std::f32::consts::TAU; let f = 1.0 + 0.16 * sl(i, 52); let (x, y) = p(a.cos() * (A + 34.0) * f, a.sin() * (B + 34.0) * f - 5.0 * (tid * 0.5 + i as f32).sin()); let g = (4.0 + 5.0 * sl(i, 53)) * (tid * (0.8 + 0.7 * sl(i, 54)) + i as f32 * 1.3).sin().max(0.0); if g > 0.3 { del(s, x, y, g * k, g * k, GNISTA); } }
}
/// en fyruddig gnista i enheten 1
const GNISTA: &str = r##"<path d="M0 -1.5Q.16 -.16 1.5 0Q.16 .16 0 1.5Q-.16 .16 -1.5 0Q-.16 -.16 0 -1.5Z" fill="#fff8d8"/>"##;
