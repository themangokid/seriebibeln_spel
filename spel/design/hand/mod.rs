// Böckerna som är lästa för hand, scen för scen (2026-12-22). En rad per bok; formatet står i src/hand.rs. Ingen verstext, bara versnummer.
#[path = "MAT.rs"] mod mat;
#[path = "MRK.rs"] mod mrk;
pub const BOCKER: &[(&str, &[super::Scen])] = &[("MAT", mat::SCENER), ("MRK", mrk::SCENER)];
