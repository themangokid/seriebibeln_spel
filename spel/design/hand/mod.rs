// Böckerna som är lästa för hand, scen för scen (2026-12-22). En rad per bok; formatet står i src/hand.rs. Ingen verstext, bara versnummer.
#[path = "GEN.rs"] mod gen;
#[path = "EXO.rs"] mod exo;
#[path = "NUM.rs"] mod num;
#[path = "1KI.rs"] mod ki1;
#[path = "LEV.rs"] mod lev;
#[path = "DEU.rs"] mod deu;
#[path = "2SA.rs"] mod sa2;
#[path = "PSA.rs"] mod psa;
#[path = "HOS.rs"] mod hos;
#[path = "HAB.rs"] mod hab;
#[path = "ZEC.rs"] mod zec;
#[path = "MAL.rs"] mod mal;
#[path = "ISA.rs"] mod isa;
#[path = "JER.rs"] mod jer;
#[path = "MAT.rs"] mod mat;
#[path = "MRK.rs"] mod mrk;
#[path = "LUK.rs"] mod luk;
#[path = "JHN.rs"] mod jhn;
#[path = "ACT.rs"] mod act;
#[path = "ROM.rs"] mod rom;
#[path = "1CO.rs"] mod ko1;
#[path = "2CO.rs"] mod ko2;
#[path = "GAL.rs"] mod gal;
#[path = "EPH.rs"] mod eph;
pub const BOCKER: &[(&str, &[super::Scen])] = &[("GEN", gen::SCENER), ("EXO", exo::SCENER), ("NUM", num::SCENER), ("1KI", ki1::SCENER), ("LEV", lev::SCENER), ("DEU", deu::SCENER), ("2SA", sa2::SCENER), ("PSA", psa::SCENER), ("HOS", hos::SCENER), ("HAB", hab::SCENER), ("ZEC", zec::SCENER), ("MAL", mal::SCENER), ("ISA", isa::SCENER), ("JER", jer::SCENER), ("MAT", mat::SCENER), ("MRK", mrk::SCENER), ("LUK", luk::SCENER), ("JHN", jhn::SCENER), ("ACT", act::SCENER), ("ROM", rom::SCENER), ("1CO", ko1::SCENER), ("2CO", ko2::SCENER), ("GAL", gal::SCENER), ("EPH", eph::SCENER)];
/// böcker där bara vissa kapitel är lästa
pub const DELVIS: &[&str] = &["GEN", "EXO", "NUM", "1KI", "LEV", "DEU", "2SA", "PSA", "HOS", "HAB", "ZEC", "MAL", "ISA", "JER"];
