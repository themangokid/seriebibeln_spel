//! Egna former i husstilen: platta palettfärger, få punkter.
//! Lokalt koordinatsystem: fotpunkt i (0,0), uppåt = negativt y.
use crate::begrepp::sprak::KVINNLIGT;
use crate::manus::Mods;
use crate::palett::p;
use crate::svg::{Slump, N};
use std::fmt::Write;

macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }

pub struct Form {
    pub svg: String,
    pub w: f32,
    pub h: f32,
    /// trädkrona: (cx, cy, rx, ry) i lokala enheter
    pub krona: Option<[f32; 4]>,
    pub hand: (f32, f32),
    pub huvud: (f32, f32),
}

pub struct Utseende { hud: &'static str, har: &'static str, troja: &'static str, byxa: &'static str, kvinna: bool, barn: bool, gammal: bool, langt_har: bool, kjol: bool, glasogon: bool, skagg: bool, hatt: Option<&'static str>,
    tunika: Option<&'static str>, mantel: Option<&'static str>, duk: Option<&'static str>, band: &'static str }

pub fn utseende(namn: &str, m: &Mods) -> Utseende {
    let mut r = Slump::ny(namn);
    let ln = namn.to_lowercase();
    let kvinna = m.kvinna.unwrap_or_else(|| KVINNLIGT.iter().any(|k| ln.starts_with(k)));
    let barn = m.barn || ["barn", "pojke", "flicka", "bebis", "unge"].iter().any(|k| ln.contains(k));
    let gammal = m.gammal || ["gubbe", "gumma", "mormor", "morfar", "farmor", "farfar"].iter().any(|k| ln.contains(k));
    let hud = p(r.val(&["hud1", "hud2", "hud3", "hud4", "hud5"]));
    let har = if gammal { p("gra_ljus") } else { p(m.har.unwrap_or(r.val(&["svart", "brun_mork", "brun", "gul_mork", "orange_mork", "rod_mork"]))) };
    let troja = p(m.troja.unwrap_or(r.val(&["rod", "bla", "gron", "gul", "lila", "orange", "turkos", "rosa", "bla_mork", "rod_ljus"])));
    let byxa = p(m.byxa.unwrap_or(r.val(&["bla_mork", "mork", "brun", "gra_mork", "oliv", "lila_mork"])));
    let lh = r.f(); let kj = r.f(); let gl = r.f(); let sk = r.f();
    // biblisk klädsel: jordnära färger, mantel och huvudduk/slöja efter frö
    const TYG: &[&str] = &["sand", "brun_ljus", "vit", "bla", "rod_mork", "oliv", "lila", "orange_mork", "turkos", "gul_mork", "brun", "gra_ljus", "bla_mork", "magenta"];
    let (mf, df) = (r.f(), r.f());
    let (tunika, mantel, duk) = if m.biblisk {
        (Some(p(m.tunika.unwrap_or(r.val(&["sand", "vit", "brun_ljus", "gra_ljus", "sand_ljus"])))),
         if m.mantel.is_some() || mf < 0.65 { Some(p(m.mantel.unwrap_or(r.val(TYG)))) } else { None },
         if m.utan_duk { None } else if m.duk.is_some() || df < if kvinna { 0.9 } else { 0.55 } { Some(p(m.duk.unwrap_or(r.val(TYG)))) } else { None })
    } else { (None, None, None) };
    let band = p(r.val(&["brun_mork", "gul_mork", "rod_mork", "mork"]));
    Utseende { tunika, mantel, duk, band,
        hud, har, troja, byxa, kvinna, barn, gammal,
        langt_har: m.langt_har.unwrap_or(if kvinna { lh < 0.8 } else { lh < 0.1 }),
        kjol: m.kjol.unwrap_or(kvinna && kj < 0.5), glasogon: m.glasogon.unwrap_or(gl < 0.15),
        skagg: !kvinna && !barn && m.skagg.unwrap_or(sk < if m.biblisk { 0.75 } else { 0.2 }), hatt: m.hatt,
    }
}

type Lem = [(f32, f32); 3];
fn pose_lemmar(pose: &str) -> ([Lem; 2], [Lem; 2]) {
    const H: f32 = -42.0; const A: f32 = -70.0;
    let ben = match pose {
        "ga" => [[(4., H), (12., -22.), (17., 0.)], [(-4., H), (-6., -21.), (-14., -2.)]],
        "springa" => [[(4., H), (20., -26.), (16., -6.)], [(-4., H), (-10., -20.), (-24., -12.)]],
        "hoppa" => [[(4., H), (14., -30.), (8., -16.)], [(-4., H), (-14., -30.), (-8., -16.)]],
        "sitta" => [[(5., H), (24., H), (24., -18.)], [(-3., H), (18., H + 2.), (18., -18.)]],
        _ => [[(5., H), (7., -21.), (8., 0.)], [(-5., H), (-7., -21.), (-8., 0.)]],
    };
    let armar = match pose {
        "ga" => [[(10., A), (6., -54.), (-2., -44.)], [(-10., A), (-16., -56.), (-14., -42.)]],
        "springa" => [[(10., A), (22., -62.), (30., -72.)], [(-10., A), (-22., -60.), (-26., -48.)]],
        "peka" => [[(10., A), (26., -72.), (40., -74.)], [(-10., A), (-14., -54.), (-15., -40.)]],
        "vinka" => [[(10., A), (24., -80.), (26., -98.)], [(-10., A), (-14., -54.), (-15., -40.)]],
        "armar_upp" | "hoppa" => [[(10., A), (22., -84.), (28., -100.)], [(-10., A), (-22., -84.), (-28., -100.)]],
        "tanka" => [[(10., A), (20., -56.), (8., -76.)], [(-10., A), (-14., -54.), (-15., -40.)]],
        "sitta" => [[(10., A), (18., -56.), (26., -48.)], [(-10., A), (-12., -54.), (-4., -46.)]],
        "halla" => [[(10., A), (22., -58.), (32., -60.)], [(-10., A), (-14., -54.), (-15., -40.)]],
        _ => [[(10., A), (14., -54.), (15., -40.)], [(-10., A), (-14., -54.), (-15., -40.)]],
    };
    (ben, armar)
}

/// Figur (människa) i seriestil, vänd åt höger. pose/uttryck som i manus.
pub fn figur(namn: &str, mods: &Mods, pose: &str, uttryck: &str) -> Form {
    let u = utseende(namn, mods);
    let s_ = p("svart");
    let (hy, hr, ay, hoft) = (-88.0f32, 15.0f32, -70.0f32, -42.0f32);
    let (ben, armar) = pose_lemmar(pose);
    let lem = |s: &mut String, l: &Lem, f: &str, b: u32| { w!(s, r#"<path d="M{} {}L{} {}L{} {}" fill="none" stroke="{f}" stroke-width="{b}" stroke-linecap="round" stroke-linejoin="round"/>"#, N(l[0].0), N(l[0].1), N(l[1].0), N(l[1].1), N(l[2].0), N(l[2].1)); };
    let mut s = String::new();
    // biblisk: benen syns bara nedanför tunikan (hud + sandaler), ärmar i tunikans färg
    let (byxa, troja) = match u.tunika { Some(t) => (u.hud, t), None => (u.byxa, u.troja) };
    let lem_b = if u.tunika.is_some() { 7 } else { 11 };
    lem(&mut s, &ben[1], byxa, lem_b); lem(&mut s, &armar[1], u.mantel.unwrap_or(troja), 9);
    w!(s, r#"<circle cx="{}" cy="{}" r="5" fill="{}"/>"#, N(armar[1][2].0), N(armar[1][2].1), u.hud);
    w!(s, r#"<ellipse cx="{}" cy="{}" rx="8" ry="4" fill="{s_}"/>"#, N(ben[1][2].0 - 2.0), N(ben[1][2].1 - 1.0));
    if u.langt_har && u.duk.is_none() { w!(s, r#"<path d="M-17 {y0}C-19 {} -14 {} -4 {}L4 {}C14 {} 19 {} 17 {y0}Z" fill="{}"/>"#, N(hy + 22.), N(hy + 30.), N(hy + 28.), N(hy + 28.), N(hy + 30.), N(hy + 22.), u.har, y0 = N(hy)); }
    // huvudduk: bakre del faller ner över axlarna
    if let Some(d) = u.duk { w!(s, r#"<path d="M-18 {}C-22 {} -16 {} -4 {}L6 {}C10 {} 10 {} 8 {}Z" fill="{d}"/>"#, N(hy - 4.), N(hy + 20.), N(hy + 34.), N(hy + 34.), N(hy + 30.), N(hy + 18.), N(hy + 6.), N(hy - 4.)); }
    if let Some(t) = u.tunika {
        // lång tunika till vristerna (sittande: till knäna), lätt utsvängd, med bälte
        let fall = if pose == "sitta" { hoft + 6.0 } else { -9.0 };
        let sv = match pose { "ga" | "springa" => 6.0, _ => 3.0 };
        w!(s, r#"<path d="M-11 {}Q0 {} 11 {}L{} {}Q0 {} {} {}Z" fill="{t}"/>"#, N(ay - 2.), N(ay - 6.), N(ay - 2.), N(13. + sv), N(fall), N(fall + 3.), N(-13. - sv * 0.6), N(fall));
        w!(s, r#"<path d="M-12 {y}Q0 {} 12 {y}" stroke="{}" stroke-width="3" fill="none"/>"#, N(hoft + 3.), u.band, y = N(hoft + 1.));
        if let Some(mn) = u.mantel {
            // mantel draperad från ena axeln, ner över ryggen
            w!(s, r#"<path d="M-12 {}Q-2 {} 12 {}L9 {}Q-6 {} -15 {}Z" fill="{mn}"/>"#, N(ay - 4.), N(ay - 9.), N(ay - 2.), N(ay + 6.), N(hoft - 6.), N(fall + 2.));
        }
    } else if u.kjol { w!(s, r#"<path d="M-11 {ay}C-14 {} 14 {} 11 {ay}L19 {}L-19 {}Z" fill="{}"/>"#, N(ay - 3.), N(ay - 3.), N(hoft + 14.), N(hoft + 14.), u.troja, ay = N(ay)); }
    else { w!(s, r#"<path d="M-11 {}Q0 {} 11 {}L12 {}Q0 {} -12 {}Z" fill="{}"/>"#, N(ay - 2.), N(ay - 6.), N(ay - 2.), N(hoft + 2.), N(hoft + 6.), N(hoft + 2.), u.troja); }
    if u.tunika.is_none() { lem(&mut s, &ben[0], byxa, lem_b); } else { lem(&mut s, &[(ben[0][1].0, ben[0][1].1.max(-12.0)), ben[0][1], ben[0][2]], byxa, lem_b); }
    w!(s, r#"<ellipse cx="{}" cy="{}" rx="8" ry="4" fill="{}"/>"#, N(ben[0][2].0 + 2.0), N(ben[0][2].1 - 1.0), if u.tunika.is_some() { p("brun") } else { s_ });
    w!(s, r#"<circle cx="0" cy="{}" r="{}" fill="{}"/><ellipse cx="13" cy="{}" rx="3" ry="4" fill="{}"/>"#, N(hy), N(hr), u.hud, N(hy + 1.), u.hud);
    if let Some(d) = u.duk {
        w!(s, r#"<path d="M-17 {}C-19 {} 16 {} 17 {}C12 {} 4 {} -4 {}C-10 {} -14 {} -17 {}Z" fill="{d}"/><path d="M-15 {}Q2 {} 16 {}" stroke="{}" stroke-width="3" fill="none"/>"#, N(hy + 4.), N(hy - 22.), N(hy - 24.), N(hy - 6.), N(hy - 10.), N(hy - 12.), N(hy - 10.), N(hy - 7.), N(hy - 2.), N(hy + 4.), N(hy - 9.), N(hy - 16.), N(hy - 9.), u.band);
    } else if u.gammal && !u.kvinna { w!(s, r#"<path d="M-15 {}C-16 {} -11 {} -9 {}L-9 {}Z" fill="{}"/>"#, N(hy), N(hy - 8.), N(hy - 6.), N(hy - 4.), N(hy + 2.), u.har); }
    else { w!(s, r#"<path d="M-15 {}C-18 {} 14 {} 16 {}C10 {} 2 {} -6 {}C-8 {} -10 {} -15 {}Z" fill="{}"/>"#, N(hy + 2.), N(hy - 16.), N(hy - 22.), N(hy - 4.), N(hy - 9.), N(hy - 10.), N(hy - 6.), N(hy - 2.), N(hy), N(hy + 2.), u.har); }
    let ey = hy - 2.0; let my = hy + 7.0;
    match uttryck {
        "forvanad" => { w!(s, r#"<circle cx="4" cy="{e}" r="2.6" fill="{s_}"/><circle cx="11" cy="{e}" r="2.6" fill="{s_}"/>"#, e = N(ey)); }
        "kar" => { w!(s, r#"<path d="M2 {e}q2-2 4 0M9 {e}q2-2 4 0" stroke="{s_}" stroke-width="1.6" fill="none"/>"#, e = N(ey)); }
        _ => { w!(s, r#"<ellipse cx="4" cy="{e}" rx="1.7" ry="2.3" fill="{s_}"/><ellipse cx="11" cy="{e}" rx="1.7" ry="2.3" fill="{s_}"/>"#, e = N(ey)); }
    }
    if uttryck == "arg" { w!(s, r#"<path d="M1 {}L7 {}M14 {}L9 {}" stroke="{s_}" stroke-width="1.8"/>"#, N(ey - 6.), N(ey - 3.), N(ey - 6.), N(ey - 3.)); }
    if uttryck == "ledsen" || uttryck == "radd" { w!(s, r#"<path d="M1 {}L6 {}M14 {}L9 {}" stroke="{s_}" stroke-width="1.5"/>"#, N(ey - 3.), N(ey - 6.), N(ey - 3.), N(ey - 6.)); }
    let rm = p("rod_mork");
    match uttryck {
        "glad" => { w!(s, r#"<path d="M3 {m}Q8 {} 12 {m}Z" fill="{rm}"/>"#, N(my + 6.), m = N(my)); }
        "kar" => { w!(s, r#"<path d="M4 {m}Q8 {} 12 {m}" stroke="{s_}" stroke-width="1.6" fill="none"/>"#, N(my + 4.), m = N(my)); }
        "ledsen" => { w!(s, r#"<path d="M4 {a}Q8 {} 12 {a}" stroke="{s_}" stroke-width="1.6" fill="none"/>"#, N(my - 1.), a = N(my + 3.)); }
        "arg" => { w!(s, r#"<path d="M4 {}L12 {}" stroke="{s_}" stroke-width="2"/>"#, N(my + 2.), N(my + 1.)); }
        "forvanad" => { w!(s, r#"<ellipse cx="8" cy="{}" rx="2.6" ry="3.4" fill="{rm}"/>"#, N(my + 1.)); }
        "radd" => { w!(s, r#"<path d="M3 {}q1.5-2 3 0t3 0t3 0" stroke="{s_}" stroke-width="1.4" fill="none"/>"#, N(my + 2.)); }
        "prata" => { w!(s, r#"<path d="M4 {m}Q8 {} 12 {m}Q8 {} 4 {m}Z" fill="{rm}"/>"#, N(my + 5.), N(my + 1.5), m = N(my)); }
        _ => { w!(s, r#"<path d="M5 {a}Q8 {} 11 {a}" stroke="{s_}" stroke-width="1.6" fill="none"/>"#, N(my + 2.5), a = N(my + 1.)); }
    }
    if u.glasogon { w!(s, r#"<g fill="none" stroke="{s_}" stroke-width="1.3"><circle cx="4" cy="{e}" r="4"/><circle cx="12" cy="{e}" r="4"/></g>"#, e = N(ey)); }
    if u.skagg { w!(s, r#"<path d="M-2 {a}C0 {b} 14 {b} 15 {a}C10 {c} 6 {c} 2 {c}Z" fill="{}"/>"#, u.har, a = N(hy + 6.), b = N(hy + 18.), c = N(hy + 9.)); }
    if uttryck == "glad" || uttryck == "kar" { w!(s, r#"<circle cx="12" cy="{}" r="2.5" fill="{}" opacity=".7"/>"#, N(hy + 4.), p("rosa")); }
    match u.hatt {
        Some("krona") => { w!(s, r#"<path d="M-10 {a}L-10 {b}L-4 {c}L1 {d}L6 {c}L12 {b}L12 {a}Z" fill="{}"/>"#, p("gul"), a = N(hy - 12.), b = N(hy - 24.), c = N(hy - 17.), d = N(hy - 27.)); }
        Some("hatt") => { w!(s, r#"<path d="M-20 {a}L20 {a}L20 {b}L11 {b}L11 {c}L-11 {c}L-11 {b}L-20 {b}Z" fill="{}"/>"#, p("mork"), a = N(hy - 9.), b = N(hy - 12.), c = N(hy - 28.)); }
        Some("keps") => { w!(s, r#"<path d="M-15 {a}C-15 {b} 13 {b} 14 {c}L26 {a}L14 {d}Z" fill="{}"/>"#, u.troja, a = N(hy - 4.), b = N(hy - 20.), c = N(hy - 6.), d = N(hy - 2.)); }
        _ => {}
    }
    lem(&mut s, &armar[0], troja, 9);
    w!(s, r#"<circle cx="{}" cy="{}" r="5" fill="{}"/>"#, N(armar[0][2].0), N(armar[0][2].1), u.hud);
    let h = if pose == "sitta" { 92.0 } else { 104.0 };
    let k = if u.barn { 0.72 } else { 1.0 };
    let svg = if u.barn { format!(r#"<g transform="scale(.72)">{s}</g>"#) } else { s };
    Form { svg, w: 46.0 * k, h: h * k, krona: None, hand: (armar[0][2].0 * k, armar[0][2].1 * k), huvud: (6.0 * k, hy * k) }
}
pub fn ar_barn(namn: &str, m: &Mods) -> bool { utseende(namn, m).barn }

pub fn trad(fro: &str, gran: bool, frukt: Option<&str>, farg: Option<&str>, krona: &[&str], kala: bool) -> Form {
    let mut r = Slump::ny(fro);
    let mut s = String::new();
    if gran {
        w!(s, r#"<rect x="-5" y="-14" width="10" height="14" fill="{}"/>"#, p("brun_mork"));
        for i in 0..4 {
            let b = 38.0 - i as f32 * 8.0; let y0 = -10.0 - i as f32 * 22.0;
            w!(s, r#"<path d="M{} {y}Q0 {} {} {y}L0 {}Z" fill="{}"/>"#, N(-b), N(y0 + 6.), N(b), N(y0 - 40.), p(if i % 2 == 1 { "gron_mork" } else { "gron" }), y = N(y0));
        }
        if kala { for i in 0..4 { let b = 38.0 - i as f32 * 8.0; let y0 = -10.0 - i as f32 * 22.0; w!(s, r#"<path d="M{} {}L0 {}L{} {}Q0 {} {} {}Z" fill="{}"/>"#, N(-b * 0.5), N(y0 - 20.), N(y0 - 40.), N(b * 0.5), N(y0 - 20.), N(y0 - 16.), N(-b * 0.5), N(y0 - 20.), p("vit")); } }
        return Form { svg: s, w: 80.0, h: 140.0, krona: Some([0.0, -70.0, 30.0, 50.0]), hand: (0.0, 0.0), huvud: (0.0, -130.0) };
    }
    let st = p("brun");
    let kr = farg.map(p).unwrap_or_else(|| if krona.is_empty() { p(if r.f() < 0.5 { "gron" } else { "gron_ljus" }) } else { p(r.val(krona)) });
    if kala && farg.is_none() {
        // vinter: kala grenar med lite snö
        w!(s, r#"<path d="M-7 0C-5 -20 -6 -40 -4 -62L4 -62C6 -40 5 -20 7 0Z" fill="{st}"/><g stroke="{st}" stroke-linecap="round" fill="none"><path d="M0 -60L-26 -100M0 -60L24 -104M0 -62V-118M-13 -80L-34 -86M12 -82L34 -90M-18 -92L-24 -116M16 -96L22 -120" stroke-width="5"/></g><g fill="{}"><ellipse cx="-24" cy="-98" rx="6" ry="3"/><ellipse cx="22" cy="-102" rx="6" ry="3"/><ellipse cx="0" cy="-117" rx="5" ry="3"/></g>"#, p("vit"));
        return Form { svg: s, w: 80.0, h: 122.0, krona: Some([0.0, -95.0, 30.0, 22.0]), hand: (0.0, 0.0), huvud: (0.0, -115.0) };
    }
    w!(s, r#"<path d="M-7 0C-5 -20 -6 -40 -4 -62L4 -62C6 -40 5 -20 7 0Z" fill="{st}"/><path d="M-2 -46L-18 -62M2 -40L16 -58" stroke="{st}" stroke-width="5" stroke-linecap="round"/>"#);
    w!(s, r#"<g fill="{kr}">"#);
    for (x, y, rr) in [(0., -100., 34.), (-28., -82., 24.), (28., -82., 25.), (-16., -118., 22.), (18., -116., 23.), (0., -74., 24.)] {
        w!(s, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(x + (r.f() - 0.5) * 6.0), N(y + (r.f() - 0.5) * 6.0), N(rr + r.f() * 4.0));
    }
    w!(s, r#"</g><g fill="{}" opacity=".55"><circle cx="-12" cy="-110" r="11"/><circle cx="14" cy="-96" r="8"/></g>"#, p("gron_ljus"));
    if let Some(f) = frukt { for _ in 0..6 { w!(s, r#"<circle cx="{}" cy="{}" r="4" fill="{}"/>"#, N(-30.0 + r.f() * 60.0), N(-120.0 + r.f() * 50.0), p(f)); } }
    Form { svg: s, w: 120.0, h: 145.0, krona: Some([0.0, -98.0, 48.0, 38.0]), hand: (0.0, 0.0), huvud: (0.0, -135.0) }
}

pub fn buske(fro: &str, blommor: Option<&str>, farg: Option<&str>) -> Form {
    let mut r = Slump::ny(fro);
    let mut s = String::new();
    w!(s, r#"<g fill="{}">"#, farg.map(p).unwrap_or(p("gron")));
    let n = 4 + (r.f() * 2.0) as usize;
    for i in 0..n { let x = -30.0 + 60.0 / (n - 1) as f32 * i as f32; w!(s, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(x), N(-14.0 - r.f() * 12.0 - (i % 2) as f32 * 6.0), N(15.0 + r.f() * 6.0)); }
    w!(s, r#"<path d="M-42 0Q-44 -14 -30 -14L30 -14Q44 -14 42 0Z"/></g><g fill="{}" opacity=".5"><circle cx="-10" cy="-30" r="7"/><circle cx="16" cy="-26" r="5"/></g>"#, p("gron_ljus"));
    if let Some(b) = blommor { for _ in 0..5 { w!(s, r#"<circle cx="{}" cy="{}" r="3" fill="{}"/>"#, N(-30.0 + r.f() * 60.0), N(-8.0 - r.f() * 30.0), p(b)); } }
    Form { svg: s, w: 88.0, h: 48.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -44.0) }
}

pub fn moln_svg(fro: &str, k: f32) -> String {
    let mut r = Slump::ny(fro);
    format!(r#"<g fill="{}" transform="scale({})"><circle cx="-22" cy="-8" r="{}"/><circle cx="0" cy="-16" r="{}"/><circle cx="22" cy="-8" r="{}"/><rect x="-34" y="-10" width="68" height="12" rx="6"/></g>"#,
        p("vit"), N(k), N(13.0 + r.f() * 4.0), N(18.0 + r.f() * 5.0), N(13.0 + r.f() * 4.0))
}
pub fn moln(fro: &str) -> Form { Form { svg: format!(r#"<g transform="translate(0 -4)">{}</g>"#, moln_svg(fro, 1.0)), w: 72.0, h: 40.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -36.0) } }
pub fn lampa() -> Form {
    Form { svg: format!(r#"<path d="M-14 0h28l-4-5h-20Z" fill="{m}"/><rect x="-2" y="-82" width="4" height="78" fill="{m}"/><path d="M-16 -80L-10 -104H10L16 -80Z" fill="{}"/>"#, p("gul_ljus"), m = p("mork")), w: 34.0, h: 104.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -100.0) }
}
pub fn boll(farg: &str) -> Form {
    Form { svg: format!(r##"<circle cx="0" cy="-10" r="10" fill="{}"/><circle cx="-3" cy="-13" r="3" fill="#fff" opacity=".7"/>"##, p(farg)), w: 20.0, h: 20.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -18.0) }
}
