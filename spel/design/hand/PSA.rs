// SEED: Psaltaren, bara de verser som breven hämtar i skriftrullen (2026-12-23). Formatet: src/hand.rs. En scen utan personer = härifrån är den inte läst.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// 32:1–5: David ensam, förlåten
s(32,1, "bergsbygd", "dag", "David", &[(32,1,"ställ David 0,0.3; himmelsljus David; belyft David; glad David"),(32,2,"be David"),(32,3,"himmelsljus bort; knaboja David; rädd David"),(32,4,""),(32,5,"be David")]),
s(32,6, "bergsbygd", "dag", "", &[]),
// 69:21–25: David till vänster, fienderna vid sitt bord till höger; ögonen förmörkas
s(69,21, "öken", "dag", "David, Davids fiender*4", &[(69,21,"ställ David -2.6,0.4; ställ Davids fiender 2.4,-0.1; rädd David; mot Davids fiender>David; peka Davids fiender"),(69,22,"fri Davids fiender; ge Davids fiender"),(69,23,"be David; mot David>Davids fiender; sittamark Davids fiender; ata Davids fiender; lägg bröd 2.4,0.8"),(69,24,"fri Davids fiender; blind Davids fiender; vacka Davids fiender"),(69,25,"fri David")]),
s(69,26, "öken", "dag", "", &[]),
// 112:5–9: den rättfärdige delar ut åt de fattiga
s(112,5, "stad", "dag", "Den rättfärdige, De fattiga*4", &[(112,5,"ställ Den rättfärdige -1,0.4; ställ De fattiga 1.6,0; mot Den rättfärdige>De fattiga; mot De fattiga>Den rättfärdige; ge Den rättfärdige"),(112,6,"fri Den rättfärdige"),(112,7,""),(112,8,""),(112,9,"ge Den rättfärdige; ta De fattiga; sak korg,bröd*3; glad De fattiga")]),
s(112,10, "stad", "dag", "", &[]),
// 116: psalmisten ensam inför Herren
s(116,8, "bergsbygd", "dag", "Psalmisten", &[(116,8,"ställ Psalmisten 0,0.3; belyft Psalmisten"),(116,9,"fri Psalmisten"),(116,10,"himmelsljus Psalmisten; rora Psalmisten"),(116,11,"rädd Psalmisten"),(116,12,"be Psalmisten"),(116,13,"belyft Psalmisten; lugn Psalmisten")]),
s(116,14, "bergsbygd", "dag", "", &[]),
];
