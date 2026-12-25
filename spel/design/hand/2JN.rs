// SEED: Andra Johannesbrevet, läst för hand 2026-12-25. Formatet: src/hand.rs. Ingen verstext. Ändra en rad: rx dev/andra.rs 2JN K:V "…".
// Brevet säger bara "den äldste": det är Johannes figur, som i Första Johannesbrevet, och skylten säger Den äldste.
// Frun och hennes barn har inga namn. 1:13: systerns barn är hos honom.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// --- den utvalda frun och hennes barn ---
s(1,1, "hus", "morgon", "Johannes, De troende*2", &[(1,1,"ställ Johannes 0,0.3; ställ De troende 2.6,0.3; sittamark De troende; mot De troende>Johannes; mot Johannes>De troende; ge Johannes"),(1,2,"rora Johannes"),(1,3,"belyft Johannes")]),
s(1,4, "väg", "dag", "Johannes, Den utvalda frun, Barnen*3", &[(1,4,"ställ Johannes -2,0.5; ställ Den utvalda frun 3.4,0.2; ställ Barnen 0.6,0.5; barn Barnen; mot Den utvalda frun>Barnen; mot Barnen>Den utvalda frun; mot Johannes>Barnen; glad Johannes; glad Barnen; glad Den utvalda frun; belyft Barnen; ge Johannes")]),
s(1,5, "hus", "dag", "Johannes, De troende*2", &[(1,5,"ställ Johannes 0,0.3; ställ De troende 2.6,0.3; sittamark De troende; mot De troende>Johannes; mot Johannes>De troende; ge Johannes; referens JHN 13:34"),(1,6,"tala Johannes"),(1,7,"befalla Johannes; referens LUK 2:7"),(1,8,"rora Johannes"),(1,9,"belyft Johannes")]),
s(1,10, "hus", "kväll", "Johannes, Den utvalda frun, Barnen*2, En annan man", &[(1,10,"tal Johannes; ställ Johannes -2.6,0.5; ställ Den utvalda frun 1.4,0.3; ställ Barnen 0,0.5; barn Barnen; ställ En annan man 4.2,0.3; mot Den utvalda frun>En annan man; mot Barnen>En annan man; mot En annan man>Den utvalda frun; mot Johannes>Den utvalda frun; sak lampa*1; vinka En annan man; befalla Den utvalda frun; befalla Johannes"),(1,11,"tal Johannes; fri Den utvalda frun; bort En annan man; rora Johannes")]),
s(1,12, "hus", "kväll", "Johannes, De troende*2", &[(1,12,"ställ Johannes 0,0.3; ställ De troende 2.6,0.3; sittamark De troende; mot De troende>Johannes; mot Johannes>De troende; glad Johannes; ge Johannes; sak lampa*1,brev*1")]),
s(1,13, "hus", "dag", "Johannes, Barnen*4", &[(1,13,"ställ Johannes -1.2,0.5; ställ Barnen 1.6,0.4; barn Barnen; mot Barnen>Johannes; mot Johannes>Barnen; vinka Barnen; glad Barnen; belyft Johannes")]),
];
