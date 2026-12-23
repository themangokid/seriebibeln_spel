// SEED: Andra Samuelsboken, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// David och Natan (7:1–17): kungens hus, natten då ordet kommer, och Natan inför David
s(7,1, "hus", "dag", "David, Natan", &[(7,1,"ställ David 0,0.3; ställ Natan 2.4,0.1; mot David>Natan; mot Natan>David"),(7,2,"rora David"),(7,3,"fri David; rora Natan")]),
s(7,4, "hus", "natt", "Natan", &[(7,4,"ställ Natan 0,0.3; himmelsljus Natan; knaboja Natan"),(7,5,""),(7,6,""),(7,7,"")]),
s(7,8, "hus", "morgon", "Natan, David", &[(7,8,"ställ David 0,0.3; ställ Natan 2,0.2; mot David>Natan; mot Natan>David; rora Natan"),(7,9,""),(7,10,""),(7,11,""),(7,12,"befalla Natan"),(7,13,""),(7,14,"fri Natan; himmelsljus David"),(7,15,""),(7,16,""),(7,17,"himmelsljus bort")]),
s(7,18, "hus", "dag", "", &[]),
];
