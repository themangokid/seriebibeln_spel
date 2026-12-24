//! Referensen (2026-12-23): skriftrullen med den riktiga scenen ur spelet, när ett brev syftar på något som hände i Bibeln.
//! "injicera originalscenen i bubblan, inte göra nya": rullen kör ett eget litet spel (samma regi, figurer, ljus och effekter) i den vers
//! som raden pekar på – `referens EXO 14:22` i design/hand – och rubriken på pergamentet säger bok och vers. Scenen börjar när rullen
//! öppnas och stannar i versens slutläge. Den ritas inne i den stora bilden (bild::rita_inre) och klipps mot rullens kant i grafikkortet.
//! Molnet är sparat till verkliga drömmar (Daniel); serierutan och guldramen till parallellställen.
use serieverk::svg::N; use crate::{bild::{self, DEL}, regi::{Takt, H}, Spel};
use std::fmt::Write;
/// vart rullen pekar: en vers i en bok
#[derive(Clone, Copy, PartialEq, Eq, Debug)] pub struct Stalle { pub bok: [u8; 3], pub kap: u16, pub vers: u16 }
impl Stalle {
    pub fn las(t: &str) -> Option<Stalle> { let (b, kv) = t.trim().split_once(' ')?; let (k, v) = kv.trim().split_once(':')?; let b: [u8; 3] = b.as_bytes().try_into().ok()?; let s = Stalle { bok: b, kap: k.parse().ok()?, vers: v.parse().ok()? }; if crate::bokens_namn(s.bok()) == s.bok() || crate::bokens_namn(s.bok()).is_empty() { None } else { Some(s) } }
    pub fn bok(&self) -> &str { std::str::from_utf8(&self.bok).unwrap_or("") }
    pub fn rubrik(&self) -> String { format!("{} {}:{}", crate::bokens_namn(self.bok()), self.kap, self.vers) }
}
/// ramens form
#[allow(dead_code)] #[derive(Clone, Copy, PartialEq, Debug)] pub enum Form { Ruta, Rulle, Ram }
const FORM: Form = Form::Rulle;

/// läget: vad som visas, hur öppen rullen är (0–1) och vad som ska visas
#[derive(Clone, Copy, Default, Debug)] pub struct Lage { pub nu: Option<Stalle>, pub vill: Option<Stalle>, pub oppen: f32, pub t: f32, /// den som berättar (aktörens nummer)
    pub vem: Option<usize> }
impl Lage {
    /// öppnas på 1,2 s, stängs på 0,5 s; byts stället stängs den gamla rullen först
    pub fn steg(&mut self, dt: f32) { if self.nu.is_some() { self.t += dt; } if self.nu == self.vill && self.nu.is_some() { self.oppen = (self.oppen + dt / 1.2).min(1.0); } else if self.oppen > 0.0 { self.oppen = (self.oppen - dt / 0.5).max(0.0); if self.oppen == 0.0 { self.nu = None; } } if self.oppen == 0.0 && self.vill != self.nu { self.nu = self.vill; self.t = 0.0; } }
}

// ---------------- scenerna: ett litet spel per ställe ----------------
struct Inre { st: Stalle, takter: Vec<Takt>, /** var versen börjar bland takterna */ mal: usize, spel: Option<Box<Spel>>, /** har spelats (börjar om nästa gång) */ borjad: bool, /** vilken av de två platserna för ljusets färger (src/webgl.rs) */ sida: usize, /** en lång scen läst för hand spolas fram från början: den görs i ordning en gång och ligger kvar i sitt slutläge */ lang: bool }
static mut INRE: Vec<Inre> = Vec::new();
#[allow(static_mut_refs)] fn inre() -> &'static mut Vec<Inre> { unsafe { &mut INRE } }
fn stallen(t: &[Takt]) -> Vec<Stalle> { let mut u: Vec<Stalle> = vec![]; for h in t.iter().flat_map(|t| &t.handlingar) { if let H::Referens(s) = h { if !u.contains(s) { u.push(*s); } } } u }
/// böckerna som takternas rullar behöver och som inte redan finns
pub fn bocker(t: &[Takt]) -> String { let mut u: Vec<String> = vec![]; for s in stallen(t) { if !inre().iter().any(|i| i.st == s) && !u.iter().any(|b| b == s.bok()) { u.push(s.bok().to_string()); } } u.join(" ") }
/// en källboks takter: de ställen som `behov` pekar på klipps ut, från scenens början till och med versen
pub fn ta_emot(bok: &str, kalla: Vec<Takt>, behov: &[Takt]) {
    for st in stallen(behov) { if st.bok() != bok || inre().iter().any(|i| i.st == st) { continue; }
        let ar = |t: &Takt| t.kap == st.kap as u32 && t.vers == st.vers as u32;
        let (Some(a), Some(b)) = (kalla.iter().position(ar), kalla.iter().rposition(ar)) else { continue };
        let s = (0..=a).rev().find(|&j| matches!(kalla[j].handlingar.first(), Some(H::Plats(_)))).unwrap_or(0);
        let lang = a - s >= 2 && kalla[s].hand.is_some(); inre().push(Inre { st, takter: kalla[s..=b].to_vec(), mal: a - s, spel: None, borjad: false, sida: 0, lang }); forbered(st, behov); }
}
/// scenen redo på sin första bild (utanför webbläsaren läses källboken direkt)
fn forbered(st: Stalle, #[allow(unused_variables)] behov: &[Takt]) -> bool {
    if inre().iter().any(|i| i.st == st && i.spel.is_some() && (!i.borjad || i.lang)) { return false; }
    let forr = crate::regi::satt_bok(st.bok());
    #[cfg(not(target_arch = "wasm32"))]
    if !inre().iter().any(|i| i.st == st) { if let Ok(t) = crate::las::takter(st.bok(), (0, 0), (u32::MAX, u32::MAX)) { ta_emot(st.bok(), t, behov); } }
    let Some(i) = inre().iter_mut().find(|i| i.st == st) else { crate::regi::satt_bok(&forr); return false };
    crate::regi::satt_bok(st.bok()); // scenen byggs med sin egen boks regler (rösten i Apg 9:4 är bara en röst)
    let mut s = Spel::med_takter(1280.0, 720.0, i.takter.clone()); s.bok = st.bok().to_string(); s.satt_skyltar(0); if i.mal > 0 { s.hoppa(i.mal); } s.spelar = true; s.kamera(0.0); s.tick(1.0 / 144.0, false); /* första steget klipper kameran: görs här, så att bilden som värms är den som visas (förut 187 nya former när rullen var öppen) */ i.spel = Some(Box::new(s)); i.borjad = false; crate::regi::satt_bok(&forr); true
}
/// varje bildruta: rullens scen går framåt medan den syns, och nästa rulles scen görs i ordning i förväg (en i taget, medan ingen är öppen)
pub fn spela(l: &Lage, takter: &[Takt], k: usize, dt: f32) {
    static UPPTAGEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false); use std::sync::atomic::Ordering::Relaxed;
    if UPPTAGEN.swap(true, Relaxed) { return; } // scenen i rullen har ingen egen rulle
    spela_(l, takter, k, dt); UPPTAGEN.store(false, Relaxed);
}
fn spela_(l: &Lage, takter: &[Takt], k: usize, dt: f32) {
    let av = |t: &Takt| t.handlingar.iter().find_map(|h| if let H::Referens(s) = h { Some(*s) } else { None });
    if let Some(st) = l.nu { if l.oppen > 0.0 {
        if !inre().iter().any(|i| i.st == st && i.spel.is_some()) { forbered(st, takter); }
        if let Some(i) = inre().iter_mut().find(|i| i.st == st) { if let Some(s) = &mut i.spel { if l.oppen >= 1.0 { i.borjad = true; let forr = crate::regi::satt_bok(st.bok()); s.tick(dt.min(0.05), false); crate::regi::satt_bok(&forr); } /* scenen börjar när rullen är öppen: då är allt redan i grafikkortet */ } }
        // nästa rulle, om den kommer direkt efter den här
        let n = (k + 1..(k + 3).min(takter.len())).filter_map(|j| av(&takter[j])).find(|n| *n != st).filter(|n| inre().iter().any(|i| i.st == *n && i.spel.is_some() && (!i.borjad || i.lang))); satt_varm(n, Some(st)); return; } }
    // scenerna gjordes i ordning när boken laddades; en som redan spelats görs om här, en i taget, innan den behövs igen
    let snart: Vec<Stalle> = (k..(k + 3).min(takter.len())).filter_map(|j| av(&takter[j])).collect();
    for st in &snart { if forbered(*st, takter) { return; } }
    satt_varm(snart.first().copied(), None);
}
fn satt_varm(n: Option<Stalle>, oppen: Option<Stalle>) {
    // nästa rulle får den plats som den öppna (eller den som just stängdes) inte har
    static mut SIST: usize = 1; if let Some(i) = oppen.and_then(|o| inre().iter().find(|i| i.st == o)) { unsafe { SIST = i.sida; } }
    if let Some(i) = inre().iter_mut().find(|i| Some(i.st) == n) { let vill = 1 - unsafe { SIST }; if i.sida != vill { i.sida = vill; varm().kvar = varm().kvar.max(1); } }
    let (oppen, v) = (oppen.is_some(), varm()); if v.st != n { *v = Varm { st: n, kvar: 1, vila: 0, oppen, nr: 0, osynlig: false }; } v.oppen = oppen; }
/// prov: källböckerna läses innan spelet börjar, som sidan gör
#[cfg(not(target_arch = "wasm32"))] pub fn ladda_alla(t: &[Takt]) { for st in stallen(t) { forbered(st, t); } }
/// nästa rulles former läggs i grafikkortet i förväg, några per bildruta, osynligt (förut alla på en gång när den öppnades: 15 ms)
#[derive(Clone, Copy)] pub struct Varm { st: Option<Stalle>, /** former som väntar efter förra bildrutan */ pub kvar: usize, vila: u32, /** en annan rulle är öppen: bara var femte bildruta */ oppen: bool, nr: u32, pub osynlig: bool }
static mut VARM: Varm = Varm { st: None, kvar: 0, vila: 0, oppen: false, nr: 0, osynlig: false }; #[allow(static_mut_refs)] pub fn varm() -> &'static mut Varm { unsafe { &mut VARM } }
pub fn forvarm(s: &mut String) {
    let v = varm(); if !bild::gl_lage_pa() || bild::nast() { return; } let Some(st) = v.st else { return };
    v.nr = v.nr.wrapping_add(1); if v.nr % if v.oppen { 5 } else { 2 } != 0 { return; } if v.kvar == 0 { v.vila += 1; if v.vila < if v.oppen { 40 } else { 100 } { return; } } v.vila = 0; v.kvar = 0; // grafikkortet släpper en form som inte synts på tre sekunder: ett varv till då och då
    let Some((sp, sida_nr)) = inre().iter().find(|i| i.st == st).and_then(|i| i.spel.as_ref().map(|s| (s, i.sida))) else { return };
    let l = crate::effekt::lista(); let (a, b, c) = (l.op.len(), l.par.len(), l.rut.len()); varm().osynlig = true; bild::figurbudget(4); let t = bild::rita_inre(&sp.v, &sp.kam, sida_nr); bild::figurbudget(usize::MAX); varm().osynlig = false; let l = crate::effekt::lista(); l.op.truncate(a); l.par.truncate(b); l.rut.truncate(c);
    if v.vila == 0 && !v.oppen { crate::webgl::satt_klipp([0.0; 4]); }
    s.push_str(DEL); s.push_str("<!--i 1 -9000 0 yv-->"); bakom(s, 0.0, 0.0, 1.0); framfor(s, st, 0.0, 0.0, 1.0, 0.0); s.push_str(DEL); s.push_str("<!--/i-->");
    s.push_str(DEL); let _ = write!(s, "<!--i {:.5} -9000 0 {} v-->", 2.0 * A / 1280.0, ["a", "b"][sida_nr]); s.push_str(DEL); s.push_str(&t); s.push_str(DEL); s.push_str("<!--/i-->"); s.push_str(DEL);
}

// ---------------- utseendet ----------------
/// fönstrets halva bredd och höjd (16:9, som spelets egen bild), i bildens enheter 1280 × 720
pub const A: f32 = 336.0; pub const B: f32 = 189.0; const KANT: f32 = 47.0;
/// pergamentet ovanför bilden, där rubriken står
const TOPP: f32 = 47.0;
/// rullens mitt: högt upp på den sida där den som berättar inte står
pub fn mitt(w: f32, h: f32, huvud_x: f32) -> (f32, f32) { let _ = h; (if huvud_x < w * 0.55 { w - A - KANT - 24.0 } else { A + KANT + 24.0 }, B + TOPP + 14.0) }
/// ytan som andra bubblor och textrutan ska hålla sig ifrån
pub fn yta(w: f32, h: f32, huvud_x: f32) -> (f32, f32, f32, f32) { let (x, y) = mitt(w, h, huvud_x); (x - A - KANT * 0.9, y - B - TOPP, 2.0 * A + KANT * 1.8, 2.0 * B + TOPP + 24.0) }
/// en fast slump 0–1 per nummer (heltal: samma på alla kort)
fn sl(i: u32, k: u32) -> f32 { let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B); x ^= x >> 15; x = x.wrapping_mul(0x2C1B_3C6D); x ^= x >> 12; (x & 0xFFFF) as f32 / 65535.0 }
/// en egen del med sin plats: bara matrisen ändras när den rör sig
fn del(s: &mut String, x: f32, y: f32, kx: f32, ky: f32, inne: &str) { s.push_str(DEL); let _ = write!(s, r#"<g transform="matrix({:.4} 0 0 {:.4} {} {})">{inne}</g>"#, kx, ky, N(x), N(y)); s.push_str(DEL); }

/// hela rullen. `huvud`: den som berättar (x, y, radie på skärmen); `tid`: spelets tid
pub fn rita(s: &mut String, l: &Lage, huvud: (f32, f32, f32), w: f32, h: f32, tid: f32) {
    let Some(st) = l.nu else { return }; if l.oppen <= 0.0 || bild::nast() { return; }
    let Some((sp, sida_nr)) = inre().iter().find(|i| i.st == st).and_then(|i| i.spel.as_ref().map(|s| (s, i.sida))) else { return };
    let (hx, hy, hr) = huvud; let (mx, my) = mitt(w, h, hx); let sida = if mx > hx { 1.0 } else { -1.0 };
    // öppnandet: gnistor från handen, sedan växer rullen fram därifrån och fjädrar lite
    let q = ((l.oppen - 0.22) / 0.78).clamp(0.0, 1.0); let e = if q <= 0.0 { 0.0 } else { let u = q - 1.0; 1.0 + 1.9 * u * u * u + 0.9 * u * u }; let k = e.max(0.0);
    let start = (hx + sida * hr * 2.6, hy + hr * 2.2); let (cx, cy) = (start.0 + (mx - start.0) * k.min(1.0), start.1 + (my - start.1) * k.min(1.0));
    let mal = (mx - sida * (A + KANT) * 0.93, my + B * 0.66);
    if l.t < 3.2 { for i in 0..12u32 { let f = (l.t * 0.75 - 0.24 * sl(i, 81)).clamp(0.0, 1.0); if f <= 0.0 || f >= 1.0 { continue; } let (x, y) = (start.0 + (mal.0 - start.0) * f + 34.0 * (sl(i, 82) - 0.5) * (1.0 + f), start.1 + (mal.1 - start.1) * f + 40.0 * (sl(i, 83) - 0.5) * (1.0 + f)); let g = (4.0 + 6.0 * sl(i, 84)) * (f * std::f32::consts::PI).sin(); if g > 0.4 { del(s, x, y, g, g, GNISTA); } } }
    if k <= 0.01 { return; }
    let gl = bild::gl_lage_pa(); let grupp = |s: &mut String| if gl { s.push_str(DEL); let _ = write!(s, "<!--i {k:.5} {cx:.3} {cy:.3} y-->"); s.push_str(DEL); }; let slut = |s: &mut String| if gl { s.push_str(DEL); s.push_str("<!--/i-->"); s.push_str(DEL); }; let (gx, gy, gk) = if gl { (0.0, 0.0, 1.0) } else { (cx, cy, k) };
    grupp(s); bakom(s, gx, gy, gk); slut(s);
    // scenen själv
    let f = 2.0 * A * k / 1280.0; let (x0, y0) = (cx - A * k, cy - B * k); let vk = varm().kvar; bild::figurbudget(5); let inre = bild::rita_inre(&sp.v, &sp.kam, sida_nr); bild::figurbudget(usize::MAX); varm().kvar = vk;
    if bild::gl_lage_pa() { crate::webgl::satt_klipp([x0, y0, x0 + 2.0 * A * k, y0 + 2.0 * B * k]); s.push_str(DEL); let _ = write!(s, "<!--i {f:.5} {x0:.3} {y0:.3} {}-->", ["a", "b"][sida_nr]); s.push_str(DEL); s.push_str(&inre); s.push_str(DEL); s.push_str("<!--/i-->"); s.push_str(DEL); }
    else { // SVG-reserven: en egen <svg> klipper; himlens och disets färger får egna namn, ljusets färgklasser delas med den stora bilden
        let mut t = bild::platt(&inre).replace(bild::LAGER, "").replace(DEL, ""); while let (Some(a), Some(b)) = (t.find("<style>"), t.find("</style>")) { t.replace_range(a..b + 8, ""); }
        for g in ["himmel", "dis2"] { t = t.replace(&format!("id=\"{g}\""), &format!("id=\"ref{g}\"")).replace(&format!("url(#{g})"), &format!("url(#ref{g})")); }
        s.push_str(DEL); let _ = write!(s, r#"<svg x="{}" y="{}" width="{}" height="{}" viewBox="0 0 1280 720">{t}</svg>"#, N(x0), N(y0), N(2.0 * A * k), N(2.0 * B * k)); s.push_str(DEL); }
    grupp(s); framfor(s, st, gx, gy, gk, tid); slut(s);
}
/// det som ligger ovanpå scenen: den mjuka kanten, stavarna och rubriken
fn framfor(s: &mut String, st: Stalle, cx: f32, cy: f32, k: f32, tid: f32) {
    kant_fram(s, FORM, cx, cy, k, tid);
    // rubriken: vilken bok och vilken vers
    let namn = st.rubrik(); let fs = 29.0f32; let b = serieverk::text::bredd(&namn, fs); let fs = if b > 2.0 * A - 60.0 { fs * (2.0 * A - 60.0) / b } else { fs }; let b = b.min(2.0 * A - 60.0);
    let mut t = String::new(); for v in [-1.0f32, 1.0] { let x = v * (b / 2.0 + 16.0); let _ = write!(t, r##"<path d="M{} {}H{}" stroke="#a9762f" stroke-width="2.2" stroke-linecap="round" fill="none"/><path d="M{} {}l6 -5l6 5l-6 5Z" fill="#a9762f"/>"##, N(x + v * 14.0), N(-B - 21.0), N(x + v * 62.0), N(x + v * 6.0 - 6.0), N(-B - 21.0)); }
    bild::text_mitt(&mut t, &namn, 0.0, -B - 11.0, fs, "#4a2c10"); del(s, cx, cy, k, k, &t);
}
/// skenet och pergamentet
fn bakom(s: &mut String, cx: f32, cy: f32, k: f32) {
    // skenet runt om
    s.push_str(DEL); s.push_str(r##"<radialGradient id="refsken" cx=".5" cy=".5" r=".5"><stop offset="0" stop-color="#ffe9b0" stop-opacity=".8"/><stop offset=".7" stop-color="#ffe9b0" stop-opacity=".45"/><stop offset="1" stop-color="#ffe9b0" stop-opacity="0"/></radialGradient>"##); s.push_str(DEL);
    del(s, cx, cy, k, k, &format!(r#"<ellipse cx="0" cy="0" rx="{}" ry="{}" fill="url(#refsken)"/>"#, N(A + KANT + 74.0), N(B + KANT + 66.0)));
    kant_bak(s, FORM, cx, cy, k);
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
        Form::Rulle => { let mut p = String::new(); let n = 40; for i in 0..=n { let x = -a - 26.0 + (2.0 * a + 52.0) * i as f32 / n as f32; let _ = write!(p, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(x), N(-b - TOPP + 4.0 * sl(i, 71) + 3.0 * (i as f32 * 0.9).sin())); } for i in (0..=n).rev() { let x = -a - 26.0 + (2.0 * a + 52.0) * i as f32 / n as f32; let _ = write!(p, "L{} {}", N(x), N(b + 19.0 + 4.0 * sl(i, 72) - 3.0 * (i as f32 * 0.8).cos())); } p.push('Z');
            let _ = write!(d, r##"<path d="{p}" transform="translate(7 11)" fill="#241b33" opacity=".28"/><path d="{p}" fill="#ecd7a6" stroke="#6b4a26" stroke-width="3" stroke-linejoin="round"/>"##); for i in 0..16u32 { let _ = write!(d, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="#c9a869" opacity=".35"/>"##, N((sl(i, 73) * 2.0 - 1.0) * (a + 10.0)), N(if i % 2 == 0 { -b - 36.0 } else { b + 10.0 }), N(8.0 + 18.0 * sl(i, 74)), N(2.0 + 3.0 * sl(i, 75))); } }
        // guldramen: en ram med fas och små rutor i hörnen
        _ => { let _ = write!(d, r##"<path d="{}" transform="translate(8 11)" fill="#241b33" opacity=".32"/><path d="{}" fill="#5a3c14"/><path d="{}" fill="#c08a2e"/><path d="{}" fill="#edc766"/><path d="{}" fill="#a87422"/><path d="{}" fill="#f6df9a"/>"##, fyrk(31.0), fyrk(31.0), fyrk(28.0), fyrk(23.0), fyrk(9.0), fyrk(5.0));
            for i in 0..21 { let x = -a + 2.0 * a * i as f32 / 20.0; for y in [-b - 16.0, b + 16.0] { let _ = write!(d, r##"<path d="M{} {}l7 -5l7 5l-7 5Z" fill="#b57f27"/>"##, N(x - 7.0), N(y)); } } for i in 1..10 { let y = -b + 2.0 * b * i as f32 / 10.0; for x in [-a - 16.0, a + 16.0] { let _ = write!(d, r##"<path d="M{} {}l5 -7l5 7l-5 7Z" fill="#b57f27"/>"##, N(x - 5.0), N(y)); } } }
    }
    del(s, cx, cy, k, k, &d);
}
/// de fyrkantiga: det som ligger ovanpå bilden (kanten som löser upp drömmen, stavarna, fernissan)
fn kant_fram(s: &mut String, form: Form, cx: f32, cy: f32, k: f32, tid: f32) {
    let (a, b) = if form == Form::Rulle { (A + 1.5, B + 1.5) } else { (A, B) }; let (farg, bred, styrka) = match form { Form::Rulle => ("#ecd7a6", 30.0f32, ".9"), Form::Ruta => ("#fff6e4", 34.0, ".55"), _ => ("#5a3c14", 60.0, ".6") };
    // en mjuk kant på varje sida
    s.push_str(DEL); for (id, x1, y1, x2, y2) in [("refv", 0, 0, 1, 0), ("refo", 0, 0, 0, 1), ("refh", 1, 0, 0, 0), ("refn", 0, 1, 0, 0)] { let _ = write!(s, r#"<linearGradient id="{id}{}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"><stop offset="0" stop-color="{farg}" stop-opacity="{styrka}"/><stop offset="1" stop-color="{farg}" stop-opacity="0"/></linearGradient>"#, form as u8); } s.push_str(DEL);
    let f = form as u8; let hojd = bred * 0.62;
    del(s, cx, cy, k, k, &format!(r#"<rect x="{}" y="{}" width="{}" height="{}" fill="url(#refv{f})"/><rect x="{}" y="{}" width="{}" height="{}" fill="url(#refh{f})"/><rect x="{}" y="{}" width="{}" height="{}" fill="url(#refo{f})"/><rect x="{}" y="{}" width="{}" height="{}" fill="url(#refn{f})"/>"#, N(-a), N(-b), N(bred), N(2.0 * b), N(a - bred), N(-b), N(bred), N(2.0 * b), N(-a), N(-b), N(2.0 * a), N(hojd), N(-a), N(b - hojd), N(2.0 * a), N(hojd)));
    if form == Form::Rulle { // stavarna, med det upprullade pergamentet runt; de vilar inte helt stilla
        for v in [-1.0f32, 1.0] { let x = v * (a + 24.0) + 1.2 * (tid * 0.8 + v).sin(); let (px, py) = (cx + x * k, cy); let (h, h0) = (b + 17.0, b + TOPP - 4.0); let mut d = format!(r##"<rect x="-6" y="{}" width="12" height="{}" rx="4" fill="#7a4a22" stroke="#3f2611" stroke-width="2.6"/>"##, N(-h0 - 27.0), N(h + h0 + 54.0));
            for y in [-h0 - 29.0, h + 29.0] { let _ = write!(d, r##"<circle cx="0" cy="{}" r="10" fill="#8d5a2b" stroke="#3f2611" stroke-width="2.6"/><circle cx="-3" cy="{}" r="3" fill="#c08c52"/>"##, N(y), N(y - 3.0)); }
            let _ = write!(d, r##"<rect x="-18" y="{}" width="36" height="{}" rx="8" fill="#e0c68e" stroke="#6b4a26" stroke-width="3"/><rect x="-11" y="{}" width="8" height="{}" fill="#f5e6bf"/><rect x="7" y="{}" width="7" height="{}" fill="#bf9e61"/>"##, N(-h0), N(h + h0), N(-h0 + 5.0), N(h + h0 - 10.0), N(-h0 + 5.0), N(h + h0 - 10.0)); del(s, px, py, k, k, &d); } }
    if form == Form::Ram { // ett svagt ljus som glider över bilden, som över en gammal målning
        let t = (tid * 0.11).fract(); let x = -a + 60.0 + (2.0 * a - 200.0) * t; let g = (t * std::f32::consts::PI).sin(); if g > 0.05 { del(s, cx, cy, k, k, ""); del(s, cx + x * k, cy, k * g.max(0.05), k, &format!(r##"<path d="M20 {}H64L24 {}H-20Z" fill="#fff8df" opacity=".09"/>"##, N(-b), N(b))); } }
}
