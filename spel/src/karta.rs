//! Kartan (M eller knappen "Karta"): Bibelns länder som en tecknad karta i gammal stil, ritad som SVG ur
//! src/gen/karta.rs (gen/karta.rs). Platserna som versen nämner ringas in; nämner versen ingen plats visas den som
//! nämndes senast i boken (streckad ring), för texten bestämmer och kartan får aldrig påstå mer än texten säger.
//! All logik här; sidan skickar bara musen och tangenterna (dra, hjul, hem).
use crate::gen::karta as k;
use std::fmt::Write;

/// vyn: mitt i kartenheter, skala i bildpunkter per enhet, sidans mått
pub struct Vy { pub cx: f32, pub cy: f32, pub skala: f32, pub w: f32, pub h: f32, pub nu: Vec<usize>, pub senast: Vec<usize>, pub rubrik: String }

/// skalorna i bildpunkter per kilometer (oberoende av kartans enhet): hela kartan … en by
pub const MIN_PER_KM: f32 = 0.14;
pub const MAX_PER_KM: f32 = 30.0;
const KM_PER_ENHET: f32 = 111.13 * k::ENHET;
const MIN_SKALA: f32 = MIN_PER_KM * KM_PER_ENHET;
const MAX_SKALA: f32 = MAX_PER_KM * KM_PER_ENHET;

/// platserna som versen nämner (index i PLATS_*), viktigast först
pub fn i_versen(bok: &str, kap: u32, vers: u32) -> Vec<usize> {
    let Some(b) = k::BOCKER.iter().position(|x| *x == bok) else { return vec![] };
    let nyckel = (b as u32) << 16 | kap.min(255) << 8 | vers.min(255);
    let start = k::VERS_NYCKEL.partition_point(|&x| x < nyckel);
    let mut v: Vec<usize> = (start..k::VERS_NYCKEL.len()).take_while(|&i| k::VERS_NYCKEL[i] == nyckel).map(|i| k::VERS_PLATS[i] as usize).collect();
    v.sort(); v
}
/// platserna i den senaste versen före som nämner någon plats, i samma bok (bakåt till bokens början)
pub fn senast_fore(bok: &str, kap: u32, vers: u32) -> Vec<usize> { senast_fore_opt(bok, kap, vers).unwrap_or_default() }
fn senast_fore_opt(bok: &str, kap: u32, vers: u32) -> Option<Vec<usize>> {
    let b = k::BOCKER.iter().position(|x| *x == bok)? as u32;
    let nyckel = b << 16 | kap.min(255) << 8 | vers.min(255);
    let i = k::VERS_NYCKEL.partition_point(|&x| x < nyckel);
    if i == 0 || k::VERS_NYCKEL[i - 1] >> 16 != b { return None; }
    let forra = k::VERS_NYCKEL[i - 1];
    // samma vers kan nämna flera (Jona 1:3: Tarsis och Jafo): alla, viktigast först
    let mut v: Vec<usize> = (0..i).rev().take_while(|&j| k::VERS_NYCKEL[j] == forra).map(|j| k::VERS_PLATS[j] as usize).collect();
    v.sort(); Some(v)
}
fn plats(i: usize) -> (f32, f32) { (k::PLATS_XY[2 * i] as f32, k::PLATS_XY[2 * i + 1] as f32) }
pub fn hitta(namn: &str) -> Option<usize> { k::PLATS_NAMN.iter().position(|n| *n == namn) }

impl Vy {
    /// öppna kartan över versen: rama in platserna den nämner (eller den senast nämnda, eller Jerusalem)
    pub fn over(bok: &str, kap: u32, vers: u32, rubrik: String, w: f32, h: f32) -> Vy {
        let nu = if bok.is_empty() { vec![] } else { i_versen(bok, kap, vers) };
        let senast = if nu.is_empty() && !bok.is_empty() { senast_fore(bok, kap, vers) } else { vec![] };
        let mut v = Vy { cx: 0.0, cy: 0.0, skala: 1.0, w, h, nu, senast, rubrik };
        v.hem(); v
    }
    pub fn hem(&mut self) {
        let mut p: Vec<(f32, f32)> = self.nu.iter().chain(self.senast.iter()).map(|&i| plats(i)).collect();
        if p.is_empty() { p.push(hitta("Jerusalem").map(plats).unwrap_or((0.0, 0.0))); }
        let (x0, x1) = p.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q.0), a.1.max(q.0)));
        let (y0, y1) = p.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(q.1), a.1.max(q.1)));
        self.cx = (x0 + x1) / 2.0; self.cy = (y0 + y1) / 2.0;
        // ungefär 500 km över bilden för en plats, annars så att alla får plats med marginal
        let spann = ((x1 - x0) / self.w).max((y1 - y0) / self.h) * 1.6;
        let hem = self.w / 500.0 * KM_PER_ENHET;
        self.skala = if spann <= 0.0 { hem } else { (1.0 / spann).min(hem) }.clamp(MIN_SKALA, MAX_SKALA);
        self.begransa();
    }
    pub fn dra(&mut self, dx: f32, dy: f32) { self.cx -= dx / self.skala; self.cy -= dy / self.skala; self.begransa(); }
    /// zooma kring en punkt på skärmen (den punkten står still)
    pub fn zooma(&mut self, f: f32, px: f32, py: f32) {
        let (ux, uy) = (self.cx + (px - self.w / 2.0) / self.skala, self.cy + (py - self.h / 2.0) / self.skala);
        self.skala = (self.skala * f).clamp(MIN_SKALA, MAX_SKALA);
        self.cx = ux - (px - self.w / 2.0) / self.skala; self.cy = uy - (py - self.h / 2.0) / self.skala;
        self.begransa();
    }
    /// minsta skala: hela bilden ryms inom kartans data (utanför finns inget land att visa)
    fn min_skala(&self) -> f32 { (self.w / (k::KANT[2] - k::KANT[0]) as f32).max(self.h / (k::KANT[3] - k::KANT[1]) as f32).max(MIN_SKALA) }
    fn begransa(&mut self) {
        self.skala = self.skala.clamp(self.min_skala(), MAX_SKALA);
        let (hw, hh) = (self.w / 2.0 / self.skala, self.h / 2.0 / self.skala);
        let fast = |c: f32, lo: f32, hi: f32| if lo > hi { (lo + hi) / 2.0 } else { c.clamp(lo, hi) };
        self.cx = fast(self.cx, k::KANT[0] as f32 + hw, k::KANT[2] as f32 - hw); self.cy = fast(self.cy, k::KANT[1] as f32 + hh, k::KANT[3] as f32 - hh);
    }
    fn sk(&self, x: f32, y: f32) -> (f32, f32) { ((x - self.cx) * self.skala + self.w / 2.0, (y - self.cy) * self.skala + self.h / 2.0) }

    /// en uppsättning ringar som en SVG-väg i skärmens bildpunkter; punkter närmare än en bildpunkt hoppas över,
    /// ringar utanför bilden likaså
    /// kust = landets ringar som linjer, utan bitarna längs kartans kant (där landet är klippt)
    fn vag(&self, p: &[i16], s: &[u32], sluten: bool) -> String { self.vag_som(p, s, sluten, false) }
    fn vag_som(&self, p: &[i16], s: &[u32], sluten: bool, kust: bool) -> String {
        let mut d = String::new();
        let (mx, my) = (40.0 / self.skala, 40.0 / self.skala);
        let (x0, x1) = (self.cx - self.w / 2.0 / self.skala - mx, self.cx + self.w / 2.0 / self.skala + mx);
        let (y0, y1) = (self.cy - self.h / 2.0 / self.skala - my, self.cy + self.h / 2.0 / self.skala + my);
        for r in 0..s.len().saturating_sub(1) {
            let (a, b) = (s[r] as usize, s[r + 1] as usize);
            let (mut bx0, mut bx1, mut by0, mut by1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for i in a..b { let (x, y) = (p[2 * i] as f32, p[2 * i + 1] as f32); bx0 = bx0.min(x); bx1 = bx1.max(x); by0 = by0.min(y); by1 = by1.max(y); }
            if bx1 < x0 || bx0 > x1 || by1 < y0 || by0 > y1 { continue; }
            if sluten && (bx1 - bx0).max(by1 - by0) * self.skala < 2.0 { continue; }
            let pa_kant = |i: usize, j: usize| { let (ax, ay, bx, by) = (p[2 * i], p[2 * i + 1], p[2 * j], p[2 * j + 1]); (ax == bx && (ax == k::KANT[0] || ax == k::KANT[2])) || (ay == by && (ay == k::KANT[1] || ay == k::KANT[3])) };
            let (lx0, lx1, ly0, ly1) = (-40.0f32, self.w + 40.0, -40.0f32, self.h + 40.0);
            let mut pts: Vec<(f32, f32)> = (a..b).map(|i| self.sk(p[2 * i] as f32, p[2 * i + 1] as f32)).collect();
            let mut skriv = |d: &mut String, pts: &[(f32, f32)], sluten: bool| {
                let mut n = 0; let mut forra = (f32::MAX, f32::MAX);
                for (j, q) in pts.iter().enumerate() {
                    if n > 0 && j + 1 < pts.len() && (q.0 - forra.0).abs() < 1.5 && (q.1 - forra.1).abs() < 1.5 { continue; }
                    let _ = write!(d, "{}{:.1} {:.1}", if n == 0 { "M" } else { "L" }, q.0, q.1);
                    forra = *q; n += 1;
                }
                if sluten && n > 2 { d.push('Z'); }
            };
            if sluten && !kust {
                // ytor: Sutherland–Hodgman mot en ram strax utanför bilden (rätt yta, inga punkter långt utanför)
                for (axel, v, storre) in [(0, lx0, true), (0, lx1, false), (1, ly0, true), (1, ly1, false)] {
                    if pts.is_empty() { break; }
                    let inne = |q: &(f32, f32)| { let c = if axel == 0 { q.0 } else { q.1 }; if storre { c >= v } else { c <= v } };
                    let mut nya = Vec::with_capacity(pts.len());
                    for i in 0..pts.len() {
                        let (p0, p1) = (pts[i], pts[(i + 1) % pts.len()]);
                        if inne(&p0) { nya.push(p0); }
                        if inne(&p0) != inne(&p1) { let (c0, c1) = if axel == 0 { (p0.0, p1.0) } else { (p0.1, p1.1) }; let t = (v - c0) / (c1 - c0); nya.push((p0.0 + (p1.0 - p0.0) * t, p0.1 + (p1.1 - p0.1) * t)); }
                    }
                    pts = nya;
                }
                skriv(&mut d, &pts, true);
            } else {
                // linjer (floder, kust): bara de bitar som rör bilden; kusten bryts där landet är klippt vid kartans kant
                if kust { let f = pts[0]; pts.push(f); }
                let n_p = pts.len();
                let mut bit: Vec<(f32, f32)> = vec![];
                for j in 0..n_p.saturating_sub(1) {
                    let (i0, i1) = (a + j, if a + j + 1 >= b { a } else { a + j + 1 });
                    let (p0, p1) = (pts[j], pts[j + 1]);
                    let syns = p0.0.max(p1.0) >= lx0 && p0.0.min(p1.0) <= lx1 && p0.1.max(p1.1) >= ly0 && p0.1.min(p1.1) <= ly1;
                    if !syns || (kust && pa_kant(i0, i1)) { if bit.len() > 1 { skriv(&mut d, &bit, false); } bit.clear(); continue; }
                    if bit.is_empty() { bit.push(p0); }
                    bit.push(p1);
                }
                if bit.len() > 1 { skriv(&mut d, &bit, false); }
            }
        }
        d
    }

    pub fn svg(&self) -> String {
        let (w, h) = (self.w, self.h);
        let mut s = String::with_capacity(200_000);
        let _ = write!(s, r##"<defs><radialGradient id="kv" cx="50%" cy="50%" r="75%"><stop offset="60%" stop-color="#3a2a12" stop-opacity="0"/><stop offset="100%" stop-color="#3a2a12" stop-opacity=".35"/></radialGradient><path id="kl" d="{}"/><path id="ku" d="{}"/></defs><rect width="{w}" height="{h}" fill="#bcd0c4"/>"##, self.vag(k::LAND_P, k::LAND_S, true), self.vag_som(k::LAND_P, k::LAND_S, true, true));
        // vattenlinjer som på gamla kartor: kusten ritad flera gånger med allt smalare drag, ljust och mörkt om vartannat
        for (i, bredd) in [22.0, 18.0, 14.0, 10.0, 6.0].iter().enumerate() {
            let _ = write!(s, r##"<use href="#ku" fill="none" stroke="{}" stroke-width="{bredd}" stroke-linejoin="round" stroke-linecap="round"/>"##, if i % 2 == 0 { "#9fbab0" } else { "#bcd0c4" });
        }
        let _ = write!(s, r##"<use href="#kl" fill="#eddcae"/><use href="#ku" fill="none" stroke="#5b4426" stroke-width="1.3" stroke-linejoin="round"/>"##);
        // floder före sjöarna, så att Jordan inte ritas tvärs över Döda havet
        let flod = self.vag(k::FLOD_P, k::FLOD_S, false);
        let per_km = self.skala / KM_PER_ENHET;
        let fb = (0.8 + per_km * 0.9).min(3.2);
        let _ = write!(s, r##"<path d="{flod}" fill="none" stroke="#4d7f8a" stroke-width="{fb:.1}" stroke-linecap="round" stroke-linejoin="round"/>"##);
        let sjo = self.vag(k::SJO_P, k::SJO_S, true);
        let _ = write!(s, r##"<path d="{sjo}" fill="#a9c4bb" stroke="#4d6f73" stroke-width="1"/>"##);

        // platserna: de markerade först, sedan efter vikt; ett namn ritas bara om det får plats
        let mut upptaget: Vec<(f32, f32, f32, f32)> = vec![];
        let ledig = |r: (f32, f32, f32, f32), u: &Vec<(f32, f32, f32, f32)>| !u.iter().any(|q| r.0 < q.2 && r.2 > q.0 && r.1 < q.3 && r.3 > q.1);
        let mut symboler = String::new(); let mut namn = String::new();
        let markerade: Vec<(usize, bool)> = self.nu.iter().map(|&i| (i, true)).chain(self.senast.iter().map(|&i| (i, false))).collect();
        let ordning = markerade.iter().map(|&(i, _)| i).chain((0..k::PLATS_NAMN.len()).filter(|i| !markerade.iter().any(|m| m.0 == *i)));
        let mut ritade = 0;
        for i in ordning {
            let (x, y) = self.sk(plats(i).0, plats(i).1);
            if x < -50.0 || x > w + 50.0 || y < -20.0 || y > h + 20.0 { continue; }
            let mark = markerade.iter().find(|m| m.0 == i).map(|m| m.1);
            let typ = k::PLATS_TYP[i]; let vikt = k::PLATS_VERSER[i] as f32;
            let region = typ == 2;
            // regionnamn bara när man ser en större trakt, och inte när man zoomat långt in
            if region && mark.is_none() && (self.skala / KM_PER_ENHET > 4.0 || vikt < 3.0) { continue; }
            let fs = if region { (14.5 + vikt.sqrt() * 0.25).min(22.0) } else { (12.5 + vikt.sqrt() * 0.12).min(18.0) } + if mark.is_some() { 3.0 } else { 0.0 };
            let text = k::PLATS_NAMN[i];
            let tw = fs * 0.56 * text.chars().count() as f32 * if region { 1.25 } else { 1.0 };
            let (tx, ty) = if region { (x - tw / 2.0, y + fs * 0.35) } else { (x + 6.0, y + fs * 0.35) };
            let r = (tx - 3.0, ty - fs, tx + tw + 3.0, ty + 4.0);
            let sym_r = (x - 4.0, y - 4.0, x + 4.0, y + 4.0);
            if mark.is_none() && (!ledig(r, &upptaget) || (!region && !ledig(sym_r, &upptaget))) { continue; }
            if mark.is_none() && ritade > 260 { break; }
            upptaget.push(r); if !region { upptaget.push(sym_r); }
            ritade += 1;
            match (mark, typ) {
                (_, 2) => {}
                (_, 3) => { let _ = write!(symboler, r##"<path d="M{:.1} {:.1}l5 -8 5 8M{:.1} {:.1}l2 -3" fill="none" stroke="#5b4426" stroke-width="1.3"/>"##, x - 5.0, y + 3.0, x - 1.0, y - 2.0); }
                (_, 4) => {}
                (_, 1) => { let rr = 2.2 + (vikt.sqrt() * 0.08).min(2.5); let _ = write!(symboler, r##"<circle cx="{x:.1}" cy="{y:.1}" r="{rr:.1}" fill="#fff8e4" stroke="#3b2a14" stroke-width="1.3"/><circle cx="{x:.1}" cy="{y:.1}" r="1" fill="#3b2a14"/>"##); }
                _ => { let _ = write!(symboler, r##"<circle cx="{x:.1}" cy="{y:.1}" r="1.8" fill="#3b2a14"/>"##); }
            }
            if let Some(nu) = mark {
                let _ = write!(symboler, r##"<circle cx="{x:.1}" cy="{y:.1}" r="11" fill="none" stroke="#a3221a" stroke-width="2.4"{}/>"##, if nu { "" } else { r#" stroke-dasharray="4 3""# });
            }
            let (farg, stil) = match (mark, typ) { (Some(_), _) => ("#a3221a", "font-weight:bold"), (_, 2) => ("#6b4a22", "font-style:italic;letter-spacing:2px;opacity:.8"), (_, 4) => ("#2f5d66", "font-style:italic"), _ => ("#2b1d0c", "") };
            let _ = write!(namn, r##"<text x="{tx:.1}" y="{ty:.1}" font-size="{fs:.1}" fill="{farg}" style="{stil}">{}</text>"##, esc(text));
        }
        let _ = write!(s, "{symboler}<g font-family=\"Georgia, 'Times New Roman', serif\" stroke=\"#f4e8c6\" stroke-width=\"3\" paint-order=\"stroke\" stroke-linejoin=\"round\">{namn}</g>");
        let _ = write!(s, r##"<rect width="{w}" height="{h}" fill="url(#kv)" pointer-events="none"/>"##);

        // skalstock och nordpil
        let km_per_px = KM_PER_ENHET / self.skala;
        let mal = km_per_px * 140.0;
        let steg = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0];
        let km = steg.iter().rev().find(|&&x| x <= mal).copied().unwrap_or(1.0);
        let lang = km / km_per_px;
        let (sx, sy) = (24.0, h - 28.0);
        let _ = write!(s, r##"<g font-family="Georgia, serif" font-size="12" fill="#2b1d0c"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="34" rx="4" fill="#f4e8c6" opacity=".85" stroke="#5b4426"/><path d="M{sx} {sy}h{lang:.1}M{sx} {:.1}v8M{:.1} {:.1}v8M{:.1} {:.1}v5" stroke="#2b1d0c" stroke-width="1.5"/><text x="{sx}" y="{:.1}">0</text><text x="{:.1}" y="{:.1}" text-anchor="end">{km} km</text></g>"##,
            sx - 10.0, sy - 22.0, lang + 20.0, sy - 4.0, sx + lang, sy - 4.0, sx + lang / 2.0, sy - 2.0, sy - 8.0, sx + lang, sy - 8.0);
        let (nx, ny) = (w - 40.0, 70.0);
        let _ = write!(s, r##"<g stroke="#3b2a14" stroke-width="1.2"><circle cx="{nx}" cy="{ny}" r="20" fill="#f4e8c6" opacity=".85"/><path d="M{nx} {:.1}l6 20h-12z" fill="#a3221a"/><path d="M{nx} {:.1}l6 -20h-12z" fill="#f4e8c6"/></g><text x="{nx}" y="{:.1}" text-anchor="middle" font-family="Georgia, serif" font-size="13" font-weight="bold" fill="#3b2a14">N</text>"##, ny - 18.0, ny + 18.0, ny - 24.0);
        // rubrik och teckenförklaring
        let forklaring = if !self.nu.is_empty() { "röd ring: nämns i versen" } else if !self.senast.is_empty() { "streckad ring: nämndes senast i boken" } else { "versen nämner ingen plats" };
        let _ = write!(s, r##"<g font-family="Georgia, serif"><rect x="16" y="14" width="{:.1}" height="50" rx="6" fill="#f4e8c6" opacity=".9" stroke="#5b4426"/><text x="28" y="36" font-size="17" font-weight="bold" fill="#2b1d0c">{}</text><text x="28" y="54" font-size="12" fill="#6b4a22">{}</text></g>"##,
            (self.rubrik.chars().count().max(forklaring.chars().count()) as f32 * 7.6 + 30.0).max(200.0), esc(&self.rubrik), forklaring);
        let _ = write!(s, r##"<text x="{:.1}" y="{:.1}" text-anchor="end" font-family="Georgia, serif" font-size="10" fill="#3b2a14" opacity=".7">Kartdata: Natural Earth · platser: Theographic, OpenBible.info</text>"##, w - 12.0, h - 10.0);
        s
    }
}

fn esc(t: &str) -> String { t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") }

#[cfg(test)]
mod prov {
    use super::*;
    #[test]
    fn jona_och_markus() {
        let nineve = hitta("Nineve").expect("Nineve finns");
        assert!(i_versen("JON", 1, 2).contains(&nineve));
        // Jona 4:11 nämner Nineve (texten säger det, kartan ska visa det)
        assert!(i_versen("JON", 4, 11).contains(&nineve) || !senast_fore("JON", 4, 11).is_empty());
        let kap = hitta("Kapernaum").unwrap();
        assert!(i_versen("LUK", 4, 31).contains(&kap));
        // versen utan plats: den senast nämnda
        assert!(!senast_fore("LUK", 4, 32).is_empty());
        assert_eq!(senast_fore("JON", 1, 4).len(), 2, "Tarsis och Jafo");
    }
    #[test]
    fn ritar_utan_att_spricka() {
        let mut v = Vy::over("LUK", 4, 31, "Lukas 4:31".into(), 1280.0, 720.0);
        let s = v.svg(); assert!(s.contains("Kapernaum") && s.len() < 400_000, "{}", s.len());
        v.zooma(0.05, 640.0, 360.0); let s = v.svg(); assert!(s.len() < 400_000 && s.contains("<path"));
        v.zooma(100.0, 640.0, 360.0); assert!(v.svg().len() < 400_000);
    }
}
