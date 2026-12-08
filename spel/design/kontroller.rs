//! Spelets handlingar: en bit per handling och tangenterna som ger den. Laddaren (gen/spelare.rs) gör tangentkartan och
//! hjälptexten ur tabellen, spelet (src/lib.rs) läser bitarna – en mobil version mappar sina knappar till samma bitar.

pub struct Handling {
    pub namn: &'static str,
    pub bit: u32,
    /// tangenter (KeyboardEvent.code) som alltid ger handlingen
    pub tangenter: &'static [&'static str],
    /// tangenter som bara ger handlingen på en bana (annars betyder de något annat: mellanslag = nästa takt)
    pub bara_bana: &'static [&'static str],
    /// i hjälptexten
    pub text: &'static str,
}

pub const FRAM: u32 = 1;
pub const VANSTER: u32 = 2;
pub const BAK: u32 = 4;
pub const HOGER: u32 = 8;
pub const HOPPA: u32 = 16;
pub const SPRINGA: u32 = 32;
pub const ANVAND: u32 = 64;
/// sätts av laddaren när en tangent släpps (ingen handling)
pub const SLAPP: u32 = 128;
pub const HUKA: u32 = 256;
pub const LIGGA: u32 = 512;
pub const RIKTNING: u32 = FRAM | VANSTER | BAK | HOGER;

pub const HANDLINGAR: &[Handling] = &[
    Handling { namn: "fram", bit: FRAM, tangenter: &["KeyW"], bara_bana: &["ArrowUp"], text: "W" },
    Handling { namn: "vänster", bit: VANSTER, tangenter: &["KeyA"], bara_bana: &["ArrowLeft"], text: "A" },
    Handling { namn: "bak", bit: BAK, tangenter: &["KeyS"], bara_bana: &["ArrowDown"], text: "S" },
    Handling { namn: "höger", bit: HOGER, tangenter: &["KeyD"], bara_bana: &["ArrowRight"], text: "D" },
    Handling { namn: "hoppa", bit: HOPPA, tangenter: &["KeyJ"], bara_bana: &["Space"], text: "J (mellanslag på en bana)" },
    Handling { namn: "spring", bit: SPRINGA, tangenter: &["ShiftLeft", "ShiftRight"], bara_bana: &[], text: "skift" },
    Handling { namn: "använd / ta upp / släpp", bit: ANVAND, tangenter: &["KeyE"], bara_bana: &[], text: "E eller klick" },
    Handling { namn: "huka", bit: HUKA, tangenter: &["KeyC", "ControlLeft"], bara_bana: &[], text: "C (håll)" },
    Handling { namn: "ligga ner / resa sig", bit: LIGGA, tangenter: &["KeyZ"], bara_bana: &[], text: "Z" },
];

/// hjälptexten: "W A S D: gå · skift: spring · …"
pub fn hjalp() -> String {
    let mut ut = vec!["WASD: gå".to_string()];
    for h in HANDLINGAR.iter().filter(|h| h.bit & RIKTNING == 0) { ut.push(format!("{}: {}", h.text, h.namn)); }
    ut.push("musen: sikta".into());
    ut.join(" · ")
}
