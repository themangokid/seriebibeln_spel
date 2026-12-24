// SEED: Jeremia, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// 9:23–24: profeten inför folket (förut en tom åker)
s(9,23, "stad", "dag", "Jeremia, Folket", &[(9,23,"ställ Jeremia 0,0.4; mot Folket>Jeremia; ge Jeremia"),(9,24,"belyft Jeremia")]),
s(9,25, "stad", "dag", "", &[]),
// Hananja bryter oket (28:1–17)
s(28,1, "templet", "dag", "Jeremia, Hananja, Prästerna*2, Israels barn*5", &[(28,1,"ställ Jeremia -1.4,0.3; ställ Hananja 1,0.3; ställ Prästerna 3.4,0; ställ Israels barn 7,-0.2; mot Hananja>Jeremia; mot Jeremia>Hananja; mot Prästerna>Hananja; mot Israels barn>Hananja; lägg ok -0.4,0.7; tala Hananja"),(28,2,"ge Hananja"),(28,3,""),(28,4,"belyft Hananja"),(28,5,"fri Hananja"),(28,6,"ge Jeremia"),(28,7,""),(28,8,"rora Jeremia"),(28,9,"peka Jeremia"),(28,10,"fri Jeremia; ta Hananja; paus 3; kasta Hananja"),(28,11,"mot Hananja>Israels barn; belyft Hananja; paus 9; ställ Jeremia -9,0.3")]),
s(28,12, "stad", "dag", "Jeremia, Hananja, Israels barn*5", &[(28,12,"ställ Jeremia -1.4,0.3; himmelsljus Jeremia; ställ Hananja 1.6,0.3; göms Hananja; ställ Israels barn 5,-0.2; göms Israels barn; knaboja Jeremia"),(28,13,""),(28,14,""),(28,15,"himmelsljus bort; fri Jeremia; syns Hananja; syns Israels barn; mot Jeremia>Hananja; mot Hananja>Jeremia; mot Israels barn>Jeremia; peka Jeremia"),(28,16,"rora Jeremia; rädd Hananja"),(28,17,"göms Hananja; rädd Israels barn")]),
s(29,1, "stad", "dag", "", &[]),
// det nya förbundet (31:31–34): Jeremia ensam med ordet
s(31,31, "berg", "dag", "Jeremia", &[(31,31,"ställ Jeremia 0,0.3; himmelsljus Jeremia; belyft Jeremia"),(31,32,"rora Jeremia"),(31,33,"knaboja Jeremia; belyft Jeremia"),(31,34,"tal Gud; fri Jeremia; glad Jeremia")]),
s(31,35, "berg", "dag", "", &[]),
];
