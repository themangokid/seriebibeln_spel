// Första Moseboken, läst för hand till en del: bara 19:1–29 (2026-12-22, hans bild av Sodom: "de står rätt grötigt … husen bör raseras … när de flyr").
// Elden faller i 19:24, när Lot redan är i Soar (19:23): ingen av dem som flyr står kvar i staden. Husen faller i src/effekt.rs (nedslag).
use super::super::{s, Scen};
pub const SCENER: &[Scen] = &[
s(19,1, "stad", "kväll", "Lot, Änglarna*2", &[(19,1,"ställ Lot 0,0; ställ Änglarna 6,0.2; sittamark Lot; går Änglarna>Lot; paus 2; fri Lot; knaboja Lot"),(19,2,"mot Lot>Änglarna; fri Lot; ge Lot; mot Änglarna>Lot")]),
s(19,3, "hus", "kväll", "Lot, Änglarna*2, Lots hustru, Döttrarna*2", &[(19,3,"ställ Lot -2,0.2; ställ Änglarna 0.8,0; ställ Lots hustru -4.4,-0.6; ställ Döttrarna 4.4,-0.8; mot Lot>Änglarna; mot Änglarna>Lot; sittamark Lot; ata Änglarna; sak bröd*3")]),
s(19,4, "stad", "natt", "Sodoms män*9, Lot, Änglarna*2", &[(19,4,"ställ Sodoms män 4.5,-0.6; göms Lot; göms Änglarna"),(19,5,"arg Sodoms män; skrika Sodoms män; talare Männen>Sodoms män"),(19,6,"syns Lot; ställ Lot -1.4,0.3; fri Sodoms män; mot Sodoms män>Lot"),(19,7,"mot Lot>Sodoms män; be Lot"),(19,8,"rora Lot"),(19,9,"arg Sodoms män; peka Sodoms män; rädd Lot; talare Männen>Sodoms män"),(19,10,"syns Änglarna; ställ Änglarna -3.4,-0.2; ta Änglarna; nära Lot>Änglarna"),(19,11,"göms Lot; befalla Änglarna; fri Sodoms män; blind Sodoms män; rädd Sodoms män; vacka Sodoms män")]),
s(19,12, "hus", "natt", "Lot, Änglarna*2, Lots hustru, Döttrarna*2", &[(19,12,"ställ Lot -1,0.2; ställ Änglarna 1.4,0; ställ Lots hustru -3.6,-0.6; ställ Döttrarna 4.6,-0.8; mot Änglarna>Lot; mot Lot>Änglarna; talare Männen>Änglarna"),(19,13,"befalla Änglarna; rädd Lot; talare Männen>Änglarna")]),
s(19,14, "stad", "natt", "Lot, ~Männen*2", &[(19,14,"ställ Lot 0,0.2; ställ Männen 2.4,0; mot Lot>Männen; mot Männen>Lot; peka Lot; glad Männen")]),
s(19,15, "hus", "morgon", "Lot, Änglarna*2, Lots hustru, Döttrarna*2", &[(19,15,"ställ Lot 0,0.2; ställ Änglarna -2.2,0; ställ Lots hustru 2.2,-0.2; ställ Döttrarna 4,-0.6; mot Änglarna>Lot; peka Änglarna")]),
s(19,16, "väg", "morgon", "Lot, Änglarna*2, Lots hustru, Döttrarna*2", &[(19,16,"ställ Änglarna -2.4,0.2; ställ Lot 0,0.2; ställ Lots hustru 2,-0.2; ställ Döttrarna 3.8,-0.4; mot Änglarna>Lot; peka Änglarna; rädd Lot"),(19,17,"fri Änglarna; mot Änglarna>Lot; peka Änglarna; mot Lot>Änglarna"),(19,18,"be Lot; mot Lot>Änglarna"),(19,19,"rora Lot"),(19,20,"peka Lot"),(19,21,"fri Lot; mot Änglarna>Lot; rora Änglarna"),(19,22,"befalla Änglarna; paus 2; fri Änglarna; flyr Lot; flyr Lots hustru; flyr Döttrarna; göms Änglarna")]),
s(19,23, "stad", "morgon", "Lot, Döttrarna*2", &[(19,23,"göms Lot; göms Döttrarna; kommer Lot; kommer Döttrarna; rädd Lot; rädd Döttrarna")]),
s(19,24, "stad", "morgon", "Sodoms män*5", &[(19,24,"ställ Sodoms män -1,0; rädd Sodoms män; flyr Sodoms män"),(19,25,"")]),
s(19,26, "väg", "morgon", "Lot, Lots hustru, Döttrarna*2", &[(19,26,"ställ Lots hustru -1,0.2; ställ Lot 5,0; ställ Döttrarna 3,-0.4; rädd Lot; rädd Döttrarna")]),
s(19,27, "berg", "morgon", "Abraham", &[(19,27,"ställ Abraham 0,0.2"),(19,28,"rädd Abraham"),(19,29,"fri Abraham")]),
s(19,30, "berg", "dag", "", &[]),
];
