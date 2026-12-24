// Första Kungaboken, läst för hand till en del: 18:17–40 (Karmel) och 19:4–18 (Horeb: Elia är ensam). Baals profeter och Elia har var sitt altare; ingen står i elden.
use super::super::{s, Scen};
pub const SCENER: &[Scen] = &[
// Elia inför Ahab (17:1): inget regn förrän han säger det
s(17,1, "palats", "dag", "Ahab, Elia", &[(17,1,"tal ber 11 | Elia; ställ Ahab 1.6,0.2; ställ Elia -1,0.3; kommer Elia; vänta Elia; mot Elia>Ahab; mot Ahab>Elia; befalla Elia; arg Ahab")]),
s(17,2, "flod", "dag", "", &[]),
// änkans son får liv (17:17–24): pojken ligger och sover, döden visas inte nära
s(17,17, "hus", "dag", "Änkan, Elia, Pojken", &[(17,17,"ställ Änkan 0.8,0.4; ställ Pojken 2.4,0.5; barn Pojken; ligga Pojken; sover Pojken; knaboja Änkan; mot Änkan>Pojken; ställ Elia -1.6,0.4; mot Elia>Änkan; rädd Änkan"),(17,18,"mot Änkan>Elia; rora Änkan"),(17,19,"ge Elia")]),
s(17,20, "hus", "dag", "Elia, Pojken", &[(17,20,"ställ Elia -0.6,0.4; ställ Pojken 1,0.5; barn Pojken; ligga Pojken; sover Pojken; mot Elia>Pojken; belyft Elia"),(17,21,"knaboja Elia; rora Elia"),(17,22,"himmelsljus Pojken; paus 2; vaken Pojken; fri Pojken; fri Elia; glad Elia; glad Pojken")]),
s(17,23, "hus", "dag", "Elia, Pojken, Änkan", &[(17,23,"ställ Elia -1.4,0.4; ställ Pojken 0.2,0.5; barn Pojken; ställ Änkan 1.8,0.4; mot Elia>Änkan; mot Pojken>Änkan; mot Änkan>Pojken; ge Elia; glad Pojken; glad Änkan"),(17,24,"mot Änkan>Elia; ge Änkan")]),
s(18,1, "hus", "dag", "", &[]),
s(18,17, "berg", "dag", "Ahab, Elia", &[(18,17,"ställ Ahab 1.4,0; ställ Elia -1,0.2; mot Ahab>Elia; mot Elia>Ahab; arg Ahab"),(18,18,"rora Elia"),(18,19,"peka Elia")]),
s(18,20, "berg", "dag", "Elia, Ahab, Folket*7, Baals profeter*7", &[(18,20,"ställ Elia 0,0.4; ställ Ahab 1.8,-0.6; ställ Folket -5,-0.6; ställ Baals profeter 9,-0.4; mot Folket>Elia; mot Baals profeter>Elia"),(18,21,"mot Elia>Folket; befalla Elia"),(18,22,"rora Elia"),(18,23,"peka Elia"),(18,24,"rora Elia; mot Folket>Elia"),(18,25,"mot Elia>Baals profeter; peka Elia"),(18,26,"fri Elia; lägg altare 5,-0.8; belyft Baals profeter; skrika Baals profeter"),(18,27,"mot Elia>Baals profeter; rora Elia"),(18,28,"skrika Baals profeter"),(18,29,"belyft Baals profeter; fri Elia")]),
s(18,30, "berg", "kväll", "Elia, Folket*9, Baals profeter*5", &[(18,30,"lägg altare 2.6,-0.2; ställ Elia 0,0.5; ställ Folket -5.4,-0.4; ställ Baals profeter 7.6,-0.8; vinka Elia; mot Folket>Elia"),(18,31,"mot Elia>Baals profeter; fri Elia"),(18,32,"lyfta Elia"),(18,33,"ta Elia"),(18,34,"rora Elia; sak kruka*4"),(18,35,"fri Elia"),(18,36,"be Elia"),(18,37,"belyft Elia"),(18,38,"rädd Folket; rädd Baals profeter"),(18,39,"prostrera Folket; fri Elia"),(18,40,"peka Elia; mot Elia>Baals profeter; fri Folket")]),
// Elia ber på Karmel och regnet kommer (18:41–45)
s(18,41, "berg", "kväll", "Elia, Ahab", &[(18,41,"tal ber 5 | Elia; ställ Elia 0,0.3; ställ Ahab 1.8,0.2; mot Elia>Ahab; mot Ahab>Elia; peka Elia")]),
s(18,42, "berg", "kväll", "Elia, Tjänaren", &[(18,42,"ställ Elia 0,0.3; ställ Tjänaren -2,0.2; mot Tjänaren>Elia; huka Elia"),(18,43,"tal ber 5 | Elia 8 | ber 8 | Tjänaren 3 | ber 5 | Elia; mot Elia>Tjänaren; ställ Tjänaren -4.4,-0.2; vänta Tjänaren; mot Tjänaren>Elia"),(18,44,"tal ber 9 | Tjänaren 12 | ber 3 | Elia; ställ Tjänaren -1.8,0.2; vänta Tjänaren; mot Tjänaren>Elia; peka Tjänaren; paus 3; fri Elia; befalla Elia"),(18,45,"fri Tjänaren; belyft Elia")]),
s(18,46, "väg", "kväll", "", &[]),
s(19,4, "öken", "dag", "Elia, Ängeln", &[(19,4,"lägg buske -0.7,-0.7; ställ Elia 0,0.2; göms Ängeln; sittamark Elia"),(19,5,"sover Elia; syns Ängeln; ställ Ängeln 1.5,-0.1; mot Ängeln>Elia; rora Ängeln"),(19,6,"vaken Elia; sittamark Elia; sak bröd*1,kruka*1; fri Ängeln"),(19,7,"mot Ängeln>Elia; rora Ängeln"),(19,8,"göms Ängeln; fri Elia; ata Elia")]),
s(19,9, "berg", "natt", "Elia", &[(19,9,"lägg grotta -2.6,-1.6; ställ Elia -1.9,-0.4; sittamark Elia"),(19,10,"rora Elia"),(19,11,"tid morgon; fri Elia; paus 2; skaka 4; rädd Elia"),(19,12,""),(19,13,"ställ Elia 0,0.3; lugn Elia; rad Elia"),(19,14,"rora Elia"),(19,15,"fri Elia"),(19,16,""),(19,17,""),(19,18,"")]),
s(19,19, "åker", "dag", "", &[]),
];
