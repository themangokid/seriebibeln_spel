// SEED: Sakarja, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// tala sanning med varandra (8:14–17)
s(8,14, "stad", "dag", "Sakarja, Folket*5", &[(8,14,"ställ Sakarja -1.8,0.4; ställ Folket 5,0; mot Folket>Sakarja; mot Sakarja>Folket; rora Sakarja"),(8,15,"ge Sakarja; lugn Folket"),(8,16,"mot Folket>Folket; ge Folket; befalla Sakarja"),(8,17,"fri Folket; mot Folket>Sakarja; rora Sakarja")]),
s(8,18, "stad", "dag", "", &[]),
];
