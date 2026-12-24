// Fjärde Moseboken, läst för hand till en del: 16:1–11 (Koras uppror) och 16:25–34 (jorden öppnar sig). Datan och Abiram försvinner i dammet: ingen syns falla.
use super::super::{s, Scen};
pub const SCENER: &[Scen] = &[
// HERREN talar om Mose (12:4–8): molnpelaren är ljus vid tältet
s(12,4, "öken", "dag", "Mose, Aron, Mirjam", &[(12,4,"ställ Mose -1.6,0.4; ställ Aron 0.4,0.4; ställ Mirjam 1.9,0.3; lägg talt -4.8,-1.6; kommer Mose; kommer Aron; kommer Mirjam"),(12,5,"himmelsljus Aron; rädd Aron; rädd Mirjam"),(12,6,"knaboja Aron; knaboja Mirjam"),(12,7,"himmelsljus Mose; belyft Mose"),(12,8,"")]),
s(12,9, "öken", "dag", "", &[]),
// fyrtio år i öknen (14:26–30)
s(14,26, "öken", "dag", "Mose, Aron, Israels barn*8", &[(14,26,"ställ Mose -1.6,0.4; ställ Aron -3,0.3; ställ Israels barn 4,-0.1; himmelsljus Mose; mot Israels barn>Mose; huka Mose"),(14,27,"rädd Israels barn"),(14,28,"tal Gud; knaboja Mose"),(14,29,"huka Israels barn"),(14,30,"")]),
s(14,31, "öken", "dag", "", &[]),
// Koras uppror (16:1–11): Mose faller ner och svarar
s(16,1, "öken", "dag", "Mose, Aron, Kora, Datan och Abiram*2, Ledarna*5", &[(16,1,"ställ Mose -2.6,0.4; ställ Aron -4,0.2; ställ Kora -0.4,0.4; ställ Datan och Abiram 1.8,0.2; ställ Ledarna 4.2,-0.2; lägg talt -8,-2.6; mot Mose>Kora; mot Aron>Kora; mot Kora>Mose; mot Datan och Abiram>Mose; mot Ledarna>Mose"),(16,2,"arg Kora; arg Ledarna"),(16,3,"talare Kora m.fl.>Kora; peka Kora; peka Datan och Abiram"),(16,4,"fri Kora; fri Datan och Abiram; prostrera Mose; rädd Aron"),(16,5,"paus 1; fri Mose; peka Mose"),(16,6,"tal Mose; fri Mose; ge Mose"),(16,7,""),(16,8,"rora Mose"),(16,9,"fri Mose"),(16,10,"peka Mose"),(16,11,"fri Mose; ge Mose")]),
s(16,12, "öken", "dag", "", &[]),
s(16,25, "öken", "dag", "Mose, De äldste*3, Datan och Abiram*2, Israels barn*7", &[(16,25,"ställ Mose -3,0.4; ställ De äldste -6.4,-0.4; ställ Datan och Abiram 4,0.6; ställ Israels barn 7,-1.2; lägg talt 4.4,-3.4; mot Mose>Datan och Abiram; mot Datan och Abiram>Mose"),(16,26,"mot Mose>Israels barn; befalla Mose"),(16,27,"fri Mose; ställ Israels barn 13,-1; arg Datan och Abiram"),(16,28,"mot Mose>Israels barn; rora Mose"),(16,29,"fri Mose"),(16,30,"peka Mose")]),
s(16,31, "öken", "dag", "Mose, De äldste*3, Datan och Abiram*2, Israels barn*7", &[(16,31,"ställ Mose -3.4,0.6; ställ De äldste -6.4,-0.2; ställ Datan och Abiram 3,0.6; ställ Israels barn 12,-0.6; lägg talt 3.6,-3.4; rädd Datan och Abiram; vacka Datan och Abiram"),(16,32,"paus 1; göms Datan och Abiram; undan talt; rädd Israels barn"),(16,33,""),(16,34,"löper Israels barn 26,-1")]),
s(16,35, "öken", "dag", "", &[]),
// Bileam och åsnan (22:21–35)
s(22,21, "väg", "morgon", "Bileam, Tjänarna*2, Ängeln", &[(22,21,"lägg åsna 0,0.25; ställ Bileam 0,0.3; höjd Bileam 0.75; sitta Bileam; ställ Tjänarna -3.4,0.1; ställ Ängeln 3.4,0.2; göms Ängeln; mot Bileam>Ängeln; mot Tjänarna>Ängeln"),(22,22,"syns Ängeln; mot Ängeln>Bileam; himmelsljus Ängeln; sak svärd*1"),(22,23,"arg Bileam"),(22,24,""),(22,25,""),(22,26,""),(22,27,"höjd Bileam 0; ställ Bileam -1.4,0.4; fri Bileam; mot Bileam>Ängeln; arg Bileam; befalla Bileam"),(22,28,"fri Bileam"),(22,29,"rora Bileam"),(22,30,""),(22,31,"lugn Bileam; mot Bileam>Ängeln; prostrera Bileam"),(22,32,""),(22,33,""),(22,34,"fri Bileam; knaboja Bileam"),(22,35,"fri Bileam; peka Ängeln")]),
s(22,36, "väg", "dag", "", &[]),
];
