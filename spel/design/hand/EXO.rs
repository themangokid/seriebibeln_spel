// Andra Moseboken, läst för hand till en del: 7:10–13 (ormarna), 14:9–31 (havet) och 17:1–7 (klippan). 2026-12-22, hans fil: "de måste stå mer som i texten, vilka är där?"
// Farao och egyptierna är ett eget läger; genom havet går bara Israels barn, och ingen egyptier syns dö.
use super::super::{s, Scen};
pub const SCENER: &[Scen] = &[
// Mose göms (2:1–2): modern håller barnet inomhus; vid floden 2:3–4
s(2,1, "hus", "kväll", "Moses mor, Moses far", &[(2,1,"ställ Moses mor 0,0.4; ställ Moses far -1.8,0.3; mot Moses mor>Moses far; mot Moses far>Moses mor; sak lampa*1"),(2,2,"famn Moses mor; glad Moses mor; glad Moses far; paus 5; rädd Moses far; mot Moses mor>Moses far")]),
s(2,3, "flod", "dag", "", &[]),
// Mose ser sina bröders bördor (2:11): slaget visas inte
s(2,11, "öken", "dag", "Mose, Hebreerna*4, Egyptiern", &[(2,11,"ställ Mose -2.2,0.4; kommer Mose; ställ Hebreerna 2,0.2; ställ Egyptiern 6,0.2; lägg sten 1.4,0.8; lägg sten 3.4,0.9; huka Hebreerna; mot Hebreerna>Mose; mot Egyptiern>Hebreerna; arg Egyptiern; peka Egyptiern; mot Mose>Hebreerna; paus 4; rädd Mose")]),
s(2,12, "öken", "dag", "", &[]),
// staven inför farao (7:10–13): ormarna är stavar, Arons är kvar ensam till slut
s(7,10, "palats", "dag", "Mose, Aron, Farao, Tjänarna*3", &[(7,10,"ställ Mose -2.4,0.4; ställ Aron -0.8,0.4; ställ Farao 4,0.1; lägg stol 4,0; sitta Farao; ställ Tjänarna 6,-0.3; mot Mose>Farao; mot Aron>Farao; mot Farao>Aron; mot Tjänarna>Aron; paus 2; ge Aron; paus 1; lägg orm 0.8,0.7; rädd Tjänarna")]),
s(7,11, "palats", "dag", "Mose, Aron, Farao, Trollkarlarna*2", &[(7,11,"ställ Mose -2.4,0.4; ställ Aron -0.8,0.4; ställ Farao 5.4,0; lägg stol 5.4,-0.1; sitta Farao; ställ Trollkarlarna 2.8,0.3; lägg orm 0.6,0.7; mot Mose>Farao; mot Aron>Trollkarlarna; mot Trollkarlarna>Aron; mot Farao>Trollkarlarna"),(7,12,"ge Trollkarlarna; paus 1; lägg orm 1.4,0.9; lägg orm 2,0.6; paus 3; undan orm; lägg orm 1,0.75; rädd Trollkarlarna; peka Aron"),(7,13,"fri Aron; fri Trollkarlarna; arg Farao; mot Farao>Trollkarlarna")]),
s(7,14, "öken", "dag", "", &[]),
// Herrens ord till farao ges åt Mose ensam (9:13–19)
s(9,13, "öken", "morgon", "Mose", &[(9,13,"ställ Mose 0,0.3; himmelsljus Mose"),(9,14,""),(9,15,""),(9,16,""),(9,17,""),(9,18,""),(9,19,"")]),
s(9,20, "öken", "dag", "", &[]),
// påsken (12:21–23): Mose och de äldste vid dörren; blodet visas inte
s(12,21, "stad", "kväll", "Mose, De äldste*5", &[(12,21,"ställ Mose -1.4,0.4; ställ De äldste 2.4,0.1; lägg tacka 0.4,0.8; mot De äldste>Mose; mot Mose>De äldste; vinka Mose"),(12,22,"tal Mose; fri Mose; lägg port 6.4,-0.4; lägg skål 0.8,0.9; peka Mose"),(12,23,"himmelsljus Mose; belyft Mose; huka De äldste")]),
s(12,24, "stad", "kväll", "", &[]),
s(14,9, "havet", "kväll", "Mose, Israels barn*9, Egyptierna*5", &[(14,9,"ställ Mose 0,0.4; ställ Israels barn 4.6,-0.4; ställ Egyptierna -13,-0.4; lugn Mose"),(14,10,"mot Israels barn>Mose; rädd Israels barn; skrika Israels barn"),(14,11,"fri Israels barn; mot Mose>Israels barn"),(14,12,"rora Israels barn"),(14,13,"fri Israels barn; mot Mose>Israels barn; befalla Mose"),(14,14,"rora Mose"),(14,15,"fri Mose"),(14,16,""),(14,17,""),(14,18,""),(14,19,"tid natt; lugn Israels barn"),(14,20,"")]),
s(14,21, "havet", "natt", "Mose, Israels barn*9", &[(14,21,"ställ Mose -2.6,0.6; ställ Israels barn 1.4,-0.2; befalla Mose; mot Israels barn>Mose"),(14,22,"fri Mose; ställ Israels barn 0.6,-2.6")]),
s(14,23, "havet", "natt", "Egyptierna*7", &[(14,23,"ställ Egyptierna 0,0"),(14,24,"tid morgon; rädd Egyptierna"),(14,25,"vacka Egyptierna; talare Egyptens>Egyptierna")]),
s(14,26, "havet", "morgon", "Mose, Israels barn*9", &[(14,26,"ställ Mose -2.6,0.6; ställ Israels barn 1.6,0.2"),(14,27,"befalla Mose; mot Israels barn>Mose"),(14,28,""),(14,29,"fri Mose"),(14,30,"rädd Israels barn"),(14,31,"lugn Israels barn; knaboja Israels barn")]),
s(15,1, "havet", "dag", "", &[]),
// mannat (16:13–18): det ligger på marken på morgonen
s(16,13, "öken", "kväll", "Israels barn*9", &[(16,13,"ställ Israels barn 0,-0.2; peka Israels barn; lägg talt 6,-2"),(16,14,"tid morgon; fri Israels barn; sak bröd*6")]),
s(16,15, "öken", "morgon", "Mose, Israels barn*9", &[(16,15,"ställ Mose -2.6,0.5; ställ Israels barn 4.8,-0.2; mot Mose>Israels barn; mot Israels barn>Israels barn; sak bröd*6; huka Israels barn; rora Mose; tal ber 10 | Israels barn 3 | ber 12 | Mose"),(16,16,"rora Mose; fri Israels barn; mot Israels barn>Mose; tal Mose"),(16,17,"fri Mose; lyfta Israels barn"),(16,18,"fri Israels barn; glad Israels barn; sak korg*4,bröd*4")]),
s(16,19, "öken", "dag", "", &[]),
s(17,1, "öken", "dag", "Mose, Israels barn*9", &[(17,1,"ställ Mose 0,0.3; ställ Israels barn 4.6,-0.4; mot Mose>Israels barn; mot Israels barn>Mose"),(17,2,"arg Israels barn; rora Israels barn; fri Mose"),(17,3,"peka Israels barn"),(17,4,"rad Mose")]),
s(17,5, "öken", "dag", "Mose, De äldste*4, Israels barn*5", &[(17,5,"ställ Mose 0,0.3; ställ De äldste -4,-0.4; ställ Israels barn 9.4,-1; mot De äldste>Mose"),(17,6,"befalla Mose; mot De äldste>Mose"),(17,7,"fri Mose; lugn De äldste")]),
s(17,8, "öken", "dag", "", &[]),
// ett rike av präster (19:3–8): Mose på berget, sedan inför folket
s(19,3, "berg", "dag", "Mose", &[(19,3,"ställ Mose 0,0.3; himmelsljus Mose; knaboja Mose"),(19,4,""),(19,5,"fri Mose; belyft Mose"),(19,6,"")]),
s(19,7, "berg", "dag", "Mose, De äldste*3, Israels barn*6", &[(19,7,"ställ Mose -1.6,0.3; ställ De äldste 0.6,0.2; ställ Israels barn 4.6,-0.2; mot Mose>De äldste; mot De äldste>Mose; mot Israels barn>Mose; ge Mose"),(19,8,"tal ber 6 | Israels barn 8 | ber; fri Mose; vinka Israels barn; belyft De äldste")]),
s(19,9, "berg", "dag", "", &[]),
// Sinai (19:16–25): folket nedanför berget, Mose går upp ensam; elden, röken och molnet är effekternas
s(19,16, "berg", "morgon", "Mose, Israels barn*9", &[(19,16,"ställ Mose -1.6,0.4; ställ Israels barn 4.8,-0.1; lägg talt 11,-2; mot Israels barn>Mose; rädd Israels barn; huka Israels barn"),(19,17,"fri Israels barn; ställ Mose -3,0.4; ställ Israels barn 3.2,-0.1; mot Mose>Israels barn; vinka Mose"),(19,18,"fri Mose; vacka Israels barn; skaka 3"),(19,19,"fri Israels barn; knaboja Israels barn; mot Mose>Mose; rora Mose")]),
s(19,20, "berg", "dag", "Mose", &[(19,20,"ställ Mose 0,0.3; himmelsljus Mose"),(19,21,""),(19,22,""),(19,23,"rora Mose"),(19,24,"fri Mose")]),
s(19,25, "berg", "dag", "Mose, Israels barn*8", &[(19,25,"ställ Mose -1.6,0.4; ställ Israels barn 4.8,-0.1; mot Mose>Israels barn; mot Israels barn>Mose; befalla Mose")]),
// de tio orden (20:1–21): Gud talar till folket nedanför berget; sedan står de på avstånd och Mose går in i mörkret
s(20,1, "berg", "dag", "Mose, Israels barn*9", &[(20,1,"ställ Mose -1.6,0.4; ställ Israels barn 4.8,-0.1; mot Mose>Israels barn; mot Israels barn>Mose; rädd Israels barn"),(20,2,"knaboja Israels barn"),(20,3,""),(20,4,""),(20,5,""),(20,6,""),(20,7,""),(20,8,"fri Israels barn"),(20,9,""),(20,10,""),(20,11,""),(20,12,"mot Israels barn>Israels barn"),(20,13,"mot Israels barn>Mose"),(20,14,""),(20,15,""),(20,16,""),(20,17,"")]),
s(20,18, "berg", "dag", "Mose, Israels barn*9", &[(20,18,"ställ Mose -1.6,0.4; ställ Israels barn 4.8,-0.1; mot Mose>Israels barn; mot Israels barn>Mose; rädd Israels barn; paus 1; ställ Israels barn 6.4,-0.1"),(20,19,"be Israels barn"),(20,20,"rora Mose; lugn Israels barn; fri Israels barn"),(20,21,"fri Mose; ställ Mose -7,-1")]),
s(20,22, "berg", "dag", "", &[]),
// förbundet (24:3–8): Mose läser ur boken inför folket vid altaret
s(24,3, "berg", "dag", "Mose, Israels barn*9", &[(24,3,"ställ Mose -1.6,0.4; ställ Israels barn 5.2,-0.2; mot Mose>Israels barn; mot Israels barn>Mose; rora Mose; tal ber 21 | Israels barn"),(24,4,"tid morgon; fri Mose; lägg altare -4.2,-0.4"),(24,5,"glad Israels barn"),(24,6,"mot Mose>Mose"),(24,7,"mot Mose>Israels barn; sak rulle; rad Mose"),(24,8,"befalla Mose; knaboja Israels barn")]),
s(24,9, "berg", "dag", "", &[]),
// förebilden på berget (25:40)
s(25,40, "berg", "dag", "Mose", &[(25,40,"ställ Mose 0,0.3; himmelsljus Mose; knaboja Mose; belyft Mose")]),
s(26,1, "berg", "dag", "", &[]),
// tavlorna ges åt Mose ensam på berget
s(31,18, "berg", "dag", "Mose", &[(31,18,"ställ Mose 0,0.3; himmelsljus Mose; knaboja Mose; ta Mose; lägg stentavlor 1.1,0.4")]),
// kalven (32:1–6): Aron och folket; Mose är inte där. 32:7–14 är Mose på berget
s(32,1, "berg", "dag", "Aron, Israels barn*9", &[(32,1,"ställ Aron -1.6,0.4; ställ Israels barn 5.2,-0.2; mot Aron>Israels barn; mot Israels barn>Aron; arg Israels barn; peka Israels barn"),(32,2,"fri Israels barn; rora Aron"),(32,3,"fri Aron; ge Israels barn; ta Aron"),(32,4,"fri Aron; fri Israels barn; lägg guldkalv -3.2,-0.4; peka Aron; rora Israels barn"),(32,5,"fri Israels barn; lägg altare -5.4,0.2; befalla Aron"),(32,6,"tid morgon; fri Aron; glad Israels barn; sittamark Israels barn; ata Israels barn; paus 2.5; fri Israels barn; hoppa Israels barn")]),
s(32,7, "berg", "dag", "Mose", &[(32,7,"ställ Mose 0,0.3; himmelsljus Mose; rädd Mose"),(32,8,""),(32,9,""),(32,10,""),(32,11,"be Mose"),(32,12,"tal Mose"),(32,13,""),(32,14,"himmelsljus bort; lugn Mose; fri Mose")]),
s(32,15, "berg", "dag", "", &[]),
// Mose ber att få se härligheten (33:12–23): han är ensam, Gud hörs
s(33,12, "berg", "dag", "Mose", &[(33,12,"ställ Mose 0,0.3; himmelsljus Mose; rora Mose"),(33,13,"be Mose"),(33,14,"fri Mose"),(33,15,"be Mose"),(33,16,""),(33,17,"fri Mose"),(33,18,"belyft Mose"),(33,19,"knaboja Mose"),(33,20,""),(33,21,"fri Mose"),(33,22,""),(33,23,"")]),
s(34,1, "berg", "morgon", "", &[]),
// ansiktet som strålar och täckelset (34:29–35)
s(34,29, "berg", "dag", "Mose", &[(34,29,"ställ Mose 0,0.3; strålar Mose; sak stentavlor")]),
s(34,30, "berg", "dag", "Mose, Aron, Israels barn*5", &[(34,30,"ställ Mose -2.2,0.4; strålar Mose; ställ Aron 1.4,0.3; ställ Israels barn 4.6,-0.4; mot Mose>Aron; mot Aron>Mose; mot Israels barn>Mose; rädd Aron; rädd Israels barn"),(34,31,"rora Mose; fri Aron; fri Israels barn; lugn Aron; ställ Aron 0,0.3"),(34,32,"ställ Israels barn 3.6,-0.4; lugn Israels barn; befalla Mose"),(34,33,"fri Mose; ta Mose; paus 1; täckelse Mose; fri Mose")]),
s(34,34, "berg", "dag", "Mose", &[(34,34,"ställ Mose 0,0.3; strålar Mose; täckelse Mose; paus 1; utan_täckelse Mose; himmelsljus Mose")]),
s(34,35, "berg", "dag", "Mose, Aron, Israels barn*7", &[(34,35,"ställ Mose -2,0.4; strålar Mose; ställ Aron 1.2,0.3; ställ Israels barn 5.6,-0.4; mot Mose>Aron; mot Aron>Mose; mot Israels barn>Mose; paus 2; ta Mose; täckelse Mose; fri Mose")]),
s(35,1, "berg", "dag", "", &[]),
// tabernaklet reses (40:17–27): tältet, kistan (arken), bordet med bröden, ljuset och altaret
s(40,17, "öken", "dag", "Mose, Männen*4", &[(40,17,"ställ Mose -1.6,0.5; ställ Männen 6,0.1; lägg talt 2.4,-1.8; mot Mose>Männen; mot Männen>Mose; peka Mose"),(40,18,"rora Mose"),(40,19,"fri Mose; belyft Männen"),(40,20,"fri Männen; lägg kista 0.6,0.5; ställ Mose -0.6,0.5; knaboja Mose; rora Mose"),(40,21,"fri Mose"),(40,22,"lägg bord 3,0"),(40,23,"lägg bröd 2.7,0.3; lägg bröd 3.3,0.3; ge Mose"),(40,24,"lägg lampa -2.4,-0.1"),(40,25,"rora Mose"),(40,26,"lägg altare 4.8,0.1"),(40,27,"fri Mose; belyft Mose; knaboja Männen")]),
s(40,28, "öken", "dag", "", &[]),
];
