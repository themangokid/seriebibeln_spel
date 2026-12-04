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
    /// främre handen separat (ritas ovanpå föremål som figuren håller)
    pub hand_svg: Option<String>,
}

pub struct Utseende { pub hud: &'static str, pub har: &'static str, pub troja: &'static str, pub byxa: &'static str, pub kvinna: bool, pub barn: bool, pub gammal: bool, pub langt_har: bool, pub kjol: bool, pub glasogon: bool, pub skagg: bool, pub hatt: Option<&'static str>,
    pub tunika: Option<&'static str>, pub mantel: Option<&'static str>, pub duk: Option<&'static str>, pub band: &'static str,
    /// figur 3: ögonfärg, kroppsbredd och längd, ansiktsform (rx, ry), näsa, frisyr, skäggtyp, ögonbrynens tjocklek, randig mantel
    pub ogon: &'static str, pub bredd: f32, pub langd: f32, pub ansikte: (f32, f32), pub nasa: u8, pub frisyr: u8, pub skaggtyp: u8, pub bryn: f32, pub ranka: bool }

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
    // figur 3 (dras efter de gamla dragen så att alla behåller sina färger)
    let ogon = p(m.ogon.unwrap_or(r.val(&["brun_mork", "brun_mork", "brun", "brun", "bla", "gron_mork", "gra", "mork"])));
    let bredd = 0.88 + r.f() * 0.26; let langd = 0.93 + r.f() * 0.13;
    let ansikte = (10.5 + r.f() * 2.5, 12.0 + r.f() * 2.2);
    let nasa = (r.f() * 3.0) as u8; let frisyr = (r.f() * 5.0) as u8; let skaggtyp = match ((r.f() * 4.0) as u8, m.skagg) { (1 | 3, Some(true)) => 0, (t, _) => t }; let bryn = 1.0 + r.f() * 1.2; let ranka = r.f() < 0.3;
    Utseende { tunika, mantel, duk, band, ogon, bredd, langd, ansikte, nasa, frisyr, skaggtyp, bryn, ranka,
        hud, har, troja, byxa, kvinna, barn, gammal,
        langt_har: m.langt_har.unwrap_or(if kvinna { lh < 0.8 } else { lh < 0.1 }),
        kjol: m.kjol.unwrap_or(kvinna && kj < 0.5), glasogon: m.glasogon.unwrap_or(gl < 0.15),
        skagg: !kvinna && !barn && m.skagg.unwrap_or(sk < if m.biblisk { 0.75 } else { 0.2 }), hatt: m.hatt,
    }
}

/// Figur (människa): se src/figur.rs (skelett med ledvinklar).
pub fn figur(namn: &str, mods: &Mods, pose: &str, uttryck: &str) -> Form { crate::figur::figur(namn, mods, pose, uttryck) }
pub fn ar_barn(namn: &str, m: &Mods) -> bool { utseende(namn, m).barn }
/// Figur i en given pose (mellanläge i en rörelse), tre kvart.
pub fn figur_pose(namn: &str, mods: &Mods, pose_namn: &str, ps: crate::figur::Pose) -> Form { crate::figur::figur_med_pose(namn, mods, pose_namn, "tre", ps, "neutral") }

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
        return Form { svg: s, w: 80.0, h: 140.0, krona: Some([0.0, -70.0, 30.0, 50.0]), hand: (0.0, 0.0), huvud: (0.0, -130.0), hand_svg: None };
    }
    let st = p("brun");
    let kr = farg.map(p).unwrap_or_else(|| if krona.is_empty() { p(if r.f() < 0.5 { "gron" } else { "gron_ljus" }) } else { p(r.val(krona)) });
    if kala && farg.is_none() {
        // vinter: kala grenar med lite snö
        w!(s, r#"<path d="M-7 0C-5 -20 -6 -40 -4 -62L4 -62C6 -40 5 -20 7 0Z" fill="{st}"/><g stroke="{st}" stroke-linecap="round" fill="none"><path d="M0 -60L-26 -100M0 -60L24 -104M0 -62V-118M-13 -80L-34 -86M12 -82L34 -90M-18 -92L-24 -116M16 -96L22 -120" stroke-width="5"/></g><g fill="{}"><ellipse cx="-24" cy="-98" rx="6" ry="3"/><ellipse cx="22" cy="-102" rx="6" ry="3"/><ellipse cx="0" cy="-117" rx="5" ry="3"/></g>"#, p("vit"));
        return Form { svg: s, w: 80.0, h: 122.0, krona: Some([0.0, -95.0, 30.0, 22.0]), hand: (0.0, 0.0), huvud: (0.0, -115.0), hand_svg: None };
    }
    w!(s, r#"<path d="M-7 0C-5 -20 -6 -40 -4 -62L4 -62C6 -40 5 -20 7 0Z" fill="{st}"/><path d="M-2 -46L-18 -62M2 -40L16 -58" stroke="{st}" stroke-width="5" stroke-linecap="round"/>"#);
    w!(s, r#"<g fill="{kr}">"#);
    for (x, y, rr) in [(0., -100., 34.), (-28., -82., 24.), (28., -82., 25.), (-16., -118., 22.), (18., -116., 23.), (0., -74., 24.)] {
        w!(s, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(x + (r.f() - 0.5) * 6.0), N(y + (r.f() - 0.5) * 6.0), N(rr + r.f() * 4.0));
    }
    // ljus och skugga: skuggsidan nertill bort från solen, högdager uppe mot solen (data-sk: rutan väljer sida)
    let (mork, ljus) = (p("gron_mork"), p("gron_ljus"));
    s.push_str("</g>");
    for (sid, sx, dolj) in [("b", 1.0f32, ""), ("f", -1.0, r#" display="none""#)] {
        w!(s, r#"<g data-sk="{sid}"{dolj}><g fill="{mork}" opacity=".45"><circle cx="{}" cy="-78" r="19"/><circle cx="{}" cy="-92" r="15"/><circle cx="{}" cy="-70" r="15"/></g><g fill="{ljus}" opacity=".6"><circle cx="{}" cy="-114" r="11"/><circle cx="{}" cy="-100" r="8"/><circle cx="{}" cy="-122" r="6"/></g><path d="M{} 0C{} -20 {} -40 {} -62L{} -62C{} -40 {} -20 {} 0Z" fill="{}" opacity=".35"/></g>"#,
            N(-sx * 22.0), N(-sx * 34.0), N(-sx * 6.0), N(sx * 14.0), N(sx * 28.0), N(sx * 2.0),
            N(-sx * 7.0), N(-sx * 5.0), N(-sx * 6.0), N(-sx * 4.0), N(-sx * 1.0), N(-sx * 2.0), N(-sx * 2.5), N(-sx * 3.0), p("brun_mork"));
    }
    // frukt jämnt utspridd i kronan (solrosmönster: gyllene vinkeln)
    if let Some(f) = frukt { for (x, y) in spridning(7, 36.0, 26.0, r.f()) { let (x, y) = (x, y - 98.0); w!(s, r##"<path d="M{} {}q-.6-2.6 1.2-4" stroke="{}" stroke-width="1" fill="none"/><path d="M{} {}c2.4-1.6 4.6.2 4.6 2.8 0 3-2.2 5-4.6 4.2-2.4.8-4.6-1.2-4.6-4.2 0-2.6 2.2-4.4 4.6-2.8Z" fill="{}" stroke="{}" stroke-width=".7"/><ellipse cx="{}" cy="{}" rx="1.1" ry="1.5" fill="#fff" opacity=".6"/>"##, N(x), N(y - 2.6), p("brun_mork"), N(x), N(y - 2.6), p(f), p("brun_mork"), N(x + 1.6), N(y - 0.6)); } }
    Form { svg: s, w: 120.0, h: 145.0, krona: Some([0.0, -98.0, 48.0, 38.0]), hand: (0.0, 0.0), huvud: (0.0, -135.0), hand_svg: None }
}

/// n punkter jämnt fördelade i en ellips (gyllene vinkeln, med fasförskjutning för variation)
pub fn spridning(n: usize, rx: f32, ry: f32, fas: f32) -> Vec<(f32, f32)> {
    (0..n).map(|i| {
        let r = ((i as f32 + 0.6) / n as f32).sqrt();
        let a = i as f32 * 2.399_963 + fas * std::f32::consts::TAU;
        (a.cos() * r * rx, a.sin() * r * ry)
    }).collect()
}

/// Orm: tjock kurva längs marken med lyft huvud. `langd` förlänger kroppen (fler bukter), skalan behålls.
pub fn orm(fro: &str, langd: f32, farg: Option<&str>) -> Form {
    let mut r = Slump::ny(fro);
    let f = p(farg.unwrap_or("gron"));
    let (ljus, mork) = (p("lime"), p("gron_mork"));
    let langd = langd.clamp(0.3, 8.0);
    let len = 70.0 * langd;
    let bukter = (2.0 * langd).max(1.0);
    let fas = r.f() * 6.0;
    // punkter från svans (x=0) till nacke; huvudet reser sig sista biten
    let n = (24.0 * langd).clamp(12.0, 120.0) as usize;
    let pts: Vec<(f32, f32)> = (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        let x = t * len;
        let lyft = if t > 0.85 { ((t - 0.85) / 0.15).powi(2) * 26.0 } else { 0.0 };
        (x, -6.0 - (t * bukter * std::f32::consts::TAU + fas).sin() * 4.5 * (1.0 - lyft / 30.0) - lyft)
    }).collect();
    let mut sv = String::new();
    // avsmalnande kropp: segment med ökande bredd mot huvudet
    let seg = 6;
    for k in 0..seg {
        let (a, b) = (k * n / seg, ((k + 1) * n / seg).min(n));
        let mut d = String::new();
        for (j, q) in pts[a..=b].iter().enumerate() { w!(d, "{}{} {}", if j == 0 { "M" } else { "L" }, N(q.0), N(q.1)); }
        let bredd = 3.0 + 7.0 * (k as f32 + 1.0) / seg as f32;
        w!(sv, r#"<path d="{d}" fill="none" stroke="{f}" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"#, N(bredd));
    }
    // ljus buk/rygglinje + mönster
    let mut d = String::new();
    for (j, q) in pts[n / 5..n * 9 / 10].iter().enumerate() { w!(d, "{}{} {}", if j == 0 { "M" } else { "L" }, N(q.0), N(q.1 - 1.2)); }
    w!(sv, r#"<path d="{d}" fill="none" stroke="{ljus}" stroke-width="2" stroke-linecap="round" stroke-dasharray="5 6" opacity=".9"/>"#);
    // huvud
    let (hx, hy) = pts[n];
    w!(sv, r##"<ellipse cx="{}" cy="{}" rx="8.5" ry="6" fill="{f}" transform="rotate(-15 {} {})"/><circle cx="{}" cy="{}" r="1.6" fill="{}"/><circle cx="{}" cy="{}" r=".5" fill="#fff"/><path d="M{} {}l6 1l3 -2.5M{} {}l3 2.5" stroke="{}" stroke-width="1.3" fill="none" stroke-linecap="round"/><path d="M{} {}q4 2 8 0" stroke="{mork}" stroke-width="1" fill="none"/>"##,
        N(hx + 3.0), N(hy - 1.0), N(hx + 3.0), N(hy - 1.0), N(hx + 4.0), N(hy - 3.5), p("svart"), N(hx + 4.4), N(hy - 3.9), N(hx + 10.5), N(hy + 1.0), N(hx + 16.5), N(hy + 2.0), p("rod"), N(hx + 1.0), N(hy + 2.5));
    let h = 36.0;
    // fotpunkt i mitten av kroppen
    let svg = format!(r#"<g transform="translate({} 0)">{sv}</g>"#, N(-len / 2.0));
    Form { svg, w: len + 20.0, h, krona: None, hand: (0.0, 0.0), huvud: (len / 2.0 + 4.0, -32.0), hand_svg: None }
}

/// Hus: biblisk lertegelbyggnad med platt tak och takkant, eller modernt hus med sadeltak.
pub fn hus(fro: &str, biblisk: bool) -> Form {
    let mut r = Slump::ny(fro);
    let mut s = String::new();
    if biblisk {
        let vagg = p(r.val(&["sand", "sand_ljus", "brun_ljus", "orange_ljus"]));
        let (b, h) = (90.0 + r.f() * 30.0, 62.0 + r.f() * 20.0);
        w!(s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{vagg}"/><rect x="{}" y="{}" width="{}" height="6" fill="{}"/>"#, N(-b / 2.), N(-h), N(b), N(h), N(-b / 2. - 3.), N(-h - 6.), N(b + 6.), p("brun_ljus"));
        // takbjälkar som sticker ut, dörröppning, små fönster, trappa längs väggen
        for i in 0..5 { w!(s, r#"<rect x="{}" y="{}" width="5" height="4" fill="{}"/>"#, N(-b / 2. + 6. + i as f32 * (b - 16.) / 4.), N(-h + 1.), p("brun")); }
        w!(s, r#"<path d="M{} 0V{}a8 8 0 0 1 16 0V0Z" fill="{}"/><rect x="{}" y="{}" width="10" height="8" fill="{}"/>"#, N(-6.), N(-24.), p("brun_mork"), N(b / 2. - 24.), N(-h + 18.), p("mork"));
        if r.f() < 0.6 { w!(s, r#"<path d="M{} 0L{} {}L{} {}L{} 0Z" fill="{}"/>"#, N(-b / 2. + 4.), N(-b / 2. + 4.), N(-h * 0.8), N(-b / 2. + 14.), N(-h * 0.8), N(-b / 2. + 30.), p("brun_ljus")); }
        w!(s, r#"<path d="M{} {}h{}" stroke="{}" stroke-width="1.2" opacity=".35"/>"#, N(-b / 2.), N(-h * 0.5), N(b), p("brun"));
        // ibland en övre sal på det platta taket
        let mut topp = h + 6.;
        if r.f() < 0.4 {
            let (b2, h2) = (b * 0.38, h * 0.38); let x2 = if r.f() < 0.5 { -b / 2. + 4. } else { b / 2. - 4. - b2 };
            w!(s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{vagg}"/><rect x="{}" y="{}" width="{}" height="4" fill="{}"/><rect x="{}" y="{}" width="7" height="9" fill="{}"/>"#, N(x2), N(-h - 6. - h2), N(b2), N(h2), N(x2 - 2.), N(-h - 10. - h2), N(b2 + 4.), p("brun_ljus"), N(x2 + b2 / 2. - 3.5), N(-h - 6. - h2 * 0.75), p("mork"));
            topp += h2 + 4.;
        }
        return Form { svg: s, w: b + 6., h: topp, krona: None, hand: (0., 0.), huvud: (0., -h), hand_svg: None };
    }
    // modernt hus: oftast en gavel; ibland en tillbyggnad med egen gavel. Ingen gräsplatta – marken är bakgrunden.
    let vagg = p(r.val(&["vit", "gul_ljus", "rod", "bla_ljus", "sand_ljus"]));
    let tak = p(r.val(&["mork", "rod_mork", "gra_mork"]));
    let (b, h) = (70.0 + r.f() * 24.0, 50.0 + r.f() * 16.0);
    let nock = h + b * 0.42;
    let skorsten = r.f() < 0.5;
    if skorsten { w!(s, r#"<rect x="{}" y="{}" width="9" height="{}" fill="{}"/>"#, N(b * 0.18), N(-nock + 4.0), N(nock * 0.3), p("rod_mork")); }
    w!(s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{vagg}"/><path d="M{} {}L0 {}L{} {}Z" fill="{tak}"/>"#, N(-b / 2.), N(-h), N(b), N(h), N(-b / 2. - 7.), N(-h + 2.), N(-nock), N(b / 2. + 7.), N(-h + 2.));
    let dorr_x = if r.f() < 0.5 { -b * 0.25 } else { b * 0.12 };
    w!(s, r#"<rect x="{}" y="{}" width="14" height="{}" fill="{}"/>"#, N(dorr_x - 7.), N(-h * 0.5), N(h * 0.5), p("brun"));
    for fx in [-b * 0.3, b * 0.3] { if (fx - dorr_x).abs() > 14.0 { w!(s, r#"<rect x="{}" y="{}" width="14" height="12" fill="{}" stroke="{}" stroke-width="2"/>"#, N(fx - 7.), N(-h * 0.78), p("himmel"), p("vit")); } }
    let mut bredd = b + 14.;
    if r.f() < 0.3 {
        // tillbyggnad åt höger, lägre gavel
        let (b2, h2) = (b * 0.5, h * 0.75);
        w!(s, r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{vagg}"/><path d="M{} {}L{} {}L{} {}Z" fill="{tak}"/><rect x="{}" y="{}" width="12" height="11" fill="{}" stroke="{}" stroke-width="2"/>"#,
            N(b / 2.), N(-h2), N(b2), N(h2), N(b / 2. - 2.), N(-h2 + 2.), N(b / 2. + b2 / 2.), N(-h2 - b2 * 0.4), N(b / 2. + b2 + 5.), N(-h2 + 2.), N(b / 2. + b2 / 2. - 6.), N(-h2 * 0.7), p("himmel"), p("vit"));
        bredd += b2;
    }
    Form { svg: s, w: bredd, h: nock, krona: None, hand: (0., 0.), huvud: (0., -nock * 0.9), hand_svg: None }
}

/// Gudsljus: Faderns närvaro visas som ljus från himlen (aldrig som människogestalt).
pub fn gudsljus() -> Form {
    let mut s = String::new();
    let (g, gl) = (p("gul"), p("gul_ljus"));
    w!(s, r#"<g opacity=".5" fill="{gl}">"#);
    for i in 0..12 { let a = i as f32 / 12.0 * std::f32::consts::TAU; w!(s, r#"<path d="M0 -40L{} {}L{} {}Z"/>"#, N(a.cos() * 62.0 - (a + 0.12).sin() * 0.0), N(-40.0 + a.sin() * 62.0), N((a + 0.14).cos() * 62.0), N(-40.0 + (a + 0.14).sin() * 62.0)); }
    w!(s, r##"</g><circle cx="0" cy="-40" r="30" fill="{gl}" opacity=".7"/><circle cx="0" cy="-40" r="20" fill="{g}"/><circle cx="0" cy="-40" r="11" fill="#fff" opacity=".85"/>"##);
    Form { svg: s, w: 80.0, h: 80.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -40.0), hand_svg: None }
}

pub fn buske(fro: &str, blommor: Option<&str>, farg: Option<&str>) -> Form {
    let mut r = Slump::ny(fro);
    let mut s = String::new();
    w!(s, r#"<g fill="{}">"#, farg.map(p).unwrap_or(p("gron")));
    let n = 4 + (r.f() * 2.0) as usize;
    for i in 0..n { let x = -30.0 + 60.0 / (n - 1) as f32 * i as f32; w!(s, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(x), N(-14.0 - r.f() * 12.0 - (i % 2) as f32 * 6.0), N(15.0 + r.f() * 6.0)); }
    w!(s, r#"<path d="M-42 0Q-44 -14 -30 -14L30 -14Q44 -14 42 0Z"/></g><g fill="{}" opacity=".5"><circle cx="-10" cy="-30" r="7"/><circle cx="16" cy="-26" r="5"/></g>"#, p("gron_ljus"));
    if let Some(b) = blommor { for _ in 0..5 { w!(s, r#"<circle cx="{}" cy="{}" r="3" fill="{}"/>"#, N(-30.0 + r.f() * 60.0), N(-8.0 - r.f() * 30.0), p(b)); } }
    Form { svg: s, w: 88.0, h: 48.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -44.0), hand_svg: None }
}

pub fn moln_svg(fro: &str, k: f32) -> String {
    let mut r = Slump::ny(fro);
    // moln: en skuggad underdel (blågrå) och vita bollar ovanpå, platt undersida; få punkter
    let (a, b, c, d) = (13.0 + r.f() * 4.0, 18.0 + r.f() * 5.0, 13.0 + r.f() * 4.0, 9.0 + r.f() * 4.0);
    let bollar = |dy: f32| format!(r#"<circle cx="-24" cy="{}" r="{}"/><circle cx="-6" cy="{}" r="{}"/><circle cx="14" cy="{}" r="{}"/><circle cx="31" cy="{}" r="{}"/><rect x="-38" y="{}" width="78" height="12" rx="6"/>"#, N(-8.0 + dy), N(a), N(-16.0 + dy), N(b), N(-11.0 + dy), N(c), N(-4.0 + dy), N(d), N(-10.0 + dy));
    format!(r##"<g transform="scale({})"><g fill="#cfdbe8">{}</g><g fill="{}">{}</g></g>"##, N(k), bollar(0.0), p("vit"), bollar(-3.5))
}
pub fn moln(fro: &str) -> Form { Form { svg: format!(r#"<g transform="translate(0 -4)">{}</g>"#, moln_svg(fro, 1.0)), w: 72.0, h: 40.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -36.0), hand_svg: None } }
pub fn lampa() -> Form {
    Form { svg: format!(r#"<path d="M-14 0h28l-4-5h-20Z" fill="{m}"/><rect x="-2" y="-82" width="4" height="78" fill="{m}"/><path d="M-16 -80L-10 -104H10L16 -80Z" fill="{}"/>"#, p("gul_ljus"), m = p("mork")), w: 34.0, h: 104.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -100.0), hand_svg: None }
}
pub fn boll(farg: &str) -> Form {
    Form { svg: format!(r##"<circle cx="0" cy="-10" r="10" fill="{}"/><circle cx="-3" cy="-13" r="3" fill="#fff" opacity=".7"/>"##, p(farg)), w: 20.0, h: 20.0, krona: None, hand: (0.0, 0.0), huvud: (0.0, -18.0), hand_svg: None }
}
