// SEED: Jesaja, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// 1:7–9: landet är öde, en liten rest är kvar
s(1,7, "åker", "dag", "Jesaja, Folket*4", &[(1,7,"ställ Jesaja -1.8,0.4; ställ Folket 5,0; mot Folket>Jesaja; mot Jesaja>Folket; rädd Folket; peka Jesaja"),(1,8,"fri Jesaja"),(1,9,"ge Jesaja; tal Jesaja")]),
s(1,10, "stad", "dag", "", &[]),
// 10:20–23: resten vänder tillbaka
s(10,20, "väg", "dag", "Jesaja, Israels barn*4", &[(10,20,"ställ Jesaja -2,0.4; ställ Israels barn 7,-0.1"),(10,21,"ställ Israels barn 2.2,0"),(10,22,"ställ Israels barn 2.2,0; mot Jesaja>Israels barn; mot Israels barn>Jesaja; rora Jesaja"),(10,23,"befalla Jesaja")]),
s(10,24, "stad", "dag", "", &[]),
// 11: grenen ur stammen; 11:10 folken söker den
s(11,1, "berg", "dag", "Jesaja", &[(11,1,"ställ Jesaja -0.8,0.4; lägg gren 1.1,0.4; peka Jesaja"),(11,2,"fri Jesaja; himmelsljus Jesaja")]),
s(11,3, "berg", "dag", "", &[]),
s(11,10, "berg", "dag", "Jesaja, Folket*7", &[(11,10,"ställ Jesaja -2.6,0.4; ställ Folket 6,-0.1; mot Folket>Jesaja; mot Jesaja>Folket; lägg gren -1,0.5; peka Jesaja")]),
s(11,11, "berg", "dag", "", &[]),
// 49:8–9: i behaglig tid
s(49,8, "bergsbygd", "dag", "Jesaja, Folket*5", &[(49,8,"ställ Jesaja -1.8,0.4; ställ Folket 5,0; mot Folket>Jesaja; mot Jesaja>Folket; rora Jesaja"),(49,9,"ge Jesaja; glad Folket")]),
s(49,10, "bergsbygd", "dag", "", &[]),
// 52:11–12: de som bär Herrens kärl går ut, utan hast
s(52,11, "stad", "dag", "Jesaja, Leviterna*4", &[(52,11,"ställ Jesaja -2.4,0.5; ställ Leviterna 0.6,0; peka Jesaja; sak kruka*2; bara Leviterna; paus 1; ställ Leviterna 5,0"),(52,12,"")]),
s(52,13, "stad", "dag", "", &[]),
// 53:1: profeten inför folket (förut en tom gravplats)
s(53,1, "stad", "dag", "Jesaja, Folket", &[(53,1,"ställ Jesaja -1.8,0.4; ställ Folket 2.6,0; mot Folket>Jesaja; mot Jesaja>Folket; ge Jesaja")]),
s(53,2, "stad", "dag", "", &[]),
// 54:1–5: den ofruktsamma jublar vid sitt tält
s(54,1, "öken", "dag", "Jesaja, Kvinnan", &[(54,1,"ställ Jesaja -2.4,0.4; ställ Kvinnan 0.8,0.3; lägg talt 4.4,-1.4; mot Jesaja>Kvinnan; mot Kvinnan>Jesaja; glad Kvinnan; belyft Kvinnan; rora Jesaja"),(54,2,"fri Kvinnan; peka Jesaja"),(54,3,"ge Jesaja"),(54,4,"lugn Kvinnan; rora Kvinnan; fri Jesaja"),(54,5,"himmelsljus Kvinnan; belyft Kvinnan")]),
s(54,6, "öken", "dag", "", &[]),
// 65:1–2: Herren talar, folket går bort från honom; profeten står kvar med utsträckta händer
s(65,1, "stad", "dag", "Jesaja, Folket", &[(65,1,"ställ Jesaja -1.8,0.4; ställ Folket 2.6,0; mot Folket>Jesaja; mot Jesaja>Folket; belyft Jesaja; tal Gud"),(65,2,"ge Jesaja; mot Folket>Folket; bort Folket")]),
s(65,3, "stad", "dag", "", &[]),
];
