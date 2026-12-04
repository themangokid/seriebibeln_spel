#!/usr/bin/env rx
//! gen: table: miljöns former (buskar, träd, olivträd, moln, stenar, hus, markmönster) som SVG-symboler – frö → src/gen/miljo.rs + ut/miljo.svg
// Varje sort får flera varianter ur ett frö. Former byggs med polärt "brus" (summa av sinusar med slumpade faser):
// en klumpig kontur, ljusare klumpar uppe till vänster (ljuset från vänster/ovan), mörkare bas, några bladstreck.
// Moln: många överlappande cirklar → övre konturen, mörkare bas (lexaloffle cloud generator). Allt finns en gång i
// <defs> och används med <use>, så bilderna blir små. Enhet: cm, origo vid foten (y uppåt = negativt).
const VARIANTER: usize = 6;
const KONTUR: &str = "#2a211c";

struct Slump(u64);
impl Slump {
    fn f(&mut self) -> f32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 40) as f32 / (1u64 << 24) as f32 }
    fn m(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
// hela cm räcker (formerna ritas aldrig större än ~3 px per cm): mindre filer
fn n(v: f32) -> String { format!("{}", v.round() as i64) }
/// sluten mjuk kurva genom punkterna (Catmull-Rom → kubiska Bézier)
fn mjuk(p: &[(f32, f32)]) -> String {
    let k = p.len();
    let mut d = format!("M{} {}", n(p[0].0), n(p[0].1));
    for i in 0..k {
        let (p0, p1, p2, p3) = (p[(i + k - 1) % k], p[i], p[(i + 1) % k], p[(i + 2) % k]);
        let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
        let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
        d.push_str(&format!("C{} {} {} {} {} {}", n(c1.0), n(c1.1), n(c2.0), n(c2.1), n(p2.0), n(p2.1)));
    }
    d + "Z"
}
/// en klump: polärt brus runt (cx, cy), radier rx/ry, platt nedtill om `platt`
fn klump(s: &mut Slump, cx: f32, cy: f32, rx: f32, ry: f32, punkter: usize, ojamn: f32, platt: bool) -> Vec<(f32, f32)> {
    let fas: Vec<(f32, f32)> = (0..4).map(|i| (s.m(0.0, 6.3), (3 + i * 2) as f32)).collect();
    (0..punkter).map(|i| {
        let t = i as f32 / punkter as f32 * std::f32::consts::TAU;
        let b: f32 = fas.iter().map(|(f, k)| (t * k + f).sin() / k * 2.0).sum::<f32>() * ojamn;
        let (x, mut y) = (cx + t.cos() * rx * (1.0 + b), cy + t.sin() * ry * (1.0 + b));
        if platt && y > 0.0 { y = 0.0; }
        (x, y)
    }).collect()
}
fn bladstreck(s: &mut Slump, cx: f32, cy: f32, rx: f32, ry: f32, antal: usize, farg: &str) -> String {
    let mut d = String::new();
    for _ in 0..antal {
        let (x, y) = (cx + s.m(-0.7, 0.7) * rx, cy + s.m(-0.6, 0.5) * ry);
        let w = rx * s.m(0.08, 0.14);
        d.push_str(&format!("M{} {}q{} {} {} 0", n(x - w), n(y), n(w), n(-w * 0.8), n(w * 2.0)));
    }
    format!(r#"<path d="{d}" fill="none" stroke="{farg}" stroke-width="2.2" stroke-linecap="round"/>"#)
}

fn busk(s: &mut Slump, farger: (&str, &str, &str)) -> String {
    // 3–5 överlappande klumpar: konturerna först (bred linje), färgen ovanpå – en flikig siluett utan inre linjer
    let (r, h) = (s.m(55.0, 95.0), s.m(75.0, 115.0));
    let antal = s.m(3.0, 5.99) as usize;
    let mut lober = vec![];
    for i in 0..antal {
        let t = i as f32 / (antal - 1) as f32 - 0.5;
        let (cx, rx) = (t * r * 1.1, r * s.m(0.4, 0.55));
        let ry = h * s.m(0.42, 0.6) * (1.0 - t.abs() * 0.5);
        lober.push(mjuk(&klump(s, cx, -ry * 0.95, rx, ry, 10, 0.14, true)));
    }
    let mut ut = String::new();
    for l in &lober { ut.push_str(&format!(r#"<path d="{l}" fill="{KONTUR}" stroke="{KONTUR}" stroke-width="6" stroke-linejoin="round"/>"#)); }
    for l in &lober { ut.push_str(&format!(r#"<path d="{l}" fill="{}"/>"#, farger.0)); }
    // ljusa klumpar och bladstreck klipps till buskens form (inget sticker ut utanför konturen)
    let id = format!("bk{}", s.0 % 100000);
    ut.push_str(&format!(r#"<clipPath id="{id}"><path d="{}"/></clipPath><g clip-path="url(#{id})">"#, lober.join("")));
    for _ in 0..antal { let (x, y) = (s.m(-0.5, 0.15) * r, -h * s.m(0.5, 0.85)); let (rx, ry) = (r * s.m(0.18, 0.28), h * s.m(0.12, 0.2)); ut.push_str(&format!(r#"<path d="{}" fill="{}"/>"#, mjuk(&klump(s, x, y, rx, ry, 10, 0.2, false)), farger.1)); }
    ut.push_str(&bladstreck(s, 0.0, -h * 0.45, r, h * 0.4, 8, farger.2));
    ut.push_str("</g>");
    ut.push_str(&tuvor(s, r * 1.1, farger.2));
    ut
}
/// grässtrån runt foten (övergången mot marken)
fn tuvor(s: &mut Slump, bredd: f32, farg: &str) -> String {
    let mut d = String::new();
    for _ in 0..9 { let x = s.m(-1.0, 1.0) * bredd; let hh = s.m(8.0, 20.0); d.push_str(&format!("M{} 2l{} {}M{} 2l{} {}", n(x), n(s.m(-5.0, 1.0)), n(-hh), n(x + 3.0), n(s.m(-1.0, 5.0)), n(-hh * 0.8))); }
    format!(r#"<path d="{d}" stroke="{farg}" stroke-width="2.5" stroke-linecap="round" fill="none"/>"#)
}
fn trad(s: &mut Slump, oliv: bool) -> String {
    let h = if oliv { s.m(260.0, 380.0) } else { s.m(380.0, 560.0) };
    let (stam, krona, ljus, morkt) = if oliv { ("#6b5a48", "#8a9a6a", "#a8b888", "#6a7a52") } else { ("#6b4a2b", "#5a7a42", "#7a9a56", "#3e5a30") };
    // stam: lite krokig (olivträd mer), smalnar av; 2–3 grenar till kronans klumpar
    let bx = s.m(-20.0, 20.0) * if oliv { 2.0 } else { 0.6 };
    let mut ut = format!(r#"<path d="M-14 0C-12 {} {} {} {} {}L{} {}C{} {} 12 {} 14 0Z" fill="{stam}" stroke="{KONTUR}" stroke-width="3" stroke-linejoin="round"/>"#,
        n(-h * 0.3), n(bx - 10.0), n(-h * 0.45), n(bx - 6.0), n(-h * 0.6), n(bx + 6.0), n(-h * 0.6), n(bx + 10.0), n(-h * 0.45), n(-h * 0.3));
    let toppar: Vec<(f32, f32)> = (0..s.m(3.0, 5.0) as usize).map(|i| (bx + s.m(-1.0, 1.0) * h * 0.28 + (i as f32 - 1.5) * h * 0.08, -h * s.m(0.62, 0.9))).collect();
    ut.push_str(&tuvor(s, 34.0, if oliv { "#6a7a52" } else { "#3e5a30" }));
    for t in &toppar { ut.push_str(&format!(r#"<path d="M{} {}Q{} {} {} {}" fill="none" stroke="{stam}" stroke-width="7" stroke-linecap="round"/>"#, n(bx), n(-h * 0.55), n((bx + t.0) / 2.0), n(t.1 * 0.85), n(t.0), n(t.1))); }
    for (i, t) in toppar.iter().enumerate() {
        let (rx, ry) = (h * s.m(0.16, 0.24), h * s.m(0.11, 0.16));
        ut.push_str(&format!(r#"<path d="{}" fill="{krona}" stroke="{KONTUR}" stroke-width="3" stroke-linejoin="round"/>"#, mjuk(&klump(s, t.0, t.1, rx, ry, 12, 0.18, false))));
        if i % 2 == 0 { ut.push_str(&format!(r#"<path d="{}" fill="{ljus}"/>"#, mjuk(&klump(s, t.0 - rx * 0.3, t.1 - ry * 0.3, rx * 0.45, ry * 0.4, 10, 0.2, false)))); }
        ut.push_str(&bladstreck(s, t.0, t.1, rx, ry, 3, morkt));
    }
    ut
}
fn moln(s: &mut Slump) -> String {
    // överlappande cirklar längs en linje; konturen = cirklarnas övre kant + en svagt böjd bas
    let antal = s.m(5.0, 9.0) as usize; let bredd = s.m(260.0, 520.0);
    let c: Vec<(f32, f32, f32)> = (0..antal).map(|i| { let x = -bredd / 2.0 + bredd * (i as f32 + 0.5) / antal as f32; let mitt = 1.0 - (x / bredd * 2.0).abs(); let r = s.m(40.0, 70.0) * (0.6 + mitt); (x, -r * s.m(0.3, 0.6), r) }).collect();
    let mut ovre = vec![];
    let (x0, x1) = (c.iter().map(|k| k.0 - k.2).fold(f32::MAX, f32::min), c.iter().map(|k| k.0 + k.2).fold(f32::MIN, f32::max));
    for i in 0..=22 { let x = x0 + (x1 - x0) * i as f32 / 22.0; let y = c.iter().filter(|k| (x - k.0).abs() < k.2).map(|k| k.1 - (k.2 * k.2 - (x - k.0).powi(2)).sqrt()).fold(0.0f32, f32::min); ovre.push((x, y.min(-4.0))); }
    let mut d = format!("M{} 0", n(x0));
    for p in &ovre { d.push_str(&format!("L{} {}", n(p.0), n(p.1))); }
    d.push_str(&format!("L{} 0Q0 {} {} 0Z", n(x1), n(14.0), n(x0)));
    // mörkare bas: en våg över nedre tredjedelen (ritas inom konturen via klipp)
    let id = format!("mk{}", s.0 % 100000);
    let mut bas = format!("M{} 0", n(x0));
    for i in 0..=10 { let x = x0 + (x1 - x0) * i as f32 / 10.0; bas.push_str(&format!("L{} {}", n(x), n(-s.m(18.0, 34.0)))); }
    bas.push_str(&format!("L{} 20L{} 20Z", n(x1), n(x0)));
    format!(r##"<clipPath id="{id}"><path d="{d}"/></clipPath><path d="{d}" fill="currentColor"/><path d="{bas}" fill="#000" opacity=".13" clip-path="url(#{id})"/>"##)
}
fn sten(s: &mut Slump) -> String {
    let (r, h) = (s.m(30.0, 80.0), s.m(25.0, 60.0));
    let p = klump(s, 0.0, -h * 0.5, r, h * 0.55, 9, 0.12, true);
    let skugga: Vec<(f32, f32)> = p.iter().filter(|q| q.0 > 0.0).cloned().chain([(r * 0.1, -h * 0.4), (r * 0.15, 0.0)]).collect();
    let poly = |q: &[(f32, f32)]| q.iter().enumerate().map(|(i, p)| format!("{}{} {}", if i == 0 { "M" } else { "L" }, n(p.0), n(p.1))).collect::<String>() + "Z";
    format!(r##"<path d="{}" fill="#a8957a" stroke="{KONTUR}" stroke-width="3" stroke-linejoin="round"/><path d="{}" fill="#7d6a52" opacity=".45"/><path d="M{} {}l{} {}" stroke="#7d6a52" stroke-width="2" fill="none"/>"##,
        poly(&p), poly(&skugga), n(-r * 0.4), n(-h * 0.5), n(r * 0.25), n(h * 0.15))
}
fn hus(s: &mut Slump) -> String {
    // lerteglets hus: platt tak med bröstvärn, utstickande takbjälkar, rundad dörr, litet fönster, puts med skuggsida
    let (b, h) = (s.m(380.0, 620.0), s.m(260.0, 380.0));
    let vagg = ["#d8c4a0", "#cdb48c", "#e0ceaa", "#c8ae88"][(s.f() * 4.0) as usize % 4];
    let mut ut = format!(r#"<path d="M{} 0L{} {}L{} {}L{} 0Z" fill="{vagg}" stroke="{KONTUR}" stroke-width="3" stroke-linejoin="round"/>"#, n(-b / 2.0), n(-b / 2.0 + 4.0), n(-h), n(b / 2.0 - 4.0), n(-h), n(b / 2.0));
    ut.push_str(&format!(r##"<path d="M{} 0L{} {}L{} {}L{} 0Z" fill="#000" opacity=".12"/>"##, n(b * 0.22), n(b * 0.22), n(-h), n(b / 2.0 - 4.0), n(-h), n(b / 2.0)));
    ut.push_str(&format!(r#"<path d="M{} {}h{}v{}h{}Z" fill="{vagg}" stroke="{KONTUR}" stroke-width="3"/>"#, n(-b / 2.0 - 6.0), n(-h), n(b + 12.0), n(-22.0), n(-(b + 12.0))));
    let mut bj = String::new();
    for i in 0..s.m(4.0, 7.0) as usize { bj.push_str(&format!("M{} {}h-22", n(-b / 2.0 + 30.0 + i as f32 * (b - 60.0) / 5.0 - b * 0.0), n(-h + 12.0))); }
    ut.push_str(&format!(r##"<path d="{bj}" stroke="#6b4a2b" stroke-width="7" stroke-linecap="round"/>"##));
    let dx = s.m(-0.3, 0.15) * b;
    ut.push_str(&format!(r##"<path d="M{} 0v-130a42 42 0 0 1 84 0V0Z" fill="#4a3424" stroke="{KONTUR}" stroke-width="3"/>"##, n(dx - 42.0)));
    if s.f() > 0.3 { ut.push_str(&format!(r##"<rect x="{}" y="{}" width="44" height="40" fill="#2e241a" stroke="{KONTUR}" stroke-width="3"/>"##, n(dx + 90.0), n(-h * 0.7))); }
    let mut sprickor = String::new();
    for _ in 0..6 { let (x, y) = (s.m(-0.45, 0.45) * b, -s.m(0.15, 0.9) * h); sprickor.push_str(&format!("M{} {}l{} {}", n(x), n(y), n(s.m(-14.0, 14.0)), n(s.m(4.0, 12.0)))); }
    ut.push_str(&format!(r##"<path d="{sprickor}" stroke="#a8906c" stroke-width="2" fill="none"/>"##));
    ut
}
/// markmönster: små fläckar och grässtrån, upprepas (en mönsterruta, vilken yta som helst)
fn monster(id: &str, s: &mut Slump, farg: &str, strån: bool) -> String {
    let mut d = String::new();
    for _ in 0..14 { let (x, y) = (s.m(0.0, 120.0), s.m(0.0, 40.0)); if strån && s.f() > 0.4 { d.push_str(&format!("M{} {}l{} -6", n(x), n(y), n(s.m(-2.0, 2.0)))); } else { d.push_str(&format!("M{} {}h{}", n(x), n(y), n(s.m(2.0, 6.0)))); } }
    format!(r#"<pattern id="{id}" width="120" height="40" patternUnits="userSpaceOnUse"><path d="{d}" stroke="{farg}" stroke-width="2" stroke-linecap="round" opacity=".5"/></pattern>"#)
}

let mut s = Slump(0x9E3779B97F4A7C15);
let mut defs = String::new();
let mut lista: Vec<(String, usize)> = vec![];
let mut lagg = |namn: &str, varianter: Vec<String>, defs: &mut String| { for (i, v) in varianter.iter().enumerate() { defs.push_str(&format!(r#"<symbol id="{namn}{i}" overflow="visible">{v}</symbol>"#)); } lista.push((namn.to_string(), varianter.len())); };
lagg("busk", (0..VARIANTER).map(|i| busk(&mut s, [("#5a7a42", "#7a9a56", "#3e5a30"), ("#6a8a4a", "#8aaa62", "#4a6a36"), ("#7a8a5a", "#9aaa76", "#5a6a40")][i % 3])).collect(), &mut defs);
lagg("trad", (0..VARIANTER).map(|_| trad(&mut s, false)).collect(), &mut defs);
lagg("oliv", (0..VARIANTER).map(|_| trad(&mut s, true)).collect(), &mut defs);
lagg("moln", (0..8).map(|_| moln(&mut s)).collect(), &mut defs);
lagg("sten", (0..VARIANTER).map(|_| sten(&mut s)).collect(), &mut defs);
lagg("hus", (0..4).map(|_| hus(&mut s)).collect(), &mut defs);
defs.push_str(r##"<radialGradient id="kontakt"><stop offset="0" stop-opacity=".38"/><stop offset=".55" stop-opacity=".18"/><stop offset="1" stop-opacity="0"/></radialGradient><linearGradient id="dis" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="currentColor" stop-opacity="0"/><stop offset=".55" stop-color="currentColor" stop-opacity=".75"/><stop offset="1" stop-color="currentColor" stop-opacity="0"/></linearGradient><linearGradient id="ao" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-opacity="0"/><stop offset="1" stop-opacity=".28"/></linearGradient><linearGradient id="vat" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#5a4a30" stop-opacity=".35"/><stop offset="1" stop-color="#5a4a30" stop-opacity="0"/></linearGradient>"##);
defs.push_str(&monster("m_sand", &mut s, "#a08660", false));
defs.push_str(&monster("m_gras", &mut s, "#5a7a42", true));
defs.push_str(&monster("m_sten", &mut s, "#7d6a52", false));

let varianter = lista.iter().map(|(n, k)| format!("({n:?}, {k})")).collect::<Vec<_>>().join(", ");
write("src/gen/miljo.rs", &format!("// GENERATED by gen/miljo.rs: do not edit\n//! Miljöns symboler (läggs i <defs> en gång) och antal varianter per sort.\npub const SYMBOLER: &str = {defs:?};\npub const VARIANTER: &[(&str, usize)] = &[{varianter}];\n"))?;
// översiktsbild för granskning
let mut vy = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2400 1500"><rect width="100%" height="100%" fill="#e8dcc0"/><defs>"##);
vy.push_str(&defs); vy.push_str("</defs>");
for (rad, (namn, k)) in lista.iter().enumerate() { for i in 0..*k { let (x, y) = (180.0 + i as f32 * 290.0, 230.0 + rad as f32 * 240.0); let sk = if namn == "trad" || namn == "oliv" { 0.38 } else if namn == "hus" { 0.4 } else { 0.8 }; vy.push_str(&format!(r##"<use href="#{namn}{i}" transform="translate({x} {y}) scale({sk})" color="#ffffff"/>"##)); } }
vy.push_str("</svg>");
write("ut/miljo.svg", &vy)?;
println!("{} symboler, defs {} kB", lista.iter().map(|x| x.1).sum::<usize>(), defs.len() / 1024);
// defs skickas en gång per sida; gränsen håller dem små ändå
// (wasm-filen är ~1,4 MB packad; symbolerna skickas en gång)
check!(defs.len() < 80_000, "för stora defs: {} kB", defs.len() / 1024);
