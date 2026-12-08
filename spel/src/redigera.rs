//! Nivåredigeraren (F2 i en bana eller en nivå): klicka för att välja, dra för att flytta, hjulet ändrar ett blocks höjd,
//! katalogen (design/katalog.rs) sätter ut nytt där hårkorset står, Ctrl+Z ångrar, Delete tar bort, "Skicka" ger nivån som
//! text (en rad per sak) att klistra in i chatten. Allt annat i spelet (fysik, ritordning, nivåns mål) gäller som vanligt.

use crate::v3::{v3, V3};
use crate::varld::{self, Block};
use crate::Spel;
use std::fmt::Write;

/// det som är valt i redigeraren
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RObj { Block(usize), Sak(usize), Flagga, Start }

/// ett läge att ångra till
pub struct RLage { block: Vec<Block>, saker: Vec<(V3, &'static str, Option<usize>)>, flagga: Option<(V3, bool)>, start: Option<V3> }

fn snapp(v: f32) -> f32 { (v * 10.0).round() / 10.0 }

impl Spel {
    /// figuren Du (nivåns eller banans)
    fn red_du(&self) -> Option<usize> { self.niva.as_ref().map(|n| n.du).or(if self.bana { Some(self.valt) } else { None }).filter(|&i| i < self.v.aktorer.len()) }
    pub fn red_kan(&self) -> bool { self.bana || self.niva.is_some() }
    pub fn red_vaxla(&mut self) {
        if !self.red_kan() { self.red = false; return; }
        self.red = !self.red; self.red_val = None; self.red_drar = false;
        if let Some(d) = self.red_du() { self.v.aktorer[d].mal = crate::varld::Mal::Ingen; }
    }
    fn red_lage(&self) -> RLage {
        RLage { block: self.v.block.clone(), saker: self.v.foremal.clone(), flagga: self.v.malflagga, start: self.red_du().map(|d| self.v.aktorer[d].pos) }
    }
    fn red_spara(&mut self) { let l = self.red_lage(); self.red_angra.push(l); if self.red_angra.len() > 60 { self.red_angra.remove(0); } }
    pub fn red_angra(&mut self) {
        let Some(l) = self.red_angra.pop() else { return };
        self.v.block = l.block; self.v.bygg_om_block();
        self.v.foremal = l.saker; self.v.malflagga = l.flagga;
        if let Some(f) = l.flagga { if let Some(n) = self.niva.as_mut() { n.mal = f.0; n.klar = false; } }
        if let (Some(p), Some(d)) = (l.start, self.red_du()) { self.teleport(d, p); }
        self.red_val = None;
    }
    /// skärmrutan ett block täcker (hörnen projicerade)
    fn red_ruta(&self, b: &Block) -> Option<[f32; 4]> {
        let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for sx in [-1.0, 1.0] { for sy in [-1.0, 1.0] { for sz in [-1.0, 1.0] {
            let (x, y, _) = self.kam.proj(v3(b.c.x + sx * b.h.x, b.c.y + sy * b.h.y, b.c.z + sz * b.h.z))?;
            r = [r[0].min(x), r[1].min(y), r[2].max(x), r[3].max(y)];
        } } }
        Some(r)
    }
    /// klick: välj det som ligger under musen (små saker före block, det minsta blocket först)
    pub fn red_klick(&mut self, x: f32, y: f32) -> bool {
        let mut bast: Option<(f32, RObj)> = None;
        let mut prova = |d: f32, o: RObj| { if bast.map(|b| d < b.0).unwrap_or(true) { bast = Some((d, o)); } };
        for (i, f) in self.v.foremal.iter().enumerate() { if f.2.is_none() { if let Some((sx, sy, sc)) = self.kam.proj(f.0) { let d = ((sx - x).powi(2) + (sy - 0.15 * sc - y).powi(2)).sqrt(); if d < (0.4 * sc).max(26.0) { prova(d, RObj::Sak(i)); } } } }
        if let Some((p, _)) = self.v.malflagga { if let (Some((sx, sy, sc)), Some((_, yt, _))) = (self.kam.proj(p), self.kam.proj(p + v3(0.0, 2.2, 0.0))) { if (x - sx).abs() < (0.6 * sc).max(24.0) && y > yt - 10.0 && y < sy + 10.0 { prova(0.0, RObj::Flagga); } } }
        if let Some(d) = self.red_du() { if let Some((sx, sy, sc)) = self.kam.proj(self.v.aktorer[d].pos) { if (x - sx).abs() < 0.35 * sc && y < sy + 8.0 && y > sy - 1.8 * sc { prova(1.0, RObj::Start); } } }
        if bast.is_none() {
            let mut minst = f32::MAX;
            for (i, b) in self.v.block.iter().enumerate() { if let Some(r) = self.red_ruta(b) { if x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3] { let a = (r[2] - r[0]) * (r[3] - r[1]); if a < minst { minst = a; bast = Some((a, RObj::Block(i))); } } } }
        }
        self.red_val = bast.map(|b| b.1);
        if self.red_val.is_some() { self.red_spara(); self.red_drar = true; }
        self.red_val.is_some()
    }
    /// dra: det valda följer musen på marken (10 cm-rutnät); block behåller sin höjd, saker hamnar ovanpå det som står där
    pub fn red_dra(&mut self, x: f32, y: f32) {
        if !self.red_drar { return; }
        let (Some(val), Some(p)) = (self.red_val, self.kam.mot_marken(x, y)) else { return };
        let (px, pz) = (snapp(p.x), snapp(p.z));
        match val {
            RObj::Block(i) => { if let Some(b) = self.v.block.get_mut(i) { b.c.x = px; b.c.z = pz; } self.v.bygg_om_block(); }
            RObj::Sak(i) => { let gy = self.v.golv_y(px, pz); if let Some(f) = self.v.foremal.get_mut(i) { f.0 = v3(px, gy, pz); } }
            RObj::Flagga => { let q = v3(px, self.v.golv_y(px, pz), pz); self.v.malflagga = Some((q, false)); if let Some(n) = self.niva.as_mut() { n.mal = q; n.klar = false; } }
            RObj::Start => { if let Some(d) = self.red_du() { let q = v3(px, self.v.golv_y(px, pz) + 0.05, pz); self.teleport(d, q); } }
        }
    }
    pub fn red_slapp(&mut self) { self.red_drar = false; }
    /// hjulet: det valda blockets höjd i steg om 10 cm (marken kvar under det)
    pub fn red_hojd(&mut self, steg: f32) {
        let Some(RObj::Block(i)) = self.red_val else { return };
        self.red_spara();
        if let Some(b) = self.v.block.get_mut(i) { b.h.y = (b.h.y + steg * 0.05).clamp(0.1, 3.0); b.c.y = b.h.y; }
        self.v.bygg_om_block();
    }
    /// katalogen: sätt ut post `i` där hårkorset pekar (annars två meter framför Du)
    pub fn red_placera(&mut self, i: usize) {
        let Some(post) = crate::katalog::KATALOG.get(i) else { return };
        let fram = self.red_du().map(|d| self.v.aktorer[d].pos + v3(2.0, 0.0, 0.0)).unwrap_or(v3(self.kam.pos.x, 0.0, -3.0));
        let p = self.sikte_pa_marken().unwrap_or(fram);
        let (px, pz) = (snapp(p.x), snapp(p.z));
        self.red_spara();
        self.red_val = Some(match post.sort {
            crate::katalog::Sort::Block(sort, h) => { self.v.lagg_block(v3(px, h[1], pz), v3(h[0], h[1], h[2]), sort); RObj::Block(self.v.block.len() - 1) }
            crate::katalog::Sort::Sak(namn) => { let gy = self.v.golv_y(px, pz); self.v.foremal.push((v3(px, gy, pz), namn, None)); RObj::Sak(self.v.foremal.len() - 1) }
            crate::katalog::Sort::Flagga => { let q = v3(px, self.v.golv_y(px, pz), pz); self.v.malflagga = Some((q, false)); if let Some(n) = self.niva.as_mut() { n.mal = q; n.klar = false; } RObj::Flagga }
            crate::katalog::Sort::Start => { if let Some(d) = self.red_du() { let q = v3(px, self.v.golv_y(px, pz) + 0.05, pz); self.teleport(d, q); } RObj::Start }
        });
    }
    pub fn red_ta_bort(&mut self) {
        let Some(val) = self.red_val else { return };
        self.red_spara();
        match val {
            RObj::Block(i) => { if i < self.v.block.len() { self.v.block.remove(i); self.v.bygg_om_block(); } }
            RObj::Sak(i) => { if i < self.v.foremal.len() { self.v.foremal.remove(i); } }
            RObj::Flagga => { self.v.malflagga = None; }
            RObj::Start => {}
        }
        self.red_val = None;
    }
    /// nivån som text: en rad per sak (det som klistras in i chatten och blir en riktig nivå)
    pub fn red_text(&self) -> String {
        let mut s = String::from("# nivå (meter; block: mitt x y z, halva bredd höjd djup)\n");
        for b in &self.v.block { let kod = match b.sort { varld::HUS => "HUS", varld::LADA => "LADA", varld::TRAPPA => "TRAPPSTEG", _ => "STEN" }; let _ = writeln!(s, "{kod} {:.1} {:.2} {:.1} {:.2} {:.2} {:.2}", b.c.x, b.c.y, b.c.z, b.h.x, b.h.y, b.h.z); }
        for f in self.v.foremal.iter().filter(|f| f.2.is_none()) { let _ = writeln!(s, "SAK {} {:.1} {:.1}", f.1, f.0.x, f.0.z); }
        if let Some((p, _)) = self.v.malflagga { let _ = writeln!(s, "FLAGGA {:.1} {:.2} {:.1}", p.x, p.y, p.z); }
        if let Some(d) = self.red_du() { let p = self.v.aktorer[d].pos; let _ = writeln!(s, "START {:.1} {:.1}", p.x, p.z); }
        s
    }
    /// namnen i bilden (STEN-1, LADA-1, SAK-kruka-2 …), det valda markerat, och en rad överst
    pub fn rita_red(&self, s: &mut String) {
        if !self.red { return; }
        let r = |v: f32| (v * 10.0).round() / 10.0;
        let mut etikett = |s: &mut String, x: f32, y: f32, text: &str, vald: bool| {
            let b = text.chars().count() as f32 * 8.0 + 14.0;
            let (bg, fg) = if vald { ("#ffd75e", "#2a211c") } else { ("#2a211c", "#fff3c4") };
            let _ = write!(s, r##"<g transform="translate({} {})"><rect x="{}" y="-11" width="{}" height="20" rx="5" fill="{bg}" opacity=".9"/><text y="4" font-size="13" font-family="monospace" fill="{fg}" text-anchor="middle">{text}</text></g>"##, r(x), r(y), r(-b / 2.0), r(b));
        };
        let mut nr = std::collections::HashMap::new();
        for (i, b) in self.v.block.iter().enumerate() {
            let kod = match b.sort { varld::HUS => "HUS", varld::LADA => "LADA", varld::TRAPPA => "TRAPPSTEG", _ => "STEN" };
            let n = nr.entry(kod).or_insert(0); *n += 1;
            let vald = self.red_val == Some(RObj::Block(i));
            if let Some(q) = self.red_ruta(b) {
                if vald { let _ = write!(s, r##"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="#ffd75e" stroke-width="3" stroke-dasharray="8 5"/>"##, r(q[0]), r(q[1]), r(q[2] - q[0]), r(q[3] - q[1])); }
                etikett(s, (q[0] + q[2]) / 2.0, q[1] - 14.0, &format!("{kod}-{n}"), vald);
            }
        }
        for (i, f) in self.v.foremal.iter().enumerate() { if f.2.is_none() { if let Some((x, y, sc)) = self.kam.proj(f.0) { etikett(s, x, y - 0.5 * sc - 10.0, &format!("SAK-{}-{}", f.1, i + 1), self.red_val == Some(RObj::Sak(i))); } } }
        if let Some((p, _)) = self.v.malflagga { if let Some((x, y, _)) = self.kam.proj(p) { etikett(s, x, y + 16.0, "FLAGGA", self.red_val == Some(RObj::Flagga)); } }
        if let Some(d) = self.red_du() { if let Some((x, y, _)) = self.kam.proj(self.v.aktorer[d].pos) { etikett(s, x, y + 16.0, "START", self.red_val == Some(RObj::Start)); } }
        let rad = "REDIGERAR · klicka och dra · hjulet: blockets höjd · Delete: ta bort · Ctrl+Z: ångra · F2: spela";
        let b = rad.chars().count() as f32 * 7.6 + 24.0;
        let _ = write!(s, r##"<g transform="translate({} 22)"><rect x="{}" y="-14" width="{}" height="26" rx="6" fill="#ffd75e" opacity=".95"/><text y="4" font-size="13" font-family="sans-serif" fill="#2a211c" text-anchor="middle" textLength="{}" lengthAdjust="spacingAndGlyphs">{rad}</text></g>"##, r(self.kam.w / 2.0), r(-b / 2.0), r(b), r(b - 24.0));
    }
}
