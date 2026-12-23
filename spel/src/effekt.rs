//! Effekterna (2026-12-22, prompter/2026-12-22-effekter-3.md): regn, eld, ljus från ovan, molnstoden, havet som delas … ritade av
//! grafikkortet mellan bildens vanliga delar. Var i Bibeln de syns: design/effekter.rs. Skuggarna: gen/effekt_skuggor.rs.
//! Bilden är en ritlista som ritas i ett anrop (src/webgl.rs). En effekt läggs in som "<!--e N-->" i texten; sidan delar anropet
//! där och ritar effekt N emellan. Därför hamnar elden bakom den som står framför den. Tre sorter:
//!   KORN  – partiklar som räknas i grafikkortet ur nummer och tid (ingen kostnad i processorn, hur många de än är)
//!   YTA   – hela bilden, punkt för punkt (mörker med ljus i, havet, strålar)
//!   RUTOR – några få rutor som måste minnas (fotspår, damm, blixtens grenar, ormen)
//! P (32 tal per anrop): 0–2 = var enheten hamnar i bilden (px per enhet, x, y), 3 = tiden, resten effektens egna.
//! Bara i WebGL-läget; SVG-reserven ritar som förut.
#[path = "../design/effekter.rs"] pub mod tabell;
use crate::v3::*; use crate::varld::{Plats, Varld, Slag}; pub use tabell::E;
pub const KORN: u32 = 0; pub const YTA: u32 = 1; pub const RUTOR: u32 = 2; pub const GRAS: u32 = 3;
// skuggarnas nummer (gen/effekt_skuggor.rs)
mod k { pub const REGN: u32 = 1; pub const HAGEL: u32 = 2; pub const SAND: u32 = 3; pub const STOD: u32 = 4; pub const SKY: u32 = 5; pub const SVARM: u32 = 6; pub const ELDREGN: u32 = 7; pub const STRALE: u32 = 8; pub const STJARNOR: u32 = 9; pub const ROK: u32 = 10; pub const ELD: u32 = 11; pub const GLIMT: u32 = 12; }
mod y { pub const MORKER: u32 = 1; pub const SAND: u32 = 2; pub const HAV: u32 = 3; pub const BAGE: u32 = 4; pub const PELARE: u32 = 5; pub const VINTERGATA: u32 = 6; pub const STRALAR: u32 = 7; }
/// hur många partiklar: de antal användaren tyckte såg bra ut utan att hacka (2026-12-22)
mod antal { pub const REGN: f32 = 1050.0; pub const HAGEL: (f32, f32) = (300.0, 800.0); pub const ELDSTOD: u32 = 1000; pub const MOLNSTOD: u32 = 600; pub const SKY: u32 = 420; pub const GRASHOPPOR: u32 = 420; pub const FAGLAR: u32 = 34; pub const FLUGOR: u32 = 260; pub const STJARNOR: u32 = 650; pub const VATTEN: (f32, f32) = (50.0, 1700.0); pub const SANDSTORM: u32 = 700; pub const GRAS: f32 = 2400.0; pub const ELD: u32 = 240; pub const GLIMT: u32 = 220; pub const ELDREGN: u32 = 520; }
#[derive(Clone, Copy)] pub struct Op { pub vid: u32, pub sort: u32, pub vad: u32, pub n: u32, pub par: u32 }
/// det som ritas i den här bilden: anropen, deras tal, rutorna (x y b h vridning r g b a form, i bildens 1280 × 720)
#[derive(Default)] pub struct Ritlista { pub op: Vec<Op>, pub par: Vec<f32>, pub rut: Vec<f32> }
static mut LISTA: Ritlista = Ritlista { op: vec![], par: vec![], rut: vec![] };
#[allow(static_mut_refs)] pub fn lista() -> &'static mut Ritlista { unsafe { &mut LISTA } }
pub fn ny_bild() { let l = lista(); l.op.clear(); l.par.clear(); l.rut.clear(); }
// rutornas former (FS i gen/effekt_skuggor.rs)
const GLOD: f32 = 0.0; const PUFF: f32 = 1.0; const STRECK: f32 = 3.0; const PRICK: f32 = 7.0; const RING: f32 = 9.0;
type Rgb = (f32, f32, f32);
const fn hex(h: u32) -> Rgb { ((h >> 16 & 255) as f32 / 255.0, (h >> 8 & 255) as f32 / 255.0, (h & 255) as f32 / 255.0) }
fn bl(a: Rgb, b: Rgb, t: f32) -> Rgb { (lerp(a.0, b.0, t), lerp(a.1, b.1, t), lerp(a.2, b.2, t)) }
fn mj(a: f32, b: f32, x: f32) -> f32 { jamn((x - a) / (b - a)) }
fn h(i: u32, k: u32) -> f32 { let mut x = i.wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B); x ^= x >> 15; x = x.wrapping_mul(0x2C1B_3C6D); x ^= x >> 12; x = x.wrapping_mul(0x297A_2D39); x ^= x >> 15; (x & 0xFF_FFFF) as f32 / 16_777_216.0 }
/// en ruta i bildens punkter; `add` = ljuset läggs på i stället för att täcka
fn ruta(x: f32, y: f32, b: f32, hj: f32, v: f32, c: Rgb, a: f32, add: bool, form: f32) { lista().rut.extend_from_slice(&[x, y, b, hj, v, c.0 * a, c.1 * a, c.2 * a, if add { 0.0 } else { a }, form]); }
/// rutorna sedan `fran` blir ett anrop
fn rutor(s: &mut String, fran: usize) { let l = lista(); let n = (l.rut.len() / 10 - fran) as u32; if n > 0 { l.op.push(Op { vid: 0, sort: RUTOR, vad: fran as u32, n, par: 0 }); marke(s); } }
fn forsta() -> usize { lista().rut.len() / 10 }
fn marke(s: &mut String) { use std::fmt::Write; let _ = write!(s, "<!--del--><!--e {}--><!--del-->", lista().op.len() - 1); }
fn anrop(s: &mut String, sort: u32, vad: u32, n: u32, p: &[f32]) { if n == 0 { return; } let l = lista(); let par = l.par.len() as u32; l.par.extend_from_slice(p); l.par.resize(par as usize + 32, 0.0); l.op.push(Op { vid: 0, sort, vad, n, par }); marke(s); }
/// partiklar fästa i världen: enheten är en meter i punktens djup
fn korn_vid(s: &mut String, k: &Kamera, p: V3, tid: f32, vad: u32, n: u32, q: &[f32]) { if let Some((x, y, sc)) = k.proj(p) { let mut u = vec![sc, x, y, tid]; u.extend_from_slice(q); anrop(s, KORN, vad, n, &u); } }
/// hela bilden: 16 × 9 enheter, nere till vänster är 0
fn hel(k: &Kamera, tid: f32, q: &[f32]) -> Vec<f32> { let mut u = vec![k.w / 16.0, 0.0, k.h, tid]; u.extend_from_slice(q); u }
/// i världen: partiklarna står i scenen och kameran går förbi dem (VS_KORN, `dj`)
fn varlden(k: &Kamera, tid: f32, q: &[f32]) -> Vec<f32> { let mut u = vec![k.f, k.w / 2.0 + k.skak.0, k.hor + k.skak.1, tid, k.pos.x, k.pos.y, k.pos.z]; u.extend_from_slice(q); u }
/// långt bort (berget på Sinai, elden över Sodom): samma enheter som `hel`, men fäst i världen 260 m bort, så att det inte följer med kameran
fn fjarran(k: &Kamera, x0: f32) -> (f32, f32) { let q = (260.0 + 9.0) / (260.0 + k.pos.z.max(1.0)); (q, k.w / 2.0 + (x0 - k.pos.x) * k.f / (260.0 + k.pos.z.max(1.0))) }
/// marken i de enheterna: horisonten och hur fort den kommer nedåt (y = hor − c / djupet), och kamerans x
fn mark(k: &Kamera) -> [f32; 4] { let e = k.w / 16.0; [(k.h - k.hor) / e, k.pos.y * k.f / e, k.f / e, k.pos.x] }

/// en effekt som pågår: sedan när, hur stark (0–1), på väg till, var (och på vem)
#[derive(Clone)] pub struct Fx { pub e: E, pub t: f32, pub st: f32, pub mal: f32, pub p: V3, pub pa: Option<usize>, pub namn: &'static str, fran_borjan: bool }
#[derive(Clone, Copy)] struct Spar { p: V3, t: f32, v: f32, k: f32 }
#[derive(Clone, Copy)] struct Damm { p: V3, vel: V3, t: f32, l: f32, r: f32 }
/// det som måste minnas mellan bilderna (ligger i världen: en ny scen börjar tom)
#[derive(Clone, Default)] pub struct Minne { pub fx: Vec<Fx>, vers: (u32, u32), spar: Vec<Spar>, damm: Vec<Damm>, steg: Vec<f32>, blixt: Vec<(f32, f32, f32, f32, f32)>, slag: f32, nasta: f32, fro: u32, pub offer: bool, /** natten har redan mörknat (0–1) */ pub natt: f32 }
impl Minne { /// en effekt håller på att börja eller sluta (versen väntar)
    pub fn pagar(&self) -> bool { self.fx.iter().any(|f| (f.st - f.mal).abs() > 0.08) }
    fn r(&mut self) -> f32 { self.fro = self.fro.wrapping_add(1); h(self.fro, 77) } fn m(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.r() } }

fn ute(v: &Varld) -> bool { !matches!(v.plats, Plats::Typ(t) if crate::plats::PLATSER[t as usize].inne) }
fn platsnamn(v: &Varld) -> &'static str { match v.plats { Plats::Strand => "sjöstrand", Plats::Sjo => "på sjön", Plats::Gerasa => "gravar vid sjön", Plats::Typ(t) => crate::plats::PLATSER[t as usize].namn } }
/// står effekten bara utomhus?
fn bara_ute(e: E) -> bool { matches!(e, E::Regn | E::Hagel | E::Storm | E::Sandstorm | E::Stjarnor | E::Regnbage | E::Molnstod | E::Eldstod | E::Grashoppor | E::Getingar | E::Faglar | E::Eldregn | E::Berg | E::Bergeld | E::Rokpelare | E::Hav | E::HavGang | E::HavStangs | E::Spricka | E::Klippa) }
/// den effekten gäller: rollen om hen syns, annars mitt bland dem som är i bild
fn var(v: &Varld, namn: &str) -> (V3, Option<usize>) {
    if let Some(i) = v.aktorer.iter().position(|a| !namn.is_empty() && a.synlig && a.namn == namn) { return (v.aktorer[i].pos, Some(i)); }
    let l: Vec<V3> = v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person).map(|a| a.pos).collect(); if l.is_empty() { return (v3(0.0, 0.0, -1.0), None); }
    let x = l.iter().map(|p| p.x).sum::<f32>() / l.len() as f32; (v3(x, 0.0, -1.0), None) }
/// där stoden får stå utan att någon står framför: den största luckan mellan folket (2 Mos 14:20: mellan lägren), annars bredvid dem alla.
/// Stoden står längre bort än folket och hamnar därför närmare bildens mitt: avståndet från mitten räknas upp
fn lucka(v: &Varld, mitt: f32) -> f32 {
    let mut x: Vec<f32> = v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person && (a.pos.x - mitt).abs() < 16.0).map(|a| a.pos.x).collect(); x.sort_by(f32::total_cmp);
    let g = x.windows(2).map(|w| (w[1] - w[0], (w[0] + w[1]) / 2.0)).fold((0.0, mitt), |b, g| if g.0 > b.0 { g } else { b });
    let m = if g.0 > 2.4 { g.1 } else { x.last().copied().unwrap_or(mitt) + 3.0 }; mitt + (m - mitt) * 1.45
}
/// det i en effekt som kameran också ska få med: klippan (2 Mos 17:6), stenaltaret (1 Kung 18:38)
pub fn med_i_bild(v: &Varld) -> Vec<V3> { v.fx.fx.iter().filter(|f| f.mal > 0.0).filter_map(|f| match f.e { E::Klippa => Some(f.p + v3(1.6, 0.0, 0.0)), E::EldNer => Some(f.p), _ => None }).collect() }
/// det stora som händer och som alla ser på (None = inget). Elden över Sodom är inte med: de som flyr ser sig inte om (1 Mos 19:17)
pub fn blickpunkt(v: &Varld) -> Option<V3> { if let Some(d) = v.duk { return Some(d.2 + v3(0.0, 1.6, 0.0)); } v.fx.fx.iter().filter(|f| f.mal > 0.0).find_map(|f| match f.e { E::Eldstod | E::Molnstod => Some(f.p + v3(0.0, 4.0, 0.0)), E::EldNer | E::Buske | E::Klippa | E::StavOrm | E::OrmStav => Some(f.p), E::Spricka => Some(f.p), E::Berg | E::Bergeld | E::Sky => Some(v3(f.p.x, 6.0, -60.0)), E::Regnbage => Some(v3(f.p.x, 9.0, -60.0)), E::Hav => Some(v3(f.p.x, 3.0, -30.0)), _ => None }) }
/// effekten är själva elden: då ligger ingen vanlig eld på marken bredvid (2 Mos 3:2: förut brann det två gånger)
pub fn egen_eld(v: &Varld) -> bool { v.fx.fx.iter().any(|f| matches!(f.e, E::Buske | E::Eldstod | E::Berg | E::Bergeld | E::Hagel | E::Eldregn | E::EldNer)) }
/// ett steg: vilka effekter versen har, och det som rör sig av sig självt
pub fn steg(v: &mut Varld, bok: &str, kap: u32, vers: u32, dt: f32) {
    if !crate::bild::gl_lage_pa() { return; }
    let mut m = std::mem::take(&mut v.fx); let t = v.tid;
    if m.vers != (kap, vers) { let ny = m.vers == (0, 0); m.vers = (kap, vers); let nu = (kap, vers); let ut = ute(v);
        let vill: Vec<_> = tabell::RADER.iter().filter(|r| r.0 == bok && r.1 <= nu && nu <= r.2 && (ut || !bara_ute(r.3))).collect();
        for f in &mut m.fx { if !vill.iter().any(|r| r.3 == f.e) { f.mal = 0.0; } }
        for r in vill { if let Some(f) = m.fx.iter_mut().find(|f| f.e == r.3) { f.mal = 1.0; f.namn = r.4; continue; } let (p, pa) = var(v, r.4); let p = if matches!(r.3, E::Molnstod | E::Eldstod) { v3(lucka(v, p.x), 0.0, -13.0) /* bakom folket, i luckan mellan grupperna, inte bland dem (2026-12-22) */ } else if r.3 == E::Eldregn && platsnamn(v) == "slätten" { v3(6.0, 0.0, -50.0) } else if matches!(r.3, E::EldNer) { let a = v.textsaker.iter().rposition(|t| t.0 == "altare" && r.4 == "altare"); if let Some(a) = a { let t = v.textsaker.remove(a); v3(t.1, 0.0, t.2) } else { v3(p.x + 3.6, 0.0, 0.7) } } else if r.3 == E::Buske { v3(p.x + 3.2, 0.0, -2.4) } else if r.3 == E::Klippa { v3(p.x + 2.6, 0.0, 1.5) } else if matches!(r.3, E::StavOrm | E::OrmStav) { v3(p.x + 1.3, 0.0, p.z + 0.5) } else { p };
            m.fx.push(Fx { e: r.3, t: if r.4 == "öppet" || ny && r.1 < nu && !(r.3 == E::Eldregn && platsnamn(v) == "stad") { t - 30.0 } else { t }, st: 0.0, mal: 1.0, p, pa, namn: r.4, fran_borjan: ny }); } }
    for f in &mut m.fx { let tau = if matches!(f.e, E::Hav | E::HavGang | E::HavStangs) { 0.25 } else { 1.2 }; let d = f.mal - f.st; f.st += d.signum() * (dt / tau).min(d.abs()); if f.pa.is_none() && !f.namn.is_empty() { f.pa = var(v, f.namn).1; } if let Some(a) = f.pa.and_then(|i| v.aktorer.get(i)) { if matches!(f.e, E::Ljus | E::Helande | E::Uppstandelse) { f.p = a.pos; } } }
    // regin har redan tänt ett ljus från himlen (scener lästa för hand): inte två
    if v.himmel.is_some() { m.fx.retain(|f| f.e != E::Ljus); }
    m.fx.retain(|f| f.st > 0.0 || f.mal > 0.0);
    let hav = m.fx.iter().any(|f| f.e == E::HavGang && f.mal > 0.0); if hav { m.fx.retain(|f| f.e != E::Hav); } if m.fx.iter().any(|f| f.e == E::HavStangs) { m.fx.retain(|f| !matches!(f.e, E::Hav | E::HavGang)); }
    // blixten: vid storm på sjön (Varld::blixt), och i scenerna med åska
    let aska = m.fx.iter().any(|f| f.mal > 0.0 && (matches!(f.e, E::Storm | E::Blixt | E::Berg) || f.e == E::Hagel)); m.nasta -= dt;
    if v.blixt >= 0.99 && t - m.slag > 1.5 || aska && m.nasta < 0.0 { m.slag = t; m.nasta = m.m(3.0, 6.5); let berg = m.fx.iter().any(|f| f.e == E::Berg); m.blixt.clear(); let x = if berg { m.m(610.0, 670.0) } else { m.m(150.0, 1130.0) }; let x0 = x + m.m(-190.0, 190.0); let y1 = if berg { 175.0 } else { 312.0 }; grena(&mut m, (x0, -12.0), (x, y1), 6.5, 0); }
    // fotspår och damm där någon går i sand
    let sand = ute(v) && !matches!(platsnamn(v), "äng" | "örtagård" | "flod" | "på sjön" | "havet" | "syn i himlen" | "rymd" | "templet" | "palats"); m.steg.resize(v.aktorer.len(), 0.0);
    if sand { for i in 0..v.aktorer.len() { let a = &v.aktorer[i]; let f = a.vel.plan().len(); if !a.synlig || a.ombord.is_some() || a.svavar || f < 0.5 || a.pos.y > 0.15 || crate::varld::i_vatten(v.plats, a.pos.x, a.pos.z) || !(v.syns_x.0..=v.syns_x.1).contains(&a.pos.x) && v.syns_x.1 > v.syns_x.0 { continue; }
            m.steg[i] += f * dt; let lang = if f > 3.0 { 1.15 } else { 0.68 }; if m.steg[i] < lang { continue; } m.steg[i] = 0.0; m.fro += 1; let sida = if m.fro % 2 == 0 { 0.07 } else { -0.07 }; let (p, vel) = (a.pos + v3(0.0, 0.0, sida), a.vel); m.spar.push(Spar { p, t, v: vel.x.signum(), k: f }); if m.spar.len() > 70 { m.spar.remove(0); }
            let n = if f > 3.0 { 3 } else { 1 }; for _ in 0..n { let d = Damm { p: p + v3(-vel.x.signum() * 0.12, 0.05, 0.05), vel: v3(-vel.x * m.m(0.05, 0.22), m.m(0.12, 0.42) * (f / 3.0).clamp(0.4, 1.3), m.m(-0.1, 0.1)), t: 0.0, l: m.m(0.5, 0.95), r: m.m(0.05, 0.1) * (0.7 + f * 0.14) }; m.damm.push(d); } } }
    m.spar.retain(|s| t - s.t < 3.6);
    if m.fx.iter().any(|f| f.e == E::Skalv && f.mal > 0.0) || v.skalv > 0.0 { if m.r() < dt * 16.0 { let (p, _) = var(v, ""); let d = Damm { p: v3(p.x + m.m(-7.0, 7.0), 0.05, m.m(-5.0, 1.0)), vel: v3(m.m(-0.5, 0.5), m.m(0.4, 1.1), 0.0), t: 0.0, l: m.m(0.8, 1.6), r: m.m(0.15, 0.32) }; m.damm.push(d); } }
    for d in &mut m.damm { d.t += dt; let b = 1.0 - (2.6 * dt).min(0.9); d.vel = v3(d.vel.x * b, d.vel.y * b, d.vel.z * b); d.p = d.p + d.vel * dt; } m.damm.retain(|d| d.t < d.l); if m.damm.len() > 90 { let n = m.damm.len() - 90; m.damm.drain(0..n); }
    for f in m.fx.iter() { if f.mal > 0.0 && t - f.t < dt * 1.5 && matches!(f.e, E::Skalv | E::Spricka) { v.skalv = v.skalv.max(if f.e == E::Spricka { 6.0 } else { 3.5 }); } }
    m.natt = m.natt + (((v.kvall - 0.75) / 0.25).clamp(0.0, 1.0) - m.natt) * (dt * 1.5).min(1.0); v.fx = m;
}
/// blixtens väg: linjen delas på mitten sex gånger och flyttas i sidled; grenar slår ut
fn grena(m: &mut Minne, a: (f32, f32), b: (f32, f32), br: f32, djup: u32) {
    let mut p = vec![a, b]; let lang = (b.0 - a.0).hypot(b.1 - a.1); let mut amp = lang * 0.17; let varv = if djup == 0 { 6 } else { 4 };
    for _ in 0..varv { let mut u = vec![p[0]]; for i in 1..p.len() { let (c, e) = (p[i - 1], p[i]); let (dx, dy) = (e.0 - c.0, e.1 - c.1); let l = dx.hypot(dy).max(1e-3); let f = m.m(-1.0, 1.0) * amp; u.push(((c.0 + e.0) / 2.0 - dy / l * f, (c.1 + e.1) / 2.0 + dx / l * f)); u.push(e); } p = u; amp *= 0.52; }
    let n = p.len(); for i in 1..n { let q = i as f32 / n as f32; m.blixt.push((p[i - 1].0, p[i - 1].1, p[i].0, p[i].1, br * (1.0 - q * if djup == 0 { 0.35 } else { 0.85 }))); if djup < 2 && i > 4 && i + 6 < n && m.r() < 0.07 { let l = lang * m.m(0.14, 0.34); let v = (b.1 - a.1).atan2(b.0 - a.0) + m.m(0.35, 0.85) * if m.r() < 0.5 { -1.0 } else { 1.0 }; grena(m, p[i], (p[i].0 + v.cos() * l, p[i].1 + v.sin() * l), br * 0.5, djup + 1); } } }
/// blixtens ljus: två slag, aldrig fler
fn slag(v: &Varld) -> f32 { let s = v.tid - v.fx.slag; if v.fx.blixt.is_empty() || !(0.0..1.3).contains(&s) { 0.0 } else { (-s * 11.0).exp() + if s > 0.17 { 0.75 * (-(s - 0.17) * 6.0).exp() } else { 0.0 } } }
/// hur mulet texten gör det (0–1, i steg så att färgerna inte räknas om i varje bild)
pub fn mulet(v: &Varld) -> f32 { if !crate::bild::gl_lage_pa() { return 0.0; } let m = v.fx.fx.iter().map(|f| f.st * match f.e { E::Hagel | E::Storm | E::Berg => 0.75, E::Regn | E::Eldregn => 0.6, E::Skalv | E::Spricka => 0.4, E::Regnbage => 0.25, _ => 0.0 }).fold(0.0, f32::max); (m * 12.0).round() / 12.0 }
/// hur mycket natt med stjärnor det är
pub fn natt(v: &Varld) -> f32 { if platsnamn(v) == "golgata" { return 0.0; } // mörkret vid korset är ingen stjärnnatt
    v.fx.natt.max(styrka(v, E::Stjarnor)).max(styrka(v, E::Eldstod)) * (1.0 - v.storm).max(0.0) }
/// delas havet just nu? (då ritas varken båtarna eller sakerna i vattnet)
pub fn hav(v: &Varld) -> bool { v.fx.fx.iter().any(|f| matches!(f.e, E::Hav | E::HavGang | E::HavStangs)) }
/// saken effekten hör ihop med: altaret under elden från himlen, klippan som vattnet kommer ur
pub fn sak(v: &Varld, i: usize) -> Option<(&'static str, f32, f32, f32)> { let f = v.fx.fx.get(i)?; match f.e { E::EldNer if f.namn == "altare" => Some(("altare", f.p.x, f.p.z, 0.95)), E::Klippa => Some(("klippa", f.p.x + 0.5, f.p.z, 0.85)), _ => None } }
fn styrka(v: &Varld, e: E) -> f32 { v.fx.fx.iter().filter(|f| f.e == e).map(|f| f.st).fold(0.0, f32::max) }

/// bakom allt: himlens effekter (efter bergen, före marken)
pub fn himmel(s: &mut String, v: &Varld, k: &Kamera) {
    if !crate::bild::gl_lage_pa() || !ute(v) { return; } let t = v.tid;
    let st = natt(v); let hor = mark(k)[0];
    if st > 0.02 { anrop(s, YTA, y::VINTERGATA, 1, &hel(k, t, &[st, hor])); anrop(s, KORN, k::STJARNOR, antal::STJARNOR, &hel(k, t, &[st, hor])); }
    let b = styrka(v, E::Regnbage); if b > 0.0 { anrop(s, YTA, y::BAGE, 1, &hel(k, t, &[b, hor])); }
    // stormens moln: mörka puffar som driver, lysta underifrån av blixten
    let ov = v.storm.max(styrka(v, E::Hagel)).max(styrka(v, E::Storm)).max(styrka(v, E::Berg)).max(0.7 * styrka(v, E::Regn)); if ov > 0.05 { let l = slag(v).min(1.0) * 0.5; let f0 = forsta(); let (c0, c1) = (bl(hex(0x232a36), hex(0xa8b8dc), l), bl(hex(0x5a6573), hex(0xa8b8dc), l)); for m in 0..34u32 { let x = (h(m, 1) * 1840.0 + t * 26.0).rem_euclid(1840.0) - 280.0; ruta(x, 20.0 + h(m, 2) * 105.0, 310.0, 150.0, 0.0, bl(c0, c1, h(m, 3)), 0.85 * ov.min(1.0), false, PUFF); } rutor(s, f0); }
    if slag(v) > 0.01 { rita_blixt(s, v); }
    for f in v.fx.fx.iter() { match f.e {
        E::Berg => { let f0 = forsta(); let (q, x) = fjarran(k, f.p.x); let y0 = k.hor + 8.0; let eld = styrka(v, E::Bergeld); ruta(x, y0 - 88.0 * q, 760.0 * q, 190.0 * q, 0.0, hex(0x4e4852), f.st, false, 10.0); if eld > 0.0 { ruta(x, y0 - 160.0 * q, 330.0 * q, 200.0 * q, 0.0, hex(0xe0641c), 0.6 * eld, true, GLOD); } rutor(s, f0);
            if eld > 0.0 { anrop(s, KORN, k::ELD, 140, &[34.0 * q, x, y0 - 142.0 * q, t, 1.0, 0.0, eld]); } anrop(s, KORN, k::ROK, 110, &[40.0 * q, x, y0 - 170.0 * q, t, 1.7, 0.29, 0.27, 0.31, 0.5, f.st]); }
        // dagen efter (1 Mos 19:28): elden har slutat falla, röken står över slätten
        E::Rokpelare => { let (q, x) = fjarran(k, f.p.x); for i in 0..6 { let xx = x + (i as f32 - 2.5) * 210.0 * q; anrop(s, KORN, k::ROK, 60, &[62.0 * q, xx, k.hor + 4.0, t * 0.6, 1.5, 0.3, 0.28, 0.28, 0.35, 0.95 * f.st]); } }
        E::Eldregn => { let f0 = forsta(); let (q, x) = fjarran(k, f.p.x); let e = k.w / 16.0 * q; ruta(k.w / 2.0, k.hor, 1900.0, 520.0, 0.0, hex(0xff6a20), 0.42 * f.st, true, GLOD); rutor(s, f0); anrop(s, KORN, k::ELDREGN, antal::ELDREGN, &[e, x - 8.0 * e, k.hor + hor * e, t, f.st, hor]); for i in 0..5 { let xx = x + (i as f32 - 2.0) * 270.0 * q; anrop(s, KORN, k::ELD, 60, &[(24.0 + 10.0 * h(i, 7)) * q, xx, k.hor + 4.0, t, 1.0, 0.0, f.st]); anrop(s, KORN, k::ROK, 34, &[46.0 * q, xx, k.hor - 40.0 * q, t, 1.2, 0.22, 0.17, 0.17, 0.4, f.st]); } }
        _ => {} } }
}
fn rita_blixt(s: &mut String, v: &Varld) { let l = slag(v); let f0 = forsta(); let sken = hex(0xbcd0ff); ruta(640.0, 40.0, 2100.0, 620.0, 0.0, sken, 0.42 * l.min(1.0), true, GLOD);
    let bl_ = &v.fx.blixt; for (i, b) in bl_.iter().enumerate() { if i % 3 == 0 { ruta(b.0, b.1, b.4 * 15.0, b.4 * 15.0, 0.0, hex(0x7f9cff), 0.16 * l.min(1.0), true, GLOD); } }
    for (br, c, a) in [(2.6f32, hex(0x8fa8ff), 0.8f32), (1.25, hex(0xffffff), 1.0)] { for b in bl_ { let (dx, dy) = (b.2 - b.0, b.3 - b.1); let lang = dx.hypot(dy); ruta((b.0 + b.2) / 2.0, (b.1 + b.3) / 2.0, b.4 * br * (0.4 + 0.6 * l.min(1.0)), lang * 1.35 + b.4, dx.atan2(-dy), c, a * (l * 2.0).min(1.0), false, 2.7); } } rutor(s, f0); }
/// på marken, före figurerna: havet, molnens ljus på marken, spåren, sprickan, det svarta märket under eldstoden
pub fn pa_marken(s: &mut String, v: &Varld, k: &Kamera) {
    if !crate::bild::gl_lage_pa() { return; } let t = v.tid;
    for f in v.fx.fx.iter() { let sd = t - f.t; let (w, hj, z0) = match f.e { E::Hav => (5.6 * mj(0.8, 5.5, sd), 0.25 + 9.0 * mj(0.6, 5.0, sd), -2.6), E::HavGang => (5.6, 9.25, -2.6 + (k.pos.z + 1.6).max(9.0) * mj(0.0, 4.0, sd)), E::HavStangs => (5.6 * (1.0 - mj(2.0, 5.0, sd)), 9.25 - 9.0 * mj(2.6, 6.5, sd), -2.6), _ => continue };
        anrop(s, YTA, y::HAV, 1, &hel(k, t, &[w, hj, z0, f.p.x, k.pos.x, k.pos.y, k.pos.z, k.f / (k.w / 16.0), (k.h - k.hor) / (k.w / 16.0), if f.e == E::HavStangs { mj(1.6, 3.0, sd) } else { 0.0 }, f.st])); }
    for f in v.fx.fx.iter() { if f.e == E::Faglar { anrop(s, KORN, k::SVARM, antal::FAGLAR, &varlden(k, t, &[1.0, f.st, f.p.x])); anrop(s, KORN, k::SVARM, 64, &varlden(k, t, &[5.0, f.st, f.p.x, -15.0, -4.6])); } }
    let f0 = forsta();
    for f in v.fx.fx.iter() { let sd = t - f.t; match f.e {
        E::Eldstod => if let Some((x, y, sc)) = k.proj(f.p) { let q = f.st * mj(0.0, 2.5, sd); ruta(x, y, 15.0 * sc, 4.4 * sc, 0.0, hex(0xff8a2c), 0.5 * f.st, true, GLOD); ruta(x, y, 3.2 * sc * q, 0.7 * sc * q, 0.0, hex(0x2a160c), 0.75, false, GLOD); ruta(x, y, 2.6 * sc * q, 0.5 * sc * q, 0.0, hex(0xffb050), 0.8, true, GLOD); },
        E::Spricka => { let g = mj(0.6, 3.0, sd) * f.st; if let Some((x, y, sc)) = k.proj(v3(f.p.x + 0.2, 0.0, if f.pa.is_some() { f.p.z + 0.25 } else { 2.1 })) { for lager in 0..2 { for i in 0..90u32 { let q = i as f32 / 89.0 * 2.0 - 1.0; let b = (1.0 - q * q).max(0.0); let hack = |j: u32| { let u = i as f32 / 6.0; let a = u.floor(); lerp(h(a as u32, j), h(a as u32 + 1, j), u - a) }; let hj = (0.62 * b + 0.3 * hack(5) * b.sqrt() + 0.03) * g; let (xx, yy) = (x + q * 4.4 * sc, y + (hack(6) - 0.5) * 0.3 * sc * g); let (d, c) = if lager == 0 { (0.09, hex(0x5a3a26)) } else { (0.0, hex(0x0c0606)) }; ruta(xx, yy + if lager == 0 { 0.0 } else { 0.05 * sc }, 0.2 * sc, (hj * if lager == 0 { 1.0 } else { 0.86 } + d) * sc, 0.0, c, 1.0, false, 8.0); } } ruta(x, y + 0.1 * sc, 5.5 * sc, 0.7 * sc * g, 0.0, hex(0xc04a1a), 0.4 * g, true, GLOD); } }
        E::Klippa => if let Some((x, y, sc)) = k.proj(f.p + v3(-1.5, 0.0, 0.25)) { let q = mj(1.6, 9.0, sd) * f.st; ruta(x, y, 4.6 * sc * q, 0.95 * sc * q, 0.0, hex(0x7fb0ba), 0.62, false, 8.0); ruta(x, y, 3.6 * sc * q, 0.62 * sc * q, 0.0, hex(0xd8eef2), 0.45, false, GLOD); for i in 0..3 { let g = (t * 0.6 + i as f32 / 3.0).fract(); ruta(x, y, (0.4 + g * 3.2) * sc * q, (0.08 + g * 0.6) * sc * q, 0.0, hex(0xf6fcfd), 0.45 * (1.0 - g) * q, false, RING); } },
        E::Ljus | E::Uppstandelse => if let Some((x, y, sc)) = k.proj(v3(f.p.x, 0.0, f.p.z)) { ruta(x, y, 5.0 * sc, 1.3 * sc, 0.0, hex(0xfff0b8), 0.75 * f.st, false, GLOD); },
        _ => {} } }
    if let Some((i, st, _)) = v.himmel { if let Some((x, y, sc)) = k.proj(v.aktorer[i].pos) { ruta(x, y, 5.0 * sc, 1.3 * sc, 0.0, hex(0xfff0b8), 0.75 * st, false, GLOD); } }
    // spåren: bleknar på några sekunder
    for q in &v.fx.spar { if let Some((x, y, sc)) = k.proj(q.p) { let a = 1.0 - mj(1.4, 3.6, t - q.t); let l = if q.k > 3.0 { 0.3 } else { 0.24 }; ruta(x, y, l * sc, 0.075 * sc, 0.0, hex(0x6e4f2a), 0.5 * a, false, GLOD); ruta(x - q.v * 0.07 * sc, y + 0.018 * sc, 0.13 * sc, 0.028 * sc, 0.0, hex(0xf6dfb0), 0.4 * a, false, GLOD); } }
    rutor(s, f0);
}
/// effekter som står i djupet bland figurerna: (z, nummer) till ritordningen
pub fn i_djup(v: &Varld, k: &Kamera) -> Vec<(f32, usize)> { if !crate::bild::gl_lage_pa() { return vec![]; }
    let mut l: Vec<(f32, usize)> = v.fx.fx.iter().enumerate().filter_map(|(i, f)| { let z = match f.e { E::Molnstod | E::Eldstod | E::EldNer | E::Buske => f.p.z, E::Klippa => f.p.z - 0.2, E::Sky => -7.5, E::Ljus | E::Uppstandelse => f.p.z - 0.35, E::StavOrm | E::OrmStav => f.p.z, E::Saltstod => f.pa.and_then(|a| v.aktorer.get(a)).map_or(f.p.z, |a| a.pos.z) + 0.05, _ => return None }; Some((k.djup(v3(0.0, 0.0, z)), i)) }).collect();
    if gras(v) > 0.0 { for (j, b) in GRASBAND.iter().enumerate() { l.push((k.djup(v3(0.0, 0.0, b.0)), 1000 + j)); /* i bandets bortre kant: alla som står i bandet ritas efter gräset (förut låg gräset ovanpå dem) */ } } l }
/// så hög (i meter) att stoden alltid går upp ur bilden, hur kameran än står: den kommer från himlen (2026-12-22)
fn stod_hojd(k: &Kamera, p: V3) -> f32 { k.proj(p).map_or(12.0, |(_, y, sc)| (y / sc + 2.5).clamp(12.0, 90.0)) }
/// gräsets band i djupled (bakre, främre): figurerna går emellan dem
const GRASBAND: [(f32, f32); 5] = [(-13.0, -6.0), (-6.0, -3.0), (-3.0, -1.2), (-1.2, 0.6), (0.6, 3.4)];
/// hur tätt gräset är på platsen (0 = inget); mindre när scenen har tunga effekter
fn gras(v: &Varld) -> f32 { let g = match platsnamn(v) { "äng" => 1.0, "åker" => 0.85, "örtagård" => 0.5, "dal" => 0.4, "flod" => 0.3, _ => 0.0 }; if v.fx.fx.iter().any(|f| matches!(f.e, E::Hav | E::HavGang | E::HavStangs)) { 0.0 } else { g * (1.0 - styrka(v, E::Spricka)) } }
pub fn rita_i_djup(s: &mut String, v: &Varld, k: &Kamera, i: usize) {
    let t = v.tid;
    if i >= 1000 { let j = i - 1000; let (z0, z1) = GRASBAND[j]; let sad = platsnamn(v) == "åker"; let e = k.w / 16.0; let andel = [0.3, 0.22, 0.18, 0.16, 0.14][j]; let mut p = hel(k, t, &[]); let m = mark(k); p.extend_from_slice(&[m[0], m[1], m[2], m[3], k.pos.z - z0, k.pos.z - z1, if sad { 1.0 } else { 0.0 }, v.storm.max(mulet(v)), v.kvall, j as f32, k.skak.0 / e, k.skak.1 / e]);
        let mut n = 0; for a in v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person && a.pos.z > z0 - 1.6 && a.pos.z < z1 + 0.4 && (a.pos.x - k.pos.x).abs() < 12.0).take(7) { p.extend_from_slice(&[a.pos.x, k.pos.z - a.pos.z]); n += 1; } while n < 8 { p.extend_from_slice(&[-9999.0, 0.0]); n += 1; }
        anrop(s, GRAS, 0, (antal::GRAS * gras(v) * andel) as u32, &p); return; }
    let Some(f) = v.fx.fx.get(i).cloned() else { return }; let sd = t - f.t;
    match f.e {
        E::Molnstod => korn_vid(s, k, f.p, t, k::STOD, antal::MOLNSTOD, &[0.0, f.st, stod_hojd(k, f.p)]),
        E::Eldstod => { let f0 = forsta(); if let Some((x, y, sc)) = k.proj(f.p) { let h = stod_hojd(k, f.p); ruta(x, y - h * 0.4 * sc, 8.0 * sc, h * 1.15 * sc, 0.0, hex(0xff9a3c), 0.32 * f.st, true, GLOD); } rutor(s, f0); korn_vid(s, k, f.p, t, k::STOD, antal::ELDSTOD, &[1.0, f.st, stod_hojd(k, f.p)]) }
        E::Sky => { korn_vid(s, k, v3(f.p.x, 4.6, -7.5), t, k::SKY, antal::SKY, &[f.st]); if let Some((x, yy, sc)) = k.proj(v3(f.p.x, 4.8, -7.5)) { let e = k.w / 16.0; anrop(s, YTA, y::STRALAR, 1, &hel(k, t, &[x / e, (k.h - yy) / e, 0.4 * f.st, 5.5 * sc / e])); } }
        E::EldNer => { let ner = mj(0.1, 0.6, sd); let las = mj(2.2, 4.6, sd); let br = mj(0.5, 1.4, sd) * f.st; let f = Fx { p: f.p + v3(0.0, if f.namn == "altare" { 0.92 } else { 0.0 }, 0.02), ..f }; let Some((x, y, sc)) = k.proj(f.p) else { return }; let e = k.w / 16.0; let f0 = forsta(); ruta(x, y, 7.0 * sc, 2.2 * sc, 0.0, hex(0xffa040), 0.55 * br, true, GLOD); rutor(s, f0);
            korn_vid(s, k, f.p + v3(0.0, 1.5, 0.0), t, k::ROK, (70.0 * br) as u32, &[1.0, 0.62, 0.6, 0.58, 0.5, f.st]); korn_vid(s, k, f.p + v3(0.0, 0.1, 0.0), t, k::ELD, (antal::ELD as f32 * br) as u32, &[if f.namn == "altare" { 0.55 } else { 0.72 }, 0.0, f.st]); if las < 1.0 { let topp = (k.h) / e; let mal = (k.h - y) / e; anrop(s, YTA, y::PELARE, 1, &hel(k, t, &[x / e, topp + (mal - topp) * ner, f.st, las, sc / e])); } }
        E::Buske => { let f0 = forsta(); if let Some((x, y, sc)) = k.proj(f.p) { ruta(x, y - 0.6 * sc, 5.0 * sc, 3.6 * sc, 0.0, hex(0xffa040), 0.45 * f.st, true, GLOD); for i in 0..26u32 { let (a, b) = (h(i, 1) * 2.0 - 1.0, h(i, 2)); ruta(x + a * 0.62 * sc * (1.0 - b * 0.4), y - (0.12 + b * 0.95) * sc, 0.42 * sc, 0.34 * sc, 0.0, bl(hex(0x3f5a2a), hex(0x7c9a48), h(i, 3)), f.st, false, PUFF); } } rutor(s, f0); korn_vid(s, k, f.p + v3(0.0, 0.12, 0.05), t, k::ELD, 150, &[0.5, 0.0, f.st]); }
        E::Klippa => { let f0 = forsta(); if let Some((x, y, sc)) = k.proj(f.p) { ruta(x - 0.62 * sc, y - 1.0 * sc, 0.2 * sc, 0.3 * sc, 0.2, hex(0x2a1c14), f.st, false, PRICK); } rutor(s, f0); let q = mj(0.6, 8.0, sd); let n = antal::VATTEN.0 * (antal::VATTEN.1 / antal::VATTEN.0).powf(q); if sd > 0.6 { korn_vid(s, k, f.p + v3(-0.66, 0.0, 0.1), t, k::STRALE, n as u32, &[1.0, 0.25 + 0.75 * q, -0.85, f.st]); } }
        // Petrus och duken (Apg 10:11): det är duken man ska se, inte strålarna
        E::Ljus | E::Uppstandelse => ljus(s, v, k, f.p, f.st * if f.e == E::Uppstandelse { 0.8 } else if v.duk.is_some() { 0.38 } else { 1.0 }),
        E::Saltstod => saltstod(s, k, f.pa.and_then(|a| v.aktorer.get(a)).map_or(f.p, |a| a.pos), sd, f.st),
        E::StavOrm | E::OrmStav => { let m = mj(0.4, 1.8, sd); orm(s, k, f.p, if f.e == E::StavOrm { m } else { 1.0 - m }, t, f.st); }
        _ => {} }
}
// ---- Sodom (1 Mos 19:24–25): de brinnande stenarna slår ner i husen ett efter ett, huset faller ihop i damm, och det brinner i ruinen ----
/// när ett hus träffas, i sekunder efter att elden börjat falla (samma varje gång; None = scenen har ingen eld från himlen)
fn traffas(v: &Varld, sort: &str, x: f32, z: f32) -> Option<(f32, f32)> { if sort != "hus" || platsnamn(v) == "slätten" && z > -30.0 { return None; } /* Soar står kvar */ let f = v.fx.fx.iter().find(|f| f.e == E::Eldregn)?; let n = (x * 8.0) as i32 as u32 ^ ((z * 8.0) as i32 as u32).rotate_left(11); Some((v.tid - f.t, 1.6 + 11.0 * h(n, 3) * (0.35 + 0.65 * ((x - f.p.x).abs() / 40.0).min(1.0)))) }
/// hur mycket huset har fallit ihop (0 = står, 1 = bara ruinen)
pub fn raserat(v: &Varld, sort: &str, x: f32, z: f32) -> f32 { traffas(v, sort, x, z).map_or(0.0, |(sd, tn)| mj(0.05, 1.3, sd - tn)) }
/// en del av bilden trycks ihop mot marken vid `y`: matrisen framför varje del får höjden gånger `hj` och lutar lite
pub fn tryck_ihop(t: &str, x: f32, y: f32, hj: f32, lut: f32) -> String {
    let del = "<!--del-->"; let m = [1.0, 0.0, -lut, hj, lut * y, y - hj * y]; let _ = x;
    t.split(del).map(|d| { let (g, rest) = match d.strip_prefix("<!--t ").or_else(|| d.strip_prefix("<!--m ")).and_then(|r| r.split_once("-->")) { Some((tal, rest)) => { let q: Vec<f32> = tal.split_whitespace().filter_map(|x| x.parse().ok()).collect(); (if q.len() == 6 { [q[0], q[1], q[2], q[3], q[4], q[5]] } else { [1.0, 0.0, 0.0, 1.0, q.first().copied().unwrap_or(0.0), q.get(1).copied().unwrap_or(0.0)] }, rest) } None => ([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], d) };
        if rest.trim().is_empty() || rest.starts_with("<!--") { return d.to_string(); }
        format!("<!--m {} {} {} {} {} {}-->{rest}", m[0] * g[0] + m[2] * g[1], m[1] * g[0] + m[3] * g[1], m[0] * g[2] + m[2] * g[3], m[1] * g[2] + m[3] * g[3], m[0] * g[4] + m[2] * g[5] + m[4], m[1] * g[4] + m[3] * g[5] + m[5]) }).collect::<Vec<_>>().join(del)
}
/// stenen på väg ner, smällen, dammet, ruinen och elden i den; ritas på husets plats i djupet
pub fn nedslag(s: &mut String, v: &Varld, k: &Kamera, sort: &str, x: f32, z: f32, st: f32) {
    let Some((sd, tn)) = traffas(v, sort, x, z) else { return }; let u = sd - tn; if u < -1.3 { return; } let Some((sx, sy, sc)) = k.proj(v3(x, 0.0, z)) else { return }; if sx < -9.0 * sc || sx > k.w + 9.0 * sc { return; }
    let nr = ((x * 8.0) as i32 as u32 ^ (z * 8.0) as i32 as u32) & 0xFF_FFFF; let sida = if h(nr, 1) < 0.5 { -1.0 } else { 1.0 }; let f0 = forsta(); let bl_ = sc * st;
    if u < 0.0 { // på väg ner: en glödande sten med svans
        let q = (u + 1.3) / 1.3; let pt = |q: f32| (sx + sida * (1.0 - q) * 11.0 * sc, sy - (2.4 * st + (1.0 - q) * 17.0) * sc);
        for i in (0..26).rev() { let b = q - i as f32 * 0.017; if b < -0.2 { continue; } let (a, c) = pt(b); let g = i as f32 / 26.0; let w = (1.5 - 0.9 * g) * sc; ruta(a + (h(nr + i, 4) - 0.5) * 0.3 * sc, c, w, w, 0.0, if i < 6 { hex(0xffd070) } else if i < 15 { hex(0xff8a30) } else { hex(0x5a4640) }, (1.0 - g) * 0.7, i < 15, if i < 15 { GLOD } else { PUFF }); }
        let (a, c) = pt(q); ruta(a, c, 3.4 * sc, 3.4 * sc, 0.0, hex(0xff9a3c), 0.6, true, GLOD); ruta(a, c, 0.85 * sc, 0.8 * sc, 0.0, hex(0x3a2018), 1.0, false, PRICK); ruta(a - sida * 0.08 * sc, c + 0.1 * sc, 0.62 * sc, 0.56 * sc, 0.0, hex(0xffc860), 0.95, false, GLOD); rutor(s, f0); return; }
    // ruinen: murstumpar och en hög med block
    let r = mj(0.4, 1.3, u); if r > 0.0 { let vagg = |q: f32| bl(hex(0x8d8068), hex(0xc9b999), q);
        for i in 0..5u32 { let a = (i as f32 - 2.0) * 1.35 + (h(nr + i, 9) - 0.5) * 0.5; let hj = (0.5 + 1.1 * h(nr + i, 10) * if i == 0 || i == 4 { 1.0 } else { 0.35 }) * r; ruta(sx + a * bl_, sy - (hj * 0.5 + 0.1) * bl_, 0.62 * bl_, hj * bl_, (h(nr + i, 11) - 0.5) * 0.16, vagg(0.35 + 0.5 * h(nr + i, 12)), 1.0, false, 2.5); }
        for i in 0..26u32 { let a = h(nr + i, 13) * 2.0 - 1.0; let topp = (1.0 - a * a) * 0.95; let b = h(nr + i, 14) * topp; let w = 0.3 + 0.42 * h(nr + i, 15); ruta(sx + a * 3.1 * bl_, sy - (0.08 + b * r) * bl_, w * bl_, w * 0.62 * bl_, (h(nr + i, 16) - 0.5) * 1.3, vagg(h(nr + i, 17)), 1.0, false, 2.5); } }
    if u < 0.35 { ruta(sx, sy - 2.2 * bl_, 11.0 * bl_, 8.0 * bl_, 0.0, hex(0xffe0a0), 0.9 * (1.0 - u / 0.35), true, GLOD); }
    // bitarna som flyger, dammet som väller ut
    if u < 1.6 { for i in 0..18u32 { let (a, b) = ((h(nr + i, 20) - 0.5) * 9.0, 3.0 + 5.0 * h(nr + i, 21)); let y = 2.0 * st + b * u - 5.5 * u * u; if y > 0.0 { let w = (0.14 + 0.24 * h(nr + i, 22)) * sc; ruta(sx + a * u * sc, sy - y * sc, w, w * 0.8, u * 6.0 * (h(nr + i, 23) - 0.5), bl(hex(0x7a6c58), hex(0xb8a888), h(nr + i, 24)), 1.0, false, 2.5); } } }
    if u < 5.0 { let q = u / 5.0; for i in 0..22u32 { let a = h(nr + i, 25) * 2.0 - 1.0; let g = q.sqrt(); let w = (1.2 + 1.5 * h(nr + i, 26)) * (0.5 + 1.2 * g) * bl_; ruta(sx + a * (2.2 + 3.4 * g) * bl_, sy - (0.35 + h(nr + i, 27) * (1.6 + 2.6 * g)) * bl_, w * 1.25, w, 0.0, bl(hex(0x8c7c68), hex(0xcbbda4), h(nr + i, 28)), 0.62 * (1.0 - q) * (u * 7.0).min(1.0), false, PUFF); } }
    let g = mj(0.6, 2.4, u); if g > 0.0 { ruta(sx, sy - 0.9 * bl_, 7.5 * bl_, 4.4 * bl_, 0.0, hex(0xff8a30), 0.42 * g, true, GLOD); } rutor(s, f0);
    if g > 0.0 { for (i, dx) in [-1.5f32, 0.9].into_iter().enumerate() { let p = v3(x + dx * st, 0.35 * st, z + 0.05); korn_vid(s, k, p + v3(0.0, 0.8, 0.0), v.tid + i as f32 * 3.1, k::ROK, 20, &[1.1 * st, 0.24, 0.2, 0.19, 0.4, 0.8 * g]); korn_vid(s, k, p, v.tid + i as f32 * 1.7, k::ELD, 46, &[(0.85 - 0.25 * i as f32) * st * g, 0.0, 1.0]); } }
}
/// Lots hustru (1 Mos 19:26): saltet kryper upp från marken och täcker henne; stoden behåller hennes form
fn saltstod(s: &mut String, k: &Kamera, p: V3, sd: f32, st: f32) { let Some((x, y, sc)) = k.proj(p) else { return }; let q = mj(0.6, 3.4, sd); let f0 = forsta(); let br = |u: f32| if u < 0.62 { 0.30 - 0.14 * mj(0.0, 0.62, u) } else if u < 0.82 { 0.215 } else { 0.19 * (1.0 - ((u - 0.91) / 0.1).powi(2)).max(0.15).sqrt() };
    for lager in 0..2 { for i in 0..64u32 { let u = i as f32 / 63.0; if u > q { break; } let hack = 1.0 + 0.12 * (h(i, 31) - 0.5); let w = br(u) * 2.0 * hack * sc + if lager == 0 { 0.035 * sc } else { 0.0 }; let c = if lager == 0 { hex(0x8d8a84) } else { bl(hex(0xdedad0), hex(0xfbf9f4), h(i, 32)) }; ruta(x + (h(i, 33) - 0.5) * 0.02 * sc, y - (0.03 + u * 1.62) * sc, w, 0.085 * sc, 0.0, c, st, false, PRICK); } }
    for i in 0..34u32 { let u = h(i, 34) * q; ruta(x + (h(i, 35) - 0.35) * br(u) * 1.6 * sc, y - (0.04 + u * 1.6) * sc, 0.05 * sc, 0.07 * sc, 0.3, if h(i, 36) < 0.5 { hex(0xffffff) } else { hex(0xb9b4aa) }, 0.8 * st, false, PRICK); }
    ruta(x, y, 0.9 * sc * q, 0.16 * sc * q, 0.0, hex(0xf4f1ea), 0.9 * st, false, PUFF); rutor(s, f0); }
/// var bakgrunden börjar bli oskarp: djupet strax bakom dem som är med (None = ingen djuposkärpa i den här bilden)
pub fn djupgrans(v: &Varld, k: &Kamera) -> Option<f32> {
    if !crate::bild::gl_lage_pa() || v.kamera.is_some() || !ute(v) || v.malflagga.is_some() || hav(v) { return None; }
    let mut dj: Vec<f32> = v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person && (a.pos.x - k.pos.x).abs() < k.synligt(k.djup(a.pos).max(1.0)) * 0.6).map(|a| k.djup(a.pos)).filter(|d| *d > 0.5).collect(); if dj.is_empty() { return None; } dj.sort_by(f32::total_cmp);
    let g = dj[(dj.len() - 1) * 9 / 10].min(dj[0] + 9.0) + 2.5;
    // stoden är det man ska se på: bara det bakom den blir oskarpt
    let stod = v.fx.fx.iter().filter(|f| matches!(f.e, E::Molnstod | E::Eldstod)).map(|f| k.djup(f.p) + 0.5).fold(0.0, f32::max); let g = g.max(stod); if g > 34.0 + stod * 0.4 { None } else { Some(g) } }
/// gränsen i ritlistan: allt före den är bakgrund. Närbild = mer oskärpa, vidbild = nästan ingen
pub fn djup_har(s: &mut String, v: &Varld, k: &Kamera, g: f32) { let y = |d: f32| (k.hor + k.pos.y * k.f / d) / k.h; let r = 0.0021 * (12.0 / g).clamp(0.3, 1.2) * (1.0 - 0.45 * styrka(v, E::Eldregn)); if r < 0.0007 { return; } anrop(s, 4, 0, 1, &[y(g), y(g + 9.0).min(y(g) - 0.012), r]); }
/// ljuset från himlen: strålar som skiftar och glimtar som stiger; bakom den det lyser på
pub fn ljus(s: &mut String, v: &Varld, k: &Kamera, p: V3, st: f32) { let Some((x, y, sc)) = k.proj(p) else { return }; let e = k.w / 16.0; let topp = if ute(v) { 9.6 } else { ((k.h - y) / e + 4.4 * sc / e).max(8.2) };
    anrop(s, YTA, y::STRALAR, 1, &hel(k, v.tid, &[(x + 0.4 * sc) / e, topp, 0.6 * st, (topp - (k.h - y) / e) * 1.05])); let f0 = forsta(); ruta(x, y - 1.0 * sc, 3.0 * sc, 4.0 * sc, 0.0, hex(0xffe9ac), 0.2 * st, true, GLOD); rutor(s, f0); korn_vid(s, k, p, v.tid, k::GLIMT, antal::GLIMT, &[1.3, 6.0, st]); }
/// staven som blir en orm: samma linje, rak och brun eller slingrande och grön
fn orm(s: &mut String, k: &Kamera, p: V3, m: f32, t: f32, st: f32) { let Some((x, y, sc)) = k.proj(p) else { return }; let f0 = forsta(); let n = 44;
    let pt = |q: f32| (x + (q - 0.5) * (1.5 - 0.35 * m) * sc + m * (t * 0.9).sin() * 0.05 * sc, y - (0.05 + 0.16 * m * (q * 9.0 + t * 3.2).sin().abs() * (1.0 - q * 0.6) + 0.22 * m * mj(0.82, 1.0, q)) * sc); let br = |q: f32| (0.045 + m * 0.035 * (1.0 - (q * 2.0 - 1.1).abs().min(1.0)) + m * 0.028 * mj(0.9, 0.97, q)) * sc * 2.0 * if q < 0.25 { lerp(1.0, 0.35 + q * 2.6, m) } else { 1.0 };
    for lager in 0..2 { for i in 0..=n { let q = i as f32 / n as f32; let (a, b) = pt(q); let r = br(q); let c = if lager == 0 { hex(0x2a2018) } else { bl(hex(0x7a5230), if (i / 3) % 2 == 0 { hex(0x7d8a3a) } else { hex(0x5a6a2a) }, m) }; let r = if lager == 0 { r + 0.03 * sc } else { r }; ruta(a, b, r, r, 0.0, c, st, false, PRICK); } }
    if m > 0.6 { let (a, b) = pt(1.0); ruta(a + 0.02 * sc, b - 0.03 * sc, 0.025 * sc, 0.025 * sc, 0.0, hex(0x1a120c), st, false, PRICK); if (t * 1.7).sin() > 0.4 { ruta(a + 0.11 * sc, b, 0.02 * sc, 0.14 * sc, 1.57, hex(0xc03a2a), st, false, STRECK); } } rutor(s, f0); }
/// en sak som brinner (rita_sak har ritat veden, lampan, facklan): lågan, skenet och lite rök
pub fn brinner(s: &mut String, v: &Varld, k: &Kamera, sort: &str, x: f32, z: f32, st: f32) {
    if !crate::bild::gl_lage_pa() { return; } let (dx, y0, kr, n, sken) = match sort { "eld" => (0.0, 0.06, 0.36, 90, 4.2), "lampa" => (0.1, 1.33, 0.085, 16, 1.5), "fackla" => (0.0, 1.74, 0.16, 26, 2.2), "altare" if v.fx.offer => (0.0, 1.0, 0.42, 110, 4.0), "ugn" => return, _ => return };
    let p = v3(x + dx * st, y0 * st, z); let Some((sx, sy, sc)) = k.proj(p) else { return }; if sc * kr < 2.2 || sx < -80.0 || sx > k.w + 80.0 { return; }
    let g = 0.85 + 0.15 * (v.tid * 7.0 + x * 9.0).sin() * (v.tid * 4.3 + x).sin(); let f0 = forsta(); ruta(sx, sy - kr * sc, sken * sc * st * g, sken * 0.8 * sc * st * g, 0.0, hex(0xffa040), 0.22 + 0.2 * v.kvall, true, GLOD); rutor(s, f0);
    if sort == "altare" { korn_vid(s, k, p + v3(0.0, 0.6, 0.0), v.tid, k::ROK, 40, &[0.7, 0.72, 0.7, 0.68, 0.5, 1.0]); } else if sort == "eld" { korn_vid(s, k, p + v3(0.0, 0.6, 0.0), v.tid, k::ROK, 18, &[0.55, 0.5, 0.48, 0.47, 0.5, 0.8]); } korn_vid(s, k, p, v.tid, k::ELD, n, &[kr * st, 0.0, 1.0]);
}
/// en tunga av eld över huvudet (Apg 2:3)
pub fn tunga(s: &mut String, v: &Varld, k: &Kamera, x: f32, y: f32, sc: f32, i: usize) { let _ = k; anrop(s, KORN, k::ELD, 12, &[sc, x, y, v.tid + i as f32 * 1.7, 0.11, 0.0, 1.0]); }
/// skenet från Moses ansikte (2 Mos 34:29–35): mjukt, ett stort och ett litet
pub fn ansiktssken(s: &mut String, x: f32, y: f32, sc: f32, st: f32) { let f0 = forsta(); ruta(x, y, 2.6 * sc, 2.6 * sc, 0.0, hex(0xffe9a0), 0.55 * st, true, GLOD); ruta(x, y, 1.1 * sc, 1.1 * sc, 0.0, hex(0xfff8dc), 0.42 * st, true, GLOD); rutor(s, f0); }
/// molnet som tar honom ur deras åsyn (Apg 1:9): puffar runt om, och framför när det täcker
pub fn upptas_moln(s: &mut String, x: f32, y: f32, sc: f32, t: f32, stiger: f32) { let tack = ((stiger - 1.2) / 2.5).clamp(0.0, 1.0); let f0 = forsta(); for i in 0..30u32 { let a = h(i, 5) * 2.0 - 1.0; let b = h(i, 6) * 1.7 - 0.7; let r = (0.9 + 0.8 * h(i, 7)) * (0.55 + 0.45 * tack) * (1.0 + 0.05 * (t * 0.8 + h(i, 8) * 6.0).sin()); ruta(x + a * 1.7 * sc * (0.5 + 0.5 * tack) * (1.0 - b.abs() * 0.25), y - (0.9 + b * 0.95) * sc, r * 1.5 * sc, r * 1.15 * sc, 0.0, bl(hex(0xd8e0ea), hex(0xffffff), (0.45 + b * 0.6).clamp(0.0, 1.0)), 0.97 * mj(0.0, 1.0, tack * 1.6 - h(i, 9) * 0.6), false, PUFF); } rutor(s, f0); }
/// den som far upp till himlen utan moln: ett varmt sken som växer, och en svans av gnistor under
pub fn far_upp(s: &mut String, x: f32, y: f32, sc: f32, t: f32, stiger: f32) { let q = mj(0.8, 3.2, stiger); let f0 = forsta(); ruta(x, y - 0.95 * sc, (1.7 + 1.0 * q) * sc, (2.5 + 1.4 * q) * sc, 0.0, hex(0xfff0c0), 0.16 + 0.34 * q, true, GLOD);
    for i in 0..12u32 { let u = (t * (0.5 + 0.4 * h(i, 41)) + h(i, 42)).fract(); let w = (0.1 + 0.09 * h(i, 43)) * (1.0 - u) * sc; ruta(x + (h(i, 44) - 0.5) * 0.9 * sc, y + u * (0.8 + 1.8 * q) * sc, w, w, 0.0, hex(0xfff3c8), q * (1.0 - u), true, GLOD); } rutor(s, f0); }
/// framför figurerna: dammet, regnet, haglet, svärmarna, mörkret
pub fn framfor(s: &mut String, v: &Varld, k: &Kamera, lampor: &[(f32, f32, f32)]) {
    if !crate::bild::gl_lage_pa() { return; } let t = v.tid; let ut = ute(v); let tat = (k.pos.z / 13.0).clamp(1.0, 2.0); /* vidbilden ser fler av lådorna: fler droppar */
    let f0 = forsta(); for d in &v.fx.damm { if let Some((x, y, sc)) = k.proj(d.p) { let q = d.t / d.l; let r = d.r * (1.0 + 3.2 * q.sqrt()) * sc; ruta(x, y, r * 2.2, r * 1.5, 0.0, hex(0xf2dfba), 0.3 * (1.0 - q) * (q * 9.0).min(1.0), false, PUFF); } } rutor(s, f0);
    let regn = if ut { v.regn.min(1.5).max(v.storm).max(styrka(v, E::Regn)).max(styrka(v, E::Storm)).max(0.65 * styrka(v, E::Regnbage)) } else { 0.0 };
    if regn > 0.02 { anrop(s, KORN, k::REGN, (antal::REGN * regn * tat.sqrt()) as u32, &varlden(k, t, &[0.16 + v.storm * 0.25, 1.0])); }
    if ut && platsnamn(v) == "öken" && styrka(v, E::Sandstorm) == 0.0 && regn < 0.1 { anrop(s, KORN, k::SAND, 160, &varlden(k, t, &[0.15, 0.6])); }
    let mut mork = 0.0f32; let mut mur = vec![];
    for f in v.fx.fx.iter() { let sd = t - f.t; let st = f.st; match f.e {
        E::Hagel => { let n = lerp(antal::HAGEL.0, antal::HAGEL.1, mj(0.0, 5.0, sd)); anrop(s, KORN, k::HAGEL, (n * tat) as u32, &varlden(k, t, &[st])); for i in 0..4u32 { let z = -4.5 + h(i, 6) * 4.0; korn_vid(s, k, v3(f.p.x - 6.0 + i as f32 * 4.0 + (t * 0.5 + i as f32).sin() * 0.3, 0.0, z), t, k::ELD, 40, &[0.28, 0.0, st]); } }
        E::Sandstorm => { anrop(s, YTA, y::SAND, 1, &hel(k, t, &[0.62 * st, 1.0])); anrop(s, KORN, k::SAND, antal::SANDSTORM, &varlden(k, t, &[1.0, st])); }
        E::Grashoppor => { anrop(s, KORN, k::SVARM, antal::GRASHOPPOR, &varlden(k, t, &[0.0, st])); anrop(s, KORN, k::SVARM, 150, &varlden(k, t, &[3.0, st])); }
        E::Faglar => anrop(s, KORN, k::SVARM, 9, &varlden(k, t, &[5.0, st, f.p.x, 1.3, 3.6])),
        E::Flugor => anrop(s, KORN, k::SVARM, antal::FLUGOR, &varlden(k, t, &[2.0, st, f.p.x])),
        E::Getingar => anrop(s, KORN, k::SVARM, 90, &varlden(k, t, &[4.0, st, f.p.x])),
        E::Helande => { let q = mj(0.0, 0.8, sd) * (1.0 - mj(4.0, 6.0, sd)) * st; if q > 0.01 { let f0 = forsta(); if let Some((x, y, sc)) = k.proj(f.p) { ruta(x, y - 0.85 * sc, 2.0 * sc, 2.7 * sc, 0.0, hex(0xffe9ac), 0.3 * q, true, GLOD); let g = (sd * 0.5).fract(); ruta(x, y, (0.6 + g * 1.4) * sc, (0.14 + g * 0.34) * sc, 0.0, hex(0xfff0b8), 0.6 * (1.0 - g) * q, false, RING); } rutor(s, f0); korn_vid(s, k, f.p, t, k::GLIMT, 70, &[0.55, 2.2, q]); } }
        E::Uppstandelse => { let q = mj(0.0, 1.0, sd) * (1.0 - 0.6 * mj(3.0, 7.0, sd)) * st; if let Some((x, y, sc)) = k.proj(f.p) { let f0 = forsta(); ruta(x, y - 0.9 * sc, 3.6 * sc, 4.2 * sc, 0.0, hex(0xfff4d0), 0.42 * q, true, GLOD); rutor(s, f0); } }
        E::Morker => { mork = mork.max(if v.kvall > 0.6 { 0.5 } else { 0.72 } * st); }
        E::Eldregn => { mork = mork.max(0.2 * st); }
        E::Eldstod => { mork = mork.max(0.5 * st); if let Some((x, y, sc)) = k.proj(f.p) { mur.push((x, y - 1.5 * sc, 11.0 * sc)); } }
        E::Ljus => { if let Some((x, y, sc)) = k.proj(f.p) { mur.push((x, y - sc, 3.6 * sc * st)); let f0 = forsta(); ruta(x, y - 1.1 * sc, 2.6 * sc, 3.4 * sc, 0.0, hex(0xffe9ac), 0.09 * st, true, GLOD); rutor(s, f0); } }
        _ => {} } }
    if let Some((i, st, _)) = v.himmel { if let Some((x, y, sc)) = k.proj(v.aktorer[i].pos) { mur.push((x, y - sc, 3.6 * sc * st)); } }
    if slag(v) > 0.01 && (regn > 0.0 || !v.fx.fx.is_empty()) { let f0 = forsta(); ruta(640.0, 330.0, 2600.0, 1600.0, 0.0, hex(0xcad8ff), 0.2 * slag(v).min(1.0), true, GLOD); rutor(s, f0); }
    // natten: mörkare, men lampor, eldar och ljuset från himlen lyser upp omkring sig
    mork = mork.max(0.4 * v.fx.natt * (1.0 - 0.8 * v.storm)).max(0.34 * styrka(v, E::Stjarnor)); if mork > 0.01 { mur.extend_from_slice(lampor); mur.truncate(8); let e = k.w / 16.0; let mut q = vec![mork, mur.len() as f32]; for l in &mur { q.extend_from_slice(&[l.0 / e, (k.h - l.1) / e, l.2 / e]); } anrop(s, YTA, y::MORKER, 1, &hel(k, t, &q)); }
}
/// brinner något av sakerna och lyser det upp mörkret? (x, y, räckvidd) i bildens punkter
pub fn sken(v: &Varld, k: &Kamera, sort: &str, x: f32, z: f32) -> Option<(f32, f32, f32)> { let (y0, r) = match sort { "eld" => (0.5, 4.5), "lampa" => (1.35, 3.6), "fackla" => (1.8, 4.0), "altare" if v.fx.offer => (1.2, 4.0), _ => return None }; let (a, b, sc) = k.proj(v3(x, y0, z))?; if a < -200.0 || a > k.w + 200.0 { None } else { Some((a, b, r * sc)) } }

// sidan läser listan efter gl_bygg: fem tal per anrop (var i ritlistan, sort, vad, antal, talens plats), talen, rutorna
static mut UT: Vec<u32> = Vec::new();
#[no_mangle] #[allow(static_mut_refs)] pub extern "C" fn gl_fx() -> u32 { let l = lista(); unsafe { UT.clear(); for o in &l.op { UT.extend_from_slice(&[o.vid, o.sort, o.vad, o.n, o.par]); } } l.op.len() as u32 }
#[no_mangle] #[allow(static_mut_refs)] pub extern "C" fn gl_fx_ptr() -> *const u32 { unsafe { UT.as_ptr() } }
#[no_mangle] pub extern "C" fn gl_fx_par_ptr() -> *const f32 { lista().par.as_ptr() }
#[no_mangle] pub extern "C" fn gl_fx_par_len() -> u32 { lista().par.len() as u32 }
#[no_mangle] pub extern "C" fn gl_fx_rut_ptr() -> *const f32 { lista().rut.as_ptr() }
#[no_mangle] pub extern "C" fn gl_fx_rut_len() -> u32 { lista().rut.len() as u32 }
