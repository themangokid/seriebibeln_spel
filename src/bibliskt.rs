//! Egenritade bibliska former i samma stil som figurerna: platta färger ur paletten, få punkter,
//! konturen läggs på av ritaren (samma filter som allt annat). Origo = mitt på marken, y uppåt är negativt.
//! Djur ritas på en gemensam fyrfotastomme och tittar åt vänster (som ikonerna); `hand` är sadelpunkten.
use crate::former::Form;
use crate::palett::p;
use crate::svg::{Slump, N};
use std::fmt::Write;
macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }

fn form(svg: String, w: f32, h: f32) -> Form { Form { svg, w, h, krona: None, hand: (0.0, 0.0), huvud: (0.0, -h * 0.85), hand_svg: None } }
/// mjuk sluten form genom punkter (kvadratiska kurvor mellan mittpunkterna)
fn mjuk(pts: &[(f32, f32)]) -> String {
    let n = pts.len();
    let mid = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let m0 = mid(pts[n - 1], pts[0]);
    let mut d = format!("M{} {}", N(m0.0), N(m0.1));
    for i in 0..n { let m = mid(pts[i], pts[(i + 1) % n]); w!(d, "Q{} {} {} {}", N(pts[i].0), N(pts[i].1), N(m.0), N(m.1)); }
    d.push('Z'); d
}

// ---------------- djur ----------------
#[derive(Clone, Copy)]
struct Djur {
    kropp: (f32, f32), ben: f32, benbredd: f32, hals: (f32, f32), huvud: (f32, f32), ora: f32, svans: f32,
    farg: &'static str, mork: &'static str, nos: &'static str,
    ull: bool, horn: u8, puckel: bool, man: Option<&'static str>, skagg: bool, lang_svans_tofs: bool,
}
const D: Djur = Djur { kropp: (60.0, 28.0), ben: 30.0, benbredd: 7.0, hals: (18.0, 50.0), huvud: (24.0, 13.0), ora: 9.0, svans: 16.0, farg: "brun", mork: "brun_mork", nos: "brun_mork", ull: false, horn: 0, puckel: false, man: None, skagg: false, lang_svans_tofs: false };

fn djur_typ(namn: &str) -> Option<Djur> {
    Some(match namn {
        "far" => Djur { kropp: (52.0, 30.0), ben: 20.0, benbredd: 6.0, hals: (8.0, 30.0), huvud: (17.0, 12.0), ora: 7.0, svans: 6.0, farg: "vit", mork: "gra_mork", nos: "gra_mork", ull: true, ..D },
        "lamm" => Djur { kropp: (40.0, 24.0), ben: 17.0, benbredd: 5.0, hals: (6.0, 30.0), huvud: (14.0, 10.0), ora: 6.0, svans: 5.0, farg: "vit", mork: "gra", nos: "gra", ull: true, ..D },
        "bagge" => Djur { kropp: (56.0, 32.0), ben: 21.0, benbredd: 6.0, hals: (8.0, 30.0), huvud: (18.0, 12.0), ora: 6.0, svans: 6.0, farg: "gra_ljus", mork: "gra_mork", nos: "gra_mork", ull: true, horn: 2, ..D },
        "get" => Djur { kropp: (50.0, 24.0), ben: 24.0, benbredd: 5.0, hals: (14.0, 55.0), huvud: (18.0, 10.0), ora: 8.0, svans: 7.0, farg: "brun_mork", mork: "mork", nos: "mork", horn: 1, skagg: true, ..D },
        "oxe" => Djur { kropp: (74.0, 36.0), ben: 26.0, benbredd: 10.0, hals: (10.0, 20.0), huvud: (24.0, 17.0), ora: 9.0, svans: 22.0, farg: "brun", mork: "brun_mork", nos: "rosa", horn: 1, lang_svans_tofs: true, ..D },
        "ko" => Djur { kropp: (70.0, 34.0), ben: 25.0, benbredd: 9.0, hals: (10.0, 20.0), huvud: (22.0, 15.0), ora: 9.0, svans: 22.0, farg: "brun_ljus", mork: "brun", nos: "rosa", horn: 1, lang_svans_tofs: true, ..D },
        "kalv" => Djur { kropp: (46.0, 24.0), ben: 22.0, benbredd: 7.0, hals: (8.0, 30.0), huvud: (17.0, 12.0), ora: 8.0, svans: 14.0, farg: "brun_ljus", mork: "brun", nos: "rosa", lang_svans_tofs: true, ..D },
        "asna" => Djur { kropp: (58.0, 28.0), ben: 30.0, benbredd: 7.0, hals: (18.0, 52.0), huvud: (24.0, 12.0), ora: 16.0, svans: 18.0, farg: "gra", mork: "gra_mork", nos: "gra_ljus", lang_svans_tofs: true, man: Some("gra_mork"), ..D },
        "hast" => Djur { kropp: (68.0, 30.0), ben: 40.0, benbredd: 8.0, hals: (26.0, 58.0), huvud: (28.0, 12.0), ora: 9.0, svans: 26.0, farg: "brun", mork: "brun_mork", nos: "brun_mork", man: Some("mork"), ..D },
        "kamel" => Djur { kropp: (66.0, 30.0), ben: 46.0, benbredd: 7.0, hals: (32.0, 35.0), huvud: (22.0, 11.0), ora: 6.0, svans: 12.0, farg: "sand", mork: "brun_ljus", nos: "brun", puckel: true, ..D },
        "lejon" => Djur { kropp: (64.0, 28.0), ben: 26.0, benbredd: 9.0, hals: (6.0, 30.0), huvud: (22.0, 18.0), ora: 6.0, svans: 34.0, farg: "orange_ljus", mork: "orange_mork", nos: "brun_mork", man: Some("orange_mork"), lang_svans_tofs: true, ..D },
        "hund" => Djur { kropp: (46.0, 20.0), ben: 22.0, benbredd: 6.0, hals: (10.0, 50.0), huvud: (20.0, 11.0), ora: 9.0, svans: 16.0, farg: "brun_ljus", mork: "brun", nos: "mork", ..D },
        "varg" => Djur { kropp: (52.0, 22.0), ben: 24.0, benbredd: 6.0, hals: (10.0, 40.0), huvud: (22.0, 11.0), ora: 10.0, svans: 22.0, farg: "gra", mork: "gra_mork", nos: "mork", ..D },
        "gris" => Djur { kropp: (56.0, 28.0), ben: 14.0, benbredd: 7.0, hals: (4.0, 10.0), huvud: (18.0, 15.0), ora: 8.0, svans: 6.0, farg: "rosa", mork: "rosa_ljus", nos: "rod_mork", ..D },
        "bjorn" => Djur { kropp: (66.0, 38.0), ben: 24.0, benbredd: 12.0, hals: (6.0, 20.0), huvud: (24.0, 18.0), ora: 6.0, svans: 4.0, farg: "brun_mork", mork: "mork", nos: "mork", ..D },
        _ => return None,
    })
}

fn djur(d: &Djur) -> Form {
    let mut s = String::new();
    let (kw, kh) = d.kropp;
    let topp = -(d.ben + kh);
    let mitt_y = -(d.ben + kh / 2.0);
    let (f, m) = (p(d.farg), p(d.mork));
    // bakre ben (mörkare, bakom kroppen)
    // ben: brett vid kroppen, smalt ner mot hoven, en liten knäböj framåt
    let ben = |s: &mut String, x: f32, farg: &str| {
        let (b0, b1) = (d.benbredd * 0.6, d.benbredd * 0.3);
        let kna = -d.ben * 0.45;
        w!(s, r#"<path d="M{} {}L{} {}L{} -3L{} -3L{} {}L{} {}Z" fill="{farg}"/>"#, N(x - b0), N(mitt_y), N(x - b1 - 1.0), N(kna), N(x - b1), N(x + b1), N(x + b1 + 0.5), N(kna), N(x + b0), N(mitt_y));
        w!(s, r#"<path d="M{} -3h{}v3h{}Z" fill="{}"/>"#, N(x - b1 - 0.5), N(b1 * 2.0 + 1.0), N(-(b1 * 2.0 + 1.0)), p("mork"));
    };
    ben(&mut s, -kw * 0.26, m); ben(&mut s, kw * 0.4, m);
    // svans
    let sv = (kw * 0.5, topp + kh * 0.2);
    w!(s, r#"<path d="M{} {}q{} {} {} {}" stroke="{m}" stroke-width="{}" fill="none" stroke-linecap="round"/>"#, N(sv.0 - 2.0), N(sv.1), N(d.svans * 0.5), N(d.svans * 0.2), N(d.svans * 0.35), N(d.svans * 0.9), N((d.benbredd * 0.45).max(2.5)));
    if d.lang_svans_tofs { w!(s, r#"<ellipse cx="{}" cy="{}" rx="3" ry="5" fill="{m}"/>"#, N(sv.0 - 2.0 + d.svans * 0.35), N(sv.1 + d.svans * 0.95)); }
    // hals och huvud (åt vänster)
    let a = d.hals.1.to_radians();
    let hals0 = (-kw * 0.38, topp + kh * 0.35);
    let hals1 = (hals0.0 - d.hals.0 * a.cos(), hals0.1 - d.hals.0 * a.sin());
    let hb = (kh * 0.55).max(d.benbredd * 1.4);
    // kropp
    let mut kropp = vec![(-kw * 0.5, mitt_y), (-kw * 0.45, topp), (kw * 0.45, topp), (kw * 0.52, mitt_y), (kw * 0.42, -d.ben + 2.0), (0.0, -d.ben + kh * 0.1), (-kw * 0.42, -d.ben + 2.0)];
    if d.puckel { kropp.insert(2, (kw * 0.0, topp - kh * 0.85)); }
    w!(s, r#"<path d="M{} {}L{} {}" stroke="{f}" stroke-width="{}" stroke-linecap="round"/>"#, N(hals0.0), N(hals0.1), N(hals1.0), N(hals1.1), N(hb));
    w!(s, r#"<path d="{}" fill="{f}"/>"#, mjuk(&kropp));
    // främre ben (ljusare, framför kroppen)
    ben(&mut s, -kw * 0.36, &f); ben(&mut s, kw * 0.3, &f);
    // man (häst, åsna, lejon)
    if let Some(mf) = d.man {
        if d.hals.0 > 10.0 { w!(s, r#"<path d="M{} {}L{} {}" stroke="{}" stroke-width="{}" stroke-linecap="round"/>"#, N(hals0.0 + 3.0), N(hals0.1 - hb * 0.45), N(hals1.0 + 3.0), N(hals1.1 - hb * 0.45), p(mf), N(hb * 0.35)); }
        else { w!(s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(hals1.0 + 2.0), N(hals1.1 + 2.0), N(d.huvud.1 * 1.15), p(mf)); }
    }
    // ull: tuvor över kroppen
    if d.ull { let mut r = Slump::ny("ull"); for i in 0..7 { let t = i as f32 / 6.0; w!(s, r#"<circle cx="{}" cy="{}" r="{}" fill="{f}"/>"#, N(-kw * 0.42 + t * kw * 0.86), N(topp + 3.0 + (i % 2) as f32 * kh * 0.25), N(kh * (0.32 + r.f() * 0.1))); } }
    // huvud: avlångt åt vänster, nos längst ut
    let (hx, hy) = (hals1.0 - d.huvud.0 * 0.3, hals1.1);
    w!(s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{f}"/>"#, N(hx), N(hy), N(d.huvud.0 / 2.0), N(d.huvud.1 / 2.0));
    w!(s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}"/>"#, N(hx - d.huvud.0 * 0.38), N(hy + d.huvud.1 * 0.12), N(d.huvud.0 * 0.16), N(d.huvud.1 * 0.34), p(d.nos));
    // öra, öga, horn, skägg
    let ora = (hx + d.huvud.0 * 0.22, hy - d.huvud.1 * 0.4);
    w!(s, r#"<path d="M{} {}q{} {} {} {}q{} {} {} {}Z" fill="{m}"/>"#, N(ora.0 - 2.5), N(ora.1), N(-1.0), N(-d.ora), N(4.0), N(-d.ora * 0.95), N(2.5), N(d.ora * 0.5), N(1.5), N(d.ora * 0.95));
    w!(s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N(hx - d.huvud.0 * 0.12), N(hy - d.huvud.1 * 0.12), N((d.huvud.1 * 0.12).max(1.4)), p("svart"));
    match d.horn {
        1 => { w!(s, r#"<path d="M{} {}q{} {} {} {}" stroke="{}" stroke-width="3" fill="none" stroke-linecap="round"/>"#, N(hx + d.huvud.0 * 0.05), N(hy - d.huvud.1 * 0.45), N(4.0), N(-d.huvud.1 * 0.6), N(9.0), N(-d.huvud.1 * 0.7), p("sand_ljus")); }
        2 => { w!(s, r#"<path d="M{} {}a5 5 0 1 1 4 7" stroke="{}" stroke-width="3.5" fill="none" stroke-linecap="round"/>"#, N(hx + d.huvud.0 * 0.12), N(hy - d.huvud.1 * 0.35), p("sand")); }
        _ => {}
    }
    if d.skagg { w!(s, r#"<path d="M{} {}l-2 7l4 -6Z" fill="{m}"/>"#, N(hx - d.huvud.0 * 0.3), N(hy + d.huvud.1 * 0.4)); }
    let (vanst, hoger) = (hx - d.huvud.0 / 2.0 - 2.0, kw * 0.5 + d.svans * 0.5);
    let h = -(hy - d.huvud.1 / 2.0 - d.ora - 2.0).min(topp - if d.puckel { kh * 0.85 } else { 0.0 });
    // ritningen centreras på x så att bredden stämmer
    let cx = (vanst + hoger) / 2.0;
    let svg = format!(r#"<g transform="translate({} 0)">{s}</g>"#, N(-cx));
    Form { svg, w: hoger - vanst, h, krona: None, hand: (-kw * 0.05 - cx, topp + 2.0), huvud: (hx - cx, hy), hand_svg: None }
}

// ---------------- föremål ----------------
fn eld(fro: &str) -> Form {
    let mut r = Slump::ny(fro);
    let mut s = String::new();
    w!(s, r#"<path d="M-26 0L22 -8M-22 -8L26 0" stroke="{}" stroke-width="7" stroke-linecap="round"/>"#, p("brun"));
    for (dx, hh, f) in [(-11.0, 34.0, "orange"), (10.0, 38.0, "orange"), (0.0, 54.0, "orange_mork")] { let hh = hh * (0.9 + r.f() * 0.2); w!(s, r#"<path d="M{} -4C{} {} {} {} {} {}C{} {} {} {} {} -4Z" fill="{}"/>"#, N(dx - 13.0), N(dx - 16.0), N(-hh * 0.45), N(dx - 4.0), N(-hh * 0.6), N(dx + 1.0), N(-hh), N(dx + 6.0), N(-hh * 0.6), N(dx + 16.0), N(-hh * 0.45), N(dx + 13.0), p(f)); }
    w!(s, r#"<path d="M-10 -4C-11 -18 -2 -22 0 -34C3 -22 11 -18 10 -4Z" fill="{}"/><path d="M-4 -4C-5 -11 0 -14 0 -20C2 -14 5 -11 4 -4Z" fill="{}"/>"#, p("gul"), p("gul_ljus"));
    form(s, 56.0, 56.0)
}
fn svard() -> Form {
    let s = format!(r#"<path d="M-3 -24V-92L0 -100L3 -92V-24Z" fill="{}"/><path d="M0 -26V-92" stroke="{}" stroke-width="1"/><rect x="-13" y="-26" width="26" height="5" rx="2" fill="{}"/><rect x="-2.5" y="-21" width="5" height="15" fill="{}"/><circle cx="0" cy="-5" r="4" fill="{}"/>"#, p("gra_ljus"), p("gra"), p("brun"), p("brun_mork"), p("gul"));
    let mut f = form(s, 26.0, 101.0); f.hand = (0.0, -13.0); f
}
fn spjut() -> Form { let s = format!(r#"<path d="M0 0V-150" stroke="{}" stroke-width="4" stroke-linecap="round"/><path d="M0 -172L5 -152L0 -148L-5 -152Z" fill="{}"/>"#, p("brun"), p("gra_ljus")); let mut f = form(s, 12.0, 172.0); f.hand = (0.0, -60.0); f }
fn bage() -> Form { let s = format!(r#"<path d="M4 -4Q-26 -45 4 -86" stroke="{}" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M4 -4V-86" stroke="{}" stroke-width="1.2"/><path d="M-20 -45H22M22 -45l-6 -4M22 -45l-6 4" stroke="{}" stroke-width="2" fill="none"/>"#, p("brun"), p("vit"), p("brun_mork")); form(s, 46.0, 90.0) }
fn skold() -> Form { let s = format!(r#"<ellipse cx="0" cy="-28" rx="22" ry="28" fill="{}"/><ellipse cx="0" cy="-28" rx="17" ry="23" fill="{}"/><circle cx="0" cy="-28" r="5" fill="{}"/>"#, p("gra"), p("brun"), p("gul")); form(s, 44.0, 56.0) }
fn stav() -> Form { let s = format!(r#"<path d="M0 0V-96C0 -110 -14 -110 -14 -100" stroke="{}" stroke-width="4.5" fill="none" stroke-linecap="round"/>"#, p("brun")); let mut f = form(s, 20.0, 110.0); f.hand = (0.0, -60.0); f }
fn brod() -> Form { let s = format!(r#"<ellipse cx="-12" cy="-9" rx="22" ry="9" fill="{a}"/><ellipse cx="13" cy="-11" rx="20" ry="9" fill="{b}"/><ellipse cx="0" cy="-19" rx="20" ry="8" fill="{a}"/><path d="M-8 -21l6 -3M2 -20l6 -3" stroke="{c}" stroke-width="1.6" stroke-linecap="round"/>"#, a = p("brun_ljus"), b = p("sand"), c = p("brun")); form(s, 70.0, 28.0) }
fn bagare() -> Form { let s = format!(r#"<path d="M-12 -40H12Q12 -20 3 -16V-5H9V0H-9V-5H-3V-16Q-12 -20 -12 -40Z" fill="{}"/><ellipse cx="0" cy="-40" rx="12" ry="3" fill="{}"/>"#, p("orange_mork"), p("rod_mork")); form(s, 26.0, 43.0) }
fn kruka(fro: &str) -> Form {
    let mut r = Slump::ny(fro); let k = p(*r_val(&mut r, &["brun_ljus", "orange_mork", "sand"]));
    let s = format!(r#"<path d="M-7 -58H7V-50Q20 -44 20 -26Q20 -6 0 0Q-20 -6 -20 -26Q-20 -44 -7 -50Z" fill="{k}"/><path d="M-7 -52Q-18 -50 -16 -38M7 -52Q18 -50 16 -38" stroke="{k}" stroke-width="3.5" fill="none"/><path d="M-16 -30H16" stroke="{}" stroke-width="2" opacity=".5"/>"#, p("brun"));
    form(s, 42.0, 58.0)
}
fn r_val<'a>(r: &mut Slump, l: &'a [&'a str]) -> &'a &'a str { &l[((r.f() * l.len() as f32) as usize).min(l.len() - 1)] }
fn oljelampa() -> Form { let s = format!(r#"<path d="M-16 -6Q-16 -14 0 -14Q12 -14 18 -10L22 -12L20 -6Q12 0 0 0Q-16 0 -16 -6Z" fill="{}"/><path d="M21 -12C18 -20 22 -24 24 -30C27 -22 28 -16 23 -12Z" fill="{}"/>"#, p("orange_mork"), p("gul")); form(s, 44.0, 30.0) }
fn talt(fro: &str) -> Form {
    let mut r = Slump::ny(fro); let duk = p(*r_val(&mut r, &["brun_mork", "mork", "brun"]));
    let s = format!(r#"<path d="M-70 0L-58 -44L-20 -58L20 -60L58 -46L70 0Z" fill="{duk}"/><path d="M-20 -58V0M20 -60V0" stroke="{}" stroke-width="2" opacity=".5"/><path d="M-12 0V-40H12V0Z" fill="{}"/><path d="M-58 -44V0M58 -46V0" stroke="{}" stroke-width="3"/>"#, p("svart"), p("mork"), p("brun_ljus"));
    form(s, 140.0, 60.0)
}
fn altare(fro: &str) -> Form {
    // av ohuggna stenar (2 Mos 20:25): staplade kantiga stenar
    let mut r = Slump::ny(fro);
    let mut s = String::new();
    for rad in 0..3 { let y = -(rad as f32) * 16.0; let n = 3 - (rad == 2) as usize; for k in 0..n { let x = -30.0 + k as f32 * (60.0 / n as f32) + (rad % 2) as f32 * 8.0; let (bw, bh) = (60.0 / n as f32 - 2.0, 16.0); let j = |r: &mut Slump| (r.f() - 0.5) * 3.0;
        let pts = [(x + j(&mut r), y), (x + j(&mut r), y - bh + j(&mut r)), (x + bw * 0.5, y - bh - 1.5), (x + bw + j(&mut r), y - bh + j(&mut r)), (x + bw, y)];
        let mut d = format!("M{} {}", N(pts[0].0), N(pts[0].1)); for q in &pts[1..] { w!(d, "L{} {}", N(q.0), N(q.1)); } d.push('Z');
        w!(s, r#"<path d="{d}" fill="{}" stroke="{}" stroke-width="1.5" stroke-linejoin="round"/>"#, p(if (rad + k) % 2 == 0 { "gra" } else { "gra_ljus" }), p("gra_mork")); } }
    form(s, 66.0, 50.0)
}
fn skriftrulle() -> Form { let s = format!(r#"<rect x="-24" y="-24" width="48" height="20" fill="{}"/><path d="M-18 -18H18M-18 -12H14" stroke="{}" stroke-width="1.5"/><rect x="-30" y="-27" width="8" height="26" rx="4" fill="{}"/><rect x="22" y="-27" width="8" height="26" rx="4" fill="{}"/>"#, p("sand_ljus"), p("brun_ljus"), p("sand"), p("sand")); form(s, 60.0, 28.0) }
fn stentavlor() -> Form { let s = format!(r#"<path d="M-34 0V-44A14 14 0 0 1 -6 -44V0Z" fill="{a}"/><path d="M-2 0V-44A14 14 0 0 1 26 -44V0Z" fill="{a}"/><path d="M-28 -40h16M-28 -32h16M-28 -24h16M-28 -16h16M4 -40h16M4 -32h16M4 -24h16M4 -16h16" stroke="{b}" stroke-width="2"/>"#, a = p("gra_ljus"), b = p("gra")); form(s, 62.0, 58.0) }
fn bord() -> Form { let s = format!(r#"<rect x="-46" y="-30" width="92" height="7" rx="2" fill="{}"/><path d="M-38 -23V0M38 -23V0" stroke="{}" stroke-width="6"/>"#, p("brun"), p("brun_mork")); form(s, 92.0, 30.0) }
fn sang() -> Form { let s = format!(r#"<rect x="-50" y="-16" width="100" height="10" rx="3" fill="{}"/><path d="M-46 -6V0M46 -6V0" stroke="{}" stroke-width="5"/><rect x="-46" y="-24" width="70" height="9" rx="4" fill="{}"/><ellipse cx="34" cy="-21" rx="12" ry="6" fill="{}"/>"#, p("brun"), p("brun_mork"), p("rod"), p("vit")); form(s, 100.0, 26.0) }
fn pall() -> Form { let s = format!(r#"<rect x="-18" y="-30" width="36" height="6" rx="2" fill="{}"/><path d="M-14 -24L-17 0M14 -24L17 0" stroke="{}" stroke-width="4"/>"#, p("brun"), p("brun_mork")); form(s, 36.0, 30.0) }
/// stenbänk (synagoga, stadsport): kalksten med skuggad framkant
fn stenbank() -> Form { let s = format!(r#"<rect x="-40" y="-16" width="80" height="16" fill="{}" stroke="{}" stroke-width="1.5"/><rect x="-42" y="-18" width="84" height="5" rx="1" fill="{}"/><rect x="-40" y="-13" width="80" height="4" fill="{}" opacity=".4"/>"#, p("gra_ljus"), p("gra"), p("vit"), p("gra")); form(s, 84.0, 18.0) }
/// lågt bord för måltid (man låg till bords på kuddar runt det)
fn lagbord() -> Form { let s = format!(r#"<ellipse cx="0" cy="-14" rx="40" ry="6" fill="{}" stroke="{}" stroke-width="1.5"/><path d="M-30 -12v12M30 -12v12M0 -10v10" stroke="{}" stroke-width="4"/><ellipse cx="-12" cy="-18" rx="7" ry="3" fill="{}"/><circle cx="12" cy="-19" r="4" fill="{}"/><ellipse cx="-42" cy="-3" rx="14" ry="4" fill="{}"/><ellipse cx="42" cy="-3" rx="14" ry="4" fill="{}"/>"#, p("brun"), p("brun_mork"), p("brun_mork"), p("sand_ljus"), p("rod_mork"), p("rod"), p("bla")); form(s, 110.0, 22.0) }
/// vävstol (kvinnor vävde tyg hemma): ram, varp och en påbörjad väv
fn vavstol() -> Form { let s = format!(r#"<path d="M-26 0V-90M26 0V-90M-30 -88H30M-28 -10H28" stroke="{}" stroke-width="4"/><g stroke="{}" stroke-width=".8" opacity=".7"><path d="M-20 -86V-12M-12 -86V-12M-4 -86V-12M4 -86V-12M12 -86V-12M20 -86V-12"/></g><rect x="-22" y="-40" width="44" height="28" fill="{}" opacity=".85"/><path d="M-22 -32H22M-22 -24H22" stroke="{}" stroke-width="1.5"/>"#, p("brun_mork"), p("sand"), p("rod_mork"), p("gul_mork")); form(s, 60.0, 92.0) }
/// vattenkruka på huvudet/vid brunnen: hög amfora med två handtag
fn amfora() -> Form { let s = format!(r#"<path d="M-6 -46h12l-2 6q14 8 10 24q-3 14 -14 16h0q-11 -2 -14 -16q-4 -16 10 -24z" fill="{}" stroke="{}" stroke-width="1.5"/><path d="M-6 -40q-8 0 -8 10M6 -40q8 0 8 10" stroke="{}" stroke-width="2.5" fill="none"/><path d="M-10 -24h20" stroke="{}" stroke-width="1.5" opacity=".6"/>"#, p("orange_mork"), p("brun_mork"), p("orange_mork"), p("brun")); form(s, 32.0, 46.0) }
fn bat(stor: bool) -> Form {
    let (b, h) = if stor { (180.0, 26.0) } else { (130.0, 20.0) };
    let mut s = format!(r#"<path d="M{} {}H{}L{} 0H{}Z" fill="{}"/><path d="M{} {}H{}" stroke="{}" stroke-width="2"/>"#, N(-b / 2.0), N(-h), N(b / 2.0), N(b * 0.38), N(-b * 0.38), p("brun"), N(-b * 0.46), N(-h * 0.45), N(b * 0.46), p("brun_mork"));
    let mast = if stor { 120.0 } else { 80.0 };
    w!(s, r#"<path d="M0 {}V{}" stroke="{}" stroke-width="4"/>"#, N(-h), N(-h - mast), p("brun_mork"));
    if stor { w!(s, r#"<path d="M-42 {}Q0 {} 42 {}V{}Q0 {} -42 {}Z" fill="{}"/>"#, N(-h - mast + 8.0), N(-h - mast + 2.0), N(-h - mast + 8.0), N(-h - 30.0), N(-h - 24.0), N(-h - 30.0), p("sand_ljus")); }
    else { w!(s, r#"<path d="M2 {}L44 {}L2 {}Z" fill="{}"/>"#, N(-h - mast + 4.0), N(-h - 12.0), N(-h - 12.0), p("sand_ljus")); }
    form(s, b, h + mast)
}
fn arkbat() -> Form {
    // Noaks ark (1 Mos 6): långt träskepp med hus ovanpå och fönster
    let s = format!(r#"<path d="M-120 -36H120L100 0H-100Z" fill="{}"/><path d="M-110 -18H110" stroke="{}" stroke-width="2"/><rect x="-70" y="-70" width="140" height="34" fill="{}"/><path d="M-80 -70L0 -92L80 -70Z" fill="{}"/><rect x="-60" y="-62" width="120" height="8" fill="{}"/>"#, p("brun"), p("brun_mork"), p("brun_ljus"), p("brun_mork"), p("mork"));
    let mut f = form(s, 240.0, 92.0); f.hand = (60.0, -37.0); f
}
fn forbundsark() -> Form {
    // förgylld kista med nådastol och två keruber med utbredda vingar, bärstänger (2 Mos 25)
    let (g, gm) = (p("gul"), p("gul_mork"));
    let s = format!(r#"<path d="M-56 -14H56" stroke="{}" stroke-width="4"/><rect x="-40" y="-40" width="80" height="34" fill="{g}"/><path d="M-40 -32H40M-40 -12H40" stroke="{gm}" stroke-width="2"/><rect x="-44" y="-44" width="88" height="5" fill="{gm}"/><path d="M-30 -44C-34 -60 -26 -70 -8 -76L-4 -50Z" fill="{g}"/><path d="M30 -44C34 -60 26 -70 8 -76L4 -50Z" fill="{g}"/><circle cx="-26" cy="-50" r="5" fill="{gm}"/><circle cx="26" cy="-50" r="5" fill="{gm}"/><path d="M-40 -6V0M40 -6V0" stroke="{gm}" stroke-width="5"/>"#, p("brun"));
    form(s, 112.0, 78.0)
}
fn horn() -> Form { let s = format!(r#"<path d="M-28 -6Q0 -2 18 -18Q24 -26 30 -28L32 -22Q26 -16 22 -8Q4 6 -28 0Z" fill="{}"/><path d="M-28 -6V0" stroke="{}" stroke-width="3"/>"#, p("sand"), p("brun")); form(s, 62.0, 30.0) }
fn harpa() -> Form { let s = format!(r#"<path d="M-16 0Q-24 -40 -14 -56M16 0Q24 -40 14 -56M-18 -52H18" stroke="{}" stroke-width="5" fill="none" stroke-linecap="round"/><path d="M-16 0H16" stroke="{}" stroke-width="6"/><path d="M-9 -2V-50M-3 -2V-50M3 -2V-50M9 -2V-50" stroke="{}" stroke-width="1"/>"#, p("brun"), p("brun_mork"), p("gul_ljus")); form(s, 44.0, 58.0) }
fn kors() -> Form { let s = format!(r#"<rect x="-7" y="-230" width="14" height="230" fill="{}"/><rect x="-60" y="-190" width="120" height="13" fill="{}"/>"#, p("brun"), p("brun")); form(s, 120.0, 230.0) }
fn grav() -> Form {
    // klippgrav med en rund sten framför öppningen
    let s = format!(r#"<path d="M-100 0V-80Q-90 -130 -20 -136Q70 -138 100 -90V0Z" fill="{}"/><path d="M-50 0V-50Q-50 -76 -20 -76Q10 -76 10 -50V0Z" fill="{}"/><circle cx="46" cy="-40" r="40" fill="{}"/><circle cx="46" cy="-40" r="28" fill="none" stroke="{}" stroke-width="3"/>"#, p("gra"), p("mork"), p("gra_ljus"), p("gra"));
    form(s, 200.0, 136.0)
}
fn brunn() -> Form { let s = format!(r#"<rect x="-36" y="-34" width="72" height="34" fill="{}"/><path d="M-36 -24H36M-36 -12H36M-12 -34V-24M14 -24V-12M-20 -12V0M8 -12V0" stroke="{}" stroke-width="1.5"/><ellipse cx="0" cy="-34" rx="36" ry="7" fill="{}"/><ellipse cx="0" cy="-34" rx="28" ry="4.5" fill="{}"/>"#, p("gra"), p("gra_mork"), p("gra_ljus"), p("mork")); form(s, 72.0, 42.0) }
fn tron() -> Form { let s = format!(r#"<rect x="-30" y="-110" width="60" height="70" rx="6" fill="{g}"/><rect x="-36" y="-44" width="72" height="12" fill="{gm}"/><path d="M-30 -32V0M30 -32V0" stroke="{gm}" stroke-width="7"/><rect x="-22" y="-100" width="44" height="54" rx="4" fill="{}"/>"#, p("rod"), g = p("gul"), gm = p("gul_mork")); form(s, 72.0, 110.0) }
fn stadsport() -> Form { let s = format!(r#"<rect x="-80" y="-140" width="160" height="140" fill="{}"/><path d="M-80 -140v-10h12v10h14v-10h12v10h14v-10h12v10h14v-10h12v10h14v-10h12v10h14v-10h12v10h14v-10h12v10Z" fill="{}"/><path d="M-34 0V-70A34 34 0 0 1 34 -70V0Z" fill="{}"/><path d="M0 0V-104M-34 -40H34" stroke="{}" stroke-width="2"/>"#, p("sand"), p("sand"), p("brun"), p("brun_mork")); form(s, 160.0, 150.0) }
fn mur() -> Form { let mut s = format!(r#"<rect x="-110" y="-80" width="220" height="80" fill="{}"/>"#, p("sand")); for r in 0..4 { let y = -20.0 * (r as f32 + 1.0); w!(s, r#"<path d="M-110 {}H110" stroke="{}" stroke-width="1.5"/>"#, N(y + 20.0), p("brun_ljus")); let mut x = -110.0 + (r % 2) as f32 * 18.0; while x < 110.0 { w!(s, r#"<path d="M{} {}v20" stroke="{}" stroke-width="1.5"/>"#, N(x), N(y), p("brun_ljus")); x += 36.0; } } form(s, 220.0, 80.0) }
fn mynt(silver: bool) -> Form { let c = if silver { (p("gra_ljus"), p("gra")) } else { (p("gul"), p("gul_mork")) }; let mut s = String::new(); for (x, y) in [(-10.0, -4.0), (8.0, -4.0), (-1.0, -9.0), (12.0, -10.0)] { w!(s, r#"<ellipse cx="{x}" cy="{y}" rx="9" ry="4" fill="{}" stroke="{}" stroke-width="1.5"/>"#, c.0, c.1); } form(s, 40.0, 14.0) }
fn pung() -> Form { let s = format!(r#"<path d="M-6 -30Q-20 -26 -20 -12Q-20 0 0 0Q20 0 20 -12Q20 -26 6 -30Z" fill="{}"/><path d="M-8 -28L8 -28" stroke="{}" stroke-width="3"/><path d="M-6 -30L-10 -36M6 -30L10 -36" stroke="{}" stroke-width="2"/>"#, p("brun_ljus"), p("brun_mork"), p("brun_mork")); form(s, 40.0, 36.0) }
fn kare() -> Form { let mut s = String::new(); for (i, dx) in [-8.0f32, -3.0, 2.0, 7.0, 0.0].iter().enumerate() { w!(s, r#"<path d="M0 0L{} -46" stroke="{}" stroke-width="2.5"/><ellipse cx="{}" cy="-50" rx="3.5" ry="8" fill="{}"/>"#, N(*dx * 2.0), p("gul_mork"), N(*dx * 2.0), p(if i % 2 == 0 { "gul" } else { "gul_mork" })); } w!(s, r#"<path d="M-7 -20H7" stroke="{}" stroke-width="4"/>"#, p("brun")); form(s, 40.0, 58.0) }
fn fisk(fro: &str) -> Form { let mut r = Slump::ny(fro); let f = p(*r_val(&mut r, &["gra", "gra_ljus", "bla_ljus"])); let s = format!(r#"<path d="M-20 -8Q-6 -20 12 -8Q-6 4 -20 -8Z" fill="{f}"/><path d="M10 -8L22 -16V0Z" fill="{f}"/><circle cx="-13" cy="-10" r="1.6" fill="{}"/>"#, p("svart")); form(s, 42.0, 16.0) }
fn fagel(farg: &str, fro: &str) -> Form {
    // sittande fågel åt vänster; duvan vit, korpen svart
    let _ = fro;
    let s = format!(r#"<path d="M-8 -14Q-4 -24 8 -20Q20 -16 26 -10L30 -6L18 -6Q10 0 0 -2Q-10 -4 -8 -14Z" fill="{f}"/><circle cx="-8" cy="-18" r="6" fill="{f}"/><path d="M-14 -18L-20 -16L-14 -15Z" fill="{}"/><circle cx="-9" cy="-19.5" r="1.2" fill="{}"/><path d="M2 -16Q12 -20 20 -10" stroke="{}" stroke-width="1.5" fill="none" opacity=".4"/><path d="M0 -2V2M6 -2V2" stroke="{}" stroke-width="1.6"/>"#, p("orange"), p("svart"), p("mork"), p("orange_mork"), f = p(farg));
    form(s, 50.0, 26.0)
}
fn angel(fro: &str, vingar: bool) -> Form {
    // ängel: som Bibeln beskriver dem för människor – en man i skinande vita kläder; kerub: med vingar
    let mods = crate::manus::figur_mods("man, vit tunika, vit mantel, barhuvad");
    let f = crate::figur::figur(&format!("ängel{fro}"), &crate::manus::Mods { biblisk: true, ..mods }, "sta", "neutral");
    // skinande: några små glimtar runt gestalten (ett sken skulle få kontur och se ut som en kapsel)
    let mut s = String::new();
    for (x, y, r) in [(-24.0, 0.78, 5.0), (22.0, 0.62, 4.0), (-20.0, 0.35, 3.5), (26.0, 0.95, 3.0)] { let (cx, cy) = (x, -f.h * y); w!(s, r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(cx), N(cy - r * 1.8), N(cx + r * 0.5), N(cy), N(cx), N(cy + r * 1.8), N(cx - r * 0.5), N(cy), p("gul")); w!(s, r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{}"/>"#, N(cx - r * 1.8), N(cy), N(cx), N(cy - r * 0.5), N(cx + r * 1.8), N(cy), N(cx), N(cy + r * 0.5), p("gul")); }
    if vingar { let (v, vm) = (p("vit"), p("gra_ljus")); w!(s, r#"<path d="M-4 {}C-40 {} -46 {} -30 {}C-26 {} -14 {} -4 {}Z" fill="{v}"/><path d="M4 {}C40 {} 46 {} 30 {}C26 {} 14 {} 4 {}Z" fill="{v}"/><path d="M-30 {}L-10 {}M30 {}L10 {}" stroke="{vm}" stroke-width="1.5"/>"#,
        N(-f.h * 0.72), N(-f.h * 0.95), N(-f.h * 0.6), N(-f.h * 0.38), N(-f.h * 0.42), N(-f.h * 0.5), N(-f.h * 0.55),
        N(-f.h * 0.72), N(-f.h * 0.95), N(-f.h * 0.6), N(-f.h * 0.38), N(-f.h * 0.42), N(-f.h * 0.5), N(-f.h * 0.55),
        N(-f.h * 0.5), N(-f.h * 0.66), N(-f.h * 0.5), N(-f.h * 0.66)); }
    s.push_str(&f.svg);
    Form { svg: s, w: if vingar { 92.0 } else { f.w * 1.3 }, h: f.h, krona: None, hand: f.hand, huvud: f.huvud, hand_svg: f.hand_svg }
}

fn krubba() -> Form {
    // trätråg med hö, ett lindat barn i (Luk 2:7)
    let s = format!(r#"<path d="M-34 -36H34L26 -14H-26Z" fill="{}"/><path d="M-26 -14L-32 0M26 -14L32 0M-20 -14L-14 0M20 -14L14 0" stroke="{}" stroke-width="4"/><path d="M-32 -36Q-20 -44 -8 -38Q4 -46 16 -38Q26 -44 32 -36Z" fill="{}"/><ellipse cx="2" cy="-42" rx="14" ry="6" fill="{}"/><circle cx="-10" cy="-43" r="5" fill="{}"/>"#, p("brun"), p("brun_mork"), p("gul"), p("vit"), p("brun_ljus"));
    form(s, 68.0, 48.0)
}

// ---------------- omgång 2: tempel, natur, arbete, lidande ----------------
fn ljusstake() -> Form {
    // sjuarmad ljusstake av guld (2 Mos 25:31–37)
    let g = p("gul"); let gm = p("gul_mork");
    let mut s = format!(r#"<path d="M0 -8V-70" stroke="{g}" stroke-width="5"/><path d="M-16 0H16L8 -8H-8Z" fill="{gm}"/>"#);
    for k in 1..=3 { let r = k as f32 * 11.0; w!(s, r#"<path d="M{} -70V-{}A{} {} 0 0 0 {} -{}V-70" stroke="{g}" stroke-width="4" fill="none"/>"#, N(-r), N(70.0 - r * 0.0 - 10.0 + 10.0), N(r), N(r * 0.8), N(r), N(70.0 - 10.0 + 10.0)); }
    for k in -3..=3 { let x = k as f32 * 11.0; w!(s, r#"<path d="M{} -72C{} -78 {} -80 {} -86C{} -80 {} -78 {} -72Z" fill="{}"/>"#, N(x - 3.0), N(x - 3.0), N(x - 1.0), N(x), N(x + 1.0), N(x + 3.0), N(x + 3.0), p("orange")); }
    form(s, 72.0, 86.0)
}
fn rokelsealtare() -> Form { let s = format!(r#"<rect x="-14" y="-44" width="28" height="44" fill="{}"/><rect x="-17" y="-48" width="34" height="5" fill="{}"/><path d="M-4 -50Q-8 -58 -2 -64Q4 -70 0 -78M4 -52Q8 -60 4 -66" stroke="{}" stroke-width="2" fill="none" opacity=".6"/>"#, p("gul"), p("gul_mork"), p("gra_ljus")); form(s, 34.0, 78.0) }
fn tvattfat() -> Form { let s = format!(r#"<path d="M-40 -34Q0 -10 40 -34Z" fill="{}"/><ellipse cx="0" cy="-34" rx="40" ry="7" fill="{}"/><path d="M-12 -24L-16 0H16L12 -24Z" fill="{}"/>"#, p("orange_mork"), p("bla_ljus"), p("orange_mork")); form(s, 80.0, 41.0) }
fn krona_spira(spira: bool) -> Form {
    if spira { let s = format!(r#"<path d="M0 0V-70" stroke="{}" stroke-width="4"/><circle cx="0" cy="-74" r="6" fill="{}"/>"#, p("gul_mork"), p("gul")); return form(s, 14.0, 80.0); }
    let s = format!(r#"<path d="M-16 0V-14L-9 -6L-3 -18L3 -6L9 -18L16 -6V0Z" fill="{}"/><circle cx="-3" cy="-18" r="2.2" fill="{}"/><circle cx="9" cy="-18" r="2.2" fill="{}"/>"#, p("gul"), p("rod"), p("bla")); form(s, 32.0, 21.0)
}
fn stege() -> Form { let mut s = format!(r#"<path d="M-14 0L-8 -220M14 0L20 -220" stroke="{}" stroke-width="5"/>"#, p("brun")); for k in 1..12 { let y = -(k as f32) * 18.0; w!(s, r#"<path d="M{} {}H{}" stroke="{}" stroke-width="4"/>"#, N(-14.0 + k as f32 * 0.5), N(y), N(14.0 + k as f32 * 0.5), p("brun")); } form(s, 40.0, 222.0) }
fn babels_torn() -> Form {
    // tegeltorn i avsatser (1 Mos 11:3–4)
    let mut s = String::new();
    for k in 0..6 { let b = 120.0 - k as f32 * 18.0; let y = -(k as f32) * 34.0; w!(s, r#"<rect x="{}" y="{}" width="{}" height="34" fill="{}"/><path d="M{} {}h{}" stroke="{}" stroke-width="2"/>"#, N(-b / 2.0), N(y - 34.0), N(b), p(if k % 2 == 0 { "brun_ljus" } else { "sand" }), N(-b / 2.0), N(y - 17.0), N(b), p("brun")); }
    form(s, 120.0, 204.0)
}
fn brinnande_buske() -> Form {
    // busken brann men förtärdes inte (2 Mos 3:2)
    let mut s = format!(r#"<g fill="{}"><circle cx="-18" cy="-20" r="16"/><circle cx="0" cy="-30" r="19"/><circle cx="18" cy="-20" r="16"/><rect x="-30" y="-18" width="60" height="18" rx="8"/></g>"#, p("gron_mork"));
    for (dx, hh) in [(-18.0, 44.0), (0.0, 62.0), (18.0, 46.0)] { w!(s, r#"<path d="M{} -20C{} {} {} {} {} -{}C{} {} {} {} {} -20Z" fill="{}" opacity=".9"/><path d="M{} -22C{} {} {} {} {} -{}C{} {} {} {} {} -22Z" fill="{}"/>"#, N(dx - 9.0), N(dx - 12.0), N(-hh * 0.6), N(dx - 3.0), N(-hh * 0.75), N(dx), N(hh), N(dx + 3.0), N(-hh * 0.75), N(dx + 12.0), N(-hh * 0.6), N(dx + 9.0), p("orange"), N(dx - 4.0), N(dx - 6.0), N(-hh * 0.55), N(dx - 1.0), N(-hh * 0.6), N(dx), N(hh * 0.75), N(dx + 1.0), N(-hh * 0.6), N(dx + 6.0), N(-hh * 0.55), N(dx + 4.0), p("gul")); }
    form(s, 66.0, 62.0)
}
fn pelare_moln(eld: bool) -> Form {
    // molnstoden om dagen, eldstoden om natten (2 Mos 13:21) – moln och eld, ingen gestalt
    let mut s = String::new(); let mut r = Slump::ny(if eld { "eldstod" } else { "molnstod" });
    let (a, b) = if eld { (p("orange"), p("gul")) } else { (p("gra_ljus"), p("vit")) };
    for k in 0..9 { let y = -(k as f32) * 26.0 - 14.0; let rr = 22.0 + r.f() * 8.0; w!(s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}"/>"#, N((r.f() - 0.5) * 14.0), N(y), N(rr), if k % 2 == 0 { &a } else { &b }); }
    form(s, 60.0, 250.0)
}
fn regnbage() -> Form { let mut s = String::new(); for (i, c) in ["rod", "orange", "gul", "gron", "bla", "lila"].iter().enumerate() { let r = 120.0 - i as f32 * 8.0; w!(s, r#"<path d="M{} 0A{} {} 0 0 1 {} 0" stroke="{}" stroke-width="8" fill="none"/>"#, N(-r), N(r), N(r), N(r), p(c)); } form(s, 248.0, 124.0) }
fn natet() -> Form { let mut s = format!(r#"<path d="M-40 0Q-36 -26 -10 -30Q20 -34 40 -10L40 0Z" fill="{}" opacity=".5"/>"#, p("sand")); for k in 0..7 { let x = -36.0 + k as f32 * 12.0; w!(s, r#"<path d="M{} 0L{} -28M{} 0L{} -28" stroke="{}" stroke-width="1.2"/>"#, N(x), N(x + 10.0), N(x + 10.0), N(x), p("brun")); } w!(s, r#"<circle cx="-30" cy="-4" r="4" fill="{}"/><circle cx="26" cy="-6" r="4" fill="{}"/>"#, p("gra_ljus"), p("gra_ljus")); form(s, 80.0, 34.0) }
fn druvor() -> Form { let mut s = format!(r#"<path d="M0 -40V-30" stroke="{}" stroke-width="2.5"/><path d="M0 -38Q14 -48 20 -38Q10 -36 0 -38Z" fill="{}"/>"#, p("brun"), p("gron")); for (x, y) in [(-6.0, -26.0), (0.0, -26.0), (6.0, -26.0), (-3.0, -19.0), (3.0, -19.0), (-6.0, -12.5), (0.0, -12.5), (6.0, -12.5), (-3.0, -6.0), (3.0, -6.0), (0.0, 0.0)] { w!(s, r#"<circle cx="{x}" cy="{}" r="3.6" fill="{}"/>"#, N(y - 4.0), p("lila")); } form(s, 30.0, 48.0) }
fn tradform(typ: &str, fro: &str) -> Form {
    let mut r = Slump::ny(fro); let mut s = String::new();
    match typ {
        "oliv" => { w!(s, r#"<path d="M-6 0Q-10 -30 0 -50Q4 -30 6 0Z" fill="{}"/>"#, p("brun")); for k in 0..9 { let a = k as f32 / 9.0 * std::f32::consts::TAU; w!(s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}"/>"#, N(a.cos() * 22.0 + (r.f() - 0.5) * 6.0), N(-66.0 + a.sin() * 12.0), N(16.0 + r.f() * 6.0), N(10.0), p(if k % 2 == 0 { "oliv" } else { "gron_mork" })); } form(s, 100.0, 92.0) }
        "fikon" => { w!(s, r#"<path d="M-5 0Q-6 -30 0 -46Q6 -30 5 0Z" fill="{}"/>"#, p("gra")); w!(s, r#"<ellipse cx="0" cy="-62" rx="34" ry="20" fill="{}"/>"#, p("gron_mork"));
            for k in 0..12 { let a = k as f32 / 12.0 * std::f32::consts::TAU; let (x, y) = (a.cos() * 30.0 + (r.f() - 0.5) * 4.0, -62.0 + a.sin() * 17.0); w!(s, r#"<path d="M{} {}l-10 -6l6 -8l4 6l4 -6l6 8Z" fill="{}"/>"#, N(x), N(y + 6.0), p("gron")); } form(s, 90.0, 86.0) }
        _ => { w!(s, r#"<path d="M-4 0Q-2 -60 2 -120L6 -120Q4 -60 4 0Z" fill="{}"/>"#, p("brun_ljus")); for k in 0..7 { let a = -0.2 + k as f32 * 0.5; w!(s, r#"<path d="M3 -122Q{} {} {} {}" stroke="{}" stroke-width="6" fill="none" stroke-linecap="round"/>"#, N(3.0 + a.cos() * 30.0), N(-140.0 + a.sin().abs() * 10.0), N(3.0 + a.cos() * 50.0), N(-110.0 + (k % 3) as f32 * 6.0), p("gron")); } form(s, 110.0, 142.0) }
    }
}
fn palmkvist() -> Form { let mut s = format!(r#"<path d="M0 0Q4 -30 10 -70" stroke="{}" stroke-width="2.5" fill="none"/>"#, p("gron_mork")); for k in 1..10 { let t = k as f32 / 10.0; let (x, y) = (t * 10.0, -t * 70.0); w!(s, r#"<path d="M{} {}l-12 -4M{} {}l12 -6" stroke="{}" stroke-width="2.5"/>"#, N(x), N(y), N(x), N(y), p("gron")); } form(s, 34.0, 72.0) }
fn skara() -> Form { let s = format!(r#"<path d="M0 0V-24" stroke="{}" stroke-width="5"/><path d="M0 -24C-2 -44 22 -52 34 -38C20 -44 6 -38 4 -24Z" fill="{}"/>"#, p("brun"), p("gra_ljus")); let mut f = form(s, 40.0, 50.0); f.hand = (0.0, -10.0); f }
fn plog_ok() -> Form { let s = format!(r#"<path d="M-40 -20L30 -6L36 0L24 0L20 -6" stroke="{}" stroke-width="5" fill="none"/><path d="M20 -6L10 -36" stroke="{}" stroke-width="4"/><path d="M-56 -26Q-40 -36 -24 -26" stroke="{}" stroke-width="5" fill="none"/>"#, p("brun"), p("brun_mork"), p("brun_mork")); form(s, 92.0, 36.0) }
fn yxa() -> Form { let s = format!(r#"<path d="M0 0V-60" stroke="{}" stroke-width="4"/><path d="M0 -60L16 -66V-44L0 -50Z" fill="{}"/>"#, p("brun"), p("gra")); let mut f = form(s, 20.0, 66.0); f.hand = (0.0, -12.0); f }
fn kvarnsten() -> Form { let s = format!(r#"<ellipse cx="0" cy="-10" rx="30" ry="10" fill="{}"/><rect x="-30" y="-22" width="60" height="12" fill="{}"/><ellipse cx="0" cy="-22" rx="30" ry="10" fill="{}"/><circle cx="0" cy="-22" r="4" fill="{}"/>"#, p("gra"), p("gra"), p("gra_ljus"), p("mork")); form(s, 60.0, 32.0) }
fn korg() -> Form { let mut s = format!(r#"<path d="M-26 -30L-20 0H20L26 -30Z" fill="{}"/><path d="M-22 -30Q0 -50 22 -30" stroke="{}" stroke-width="3" fill="none"/>"#, p("brun_ljus"), p("brun")); for k in 0..3 { w!(s, r#"<path d="M-24 {}H24" stroke="{}" stroke-width="1.5"/>"#, N(-24.0 + k as f32 * 9.0), p("brun")); } form(s, 52.0, 42.0) }
fn sack() -> Form { let s = format!(r#"<path d="M-6 -40Q-24 -30 -22 -10Q-20 0 0 0Q20 0 22 -10Q24 -30 6 -40Z" fill="{}"/><path d="M-8 -38L8 -38" stroke="{}" stroke-width="3"/>"#, p("sand"), p("brun")); form(s, 46.0, 42.0) }
fn tamburin() -> Form { let s = format!(r#"<ellipse cx="0" cy="-16" rx="16" ry="16" fill="{}"/><ellipse cx="0" cy="-16" rx="11" ry="11" fill="{}"/><circle cx="-12" cy="-26" r="3" fill="{}"/><circle cx="12" cy="-6" r="3" fill="{}"/>"#, p("brun"), p("sand_ljus"), p("gul"), p("gul")); form(s, 32.0, 32.0) }
fn cymbaler() -> Form { let s = format!(r#"<ellipse cx="-12" cy="-12" rx="12" ry="5" fill="{}"/><ellipse cx="12" cy="-16" rx="12" ry="5" fill="{}"/>"#, p("gul"), p("gul_mork")); form(s, 48.0, 22.0) }
fn tornekrona() -> Form { let mut s = format!(r#"<ellipse cx="0" cy="-8" rx="18" ry="7" fill="none" stroke="{}" stroke-width="4"/>"#, p("brun")); for k in 0..10 { let a = k as f32 / 10.0 * std::f32::consts::TAU; let (x, y) = (a.cos() * 18.0, -8.0 + a.sin() * 7.0); w!(s, r#"<path d="M{} {}l{} -6" stroke="{}" stroke-width="1.6"/>"#, N(x), N(y), N(a.cos() * 4.0), p("brun_mork")); } form(s, 40.0, 18.0) }
fn spikar() -> Form { let mut s = String::new(); for (x, r) in [(-8.0, -10.0), (0.0, 0.0), (8.0, 12.0)] { w!(s, r#"<g transform="translate({x} 0) rotate({r})"><path d="M0 0V-26" stroke="{}" stroke-width="2.5"/><rect x="-4" y="-28" width="8" height="3" fill="{}"/></g>"#, p("gra"), p("gra_mork")); } form(s, 30.0, 30.0) }
fn kedjor() -> Form { let mut s = String::new(); for k in 0..6 { w!(s, r#"<ellipse cx="{}" cy="-6" rx="6" ry="4" fill="none" stroke="{}" stroke-width="2.5"/>"#, N(-25.0 + k as f32 * 10.0), p("gra")); } form(s, 62.0, 12.0) }
fn vag() -> Form { let s = format!(r#"<path d="M0 0V-50M-26 -46H26" stroke="{}" stroke-width="3"/><path d="M-26 -46L-34 -28H-18ZM26 -46L18 -28H34Z" fill="none" stroke="{}" stroke-width="1.5"/><path d="M-36 -28Q-26 -20 -16 -28ZM16 -28Q26 -20 36 -28Z" fill="{}"/><path d="M-10 0H10" stroke="{}" stroke-width="5"/>"#, p("brun_mork"), p("brun_mork"), p("gul_mork"), p("brun_mork")); form(s, 72.0, 50.0) }

/// Bibliska former per namn (namnen kommer från design/bibelord.rs)
pub fn form_for(namn: &str, fro: &str) -> Option<Form> {
    if let Some(d) = djur_typ(namn) { return Some(djur(&d)); }
    Some(match namn {
        "eld" => eld(fro), "svard" => svard(), "spjut" => spjut(), "bage" => bage(), "skold" => skold(), "stav" => stav(),
        "brod" => brod(), "bagare" => bagare(), "kruka" => kruka(fro), "oljelampa" => oljelampa(), "talt" => talt(fro), "altare" => altare(fro),
        "skriftrulle" => skriftrulle(), "stentavlor" => stentavlor(), "bord" => bord(), "sang" => sang(), "pall" => pall(), "stenbank" => stenbank(), "lagbord" => lagbord(), "vavstol" => vavstol(), "amfora" => amfora(),
        "bat" => bat(false), "skepp" => bat(true), "arkbat" => arkbat(), "forbundsark" => forbundsark(), "horn" => horn(), "harpa" => harpa(),
        "kors" => kors(), "grav" => grav(), "brunn" => brunn(), "tron" => tron(), "stadsport" => stadsport(), "mur" => mur(),
        "krubba" => krubba(), "ljusstake" => ljusstake(), "rokelsealtare" => rokelsealtare(), "tvattfat" => tvattfat(), "krona" => krona_spira(false), "spira" => krona_spira(true),
        "stege" => stege(), "babel" => babels_torn(), "brinnande_buske" => brinnande_buske(), "molnstod" => pelare_moln(false), "eldstod" => pelare_moln(true), "regnbage" => regnbage(),
        "nat" => natet(), "druvor" => druvor(), "olivtrad" => tradform("oliv", fro), "fikontrad" => tradform("fikon", fro), "palm" => tradform("palm", fro), "palmkvist" => palmkvist(),
        "skara" => skara(), "plog" => plog_ok(), "yxa" => yxa(), "kvarnsten" => kvarnsten(), "korg" => korg(), "sack" => sack(), "tamburin" => tamburin(), "cymbaler" => cymbaler(),
        "tornekrona" => tornekrona(), "spikar" => spikar(), "kedjor" => kedjor(), "vag" => vag(), "guldmynt" => mynt(false), "silvermynt" => mynt(true), "pung" => pung(), "kare" => kare(), "fisk" => fisk(fro),
        "duva" => fagel("vit", fro), "korp" => fagel("svart", fro), "sparv" => fagel("brun_ljus", fro),
        "angel" => angel(fro, false), "kerub" => angel(fro, true),
        _ => return None,
    })
}
/// alla namn (för galleri och kontroller)
pub const NAMN: &[&str] = &["stenbank", "lagbord", "vavstol", "amfora", "far", "lamm", "bagge", "get", "oxe", "ko", "kalv", "asna", "hast", "kamel", "lejon", "hund", "varg", "gris", "bjorn",
    "eld", "svard", "spjut", "bage", "skold", "stav", "brod", "bagare", "kruka", "oljelampa", "talt", "altare", "skriftrulle", "stentavlor", "bord", "sang", "pall",
    "bat", "skepp", "arkbat", "forbundsark", "horn", "harpa", "kors", "grav", "brunn", "tron", "stadsport", "mur", "guldmynt", "silvermynt", "pung", "kare", "fisk",
    "duva", "korp", "sparv", "angel", "kerub"];
