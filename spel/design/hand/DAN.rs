// DAN: läst för hand till en del 2026-12-24, scenerna som Hebreerbrevets rullar visar. Formatet: src/hand.rs.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// den brinnande ugnen (3:24–27): tre män i elden; den fjärde visas bara som ljus, för Guds Son är inte i bild i Gamla testamentet
s(3,24, "palats", "dag", "Nebukadnessar, Rådsherrarna*3, Sadrak, Mesak, Abed-Nego", &[(3,24,"tal ber 16 | Nebukadnessar 9 | ber 5 | Rådsherrarna; ställ Nebukadnessar -2,0.3; ställ Rådsherrarna -4.4,0; ställ Sadrak 2.6,-0.3; ställ Mesak 3.9,-0.2; ställ Abed-Nego 5.2,-0.3; lägg eld 2,0.2; lägg eld 3.2,0.3; lägg eld 4.5,0.2; lägg eld 5.8,0.2; mot Nebukadnessar>Rådsherrarna; mot Rådsherrarna>Nebukadnessar; rädd Nebukadnessar"),(3,25,"mot Nebukadnessar>Mesak; mot Rådsherrarna>Mesak; peka Nebukadnessar; himmelsljus Mesak; belyft Sadrak; belyft Mesak; belyft Abed-Nego"),(3,26,"vinka Nebukadnessar; paus 6; fri Sadrak; fri Mesak; fri Abed-Nego; himmelsljus bort; ställ Sadrak -0.4,0.6; ställ Mesak 0.9,0.7; ställ Abed-Nego 2.2,0.6"),(3,27,"glad Sadrak; glad Mesak; mot Rådsherrarna>Sadrak; ge Rådsherrarna")]),
s(3,28, "palats", "dag", "", &[]),
// lejongropen (6:19–23): Daniel bland lejonen, sedan uppe hos kungen; 6:24 visas inte här
s(6,19, "fängelse", "morgon", "Daniel, Kungen", &[(6,19,"ställ Kungen -2.6,0.4; kommer Kungen; ställ Daniel 1.4,0.3; lägg lejon 3,0.2; lägg lejon 4.6,0.5; mot Daniel>Kungen"),(6,20,"tal ber 20 | Kungen; rora Kungen; rädd Kungen"),(6,21,"belyft Daniel"),(6,22,"himmelsljus Daniel; lugn Kungen"),(6,23,"himmelsljus bort; glad Kungen; belyft Kungen; fri Daniel; paus 3; ställ Daniel -1,0.4")]),
s(6,24, "palats", "dag", "", &[]),
];
