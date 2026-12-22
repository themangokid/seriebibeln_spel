//! Frö: hur många av varje sak en plats rimligen har, med källa eller "bedömning".
//! Tre sätt: täthet per hektar (låg, typ, hög), ett antal nära scenens mitt (texten avgör: tre kors, en eld),
//! eller en rad med jämnt avstånd (pelargångar). `typ` är det som ritas; låg–hög är det rimliga spannet.
//! `verk mangd` kontrollerar att det som placeras ligger i spannet och att en bild håller budgeten.
//! Källorna står i FORSKNING.md, avsnitt 15.

pub enum Hur { Tathet(f32, f32, f32), Antal(u32, u32, u32), Rad(f32), Fast(f32, f32) }
pub struct Mangd { pub plats: &'static str, pub sort: &'static str, pub hur: Hur, pub kalla: &'static str }
const fn m(plats: &'static str, sort: &'static str, hur: Hur, kalla: &'static str) -> Mangd { Mangd { plats, sort, hur, kalla } }
use Hur::*;

pub const MANGD: &[Mangd] = &[
    m("örtagård", "olivträd", Tathet(80.0, 100.0, 120.0), "traditionell olivlund: 80–120 träd/ha, glest planterade, utan bevattning (Olive Oil Times/IUCN)"),
    m("örtagård", "tuva", Tathet(80.0, 200.0, 600.0), "bedömning: grästuvor mellan träden"),
    m("örtagård", "sten", Tathet(10.0, 40.0, 120.0), "bedömning: stenar från terrassmurarna"),
    m("berg", "buske", Tathet(150.0, 300.0, 2500.0), "batha i Galiléen: buskar täcker 42–49 % (Henkin m.fl.); 1,5 m breda buskar vid 45 % ≈ 2500/ha. Typvärdet lägre: glesare blir läsbart"),
    m("berg", "sten", Tathet(80.0, 150.0, 800.0), "bedömning: steniga kalkstensbackar"),
    m("berg", "tuva", Tathet(100.0, 150.0, 800.0), "bedömning; typvärdet lågt för budgeten (markens egna drag ger också strån)"),
    m("öken", "sten", Tathet(50.0, 150.0, 500.0), "bedömning: grus- och stenslätt"),
    m("öken", "buske", Tathet(0.0, 8.0, 30.0), "Judeens öken: växtligheten samlas i wadierna (Danin m.fl.); sluttningarna nästan kala – bedömning"),
    // Nilen (2 Mos 2:1–10, arbetsbladet 2026-12-10): siffrorna ur scenbehovet (design/behov.rs), bedömning
    m("nilstrand", "papyrus", Tathet(300.0, 900.0, 2500.0), "bedömning: papyrus täckte Deltats stränder (2 Mos 2:3 \"i vassen\")"),
    m("nilstrand", "palm", Tathet(20.0, 60.0, 150.0), "bedömning: dadelpalmer längs Nilen"),
    m("nilstrand", "lotus", Tathet(40.0, 120.0, 400.0), "bedömning: lotus i vattenbrynet"),
    m("nilstrand", "häger", Antal(2, 4, 8), "bedömning: hägrar och ibisar i vassen"),
    m("nilstrand", "anka", Antal(3, 6, 12), "bedömning"),
    // ingen tempelport och inga obelisker vid floden: texten nämner inga byggnader där (bara Faraos dotter som kom ner för att bada,
    // 2:5); krukor bara där texten säger att man hämtar vatten (användaren 2026-12-10)
    m("nilstrand", "motstrand", Rad(30.0), "bedömning: Nilen är 0,5–1 km bred; andra stranden syns (användaren 2026-12-10: \"ser ut som ett hav\")"),
    m("nilstrand", "tuva", Tathet(100.0, 300.0, 800.0), "bedömning: grästuvor på stranden; papyrusen står i vattnet"),
    // nivåerna går från vänster till höger (användaren 2026-12-10): staden till vänster på sand, sedan ner till Nilen åt höger
    m("nilstrand", "pylon", Fast(-30.0, -12.5), "bedömning: Faraos stad till vänster; hon kommer därifrån ner till floden (2:5)"),
    m("nilstrand", "lerhus", Fast(-52.0, -10.0), "bedömning: hus i staden"),
    m("nilstrand", "lerhus", Fast(-12.0, -11.0), "bedömning: sista huset före stranden"),
    // Sodom och Soar (1 Mos 19): staden de flyr från och den lilla stad de räddas i, i samma bild
    m("slätten", "hus", Fast(-14.0, -52.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(-9.0, -46.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(-6.0, -60.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(-1.5, -50.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(2.0, -43.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(4.0, -64.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(8.0, -55.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(11.0, -46.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(13.0, -68.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(16.0, -52.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(20.0, -60.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(22.0, -45.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(26.0, -54.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(-18.0, -62.0), "bedömning: Sodom, 50 m bort"),
    m("slätten", "hus", Fast(47.5, -6.5), "bedömning: Soar, en liten stad (1 Mos 19:20)"),
    m("slätten", "hus", Fast(55.0, -9.0), "bedömning: Soar, en liten stad (1 Mos 19:20)"),
    m("slätten", "hus", Fast(63.0, -7.0), "bedömning: Soar, en liten stad (1 Mos 19:20)"),
    m("slätten", "hus", Fast(51.0, -17.0), "bedömning: Soar, en liten stad (1 Mos 19:20)"),
    m("slätten", "hus", Fast(60.0, -19.0), "bedömning: Soar, en liten stad (1 Mos 19:20)"),
    m("slätten", "mur", Fast(6.0, -40.0), "bedömning"),
    m("slätten", "träd", Tathet(1.0, 5.0, 40.0), "1 Mos 13:10: slätten var vattenrik"),
    m("slätten", "buske", Tathet(5.0, 14.0, 80.0), "bedömning"),
    // Egypten under plågorna (2 Mos 7–11): samma byggnader som Faraos stad vid Nilen
    m("egyptisk stad", "pylon", Fast(-3.0, -34.0), "bedömning: Faraos port i fonden"),
    m("egyptisk stad", "obelisk", Fast(-13.0, -27.0), "bedömning"),
    m("egyptisk stad", "obelisk", Fast(7.5, -27.0), "bedömning"),
    m("egyptisk stad", "lerhus", Fast(-24.0, -15.0), "bedömning: hus i staden"),
    m("egyptisk stad", "lerhus", Fast(-15.5, -19.0), "bedömning"),
    m("egyptisk stad", "lerhus", Fast(16.5, -17.0), "bedömning"),
    m("egyptisk stad", "lerhus", Fast(26.0, -14.0), "bedömning"),
    m("egyptisk stad", "palm", Tathet(5.0, 22.0, 60.0), "bedömning: dadelpalmer mellan husen"),
    m("flod", "vass", Tathet(200.0, 600.0, 2000.0), "bedömning: vasskanter längs Jordan"),
    m("flod", "träd", Tathet(10.0, 40.0, 120.0), "bedömning: tamarisk och poppel i strandsnåret"),
    m("flod", "tuva", Tathet(100.0, 250.0, 800.0), "bedömning"),
    m("väg", "sten", Tathet(30.0, 80.0, 250.0), "bedömning"),
    m("väg", "träd", Tathet(2.0, 10.0, 40.0), "bedömning: enstaka träd längs vägen"),
    m("väg", "palm", Tathet(0.0, 5.0, 30.0), "bedömning; i oaser (Jeriko) över 150 palmer/ha (Sustainability 2020; FAO)"),
    m("väg", "tuva", Tathet(80.0, 200.0, 600.0), "bedömning"),
    m("stad", "hus", Tathet(40.0, 70.0, 150.0), "bedömning: tätt byggda hus om 4–6 m, gränder emellan"),
    m("stad", "mur", Tathet(3.0, 8.0, 20.0), "bedömning: murstycken och gårdsmurar"),
    m("hus", "bord", Antal(1, 1, 2), "ett rum: ett bord"),
    m("hus", "lampa", Antal(1, 2, 4), "oljelampor: några per rum"),
    m("synagoga", "bänk", Rad(3.0), "bänkar längs väggarna"),
    m("synagoga", "skriftrulle", Antal(1, 1, 3), "Luk 4:17: rullen räcks fram – en"),
    m("templet", "pelare", Rad(5.0), "pelarhall: kolonner med jämnt avstånd"),
    m("templet", "trappa", Antal(1, 1, 2), "bedömning"),
    m("palats", "pelare", Rad(6.0), "pelargång kring gården"),
    m("palats", "eld", Antal(1, 1, 1), "Mark 14:54: Petrus värmer sig vid elden – en eld"),
    m("golgata", "kors", Antal(3, 3, 3), "Mark 15:27: två rövare korsfästs med honom – tre kors"),
    m("grav", "grav", Antal(1, 1, 3), "bedömning: graven och några till i klippan"),
    m("grav", "sten", Tathet(20.0, 60.0, 150.0), "bedömning"),
    m("fängelse", "kedja", Antal(1, 2, 4), "Apg 12:6: bunden med två kedjor"),
    m("fängelse", "fonster", Rad(9.0), "bedömning: en hög glugg med galler, det enda ljuset"),
    m("fängelse", "fackla", Rad(13.0), "bedömning: facklor på väggen"),
    m("fängelse", "bojor", Antal(1, 1, 2), "Apg 16:24: fötterna i stocken"),
    m("fängelse", "dorr", Rad(24.0), "Apg 12:6, 16:27: dörren och vakterna utanför"),
    m("hus", "fonster", Rad(8.0), "bedömning: små fönster med träluckor"),
    m("hus", "dorr", Rad(22.0), "bedömning"),
    m("hus", "kruka", Antal(1, 2, 4), "bedömning: förrådskrukor"),
    m("synagoga", "lampa", Antal(1, 2, 4), "bedömning"),
    m("synagoga", "fonster", Rad(7.0), "bedömning"),
    m("havet", "skepp", Antal(1, 1, 1), "Apg 27: ett skepp"),
    m("syn i himlen", "tron", Antal(1, 1, 1), "Upp 4:2: en tron"),
    // landskapen (2026-12-15): öppet land med gräs, åker, dal, bergsbygd, offerhöjd – bedömningar i samma storlek som berg
    // och örtagård, så att bilden håller triangelbudgeten
    m("äng", "tuva", Tathet(150.0, 400.0, 1200.0), "bedömning: betesmark i kuperat land – gräs mellan stenar och buskar (1 Mos 29:2, Mark 6:39 \"det gröna gräset\")"),
    m("äng", "buske", Tathet(10.0, 40.0, 200.0), "bedömning: enstaka buskar (batha-vegetation glesare än på berget)"),
    m("äng", "sten", Tathet(20.0, 60.0, 200.0), "bedömning"),
    m("äng", "träd", Tathet(1.0, 6.0, 30.0), "bedömning: ensamma träd (ek, terebint) i betesland"),
    m("åker", "tuva", Tathet(300.0, 700.0, 1500.0), "bedömning: säd eller stubb tätt över hela åkern"),
    m("åker", "sten", Tathet(10.0, 30.0, 100.0), "bedömning: stenar plockade ur åkern, i högar och rösen"),
    m("åker", "träd", Tathet(0.0, 3.0, 15.0), "bedömning: enstaka träd i åkerkanten"),
    m("dal", "tuva", Tathet(100.0, 300.0, 800.0), "bedömning: grönare i dalbottnen"),
    m("dal", "buske", Tathet(30.0, 100.0, 600.0), "bedömning"),
    m("dal", "sten", Tathet(40.0, 100.0, 400.0), "bedömning: sten nedrasad från sluttningarna"),
    m("dal", "träd", Tathet(3.0, 12.0, 60.0), "bedömning: träd där vattnet går"),
    m("bergsbygd", "olivträd", Tathet(10.0, 30.0, 100.0), "bedömning: olivodlingar på terrasser i Juda och Efraims bergsbygd"),
    m("bergsbygd", "sten", Tathet(80.0, 150.0, 600.0), "bedömning: steniga kalkstensbackar som på berget"),
    m("bergsbygd", "buske", Tathet(40.0, 120.0, 800.0), "bedömning"),
    m("bergsbygd", "tuva", Tathet(80.0, 150.0, 600.0), "bedömning"),
    m("offerhöjd", "altare", Antal(1, 1, 2), "offerhöjden har ett altare (1 Kung 3:4, 2 Kung 23:15)"),
    m("offerhöjd", "sten", Tathet(60.0, 120.0, 400.0), "bedömning: kal kulle"),
    m("offerhöjd", "träd", Tathet(2.0, 8.0, 30.0), "\"under varje grönskande träd\" (1 Kung 14:23) – bedömning av tätheten"),
];

/// budget för en bild (en kamera i normalläge): saker och ungefärliga SVG-element
pub const MAX_SAKER_I_BILD: usize = 220;
pub const MAX_ELEMENT_I_BILD: usize = 1400;
/// ungefärliga element per sak (gen/mala.rs mäter penselns motiv; övriga ritas med ett fåtal)
pub fn element(sort: &str) -> usize { match sort { "buske" => 17, "träd" => 24, "olivträd" => 27, "palm" => 17, "vass" => 12, "sten" | "klippa" => 9, "hus" => 26, "tuva" => 5, _ => 3 } }
