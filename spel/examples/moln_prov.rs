//! Prov: blir något svart för att ljusets färg saknas (molnen, väggarna), och har den öppna rullen sitt eget ljus? Som sidan ritar (WebGL-vägen).
//!   moln_prov [BOK …]   utan bok: alla 66. Varje kapitels början och mitt; i breven dessutom varje rulle, öppen, medan nästa läggs in i förväg.
use spel::{regi::H, Spel}; use std::sync::atomic::Ordering::Relaxed;
const ALLA: &str = "GEN EXO LEV NUM DEU JOS JDG RUT 1SA 2SA 1KI 2KI 1CH 2CH EZR NEH EST JOB PSA PRO ECC SNG ISA JER LAM EZK DAN HOS JOL AMO OBA JON MIC NAM HAB ZEP HAG ZEC MAL MAT MRK LUK JHN ACT ROM 1CO 2CO GAL EPH PHP COL 1TH 2TH 1TI 2TI TIT PHM HEB JAS 1PE 2PE 1JN 2JN 3JN JUD REV";
fn main() { let a: Vec<String> = std::env::args().skip(1).collect(); let bocker: Vec<String> = if a.is_empty() { ALLA.split(' ').map(String::from).collect() } else { a };
    spel::init(1280.0, 720.0); spel::bild::gl_lage(1); let g = spel::webgl::global(); let (mut fel, mut n) = (0, 0);
    for bok in &bocker { let Ok(mut s) = Spel::ur_bok(1280.0, 720.0, bok, (0, 0), (u32::MAX, u32::MAX)) else { println!("{bok}: gick inte att läsa"); fel += 1; continue }; s.spelar = false; spel::referens::ladda_alla(&s.takter);
        let mut mal: Vec<usize> = vec![]; let mut kap = 0; for (i, t) in s.takter.iter().enumerate() { if t.kap != kap { kap = t.kap; mal.push(i); let m = s.takter[i..].iter().take_while(|x| x.kap == kap).count() / 2; if m > 0 { mal.push(i + m); } } if t.handlingar.iter().any(|h| matches!(h, H::Referens(_))) { mal.push(i); } }
        mal.sort(); mal.dedup(); spel::satt_spel(s); let fore = fel;
        for k in mal { let sp = spel::spel_rs(); sp.hoppa(k); let rulle = sp.takter[k].handlingar.iter().any(|h| matches!(h, H::Referens(_))); let v = format!("{bok} {}:{}", sp.takter[k].kap, sp.takter[k].vers);
            for i in 0..if rulle { 260 } else { 12 } { let c = spel::scen::SAKNAS.load(Relaxed); spel::tick_delat(1000.0 / 144.0, 0); let t = spel::text_rs(); g.bygg(&t); n += 1; if spel::scen::SAKNAS.load(Relaxed) > c { println!("{v} bild {i}: ljusets färg saknas"); fel += 1; break; }
                if let Some(x) = g.ljus_fel(&t) { println!("{v} bild {i}: {x}"); fel += 1; break; } } }
        if a_langt(bocker.len()) || fel > fore { println!("{bok}: {} fel", fel - fore); } }
    println!("{} böcker, {n} bildrutor: {fel} fel", bocker.len()); }
fn a_langt(n: usize) -> bool { n < 10 }
