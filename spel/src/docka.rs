//! Dockor: figurer, djur och saker som KLAD har målat i delar (gen/dockor.rs → lib/dockor.bin, src/gen/dockor.rs).
//! En person sitter på samma skelett som spelets andra figurer (rigg::leder), så varje rörelse i spelet fungerar: gå, springa, tala,
//! knäböja, ligga, bära. Stela delar (huvud, bål, ärm, hand, ben, fot) är en symbol med en matris – formen räknas en gång och
//! WebGL återanvänder den. Kjolen, manteln och ormar/fiskar böjs: motivets punkter flyttas efter lederna.
use crate::pensel::drag::{self, Del, Motiv}; use crate::rigg::{leder, Ansikte, Leder, Pose, KONTUR};
use serieverk::svg::{N, N4}; use std::{collections::HashMap, fmt::Write};
macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }
pub struct Person { pub id: &'static str, pub sv: &'static str, pub bak: bool, pub drakt: &'static str, pub accent: &'static str, pub hud: &'static str, pub har: &'static str, pub mantel: &'static str, pub sak: &'static str, pub skold: bool, pub vingar: bool, pub pose: &'static str, pub langd: f32, pub kvinna: bool, pub skagg: bool }
/// delar: (motiv, roll, ledens läge i förlagans enheter från fotpunkten: x framåt, y uppåt)
pub struct Djur { pub id: &'static str, pub sv: &'static str, pub cm: f32, pub ror: char, pub delar: &'static [(&'static str, char, f32, f32)] }
pub struct Sak { pub id: &'static str, pub sv: &'static str, pub cm: f32, /// i handen: bredd mot höjd (minus = spegelvänd)
    pub smal: f32, pub grepp: Option<(f32, f32)>, pub vinkel: Option<f32> }
pub use crate::gen::dockor::{DJUR, PERSONER, SAKER};
pub const BIN: &[u8] = include_bytes!("../lib/dockor.bin");
/// motivens enheter: personer 12 per cm (gen/docka: U × E), djur och saker 4 per förlagsenhet
const PCM: f32 = 12.0; const E: f32 = 4.0;
pub fn person(id: &str) -> Option<&'static Person> { PERSONER.iter().find(|p| p.id == id) }
pub fn djur(id: &str) -> Option<&'static Djur> { DJUR.iter().find(|p| p.id == id) }
pub fn sak(id: &str) -> Option<&'static Sak> { SAKER.iter().find(|p| p.id == id) }
thread_local! { static MOTIV: HashMap<String, Motiv> = drag::packa_upp(BIN).into_iter().map(|m| (m.namn.clone(), m)).collect(); }
fn hex(c: &str) -> String { format!("#{c}") }
/// en stel del vid q (cm, y uppåt) vars lokala y-axel pekar längs `d` (rakt ner = (0, −1))
struct Bild<'a> { s: &'a mut String, x: f32, y: f32, k: f32, v: f32, /// vattenytan (cm över fötterna, −1000 = inget vatten)
    yta: f32 }
impl Bild<'_> {
    fn del(&mut self, id: &str, q: (f32, f32), d: (f32, f32), skala: (f32, f32)) {
        // en stel del vars mitt är under vattnet syns inte
        if q.1 + d.1 * 10.0 < self.yta { return; }
        let (k, v) = (self.k / PCM, self.v); let (sx, sy) = (skala.0 * k, skala.1 * k);
        self.s.push_str(crate::bild::DEL);
        w!(self.s, r##"<g transform="matrix({:.5} {:.5} {:.5} {:.5} {} {})"><use href="#{id}"/></g>"##, -d.1 * v * sx, -d.0 * sx, d.0 * v * sy, -d.1 * sy, N(self.x + q.0 * self.k * v), N(self.y - q.1 * self.k));
        self.s.push_str(crate::bild::DEL);
    }
    fn vinkel(&mut self, id: &str, q: (f32, f32), grader: f32, skala: (f32, f32)) { let a = grader.to_radians(); self.del(id, q, (a.sin(), -a.cos()), skala) }
    /// ett motiv som böjs: `f` ger varje punkts läge i cm (motivets koordinater i cm in)
    fn bojd(&mut self, id: &str, enhet: f32, f: &dyn Fn(f32, f32) -> (f32, f32)) {
        let (x, y, k, v) = (self.x, self.y, self.k, self.v); let yta = self.yta; let ut = |p: (f32, f32)| { let q = f(p.0 / enhet, p.1 / enhet); (x + q.0 * k * v, y - q.1.max(yta) * k) };
        self.s.push_str(crate::bild::DEL);
        MOTIV.with(|m| if let Some(m) = m.get(id) { self.s.push_str(&drag::motiv_svg(&Motiv { namn: String::new(), palett: m.palett.clone(), delar: m.delar.iter().map(|d| match d {
            Del::Yta { farg, ringar } => Del::Yta { farg: *farg, ringar: ringar.iter().map(|r| tata(r, enhet * 4.0).into_iter().map(&ut).collect()).collect() },
            Del::Band { farg, pkt } => Del::Band { farg: *farg, pkt: pkt.iter().map(|p| { let q = ut((p.0, p.1)); (q.0, q.1, p.2 / enhet * k) }).collect() },
            Del::Blad { farg, a, b, w } => Del::Blad { farg: *farg, a: ut(*a), b: ut(*b), w: w / enhet * k } }).collect() })); });
        self.s.push_str(crate::bild::DEL);
    }
}
/// långa raka kanter får punkter emellan, så att de kan böjas
fn tata(r: &[(f32, f32)], steg: f32) -> Vec<(f32, f32)> { let mut v = vec![]; for i in 0..r.len() { let (a, b) = (r[i], r[(i + 1) % r.len()]); let n = ((b.0 - a.0).hypot(b.1 - a.1) / steg).ceil().clamp(1.0, 24.0) as usize; for j in 0..n { v.push(lerp(a, b, j as f32 / n as f32)); } } v }
fn rikt(a: (f32, f32), b: (f32, f32)) -> (f32, f32) { let (x, y) = (b.0 - a.0, b.1 - a.1); let l = x.hypot(y).max(1e-3); (x / l, y / l) }
fn lerp(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) { (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t) }
/// saken i handen: upprätt (stav, kruka) eller i vinkel mot underarmen (svärd)
fn hall(b: &mut Bild, s: &Sak, hand: (f32, f32), arm: (f32, f32)) {
    let Some(g) = s.grepp else { return }; let d = match s.vinkel { None => (0.0, -1.0), Some(v) => { let a = arm.0.atan2(-arm.1) + (v - 180.0).to_radians(); (a.sin(), -a.cos()) } };
    // greppunkten i handen: motivets fotpunkt ligger g under den
    // en stav som handen håller lågt (sitter) står på marken i stället för att gå ner i den
    let kx = s.cm; let gx = g.0 * kx * s.smal; let mut q = (hand.0 + gx * d.1 + g.1 * kx * d.0, hand.1 + gx * d.0 + g.1 * kx * d.1); if s.vinkel.is_none() && g.1 * kx > 60.0 { q.1 = if q.1 < 24.0 { 0.0 } else { q.1 }; } // och når ner till marken när handen är lite högre upp
    b.del(&format!("i_{}", s.id), q, d, (kx * s.smal * PCM / E, kx * PCM / E));
}
/// vilopose: den som håller, bär eller välsignar gör det när armen annars bara skulle hänga; en rörelse i spelet tar över steglöst
fn vila(p: &Person, sak: Option<&Sak>, pose: &Pose) -> Pose {
    let mut q = *pose; let ledig = |a: &[f32; 3]| (1.0 - (a[0].abs().max((a[1] + 10.0).abs()) - 22.0) / 26.0).clamp(0.0, 1.0);
    let mal: [Option<[f32; 2]>; 2] = match (sak, p.pose) { _ if LAGE.with(|c| c.get().famn) => [Some([38.0, -82.0]), Some([34.0, -86.0])], _ if LAGE.with(|c| c.get().laser) => [Some([22.0, -78.0]), Some([18.0, -74.0])], (Some(_), _) if p.skold => [Some([22.0, -58.0]), Some([34.0, -60.0])], (Some(_), "carry") => [Some([22.0, -78.0]), Some([18.0, -74.0])], (Some(_), _) => [Some([26.0, -52.0]), None], (None, "bless" | "point") => [Some([38.0, -102.0]), None], _ => [None, None] };
    if pose.rot.abs() < 10.0 { for i in 0..2 { if let Some(m) = mal[i] { let t = ledig(&pose.arm[i]); for j in 0..2 { q.arm[i][j] += (m[j] - q.arm[i][j]) * t; } } } } q
}
/// hela personen. Samma mått och tecken som rigg::rita_person; `tid` driver det som rör sig av sig själv (vingar, band)
#[allow(clippy::too_many_arguments)]
pub fn rita(s: &mut String, p: &Person, i_hand: Option<&Sak>, pose: &Pose, x: f32, y: f32, k: f32, vand: f32, a: &Ansikte, slap: f32, tid: f32, lw: f32) {
    let framstupa = pose.kropp > 72.0 && pose.hy < -66.0; let i_hand = if framstupa { None } else { i_hand };
    let sida = LAGE.with(|c| c.get().sida_syns); if sida > 0 { rita_fram(s, p, i_hand, &vila(p, i_hand, pose), x, y, k, vand, a, lw, sida == 2, tid); return; }
    let l: Leder = leder(&vila(p, i_hand, pose)); let vatten = LAGE.with(|c| c.get().vatten); let mut b = Bild { s, x, y, k, v: vand, yta: -1000.0 }; let ett = (1.0, 1.0);
    let bal = rikt(l.nacke, l.hoft); let hv = l.huvud_v.to_radians(); let hd = (-hv.sin(), -hv.cos());
    let (kors, krona) = LAGE.with(|c| (c.get().kors, c.get().krona)); if kors > 0.0 { rita_kors(&mut b, &l, kors, krona, lw); }
    if vatten > 0.0 { b.yta = vatten; }
    // helt under: bara ringarna på ytan syns
    if l.huvud.1 + 6.0 < vatten { return; }
    if p.vingar { let slag = (tid * 2.2).sin() * 9.0 + slap * 1.2; let q = lerp(l.nacke, l.hoft, 0.22); let g = bal.0.atan2(-bal.1).to_degrees(); b.vinkel("vinge", (q.0 + 2.0, q.1 + 1.0), g + slag - 16.0, (0.92, 0.92)); b.vinkel("vinge", q, g + slag, ett); }
    if !p.mantel.is_empty() { let (n, h) = (l.nacke, l.hoft); let bak = (h.0 - 15.0 - slap, (l.fotled[1].1.min(l.fotled[0].1) + 6.0).max(5.0)); let in_ = (h.0 + 1.0 - slap * 0.5, bak.1 + 1.0); let (t0, t1) = ((n.0 + 1.0, n.1 - 1.0), (n.0 - 8.0, n.1 - 3.0));
        b.bojd(&format!("m_{}", p.mantel), PCM, &|px, py| { let (u, t) = (px / 20.0, (py / 70.0).clamp(-0.06, 1.06)); let q = lerp(lerp(t0, t1, u), lerp(in_, bak, u), t); (q.0 - (t * 3.14).sin() * 5.0 * u, q.1) }); }
    let lem = |b: &mut Bild, i: usize| { let n = if i == 1 { "b" } else { "" }; let u = rikt(l.armb[i], l.hand[i]); b.del(&format!("u_{}{n}", p.hud), l.armb[i], u, ett); b.del(&format!("a_{}{n}", p.drakt), l.axel[i], rikt(l.axel[i], l.armb[i]), ett); };
    if p.skold { if let Some(s) = i_hand { hall(&mut b, s, l.hand[1], rikt(l.armb[1], l.hand[1])); } } lem(&mut b, 1);
    for i in [1, 0] { let n = if i == 1 { "b" } else { "" }; b.del(&format!("s_{}{n}", p.hud), l.knä[i], rikt(l.knä[i], l.fotled[i]), ett); /* foten över smalbenet: benet går ner i sandalen */ b.del(&format!("f_{}{n}", p.hud), l.fotled[i], { let d = rikt(l.fotled[i], l.ta[i]); (d.1, -d.0) }, ett); }
    // kjolen: midjan följer bålen, fållen de två benen
    let tv = (-bal.1, bal.0); let (mf, mb) = ((l.hoft.0 + tv.0 * 13.0, l.hoft.1 + tv.1 * 13.0), (l.hoft.0 - tv.0 * 13.0, l.hoft.1 - tv.1 * 13.0)); let fall = |i: usize| lerp(l.knä[i], l.fotled[i], 0.72);
    let (fa, fb) = if fall(0).0 > fall(1).0 { (fall(0), fall(1)) } else { (fall(1), fall(0)) }; let (hf, hb) = ((fa.0 + 10.0, fa.1), (fb.0 - 10.0, fb.1)); let kn = { let (a, c) = (l.knä[0], l.knä[1]); if a.0 > c.0 { (a, c) } else { (c, a) } }; let (kf, kb) = ((kn.0 .0 + 11.5, kn.0 .1), (kn.1 .0 - 11.5, kn.1 .1));
    // ligger på rygg: samma bredder, men tvärs över kroppen
    let rygg = pose.rot > 30.0; let (hf, hb, kf, kb) = if rygg { let t = |q: (f32, f32), w: f32| (q.0 + tv.0 * w, q.1 + tv.1 * w); let (h, n) = (lerp(fa, fb, 0.5), lerp(kn.0, kn.1, 0.5)); (t(h, 14.0), t(h, -13.0), t(n, 13.5), t(n, -12.5)) } else { (hf, hb, kf, kb) };
    // framstupa: tyget ligger över låren och ner till marken
    let (hf, hb, kf, kb) = if framstupa { ((kn.0 .0 + 9.0, 1.0), (l.hoft.0 - 19.0, 1.0), (kn.0 .0 + 13.0, l.hoft.1 + 15.0), (l.hoft.0 - 22.0, l.hoft.1 + 6.0)) } else { (hf, hb, kf, kb) };
    // sitter eller knäböjer: smalbenet viker bakåt, kjolen går i en båge över knäna
    b.bojd(&format!("k_{}_{}", p.drakt, p.accent), PCM, &|px, py| { let (u, t) = ((px + 15.0) / 30.0, (py / 60.0).clamp(-0.06, 1.04)); let kv = |a: (f32, f32), c: (f32, f32), e: (f32, f32)| { let g = 1.0 - t; let c = ((c.0 - (a.0 + e.0) * 0.25) * 2.0, (c.1 - (a.1 + e.1) * 0.25) * 2.0); (g * g * a.0 + 2.0 * g * t * c.0 + t * t * e.0, g * g * a.1 + 2.0 * g * t * c.1 + t * t * e.1) }; lerp(kv(mb, kb, hb), kv(mf, kf, hf), u) });
    b.del(&format!("t_{}", p.id), l.hoft, bal, ett);
    if !rygg { b.vinkel(&format!("n_{}", p.accent), (l.hoft.0 + tv.0 * -9.0, l.hoft.1 + tv.1 * -9.0), -slap * 1.5 + (tid * 1.7).sin() * 2.0, ett); }
    // halsen
    { let n = lerp(l.nacke, l.huvud, 0.55); let (p0, p1) = ((b.x + (l.nacke.0 - bal.0 * -3.0) * k * vand, b.y - (l.nacke.1 - 3.0) * k), (b.x + n.0 * k * vand, b.y - n.1 * k)); w!(b.s, r##"<path d="M{} {}L{} {}" stroke="{KONTUR}" stroke-width="{}" stroke-linecap="round"/><path d="M{} {}L{} {}" stroke="{}" stroke-width="{}" stroke-linecap="round"/>"##, N(p0.0), N(p0.1), N(p1.0), N(p1.1), N(8.6 * k + lw * 1.6), N(p0.0), N(p0.1), N(p1.0), N(p1.1), hex(p.hud), N(8.6 * k)); }
    if p.bak { b.del(&format!("b_{}", p.id), l.huvud, lerp(hd, (0.0, -1.0), 0.35), ett); }
    b.del(&format!("h_{}", p.id), l.huvud, hd, ett);
    // det levande ansiktet
    { let (kx, v) = (k, vand); b.s.push_str(crate::bild::DEL); w!(b.s, r#"<g transform="matrix({} {} {} {} {} {})" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round" stroke-linecap="round">"#, N4(-hd.1 * v * kx), N4(-hd.0 * kx), N4(hd.0 * v * kx), N4(-hd.1 * kx), N(x + l.huvud.0 * k * v), N(y - l.huvud.1 * k), N(lw / k)); crate::rigg::rita_ansikte(b.s, &hex(p.har), a, lw / k); if p.kvinna { let l = lw / k; w!(b.s, r##"<ellipse cx="4.6" cy="3.6" rx="4.4" ry="3.4" fill="url(#rodnad)" stroke="none"/>"##); if a.blink || a.sover { w!(b.s, r##"<path d="M7.8 -2.1L9.4 -1.4" fill="none" stroke-width="{}"/>"##, N(l)); } else { w!(b.s, r##"<path d="M3.6 -3Q5.6 -5.6 8.2 -3.6L9.8 -4.6M7.4 -4.2L8.6 -5.6" fill="none" stroke-width="{}"/>"##, N(l * 1.1)); } if p.id != "girl" && (a.mun >= 6 || a.mun == 0) { w!(b.s, r##"<path d="M6 7.7Q7.8 6.9 9.9 7.3Q8.6 9.4 6 7.7Z" fill="#b04a42" stroke="none"/>"##); } } b.s.push_str("</g>"); b.s.push_str(crate::bild::DEL); }
    if !p.skold { if let Some(s) = i_hand { hall(&mut b, s, l.hand[0], rikt(l.armb[0], l.hand[0])); } }
    if LAGE.with(|c| c.get().famn) { rita_lindebarn(&mut b, &l, lw); }
    if LAGE.with(|c| c.get().korset) { rita_buret_kors(&mut b, &l, lw); }
    lem(&mut b, 0);
    // huggormen som hänger vid handen (Apg 28:3): slingrar sig nedåt från handen
    if LAGE.with(|c| c.get().orm) { let (x, y, k, v) = (b.x, b.y, b.k, b.v); b.s.push_str(crate::bild::DEL); let mut d = String::new(); for i in 0..=12 { let t = i as f32 / 12.0; let q = (l.hand[0].0 + 2.0 + (t * 9.0).sin() * 5.0 * (0.4 + t), l.hand[0].1 - t * 46.0); w!(d, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(x + q.0 * k * v), N(y - q.1 * k)); }
        for (f, br) in [(KONTUR, 5.4f32), ("#6f7a3a", 3.8), ("#a8b060", 1.0)] { w!(b.s, r##"<path d="{d}" fill="none" stroke="{f}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"##, N(br * k)); } b.s.push_str(crate::bild::DEL); }
    if LAGE.with(|c| c.get().bojor) { rita_bojor(&mut b, &l, lw); }
    if LAGE.with(|c| c.get().tackelse) { rita_tackelse(&mut b, &l, lw); }
    if kors > 0.0 || krona { rita_blod(&mut b, &l, kors > 0.0, krona, LAGE.with(|c| c.get().sida)); }
    if p.skold { if let Some(s) = sak("shield") { let q = lerp(l.armb[0], l.hand[0], 0.75); let kx = s.cm; b.del("i_shield", (q.0, q.1 - 68.0 * kx), (0.0, -1.0), (kx * 0.8 * PCM / E, kx * PCM / E)); } }
}
/// figuren rakt framifrån eller bakifrån: höjderna ur samma skelett som profilen; en arm som lyfts framåt blir kortare och går inåt
#[allow(clippy::too_many_arguments)]
fn rita_fram(s: &mut String, p: &Person, i_hand: Option<&Sak>, pose: &Pose, x: f32, y: f32, k: f32, vand: f32, a: &Ansikte, lw: f32, bak: bool, tid: f32) {
    let l: Leder = leder(pose); let mut b = Bild { s, x, y, k, v: 1.0, yta: -1000.0 }; let ett = (1.0, 1.0); let ner = (0.0, -1.0); let hy = l.hoft.1; let ny = l.nacke.1; let hw = if p.kvinna { 13.2 } else { 15.4 };
    if p.vingar { let sl = (tid * 2.2).sin() * 6.0; for v in [1.0f32, -1.0] { b.v = v; b.vinkel("vinge", (-3.0, ny - 10.0), 22.0 + sl, (0.92, 0.92)); } b.v = 1.0; }
    if !p.mantel.is_empty() && !bak { b.del(&format!("m_{}", p.mantel), (-13.0, ny - 1.0), (-0.12, -1.0), (0.8, 0.92)); b.v = -1.0; b.del(&format!("m_{}", p.mantel), (-13.0, ny - 1.0), (-0.12, -1.0), (0.8, 0.92)); b.v = 1.0; }
    for v in [-1.0f32, 1.0] { let q = (v * 6.6, l.fotled[if v < 0.0 { 1 } else { 0 }].1.clamp(4.0, 12.0)); b.del(&format!("s_{}", p.hud), (q.0, q.1 + 43.0), ner, ett); b.del(&format!("ff_{}", p.hud), q, ner, ett); }
    let fall = 18.0; b.del(&format!("kf_{}_{}", p.drakt, p.accent), (0.0, hy), ner, (1.0, ((hy - fall) / 58.0).clamp(0.4, 1.3)));
    // armarna: vinkeln i axeln och armbågen i profilen blir höjd här; bakifrån ligger de som är framför kroppen bakom den
    let arm = |b: &mut Bild, i: usize| -> (f32, f32) { let v = if (i == 0) == (vand >= 0.0) { 1.0 } else { -1.0 }; let v = if bak { -v } else { v }; let (t, e) = (pose.arm[i][0].to_radians(), pose.arm[i][1].to_radians()); let f = t - e;
        let q0 = (v * (hw - 1.4), ny - 6.0); let fram = |g: f32| g.sin().abs(); let q1 = (q0.0 + v * 29.0 * (0.12 + 0.2 * fram(t)), q0.1 - 29.0 * t.cos() * 0.96); // den som håller något håller det bredvid sig, så att ansiktet syns
        let ut = i == 0 && i_hand.is_some() && !bak; let q2 = if ut { (q1.0 + v * 9.0, (q1.1 - 25.0 * f.cos() * 0.96).min(ny - 14.0)) } else { (q1.0 - v * 25.0 * (0.02 + 0.42 * fram(f)), q1.1 - 25.0 * f.cos() * 0.96) };
        let (d1, d2) = (rikt(q0, q1), rikt(q1, q2)); let (l1, l2) = ((q1.0 - q0.0).hypot(q1.1 - q0.1), (q2.0 - q1.0).hypot(q2.1 - q1.1)); b.del(&format!("u_{}", p.hud), q1, d2, (1.0, (l2 / 25.0).clamp(0.45, 1.05))); b.del(&format!("a_{}", p.drakt), q0, d1, (1.0, (l1 / 29.0).clamp(0.5, 1.05))); q2 };
    if bak { for i in 0..2 { arm(&mut b, i); } }
    b.del(&format!("{}_{}", if bak { "tr" } else { "tf" }, p.id), (0.0, hy), ner, (1.0, ((ny - hy) / 51.0).clamp(0.8, 1.1)));
    { let (p0, p1) = ((b.x, b.y - (ny - 3.0) * k), (b.x, b.y - (l.huvud.1 - 8.0) * k)); w!(b.s, r##"<path d="M{} {}L{} {}" stroke="{KONTUR}" stroke-width="{}"/><path d="M{} {}L{} {}" stroke="{}" stroke-width="{}"/>"##, N(p0.0), N(p0.1), N(p1.0), N(p1.1), N(9.0 * k + lw * 1.6), N(p0.0), N(p0.1), N(p1.0), N(p1.1), hex(p.hud), N(9.0 * k)); }
    let lyft = if pose.hals < -8.0 { 1.4 } else { 0.0 }; let hc = (0.0, l.huvud.1 + lyft);
    b.del(&format!("{}_{}", if bak { "hr" } else { "hf" }, p.id), hc, ner, ett);
    if !bak { b.s.push_str(crate::bild::DEL); w!(b.s, r#"<g transform="matrix({} 0 0 {} {} {})" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round" stroke-linecap="round">"#, N4(k), N4(k), N(x), N(y - hc.1 * k), N(lw / k)); ansikte_fram(b.s, p, a, vand, lw / k); b.s.push_str("</g>"); b.s.push_str(crate::bild::DEL);
        for i in [1, 0] { let q = arm(&mut b, i); if i == 0 { if let Some(sk) = i_hand { hall(&mut b, sk, q, (0.0, -1.0)); } } } }
    if p.skold && !bak { if let Some(sk) = sak("shield") { let kx = sk.cm; b.del("i_shield", (if vand >= 0.0 { -13.0 } else { 13.0 }, hy + 8.0 - 40.0 * kx), (0.0, -1.0), (kx * PCM / E, kx * PCM / E)); } }
}
/// ögonen, brynen och munnen framifrån (samma munformer och miner som i profil)
fn ansikte_fram(s: &mut String, p: &Person, a: &Ansikte, vand: f32, l: f32) {
    let dx = a.oga.0 as f32 * 0.35 * vand.signum(); let dy = match a.oga.1 { 1 => -1.0, -1 => 0.8, _ => 0.0 };
    for v in [-1.0f32, 1.0] { let x = v * 4.3;
        if a.blink || a.sover { w!(s, r#"<path d="M{} -1.6Q{} -0.2 {} -1.6" fill="none"/>"#, N(x - 2.0), N(x), N(x + 2.0)); } else { w!(s, r##"<ellipse cx="{}" cy="-1.8" rx="2.1" ry="2.4" fill="#fff" stroke-width="{}"/><circle cx="{}" cy="{}" r="1.25" fill="{KONTUR}" stroke="none"/>"##, N(x), N(l * 0.6), N(x + dx), N(-1.7 + dy)); if p.kvinna { w!(s, r##"<path d="M{} -2.8Q{} -5 {} -3.2" fill="none" stroke-width="{}"/>"##, N(x - 2.3), N(x), N(x + 2.3), N(l * 1.2)); } }
        let (i, u) = match a.min { -1 => (-7.4, -6.0), 1 => (-4.8, -6.4), 2 => (-6.8, -6.8), _ => (-6.0, -6.0) }; w!(s, r#"<path d="M{} {}Q{} {} {} {}" fill="none" stroke="{}" stroke-width="{}"/>"#, N(x - v * 2.2), N(i), N(x), N((i + u) * 0.5 - 1.0), N(x + v * 2.4), N(u), hex(p.har), N(l * if p.kvinna { 0.9 } else { 1.3 })); }
    if p.kvinna { for x in [-6.0, 6.0] { w!(s, r##"<ellipse cx="{}" cy="3.4" rx="3.2" ry="2.6" fill="url(#rodnad)" stroke="none"/>"##, x); } }
    let lapp = p.kvinna && p.id != "girl"; s.push_str(match if a.sover { 7 } else { a.mun } { 0 => r#"<path d="M-2.4 7.4L2.4 7.4" fill="none"/>"#, 1 | 6 => r##"<path d="M-2.8 6.8Q0 8.2 2.8 6.8L2.6 7.8Q0 9.2 -2.6 7.8Z" fill="#5a2420"/>"##, 2 => r##"<path d="M-3 6.4Q0 7.2 3 6.4Q2.6 9 0 9.2Q-2.6 9 -3 6.4Z" fill="#5a2420"/>"##, 3 => r##"<path d="M-3 6Q0 6.8 3 6Q2.8 10.2 0 10.4Q-2.8 10.2 -3 6Z" fill="#5a2420"/>"##, 4 => r##"<ellipse cx="0" cy="7.8" rx="1.8" ry="2" fill="#5a2420"/>"##, 5 => r##"<ellipse cx="0" cy="7.6" rx="1.1" ry="1.2" fill="#5a2420"/>"##, _ if a.min >= 2 => r#"<path d="M-3.4 6.2Q0 9.6 3.4 6.2" fill="none"/>"#, _ if a.min < 0 => r#"<path d="M-2.6 8Q0 6.6 2.6 8" fill="none"/>"#, _ if lapp => r##"<path d="M-2.8 7Q-1 6.2 0 6.8Q1 6.2 2.8 7Q0 9.2 -2.8 7Z" fill="#b04a42" stroke="none"/>"##, _ => r#"<path d="M-2.8 7Q0 8.4 2.8 7" fill="none"/>"# });
}
/// korset bakom den korsfäste: stolpen från marken till över huvudet, tvärbjälken i händernas höjd, skylten (bara Jesus, Matt 27:37), blod på träet
fn rita_kors(b: &mut Bild, l: &Leder, mark: f32, skylt: bool, lw: f32) {
    let (x, y, k, v) = (b.x, b.y, b.k, b.v); let p = |a: f32, c: f32| (N(x + a * k * v), N(y - c * k));
    let hy = (l.hand[0].1 + l.hand[1].1) * 0.5 - 1.0; let topp = l.huvud.1 + 34.0; let sx = l.hoft.0 - 5.0;
    let (h0, h1) = (l.hand[0].0.min(l.hand[1].0) - 16.0, l.hand[0].0.max(l.hand[1].0) + 16.0);
    b.s.push_str(crate::bild::DEL);
    let mut rekt = |x0: f32, y0: f32, x1: f32, y1: f32, f: &str, kant: bool| { let (a, c) = (p(x0, y1), p(x1, y0)); w!(b.s, r##"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{f}" stroke="{}" stroke-width="{}" stroke-linejoin="round"/>"##, a.0, a.1, c.0, a.1, c.0, c.1, a.0, c.1, if kant { KONTUR } else { f }, N(if kant { lw } else { 0.1 })); };
    rekt(sx - 8.0, -mark, sx + 8.0, topp, "#7a5230", true); rekt(sx + 2.5, -mark + 1.0, sx + 7.0, topp - 1.0, "#5e3e24", false);
    rekt(h0, hy - 7.0, h1, hy + 7.0, "#7a5230", true); rekt(h0 + 1.0, hy - 6.0, h1 - 1.0, hy - 2.0, "#5e3e24", false);
    if skylt { rekt(sx - 15.0, topp - 13.0, sx + 15.0, topp - 2.0, "#e6d8b0", true); for i in 0..2 { let y = topp - 6.5 - i as f32 * 3.6; rekt(sx - 11.0, y, sx + 11.0 - i as f32 * 5.0, y + 1.2, "#4a3a28", false); } }
    // det som runnit ner längs stolpen
    let f = l.fotled[0]; rekt(sx - 2.5, f.1 - 46.0, sx + 0.2, f.1 - 2.0, "#8e1a1a", false); rekt(sx + 2.0, f.1 - 30.0, sx + 4.0, f.1 - 2.0, "#8e1a1a", false);
    b.s.push_str(crate::bild::DEL);
}
/// blodet vid spikarna i händer och fötter, törnekronan och blodet från den i pannan
fn rita_blod(b: &mut Bild, l: &Leder, kors: bool, krona: bool, sida: bool) {
    let (x, y, k, v) = (b.x, b.y, b.k, b.v); b.s.push_str(crate::bild::DEL);
    let mut streck = |a: (f32, f32), c: (f32, f32), br: f32, f: &str| { w!(b.s, r##"<path d="M{} {}L{} {}" stroke="{f}" stroke-width="{}" stroke-linecap="round" fill="none"/>"##, N(x + a.0 * k * v), N(y - a.1 * k), N(x + c.0 * k * v), N(y - c.1 * k), N(br * k)); };
    const R: &str = "#a51c1c"; let mut rinn = |a: f32, c: f32, langd: f32, br: f32| { streck((a, c), (a, c - langd), br, R); };
    if kors { for h in l.hand { rinn(h.0 - 1.0, h.1 + 1.0, 0.5, 5.0); rinn(h.0 - 2.4, h.1, 13.0, 1.7); rinn(h.0 + 1.0, h.1, 8.0, 1.5); }
    for f in l.fotled { rinn(f.0 + 3.0, f.1 - 1.0, 0.5, 4.6); rinn(f.0 + 2.0, f.1 - 2.0, 11.0, 1.6); } }
    if sida { let (sx, sy) = (l.nacke.0 * 0.6 + l.hoft.0 * 0.4 + 5.0, l.nacke.1 * 0.55 + l.hoft.1 * 0.45); rinn(sx, sy, 1.5, 4.6); rinn(sx - 0.8, sy, 21.0, 1.9); rinn(sx + 1.4, sy, 14.0, 1.5); }
    if krona {
        // i huvudets egna riktningar: u framåt, o uppåt
        let hv = l.huvud_v.to_radians(); let o = (hv.sin(), hv.cos()); let u = (hv.cos(), -hv.sin()); let q = |a: f32, c: f32| (l.huvud.0 + u.0 * a + o.0 * c, l.huvud.1 + u.1 * a + o.1 * c);
        if kors { for (d, n) in [(-3.0, 5.0), (3.0, 8.0), (7.5, 11.0), (10.5, 6.0)] { let a = q(d, 15.0 - (d - 1.0f32).abs() * 0.3); streck(a, (a.0, a.1 - n), 1.5, R); } }
        for i in 0..8 { let a = -10.0 + i as f32 * 3.0; let c = 16.5 - (a - 1.0).abs() * 0.25; streck(q(a - 2.2, c - 1.5), q(a + 2.2, c + 1.5), 1.6, "#4e3a1e"); streck(q(a - 1.8, c + 2.4), q(a + 1.8, c - 1.6), 1.6, "#4e3a1e"); }
    }
    b.s.push_str(crate::bild::DEL);
}
/// bojorna (Apg 28:20, Ef 6:20): en järnring om varje handled och kedjan som hänger mellan dem, länk för länk
fn rita_bojor(b: &mut Bild, l: &Leder, lw: f32) {
    let (x, y, k, v) = (b.x, b.y, b.k, b.v); let p = |q: (f32, f32)| (x + q.0 * k * v, y - q.1 * k); let led = |i: usize| lerp(l.armb[i], l.hand[i], 0.84); let (a, c) = (led(1), led(0)); b.s.push_str(crate::bild::DEL);
    let d = ((a.0 - c.0).powi(2) + (a.1 - c.1).powi(2)).sqrt(); let bukt = (56.0f32 * 56.0 - d * d).max(0.0).sqrt() * 0.62 + 3.0; let n = 11; let q = |t: f32| (a.0 + (c.0 - a.0) * t, a.1 + (c.1 - a.1) * t - 4.0 * bukt * t * (1.0 - t));
    for i in 0..n { let (t0, t1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32); let (u, w) = (p(q(t0)), p(q(t1))); let (mx, my) = ((u.0 + w.0) / 2.0, (u.1 + w.1) / 2.0); let g = (w.1 - u.1).atan2(w.0 - u.0).to_degrees(); let rx = (((w.0 - u.0).powi(2) + (w.1 - u.1).powi(2)).sqrt() * 0.62).max(1.9 * k); let ry = if i % 2 == 0 { 2.1 * k } else { 0.7 * k };
        for (f, br) in [(KONTUR, 1.7 * k + lw), ("#8d9099", 1.7 * k)] { w!(b.s, r##"<ellipse rx="{}" ry="{}" transform="translate({} {}) rotate({})" fill="none" stroke="{f}" stroke-width="{}"/>"##, N(rx), N(ry), N(mx), N(my), N(g), N(br)); } }
    for i in [1usize, 0] { let m = led(i); let r = rikt(l.armb[i], l.hand[i]); let t = (r.1, -r.0); let (u, w) = (p((m.0 - t.0 * 5.2, m.1 - t.1 * 5.2)), p((m.0 + t.0 * 5.2, m.1 + t.1 * 5.2)));
        for (f, br) in [(KONTUR, 4.6 * k + lw), ("#6f727b", 4.6 * k), ("#a4a8b2", 1.3 * k)] { w!(b.s, r##"<path d="M{} {}L{} {}" stroke="{f}" stroke-width="{}" stroke-linecap="round" fill="none"/>"##, N(u.0), N(u.1), N(w.0), N(w.1), N(br)); } }
    b.s.push_str(crate::bild::DEL);
}
/// täckelset för ansiktet (2 Mos 34:33–35): ett tunt tyg från pannan ner över bröstet, i huvudets egna riktningar
fn rita_tackelse(b: &mut Bild, l: &Leder, lw: f32) {
    let (x, y, k, v) = (b.x, b.y, b.k, b.v); let hv = l.huvud_v.to_radians(); let o = (hv.sin(), hv.cos()); let u = (hv.cos(), -hv.sin());
    let q = |a: f32, c: f32| { let p = (l.huvud.0 + u.0 * a + o.0 * c, l.huvud.1 + u.1 * a + o.1 * c); format!("{} {}", N(x + p.0 * k * v), N(y - p.1 * k)) }; b.s.push_str(crate::bild::DEL);
    w!(b.s, r##"<path d="M{}C{} {} {}C{} {} {}C{} {} {}C{} {} {}Z" fill="#f1e8d2" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, q(-5.0, 14.0), q(0.0, 18.5), q(10.0, 17.5), q(13.5, 9.0), q(17.5, 1.0), q(17.0, -14.0), q(18.0, -29.0), q(12.0, -32.0), q(3.0, -31.0), q(-3.0, -27.0), q(-1.0, -14.0), q(-5.0, 2.0), q(-5.0, 14.0), N(lw));
    w!(b.s, r##"<path d="M{}C{} {} {}M{}C{} {} {}" stroke="#cbbd9a" stroke-width="{}" fill="none" stroke-linecap="round"/>"##, q(6.0, 11.0), q(9.0, 0.0), q(8.0, -14.0), q(10.0, -26.0), q(0.0, 9.0), q(2.0, -4.0), q(1.0, -14.0), q(3.0, -25.0), N(lw * 0.8));
    b.s.push_str(crate::bild::DEL);
}
/// lindebarnet i famnen (Matt 2:11, Luk 2:7): ett knyte vid händerna, ansiktet upp mot den som bär
fn rita_lindebarn(b: &mut Bild, l: &Leder, lw: f32) {
    let (x, y, k, v) = (b.x, b.y, b.k, b.v); let (cx, cy) = ((l.hand[0].0 + l.hand[1].0) * 0.5 + 1.0, (l.hand[0].1 + l.hand[1].1) * 0.5 + 5.0); b.s.push_str(crate::bild::DEL);
    let gr = -14.0 * v; w!(b.s, r##"<g transform="translate({} {}) rotate({}) scale({:.4} {:.4})" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round">"##, N(x + cx * k * v), N(y - cy * k), N(gr), v * k, k, N(lw / k));
    w!(b.s, r##"<path d="M-19 -3C-17 -9 -4 -10 10 -8C17 -7 20 -3 20 1C20 6 15 9 8 9C-4 10 -17 8 -19 3Z" fill="#efe6d0"/><path d="M-12 -7L-6 8M-3 -9L4 9" fill="none" stroke="#c9bb98"/><circle cx="14" cy="-1.5" r="7" fill="#efe6d0"/><circle cx="14.6" cy="-1.5" r="5" fill="#e2b48c"/><path d="M12.4 -2.2h1.6M16 -2.2h1.6" stroke="{KONTUR}" fill="none"/>"##);
    b.s.push_str("</g>"); b.s.push_str(crate::bild::DEL);
}
/// korset på axeln: långstocken släpar i marken bakom, tvärbjälken vid axeln
fn rita_buret_kors(b: &mut Bild, l: &Leder, lw: f32) {
    let (x, y, k, v) = (b.x, b.y, b.k, b.v); let (cx, cy) = (l.nacke.0 - 14.0, l.nacke.1 - 20.0); b.s.push_str(crate::bild::DEL);
    let gr = -(cy - 6.0).atan2(170.0).to_degrees() * v; // änden når marken 170 cm bakom
    w!(b.s, r##"<g transform="translate({} {}) rotate({}) scale({:.4} {:.4})" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round">"##, N(x + cx * k * v), N(y - cy * k), N(gr), v * k, k, N(lw / k));
    w!(b.s, r##"<rect x="-212" y="-7" width="262" height="14" fill="#8a5f38"/><rect x="-7" y="-46" width="14" height="92" fill="#7a5230"/><path d="M-190 -1H-60M12 2H42" fill="none" stroke="#6b4526"/>"##);
    b.s.push_str("</g>"); b.s.push_str(crate::bild::DEL);
}
/// krubban på marken, tom eller med det lindade barnet (Luk 2:7)
pub fn rita_krubba(s: &mut String, x: f32, y: f32, k: f32, barn: bool, lw: f32) {
    let Some(d) = SAKER.iter().find(|d| d.id == "manger") else { return }; s.push_str(crate::bild::DEL); rita_sak(s, d, x, y, k, 1.0, 0.0); s.push_str(crate::bild::DEL);
    if barn { let l = Leder { hand: [(-1.0, 52.0), (-1.0, 52.0)], ..Default::default() }; let mut b = Bild { s, x, y, k, v: 1.0, yta: -1000.0 }; rita_lindebarn(&mut b, &l, lw); }
}
/// vad djuret gör
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DjurLage { /// gångens fas i varv
    pub fas: f32, /// 0 stilla … 1 går … 2 springer
    pub fart: f32, pub tid: f32, /// 0 huvudet uppe … 1 betar
    pub bete: f32, /// 0 på marken … 1 flyger
    pub flyger: f32, /// 0 … 1 ligger
    pub ligger: f32 }
/// ett djur som står still på en punkt i bilden (linneduken, Apg 10:12)
pub fn rita_djur_still(s: &mut String, id: &str, x: f32, y: f32, k: f32, vand: f32, tid: f32) { if let Some(d) = DJUR.iter().find(|d| d.id == id) { rita_djur(s, d, x, y, k, vand, &DjurLage { tid: (tid * 12.0).floor() / 12.0, ..DjurLage::default() }) } }
pub fn rita_djur(s: &mut String, d: &Djur, x: f32, y: f32, k: f32, vand: f32, g: &DjurLage) {
    let kc = k * d.cm; let mut b = Bild { s, x, y, k: kc, v: vand, yta: -1000.0 }; let sk = (PCM / E, PCM / E); let tau = std::f32::consts::TAU; let fart = g.fart.min(2.0);
    if matches!(d.ror, 's' | 'm') { // slingrar: en våg genom kroppen, störst i svansen
        let (n, _, lx, ly) = d.delar[0]; let (amp, vl, hz) = if d.ror == 's' { (5.0, 46.0, 1.0) } else { (5.5, 95.0, 0.9) }; let takt = g.tid * hz * (0.35 + fart * 0.9) + g.fas; let bas = if d.ror == 's' { 0.0 } else { 18.0 * g.flyger };
        b.bojd(n, E, &|px, py| { let f = ((40.0 - px) / 80.0).clamp(0.12, 1.0); (px + lx, ly - py + bas + (px / vl * tau + takt * tau).sin() * amp * f * (0.35 + fart * 0.5).min(1.0)) }); return; }
    let hopp = if d.ror == 'h' { (g.fas * tau * 0.5).sin().abs() * 16.0 * fart.min(1.0) } else { 0.0 }; let gung = (g.fas * tau * 2.0).sin() * 1.3 * fart.min(1.0) + hopp + if d.ror == 'v' { 6.0 * (g.tid * 3.0).sin() } else { 0.0 }; let sjunk = g.ligger * 26.0;
    let slag = if d.ror == 'v' || g.flyger > 0.05 { (g.tid * tau * if d.cm < 0.2 { 9.0 } else { 2.6 }).sin() } else { 0.0 };
    for (n, roll, lx, ly) in d.delar { let (lx, ly) = (*lx, *ly); match roll {
        '1'..='4' => { // diagonala par; springer: fram- och bakben parvis
            let f = match (roll, fart > 1.4) { ('1' | '4', false) => 0.0, (_, false) => 0.5, ('1', true) => 0.08, ('3', true) => 0.0, ('2', true) => 0.55, _ => 0.47 }; let v = ((g.fas + f) * tau).sin(); let lyft = ((g.fas + f) * tau).cos().max(0.0) * 3.0 * fart.min(1.0);
            let amp = if d.ror == 'k' { 14.0 } else if d.ror == 'h' { 30.0 } else { 17.0 + 9.0 * (fart - 1.0).max(0.0) }; let fly = g.flyger * -55.0;
            b.vinkel(n, (lx, ly + gung * 0.4 + lyft + hopp * 0.5 - sjunk * 0.55), v * amp * fart.min(1.0) + fly + g.ligger * if matches!(roll, '2' | '4') { 74.0 } else { -74.0 }, sk); }
        'h' => b.vinkel(n, (lx, ly + gung - sjunk), (g.tid * 1.3).sin() * 1.6 + ((g.fas * tau * 2.0).sin() * 3.0) * fart.min(1.0) - g.bete * if d.ror == 'f' { 50.0 } else { 46.0 } * 1.0, sk),
        'x' | 'y' => { let v = 0.72 + 0.3 * slag; b.vinkel(n, (lx, ly + gung), slag * if *roll == 'x' { 9.0 } else { -9.0 }, (sk.0 * v, sk.1)); }
        's' => b.vinkel(n, (lx, ly + gung - sjunk), (g.tid * 2.6).sin() * 7.0 + (g.tid * 0.9).sin() * 4.0, sk),
        'v' | 'w' => { let far = if *roll == 'v' { 0.8 } else { 1.0 }; if g.flyger > 0.05 || d.ror == 'v' { b.vinkel(n, (lx, ly + gung), slag * -10.0, (sk.0, sk.1 * (0.35 + 0.75 * slag * far).clamp(-1.0, 1.1))); } else { b.vinkel(n, (lx, ly + gung - sjunk), (g.tid * 1.1).sin() * 2.0, sk); } }
        _ => b.vinkel(n, (lx, ly + gung - sjunk), if d.ror == 'h' { -hopp * 0.8 } else { 0.0 }, sk),
    } }
}
/// en sak som står på marken
pub fn rita_sak(s: &mut String, d: &Sak, x: f32, y: f32, k: f32, vand: f32, vrid: f32) { let mut b = Bild { s, x, y, k, v: vand, yta: -1000.0 }; b.vinkel(&format!("i_{}", d.id), (0.0, 0.0), vrid, (d.cm * PCM / E, d.cm * PCM / E)); }
/// alla motiv som symboler
pub fn symboler() -> String { drag::symboler(BIN) }

// ---------------- dockan i spelet ----------------
/// vilken docka en figur är: Film = bara när dockorna är på i inställningarna
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Docka { #[default] Ingen, Person(u16), Djur(u16), Film(u16) }
/// inställningen "KLAD-figurer i filmen"
pub static I_FILMEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
fn vald(d: Docka) -> Docka { match d { Docka::Film(i) if I_FILMEN.load(std::sync::atomic::Ordering::Relaxed) => Docka::Person(i), Docka::Film(_) => Docka::Ingen, d => d } }
pub fn langd(u: &crate::rigg::Utseende) -> Option<f32> { match vald(u.docka) { Docka::Person(i) => Some(PERSONER[i as usize].langd * u.storlek), Docka::Djur(_) => Some(u.storlek), _ => None } }
/// rollens docka efter namnet (spelets namn → förlagans), annars efter utseendet: kung, soldat, kvinna, barn, man … och fröet
pub fn for_namn(namn: &str, u: &crate::rigg::Utseende) -> Docka {
    use crate::rigg::Huvud; const ANNAT: &[(&str, &str)] = &[("Goliat", "goliath"), ("Johannes döparen", "john-baptist"), ("Ängeln", "angel"), ("Gabriel", "angel"), ("Mikael", "angel"), ("Änglarna", "angel"), ("Mose", "moses"), ("Moses", "moses"), ("Tertius", "scribe"), ("Skrivaren", "scribe"), ("Brevskrivaren", "scribe"), ("Pilatus", "pilate"), ("Pontius Pilatus", "pilate"), ("Judas Iskariot", "judas"), ("Maria från Magdala", "mary-magdalene"), ("Maria Magdalena", "mary-magdalene"), ("Rakel", "rachel"), ("Rebecka", "rebekah"), ("Farao", "pharaoh"), ("Kung Saul", "saul"), ("Översteprästen", "priest"), ("Prästen", "priest"), ("Prästerna", "priest"), ("Leviterna", "levi"), ("Du", "young-man"), ("Tjuven", "cain"), ("Lois", "naomi"), ("Moses mor", "ruth"), ("Den rike", "absalom"), ("Diotrefes", "laban"), ("Mormodern", "naomi"), ("En äldre kvinna", "widow"), ("Flickan", "girl"), ("Döttrarna", "eve"), ("Herodias dotter", "girl"), ("Dottern", "girl"), ("Jeftas dotter", "girl")];
    let hitta = |id: &str| PERSONER.iter().position(|p| p.id == id).map(|i| Docka::Film(i as u16)); if u.trasor || namn == "Djävulen" { return Docka::Ingen; } // djävulen (Jud 1:9) i svart: ingen docka har svarta kläder
    if let Some((_, id)) = ANNAT.iter().find(|x| x.0 == namn) { return hitta(id).unwrap_or_default(); }
    // Silvanus i breven är Silas i Apostlagärningarna: samma docka
    if namn == "Silvanus" { if let Some(s) = crate::utseende::utseende_ur("man, skägg, grön tunika, brun mantel", "Silas") { return for_namn("Silas", &s); } }
    if namn == "Priska" { if let Some(s) = crate::utseende::utseende_ur("kvinna, grön tunika, vit huvudduk", "Priscilla") { return for_namn("Priscilla", &s); } }
    // rollerna (Man, Kung …) är inga namn: de första 19 i förlagan
    if let Some(i) = PERSONER.iter().skip(19).position(|p| p.sv == namn) { return Docka::Film(i as u16 + 19); }
    // folket har samma namn men olika utseende (Folket#0, #1 …): fröet är båda
    let f = crate::utseende::fro(&format!("{namn}{}{}{}{}", u.tunika, u.har, u.hud, u.balte)); let val = |v: &[&str]| hitta(v[/* u32: samma docka på värden som i webbläsaren, där usize är 32 bitar */ (f >> 7) as u32 as usize % v.len()]).unwrap_or_default();
    if (0.01..0.1).contains(&u.alder) { return val(&["child"]); }
    match u.huvud { Huvud::Krona => return if u.kvinna { val(&["queen", "esther"]) } else { val(&["king", "manasseh", "asa", "jeroboam", "zedekiah", "cyrus"]) }, Huvud::Hjalm => return val(&["soldier", "abner"]), _ => {} }
    if u.kvinna { return val(&["leah", "rachel", "naomi", "bride", "deborah", "delilah", "eve", "widow", "rahab"]); }
    if u.alder > 0.6 { return val(&["elder", "barnabas", "job", "mordecai", "samuel", "jonah"]); }
    if u.skagg { val(&["man", "disciple", "bridegroom", "lot", "adam", "isaac", "fisherman", "lazarus", "judas"]) } else { val(&["servant", "young-man", "cain", "pilate", "daniel", "man"]) }
}
pub fn barn() -> Docka { PERSONER.iter().position(|p| p.id == "child").map(|i| Docka::Film(i as u16)).unwrap_or_default() }
pub fn ar_docka(u: &crate::rigg::Utseende) -> bool { vald(u.docka) != Docka::Ingen }
/// det som inte finns i posen: saken i handen, tiden och djurets rörelse. Sätts före varje figur (satt_lage)
#[derive(Clone, Copy, Default)] struct Lage { hand: Option<usize>, tid: f32, djur: DjurLage, /// vattenytan över fötterna (cm): det som är under syns inte
    vatten: f32, /// på korset: så långt under fötterna (cm) marken är; 0 = inte på korset. Och törnekronan
    kors: f32, krona: bool, famn: bool, korset: bool, sida: bool, orm: bool, tackelse: bool, bojor: bool, laser: bool, /// 0 profil, 1 framifrån, 2 bakifrån (src/blick.rs)
    sida_syns: u8 }
thread_local! { static LAGE: std::cell::Cell<Lage> = const { std::cell::Cell::new(Lage { hand: None, tid: 0.0, djur: DjurLage { fas: 0.0, fart: 0.0, tid: 0.0, bete: 0.0, flyger: 0.0, ligger: 0.0 }, vatten: 0.0, kors: 0.0, krona: false, famn: false, korset: false, sida: false, orm: false, tackelse: false, bojor: false, laser: false, sida_syns: 0 }) }; }
/// spelets egna saker som dockorna kan hålla
fn saknr(sort: &str) -> Option<usize> { let id = match sort { "kruka" => "jar", "korg" => "basket", "bröd" => "bread", s => s }; SAKER.iter().position(|s| s.id == id && s.grepp.is_some()) }
/// ritas föremålet i dockans hand (och alltså inte för sig)?
pub fn i_handen(v: &crate::varld::Varld, f: usize) -> bool { let f = &v.foremal[f]; f.2.map_or(false, |a| matches!(vald(v.aktorer[a].ut.docka), Docka::Person(_)) && saknr(f.1).is_some()) }
/// före en figur ritas: läser världen. Ger det som figurens nyckel i ritcachen också måste bero på.
pub fn satt_lage(v: &crate::varld::Varld, i: usize) -> u64 {
    let a = &v.aktorer[i]; let d = vald(a.ut.docka); if d == Docka::Ingen { return 0; }
    let buren = v.foremal.iter().find(|f| f.2 == Some(i)).and_then(|f| saknr(f.1)); let tid = ((v.tid + i as f32 * 0.37) * 15.0).round() / 15.0;
    let mut l = Lage { hand: buren, tid: 0.0, djur: DjurLage::default(), vatten: 0.0, kors: 0.0, krona: false, famn: false, korset: false, sida: false, orm: false, tackelse: false, bojor: false, laser: false, sida_syns: 0 }; let fart = a.vel.plan().len();
    match d {
        Docka::Person(p) => { let p = &PERSONER[p as usize]; if l.hand.is_none() && !p.sak.is_empty() && !a.sover && a.hallning < 2 { l.hand = SAKER.iter().position(|s| s.id == p.sak); } if p.vingar { l.tid = tid; } }
        Docka::Djur(n) => { let dj = &DJUR[n as usize]; let steg = 34.0 * dj.cm / 100.0 * 2.0 * a.ut.storlek; // ett varv i gången ≈ två steg
            let ff = if fart > 0.12 { (fart / 1.1).clamp(0.45, 2.0) } else { 0.0 }; let q = (v.tid * 0.13 + i as f32 * 0.71).sin(); let _ = steg;
            l.djur = DjurLage { fas: if ff > 0.0 { a.fas } else { 0.0 }, fart: if dj.ror == 'm' { 0.8 } else { ff }, tid, bete: if ff == 0.0 && !matches!(dj.ror, 'v' | 'k') && dj.id != "owl" { ((q - 0.35) * 5.0).clamp(0.0, 1.0) } else { 0.0 }, flyger: if a.svavar && dj.ror == 'f' { 1.0 } else { 0.0 }, ligger: if a.hallning == 2 && dj.ror == 'g' { 1.0 } else { 0.0 } }; }
        _ => {}
    }
    if let Docka::Person(_) = d { let dj = crate::dop::djup(a) * 100.0 / crate::utseende::langd(&a.ut); l.vatten = (dj / 1.5).round() * 1.5; if l.vatten > 0.0 { l.hand = None; } }
    if a.over == Some(crate::rigg::Klipp::Korsfast) { l.hand = None; l.kors = (a.pos.y * 100.0 / crate::utseende::langd(&a.ut)).max(1.0); l.krona = a.namn == "Jesus"; l.sida = a.marke & 2 > 0; }
    if a.marke & 1 > 0 { l.krona = true; } l.tackelse = a.marke & 256 > 0; l.bojor = a.marke & 512 > 0; l.laser = a.marke & 1024 > 0 && matches!(d, Docka::Person(_)); if l.laser { l.hand = SAKER.iter().position(|s| s.id == "scroll"); } if a.marke & 8 > 0 { l.orm = true; l.hand = None; }
    if a.sida > 0 && l.vatten == 0.0 && l.kors == 0.0 && !a.famn && !a.korset && a.marke & (25 | 256 | 512) == 0 { l.sida_syns = a.sida; }
    if a.famn { l.hand = None; l.famn = true; } if a.korset { l.hand = None; l.korset = true; }
    LAGE.with(|c| c.set(l)); use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new();
    (l.hand, l.tid.to_bits(), l.vatten.to_bits(), l.kors.to_bits(), l.krona, l.famn, l.korset, l.sida, l.orm, (l.tackelse, l.bojor, l.laser), l.sida_syns, format!("{:?}", d)).hash(&mut h); if matches!(d, Docka::Djur(_)) { let q = |x: f32| (x * 40.0).round() as i32; (q(l.djur.fas), q(l.djur.fart), l.djur.tid.to_bits(), q(l.djur.bete), q(l.djur.flyger), q(l.djur.ligger)).hash(&mut h); } h.finish() | 1
}
/// rigg::rita_person frågar här först: är figuren en docka ritas dockan
#[allow(clippy::too_many_arguments)]
pub fn rita_om(s: &mut String, u: &crate::rigg::Utseende, pose: &Pose, x: f32, y: f32, k: f32, vand: f32, a: &Ansikte, slap: f32, lw: f32) -> bool {
    let l = LAGE.with(|c| c.get());
    match vald(u.docka) { Docka::Person(i) => { rita(s, &PERSONER[i as usize], l.hand.map(|h| &SAKER[h]), pose, x, y, k, vand, a, slap, l.tid, lw); true } Docka::Djur(i) => { rita_djur(s, &DJUR[i as usize], x, y, k, vand, &l.djur); true } _ => false }
}
/// ett löst föremål på marken i KLAD-stil (bara dockscenernas egna: engelska id)
pub fn rita_foremal(s: &mut String, sort: &str, x: f32, y: f32, sc: f32) -> bool { let Some(d) = SAKER.iter().find(|d| d.id == sort) else { return false }; rita_sak(s, d, x, y, sc / 100.0, 1.0, 0.0); true }

// ---------------- dockscenerna ----------------
/// (slag P person, D djur, S sak; id; fotpunkten i scenens 1600 × 900; skala; spegelvänd; vridning)
pub struct Scen { pub id: &'static str, pub titel: &'static str, pub bak: usize, pub fram: usize, pub figurer: &'static [(char, &'static str, f32, f32, f32, bool, f32)] }
pub use crate::gen::dockscener::SCENER;
pub const SCEN_BIN: &[u8] = include_bytes!("../lib/dockscener.bin");
/// kulissens enheter per scenenhet (gen/dockscener.rs K × E)
pub const SCEN_E: f32 = 1.2;
/// kameran i en dockscen: figurerna står på ett golv vars horisont ligger här i bilden, och på djup 12 m är 148 enheter en meter
pub const HZ: f32 = 63.0; pub const PXM: f32 = 148.0; pub const DJUP: f32 = 12.0; pub const HOJD: f32 = 5.3;
pub struct DockLage { pub nr: usize, /// sakerna som står fast: (läge, sak, storlek, spegelvänd, vridning)
    pub saker: Vec<(crate::v3::V3, usize, f32, bool, f32)>, /// hemma, nästa infall (s), pågående gest (s) per aktör
    pub liv: Vec<(usize, crate::v3::V3, f32, f32)>, pub bak: String, pub fram: String }
/// kulissens två lager som SVG (en gång per scen)
pub fn kuliss(nr: usize) -> (String, String) { let s = &SCENER[nr]; let alla = drag::packa_upp(SCEN_BIN); let ta = |b: &str, n: usize| (0..n).filter_map(|j| alla.iter().find(|m| m.namn == format!("{b}_{}_{j}", s.id))).map(drag::motiv_svg).collect::<String>(); (ta("q", s.bak), ta("w", s.fram)) }

/// en figur utanför världen (drömbubblan): inget vatten, inget kors, profil
pub fn prova_lage() { LAGE.with(|c| c.set(Lage::default())); }
/// prov (dockark fram): vilken sida nästa figur ritas från
pub fn prova_sida(n: u8) { LAGE.with(|c| { let mut l = c.get(); l.sida_syns = n; c.set(l); }); }
