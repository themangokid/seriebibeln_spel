// SEED: Femte Moseboken, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// vittnena inför domaren (19:15–19)
s(19,15, "stad", "dag", "Mose, Domaren, Vittnena*3, Den anklagade", &[(19,15,"ställ Mose -3.6,0.5; mot Mose>Domaren; ställ Domaren -1.6,0.3; ställ Den anklagade 0.8,0.4; ställ Vittnena 3.4,-0.1; mot Domaren>Den anklagade; mot Den anklagade>Domaren; mot Vittnena>Domaren; peka Vittnena"),(19,16,"fri Vittnena"),(19,17,"ställ Den anklagade 1.6,0.4"),(19,18,"rora Domaren"),(19,19,"fri Domaren")]),
s(19,20, "stad", "dag", "", &[]),
// oxen som tröskar
s(25,4, "åker", "dag", "Mose, Mannen", &[(25,4,"ställ Mose -1.8,0.5; ställ Mannen 0.6,0.3; lägg oxe 2.2,0; mot Mose>Mannen; rora Mose")]),
s(25,5, "stad", "dag", "", &[]),
// Moses sång inför folket
s(32,19, "öken", "dag", "Mose, Israels barn*8", &[(32,19,"ställ Mose -1.8,0.4; ställ Israels barn 4.8,-0.2; mot Mose>Israels barn; mot Israels barn>Mose; rora Mose"),(32,20,"tal Mose"),(32,21,"befalla Mose"),(32,22,"rädd Israels barn"),(32,23,"")]),
s(32,24, "öken", "dag", "", &[]),
];
