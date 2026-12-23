//! Uppläsningen (2026-12-23): videon strömmas ur YouTubes egen spelare (ingen nedladdning), och texten följer spelarens klocka.
//! TIDER: sekunden i videon där versen börjar läsas. Verser utan rad räknas fram ur verserna runt omkring (efter textens längd), så några få
//! räcker till en början. Tiderna görs i spelet med "Synka" och "Kopiera tiderna", och klistras in här.
pub const BOK: &str = "LUK";
pub const VIDEO: &str = "qBrieETOGrc";
pub const KAPITEL: &[u32] = &[1, 2, 3];
/// så långt före ljudet kommer orden fram (ms): ungefär ett halvt ord
pub const FORE: &[u32] = &[250, 500, 0];
/// (kapitel, vers, sekund)
pub const TIDER: &[(u32, u32, f32)] = &[];
