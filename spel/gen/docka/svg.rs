//! Läser förlagornas SVG (platta former, tuschkontur) till polygoner i målarordning. Ren Rust, ingen rendering.
pub type P = (f32, f32);
#[derive(Clone, Debug)]
pub struct Form { pub p: Vec<P>, /// fyllning, eller linjens färg
    pub farg: String, /// konturens bredd (0 = ingen)
    pub kontur: f32, /// en öppen linje: bredden (annars 0 = yta)
    pub linje: f32, /// vilken sprite i en scen formen hör till (0 = scenens egen)
    pub grupp: usize, pub opacitet: f32 }
type M = [f32; 6];
fn mul(a: M, b: M) -> M { [a[0]*b[0]+a[2]*b[1], a[1]*b[0]+a[3]*b[1], a[0]*b[2]+a[2]*b[3], a[1]*b[2]+a[3]*b[3], a[0]*b[4]+a[2]*b[5]+a[4], a[1]*b[4]+a[3]*b[5]+a[5]] }
pub fn pa(m: M, p: P) -> P { (m[0]*p.0+m[2]*p.1+m[4], m[1]*p.0+m[3]*p.1+m[5]) }
fn tal(s: &str) -> Vec<f32> {
    let (mut ut, mut nu) = (vec![], String::new());
    for c in s.chars() { if (c == '-' && !nu.is_empty() && !nu.ends_with('e')) || !(c.is_ascii_digit() || matches!(c, '.' | '-' | 'e')) || (c == '.' && nu.contains('.')) { if let Ok(v) = nu.parse() { ut.push(v); } nu.clear(); } if c.is_ascii_digit() || matches!(c, '.' | '-' | 'e') { nu.push(c); } }
    if let Ok(v) = nu.parse() { ut.push(v); } ut
}
pub fn matris(t: &str) -> M {
    let mut m = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    for del in t.split(')') { let Some((n, a)) = del.split_once('(') else { continue }; let a = tal(a); let g = |i: usize, d: f32| a.get(i).copied().unwrap_or(d);
        let x = match n.trim_matches(|c: char| c.is_whitespace() || c == ',') { "translate" => [1.0, 0.0, 0.0, 1.0, g(0, 0.0), g(1, 0.0)], "scale" => [g(0, 1.0), 0.0, 0.0, g(1, g(0, 1.0)), 0.0, 0.0], "matrix" => [g(0,1.0),g(1,0.0),g(2,0.0),g(3,1.0),g(4,0.0),g(5,0.0)],
            "rotate" => { let (s, c) = g(0, 0.0).to_radians().sin_cos(); mul(mul([1.0,0.0,0.0,1.0,g(1,0.0),g(2,0.0)], [c, s, -s, c, 0.0, 0.0]), [1.0,0.0,0.0,1.0,-g(1,0.0),-g(2,0.0)]) } _ => continue };
        m = mul(m, x); }
    m
}
/// banan som en eller flera polygoner; `steg` = segment per kurva
pub fn bana(d: &str) -> Vec<(Vec<P>, bool)> {
    let mut ut: Vec<(Vec<P>, bool)> = vec![]; let mut nu: Vec<P> = vec![]; let mut p: P = (0.0, 0.0); let mut start = p;
    let mut i = 0; let b: Vec<char> = d.chars().collect();
    while i < b.len() { let c = b[i]; i += 1; if !c.is_ascii_alphabetic() { continue; }
        let s: String = b[i..].iter().take_while(|x| !x.is_ascii_alphabetic() || **x == 'e').collect(); i += s.chars().count();
        let a = tal(&s); let rel = c.is_lowercase(); let q = |p: P, x: f32, y: f32| if rel { (p.0 + x, p.1 + y) } else { (x, y) };
        match c.to_ascii_uppercase() {
            'M' => { if nu.len() > 1 { ut.push((std::mem::take(&mut nu), false)); } nu.clear(); for (k, w) in a.chunks(2).enumerate() { if w.len() == 2 { p = q(p, w[0], w[1]); if k == 0 { start = p; } nu.push(p); } } }
            'L' => for w in a.chunks(2) { if w.len() == 2 { p = q(p, w[0], w[1]); nu.push(p); } },
            'H' => for x in a { p = (if rel { p.0 + x } else { x }, p.1); nu.push(p); }, 'V' => for y in a { p = (p.0, if rel { p.1 + y } else { y }); nu.push(p); },
            'Q' => for w in a.chunks(4) { if w.len() == 4 { let (k, e) = (q(p, w[0], w[1]), q(p, w[2], w[3])); for j in 1..=8 { let t = j as f32 / 8.0; let u = 1.0 - t; nu.push((u*u*p.0+2.0*u*t*k.0+t*t*e.0, u*u*p.1+2.0*u*t*k.1+t*t*e.1)); } p = e; } },
            'C' => for w in a.chunks(6) { if w.len() == 6 { let (k, l, e) = (q(p, w[0], w[1]), q(p, w[2], w[3]), q(p, w[4], w[5])); for j in 1..=8 { let t = j as f32 / 8.0; let u = 1.0 - t; nu.push((u*u*u*p.0+3.0*u*u*t*k.0+3.0*u*t*t*l.0+t*t*t*e.0, u*u*u*p.1+3.0*u*u*t*k.1+3.0*u*t*t*l.1+t*t*t*e.1)); } p = e; } },
            'A' => for w in a.chunks(7) { if w.len() == 7 { let e = q(p, w[5], w[6]); let (r, r2) = (w[0].abs().max(0.01), w[1].abs().max(0.01));
                // cirkelbåge i skalade koordinater (rotationen är alltid 0 i förlagorna)
                let (x1, y1, x2, y2) = (p.0 / r, p.1 / r2, e.0 / r, e.1 / r2); let (dx, dy) = (x2 - x1, y2 - y1); let l = (dx * dx + dy * dy).sqrt().max(1e-5); let s = (l / 2.0).max(1.0); let h = (s * s - l * l / 4.0).max(0.0).sqrt(); let sg = if (w[3] != 0.0) == (w[4] != 0.0) { -1.0 } else { 1.0 };
                let (cx, cy) = ((x1 + x2) / 2.0 - sg * h * dy / l * -1.0 * -1.0, (y1 + y2) / 2.0 + sg * h * dx / l); let (a0, mut a1) = ((y1 - cy).atan2(x1 - cx), (y2 - cy).atan2(x2 - cx)); if w[4] != 0.0 { while a1 < a0 { a1 += std::f32::consts::TAU; } } else { while a1 > a0 { a1 -= std::f32::consts::TAU; } }
                for j in 1..=16 { let t = a0 + (a1 - a0) * j as f32 / 16.0; nu.push(((cx + t.cos() * s) * r, (cy + t.sin() * s) * r2)); } p = e; } },
            'Z' => { if nu.len() > 2 { ut.push((std::mem::take(&mut nu), true)); } nu.clear(); p = start; nu.push(p); }
            _ => {}
        }
    }
    if nu.len() > 1 { ut.push((nu, false)); } ut
}
/// ett rör runt en linje: vänster kant, rund ände, höger kant, rund ände
pub fn ror(p: &[P], w: f32) -> Vec<P> {
    let mut q: Vec<P> = vec![]; for x in p { if q.last().map_or(true, |l| (l.0 - x.0).hypot(l.1 - x.1) > 0.05) { q.push(*x); } } if q.len() < 2 { let c = p[0]; return (0..12).map(|i| { let a = i as f32 / 12.0 * 6.2832; (c.0 + a.cos() * w / 2.0, c.1 + a.sin() * w / 2.0) }).collect(); }
    let n = q.len(); let r = w / 2.0; let nrm = |i: usize| { let (a, b) = (q[i.saturating_sub(1)], q[(i + 1).min(n - 1)]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = dx.hypot(dy).max(1e-4); (-dy / l, dx / l) };
    let mut ut: Vec<P> = (0..n).map(|i| { let m = nrm(i); (q[i].0 + m.0 * r, q[i].1 + m.1 * r) }).collect();
    let ande = |c: P, m: P, ut: &mut Vec<P>| { let a0 = m.1.atan2(m.0); for j in 1..6 { let a = a0 - j as f32 / 6.0 * std::f32::consts::PI; ut.push((c.0 + a.cos() * r, c.1 + a.sin() * r)); } };
    ande(q[n - 1], nrm(n - 1), &mut ut); for i in (0..n).rev() { let m = nrm(i); ut.push((q[i].0 - m.0 * r, q[i].1 - m.1 * r)); } let m = nrm(0); ande(q[0], (-m.0, -m.1), &mut ut); ut
}
#[derive(Clone)] struct Arv { m: M, fyll: String, streck: String, bredd: f32, op: f32, djup: usize, grupp: usize }
/// alla former i målarordning. I en scen får varje inbäddad sprite (en <g transform> direkt i scenen) ett eget gruppnummer.
pub fn las(text: &str) -> Vec<Form> {
    let doc = roxmltree::Document::parse(text).expect("svg"); let mut ut = vec![]; let mut grupper = 0;
    fn ga(n: roxmltree::Node, a: Arv, ut: &mut Vec<Form>, grupper: &mut usize) {
        for c in n.children().filter(|c| c.is_element()) {
            let mut b = a.clone(); let g = |k: &str| c.attribute(k);
            if let Some(t) = g("transform") { b.m = mul(b.m, matris(t)); } if let Some(f) = g("fill") { b.fyll = f.into(); } if let Some(f) = g("stroke") { b.streck = f.into(); } if let Some(w) = g("stroke-width").and_then(|w| w.parse().ok()) { b.bredd = w; } if let Some(o) = g("opacity").or(g("fill-opacity")).and_then(|w| w.parse::<f32>().ok()) { b.op *= o; }
            let v = |k: &str| g(k).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
            let ell = |cx: f32, cy: f32, rx: f32, ry: f32| -> Vec<P> { (0..28).map(|i| { let t = i as f32 / 28.0 * 6.283185; (cx + t.cos() * rx, cy + t.sin() * ry) }).collect() };
            let banor: Vec<(Vec<P>, bool)> = match c.tag_name().name() {
                "g" => { b.djup += 1; if a.djup == 1 && a.grupp == 0 && g("transform").is_some() && c.children().filter(|x| x.is_element()).count() == 1 && c.first_element_child().map_or(false, |x| x.has_tag_name("g") && x.attribute("stroke-width") == Some("3.2")) { *grupper += 1; b.grupp = *grupper; } ga(c, b, ut, grupper); continue }
                "path" => bana(g("d").unwrap_or("")), "circle" => vec![(ell(v("cx"), v("cy"), v("r"), v("r")), true)], "ellipse" => vec![(ell(v("cx"), v("cy"), v("rx"), v("ry")), true)],
                "rect" => { let (x, y, w, h) = (v("x"), v("y"), v("width"), v("height")); let r = v("rx").min(w / 2.0).min(h / 2.0); vec![(if r < 0.5 { vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)] } else { let mut p = vec![]; for (cx, cy, a0) in [(x + w - r, y + r, -90.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0)] { for j in 0..=4 { let t = (a0 + j as f32 * 22.5).to_radians(); p.push((cx + t.cos() * r, cy + t.sin() * r)); } } p }, true)] }
                "line" => vec![(vec![(v("x1"), v("y1")), (v("x2"), v("y2"))], false)], "polygon" => { let t = tal(g("points").unwrap_or("")); vec![(t.chunks(2).filter(|w| w.len() == 2).map(|w| (w[0], w[1])).collect(), true)] } _ => continue };
            let sk = (b.m[0] * b.m[3] - b.m[1] * b.m[2]).abs().sqrt(); let kontur = if b.streck == "none" { 0.0 } else { b.bredd * sk };
            for (p, _) in banor { let p: Vec<P> = p.into_iter().map(|q| pa(b.m, q)).collect();
                if b.fyll != "none" { if p.len() > 2 { ut.push(Form { p, farg: b.fyll.clone(), kontur, linje: 0.0, grupp: b.grupp, opacitet: b.op }); } }
                else if kontur > 0.0 { ut.push(Form { p, farg: b.streck.clone(), kontur: 0.0, linje: kontur, grupp: b.grupp, opacitet: b.op }); } }
        }
    }
    ga(doc.root_element(), Arv { m: [1.0,0.0,0.0,1.0,0.0,0.0], fyll: "#000000".into(), streck: "none".into(), bredd: 1.0, op: 1.0, djup: 0, grupp: 0 }, &mut ut, &mut grupper);
    // rör: en tuschlinje följd av samma linje i färg blir en yta med kontur
    let mut klar: Vec<Form> = vec![]; let tusch = |f: &str| f.eq_ignore_ascii_case("#241C16");
    for f in ut { if f.linje > 0.0 && !tusch(&f.farg) { if let Some(i) = klar.iter().rposition(|k| k.linje > f.linje && tusch(&k.farg) && k.p.len() == f.p.len() && k.grupp == f.grupp && k.p.iter().zip(&f.p).all(|(a, b)| (a.0 - b.0).abs() + (a.1 - b.1).abs() < 0.05)) { let k = klar.remove(i); klar.push(Form { p: ror(&f.p, f.linje), kontur: (k.linje - f.linje) / 2.0, linje: 0.0, ..f }); continue; } } klar.push(f); }
    klar
}
