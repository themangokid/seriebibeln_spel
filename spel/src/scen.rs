//! Scenlistan (WebGL-grenen, `funktion/webgl`): bilden som spelet skriver (SVG-text) läses tillbaka till en lista av
//! ritningar: en vektorbana, fyllning eller kontur, genomskinlighet och transform, i målarordning. Grenen rör inte koden
//! som ritar (bild.rs, pensel.rs): allt som läggs till på main följer med av sig självt, så länge det ritas med samma
//! sorters element. Det spelet använder (inventerat 2026-12-08): path, ellipse, circle, rect, g, use/symbol,
//! linearGradient/radialGradient med stop, <style> med .klass{fill:…}, transform (translate, scale, rotate, skewX),
//! fill, stroke, stroke-width, stroke-linejoin/-linecap, opacity, och delarnas "<!--t dx dy-->" (bild::cachad).
//! text läses inte hit: texten ligger kvar som SVG ovanpå.
//!
//! Listan ritas sedan av lyon (trianglar) och WebGL2. `till_svg` skriver tillbaka listan som SVG, så att proven kan
//! jämföra den med originalet bildpunkt för bildpunkt.

use lyon::math::point;
use lyon::path::Path;
use std::collections::HashMap;
use std::fmt::Write;

pub type Matris = [f32; 6]; // a b c d e f (som SVG: x' = a x + c y + e, y' = b x + d y + f)
const ETT: Matris = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
fn mul(m: &Matris, n: &Matris) -> Matris {
    [m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5]]
}

/// en färg (r g b a, 0–1)
pub type Rgba = [f32; 4];

#[derive(Clone, Debug)]
pub struct Stopp { pub offset: f32, pub farg: Rgba }
#[derive(Clone, Debug)]
pub enum Gradient { Linjar { x1: f32, y1: f32, x2: f32, y2: f32, stopp: Vec<Stopp> }, Radiell { cx: f32, cy: f32, r: f32, stopp: Vec<Stopp> } }

#[derive(Clone, Debug)]
pub enum Farg { Fast(Rgba), Gradient(String), /** färg ur bildens <style> (.t0 …), som byts med tid på dygnet: avgörs när motivet används */ Klass(String), /** ärvs från den som använder motivet (<use> i en <g fill=…>, som textens tecken) */ Arv }

#[derive(Clone, Debug)]
pub struct Kontur { pub farg: Rgba, pub bredd: f32, pub rund_fog: bool, pub rund_ande: bool }

/// en ritning: banan i sitt eget koordinatsystem, och matrisen till bilden
#[derive(Clone, Debug)]
pub struct Ritning { pub bana: Path, pub fyll: Option<Farg>, pub kontur: Option<Kontur>, pub opacitet: f32, pub matris: Matris, /** formens nyckel: samma nyckel = samma bana (trianglarna kan sparas) */ pub form: u64 }

/// prov: så många gånger ett motivs ljusfärg (.t0 …) saknades och blev svart (examples/moln_prov.rs)
pub static SAKNAS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// det som delas av alla bilder: penselns motiv (symboler) och gradienterna
#[derive(Default)]
pub struct Defs { /** banor som redan lästs, efter d-textens nyckel (lemmarna, motiven: samma text bild efter bild) */ pub banor: HashMap<u64, Path>, pub symboler: HashMap<String, Vec<Ritning>>, pub gradienter: HashMap<String, Gradient>, /** färgerna i bildens <style> (.t0 …), kvar mellan delarna */ pub klasser: HashMap<String, Rgba> }

/// arvet från <g>: fyllning, kontur, genomskinlighet, transform
#[derive(Clone)]
struct Arv { fyll: Option<Farg>, kontur_farg: Option<Rgba>, bredd: f32, rund_fog: bool, rund_ande: bool, opacitet: f32, matris: Matris, fyll_op: f32, kontur_op: f32 }
impl Default for Arv { fn default() -> Arv { Arv { fyll: Some(Farg::Fast([0.0, 0.0, 0.0, 1.0])), kontur_farg: None, bredd: 1.0, rund_fog: false, rund_ande: false, opacitet: 1.0, matris: ETT, fyll_op: 1.0, kontur_op: 1.0 } } }

fn farg(t: &str) -> Option<Rgba> {
    let c: svgtypes::Color = t.trim().parse().ok()?;
    Some([c.red as f32 / 255.0, c.green as f32 / 255.0, c.blue as f32 / 255.0, c.alpha as f32 / 255.0])
}
fn malning(t: &str) -> Option<Option<Farg>> {
    let t = t.trim();
    if t == "none" { return Some(None); }
    if let Some(id) = t.strip_prefix("url(#").and_then(|r| r.strip_suffix(')')) { return Some(Some(Farg::Gradient(id.to_string()))); }
    if t == "currentColor" { return Some(Some(Farg::Fast([0.0, 0.0, 0.0, 1.0]))); }
    farg(t).map(|c| Some(Farg::Fast(c)))
}
fn matris(t: &str) -> Matris {
    match t.parse::<svgtypes::Transform>() { Ok(m) => [m.a as f32, m.b as f32, m.c as f32, m.d as f32, m.e as f32, m.f as f32], Err(_) => ETT }
}
/// ett elements attribut (lånade ur texten; inga nya strängar och ingen tabell per element – läsningen är het)
struct Attr<'t>(&'t [(&'t str, &'t str)]);
impl<'t> Attr<'t> { fn get(&self, k: &str) -> Option<&&'t str> { self.0.iter().find(|(n, _)| *n == k).map(|(_, v)| v) } }
fn tal(a: &Attr, k: &str, std: f32) -> f32 { a.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(std) }

fn bana_ur_d(d: &str) -> Path {
    // (2026-12-09) en egen läsare för det bilden skriver (M L H V Q C A Z, absolut och relativt): svgtypes läste
    // talen tecken för tecken och tog 15 % av tiden när kameran rörde sig; annat (S, T, exponenter) → svgtypes
    if let Some(p) = bana_snabb(d) { return p; }
    let mut b = Path::builder();
    let mut oppen = false;
    for seg in svgtypes::SimplifyingPathParser::from(d) {
        let Ok(seg) = seg else { break };
        match seg {
            svgtypes::SimplePathSegment::MoveTo { x, y } => { if oppen { b.end(false); } b.begin(point(x as f32, y as f32)); oppen = true; }
            svgtypes::SimplePathSegment::LineTo { x, y } => { if oppen { b.line_to(point(x as f32, y as f32)); } }
            svgtypes::SimplePathSegment::Quadratic { x1, y1, x, y } => { if oppen { b.quadratic_bezier_to(point(x1 as f32, y1 as f32), point(x as f32, y as f32)); } }
            svgtypes::SimplePathSegment::CurveTo { x1, y1, x2, y2, x, y } => { if oppen { b.cubic_bezier_to(point(x1 as f32, y1 as f32), point(x2 as f32, y2 as f32), point(x as f32, y as f32)); } }
            svgtypes::SimplePathSegment::ClosePath => { if oppen { b.end(true); oppen = false; } }
        }
    }
    if oppen { b.end(false); }
    b.build()
}
fn ellips(cx: f32, cy: f32, rx: f32, ry: f32) -> Path {
    let mut b = Path::builder();
    b.add_ellipse(point(cx, cy), lyon::math::vector(rx, ry), lyon::math::Angle::radians(0.0), lyon::path::Winding::Positive);
    b.build()
}
fn rektangel(x: f32, y: f32, w: f32, h: f32, r: f32) -> Path {
    let mut b = Path::builder();
    let rr = lyon::math::Box2D::new(point(x, y), point(x + w, y + h));
    if r > 0.0 { b.add_rounded_rectangle(&rr, &lyon::path::builder::BorderRadii::new(r.min(w / 2.0).min(h / 2.0)), lyon::path::Winding::Positive); } else { b.add_rectangle(&rr, lyon::path::Winding::Positive); }
    b.build()
}

/// läser SVG-text (en bild, eller defs) till ritningar; symboler och gradienter hamnar i `defs`
fn las_in(text: &str, defs: &mut Defs, ut: &mut Vec<Ritning>) {
    let mut stack: Vec<Arv> = vec![Arv::default()];
    // inne i <symbol id=…>: ritningarna dit i stället
    let mut symbol: Option<(String, Vec<Ritning>)> = None;
    let mut gradient: Option<(String, Gradient)> = None;
    let mut klasser: HashMap<String, Rgba> = defs.klasser.clone();
    // delens flytt ("<!--t dx dy-->") gäller till nästa del eller lager
    let mut flytt: Option<Matris> = None;
    let mut i_stil = false; let mut i_text = false; let mut i_defs = 0usize;
    let mut namn = String::new();
    let mut attr: Vec<(&str, &str)> = vec![];
    let hantera = |namn: &str, attr: &[(&str, &str)], tom: bool, stack: &mut Vec<Arv>, symbol: &mut Option<(String, Vec<Ritning>)>, gradient: &mut Option<(String, Gradient)>, klasser: &HashMap<String, Rgba>, flytt: &Option<Matris>, defs: &mut Defs, ut: &mut Vec<Ritning>, i_stil: &mut bool, i_text: &mut bool, i_defs: &mut usize| {
        let a = Attr(attr);
        let mut arv = stack.last().cloned().unwrap_or_default();
        if let Some(k) = a.get("class") { arv.fyll = Some(match klasser.get(*k) { Some(c) if symbol.is_none() => Farg::Fast(*c), _ => Farg::Klass(k.to_string()) }); }
        if let Some(f) = a.get("fill").and_then(|t| malning(t)) { arv.fyll = f; }
        if let Some(s) = a.get("stroke") { arv.kontur_farg = if s.trim() == "none" { None } else { farg(s) }; }
        if let Some(w) = a.get("stroke-width") { arv.bredd = w.trim().parse().unwrap_or(arv.bredd); }
        if let Some(j) = a.get("stroke-linejoin") { arv.rund_fog = j.trim() == "round"; }
        if let Some(c) = a.get("stroke-linecap") { arv.rund_ande = c.trim() == "round"; }
        if let Some(o) = a.get("fill-opacity") { arv.fyll_op = o.trim().parse::<f32>().unwrap_or(1.0); }
        if let Some(o) = a.get("stroke-opacity") { arv.kontur_op = o.trim().parse::<f32>().unwrap_or(1.0); }
        if let Some(o) = a.get("opacity") { arv.opacitet *= o.trim().parse::<f32>().unwrap_or(1.0); }
        if let Some(t) = a.get("transform") { arv.matris = mul(&arv.matris, &matris(t)); }
        let id_i_defs = if *i_defs > 0 && symbol.is_none() { a.get("id").map(|x| x.to_string()) } else { None };
        let form = match namn { "path" => form_nyckel(&a.get("d")), _ => form_nyckel(&(namn, a.get("cx"), a.get("cy"), a.get("rx"), a.get("ry"), a.get("r"), a.get("x"), a.get("y"), a.get("width"), a.get("height"))) };
        let rita = |bana: Path, arv: &Arv, symbol: &mut Option<(String, Vec<Ritning>)>, ut: &mut Vec<Ritning>, defs: &mut Defs| {
            let kontur = arv.kontur_farg.map(|f| Kontur { farg: [f[0], f[1], f[2], f[3] * arv.kontur_op], bredd: arv.bredd, rund_fog: arv.rund_fog, rund_ande: arv.rund_ande });
            // fill-opacity: på en fast färg i alfa; på en gradient via genomskinligheten (bara fyllningen har en sådan)
            let fyll = match &arv.fyll { Some(Farg::Fast(c)) if arv.fyll_op < 1.0 => Some(Farg::Fast([c[0], c[1], c[2], c[3] * arv.fyll_op])), f => f.clone() };
            let m = if symbol.is_none() { match flytt { Some(f) => mul(f, &arv.matris), None => arv.matris } } else { arv.matris };
            let r = Ritning { bana, fyll, kontur, opacitet: arv.opacitet, matris: m, form };
            if let Some(id) = &id_i_defs { defs.symboler.insert(id.clone(), vec![r]); return; }
            if *i_defs > 0 && symbol.is_none() { return; }
            match symbol { Some((_, v)) => v.push(r), None => ut.push(r) }
        };
        match namn {
            "g" | "svg" => { if !tom { stack.push(arv); } }
            "defs" => { if !tom { *i_defs += 1; let mut ny = arv; ny.fyll = Some(Farg::Arv); stack.push(ny); } }
            "symbol" => { if let Some(id) = a.get("id") { *symbol = Some((id.to_string(), vec![])); } let mut ny = Arv::default(); ny.matris = ETT; ny.fyll = Some(Farg::Arv); if !tom { stack.push(ny); } }
            "path" => { if let Some(d) = a.get("d") {
                // (2026-12-09) ingen cache för banorna längre: den växte till 40 000 och tömdes, vilket tog 8–10 ms var
                // 300:e bild (ett hack i provet). En bana läses snabbare än den klonas ur cachen.
                let _ = form; let b = bana_ur_d(d);
                rita(b, &arv, symbol, ut, defs);
            } }
            "ellipse" => rita(ellips(tal(&a, "cx", 0.0), tal(&a, "cy", 0.0), tal(&a, "rx", 0.0), tal(&a, "ry", 0.0)), &arv, symbol, ut, defs),
            "circle" => { let r = tal(&a, "r", 0.0); rita(ellips(tal(&a, "cx", 0.0), tal(&a, "cy", 0.0), r, r), &arv, symbol, ut, defs) }
            "rect" => rita(rektangel(tal(&a, "x", 0.0), tal(&a, "y", 0.0), tal(&a, "width", 0.0), tal(&a, "height", 0.0), tal(&a, "rx", 0.0)), &arv, symbol, ut, defs),
            "use" => {
                // motivet: symbolens ritningar med användningens transform (och delens flytt) framför sin egen
                if let Some(id) = a.get("href").or(a.get("xlink:href")).and_then(|h| h.strip_prefix('#')) {
                    if let Some(sym) = defs.symboler.get(id) {
                        let xy = [1.0, 0.0, 0.0, 1.0, tal(&a, "x", 0.0), tal(&a, "y", 0.0)];
                        let yttre = mul(&if symbol.is_none() { match flytt { Some(f) => mul(f, &arv.matris), None => arv.matris } } else { arv.matris }, &xy);
                        for r in sym { let mut r = r.clone(); r.matris = mul(&yttre, &r.matris); r.opacitet *= arv.opacitet; if let Some(Farg::Arv) = &r.fyll { r.fyll = arv.fyll.clone(); } if symbol.is_none() { if let Some(Farg::Klass(k)) = &r.fyll { r.fyll = Some(Farg::Fast(klasser.get(k).copied().unwrap_or_else(|| { SAKNAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed); [0.0, 0.0, 0.0, 1.0] }))); } if let Some(Farg::Arv) = &r.fyll { r.fyll = Some(Farg::Fast([0.0, 0.0, 0.0, 1.0])); } } match symbol { Some((_, v)) => v.push(r), None => ut.push(r) } }
                    }
                }
            }
            "linearGradient" => { if let Some(id) = a.get("id") { *gradient = Some((id.to_string(), Gradient::Linjar { x1: tal(&a, "x1", 0.0), y1: tal(&a, "y1", 0.0), x2: tal(&a, "x2", 1.0), y2: tal(&a, "y2", 0.0), stopp: vec![] })); } if tom { if let Some((id, g)) = gradient.take() { defs.gradienter.insert(id, g); } } }
            "radialGradient" => { if let Some(id) = a.get("id") { *gradient = Some((id.to_string(), Gradient::Radiell { cx: tal(&a, "cx", 0.5), cy: tal(&a, "cy", 0.5), r: tal(&a, "r", 0.5), stopp: vec![] })); } if tom { if let Some((id, g)) = gradient.take() { defs.gradienter.insert(id, g); } } }
            "stop" => {
                let mut c = a.get("stop-color").and_then(|t| if t.trim() == "currentColor" { Some([0.0, 0.0, 0.0, 1.0]) } else { farg(t) }).unwrap_or([0.0, 0.0, 0.0, 1.0]);
                c[3] *= tal(&a, "stop-opacity", 1.0);
                let o = a.get("offset").map(|t| t.trim()).map(|t| if let Some(p) = t.strip_suffix('%') { p.parse::<f32>().unwrap_or(0.0) / 100.0 } else { t.parse().unwrap_or(0.0) }).unwrap_or(0.0);
                if let Some((_, g)) = gradient.as_mut() { match g { Gradient::Linjar { stopp, .. } | Gradient::Radiell { stopp, .. } => stopp.push(Stopp { offset: o, farg: c }) } }
            }
            "style" => { if !tom { *i_stil = true; } }
            "text" => { if !tom { *i_text = true; } }
            _ => {}
        }
    };
    for tok in xmlparser::Tokenizer::from(text) {
        let tok = match tok { Ok(t) => t, Err(e) => { if cfg!(debug_assertions) || std::env::var("SCEN_FEL").is_ok() { eprintln!("scen: {e}"); } break } };
        match tok {
            xmlparser::Token::Comment { text, .. } => {
                let t = text.as_str();
                if let Some(r) = t.strip_prefix("t ") { let mut it = r.split_whitespace().filter_map(|x| x.parse::<f32>().ok()); let (x, y) = (it.next().unwrap_or(0.0), it.next().unwrap_or(0.0)); flytt = Some([1.0, 0.0, 0.0, 1.0, x, y]); }
                else if t == "del" || t == "lager" { flytt = None; }
            }
            xmlparser::Token::ElementStart { local, .. } => { namn = local.as_str().to_string(); attr.clear(); }
            xmlparser::Token::Attribute { prefix, local, value, .. } => { let k = if prefix.as_str() == "xlink" && local.as_str() == "href" { "href" } else { local.as_str() }; attr.push((k, value.as_str())); }
            xmlparser::Token::ElementEnd { end, .. } => match end {
                xmlparser::ElementEnd::Open => hantera(&namn, &attr, false, &mut stack, &mut symbol, &mut gradient, &klasser, &flytt, defs, ut, &mut i_stil, &mut i_text, &mut i_defs),
                xmlparser::ElementEnd::Empty => hantera(&namn, &attr, true, &mut stack, &mut symbol, &mut gradient, &klasser, &flytt, defs, ut, &mut i_stil, &mut i_text, &mut i_defs),
                xmlparser::ElementEnd::Close(_, local) => match local.as_str() {
                    "g" | "svg" => { if stack.len() > 1 { stack.pop(); } }
                    "symbol" => { if stack.len() > 1 { stack.pop(); } if let Some((id, v)) = symbol.take() { defs.symboler.insert(id, v); } }
                    "linearGradient" | "radialGradient" => { if let Some((id, g)) = gradient.take() { defs.gradienter.insert(id, g); } }
                    "style" => i_stil = false,
                    "defs" => { i_defs = i_defs.saturating_sub(1); if stack.len() > 1 { stack.pop(); } }
                    "text" => i_text = false,
                    _ => {}
                },
            },
            xmlparser::Token::Text { text } if i_stil => {
                // .t0{fill:#827883} …
                for regel in text.as_str().split('}') {
                    let Some((sel, kropp)) = regel.split_once('{') else { continue };
                    let Some(k) = sel.trim().strip_prefix('.') else { continue };
                    for dek in kropp.split(';') { if let Some((p, v)) = dek.split_once(':') { if p.trim() == "fill" { if let Some(c) = farg(v) { klasser.insert(k.to_string(), c); defs.klasser.insert(k.to_string(), c); } } } }
                }
            }
            _ => {}
        }
    }
}

impl Defs {
    /// penselns motiv och gradienterna, ur Spel::defs() (en gång)
    pub fn ur(text: &str) -> Defs { let mut d = Defs::default(); let mut skrap = vec![]; las_in(&format!("<svg><defs>{text}</defs></svg>"), &mut d, &mut skrap); d }
}

/// en bild (det spelet skriver varje bildruta) till ritningar; bildens egna gradienter läggs till i defs
pub fn las(bild: &str, defs: &mut Defs) -> Vec<Ritning> {
    let hel = format!("<svg>{bild}</svg>");
    // SVG får peka framåt: textens tecken (#q…) används innan de definieras längre ner i bilden. Först symbolerna och
    // gradienterna, sedan ritningarna.
    if bild.contains("<symbol") { let mut skrap = vec![]; las_in(&hel, defs, &mut skrap); }
    let mut ut = vec![]; las_in(&hel, defs, &mut ut); ut
}

/// listan som SVG igen (för proven: ska se ut exakt som originalet)
pub fn till_svg(ritningar: &[Ritning], defs: &Defs, w: f32, h: f32) -> String {
    let mut s = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}"><defs>"#);
    let rgba = |c: &Rgba| format!("rgb({},{},{})", (c[0] * 255.0).round(), (c[1] * 255.0).round(), (c[2] * 255.0).round());
    for (id, g) in &defs.gradienter {
        let stopp = |st: &[Stopp]| st.iter().map(|x| format!(r#"<stop offset="{}" stop-color="{}" stop-opacity="{}"/>"#, x.offset, rgba(&x.farg), x.farg[3])).collect::<String>();
        match g {
            Gradient::Linjar { x1, y1, x2, y2, stopp: st } => { let _ = write!(s, r#"<linearGradient id="{id}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">{}</linearGradient>"#, stopp(st)); }
            Gradient::Radiell { cx, cy, r, stopp: st } => { let _ = write!(s, r#"<radialGradient id="{id}" cx="{cx}" cy="{cy}" r="{r}">{}</radialGradient>"#, stopp(st)); }
        }
    }
    s.push_str("</defs>");
    for r in ritningar {
        let mut d = String::new();
        for ev in r.bana.iter() {
            match ev {
                lyon::path::Event::Begin { at } => { let _ = write!(d, "M{} {}", at.x, at.y); }
                lyon::path::Event::Line { to, .. } => { let _ = write!(d, "L{} {}", to.x, to.y); }
                lyon::path::Event::Quadratic { ctrl, to, .. } => { let _ = write!(d, "Q{} {} {} {}", ctrl.x, ctrl.y, to.x, to.y); }
                lyon::path::Event::Cubic { ctrl1, ctrl2, to, .. } => { let _ = write!(d, "C{} {} {} {} {} {}", ctrl1.x, ctrl1.y, ctrl2.x, ctrl2.y, to.x, to.y); }
                lyon::path::Event::End { close, .. } => { if close { d.push('Z'); } }
            }
        }
        let fyll = match &r.fyll { None => "none".to_string(), Some(Farg::Gradient(id)) => format!("url(#{id})"), Some(Farg::Fast(c)) => rgba(c), Some(Farg::Klass(_)) | Some(Farg::Arv) => "black".to_string() };
        let fyll_op = match &r.fyll { Some(Farg::Fast(c)) => c[3], _ => 1.0 };
        let kontur = r.kontur.as_ref().map(|k| format!(r#" stroke="{}" stroke-opacity="{}" stroke-width="{}"{}{}"#, rgba(&k.farg), k.farg[3], k.bredd, if k.rund_fog { r#" stroke-linejoin="round""# } else { "" }, if k.rund_ande { r#" stroke-linecap="round""# } else { "" })).unwrap_or_default();
        let m = r.matris;
        let _ = write!(s, r#"<path d="{d}" fill="{fyll}" fill-opacity="{fyll_op}"{kontur} opacity="{}" transform="matrix({} {} {} {} {} {})"/>"#, r.opacitet, m[0], m[1], m[2], m[3], m[4], m[5]);
    }
    s.push_str("</svg>");
    s
}

fn form_nyckel<T: std::hash::Hash>(t: &T) -> u64 { use std::hash::Hasher; let mut h = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut h); h.finish() }

/// en del av bilden (mellan <!--del--> och <!--lager-->) för sig, utan sin flytt; symboler, gradienter och klasser ur
/// tidigare delar gäller (WebGL-vägen läser bara delar som ändrats)
pub fn las_del(del: &str, defs: &mut Defs) -> Vec<Ritning> { let mut ut = vec![]; las_in(&format!("<svg>{del}</svg>"), defs, &mut ut); ut }

/// snabb läsning av en banas d (None: något den inte kan, då läser svgtypes)
fn bana_snabb(d: &str) -> Option<Path> {
    use lyon::path::builder::SvgPathBuilder;
    use lyon::math::{point as pt, vector as ve};
    let b = d.as_bytes(); let n = b.len();
    let mut i = 0usize;
    let hoppa = |i: &mut usize| { while *i < n && (b[*i] == b' ' || b[*i] == b',' || b[*i] == b'\n' || b[*i] == b'\t' || b[*i] == b'\r') { *i += 1; } };
    let tal = |i: &mut usize| -> Option<f32> {
        hoppa(i);
        let s = *i; let mut j = *i;
        if j < n && (b[j] == b'-' || b[j] == b'+') { j += 1; }
        let (mut siffror, mut punkt) = (false, false);
        while j < n { let c = b[j]; if c.is_ascii_digit() { siffror = true; j += 1; } else if c == b'.' && !punkt { punkt = true; j += 1; } else { break; } }
        if !siffror || (j < n && (b[j] == b'e' || b[j] == b'E')) { return None; }
        *i = j;
        // heltal och decimaler utan float-parse (talen är korta)
        let t = &d[s..j];
        let (neg, t) = match t.as_bytes()[0] { b'-' => (true, &t[1..]), b'+' => (false, &t[1..]), _ => (false, t) };
        let (hel, dec) = t.split_once('.').unwrap_or((t, ""));
        if hel.len() + dec.len() > 9 { return t.parse::<f32>().ok().map(|v| if neg { -v } else { v }); }
        let mut v = 0u32; for c in hel.bytes() { v = v * 10 + (c - b'0') as u32; }
        let mut f = v as f64; let mut skala = 1.0f64; let mut dv = 0u32;
        for c in dec.bytes() { dv = dv * 10 + (c - b'0') as u32; skala *= 10.0; }
        f += dv as f64 / skala;
        Some(if neg { -f as f32 } else { f as f32 })
    };
    let flagga = |i: &mut usize| -> Option<bool> { hoppa(i); if *i < n && (b[*i] == b'0' || b[*i] == b'1') { *i += 1; Some(b[*i - 1] == b'1') } else { None } };
    let mut p = Path::svg_builder();
    let mut cmd = 0u8;
    loop {
        hoppa(&mut i);
        if i >= n { break; }
        let c = b[i];
        if c.is_ascii_alphabetic() { cmd = c; i += 1; if cmd == b'Z' || cmd == b'z' { p.close(); continue; } }
        else if cmd == 0 || cmd == b'Z' || cmd == b'z' { return None; }
        match cmd {
            b'M' => { let (x, y) = (tal(&mut i)?, tal(&mut i)?); p.move_to(pt(x, y)); cmd = b'L'; }
            b'm' => { let (x, y) = (tal(&mut i)?, tal(&mut i)?); p.relative_move_to(ve(x, y)); cmd = b'l'; }
            b'L' => { let (x, y) = (tal(&mut i)?, tal(&mut i)?); p.line_to(pt(x, y)); }
            b'l' => { let (x, y) = (tal(&mut i)?, tal(&mut i)?); p.relative_line_to(ve(x, y)); }
            b'H' => { let x = tal(&mut i)?; p.horizontal_line_to(x); }
            b'h' => { let x = tal(&mut i)?; p.relative_horizontal_line_to(x); }
            b'V' => { let y = tal(&mut i)?; p.vertical_line_to(y); }
            b'v' => { let y = tal(&mut i)?; p.relative_vertical_line_to(y); }
            b'Q' => { let (x1, y1, x, y) = (tal(&mut i)?, tal(&mut i)?, tal(&mut i)?, tal(&mut i)?); p.quadratic_bezier_to(pt(x1, y1), pt(x, y)); }
            b'q' => { let (x1, y1, x, y) = (tal(&mut i)?, tal(&mut i)?, tal(&mut i)?, tal(&mut i)?); p.relative_quadratic_bezier_to(ve(x1, y1), ve(x, y)); }
            b'C' => { let (x1, y1, x2, y2, x, y) = (tal(&mut i)?, tal(&mut i)?, tal(&mut i)?, tal(&mut i)?, tal(&mut i)?, tal(&mut i)?); p.cubic_bezier_to(pt(x1, y1), pt(x2, y2), pt(x, y)); }
            b'c' => { let (x1, y1, x2, y2, x, y) = (tal(&mut i)?, tal(&mut i)?, tal(&mut i)?, tal(&mut i)?, tal(&mut i)?, tal(&mut i)?); p.relative_cubic_bezier_to(ve(x1, y1), ve(x2, y2), ve(x, y)); }
            // bågar: svgtypes gör om dem till kurvor som styckas glesare än lyons bågar (provat 2026-12-09)
            _ => return None,
        }
    }
    Some(p.build())
}
#[test]
fn bana_snabb_prov() {
    // samma bana som svgtypes (punkterna efter utplattning, och lika många delbanor)
    use lyon::path::iterator::PathIterator;
    assert!(bana_snabb("M0 0a1 1 0 1 0 2 0").is_none());
    for d in ["M10 20L30 40L50 10Z", "M3.4 -94.3L12.9 -72.6L5.8 -69.6L-3.2 -91.5Z", "M1 2Q3 4 5 6Q7 8 9 1Z", "M0 0h10v10h-10z", "m5 5l10 0l0 10z", "M0 0C1 2 3 4 5 6", "M2.5 -91.9Q-6.4 -77.8 -7.3 -63.3Q-3.4 -77.4 -2.5 -91.9Z", "M.5.5L1.5.5L1 2Z"] {
        let a = bana_snabb(d).expect(d);
        let mut b = Path::builder(); let mut oppen = false;
        for seg in svgtypes::SimplifyingPathParser::from(d) { match seg.unwrap() {
            svgtypes::SimplePathSegment::MoveTo { x, y } => { if oppen { b.end(false); } b.begin(point(x as f32, y as f32)); oppen = true; }
            svgtypes::SimplePathSegment::LineTo { x, y } => { b.line_to(point(x as f32, y as f32)); }
            svgtypes::SimplePathSegment::Quadratic { x1, y1, x, y } => { b.quadratic_bezier_to(point(x1 as f32, y1 as f32), point(x as f32, y as f32)); }
            svgtypes::SimplePathSegment::CurveTo { x1, y1, x2, y2, x, y } => { b.cubic_bezier_to(point(x1 as f32, y1 as f32), point(x2 as f32, y2 as f32), point(x as f32, y as f32)); }
            svgtypes::SimplePathSegment::ClosePath => { b.end(true); oppen = false; }
        } }
        if oppen { b.end(false); }
        let bb = b.build();
        let box_a = lyon::algorithms::aabb::bounding_box(a.iter()); let box_b = lyon::algorithms::aabb::bounding_box(bb.iter());
        assert!((box_a.min - box_b.min).length() < 0.05 && (box_a.max - box_b.max).length() < 0.05, "{d}: {box_a:?} {box_b:?}");
        let ant = |p: &Path| p.iter().flattened(0.05).filter(|e| matches!(e, lyon::path::Event::Begin { .. })).count();
        assert_eq!(ant(&a), ant(&bb), "{d}");
    }
    assert!(bana_snabb("M1e3 2L3 4").is_none());
    assert!(bana_snabb("M0 0S1 2 3 4").is_none());
}
