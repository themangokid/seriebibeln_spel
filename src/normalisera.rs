//! Gör om godtycklig SVG till husstilen (endast native, använder usvg):
//! allt plattas till banor i ett heltalsrutnät, gradienter -> en färg, alla färger -> paletten,
//! intilliggande banor med samma fyllning slås ihop. Resultat: få punkter, få bytes.
use crate::palett::kvantisera;
use resvg::usvg::{self, tiny_skia_path::{PathSegment, Transform}, Node, Paint};

#[path = "../design/set.rs"]
mod setseed;
pub use setseed::{SetInfo, GRID, SET};

pub struct Normaliserad { pub w: u16, pub h: u16, pub kropp: String, pub banor: usize }

#[derive(PartialEq, Clone)]
struct Stil { fill: Option<String>, stroke: Option<(String, f32)>, evenodd: bool, opacitet: f32 }

struct Del { stil: Stil, segs: Vec<PathSegment> }

fn farg(paint: &Paint, mono: bool) -> String {
    if mono { return "currentColor".into(); }
    let c = match paint {
        Paint::Color(c) => *c,
        Paint::LinearGradient(g) => { let s = g.stops(); s[s.len() / 2].color() }
        Paint::RadialGradient(g) => { let s = g.stops(); s[s.len() / 2].color() }
        Paint::Pattern(_) => usvg::Color::new_rgb(128, 128, 128),
    };
    format!("#{:06x}", kvantisera((c.red as u32) << 16 | (c.green as u32) << 8 | c.blue as u32))
}

fn samla(g: &usvg::Group, mono: bool, op: f32, ut: &mut Vec<Del>) -> Result<(), String> {
    if g.clip_path().is_some() || g.mask().is_some() { return Err("clip/mask".into()); }
    let op = op * g.opacity().get();
    for n in g.children() {
        match n {
            Node::Group(gg) => samla(gg, mono, op, ut)?,
            Node::Path(p) => {
                if !p.is_visible() { continue; }
                let ts: Transform = p.abs_transform();
                let Some(d) = p.data().clone().transform(ts) else { continue };
                let segs: Vec<PathSegment> = d.segments().collect();
                let skala = ((ts.sx * ts.sx + ts.ky * ts.ky).sqrt() + (ts.kx * ts.kx + ts.sy * ts.sy).sqrt()) / 2.0;
                let fill = p.fill().map(|f| (farg(f.paint(), mono), f.rule() == usvg::FillRule::EvenOdd, f.opacity().get()));
                let stroke = p.stroke().map(|s| (farg(s.paint(), mono), s.width().get() * skala, s.opacity().get()));
                if let Some((c, eo, o)) = fill.clone() {
                    ut.push(Del { stil: Stil { fill: Some(c), stroke: None, evenodd: eo, opacitet: o * op }, segs: segs.clone() });
                }
                if let Some((c, w, o)) = stroke {
                    ut.push(Del { stil: Stil { fill: None, stroke: Some((c, w)), evenodd: false, opacitet: o * op }, segs });
                }
            }
            Node::Image(_) => return Err("bild".into()),
            Node::Text(_) => {}
        }
    }
    Ok(())
}

/// Skriver banor som relativa heltalskommandon (avrundat absolut först => inget drift-fel).
pub fn bana(segs: &[PathSegment], f: &dyn Fn(f32, f32) -> (i32, i32)) -> String {
    let mut s = String::new();
    let (mut cx, mut cy) = (0i32, 0i32);
    let (mut sx, mut sy) = (0i32, 0i32);
    let mut sist = ' ';
    let tal = |s: &mut String, v: i32, forsta: bool| {
        if !forsta && v >= 0 { s.push(' '); }
        s.push_str(&v.to_string());
    };
    for seg in segs {
        match *seg {
            PathSegment::MoveTo(p) => {
                let (x, y) = f(p.x, p.y);
                s.push('M'); tal(&mut s, x, true); tal(&mut s, y, false);
                cx = x; cy = y; sx = x; sy = y; sist = 'M';
            }
            PathSegment::LineTo(p) => {
                let (x, y) = f(p.x, p.y);
                let (dx, dy) = (x - cx, y - cy);
                if dx == 0 && dy == 0 { continue; }
                if dy == 0 { s.push('h'); tal(&mut s, dx, true); sist = 'h'; }
                else if dx == 0 { s.push('v'); tal(&mut s, dy, true); sist = 'v'; }
                else { if sist != 'l' { s.push('l'); tal(&mut s, dx, true); } else { tal(&mut s, dx, false); } tal(&mut s, dy, false); sist = 'l'; }
                cx = x; cy = y;
            }
            PathSegment::QuadTo(p1, p) => {
                let (x1, y1) = f(p1.x, p1.y); let (x, y) = f(p.x, p.y);
                if x == cx && y == cy && x1 == cx && y1 == cy { continue; }
                let forsta = sist != 'q'; if forsta { s.push('q'); }
                tal(&mut s, x1 - cx, forsta); tal(&mut s, y1 - cy, false); tal(&mut s, x - cx, false); tal(&mut s, y - cy, false);
                cx = x; cy = y; sist = 'q';
            }
            PathSegment::CubicTo(p1, p2, p) => {
                let (x1, y1) = f(p1.x, p1.y); let (x2, y2) = f(p2.x, p2.y); let (x, y) = f(p.x, p.y);
                if x == cx && y == cy && x1 == cx && y1 == cy && x2 == cx && y2 == cy { continue; }
                // nästan rak kurva => linje (färre punkter)
                if (x1, y1) == (cx, cy) && (x2, y2) == (x, y) { s.push('l'); tal(&mut s, x - cx, true); tal(&mut s, y - cy, false); cx = x; cy = y; sist = 'l'; continue; }
                let forsta = sist != 'c'; if forsta { s.push('c'); }
                tal(&mut s, x1 - cx, forsta); tal(&mut s, y1 - cy, false); tal(&mut s, x2 - cx, false); tal(&mut s, y2 - cy, false); tal(&mut s, x - cx, false); tal(&mut s, y - cy, false);
                cx = x; cy = y; sist = 'c';
            }
            PathSegment::Close => { s.push('z'); cx = sx; cy = sy; sist = 'z'; }
        }
    }
    s
}

pub fn normalisera(svg: &str, mono: bool) -> Result<Normaliserad, String> {
    let opt = usvg::Options::default();
    let tree = usvg::Tree::from_str(svg, &opt).map_err(|e| e.to_string())?;
    let mut delar = Vec::new();
    samla(tree.root(), mono, 1.0, &mut delar)?;
    if delar.is_empty() { return Err("tom".into()); }
    let bb = tree.root().abs_stroke_bounding_box();
    let (bx, by, bw, bh) = (bb.x(), bb.y(), bb.width().max(1e-3), bb.height().max(1e-3));
    let k = GRID / bw.max(bh);
    let f = move |x: f32, y: f32| (((x - bx) * k).round() as i32, ((y - by) * k).round() as i32);
    // slå ihop intilliggande delar med samma stil
    let mut kropp = String::new();
    let mut banor = 0;
    let mut i = 0;
    while i < delar.len() {
        let st = delar[i].stil.clone();
        let mut d = String::new();
        while i < delar.len() && delar[i].stil == st { d.push_str(&bana(&delar[i].segs, &f)); i += 1; }
        if d.is_empty() { continue; }
        banor += 1;
        kropp.push_str("<path");
        match &st.fill { Some(c) => { kropp.push_str(" fill=\""); kropp.push_str(c); kropp.push('"'); } None => kropp.push_str(" fill=\"none\"") }
        if let Some((c, w)) = &st.stroke {
            kropp.push_str(&format!(" stroke=\"{c}\" stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"", ((w * k).round() as i32).max(1)));
        }
        if st.evenodd { kropp.push_str(" fill-rule=\"evenodd\""); }
        if st.opacitet < 0.98 { kropp.push_str(&format!(" opacity=\"{:.2}\"", st.opacitet)); }
        kropp.push_str(" d=\""); kropp.push_str(&d); kropp.push_str("\"/>");
    }
    Ok(Normaliserad { w: (bw * k).round().max(1.0) as u16, h: (bh * k).round().max(1.0) as u16, kropp, banor })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gradient_och_transform_plattas() {
        let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><defs><linearGradient id="g"><stop offset="0" stop-color="#ff0000"/><stop offset="1" stop-color="#00ff00"/></linearGradient></defs><g transform="translate(2 2)"><rect width="4" height="4" fill="url(#g)"/><rect x="1" width="4" height="4" fill="url(#g)"/></g></svg>"##;
        let n = normalisera(svg, false).unwrap();
        assert_eq!(n.banor, 1, "{}", n.kropp);          // två rektanglar med samma färg => en bana
        assert!(!n.kropp.contains("url("));
        assert_eq!((n.w, n.h), (512, 410));
    }
}
