// Första Moseboken, läst för hand till en del: bara 19:1–29 (2026-12-22, hans bild av Sodom: "de står rätt grötigt … husen bör raseras … när de flyr").
// Elden faller i 19:24, när Lot redan är i Soar (19:23): ingen av dem som flyr står kvar i staden. Husen faller i src/effekt.rs (nedslag).
use super::super::{s, Scen};
pub const SCENER: &[Scen] = &[
// det torra stiger fram ur havet (1:9–10); ingen människa finns än, ~Adam är dold
s(1,9, "havet", "dag", "~Adam", &[(1,9,"ställ Adam 0,0; göms Adam"),(1,10,"")]),
s(1,11, "äng", "dag", "", &[]),
// 1:26–31: människan skapas, man och kvinna, bland djuren (förut syntes ingen människa). Gud är bara ljus och röst
s(1,26, "äng", "dag", "Adam, Eva", &[(1,26,"ställ Adam -0.6,0.3; ställ Eva 1,0.2; göms Adam; göms Eva; lägg tacka -3.4,0; lägg oxe 4.2,-0.6; lägg tacka 3,0.8"),(1,27,"himmelsljus Adam; paus 2; syns Adam; syns Eva; mot Adam>Eva; mot Eva>Adam; paus 2; belyft Adam; belyft Eva"),(1,28,"ge Adam; fri Eva"),(1,29,"peka Adam; mot Eva>Adam"),(1,30,"fri Adam; tal Gud -4 | ber"),(1,31,"himmelsljus bort; glad Adam; glad Eva; belyft Adam")]),
s(2,1, "äng", "kväll", "", &[]),
// 2:7 och 2:15–25: mannen formas, är ensam, sover, får kvinnan (2026-12-23, förut tom mark och två män i 2:22–23). Gud syns bara som ljus
s(2,7, "äng", "morgon", "Adam", &[(2,7,"ställ Adam 0,0.3; ligga Adam; sover Adam; himmelsljus Adam; paus 2.5; vaken Adam; fri Adam; belyft Adam")]),
s(2,8, "örtagård", "dag", "", &[]),
s(2,15, "örtagård", "dag", "Adam", &[(2,15,"ställ Adam 0,0.3; kommer Adam; vänta Adam; rora Adam"),(2,16,"fri Adam; himmelsljus Adam; belyft Adam"),(2,17,""),(2,18,"fri Adam")]),
s(2,19, "örtagård", "dag", "", &[]),
s(2,21, "örtagård", "dag", "Adam, Eva", &[(2,21,"ställ Adam 0,0.4; ställ Eva 2.4,0.2; göms Eva; ligga Adam; sover Adam; himmelsljus Adam"),(2,22,"syns Eva; himmelsljus Eva; paus 1.5; vaken Adam; fri Adam; mot Adam>Eva; mot Eva>Adam"),(2,23,"himmelsljus bort; glad Adam; glad Eva; ge Adam"),(2,24,"fri Adam; nära Eva>Adam; ta Adam; ta Eva"),(2,25,"fri Adam; fri Eva; glad Adam; glad Eva")]),
s(3,1, "örtagård", "dag", "Eva, Adam", &[(3,1,"ställ Eva 0,0.3; ställ Adam 4.4,-0.4; göms Adam; lägg orm -1.5,0.5"),(3,2,"ge Eva"),(3,3,"peka Eva"),(3,4,"fri Eva"),(3,5,"rora Eva"),(3,6,"fri Eva; ta Eva; sak frukt*2; ata Eva; paus 1.5; syns Adam; ställ Adam 1.5,0.2; vänta Adam; mot Eva>Adam; mot Adam>Eva; fri Eva; ge Eva; paus 1; ta Adam; ata Adam")]),
// från fallet till domen (3:7–19): Gud hörs, de två gömmer sig bland träden och kommer fram
s(3,7, "örtagård", "dag", "Adam, Eva", &[(3,7,"ställ Adam -0.8,0.3; ställ Eva 1,0.2; mot Adam>Eva; mot Eva>Adam; rädd Adam; rädd Eva"),(3,8,"tid kväll; lägg buske -0.6,1; lägg buske 1.1,1; huka Adam; huka Eva"),(3,9,"himmelsljus Adam"),(3,10,"undan buske; fri Adam; fri Eva; rädd Adam; rora Adam"),(3,11,"fri Adam"),(3,12,"peka Adam; mot Adam>Eva"),(3,13,"fri Adam; rora Eva; rädd Eva"),(3,14,"fri Eva; lägg orm 3.2,0.6; himmelsljus bort"),(3,15,""),(3,16,"himmelsljus Eva; knaboja Eva"),(3,17,"himmelsljus Adam; knaboja Adam"),(3,18,""),(3,19,"prostrera Adam")]),
s(3,20, "örtagård", "kväll", "", &[]),
// offren (4:3–5): Kain med grödan, Abel med lammet; ljuset faller på Abel
s(4,3, "åker", "dag", "Kain, Abel", &[(4,3,"ställ Kain -1.6,0.3; lägg altare -3,0; ställ Abel 2,0.3; lägg altare 3.3,0; lägg säd -2.4,0.7; knaboja Kain; mot Abel>Kain"),(4,4,"lägg tacka 2.8,0.8; knaboja Abel; himmelsljus Abel"),(4,5,"fri Kain; mot Kain>Abel; arg Kain")]),
// Kain och Abel ute på marken (4:6–9): dödandet visas inte, bara Kain ensam efteråt
s(4,6, "åker", "dag", "Kain, Abel", &[(4,6,"ställ Kain 0,0.3; arg Kain; himmelsljus Kain; ställ Abel 6,-0.4; göms Abel"),(4,7,"rora Kain"),(4,8,"tal ber; himmelsljus bort; syns Abel; ställ Abel 1.8,0.2; vänta Abel; mot Abel>Kain; mot Kain>Abel; tala Kain; paus 3; ställ Abel 10,-1.4; ställ Kain 8.4,-1.4")]),
s(4,9, "åker", "kväll", "Kain", &[(4,9,"tal ber 5 | Gud 5 | ber 2 | Kain; ställ Kain 0,0.3; himmelsljus Kain; rädd Kain; rora Kain")]),
s(4,10, "åker", "dag", "", &[]),
// Hanok (5:22–24): han vandrar med Gud (ljuset) och hämtas
s(5,22, "äng", "dag", "Hanok, Barnen*3", &[(5,22,"ställ Hanok -1.4,0.3; ställ Barnen 2.4,0.2; mot Barnen>Hanok; himmelsljus Hanok"),(5,23,"belyft Hanok")]),
s(5,24, "äng", "kväll", "Hanok", &[(5,24,"ställ Hanok 0,0.3; himmelsljus Hanok; belyft Hanok; paus 9; upp Hanok")]),
s(5,25, "äng", "dag", "", &[]),
// Noa bygger arken (6:22)
s(6,22, "äng", "dag", "Noa, Noas söner*3", &[(6,22,"lägg noas ark 12,-66; ställ Noa -2,0.5; ställ Noas söner 0.6,0.3; sak yxa*2; huka Noa; huka Noas söner; rora Noa; mot Noa>Noas söner")]),
// Noa och hans familj går in i arken (7:1–16)
s(7,1, "äng", "dag", "Noa", &[(7,1,"lägg noas ark 14,-66; ställ Noa -1,0.4; himmelsljus Noa; knaboja Noa"),(7,2,""),(7,3,""),(7,4,""),(7,5,"fri Noa; belyft Noa"),(7,6,"")]),
s(7,7, "äng", "kväll", "Noa, Noas söner*3, Noas hustru, Noas sonhustrur*3", &[(7,7,"lägg noas ark 14,-66; lägg oxe 6,-3; lägg tacka 4,-3.4; lägg tacka 8,-3.2; ställ Noa 1.4,0.3; ställ Noas hustru 0.2,0.2; ställ Noas söner -1.6,0.1; ställ Noas sonhustrur -5,0.1; kommer Noa; kommer Noas hustru; kommer Noas söner; kommer Noas sonhustrur"),(7,8,""),(7,9,"bort Noas sonhustrur"),(7,10,""),(7,11,""),(7,12,""),(7,13,"fri Noa; bort Noas söner; bort Noas hustru"),(7,14,""),(7,15,""),(7,16,"belyft Noa; paus 3; bort Noa")]),
s(7,17, "på sjön", "dag", "~Noa", &[(7,17,"ställ Noa 0,0; göms Noa; lägg noas ark 0,-60"),(7,18,""),(7,19,""),(7,20,""),(7,21,""),(7,22,""),(7,23,""),(7,24,"")]),
s(8,1, "på sjön", "dag", "", &[]),
// Noa bygger (6:22): han och sönerna med yxor och trä; själva arken är inte ritad i spelet
// kallelsen och vägen till Kanaan (12:1–9): Gud hörs, Abram är ensam
s(12,1, "stad", "dag", "Abraham", &[(12,1,"ställ Abraham 0,0.3; himmelsljus Abraham"),(12,2,""),(12,3,"knaboja Abraham")]),
s(12,4, "väg", "morgon", "Abraham, Sara, Lot, Tjänarna*4", &[(12,4,"ställ Abraham 1.4,0.4; ställ Sara 0,0.3; ställ Lot 2.8,0.2; ställ Tjänarna -3,-0.2; kommer Abraham; kommer Sara; kommer Lot; kommer Tjänarna"),(12,5,"vänta Tjänarna; glad Abraham")]),
s(12,6, "äng", "dag", "Abraham", &[(12,6,"ställ Abraham 0,0.3"),(12,7,"himmelsljus Abraham; paus 2; lägg altare 2.4,0.1; ge Abraham")]),
s(12,8, "berg", "kväll", "Abraham, Sara, Lot", &[(12,8,"ställ Abraham 0,0.4; ställ Sara -2.6,0; ställ Lot -3.9,0.2; lägg talt -6,-1.6; lägg altare 2.2,0.1; mot Sara>Abraham; mot Lot>Abraham; knaboja Abraham; be Abraham")]),
s(12,9, "väg", "dag", "Abraham, Sara, Lot, Tjänarna*4", &[(12,9,"ställ Abraham 1.4,0.4; ställ Sara 0,0.3; ställ Lot 2.8,0.2; ställ Tjänarna -3,-0.2; kommer Abraham; kommer Sara; kommer Lot; kommer Tjänarna")]),
s(12,10, "öken", "dag", "", &[]),
// Melkisedek (14:17–20): ute i dalen, inte inomhus
s(14,17, "äng", "dag", "Abraham, Kungen i Sodom, Tjänarna*4", &[(14,17,"ställ Abraham 0,0.4; ställ Tjänarna -5.4,0; ställ Kungen i Sodom 3,0.2; mot Abraham>Kungen i Sodom; mot Kungen i Sodom>Abraham; mot Tjänarna>Kungen i Sodom")]),
s(14,18, "äng", "dag", "Abraham, Melkisedek, Tjänarna*4", &[(14,18,"ställ Abraham 1.6,0.4; ställ Melkisedek -0.8,0.4; ställ Tjänarna 4.4,0; lägg bröd 0.1,0.8; lägg bägare 0.6,0.8; mot Melkisedek>Abraham; mot Abraham>Melkisedek; mot Tjänarna>Melkisedek; ge Melkisedek"),(14,19,"fri Melkisedek; belyft Melkisedek; huka Abraham"),(14,20,"tal Melkisedek 13 | ber; paus 6; fri Abraham; fri Melkisedek; ge Abraham; ta Melkisedek; sak säck*3,fat*2")]),
s(14,21, "äng", "dag", "", &[]),
// löftet om natten: Abram ser stjärnorna (15:1–6), förut mitt på dagen
s(15,1, "äng", "natt", "Abraham", &[(15,1,"ställ Abraham 0,0.3; lägg talt 4.6,-1.4; himmelsljus Abraham; rädd Abraham"),(15,2,"lugn Abraham; rora Abraham"),(15,3,""),(15,4,"fri Abraham"),(15,5,"himmelsljus bort; ställ Abraham -1.6,0.5; belyft Abraham; tal ber 7 | Gud 12 | ber 5 | Gud"),(15,6,"be Abraham")]),
s(15,7, "äng", "natt", "", &[]),
// förbundet (17:1–27): vid tältet, inte i ett hus. Han faller ner två gånger (17:3, 17:17); omskärelsen visas aldrig, bara de som samlas
s(17,1, "äng", "dag", "Abraham", &[(17,1,"ställ Abraham 0,0.3; lägg talt 4.6,-1.4; himmelsljus Abraham"),(17,2,""),(17,3,"prostrera Abraham"),(17,4,""),(17,5,""),(17,6,""),(17,7,""),(17,8,""),(17,9,"knaboja Abraham"),(17,10,""),(17,11,""),(17,12,""),(17,13,""),(17,14,""),(17,15,"fri Abraham"),(17,16,""),(17,17,"prostrera Abraham; glad Abraham"),(17,18,"knaboja Abraham"),(17,19,""),(17,20,""),(17,21,""),(17,22,"himmelsljus bort; fri Abraham; belyft Abraham")]),
s(17,23, "äng", "dag", "Abraham, Ismael, Tjänarna*4", &[(17,23,"ställ Abraham 0,0.4; ställ Ismael 1.7,0.3; barn Ismael; ställ Tjänarna 4,-0.4; lägg talt -4.4,-1.4; mot Tjänarna>Abraham; mot Ismael>Abraham; rora Abraham"),(17,24,"fri Abraham"),(17,25,""),(17,26,""),(17,27,"")]),
// de tre männen i Mamre (18:1–15): Abraham utanför, Sara i tältöppningen bakom honom
s(18,1, "äng", "dag", "Abraham, Männen*3, Sara", &[(18,1,"ställ Abraham -1.4,0.3; ställ Männen 7,0.1; göms Männen; ställ Sara -4,-0.7; göms Sara; lägg talt -4.6,-1.6; sittamark Abraham"),(18,2,"syns Männen; ställ Männen 2.4,0; fri Abraham; mot Abraham>Männen; paus 1; prostrera Abraham"),(18,3,"knaboja Abraham"),(18,4,"fri Abraham; ge Abraham"),(18,5,"rora Abraham; tal Abraham 24 | ber 2 | Männen"),(18,6,"fri Abraham; syns Sara; mot Sara>Abraham; mot Abraham>Sara"),(18,7,"göms Sara; mot Abraham>Männen"),(18,8,"sittamark Männen; ata Männen; sak bröd*3"),(18,9,"fri Männen; syns Sara; peka Abraham; tal ber 5 | Männen 5 | ber 2 | Abraham"),(18,10,"fri Abraham; mot Sara>Männen; mot Männen>Abraham; tal ber 3 | Gud 22 | ber"),(18,11,""),(18,12,"glad Sara; rora Sara"),(18,13,"fri Sara; mot Männen>Abraham"),(18,14,""),(18,15,"rädd Sara; rora Sara; tal ber 4 | Sara 3 | ber 7 | Gud")]),
s(18,16, "väg", "dag", "Abraham, Männen*3", &[(18,16,"ställ Männen 1.8,0; ställ Abraham -1,0.4; mot Männen>Männen"),(18,17,"mot Männen>Abraham"),(18,18,"himmelsljus Abraham"),(18,19,""),(18,20,"himmelsljus bort"),(18,21,"")]),
s(18,22, "väg", "kväll", "Abraham", &[(18,22,"ställ Abraham 0,0.3; himmelsljus Abraham"),(18,23,"rora Abraham"),(18,24,""),(18,25,""),(18,26,"fri Abraham"),(18,27,"be Abraham"),(18,28,""),(18,29,""),(18,30,""),(18,31,""),(18,32,"knaboja Abraham"),(18,33,"himmelsljus bort; fri Abraham")]),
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
// Isak föds och Hagar drivs ut (21:1–13)
s(21,1, "äng", "dag", "Sara", &[(21,1,"ställ Sara 0,0.3; lägg talt 4.4,-1.4; himmelsljus Sara")]),
s(21,2, "äng", "dag", "Sara, Abraham", &[(21,2,"ställ Sara 0,0.3; ställ Abraham 1.8,0.2; lägg talt 4.8,-1.4; famn Sara; mot Abraham>Sara; mot Sara>Abraham; glad Sara; glad Abraham"),(21,3,"rora Abraham"),(21,4,"fri Abraham"),(21,5,""),(21,6,"glad Sara"),(21,7,"")]),
s(21,8, "äng", "dag", "Abraham, Sara, Isak, Hagar, Ismael", &[(21,8,"ställ Abraham 0,0.4; ställ Isak 1.2,0.5; barn Isak; ställ Sara 2.4,0.2; ställ Hagar -5.4,-0.6; ställ Ismael -4,-0.3; barn Ismael; lägg talt 5.4,-1.5; lägg bröd 0.6,0.9; glad Abraham"),(21,9,"mot Ismael>Isak; peka Ismael; arg Sara; mot Sara>Ismael"),(21,10,"fri Ismael; mot Sara>Abraham; peka Sara"),(21,11,"fri Sara; mot Abraham>Ismael; rädd Abraham")]),
s(21,12, "äng", "kväll", "Abraham", &[(21,12,"ställ Abraham 0,0.3; himmelsljus Abraham"),(21,13,"lugn Abraham")]),
s(21,14, "öken", "morgon", "", &[]),
// Isaks offer (22:6–18): Isak bär veden; altaret; ängeln från himlen; baggen i snåret. Kniven visas inte nära
s(22,6, "berg", "dag", "Abraham, Isak", &[(22,6,"ställ Abraham -1,0.4; ställ Isak 0.8,0.4; kommer Abraham; kommer Isak; mot Isak>Abraham"),(22,7,"tal ber 8 | Isak 2 | ber 2 | Abraham 5 | ber 2 | Isak; mot Abraham>Isak; rora Isak"),(22,8,"tal ber 2 | Abraham 9 | ber; fri Isak; ge Abraham; himmelsljus Abraham")]),
s(22,9, "berg", "dag", "Abraham, Isak, Ängeln", &[(22,9,"ställ Ängeln 4.4,-0.6; höjd Ängeln 1.8; göms Ängeln; ställ Abraham -0.6,0.4; lägg altare 1.4,0.3; ställ Isak 1.4,0.45; mot Abraham>Isak; mot Isak>Abraham; höjd Isak 0.8; sittamark Isak; rora Abraham"),(22,10,"rädd Abraham; rora Abraham"),(22,11,"fri Abraham; syns Ängeln; himmelsljus Ängeln; mot Ängeln>Abraham; mot Abraham>Ängeln; ge Ängeln"),(22,12,"knaboja Abraham; glad Isak")]),
s(22,13, "berg", "dag", "Abraham, Isak, Ängeln", &[(22,13,"ställ Ängeln 5.4,-0.6; höjd Ängeln 1.8; göms Ängeln; ställ Abraham -0.6,0.4; ställ Isak 1.2,0.4; lägg buske 3.6,0.2; lägg tacka 3.3,0.5; lägg altare -2.6,0; mot Abraham>Isak; paus 1; peka Abraham; glad Isak; glad Abraham"),(22,14,"fri Abraham; belyft Abraham"),(22,15,"fri Abraham; syns Ängeln; himmelsljus Ängeln; mot Ängeln>Abraham; mot Abraham>Ängeln"),(22,16,"knaboja Abraham; ge Ängeln"),(22,17,""),(22,18,"")]),
s(22,19, "berg", "dag", "", &[]),
// Isak ber, Rebecka frågar HERREN, tvillingarna (25:19–26)
s(25,19, "äng", "dag", "Isak, Rebecka", &[(25,19,"ställ Isak 0,0.3; ställ Rebecka 2.2,0.1; lägg talt 5,-1.4"),(25,20,"mot Isak>Rebecka; mot Rebecka>Isak"),(25,21,"knaboja Isak; himmelsljus Isak")]),
s(25,22, "äng", "dag", "Rebecka", &[(25,22,"ställ Rebecka 0,0.3; rädd Rebecka; paus 1.5; knaboja Rebecka"),(25,23,"himmelsljus Rebecka")]),
s(25,24, "äng", "dag", "Rebecka, Isak", &[(25,24,"ställ Rebecka 0,0.3; ställ Isak -1.9,0.1; lägg talt 4.6,-1.4; mot Isak>Rebecka; mot Rebecka>Isak"),(25,25,"famn Rebecka; glad Rebecka"),(25,26,"glad Isak")]),
s(25,27, "äng", "dag", "", &[]),
// soppan (25:29–34): Esau säljer förstfödslorätten
s(25,29, "äng", "dag", "Jakob, Esau", &[(25,29,"ställ Jakob -0.8,0.4; ställ Esau 1.8,0.4; lägg talt -4.6,-1.4; lägg eld 0.4,0.3; lägg kruka 0.4,0.5; huka Jakob; kommer Esau; mot Jakob>Esau; mot Esau>Jakob"),(25,30,"tal ber 4 | Esau 16 | ber; huka Esau; rora Esau"),(25,31,"fri Jakob; peka Jakob"),(25,32,"rora Esau"),(25,33,"tal ber 3 | Jakob 9 | ber; ge Jakob; belyft Esau"),(25,34,"fri Esau; ge Jakob; ta Esau; sak bröd*2; paus 3; sittamark Esau; paus 4; fri Esau; bort Esau")]),
s(26,1, "äng", "dag", "", &[]),
// Isak välsignar Jakob (27:18–29) och Esau kommer för sent (27:30–38): Isak ser inte och ligger inte i vägen; Rebecka är inte med
s(27,18, "hus", "dag", "Isak, Jakob", &[(27,18,"tal ber 8 | Jakob 2 | ber 3 | Isak; ställ Isak -0.6,0.4; blind Isak; sittamark Isak; ställ Jakob 2,0.4; kommer Jakob; mot Isak>Jakob; mot Jakob>Isak"),(27,19,"lägg fat 0.6,0.7; ge Jakob"),(27,20,"fri Jakob"),(27,21,"fri Jakob"),(27,22,"ställ Jakob 0.7,0.4; vänta Jakob; knaboja Jakob"),(27,23,""),(27,24,""),(27,25,"tal ber 3 | Isak 22 | ber; ge Jakob; lägg bägare 0.2,0.7; sittamark Isak"),(27,26,""),(27,27,"tal ber 19 | Isak; sittamark Isak"),(27,28,""),(27,29,"")]),
s(27,30, "hus", "dag", "Isak, Esau", &[(27,30,"ställ Isak -0.6,0.4; blind Isak; sittamark Isak; ställ Esau 2,0.4; göms Esau; mot Isak>Esau; paus 2; syns Esau; kommer Esau; mot Esau>Isak"),(27,31,"lägg fat 0.7,0.7; ge Esau"),(27,32,"fri Esau"),(27,33,"rädd Isak; rora Isak"),(27,34,"rora Esau; rädd Esau"),(27,35,"lugn Isak"),(27,36,"tal ber 3 | Esau 28 | ber 3 | Esau; arg Esau; peka Esau"),(27,37,"ge Isak"),(27,38,"tal ber 5 | Esau 13 | ber; rädd Esau; knaboja Esau; rora Esau")]),
s(27,39, "hus", "dag", "", &[]),
// Betel (28:10–22): natten under stjärnorna, stenen under huvudet, änglarna i ljuset
s(28,10, "öken", "kväll", "Jakob", &[(28,10,"ställ Jakob 0,0.3; kommer Jakob"),(28,11,"tid natt; lägg sten -2.4,-0.8; ligga Jakob; sover Jakob")]),
s(28,12, "öken", "natt", "Jakob, Änglarna*4", &[(28,12,"ställ Jakob -2.6,-1.6; ligga Jakob; sover Jakob; lägg sten -5.2,-2.4; ställ Änglarna 2.6,-2.4; himmelsljus Jakob"),(28,13,"himmelsljus Jakob"),(28,14,""),(28,15,"")]),
s(28,16, "öken", "natt", "Jakob", &[(28,16,"ställ Jakob 0,0.4; lägg sten -2.4,-0.8; himmelsljus bort; vaken Jakob; sittamark Jakob"),(28,17,"rädd Jakob; knaboja Jakob"),(28,18,"tid morgon; lugn Jakob; fri Jakob; ta Jakob"),(28,19,"fri Jakob"),(28,20,"be Jakob"),(28,21,""),(28,22,"")]),
s(29,1, "öken", "dag", "", &[]),
// Israel välsignar Josefs söner (48:8–20): inne vid bädden, pojkarna mellan dem
s(48,8, "hus", "dag", "Jakob, Josef, Efraim, Manasse", &[(48,8,"ställ Jakob 0,0.2; sittamark Jakob; ställ Josef 4,0.1; ställ Efraim 2.4,0.4; ställ Manasse 3,-0.2; barn Efraim; barn Manasse; mot Jakob>Josef; mot Josef>Jakob; mot Efraim>Jakob; mot Manasse>Jakob"),(48,9,"rora Josef"),(48,10,"fri Josef; ställ Efraim 1,0.4; ställ Manasse 1.3,-0.2; ta Jakob"),(48,11,"rora Jakob"),(48,12,"ställ Efraim 2.2,0.4; ställ Manasse 2.6,-0.2; knaboja Josef"),(48,13,"fri Josef; ställ Efraim 1.1,0.4; ställ Manasse 1.5,-0.2"),(48,14,"ge Jakob; knaboja Efraim; knaboja Manasse"),(48,15,""),(48,16,""),(48,17,"arg Josef; ta Josef"),(48,18,"peka Josef"),(48,19,"fri Josef; rora Jakob"),(48,20,"ge Jakob; lugn Josef; tal ber 9 | Jakob 15 | ber")]),
s(48,21, "hus", "dag", "", &[]),
// Josef och bröderna (50:24–25): han är gammal; döden visas inte
s(50,24, "hus", "dag", "Josef, Josefs bröder*6", &[(50,24,"ställ Josef -0.6,0.4; sittamark Josef; ställ Josefs bröder 3.4,0; mot Josefs bröder>Josef; mot Josef>Josefs bröder; sak lampa*1"),(50,25,"peka Josef; paus 4; belyft Josefs bröder")]),
s(50,26, "hus", "kväll", "", &[]),
];
