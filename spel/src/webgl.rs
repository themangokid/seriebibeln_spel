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

pub struct Gl { defs: scen::Defs, pub horn: Vec<f32>, pub index: Vec<u32>, fyll: FillTessellator, kontur: StrokeTessellator, pub ms: f32, /** prov: ms att läsa SVG-texten, ms för nya trianglar, antal nya former (senaste bildrutan) */ pub tid_las: f32, pub tid_nya: f32, pub nya: usize, nat: std::collections::HashMap<(u64, i32, u32), Nat>, /** former som syntes för första gången i den här bildrutan, och i förra: sparas först när de syns igen */ ny: std::collections::HashMap<(u64, i32, u32), Nat>, forra_ny: std::collections::HashMap<(u64, i32, u32), Nat>, bild_nr: u32, rader: std::collections::HashMap<String, usize>, pub tabell: Vec<u8> }

impl Gl {
    pub fn ny() -> Gl { Gl { defs: scen::Defs::ur(&crate::Spel::defs()), horn: vec![], index: vec![], fyll: FillTessellator::new(), kontur: StrokeTessellator::new(), ms: 0.0, tid_las: 0.0, tid_nya: 0.0, nya: 0, nat: std::collections::HashMap::new(), ny: std::collections::HashMap::new(), forra_ny: std::collections::HashMap::new(), bild_nr: 0, rader: std::collections::HashMap::new(), tabell: vec![] } }

    /// en bildruta: allt i scenlistan till trianglar
    pub fn bygg(&mut self, bild: &str) {
        self.horn.clear(); self.index.clear();
        #[cfg(not(target_arch = "wasm32"))] let t0 = std::time::Instant::now();
        let lista = scen::las(bild, &mut self.defs);
        #[cfg(not(target_arch = "wasm32"))] { self.tid_las = t0.elapsed().as_secs_f32() * 1000.0; }
        self.tid_nya = 0.0; self.nya = 0;
        self.bild_nr += 1;
        // gradienternas färgtabell (färgerna kan ändras med tiden på dygnet): en rad om 256 punkter per gradient
        let mut id: Vec<&String> = self.defs.gradienter.keys().collect(); id.sort();
        self.rader = id.iter().enumerate().map(|(i, k)| (k.to_string(), i)).collect();
        self.tabell.clear();
        for k in &id { let st = match &self.defs.gradienter[*k] { Gradient::Linjar { stopp, .. } | Gradient::Radiell { stopp, .. } => stopp };
            for i in 0..256 { let c = if st.is_empty() { [0.0; 4] } else { stopp_vid(st, i as f32 / 255.0) }; let a = c[3]; self.tabell.extend_from_slice(&[(c[0] * a * 255.0).round() as u8, (c[1] * a * 255.0).round() as u8, (c[2] * a * 255.0).round() as u8, (a * 255.0).round() as u8]); } }
        for r in &lista { self.ritning(r); }
        // former som bara syntes en bildruta (en figur i rörelse) sparas inte: de glöms när nästa bildruta är klar.
        // Förut sparades allt i 600 bildrutor: 90 000 former, och spelet blev långsammare med tiden (2026-12-08)
        self.forra_ny = std::mem::take(&mut self.ny);
        // sparade former som inte syntes på länge glöms
        if self.bild_nr % 300 == 0 { let n = self.bild_nr; self.nat.retain(|_, v| n - v.sedd < 600); }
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
    /// formens trianglar: sparade, eller gjorda nu (lyon)
    fn nat_for(&mut self, nyckel: (u64, i32, u32), r: &Ritning, tol: f32, kontur: Option<&scen::Kontur>) {
        if let Some(n) = self.nat.get_mut(&nyckel) { n.sedd = self.bild_nr; return; }
        if self.ny.contains_key(&nyckel) { return; }
        if let Some(mut n) = self.forra_ny.remove(&nyckel) { n.sedd = self.bild_nr; self.nat.insert(nyckel, n); return; }
        #[cfg(not(target_arch = "wasm32"))] let t0 = std::time::Instant::now();
        let mut buf: VertexBuffers<[f32; 2], u32> = VertexBuffers::new();
        let ok = match kontur {
            None => self.fyll.tessellate_path(&r.bana, &FillOptions::tolerance(tol).with_fill_rule(FillRule::NonZero), &mut BuffersBuilder::new(&mut buf, |v: FillVertex| v.position().to_array())).is_ok(),
            Some(k) => { let o = StrokeOptions::tolerance(tol).with_line_width(k.bredd).with_line_join(if k.rund_fog { LineJoin::Round } else { LineJoin::Miter }).with_line_cap(if k.rund_ande { LineCap::Round } else { LineCap::Butt }); self.kontur.tessellate_path(&r.bana, &o, &mut BuffersBuilder::new(&mut buf, |v: StrokeVertex| v.position().to_array())).is_ok() }
        };
        if !ok { buf.vertices.clear(); buf.indices.clear(); }
        let bbox = lyon::algorithms::aabb::bounding_box(r.bana.iter());
        #[cfg(not(target_arch = "wasm32"))] { self.tid_nya += t0.elapsed().as_secs_f32() * 1000.0; }
        self.nya += 1;
        self.ny.insert(nyckel, Nat { horn: buf.vertices, index: buf.indices, bbox, sedd: self.bild_nr });
    }
    fn lagg_nat(&mut self, nyckel: (u64, i32, u32), f: impl Fn(&Gl, f32, f32, &lyon::math::Box2D) -> (f32, f32, ([f32; 4], [f32; 3]))) {
        let Some(n) = self.nat.get(&nyckel).or_else(|| self.ny.get(&nyckel)) else { return };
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
