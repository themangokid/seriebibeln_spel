// SEED: Jeremia, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// 9:23–24: profeten inför folket (förut en tom åker)
s(9,23, "stad", "dag", "Jeremia, Folket", &[(9,23,"ställ Jeremia 0,0.4; mot Folket>Jeremia; ge Jeremia"),(9,24,"belyft Jeremia")]),
s(9,25, "stad", "dag", "", &[]),
// det nya förbundet (31:31–34): Jeremia ensam med ordet
s(31,31, "berg", "dag", "Jeremia", &[(31,31,"ställ Jeremia 0,0.3; himmelsljus Jeremia; belyft Jeremia"),(31,32,"rora Jeremia"),(31,33,"knaboja Jeremia; belyft Jeremia"),(31,34,"tal Gud; fri Jeremia; glad Jeremia")]),
s(31,35, "berg", "dag", "", &[]),
];
