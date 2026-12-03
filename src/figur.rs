//! Figur 2: människa på ett 2D-skelett med ledvinklar.
//! - Poser är vinklar (kan interpoleras => animation senare).
//! - Fast lagerordning: bakre arm → bakre ben → hår/duk bak → främre ben → kropp/kläder → mantel → huvud → främre arm.
//! - Långa plagg (tunika, klänning) ritas efter benen så att benen aldrig syns genom tyget.
//! - Främre handen finns också separat (`hand_svg`) så att den kan ritas OVANPÅ ett föremål figuren håller.
use crate::former::{utseende, Form};
use crate::manus::Mods;
use crate::palett::p;
use crate::svg::N;
use std::fmt::Write;
macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }

type P2 = (f32, f32);

/// Ledvinklar i grader: 0 = rakt ner, positivt = framåt (+x). Knä/armbåge relativt överdelen.
#[derive(Clone, Copy, Debug)]
pub struct Pose { pub ben_f: (f32, f32), pub ben_b: (f32, f32), pub arm_f: (f32, f32), pub arm_b: (f32, f32), pub luta: f32 }

pub fn pose(namn: &str) -> Pose {
    let p = |bf: (f32, f32), bb: (f32, f32), af: (f32, f32), ab: (f32, f32), luta: f32| Pose { ben_f: bf, ben_b: bb, arm_f: af, arm_b: ab, luta };
    match namn {
        "ga" => p((20., -6.), (-18., -28.), (-16., 12.), (20., 18.), 2.),
        "springa" => p((48., -60.), (-34., -75.), (-35., 95.), (55., 85.), 8.),
        "peka" => p((4., 0.), (-4., 0.), (82., 4.), (-8., 10.), 0.),
        "vinka" => p((4., 0.), (-4., 0.), (140., 30.), (-8., 10.), 0.),
        "armar_upp" => p((6., 0.), (-6., 0.), (155., 10.), (-155., -10.), 0.),
        "hoppa" => p((35., -85.), (5., -95.), (150., 10.), (-150., -10.), 0.),
        "tanka" => p((4., 0.), (-4., 0.), (25., 145.), (-8., 10.), 0.),
        "halla" => p((4., 0.), (-4., 0.), (50., 40.), (-8., 10.), 0.),
        "sitta" => p((88., -88.), (82., -88.), (35., 40.), (20., 30.), -4.),
        "knaboja" => p((85., -85.), (0., -92.), (45., 50.), (-5., 20.), 6.),
        "be" => p((85., -85.), (0., -92.), (55., 120.), (40., 120.), 4.),
        // ridning: låret snett framåt-nedåt längs djurets sida, underbenet hänger rakt ner
        "rida" => p((38., -44.), (30., -40.), (40., 50.), (20., 40.), 2.),
        // stående varianter så att kopior inte ser likadana ut
        "vila" => p((5., 0.), (-5., 0.), (-14., -48.), (14., 48.), 0.),
        "hoft" => p((6., 0.), (-3., 0.), (10., 10.), (-38., 78.), 2.),
        "lyssna" => p((3., 0.), (-7., 0.), (22., 35.), (-6., 6.), -2.),
        _ => p((4., 0.), (-4., 0.), (10., 8.), (-10., 8.), 0.),
    }
}

const L_LAR: f32 = 25.0; const L_SKEN: f32 = 25.0; const L_OVERARM: f32 = 19.0; const L_UNDERARM: f32 = 18.0;
fn led(fr: P2, len: f32, grad: f32) -> P2 { let a = grad.to_radians(); (fr.0 + len * a.sin(), fr.1 + len * a.cos()) }

struct Skelett { hoft_f: P2, hoft_b: P2, kna_f: P2, kna_b: P2, fot_f: P2, fot_b: P2, axel_f: P2, axel_b: P2, armb_f: P2, armb_b: P2, hand_f: P2, hand_b: P2, hals: P2, huvud: P2 }

fn skelett(ps: &Pose) -> Skelett {
    let hoft = (0.0f32, -52.0f32);
    let luta = ps.luta.to_radians();
    // överkroppen lutar kring höften
    let upp = |dy: f32, dx: f32| (hoft.0 + dx + (-dy) * luta.sin(), hoft.1 + dy * luta.cos());
    let hals = upp(-28.0, 0.0);
    // framifrån: breda axlar så att armarna hänger utanför kroppen
    let (axel_f, axel_b) = (upp(-25.0, 10.5), upp(-25.0, -10.5));
    let huvud = upp(-41.0, 2.0);
    let (hoft_f, hoft_b) = ((hoft.0 + 5.0, hoft.1), (hoft.0 - 5.0, hoft.1));
    let kna_f = led(hoft_f, L_LAR, ps.ben_f.0); let fot_f = led(kna_f, L_SKEN, ps.ben_f.0 + ps.ben_f.1);
    let kna_b = led(hoft_b, L_LAR, ps.ben_b.0); let fot_b = led(kna_b, L_SKEN, ps.ben_b.0 + ps.ben_b.1);
    let armb_f = led(axel_f, L_OVERARM, ps.arm_f.0); let hand_f = led(armb_f, L_UNDERARM, ps.arm_f.0 + ps.arm_f.1);
    let armb_b = led(axel_b, L_OVERARM, ps.arm_b.0); let hand_b = led(armb_b, L_UNDERARM, ps.arm_b.0 + ps.arm_b.1);
    let mut s = Skelett { hoft_f, hoft_b, kna_f, kna_b, fot_f, fot_b, axel_f, axel_b, armb_f, armb_b, hand_f, hand_b, hals, huvud };
    // ställ figuren på marken: lägsta fot/knä => y = 0
    let lagst = [s.fot_f.1, s.fot_b.1, s.kna_f.1, s.kna_b.1].iter().cloned().fold(f32::MIN, f32::max) + 1.5;
    for q in [&mut s.hoft_f, &mut s.hoft_b, &mut s.kna_f, &mut s.kna_b, &mut s.fot_f, &mut s.fot_b, &mut s.axel_f, &mut s.axel_b, &mut s.armb_f, &mut s.armb_b, &mut s.hand_f, &mut s.hand_b, &mut s.hals, &mut s.huvud] { q.1 -= lagst; }
    s
}

fn lem(s: &mut String, pts: &[P2], farg: &str, bredd: f32) { lem_cap(s, pts, farg, bredd, "round") }
fn lem_cap(s: &mut String, pts: &[P2], farg: &str, bredd: f32, cap: &str) {
    let mut d = String::new();
    for (i, q) in pts.iter().enumerate() { w!(d, "{}{} {}", if i == 0 { "M" } else { "L" }, N(q.0), N(q.1)); }
    w!(s, r#"<path d="{d}" fill="none" stroke="{farg}" stroke-width="{}" stroke-linecap="{cap}" stroke-linejoin="round"/>"#, N(bredd));
}
/// Fot vid fotleden, pekar framåt (+x). Sko: rundad tå och platt sula. Sandal: hudfärgad fot, sula och rem.
fn fot(s: &mut String, f: P2, sko: Option<&str>, hud: &str, ner: bool) {
    if !ner { return; }
    let (x, y) = f;
    // häl bakom fotleden, vristen sluttar ner mot rundade tår
    let form = format!("M{} {}Q{} {} {} {}Q{} {} {} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z", N(x - 3.2), N(y - 4.0), N(x + 1.0), N(y - 6.0), N(x + 4.0), N(y - 3.6), N(x + 9.0), N(y - 2.4), N(x + 10.5), N(y - 0.6), N(x + 11.2), N(y + 1.0), N(x + 9.5), N(y + 1.0), N(x - 1.0), N(y + 1.0), N(x - 4.4), N(y + 0.8), N(x - 4.2), N(y - 1.6));
    match sko {
        Some(c) => { w!(s, r#"<path d="{form}" fill="{c}"/>"#); }
        None => {
            // sandal: hudfärgad fot på en ljus sula, en smal rem över vristen (inga mörka streck som blir en svart klump)
            w!(s, r#"<path d="M{} {}H{}" stroke="{}" stroke-width="2" stroke-linecap="round"/><path d="{form}" fill="{hud}"/><path d="M{} {}Q{} {} {} {}" stroke="{}" stroke-width="1.3" fill="none"/>"#, N(x - 4.0), N(y + 1.6), N(x + 11.0), p("brun_ljus"), N(x + 1.5), N(y - 4.6), N(x + 3.5), N(y - 1.0), N(x + 5.5), N(y - 3.2), p("brun"));
        }
    }
}

pub fn figur(namn: &str, mods: &Mods, pose_namn: &str, uttryck: &str) -> Form {
    let u = utseende(namn, mods);
    let ps = pose(pose_namn);
    let k = skelett(&ps);
    let sv = p("svart");
    let lang_plagg = u.tunika.is_some() || u.kjol;
    let sittande = matches!(pose_namn, "sitta" | "knaboja" | "be" | "rida");
    let plagg = u.tunika.unwrap_or(u.troja);
    let arm_farg = u.tunika.unwrap_or(u.troja);
    let ben_farg = if lang_plagg && !sittande { u.hud } else if lang_plagg { plagg } else { u.byxa };
    // biblisk: sandaler (hudfärgad fot); annars skor
    let sko: Option<&str> = if u.tunika.is_some() { None } else { Some(sv) };
    let rida = pose_namn == "rida";
    let mut s = String::new();

    // 1. bakre arm + hand
    lem(&mut s, &[k.axel_b, k.armb_b, k.hand_b], arm_farg, 7.0);
    w!(s, r#"<circle cx="{}" cy="{}" r="3.7" fill="{}"/>"#, N(k.hand_b.0), N(k.hand_b.1), u.hud);
    // 2. bakre ben (döljs av djuret när figuren rider)
    if !rida {
        lem_cap(&mut s, &[k.hoft_b, k.kna_b, k.fot_b], ben_farg, if lang_plagg && !sittande { 6.5 } else { 9.5 }, if sittande { "round" } else { "butt" });
        fot(&mut s, k.fot_b, sko, u.hud, (k.fot_b.1 - k.kna_b.1).abs() > 8.0);
    }
    // 3. långt hår / duk bakom ryggen
    let hc = k.huvud;
    if let Some(d) = u.duk { w!(s, r#"<path d="M{} {}C{} {} {} {} {} {}L{} {}C{} {} {} {} {} {}Z" fill="{d}"/>"#, N(hc.0 - 12.), N(hc.1 - 4.), N(hc.0 - 17.), N(hc.1 + 16.), N(hc.0 - 15.), N(hc.1 + 26.), N(hc.0 - 9.), N(hc.1 + 30.), N(hc.0 + 2.), N(hc.1 + 26.), N(hc.0 + 4.), N(hc.1 + 16.), N(hc.0 + 3.), N(hc.1 + 8.), N(hc.0 - 12.), N(hc.1 - 4.)); }
    else if u.langt_har { w!(s, r#"<path d="M{} {}C{} {} {} {} {} {}L{} {}C{} {} {} {} {} {}Z" fill="{}"/>"#, N(hc.0 - 12.), N(hc.1 - 6.), N(hc.0 - 16.), N(hc.1 + 12.), N(hc.0 - 14.), N(hc.1 + 22.), N(hc.0 - 6.), N(hc.1 + 24.), N(hc.0 + 3.), N(hc.1 + 20.), N(hc.0 + 4.), N(hc.1 + 12.), N(hc.0 + 2.), N(hc.1 + 4.), N(hc.0 - 12.), N(hc.1 - 6.), u.har); }
    // 4. främre ben (byxor/bara ben; under långa plagg)
    lem_cap(&mut s, &[k.hoft_f, k.kna_f, k.fot_f], ben_farg, if lang_plagg && !sittande { 6.5 } else { 9.5 }, if sittande { "round" } else { "butt" });
    fot(&mut s, k.fot_f, sko, u.hud, (k.fot_f.1 - k.kna_f.1).abs() > 8.0);
    // hals under kläderna
    lem(&mut s, &[k.hals, (k.huvud.0 - 1.0, k.huvud.1 + 8.0)], u.hud, 7.0);
    // 5. kropp och kläder
    let (af, ab) = (k.axel_f, k.axel_b);
    let mitt_h = ((k.hoft_f.0 + k.hoft_b.0) / 2.0, k.hoft_f.1);
    if lang_plagg && !sittande {
        // fållen följer benen: bredare när figuren går
        let x0 = k.fot_b.0.min(k.fot_f.0).min(mitt_h.0 - 9.0) - 4.0;
        let x1 = k.fot_b.0.max(k.fot_f.0).max(mitt_h.0 + 9.0) + 4.0;
        let fall = -9.0f32.max(k.fot_f.1.min(k.fot_b.1) - 9.0);
        w!(s, r#"<path d="M{} {}Q{} {} {} {}L{} {}C{} {} {} {} {} {}L{} {}Q{} {} {} {}Z" fill="{plagg}"/>"#,
            N(ab.0 - 1.5), N(ab.1 + 1.), N((af.0 + ab.0) / 2.), N(af.1 - 4.), N(af.0 + 1.5), N(af.1 + 1.),
            N(mitt_h.0 + 10.), N(mitt_h.1), N(mitt_h.0 + 11.), N(mitt_h.1 + 16.), N(x1 - 2.), N(fall - 14.), N(x1), N(fall),
            N(x0), N(fall), N((x0 + x1) / 2.), N(fall + 3.), N(mitt_h.0 - 10.), N(mitt_h.1));
        // veck: två mjuka linjer
        w!(s, r#"<path d="M{} {}q2 14 {} {}M{} {}q-1 12 {} {}" stroke="{sv}" stroke-width="1.2" fill="none" opacity=".35"/>"#, N(mitt_h.0 + 2.), N(mitt_h.1 + 8.), N(x1 * 0.4), N(fall - mitt_h.1 - 10.), N(mitt_h.0 - 4.), N(mitt_h.1 + 10.), N(x0 * 0.3), N(fall - mitt_h.1 - 12.));
    } else {
        w!(s, r#"<path d="M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z" fill="{plagg}"/>"#,
            N(ab.0 - 1.5), N(ab.1 + 1.), N((af.0 + ab.0) / 2.), N(af.1 - 4.), N(af.0 + 1.5), N(af.1 + 1.),
            N(mitt_h.0 + 10.), N(mitt_h.1 + 3.), N(mitt_h.0), N(mitt_h.1 + 6.), N(mitt_h.0 - 10.), N(mitt_h.1 + 3.));
        if lang_plagg && sittande { w!(s, r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{plagg}"/>"#, N(mitt_h.0 - 10.), N(mitt_h.1 - 2.), N(k.kna_f.0 + 4.), N(k.kna_f.1 - 5.), N(k.kna_f.0 + 4.), N(k.kna_f.1 + 5.), N(mitt_h.0 - 9.), N(mitt_h.1 + 6.)); }
    }
    if u.tunika.is_some() { w!(s, r#"<path d="M{} {}Q{} {} {} {}" stroke="{}" stroke-width="3" fill="none"/>"#, N(mitt_h.0 - 10.), N(mitt_h.1 - 1.), N(mitt_h.0), N(mitt_h.1 + 2.), N(mitt_h.0 + 10.), N(mitt_h.1 - 1.), u.band); }
    // 6. mantel över bakre axeln, ner längs ryggen
    if let Some(mn) = u.mantel {
        let ned = if sittande { mitt_h.1 + 4.0 } else { -20.0 };
        w!(s, r#"<path d="M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="{mn}"/>"#, N(af.0 + 1.), N(af.1), N((af.0 + ab.0) / 2.), N(af.1 - 5.), N(ab.0 - 3.), N(ab.1 + 1.), N(mitt_h.0 - 13.), N(ned), N(mitt_h.0 - 4.), N(ned + 4.), N(mitt_h.0 + 2.), N(mitt_h.1 - 8.), N(af.0 + 2.), N(af.1 + 14.), N(af.0 + 1.), N(af.1));
    }
    // 7. huvud (halsen är redan ritad under kläderna)
    let kh = if u.barn { 1.12 } else { 1.0 };
    let mut h = String::new();
    // öra först (bakom ansiktet, bara kanten syns) – inte under duk
    if u.duk.is_none() { w!(h, r#"<ellipse cx="-10.4" cy="1.5" rx="2.6" ry="3.6" fill="{}"/>"#, u.hud); }
    // ansiktsoval
    w!(h, r#"<ellipse cx="0" cy="0" rx="11.5" ry="13" fill="{}"/>"#, u.hud);
    // hår / duk framtill
    if let Some(d) = u.duk {
        w!(h, r#"<path d="M-13 6C-15 -12 -2 -17 8 -15C14 -13 15 -8 13 -6C8 -9 2 -9 -3 -7C-8 -4 -10 2 -9 8Z" fill="{d}"/><path d="M-11 -6Q2 -14 13 -7" stroke="{}" stroke-width="2.6" fill="none"/>"#, u.band);
    } else if u.gammal && !u.kvinna {
        w!(h, r#"<path d="M-12 2C-13 -6 -10 -9 -7 -9L-6 -3C-8 -2 -9 0 -9 4Z" fill="{}"/>"#, u.har);
    } else {
        w!(h, r#"<path d="M-12 4C-14 -12 2 -18 10 -13C13 -11 13 -8 12 -6C8 -9 3 -9 -1 -7C-5 -5 -7 -2 -8 3Z" fill="{}"/>"#, u.har);
    }
    // skägg
    if u.skagg { w!(h, r#"<path d="M-6 3C-5 13 2 17 7 15C11 13 12 8 11.5 3C9 7 6 8 3 7C0 7 -3 5 -6 3Z" fill="{}"/>"#, u.har); }
    // ögonbryn efter uttryck
    let (b1, b2) = match uttryck { "arg" => ((-1.5, 0.), (1.5, -0.)), "ledsen" | "radd" => ((1.2, 0.), (-1.2, 0.)), "forvanad" => ((-0.6, -1.5), (-0.6, -1.5)), _ => ((0., 0.), (0., 0.)) };
    w!(h, r#"<path d="M0 {}L4 {}M6 {}L9.4 {}" stroke="{}" stroke-width="1.3" stroke-linecap="round"/>"#, N(-5.5 + b1.1 + b1.0), N(-5.8 + b1.1 - b1.0), N(-5.8 + b2.1 - b2.0), N(-5.5 + b2.1 + b2.0), if u.duk.is_some() || u.gammal { u.band } else { u.har });
    // ögon
    match uttryck {
        "kar" => { w!(h, r#"<path d="M0.4 -1.5q1.6-1.8 3.2 0M6 -1.5q1.6-1.8 3.2 0" stroke="{sv}" stroke-width="1.3" fill="none"/>"#); }
        _ => { let ry = if uttryck == "forvanad" { 2.6 } else { 2.0 }; w!(h, r##"<ellipse cx="2" cy="-1.5" rx="1.5" ry="{ry}" fill="{sv}"/><ellipse cx="7.6" cy="-1.5" rx="1.4" ry="{ry}" fill="{sv}"/><circle cx="2.4" cy="-2.2" r=".5" fill="#fff"/><circle cx="8" cy="-2.2" r=".5" fill="#fff"/>"##); }
    }
    // näsa på profilsidan
    w!(h, r#"<path d="M9 -0.5Q11.2 2.2 9.3 3" stroke="{}" stroke-width=".9" fill="none" stroke-linecap="round" opacity=".55"/>"#, p("brun_mork"));
    // mun
    let rm = p("rod_mork");
    match uttryck {
        "glad" => { w!(h, r#"<path d="M2.5 6.5Q6 10 9 6.5Z" fill="{rm}"/>"#); }
        "kar" => { w!(h, r#"<path d="M3.5 7Q6 9.3 8.6 7" stroke="{sv}" stroke-width="1.2" fill="none"/>"#); }
        "ledsen" => { w!(h, r#"<path d="M3.5 9Q6 6.6 8.6 9" stroke="{sv}" stroke-width="1.2" fill="none"/>"#); }
        "arg" => { w!(h, r#"<path d="M3.5 8.4L8.6 7.6" stroke="{sv}" stroke-width="1.5"/>"#); }
        "forvanad" => { w!(h, r#"<ellipse cx="6.4" cy="8" rx="1.8" ry="2.4" fill="{rm}"/>"#); }
        "radd" => { w!(h, r#"<path d="M3 8.5q1.2-1.4 2.4 0t2.4 0t2.2 0" stroke="{sv}" stroke-width="1.1" fill="none"/>"#); }
        "prata" => { w!(h, r#"<path d="M3.4 6.8Q6 9.8 8.8 6.8Q6 8 3.4 6.8Z" fill="{rm}"/>"#); }
        _ => { w!(h, r#"<path d="M3.8 7.4Q6 8.4 8.4 7.4" stroke="{sv}" stroke-width="1.2" fill="none"/>"#); }
    }
    if matches!(uttryck, "glad" | "kar") { w!(h, r#"<ellipse cx="7.4" cy="3.5" rx="2.2" ry="1.4" fill="{}" opacity=".6"/>"#, p("rosa")); }
    match u.hatt {
        Some("krona") => { w!(h, r#"<path d="M-9 -11L-9 -22L-3 -16L1 -25L5 -16L11 -22L11 -11Z" fill="{}"/>"#, p("gul")); }
        Some("hatt") => { w!(h, r#"<path d="M-17 -9L17 -9L17 -12L10 -12L10 -26L-10 -26L-10 -12L-17 -12Z" fill="{}"/>"#, p("mork")); }
        Some("keps") => { w!(h, r#"<path d="M-13 -4C-13 -18 11 -18 12 -6L23 -4L12 -2Z" fill="{}"/>"#, u.troja); }
        _ => {}
    }
    w!(s, r#"<g transform="translate({} {}) scale({kh})">{h}</g>"#, N(hc.0), N(hc.1));
    // 8. främre arm överst; handen även separat för föremål i handen
    lem(&mut s, &[af, k.armb_f, k.hand_f], arm_farg, 7.0);
    let hand_svg = format!(r#"<circle cx="{}" cy="{}" r="3.9" fill="{}"/>"#, N(k.hand_f.0), N(k.hand_f.1), u.hud);
    s.push_str(&hand_svg);

    let topp = hc.1 - 14.0 * kh - if u.hatt.is_some() { 10.0 } else { 0.0 };
    let h_tot = -topp;
    let k_barn = if u.barn { 0.74 } else { 1.0 };
    let svg = if u.barn { format!(r#"<g transform="scale(.74)">{s}</g>"#) } else { s };
    let hand_svg = if u.barn { format!(r#"<g transform="scale(.74)">{hand_svg}</g>"#) } else { hand_svg };
    Form { svg, w: 44.0 * k_barn, h: h_tot * k_barn, krona: None, hand: (k.hand_f.0 * k_barn, k.hand_f.1 * k_barn), huvud: ((hc.0 + 4.0) * k_barn, hc.1 * k_barn), hand_svg: Some(hand_svg) }
}
