#!/usr/bin/env rx
//! gen: pack: KLAD:s målade motiv till spelet – ut/klad.bin (gen/klad_bak.rs, KLAD målar; tar minuter) → förenklade
//!   (hörn inom TOL cm, drag under MINST cm bort) → lib/klad_egypten.bin (inbäddad i wasm, symbolerna k{namn}{variant}).
//! Varför: IMPROV-Test ritade ~990 000 trianglar per bild, varav ~870 000 från KLAD-husen (2026-12-10, 12–30 bilder/s).
//! Körs om på en sekund när toleransen ändras, utan att KLAD målar om.
#[path = "../src/klad_drag.rs"] mod drag;
// användaren 2026-12-10: "du tog bort massor och det får du inte" – ingen förenkling (0 = oförändrat)
const TOL: f32 = 0.0;
const MINST: f32 = 0.0;
const MOTIV: &[&str] = &["kegyhus"];
need_file("ut/klad.bin")?;
let alla = drag::packa_upp(&std::fs::read("ut/klad.bin")?);
let fore: Vec<drag::Motiv> = alla.into_iter().filter(|m| MOTIV.iter().any(|p| m.namn.starts_with(p))).collect();
check!(!fore.is_empty(), "inga motiv {MOTIV:?} i ut/klad.bin (kör rx gen/klad_bak.rs)");
let efter: Vec<drag::Motiv> = if TOL > 0.0 || MINST > 0.0 { fore.iter().map(|m| drag::forenkla(m, TOL, MINST)).collect() } else { fore.clone() };
let horn = |v: &[drag::Motiv]| v.iter().flat_map(|m| m.delar.iter()).map(|d| match d { drag::Del::Yta { ringar, .. } => ringar.iter().map(|r| r.len()).sum(), drag::Del::Band { pkt, .. } => pkt.len() * 2, _ => 4 }).sum::<usize>();
let delar = |v: &[drag::Motiv]| v.iter().map(|m| m.delar.len()).sum::<usize>();
let bin = drag::packa(&efter);
std::fs::write("lib/klad_egypten.bin", &bin)?;
println!("klad till spelet: {} motiv · delar {} → {} · hörn {} → {} · {} kB → lib/klad_egypten.bin", efter.len(), delar(&fore), delar(&efter), horn(&fore), horn(&efter), bin.len() / 1024);
