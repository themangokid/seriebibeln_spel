// SEED: Jesaja, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// 53:1: profeten inför folket (förut en tom gravplats)
s(53,1, "stad", "dag", "Jesaja, Folket", &[(53,1,"ställ Jesaja -1.8,0.4; ställ Folket 2.6,0; mot Folket>Jesaja; mot Jesaja>Folket; ge Jesaja")]),
s(53,2, "stad", "dag", "", &[]),
// 65:1–2: Herren talar, folket går bort från honom; profeten står kvar med utsträckta händer
s(65,1, "stad", "dag", "Jesaja, Folket", &[(65,1,"ställ Jesaja -1.8,0.4; ställ Folket 2.6,0; mot Folket>Jesaja; mot Jesaja>Folket; belyft Jesaja"),(65,2,"ge Jesaja; mot Folket>Folket; bort Folket")]),
s(65,3, "stad", "dag", "", &[]),
];
