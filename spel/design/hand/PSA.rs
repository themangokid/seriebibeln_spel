// SEED: Psaltaren, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// David sjunger om Sonen (2:7–9)
s(2,7, "berg", "dag", "David", &[(2,7,"tal David 11 | Gud; ställ David 0,0.3; himmelsljus David; knaboja David"),(2,8,"belyft David"),(2,9,"")]),
s(2,10, "berg", "dag", "", &[]),
// 4:2–8: David på sin bädd om kvällen
s(4,2, "hus", "kväll", "David", &[(4,2,"ställ David 0,0.3; himmelsljus David; be David; lägg säng 2.8,-0.4"),(4,3,"himmelsljus bort; rora David"),(4,4,"belyft David"),(4,5,"sittamark David"),(4,6,"fri David; ge David"),(4,7,"himmelsljus David; belyft David; tal ber"),(4,8,"rora David; glad David")]),
s(5,1, "hus", "dag", "", &[]),
// 8:2–10: David under stjärnorna, djuren omkring honom
s(8,2, "bergsbygd", "natt", "David", &[(8,2,"ställ David 0,0.3; belyft David"),(8,3,"rora David"),(8,4,"belyft David"),(8,5,"rora David"),(8,6,"knaboja David"),(8,7,"fri David; ge David; lägg tacka 2.4,0.3; lägg oxe 4.4,-0.3; lägg tacka -2.2,0.1"),(8,8,"peka David"),(8,9,"belyft David"),(8,10,"belyft David")]),
s(9,1, "bergsbygd", "dag", "", &[]),
// mitt i församlingen (22:23–24)
s(22,23, "stad", "dag", "David, Bröderna*5", &[(22,23,"tal David; ställ David -1.2,0.4; ställ Bröderna 2.6,0; mot Bröderna>David; mot David>Bröderna; belyft David"),(22,24,"tal David; belyft Bröderna; ge David")]),
s(22,25, "stad", "dag", "", &[]),
// 32:1–5: David ensam, förlåten
s(32,1, "bergsbygd", "dag", "David", &[(32,1,"ställ David 0,0.3; himmelsljus David; belyft David; glad David"),(32,2,"be David"),(32,3,"himmelsljus bort; knaboja David; rädd David"),(32,4,""),(32,5,"be David")]),
s(32,6, "bergsbygd", "dag", "", &[]),
// smaka och se (34:9–17): David lär barnen
s(34,9, "äng", "dag", "David, Barnen*4", &[(34,9,"tal David; ställ David -0.8,0.3; ställ Barnen 1.6,0.3; barn Barnen; sittamark Barnen; mot David>Barnen; mot Barnen>David; belyft David"),(34,10,"tal David; ge David"),(34,11,"tal David; tala David"),(34,12,"tal David; vinka David"),(34,13,"tal David; ge David"),(34,14,"tal David; rora David"),(34,15,"tal David; peka David"),(34,16,"tal David; belyft David"),(34,17,"tal David; rora David")]),
s(34,18, "äng", "dag", "", &[]),
// bokrullen (40:7–11)
s(40,7, "hus", "dag", "David, Bröderna*4", &[(40,7,"tal David; ställ David -0.6,0.4; ställ Bröderna 3,0; mot Bröderna>David; mot David>Bröderna; rora David"),(40,8,"tal David; läser David; himmelsljus David"),(40,9,"tal David; glad David"),(40,10,"tal David; himmelsljus bort; läser_inte David; ge David"),(40,11,"tal David; glad Bröderna; belyft David")]),
s(40,12, "hus", "dag", "", &[]),
// kasta din börda på HERREN (55:23)
s(55,23, "öken", "kväll", "David", &[(55,23,"tal David; ställ David 0,0.3; knaboja David; himmelsljus David; paus 3; fri David; belyft David")]),
s(56,1, "öken", "dag", "", &[]),
// 68:17–20: David lovar Herren som for upp
s(68,17, "berg", "dag", "David, Folket*5", &[(68,17,"ställ David -1.8,0.4; ställ Folket 4.4,0; mot Folket>David; mot David>Folket; peka David"),(68,18,"belyft David"),(68,19,"himmelsljus David; belyft David; belyft Folket"),(68,20,"glad Folket; ge David")]),
s(68,21, "berg", "dag", "", &[]),
// 69:21–25: David till vänster, fienderna vid sitt bord till höger; ögonen förmörkas
s(69,21, "öken", "dag", "David, Davids fiender*4", &[(69,21,"ställ David -2.6,0.4; ställ Davids fiender 2.4,-0.1; rädd David; mot Davids fiender>David; peka Davids fiender"),(69,22,"fri Davids fiender; ge Davids fiender"),(69,23,"be David; mot David>Davids fiender; sittamark Davids fiender; ata Davids fiender; lägg bröd 2.4,0.8"),(69,24,"fri Davids fiender; blind Davids fiender; vacka Davids fiender"),(69,25,"fri David")]),
s(69,26, "öken", "dag", "", &[]),
// Moses bön (90:1–6)
s(90,1, "öken", "kväll", "Mose", &[(90,1,"ställ Mose 0,0.3; himmelsljus Mose; knaboja Mose; be Mose"),(90,2,"fri Mose; belyft Mose"),(90,3,"rora Mose"),(90,4,"belyft Mose"),(90,5,"ge Mose"),(90,6,"rora Mose")]),
s(90,7, "öken", "dag", "", &[]),
// i dag, om ni hör hans röst (95:6–11): David inför folket
s(95,6, "äng", "dag", "David, Israels barn*8", &[(95,6,"tal David; ställ David -1.4,0.4; ställ Israels barn 3.6,-0.1; mot Israels barn>David; mot David>Israels barn; knaboja Israels barn; belyft David"),(95,7,"tal David; fri David; fri Israels barn; peka David"),(95,8,"tal Gud; ge David"),(95,9,"tal Gud; rora David"),(95,10,"tal Gud"),(95,11,"tal Gud")]),
s(96,1, "äng", "dag", "", &[]),
// 110:1–4: David sjunger om sin Herre; det sägs, det visas inte
s(110,1, "hus", "kväll", "David", &[(110,1,"ställ David 0,0.3; himmelsljus David; knaboja David"),(110,2,"fri David; belyft David"),(110,3,"ge David"),(110,4,"belyft David")]),
s(110,5, "hus", "kväll", "", &[]),
// 112:5–9: den rättfärdige delar ut åt de fattiga
s(112,5, "stad", "dag", "Den rättfärdige, De fattiga*4", &[(112,5,"ställ Den rättfärdige -1,0.4; ställ De fattiga 1.6,0; mot Den rättfärdige>De fattiga; mot De fattiga>Den rättfärdige; ge Den rättfärdige"),(112,6,"fri Den rättfärdige"),(112,7,""),(112,8,""),(112,9,"ge Den rättfärdige; ta De fattiga; sak korg,bröd*3; glad De fattiga")]),
s(112,10, "stad", "dag", "", &[]),
// 116: psalmisten ensam inför Herren
s(116,8, "bergsbygd", "dag", "Psalmisten", &[(116,8,"ställ Psalmisten 0,0.3; belyft Psalmisten"),(116,9,"fri Psalmisten"),(116,10,"himmelsljus Psalmisten; rora Psalmisten"),(116,11,"rädd Psalmisten"),(116,12,"be Psalmisten"),(116,13,"belyft Psalmisten; lugn Psalmisten")]),
s(116,14, "bergsbygd", "dag", "", &[]),
// hörnstenen (118:21–24)
s(118,21, "templet", "dag", "Byggnadsarbetarna*2, Israels barn*5", &[(118,21,"ställ Byggnadsarbetarna -1,0.4; lägg sten 0.4,0.4; ställ Israels barn 3,0; mot Israels barn>Byggnadsarbetarna; mot Byggnadsarbetarna>Israels barn; belyft Israels barn"),(118,22,"fri Israels barn; huka Byggnadsarbetarna"),(118,23,"fri Byggnadsarbetarna; belyft Byggnadsarbetarna"),(118,24,"belyft Israels barn; glad Israels barn")]),
s(118,25, "templet", "dag", "", &[]),
];
