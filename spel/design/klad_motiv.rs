//! Frö: vilka miljömotiv KLAD målar, hur många varianter, färger och ljus.
//! gen/klad_bak.rs bygger formerna, låter KLAD måla dem (löv, gräs, tusch, skraffering, penselmålning)
//! och packar dragen till byte som wasm gör SVG av. Inga pixlar.

/// ljuset kommer uppifrån vänster (samma som miljöns högdagrar)
pub const LJUS: (f32, f32) = (-0.6, -0.8);
/// KLAD målar i S gånger symbolens enhet (finare drag), sedan skalas allt tillbaka
pub const S: f32 = 2.0;
/// konturfärgen (samma som figurerna och miljo.rs)
pub const KONTUR: &str = "#2a211c";
/// detaljnivå: lövens storlek, lövens och grässtrånas täthet, penselns bredd, skrafferingens glesthet
/// (färre drag = mindre att rita varje bildruta; varje drag är en sökväg i SVG:n)
pub const LOV: f32 = 2.2;
pub const TATHET: f32 = 1.0;
pub const GRAS: f32 = 0.45;
pub const PENSEL: f32 = 2.6;
pub const GLES: f32 = 1.8;
/// penselns bredd på husväggar och stammar (stora ytor: bredare pensel, färre drag)
pub const VAGG: f32 = 14.0;
pub const STAM: f32 = 6.0;
/// högst så många färger per motiv (penseldragens färger samlas i en palett)
pub const PALETT: usize = 14;
/// gräns för alla packade motiv tillsammans (byte i wasm)
pub const MAX_BYTE: usize = 400_000;

pub struct Motiv { pub namn: &'static str, pub varianter: usize, pub farger: &'static [&'static str] }

/// namnen blir symbol-id:n "k{namn}{i}"; färgerna: [mitt, ljus, skugga, …] per sort (se klad_bak.rs)
pub const MOTIV: &[Motiv] = &[
    Motiv { namn: "busk", varianter: 4, farger: &["#5a7a42", "#6a8a4a", "#7a8a5a"] },
    Motiv { namn: "trad", varianter: 3, farger: &["#557a3e", "#6b4a2b"] },
    Motiv { namn: "oliv", varianter: 3, farger: &["#869670", "#6b5a48"] },
    Motiv { namn: "palm", varianter: 2, farger: &["#5f8a3a", "#7a6040"] },
    Motiv { namn: "vass", varianter: 3, farger: &["#7a8a4a", "#a89a5a"] },
    Motiv { namn: "sten", varianter: 4, farger: &["#a8957a"] },
    Motiv { namn: "hus", varianter: 3, farger: &["#d8c4a0", "#cdb48c", "#e0ceaa"] },
    Motiv { namn: "tuva", varianter: 4, farger: &["#6a8a44", "#8a8a52"] },
    // Egypten (IMPROV-Test 2026-12-10): husen av soltorkat tegel, målade av KLAD (vektorer) – spelet använder dem (lib/klad_egypten.bin)
    Motiv { namn: "egyhus", varianter: 4, farger: &["#c8a274", "#b98a5a", "#d6b98a", "#a8835a"] },
];
