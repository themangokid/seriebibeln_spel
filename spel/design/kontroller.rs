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
    /// pekskärmens knapp (ikon; tom = joysticken ger handlingen)
    pub pek: &'static str,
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
    Handling { namn: "fram", bit: FRAM, tangenter: &["KeyW"], bara_bana: &["ArrowUp"], text: "W", pek: "" },
    Handling { namn: "vänster", bit: VANSTER, tangenter: &["KeyA"], bara_bana: &["ArrowLeft"], text: "A", pek: "" },
    Handling { namn: "bak", bit: BAK, tangenter: &["KeyS"], bara_bana: &["ArrowDown"], text: "S", pek: "" },
    Handling { namn: "höger", bit: HOGER, tangenter: &["KeyD"], bara_bana: &["ArrowRight"], text: "D", pek: "" },
    // 2026-12-15: "hoppa på mellanslag istället för J"; nästa vers är Enter
    Handling { namn: "hoppa", bit: HOPPA, tangenter: &["Space"], bara_bana: &[], text: "mellanslag", pek: "⤒" },
    Handling { namn: "spring", bit: SPRINGA, tangenter: &["ShiftLeft", "ShiftRight"], bara_bana: &[], text: "skift", pek: "" }, // ingen pekknapp: joysticken ut mot kanten springer (2026-12-15)
    Handling { namn: "använd / ta upp / släpp", bit: ANVAND, tangenter: &["KeyE"], bara_bana: &[], text: "E", pek: "✋" }, // vänster musknapp drar kameran (2026-12-15)
    Handling { namn: "huka", bit: HUKA, tangenter: &["KeyC", "ControlLeft"], bara_bana: &[], text: "C (håll)", pek: "⤓" },
    // 2026-12-15: "ligga är kass" – ur pekknapparna för tillfället, men koden och Z finns kvar: påminn användaren innan den tas bort helt
    Handling { namn: "ligga ner / resa sig", bit: LIGGA, tangenter: &["KeyZ"], bara_bana: &[], text: "Z", pek: "" },
];

/// hjälptexten: "W A S D: gå · skift: spring · …"
pub fn hjalp() -> String {
    let mut ut = vec!["WASD: gå".to_string()];
    for h in HANDLINGAR.iter().filter(|h| h.bit & RIKTNING == 0) { ut.push(format!("{}: {}", h.text, h.namn)); }
    ut.push("musen: sikta".into());
    ut.push("vänster musknapp: dra kameran".into());
    ut.join(" · ")
}

/// pekskärmens rad överst (helskärm och liggande): (knappen på sidan som trycks, ikon, text, alltid synlig). Knapparna
/// gör exakt det som sidans egna knappar gör – en tabell, så att raden aldrig hamnar i otakt med sidan. Raden får inte
/// täcka spelets versruta uppe till vänster (2026-12-15, telefonen: nio knappar var för brett), så bara det som används
/// hela tiden syns; resten fälls ut med "⋯".
pub const PEKRAD: &[(&str, &str, &str, bool)] = &[
    ("menyknapp", "☰", "Meny", true),
    ("forra", "◀", "Föregående takt", true),
    ("spela", "⏯", "Spela / pausa", true),
    ("nasta", "▶", "Nästa takt", true),
    ("valj", "👤", "Välj figur", true),
    ("helskarm", "⛶", "Helskärm", true),
    ("kartknapp", "🗺", "Karta", false),
    ("slapp", "✋", "Släpp figur", false),
    ("textstorlek", "🔠", "Textstorlek", false),
    ("matare", "📊", "Mätaren", false),
    ("peklage", "🖱", "Mus och tangenter (går ur pekläget)", false),
];

/// hjälptexten för pekskärm
pub fn hjalp_pek() -> String {
    let mut ut = vec!["joysticken till vänster: gå (ut mot kanten: spring)".to_string()];
    for h in HANDLINGAR.iter().filter(|h| !h.pek.is_empty()) { ut.push(format!("{}: {}", h.pek, h.namn)); }
    ut.push("tryck i bilden: sikta och använd".into());
    ut.push("två fingrar: zooma och flytta kameran".into());
    ut.join(" · ")
}
