//! Mätprovet (menyn: "Mätprov"): stressbanan byggs upp steg för steg och figuren styrs av provet självt, medan sidan
//! loggar varje bildruta. Samma steg körs en gång per ritväg (VAGAR), så att siffrorna går att jämföra rakt av.
//! Ett steg: namn, andel av husen och lådorna, regn, antal personer, styrning, sekunder (den första sekunden räknas
//! inte: där byggs banan om och bilden sätter sig).

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Styr { Still, Hoger, Vanster, FramOchTillbaka, Djup, Panorera }

pub struct Steg { pub namn: &'static str, pub hus: f32, pub regn: bool, pub folk: usize, pub styr: Styr, pub sek: f32 }

/// sekunder med en skylt innan provet börjar (stäng andra program, rör inte musen)
pub const FORE: f32 = 6.0;
/// den första tiden i varje steg räknas inte
pub const UPPVARM: f32 = 1.0;

pub const STEG: &[Steg] = &[
    Steg { namn: "tom mark", hus: 0.0, regn: false, folk: 0, styr: Styr::Still, sek: 4.0 },
    Steg { namn: "hus 10 %", hus: 0.1, regn: false, folk: 0, styr: Styr::Still, sek: 4.0 },
    Steg { namn: "hus 30 %", hus: 0.3, regn: false, folk: 0, styr: Styr::Still, sek: 4.0 },
    Steg { namn: "hus 100 %", hus: 1.0, regn: false, folk: 0, styr: Styr::Still, sek: 4.0 },
    Steg { namn: "+ regn", hus: 1.0, regn: true, folk: 0, styr: Styr::Still, sek: 4.0 },
    Steg { namn: "+ 10 personer", hus: 1.0, regn: true, folk: 10, styr: Styr::Still, sek: 4.0 },
    Steg { namn: "+ 50 personer", hus: 1.0, regn: true, folk: 50, styr: Styr::Still, sek: 4.0 },
    Steg { namn: "går höger (kameran följer)", hus: 1.0, regn: true, folk: 50, styr: Styr::Hoger, sek: 4.0 },
    Steg { namn: "går vänster", hus: 1.0, regn: true, folk: 50, styr: Styr::Vanster, sek: 4.0 },
    Steg { namn: "fram och tillbaka", hus: 1.0, regn: true, folk: 50, styr: Styr::FramOchTillbaka, sek: 4.0 },
    // (2026-12-09) W/S: kameran glider i djupled – det som provet missade (användaren såg hack på stora banan)
    Steg { namn: "in och ut i djupled (W/S)", hus: 1.0, regn: true, folk: 50, styr: Styr::Djup, sek: 4.0 },
    Steg { namn: "kameran dras (högerklick)", hus: 1.0, regn: true, folk: 50, styr: Styr::Panorera, sek: 4.0 },
];

/// ritvägarna som provas, i ordning. 2026-12-09: "WebGL (direkt)" (bufferSubData per del) gav 3–4 bilder/s på
/// användarens Mac (Intel Iris, Metal) mot 69–144 med kopian; den provas inte längre (namnet med "direkt" slår på den).
pub const VAGAR: &[&str] = &["WebGL", "SVG"];
