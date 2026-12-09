//! Mätprovets gång: stegen ur `design/matprov.rs` (tabell), banan byggs om när steget kräver det, och styrningen
//! ersätter tangenterna. Sidan frågar `prov_steg` varje bildruta och loggar bildrutans tider per steg.
use crate::matprov_tabell::*;
use crate::kontroller;

struct Lage { pa: bool, klar: bool, vag: usize, steg: usize, t: f32, fore: f32, byggd: String }
static mut L: Lage = Lage { pa: false, klar: false, vag: 0, steg: 0, t: 0.0, fore: 0.0, byggd: String::new() };
#[allow(static_mut_refs)]
fn lage() -> &'static mut Lage { unsafe { &mut L } }

/// stressbanans text (menyns stressprov)
fn bas() -> &'static str { crate::banor::BANOR.iter().find(|(n, _)| n.contains("stress")).map(|(_, t)| *t).unwrap_or("") }

/// Stegets bana: en andel av husen, lådorna och sakerna (i stressbanans ordning), regnet av eller på, och folket
/// fördelat på stressbanans FOLK-rader i samma proportion.
pub fn bana(st: &Steg, bas: &str) -> String {
    let ar_block = |l: &str| ["STEN ", "LADA ", "HUS ", "TRAPPSTEG "].iter().any(|p| l.starts_with(p));
    let block = bas.lines().filter(|l| ar_block(l)).count();
    let saker = bas.lines().filter(|l| l.starts_with("SAK ")).count();
    let folk_rader: Vec<usize> = bas.lines().filter(|l| l.starts_with("FOLK ")).map(|l| l.split_whitespace().nth(1).and_then(|n| n.parse().ok()).unwrap_or(0)).collect();
    let folk_alla: usize = folk_rader.iter().sum::<usize>().max(1);
    let (nb, ns) = ((block as f32 * st.hus).round() as usize, (saker as f32 * st.hus).round() as usize);
    let (mut ib, mut is, mut ifo, mut kvar) = (0, 0, 0, st.folk);
    let mut ut = String::new();
    for l in bas.lines() {
        if ar_block(l) { ib += 1; if ib > nb { continue; } }
        else if l.starts_with("SAK ") { is += 1; if is > ns { continue; } }
        else if l.starts_with("REGN") { if !st.regn { continue; } }
        else if l.starts_with("FOLK ") {
            let sist = ifo + 1 == folk_rader.len();
            let n = if sist { kvar } else { (folk_rader[ifo] * st.folk / folk_alla).min(kvar) };
            ifo += 1; kvar -= n;
            if n == 0 { continue; }
            let resten: Vec<&str> = l.split_whitespace().skip(2).collect();
            ut.push_str(&format!("FOLK {n} {}\n", resten.join(" ")));
            continue;
        }
        ut.push_str(l); ut.push('\n');
    }
    ut
}

fn bygg(st: &Steg) {
    let text = bana(st, bas());
    let l = lage();
    if l.byggd == text { return; }
    let (w, h) = { let s = crate::spel(); (s.kam.w, s.kam.h) };
    unsafe { crate::SPEL = Some(crate::Spel::ny_bana_ur_text(w, h, &text)); }
    l.byggd = text;
}

/// före varje tick: provets klocka, banan för steget och tangenterna (provet styr figuren själv)
pub fn fore(dt_ms: f32, tangenter: u32) -> u32 {
    let l = lage();
    if !l.pa { return tangenter; }
    let dt = (dt_ms / 1000.0).clamp(0.0, 0.1);
    if l.fore > 0.0 { l.fore -= dt; return 0; }
    l.t += dt;
    if l.t > STEG[l.steg].sek {
        l.t = 0.0; l.steg += 1;
        if l.steg == STEG.len() { l.steg = 0; l.vag += 1; }
        if l.vag == VAGAR.len() { l.pa = false; l.klar = true; return kontroller::SLAPP; }
        bygg(&STEG[l.steg]);
    }
    let l = lage();
    match STEG[l.steg].styr {
        Styr::Still => 0,
        Styr::Hoger => kontroller::HOGER,
        Styr::Vanster => kontroller::VANSTER,
        Styr::FramOchTillbaka => if ((l.t / 0.7) as i32) % 2 == 0 { kontroller::HOGER } else { kontroller::VANSTER },
        Styr::Djup => if ((l.t / 2.0) as i32) % 2 == 0 { kontroller::FRAM } else { kontroller::BAK },
        // som att dra med höger musknapp: fram och tillbaka, 400 bildpunkter i sekunden
        Styr::Panorera => { let rikt = if ((l.t / 1.5) as i32) % 2 == 0 { 1.0 } else { -1.0 }; crate::kam_dra(400.0 * dt * rikt, 0.0); 0 }
    }
}

/// menyn: starta provet (skylten först, sedan steg för steg, en gång per ritväg)
#[no_mangle] pub extern "C" fn prov_start() {
    let l = lage(); l.pa = true; l.klar = false; l.vag = 0; l.steg = 0; l.t = 0.0; l.fore = FORE; l.byggd.clear();
    bygg(&STEG[0]);
}
/// -3 inget prov, -2 skylten före, -1 klart, annars ritväg * 100 + steg
#[no_mangle] pub extern "C" fn prov_steg() -> i32 { let l = lage(); if l.klar { -1 } else if !l.pa { -3 } else if l.fore > 0.0 { -2 } else { (l.vag * 100 + l.steg) as i32 } }
/// sekunder kvar av skylten, eller sekunder in i steget
#[no_mangle] pub extern "C" fn prov_tid() -> f32 { let l = lage(); if l.fore > 0.0 { l.fore } else { l.t } }

#[test]
fn bana_prov() {
    let b = bas();
    assert!(!b.is_empty());
    let full = bana(&STEG[STEG.len() - 1], b);
    let folk: usize = full.lines().filter(|l| l.starts_with("FOLK ")).map(|l| l.split_whitespace().nth(1).unwrap().parse::<usize>().unwrap()).sum();
    assert_eq!(folk, 50);
    let tom = bana(&STEG[0], b);
    assert!(!tom.lines().any(|l| l.starts_with("HUS ") || l.starts_with("REGN") || l.starts_with("FOLK")));
    let tio = bana(&STEG[5], b);
    let folk: usize = tio.lines().filter(|l| l.starts_with("FOLK ")).map(|l| l.split_whitespace().nth(1).unwrap().parse::<usize>().unwrap()).sum();
    assert_eq!(folk, 10);
}

/// för provet nativt (src/bin/webgl_prov.rs)
pub fn prov_start_rs() { prov_start() }
pub fn prov_steg_rs() -> i32 { prov_steg() }
pub fn prov_tid_rs() -> f32 { prov_tid() }
/// nativt prov: börja vid ett visst steg utan skylten
pub fn prov_start_fran(steg: usize) { prov_start(); let l = lage(); l.fore = 0.0; l.steg = steg; bygg(&STEG[steg]); }
