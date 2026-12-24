//! En bild av världen: himmel, berg, sjö (Gerstnervågor i band), land, klippor, båtar, figurer, partiklar,
//! pratbubblor och berättarruta. Samma bild används i filmen, i serien och i kontrollerna.
//! Allt ritas i skärmkoordinater, så linjetjockleken styrs direkt (konstant kontur oavsett zoom).
use crate::effekt;
use crate::rigg::{self, Ansikte, KONTUR};
use crate::v3::*;
use crate::varld::*;
use serieverk::svg::{N, N4};
use std::fmt::Write;
macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }

/// En bubbla som visas: talarens huvud (skärm), text (hela), visade tecken, stil
/// `huvud = None`: röst utan kropp (ingen svans). `himmel`: Guds röst – ljus ruta med strålar uppåt, aldrig en gestalt.
pub struct Bubbla { pub huvud: Option<(f32, f32, f32)>, pub text: String, pub visat: usize, pub mork: bool, pub himmel: bool, pub lage: (f32, f32), pub id: u32,
    /// ett rop eller skrik (texten säger "ropade", "skrek" …): seriens taggiga ropbubbla (prompt 7, 2026-12-16)
    pub rop: bool }
pub struct Textruta { pub text: String, pub visat: usize }

fn klipp_nara(poly: &[V3], zmax: f32) -> Vec<V3> {
    // Sutherland–Hodgman mot planet z = zmax (kamerans närplan)
    let mut ut = vec![];
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (ai, bi) = (a.z <= zmax, b.z <= zmax);
        if ai { ut.push(a); }
        if ai != bi { let t = (zmax - a.z) / (b.z - a.z); ut.push(a.lerp(b, t)); }
    }
    ut
}
fn poly(s: &mut String, k: &Kamera, p: &[V3], fyll: &str, extra: &str) {
    let q = klipp_nara(p, k.pos.z - 0.3);
    if q.len() < 3 { return; }
    let mut d = String::new();
    for (i, v) in q.iter().enumerate() { if let Some((x, y, _)) = k.proj(*v) { w!(d, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(x), N(y)); } }
    w!(s, r#"<path d="{d}Z" fill="{fyll}"{extra}/>"#);
}
pub trait Rgb { fn rgb(self) -> (f32, f32, f32); }
impl Rgb for (f32, f32, f32) { fn rgb(self) -> (f32, f32, f32) { self } }
impl Rgb for &str { fn rgb(self) -> (f32, f32, f32) { let h = self.trim_start_matches('#'); let k = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("80"), 16).unwrap_or(128) as f32; (k(0), k(2), k(4)) } }
impl Rgb for (i32, i32, i32) { fn rgb(self) -> (f32, f32, f32) { (self.0 as f32, self.1 as f32, self.2 as f32) } }
fn blanda_farg(a: impl Rgb, b: impl Rgb, t: f32) -> String {
    let (a, b) = (a.rgb(), b.rgb());
    format!("#{:02x}{:02x}{:02x}", lerp(a.0, b.0, t) as u8, lerp(a.1, b.1, t) as u8, lerp(a.2, b.2, t) as u8)
}

/// Skiljer bildens lager åt: himmel | mark (och det som står bakom alla rörliga) | figurer | text. Sidan byter bara de lager
/// vars text ändrats, så en stilla bakgrund byggs inte om varje bild.
pub const LAGER: &str = "<!--lager-->";
/// Skiljer delarna i ett lager (en figur, en sak, ett vågband …): sidan byter bara de delar som ändrats.
pub const DEL: &str = "<!--del-->";
/// Bakgrundens rörelser (moln, vågor, växter i vinden) i fasta steg: bakgrunden byts då 12 gånger i sekunden i stället för varje bild.
fn steg(tid: f32) -> f32 { (tid * 12.0).floor() / 12.0 }

pub fn rita(v: &Varld, k: &Kamera, bubblor: &[Bubbla], ruta: Option<&Textruta>, tona: f32) -> String {
    if !nast() { effekt::ny_bild(); } // först av allt: KLAD-scenerna går en egen väg och fick annars förra scenens effekter (2026-12-22)
    if v.dockscen.is_some() { return rita_dockscen(v, k, bubblor, tona); }
    let mut s = String::with_capacity(120_000);
    if !nast() { cache_ny_bild(); poster_ny_bild(); }
    let mut t_m = Matt::ny();
    let tq = steg(v.tid);
    let (w_, h_) = (k.w, k.h);
    // himlens och markens färger gråtonas också av hagel, regn och åska i texten (effekt::mulet); vågorna följer bara stormen
    let storm = v.storm; let mulen = storm.max(effekt::mulet(v)); let kv = v.kvall;
    // ---- himmel ----
    let topp = blanda_farg(blanda_rgb((0x6f, 0xa8, 0xdc), (0x3a, 0x3f, 0x6e), kv), (0x2c, 0x32, 0x3a), mulen);
    let botten = blanda_farg(blanda_rgb((0xd8, 0xe9, 0xf2), (0xf2, 0xa8, 0x6a), kv), (0x5a, 0x60, 0x66), mulen);
    w!(s, r#"<defs><linearGradient id="himmel" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{topp}"/><stop offset="1" stop-color="{botten}"/></linearGradient></defs><rect width="{}" height="{}" fill="url(#himmel)"/>"#, N(w_), N(h_));
    w!(s, "<style>{}</style>", toner(&topp, &botten, kv, mulen));
    // himlens lager i delar (2026-12-08): himlen, solen, varje moln, bergen och diset var för sig, så att bara det som
    // rört sig byts (förut ett enda stycke som skrevs om varje bild när molnen drev)
    s.push_str(DEL);
    if kv > 0.3 && storm < 0.5 { if let Some((x, y, _)) = k.proj(v3(k.pos.x - 60.0, 14.0, -300.0)) { w!(s, r##"<circle cx="{}" cy="{}" r="{}" fill="#ffd38a" opacity=".9"/>"##, N(x), N(y), N(w_ * 0.035)); } }
    // stjärnan över Betlehem (Matt 2:2–10)
    if v.stjarna { if let Some((x, y, _)) = k.proj(v3(k.pos.x + 48.0, 62.0, -300.0)) { let r = w_ * 0.03; let mut d = String::new(); for i in 0..16 { let a = i as f32 * std::f32::consts::PI / 8.0; let l = if i % 2 == 1 { 0.16 } else if i % 4 == 0 { 1.0 } else { 0.45 }; let l = if i == 8 { 2.1 } else { l }; w!(d, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(x + a.sin() * r * l), N(y - a.cos() * r * l)); } w!(s, r##"<circle cx="{}" cy="{}" r="{}" fill="#fff3c0" opacity=".28"/><path d="{d}Z" fill="#fff8dc"/>"##, N(x), N(y), N(r * 0.9)); } }
    s.push_str(DEL);
    // moln: förankrade i världen och drivande med vinden (forankrat::moln) – projektionen ger parallaxen, längst bort först
    let mut molnen = crate::forankrat::moln(k, tq, storm); molnen.sort_by(|a, b| a.1.z.total_cmp(&b.1.z));
    if gl_lage_pa() && effekt::natt(v) > 0.6 { molnen.clear(); } // stjärnhimlen
    for (i, p, bx, by) in molnen {
        if let Some((x, y, sc)) = k.proj(p) {
            s.push_str(DEL);
            let skala = sc * 0.11;
            let niva = niva_stabil(0xC0 << 32 | i as u64, 400.0 * skala * bx);
            w!(s, r##"<use href="#pmoln{}{niva}" transform="translate({} {}) scale({} {})"/>"##, i % 8, N(x), N(y), N4(skala * bx), N4(skala * by));
        }
    }
    // avlägsna berg: höjden är en funktion av världens x (fraktalt Perlinbrus), så bergen står still när kameran
    // panorerar – förut började en slumpvandring om vid bildkanten i varje bild och bergen gled.
    let typ = crate::plats::typ_for(v.plats);
    let brus = crate::plats::berg_brus(typ);
    for lager in 0..2 {
        let z = -420.0 + lager as f32 * 120.0;
        // konturen i fasta världspunkter (förut flyttades rutnätet var 60:e meter och bergen hoppade)
        let c0 = blanda_farg(blanda_rgb((0x9a, 0xaa, 0xbc), (0x8a, 0x6a, 0x7a), kv), (0x4a, 0x50, 0x58), mulen);
        // längre bort: mer av himlens färg (luftperspektiv), opakt – billigare än genomskinlighet
        let c = if lager == 0 { blanda_farg(c0.as_str(), botten.as_str(), 0.35) } else { c0 };
        // bergen står på ett och samma djup: när kameran går flyttas de bara (bild::cachad), ritade en fjärdedels bild
        // bredare åt varje håll
        s.push_str(DEL);
        cachad(&mut s, k, hash(&(6u8, typ, lager)), Some(hash(&(c.as_str(), (kv * 100.0) as i32))), ([0.0, 0.0, z - 1.0], [0.0, 0.0, z + 1.0]), 0.25, 0.4, |s, kk| { let kb = bredare(kk, 0.25); let pts = crate::forankrat::berg(&kb, z, |x| crate::plats::berg_hojd(&brus, typ, x, lager as u32)); berg_malat(s, &kb, &pts, &c, kv); });
    }
    effekt::himmel(&mut s, v, k);
    // dis över horisonten: luftperspektiv, ingen hård linje mellan himmel, berg och mark/sjö (färgen = himlens nederkant;
    // en gradient ärver inte currentColor från den som använder den, så den skrivs här med färgen i)
    s.push_str(DEL);
    { let (y0, hh) = (k.hor - h_ * 0.09, h_ * 0.13); w!(s, r##"<linearGradient id="dis2" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="{botten}" stop-opacity="0"/><stop offset=".55" stop-color="{botten}" stop-opacity=".75"/><stop offset="1" stop-color="{botten}" stop-opacity="0"/></linearGradient><rect x="0" y="{}" width="{}" height="{}" fill="url(#dis2)"/>"##, N(y0), N(w_), N(hh)); }
    s.push_str(LAGER);
    mat(0, &mut t_m);
    // ---- sjön: band av Gerstnervågor, längst bort först ----
    let n_rad = if matches!(v.plats, Plats::Typ(t) if !crate::plats::PLATSER[t as usize].vatten) { 0 } else { 26 };
    // raderna ligger fast i världens z och punkterna i ett fast rutnät i x (förut följde båda kameran)
    // kring ett handelsskepp står kameran längre bort: havet går då längre fram
    let zn = if v.plats == Plats::Sjo && v.batar.iter().any(|b| b.skepp > 0) { 34.0 } else { 11.2 };
    let rader: Vec<f32> = (0..=n_rad).map(|i| { let t = i as f32 / n_rad as f32; -260.0 + (zn + 260.0) * (1.0 - (1.0 - t).powf(2.6)) }).collect();
    let vatten_hog = blanda_farg(blanda_rgb((0x3f, 0x7f, 0xb8), (0x5a, 0x5a, 0x8a), kv), (0x2a, 0x3a, 0x44), mulen);
    let vatten_lag = blanda_farg(blanda_rgb((0x2c, 0x5f, 0x96), (0x3a, 0x3a, 0x6a), kv), (0x1a, 0x26, 0x2e), mulen);
    let skum = storm > 0.25;
    for i in 0..n_rad {
        let (z0, z1) = (rader[i], rader[i + 1]);
        if z1 > k.pos.z - 0.5 { continue; }
        // färre punkter i de avlägsna (tunna) banden; hela pixlar räcker för vattnet
        let n = 10 + 26 * i / n_rad;
        let xs = crate::forankrat::vatten_x(k, z1, n);
        let mut d = String::new();
        let mut toppar = String::new();
        for (j, &x) in xs.iter().enumerate() {
            let y = vag(x, z0, tq, storm);
            if let Some((sx, sy, _)) = k.proj(v3(x, y, z0)) { w!(d, "{}{:.0} {:.0}", if j == 0 { 'M' } else { 'L' }, sx, sy); if skum && y > 0.55 * storm { w!(toppar, "M{} {}h{}", N(sx - 3.0), N(sy), N(6.0)); } }
        }
        for &x in xs.iter().rev() {
            if let Some((sx, sy, _)) = k.proj(v3(x, vag(x, z1, tq, storm), z1)) { w!(d, "L{:.0} {:.0}", sx, sy); }
        }
        // bandets färg efter radens nummer (förut efter vågens lutning vid kameran: hela band bytte färg när man panorerade)
        let c = if i % 2 == 0 { &vatten_hog } else { &vatten_lag };
        s.push_str(DEL);
        w!(s, r#"<path d="{d}Z" fill="{c}"/>"#);
        if !toppar.is_empty() { w!(s, r##"<path d="{toppar}" stroke="#e8f0f2" stroke-width="{}" stroke-linecap="round" opacity=".8"/>"##, N(1.5 + i as f32 * 0.12)); }
    }
    s.push_str(DEL);
    // ---- land ----
    let sand = blanda_farg(blanda_rgb((0xe6, 0xd2, 0xa0), (0xd0, 0x9a, 0x70), kv), (0x8a, 0x80, 0x6a), mulen);
    let gras = blanda_farg(blanda_rgb((0x8a, 0xa8, 0x5a), (0x7a, 0x7a, 0x50), kv), (0x4a, 0x56, 0x3a), mulen);
    let klippa = "#a8957a"; let klippa_m = "#7d6a52";
    match v.plats {
        Plats::Strand => { let (xa, xb) = (k.pos.x - 600.0, k.pos.x + 600.0); let p = [v3(xa, 0.0, -6.0), v3(xb, 0.0, -6.0), v3(xb, 0.0, 80.0), v3(xa, 0.0, 80.0)]; poly(&mut s, k, &p, &sand, ""); markflackar(&mut s, k, -6.0, 9.0, 1, &sand); markdrag(&mut s, k, -6.0, 9.0, 1, "sand", &sand); strandkant(&mut s, k, -6.0); }
        Plats::Sjo => {}
        Plats::Typ(t) => {
            let pt = &crate::plats::PLATSER[t as usize];
            let hex = |i: usize| u8::from_str_radix(&pt.mark[i..i + 2], 16).unwrap_or(128);
            let mark = blanda_farg(blanda_rgb((hex(1), hex(3), hex(5)), (0xc0, 0x8a, 0x68), kv * 0.5), (0x6a, 0x66, 0x5a), mulen);
            let z0 = if pt.vatten { -14.0 } else { -400.0 };
            let (xa, xb) = (k.pos.x - 600.0, k.pos.x + 600.0);
            let p = [v3(xa, 0.0, z0), v3(xb, 0.0, z0), v3(xb, 0.0, 80.0), v3(xa, 0.0, 80.0)];
            poly(&mut s, k, &p, &mark, "");
            if pt.vatten { strandkant(&mut s, k, z0); }
            // fläckar och markdrag i djupband: varje band flyttas med kameran och ritas om först när felet syns
            // (det långa bandet längst bort nästan aldrig); bandet ritas en fjärdedels bild bredare åt varje håll
            let zlag = if pt.inne { -10.0 } else { z0.max(-260.0) };
            let stil_drag = match pt.namn { "flod" | "örtagård" | "berg" => "gras", "fängelse" | "syn i himlen" | "hus" | "synagoga" => "sten", _ => "sand" };
            for (bi, (zn, zf)) in [(9.0f32, 6.0f32), (6.0, 4.0), (4.0, 2.0), (2.0, 0.0), (0.0, -2.0), (-2.0, -4.0), (-4.0, -7.0), (-7.0, -11.0), (-11.0, -17.0), (-17.0, -26.0), (-26.0, -45.0), (-45.0, -90.0), (-90.0, -260.0)].into_iter().enumerate() {
                let (zn, zf) = (zn, zf.max(zlag)); if zn <= zf { continue; }
                s.push_str(DEL);
                let rita_band = |s: &mut String, kk: &Kamera| { let kb = bredare(kk, 0.25); if !pt.inne { markflackar(s, &kb, zf, zn, t as u64 + 2, &mark); } markdrag(s, &kb, zf, zn, t as u64 + 2, stil_drag, &mark); };
                // WebGL-läget: bandet ligger i markens plan och flyttas exakt (cachad_plan) i stället för att ritas om
                // tre punkter i markens plan framför kameran (vilka som helst: planets bild flyttas likadant överallt)
                let za = ((zf + zn) / 2.0).min(k.pos.z - 2.0);
                if gl_lage_pa() { cachad_plan(&mut s, k, hash(&(4u8, t, bi)), hash(&(mark.as_str(), pt.inne)), { let halv = k.w * 0.75 * (k.pos.z - za) / k.f; let zb = zf.min(za - 3.0); [v3(k.pos.x - halv, 0.0, za), v3(k.pos.x + halv, 0.0, za), v3(k.pos.x - halv, 0.0, zb)] }, 0.25, 0.03, rita_band); }
                else { cachad(&mut s, k, hash(&(4u8, t, bi)), Some(hash(&(mark.as_str(), pt.inne))), ([0.0, 0.0, zf], [0.0, 0.0, zn]), 0.25, 1.2, rita_band); }
            }
            // inomhus: en bakvägg som täcker himlen, och golvet framför den
            if pt.inne {
                let (vf, murad, stolpar) = crate::plats::innevagg(pt.namn);
                let vagg = blanda_farg(blanda_rgb(vf, ((vf.0 as f32 * 0.62) as u8, (vf.1 as f32 * 0.55) as u8, (vf.2 as f32 * 0.55) as u8), kv), (0x5a, 0x50, 0x46), mulen);
                poly(&mut s, k, &[v3(-200.0, 0.0, -10.0), v3(200.0, 0.0, -10.0), v3(200.0, 60.0, -10.0), v3(-200.0, 60.0, -10.0)], &vagg, &format!(r#" stroke="{KONTUR}" stroke-width="1.5""#));
                let halv = k.synligt(k.djup(v3(0.0, 0.0, -10.0))) / 2.0 + 6.0;
                for x in crate::forankrat::rutnat(k.pos.x - halv, k.pos.x + halv, 6.0) { if let Some((sx, sy, sc)) = k.proj(v3(x, 0.0, -9.97)) { let var = (crate::forankrat::hash(x as i64, 0, 0x7A66) % 4) as usize; let niva = niva_stabil(nyckel(2, x, -9.97), 600.0 * sc / 100.0 / 3.0); w!(s, r##"<use href="#pvagg{var}{niva}" transform="translate({} {}) scale({:.4})"/>"##, N(sx), N(sy), sc / 100.0); } }
                poly(&mut s, k, &[v3(-200.0, 0.0, -9.9), v3(200.0, 0.0, -9.9), v3(200.0, 1.4, -9.9), v3(-200.0, 1.4, -9.9)], "url(#ao)", "");
                if stolpar { for x in [-18.0f32, -6.0, 6.0, 18.0] { poly(&mut s, k, &[v3(x - 0.15, 0.0, -9.95), v3(x + 0.15, 0.0, -9.95), v3(x + 0.15, 60.0, -9.95), v3(x - 0.15, 60.0, -9.95)], "#7a5a3a", ""); } }
                // murad vägg: stenskift (fogar i förband), fäst vid världen
                if murad { let mut fog = String::new(); for rad in 0..14 { let y = 0.55 * (rad as f32 + 1.0); let a = k.proj(v3(k.pos.x - halv, y, -9.96)); let b = k.proj(v3(k.pos.x + halv, y, -9.96)); if let (Some(a), Some(b)) = (a, b) { w!(fog, "M{} {}L{} {}", N(a.0), N(a.1), N(b.0), N(b.1)); }
                    let forskj = if rad % 2 == 0 { 0.0 } else { 0.6 }; for x in crate::forankrat::rutnat(k.pos.x - halv, k.pos.x + halv, 1.2) { if let (Some(a), Some(b)) = (k.proj(v3(x + forskj, y - 0.55, -9.96)), k.proj(v3(x + forskj, y, -9.96))) { w!(fog, "M{} {}L{} {}", N(a.0), N(a.1), N(b.0), N(b.1)); } } }
                    w!(s, r##"<path d="{fog}" stroke="#00000030" stroke-width="1.2" fill="none"/>"##); }
            }
        }
        Plats::Gerasa => {
            // platån: ovansida och klippvägg mot viken, sluttning ner till stranden till höger
            // platåns ovansida syns bara om kameran är högre än platån (annars skymmer klippväggen den)
            if k.pos.y > 9.0 { poly(&mut s, k, &[v3(-6.0, 9.0, -82.0), v3(200.0, 9.0, -82.0), v3(200.0, 9.0, -22.0), v3(-6.0, 9.0, -22.0)], &gras, ""); }
            else { poly(&mut s, k, &[v3(-6.0, 9.6, -22.0), v3(200.0, 9.6, -22.0), v3(200.0, 9.0, -22.0), v3(-6.0, 9.0, -22.0)], &gras, ""); }
            poly(&mut s, k, &[v3(-6.0, 9.0, -22.0), v3(22.0, 9.0, -22.0), v3(22.0, -0.5, -22.0), v3(-6.0, -0.5, -22.0)], klippa, &format!(r#" stroke="{klippa_m}" stroke-width="1""#));
            let mut sr = Slump::ny("klippa");
            let mut d = String::new();
            for _ in 0..22 { let (x, y) = (sr.mellan(-5.0, 21.0), sr.mellan(1.0, 8.5)); if let (Some(a), Some(b)) = (k.proj(v3(x, y, -21.9)), k.proj(v3(x + sr.mellan(1.0, 3.0), y - sr.mellan(0.5, 1.5), -21.9))) { w!(d, "M{} {}L{} {}", N(a.0), N(a.1), N(b.0), N(b.1)); } }
            w!(s, r#"<path d="{d}" stroke="{klippa_m}" stroke-width="1.4" fill="none"/>"#);
            poly(&mut s, k, &[v3(22.0, 9.0, -22.0), v3(200.0, 9.0, -22.0), v3(200.0, 0.0, -12.0), v3(22.0, 0.0, -12.0)], &blanda_farg((0x9a, 0xa0, 0x62), (0x5a, 0x5e, 0x40), mulen), "");
            poly(&mut s, k, &[v3(-2.0, 0.0, -8.0), v3(22.0, 0.0, -8.0), v3(22.0, 0.0, -22.0), v3(200.0, 0.0, -22.0), v3(200.0, 0.0, 80.0), v3(-2.0, 0.0, 80.0)], &sand, "");
            // strandkant
            if let (Some(a), Some(b)) = (k.proj(v3(-2.0, 0.0, -8.0)), k.proj(v3(-2.0, 0.0, k.pos.z - 1.0))) { w!(s, r##"<path d="M{} {}L{} {}" stroke="#f4ecd4" stroke-width="3" opacity=".7"/>"##, N(a.0), N(a.1), N(b.0), N(b.1)); }
        }
    }
    effekt::pa_marken(&mut s, v, k);
    // ---- saker och figurer i djupordning (målarens algoritm, längst bort först) ----
    enum D { Ljus, Flagga, Block(usize), Aktor(usize), BatBak(usize), BatMast(usize), BatFram(usize), Grav(f32, f32, f32), Lank(usize), Sak(&'static str, f32, f32, f32), Foremal(usize), Regn(usize), Fx(usize) }
    let mut lampor: Vec<(f32, f32, f32)> = vec![]; // det som lyser i mörkret (effekt::framfor)
    mat(1, &mut t_m);
    let mut lista: Vec<(f32, D)> = vec![];
    // figurer utanför bilden i sidled ritas inte (IMPROV-Test har 162 personer längs 140 m; 2026-12-10)
    let i_bild = |p: V3| k.proj(p).map(|(sx, _, sc)| { let m = 3.0 * sc + k.w * 0.2 + 40.0; !KULLA.load(std::sync::atomic::Ordering::Relaxed) || (sx > -m && sx < k.w + m) }).unwrap_or(false);
    for (i, a) in v.aktorer.iter().enumerate() { if a.synlig && i_bild(a.pos) { lista.push((k.djup(a.pos), D::Aktor(i))); } }
    for (i, b) in v.batar.iter().enumerate() { if effekt::hav(v) || v.utan_batar { continue; } lista.push((k.djup(b.pos) + b.bredd * 0.5, D::BatBak(i))); lista.push((k.djup(b.pos) + 0.05, D::BatMast(i))); lista.push((k.djup(b.pos) - b.bredd * 0.5, D::BatFram(i))); }
    if let Some((i, _, _)) = v.himmel { lista.push((k.djup(v.aktorer[i].pos) + 0.4, D::Ljus)); }
    if v.plats == Plats::Gerasa { for (x, z, r) in [(12.0, -3.0, 1.6), (15.5, -4.5, 2.0), (9.0, -5.5, 1.3)] { lista.push((k.djup(v3(x, 0.0, z + r * 0.6)), D::Grav(x, z, r))); } }
    for (i, bl) in v.block.iter().enumerate() { lista.push((block_djup(k, bl), D::Block(i))); }
    if let Some((p, _)) = v.malflagga { lista.push((k.djup(p), D::Flagga)); }
    for (i, f) in v.foremal.iter().enumerate() { if crate::docka::i_handen(v, i) { continue; } lista.push((k.djup(f.0) - if f.2.is_some() { 0.06 } else { 0.0 }, D::Foremal(i))); }
    if let Plats::Typ(t) = v.plats { let halv = k.synligt(k.djup(v3(0.0, 0.0, -220.0))) / 2.0 + 30.0; for (sort, x, z, st) in crate::plats::saker(t as usize, k.pos.x - halv, k.pos.x + halv) { if effekt::hav(v) { continue; } if v.hand && sort == "kors" { continue; } if sort == "skepp" && !v.skeppstext { continue; } if sak_i_bild(k, sort, x, z, st) { lista.push((k.djup(v3(x, 0.0, z)), D::Sak(sort, x, z, st))); } } }
    if gl_lage_pa() { forvarm(&mut s, k, &v.kuliss); }
    for &(sort, x, z, st) in &v.textsaker { if effekt::hav(v) && z < 0.0 || sort == "eld" && effekt::egen_eld(v) { continue; } if sak_i_bild(k, sort, x, z, st) { lista.push((k.djup(v3(x, 0.0, z)), D::Sak(sort, x, z, st))); } }
    { let _ = (); for &(sort, x, z, st) in &v.kuliss { if v.hand && sort == "kors" { continue; } if sak_i_bild(k, sort, x, z, st) { lista.push((k.djup(v3(x, 0.0, z)), D::Sak(sort, x, z, st))); } } }
    for (dj, i) in effekt::i_djup(v, k) { lista.push((dj, D::Fx(i))); }
    if v.regn > 0.0 && !gl_lage_pa() { for (i, (zn, zf)) in REGN_BAND.iter().enumerate() { lista.push((k.djup(v3(k.pos.x, 0.0, k.pos.z - (zn + zf) / 2.0)), D::Regn(i))); } }
    for (i, b) in v.bitar.iter().enumerate().filter(|(_, b)| v.aktorer.get(b.agare).map_or(true, |a| a.marke & 512 == 0)) /* sitter de på händerna ritas de med figuren */ { if let Some(kb) = v.fys.kroppar.get(b.kropp) { let t = kb.translation(); lista.push((k.djup(v3(t.x, t.y, t.z)) - 0.01, D::Lank(i))); } }
    // ritordningen (spel/PERSPECTIVE.md): varje sak har en låda i världen; för varje par där ett block är med och som
    // överlappar i bilden avgör ett skiljande plan vem som ritas sist (kamerans sida); resten följer djupet. Topologisk
    // sortering, det längst bort först bland de fria; ringar bryts på samma sätt.
    let lada = |d: &D| -> Option<([f32; 3], [f32; 3])> {
        let bx = |c: V3, hx: f32, y0: f32, y1: f32, hz: f32| Some(([c.x - hx, y0, c.z - hz], [c.x + hx, y1, c.z + hz]));
        match d {
            D::Block(i) => { let b = &v.block[*i]; Some(([b.c.x - b.h.x, b.c.y - b.h.y, b.c.z - b.h.z], [b.c.x + b.h.x, b.c.y + b.h.y, b.c.z + b.h.z])) }
            D::Aktor(i) => { let a = &v.aktorer[*i]; bx(a.pos, 0.3, a.pos.y, a.pos.y + 1.8, 0.15) }
            D::Flagga => v.malflagga.and_then(|(p, _)| bx(p, 0.1, p.y, p.y + 2.4, 0.05)),
            D::Foremal(i) => { let f = &v.foremal[*i]; bx(f.0, 0.25, f.0.y, f.0.y + 0.5, 0.2) }
            D::Sak(_, x, z, _) => bx(v3(*x, 0.0, *z), 0.5, 0.0, 3.0, 0.3),
            _ => None,
        }
    };
    ordna(&mut lista, k, |d| lada(d), |d| matches!(d, D::Block(_)));
    mat(2, &mut t_m);
    // det som står längre bort än allt rörligt hör till marklagret
    let rorlig = |d: &D| matches!(d, D::Aktor(_) | D::BatBak(_) | D::BatMast(_) | D::BatFram(_) | D::Lank(_) | D::Foremal(_) | D::Regn(_) | D::Ljus | D::Fx(_));
    let mut skilt = false; let mut oskarp = effekt::djupgrans(v, k);
    for (dj, d) in &lista {
        if let Some(g) = oskarp { if *dj < g { effekt::djup_har(&mut s, v, k, g); oskarp = None; } }
        if !skilt && rorlig(d) { s.push_str(LAGER); skilt = true; } else { s.push_str(DEL); }
        let slag = match d { D::Block(_) => 0, D::Aktor(_) => 1, D::Sak(..) => 2, D::Foremal(_) => 3, D::Regn(_) => 4, _ => 5 };
        let mut t_d = Matt::ny();
        match d {
            D::Block(i) if gl_lage_pa() => { let bl = v.block[*i]; rita_block_plan(&mut s, k, &bl, *i); }
            D::Block(i) if gl_lage_pa() => { let bl = v.block[*i]; rita_block_plan(&mut s, k, &bl, *i); }
            D::Block(i) => { let bl = v.block[*i]; let (mn, mx) = lada(d).unwrap(); cachad(&mut s, k, hash(&(1u8, *i)), Some(hash(&[bl.c.x, bl.c.y, bl.c.z, bl.h.x, bl.h.y, bl.h.z, bl.sort as f32].map(f32::to_bits))), (mn, mx), f32::INFINITY, 0.4, |s, kk| rita_block(s, kk, &bl)) }
            D::Flagga => if let Some((p, klar)) = v.malflagga { rita_flagga(&mut s, k, p, klar, v.tid); },
            // figurerna: ritas med förra kameran och jämförs; står de still flyttas de bara med kameran
            D::Aktor(i) if gl_lage_pa() && rita_aktor_gl(&mut s, v, k, *i) => {}
            D::Aktor(i) => { let (mn, mx) = lada(d).unwrap(); cachad(&mut s, k, hash(&(5u8, *i)), Some(aktor_nyckel(v, *i)), (mn, mx), f32::INFINITY, 0.4, |s, kk| rita_aktor(s, v, kk, *i)); if gl_lage_pa() && v.aktorer[*i].stiger > 1.2 { let a = &v.aktorer[*i]; if let Some((x, y, sc)) = k.proj(a.pos) { if a.namn == "Jesus" { effekt::upptas_moln(&mut s, x, y, sc, v.tid, a.stiger); } else { effekt::far_upp(&mut s, x, y, sc, v.tid, a.stiger); } } } }
            D::Ljus if gl_lage_pa() => if let Some((i, st, _)) = v.himmel { effekt::ljus(&mut s, v, k, v.aktorer[i].pos, st) },
            D::Ljus => rita_himmelsljus(&mut s, v, k, 1.6),
            D::Fx(i) => { if let Some((sort, x, z, st)) = effekt::sak(v, *i) { rita_sak(&mut s, k, sort, x, z, st, 0.0); s.push_str(DEL); } effekt::rita_i_djup(&mut s, v, k, *i) }
            D::BatBak(i) => rita_bat(&mut s, v, k, *i, 0),
            D::BatMast(i) => rita_bat(&mut s, v, k, *i, 1),
            D::BatFram(i) => rita_bat(&mut s, v, k, *i, 2),
            D::Grav(x, z, r) => {
                if let Some((sx, sy, sc)) = k.proj(v3(*x, 0.0, *z)) {
                    let (rw, rh) = (r * sc * 1.25, r * sc * 1.1);
                    w!(s, r#"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="{klippa}" stroke="{KONTUR}" stroke-width="2"/>"#, N(sx - rw), N(sy), N(sx - rw * 0.9), N(sy - rh * 1.6), N(sx), N(sy - rh * 1.5), N(sx + rw * 1.1), N(sy - rh * 1.3), N(sx + rw), N(sy));
                    w!(s, r##"<path d="M{} {}Q{} {} {} {}Z" fill="#1c1410"/>"##, N(sx - rw * 0.35), N(sy), N(sx), N(sy - rh * 1.4), N(sx + rw * 0.35), N(sy));
                }
            }
            D::Sak(sort, x, z, st) => {
                // växterna svajar (12 gånger i sekunden): då ritas de om; allt annat flyttas bara med kameran
                let svaj = crate::recept::motiv_for(sort).map(|n| matches!(n, "busk" | "trad" | "oliv" | "palm" | "vass" | "tuva")).unwrap_or(false);
                let (mn, mx) = lada(d).unwrap();
                // WebGL-läget: saken är en platt bild i sitt djup (z) – kameran i sidled flyttar den och i djupled förstorar
                // den, båda exakt affint (cachad_plan med ett lodrätt plan); förut ritades alla saker om i varje bild när
                // kameran gled i djupled (2026-12-09, användarens logg)
                let id = hash(&(2u8, *sort, x.to_bits(), z.to_bits(), st.to_bits())); let giltig = if svaj { tq.to_bits() as u64 } else { 0 };
                // husen i Sodom faller ihop när stenarna slår ner (effekt::nedslag)
                let ras = effekt::raserat(v, sort, *x, *z); if ras >= 1.0 { effekt::nedslag(&mut s, v, k, sort, *x, *z, *st); } else if ras > 0.0 { let mut t = String::new(); cachad_plan(&mut t, k, id, giltig, [v3(*x, 0.0, *z), v3(*x + 1.0, 0.0, *z), v3(*x, 1.0, *z)], f32::INFINITY, f32::INFINITY, |s, kk| rita_sak(s, kk, sort, *x, *z, *st, tq)); if let Some((sx, sy, _)) = k.proj(v3(*x, 0.0, *z)) { s.push_str(&effekt::tryck_ihop(&t, sx, sy, 1.0 - 0.9 * ras, 0.12 * ras)); } s.push_str(DEL); effekt::nedslag(&mut s, v, k, sort, *x, *z, *st); }
                else if gl_lage_pa() { cachad_plan(&mut s, k, id, giltig, [v3(*x, 0.0, *z), v3(*x + 1.0, 0.0, *z), v3(*x, 1.0, *z)], f32::INFINITY, f32::INFINITY, |s, kk| rita_sak(s, kk, djurdocka(v, sort), *x, *z, *st, tq)) }
                else { cachad(&mut s, k, id, Some(giltig), (mn, mx), f32::INFINITY, 0.4, |s, kk| rita_sak(s, kk, djurdocka(v, sort), *x, *z, *st, tq)) }
                if gl_lage_pa() { if ras == 0.0 { effekt::nedslag(&mut s, v, k, sort, *x, *z, *st); } effekt::brinner(&mut s, v, k, sort, *x, *z, *st); if let Some(l) = effekt::sken(v, k, sort, *x, *z) { lampor.push(l); } }
            }
            D::Foremal(i) => { let (p, sort, bar) = v.foremal[*i]; let ritf = |s: &mut String, kk: &Kamera| if let Some((sx, sy, sc)) = kk.proj(p) { rita_foremal(s, sort, sx, sy, sc, *i); }; if bar.is_some() { ritf(&mut s, k) } else if gl_lage_pa() {
                // WebGL-läget: föremålet är en platt bild i sitt djup, som saken (cachad_plan med ett lodrätt plan)
                cachad_plan(&mut s, k, hash(&(3u8, *i)), hash(&(sort, p.x.to_bits(), p.y.to_bits(), p.z.to_bits())), [v3(p.x, 0.0, p.z), v3(p.x + 1.0, 0.0, p.z), v3(p.x, 1.0, p.z)], f32::INFINITY, f32::INFINITY, ritf) } else { let (mn, mx) = lada(d).unwrap(); cachad(&mut s, k, hash(&(3u8, *i)), Some(hash(&(sort, p.x.to_bits(), p.y.to_bits(), p.z.to_bits()))), (mn, mx), f32::INFINITY, 0.4, ritf) } }
            D::Regn(i) => rita_regn(&mut s, v, k, i),
            D::Lank(i) => {
                if let Some(kb) = v.fys.kroppar.get(v.bitar[*i].kropp) { let t = kb.translation(); if let Some((x, y, sc)) = k.proj(v3(t.x, t.y, t.z)) { w!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="none" stroke="#5a5a5e" stroke-width="{}"/>"##, N(x), N(y), N((0.05 * sc).max(1.5)), N((0.035 * sc).max(1.0)), N((0.018 * sc).max(1.0))); } }
            }
        }
        slag_mat(slag, &mut t_d);
    }
    if !skilt { s.push_str(LAGER); }
    s.push_str(DEL);
    // ringar på vattnet kring den som vadar eller döps
    for (i, a) in v.aktorer.iter().enumerate().filter(|(_, a)| a.synlig && crate::dop::djup(a) > 0.05) { if let Some((x, y, sc)) = k.proj(a.pos) { let q = (tq * 0.7 + i as f32 * 0.4).fract(); let b = 0.34 + a.dopp * 0.25;
        w!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="none" stroke="#e8f4fa" stroke-width="{}" opacity=".8"/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="none" stroke="#e8f4fa" stroke-width="{}" opacity="{}"/>"##, N(x), N(y), N(b * sc), N(b * 0.2 * sc), N((0.025 * sc).clamp(1.0, 3.0)), N(x), N(y), N((b + q * 0.5) * sc), N((b + q * 0.5) * 0.2 * sc), N((0.018 * sc).clamp(0.8, 2.0)), N4((1.0 - q) * 0.55)); } }
    s.push_str(DEL);
    // ---- markör över Jesus: en liten gyllene pil ovanför huvudet, så att man alltid ser vem han är ----
    mat(3, &mut t_m);
    for a in v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person && a.namn == "Jesus" && a.sjunker == 0.0) {
        if let Some((x, y, sc)) = k.proj(v3(a.pos.x, a.pos.y + 2.02 - crate::dop::djup(a), a.pos.z)) {
            let r = (0.16 * sc).clamp(5.0, 20.0);
            w!(s, r##"<path d="M{} {}L{} {}L{} {}Z" fill="#f2c14e" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(x - r), N(y - r * 1.2), N(x + r), N(y - r * 1.2), N(x), N(y), N((r * 0.15).clamp(1.0, 2.5)));
        }
    }
    // ---- gissade personer: en liten, svag ring bredvid pilen (hans ord 2026-12-22: "någon form av symbol … inte så påfrestande") ----
    for a in v.aktorer.iter().filter(|a| a.gissad && a.synlig && a.sjunker == 0.0) {
        if let Some((x, y, sc)) = k.proj(v3(a.pos.x, a.pos.y + 1.98 * crate::utseende::langd(&a.ut), a.pos.z)) {
            let r = (0.05 * sc).clamp(2.2, 6.0); let kant = if a.namn == "Jesus" { (0.16 * sc).clamp(5.0, 20.0) } else if crate::regi::kand_person(&a.namn) { (0.09 * sc).clamp(3.0, 11.0) } else { -r };
            w!(s, r##"<circle cx="{}" cy="{}" r="{}" fill="none" stroke="#fffaf0" stroke-width="{}" opacity=".85"/>"##, N(x + kant + r * if kant < 0.0 { 1.0 } else { 1.6 }), N(y - r * 1.4), N(r), N((r * 0.38).clamp(1.0, 2.0)));
        }
    }
    rita_hander(&mut s, v, k);
    // ---- kända personer: en mindre, ljus pil och namnet ovanför (Jesu pil är större och gyllene) ----
    for a in v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person && a.sjunker == 0.0 && a.stiger == 0.0 && crate::regi::kand_person(&a.namn) && skylt_syns(v, a)) {
        if let Some((x, y, sc)) = k.proj(v3(a.pos.x, a.pos.y - crate::dop::djup(a) + 1.98 * crate::utseende::langd(&a.ut).max(1.0), a.pos.z)) {
            let r = (0.09 * sc).clamp(3.0, 11.0);
            w!(s, r##"<path d="M{} {}L{} {}L{} {}Z" fill="#ece6d6" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(x - r), N(y - r * 1.2), N(x + r), N(y - r * 1.2), N(x), N(y), N((r * 0.15).clamp(0.8, 2.0)));
            let fs = if nast() { (0.17 * sc).clamp(17.0, 26.0) } else { (0.12 * sc).clamp(9.0, 15.0) }; // i rullen är bilden halva storleken
            let ty = y - r * 1.2 - fs * 0.45;
            // namnskylten: rollens namn, eller – för den som byter namn i boken (design/namnbyten.rs) – namnet texten
            // använder, med det gamla inom parentes efter ett namnbyte. Ett byte är en mjuk övergång (det gamla glider upp
            // och bleknar, det nya glider upp på plats; ingen överstrykning), vid själva namnbytet med en varm ljusring.
            let sk = v.skyltar.get(&a.namn);
            let nu = sk.map(|s| match &s.tillagg { Some(g) => format!("{} ({g})", s.visa), None => s.visa.clone() }).unwrap_or_else(|| a.namn.clone());
            const BYT: f32 = 0.9;
            let t_byt = sk.map(|s| v.tid - s.byt_t).unwrap_or(f32::MAX);
            let forra = sk.and_then(|s| s.forra.clone()).filter(|_| (0.0..BYT).contains(&t_byt));
            let p = (t_byt / BYT).clamp(0.0, 1.0); let p = p * p * (3.0 - 2.0 * p); // mjuk start och slut
            let b = serieverk::text::bredd(&nu, fs).max(forra.as_ref().map(|f| serieverk::text::bredd(f, fs) * (1.0 - p)).unwrap_or(0.0));
            if sk.map(|s| s.ring).unwrap_or(false) && (0.0..1.8).contains(&t_byt) {
                let q = t_byt / 1.8;
                w!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="#ffe9a8" opacity="{}"/>"##, N(x), N(ty - fs * 0.33), N(b / 2.0 + fs * (0.8 + q * 1.4)), N(fs * (1.0 + q * 1.1)), N4(0.35 * (1.0 - q)));
                w!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="none" stroke="#ffd75e" stroke-width="{}" opacity="{}"/>"##, N(x), N(ty - fs * 0.33), N(b / 2.0 + fs * (0.5 + q * 1.8)), N(fs * (0.8 + q * 1.4)), N(fs * 0.16), N4(0.8 * (1.0 - q)));
            }
            w!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="#f7f2e4" opacity=".85"/>"##, N(x - b / 2.0 - fs * 0.25), N(ty - fs * 0.95), N(b + fs * 0.5), N(fs * 1.25), N(fs * 0.3));
            let mut t = String::new();
            match &forra {
                Some(f) => {
                    let mut g = String::new(); textrader(&mut g, &[f.clone()], usize::MAX, x, ty - fs * 0.5 * p, fs, true, false, "#2a2622");
                    w!(t, r##"<g opacity="{}">{g}</g>"##, N4(1.0 - p));
                    let mut n = String::new(); textrader(&mut n, &[nu.clone()], usize::MAX, x, ty + fs * 0.5 * (1.0 - p), fs, true, false, "#2a2622");
                    w!(t, r##"<g opacity="{}">{n}</g>"##, N4(p));
                }
                None => textrader(&mut t, &[nu.clone()], usize::MAX, x, ty, fs, true, false, "#2a2622"),
            }
            s.push_str(&t);
        }
    }
    s.push_str(DEL);
    // ---- partiklar ----
    let (mut vind, mut sten) = (String::new(), String::new()); let (mut regn, mut skum_d, mut mork, mut stank) = (String::new(), String::new(), String::new(), String::new());
    for p in &v.partiklar {
        let Some((x, y, sc)) = k.proj(p.pos) else { continue };
        match p.typ {
            VIND => { if let Some((x2, y2, _)) = k.proj(p.pos - p.vel * 0.11) { w!(vind, "M{} {}L{} {}", N(x), N(y), N(x2), N(y2)); } }
            KASTAD => { let r = (p.r * sc).max(1.5); w!(sten, "M{} {}l{r:.1} -{r:.1}l{r:.1} {:.1}l-{:.1} {r:.1}Z", N(x - r), N(y), r * 0.8, r * 0.6); }
            REGN => { if let Some((x2, y2, _)) = k.proj(p.pos - p.vel * 0.035) { w!(regn, "M{} {}L{} {}", N(x), N(y), N(x2), N(y2)); } }
            SKUM => { let r = (p.r * sc).max(1.0); w!(skum_d, "M{} {}a{r:.1} {r:.1} 0 1 0 .1 0", N(x - r), N(y)); }
            STANK => { let r = (p.r * sc).max(1.0); w!(stank, "M{} {}a{r:.1} {r:.1} 0 1 0 .1 0", N(x - r), N(y)); }
            _ => { let r = (p.r * sc * (0.6 + p.liv / p.max)).max(1.0); let o = (1.0 - p.liv / p.max) * 0.35; w!(mork, r##"<circle cx="{}" cy="{}" r="{}" fill="#120c10" opacity="{}"/>"##, N(x), N(y), N(r), N(o)); }
        }
    }
    s.push_str(&mork);
    if !skum_d.is_empty() { w!(s, r##"<path d="{skum_d}" fill="#f0f6f6" opacity=".85"/>"##); }
    if !stank.is_empty() { w!(s, r##"<path d="{stank}" fill="#dcebf2" stroke="#5a8aa8" stroke-width=".8"/>"##); }
    if !vind.is_empty() { w!(s, r##"<path d="{vind}" stroke="#f6f2e4" stroke-width="2" stroke-linecap="round" fill="none" opacity=".6"/>"##); }
    if !sten.is_empty() { w!(s, r##"<path d="{sten}" fill="#8a8378" stroke="{KONTUR}" stroke-width="1" stroke-linejoin="round"/>"##); }
    if !regn.is_empty() { w!(s, r##"<path d="{regn}" stroke="#c8d4dc" stroke-width="1.2" opacity=".55"/>"##); }
    effekt::framfor(&mut s, v, k, &lampor);
    if v.blixt > 0.0 && !gl_lage_pa() { w!(s, r##"<rect width="{}" height="{}" fill="#f4f8ff" opacity="{}"/>"##, N(w_), N(h_), N(v.blixt * 0.55)); }
    // drömmen när någon berättar om en person ur Skriften (src/referens.rs)
    if v.referens.oppen > 0.0 { if let Some(hu) = v.referens.vem.and_then(|i| crate::huvud_av(v, k, i)) { crate::referens::rita(&mut s, &v.referens, hu, w_, h_, v.tid); } } if !nast() { crate::referens::forvarm(&mut s); }
    s.push_str(LAGER);
    // ---- text ----
    let mut upptaget: Vec<(f32, f32, f32, f32)> = vec![];
    if let Some(r) = ruta { if let Some(b) = rita_textruta(&mut s, r, w_, h_) { upptaget.push(b); } }
    s.push_str(DEL); // egen del: bubblan skrivs bokstav för bokstav, och rutan ska inte göras om för varje (2026-12-23)
    if v.led_namn.len() > 1 { rita_ledband(&mut s, &v.led_namn, w_, h_); }
    for b in bubblor { rita_bubbla(&mut s, b, w_, h_); s.push_str(DEL); }
    if !nast() { crate::webgl::SVART.store(tona >= 1.0, std::sync::atomic::Ordering::Relaxed); }
    if tona > 0.0 { w!(s, r##"<rect width="{}" height="{}" fill="#000" opacity="{}"/>"##, N(w_), N(h_), N(tona.min(1.0))); }
    mat(4, &mut t_m);
    s
}
/// en dockscen: KLAD:s kuliss, figurerna och sakerna efter djup, och det som står framför
fn rita_dockscen(v: &Varld, k: &Kamera, bubblor: &[Bubbla], tona: f32) -> String {
    let mut s = String::with_capacity(120_000); if !nast() { cache_ny_bild(); poster_ny_bild(); } let dl = v.dockscen.as_ref().unwrap(); let (w_, h_) = (k.w, k.h);
    let u = k.f / (crate::docka::PXM * crate::docka::DJUP); let (ox, oy) = (w_ / 2.0 - 800.0 * u + k.skak.0, k.hor - crate::docka::HZ * u + k.skak.1); let e = u / crate::docka::SCEN_E;
    w!(s, r##"<rect width="{}" height="{}" fill="#1b1613"/>"##, N(w_), N(h_)); s.push_str(DEL);
    w!(s, r##"<g transform="matrix({e:.5} 0 0 {e:.5} {} {})">{}</g>"##, N(ox), N(oy), dl.bak); s.push_str(LAGER);
    enum D { A(usize), F(usize), S(usize) } let mut l: Vec<(f32, D)> = vec![];
    for (i, a) in v.aktorer.iter().enumerate() { if a.synlig { l.push((k.djup(a.pos), D::A(i))); } } for (i, f) in v.foremal.iter().enumerate() { if !crate::docka::i_handen(v, i) { l.push((k.djup(f.0), D::F(i))); } } for (i, f) in dl.saker.iter().enumerate() { l.push((k.djup(f.0) + 0.001, D::S(i))); }
    l.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, d) in &l { s.push_str(DEL); match d {
        D::A(i) => { if !(gl_lage_pa() && rita_aktor_gl(&mut s, v, k, *i)) { rita_aktor(&mut s, v, k, *i); } }
        D::F(i) => { let f = &v.foremal[*i]; if let Some((x, y, sc)) = k.proj(f.0) { crate::docka::rita_foremal(&mut s, f.1, x, y, sc); } }
        D::S(i) => { let f = &dl.saker[*i]; if let Some((x, y, sc)) = k.proj(f.0) { crate::docka::rita_sak(&mut s, &crate::docka::SAKER[f.1], x, y, sc / 100.0 * f.2, if f.3 { -1.0 } else { 1.0 }, f.4); } }
    } }
    s.push_str(DEL); if !dl.fram.is_empty() { w!(s, r##"<g transform="matrix({e:.5} 0 0 {e:.5} {} {})">{}</g>"##, N(ox), N(oy), dl.fram); } s.push_str(DEL);
    // den man styr: en liten pil över huvudet
    if let Some((x, y, sc)) = v.aktorer.iter().find(|a| a.namn == "Jesus" && a.synlig).and_then(|a| k.proj(v3(a.pos.x, a.pos.y + 2.05 * crate::utseende::langd(&a.ut), a.pos.z))) { let r = (0.13 * sc).clamp(4.0, 16.0); w!(s, r##"<path d="M{} {}L{} {}L{} {}Z" fill="#f2c14e" stroke="{KONTUR}" stroke-width="1.5" stroke-linejoin="round"/>"##, N(x - r), N(y - r * 1.2), N(x + r), N(y - r * 1.2), N(x), N(y)); }
    s.push_str(LAGER); for b in bubblor { rita_bubbla(&mut s, b, w_, h_); }
    if !nast() { crate::webgl::SVART.store(tona >= 1.0, std::sync::atomic::Ordering::Relaxed); } if tona > 0.0 { w!(s, r##"<rect width="{}" height="{}" fill="#000" opacity="{}"/>"##, N(w_), N(h_), N(tona.min(1.0))); }
    s
}
fn blanda_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> (f32, f32, f32) { (lerp(a.0 as f32, b.0 as f32, t), lerp(a.1 as f32, b.1 as f32, t), lerp(a.2 as f32, b.2 as f32, t)) }

/// konturens tjocklek i px för en skala (px per meter): växer långsamt med storleken (ingen extremt tjock kontur i närbild)
pub fn kontur(sc: f32) -> f32 { (0.9 + sc.sqrt() * 0.16).clamp(1.0, 3.4) }

pub fn rita_aktor(s: &mut String, v: &Varld, k: &Kamera, i: usize) {
    let a = &v.aktorer[i];
    let Some((x, y, sc)) = k.proj(a.pos) else { return };
    let y = y + crate::dop::djup(a) * sc;
    let lw = kontur(sc); crate::docka::satt_lage(v, i);
    // skugga på marken (ljuset från vänster: skuggan åt höger)
    if a.ombord.is_none() && !i_vatten(v.plats, a.pos.x, a.pos.z) && a.sjunker == 0.0 && !a.svavar && skuggkvar(v, a) > 0.05 {
        let gy = v.golv_y(a.pos.x, a.pos.z);
        // (2026-12-09) en egen del kring (0, 0), flyttad: samma skugga när figuren eller kameran rör sig (WebGL sparar formen)
        if let Some((gx, gy_, _)) = k.proj(v3(a.pos.x + 0.15, gy, a.pos.z)) { s.push_str(DEL); w!(s, r##"<ellipse cx="0" cy="0" rx="{}" ry="{}" fill="url(#kontakt)" transform="translate({} {})"/>"##, N(skuggbredd(v, a) * sc * skuggkvar(v, a)), N(0.13 * sc * skuggkvar(v, a)), N(gx), N(gy_)); s.push_str(DEL); }
    }
    if a.besatt > 0.05 { w!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="#1a0e14" opacity="{}"/>"##, N(x), N(y - 0.9 * sc), N(0.5 * sc), N(0.98 * sc), N(a.besatt * 0.18)); }
    let klipp = if a.sjunker > 0.0 { w!(s, r#"<g opacity="{}">"#, N((1.0 - a.sjunker / 3.0).max(0.0))); true } else { false };
    match a.slag {
        Slag::Svin => rigg::rita_svin(s, x, y, sc / 100.0, a.vand, a.fas * 2.0, a.vel.plan().len(), lw, a.ut.tunika),
        Slag::Person => {
            let pose = v.pose(i);
            let ans = Ansikte { mun: a.mun, blink: a.blink < 0.0, min: a.min, sover: a.sover || a.marke & 32 > 0, oga: a.oga };
            // under vändningen: smal men aldrig platt (minst 12 % bredd), sedan åt andra hållet
            let vv = if a.vand_vis.abs() < 0.12 { 0.12 * a.vand.signum() } else { a.vand_vis };
            // ritad kring (0, 0) och flyttad del för del: tunikan, manteln och huvudet blir samma form var figuren än står
            let mut t = String::new();
            rigg::rita_person(&mut t, &a.ut, &pose, 0.0, 0.0, sc * crate::utseende::langd(&a.ut) / 100.0, vv, &ans, slap_steg(a.slap), lw);
            flytta_delar(s, &t, x, y);
        }
    }
    if klipp { s.push_str("</g>"); }
    // tas upp (Apg 1:9 "en molnsky tog honom ur deras åsyn"): ett moln växer fram framför honom och täcker honom
    if a.stiger > 1.2 && a.namn == "Jesus" && !gl_lage_pa() {
        let tack = ((a.stiger - 1.2) / 2.5).min(1.0);
        let skala = 2.8 * sc / 400.0 * (0.6 + 0.4 * tack);
        let niva = niva_stabil(0xD0 << 32 | i as u64, 400.0 * skala);
        w!(s, r##"<use href="#pmoln3{niva}" opacity="{}" transform="translate({} {}) scale({:.4} {:.4})"/>"##, N(tack), N(x - 200.0 * skala), N(y - 0.9 * sc - 60.0 * skala), skala, skala * 0.8);
    }
}

/// ljuset från himlen: starkt bakom den det lyser på, svagt framför, så att figuren syns
fn rita_himmelsljus(s: &mut String, v: &Varld, k: &Kamera, mangd: f32) {
    if let Some((i, st, _)) = v.himmel { let a = &v.aktorer[i]; if let Some((x, y, sc)) = k.proj(a.pos) { s.push_str(DEL);
        for (b, o) in [(1.5f32, 0.16f32), (1.0, 0.2), (0.55, 0.24)] { w!(s, r##"<path d="M{} -20L{} -20L{} {}Q{} {} {} {}Z" fill="#fff6cf" opacity="{}"/>"##, N(x - b * sc * 0.45 + sc * 0.5), N(x + b * sc * 0.45 + sc * 0.5), N(x + b * sc), N(y), N(x), N(y + 0.3 * sc), N(x - b * sc), N(y), N4(o * st * mangd)); }
        s.push_str(DEL); } }
}
/// Det som texten i en handläst scen lägger till ovanpå figurerna: ljuset från himlen, tungorna av eld, korgen vid muren, plankan i vattnet, linneduken
fn rita_hander(s: &mut String, v: &Varld, k: &Kamera) {
    if !gl_lage_pa() { rita_himmelsljus(s, v, k, 0.3); }
    for (i, a) in v.aktorer.iter().enumerate().filter(|(_, a)| a.synlig && a.marke & (4 | 16 | 64 | 128) > 0) {
        let lang = crate::utseende::langd(&a.ut); let Some((x, y, sc)) = k.proj(a.pos) else { continue }; let lw = kontur(sc); s.push_str(DEL);
        if a.marke & 128 > 0 { // ansiktet strålar (2 Mos 34:29–35): skenet mjukt kring huvudet och korta strålar; under täckelset bara ett svagt sken
            let my = y - 1.6 * lang * sc * match a.klipp { crate::rigg::Klipp::SittaMark => 0.6, crate::rigg::Klipp::Knaboja => 0.76, _ => 1.0 }; let st = if a.marke & 256 > 0 { 0.35 } else { 1.0 }; let q = (sc / 4.0).round() * 4.0;
            if gl_lage_pa() { effekt::ansiktssken(s, x + 0.05 * sc * a.vand, my, sc, st); } else { for (r, o) in [(0.8f32, 0.16f32), (0.56, 0.24), (0.34, 0.34)] { w!(s, r##"<circle r="{}" fill="#fff4c4" opacity="{}" transform="translate({} {})"/>"##, N(r * q), N4(o * st), N(x + 0.05 * sc * a.vand), N(my)); s.push_str(DEL); } }
            if st == 1.0 { let mut d = String::new(); for j in 0..14 { let v = j as f32 / 14.0 * std::f32::consts::TAU + 0.12; let (r0, r1, b) = (0.3 * q, (if j % 2 == 0 { 0.95 } else { 0.7 }) * q, 0.05); w!(d, "M{} {}L{} {}L{} {}Z", N(r0 * (v - b).cos()), N(r0 * (v - b).sin()), N(r1 * v.cos()), N(r1 * v.sin()), N(r0 * (v + b).cos()), N(r0 * (v + b).sin())); }
                w!(s, r##"<path d="{d}" fill="#ffe07a" opacity="0.9" transform="translate({} {})"/>"##, N(x + 0.05 * sc * a.vand), N(my)); }
            s.push_str(DEL); }
        if a.marke & 4 > 0 { // en liten låga som fladdrar strax över huvudet
            let t = (v.tid * 10.0).floor() / 10.0 + i as f32 * 1.7; let topp = y - 1.86 * lang * sc * if matches!(a.klipp, crate::rigg::Klipp::SittaMark) { 0.62 } else if matches!(a.klipp, crate::rigg::Klipp::Knaboja) { 0.78 } else { 1.0 }; let (b, h, d) = (0.075 * sc, (0.26 + 0.05 * (t * 5.0).sin()) * sc, 0.03 * sc * (t * 7.0).sin());
            if gl_lage_pa() { effekt::tunga(s, v, k, x, topp, sc, i); continue; } for (f, m) in [("#f08a24", 1.0f32), ("#ffd75e", 0.62), ("#fff6d8", 0.3)] { w!(s, r##"<path d="M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}Z" fill="{f}"/>"##, N(x), N(topp), N(x - b * 1.7 * m), N(topp - h * 0.1 * m), N(x - b * 0.8 * m), N(topp - h * 0.55 * m), N(x + d * m), N(topp - h * m), N(x + b * 0.9 * m), N(topp - h * 0.5 * m), N(x + b * 1.7 * m), N(topp - h * 0.1 * m), N(x), N(topp)); } }
        if a.marke & 16 > 0 { // korgen till midjan och repen upp över muren
            let (b, h) = (0.42 * sc, 0.8 * sc); for r in [-0.92f32, 0.92] { w!(s, r##"<path d="M{} {}L{} -20" stroke="#6a5232" stroke-width="{}" fill="none"/>"##, N(x + b * r), N(y - h), N(x + b * r * 0.5), N(0.035 * sc)); }
            w!(s, r##"<path d="M{} {}L{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z" fill="#b98a4c" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(x - b), N(y - h), N(x - b * 0.8), N(y), N(x), N(y + 0.1 * sc), N(x + b * 0.8), N(y), N(x + b), N(y - h), N(x), N(y - h + 0.12 * sc), N(x - b), N(y - h), N(lw));
            let mut d = String::new(); for j in 1..5 { let f = j as f32 / 5.0; let q = b * (1.0 - 0.2 * f); let yy = y - h * (1.0 - f); w!(d, "M{} {}Q{} {} {} {}", N(x - q), N(yy), N(x), N(yy + 0.11 * sc), N(x + q), N(yy)); } for j in -3i32..=3 { let q = j as f32 / 3.6; w!(d, "M{} {}L{} {}", N(x + b * q), N(y - h + 0.06 * sc), N(x + b * 0.8 * q), N(y + 0.05 * sc)); }
            w!(s, r##"<path d="{d}" stroke="#7e5a2c" stroke-width="{}" fill="none"/>"##, N(lw * 0.8)); }
        if a.marke & 64 > 0 && a.under > 0.3 { w!(s, r##"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="#9a6e40" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(x - 0.8 * sc), N(y - 0.06 * sc), N(x + 0.8 * sc), N(y - 0.12 * sc), N(x + 0.84 * sc), N(y), N(x - 0.76 * sc), N(y + 0.06 * sc), N(lw)); }
        s.push_str(DEL);
    }
    if let Some((t, ned, p)) = v.duk { let u = (t / 4.0).min(1.0); let u = u * u * (3.0 - 2.0 * u); let hojd = 1.0 + 9.0 * if ned { 1.0 - u } else { u };
        if let Some((x, y, sc)) = k.proj(v3(p.x, hojd, p.z)) { let (b, lw) = (1.55 * sc, kontur(sc)); s.push_str(DEL);
            // repen från himlen till de fyra hörnen, dukens bakre kant, djuren, den främre kanten
            for r in [-1.0f32, -0.62, 0.62, 1.0] { w!(s, r##"<path d="M{} {}L{} -20" stroke="#cfc6ae" stroke-width="{}" fill="none"/>"##, N(x + b * r), N(y - if r.abs() < 0.9 { 0.95 } else { 0.7 } * sc), N(x + b * r * 0.35), N(0.03 * sc)); }
            w!(s, r##"<path d="M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z" fill="#d9d0ba" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(x - b * 0.62), N(y - 0.95 * sc), N(x), N(y - 0.45 * sc), N(x + b * 0.62), N(y - 0.95 * sc), N(x + b), N(y - 0.7 * sc), N(x), N(y + 0.3 * sc), N(x - b), N(y - 0.7 * sc), N(lw));
            s.push_str(DEL);
            for (id, dx, dy, st, vd) in [("camel", -0.35f32, 0.0f32, 0.62f32, 1.0f32), ("pig", 0.5, -0.02, 0.75, -1.0), ("lion", 0.12, 0.1, 0.62, 1.0), ("hare", -0.62, -0.28, 0.9, 1.0), ("eagle", 0.8, -0.42, 0.8, -1.0), ("serpent", 0.3, 0.02, 0.9, -1.0), ("lizard", -0.12, 0.02, 0.9, 1.0), ("raven", -0.8, -0.55, 0.9, 1.0)] { crate::docka::rita_djur_still(s, id, x + dx * b, y - (0.12 - dy * 0.6) * sc, sc / 100.0 * st * 0.62, vd, v.tid); }
            s.push_str(DEL);
            w!(s, r##"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="#f3eddc" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(x - b), N(y - 0.7 * sc), N(x), N(y + 0.28 * sc), N(x + b), N(y - 0.7 * sc), N(x), N(y + 1.15 * sc), N(x - b), N(y - 0.7 * sc), N(lw)); s.push_str(DEL); } }
}

/// Båten i tre delar så att de ombord sitter i den: 0 = insidan, 1 = mast, 2 = sidan närmast kameran
pub fn rita_bat(s: &mut String, v: &Varld, k: &Kamera, i: usize, del: u8) {
    let b = &v.batar[i]; if b.skepp > 0 { return rita_skepp(s, k, b, del); }
    let (sn, cs) = b.roll.to_radians().sin_cos();
    let p = |u: f32, y: f32, zz: f32| -> V3 { v3(b.pos.x + u * cs - y * sn, b.pos.y + y * cs + u * sn, b.pos.z + zz) };
    let n = 12;
    let lw = k.proj(b.pos).map(|q| kontur(q.2)).unwrap_or(1.5);
    let reling = |u: f32| { let t = 2.0 * u / b.langd; 0.85 * (1.0 + 0.3 * t * t) };
    let smal = |u: f32| { let t = 2.0 * u / b.langd; (1.0 - t * t).max(0.0).sqrt() };
    let mut pts = |f: &dyn Fn(f32) -> V3, bak: bool| -> String {
        let mut d = String::new();
        for j in 0..=n { let jj = if bak { n - j } else { j }; let u = -b.langd / 2.0 + b.langd * jj as f32 / n as f32; if let Some((x, y, _)) = k.proj(f(u)) { w!(d, "{}{} {}", if d.is_empty() { 'M' } else { 'L' }, N(x), N(y)); } }
        d
    };
    match del {
        0 => {
            let a = pts(&|u| p(u, reling(u), -b.bredd / 2.0 * smal(u)), false);
            let c = pts(&|u| p(u, reling(u), b.bredd / 2.0 * smal(u)), true);
            w!(s, r##"<path d="{a}{}Z" fill="#5a3a22" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, c.replacen('M', "L", 1), N(lw));
            let golv = pts(&|u| p(u, 0.3, b.bredd * 0.1 * smal(u)), false);
            w!(s, r##"<path d="{golv}" stroke="#7a5432" stroke-width="{}" fill="none"/>"##, N(lw * 1.6));
        }
        1 => {
            if !b.liten || true {
                let h = if b.liten { 4.0 } else { 6.2 };
                if let (Some(f), Some(t)) = (k.proj(p(b.langd * 0.12, 0.3, 0.0)), k.proj(p(b.langd * 0.12, h, 0.0))) {
                    w!(s, r##"<path d="M{} {}L{} {}" stroke="#4a3020" stroke-width="{}" stroke-linecap="round"/>"##, N(f.0), N(f.1), N(t.0), N(t.1), N(lw * 2.2));
                    if let (Some(r0), Some(r1)) = (k.proj(p(b.langd * 0.12 - h * 0.45, h * 0.86, 0.0)), k.proj(p(b.langd * 0.12 + h * 0.45, h * 0.94, 0.0))) {
                        w!(s, r##"<path d="M{} {}L{} {}" stroke="#e8dcc0" stroke-width="{}" stroke-linecap="round"/><path d="M{} {}L{} {}" stroke="{KONTUR}" stroke-width="{}" stroke-linecap="round" opacity=".5"/>"##, N(r0.0), N(r0.1), N(r1.0), N(r1.1), N(lw * 4.0), N(r0.0), N(r0.1), N(r1.0), N(r1.1), N(lw));
                    }
                }
            }
        }
        _ => {
            let top = pts(&|u| p(u, reling(u), b.bredd / 2.0 * smal(u)), false);
            let bot = pts(&|u| p(u, -0.05, b.bredd / 2.0 * smal(u) * 0.8), true);
            w!(s, r##"<path d="{top}{}Z" fill="#8a5a34" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, bot.replacen('M', "L", 1), N(lw));
            // målad som penselns motiv: skugga längs nedre bordgångarna (bort från himlens ljus), en ljus övre bordgång,
            // bordgångarnas linjer emellan – byggda ur båtens egna punkter, så de följer rullningen
            let nedre = pts(&|u| p(u, reling(u) * 0.38, b.bredd / 2.0 * smal(u) * 0.9), false);
            w!(s, r##"<path d="{nedre}{}Z" fill="#6a4226"/>"##, bot.replacen('M', "L", 1));
            let ovre_a = pts(&|u| p(u, reling(u) - 0.07, b.bredd / 2.0 * smal(u)), false);
            let ovre_b = pts(&|u| p(u, reling(u) * 0.78, b.bredd / 2.0 * smal(u) * 0.98), true);
            w!(s, r##"<path d="{ovre_a}{}Z" fill="#9a663c"/>"##, ovre_b.replacen('M', "L", 1));
            let mut plankor = String::new();
            for f in [0.78f32, 0.58, 0.38] { plankor.push_str(&pts(&|u| p(u, reling(u) * f, b.bredd / 2.0 * smal(u) * (0.9 + f * 0.1)), false)); }
            w!(s, r##"<path d="{plankor}" stroke="#4e321c" stroke-width="{}" fill="none"/>"##, N(lw * 0.7));
            let list = pts(&|u| p(u, reling(u) - 0.06, b.bredd / 2.0 * smal(u)), false);
            w!(s, r##"<path d="{list}" stroke="#b07a48" stroke-width="{}" fill="none"/>"##, N(lw * 1.2));
        }
    }
}

/// Handelsskeppet (Apg 27): högt skrov med däck, akterns svanhals till vänster, mast med råsegel och ett litet försegel. Samma tre delar som båten.
fn rita_skepp(s: &mut String, k: &Kamera, b: &Bat, del: u8) {
    let (sn, cs) = b.roll.to_radians().sin_cos(); let p = |u: f32, y: f32, zz: f32| -> V3 { v3(b.pos.x + u * cs - y * sn, b.pos.y + y * cs + u * sn, b.pos.z + zz) };
    let lw = k.proj(b.pos).map(|q| kontur(q.2)).unwrap_or(1.5); let l = b.langd; let u0 = if b.skepp == 3 { -l * 0.2 } else { -l / 2.0 };
    let reling = |u: f32| { let t = 2.0 * u / l; 2.15 + 0.95 * t * t * t.abs() }; let smal = |u: f32| { let t = 2.0 * u / l; (1.0 - t.powi(4)).max(0.0).sqrt() };
    let n = 18; let linje = |f: &dyn Fn(f32) -> V3, bak: bool, forst: bool| -> String { let mut d = String::new(); for j in 0..=n { let jj = if bak { n - j } else { j }; let u = u0 + (l / 2.0 - u0) * jj as f32 / n as f32; if let Some((x, y, _)) = k.proj(f(u)) { w!(d, "{}{} {}", if d.is_empty() && forst { 'M' } else { 'L' }, N(x), N(y)); } } d };
    let punkt = |q: V3| k.proj(q).map(|t| (N(t.0), N(t.1))); let yta = |s: &mut String, pts: &[V3], f: &str, kant: f32| { let mut d = String::new(); for q in pts { if let Some((x, y)) = punkt(*q) { w!(d, "{}{} {}", if d.is_empty() { 'M' } else { 'L' }, x, y); } } w!(s, r##"<path d="{d}Z" fill="{f}" stroke="{}" stroke-width="{}" stroke-linejoin="round"/>"##, if kant > 0.0 { KONTUR } else { f }, N(kant.max(0.3))); };
    match del {
        0 => {
            if b.skepp != 3 { let h = [(-0.47, 2.9), (-0.535, 4.0), (-0.53, 4.9), (-0.49, 5.2), (-0.47, 5.0), (-0.495, 4.75), (-0.5, 4.0), (-0.43, 2.7)]; yta(s, &h.map(|(u, y)| p(u * l, y, 0.0)), "#7a4e2c", lw); }
            let (a, c) = (linje(&|u| p(u, reling(u), -b.bredd / 2.0 * smal(u)), false, true), linje(&|u| p(u, 1.45, -b.bredd / 2.0 * smal(u)), true, false)); w!(s, r##"<path d="{a}{c}Z" fill="#5a3a22" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(lw));
            let (a, c) = (linje(&|u| p(u, 1.45, -b.bredd / 2.0 * smal(u)), false, true), linje(&|u| p(u, 1.45, b.bredd / 2.0 * smal(u)), true, false)); w!(s, r##"<path d="{a}{c}Z" fill="#94683e"/>"##);
            let mut d = String::new(); for f in [-0.6f32, -0.2, 0.2, 0.6] { d.push_str(&linje(&|u| p(u, 1.46, b.bredd / 2.0 * smal(u) * f), false, true)); } w!(s, r##"<path d="{d}" stroke="#6e4a2a" stroke-width="{}" fill="none"/>"##, N(lw * 0.7));
        }
        1 => {
            let m = l * 0.13; let (fot, topp, ra) = (1.45, 11.5, 10.4);
            yta(s, &[p(m - 0.16, fot, -0.5), p(m + 0.16, fot, -0.5), p(m + 0.1, topp, -0.5), p(m - 0.1, topp, -0.5)], "#5e4026", lw);
            let mut d = String::new(); for u in [-0.42 * l, 0.44 * l] { if u < u0 { continue; } if let (Some(a), Some(c)) = (punkt(p(m, topp - 0.2, -0.5)), punkt(p(u, reling(u), -0.4))) { w!(d, "M{} {}L{} {}", a.0, a.1, c.0, c.1); } } w!(s, r##"<path d="{d}" stroke="#4a3a2a" stroke-width="{}" fill="none"/>"##, N(lw * 0.8));
            let bred = 5.6; if b.skepp == 1 { // det stora råseglet buktar för vinden, bakom dem på däcket
                let mut q = vec![p(m - bred, ra, -0.6)]; for j in 0..=8 { let t = j as f32 / 8.0; q.push(p(m - bred + 2.0 * bred * t, ra, -0.6)); } for j in (0..=8).rev() { let t = j as f32 / 8.0; q.push(p(m - bred * 0.94 + 1.88 * bred * t + 0.5, 5.0 - (t * 3.14).sin() * 0.55, -0.6)); } yta(s, &q, "#e9dfc4", lw);
                for j in 1..5 { let x = m - bred + 2.0 * bred * j as f32 / 5.0; yta(s, &[p(x - 0.03, ra, -0.6), p(x + 0.03, ra, -0.6), p(x * 0.97 + 0.5, 4.75, -0.6)], "#c6b996", 0.0); }
            } else { let y = if b.skepp == 2 { 2.4 } else { ra }; let mut q = vec![]; for j in 0..=8 { let t = j as f32 / 8.0; q.push(p(m - bred + 2.0 * bred * t, y + 0.12, -0.6)); } for j in (0..=8).rev() { let t = j as f32 / 8.0; q.push(p(m - bred + 2.0 * bred * t, y - 0.35 - 0.12 * (t * 25.0).sin().abs(), -0.6)); } yta(s, &q, "#e0d5b8", lw); }
            let y = if b.skepp == 2 { 2.6 } else { ra + 0.1 }; yta(s, &[p(m - bred - 0.3, y, -0.6), p(m + bred + 0.3, y, -0.6), p(m + bred + 0.3, y + 0.16, -0.6), p(m - bred - 0.3, y + 0.16, -0.6)], "#5e4026", lw * 0.8);
            // förmasten med det lilla seglet, det enda som sätts i 27:40
            yta(s, &[p(l * 0.41, 2.4, 0.0), p(l * 0.425, 2.4, 0.0), p(l * 0.52, 5.6, 0.0), p(l * 0.51, 5.6, 0.0)], "#5e4026", lw * 0.8); if b.skepp != 2 { yta(s, &[p(l * 0.43, 5.3, 0.1), p(l * 0.56, 5.2, 0.1), p(l * 0.55, 3.5, 0.1), p(l * 0.45, 3.4, 0.1)], "#e9dfc4", lw); }
        }
        _ => {
            let (a, c) = (linje(&|u| p(u, reling(u), b.bredd / 2.0 * smal(u)), false, true), linje(&|u| p(u * 0.93, -0.3, b.bredd / 2.0 * smal(u) * 0.8), true, false));
            // den brutna aktern: splittrade bordläggningsplankor
            let brott = if b.skepp == 3 { let mut d = String::new(); for (j, y) in [-0.2f32, 0.4, 0.8, 1.2, 1.6, 2.0].iter().enumerate() { if let Some((x, y)) = punkt(p(u0 + if j % 2 == 0 { -1.3 } else { 0.5 }, *y, b.bredd / 2.0)) { w!(d, "L{} {}", x, y); } } d } else { String::new() };
            w!(s, r##"<path d="{a}{c}{brott}Z" fill="#8a5a34" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(lw * 1.2));
            let (m, e) = (linje(&|u| p(u, reling(u) * 0.45, b.bredd / 2.0 * smal(u) * 0.95), false, true), linje(&|u| p(u * 0.93, -0.3, b.bredd / 2.0 * smal(u) * 0.8), true, false)); w!(s, r##"<path d="{m}{e}Z" fill="#6a4226"/>"##);
            let mut d = String::new(); for f in [0.88f32, 0.74, 0.6, 0.45, 0.3] { d.push_str(&linje(&|u| p(u, reling(u) * f, b.bredd / 2.0 * smal(u) * (0.9 + f * 0.1)), false, true)); } w!(s, r##"<path d="{d}" stroke="#4e321c" stroke-width="{}" fill="none"/>"##, N(lw * 0.8));
            let list = linje(&|u| p(u, reling(u) - 0.05, b.bredd / 2.0 * smal(u)), false, true); w!(s, r##"<path d="{list}" stroke="#b98452" stroke-width="{}" fill="none"/>"##, N(lw * 2.2));
            // styråran
            if b.skepp != 3 { yta(s, &[p(-l * 0.40, 2.7, b.bredd * 0.4), p(-l * 0.39, 2.7, b.bredd * 0.4), p(-l * 0.425, 0.3, b.bredd * 0.5), p(-l * 0.43, -0.6, b.bredd * 0.5), p(-l * 0.47, -0.6, b.bredd * 0.5), p(-l * 0.445, 0.4, b.bredd * 0.5)], "#6e4a2a", lw); }
        }
    }
}


// ---------------- text (bibeltexten: bokstavskonturer, ryms alltid) ----------------
/// textstorleken (2026-12-15, C4: "när det passar hade det varit bra om texten kunde vara större … en inställning"):
/// 1.0 normal, 1.3 stor, 1.6 störst – versrutan och pratbubblorna, i bildpunkter efter fönstrets storlek. En inställning
/// för hela sidan (spelaren väljer den), därför här och inte per värld.
static TEXTSKALA: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x3f80_0000);
pub fn satt_textskala(f: f32) { TEXTSKALA.store(f.clamp(0.8, 2.0).to_bits(), std::sync::atomic::Ordering::Relaxed); }
pub fn textskala() -> f32 { f32::from_bits(TEXTSKALA.load(std::sync::atomic::Ordering::Relaxed)) }
fn rader_som_ryms(text: &str, maxb: f32, maxh: f32, fs0: f32) -> (Vec<String>, f32) {
    let mut fs = fs0;
    loop {
        let r = serieverk::text::radbryt(text, fs, maxb);
        let bredast = r.iter().map(|x| serieverk::text::bredd(x, fs)).fold(0.0, f32::max);
        if (bredast <= maxb && r.len() as f32 * fs * 1.2 <= maxh) || fs < 7.0 { return (r, fs); }
        fs *= 0.93;
    }
}
/// en rad text mitt på x, med foten på y
pub fn text_mitt(s: &mut String, t: &str, x: f32, y: f32, fs: f32, farg: &str) { textrader(s, &[t.to_string()], usize::MAX, x, y, fs, true, false, farg); }
fn textrader(s: &mut String, rader: &[String], visat: usize, x: f32, y0: f32, fs: f32, mitten: bool, kursiv: bool, farg: &str) {
    let mut kvar = visat;
    w!(s, r#"<g fill="{farg}">"#);
    for (i, r) in rader.iter().enumerate() {
        if kvar == 0 { break; }
        let n = r.chars().count();
        let del: String = r.chars().take(kvar).collect();
        kvar = kvar.saturating_sub(n + 1);
        let bx = if mitten { x - serieverk::text::bredd(r, fs) / 2.0 } else { x };
        if let Some(g) = serieverk::text::kontur_rad(&del, bx, y0 + i as f32 * fs * 1.2, fs, false, kursiv) { s.push_str(&g); }
    }
    s.push_str("</g>");
}
/// den som tas upp (H::Upptas) lämnar marken: skuggan krymper och är borta tre meter upp (inte evangelierna)
fn skuggkvar(v: &Varld, a: &Aktor) -> f32 { if v.generellt && a.stiger > 0.0 { (1.0 - (a.pos.y - v.golv_y(a.pos.x, a.pos.z)) / 3.0).clamp(0.0, 1.0) } else { 1.0 } }
/// skuggans halva bredd i meter: längs hela kroppen när man ligger (inte evangelierna)
fn skuggbredd(v: &Varld, a: &Aktor) -> f32 { if v.generellt && matches!(a.klipp, rigg::Klipp::Ligga | rigg::Klipp::Sova | rigg::Klipp::LiggaMage) { 0.95 } else { 0.5 } }
/// textrutans plats och mått utan att rita den (bubblornas placering)
pub fn textruta_matt(text: &str, w: f32, h: f32) -> (f32, f32, f32, f32) { thread_local! { static M: std::cell::RefCell<(String, f32, f32, (f32, f32, f32, f32))> = Default::default(); } if text.is_empty() { return (10.0, 10.0, 0.0, 0.0); }
    M.with(|m| { let mut m = m.borrow_mut(); let ts = textskala(); if m.0 != text || m.1 != w * ts || m.2 != h { let (r, fs) = rader_som_ryms(text, (w * 0.62 * ts.sqrt()).min(w * 0.9), (h * 0.3 * ts).min(h * 0.5), (w * 0.021).clamp(13.0, 22.0) * ts); let tw = r.iter().map(|x| serieverk::text::bredd(x, fs)).fold(0.0, f32::max); *m = (text.to_string(), w * ts, h, (10.0, 10.0, tw + fs * 1.4, r.len() as f32 * fs * 1.2 + fs * 0.8)); } m.3 }) }
/// namnskylten (2026-12-23, inte evangelierna): när personen först syns i scenen, när hen talar och när namnet byts – annars inte
fn skylt_syns(v: &Varld, a: &Aktor) -> bool { !v.generellt || a.talar || a.sedd >= 0.0 && v.tid - a.sedd < 4.5 || a.talade > 0.0 && v.tid - a.talade < 1.5 || v.skyltar.get(&a.namn).map_or(false, |s| (0.0..5.0).contains(&(v.tid - s.byt_t))) }
fn rita_textruta(s: &mut String, r: &Textruta, w: f32, h: f32) -> Option<(f32, f32, f32, f32)> {
    if r.text.is_empty() { return None; }
    // större text får mer av bilden: bredare och högre ruta, men aldrig mer än 90 % av bredden och halva höjden
    let ts = textskala();
    let fs0 = (w * 0.021).clamp(13.0, 22.0) * ts;
    let (rader, fs) = rader_som_ryms(&r.text, (w * 0.62 * ts.sqrt()).min(w * 0.9), (h * 0.3 * ts).min(h * 0.5), fs0);
    let tw = rader.iter().map(|x| serieverk::text::bredd(x, fs)).fold(0.0, f32::max);
    let (bw, bh) = (tw + fs * 1.4, rader.len() as f32 * fs * 1.2 + fs * 0.8);
    // 2026-12-16 ("återgå till samma layout på versrutan"): den gamla rutan – ljus, en mörk kontur, Comic Neue kursiv
    w!(s, r##"<rect x="10" y="10" width="{}" height="{}" fill="#fbf1c7" stroke="{KONTUR}" stroke-width="2.4"/>"##, N(bw), N(bh));
    textrader(s, &rader, r.visat, 10.0 + fs * 0.7, 10.0 + fs * 0.4 + fs * 0.95, fs, false, true, KONTUR);
    Some((10.0, 10.0, bw, bh))
}
/// Släktledens band längst ner (2026-12-15): hela kedjan i textens ordning, "Abraham – Isak – …"; blir den för lång
/// syns slutet, med "..." först (bara tecken som finns i glyferna: › och … saknas, då ritas raden inte alls)
fn rita_ledband(s: &mut String, namn: &[String], w: f32, h: f32) {
    let fs = (w * 0.016).clamp(11.0, 18.0);
    let mut fran = 0;
    // 2026-12-15: "lägg till en not om att det INTE är med i Bibeln … visa tydligt": mörkt band, ljus kursiv och en etikett
    // först – aldrig samma utseende som bibeltexten (pergament, rak stil)
    let etikett = "Släktleden – inte bibeltext:";
    let ew = serieverk::text::bredd(etikett, fs) + fs * 0.8;
    let rad = |f: usize| -> String { let r = namn[f..].join(" – "); if f > 0 { format!("... – {r}") } else { r } };
    while fran + 1 < namn.len() && serieverk::text::bredd(&rad(fran), fs) > w - ew - fs * 2.0 { fran += 1; }
    let text = rad(fran);
    let bh = fs * 1.8;
    w!(s, r##"<rect x="0" y="{}" width="{}" height="{}" fill="#1d1712" fill-opacity="0.82"/>"##, N(h - bh), N(w), N(bh));
    textrader(s, &[etikett.to_string()], usize::MAX, fs * 0.8, h - bh + fs * 1.22, fs, false, false, "#c8a050");
    textrader(s, &[text], usize::MAX, fs * 0.8 + ew, h - bh + fs * 1.22, fs, false, true, "#efe4cc");
}
/// Bubblans storlek (för placeringen): (bredd, höjd, rader, fs)
pub fn bubbla_matt(text: &str, w: f32, h: f32) -> (f32, f32, Vec<String>, f32) {
    let ts = textskala();
    let fs0 = (w * 0.02).clamp(13.0, 21.0) * ts;
    let (rader, fs) = rader_som_ryms(text, (w * 0.34).min(380.0) * ts.sqrt(), (h * 0.34 * ts).min(h * 0.5), fs0);
    let tw = rader.iter().map(|x| serieverk::text::bredd(x, fs)).fold(0.0, f32::max);
    (tw + fs * 1.8, rader.len() as f32 * fs * 1.2 + fs * 1.0, rader, fs)
}
fn rita_bubbla(s: &mut String, b: &Bubbla, w: f32, h: f32) {
    let (bw, bh, rader, fs) = bubbla_matt(&b.text, w, h);
    let (x, y) = (b.lage.0.clamp(4.0, w - bw - 4.0), b.lage.1.clamp(4.0, h - bh - 4.0));
    let (cx, cy) = (x + bw / 2.0, y + bh / 2.0);
    let (hx, hy, hr) = b.huvud.unwrap_or((cx, y - 1.0, 0.0));
    // svansen: från bubblans kant mot munnen, slutar vid huvudets kant
    let (dx, dy) = (hx - cx, hy - cy); let l = (dx * dx + dy * dy).sqrt().max(1.0);
    let (tx, ty) = (hx - dx / l * hr * 1.1, hy - dy / l * hr * 1.1);
    let (sx, sy) = (cx + dx / l * (bw * 0.3).min(l), cy + dy / l * (bh * 0.35).min(l));
    let (nx, ny) = (-dy / l * fs * 0.7, dx / l * fs * 0.7);
    let (fyll, linje, text) = if b.mork { ("#2a2228", "#0c080a", "#f4eef0") } else if b.himmel { ("#fff7dc", "#c9a440", KONTUR) } else { ("#ffffff", KONTUR, KONTUR) };
    // strålar från rutans överkant: rösten kommer ovanifrån, ingen kropp
    if b.himmel { for i in 0..5 { let sx = x + bw * (0.1 + 0.2 * i as f32); w!(s, r##"<path d="M{} {}L{} {}" stroke="#e8c860" stroke-width="{}" stroke-linecap="round" opacity=".8"/>"##, N(sx), N(y - 3.0), N(sx + (i as f32 - 2.0) * fs * 0.4), N((y - fs * 1.6).max(0.0)), N(fs * 0.18)); } }
    let svans = if b.huvud.is_none() { String::new() } else { format!("M{} {}L{} {}L{} {}Z", N(sx - nx), N(sy - ny), N(tx), N(ty), N(sx + nx), N(sy + ny)) };
    let kropp = if b.rop && !b.mork {
        // ropbubblan: vit, med korta taggar runt om (seriernas skrik) – lugna repliker har den runda bubblan
        let mut d = String::new(); let n = 28;
        for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU; let r = if i % 2 == 0 { 1.0 } else { 0.9 }; w!(d, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(cx + a.cos() * bw * 0.6 * r), N(cy + a.sin() * bh * 0.66 * r)); }
        d + "Z"
    } else if b.mork {
        // taggig bubbla för de onda andarnas röst
        let mut d = String::new(); let n = 18;
        for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU; let r = if i % 2 == 0 { 1.0 } else { 0.86 }; w!(d, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(cx + a.cos() * bw * 0.56 * r), N(cy + a.sin() * bh * 0.62 * r)); }
        d + "Z"
    } else { format!("M{} {}h{}a{r} {r} 0 0 1 {r} {r}v{}a{r} {r} 0 0 1 -{r} {r}h-{}a{r} {r} 0 0 1 -{r} -{r}v-{}a{r} {r} 0 0 1 {r} -{r}Z", N(x + fs), N(y), N(bw - 2.0 * fs), N(bh - 2.0 * fs), N(bw - 2.0 * fs), N(bh - 2.0 * fs), r = N(fs)) };
    w!(s, r#"<g><path d="{kropp}" stroke="{linje}" stroke-width="5" fill="{linje}"/><path d="{svans}" stroke="{linje}" stroke-width="5" fill="{linje}" stroke-linejoin="round"/><path d="{kropp}" fill="{fyll}"/><path d="{svans}" fill="{fyll}"/>"#);
    textrader(s, &rader, b.visat, cx, y + fs * 0.5 + fs * 0.95, fs, true, false, text);
    s.push_str("</g>");
}

/// (2026-12-14) Förvärmning: första bilden med en ny bana skriver varje KLAD-motiv (alla fyra varianter) i de storlekar
/// det kommer att ritas i (sin skala ×½, ×1, ×2), märkt "<!--v-->". WebGL styckar och laddar upp dem direkt, ritar dem inte,
/// och håller dem kvar hela banan – så att inget tungt behöver göras när man går (ett hus ≈ 500 kB, 20 ms att stycka).
fn forvarm(s: &mut String, k: &Kamera, kuliss: &[(&'static str, f32, f32, f32)]) {
    if nast() { return; }
    thread_local! { static SIST: std::cell::Cell<(usize, usize)> = const { std::cell::Cell::new((0, 0)) }; }
    let id = (kuliss.as_ptr() as usize, kuliss.len());
    if kuliss.is_empty() || SIST.with(|c| c.get()) == id { return; }
    SIST.with(|c| c.set(id));
    let mut sett = std::collections::HashSet::new();
    for &(sort, x, z, st) in kuliss {
        let Some(namn) = sort.strip_prefix("klad:") else { continue };
        let Some((_, _, sc)) = k.proj(v3(x, 0.0, z)) else { continue };
        let skala = sc / 100.0 * st;
        for f in [0.5f32, 1.0, 2.0] { let oktav = (skala * f).log2().floor() as i32;
            // samma versioner som rita_sak kan välja inom skalaoktaven: den vid oktavens nedre och den vid dess övre kant
            // (en skalaoktav kan spänna över två detaljnivåer – annars byggs en ny när man går, ~4 ms)
            for variant in 0..4 { for kant in [1.0f32, 1.999] { let id = klad_symbol(namn, variant, 2f32.powi(oktav) * kant); if !sett.insert((id.clone(), oktav)) { continue; }
                s.push_str(DEL); w!(s, r##"<!--v--><use href="#{id}" transform="scale({})"/>"##, N4(2f32.powi(oktav) * 1.4)); } } }
    }
    s.push_str(DEL);
}

/// Kullning av saker utanför bilden (av bara för provet dev/kullning.rs: bilden ska bli exakt densamma med och utan).
static KULLA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
pub fn kullning(pa: bool) { KULLA.store(pa, std::sync::atomic::Ordering::Relaxed); }
/// verkliga bildpunkter per enhet i bildens 1280 (dukens bredd / 1280 – sidan sätter den när duken ändras; nativt 2,0,
/// en Retina-skärm i helskärm, så att proven inte ser för lätta ut)
static PIXLAR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x4000_0000);
pub fn satt_pixlar(f: f32) { if f.is_finite() && f > 0.0 { PIXLAR.store(f.to_bits(), std::sync::atomic::Ordering::Relaxed); } }
/// skärmens täthet i hela fördubblingar (1 = Retina i fullt fönster): formernas kanter räknas i skärmens bildpunkter, inte i bildens enheter
pub fn pixsteg() -> i32 { pixlar().max(1.0).log2().ceil().min(3.0) as i32 }
fn pixlar() -> f32 { f32::from_bits(PIXLAR.load(std::sync::atomic::Ordering::Relaxed)) }
static LOD_PA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// prov: detaljnivåerna av (originalen överallt) – synprovet jämför banans bild med och utan
pub fn detaljniva(pa: bool) { LOD_PA.store(pa, std::sync::atomic::Ordering::Relaxed); }
/// Detaljnivå (2026-12-15, generellt för alla motiv i KLAD-formatet): symbolen för ett motiv som är `skala` stort i bilden –
/// den lätta versionen för oktaven av dess verkliga bredd på skärmen (gen/lod.rs: bevisad i oktavens övre storlek, medel-ΔE
/// under den minsta märkbara skillnaden och inga fläckar), annars originalet (större än 1024 bildpunkter, eller ingen version).
fn klad_symbol(namn: &str, variant: usize, skala: f32) -> String {
    if !LOD_PA.load(std::sync::atomic::Ordering::Relaxed) { return format!("k{namn}{variant}"); }
    static LOD: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    let lod = LOD.get_or_init(|| crate::pensel::drag::packa_upp(crate::KLAD_LOD).into_iter().map(|m| m.namn).collect());
    let bredd = 2.0 * klad_halv(namn) * skala * pixlar();
    let o = bredd.max(1.0).log2().floor() as i32;
    if o < 10 { let id = format!("k{namn}{variant}o{}", o.max(5)); if lod.contains(&id) { return id; } }
    format!("k{namn}{variant}")
}
/// KLAD-motivens verkliga bredd åt sidorna (största av varianterna), uppmätt ur penseldragen en gång
fn klad_halv(namn: &str) -> f32 {
    static M: std::sync::OnceLock<std::collections::HashMap<String, f32>> = std::sync::OnceLock::new();
    let m = M.get_or_init(|| { let mut m = std::collections::HashMap::new(); for mo in crate::pensel::drag::packa_upp(crate::KLAD_EGYPTEN) {
        // symbolnamn k{namn}{variant}: variantsiffran bort
        let bas = mo.namn.trim_start_matches('k').trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
        let b = crate::pensel::drag::halv_bredd(&mo); let e = m.entry(bas).or_insert(0.0f32); *e = e.max(b); } m });
    m.get(namn).copied().unwrap_or(600.0).max(260.0)
}
/// Syns saken (eller kan den synas)? Bara det som med säkerhetsmarginal ligger helt utanför bilden i sidled sorteras bort:
/// sakens verkliga bredd × 1,5 plus en femtedel av bildens bredd. Inget tas bort ur banan; det som kommer in i bilden ritas.
pub fn sak_i_bild(k: &Kamera, sort: &str, x: f32, z: f32, st: f32) -> bool {
    if !KULLA.load(std::sync::atomic::Ordering::Relaxed) { return true; }
    let Some((sx, _, sc)) = k.proj(v3(x, 0.0, z)) else { return false };
    let enhet = match sort.strip_prefix("klad:") { Some(n) => klad_halv(n), None if sort.starts_with("djur:") => 110.0, None if sort == "noas ark" => 1200.0, None => crate::recept::bredd(crate::recept::motiv_for(sort).unwrap_or(sort)) };
    let halv = enhet * sc / 100.0 * st * 1.5 + k.w * 0.2 + 40.0;
    sx + halv >= 0.0 && sx - halv <= k.w
}

/// djuren och oket som KLAD-figurer, som på linneduken (penselns lejon såg ut som ett bord med lejonhuvud, oket som en bänk);
/// evangelierna är oförändrade
fn djurdocka<'a>(v: &Varld, sort: &'a str) -> &'a str { if !v.generellt { return sort; } match sort { "lejon" => "djur:lion", "åsna" => "djur:donkey", "häst" => "djur:horse", "oxe" => "djur:ox", "ok" => "klad-ok", s => s } }
/// Saker på generiska platser, ritade i världens mått (m) från fotpunkten. Gud och korset ritas aldrig som sak.
fn rita_sak(s: &mut String, k: &Kamera, sort: &str, x: f32, z: f32, st: f32, tid: f32) {
    let Some((sx, sy, sc)) = k.proj(v3(x, 0.0, z)) else { return };
    // utanför bilden i sidled: inget att rita – men bara det som helt säkert ligger utanför (sak_i_bild)
    if !sak_i_bild(k, sort, x, z, st) { return; }
    if sort.starts_with("krubba") { crate::docka::rita_krubba(s, sx, sy, sc / 100.0 * st, sort != "krubba", (sc * 0.012).clamp(0.5, 2.0)); return; }
    if sort == "noas ark" || sort == "klad-ok" { // 1 Mos 6–7: KLAD:s ark, stor bakom dem som bygger och går in · Jer 28: oket av trä
        let (id, q) = if sort == "klad-ok" { ("yoke", 1.0) } else { ("ark-noah", 0.85) };
        let skala = sc / 100.0 * st; s.push_str(DEL);
        crate::docka::rita_sak(s, crate::docka::sak(id).unwrap(), sx, sy, skala * q, 1.0, 0.0); s.push_str(DEL); return;
    }
    if let Some(id) = sort.strip_prefix("djur:") { // vänt in mot scenens mitt
        let skala = sc / 100.0 * st; s.push_str(DEL);
        w!(s, r##"<ellipse cx="0" cy="0" rx="95" ry="18" fill="url(#kontakt)" transform="translate({} {}) scale({})"/>"##, N(sx), N(sy), N4(skala)); s.push_str(DEL);
        crate::docka::rita_djur_still(s, id, sx, sy, skala, if x > 2.0 { -1.0 } else { 1.0 }, 0.0); s.push_str(DEL); return;
    }
    // KLAD:s målade motiv (vektorer, lib/klad_egypten.bin): fyra varianter efter platsen
    if let Some(namn) = sort.strip_prefix("klad:") {
        let skala = sc / 100.0 * st; let variant = ((x * 7.3 + z * 13.1).abs() as usize) % 4;
        if 250.0 * skala < crate::recept::MIN_PX { return; }
        // (2026-12-14) skuggan och huset som två delar, var och en med egen transform och sina mått i motivets enheter:
        // WebGL känner då igen samma hus var det än står och bara flyttar det (förut stod skärmens läge i texten, och varje
        // omritning när kameran gick läste, styckade och laddade upp hela huset på nytt – 575 kB, 80 % av allt uppladdat)
        s.push_str(DEL);
        w!(s, r##"<ellipse cx="0" cy="0" rx="260" ry="55" fill="url(#kontakt)" transform="translate({} {}) scale({})"/>"##, N(sx), N(sy), N4(skala));
        s.push_str(DEL);
        w!(s, r##"<use href="#{}" transform="translate({} {}) scale({})"/>"##, klad_symbol(namn, variant, skala), N(sx), N(sy), N4(skala));
        s.push_str(DEL);
        return;
    }
    if let Some(namn) = crate::recept::motiv_for(sort) {
        // penselns motiv ("p"+namn+variant+nivå, design/recept.rs); nivån efter storleken på skärmen
        let antal = crate::recept::alla().iter().find(|v| v.0 == namn).map(|v| v.1).unwrap_or(1);
        let variant = ((x * 7.3 + z * 13.1).abs() as usize) % antal;
        let svaj = if matches!(namn, "busk" | "trad" | "oliv" | "palm" | "vass" | "tuva") { (tid * 1.8 + x).sin() * 1.2 } else { 0.0 };
        let skala = sc / 100.0 * st;
        let bredd = crate::recept::bredd(namn) * skala;
        if bredd * 2.0 < crate::recept::MIN_PX { return; } // en prick: ritas inte
        let niva = niva_stabil(nyckel(1, x, z), bredd * 2.0);
        // skuggan och saken som två delar med egen transform (se KLAD ovan): måtten i motivets enheter, skärmens läge i transformen
        let b = crate::recept::bredd(namn);
        s.push_str(DEL);
        w!(s, r##"<ellipse cx="{}" cy="0" rx="{}" ry="{}" fill="url(#kontakt)" transform="translate({} {}) scale({})"/>"##, N(b * 0.08), N(b), N(b * 0.22), N(sx), N(sy), N4(skala));
        s.push_str(DEL);
        w!(s, r##"<use href="#p{namn}{variant}{niva}" transform="translate({} {}) skewX({}) scale({})"/>"##, N(sx), N(sy), N(svaj), N4(skala));
        s.push_str(DEL);
        return;
    }
    let m = |v: f32| v * sc * st;
    let ram = format!(r#" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round""#, N((sc * 0.04).clamp(0.6, 2.5)));
    match sort {
        "hus" => { w!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#d8c4a0"{ram}/><rect x="{}" y="{}" width="{}" height="{}" fill="#c2ab84"{ram}/><rect x="{}" y="{}" width="{}" height="{}" fill="#3a2a1e"/>"##, N(sx - m(3.0)), N(sy - m(3.4)), N(m(6.0)), N(m(3.4)), N(sx - m(3.2)), N(sy - m(3.6)), N(m(6.4)), N(m(0.3)), N(sx - m(0.5)), N(sy - m(1.8)), N(m(1.0)), N(m(1.8))); }
        "mur" => { w!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#c8b48c"{ram}/>"##, N(sx - m(5.0)), N(sy - m(2.2)), N(m(10.0)), N(m(2.2))); }
        "pelare" => { w!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#eee4cc"{ram}/><rect x="{}" y="{}" width="{}" height="{}" fill="#e2d6b8"{ram}/>"##, N(sx - m(0.35)), N(sy - m(5.5)), N(m(0.7)), N(m(5.5)), N(sx - m(0.55)), N(sy - m(5.8)), N(m(1.1)), N(m(0.35))); }
        "träd" | "olivträd" => { let (kr, f) = if sort == "olivträd" { (1.6, "#7a8a5a") } else { (2.0, "#5a7a42") }; w!(s, r##"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="#6b4a2b"{ram}/><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{f}"{ram}/>"##, N(sx - m(0.25)), N(sy), N(sx - m(0.15)), N(sy - m(2.6)), N(sx + m(0.15)), N(sy - m(2.6)), N(sx + m(0.3)), N(sy), N(sx), N(sy - m(3.0)), N(m(kr)), N(m(kr * 0.7))); }
        "sten" | "klippa" => { w!(s, r##"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="#a8957a"{ram}/>"##, N(sx - m(0.9)), N(sy), N(sx - m(0.6)), N(sy - m(1.1)), N(sx), N(sy - m(0.9)), N(sx + m(1.0)), N(sy - m(0.8)), N(sx + m(0.9)), N(sy)); }
        "buske" | "vass" => { w!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="#6a8a4a"{ram}/>"##, N(sx), N(sy - m(0.4)), N(m(0.9)), N(m(0.5))); }
        "bord" | "bänk" => { w!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#8a6a44"{ram}/><rect x="{}" y="{}" width="{}" height="{}" fill="#6b4a2b"/><rect x="{}" y="{}" width="{}" height="{}" fill="#6b4a2b"/>"##, N(sx - m(1.2)), N(sy - m(0.8)), N(m(2.4)), N(m(0.15)), N(sx - m(1.0)), N(sy - m(0.65)), N(m(0.12)), N(m(0.65)), N(sx + m(0.88)), N(sy - m(0.65)), N(m(0.12)), N(m(0.65))); }
        "grav" => { w!(s, r##"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="#a8957a"{ram}/><path d="M{} {}Q{} {} {} {}Z" fill="#1c1410"/>"##, N(sx - m(2.0)), N(sy), N(sx - m(1.8)), N(sy - m(2.6)), N(sx), N(sy - m(2.5)), N(sx + m(2.2)), N(sy - m(2.2)), N(sx + m(2.0)), N(sy), N(sx - m(0.6)), N(sy), N(sx), N(sy - m(2.0)), N(sx + m(0.6)), N(sy)); }
        "eld" => { w!(s, r##"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="#e8902a"/>"##, N(sx - m(0.4)), N(sy), N(sx - m(0.3)), N(sy - m(0.6)), N(sx), N(sy - m(1.0)), N(sx + m(0.3)), N(sy - m(0.6)), N(sx + m(0.4)), N(sy)); }
        "trappa" => { for i in 0..4 { let f = i as f32; w!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#e2d6b8"{ram}/>"##, N(sx - m(4.0 - f * 0.4)), N(sy - m(0.3 * (f + 1.0))), N(m(8.0 - f * 0.8)), N(m(0.3))); } }
        _ => {}
    }
}

/// Lösa föremål (kan plockas upp med E): fotpunkt (sx, sy), sc = px per meter.
fn rita_foremal(s: &mut String, sort: &str, sx: f32, sy: f32, sc: f32, id: usize) {
    // penselns motiv (cm); en lös sten är en liten variant av stenmotivet
    let (namn, skala) = match sort { "sten" => ("sten", 0.35), "bröd" => ("brod", 1.0), annat => (crate::recept::motiv_for(annat).unwrap_or("kruka"), 1.0) };
    let k = sc / 100.0 * skala;
    let px = crate::recept::bredd(namn) * k * 2.0;
    if px < 3.0 { return; }
    let niva = niva_stabil(0xF0 << 32 | id as u64, px);
    let var = id % 2;
    w!(s, r##"<use href="#p{namn}{var}{niva}" transform="translate({} {}) scale({})"/>"##, N(sx), N(sy), N4(k));
}

/// markens stora fläckar, ljusare och mörkare än grunden: ellipser på marken, projicerade med perspektiv
fn markflackar(s: &mut String, k: &Kamera, z_min: f32, z_max: f32, salt: u64, grund: &str) {
    let (mut dl, mut dm) = (String::new(), String::new());
    for (c, rx, rz, ljus) in crate::forankrat::flackar(k, z_min, z_max, salt) {
        let pts: Option<Vec<_>> = (0..14).map(|i| { let a = i as f32 / 14.0 * 6.283; let w = 1.0 + 0.18 * (a * 3.0 + c.x).sin(); k.proj(v3(c.x + a.cos() * rx * w, 0.0, c.z + a.sin() * rz * w)) }).collect();
        let Some(pts) = pts else { continue };
        let d = if ljus { &mut dl } else { &mut dm };
        for (i, p) in pts.iter().enumerate() { w!(d, "{}{} {}", if i == 0 { 'M' } else { 'L' }, N(p.0), N(p.1)); }
        d.push('Z');
    }
    if !dl.is_empty() { w!(s, r#"<path fill="{}" d="{dl}"/>"#, blanda_farg(grund, (255, 248, 225), 0.06)); }
    if !dm.is_empty() { w!(s, r#"<path fill="{}" d="{dm}"/>"#, blanda_farg(grund, (40, 34, 20), 0.05)); }
}

/// markens små drag (sten, strå, spricka), förankrade i världen (forankrat::markdrag): stenar, strån, sprickor i markens egna toner.
/// Varje drag projiceras för sig, så det glider i rätt fart för sitt avstånd och blir mindre långt bort.
fn markdrag(s: &mut String, k: &Kamera, z_min: f32, z_max: f32, salt: u64, stil: &str, grund: &str) {
    let farger = [blanda_farg(grund, (0, 0, 0), 0.22), blanda_farg(grund, (0, 0, 0), 0.12), blanda_farg(grund, (255, 255, 255), 0.22)];
    let mut d = [String::new(), String::new(), String::new()];
    for m in crate::forankrat::markdrag(k, z_min, z_max, salt, 0.8) {
        let Some((x, y, sc)) = k.proj(m.pos) else { continue };
        let st = m.storlek * sc;
        if st * 0.06 < 0.6 { continue; } // mindre än en pixel: syns inte
        match (stil, m.slag) {
            ("gras", 0) | ("gras", 1) => { let h = 0.13 * st; let w = h * 0.09; let l = m.vrid * h * 0.5; w!(d[1], "M{} {}L{} {}L{} {}ZM{} {}L{} {}L{} {}Z", N(x - w), N(y), N(x + l), N(y - h), N(x + w), N(y), N(x + w), N(y), N(x + w * 3.0 + l * 1.6), N(y - h * 0.8), N(x + w * 3.0), N(y)); }
            (_, 0) => { let rx = 0.06 * st; let ry = rx * 0.55; w!(d[0], "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0Z", N(x - rx), N(y), N(rx), N(ry), N(rx * 2.0), N(rx), N(ry), N(-rx * 2.0)); }
            (_, 1) => { let l = 0.2 * st; let t = (0.025 * st).max(0.5); w!(d[1], "M{} {}Q{} {} {} {}Q{} {} {} {}Z", N(x - l), N(y), N(x), N(y - t), N(x + l), N(y + m.vrid * t), N(x), N(y + t), N(x - l), N(y)); }
            _ => { let r = 0.035 * st; w!(d[2], "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0Z", N(x - r), N(y), N(r), N(r * 0.6), N(r * 2.0), N(r), N(r * 0.6), N(-r * 2.0)); }
        }
    }
    for (i, dd) in d.iter().enumerate() { if !dd.is_empty() { w!(s, r#"<path fill="{}" d="{dd}"/>"#, farger[i]); } }
}

/// Övergången land–vatten vid z: våt, mörkare sand närmast vattnet som tonar bort, och en ljus skumkant.
fn strandkant(s: &mut String, k: &Kamera, z: f32) {
    let (xa, xb) = (k.pos.x - 600.0, k.pos.x + 600.0);
    poly(s, k, &[v3(xa, 0.0, z), v3(xb, 0.0, z), v3(xb, 0.0, z + 3.0), v3(xa, 0.0, z + 3.0)], "url(#vat)", "");
    if let (Some(a), Some(b)) = (k.proj(v3(k.pos.x - 300.0, 0.0, z)), k.proj(v3(k.pos.x + 300.0, 0.0, z))) { w!(s, r##"<path d="M{} {}L{} {}" stroke="#f4ecd4" stroke-width="2.5" opacity=".75"/>"##, N(a.0), N(a.1), N(b.0), N(b.1)); }
}

/// tonklasserna (.tN) som penselns motiv använder: moln t0–t2, innervägg t3–t5. Dagsljus, för granskningsark.
pub fn toner_dag() -> String { toner("#6fa8dc", "#d8e9f2", 0.0, 0.0) }
/// tonerna för en bild: molnens ljus följer himlen (kvällen värmer, stormen gråtonar), väggens puts följer kvällen
pub fn toner(topp: &str, botten: &str, kv: f32, storm: f32) -> String {
    let ljus = blanda_farg(blanda_rgb((255, 255, 255), (255, 214, 170), kv), (0x8a, 0x8e, 0x96), storm);
    let mitt = blanda_farg(ljus.as_str(), botten, 0.35);
    let skugga = blanda_farg(blanda_farg(ljus.as_str(), topp, 0.5).as_str(), (70, 78, 110), 0.3 + storm * 0.3);
    let vagg = blanda_rgb((0xc8, 0xb0, 0x88), (0x8a, 0x6a, 0x50), kv);
    let (v_m, v_l, v_s) = (blanda_farg(vagg, (0, 0, 0), 0.06), blanda_farg(vagg, (255, 240, 210), 0.18), blanda_farg(vagg, (40, 28, 20), 0.28));
    format!(".t0{{fill:{skugga}}}.t1{{fill:{mitt}}}.t2{{fill:{ljus}}}.t3{{fill:{v_s}}}.t4{{fill:{v_m}}}.t5{{fill:{v_l}}}")
}

/// ett bergslager målat: grundfärgen, sedan sluttningarna mot ljuset ljusare och de bortvända mörkare
/// (ljuset uppifrån vänster: en kam som stiger åt höger vänder sig mot ljuset). Två element för alla fasetter.
fn berg_malat(s: &mut String, k: &Kamera, pts: &[V3], c: &str, kv: f32) {
    poly(s, k, pts, c, "");
    let (ljus, skugga) = (blanda_farg(c, blanda_rgb((255, 250, 235), (255, 200, 150), kv), 0.16), blanda_farg(c, (40, 44, 70), 0.18));
    let (mut dl, mut ds) = (String::new(), String::new());
    let kam = &pts[1..pts.len() - 1];
    let mut i = 0;
    while i + 1 < kam.len() {
        // ett löp: segment med samma riktning (stigande = mot ljuset)
        let upp = kam[i + 1].y > kam[i].y;
        let mut j = i + 1;
        while j + 1 < kam.len() && (kam[j + 1].y > kam[j].y) == upp { j += 1; }
        if j - i >= 1 && (kam[j].y - kam[i].y).abs() > 4.0 {
            // ytan: kammen längs löpet, och tillbaka längs en ojämn linje en bit ned (djupare mitt i löpet)
            let mut q: Vec<V3> = kam[i..=j].to_vec();
            for (n, p) in kam[i..=j].iter().enumerate().rev() { let t = n as f32 / (j - i) as f32; let djup = 0.35 + 0.25 * (t * 3.14).sin() + 0.08 * (p.x * 0.05).sin(); q.push(v3(p.x + if upp { 6.0 } else { -6.0 }, p.y * (1.0 - djup) - 1.0, p.z)); }
            if let Some(pp) = q.iter().map(|p| k.proj(*p)).collect::<Option<Vec<_>>>() {
                let d = if upp { &mut dl } else { &mut ds };
                for (n, p) in pp.iter().enumerate() { w!(d, "{}{} {}", if n == 0 { 'M' } else { 'L' }, N(p.0), N(p.1)); }
                d.push('Z');
            }
        }
        i = j;
    }
    if !dl.is_empty() { w!(s, r#"<path fill="{ljus}" d="{dl}"/>"#); }
    if !ds.is_empty() { w!(s, r#"<path fill="{skugga}" d="{ds}"/>"#); }
}

/// Detaljnivån med marginal: ett motiv byter nivå först när det är 20 % förbi gränsen och byter inte tillbaka förrän det är
/// 20 % förbi åt andra hållet. Förut bytte ett motiv som låg nära gränsen fram och tillbaka när kameran rörde sig eller
/// zoomade – det flimrade. Nyckeln är motivets identitet (index eller läge i världen), aldrig läget i bilden.
fn niva_stabil(nyckel: u64, px: f32) -> &'static str {
    let nyckel = nyckel ^ salt();
    use std::cell::RefCell;
    thread_local! { static FORRA: RefCell<std::collections::HashMap<u64, usize>> = RefCell::new(std::collections::HashMap::new()); }
    let ny = FORRA.with(|f| {
        let mut f = f.borrow_mut();
        let forra = f.get(&nyckel).copied();
        let n = match forra {
            None => crate::recept::niva(px),
            Some(g) => { let upp = crate::recept::niva(px / 1.2); let ner = crate::recept::niva(px * 1.2); if upp < g { upp } else if ner > g { ner } else { g } }
        };
        if f.len() > 20_000 { f.clear(); }
        f.insert(nyckel, n);
        n
    });
    ["", "m", "f"][ny]
}
fn nyckel(sort: u64, x: f32, z: f32) -> u64 { sort.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ ((x * 10.0).round() as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ ((z * 10.0).round() as i64 as u64) }
/// ett block i perspektiv: framsidan, sidan mot kameran och ovansidan om kameran är högre
pub fn rita_block(s: &mut String, k: &Kamera, b: &crate::varld::Block) { rita_block_ytor(s, k, b, 15) }
/// blockets ytor (1 vänster sida, 2 höger sida, 4 ovansida, 8 framsidan med detaljerna), de som syns
fn rita_block_ytor(s: &mut String, k: &Kamera, b: &crate::varld::Block, ytor: u8) {
    let (c, h) = (b.c, b.h);
    let p = |x: f32, y: f32, z: f32| k.proj(v3(c.x + x * h.x, c.y + y * h.y, c.z + z * h.z));
    let (fy, sid, topp) = match b.sort { crate::varld::HUS | crate::varld::TRAPPA => ("#d9c49a", "#b49c72", "#bfa274"), crate::varld::LADA => ("#9a6c3c", "#6e4a28", "#b07e4a"), _ => ("#a8957a", "#7d6a52", "#c2b294") };
    let yta = |s: &mut String, q: [Option<(f32, f32, f32)>; 4], f: &str| { if q.iter().all(|x| x.is_some()) { let q: Vec<_> = q.iter().map(|x| x.unwrap()).collect(); w!(s, r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{f}" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"#, N(q[0].0), N(q[0].1), N(q[1].0), N(q[1].1), N(q[2].0), N(q[2].1), N(q[3].0), N(q[3].1), N(kontur(q[0].2))); } };
    if ytor & 1 != 0 && k.pos.x < c.x - h.x { yta(s, [p(-1.0, -1.0, 1.0), p(-1.0, -1.0, -1.0), p(-1.0, 1.0, -1.0), p(-1.0, 1.0, 1.0)], sid); }
    if ytor & 2 != 0 && k.pos.x > c.x + h.x { yta(s, [p(1.0, -1.0, 1.0), p(1.0, -1.0, -1.0), p(1.0, 1.0, -1.0), p(1.0, 1.0, 1.0)], sid); }
    if ytor & 4 != 0 && k.pos.y > c.y + h.y { yta(s, [p(-1.0, 1.0, 1.0), p(1.0, 1.0, 1.0), p(1.0, 1.0, -1.0), p(-1.0, 1.0, -1.0)], topp); }
    if ytor & 8 == 0 { return; }
    yta(s, [p(-1.0, -1.0, 1.0), p(1.0, -1.0, 1.0), p(1.0, 1.0, 1.0), p(-1.0, 1.0, 1.0)], fy);
    let Some((x0, y0, sc)) = p(-1.0, -1.0, 1.0) else { return };
    let (bw, bh) = (2.0 * h.x * sc, 2.0 * h.y * sc);
    match b.sort {
        crate::varld::HUS => {
            // takbjälkarnas ändar under takkanten, en låg bröstvärn, en dörr med valv och ett litet fönster (husen i Kapernaum: basalt, putsat, platt tak av bjälkar, ris och lera)
            let mut d = String::new();
            for i in 0..9 { let x = x0 + bw * (0.06 + i as f32 * 0.11); w!(d, "M{} {}a{} {} 0 1 0 .1 0", N(x), N(y0 - bh + 0.12 * sc), N(0.05 * sc), N(0.05 * sc)); }
            w!(s, r##"<path d="{d}" fill="#5a4028"/>"##);
            w!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#c9b286" stroke="{KONTUR}" stroke-width="1.5"/>"##, N(x0), N(y0 - bh - 0.18 * sc), N(bw), N(0.18 * sc));
            let (dx, dw, dh) = (x0 + bw * 0.62, 0.9 * sc, 1.8 * sc);
            w!(s, r##"<path d="M{} {}V{}A{} {} 0 0 1 {} {}V{}Z" fill="#3a2a1e" stroke="{KONTUR}" stroke-width="1.5"/>"##, N(dx), N(y0), N(y0 - dh + dw / 2.0), N(dw / 2.0), N(dw / 2.0), N(dx + dw), N(y0 - dh + dw / 2.0), N(y0));
            w!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#2a2018"/>"##, N(x0 + bw * 0.2), N(y0 - bh * 0.7), N(0.45 * sc), N(0.35 * sc));
        }
        crate::varld::LADA => { let mut d = String::new(); for i in 1..3 { let y = y0 - bh * i as f32 / 3.0; w!(d, "M{} {}H{}", N(x0), N(y), N(x0 + bw)); } w!(d, "M{} {}L{} {}", N(x0), N(y0), N(x0 + bw), N(y0 - bh)); w!(s, r##"<path d="{d}" stroke="#4a3018" stroke-width="{}" fill="none"/>"##, N(kontur(sc) * 0.8)); }
        _ => { let mut d = String::new(); w!(d, "M{} {}h{}M{} {}v{}", N(x0 + bw * 0.1), N(y0 - bh * 0.5), N(bw * 0.5), N(x0 + bw * 0.55), N(y0 - bh * 0.5), N(bh * 0.45)); w!(s, r##"<path d="{d}" stroke="#6a5842" stroke-width="{}" fill="none"/>"##, N(kontur(sc) * 0.7)); }
    }
}

/// Ett blocks plats i ritordningen: avståndet (i marken, x och z) från kameran till blockets närmaste punkt. Förut räknades
/// bara djupet till framsidan, så en låda som stod bredvid ett hus och några cm längre fram ritades alltid över huset – även
/// när kameran stod på husets sida och huset skulle skymma lådans sida. Med avståndet till närmaste punkten skymmer det
/// block som står närmast kameran, från vilket håll man än ser.
pub fn block_djup(k: &Kamera, bl: &crate::varld::Block) -> f32 {
    let x = k.pos.x.clamp(bl.c.x - bl.h.x, bl.c.x + bl.h.x);
    let z = k.pos.z.clamp(bl.c.z - bl.h.z, bl.c.z + bl.h.z);
    ((k.pos.x - x).powi(2) + (k.pos.z - z).powi(2)).sqrt()
}

/// Målflaggan i världen (förut ritades den ovanpå allt som en skylt, så den syntes genom husets vägg när kameran var lägre
/// än taket). Den sorteras nu in med allt annat: står den på ett block ritas den efter blocket, och ett hus framför skymmer den.
pub fn rita_flagga(s: &mut String, k: &Kamera, p: V3, klar: bool, tid: f32) {
    use std::fmt::Write;
    let r = |v: f32| (v * 10.0).round() / 10.0;
        if let (Some((x, y, sc)), Some((_, yt, _))) = (k.proj(p), k.proj(p + v3(0.0, 2.2, 0.0))) {
            // målet: en stång av trä med knopp och ett vajande tygstycke (rött med guldkant), en svag ring på marken
            let c = if klar { "#7cc46a" } else { "#ffd75e" };
            let fl = (tid * 12.0).floor() / 12.0;
            let (w, h) = (0.75 * sc, 0.42 * sc);
            let v1 = (fl * 5.0).sin() * 0.08 * sc; let v2 = (fl * 5.0 + 1.7).sin() * 0.1 * sc;
            let tyg = if klar { "#7cc46a" } else { "#c0392b" };
            // (2026-12-14) ritad kring (0, 0), läget i <g transform>: förut stod skärmens läge i texten och WebGL byggde om
            // flaggan i varje bild när kameran gick; nu ändras formen bara när tyget vajar (12 gånger i sekunden)
            let _ = write!(s, r##"<g transform="translate({} {})">"##, r(x), r(y));
            let (x, y, yt) = (0.0f32, 0.0f32, yt - y);
            let _ = write!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{c}" opacity=".22"/><path d="M{} {}V{}" stroke="#2a211c" stroke-width="{}" stroke-linecap="round"/><path d="M{} {}V{}" stroke="#8a5a2b" stroke-width="{}" stroke-linecap="round"/><circle cx="{}" cy="{}" r="{}" fill="#e8b84a" stroke="#2a211c" stroke-width="1.5"/><path d="M{} {}C{} {} {} {} {} {}L{} {}C{} {} {} {} {} {}Z" fill="{tyg}" stroke="#2a211c" stroke-width="2" stroke-linejoin="round"/><path d="M{} {}C{} {} {} {} {} {}" fill="none" stroke="#f3d27a" stroke-width="{}" opacity=".9"/>"##,
                r(x), r(y), r(1.1 * sc), r(0.32 * sc),
                r(x), r(y), r(yt), r((0.07 * sc).max(4.0)), r(x), r(y), r(yt), r((0.045 * sc).max(2.5)), r(x), r(yt - 0.03 * sc), r((0.06 * sc).max(3.0)),
                r(x), r(yt + 0.04 * sc), r(x + w * 0.35), r(yt + 0.04 * sc + v1), r(x + w * 0.65), r(yt + 0.04 * sc - v1), r(x + w), r(yt + 0.08 * sc + v2),
                r(x + w), r(yt + 0.08 * sc + h + v2), r(x + w * 0.65), r(yt + 0.04 * sc + h - v1), r(x + w * 0.35), r(yt + 0.04 * sc + h + v1), r(x), r(yt + 0.04 * sc + h),
                r(x), r(yt + 0.04 * sc + h * 0.82), r(x + w * 0.35), r(yt + 0.04 * sc + h * 0.82 + v1), r(x + w * 0.65), r(yt + 0.04 * sc + h * 0.82 - v1), r(x + w), r(yt + 0.08 * sc + h * 0.82 + v2), r((0.035 * sc).max(2.0)));
            s.push_str("</g>");
        }
}

/// Blockens ritordning, exakt (spel/PERSPECTIVE.md): för varje par söks ett plan som skiljer dem (x, y eller z); det block som
/// ligger på kamerans sida av planet ritas sist. Paren sorteras topologiskt (det längst bort först när flera är fria, ringar bryts
/// på samma sätt). Svaret är sorteringsnycklar som följer den ordningen men ligger nära de gamla, så att figurer och saker
/// fortfarande sorteras in mellan blocken. (Förut: bara avståndet till närmaste punkt – två hus vägg i vägg kunde då byta plats
/// när kameran stod nära gränsen mellan dem, och det ena husets sida täckte det andras framsida.)
pub fn block_nycklar(k: &Kamera, bl: &[crate::varld::Block]) -> Vec<f32> {
    let n = bl.len();
    let gammal: Vec<f32> = bl.iter().map(|b| block_djup(k, b)).collect();
    let cam = [k.pos.x, k.pos.y, k.pos.z];
    let fore = |a: &crate::varld::Block, b: &crate::varld::Block| -> Option<bool> {
        let (amin, amax) = ([a.c.x - a.h.x, a.c.y - a.h.y, a.c.z - a.h.z], [a.c.x + a.h.x, a.c.y + a.h.y, a.c.z + a.h.z]);
        let (bmin, bmax) = ([b.c.x - b.h.x, b.c.y - b.h.y, b.c.z - b.h.z], [b.c.x + b.h.x, b.c.y + b.h.y, b.c.z + b.h.z]);
        for ax in 0..3 {
            if amax[ax] <= bmin[ax] + 1e-3 { return if cam[ax] >= bmin[ax] { Some(true) } else if cam[ax] <= amax[ax] { Some(false) } else { None }; }
            if bmax[ax] <= amin[ax] + 1e-3 { return if cam[ax] >= amin[ax] { Some(false) } else if cam[ax] <= bmax[ax] { Some(true) } else { None }; }
        }
        None
    };
    // a före b (a ritas först)
    let mut in_grad = vec![0usize; n]; let mut efter: Vec<Vec<usize>> = vec![vec![]; n];
    for i in 0..n { for j in i + 1..n { match fore(&bl[i], &bl[j]) { Some(true) => { efter[i].push(j); in_grad[j] += 1; } Some(false) => { efter[j].push(i); in_grad[i] += 1; } None => {} } } }
    let mut klar = vec![false; n]; let mut ordning = vec![];
    while ordning.len() < n {
        // fria först, det längst bort; ingen fri (en ring): det längst bort av de kvarvarande
        let fri = (0..n).filter(|&i| !klar[i] && in_grad[i] == 0).max_by(|&a, &b| gammal[a].total_cmp(&gammal[b]));
        let i = fri.unwrap_or_else(|| (0..n).filter(|&i| !klar[i]).max_by(|&a, &b| gammal[a].total_cmp(&gammal[b])).unwrap());
        klar[i] = true; ordning.push(i);
        for &j in &efter[i] { in_grad[j] = in_grad[j].saturating_sub(1); }
    }
    let mut nyckel = vec![0.0; n]; let mut forra = f32::MAX;
    for &i in &ordning { let k = gammal[i].min(forra - 1e-3); nyckel[i] = k; forra = k; }
    nyckel
}

/// Ordnar ritlistan (spel/PERSPECTIVE.md). `lada` ger sakens låda i världen (min, max), `block` säger om saken är ett block.
/// Par där ett block är med och som överlappar i bilden ordnas med ett skiljande plan (det på kamerans sida ritas sist);
/// övriga följer djupet. Topologisk sortering; bland de fria tas det längst bort först, en ring bryts på samma sätt.
fn ordna<T>(lista: &mut Vec<(f32, T)>, k: &Kamera, lada: impl Fn(&T) -> Option<([f32; 3], [f32; 3])>, block: impl Fn(&T) -> bool) {
    let n = lista.len();
    let cam = [k.pos.x, k.pos.y, k.pos.z];
    let ladan: Vec<Option<([f32; 3], [f32; 3])>> = lista.iter().map(|(_, d)| lada(d)).collect();
    // lådan i bilden (hörnen projicerade); None = bakom kameran
    let ruta = |l: &([f32; 3], [f32; 3])| -> Option<[f32; 4]> {
        let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for i in 0..8 { let p = v3(if i & 1 == 0 { l.0[0] } else { l.1[0] }, if i & 2 == 0 { l.0[1] } else { l.1[1] }, if i & 4 == 0 { l.0[2] } else { l.1[2] }); let (x, y, _) = k.proj(p)?; r = [r[0].min(x), r[1].min(y), r[2].max(x), r[3].max(y)]; }
        Some(r)
    };
    let rutor: Vec<Option<[f32; 4]>> = ladan.iter().map(|l| l.as_ref().and_then(|l| ruta(l))).collect();
    let fore = |a: &([f32; 3], [f32; 3]), b: &([f32; 3], [f32; 3])| -> Option<bool> {
        for ax in 0..3 {
            if a.1[ax] <= b.0[ax] + 1e-3 { return if cam[ax] >= b.0[ax] { Some(true) } else if cam[ax] <= a.1[ax] { Some(false) } else { None }; }
            if b.1[ax] <= a.0[ax] + 1e-3 { return if cam[ax] >= a.0[ax] { Some(false) } else if cam[ax] <= b.1[ax] { Some(true) } else { None }; }
        }
        None
    };
    let mut in_grad = vec![0usize; n]; let mut efter: Vec<Vec<usize>> = vec![vec![]; n];
    let blocken: Vec<usize> = (0..n).filter(|&i| block(&lista[i].1)).collect();
    for &i in &blocken {
        for j in 0..n {
            if i == j || (block(&lista[j].1) && j < i) { continue; }
            let (Some(li), Some(lj), Some(ri), Some(rj)) = (&ladan[i], &ladan[j], rutor[i], rutor[j]) else { continue };
            if ri[2] < rj[0] || rj[2] < ri[0] || ri[3] < rj[1] || rj[3] < ri[1] { continue; }
            match fore(li, lj) { Some(true) => { efter[i].push(j); in_grad[j] += 1; } Some(false) => { efter[j].push(i); in_grad[i] += 1; } None => {} }
        }
    }
    // (2026-12-09) de fria i en hög efter djupet (förut söktes alla igenom för varje plats: n² med 300 saker)
    #[derive(PartialEq, PartialOrd)] struct D(f32);
    impl Eq for D {}
    impl Ord for D { fn cmp(&self, o: &Self) -> std::cmp::Ordering { self.0.total_cmp(&o.0) } }
    let mut hog: std::collections::BinaryHeap<(D, usize)> = (0..n).filter(|&i| in_grad[i] == 0).map(|i| (D(lista[i].0), i)).collect();
    let mut klar = vec![false; n]; let mut ordning = Vec::with_capacity(n);
    while ordning.len() < n {
        let i = loop { match hog.pop() { Some((_, i)) if !klar[i] => break Some(i), Some(_) => continue, None => break None } };
        // en ring: den längst bort av de kvarvarande
        let i = i.unwrap_or_else(|| (0..n).filter(|&i| !klar[i]).max_by(|&a, &b| lista[a].0.total_cmp(&lista[b].0)).unwrap());
        klar[i] = true; ordning.push(i);
        for &j in &efter[i] { if in_grad[j] > 0 { in_grad[j] -= 1; if in_grad[j] == 0 && !klar[j] { hog.push((D(lista[j].0), j)); } } }
    }
    let mut gamla: Vec<Option<(f32, T)>> = lista.drain(..).map(Some).collect();
    for i in ordning { lista.push(gamla[i].take().unwrap()); }
}

fn hash<T: std::hash::Hash>(t: &T) -> u64 { use std::hash::Hasher; let mut h = Fx(0); t.hash(&mut h); h.finish() }
/// snabb hash (som FxHash) för bildens nycklar: SipHash tog 3 % av tiden; nycklarna är inga hemligheter
pub struct Fx(pub u64);
impl std::hash::Hasher for Fx {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, b: &[u8]) { for c in b.chunks(8) { let mut w = [0u8; 8]; w[..c.len()].copy_from_slice(c); self.write_u64(u64::from_le_bytes(w)); } }
    fn write_u64(&mut self, v: u64) { self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517c_c1b7_2722_0a95); }
    fn write_u32(&mut self, v: u32) { self.write_u64(v as u64) }
    fn write_u8(&mut self, v: u8) { self.write_u64(v as u64) }
    fn write_usize(&mut self, v: usize) { self.write_u64(v as u64) }
    fn write_i32(&mut self, v: i32) { self.write_u64(v as u32 as u64) }
}

/// En del som står still i världen och ritats förut (kamerans läge då, delens djup, texten)
struct Cachad { cam: V3, f: f32, skak: (f32, f32), giltig: u64, dmin: f32, dmax: f32, inne: String, sedd: u64 }
thread_local! { static CACHE: std::cell::RefCell<(u64, std::collections::HashMap<u64, Cachad>)> = std::cell::RefCell::new((0, std::collections::HashMap::new())); }
/// ny bild: delar som inte syntes på länge glöms
pub fn cache_ny_bild() { OMRITA_KVAR.with(|c| c.set(OMRITA_PER_BILD)); CACHE.with(|c| { let mut c = c.borrow_mut(); c.0 += 1; let n = c.0; if n % 120 == 0 { c.1.retain(|_, v| n - v.sedd < 240); } }); }

/// Prestanda (2026-12-08): när kameran följer figuren ändras varje del i varje bild och sidan byggde om allt (100 kB per
/// bild). En del som står still i världen flyttas nu bara: går kameran i sidled eller höjdled flyttas allt på samma djup
/// lika mycket (f/djup per meter), så delen skrivs "<!--t dx dy-->" + samma text som förra gången, och sidan byter bara
/// dess transform. Delen ritas om när kameran gått i djupled eller zoomat, när delen ändrats (`giltig`), eller när
/// felet blir synligt: en del som sträcker sig från djupet dmin till dmax flyttas olika mycket fram och bak (över `tol`
/// px: 0,4 för saker och figurer, 1,2 för markens fläckar och drag, som inte står i kontakt med något).
fn cachad(s: &mut String, k: &Kamera, id: u64, giltig: Option<u64>, (mn, mx): ([f32; 3], [f32; 3]), marg: f32, tol: f32, rita: impl Fn(&mut String, &Kamera)) {
    let id = id ^ salt();
    let (dmin, dmax) = ((k.pos.z - mx[2]).max(0.3), (k.pos.z - mn[2]).max(0.3));
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        let n = c.0;
        if let Some(e) = c.1.get_mut(&id) {
            let (dx, dy) = (k.pos.x - e.cam.x, k.pos.y - e.cam.y);
            let fel = (dx.abs() + dy.abs()) * k.f * (1.0 / e.dmin - 1.0 / e.dmax);
            // flytten för delens mitt (medel av 1/djup)
            let sm = k.f * 0.5 * (1.0 / e.dmin + 1.0 / e.dmax);
            let (tx, ty) = (-dx * sm + k.skak.0 - e.skak.0, dy * sm + k.skak.1 - e.skak.1);
            let samma_kam = (e.cam.z - k.pos.z).abs() < 1e-4 && (e.f - k.f).abs() < 1e-3;
            let inom = |f: f32| fel < tol * f && tx.abs() <= marg * k.w * f.min(1.5) + 0.01 && ty.abs() <= marg * k.h * f.min(1.5) + 0.01;
            // budgeten slut: delen med egna data som inte ändrats får vänta en bild (felet högst tre gånger det tillåtna)
            let vanta = samma_kam && !inom(1.0) && inom(3.0) && giltig.is_some_and(|g| g == e.giltig) && far_vanta();
            if samma_kam && (inom(1.0) || vanta) {
                // samma del? giltig: delens egna data; annars ritas den med den gamla kameran och jämförs
                let samma = match giltig { Some(g) => g == e.giltig, None => { let kr = Kamera { pos: e.cam, skak: e.skak, ..*k }; let mut t = String::new(); rita(&mut t, &kr); t == e.inne } };
                if samma { let m = format!("<!--t {} {}-->", N(tx), N(ty)); s.push_str(&m); skriv_delar(s, &e.inne, &m); e.sedd = n; #[cfg(not(target_arch = "wasm32"))] TRAFF.with(|t| t.borrow_mut()[0] += 1); return; }
                #[cfg(not(target_arch = "wasm32"))] TRAFF.with(|t| t.borrow_mut()[2] += 1);
            } else { #[cfg(not(target_arch = "wasm32"))] TRAFF.with(|t| t.borrow_mut()[3] += 1);
            }
        }
        #[cfg(not(target_arch = "wasm32"))] TRAFF.with(|t| t.borrow_mut()[1] += 1);
        if c.1.contains_key(&id) { ta_omritning(); omritad(); #[cfg(not(target_arch = "wasm32"))] if std::env::var("VEM").is_ok() { eprintln!("cachad djup {:.1}–{:.1} marg {marg} tol {tol}", dmin, dmax); } }
        let mut inne = String::new(); rita(&mut inne, k);
        s.push_str("<!--t 0 0-->"); skriv_delar(s, &inne, "<!--t 0 0-->");
        c.1.insert(id, Cachad { cam: k.pos, f: k.f, skak: k.skak, giltig: giltig.unwrap_or(0), dmin, dmax, inne, sedd: n });
    });
}
/// en kamera som ser lika mycket till, men ritar mer åt sidorna (för delar som flyttas en bit innan de ritas om)
fn bredare(k: &Kamera, andel: f32) -> Kamera { let extra = k.w * andel; Kamera { w: k.w + 2.0 * extra, skak: (k.skak.0 - extra, k.skak.1), ..*k } }

/// En bild med flyttade delar ("<!--t dx dy-->text") som vanlig SVG: varje sådan del i en <g transform>. För allt som
/// sparar bilden (serien, proven, förhandsbilder); sidan själv sätter bara transformen.
pub fn platt(b: &str) -> String {
    let mut ut = String::with_capacity(b.len() + 1024);
    let mut rest = b;
    while let Some(i) = rest.find("<!--t ") {
        ut.push_str(&rest[..i]);
        let efter = &rest[i + 6..];
        let Some(e) = efter.find("-->") else { break };
        let tr = &efter[..e];
        let inne = &efter[e + 3..];
        let slut = [inne.find(DEL), inne.find(LAGER)].into_iter().flatten().min().unwrap_or(inne.len());
        ut.push_str("<g transform=\"translate("); ut.push_str(tr); ut.push_str(")\">"); ut.push_str(&inne[..slut]); ut.push_str("</g>");
        rest = &inne[slut..];
    }
    ut.push_str(rest);
    ut
}

/// regnets djupband (meter framför kameran: när, fjärran); varje band är en enda bana av korta streck
const REGN_BAND: [(f32, f32); 4] = [(2.0, 6.0), (6.0, 12.0), (12.0, 24.0), (24.0, 50.0)];
/// Regn: droppar med ett läge i världen (x, y, z), som faller 9 m/s och följer med kameran i sidled. Varje droppe är ett
/// kort streck i fallets riktning, längre ju närmare; alla droppar i ett band är en enda <path> (en sak att rita, inte
/// hundratals). Antalet följer v.regn (1 = kraftigt: 160 per band).
fn rita_regn(s: &mut String, v: &Varld, k: &Kamera, band: &usize) {
    let (zn, zf) = REGN_BAND[*band];
    let n = (160.0 * v.regn.clamp(0.0, 2.0)) as usize;
    let hojd = 14.0;
    let gl = gl_lage_pa();
    let mut streck: Vec<[f32; 4]> = if gl { Vec::with_capacity(n) } else { vec![] };
    let mut d = String::with_capacity(if gl { 0 } else { n * 24 });
    for i in 0..n {
        // fast slump per droppe (samma droppe bild efter bild, ingen flimmer)
        let h = |m: u32| { let x = (i as u32).wrapping_mul(2_654_435_761).wrapping_add(m.wrapping_mul(40_503)).wrapping_add(*band as u32 * 97); ((x ^ (x >> 15)).wrapping_mul(2_246_822_519) >> 8) as f32 / 16_777_216.0 };
        let z = k.pos.z - (zn + (zf - zn) * h(1));
        let bredd = k.synligt(k.djup(v3(0.0, 0.0, z))) * 0.6 + 2.0;
        // x följer kameran: droppen ligger i ett fönster runt kameran som rullar med (modulo), så regnet tar aldrig slut
        let x0 = h(2) * bredd * 2.0;
        let x = k.pos.x - bredd + (x0 - (k.pos.x - bredd)).rem_euclid(bredd * 2.0);
        let y = (h(3) * hojd - v.tid * 9.0).rem_euclid(hojd) - 0.5;
        let (Some(a), Some(b)) = (k.proj(v3(x, y + 0.45, z)), k.proj(v3(x - 0.06, y, z))) else { continue };
        if gl { streck.push([a.0, a.1, b.0, b.1]); } else { w!(d, "M{} {}L{} {}", N(a.0), N(a.1), N(b.0), N(b.1)); }
    }
    let bredd = [1.6, 1.2, 0.9, 0.7][*band];
    let op = [0.55, 0.5, 0.42, 0.35][*band];
    // WebGL-läget: strecken som trianglar direkt (förut text som lästes och styckades av lyon varje bild)
    if gl {
        if streck.is_empty() { return; }
        let start = poster_mut().len();
        let nyckel = hash(&(9u8, *band, start, v.tid.to_bits()));
        let farg = [0xb9 as f32 / 255.0 * op, 0xc7 as f32 / 255.0 * op, 0xd6 as f32 / 255.0 * op, op];
        poster_mut().push(Post { nyckel, mat: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0], text: None, streck: Some((streck, farg, bredd)) });
        w!(s, "<!--p {}-{}-->", start, start + 1);
        return;
    }
    if d.is_empty() { return; }
    w!(s, r##"<path d="{d}" stroke="#b9c7d6" stroke-opacity="{op}" stroke-width="{bredd}" fill="none"/>"##);
}

/// Allt som en figurs bild beror på (utom kameran): pose, läge, ansikte, vändning, tillstånd. Samma nyckel = samma bild,
/// bara flyttad med kameran (bild::cachad). Förut ritades varje figur om varje bild för att jämföra; med 50 personer
/// tog det 4 ms per bild (2026-12-08).
pub fn aktor_nyckel(v: &Varld, i: usize) -> u64 {
    use std::hash::{Hash, Hasher};
    let a = &v.aktorer[i];
    let mut h = Fx(0);
    let b = |x: f32| x.to_bits();
    i.hash(&mut h); a.ut.nyckel().hash(&mut h); crate::docka::satt_lage(v, i).hash(&mut h);
    if a.slag == Slag::Person {
        let p = v.pose(i);
        for x in [p.hx, p.hy, p.kropp, p.hals, p.rot, p.gang] { b(x).hash(&mut h); }
        for s in 0..2 { for j in 0..3 { b(p.arm[s][j]).hash(&mut h); b(p.ben[s][j]).hash(&mut h); } }
        p.planta.hash(&mut h);
    } else { (b(a.fas), b(a.vel.x), b(a.vel.z)).hash(&mut h); }
    // läget på en millimeter när (det som syns: ~0,1 bildpunkt); en stilla figur darrar annars i fysiken
    // (2026-12-09) på 3 mm när: en stilla figur som darrade en millimeter i fysiken ritades om i var fjärde bild
    for x in [a.pos.x, a.pos.y, a.pos.z] { ((x * 333.0).round() as i32).hash(&mut h); }
    for x in [a.vand, a.vand_vis, a.besatt, a.sjunker, a.stiger, slap_steg(a.slap)] { b(x).hash(&mut h); }
    (a.mun, a.min, a.oga, a.sida).hash(&mut h);
    (a.blink < 0.0, a.sover, a.marke, a.ombord.is_some(), b(v.golv_y(a.pos.x, a.pos.z))).hash(&mut h);
    h.finish()
}

/// Mätning av bildens delar (bara utanför webbläsaren; `bild::tider()`): himlen, marken, listan och ordningen, delarna,
/// resten (pilar, bubblor, text). I wasm gör den ingenting.
struct Matt { #[cfg(not(target_arch = "wasm32"))] t: std::time::Instant }
impl Matt { fn ny() -> Matt { Matt { #[cfg(not(target_arch = "wasm32"))] t: std::time::Instant::now() } } }
thread_local! { static TIDER: std::cell::RefCell<[f64; 5]> = std::cell::RefCell::new([0.0; 5]); }
#[allow(unused_variables)]
fn mat(i: usize, m: &mut Matt) {
    #[cfg(not(target_arch = "wasm32"))] { let n = std::time::Instant::now(); let d = (n - m.t).as_secs_f64() * 1000.0; m.t = n; TIDER.with(|t| t.borrow_mut()[i] += d); }
}
/// summan av tiderna sedan förra anropet (ms): himlen, marken, listan och ordningen, delarna, resten
pub fn tider() -> [f64; 5] { TIDER.with(|t| std::mem::take(&mut *t.borrow_mut())) }
thread_local! { static SLAG: std::cell::RefCell<[f64; 6]> = std::cell::RefCell::new([0.0; 6]); }
#[allow(unused_variables)]
fn slag_mat(i: usize, m: &mut Matt) { #[cfg(not(target_arch = "wasm32"))] { let d = m.t.elapsed().as_secs_f64() * 1000.0; SLAG.with(|t| t.borrow_mut()[i] += d); } }
/// delarnas tid per slag (ms, sedan förra anropet): block, figurer, saker, föremål, regn, övrigt
pub fn slag_tider() -> [f64; 6] { SLAG.with(|t| std::mem::take(&mut *t.borrow_mut())) }

/// en cachad dels text, där varje inre del (efter DEL) också får flytten, så att sidan flyttar alla delarna
fn skriv_delar(s: &mut String, inne: &str, flytt: &str) {
    if !inne.contains(DEL) { s.push_str(inne); return; }
    let mut forst = true;
    for d in inne.split(DEL) { if !forst { s.push_str(DEL); s.push_str(flytt); } s.push_str(d); forst = false; }
}

/// Delar ritade kring (0, 0) flyttas till (x, y): en del som är ett enda element med en matris får flytten i matrisen
/// (kroppsdelarna), andra läggs i en <g transform="translate">. Delens text blir då densamma var den än står, och WebGL
/// ritar den ur sparade trianglar (src/webgl.rs, egen_transform) i stället för att stycka den på nytt varje bild.
fn flytta_delar(s: &mut String, inne: &str, x: f32, y: f32) {
    for (j, d) in inne.split(DEL).enumerate() {
        if j > 0 { s.push_str(DEL); }
        if d.trim().is_empty() { s.push_str(d); continue; }
        // ett enda element (rot) som redan har en transform: flytten läggs först i den (huvudet vrids och skalas, lemmarna
        // har en matris); annars en <g> runt
        let t = d.trim_start();
        if en_rot(t) { if let Some(e) = t.find('>') { if let Some(a) = t[..e].find(" transform=\"") { w!(s, "{} transform=\"translate({} {}) {}", &t[..a], N(x), N(y), &t[a + 12..]); continue; } } }
        w!(s, r#"<g transform="translate({} {})">{d}</g>"#, N(x), N(y));
    }
}

/// en del som är ett enda element (med eller utan barn)
fn en_rot(d: &str) -> bool {
    let b = d.as_bytes(); let (mut i, mut djup, mut rotter) = (0usize, 0i32, 0);
    while i < b.len() {
        if b[i] != b'<' { if djup == 0 && !b[i].is_ascii_whitespace() { return false; } i += 1; continue; }
        if d[i..].starts_with("<!--") { match d[i..].find("-->") { Some(e) => { i += e + 3; continue; } None => return false } }
        let Some(e) = d[i..].find('>').map(|e| i + e) else { return false };
        if b.get(i + 1) == Some(&b'/') { djup -= 1; } else { if djup == 0 { rotter += 1; } if b[e - 1] != b'/' { djup += 1; } }
        i = e + 1;
    }
    rotter == 1 && djup == 0
}

/// Mantelns släp i steg om en halv grad (2026-12-09): det närmar sig sitt mål utan att nå fram, så en stilla figur
/// fick en ny bild i varje bildruta (mätprovet: varje figur ritades om varje bild)
pub fn slap_steg(s: f32) -> f32 { (s * 2.0).round() / 2.0 }

// prov: cachade delar [träffar, ritade om, ändrade, kameran/felet] (nativt)
#[cfg(not(target_arch = "wasm32"))]
thread_local! { pub static TRAFF: std::cell::RefCell<[usize; 4]> = Default::default(); }

// ---- WebGL-läget (2026-12-09): figurerna som poster till grafikkortet, utan SVG-text ----
/// En del för grafikkortet: nyckel (formen), matris, och texten bara om grafikkortet inte redan har formen.
pub struct Post { pub nyckel: u64, pub mat: [f32; 6], pub text: Option<String>, /** streck som trianglar direkt (regnet): ändpunkter, förmultiplicerad färg, bredd */ pub streck: Option<(Vec<[f32; 4]>, [f32; 4], f32)> }
static mut POSTER: Vec<Post> = Vec::new();
/// en scen som ritas inne i en annan (skriftrullen, src/referens.rs): samma väg, men dess sparade delar får egna nycklar, och listorna
/// (posterna, effekterna) fortsätter i stället för att börja om. Effekterna märks (sort | 16): sidan ritar dem i rullens ruta.
static mut FIGBUDGET: usize = usize::MAX; pub fn figurbudget(n: usize) { unsafe { FIGBUDGET = n; } }
static mut NAST: bool = false; pub fn nast() -> bool { unsafe { NAST } } fn salt() -> u64 { if nast() { 0x5EED_A11C_0B0E_7711 ^ ((unsafe { NAST_SIDA } as u64) << 40) } else { 0 } }
/// vilken av de två platserna för en inre scen (den öppna rullen och nästa rulle har var sitt ljus: src/webgl.rs, Sida)
static mut NAST_SIDA: usize = 0; pub fn nast_sida() -> usize { unsafe { NAST_SIDA } }
pub fn rita_inre(v: &Varld, k: &Kamera, sida: usize) -> String { let n = effekt::lista().op.len(); unsafe { NAST = true; NAST_SIDA = sida; } let s = rita(v, k, &[], None, 0.0); unsafe { NAST = false; } for o in &mut effekt::lista().op[n..] { o.sort |= 16; } s }
static mut GL_LAGE: bool = false;
/// sidan: ritar WebGL (1) eller SVG (0) – i WebGL-läget skrivs figurerna som poster i stället för text
#[no_mangle] pub extern "C" fn gl_lage(pa: u32) { unsafe { GL_LAGE = pa != 0; } }
pub fn gl_lage_pa() -> bool { unsafe { GL_LAGE } }
/// bildrutans poster (src/webgl.rs läser dem efter tick)
#[allow(static_mut_refs)]
pub fn poster() -> &'static [Post] { unsafe { &POSTER } }
#[allow(static_mut_refs)]
fn poster_mut() -> &'static mut Vec<Post> { unsafe { &mut POSTER } }

/// en figurs del, sparad: varifrån texten kommer om grafikkortet behöver den
enum Kalla { Lem(rigg::Lem), Text(String) }
struct FigPost { nyckel: u64, mat: [f32; 6], kalla: Kalla }
/// per figur de senaste poserna (högst FIG_POSER): en stilla figurs andning går runt bland samma poser. Förut en enda
/// karta som rensades var 120:e bild – tusentals poser med text släpptes på en gång (5 ms hack, 2026-12-09).
const FIG_POSER: usize = 64;
thread_local! { static FIGURER: std::cell::RefCell<std::collections::HashMap<usize, std::collections::VecDeque<(u64, Vec<FigPost>)>>> = Default::default(); }

fn pose_nyckel(p: &rigg::Pose, h: &mut impl std::hash::Hasher) {
    use std::hash::Hash;
    for x in [p.hx, p.hy, p.kropp, p.hals, p.rot, p.gang] { x.to_bits().hash(h); }
    for s in 0..2 { for j in 0..3 { p.arm[s][j].to_bits().hash(h); p.ben[s][j].to_bits().hash(h); } }
    p.planta.hash(h);
}

/// En person i WebGL-läget: skuggan och figurens delar som poster (en markör "<!--p a-b-->" i bilden). Figuren ritas
/// kring (0, 0) i en avrundad skala (steg om 0,5 %; resten tar matrisen) och sparas per pose och utseende: står den
/// still återanvänds posterna, går den räknas bara lederna om – kapslarna blir matriser, ingen text. false: ritas som
/// förut (besatt, sjunker, tas upp: sällsynt).
fn rita_aktor_gl(s: &mut String, v: &Varld, k: &Kamera, i: usize) -> bool {
    use std::hash::{Hash, Hasher};
    let a = &v.aktorer[i];
    if a.slag != Slag::Person || a.besatt > 0.05 || a.sjunker > 0.0 || a.stiger > 1.2 { return false; }
    let Some((x, y, sc)) = k.proj(a.pos) else { return true };
    let y = y + crate::dop::djup(a) * sc;
    let sc = sc * crate::utseende::langd(&a.ut);
    let start = poster_mut().len();
    // (2026-12-09) skalan i steg om 6 % (förut 0,5 %): figuren är exakt likformig i skalan, så matrisen tar resten (bara
    // konturens bredd blir högst 3 % fel). När kameran gled i djupled gav 0,5 %-stegen nya former för alla figurer.
    let sc_q = 1.06f32.powf((sc.ln() / 1.06f32.ln()).round());
    let f = sc / sc_q;
    // skuggan (i samma steg; resten i matrisen)
    if a.ombord.is_none() && !i_vatten(v.plats, a.pos.x, a.pos.z) && !a.svavar && skuggkvar(v, a) > 0.05 {
        let gy = v.golv_y(a.pos.x, a.pos.z);
        if let Some((gx, gy_, _)) = k.proj(v3(a.pos.x + 0.15, gy, a.pos.z)) {
            let text = format!(r##"<ellipse cx="0" cy="0" rx="{}" ry="{}" fill="url(#kontakt)"/>"##, N(skuggbredd(v, a) * sc_q), N(0.13 * sc_q));
            let nyckel = crate::webgl::post_nyckel(crate::webgl::hash_bytes(text.as_bytes(), crate::webgl::id_hash()), &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);
            let har = crate::webgl::har(nyckel);
            poster_mut().push(Post { nyckel, mat: [f * skuggkvar(v, a), 0.0, 0.0, f * skuggkvar(v, a), gx, gy_], text: if har { None } else { Some(text) }, streck: None });
        }
    }
    let lw = kontur(sc_q);
    let pose = v.pose(i);
    let ans = Ansikte { mun: a.mun, blink: a.blink < 0.0, min: a.min, sover: a.sover || a.marke & 32 > 0, oga: a.oga };
    let vv = if a.vand_vis.abs() < 0.12 { 0.12 * a.vand.signum() } else { a.vand_vis };
    let slap = slap_steg(a.slap);
    let mut h = Fx(0);
    i.hash(&mut h); a.ut.nyckel().hash(&mut h); crate::docka::satt_lage(v, i).hash(&mut h); pose_nyckel(&pose, &mut h);
    for x in [sc_q, vv, slap] { x.to_bits().hash(&mut h); }
    (a.mun, a.min, a.blink < 0.0, a.sover, a.oga, a.sida).hash(&mut h);
    let fnyckel = h.finish();
    FIGURER.with(|c| {
        let mut c = c.borrow_mut();
        let kö = c.entry(if nast() { i + 100_000 * (1 + nast_sida()) } else { i }).or_default();
        // rullens scen (src/referens.rs): högst några nya poser per bildruta. Den som får vänta behåller sin förra pose en bildruta till; i förvärmningen, där inget syns, hoppas hen över
        let mut fnyckel = fnyckel;
        if unsafe { FIGBUDGET } != usize::MAX && !kö.iter().any(|(k, _)| *k == fnyckel) { if unsafe { FIGBUDGET } == 0 { crate::referens::varm().kvar += 1; match kö.back() { Some(f) => fnyckel = f.0, None if crate::referens::varm().osynlig => return, None => {} } } else { unsafe { FIGBUDGET -= 1; } } }
        if !kö.iter().any(|(k, _)| *k == fnyckel) {
            // ritas: kapslarna samlas som data, resten blir text per del
            rigg::LEMMAR.with(|l| *l.borrow_mut() = Some(vec![]));
            let mut t = String::new();
            rigg::rita_person(&mut t, &a.ut, &pose, 0.0, 0.0, sc_q / 100.0, vv, &ans, slap, lw);
            let lemmar = rigg::LEMMAR.with(|l| l.borrow_mut().take()).unwrap_or_default();
            let mut fp = vec![];
            for d in t.split(DEL) {
                if let Some(r) = d.strip_prefix("<!--L ") {
                    let Some(j) = r.split("-->").next().and_then(|x| x.parse::<usize>().ok()) else { continue };
                    let Some(l) = lemmar.get(j) else { continue };
                    let mut hb = Fx(0);
                    (l.form, l.kontur, &l.farg, (l.bredd * 100.0).round() as i32).hash(&mut hb);
                    fp.push(FigPost { nyckel: crate::webgl::post_nyckel(hb.finish(), &l.mat), mat: l.mat, kalla: Kalla::Lem(l.clone()) });
                } else if !d.trim().is_empty() {
                    // en del med en egen transform (huvudet, ärmen): formen utan transformen, transformen som matris
                    let (mat, text) = crate::webgl::dela_transform(d).unwrap_or(([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], d.to_string()));
                    let mut bas = crate::webgl::hash_bytes(text.as_bytes(), 0x51);
                    if text.contains("url(") || text.contains("href") { bas ^= crate::webgl::id_hash(); }
                    fp.push(FigPost { nyckel: crate::webgl::post_nyckel(bas, &mat), mat, kalla: Kalla::Text(text) });
                }
            }
            if kö.len() >= FIG_POSER { kö.pop_front(); }
            kö.push_back((fnyckel, fp));
        }
        let fp = &kö.iter().find(|(k, _)| *k == fnyckel).unwrap().1;
        for p in fp.iter() {
            let m = p.mat;
            let mat = [m[0] * f, m[1] * f, m[2] * f, m[3] * f, m[4] * f + x, m[5] * f + y];
            let text = if crate::webgl::har(p.nyckel) { None } else { Some(match &p.kalla { Kalla::Lem(l) => rigg::lem_text(l), Kalla::Text(t) => t.clone() }) };
            poster_mut().push(Post { nyckel: p.nyckel, mat, text, streck: None });
        }
    });
    w!(s, "<!--p {}-{}-->", start, poster_mut().len());
    true
}
/// ny bild: posterna töms, figurer som inte syntes på länge glöms
fn poster_ny_bild() {
    poster_mut().clear();
}

/// (2026-12-09) En del som ligger i ett plan (ett blocks yta, marken): när kameran går i sidled eller höjdled avbildas
/// planet exakt affint (ren nålhålskamera, ingen vridning), så delen ritas en gång och flyttas sedan med en matris ur
/// tre punkter i planet – den behöver inte ritas om när felet syns. Bara i WebGL-läget (SVG-sidan flyttar bara).
/// `skev`: hur mycket matrisen får vrida och sträcka (markens fläckar är små ovaler i bilden, inte ritade i planet: de
/// får bara skevas lite; ett blocks ytor är helt i sitt plan)
fn cachad_plan(s: &mut String, k: &Kamera, id: u64, giltig: u64, plan: [V3; 3], marg: f32, skev: f32, rita: impl Fn(&mut String, &Kamera)) {
    let id = id ^ salt();
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        let n = c.0;
        if let Some(e) = c.1.get_mut(&id) {
            // (2026-12-09) också när kameran går i djupled eller zoomar (W/S): då är planets bild inte längre exakt affin,
            // så felet mäts i planets fjärde hörn (p1 + p2 − p0) – högst 0,4 bildpunkter. Förut ritades allt om i varje
            // bild så länge kameran gled i djupled (300–800 nya delar per bild, användarens logg).
            if e.giltig == giltig {
                let kr = Kamera { pos: e.cam, skak: e.skak, f: e.f, ..*k };
                // punkterna flyttas i planet så att de ligger framför båda kamerorna (en yta som sträcker sig förbi kameran
                // gav annars inget svar och ritades om i varje bild)
                let plan = framfor(plan, e.cam.z.min(k.pos.z) - 1.0);
                // samma kamera, eller planet helt bakom kameran (syns inte): delen som den är
                let samma = e.cam == k.pos && e.f == k.f && e.skak == k.skak;
                let bakom = plan.iter().all(|q| q.z > k.pos.z - 0.25 && q.z > e.cam.z - 0.25);
                if samma || bakom { s.push_str("<!--t 0 0-->"); skriv_delar(s, &e.inne, "<!--t 0 0-->"); e.sedd = n; return; }
                let p3 = v3(plan[1].x + plan[2].x - plan[0].x, plan[1].y + plan[2].y - plan[0].y, plan[1].z + plan[2].z - plan[0].z);
                if let (Some(a), Some(g3), Some(n3)) = (affin(&kr, k, &plan), kr.proj(p3), k.proj(p3)) {
                    let fel4 = ((a[0] * g3.0 + a[2] * g3.1 + a[4] - n3.0).powi(2) + (a[1] * g3.0 + a[3] * g3.1 + a[5] - n3.1).powi(2)).sqrt();
                    // flytten av bildens mitt får inte vara större än marginalen delen ritades med
                    let (mx, my) = (k.w / 2.0, k.h / 2.0);
                    let (tx, ty) = (a[0] * mx + a[2] * my + a[4] - mx, a[1] * mx + a[3] * my + a[5] - my);
                    // skevningen: hur långt från en ren förstoring och vridning (som små figurer tål – de ska bli större när
                    // kameran kommer närmare)
                    let skala = ((a[0] * a[3] - a[1] * a[2]).abs().sqrt()).max(1e-4);
                    let avvik = ((a[0] - a[3]).abs() + (a[1] + a[2]).abs()) / 2.0 / skala;
                    let inom = |f: f32| avvik <= skev * f && fel4 <= 0.4 * f && tx.abs() <= marg * k.w * f.min(1.5) + 0.01 && ty.abs() <= marg * k.h * f.min(1.5) + 0.01;
                    if inom(1.0) || (inom(3.0) && far_vanta()) {
                        let m = format!("<!--m {} {} {} {} {} {}-->", a[0], a[1], a[2], a[3], a[4], a[5]);
                        s.push_str(&m); skriv_delar(s, &e.inne, &m); e.sedd = n; return;
                    }
                }
            }
        }
        if c.1.contains_key(&id) { ta_omritning(); omritad(); #[cfg(not(target_arch = "wasm32"))] if std::env::var("VEM").is_ok() { eprintln!("plan skev {skev}"); } }
        let mut inne = String::new(); rita(&mut inne, k);
        s.push_str("<!--t 0 0-->"); skriv_delar(s, &inne, "<!--t 0 0-->");
        c.1.insert(id, Cachad { cam: k.pos, f: k.f, skak: k.skak, giltig, dmin: 0.0, dmax: 0.0, inne, sedd: n });
    });
}
/// matrisen som för planets bild i kameran `fran` till bilden i `till` (tre punkter i planet; None om någon är bakom)
fn affin(fran: &Kamera, till: &Kamera, p: &[V3; 3]) -> Option<[f32; 6]> {
    let (a0, a1, a2) = (fran.proj(p[0])?, fran.proj(p[1])?, fran.proj(p[2])?);
    let (b0, b1, b2) = (till.proj(p[0])?, till.proj(p[1])?, till.proj(p[2])?);
    // [a c e; b d f] · (x, y, 1) = punkten i nya bilden: två linjära system 3 × 3 med samma matris
    let det = (a1.0 - a0.0) * (a2.1 - a0.1) - (a2.0 - a0.0) * (a1.1 - a0.1);
    if det.abs() < 1e-6 { return None; }
    let (ux, uy, vx, vy) = (a1.0 - a0.0, a1.1 - a0.1, a2.0 - a0.0, a2.1 - a0.1);
    let los = |q0: f32, q1: f32, q2: f32| { let (d1, d2) = (q1 - q0, q2 - q0); let a = (d1 * vy - d2 * uy) / det; let b = (d2 * ux - d1 * vx) / det; (a, b, q0 - a * a0.0 - b * a0.1) };
    let (a, c, e) = los(b0.0, b1.0, b2.0);
    let (b, d, f) = los(b0.1, b1.1, b2.1);
    Some([a, b, c, d, e, f])
}

/// Ett block i WebGL-läget: varje synlig yta en egen del i sitt plan (cachad_plan), så att blocket inte ritas om när
/// kameran går – förut ritades ett tjugotal block om i varje bild när kameran följde figuren.
fn rita_block_plan(s: &mut String, k: &Kamera, b: &crate::varld::Block, i: usize) {
    let (c, h) = (b.c, b.h);
    let geo = hash(&[b.c.x, b.c.y, b.c.z, b.h.x, b.h.y, b.h.z, b.sort as f32].map(f32::to_bits));
    let pkt = |x: f32, y: f32, z: f32| v3(c.x + x * h.x, c.y + y * h.y, c.z + z * h.z);
    let ytor: [(u8, bool, [V3; 3]); 4] = [
        (1, k.pos.x < c.x - h.x, [pkt(-1.0, -1.0, 1.0), pkt(-1.0, -1.0, -1.0), pkt(-1.0, 1.0, 1.0)]),
        (2, k.pos.x > c.x + h.x, [pkt(1.0, -1.0, 1.0), pkt(1.0, -1.0, -1.0), pkt(1.0, 1.0, 1.0)]),
        (4, k.pos.y > c.y + h.y, [pkt(-1.0, 1.0, 1.0), pkt(1.0, 1.0, 1.0), pkt(-1.0, 1.0, -1.0)]),
        (8, true, [pkt(-1.0, -1.0, 1.0), pkt(1.0, -1.0, 1.0), pkt(-1.0, 1.0, 1.0)]),
    ];
    let mut forst = true;
    for (bit, syns, plan) in ytor {
        if !syns { continue; }
        if !forst { s.push_str(DEL); } forst = false;
        cachad_plan(s, k, hash(&(1u8, i, bit)), geo, plan, f32::INFINITY, 0.3, |s, kk| rita_block_ytor(s, kk, b, bit));
    }
}

/// prov (nativt): delar som ritades om i cachen sedan förra frågan
#[cfg(not(target_arch = "wasm32"))]
thread_local! { static OMRITADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
#[cfg(not(target_arch = "wasm32"))]
pub fn omritade_ta() -> usize { OMRITADE.with(|c| c.replace(0)) }
#[cfg(not(target_arch = "wasm32"))]
fn omritad() { OMRITADE.with(|c| c.set(c.get() + 1)); }
#[cfg(target_arch = "wasm32")]
fn omritad() {}

/// (2026-12-09) Omritningar av delar som redan finns, per bild: när kameran gick behövde ibland 20–40 delar ritas om i
/// samma bild (husens sidor, markens band), så var femte bild tog dubbelt så lång tid. I WebGL-läget ritas högst
/// OMRITA_PER_BILD om per bild; de andra visas en bild till med den gamla bilden flyttad – så länge felet är högst tre
/// gånger det tillåtna (sedan ritas den om ändå).
const OMRITA_PER_BILD: usize = 4;
thread_local! { static OMRITA_KVAR: std::cell::Cell<usize> = const { std::cell::Cell::new(OMRITA_PER_BILD) }; }
/// får en del som redan finns vänta en bild till? (tar annars en omritning ur bildens budget)
fn far_vanta() -> bool { gl_lage_pa() && OMRITA_KVAR.with(|c| c.get() == 0) }
fn ta_omritning() { OMRITA_KVAR.with(|c| c.set(c.get().saturating_sub(1))); }

/// Tre punkter i ett plan, flyttade inom planet tills alla (och det fjärde hörnet) ligger på z ≤ `zmax` (framför
/// kameran). Ett plan med fast z (en framsida) flyttas inte: ligger det bakom kameran syns det inte.
fn framfor(p: [V3; 3], zmax: f32) -> [V3; 3] {
    let (u, v) = (p[1] - p[0], p[2] - p[0]);
    // riktningen i planet där z minskar mest
    let w = v3(-(u.x * u.z + v.x * v.z), -(u.y * u.z + v.y * v.z), -(u.z * u.z + v.z * v.z));
    if w.z > -1e-6 { return p; }
    let p3 = p[1] + v;
    let hogst = p.iter().map(|q| q.z).fold(p3.z, f32::max);
    if hogst <= zmax { return p; }
    let s = (hogst - zmax) / -w.z;
    [p[0] + w * s, p[1] + w * s, p[2] + w * s]
}
