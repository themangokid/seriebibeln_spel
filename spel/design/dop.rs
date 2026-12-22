// SEED: varje dop som sker i texten, läst och bestämt för hand en gång (2026-12-22). Av 48 verser med "döpa" är resten tal om dop.
// (bok, kapitel, vers), vem som döper, vilka som döps, till vilken vers scenen är vid vattnet (0 = inget vattendrag nämns: på platsen),
// och om Anden kommer "såsom en duva" i versen.
pub struct Dop { pub bok: &'static str, pub kap: u32, pub vers: u32, pub dopare: &'static str, pub dops: &'static str, pub vid_vatten_till: u32, pub skal: &'static str }
const fn d(bok: &'static str, kap: u32, vers: u32, dopare: &'static str, dops: &'static str, vid_vatten_till: u32, skal: &'static str) -> Dop { Dop { bok, kap, vers, dopare, dops, vid_vatten_till, skal } }
pub const DOP: &[Dop] = &[
    d("MAT", 3, 6, "Johannes döparen", "Folket", 17, "i Jordan"),
    d("MAT", 3, 16, "Johannes döparen", "Jesus", 17, "steg upp ur vattnet"),
    d("MRK", 1, 5, "Johannes döparen", "Folket", 11, "i floden Jordan"),
    d("MRK", 1, 9, "Johannes döparen", "Jesus", 11, "av Johannes i Jordan"),
    d("LUK", 3, 21, "Johannes döparen", "Jesus", 22, "allt folket, också Jesus; Jordan (3:3)"),
    d("JHN", 3, 22, "Lärjungarna", "Folket", 22, "inte Jesus själv utan lärjungarna (4:2)"),
    d("JHN", 3, 23, "Johannes döparen", "Folket", 30, "i Ainon, där fanns mycket vatten"),
    d("ACT", 2, 41, "Petrus", "Folket", 0, "tre tusen den dagen"),
    d("ACT", 8, 12, "Filippus evangelisten", "Folket", 0, "både män och kvinnor"),
    d("ACT", 8, 13, "Filippus evangelisten", "Simon trollkarlen", 0, "när han var döpt"),
    d("ACT", 8, 38, "Filippus evangelisten", "Hovmannen", 39, "de steg båda ner i vattnet"),
    d("ACT", 9, 18, "Ananias i Damaskus", "Paulus", 0, "stod upp och lät döpa sig"),
    d("ACT", 16, 15, "Paulus", "Lydia", 15, "vid floden (16:13)"),
    d("ACT", 16, 33, "Paulus", "Fångvaktaren", 0, "med allt sitt folk"),
    d("ACT", 18, 8, "Paulus", "Folket", 0, "många korintier"),
    d("ACT", 19, 5, "Paulus", "Lärjungarna", 0, "omkring tolv män (19:7)"),
];
/// verser där Anden kommer ner såsom en duva, och över vem
pub const DUVA: &[(&str, u32, u32, &str)] = &[("MAT", 3, 16, "Jesus"), ("MRK", 1, 10, "Jesus"), ("LUK", 3, 22, "Jesus")];
