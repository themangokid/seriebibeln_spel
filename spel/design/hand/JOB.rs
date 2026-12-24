// JOB: läst för hand till en del 2026-12-24, scenerna som Jakobs brevs rullar visar. Formatet: src/hand.rs.
use crate::hand::{s, Scen};
pub const SCENER: &[Scen] = &[
// Job ber för sina vänner och får allt tillbaka (42:10–12)
s(42,10, "hus", "dag", "Job, Elifas, Bildad, Sofar, Jobs bröder*3, Jobs systrar*2", &[(42,10,"ställ Job 0,0.3; ställ Elifas 1.8,0.3; ställ Bildad 2.9,0.1; ställ Sofar 4,0.3; ställ Jobs bröder -3.6,-0.2; ställ Jobs systrar -5.6,0.2; göms Jobs bröder; göms Jobs systrar; mot Job>Elifas; mot Elifas>Job; mot Bildad>Job; mot Sofar>Job; knaboja Elifas; knaboja Bildad; knaboja Sofar; himmelsljus Job; be Job; paus 5; belyft Job"),(42,11,"himmelsljus bort; fri Job; syns Jobs bröder; kommer Jobs bröder; syns Jobs systrar; kommer Jobs systrar; vänta Jobs bröder; mot Jobs bröder>Job; mot Jobs systrar>Job; mot Job>Jobs bröder; ge Jobs bröder; glad Job; sak bröd*4,silvermynt*2"),(42,12,"belyft Job")]),
s(42,13, "hus", "dag", "", &[]),
];
