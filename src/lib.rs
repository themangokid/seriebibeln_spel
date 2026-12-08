//! serieverk: serier och kollage av SVG från svensk text.
//! Kärnan är ren Rust utan plattformsberoenden: samma kod körs i CLI:t och i wasm-redigeraren.
#[path = "../design/handlingar.rs"]
pub mod handlingar;
pub mod bakgrund;
pub mod begrepp;
pub mod bibliskt;
pub mod figur;
pub mod former;
pub mod manus;
pub mod pack;
pub mod palett;
pub mod ruta;
pub mod scen3d;
pub mod sida;
pub mod sok;
pub mod svg;
pub mod text;
#[cfg(feature = "native")]
pub mod normalisera;
#[cfg(all(target_arch = "wasm32", feature = "redigerare"))]
pub mod wasm;

use pack::Bibliotek;

pub struct Serie { pub titel: String, pub sidor: Vec<String>, pub varningar: Vec<String>, pub anvanda_set: Vec<u8>, pub rutor: usize }

/// Manus -> färdiga SVG-sidor. Sidorna ritas parallellt när `native` är på.
pub fn rendera(manus_text: &str, bib: &Bibliotek) -> Serie {
    let doc = manus::tolka(manus_text);
    let idx: Vec<usize> = (0..doc.sidor.len()).collect();
    #[cfg(feature = "native")]
    let res: Vec<sida::SidResultat> = { use rayon::prelude::*; idx.par_iter().map(|&i| sida::rita_sida(&doc.sidor[i], i, &doc, bib)).collect() };
    #[cfg(not(feature = "native"))]
    let res: Vec<sida::SidResultat> = idx.iter().map(|&i| sida::rita_sida(&doc.sidor[i], i, &doc, bib)).collect();
    let mut varningar = doc.varningar.clone();
    let mut set = Vec::new();
    let mut sidor = Vec::new();
    for r in res { varningar.extend(r.varningar); set.extend(r.anvanda.iter().map(|i| bib.ikoner[*i as usize].set)); sidor.push(r.svg); }
    Serie { titel: doc.titel.clone(), sidor, varningar, anvanda_set: set, rutor: doc.sidor.iter().map(|s| s.rutor.len()).sum() }
}
