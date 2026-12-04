// SEED: hur saker normalt gick till på Bibelns tid – så att bilden inte gissar efter vår egen vardag.
// Varje rad: handling, när den gäller (ord i takten; "inne" = platsen är inomhus; tom lista = annars), kroppsställning
// och källan. Första raden som passar gäller. Regissören (src/regi.rs::sed) läser tabellen; inget är hårdkodat där.
//
// Källor (hämtade 2026-12-04):
//  [LIGGA]  Watchtower Online Library, "Prominent Places at Evening Meals": man låg till bords med vänster armbåge
//           på en kudde och åt med höger hand. biblicaltraining.org "Triclinium": att ligga till bords var det normala
//           vid måltider i Judeen och Galileen på 100-talet. Grekiskan säger ofta "lägga sig" där översättningar säger "sitta".
//  [PASKA]  2 Mos 12:11 (KJV): påskalammet äts "with your loins girded, your shoes on your feet, and your staff in your
//           hand; and ye shall eat it in haste" – stående, redo att gå.
//  [AX]     Mark 2:23: lärjungarna plockade ax medan de gick – man äter också gående.
//  [GRAS]   Mark 6:39–40: folket lägger sig i grupper i det gröna gräset för att äta.
//  [BE]     Mark 11:25 "när ni står och ber"; 1 Sam 1:26; 1 Kung 8:22 – att stå var det vanligaste.
//           1 Tim 2:8 "lyfta heliga händer"; Joh 17:1 Jesus lyfte blicken mot himlen.
//  [KNA]    Luk 22:41 knäföll och bad; Apg 20:36; Ef 3:14.
//  [ANSIKTE] Matt 26:39 föll ner på sitt ansikte och bad; 4 Mos 20:6.
//  [BARA]   1 Mos 24:15 Rebecka med vattenkrukan på axeln; kvinnor bar krukor och korgar på huvudet (biblehub,
//           "In Bible times, women often carried burdens … on their heads"); åsnor bar tyngre bördor.
pub struct Sed { pub handling: &'static str, pub nar: &'static [&'static str], pub pose: &'static str, pub kalla: &'static str }
macro_rules! s { ($h:expr, [$($n:expr),*], $p:expr, $k:expr) => { Sed { handling: $h, nar: &[$($n),*], pose: $p, kalla: $k } } }

pub const SEDER: &[Sed] = &[
    // äta och dricka
    s!("äta", ["låg till bords", "ligger till bords", "lade sig till bords", "till bords"], "LiggaTillBords", "LIGGA"),
    s!("äta", ["gräset", "i grupper", "lägga sig ner", "satte sig ner på marken", "slå sig ner"], "SittaAta", "GRAS"),
    s!("äta", ["i hast", "plockade", "gick", "på vägen", "stavar i händerna"], "AtaSta", "PASKA, AX"),
    s!("äta", ["inne"], "LiggaTillBords", "LIGGA"),
    s!("äta", [], "AtaSta", "PASKA"),
    // be till Gud
    s!("be", ["föll ner på sitt ansikte", "föll på sitt ansikte", "föll ner på jorden", "föll på jorden", "föll ner på marken", "föll på marken"], "Prostrera", "ANSIKTE"),
    s!("be", ["föll på knä", "knäföll", "böjde knä", "på sina knän"], "Knaboja", "KNA"),
    s!("be", [], "BeLyft", "BE"),
    // be någon om något (vädja) – inte bön till Gud
    s!("vädja", ["föll ner", "föll på knä", "föll för hans fötter"], "Knaboja", "KNA"),
    s!("vädja", [], "Be", "BE"),
    // bära
    s!("bära", ["kruka", "krukan", "vattenkruka", "korg", "korgen", "korgar"], "BaraHuvud", "BARA"),
    s!("bära", ["korset", "kors", "bädd", "bädden", "båren", "säcken", "oket"], "BaraAxel", "BARA"),
    s!("bära", [], "Bara", "BARA"),
];
