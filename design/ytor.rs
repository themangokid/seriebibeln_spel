//! Ytor (2.5D-socklar): var ett barn står, sitter eller ligger PÅ eller I en sak.
//! En sak med yta är en grupp: barnen placeras inom ytan, följer saken och sorteras med sakens baslinje.
//!   y       – ytans höjd över sakens fot, andel av sakens höjd (bordsskiva = 1.0, båtens botten ≈ 0.07)
//!   x0, x1  – ytans vänstra/högra kant, andel av halva bredden (−1 … 1)
//!   framsida– sakens framkant döljer barnets nedre del (båt, krubba, korg): barnet ritas före saken
//!   kant    – behållarens kant (andel av höjden): saker i den sticker upp ovanför kanten
//!   max_h   – största höjd för en sak (inte person) som ligger där, andel av sakens höjd
pub struct Yta { pub slag: &'static str, pub y: f32, pub x0: f32, pub x1: f32, pub framsida: bool, pub kant: f32, pub max_h: f32 }

pub const YTOR: &[Yta] = &[
    // båt: skrovet är 20 % av höjden (resten mast och segel); folk står i skrovet, på var sin sida om masten
    Yta { slag: "bat", y: 0.06, x0: -0.55, x1: 0.55, framsida: true, kant: 0.2, max_h: 0.22 },
    Yta { slag: "skepp", y: 0.05, x0: -0.6, x1: 0.6, framsida: true, kant: 0.18, max_h: 0.16 },
    Yta { slag: "arkbat", y: 0.4, x0: -0.9, x1: 0.9, framsida: false, kant: 0.0, max_h: 0.3 },
    // möbler
    Yta { slag: "bord", y: 1.0, x0: -0.85, x1: 0.85, framsida: false, kant: 0.0, max_h: 0.45 },
    Yta { slag: "lagbord", y: 0.85, x0: -0.6, x1: 0.6, framsida: false, kant: 0.0, max_h: 0.4 },
    Yta { slag: "sang", y: 0.62, x0: -0.85, x1: 0.85, framsida: false, kant: 0.0, max_h: 0.6 },
    Yta { slag: "pall", y: 1.0, x0: -0.4, x1: 0.4, framsida: false, kant: 0.0, max_h: 0.8 },
    Yta { slag: "stenbank", y: 1.0, x0: -0.9, x1: 0.9, framsida: false, kant: 0.0, max_h: 1.0 },
    Yta { slag: "tron", y: 0.38, x0: -0.4, x1: 0.4, framsida: false, kant: 0.0, max_h: 0.3 },
    Yta { slag: "altare", y: 1.0, x0: -0.7, x1: 0.7, framsida: false, kant: 0.0, max_h: 0.6 },
    Yta { slag: "brunn", y: 1.0, x0: -0.8, x1: 0.8, framsida: false, kant: 0.0, max_h: 0.8 },
    // behållare
    Yta { slag: "krubba", y: 0.62, x0: -0.6, x1: 0.6, framsida: true, kant: 0.75, max_h: 0.4 },
    Yta { slag: "korg", y: 0.35, x0: -0.6, x1: 0.6, framsida: true, kant: 1.0, max_h: 0.6 },
];

pub fn yta(slag: &str) -> Option<&'static Yta> { YTOR.iter().find(|y| y.slag == slag) }
