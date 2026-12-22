//! Personernas delar i profil (tittar åt höger) för spelets skelett (src/rigg.rs), i cm × U. Huvudets koordinater är samma som i
//! rigg::rita_huvud, så att spelets levande öga och mun hamnar rätt. Färger, hår och attribut kommer ur förlagans parametrar.
use super::{svg::{bana, Form, P}, mala::morka};
pub const U: f32 = 3.0;
#[derive(Clone, Debug, Default)]
pub struct Par { pub id: String, pub sv: String, pub mall: String, pub dräkt: String, pub accent: String, pub hud: String, pub har: String, pub sloja: String, pub skagg: bool, pub langt: bool, pub flint: bool, pub mantel: bool, pub gloria: bool, pub pose: String, pub sak: String, pub storlek: f32 }
fn f(d: &str, farg: &str, k: f32) -> Form { Form { p: bana(d).remove(0).0.iter().map(|q| (q.0 * U, q.1 * U)).collect(), farg: farg.into(), kontur: k * U, linje: 0.0, grupp: 0, opacitet: 1.0 } }
fn l(d: &str, farg: &str, w: f32) -> Vec<Form> { bana(d).into_iter().map(|(p, _)| Form { p: p.iter().map(|q| (q.0 * U, q.1 * U)).collect(), farg: farg.into(), kontur: 0.0, linje: w * U, grupp: 0, opacitet: 1.0 }).collect() }
fn c(x: f32, y: f32, r: f32, farg: &str, k: f32) -> Form { Form { p: (0..20).map(|i| { let a = i as f32 / 20.0 * 6.283185; ((x + a.cos() * r) * U, (y + a.sin() * r) * U) }).collect(), farg: farg.into(), kontur: k * U, linje: 0.0, grupp: 0, opacitet: 1.0 } }
const K: f32 = 0.95; const GULD: &str = "#D9A441";
pub fn kvinna(p: &Par) -> bool { matches!(p.mall.as_str(), "woman" | "queen" | "flicka") }
/// en vuxen kvinna: flickan har barnets raka kropp
fn vuxen(p: &Par) -> bool { kvinna(p) && p.mall != "flicka" }
/// bakom huvudet: gloria, långt hår, slöjans fall över ryggen
pub fn huvud_bak(p: &Par) -> Vec<Form> {
    let mut v = vec![];
    if p.gloria { v.push(c(-1.0, -1.0, 17.5, GULD, 0.8)); v.push(c(-1.0, -1.0, 14.5, "#F3DC95", 0.0)); }
    if vuxen(p) { v.push(f("M-3 -14Q-17 -14 -17.5 2Q-18 18 -21 36Q-15 40 -8 38Q-5 24 0 12Z", &morka(&p.sloja, 0.86), K)); v.extend(l("M-13 6Q-14 22 -16 35", &morka(&p.sloja, 0.62), 0.6));
        // det långa håret kommer fram under slöjan
        v.push(f("M-6 -4Q-12 8 -11.4 20Q-13.6 32 -9.6 46Q-6 50.6 -3.4 45Q-0.6 47 0.2 41Q-1.6 33 1 24Q2.4 14 1.6 4Z", &p.har, K)); v.extend(l("M-6.6 8Q-9 24 -7 44M-2.6 10Q-4 26 -2.4 40", &morka(&p.har, 0.62), 0.7)); }
    else if p.mall == "flicka" { v.push(f("M-3 -13Q-14 -13 -13.6 2Q-14.6 16 -15 30Q-10 37 -4 32Q-1.4 18 0 6Z", &p.har, K)); v.extend(l("M-10.4 2Q-11.4 18 -11 30M-6.6 6Q-7.6 20 -6.6 31", &morka(&p.har, 0.6), 0.7)); }
    else if p.langt { v.push(f("M-4 -12Q-15 -10 -14.5 4Q-15 16 -12 25Q-6 27 -1 22Q-3 10 0 0Z", &p.har, K)); v.extend(l("M-11 4Q-11 14 -9 22M-7 6Q-7 15 -5 22", &morka(&p.har, 0.6), 0.6)); }
    v
}
pub fn huvud(p: &Par) -> Vec<Form> {
    let h = &p.har; let mut v = vec![];
    // profilen: panna, näsa, läppar, haka i en form
    // kvinnans är mjukare: mindre näsa, rundare kind, smalare haka
    v.push(f(if kvinna(p) { "M-9.5 -4Q-10 -13 1 -13Q8.4 -13 9.6 -7Q9.6 -4.8 9.2 -3Q10.2 -0.6 11.7 1.6Q11.9 3 10 3.4Q11 5.4 10.4 7.2Q10.4 9.4 8.6 11Q6 12.6 2 11.4Q-4.6 9.8 -8.2 4Z" } else { "M-9.5 -4Q-10 -13 1 -13Q8.6 -13 9.8 -6.5Q9.6 -4.6 9.4 -3.4Q11 -0.6 12.9 2Q12.9 3.9 10.4 4Q11.3 5.8 10.6 7.4Q11 9.4 9.6 11Q7 13 2.5 12.4Q-5 11.6 -8.4 5Z" }, &p.hud, K));
    // rodnaden målas i spelet som en mjuk övertoning (src/docka.rs): här fick den en kant (2026-12-22)
    v.push(Form { kontur: 0.45 * U, ..f("M-3.6 -1.5Q-1 -3.2 0 -0.4Q0.3 2.6 -1.8 3.6Q-3.8 2.4 -3.6 -1.5Z", &morka(&p.hud, 0.92), 0.45) });
    if p.skagg {
        if p.langt { v.push(f("M-3.6 1.6Q-5 10 -2 17Q3 24 7.6 22Q12 17 11.6 8.8L9.6 9.6Q7 10.6 4.6 8.8Q1.4 7.2 -0.6 1.2Z", h, K)); v.extend(l("M-0.5 8Q0 15 3.5 20M3.5 11Q4 16 7 20M7.5 12Q8 15 9 17", &morka(h, 0.62), 0.55)); }
        else { v.push(f("M-3.6 1.6Q-4.4 9 -0.6 13.8Q4.4 18.4 9 15.4Q11.8 12.4 11.4 8.8L9.6 9.6Q7 10.6 4.6 8.8Q1.4 7.2 -0.6 1.2Z", h, K)); v.extend(l("M0.4 8Q1 12 3.6 14.6M4.4 11.4Q5.4 14 7.6 15.4", &morka(h, 0.62), 0.55)); }
        v.push(f("M10.9 4.6Q7.2 4.2 4.4 7.9Q7.8 6.7 11 6.5Z", h, 0.4));
    }
    match p.mall.as_str() {
        "woman" | "queen" => {
            // håret: mittbena över pannan, en våg över tinningen och en lång lock framför axeln; slöjan ligger längre bak på hjässan
            v.push(f("M-3.4 -4Q-7.4 6 -5.4 15Q-7.4 25 -3.6 36Q-1.4 41 1.4 37Q4 33 2 27Q4.6 19 1.4 11Q-0.6 4 0.6 -3Z", h, K));
            v.extend(l("M-2.4 2Q-4 12 -1.4 20Q-3 28 -0.6 35M0.4 12Q1.6 20 -0.2 27", &morka(h, 0.62), 0.6));
            v.push(f("M10.2 -7.4Q9.4 -14.8 0.6 -15Q-9 -14.6 -9.6 -3Q-9 3 -6 6Q-1.6 4 -0.4 -1Q0.4 -6 5 -8.2Q8 -8.8 10.2 -7.4Z", h, K));
            v.extend(l("M7.6 -11.4Q0.6 -10.6 -2.4 -3.6M4 -13Q-4 -11.4 -5.8 -2", &morka(h, 1.5), 0.6));
            v.push(f("M3.6 -14.2Q2.4 -17 -2.5 -16.8Q-16.4 -15.6 -16.6 2Q-16.8 14 -18.8 27Q-13.6 31 -8.6 28.4Q-8.8 16 -8.8 5Q-8.6 -8 3.6 -14.2Z", &p.sloja, K));
            v.extend(l("M-12.6 -4Q-13.4 10 -14 26M-10.4 4Q-11 16 -11 25", &morka(&p.sloja, 0.66), 0.6));
        }
        "flicka" => { v.push(f("M10.2 -7.4Q9.4 -14.8 0.6 -15Q-12 -14.8 -13.2 -2Q-13.8 6 -13 14Q-9.4 17 -6 14Q-5 4 -3 -1Q0 -6 5 -8.2Q8 -8.8 10.2 -7.4Z", h, K)); v.extend(l("M7.6 -11.4Q-2 -11.4 -6.6 -3Q-8.6 4 -8.8 12M3 -13Q-7 -11.6 -10.4 -1", &morka(h, 1.5), 0.6)); }
        "priest" => { v.push(f("M-10 -1Q-10.4 -6 -9.4 -8L-4.4 -8Q-5.4 -2 -5.8 2Z", h, 0.6));
            v.push(f("M-11.4 -5.4Q-13.4 -18 -0.6 -20Q12 -19.4 10.8 -6.6Q0 -10.6 -11.4 -5.4Z", "#F5EDDB", K)); v.extend(l("M-11 -9.4Q0 -15 10.4 -11.4M-9 -14Q0 -18.4 8 -16", "#BFB49C", 0.6)); v.push(f("M3.4 -12Q8 -11.6 10.9 -9.6L10.7 -6.4Q7 -8.4 3.2 -8.8Z", GULD, 0.6)); }
        "soldier" => {
            v.push(f("M-14 -16Q-10 -30 4 -28Q10 -26 10 -20Q4 -23 -3 -20Q-8 -17 -9.4 -10Q-13 -12 -14 -16Z", "#A64236", K)); v.extend(l("M-10 -17Q-6 -24 1 -25M-12 -15Q-9 -22 -3 -26", "#7A2C24", 0.6));
            v.push(f("M-11.6 6Q-14 -16 0 -18.4Q11.6 -18 11.6 -5.6L7.4 -6.4Q2 -8 -3 -6Q-3.4 0 -4.4 8Q-8 10 -11.6 6Z", "#B98A3C", K)); v.extend(l("M-10.6 -8Q0 -13 11 -9.6", "#7E5B22", 0.8)); v.push(c(-7.4, 2.4, 1.2, "#E9C46A", 0.4)); }
        _ if p.flint => { v.push(f("M-9.8 -6Q-11.8 -1 -9 5L-5.4 5.4Q-5 0 -4.4 -4.4Q-7 -7.6 -9.8 -6Z", h, 0.7)); v.extend(l("M-1 -11Q3 -11.8 6 -10.4", "#FFF1CC", 0.7)); }
        _ if p.langt => { v.push(f("M-10.6 9Q-14.4 -14.6 0.6 -14.8Q9.4 -14.6 10.2 -7Q5 -10 -0.6 -8.4Q-4 -5 -4.6 0Q-5.4 7 -5 13Q-9 13.4 -10.6 9Z", h, K)); v.extend(l("M-8.6 6Q-10.4 -6 -3 -11.4M-1 -11.6Q3 -13 7 -10.6", &morka(h, 1.5), 0.6)); }
        _ => { v.push(f("M-10 4Q-13.4 -3 -11 -8.6Q-8.6 -15 0.4 -15Q9.6 -14.6 10.2 -6.8Q5 -9.4 -0.6 -8.2Q-3.6 -5.6 -4 -1Q-5 -2.4 -6 0.6Q-7 5 -10 4Z", h, K)); v.extend(l("M-9 -2Q-9.4 -9 -4 -12M-1 -11.8Q3 -13.4 7.4 -10.6", &morka(h, 1.5), 0.6)); }
    }
    if matches!(p.mall.as_str(), "king" | "queen") {
        v.push(f("M-10.8 -9.4L-13 -21.4L-7 -16.6L-3.4 -24L1 -17.4L6.4 -23L7.4 -16.4L12.4 -20L10.6 -8.6Q0 -13 -10.8 -9.4Z", GULD, K));
        for (x, y, col) in [(-6.4, -12.6, "#A64236"), (0.0, -13.8, "#4F6E8C"), (6.2, -12.6, "#A64236")] { v.push(c(x, y, 1.35, col, 0.4)); } for (x, y) in [(-13.0, -21.6), (-3.4, -24.2), (6.4, -23.2), (12.4, -20.2)] { v.push(c(x, y, 1.2, "#F3DC95", 0.5)); }
    }
    v
}
/// bålen: höften i (0, 0), nacken i (0, −50); bältet i underkanten
pub fn bal(p: &Par) -> Vec<Form> {
    let r = &p.dräkt; let mut v = vec![f(if vuxen(p) { "M-13 4Q-11.4 -12 -10.4 -24Q-11.4 -34 -9.6 -41Q-7 -49.6 -2 -51L4 -51Q8.4 -48.4 9.8 -42.6Q14 -38.6 15.2 -33Q15.6 -28 11.8 -25Q10 -14 13 4Q0 7.4 -13 4Z" } else { "M-13 4Q-14.6 -18 -11.4 -38Q-8.6 -49 -2 -51L5 -51Q10.4 -47 12 -37Q15.4 -20 13 4Q0 7.4 -13 4Z" }, r, K)];
    if vuxen(p) { v.extend(l("M13.8 -28Q11.6 -25.2 8 -26.6", &morka(r, 0.66), 0.8)); }
    v.extend(l("M7 -34Q9.4 -22 7.6 -6M-8 -32Q-9.6 -20 -8 -4", &morka(r, 0.66), 0.8));
    match p.mall.as_str() {
        "priest" => { v.push(f("M-10.6 1Q-12.4 -24 -8 -46L-3 -49L6.4 -48Q12.6 -30 12 1Q0 4 -10.6 1Z", "#3E5FA0", 0.7)); v.push(f("M2 -39L13 -36.6Q14.6 -27 13.6 -17.6L2.4 -17Z", GULD, 0.7));
            for i in 0..3 { for j in 0..3 { v.push(c(4.8 + i as f32 * 3.3, -34.4 + j as f32 * 5.6, 1.35, ["#A64236", "#4F6E8C", "#5E7B4B", "#F1E8D5", "#6B4B7A"][(i * 2 + j) % 5], 0.35)); } } v.extend(l("M-9.6 -44Q-3 -40 2 -38M-11 -14L2.4 -17", GULD, 0.9)); }
        "soldier" => { v.push(f("M-12.6 -2Q-14 -22 -10.6 -40Q0 -34 11.6 -39Q14.8 -22 12.8 -2Q0 1.6 -12.6 -2Z", "#7E858A", 0.8)); v.extend(l("M-12.8 -30Q0 -25 13 -30M-13.4 -20Q0 -15 13.8 -20M-13 -10Q0 -5.4 13.4 -10M-5 -36Q-6 -18 -4.6 -2M5 -36Q6.4 -18 5 -2", "#4E555A", 0.7)); }
        _ if p.mantel || matches!(p.mall.as_str(), "king" | "queen") => { v.push(f("M-12.4 -32Q-12.6 -45 -4 -51.4L6 -51.4Q12 -46 13 -33Q8 -36.6 1 -35Q-6 -33 -12.4 -32Z", &p.accent, K)); v.extend(l("M-8 -38Q0 -42.6 9.4 -39.6", &morka(&p.accent, 0.68), 0.7)); }
        _ => { v.push(f("M-4 -51Q1 -44.6 7.4 -49L8.6 -46.4Q1 -41 -6 -48.6Z", &p.accent, 0.5)); }
    }
    v.push(f("M-13.8 -5.4Q0 -1 13.8 -5.4L13.8 1.8Q0 6.4 -13.8 1.8Z", &p.accent, 0.85)); v
}
/// bältets hängande ände (en egen del: den svänger)
pub fn band(farg: &str) -> Vec<Form> { vec![f("M-2.4 0Q-3.4 10 -5 20L0.6 22Q2.6 10 2.4 0Z", farg, 0.8), c(0.0, 0.0, 3.2, farg, 0.7)] }
/// kjolen i en rak ruta: x −15…15, y 0…60; deformeras av benen i spelet (src/docka.rs)
pub fn kjol(r: &str, fall: &str) -> Vec<Form> { let mut v = vec![f("M-13 -3L13 -3L15 58Q7 61.4 0 60Q-8 61.4 -15 58Z", r, K)]; v.push(Form { kontur: 0.0, ..f("M-14.4 51Q0 54.6 14.4 51L14.8 55.4Q0 59 -14.8 55.4Z", fall, 0.0) }); v.extend(l("M-7 6Q-9 28 -9.6 50M1.4 10Q2 30 1.2 52M8 5Q10 28 9.4 49", &morka(r, 0.64), 1.0)); v }
/// mantel på ryggen: x 0…18 (bakåt), y 0…70
pub fn mantel(m: &str) -> Vec<Form> { let mut v = vec![f("M0 0Q9 -3 13 8Q17 34 20 70Q9 74 -2 70Q-1 34 0 0Z", m, K)]; v.extend(l("M5 10Q7 38 6 66M10 12Q13 40 13.6 66", &morka(m, 0.62), 0.9)); v.extend(l("M-1 66.4Q9 70 19 66.4", GULD, 1.1)); v }
/// ärmen: axeln i (0, 0), armbågen nedåt 29
pub fn arm(r: &str) -> Vec<Form> { let mut v = vec![f("M-5.6 -2Q-4.6 -6.4 0 -6.6Q4.8 -6.4 5.8 -2Q6.8 16 7.2 34Q0 37.4 -6.8 34Q-6.8 16 -5.6 -2Z", r, K)]; v.extend(l("M-2.6 8Q-3 20 -2.6 31M2.8 16Q3.2 24 3 32", &morka(r, 0.66), 0.7)); v }
/// underarm och hand: armbågen i (0, 0), handen vid 25
pub fn hand(h: &str) -> Vec<Form> { vec![f("M-3.6 0L3.6 0L3 21Q0 22 -2.8 21Z", h, 0.85), f("M-3 19.6Q-4.6 24 -3.4 28.4Q-0.4 32.4 3 29.6Q5 25 3 19.6Q0 18.4 -3 19.6Z", h, 0.85), f("M2.2 20.4Q6 22 5.6 26.2Q4 27.4 2.8 25.6Z", h, 0.6)] }
/// smalbenet: knät i (0, 0), fotleden vid 44
pub fn ben(h: &str) -> Vec<Form> { vec![f("M-5 -2Q-6 14 -3.8 42Q0 45 3.6 42Q5.4 18 5 -2Z", h, 0.85)] }
/// egna saker i handen, i förlagornas enheter (160 × 160, foten vid 80, 148): förlagans stav är krokig och greppet hamnar bredvid
/// skaftet ("skewed"), och svärdet är kort och brett som en leksak (2026-12-22)
pub fn stav() -> Vec<Form> { let d = "M80 148L80 54C80 41 83 33 89.6 33C96.6 33 99 40 97.6 46C96.8 49.6 94 51.4 91.6 50.4"; let mut v = vec![]; for (d, farg, w) in [(d, "#241C16", 5.2f32), (d, "#8A5A32", 3.4), ("M79.2 146L79.2 56", "#A9774A", 0.8), ("M80.9 120L80.9 78", "#5E3C22", 0.6)] { v.extend(bana(d).into_iter().map(|(p, _)| Form { p, farg: farg.into(), kontur: 0.0, linje: w, grupp: 0, opacitet: 1.0 })); } v }
pub fn svard() -> Vec<Form> { let y = |d: &str, farg: &str, k: f32| Form { p: bana(d).remove(0).0, farg: farg.into(), kontur: k, linje: 0.0, grupp: 0, opacitet: 1.0 };
    let mut v = vec![y("M75.6 113L75.2 30Q76 20 80 11Q84 20 84.8 30L84.4 113Z", "#D3D7D8", 1.7), y("M77.6 112L82.4 112L82 136L78 136Z", "#5E3C22", 1.5), y("M67 110.6Q80 108.4 93 110.6L93 115Q80 116.6 67 115Z", "#B98A3C", 1.5)];
    v.push(Form { p: (0..16).map(|i| { let a = i as f32 / 16.0 * 6.283185; (80.0 + a.cos() * 4.4, 139.5 + a.sin() * 4.4) }).collect(), farg: "#B98A3C".into(), kontur: 1.5, linje: 0.0, grupp: 0, opacitet: 1.0 });
    v.push(Form { p: vec![(80.0, 108.0), (80.0, 26.0)], farg: "#9AA1A4".into(), kontur: 0.0, linje: 1.3, grupp: 0, opacitet: 1.0 }); v }
/// foten: fotleden i (0, 0), tån längs +x 21; sandal
pub fn fot(h: &str) -> Vec<Form> { let mut v = vec![f("M-5 -3Q-6.4 3.4 -4 5L20 5Q22.4 1.6 17 -0.6Q9 -2 4.4 -5Q0 -6.6 -5 -3Z", h, 0.85), f("M-5.6 3.6L22 3.6Q23 7 20 7L-4.6 7Q-6.4 6 -5.6 3.6Z", "#5E3C22", 0.7)]; v.extend(l("M3 -4.6Q6 0 5.6 4M10 -1.6Q12.6 1 12 4M-4.6 0Q0 -1.6 4.4 -0.6", "#5E3C22", 1.3)); v }
pub fn vinge() -> Vec<Form> { let mut v = vec![]; for (i, (a, b)) in [(-62.0f32, 62.0f32), (-48.0, 70.0), (-32.0, 72.0), (-14.0, 64.0), (6.0, 50.0)].iter().enumerate().rev() { let (s, co) = a.to_radians().sin_cos(); let q = |x: f32, y: f32| -> P { (-(x * co - y * s) * U, (x * s + y * co) * U) }; let w = 7.0 - i as f32 * 0.4; let mut p = vec![]; for t in 0..=10 { let t = t as f32 / 10.0; p.push(q(t * b, -(t * 3.1416).sin() * w)); } for t in (1..10).rev() { let t = t as f32 / 10.0; p.push(q(t * b, (t * 3.1416).sin() * w)); } v.push(Form { p, farg: "#F7F1E2".into(), kontur: 0.9 * U, linje: 0.0, grupp: 0, opacitet: 1.0 }); } v.push(f("M5 -6Q-14 -16 -26 -20Q-22 -6 -8 6Q2 8 5 -6Z", "#FFFDF6", 0.9)); v }

// ---- framifrån och bakifrån (2026-12-23): samma mått och färger som profilen, efter bibliotekets bilder rakt framifrån. Målas en gång per
// person; spelet flyttar armarna, huvudet och ansiktet (src/docka.rs, rita_fram). Ansiktets rörliga delar ritas av spelet.
/// huvudet: mitten i (0, 0), hakan vid 13
pub fn huvud_fram(p: &Par, bak: bool) -> Vec<Form> {
    let h = &p.har; let m = p.mall.as_str(); let kv = kvinna(p); let mut v = vec![];
    if p.gloria { v.push(c(0.0, -1.0, 17.5, GULD, 0.8)); v.push(c(0.0, -1.0, 14.5, "#F3DC95", 0.0)); }
    let lang = kv || p.langt;
    if vuxen(p) { v.push(f("M0 -16.6Q-15.6 -16.4 -16 2Q-16.4 16 -18.6 28Q-9 32 0 30Q9 32 18.6 28Q16.4 16 16 2Q15.6 -16.4 0 -16.6Z", &morka(&p.sloja, 0.86), K)); }
    if lang && !bak { let slut = if vuxen(p) { "M0 -14Q-12.4 -13 -12.6 0Q-13 16 -13 30Q-9.6 36 -5.6 31L-5 6L5 6L5.6 31Q9.6 36 13 30Q13 16 12.6 0Q12.4 -13 0 -14Z" } else { "M0 -14.6Q-12.8 -13.6 -13 0Q-13.6 12 -12 24Q-8 27 -5 23L-5 6L5 6L5 23Q8 27 12 24Q13.6 12 13 0Q12.8 -13.6 0 -14.6Z" }; v.push(f(slut, h, K)); v.extend(l("M-9.6 4Q-10.4 16 -9.4 28M9.6 4Q10.4 16 9.4 28", &morka(h, 0.62), 0.6)); }
    if !lang { v.push(c(-10.2, 0.4, 2.4, &p.hud, 0.6)); v.push(c(10.2, 0.4, 2.4, &p.hud, 0.6)); }
    if bak {
        // bakifrån: håret eller slöjan täcker allt
        v.push(f("M0 -15Q-11.8 -14.6 -11.6 -2Q-11.4 7 -7 11Q0 14 7 11Q11.4 7 11.6 -2Q11.8 -14.6 0 -15Z", if p.flint { &p.hud } else { h }, K));
        if p.flint { v.push(f("M-11.2 0Q-10.6 8 -6.6 11Q0 13.6 6.6 11Q10.6 8 11.2 0Q0 6 -11.2 0Z", h, 0.6)); } else { v.extend(l("M-5 -12Q-7 -2 -5 9M4 -12.6Q6 -2 4.6 9", &morka(h, if lang { 0.62 } else { 1.5 }), 0.6)); }
        if lang { v.push(f("M-11.4 -2Q-13.6 12 -12 28Q-5 34 0 31Q5 34 12 28Q13.6 12 11.4 -2Q0 6 -11.4 -2Z", h, K)); v.extend(l("M-6 4Q-7.6 18 -6 28M0 6Q0.6 18 0 29M6 4Q7.6 18 6 28", &morka(h, 0.62), 0.7)); }
        if vuxen(p) { v.push(f("M0 -17Q-15.4 -16.6 -15.8 2Q-16.2 14 -18 27Q-8 32 0 29Q8 32 18 27Q16.2 14 15.8 2Q15.4 -16.6 0 -17Z", &p.sloja, K)); v.extend(l("M-8 -8Q-10 10 -10.6 27M8 -8Q10 10 10.6 27M0 -4Q0.8 12 0 27", &morka(&p.sloja, 0.66), 0.7)); }
    } else {
        v.push(f(if kv || m == "child" { "M-9.6 -4Q-10 -13 0 -13Q10 -13 9.6 -4Q9.8 4 6 8.8Q3 12.2 0 12.2Q-3 12.2 -6 8.8Q-9.8 4 -9.6 -4Z" } else { "M-9.8 -4Q-10.2 -13 0 -13Q10.2 -13 9.8 -4Q10 5 7.4 9.4Q4 13 0 13Q-4 13 -7.4 9.4Q-10 5 -9.8 -4Z" }, &p.hud, K));
        v.extend(l("M-0.4 -1.6Q1.8 1.6 1.4 2.8Q0.4 3.8 -1.2 3.2", &morka(&p.hud, 0.62), 0.75));
        if p.skagg {
            v.push(f(if p.langt { "M-9.8 -1Q-10.4 9 -7 15Q-3 23 0 23Q3 23 7 15Q10.4 9 9.8 -1Q8.8 4.4 5.4 4.6Q0 3.4 -5.4 4.6Q-8.8 4.4 -9.8 -1Z" } else { "M-9.8 -1Q-10.4 8 -7.4 12Q-3.6 17 0 17Q3.6 17 7.4 12Q10.4 8 9.8 -1Q8.8 4.4 5.4 4.6Q0 3.4 -5.4 4.6Q-8.8 4.4 -9.8 -1Z" }, h, K));
            v.push(f("M-3.4 6.2Q0 5.4 3.4 6.2Q2.8 9.2 0 9.4Q-2.8 9.2 -3.4 6.2Z", &morka(&p.hud, 0.9), 0.0)); v.extend(l("M-5.4 10Q-4 13.6 -2 15M5.4 10Q4 13.6 2 15", &morka(h, 0.62), 0.55)); }
    }
    match m {
        _ if bak && !matches!(m, "king" | "queen" | "soldier" | "priest") => {}
        "priest" => { if !bak { v.push(f("M-10.4 -3Q-10.6 -8 -9.6 -9L9.6 -9Q10.6 -8 10.4 -3Q9 -7 7.6 -8L-7.6 -8Q-9 -7 -10.4 -3Z", h, 0.5)); } v.push(f("M-11.8 -6.4Q-13 -20 0 -20.6Q13 -20 11.8 -6.4Q0 -10.6 -11.8 -6.4Z", "#F5EDDB", K)); v.extend(l("M-11.4 -10.4Q0 -15 11.4 -10.4M-9 -15Q0 -18.6 9 -15", "#BFB49C", 0.6)); if !bak { v.push(f("M-5 -12.6L5 -12.6L4.8 -8.8L-4.8 -8.8Z", GULD, 0.6)); } }
        "soldier" => { v.push(f("M-2.6 -17Q-3.4 -29 0 -29.6Q3.4 -29 2.6 -17Z", "#A64236", K)); v.push(f(if bak { "M-12.4 8Q-14 -18.4 0 -19Q14 -18.4 12.4 8Q6 12 0 11.4Q-6 12 -12.4 8Z" } else { "M-12.4 8Q-14 -18.4 0 -19Q14 -18.4 12.4 8Q9.6 9.6 8 7Q8.8 -4 7.4 -6.4Q0 -9 -7.4 -6.4Q-8.8 -4 -8 7Q-9.6 9.6 -12.4 8Z" }, "#B98A3C", K)); v.extend(l("M-11.6 -8.6Q0 -13 11.6 -8.6", "#7E5B22", 0.8)); }
        _ if vuxen(p) && !bak => { v.push(f("M0 -13.8Q-10.4 -13.8 -10.4 -1Q-9.6 2 -8.4 3Q-8 -6.6 0 -9.4Q8 -6.6 8.4 3Q9.6 2 10.4 -1Q10.4 -13.8 0 -13.8Z", h, K)); v.extend(l("M0 -13Q-5.6 -11 -7.8 -4M0 -13Q5.6 -11 7.8 -4", &morka(h, 1.5), 0.55));
            v.push(f("M0 -17Q-15.4 -16.6 -15.8 2Q-16.2 14 -18.2 27Q-14 29.6 -11 28Q-11.6 12 -11 2Q-11 -12.8 0 -13.4Q11 -12.8 11 2Q11.6 12 11 28Q14 29.6 18.2 27Q16.2 14 15.8 2Q15.4 -16.6 0 -17Z", &p.sloja, K)); }
        _ if bak => {}
        "flicka" => { v.push(f("M0 -15Q-11.6 -14.8 -11.8 0Q-10.6 4 -9.4 4Q-9 -6 0 -8.6Q9 -6 9.4 4Q10.6 4 11.8 0Q11.6 -14.8 0 -15Z", h, K)); v.extend(l("M0 -13.6Q-6 -11.6 -8.6 -4M0 -13.6Q6 -11.6 8.6 -4", &morka(h, 1.5), 0.55)); }
        _ if p.flint => { v.push(f("M-10.4 2Q-11.6 -4 -9.4 -8Q-8 -5 -8.4 1Z", h, 0.6)); v.push(f("M10.4 2Q11.6 -4 9.4 -8Q8 -5 8.4 1Z", h, 0.6)); v.extend(l("M-3 -11Q0 -11.8 3.4 -10.8", "#FFF1CC", 0.7)); }
        _ => { v.push(f("M-10.4 0Q-13 -15.4 0 -15.4Q13 -15.4 10.4 0Q9.6 -5 7.8 -7.4Q0 -9.8 -7.8 -7.4Q-9.6 -5 -10.4 0Z", h, K)); v.extend(l("M-6.6 -11.6Q-1 -14 4 -12.6", &morka(h, 1.5), 0.6)); }
    }
    if matches!(m, "king" | "queen") { v.push(f("M-11.4 -9.4L-13.4 -22L-7 -16.8L0 -25L7 -16.8L13.4 -22L11.4 -9.4Q0 -13 -11.4 -9.4Z", GULD, K)); for (x, col) in [(-6.4, "#A64236"), (0.0, "#4F6E8C"), (6.4, "#A64236")] { v.push(c(x, -13.4, 1.35, col, 0.4)); } }
    v
}
/// bålen: höften i (0, 0), nacken i (0, −51)
pub fn bal_fram(p: &Par, bak: bool) -> Vec<Form> {
    let r = &p.dräkt; let m = p.mall.as_str(); let kv = vuxen(p);
    let mut v = vec![f(if kv { "M-13.4 4Q-10.4 -10 -10.6 -20Q-14.4 -28 -14 -38Q-13 -48.6 -5 -51L5 -51Q13 -48.6 14 -38Q14.4 -28 10.6 -20Q10.4 -10 13.4 4Q0 7.6 -13.4 4Z" } else { "M-14.4 4Q-15 -18 -16.6 -38Q-15 -49 -6 -51L6 -51Q15 -49 16.6 -38Q15 -18 14.4 4Q0 7.6 -14.4 4Z" }, r, K)];
    v.extend(l(if kv && !bak { "M-9.6 -26.6Q-5.6 -23.4 -1.8 -26.4M1.8 -26.4Q5.6 -23.4 9.6 -26.6M-6 -16Q-6.6 -10 -6 -3M6 -16Q6.6 -10 6 -3" } else { "M-9 -32Q-8 -18 -9 -4M9 -32Q8 -18 9 -4" }, &morka(r, 0.66), 0.8));
    match m {
        "priest" => { v.push(f("M-12 1Q-12.6 -24 -10.6 -46L-4 -49.4L4 -49.4L10.6 -46Q12.6 -24 12 1Q0 4.4 -12 1Z", "#3E5FA0", 0.7)); if !bak { v.push(f("M-7.6 -40L7.6 -40L7.2 -19L-7.2 -19Z", GULD, 0.7)); for i in 0..3 { for j in 0..3 { v.push(c(-4.6 + i as f32 * 4.6, -35.6 + j as f32 * 6.0, 1.5, ["#A64236", "#4F6E8C", "#5E7B4B", "#F1E8D5", "#6B4B7A"][(i * 2 + j) % 5], 0.35)); } } } }
        "soldier" => { v.push(f("M-14.4 -2Q-16 -22 -15 -41Q0 -34 15 -41Q16 -22 14.4 -2Q0 2 -14.4 -2Z", "#7E858A", 0.8)); v.extend(l("M-15 -30Q0 -25 15 -30M-15 -20Q0 -15 15 -20M-14.6 -10Q0 -5.4 14.6 -10M0 -36L0 0", "#4E555A", 0.7)); }
        _ if p.mantel || matches!(m, "king" | "queen") => { v.push(f("M-16 -32Q-16.4 -46 -7 -51.4L7 -51.4Q16.4 -46 16 -32Q8 -38 0 -35.4Q-8 -38 -16 -32Z", &p.accent, K)); v.extend(l("M-9 -40Q0 -44 9 -40", &morka(&p.accent, 0.68), 0.7)); }
        _ => { v.push(f(if bak { "M-6 -50.6Q0 -48 6 -50.6L7 -48Q0 -45 -7 -48Z" } else { "M-6.4 -50.6Q0 -42 6.4 -50.6L8 -48.4Q0 -38.4 -8 -48.4Z" }, &p.accent, 0.5)); }
    }
    let b = if kv { 13.6 } else { 14.8 }; v.push(f(&format!("M-{b} -5.4Q0 -1.6 {b} -5.4L{b} 1.8Q0 6 -{b} 1.8Z"), &p.accent, 0.85)); if !bak { v.push(f("M-8.4 1Q-10 12 -11 22L-5.6 23.4Q-4.4 12 -4 1.4Z", &p.accent, 0.7)); v.push(c(-6.4, 0.0, 3.0, &p.accent, 0.7)); } v
}
/// kjolen: midjan vid 0, fållen vid 60
pub fn kjol_fram(r: &str, fall: &str) -> Vec<Form> { let mut v = vec![f("M-14 -2L14 -2Q17 28 19 58Q9 62.6 0 61.4Q-9 62.6 -19 58Q-17 28 -14 -2Z", r, K)]; v.push(Form { kontur: 0.0, ..f("M-18.2 51Q0 55.4 18.2 51L18.7 55.4Q0 60 -18.7 55.4Z", fall, 0.0) }); v.extend(l("M-8 6Q-11 28 -12.4 50M0 10Q0.8 30 0 52M8 6Q11 28 12.4 50", &morka(r, 0.64), 1.0)); v }
/// foten framifrån: fotleden i (0, 0)
pub fn fot_fram(h: &str) -> Vec<Form> { let mut v = vec![f("M-6.4 3.6Q-6.8 8 0 8.2Q6.8 8 6.4 3.6Z", "#5E3C22", 0.7), f("M-4.6 -4Q-6.6 1 -6 4.4Q0 6.8 6 4.4Q6.6 1 4.6 -4Q0 -5.6 -4.6 -4Z", h, 0.85)]; v.extend(l("M-5 -0.6Q0 2.4 5 -0.6M-5.6 2.8Q0 5 5.6 2.8", "#5E3C22", 1.3)); v }
