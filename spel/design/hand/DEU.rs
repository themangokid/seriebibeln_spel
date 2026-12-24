// SEED: Femte Moseboken, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// Hör, Israel (6:4–9): Mose inför folket
s(6,4, "öken", "dag", "Mose, Israels barn*8", &[(6,4,"tal Mose; ställ Mose -2,0.3; ställ Israels barn 2.6,0; mot Mose>Israels barn; mot Israels barn>Mose; belyft Mose"),(6,5,"tal Mose; ge Mose"),(6,6,"tal Mose; rora Mose"),(6,7,"tal Mose; ge Mose"),(6,8,"tal Mose; peka Mose"),(6,9,"tal Mose; tala Mose")]),
s(6,10, "öken", "dag", "", &[]),
// vittnena inför domaren (19:15–19)
s(19,15, "stad", "dag", "Mose, Domaren, Vittnena*3, Den anklagade", &[(19,15,"ställ Mose -3.6,0.5; mot Mose>Domaren; ställ Domaren -1.6,0.3; ställ Den anklagade 0.8,0.4; ställ Vittnena 3.4,-0.1; mot Domaren>Den anklagade; mot Den anklagade>Domaren; mot Vittnena>Domaren; peka Vittnena"),(19,16,"fri Vittnena"),(19,17,"ställ Den anklagade 1.6,0.4"),(19,18,"rora Domaren"),(19,19,"fri Domaren")]),
s(19,20, "stad", "dag", "", &[]),
// 21:22–23: Mose inför folket; den hängde visas inte
s(21,22, "öken", "dag", "Mose, Israels barn*8", &[(21,22,"ställ Mose -1.8,0.4; ställ Israels barn 4.8,-0.2; mot Mose>Israels barn; mot Israels barn>Mose; rora Mose"),(21,23,"befalla Mose")]),
s(22,1, "öken", "dag", "", &[]),
// oxen som tröskar
s(25,4, "åker", "dag", "Mose, Mannen", &[(25,4,"ställ Mose -1.8,0.5; ställ Mannen 0.6,0.3; lägg oxe 2.2,0; mot Mose>Mannen; rora Mose")]),
s(25,5, "stad", "dag", "", &[]),
// förbannelserna (27:11–26): Mose befaller, leviterna ropar, folket svarar
s(27,11, "berg", "dag", "Mose, Leviterna*4, Israels barn*8", &[(27,11,"ställ Mose -4,0.5; ställ Leviterna -0.6,0; ställ Israels barn 6.6,-0.2; mot Mose>Israels barn; mot Leviterna>Mose; mot Israels barn>Mose; befalla Mose"),(27,12,"peka Mose"),(27,13,"rora Mose; tal Mose"),(27,14,"ge Mose; mot Leviterna>Israels barn; mot Israels barn>Leviterna; tal Mose"),(27,15,"befalla Leviterna; fri Mose; rora Israels barn"),(27,16,""),(27,17,""),(27,18,""),(27,19,""),(27,20,""),(27,21,""),(27,22,""),(27,23,""),(27,24,""),(27,25,""),(27,26,"")]),
s(28,1, "berg", "dag", "", &[]),
// 32:1–6: Mose börjar sin sång inför folket
s(32,1, "öken", "dag", "Mose, Israels barn*8", &[(32,1,"ställ Mose -1.8,0.4; ställ Israels barn 4.8,-0.2; mot Mose>Israels barn; mot Israels barn>Mose; belyft Mose"),(32,2,"ge Mose"),(32,3,"belyft Mose"),(32,4,"himmelsljus Mose; rora Mose"),(32,5,"himmelsljus bort; peka Mose; rädd Israels barn"),(32,6,"rora Mose")]),
s(32,7, "öken", "dag", "", &[]),
// Moses sång inför folket
s(32,19, "öken", "dag", "Mose, Israels barn*8", &[(32,19,"ställ Mose -1.8,0.4; ställ Israels barn 4.8,-0.2; mot Mose>Israels barn; mot Israels barn>Mose; rora Mose"),(32,20,"tal Mose"),(32,21,"befalla Mose"),(32,22,"rädd Israels barn"),(32,23,"")]),
s(32,24, "öken", "dag", "", &[]),
];
