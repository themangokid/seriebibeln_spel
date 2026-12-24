// JOS: läst för hand till en del 2026-12-24, scenerna som Hebreerbrevets rullar visar. Formatet: src/hand.rs.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// HERREN talar till Josua (1:1–9)
s(1,1, "flod", "dag", "Josua", &[(1,1,"ställ Josua 0,0.3; himmelsljus Josua"),(1,2,"knaboja Josua"),(1,3,""),(1,4,""),(1,5,""),(1,6,"fri Josua; belyft Josua"),(1,7,"fri Josua"),(1,8,"läser Josua"),(1,9,"läser_inte Josua; glad Josua")]),
s(1,10, "flod", "dag", "", &[]),
// Rahab och spejarna (2:1–7): i hennes hus, inte vid floden; männen är gömda på taket när kungens bud kommer
s(2,1, "öken", "kväll", "Josua, Rahab, Spejarna*2", &[(2,1,"tal ber 15 | Josua 6 | ber; ställ Josua -2.2,0.4; ställ Rahab 9,-0.6; lägg hydda 10,-1.4; mot Josua>Spejarna; ställ Rahab 9,-0.6; ställ Spejarna 0.4,0.3; mot Spejarna>Josua; ge Josua; paus 6; ställ Spejarna 7.4,-0.2; mot Rahab>Spejarna; vinka Rahab")]),
s(2,2, "palats", "natt", "Kungen i Jeriko, Männen*2", &[(2,2,"ställ Kungen i Jeriko 0.6,0.1; lägg stol 0.6,0; sitta Kungen i Jeriko; ställ Männen -2,0.3; mot Männen>Kungen i Jeriko; mot Kungen i Jeriko>Männen; talare Budbäraren>Männen")]),
s(2,3, "hus", "natt", "Rahab, Männen*2", &[(2,3,"ställ Rahab 0.6,0.4; ställ Männen -2.2,0.3; mot Männen>Rahab; mot Rahab>Männen; talare Kungen>Männen; befalla Männen; sak lampa*1"),(2,4,"fri Männen; rora Rahab"),(2,5,"peka Rahab; paus 6; bort Männen")]),
s(2,6, "hus", "natt", "Rahab, Spejarna*2", &[(2,6,"ställ Rahab -0.6,0.4; ställ Spejarna 1.6,0.3; huka Spejarna; lägg säd 1.2,0.7; lägg säd 2.4,0.7; mot Rahab>Spejarna; mot Spejarna>Rahab"),(2,7,"")]),
s(2,8, "hus", "natt", "", &[]),
// Jerikos murar (6:15–20): runt staden; ingen syns skadas
s(6,15, "stad", "morgon", "Josua, Prästerna*4, Israels barn*6", &[(6,15,"ställ Josua -3,0.6; ställ Prästerna 0,0.5; ställ Israels barn 5,0.2; lägg vakttorn -2.4,-2.2; lägg vakttorn 1,-2.2; lägg vakttorn 4.4,-2.2; kommer Prästerna; kommer Israels barn"),(6,16,"tal ber 15 | Josua; sak basun*3; belyft Prästerna; mot Josua>Israels barn; mot Israels barn>Josua; befalla Josua"),(6,17,"fri Josua; fri Prästerna; ge Josua"),(6,18,""),(6,19,""),(6,20,"belyft Israels barn; belyft Prästerna; belyft Josua; paus 3; skaka 2; undan vakttorn")]),
s(6,21, "stad", "dag", "", &[]),
];
