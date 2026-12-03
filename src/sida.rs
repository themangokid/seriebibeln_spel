//! Sidlayout: rutor i rader, ram, titel, defs (konturfilter + använda symboler).
use crate::manus::{Dokument, Ruta, Sida};
use crate::pack::Bibliotek;
use crate::palett::p;
use crate::ruta::{font, rita_ruta, stil, Kontext};
use crate::svg::{esc, N};
use std::collections::BTreeSet;
use std::fmt::Write;
macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }

pub const PW: f32 = 1000.0;
pub const PH: f32 = 1414.0;

pub struct Placering<'a> { pub ruta: &'a Ruta, pub x: f32, pub y: f32, pub w: f32, pub h: f32 }

fn monster(n: usize) -> Vec<usize> {
    match n { 1 => vec![1], 2 => vec![1, 1], 3 => vec![1, 2], 4 => vec![2, 2], 5 => vec![2, 1, 2], 6 => vec![2, 2, 2], 7 => vec![2, 1, 2, 2], 8 => vec![2, 2, 2, 2], 9 => vec![3, 3, 3], _ => vec![2; n.div_ceil(2)] }
}
pub fn placera(rutor: &[Ruta], marg: f32, glapp: f32, topp: f32) -> Vec<Placering<'_>> {
    let m = monster(rutor.len());
    let mut rader: Vec<Vec<&Ruta>> = Vec::new();
    let (mut i, mut mi) = (0, 0);
    while i < rutor.len() {
        if rutor[i].bred { rader.push(vec![&rutor[i]]); i += 1; mi += 1; continue; }
        let mut n = *m.get(mi).unwrap_or(&2); mi += 1;
        let mut rad = Vec::new();
        while n > 0 && i < rutor.len() && !rutor[i].bred { rad.push(&rutor[i]); i += 1; n -= 1; }
        rader.push(rad);
    }
    let rh = (PH - marg * 2.0 - topp - glapp * (rader.len() as f32 - 1.0)) / rader.len() as f32;
    let mut ut = Vec::new();
    for (ri, rad) in rader.iter().enumerate() {
        let y = marg + topp + ri as f32 * (rh + glapp);
        let bw = PW - marg * 2.0 - glapp * (rad.len() as f32 - 1.0);
        let mut x = marg;
        for (k, r) in rad.iter().enumerate() {
            // varierade bredder ger seriekänsla
            let v = if rad.len() == 2 { if ri % 2 == 1 { [0.42, 0.58][k] } else { [0.58, 0.42][k] } } else { 1.0 / rad.len() as f32 };
            ut.push(Placering { ruta: r, x, y, w: bw * v, h: rh });
            x += bw * v + glapp;
        }
    }
    ut
}

pub struct SidResultat { pub svg: String, pub anvanda: BTreeSet<u32>, pub varningar: Vec<String> }

pub fn rita_sida(sida: &Sida, si: usize, doc: &Dokument, bib: &Bibliotek) -> SidResultat {
    let (marg, glapp) = (34.0, 16.0);
    let titel = si == 0 && !doc.titel.is_empty();
    let topp = if titel { 74.0 } else { 0.0 };
    let mut ctx = Kontext { bib, stil: stil(&doc.stil), anvanda: BTreeSet::new(), varningar: Vec::new(), fro: String::new(), vader: doc.vader, arstid: doc.arstid, utan_sa: doc.utan_sa, biblisk: doc.biblisk, krona: &[], kala: false };
    let mut kropp = String::new();
    if titel { w!(kropp, r#"<text x="{}" y="{}" text-anchor="middle" font-family="{}" font-weight="700" font-size="52" fill="{}">{}</text>"#, N(PW / 2.0), N(marg + 50.0), esc(&font()), p("svart"), esc(&doc.titel)); }
    for (ri, pl) in placera(&sida.rutor, marg, glapp, topp).iter().enumerate() {
        ctx.fro = format!("{si}-{ri}");
        let inne = rita_ruta(pl.ruta, pl.w, pl.h, &mut ctx);
        w!(kropp, r#"<clipPath id="k{si}_{ri}"><rect width="{w}" height="{h}"/></clipPath><g transform="translate({} {})"><g clip-path="url(#k{si}_{ri})">{inne}</g><rect width="{w}" height="{h}" fill="none" stroke="{}" stroke-width="4.5"/></g>"#, N(pl.x), N(pl.y), p("svart"), w = N(pl.w), h = N(pl.h));
    }
    w!(kropp, r#"<text x="{}" y="{}" text-anchor="end" font-family="{}" font-size="16" fill="{}">{}</text>"#, N(PW - marg), N(PH - 12.0), esc(&font()), p("gra_mork"), si + 1);
    let mut defs = String::from("<defs>");
    let k = ctx.stil.kontur;
    if k > 0.0 { w!(defs, r#"<filter id="kontur" x="-15%" y="-15%" width="130%" height="130%"><feMorphology in="SourceAlpha" operator="dilate" radius="{k}" result="d"/><feFlood flood-color="{}"/><feComposite in2="d" operator="in" result="k"/><feMerge><feMergeNode in="k"/><feMergeNode in="SourceGraphic"/></feMerge></filter>"#, p("svart")); }
    for id in &ctx.anvanda { let ik = &bib.ikoner[*id as usize]; w!(defs, r#"<symbol id="{}" viewBox="0 0 {} {}" overflow="visible">{}</symbol>"#, bib.sym_id(ik), ik.w, ik.h, ik.kropp); }
    defs.push_str("</defs>");
    let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {pw} {ph}" width="{pw}" height="{ph}"><rect width="{pw}" height="{ph}" fill="#fff"/>{defs}{kropp}</svg>"##, pw = PW, ph = PH);
    let varningar = ctx.varningar.into_iter().map(|v| format!("sida {}: {v}", si + 1)).collect();
    SidResultat { svg, anvanda: ctx.anvanda, varningar }
}
