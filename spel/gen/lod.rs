#!/usr/bin/env rx
//! gen: table: detaljnivåer för målade motiv – lib/klad_egypten.bin (KLAD-format: ytor, penseldrag, blad) →
//!   lib/klad_lod.bin (samma format, ett motiv per oktav: NAMNo5 … NAMNo9 = 32 … 512 bildpunkter brett på skärmen)
//!   + ut/lod/RAPPORT.md (trianglar före/efter och beviset per motiv och oktav)
//! Varför (2026-12-15, användaren: "en generell lösning … så att det fungerar mer eller mindre över allt"): ett målat
//! motiv är ~1 100 penselfläckar i lager (KLAD-huset ~8 700 trianglar); på 100 bildpunkters bredd syns bara det översta.
//! För varje oktav:
//!   1. konturerna förenklas till en halv bildpunkt (Douglas–Peucker), fläckar under en halv bildpunkt fyller inget;
//!   2. lagren plattas till uppifrån (i_overlay): det som är helt dolt under täckande fläckar finns inte i bilden;
//!   3. färger som ögat inte skiljer i den storleken slås ihop (avstånd i Lab under D) och slås samman till en yta;
//!   4. BEVIS: originalet och den lätta versionen ritas i oktavens övre storlek (rsvg) och jämförs bildpunkt för
//!      bildpunkt; den lättaste versionen som klarar gränserna väljs, annars originalet (aldrig något som syns fel).
//! Inget tas bort ur banan: samma hus på samma plats, bara färre trianglar för det som inte syns.
//! use: par
//! rx gen/lod.rs [MOTIVPREFIX ...] – förval: alla motiv i filen
---
[dependencies]
i_overlay = "9"
image = { version = "0.25", default-features = false, features = ["png"] }
---
#[path = "../src/klad_drag.rs"] mod drag;
use drag::{Del, Motiv};
use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;
use i_overlay::mesh::float::outline::offset::OutlineOffset;
use i_overlay::mesh::float::style::OutlineStyle;

type P = [f64; 2];
type Shape = Vec<Vec<P>>;

// gränserna för beviset (andel bildpunkter, i oktavens övre storlek)
const OKTAVER: &[i32] = &[5, 6, 7, 8, 9]; // 32 … 512 bildpunkter bred (övre gräns: dubbla)
// färger slås inte ihop (2026-12-15: ihopslagning gav inga färre trianglar men suddade väggens struktur – provat 4–18 Lab);
// koden står kvar (grupper) om ett motiv med många nästan lika färger behöver den
const FARGSTEG: &[f32] = &[0.0];
// beviset (2026-12-15): medel-ΔE (Lab) under den minsta märkbara skillnaden (JND ≈ 2,3) och inga fläckar – samma regel
// som synprovet dev/kullning.rs: ingen ruta om 6×6 där minst 29 punkter skiljer mer än 48/255 (en saknad eller felfärgad detalj)
const MAX_DE: f64 = 2.0;
const TACKER: u8 = 230;
// toleransen i bildpunkter (i oktavens övre storlek; nere i oktaven är den hälften så stor på skärmen)
const TOL_PX: f64 = 0.5;
let MIN_YTA_PX: f64 = env_or("MINYTA", "0").parse().unwrap_or(0.0);       // alfa från vilken en fläck räknas som täckande

let alla = drag::packa_upp(&std::fs::read("lib/klad_egypten.bin")?);
let urval: Vec<String> = args();
let motiv: Vec<Motiv> = alla.into_iter().filter(|m| urval.is_empty() || urval.iter().any(|p| m.namn.starts_with(p.as_str()))).collect();
check!(!motiv.is_empty(), "inga motiv");
mkdir("ut/lod")?;

// ---- geometri ----
fn dp(p: &[P], tol: f64) -> Vec<P> {
    if p.len() < 4 { return p.to_vec(); }
    let mut behall = vec![false; p.len()]; behall[0] = true; *behall.last_mut().unwrap() = true;
    let mut st = vec![(0usize, p.len() - 1)];
    while let Some((a, b)) = st.pop() {
        if b <= a + 1 { continue; }
        let (dx, dy) = (p[b][0] - p[a][0], p[b][1] - p[a][1]); let l = (dx * dx + dy * dy).sqrt();
        let (mut mi, mut md) = (0, 0.0f64);
        for i in a + 1..b { let d = if l < 1e-9 { ((p[i][0] - p[a][0]).powi(2) + (p[i][1] - p[a][1]).powi(2)).sqrt() } else { ((p[i][0] - p[a][0]) * dy - (p[i][1] - p[a][1]) * dx).abs() / l }; if d > md { md = d; mi = i; } }
        if md > tol { behall[mi] = true; st.push((a, mi)); st.push((mi, b)); }
    }
    p.iter().zip(behall).filter(|x| x.1).map(|x| *x.0).collect()
}
fn utstrackning(r: &[P]) -> f64 { let (mut a, mut b, mut c, mut d) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN); for p in r { a = a.min(p[0]); b = b.max(p[0]); c = c.min(p[1]); d = d.max(p[1]); } (b - a).max(d - c) }
/// en del som ringar (penseldrag och blad blir slutna ytor, som i motiv_svg)
fn ringar(d: &Del) -> Shape {
    match d {
        Del::Yta { ringar, .. } => ringar.iter().map(|r| r.iter().map(|p| [p.0 as f64, p.1 as f64]).collect()).collect(),
        Del::Band { pkt, .. } => { if pkt.len() < 2 { let p = pkt[0]; let r = p.2.max(0.3) as f64; return vec![(0..8).map(|i| { let a = i as f64 * std::f64::consts::TAU / 8.0; [p.0 as f64 + a.cos() * r, p.1 as f64 + a.sin() * r] }).collect()]; }
            vec![drag::band_kant(pkt).iter().map(|p| [p.0 as f64, p.1 as f64]).collect()] }
        Del::Blad { a, b, w, .. } => {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt().max(1e-3); let (nx, ny) = (-dy / l * w * 2.0, dx / l * w * 2.0);
            let kontroll = |s: f32| (a.0 + dx / 2.0 + nx * s, a.1 + dy / 2.0 + ny * s);
            let q = |c: (f32, f32), t: f32| { let u = 1.0 - t; [(u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0) as f64, (u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1) as f64] };
            let mut r: Vec<P> = (0..=8).map(|i| q(kontroll(1.0), i as f32 / 8.0)).collect();
            r.extend((1..8).rev().map(|i| q(kontroll(-1.0), i as f32 / 8.0))); vec![r]
        }
    }
}
fn trianglar(former: &[Shape]) -> usize { former.iter().map(|s| { let n: usize = s.iter().map(|r| r.len()).sum(); (n + 2 * s.len().saturating_sub(1)).saturating_sub(2) }).sum() }
fn trianglar_motiv(m: &Motiv) -> usize { trianglar(&m.delar.iter().map(ringar).collect::<Vec<_>>()) }
/// förenkla en form: ringar under `tol` bort (ytterkonturen under tol: hela formen bort), resten Douglas–Peucker
fn forenkla(s: &Shape, tol: f64) -> Option<Shape> {
    let mut ut = vec![];
    for (i, r) in s.iter().enumerate() {
        if utstrackning(r) < tol { if i == 0 { return None; } continue; }
        let mut q = r.clone(); if q.len() > 1 && q[0] == q[q.len() - 1] { q.pop(); }
        let k = dp(&q, tol); if k.len() >= 3 { ut.push(k); } else if i == 0 { return None; }
    }
    if ut.is_empty() { None } else { Some(ut) }
}

// ---- färger (Lab, för att avgöra vad ögat skiljer) ----
fn lab(c: [u8; 4]) -> [f32; 3] {
    let f = |v: u8| { let v = v as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    let (r, g, b) = (f(c[0]), f(c[1]), f(c[2]));
    let (x, y, z) = ((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505, 0.2126 * r + 0.7152 * g + 0.0722 * b, (0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
    let h = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    [116.0 * h(y) - 16.0, 500.0 * (h(x) - h(y)), 200.0 * (h(y) - h(z))]
}
/// paletten i grupper: täckande färger närmare än `d` (Lab) i samma grupp (vägt medel); genomskinliga för sig
fn grupper(m: &Motiv, d: f32) -> (Vec<usize>, Vec<[u8; 4]>) {
    let mut antal = vec![0usize; m.palett.len()]; for x in &m.delar { if let Some(a) = antal.get_mut(x.farg() as usize) { *a += 1; } }
    let mut ordning: Vec<usize> = (0..m.palett.len()).collect(); ordning.sort_by_key(|i| std::cmp::Reverse(antal[*i]));
    let mut grupp = vec![usize::MAX; m.palett.len()]; let mut farger: Vec<[u8; 4]> = vec![]; let mut medlem: Vec<Vec<usize>> = vec![];
    for &i in &ordning {
        let c = m.palett[i];
        let hit = if c[3] < TACKER || d <= 0.0 { None } else { (0..farger.len()).find(|&g| farger[g][3] >= TACKER && { let (a, b) = (lab(farger[g]), lab(c)); ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt() < d }) };
        match hit { Some(g) => { grupp[i] = g; medlem[g].push(i); } None => { grupp[i] = farger.len(); farger.push(c); medlem.push(vec![i]); } }
    }
    // gruppens färg: medlet vägt med hur många fläckar som har den
    for (g, ms) in medlem.iter().enumerate() {
        let w: usize = ms.iter().map(|i| antal[*i].max(1)).sum();
        let mut s = [0f32; 4]; for &i in ms { for k in 0..4 { s[k] += m.palett[i][k] as f32 * antal[i].max(1) as f32; } }
        farger[g] = [0, 1, 2, 3].map(|k| (s[k] / w as f32).round() as u8);
        if ms.len() == 1 { farger[g] = m.palett[ms[0]]; }
    }
    (grupp, farger)
}

// ---- den lätta versionen ----
fn latt(m: &Motiv, tol: f64, d: f32, min_yta: f64) -> Motiv {
    let (grupp, farger) = grupper(m, d);
    let mut tackt: Vec<Shape> = vec![];
    // exakt täckt (utan krympning): avgör om en bit syns alls; remsor som bara finns för att täckt räknas krympt ligger
    // helt under biten ovanför och tas inte med
    let mut exakt: Vec<Shape> = vec![];
    let yta = |s: &Shape| s.iter().map(|r| { let mut a = 0.0; for i in 0..r.len() { let (p, q) = (r[i], r[(i + 1) % r.len()]); a += p[0] * q[1] - q[0] * p[1]; } a / 2.0 }).sum::<f64>().abs();
    // per grupp: synliga bitar (täckande) / genomskinliga i målarordning
    let mut synligt: Vec<Vec<Shape>> = vec![vec![]; farger.len()];
    let mut ordnat: Vec<(usize, usize, Shape, bool)> = vec![]; // (målarordning, grupp, bit) – underst först när de vänds
    let mut genomsk: Vec<(usize, Shape)> = vec![];
    for (nr, del) in m.delar.iter().enumerate().rev() {
        let g = grupp.get(del.farg() as usize).copied().unwrap_or(0);
        let tunn = false; // (provat 2026-12-15: förenkla penseldragens mittlinje i stället – sämre: fler trianglar, större skillnad)
        let Some(s) = forenkla(&ringar(del), tol) else { continue };
        let strikt: Vec<Shape> = if exakt.is_empty() { vec![s.clone()] } else { s.overlay(&exakt, OverlayRule::Difference, FillRule::NonZero) };
        let syns_alls: f64 = strikt.iter().map(|x| yta(x)).sum();
        let litet = (0.02 * tol * tol).max(min_yta);
        let syns: Vec<Shape> = if syns_alls < litet { vec![] } else if tackt.is_empty() { vec![s.clone()] } else {
            s.overlay(&tackt, OverlayRule::Difference, FillRule::NonZero).into_iter()
                .filter(|bit| { let delen: Vec<Shape> = bit.overlay(&strikt, OverlayRule::Intersect, FillRule::NonZero); delen.iter().map(|x| yta(x)).sum::<f64>() >= litet }).collect() };
        if farger[g][3] >= TACKER {
            for x in &syns { ordnat.push((nr, g, x.clone(), tunn)); }
            synligt[g].extend(syns);
            // det som täcker räknas en kvarts tolerans in från kanten: lagret under fortsätter då in under kanten och
            // ingen fog (kantutjämning, förenklade grannar) kan visa bakgrunden
            let krympt: Vec<Shape> = s.outline(&OutlineStyle::new(-tol * 0.25));
            exakt = if exakt.is_empty() { s.overlay(&Vec::<Vec<P>>::new(), OverlayRule::Subject, FillRule::NonZero) } else { exakt.overlay(&s, OverlayRule::Union, FillRule::NonZero) };
            if !krympt.is_empty() { tackt = if tackt.is_empty() { krympt.overlay(&Vec::<Vec<P>>::new(), OverlayRule::Subject, FillRule::NonZero) } else { tackt.overlay(&krympt, OverlayRule::Union, FillRule::NonZero) }; }
        } else { for x in syns { genomsk.push((g, x)); } }
    }
    let mut delar = vec![];
    // grundmålning: hela den täckta silhuetten först, i den färg som täcker mest – fogarna mellan bitarna (kantutjämning,
    // förenklade grannkanter) visar då husets färg i stället för bakgrunden
    let mut farger = farger;
    if !tackt.is_empty() {
        // grundfärgen: den med störst synlig yta (inte flest fläckar – det är ofta tunna tuschdrag)
        let yta = |r: &Vec<P>| { let mut a = 0.0; for i in 0..r.len() { let (p, q) = (r[i], r[(i + 1) % r.len()]); a += p[0] * q[1] - q[0] * p[1]; } a / 2.0 };
        let ant: Vec<i64> = synligt.iter().map(|b| b.iter().map(|s| s.iter().map(|r| yta(r)).sum::<f64>().abs()).sum::<f64>() as i64).collect();
        let bas = (0..farger.len()).max_by_key(|g| ant[*g]).unwrap_or(0);
        let mut c = farger[bas]; c[3] = 255; farger.push(c); let gb = (farger.len() - 1) as u8;
        for s in &tackt { if let Some(f) = forenkla(s, tol) { delar.push(Del::Yta { farg: gb, ringar: f.iter().map(|r| r.iter().map(|p| (p[0] as f32, p[1] as f32)).collect()).collect() }); } }
    }
    let _ = &synligt;
    for (_, g, s, tunn) in ordnat.into_iter().rev() { if let Some(f) = (if tunn { Some(s) } else { forenkla(&s, tol) }) { delar.push(Del::Yta { farg: g as u8, ringar: f.iter().map(|r| r.iter().map(|p| (p[0] as f32, p[1] as f32)).collect()).collect() }); } }
    // genomskinliga sist, i målarordning (de låg överst av det som syns genom dem)
    for (g, s) in genomsk.into_iter().rev() { if let Some(f) = forenkla(&s, tol) { delar.push(Del::Yta { farg: g as u8, ringar: f.iter().map(|r| r.iter().map(|p| (p[0] as f32, p[1] as f32)).collect()).collect() }); } }
    Motiv { namn: m.namn.clone(), palett: farger, delar }
}

// ---- beviset ----
fn ram(m: &Motiv) -> [f64; 4] {
    let (mut a, mut b, mut c, mut e) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for d in &m.delar { for r in ringar(d) { for p in r { a = a.min(p[0]); b = b.max(p[0]); c = c.min(p[1]); e = e.max(p[1]); } } }
    [a - 2.0, c - 2.0, b - a + 4.0, e - c + 4.0]
}
fn rita(m: &Motiv, v: [f64; 4], bredd: u32, fil: &str) -> Option<image::RgbaImage> {
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {} {}" width="{bredd}"><rect x="{}" y="{}" width="{}" height="{}" fill="#fff"/>{}</svg>"##, v[0], v[1], v[2], v[3], v[0], v[1], v[2], v[3], drag::motiv_svg(m));
    std::fs::write(format!("{fil}.svg"), svg).ok()?;
    std::process::Command::new("rsvg-convert").args([format!("{fil}.svg"), "-o".into(), format!("{fil}.png")]).status().ok()?;
    image::open(format!("{fil}.png")).ok().map(|i| i.to_rgba8())
}
/// medel-ΔE (Lab, CIE76) och andel bildpunkter med ΔE > 10 – räknat över motivets bildpunkter
fn jamfor_de(a: &image::RgbaImage, b: &image::RgbaImage) -> (f64, f64) {
    let (mut n, mut stor, mut summa) = (0usize, 0usize, 0f64);
    for (p, q) in a.pixels().zip(b.pixels()) {
        let vit = |r: &image::Rgba<u8>| r.0[0] > 250 && r.0[1] > 250 && r.0[2] > 250;
        if vit(p) && vit(q) { continue; }
        n += 1;
        let (x, y) = (lab(p.0), lab(q.0)); let d = (((x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2) + (x[2] - y[2]).powi(2)) as f64).sqrt();
        if d > 10.0 { stor += 1; } summa += d;
    }
    if n == 0 { (0.0, 0.0) } else { (stor as f64 / n as f64, summa / n as f64) }
}
/// (andel bildpunkter som skiljer > 40/255, medelskillnad) – räknat över motivets bildpunkter (inte den vita bakgrunden)
fn flackar(a: &image::RgbaImage, b: &image::RgbaImage) -> usize {
    let (w, h) = a.dimensions(); let mut n = 0;
    for by in 0..h / 6 { for bx in 0..w / 6 { let mut k = 0; for yy in 0..6 { for xx in 0..6 { let (p, q) = (a.get_pixel(bx * 6 + xx, by * 6 + yy), b.get_pixel(bx * 6 + xx, by * 6 + yy)); if p.0.iter().zip(q.0.iter()).take(3).any(|(m, j)| (*m as i32 - *j as i32).abs() > 48) { k += 1; } } } if k >= 29 { n += 1; } } }
    n
}
fn jamfor(a: &image::RgbaImage, b: &image::RgbaImage) -> (f64, f64) {
    let (mut n, mut stor, mut summa) = (0usize, 0usize, 0f64);
    for (p, q) in a.pixels().zip(b.pixels()) {
        let vit = |r: &image::Rgba<u8>| r.0[0] > 250 && r.0[1] > 250 && r.0[2] > 250;
        if vit(p) && vit(q) { continue; }
        n += 1;
        let d = p.0.iter().zip(q.0.iter()).take(3).map(|(x, y)| (*x as i32 - *y as i32).abs()).max().unwrap();
        if d > 40 { stor += 1; } summa += d as f64;
    }
    if n == 0 { (0.0, 0.0) } else { (stor as f64 / n as f64, summa / n as f64) }
}

// ---- för varje motiv och oktav ----
let rader: Vec<(String, usize, Vec<(i32, usize, f32, f64, f64)>, Vec<Motiv>)> = motiv.par_iter().map(|m| {
    let fore = trianglar_motiv(m);
    let v = ram(m);
    let halv = drag::halv_bredd(m).max(1.0) as f64;
    let mut val = vec![]; let mut ut = vec![];
    for &o in OKTAVER {
        // oktaven [2^o, 2^(o+1)) bildpunkter brett: toleransen och beviset för den övre gränsen (störst, syns mest)
        let bredd_px = 2f64.powi(o + 1);
        let k = bredd_px / (2.0 * halv); let tol = TOL_PX / k;
        let w_bild = (v[2] * k).ceil().max(8.0) as u32;
        let fil = format!("/tmp/lod-{}-{o}", m.namn);
        let Some(orig) = rita(m, v, w_bild, &format!("{fil}-orig")) else { continue };
        let mut bast: Option<(usize, f32, f64, f64, Motiv)> = None;
        // grövst först; klarar den inte beviset: halva toleransen, sedan en fjärdedel (finare = närmare originalet)
        for (steg, &d) in [1.0f64, 0.5, 0.25].iter().flat_map(|f| FARGSTEG.iter().map(move |d| (*f, d))) {
            if bast.is_some() { break; }
            let tol = tol * steg;
            let l = latt(m, tol, d, MIN_YTA_PX * (tol / (TOL_PX * steg)).powi(2));
            let Some(bild) = rita(&l, v, w_bild, &format!("{fil}-{d}")) else { continue };
            let (andel, medel) = jamfor(&orig, &bild);
            let t = trianglar_motiv(&l);
            if std::env::var("LODVISA").is_ok() { let (da, dm) = jamfor_de(&orig, &bild); eprintln!("  {} {}px tol {:.2} px: {t} trianglar, ΔE medel {dm:.2}, ΔE>10 {:.2} %, fläckar {}", m.namn, 1 << (o + 1), TOL_PX * steg, da * 100.0, flackar(&orig, &bild)); let _ = (andel, medel); }
            let (_, de) = jamfor_de(&orig, &bild); let fl = flackar(&orig, &bild);
            if de <= MAX_DE && fl == 0 && bast.as_ref().map_or(true, |b| t < b.0) { bast = Some((t, d, andel, de, l)); }
        }
        match bast {
            Some((t, d, andel, medel, mut l)) if t < fore => { l.namn = format!("{}o{o}", m.namn); val.push((o, t, d, andel, medel)); ut.push(l); }
            _ => { let mut l = m.clone(); l.namn = format!("{}o{o}", m.namn); val.push((o, fore, -1.0, 0.0, 0.0)); ut.push(l); }
        }
    }
    (m.namn.clone(), fore, val, ut)
}).collect();

let mut rapport = String::from("# Detaljnivåer (GENERATED by gen/lod.rs: do not edit)\n\nTrianglar per motiv i varje oktav (bredd på skärmen); D −1: originalet behölls (inget klarade beviset); bevis i oktavens övre storlek: andel bildpunkter som skiljer > 40/255 och medel-ΔE (gräns 2,0; JND ≈ 2,3), inga fläckar.\n\n| motiv | original | 32–64 px | 64–128 | 128–256 | 256–512 | 512–1024 |\n|---|---|---|---|---|---|---|\n");
let mut alla_ut = vec![];
for (namn, fore, val, ut) in rader {
    rapport.push_str(&format!("| {namn} | {fore} |{}\n", val.iter().map(|(_, t, d, a, me)| format!(" {t} ({}{:.2} %, ΔE {me:.2}) |", if *d < 0.0 { "original, " } else { "" }, a * 100.0)).collect::<String>()));
    println!("{namn}: {fore} trianglar → {}", val.iter().map(|(o, t, d, _, _)| format!("{}px {t}{}", 1 << (o + 1), if *d < 0.0 { "*" } else { "" })).collect::<Vec<_>>().join(", "));
    alla_ut.extend(ut);
}
write("ut/lod/RAPPORT.md", &rapport)?;
std::fs::write("lib/klad_lod.bin", drag::packa(&alla_ut))?;
println!("→ lib/klad_lod.bin ({} motiv, {} kB), ut/lod/RAPPORT.md", alla_ut.len(), std::fs::metadata("lib/klad_lod.bin")?.len() / 1024);
