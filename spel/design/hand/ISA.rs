// SEED: Jesaja, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// 1:7–9: landet är öde, en liten rest är kvar
s(1,7, "åker", "dag", "Jesaja, Folket*4", &[(1,7,"ställ Jesaja -1.8,0.4; ställ Folket 5,0; mot Folket>Jesaja; mot Jesaja>Folket; rädd Folket; peka Jesaja"),(1,8,"fri Jesaja"),(1,9,"ge Jesaja; tal Jesaja")]),
s(1,10, "stad", "dag", "", &[]),
// en stötesten (8:11–15): Jesaja inför folket
s(8,11, "stad", "dag", "Jesaja, Israels barn*7", &[(8,11,"ställ Jesaja -1.6,0.3; ställ Israels barn 2.8,0; mot Jesaja>Israels barn; mot Israels barn>Jesaja; himmelsljus Jesaja; belyft Jesaja"),(8,12,"fri Jesaja"),(8,13,"tal Jesaja; himmelsljus bort; peka Jesaja"),(8,14,"tal Jesaja; lägg sten 0.4,0.6; ge Jesaja"),(8,15,"tal Jesaja; rora Jesaja")]),
// Jesaja och barnen (8:16–18)
s(8,16, "berg", "dag", "Jesaja, Barnen*2", &[(8,16,"ställ Jesaja 0,0.3; ställ Barnen 1.8,0.5; barn Barnen; mot Barnen>Jesaja; mot Jesaja>Barnen; läser Jesaja"),(8,17,"läser_inte Jesaja; belyft Jesaja"),(8,18,"fri Jesaja; ge Jesaja; glad Barnen")]),
s(8,19, "berg", "dag", "", &[]),
// 10:20–23: resten vänder tillbaka
s(10,20, "väg", "dag", "Jesaja, Israels barn*4", &[(10,20,"ställ Jesaja -2,0.4; ställ Israels barn 7,-0.1"),(10,21,"ställ Israels barn 2.2,0"),(10,22,"ställ Israels barn 2.2,0; mot Jesaja>Israels barn; mot Israels barn>Jesaja; rora Jesaja"),(10,23,"befalla Jesaja")]),
s(10,24, "stad", "dag", "", &[]),
// 11: grenen ur stammen; 11:10 folken söker den
s(11,1, "berg", "dag", "Jesaja", &[(11,1,"ställ Jesaja -0.8,0.4; lägg gren 1.1,0.4; peka Jesaja"),(11,2,"fri Jesaja; himmelsljus Jesaja")]),
s(11,3, "berg", "dag", "", &[]),
s(11,10, "berg", "dag", "Jesaja, Folket*7", &[(11,10,"ställ Jesaja -2.6,0.4; ställ Folket 6,-0.1; mot Folket>Jesaja; mot Jesaja>Folket; lägg gren -1,0.5; peka Jesaja")]),
s(11,11, "berg", "dag", "", &[]),
// 28:14–17: hörnstenen i Sion, inför dem som härskar i Jerusalem
s(28,14, "stad", "dag", "Jesaja, Ledarna*4", &[(28,14,"ställ Jesaja -1.8,0.4; ställ Ledarna 3.6,0; mot Ledarna>Jesaja; mot Jesaja>Ledarna; peka Jesaja; tal Jesaja"),(28,15,"ge Ledarna; tala Jesaja; tal Jesaja"),(28,16,"fri Ledarna; lägg sten 0.4,0.6; himmelsljus Jesaja; ge Jesaja"),(28,17,"rädd Ledarna; befalla Jesaja")]),
s(28,18, "stad", "dag", "", &[]),
// 29:13–14: läpparna är nära, hjärtat långt borta
s(29,13, "templet", "dag", "Jesaja, Folket*5", &[(29,13,"ställ Jesaja -1.8,0.4; ställ Folket 5,0; mot Folket>Folket; mot Jesaja>Folket; be Folket; rora Jesaja"),(29,14,"fri Folket; mot Folket>Jesaja; befalla Jesaja")]),
s(29,15, "stad", "dag", "", &[]),
// gräset och ordet (40:6–8)
s(40,6, "äng", "dag", "Jesaja", &[(40,6,"tal ber 2 | Rösten 1 | ber 3 | Jesaja 4 | Rösten; ställ Jesaja 0,0.3; lägg lilja 1.4,0.6; lägg lilja -1.6,0.5; lägg lilja 2.4,0.1; himmelsljus Jesaja; belyft Jesaja"),(40,7,"undan lilja; vind 5; fri Jesaja; peka Jesaja"),(40,8,"belyft Jesaja")]),
s(40,9, "berg", "dag", "", &[]),
// 45:20–25: varje knä böjs; Gud hörs, folket lägger bort sin avgudabild
s(45,20, "stad", "dag", "Jesaja, Folket*5", &[(45,20,"ställ Jesaja -1.8,0.4; ställ Folket 5,0; lägg avgudabild 0.6,0.6; mot Folket>Jesaja; mot Jesaja>Folket; kommer Folket; vinka Jesaja"),(45,21,"peka Jesaja"),(45,22,"undan avgudabild; himmelsljus Jesaja; rora Folket; ge Jesaja"),(45,23,"knaboja Folket; belyft Jesaja"),(45,24,"ge Jesaja; tal Gud"),(45,25,"glad Folket; belyft Jesaja")]),
s(46,1, "stad", "dag", "", &[]),
// 49:8–9: i behaglig tid
s(49,8, "bergsbygd", "dag", "Jesaja, Folket*5", &[(49,8,"ställ Jesaja -1.8,0.4; ställ Folket 5,0; mot Folket>Jesaja; mot Jesaja>Folket; rora Jesaja"),(49,9,"ge Jesaja; glad Folket")]),
s(49,10, "bergsbygd", "dag", "", &[]),
// 52:11–12: de som bär Herrens kärl går ut, utan hast
s(52,11, "stad", "dag", "Jesaja, Leviterna*4", &[(52,11,"ställ Jesaja -2.4,0.5; ställ Leviterna 0.6,0; peka Jesaja; sak kruka*2; bara Leviterna; paus 1; ställ Leviterna 5,0"),(52,12,"")]),
s(52,13, "stad", "dag", "", &[]),
// 53:1: profeten inför folket (förut en tom gravplats)
s(53,1, "stad", "dag", "Jesaja, Folket", &[(53,1,"ställ Jesaja -1.8,0.4; ställ Folket 2.6,0; mot Folket>Jesaja; mot Jesaja>Folket; ge Jesaja")]),
s(53,2, "stad", "dag", "", &[]),
// den lidande tjänaren (53:4–9): Jesaja talar till folket; tjänaren visas inte
s(53,4, "stad", "dag", "Jesaja, Israels barn*7", &[(53,4,"tal Jesaja; ställ Jesaja -1.6,0.3; ställ Israels barn 2.8,0; mot Jesaja>Israels barn; mot Israels barn>Jesaja; rora Jesaja"),(53,5,"tal Jesaja; ge Jesaja"),(53,6,"tal Jesaja; peka Jesaja"),(53,7,"tal Jesaja; lägg tacka 0.4,0.6; ge Jesaja"),(53,8,"tal Jesaja; rora Jesaja"),(53,9,"tal Jesaja; belyft Jesaja")]),
s(53,10, "stad", "dag", "", &[]),
// 54:1–5: den ofruktsamma jublar vid sitt tält
s(54,1, "öken", "dag", "Jesaja, Kvinnan", &[(54,1,"ställ Jesaja -2.4,0.4; ställ Kvinnan 0.8,0.3; lägg talt 4.4,-1.4; mot Jesaja>Kvinnan; mot Kvinnan>Jesaja; glad Kvinnan; belyft Kvinnan; rora Jesaja"),(54,2,"fri Kvinnan; peka Jesaja"),(54,3,"ge Jesaja"),(54,4,"lugn Kvinnan; rora Kvinnan; fri Jesaja"),(54,5,"himmelsljus Kvinnan; belyft Kvinnan")]),
s(54,6, "öken", "dag", "", &[]),
// 57:14–19: vägen röjs, friden till den som är fjärran och den som är nära
s(57,14, "väg", "dag", "Jesaja, Folket*5", &[(57,14,"ställ Jesaja -1.8,0.4; ställ Folket 5,0; lägg sten 0.6,0.5; mot Folket>Jesaja; mot Jesaja>Folket; peka Jesaja; paus 2; undan sten; tal Jesaja"),(57,15,"knaboja Folket; belyft Jesaja"),(57,16,"lugn Folket; rora Jesaja"),(57,17,""),(57,18,"fri Folket; ge Jesaja"),(57,19,"glad Folket; belyft Folket; ge Jesaja")]),
s(57,20, "stad", "dag", "", &[]),
// 59:15–21: Jesaja säger vad Herren klär sig i; Gud visas inte, bara ljuset
s(59,15, "stad", "dag", "Jesaja, Folket*5", &[(59,15,"ställ Jesaja -1.8,0.4; ställ Folket 5,0; mot Folket>Jesaja; mot Jesaja>Folket; rora Jesaja; rädd Folket"),(59,16,"himmelsljus Jesaja"),(59,17,"belyft Jesaja"),(59,18,"befalla Jesaja"),(59,19,"rora Jesaja"),(59,20,"lugn Folket; belyft Folket; ge Jesaja"),(59,21,"fri Folket; ge Jesaja")]),
// 60:1–4: ljuset går upp över den mörka staden, och de samlas
s(60,1, "stad", "natt", "Jesaja, Kvinnan", &[(60,1,"ställ Jesaja -1.8,0.4; ställ Kvinnan 1,0.4; mot Jesaja>Kvinnan; mot Kvinnan>Jesaja; ligga Kvinnan; sover Kvinnan; rora Jesaja; paus 2; tid morgon; himmelsljus Kvinnan; vaken Kvinnan; fri Kvinnan; belyft Kvinnan"),(60,2,"ge Jesaja"),(60,3,"fri Kvinnan; peka Jesaja")]),
s(60,4, "stad", "morgon", "Jesaja, Kvinnan, Männen*3, Barnen*2", &[(60,4,"ställ Jesaja -1.8,0.4; ställ Kvinnan 0.4,0.4; ställ Männen 4.2,0; ställ Barnen 2.4,0.5; barn Barnen; kommer Männen; kommer Barnen; mot Kvinnan>Männen; glad Kvinnan; peka Jesaja")]),
s(60,5, "stad", "dag", "", &[]),
// 65:1–2: Herren talar, folket går bort från honom; profeten står kvar med utsträckta händer
s(65,1, "stad", "dag", "Jesaja, Folket", &[(65,1,"ställ Jesaja -1.8,0.4; ställ Folket 2.6,0; mot Folket>Jesaja; mot Jesaja>Folket; belyft Jesaja; tal Gud"),(65,2,"ge Jesaja; mot Folket>Folket; bort Folket")]),
s(65,3, "stad", "dag", "", &[]),
// nya himlar och en ny jord (65:17–19)
s(65,17, "äng", "morgon", "Jesaja, Israels barn*6", &[(65,17,"ställ Jesaja -1.6,0.3; ställ Israels barn 2.6,0; mot Jesaja>Israels barn; mot Israels barn>Jesaja; himmelsljus Jesaja; belyft Jesaja"),(65,18,"glad Israels barn; belyft Israels barn"),(65,19,"")]),
s(65,20, "äng", "dag", "", &[]),
];
