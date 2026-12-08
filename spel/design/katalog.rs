//! Nivåredigerarens katalog: allt som kan sättas ut, med bra standardvärden (mått i meter, halva bredd/höjd/djup för block).
//! Sidan (gen/spelare.rs) gör listan med sökrutan ur tabellen, spelet (src/redigera.rs) sätter ut efter index.
//! Ny sak = en rad här; inget annat behöver ändras.

#[derive(Clone, Copy, Debug)]
pub enum Sort {
    /// block att klättra på: varld::STEN / HUS / LADA, halva måtten
    Block(u8, [f32; 3]),
    /// löst föremål att bära (namnet som i världens föremål)
    Sak(&'static str),
    /// nivåns mål
    Flagga,
    /// där figuren Du börjar
    Start,
}

pub struct Post {
    /// i listan (söks på)
    pub namn: &'static str,
    /// sökord utöver namnet
    pub ord: &'static str,
    /// i exporttexten ("Skicka")
    pub kod: &'static str,
    pub sort: Sort,
}

pub const KATALOG: &[Post] = &[
    Post { namn: "Sten, liten", ord: "block klättra steg", kod: "STEN", sort: Sort::Block(0, [0.5, 0.3, 0.6]) },
    Post { namn: "Sten, stor", ord: "block klättra", kod: "STEN", sort: Sort::Block(0, [0.7, 0.45, 1.0]) },
    Post { namn: "Stenmur", ord: "vägg block", kod: "STEN", sort: Sort::Block(0, [2.0, 0.6, 0.4]) },
    Post { namn: "Låda", ord: "trä block klättra", kod: "LADA", sort: Sort::Block(2, [0.55, 0.7, 0.6]) },
    Post { namn: "Låda, låg", ord: "trä block", kod: "LADA", sort: Sort::Block(2, [0.5, 0.35, 0.5]) },
    Post { namn: "Hus med platt tak", ord: "tak byggnad", kod: "HUS", sort: Sort::Block(1, [3.1, 1.3, 2.6]) },
    Post { namn: "Hus, litet", ord: "tak byggnad", kod: "HUS", sort: Sort::Block(1, [2.2, 1.1, 2.0]) },
    Post { namn: "Kruka", ord: "föremål bära lera", kod: "SAK", sort: Sort::Sak("kruka") },
    Post { namn: "Korg", ord: "föremål bära", kod: "SAK", sort: Sort::Sak("korg") },
    Post { namn: "Sten att bära", ord: "föremål bära", kod: "SAK", sort: Sort::Sak("sten") },
    Post { namn: "Bröd", ord: "föremål mat", kod: "SAK", sort: Sort::Sak("bröd") },
    Post { namn: "Mål (flagga)", ord: "flagga slut klar", kod: "FLAGGA", sort: Sort::Flagga },
    Post { namn: "Start (Du)", ord: "spelare börja figur", kod: "START", sort: Sort::Start },
];
