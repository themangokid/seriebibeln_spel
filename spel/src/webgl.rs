//! WebGL-grenen, provversion: bildrutan (spelets SVG-text, samma som SVG-vägen visar) → scenlistan (scen.rs) →
//! trianglar med lyon → en hörnbuffert i wasm-minnet som sidan laddar upp till WebGL2 och ritar i ett enda anrop.
//! Hörn: x y r g b a u v g (9 tal), i bildens koordinater (1280 × 720). r g b a: fast färg, förmultiplicerad alfa.
//! Gradienter ritas exakt i grafikkortet: varje gradient är en rad i en färgtabell (256 punkter, gl_tabell_*);
//! g ≥ 0: linjär, u = läget längs gradienten (linjärt i bilden, så det räknas per hörn); g ≤ −2: radiell, (u, v) =
//! läget relativt mitten i radier; g = −1: fast färg. a bär genomskinligheten för gradienter.
//!
//! Förenklat i provversionen: en grupps genomskinlighet läggs på varje ritning för sig.

use crate::scen::{self, Farg, Gradient, Ritning};
use lyon::math::point;
use lyon::tessellation::{BuffersBuilder, FillOptions, FillRule, FillTessellator, FillVertex, LineCap, LineJoin, StrokeOptions, StrokeTessellator, StrokeVertex, VertexBuffers};

/// en forms trianglar i dess egna koordinater (sparade: samma form ritas varje bildruta, bara flyttad)
struct Nat { horn: Vec<[f32; 2]>, index: Vec<u32>, bbox: lyon::math::Box2D, sedd: u32 }

/// en dels trianglar: hörn (9 tal vardera) och index från 0
struct DelNat { horn: Vec<f32>, index: Vec<u32> }

fn hash<T: std::hash::Hash + ?Sized>(t: &T) -> u64 { use std::hash::Hasher; let mut h = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut h); h.finish() }

pub struct Gl { defs: scen::Defs, pub horn: Vec<f32>, pub index: Vec<u32>, fyll: FillTessellator, kontur: StrokeTessellator, pub ms: f32, /** prov: ms att läsa SVG-texten, ms för nya trianglar, antal nya former (senaste bildrutan) */ pub tid_las: f32, pub tid_nya: f32, pub nya: usize, nat: std::collections::HashMap<(u64, i32, u32), Nat>, /** former som syntes för första gången i den här bildrutan, och i förra: sparas först när de syns igen */ ny: std::collections::HashSet<(u64, i32, u32)>, forra_ny: std::collections::HashSet<(u64, i32, u32)>, /** en form som syns för första gången: trianglarna här, återanvänds (ingen ny minnesplats) */ tmp: Nat, tmp_nyckel: Option<(u64, i32, u32)>, bild_nr: u32, /** delarnas trianglar (färdiga, utan flytt) och när de sågs */ delnat: std::collections::HashMap<u64, (DelNat, u32)>, /** definitionsdelar som redan lästs */ defdelar: std::collections::HashSet<u64>, rader: std::collections::HashMap<String, usize>, pub tabell: Vec<u8> }

impl Gl {
    pub fn ny() -> Gl { Gl { defs: scen::Defs::ur(&crate::Spel::defs()), horn: vec![], index: vec![], fyll: FillTessellator::new(), kontur: StrokeTessellator::new(), ms: 0.0, tid_las: 0.0, tid_nya: 0.0, nya: 0, nat: std::collections::HashMap::new(), ny: std::collections::HashSet::new(), forra_ny: std::collections::HashSet::new(), tmp: Nat { horn: vec![], index: vec![], bbox: lyon::math::Box2D::zero(), sedd: 0 }, tmp_nyckel: None, bild_nr: 0, delnat: std::collections::HashMap::new(), defdelar: std::collections::HashSet::new(), rader: std::collections::HashMap::new(), tabell: vec![] } }

    /// en bildruta: delarna (bild.rs skriver bilden i delar; en del som bara flyttats skrivs "<!--t dx dy-->" + samma
    /// text som förut) → trianglar. En del vars text inte ändrats återanvänds helt, bara förskjuten; bara delar som
    /// ändrats (figurer i rörelse, block nära kameran) läses och styckas. Förut lästes hela bilden varje bildruta.
    pub fn bygg(&mut self, bild: &str) {
        self.horn.clear(); self.index.clear();
        self.tid_nya = 0.0; self.nya = 0; self.bild_nr += 1;
        #[cfg(not(target_arch = "wasm32"))] let t0 = std::time::Instant::now();
        let mut delar: Vec<(f32, f32, &str)> = vec![];
        for lager in bild.split("<!--lager-->") { for d in lager.split("<!--del-->") {
            if let Some(r) = d.strip_prefix("<!--t ") { if let Some(e) = r.find("-->") { let mut it = r[..e].split_whitespace().filter_map(|x| x.parse::<f32>().ok()); delar.push((it.next().unwrap_or(0.0), it.next().unwrap_or(0.0), &r[e + 3..])); continue; } }
            delar.push((0.0, 0.0, d));
        } }
        // först delarna med definitioner (textens tecken, gradienter, färgklasser), när de ändrats; deras text ingår i
        // nyckeln för varje del, så att en del ritas om när tecknen eller färgerna bytts
        let mut stil = 0u64;
        for (_, _, d) in &delar {
            if d.contains("<defs") || d.contains("<symbol") || d.contains("<style") || d.contains("Gradient") {
                // bara definitionerna själva: delen kan också rita (himlen, molnen som driver) och ändras då varje bildruta
                let h = hash(&definitioner(d)); stil = stil.rotate_left(5) ^ h;
                if self.defdelar.insert(h) { let _ = scen::las_del(d, &mut self.defs); }
            }
        }
        if self.defdelar.len() > 2000 { self.defdelar.clear(); }
        // gradienternas färgtabell: en rad om 256 punkter per gradient
        let mut id: Vec<&String> = self.defs.gradienter.keys().collect(); id.sort();
        self.rader = id.iter().enumerate().map(|(i, k)| (k.to_string(), i)).collect();
        self.tabell.clear();
        for k in &id { let st = match &self.defs.gradienter[*k] { Gradient::Linjar { stopp, .. } | Gradient::Radiell { stopp, .. } => stopp };
            for i in 0..256 { let c = if st.is_empty() { [0.0; 4] } else { stopp_vid(st, i as f32 / 255.0) }; let a = c[3]; self.tabell.extend_from_slice(&[(c[0] * a * 255.0).round() as u8, (c[1] * a * 255.0).round() as u8, (c[2] * a * 255.0).round() as u8, (a * 255.0).round() as u8]); } }
        stil ^= hash(&id);
        if std::env::var("DELAR").is_ok() && self.bild_nr % 100 == 0 { let defd: Vec<usize> = delar.iter().filter(|(_, _, d)| d.contains("<defs") || d.contains("<symbol") || d.contains("<style") || d.contains("Gradient")).map(|(_, _, d)| d.len()).collect(); let traff = delar.iter().filter(|(_, _, d)| self.delnat.contains_key(&hash(&(*d, stil)))).count(); eprintln!("bild {}: {} delar, {} träffar, stil {:x}, definitionsdelar {:?}", self.bild_nr, delar.len(), traff, stil, defd); }
        #[cfg(not(target_arch = "wasm32"))] { self.tid_las = 0.0; let _ = t0; }
        for (dx, dy, d) in delar {
            let nyckel = hash(&(d, stil));
            let (h0, i0) = (self.horn.len(), self.index.len());
            if let Some(m) = self.delnat.get_mut(&nyckel) {
                m.1 = self.bild_nr;
                let bas = (h0 / 9) as u32;
                self.horn.extend_from_slice(&m.0.horn);
                self.index.extend(m.0.index.iter().map(|i| i + bas));
            } else {
                #[cfg(not(target_arch = "wasm32"))] let t1 = std::time::Instant::now();
                let lista = scen::las_del(d, &mut self.defs);
                #[cfg(not(target_arch = "wasm32"))] { self.tid_las += t1.elapsed().as_secs_f32() * 1000.0; }
                for r in &lista { self.ritning(r); }
                let bas = (h0 / 9) as u32;
                let nat = Nat { horn: vec![], index: self.index[i0..].iter().map(|i| i - bas).collect(), bbox: lyon::math::Box2D::zero(), sedd: 0 };
                self.delnat.insert(nyckel, (DelNat { horn: self.horn[h0..].to_vec(), index: nat.index }, self.bild_nr));
            }
            if dx != 0.0 || dy != 0.0 { let mut k = h0; while k < self.horn.len() { self.horn[k] += dx; self.horn[k + 1] += dy; k += 9; } }
        }
        // former och delar som inte syntes på länge glöms; former som bara syntes en bildruta sparas inte
        self.forra_ny = std::mem::take(&mut self.ny);
        let n = self.bild_nr;
        if n % 30 == 0 { self.delnat.retain(|_, v| n - v.1 < 60); }
        if n % 300 == 0 { self.nat.retain(|_, v| n - v.sedd < 600); }
    }

    fn farg_vid(&self, f: &Farg, opacitet: f32, bbox: &lyon::math::Box2D, x: f32, y: f32) -> ([f32; 4], [f32; 3]) {
        let (w, h) = ((bbox.max.x - bbox.min.x).max(1e-3), (bbox.max.y - bbox.min.y).max(1e-3));
        let (bu, bv) = ((x - bbox.min.x) / w, (y - bbox.min.y) / h);
        if let Farg::Gradient(id) = f {
            if let (Some(rad), Some(g)) = (self.rader.get(id), self.defs.gradienter.get(id)) {
                return match g {
                    Gradient::Linjar { x1, y1, x2, y2, .. } => { let (dx, dy) = (x2 - x1, y2 - y1); let l2 = (dx * dx + dy * dy).max(1e-6); ([0.0, 0.0, 0.0, opacitet], [((bu - x1) * dx + (bv - y1) * dy) / l2, 0.0, *rad as f32]) }
                    Gradient::Radiell { cx, cy, r, .. } => ([0.0, 0.0, 0.0, opacitet], [(bu - cx) / r.max(1e-6), (bv - cy) / r.max(1e-6), -2.0 - *rad as f32]),
                };
            }
        }
        let c = match f {
            Farg::Fast(c) => *c,
            Farg::Klass(_) | Farg::Arv => [0.0, 0.0, 0.0, 1.0],
            Farg::Gradient(id) => match self.defs.gradienter.get(id) {
                Some(Gradient::Linjar { x1, y1, x2, y2, stopp }) if !stopp.is_empty() => {
                    // objectBoundingBox: punkten i lådans 0–1-koordinater, projicerad på gradientens linje
                    let (w, h) = ((bbox.max.x - bbox.min.x).max(1e-3), (bbox.max.y - bbox.min.y).max(1e-3));
                    let (u, v) = ((x - bbox.min.x) / w, (y - bbox.min.y) / h);
                    let (dx, dy) = (x2 - x1, y2 - y1); let l2 = (dx * dx + dy * dy).max(1e-6);
                    let t = (((u - x1) * dx + (v - y1) * dy) / l2).clamp(0.0, 1.0);
                    stopp_vid(stopp, t)
                }
                Some(Gradient::Radiell { stopp, .. }) if !stopp.is_empty() => stopp_vid(stopp, 0.5),
                _ => [0.0, 0.0, 0.0, 0.0],
            },
        };
        let a = c[3] * opacitet;
        ([c[0] * a, c[1] * a, c[2] * a, a], [0.0, 0.0, -1.0])
    }

    fn ritning(&mut self, r: &Ritning) {
        let m = r.matris;
        let skala = (m[0] * m[3] - m[1] * m[2]).abs().sqrt().max(1e-4);
        // toleransen i formens egna koordinater: 0,25 bildpunkter; sparas per fördubbling av skalan
        let steg = skala.log2().floor() as i32;
        let tol = (0.25 / 2f32.powi(steg + 1)).max(1e-4);
        let tr = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        if let Some(f) = r.fyll.clone() {
            let nyckel = (r.form, steg, 0u32);
            self.nat_for(nyckel, r, tol, None);
            self.lagg_nat(nyckel, |s, x, y, bbox| { let (sx, sy) = tr(x, y); (sx, sy, s.farg_vid(&f, r.opacitet, bbox, x, y)) });
        }
        if let Some(k) = &r.kontur {
            let nyckel = (r.form, steg, k.bredd.to_bits() ^ ((k.rund_fog as u32) << 30) ^ ((k.rund_ande as u32) << 31) | 1);
            self.nat_for(nyckel, r, tol, Some(k));
            let c = Farg::Fast(k.farg);
            self.lagg_nat(nyckel, |s, x, y, bbox| { let (sx, sy) = tr(x, y); (sx, sy, s.farg_vid(&c, r.opacitet, bbox, x, y)) });
        }
    }
    /// formens trianglar: sparade; eller gjorda nu (en snabb solfjäder för konvexa former, annars lyon). En form som
    /// syns för första gången sparas inte (den ritas ur `tmp`); syns den igen i nästa bildruta sparas den.
    fn nat_for(&mut self, nyckel: (u64, i32, u32), r: &Ritning, tol: f32, kontur: Option<&scen::Kontur>) {
        if let Some(n) = self.nat.get_mut(&nyckel) { n.sedd = self.bild_nr; return; }
        #[cfg(not(target_arch = "wasm32"))] let t0 = std::time::Instant::now();
        let mut n = std::mem::replace(&mut self.tmp, Nat { horn: vec![], index: vec![], bbox: lyon::math::Box2D::zero(), sedd: 0 });
        n.horn.clear(); n.index.clear();
        let snabb = kontur.is_none() && konvex_solfjader(&r.bana, tol, &mut n.horn, &mut n.index);
        if !snabb {
            n.horn.clear(); n.index.clear();
            let mut buf: VertexBuffers<[f32; 2], u32> = VertexBuffers { vertices: std::mem::take(&mut n.horn), indices: std::mem::take(&mut n.index) };
            let ok = match kontur {
                None => self.fyll.tessellate_path(&r.bana, &FillOptions::tolerance(tol).with_fill_rule(FillRule::NonZero), &mut BuffersBuilder::new(&mut buf, |v: FillVertex| v.position().to_array())).is_ok(),
                Some(k) => { let o = StrokeOptions::tolerance(tol).with_line_width(k.bredd).with_line_join(if k.rund_fog { LineJoin::Round } else { LineJoin::Miter }).with_line_cap(if k.rund_ande { LineCap::Round } else { LineCap::Butt }); self.kontur.tessellate_path(&r.bana, &o, &mut BuffersBuilder::new(&mut buf, |v: StrokeVertex| v.position().to_array())).is_ok() }
            };
            if !ok { buf.vertices.clear(); buf.indices.clear(); }
            n.horn = buf.vertices; n.index = buf.indices;
        }
        n.bbox = lyon::algorithms::aabb::bounding_box(r.bana.iter()); n.sedd = self.bild_nr;
        #[cfg(not(target_arch = "wasm32"))] { self.tid_nya += t0.elapsed().as_secs_f32() * 1000.0; }
        self.nya += 1;
        if self.forra_ny.contains(&nyckel) || self.ny.contains(&nyckel) {
            self.nat.insert(nyckel, Nat { horn: n.horn.clone(), index: n.index.clone(), bbox: n.bbox, sedd: self.bild_nr });
        } else { self.ny.insert(nyckel); }
        self.tmp = n; self.tmp_nyckel = Some(nyckel);
    }
    fn lagg_nat(&mut self, nyckel: (u64, i32, u32), f: impl Fn(&Gl, f32, f32, &lyon::math::Box2D) -> (f32, f32, ([f32; 4], [f32; 3]))) {
        let n = match self.nat.get(&nyckel) { Some(n) => n, None if self.tmp_nyckel == Some(nyckel) => &self.tmp, None => return };
        let bas = (self.horn.len() / 9) as u32;
        let mut horn = std::mem::take(&mut self.horn);
        for p in &n.horn { let (x, y, (c, g)) = f(self, p[0], p[1], &n.bbox); horn.extend_from_slice(&[x, y, c[0], c[1], c[2], c[3], g[0], g[1], g[2]]); }
        self.index.extend(n.index.iter().map(|i| i + bas));
        self.horn = horn;
    }

}

fn stopp_vid(st: &[scen::Stopp], t: f32) -> [f32; 4] {
    if t <= st[0].offset { return st[0].farg; }
    for w in st.windows(2) {
        if t <= w[1].offset { let u = ((t - w[0].offset) / (w[1].offset - w[0].offset).max(1e-6)).clamp(0.0, 1.0); let (a, b) = (w[0].farg, w[1].farg); return [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u, a[2] + (b[2] - a[2]) * u, a[3] + (b[3] - a[3]) * u]; }
    }
    st[st.len() - 1].farg
}

#[allow(dead_code)]
fn _punkt() { let _ = point(0.0, 0.0); }

static mut GL: Option<Gl> = None;
#[allow(static_mut_refs)]
fn gl() -> &'static mut Gl { unsafe { GL.get_or_insert_with(Gl::ny) } }

/// sidan: bygg trianglarna för bildrutan som tick() just skrev; antal index tillbaka
#[no_mangle]
#[allow(static_mut_refs)]
pub extern "C" fn gl_bygg() -> u32 { let bild = unsafe { crate::TEXT.clone() }; let g = gl(); g.bygg(&bild); g.index.len() as u32 }
#[no_mangle] pub extern "C" fn gl_horn_ptr() -> *const f32 { gl().horn.as_ptr() }
#[no_mangle] pub extern "C" fn gl_horn_len() -> u32 { gl().horn.len() as u32 }
#[no_mangle] pub extern "C" fn gl_index_ptr() -> *const u32 { gl().index.as_ptr() }
#[no_mangle] pub extern "C" fn gl_tabell_ptr() -> *const u8 { gl().tabell.as_ptr() }
#[no_mangle] pub extern "C" fn gl_tabell_rader() -> u32 { (gl().tabell.len() / 1024) as u32 }
impl Gl { /** hur många formers trianglar som är sparade (prov) */ pub fn antal_former(&self) -> usize { self.nat.len() } }

/// en sluten, konvex form med en enda delbana → solfjäder av trianglar i `p` och `idx` (false: lyon får göra det)
fn konvex_solfjader(bana: &lyon::path::Path, tol: f32, p: &mut Vec<[f32; 2]>, idx: &mut Vec<u32>) -> bool {
    use lyon::path::iterator::PathIterator;
    let mut delbanor = 0;
    for ev in bana.iter().flattened(tol) {
        match ev {
            lyon::path::Event::Begin { at } => { delbanor += 1; if delbanor > 1 { return false; } p.push(at.to_array()); }
            lyon::path::Event::Line { to, .. } => p.push(to.to_array()),
            lyon::path::Event::End { .. } => {}
            _ => return false,
        }
    }
    if p.len() > 1 && (p[0][0] - p[p.len() - 1][0]).abs() < 1e-4 && (p[0][1] - p[p.len() - 1][1]).abs() < 1e-4 { p.pop(); }
    if p.len() < 3 { return false; }
    // konvex: alla kryssprodukter (som inte är noll) har samma tecken
    let n = p.len(); let mut tecken = 0.0f32;
    for i in 0..n {
        let (a, b, c) = (p[i], p[(i + 1) % n], p[(i + 2) % n]);
        let k = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
        if k.abs() < 1e-6 { continue; }
        if tecken == 0.0 { tecken = k.signum(); } else if k.signum() != tecken { return false; }
    }
    for i in 1..n as u32 - 1 { idx.extend_from_slice(&[0, i, i + 1]); }
    true
}

/// det i en del som definierar (<defs>, <style>, gradienter), inte det som ritas
fn definitioner(d: &str) -> String {
    let mut ut = String::new();
    for (start, slut) in [("<defs", "</defs>"), ("<style", "</style>"), ("<linearGradient", "</linearGradient>"), ("<radialGradient", "</radialGradient>")] {
        let mut rest = d;
        while let Some(i) = rest.find(start) { let r = &rest[i..]; let e = r.find(slut).map(|e| e + slut.len()).unwrap_or(r.len()); ut.push_str(&r[..e]); rest = &r[e..]; }
    }
    ut
}
