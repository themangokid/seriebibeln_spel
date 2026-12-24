// SEED: Tredje Moseboken, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// matoffret äts av Aron och hans söner i förgården
s(6,14, "templet", "dag", "Aron, Arons söner*4", &[(6,14,"ställ Aron 0,0.4; ställ Arons söner 2.6,-0.2; lägg altare -2.6,0; mot Aron>Arons söner; ge Aron; tal Gud"),(6,15,"fri Aron; befalla Aron"),(6,16,"fri Aron; sittamark Aron; sittamark Arons söner; ata Aron; ata Arons söner; lägg bröd 0.8,0.8"),(6,17,""),(6,18,"")]),
s(6,19, "templet", "dag", "", &[]),
// tackoffret: den som offrar äter samma dag
s(7,11, "templet", "dag", "Prästen, Israels barn*6", &[(7,11,"ställ Prästen -1.6,0.3; ställ Israels barn 2.2,-0.1; lägg altare -4,-0.2; mot Prästen>Israels barn; mot Israels barn>Prästen; tal Gud"),(7,12,"ge Israels barn; sak bröd*3"),(7,13,""),(7,14,"fri Israels barn; ta Prästen"),(7,15,"fri Prästen; sittamark Israels barn; ata Israels barn; lägg bröd 0.4,0.8")]),
s(7,16, "templet", "dag", "", &[]),
// Aron smörjs (8:10–13)
s(8,10, "öken", "dag", "Mose, Aron, Prästerna*3", &[(8,10,"ställ Mose -0.4,0.4; ställ Aron 1.6,0.4; ställ Prästerna 4.4,0.1; lägg talt -4,-1.8; lägg altare -2.2,0; mot Aron>Mose; mot Prästerna>Mose; mot Mose>Aron; lägg oljehorn 0.4,0.9"),(8,11,"mot Mose>Prästerna; rora Mose"),(8,12,"mot Mose>Aron; knaboja Aron; paus 1; ställ Mose 0.7,0.4; vänta Mose; rora Mose; himmelsljus Aron"),(8,13,"himmelsljus bort; fri Aron; fri Mose; ge Mose; glad Prästerna")]),
s(8,14, "öken", "dag", "", &[]),
// försoningsdagen (16:15–17): Aron går in ensam, folket väntar utanför; slakten visas inte
s(16,15, "öken", "dag", "Aron, Israels barn*8", &[(16,15,"ställ Aron -0.6,0.4; lägg talt -4,-0.8; lägg altare 1.2,0; lägg get 2,0.9; ställ Israels barn 5.4,0; mot Israels barn>Aron; paus 4; ställ Aron -4,-0.1; vänta Aron; göms Aron"),(16,16,"huka Israels barn"),(16,17,"knaboja Israels barn; paus 5; syns Aron; ställ Aron -1,0.4; belyft Aron")]),
s(16,18, "öken", "dag", "", &[]),
s(18,1, "berg", "dag", "Mose", &[(18,1,"ställ Mose 0,0.3; himmelsljus Mose")]),
s(18,2, "berg", "dag", "Mose, Israels barn*8", &[(18,2,"ställ Mose -1.8,0.4; ställ Israels barn 4.8,-0.2; mot Mose>Israels barn; mot Israels barn>Mose; rora Mose; tal Gud"),(18,3,""),(18,4,""),(18,5,"befalla Mose")]),
s(18,6, "berg", "dag", "", &[]),
// var heliga (19:1–4): HERREN talar till Mose inför folket
s(19,1, "berg", "dag", "Mose, Israels barn*8", &[(19,1,"ställ Mose -2,0.3; ställ Israels barn 3.4,0; mot Israels barn>Mose; mot Mose>Israels barn; himmelsljus Mose; belyft Mose"),(19,2,"fri Mose"),(19,3,"ge Mose"),(19,4,"tala Mose")]),
s(19,5, "berg", "dag", "", &[]),
// 19:15–18: kärleken till nästan
s(19,15, "berg", "dag", "Mose, Israels barn*8", &[(19,15,"ställ Mose -1.8,0.4; ställ Israels barn 4.8,-0.2; mot Mose>Israels barn; mot Israels barn>Mose; befalla Mose"),(19,16,"fri Mose"),(19,17,"rora Mose"),(19,18,"ge Mose; mot Israels barn>Israels barn; glad Israels barn")]),
s(19,19, "berg", "dag", "", &[]),
// löftet i 26:9–13: lägret i öknen, inte ett fängelse
s(26,9, "öken", "dag", "Mose, Israels barn*8", &[(26,9,"ställ Mose -1.8,0.4; ställ Israels barn 4.8,-0.2; mot Mose>Israels barn; mot Israels barn>Mose; lägg talt 6.4,-2; rora Mose"),(26,10,""),(26,11,""),(26,12,"glad Israels barn; fri Mose"),(26,13,"")]),
s(26,14, "öken", "dag", "", &[]),
];
