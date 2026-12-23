// Första Moseboken, läst för hand till en del: bara 19:1–29 (2026-12-22, hans bild av Sodom: "de står rätt grötigt … husen bör raseras … när de flyr").
// Elden faller i 19:24, när Lot redan är i Soar (19:23): ingen av dem som flyr står kvar i staden. Husen faller i src/effekt.rs (nedslag).
use super::super::{s, Scen};
pub const SCENER: &[Scen] = &[
// 2:7 och 2:15–25: mannen formas, är ensam, sover, får kvinnan (2026-12-23, förut tom mark och två män i 2:22–23). Gud syns bara som ljus
s(2,7, "äng", "morgon", "Adam", &[(2,7,"ställ Adam 0,0.3; ligga Adam; sover Adam; himmelsljus Adam; paus 2.5; vaken Adam; fri Adam; belyft Adam")]),
s(2,8, "örtagård", "dag", "", &[]),
s(2,15, "örtagård", "dag", "Adam", &[(2,15,"ställ Adam 0,0.3; kommer Adam; vänta Adam; rora Adam"),(2,16,"fri Adam; himmelsljus Adam; belyft Adam"),(2,17,""),(2,18,"fri Adam")]),
s(2,19, "örtagård", "dag", "", &[]),
s(2,21, "örtagård", "dag", "Adam, Eva", &[(2,21,"ställ Adam 0,0.4; ställ Eva 2.4,0.2; göms Eva; ligga Adam; sover Adam; himmelsljus Adam"),(2,22,"syns Eva; himmelsljus Eva; paus 1.5; vaken Adam; fri Adam; mot Adam>Eva; mot Eva>Adam"),(2,23,"himmelsljus bort; glad Adam; glad Eva; ge Adam"),(2,24,"fri Adam; nära Eva>Adam; ta Adam; ta Eva"),(2,25,"fri Adam; fri Eva; glad Adam; glad Eva")]),
s(3,1, "örtagård", "dag", "Eva, Adam", &[(3,1,"ställ Eva 0,0.3; ställ Adam 4.4,-0.4; göms Adam; lägg orm -1.5,0.5"),(3,2,"ge Eva"),(3,3,"peka Eva"),(3,4,"fri Eva"),(3,5,"rora Eva"),(3,6,"fri Eva; ta Eva; sak frukt*2; ata Eva; paus 1.5; syns Adam; ställ Adam 1.5,0.2; vänta Adam; mot Eva>Adam; mot Adam>Eva; fri Eva; ge Eva; paus 1; ta Adam; ata Adam")]),
s(3,7, "örtagård", "dag", "", &[]),
s(19,1, "stad", "kväll", "Lot, Änglarna*2", &[(19,1,"ställ Lot 0,0; ställ Änglarna 6,0.2; sittamark Lot; går Änglarna>Lot; paus 2; fri Lot; knaboja Lot"),(19,2,"mot Lot>Änglarna; fri Lot; ge Lot; mot Änglarna>Lot")]),
s(19,3, "hus", "kväll", "Lot, Änglarna*2, Lots hustru, Döttrarna*2", &[(19,3,"ställ Lot -2,0.2; ställ Änglarna 0.8,0; ställ Lots hustru -4.4,-0.6; ställ Döttrarna 4.4,-0.8; mot Lot>Änglarna; mot Änglarna>Lot; sittamark Lot; ata Änglarna; sak bröd*3")]),
s(19,4, "stad", "natt", "Sodoms män*9, Lot, Änglarna*2", &[(19,4,"ställ Sodoms män 4.5,-0.6; göms Lot; göms Änglarna"),(19,5,"arg Sodoms män; skrika Sodoms män; talare Männen>Sodoms män"),(19,6,"syns Lot; ställ Lot -1.4,0.3; fri Sodoms män; mot Sodoms män>Lot"),(19,7,"mot Lot>Sodoms män; be Lot"),(19,8,"rora Lot"),(19,9,"arg Sodoms män; peka Sodoms män; rädd Lot; talare Männen>Sodoms män"),(19,10,"syns Änglarna; ställ Änglarna -3.4,-0.2; ta Änglarna; nära Lot>Änglarna"),(19,11,"göms Lot; befalla Änglarna; fri Sodoms män; blind Sodoms män; rädd Sodoms män; vacka Sodoms män")]),
s(19,12, "hus", "natt", "Lot, Änglarna*2, Lots hustru, Döttrarna*2", &[(19,12,"ställ Lot -1,0.2; ställ Änglarna 1.4,0; ställ Lots hustru -3.6,-0.6; ställ Döttrarna 4.6,-0.8; mot Änglarna>Lot; mot Lot>Änglarna; talare Männen>Änglarna"),(19,13,"befalla Änglarna; rädd Lot; talare Männen>Änglarna")]),
s(19,14, "stad", "natt", "Lot, ~Männen*2", &[(19,14,"ställ Lot 0,0.2; ställ Männen 2.4,0; mot Lot>Männen; mot Männen>Lot; peka Lot; glad Männen")]),
s(19,15, "hus", "morgon", "Lot, Änglarna*2, Lots hustru, Döttrarna*2", &[(19,15,"ställ Lot 0,0.2; ställ Änglarna -2.2,0; ställ Lots hustru 2.2,-0.2; ställ Döttrarna 4,-0.6; mot Änglarna>Lot; peka Änglarna")]),
// flykten är en enda scen på slätten: Sodom 50 m bort till vänster, Soar till höger. De är framme (19:23) innan elden faller (19:24),
// och Lot ser sig inte om; hans hustru är redan i säkerhet när hon vänder sig (hans ord 2026-12-22: "hon var inte i fara")
s(19,16, "slätten", "morgon", "Lot, Änglarna*2, Lots hustru, Döttrarna*2", &[(19,16,"ställ Änglarna -3,0.2; ställ Lot 0,0.2; ställ Lots hustru 2,-0.2; ställ Döttrarna 4,-0.4; mot Änglarna>Lot; peka Änglarna; rädd Lot"),(19,17,"mot Änglarna>Lot; befalla Änglarna; mot Lot>Änglarna"),(19,18,"be Lot; mot Lot>Änglarna"),(19,19,"rora Lot"),(19,20,"peka Lot"),(19,21,"fri Lot; mot Änglarna>Lot; rora Änglarna"),(19,22,"befalla Änglarna; mot Lot>Änglarna"),(19,23,"löper Döttrarna 45.5,-0.4; löper Lot 43,0.2; löper Lots hustru 38.5,0; göms Änglarna; vänta Lot; vänta Lots hustru; lugn Lot"),(19,24,"")]),
// staden på nära håll, tom på dem som lydde: husen faller
s(19,25, "stad", "morgon", "~Sodoms män*1", &[(19,25,"göms Sodoms män; paus 9")]),
s(19,26, "slätten", "morgon", "Lot, Lots hustru, Döttrarna*2", &[(19,26,"ställ Döttrarna 45.5,-0.4; ställ Lot 43,0.2; ställ Lots hustru 38.5,0; paus 1; ställ Lots hustru 37.9,0")]),
s(19,27, "berg", "morgon", "Abraham", &[(19,27,"ställ Abraham 0,0.2"),(19,28,"rädd Abraham"),(19,29,"fri Abraham")]),
s(19,30, "berg", "dag", "", &[]),
];
