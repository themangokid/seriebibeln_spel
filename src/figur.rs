//! Figur 4: människa på ett 2D-skelett med ledvinklar, ritad som en serietecknares figur.
//! - Proportioner (efter figurteckningsguider): vuxen ≈ 6 huvuden hög. Man = trapets (axlar bredare än höfter),
//!   kvinna = timglas (smalare axlar, smal midja, höfter ≈ axlar, byst synlig i profil/tre kvart). Kvinnan är lite
//!   kortare och har mindre huvud, smalare armar och ben.
//! - Lemmar är avsmalnande former (lår → knä → vrist, överarm → armbåge → handled), inte jämntjocka streck.
//! - Händer: handflata (kil) + vante för fingrarna + tumme som droppe; slapp, öppen, pekande, knuten.
//! - Fötter: sandal med sula och remmar (bibliskt), annars sko; profil i tre kvart, framifrån i fram-vy.
//! - Kläder: silhuetten först. Tunikan hänger från axlarna, samlas i midjan (bälte/skärp) och faller till fållen,
//!   några få veck nedåt från bältet. Kvinnans klänning når vristerna, mannens tunika halva vaden.
//! - Ljus uppifrån höger: skuggsida (vänster/bak) får en mörkare remsa; bakre arm och ben är lite mörkare (djup).
//! - Tunna inre konturer (0,8) skiljer delar åt; den tjocka ytterkonturen kommer från rutans kontur-filter.
//! - Fast lagerordning: mantel bak → bakre arm → bakre ben → hår/duk bak → främre ben → kropp/kläder → mantelns
//!   framsida → hals + huvud → främre arm + hand. Främre handen finns också separat (`hand_svg`) för föremål i handen.
use crate::former::{utseende, Form, Utseende};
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
        "tala" => p((4., 0.), (-4., 0.), (38., 62.), (-6., 12.), 0.),
        // strid: angriparen höjer armen (vapnet) över huvudet, den andre håller armen framför sig
        "hugga" => p((22., -10.), (-16., -8.), (150., -55.), (-30., 20.), 6.),
        "skydd" => p((-6., 4.), (-22., -6.), (95., 55.), (40., 70.), -6.),
        // hela: armen framåt och lite nedåt mot den andre
        "hela" => p((6., 0.), (-4., 0.), (62., 18.), (-6., 12.), 4.),
        _ => p((4., 0.), (-4., 0.), (6., 14.), (-4., 12.), 0.),
    }
}

/// Handens form efter posen.
fn handtyp(pose: &str) -> (&'static str, &'static str) {
    match pose {
        "peka" => ("peka", "slapp"),
        "vinka" | "armar_upp" | "hoppa" => ("oppen", if pose == "vinka" { "slapp" } else { "oppen" }),
        "be" => ("oppen", "oppen"),
        "halla" | "rida" => ("grepp", "slapp"),
        "tala" => ("oppen", "slapp"),
        "hela" => ("oppen", "slapp"),
        "hugga" => ("knuten", "knuten"),
        "skydd" => ("oppen", "oppen"),
        "tanka" => ("knuten", "slapp"),
        "springa" => ("knuten", "knuten"),
        "hoft" => ("slapp", "knuten"),
        _ => ("slapp", "slapp"),
    }
}

/// Kroppsbyggnad i enheter (höften ligger 50 över marken). Halva bredder.
struct Kropp { ax: f32, br: f32, byst: f32, mi: f32, ho: f32, arm: [f32; 3], ben: [f32; 3], hals: f32, hs: f32 }
fn kropp(u: &Utseende) -> Kropp {
    if u.barn { return Kropp { ax: 9.5, br: 8.5, byst: 0.0, mi: 8.0, ho: 8.5, arm: [5.0, 4.2, 3.4], ben: [8.5, 6.0, 4.0], hals: 4.0, hs: 0.74 }; }
    if u.kvinna { Kropp { ax: 10.5, br: 9.2, byst: 3.3, mi: 6.9, ho: 11.6, arm: [5.4, 4.3, 3.2], ben: [10.8, 6.2, 3.7], hals: 4.2, hs: 0.62 } }
    else { Kropp { ax: 13.2, br: 11.4, byst: 0.9, mi: 9.6, ho: 9.3, arm: [7.0, 5.6, 4.1], ben: [10.2, 7.0, 4.4], hals: 5.4, hs: 0.66 } }
}

const L_LAR: f32 = 23.0; const L_SKEN: f32 = 24.0; const L_OVERARM: f32 = 17.0; const L_UNDERARM: f32 = 15.0;
fn led(fr: P2, len: f32, grad: f32) -> P2 { let a = grad.to_radians(); (fr.0 + len * a.sin(), fr.1 + len * a.cos()) }

struct Skelett { hoft_f: P2, hoft_b: P2, kna_f: P2, kna_b: P2, fot_f: P2, fot_b: P2, axel_f: P2, axel_b: P2, armb_f: P2, armb_b: P2, hand_f: P2, hand_b: P2, hals: P2, huvud: P2, mitt: P2, luta: f32 }

fn skelett(ps: &Pose, k: &Kropp, vy: &str) -> Skelett {
    let hoft = (0.0f32, -50.0f32);
    let luta = ps.luta.to_radians();
    let upp = |dy: f32, dx: f32| (hoft.0 + dx + (-dy) * luta.sin(), hoft.1 + dy * luta.cos());
    let tre = vy == "tre";
    // tre kvart: axlar och höfter syns smalare, bakre leden ligger bakom kroppen
    let (fa, fh) = if tre { (0.62, 0.45) } else { (1.0, 1.0) };
    let _ = fa;
    let (ax_f, ax_b) = if tre { (k.ax * 0.86 - k.arm[0] * 0.55, k.ax * 0.80 - k.arm[0] * 0.5) } else { (k.ax - k.arm[0] * 0.3, k.ax - k.arm[0] * 0.3) };
    let hx = (k.ho - k.ben[0] * 0.5) * fh;
    let hals = upp(-31.0, if tre { 1.0 } else { 0.0 });
    let (axel_f, axel_b) = (upp(-25.8, ax_f), upp(-25.8, -ax_b));
    let huvud = upp(-31.5 - 11.6 * k.hs / 0.66, if tre { 2.2 } else { 0.0 });
    let (hoft_f, hoft_b) = ((hoft.0 + hx, hoft.1), (hoft.0 - hx, hoft.1));
    let kna_f = led(hoft_f, L_LAR, ps.ben_f.0); let fot_f = led(kna_f, L_SKEN, ps.ben_f.0 + ps.ben_f.1);
    let kna_b = led(hoft_b, L_LAR, ps.ben_b.0); let fot_b = led(kna_b, L_SKEN, ps.ben_b.0 + ps.ben_b.1);
    let armb_f = led(axel_f, L_OVERARM, ps.arm_f.0); let hand_f = led(armb_f, L_UNDERARM, ps.arm_f.0 + ps.arm_f.1);
    let armb_b = led(axel_b, L_OVERARM, ps.arm_b.0); let hand_b = led(armb_b, L_UNDERARM, ps.arm_b.0 + ps.arm_b.1);
    let mut s = Skelett { hoft_f, hoft_b, kna_f, kna_b, fot_f, fot_b, axel_f, axel_b, armb_f, armb_b, hand_f, hand_b, hals, huvud, mitt: hoft, luta };
    // ställ figuren på marken: lägsta fot/knä => y = 0 (sulan)
    let lagst = [s.fot_f.1, s.fot_b.1, s.kna_f.1 - 3.0, s.kna_b.1 - 3.0].iter().cloned().fold(f32::MIN, f32::max) + 1.8;
    for q in [&mut s.hoft_f, &mut s.hoft_b, &mut s.kna_f, &mut s.kna_b, &mut s.fot_f, &mut s.fot_b, &mut s.axel_f, &mut s.axel_b, &mut s.armb_f, &mut s.armb_b, &mut s.hand_f, &mut s.hand_b, &mut s.hals, &mut s.huvud, &mut s.mitt] { q.1 -= lagst; }
    s
}

// ---------- geometri ----------
fn sub(a: P2, b: P2) -> P2 { (a.0 - b.0, a.1 - b.1) }
fn add(a: P2, b: P2) -> P2 { (a.0 + b.0, a.1 + b.1) }
fn mul(a: P2, k: f32) -> P2 { (a.0 * k, a.1 * k) }
fn norm(a: P2) -> P2 { let l = (a.0 * a.0 + a.1 * a.1).sqrt().max(1e-4); (a.0 / l, a.1 / l) }
fn pt(q: P2) -> String { format!("{} {}", N(q.0), N(q.1)) }

/// Mjuk kurva genom punkterna (Catmull-Rom → kubiska Bézier); börjar med "C" från pts[0] (pts[0] måste vara aktuell punkt).
fn glatt(pts: &[P2]) -> String {
    let mut d = String::new();
    for i in 0..pts.len().saturating_sub(1) {
        let p0 = if i == 0 { pts[0] } else { pts[i - 1] };
        let (p1, p2) = (pts[i], pts[i + 1]);
        let p3 = if i + 2 < pts.len() { pts[i + 2] } else { p2 };
        let c1 = add(p1, mul(sub(p2, p0), 1.0 / 6.0));
        let c2 = sub(p2, mul(sub(p3, p1), 1.0 / 6.0));
        w!(d, "C{} {} {}", pt(c1), pt(c2), pt(p2));
    }
    d
}

/// En lem som en enda avsmalnande form genom leder med bredder, rundade ändar.
fn lem_form(pts: &[P2], br: &[f32]) -> String {
    let n = pts.len();
    let dirs: Vec<P2> = (0..n - 1).map(|i| norm(sub(pts[i + 1], pts[i]))).collect();
    let nrm = |i: usize| -> P2 {
        let d = if i == 0 { dirs[0] } else if i == n - 1 { dirs[n - 2] } else { norm(add(dirs[i - 1], dirs[i])) };
        (-d.1, d.0)
    };
    let l: Vec<P2> = (0..n).map(|i| add(pts[i], mul(nrm(i), br[i] / 2.0))).collect();
    let r: Vec<P2> = (0..n).map(|i| sub(pts[i], mul(nrm(i), br[i] / 2.0))).collect();
    let (de, ds) = (dirs[n - 2], dirs[0]);
    let (re, rs) = (br[n - 1] * 0.5 * 1.33, br[0] * 0.5 * 1.33);
    let mut d = format!("M{}", pt(l[0]));
    for q in &l[1..] { w!(d, "L{}", pt(*q)); }
    w!(d, "C{} {} {}", pt(add(l[n - 1], mul(de, re))), pt(add(r[n - 1], mul(de, re))), pt(r[n - 1]));
    for q in r[..n - 1].iter().rev() { w!(d, "L{}", pt(*q)); }
    w!(d, "C{} {} {}Z", pt(sub(r[0], mul(ds, rs))), pt(sub(l[0], mul(ds, rs))), pt(l[0]));
    d
}

const LINJE: &str = "#3a2e26";
fn del(s: &mut String, d: &str, fyll: &str) { w!(s, r#"<path d="{d}" fill="{fyll}" stroke="{LINJE}" stroke-width=".8" stroke-linejoin="round"/>"#); }
fn skugga(s: &mut String, d: &str, styrka: f32) { w!(s, r##"<path d="{d}" fill="#1c140e" opacity="{}"/>"##, N(styrka)); }

// ---------- händer ----------
/// Hand i lokala koordinater: +x längs underarmen ut från handleden, tummen på -y (vänds för bakre handen).
fn hand(typ: &str, vid: P2, riktning: P2, skala: f32, hud: &str, spegel: bool) -> String {
    let vinkel = riktning.1.atan2(riktning.0).to_degrees();
    let mut h = String::new();
    let fl = "#8a5a3a";
    match typ {
        "oppen" => {
            w!(h, r#"<path d="M0 -2.1L4.2 -2.6L4.4 2.5L0 2Z" fill="{hud}" stroke="{LINJE}" stroke-width=".55"/>"#);
            for (y0, y1, l) in [(-1.8f32, -2.8f32, 4.4f32), (-0.6, -0.9, 4.9), (0.6, 1.0, 4.6), (1.7, 2.8, 3.7)] {
                w!(h, r#"<path d="{}" fill="{hud}" stroke="{LINJE}" stroke-width=".5"/>"#, lem_form(&[(4.0, y0), (4.0 + l, y1)], &[1.25, 1.05]));
            }
            w!(h, r#"<path d="{}" fill="{hud}" stroke="{LINJE}" stroke-width=".55"/>"#, lem_form(&[(0.8, -1.8), (3.0, -4.0), (5.0, -5.4)], &[2.1, 1.5, 1.2]));
        }
        "peka" => {
            w!(h, r#"<path d="{}" fill="{hud}" stroke="{LINJE}" stroke-width=".5"/>"#, lem_form(&[(4.0, -1.5), (9.6, -1.7)], &[1.35, 1.15]));
            w!(h, r#"<path d="M0 -2.2L4.6 -2.4Q6.6 -2.2 6.6 0.2Q6.4 2.5 4.4 2.5L0 2.1Z" fill="{hud}" stroke="{LINJE}" stroke-width=".55"/><path d="M4.9 -0.5H6.3M4.8 1H6.2" stroke="{fl}" stroke-width=".4" opacity=".7"/>"#);
            w!(h, r#"<path d="{}" fill="{hud}" stroke="{LINJE}" stroke-width=".5"/>"#, lem_form(&[(1.0, -1.6), (3.4, -2.9), (5.0, -2.0)], &[1.9, 1.4, 1.2]));
        }
        "knuten" | "grepp" => {
            w!(h, r#"<path d="M0 -2.3L3.8 -2.6Q6.4 -2.6 6.4 0Q6.4 2.6 3.8 2.6L0 2.2Z" fill="{hud}" stroke="{LINJE}" stroke-width=".55"/><path d="M5.2 -1.4L6.2 -1.4M5.3 0.1H6.3M5.2 1.5H6.2" stroke="{fl}" stroke-width=".4" opacity=".7"/>"#);
            w!(h, r#"<path d="{}" fill="{hud}" stroke="{LINJE}" stroke-width=".5"/>"#, lem_form(&[(1.2, -1.9), (3.6, -2.6), (5.4, -1.0)], &[2.0, 1.4, 1.2]));
        }
        _ => {
            // slapp: vante med lätt böjda fingrar, tummen ligger an
            w!(h, r#"<path d="M0 -2.1L4.4 -2.4Q7.6 -2.2 7.9 0.4Q7.7 2.7 5.2 2.5L0 2Z" fill="{hud}" stroke="{LINJE}" stroke-width=".55"/><path d="M4.8 -0.7Q6.2 -0.6 7.4 -0.3M4.8 0.8Q6.1 1 7.2 1.3" stroke="{fl}" stroke-width=".4" fill="none" opacity=".7"/>"#);
            w!(h, r#"<path d="{}" fill="{hud}" stroke="{LINJE}" stroke-width=".5"/>"#, lem_form(&[(0.8, -1.7), (3.2, -3.0), (5.2, -2.7)], &[2.0, 1.5, 1.2]));
        }
    }
    let sp = if spegel { " scale(1 -1)" } else { "" };
    format!(r#"<g transform="translate({} {}) rotate({}) scale({}){sp}">{h}</g>"#, N(vid.0), N(vid.1), N(vinkel), N(skala))
}

// ---------- fötter ----------
/// Fot vid vristen. vy "fram": foten pekar mot betraktaren; annars profil åt +x.
fn fot(s: &mut String, f: P2, sandal: bool, sko: &str, hud: &str, vy: &str, skala: f32) {
    let (sula, rem) = (p("brun_ljus"), p("brun_mork"));
    let mut g = String::new();
    if vy == "fram" {
        let topp = if sandal { hud } else { sko };
        w!(g, r#"<ellipse cx="0" cy="1.2" rx="3.9" ry="1.25" fill="{}" stroke="{LINJE}" stroke-width=".5"/>"#, if sandal { sula } else { p("mork") });
        w!(g, r#"<path d="M-3 0.8Q-3.4 -2.6 0 -3.4Q3.4 -2.6 3 0.8Z" fill="{topp}" stroke="{LINJE}" stroke-width=".6"/>"#);
        if sandal { w!(g, r#"<path d="M-2.8 -1.4Q0 -0.4 2.8 -1.4M-1.6 0.7v-.8M0 0.8v-.9M1.6 0.7v-.8" stroke="{rem}" stroke-width=".7" fill="none"/>"#); }
    } else {
        let topp = if sandal { hud } else { sko };
        // sula under hela foten
        w!(g, r#"<path d="M-3.6 0.4H10.2Q10.8 1.7 9.6 1.9H-3.4Q-4.2 1.2 -3.6 0.4Z" fill="{}" stroke="{LINJE}" stroke-width=".5"/>"#, if sandal { sula } else { p("mork") });
        // häl bakom vristen, vrist, rundade tår
        w!(g, r#"<path d="M-2.8 -3.8Q0 -5 2.4 -3.6Q5.8 -2.5 8.6 -1.4Q10.3 -0.6 9.9 0.5H-3.3Q-3.9 -1.2 -2.8 -3.8Z" fill="{topp}" stroke="{LINJE}" stroke-width=".6"/>"#);
        if sandal {
            w!(g, r#"<path d="M1.4 -4.2L3.4 0.3M5 -2.7L6.2 0.4M-2.7 -3Q-0.4 -1.8 1.6 -4.3" stroke="{rem}" stroke-width=".85" fill="none" stroke-linecap="round"/><path d="M8.6 -0.9v1.2M9.5 -0.6v1" stroke="{LINJE}" stroke-width=".35" opacity=".6"/>"#);
        } else {
            w!(g, r#"<path d="M1.2 -4Q2.8 -2.6 5.6 -2.3" stroke="{LINJE}" stroke-width=".5" fill="none" opacity=".6"/>"#);
        }
    }
    w!(s, r#"<g transform="translate({} {}) scale({})">{g}</g>"#, N(f.0), N(f.1), N(skala));
}

pub fn figur(namn: &str, mods: &Mods, pose_namn: &str, uttryck: &str) -> Form {
    // "pose@vy": vy = tre (tre kvart, standard), fram, bak
    let (pose_namn, vy) = pose_namn.split_once('@').unwrap_or((pose_namn, "tre"));
    let u = utseende(namn, mods);
    let kb = kropp(&u);
    let mut ps = pose(pose_namn);
    // framifrån/bakifrån: en ledig arm hänger med armbågen lite ut och underarmen in mot låret (inte utåt)
    if vy != "tre" {
        if ps.arm_f.0.abs() < 20.0 { ps.arm_f = (3.0, -11.0); }
        if ps.arm_b.0.abs() < 20.0 { ps.arm_b = (-3.0, 11.0); }
    } else if ps.arm_f.0.abs() < 20.0 { ps.arm_f = (3.0, 5.0); }
    let _ = kb;
    figur_med_pose(namn, mods, pose_namn, vy, ps, uttryck)
}

/// Samma figur men med en given pose (ledvinklar) – för mellanlägen i en rörelse (animation).
pub fn figur_med_pose(namn: &str, mods: &Mods, pose_namn: &str, vy: &str, ps: Pose, uttryck: &str) -> Form {
    let u = utseende(namn, mods);
    let kb = kropp(&u);
    let k = skelett(&ps, &kb, vy);
    let (tre, bak) = (vy == "tre", vy == "bak");
    let biblisk = u.tunika.is_some();
    let lang_plagg = biblisk || u.kjol;
    let sittande = matches!(pose_namn, "sitta" | "knaboja" | "be" | "rida");
    let rida = pose_namn == "rida";
    let plagg = u.tunika.unwrap_or(u.troja);
    let (ht_f, ht_b) = handtyp(pose_namn);
    let mut s = String::new();

    // överkroppen kring höften (lutar med posen)
    let m = k.mitt;
    let upp = |dy: f32, dx: f32| (m.0 + dx + (-dy) * k.luta.sin(), m.1 + dy * k.luta.cos());
    // fållen: kvinnans klänning till vristerna, mannens tunika till halva vaden, kjol till knät
    let fot_y = k.fot_f.1.min(k.fot_b.1);
    let fall = if u.kjol && !biblisk { k.kna_f.1.min(k.kna_b.1) + 3.0 } else if u.kvinna { fot_y - 2.6 } else { (k.kna_f.1.min(k.kna_b.1) + fot_y) * 0.5 + 1.0 };
    let (x0, x1) = {
        let a = k.fot_b.0.min(k.fot_f.0).min(k.kna_b.0).min(m.0 - kb.ho) - if u.kvinna { 4.5 } else { 3.0 };
        let b = k.fot_b.0.max(k.fot_f.0).max(k.kna_f.0).max(m.0 + kb.ho) + if u.kvinna { 4.5 } else { 3.0 };
        (a.max(m.0 - kb.ho - 8.0), b.min(m.0 + kb.ho + 8.0))
    };

    // 0. mantel bakom kroppen (syns vid sidorna och nertill)
    if let Some(mn) = u.mantel {
        let ned = if sittande { m.1 + 2.0 } else { fall - 5.0 };
        let (a, b) = (upp(-29.0, -kb.ax - 1.0), upp(-29.0, kb.ax * if tre { 0.5 } else { 1.0 } + 1.0));
        let d = format!("M{}Q{} {} {}L{} {}Q{} {} {}Z", pt(a), pt(upp(-32.5, 0.0)), N(b.0), N(b.1), N(b.0 + 3.0), N(ned), N((a.0 + b.0) / 2.0), N(ned + 2.5), pt((a.0 - 5.0, ned)));
        del(&mut s, &d, mn);
        skugga(&mut s, &d, 0.18);
    }
    // 1. bakre arm + hand (mörkare: längre bort)
    let arm_lem = |s: &mut String, a: P2, b: P2, c: P2, mork: bool, typ: &str, spegel: bool| {
        let br = [kb.arm[0], kb.arm[1], kb.arm[2]];
        let underarm = if biblisk { u.hud } else { plagg };
        let d = lem_form(&[a, b, c], &br);
        del(s, &d, underarm);
        // ärm: bibliskt till strax nedanför armbågen, vid mynning; annars hela armen
        if biblisk {
            let e = add(b, mul(norm(sub(c, b)), 2.6));
            let d2 = lem_form(&[a, b, e], &[br[0] + 0.6, br[1] + 1.4, br[1] + 2.6]);
            del(s, &d2, plagg);
        }
        let rikt = norm(sub(c, b));
        let hs = hand(typ, c, rikt, if u.kvinna { 0.85 } else { 1.0 }, u.hud, spegel);
        s.push_str(&hs);
        if mork { skugga(s, &d, 0.16); }
        hs
    };
    if tre { arm_lem(&mut s, k.axel_b, k.armb_b, k.hand_b, true, ht_b, true); }
    // 2. bakre ben (döljs av djuret när figuren rider)
    let ben_farg = if lang_plagg { u.hud } else { u.byxa };
    // sittande i långt plagg: tyget ligger över låret och hänger ner från knät
    let kna_drapering = |s: &mut String, h: P2, kn: P2, fo: P2| {
        if !(lang_plagg && sittande) { return; }
        let t = kb.ben[0] * 0.5 + 1.6;
        let lar = lem_form(&[h, kn], &[kb.ben[0] + 3.2, kb.ben[1] + 3.0]);
        del(s, &lar, plagg);
        let ner = norm(sub(fo, kn));
        let drop = if u.kvinna { (fo.1 - kn.1) * 0.85 } else { (fo.1 - kn.1) * 0.45 };
        let fram_k = add(kn, (t * 0.7, -t * 0.4));
        let d = format!("M{}L{} {}Q{} {} {}L{} {}Z", pt(add(kn, (-t, -t * 0.6))), N(fram_k.0 + 1.0), N(fram_k.1), N(fram_k.0 + 2.5 + ner.0 * drop * 0.5), N(kn.1 + drop * 0.6), pt((fram_k.0 + 2.0 + ner.0 * drop, kn.1 + drop)), N(kn.0 - t * 0.6 + ner.0 * drop), N(kn.1 + drop - 1.0));
        del(s, &d, plagg);
        w!(s, r#"<path d="M{}l{} {}M{}l{} {}" stroke="{LINJE}" stroke-width=".6" opacity=".4"/>"#, pt(add(kn, (0.5, 1.0))), N(ner.0 * drop * 0.8), N(drop * 0.8), pt(add(kn, (-2.0, 1.0))), N(ner.0 * drop * 0.7 - 1.0), N(drop * 0.75));
    };
    let skala_fot = if u.kvinna { 0.88 } else { 1.0 };
    let sko = p(if u.kvinna { "brun" } else { "mork" });
    let fotvy = if vy == "fram" && !sittande { "fram" } else { "profil" };
    if !rida {
        let d = lem_form(&[k.hoft_b, k.kna_b, k.fot_b], &kb.ben);
        del(&mut s, &d, ben_farg);
        if (k.fot_b.1 - k.kna_b.1).abs() > 8.0 { fot(&mut s, k.fot_b, biblisk, sko, u.hud, fotvy, skala_fot); }
        kna_drapering(&mut s, k.hoft_b, k.kna_b, k.fot_b);
        skugga(&mut s, &d, 0.16);
    }
    // 3. långt hår / duk bakom ryggen (i huvudets skala)
    let hc = k.huvud;
    let hsk = kb.hs * if u.barn { 1.12 } else { 1.0 };
    {
        let mut g = String::new();
        if let Some(d) = u.duk { w!(g, r#"<path d="M-13 -4C-19 16 -17 30 -10 36L0 33C1 18 1 10 0 6Z" fill="{d}" stroke="{LINJE}" stroke-width="1.1"/>"#); }
        else if u.langt_har && u.kvinna && u.frisyr % 2 == 1 {
            // fläta: hänger bakom axeln, flätade led som ovaler
            for i in 0..6 { let t = i as f32; w!(g, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="3.4" fill="{}" stroke="{LINJE}" stroke-width=".9" transform="rotate({} {} {})"/>"#, N(-9.0 + t * 0.4), N(6.0 + t * 5.6), N(3.4 - t * 0.25), u.har, N(if i % 2 == 0 { 18.0 } else { -18.0 }), N(-9.0 + t * 0.4), N(6.0 + t * 5.6)); }
            w!(g, r#"<path d="M-7.6 38l-1.6 4h3.2z" fill="{}"/>"#, u.band);
        }
        else if u.langt_har { w!(g, r#"<path d="M-12 -6C-17 12 -15 26 -6 30L0 26C1 14 0 8 -1 4Z" fill="{}" stroke="{LINJE}" stroke-width="1.1"/>"#, u.har); }
        else if !u.kvinna && !u.gammal && u.frisyr == 2 {
            // äldre mansfrisyr: håret samlat i en knut i nacken
            w!(g, r#"<circle cx="-11.5" cy="-1" r="4.2" fill="{}" stroke="{LINJE}" stroke-width="1"/>"#, u.har);
        }
        if !g.is_empty() { w!(s, r#"<g transform="translate({} {}) scale({})">{g}</g>"#, N(hc.0), N(hc.1), N(hsk)); }
    }
    // 4. främre ben
    {
        let d = lem_form(&[k.hoft_f, k.kna_f, k.fot_f], &kb.ben);
        del(&mut s, &d, ben_farg);
        if (k.fot_f.1 - k.kna_f.1).abs() > 8.0 { fot(&mut s, k.fot_f, biblisk, sko, u.hud, fotvy, skala_fot); }
    }
    // 5. kropp och kläder: konturpunkter (dy, dx) längs framsidan och baksidan
    let (ff, fb) = if tre { (0.86, 0.80) } else { (1.0, 1.0) };
    let bust_f = if bak { 0.0 } else if tre { kb.byst } else { kb.byst * 0.25 };
    let bust_b = if tre || bak { 0.0 } else { kb.byst * 0.25 };
    let rumpa = if u.kvinna && tre { 1.2 } else { 0.0 };
    let sida = |sgn: f32, f: f32, bust: f32, bak_hoft: f32, ut: f32| -> Vec<P2> {
        let x = |v: f32| sgn * (v * f + ut);
        vec![upp(-31.2, x(kb.hals * 0.62)), upp(-29.8, x(kb.ax - 3.2)), upp(-27.0, x(kb.ax)), upp(-22.5, x(kb.br)),
             upp(-19.0, x(kb.br + bust)), upp(-15.5, x(kb.mi + (kb.br - kb.mi) * 0.45 + bust * 0.3)), upp(-9.0, x(kb.mi)), upp(-2.0, x(kb.ho + bak_hoft))]
    };
    let ut = if lang_plagg || !u.kvinna { 0.7 } else { 0.4 };
    let fram_s = sida(1.0, ff, bust_f, 0.0, ut);
    let bak_s = sida(-1.0, fb, bust_b, rumpa, ut);
    let hals_d = |hals: &mut String| { let d = lem_form(&[k.hals, (hc.0 - 0.5, hc.1 + 4.0 * hsk / 0.66)], &[kb.hals, kb.hals * 0.9]); del(hals, &d, u.hud); skugga(hals, &d, 0.12); };
    hals_d(&mut s);
    // halsringning: liten båge framtill (ej bakifrån)
    let urringning = |pts: &mut String| {
        let (a, b) = (fram_s[0], bak_s[0]);
        let djup = if bak { 0.8 } else if u.kvinna { 3.0 } else { 2.2 };
        let mitt = upp(-31.0 + djup, if tre { 1.6 } else { 0.0 });
        w!(pts, "Q{} {}", pt(mitt), pt(a));
        let _ = b;
    };
    let mut d = format!("M{}", pt(bak_s[0]));
    urringning(&mut d);
    if lang_plagg && !sittande {
        // framsidan ner till höften, sedan fall till fållen
        let mut f = fram_s.clone();
        let hem_f = (x1, fall);
        f.push((x1 - 1.5, (fram_s[7].1 + fall) * 0.5 + 2.0));
        f.push(hem_f);
        d += &glatt(&f);
        // fållen: lätt våg
        let n = 5;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let x = x1 + (x0 - x1) * t;
            w!(d, "Q{} {} {} {}", N(x - (x0 - x1) / n as f32 * 0.5), N(fall + if i % 2 == 0 { -1.0 } else { 1.6 }), N(x), N(fall));
        }
        let mut b = vec![(x0, fall), (x0 + 1.5, (bak_s[7].1 + fall) * 0.5 + 2.0)];
        b.extend(bak_s.iter().rev().cloned());
        d += &glatt(&b);
    } else {
        // tröja/tunika till höften (sittande: kläderna täcker låren, ritade som ben)
        let mut f = fram_s.clone();
        let botten = upp(3.0, 0.0);
        f.push((fram_s[7].0 - 0.3, botten.1));
        d += &glatt(&f);
        w!(d, "L{} {}", N(bak_s[7].0 + 0.3), N(botten.1));
        let b: Vec<P2> = std::iter::once((bak_s[7].0 + 0.3, botten.1)).chain(bak_s.iter().rev().cloned()).collect();
        d += &glatt(&b);
    }
    d.push('Z');
    del(&mut s, &d, plagg);
    // skuggsida: en remsa längs kroppens kant bort från ljuset. Båda ritas; rutan visar den som passar
    // solens sida (data-sk="b" = baksidan, "f" = framsidan), se ruta::ljussida.
    {
        let slut_y = if lang_plagg && !sittande { fall } else { upp(3.0, 0.0).1 };
        for (sid, sgn, kontur, xh) in [("b", 1.0f32, &bak_s, if lang_plagg && !sittande { x0 } else { bak_s[7].0 }), ("f", -1.0, &fram_s, if lang_plagg && !sittande { x1 } else { fram_s[7].0 })] {
            let mut sk = format!("M{}", pt(kontur[1]));
            let kant: Vec<P2> = kontur[1..].iter().cloned().chain(std::iter::once((xh, slut_y))).collect();
            sk += &glatt(&kant);
            let inre: Vec<P2> = kant.iter().rev().map(|q| (q.0 + sgn * 3.6, q.1)).collect();
            w!(sk, "L{}", pt(inre[0]));
            sk += &glatt(&inre);
            sk.push('Z');
            let dolj = if sid == "f" { r#" display="none""# } else { "" };
            w!(s, r#"<g data-sk="{sid}"{dolj}>"#);
            skugga(&mut s, &sk, 0.14);
            s.push_str("</g>");
        }
    }
    kna_drapering(&mut s, k.hoft_f, k.kna_f, k.fot_f);
    // byst: mjuk skugga under bysten (syns i tre kvart och framifrån), inte på män/barn/bakifrån
    if u.kvinna && !u.barn && !bak {
        if tre {
            let (a, b) = (upp(-16.0, kb.mi * 0.2), upp(-16.4, (kb.br + kb.byst) * ff + ut - 0.4));
            w!(s, r#"<path d="M{}Q{} {} {}" stroke="{LINJE}" stroke-width=".7" fill="none" opacity=".55"/>"#, pt(a), pt(upp(-14.6, kb.br * 0.6)), "", pt(b));
        } else {
            for sx in [-1.0f32, 1.0] { w!(s, r#"<path d="M{}Q{} {}" stroke="{LINJE}" stroke-width=".7" fill="none" opacity=".45"/>"#, pt(upp(-16.2, sx * 1.2)), pt(upp(-14.8, sx * 4.5)), pt(upp(-16.8, sx * (kb.br - 0.5)))); }
        }
    }
    // bälte/skärp i midjan (kvinna: högre, smalare midja) och veck nedåt från bältet
    let by = if u.kvinna { -9.5 } else { -6.0 };
    let bw = |sgn: f32| sgn * if sgn > 0.0 { (if u.kvinna { kb.mi } else { kb.mi + (kb.ho - kb.mi) * 0.4 }) * ff + ut } else { (if u.kvinna { kb.mi } else { kb.mi + (kb.ho - kb.mi) * 0.4 }) * fb + ut };
    if biblisk || u.kjol {
        let (a, b) = (upp(by, bw(-1.0)), upp(by, bw(1.0)));
        w!(s, r#"<path d="M{}Q{} {}L{}Q{} {}Z" fill="{}" stroke="{LINJE}" stroke-width=".6"/>"#, pt(add(a, (0.0, -1.3))), pt(upp(by + 1.2 - 1.3, 0.0)), pt(add(b, (0.0, -1.3))), pt(add(b, (0.0, 1.3))), pt(upp(by + 1.2 + 1.3, 0.0)), pt(add(a, (0.0, 1.3))), u.band);
        if biblisk { w!(s, r#"<path d="M{}l-1 7M{}l1.2 6" stroke="{}" stroke-width="1.3" stroke-linecap="round"/>"#, pt(upp(by + 1.0, bw(1.0) * 0.4)), pt(upp(by + 1.0, bw(1.0) * 0.5)), u.band); }
    }
    if lang_plagg && !sittande {
        let topp = upp(by + 2.5, 0.0).1;
        for (xa, xb) in [(-0.45f32, -0.65f32), (0.1, 0.05), (0.55, 0.8)] {
            let (xs, xe) = (m.0 + xa * kb.ho, if xb < 0.0 { m.0 + xb * (m.0 - x0) } else { m.0 + xb * (x1 - m.0) });
            w!(s, r#"<path d="M{} {}Q{} {} {} {}" stroke="{LINJE}" stroke-width=".7" fill="none" opacity=".4"/>"#, N(xs), N(topp + 3.0), N(xs + (xe - xs) * 0.3), N((topp + fall) * 0.5), N(xe), N(fall - 1.5));
        }
    }
    // 6. manteln över axlarna, öppen framtill: två paneler som följer kroppens kant och faller mot fållen.
    //    Bakifrån täcker den hela ryggen. I tre kvart är bakre panelen bred och den främre bara en smal kant.
    if let Some(mn) = u.mantel {
        let ned = if sittande { m.1 + 3.0 } else { fall - 4.0 };
        let panel = |s: &mut String, kant: &[P2], sgn: f32, inner: f32, x_ned: f32| {
            // ytterkant: kroppens kontur lite utanför; innerkant: från halsen ner mot fållen
            let mut d = format!("M{}", pt(add(kant[0], (sgn * 0.5, 0.0))));
            let mut yt: Vec<P2> = kant[1..].iter().map(|q| add(*q, (sgn * 1.6, 0.0))).collect();
            yt.insert(0, add(kant[0], (sgn * 0.5, 0.0)));
            yt.push((x_ned + sgn * 1.0, ned));
            d += &glatt(&yt);
            let botten_inner = (x_ned - sgn * inner, ned + 1.5);
            w!(d, "Q{} {} {}", N((x_ned + botten_inner.0) / 2.0), N(ned + 2.8), pt(botten_inner));
            let inre = vec![botten_inner, upp(-12.0, sgn * (kb.mi * 0.55).max(inner * 0.3)), upp(-24.0, sgn * kb.hals * 0.9), add(kant[0], (sgn * -0.2, 0.6))];
            d += &glatt(&inre);
            d.push('Z');
            del(s, &d, mn);
            if u.ranka { w!(s, r#"<path d="{}" stroke="{}" stroke-width="1.3" fill="none" opacity=".75"/>"#, format!("M{}{}", pt(inre[0]), glatt(&inre)), u.band); }
            d
        };
        let xb = if lang_plagg && !sittande { x0 + 1.0 } else { bak_s[7].0 - 1.5 };
        let xf = if lang_plagg && !sittande { x1 - 1.0 } else { fram_s[7].0 + 1.5 };
        if bak {
            // hela ryggen
            let mut d = format!("M{}", pt(add(bak_s[0], (-1.0, -0.5))));
            let mut yt: Vec<P2> = bak_s[1..].iter().map(|q| add(*q, (-1.6, 0.0))).collect();
            yt.insert(0, add(bak_s[0], (-1.0, -0.5)));
            yt.push((xb - 1.0, ned));
            d += &glatt(&yt);
            w!(d, "Q{} {} {} {}", N(m.0), N(ned + 3.0), N(xf + 1.0), N(ned));
            let fr: Vec<P2> = std::iter::once((xf + 1.0, ned)).chain(fram_s[1..].iter().rev().map(|q| add(*q, (1.6, 0.0)))).chain(std::iter::once(add(fram_s[0], (1.0, -0.5)))).collect();
            d += &glatt(&fr);
            d.push('Z');
            del(&mut s, &d, mn);
            skugga(&mut s, &d, 0.06);
        } else {
            let db = panel(&mut s, &bak_s, -1.0, if tre { 7.0 } else { 5.5 }, xb);
            skugga(&mut s, &db, 0.10);
            panel(&mut s, &fram_s, 1.0, if tre { 2.2 } else { 5.5 }, xf);
        }
    }
    // 7. huvud i vald vy
    let h = rita_huvud(&u, vy, uttryck);
    w!(s, r#"<g transform="translate({} {}) scale({})">{h}</g>"#, N(hc.0), N(hc.1), N(hsk));
    // 8. främre arm överst; handen även separat för föremål i handen
    // framifrån och bakifrån hänger båda armarna utanför bålen: rita även den andra ovanpå kläderna
    if !tre { arm_lem(&mut s, k.axel_b, k.armb_b, k.hand_b, false, ht_b, true); }
    let hand_svg = arm_lem(&mut s, k.axel_f, k.armb_f, k.hand_f, false, ht_f, false);
    let hand_svg = format!("{hand_svg}");

    let topp = hc.1 - 15.0 * hsk - if u.hatt.is_some() { 10.0 } else { 0.0 } - if u.duk.is_some() { 2.0 } else { 0.0 };
    let h_tot = -topp;
    let k_barn = if u.barn { 0.74 } else { 1.0 };
    let k_kv = if u.kvinna { 0.95 } else { 1.0 };
    // kroppsbyggnad: bredd och längd per person (silhuetten skiljer folk åt)
    let (sb, sl) = (u.bredd * k_barn * k_kv, u.langd * k_barn * k_kv);
    let svg = format!(r#"<g transform="scale({} {})">{s}</g>"#, (sb * 1000.0).round() / 1000.0, (sl * 1000.0).round() / 1000.0);
    let hand_svg = format!(r#"<g transform="scale({} {})">{hand_svg}</g>"#, (sb * 1000.0).round() / 1000.0, (sl * 1000.0).round() / 1000.0);
    let hand_mitt = add(k.hand_f, mul(norm(sub(k.hand_f, k.armb_f)), 3.5));
    Form { svg, w: 44.0 * sb, h: h_tot * sl, krona: None, hand: (hand_mitt.0 * sb, hand_mitt.1 * sl), huvud: (hc.0 * sb, hc.1 * sl), hand_svg: Some(hand_svg) }
}

/// Huvudet i tre vyer: "tre" (tre kvart åt höger), "fram" (rakt framifrån), "bak" (bakifrån, inget ansikte).
/// Mannen: kantigare käke och haka, kraftigare bryn. Kvinnan: rundare haka, ögonfransar, läppar, aldrig skägg.
fn rita_huvud(u: &Utseende, vy: &str, uttryck: &str) -> String {
    let sv = p("svart");
    let (rx, ry) = u.ansikte;
    let mut h = String::new();
    let fram = vy == "fram";
    let man = !u.kvinna && !u.barn;
    // öron (bakom ansiktet); duk täcker dem
    if u.duk.is_none() {
        if fram || vy == "bak" { for sx in [-1.0f32, 1.0] { w!(h, r#"<ellipse cx="{}" cy="1.5" rx="2.6" ry="3.6" fill="{}" stroke="{LINJE}" stroke-width="1"/>"#, N(sx * (rx - 0.6)), u.hud); } }
        else { w!(h, r#"<ellipse cx="{}" cy="1.5" rx="2.6" ry="3.6" fill="{}" stroke="{LINJE}" stroke-width="1"/>"#, N(-rx + 1.6), u.hud); }
    }
    // ansikte: hjässa rund, käke kantig (man) eller mjuk (kvinna); i tre kvart sitter hakan framåt
    let (ox, sep) = if fram { (0.0, 4.4) } else { (4.8, 2.9) };
    let hx = if fram { 0.0 } else { ox * 0.55 };
    let kak = if man { 0.62 } else { 0.42 };
    let ansikte = format!("M{} 0C{} {} {} {} {} 0C{} {} {} {} {} {}C{} {} {} {} {} 0Z",
        N(-rx), N(-rx), N(-ry * 1.12), N(rx), N(-ry * 1.12), N(rx),
        N(rx), N(ry * kak), N(hx + rx * 0.45), N(ry), N(hx), N(ry),
        N(hx - rx * 0.5), N(ry), N(-rx), N(ry * kak), N(-rx));
    w!(h, r#"<path d="{ansikte}" fill="{}" stroke="{LINJE}" stroke-width="1.1"/>"#, u.hud);
    if vy == "bak" {
        // bakifrån: håret (eller duken) täcker nästan hela huvudet
        let f = u.duk.unwrap_or(u.har);
        if u.gammal && !u.kvinna && u.duk.is_none() { w!(h, r#"<path d="M{} 2Q{} {} 0 {}Q{} {} {} 2Q{} 8 0 9Q{} 8 {} 2Z" fill="{f}"/>"#, N(-rx), N(-rx), N(ry * 0.4), N(ry * 0.6), N(rx), N(ry * 0.4), N(rx), N(rx * 0.6), N(-rx * 0.6), N(-rx)); }
        else { w!(h, r#"<path d="M{} 6C{} {} {} {} 0 {}C{} {} {} {} {} 6Q{} {} 0 {}Q{} {} {} 6Z" fill="{f}" stroke="{LINJE}" stroke-width="1"/>"#, N(-rx - 0.5), N(-rx - 1.0), N(-ry * 0.9), N(-rx * 0.5), N(-ry - 2.0), N(-ry - 2.0), N(rx * 0.5), N(-ry - 2.0), N(rx + 1.0), N(-ry * 0.9), N(rx + 0.5), N(rx * 0.7), N(ry), N(ry + 2.0), N(-rx * 0.7), N(ry), N(-rx - 0.5)); }
        if u.duk.is_some() { w!(h, r#"<path d="M{} -6Q0 {} {} -6" stroke="{}" stroke-width="2.6" fill="none"/>"#, N(-rx), N(-ry - 4.0), N(rx), u.band); }
        return h;
    }
    let (oa, ob) = (ox - sep, ox + sep);
    // skägg: följer käklinjen under munnen, ogenomskinligt i hårfärg; munnen ritas ovanpå
    if u.skagg && man {
        let lang = match u.skaggtyp { 2 => 7.0, 0 => 2.6, _ => 1.0 };
        let (ve, he) = (-rx + 0.9, rx - 0.6);
        let top = 3.2;
        match u.skaggtyp {
            1 => {
                // stubb: tunn skugga över käken
                w!(h, r#"<path d="M{} 1C{} {} {} {} {} {}C{} {} {} {} {} 2Q{} 4 {} 5Q{} 4 {} 1Z" fill="{}" opacity=".35"/>"#, N(ve), N(ve), N(ry * 0.8), N(hx - 4.0), N(ry + 0.5), N(hx), N(ry + 0.5), N(hx + 5.0), N(ry + 0.5), N(he), N(ry * 0.7), N(he), N(ox + 4.0), N(ox), N(ox - 4.0), N(ve), u.har);
            }
            3 => {
                // mustasch + pipskägg
                w!(h, r#"<path d="M{} 6.4Q{} 4.4 {} 6.4Q{} 5.6 {} 6.4Z" fill="{}" stroke="{LINJE}" stroke-width=".6"/><path d="M{} 9.4Q{} {} {} 9.4Z" fill="{}" stroke="{LINJE}" stroke-width=".6"/>"#, N(ox - 4.2), N(ox + 1.0), N(ox + 5.4), N(ox + 1.0), N(ox - 4.2), u.har, N(hx - 2.6), N(hx), N(ry + 3.0), N(hx + 2.8), u.har);
            }
            _ => {
                w!(h, r#"<path d="M{} {top}C{} {} {} {} {} {}C{} {} {} {} {} {top}Q{} 4.6 {} 6Q{} 5.2 {} 6Q{} 4.4 {} {top}Z" fill="{}" stroke="{LINJE}" stroke-width=".8"/>"#,
                    N(ve), N(ve + 0.2), N(ry * 0.9 + lang * 0.4), N(hx - 5.0), N(ry + lang), N(hx + 0.5), N(ry + lang),
                    N(hx + 6.0), N(ry + lang), N(he + 0.4), N(ry * 0.7), N(he),
                    N(ox + 5.5), N(ox + 2.4), N(ox), N(ox - 3.2), N(-rx * 0.3), N(ve), u.har);
                // mustasch
                w!(h, r#"<path d="M{} 6.6Q{} 4.6 {} 6.6Q{} 5.8 {} 6.6Z" fill="{}" stroke="{LINJE}" stroke-width=".6"/>"#, N(ox - 4.3), N(ox + 0.8), N(ox + 5.4), N(ox + 0.8), N(ox - 4.3), u.har);
            }
        }
    }
    // hår/duk framtill
    if let Some(d) = u.duk {
        if fram { w!(h, r#"<path d="M{} 7C{} {} {} {} 0 {}C{} {} {} {} {} 7C{} 0 {} -5 0 -7C{} -5 {} 0 {} 7Z" fill="{d}" stroke="{LINJE}" stroke-width="1"/><path d="M{} -5Q0 {} {} -5" stroke="{}" stroke-width="2.6" fill="none"/>"#, N(-rx - 2.0), N(-rx - 3.0), N(-ry), N(-rx * 0.4), N(-ry - 4.0), N(-ry - 4.0), N(rx * 0.4), N(-ry - 4.0), N(rx + 3.0), N(-ry), N(rx + 2.0), N(rx - 1.0), N(rx * 0.5), N(-rx * 0.5), N(-rx + 1.0), N(-rx - 2.0), N(-rx + 1.0), N(-ry - 0.5), N(rx - 1.0), u.band); }
        else { w!(h, r#"<path d="M-14 7C-16 -12 -2 -18 8 -16C14 -14 15.5 -9 13.6 -6.6C8 -9.6 2 -9.4 -3 -7.4C-8 -5 -9.4 1 -8.6 9Z" fill="{d}" stroke="{LINJE}" stroke-width="1"/><path d="M-11.5 -6.6Q2 -14.5 13.4 -7.4" stroke="{}" stroke-width="2.6" fill="none"/>"#, u.band); }
    } else if u.gammal && !u.kvinna {
        if fram { w!(h, r#"<path d="M{} 2C{} -6 {} -9 {} -9L{} -3C{} -2 {} 0 {} 4ZM{} 2C{} -6 {} -9 {} -9L{} -3C{} -2 {} 0 {} 4Z" fill="{}"/>"#, N(-rx - 0.5), N(-rx - 1.0), N(-rx + 2.0), N(-rx + 5.0), N(-rx + 6.0), N(-rx + 4.0), N(-rx + 3.0), N(-rx + 3.0), N(rx + 0.5), N(rx + 1.0), N(rx - 2.0), N(rx - 5.0), N(rx - 6.0), N(rx - 4.0), N(rx - 3.0), N(rx - 3.0), u.har); }
        else { w!(h, r#"<path d="M-12 2C-13 -6 -10 -9 -7 -9L-6 -3C-8 -2 -9 0 -9 4Z" fill="{}"/>"#, u.har); }
    } else {
        let st = format!(r#" stroke="{LINJE}" stroke-width="1""#);
        match (u.frisyr, fram) {
            (1, _) if !u.kvinna => { for i in 0..9 { let a = std::f32::consts::PI * (1.05 + i as f32 / 8.0 * 0.9); w!(h, r#"<circle cx="{}" cy="{}" r="3.6" fill="{}"/>"#, N(a.cos() * (rx - 0.5) + if fram { 0.0 } else { -1.0 }), N(a.sin() * (ry - 1.0) - 1.0), u.har); } }
            (_, true) => { w!(h, r#"<path d="M{} 4C{} {} {} {} 0 {}C{} {} {} {} {} 4C{} -3 {} -6 {} -7C{} -9 {} -9 {} -6C{} -6 {} -3 {} 4Z" fill="{}"{st}/>"#, N(-rx - 0.8), N(-rx - 1.5), N(-ry * 0.8), N(-rx * 0.5), N(-ry - 2.5), N(-ry - 2.5), N(rx * 0.5), N(-ry - 2.5), N(rx + 1.5), N(-ry * 0.8), N(rx + 0.8), N(rx - 1.0), N(rx - 3.0), N(rx * 0.3), N(0.0), N(-rx * 0.3), N(-rx * 0.6), N(-rx + 3.0), N(-rx + 1.0), N(-rx + 1.0), u.har); }
            // kvinna i tre kvart: mittbena, håret faller bakom örat
            (_, false) if u.kvinna => { w!(h, r#"<path d="M-12 8C-15 -12 2 -18 11 -12C13.5 -10 13.4 -7 12.4 -5.4C9 -9 4 -9.6 0.5 -9C-4 -8 -7 -4 -7.6 2C-8 5 -8.6 7 -12 8Z" fill="{}"{st}/>"#, u.har); }
            (3, false) => { w!(h, r#"<path d="M-12 5C-14 -12 2 -18 11 -12C13 -10 13 -7 12 -5C6 -11 0 -10 -4 -8C-6 -6 -8 -1 -8 5Z" fill="{}"{st}/>"#, u.har); }
            (4, false) => { w!(h, r#"<path d="M-12 4C-14 -13 4 -18 11 -13L13 -6C9 -9 6 -8 4 -10C2 -7 -4 -7 -7 -4C-8 -2 -8 1 -8 4Z" fill="{}"{st}/>"#, u.har); }
            _ => { w!(h, r#"<path d="M-12 4C-14 -12 2 -18 10 -13C13 -11 13 -8 12 -6C8 -9 3 -9 -1 -7C-5 -5 -7 -2 -8 3Z" fill="{}"{st}/>"#, u.har); }
        }
    }
    // ögonbryn efter uttryck och tjocklek (mannen kraftigare, kvinnan tunnare och välvda)
    let (b1, b2) = match uttryck { "arg" => ((-1.5, 0.), (1.5, -0.)), "ledsen" | "radd" => ((1.2, 0.), (-1.2, 0.)), "forvanad" => ((-0.6, -1.5), (-0.6, -1.5)), _ => ((0., 0.), (0., 0.)) };
    let bf = if u.gammal { p("gra") } else { u.har };
    let bt = if man { u.bryn + 0.3 } else { (u.bryn * 0.7).max(0.8) };
    let valv = if man { 0.0 } else { -0.8 };
    w!(h, r#"<path d="M{} {}Q{} {} {} {}M{} {}Q{} {} {} {}" stroke="{bf}" stroke-width="{}" stroke-linecap="round" fill="none"/>"#,
        N(oa - 2.0), N(-5.6 + b1.1 + b1.0), N(oa), N(-6.0 + b1.1 + valv), N(oa + 2.0), N(-5.9 + b1.1 - b1.0),
        N(ob - 2.0), N(-5.9 + b2.1 - b2.0), N(ob), N(-6.0 + b2.1 + valv), N(ob + 2.0), N(-5.6 + b2.1 + b2.0), N(bt));
    // ögon: vitt, iris i ögonfärg, pupill, glans; övre ögonlock som linje; kvinnan får fransar
    match uttryck {
        "kar" => { w!(h, r#"<path d="M{} -1.5q1.7-1.9 3.4 0M{} -1.5q1.7-1.9 3.4 0" stroke="{sv}" stroke-width="1.3" fill="none"/>"#, N(oa - 1.7), N(ob - 1.7)); }
        _ => {
            let ry_o = if uttryck == "forvanad" { 2.7 } else { 2.2 };
            let blick = if fram { 0.0 } else { 0.6 };
            for (i, ex) in [oa, ob].into_iter().enumerate() {
                let rxo = if !fram && i == 0 { 1.7 } else { 2.1 };
                w!(h, r##"<ellipse cx="{}" cy="-1.5" rx="{}" ry="{ry_o}" fill="#fff"/><circle cx="{}" cy="-1.4" r="1.45" fill="{}"/><circle cx="{}" cy="-1.4" r=".75" fill="{sv}"/><circle cx="{}" cy="-2.1" r=".45" fill="#fff"/>"##, N(ex), N(rxo), N(ex + blick), u.ogon, N(ex + blick), N(ex + blick + 0.4));
                w!(h, r#"<path d="M{} -2.2Q{} {} {} -2.4" stroke="{sv}" stroke-width="{}" fill="none" stroke-linecap="round"/>"#, N(ex - rxo - 0.2), N(ex), N(-1.5 - ry_o - 0.5), N(ex + rxo + 0.2), if u.kvinna { "1.1" } else { ".8" });
                if u.kvinna && !u.barn { w!(h, r#"<path d="M{} -2.6l1.2 -1M{} -3.4l.9 -1.1" stroke="{sv}" stroke-width=".6" stroke-linecap="round"/>"#, N(ex + rxo - 0.1), N(ex + rxo - 0.9)); }
            }
            if u.gammal || uttryck == "ledsen" { w!(h, r#"<path d="M{} -2.8h4.2M{} -2.8h4.2" stroke="{}" stroke-width="1" opacity=".6"/>"#, N(oa - 2.1), N(ob - 2.1), p("brun_mork")); }
        }
    }
    // näsa
    let nx = if fram { 0.0 } else { ox + 4.6 };
    let nk = if u.kvinna { 0.8 } else { 1.0 };
    match (u.nasa, fram) {
        (_, true) => { w!(h, r#"<path d="M-0.8 1.5Q0 4 1.3 3.6" stroke="{}" stroke-width=".9" fill="none" stroke-linecap="round" opacity=".6"/>"#, p("brun_mork")); }
        (1, false) if man => { w!(h, r#"<path d="M{} -1Q{} 2.6 {} 3.4" stroke="{}" stroke-width="1" fill="none" stroke-linecap="round" opacity=".65"/>"#, N(nx - 0.4), N(nx + 2.8), N(nx - 0.2), p("brun_mork")); }
        (2, false) if man => { w!(h, r#"<path d="M{} -1.4L{} 2.2Q{} 3.6 {} 3.2" stroke="{}" stroke-width="1" fill="none" stroke-linecap="round" opacity=".65"/>"#, N(nx), N(nx + 2.2), N(nx + 1.6), N(nx - 0.4), p("brun_mork")); }
        _ => { w!(h, r#"<path d="M{} -0.5Q{} 2.2 {} 3" stroke="{}" stroke-width=".9" fill="none" stroke-linecap="round" opacity=".55"/>"#, N(nx), N(nx + 2.2 * nk), N(nx + 0.3), p("brun_mork")); }
    }
    // mun (centrerad på ansiktsdragen); kvinnan har fylligare läppar
    let mx = if fram { 0.0 } else { ox + 1.2 };
    let rm = p("rod_mork");
    let lapp = p("rod_ljus");
    match uttryck {
        "glad" => { w!(h, r#"<path d="M{} 6.5Q{} 10 {} 6.5Z" fill="{rm}"/>"#, N(mx - 3.3), N(mx), N(mx + 3.3)); }
        "kar" => { w!(h, r#"<path d="M{} 7Q{} 9.3 {} 7" stroke="{sv}" stroke-width="1.2" fill="none"/>"#, N(mx - 2.6), N(mx), N(mx + 2.6)); }
        "ledsen" => { w!(h, r#"<path d="M{} 9Q{} 6.6 {} 9" stroke="{sv}" stroke-width="1.2" fill="none"/>"#, N(mx - 2.6), N(mx), N(mx + 2.6)); }
        "arg" => { w!(h, r#"<path d="M{} 8.4L{} 7.6" stroke="{sv}" stroke-width="1.5"/>"#, N(mx - 2.6), N(mx + 2.6)); }
        "forvanad" => { w!(h, r#"<ellipse cx="{}" cy="8" rx="1.8" ry="2.4" fill="{rm}"/>"#, N(mx)); }
        "radd" => { w!(h, r#"<path d="M{} 8.5q1.2-1.4 2.4 0t2.4 0t2.2 0" stroke="{sv}" stroke-width="1.1" fill="none"/>"#, N(mx - 3.5)); }
        "prata" => { w!(h, r#"<path d="M{} 6.8Q{} 9.8 {} 6.8Q{} 8 {} 6.8Z" fill="{rm}"/>"#, N(mx - 2.7), N(mx), N(mx + 2.7), N(mx), N(mx - 2.7)); }
        _ if u.kvinna && !u.barn => { w!(h, r#"<path d="M{} 7.3Q{} 6.2 {} 6.9Q{} 6.2 {} 7.3Q{} 9.4 {} 7.3Z" fill="{lapp}" stroke="{rm}" stroke-width=".5"/>"#, N(mx - 2.6), N(mx - 1.0), N(mx), N(mx + 1.0), N(mx + 2.6), N(mx), N(mx - 2.6)); }
        _ => { w!(h, r#"<path d="M{} 7.4Q{} 8.4 {} 7.4" stroke="{sv}" stroke-width="1.2" fill="none"/>"#, N(mx - 2.3), N(mx), N(mx + 2.3)); }
    }
    let ljus_hy = !matches!(u.hud, "#a8693f" | "#6e4126");
    if ljus_hy && (matches!(uttryck, "glad" | "kar") || (u.kvinna && !u.barn)) { w!(h, r#"<ellipse cx="{}" cy="3.5" rx="2.2" ry="1.4" fill="{}" opacity="{}"/>"#, N(ob + 0.8), p("rosa"), if u.kvinna { ".35" } else { ".6" }); }
    match u.hatt {
        Some("krona") => { w!(h, r#"<path d="M-9 -11L-9 -22L-3 -16L1 -25L5 -16L11 -22L11 -11Z" fill="{}" stroke="{LINJE}" stroke-width="1"/>"#, p("gul")); }
        Some("hatt") => { w!(h, r#"<path d="M-17 -9L17 -9L17 -12L10 -12L10 -26L-10 -26L-10 -12L-17 -12Z" fill="{}"/>"#, p("mork")); }
        Some("keps") => { w!(h, r#"<path d="M-13 -4C-13 -18 11 -18 12 -6L23 -4L12 -2Z" fill="{}"/>"#, u.troja); }
        _ => {}
    }
    h
}

/// Mellanläge mellan två poser (t = 0..1), med mjuk in/ut (smoothstep).
pub fn blanda_pose(a: &Pose, b: &Pose, t: f32) -> Pose {
    let t = t * t * (3.0 - 2.0 * t);
    let l = |x: f32, y: f32| x + (y - x) * t;
    let l2 = |x: (f32, f32), y: (f32, f32)| (l(x.0, y.0), l(x.1, y.1));
    Pose { ben_f: l2(a.ben_f, b.ben_f), ben_b: l2(a.ben_b, b.ben_b), arm_f: l2(a.arm_f, b.arm_f), arm_b: l2(a.arm_b, b.arm_b), luta: l(a.luta, b.luta) }
}
/// Rörelsecykler som nyckelposer (gång: kontakt → passage → kontakt med andra benet → passage).
/// Armarna pendlar mot benen (höger arm fram när vänster ben är fram), som i en riktig gång.
pub fn cykel(namn: &str) -> Vec<Pose> {
    let p = |bf: (f32, f32), bb: (f32, f32), af: (f32, f32), ab: (f32, f32), luta: f32| Pose { ben_f: bf, ben_b: bb, arm_f: af, arm_b: ab, luta };
    match namn {
        "ga" => vec![p((22., -4.), (-20., -8.), (-18., 14.), (20., 16.), 2.), p((2., -30.), (-4., 0.), (0., 12.), (0., 12.), 2.), p((-20., -8.), (22., -4.), (20., 16.), (-18., 14.), 2.), p((-4., 0.), (2., -30.), (0., 12.), (0., 12.), 2.)],
        "springa" => vec![p((48., -60.), (-34., -75.), (-35., 95.), (55., 85.), 8.), p((10., -95.), (-5., -20.), (10., 90.), (10., 90.), 8.), p((-34., -75.), (48., -60.), (55., 85.), (-35., 95.), 8.), p((-5., -20.), (10., -95.), (10., 90.), (10., 90.), 8.)],
        _ => vec![pose(namn)],
    }
}
