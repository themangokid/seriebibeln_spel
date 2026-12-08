//! Rörelsestilar: varje rörelse kan spelas i fem varianter (A–E). A är rörelsen som den är; B–E ändrar den lite
//! (steglängd, armsving, lutning, studs, hur foten rullar). `verk forslag` ritar alla som animerade figurer i
//! ut/forslag.html med namn som "Ga-C"; användaren svarar med namnen och valet skrivs in i VALDA. Spelet använder
//! det valda överallt (rigg::med_stil).

/// en variant: skalor runt rörelsens egen form (1 = oförändrad) och tillägg i grader
#[derive(Clone, Copy, Debug)]
pub struct Stil {
    pub namn: char,
    /// hur långt benen svänger (höft och knä) – steglängden
    pub ben: f32,
    /// hur mycket armarna svänger
    pub arm: f32,
    /// lutning framåt (grader, läggs till)
    pub lut: f32,
    /// upp och ner (höftens höjd), skala
    pub studs: f32,
    /// fotens rullning: tårna lyfts när knät böjs (grader per grad knä)
    pub fot: f32,
    /// huvudet: grader framåt (läggs till)
    pub hals: f32,
}

pub const STILAR: [Stil; 5] = [
    Stil { namn: 'A', ben: 1.0, arm: 1.0, lut: 0.0, studs: 1.0, fot: 0.0, hals: 0.0 },   // som den är
    Stil { namn: 'B', ben: 1.2, arm: 1.3, lut: 4.0, studs: 1.0, fot: 0.25, hals: 2.0 },  // längre steg, mer armar, lite framåt
    Stil { namn: 'C', ben: 0.8, arm: 0.7, lut: -2.0, studs: 1.5, fot: 0.15, hals: -3.0 }, // korta steg, upprätt, mer studs
    Stil { namn: 'D', ben: 0.95, arm: 0.55, lut: 8.0, studs: 0.6, fot: 0.35, hals: 6.0 }, // tung: framåtlutad, små armar, rullande fot
    Stil { namn: 'E', ben: 1.3, arm: 1.5, lut: 2.0, studs: 1.4, fot: 0.3, hals: 0.0 },   // spänstig: långa steg, stora armar
];

/// rörelserna som får förslag (namnen som i rigg::Klipp)
pub const MED_FORSLAG: &[&str] = &["Sta", "Ga", "Springa", "Huka", "HukaGa", "Hoppa", "Landa", "Krypa", "Tala", "Be"];

/// användarens val (rörelse, variant); det som saknas spelas som A. Skrivs in när användaren svarat.
pub const VALDA: &[(&str, char)] = &[];
