//! Nivåredigeraren (F2 i en bana eller en nivå): klicka för att välja, dra för att flytta, hjulet ändrar ett blocks höjd,
//! katalogen (design/katalog.rs) sätter ut nytt där hårkorset står, Ctrl+Z ångrar, Delete tar bort, "Skicka" ger nivån som
//! text (en rad per sak) att klistra in i chatten. Allt annat i spelet (fysik, ritordning, nivåns mål) gäller som vanligt.

use crate::v3::{v3, V3};
use crate::varld::{self, Block};
use crate::{katalog, Spel};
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
    pub fn red_text(&self) -> String { let mut t = bana_text(&self.v.block, &self.v.foremal, self.v.malflagga.map(|f| f.0), self.red_du().map(|d| self.v.aktorer[d].pos)); if self.v.regn > 0.0 { t.push_str(&format!("REGN {:.1}\n", self.v.regn)); } t }
    /// namnen i bilden (STEN-1, LADA-1, SAK-kruka-2 …), det valda markerat, och en rad överst
    pub fn rita_red(&self, s: &mut String) {
        self.rita_red_inre(s);
    }
    /// en bana ur text in i världen: block, saker, flaggan och start (det som bärs ligger kvar)
    pub fn tillampa_text(&mut self, text: &str) {
        self.v.block.clear(); self.v.foremal.retain(|f| f.2.is_some()); self.v.regn = 0.0; self.v.kuliss.clear(); self.v.kamera = None;
        let mut mal = None; let mut start = None; let mut folk: Vec<(usize, f32, f32, f32, f32)> = vec![];
        for rad in text.lines() {
            let d: Vec<&str> = rad.split_whitespace().collect();
            let tal = |i: usize| d.get(i).and_then(|t| t.parse::<f32>().ok()).unwrap_or(0.0);
            match d.first().copied() {
                Some(k @ ("STEN" | "LADA" | "HUS" | "TRAPPSTEG")) => { let sort = match k { "HUS" => varld::HUS, "LADA" => varld::LADA, "TRAPPSTEG" => varld::TRAPPA, _ => varld::STEN }; self.v.block.push(Block { c: v3(tal(1), tal(2), tal(3)), h: v3(tal(4), tal(5), tal(6)), sort }); }
                Some("SAK") => { if let Some(p) = katalog::KATALOG.iter().find_map(|p| match p.sort { katalog::Sort::Sak(n) if Some(&n) == d.get(1) => Some(n), _ => None }) { let (x, z) = (tal(2), tal(3)); let y = self.v.golv_y(x, z); self.v.foremal.push((v3(x, y, z), p, None)); } }
                Some("FLAGGA") => mal = Some(v3(tal(1), tal(2), tal(3))),
                Some("REGN") => self.v.regn = tal(1),
                Some("PLATS") => { let namn = d[1..].join(" "); if let Some(t) = crate::plats::PLATSER.iter().position(|p| p.namn == namn) { self.v.plats = varld::Plats::Typ(t as u8); } }
                Some("KAMERA") => self.v.kamera = Some((tal(1), tal(2))),
                Some("MOTIV") => { if let Some(sort) = d.get(1).and_then(|n| kuliss_namn(n)) { self.v.kuliss.push((sort, tal(2), tal(3), if d.len() > 4 { tal(4) } else { 1.0 })); } }
                Some("FOLK") => folk.push((tal(1) as usize, tal(2), tal(3), tal(4), tal(5))),
                Some("START") => start = Some(v3(tal(1), 0.05, tal(2))),
                _ => {}
            }
        }
        self.v.bygg_om_block();
        self.satt_folk(&folk);
        if let Some(m) = mal { if let Some(n) = self.niva.as_mut() { n.mal = m; n.klar = false; } }
        self.v.malflagga = mal.map(|m| (m, false));
        if let (Some(p), Some(d)) = (start, self.red_du()) { let p = v3(p.x, self.v.golv_y(p.x, p.z) + 0.05, p.z); self.teleport(d, p); }
    }
    /// botens omdöme om banan som den står (None utan flagga eller start)
    pub fn red_dom(&self) -> Option<crate::bedom::Dom> {
        let (Some((m, _)), Some(d)) = (self.v.malflagga, self.red_du()) else { return None };
        Some(crate::bedom::bedom(&self.v.block, self.v.aktorer[d].pos, m))
    }
    /// "Föreslå": upp till fem varianter av banan (höjder, lägen) som boten kan klara, från lättast (A) till svårast (E).
    /// Trappor och hus står kvar; flaggan följer blocket den står på. Svaret: en rad per förslag, bokstav, tabb, omdöme.
    pub fn red_foresla(&mut self) -> String {
        let (Some((mal, _)), Some(d)) = (self.v.malflagga, self.red_du()) else { self.red_forslag.clear(); return String::new() };
        let start = self.v.aktorer[d].pos;
        let under_flagga = self.v.block.iter().position(|b| (mal.x - b.c.x).abs() <= b.h.x + 0.05 && (mal.z - b.c.z).abs() <= b.h.z + 0.05 && (b.c.y + b.h.y - mal.y).abs() < 0.2);
        let mut fro: u64 = (self.v.block.len() as u64 * 7919) ^ ((mal.x * 100.0) as i64 as u64) ^ 0x9E37_79B9_7F4A_7C15;
        let mut slump = move || { fro ^= fro << 13; fro ^= fro >> 7; fro ^= fro << 17; (fro % 20001) as f32 / 10000.0 - 1.0 };
        let mut hittade: Vec<(f32, Vec<Block>, V3, crate::bedom::Dom)> = vec![];
        for _ in 0..60 {
            if hittade.len() >= 5 { break; }
            let mut bl = self.v.block.clone(); let mut m = mal;
            for (i, b) in bl.iter_mut().enumerate() {
                if b.sort == varld::TRAPPA || b.sort == varld::HUS { continue; }
                let (dx, dz, dh) = (snapp(slump() * 0.6), snapp(slump() * 0.3), slump() * 0.25);
                let pa_marken = (b.c.y - b.h.y).abs() < 0.01;
                b.c.x += dx; b.c.z += dz; b.h.y = (((b.h.y * (1.0 + dh)) * 20.0).round() / 20.0).max(0.1);
                if pa_marken { b.c.y = b.h.y; }
                if under_flagga == Some(i) { m = v3(m.x + dx, b.c.y + b.h.y, m.z + dz); }
            }
            let dom = crate::bedom::bedom(&bl, start, m);
            if !dom.klar { continue; }
            let s = dom.svarighet();
            if hittade.iter().any(|h| (h.0 - s).abs() < 0.05 && h.3.text == dom.text) { continue; }
            hittade.push((s, bl, m, dom));
        }
        hittade.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.red_forslag.clear();
        let mut ut = String::new();
        for (i, (_, bl, m, dom)) in hittade.into_iter().enumerate() {
            let bokstav = (b'A' + i as u8) as char;
            let text = bana_text(&bl, &self.v.foremal, Some(m), Some(start));
            let _ = writeln!(ut, "{bokstav}\t{}", dom.text);
            self.red_forslag.push((text, dom.text));
        }
        ut
    }
    /// välj förslag i (0 = A); ångra går tillbaka
    pub fn red_valj(&mut self, i: usize) {
        let Some((t, _)) = self.red_forslag.get(i).cloned() else { return };
        self.red_spara(); self.tillampa_text(&t); self.red_val = None;
    }
    fn rita_red_inre(&self, s: &mut String) {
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
        if let Some(d) = self.red_dom() {
            let b = d.text.chars().count() as f32 * 7.6 + 24.0;
            let (bg, fg) = if d.klar { ("#2f6b3a", "#eaffea") } else { ("#8a2a1e", "#ffece8") };
            let _ = write!(s, r##"<g transform="translate({} 52)"><rect x="{}" y="-14" width="{}" height="26" rx="6" fill="{bg}" opacity=".92"/><text y="4" font-size="13" font-family="sans-serif" fill="{fg}" text-anchor="middle" textLength="{}" lengthAdjust="spacingAndGlyphs">{}</text></g>"##, r(self.kam.w / 2.0), r(-b / 2.0), r(b), r(b - 24.0), d.text);
        }
        let rad = "REDIGERAR · klicka och dra · hjulet: blockets höjd · Delete: ta bort · Ctrl+Z: ångra · F2: spela";
        let b = rad.chars().count() as f32 * 7.6 + 24.0;
        let _ = write!(s, r##"<g transform="translate({} 22)"><rect x="{}" y="-14" width="{}" height="26" rx="6" fill="#ffd75e" opacity=".95"/><text y="4" font-size="13" font-family="sans-serif" fill="#2a211c" text-anchor="middle" textLength="{}" lengthAdjust="spacingAndGlyphs">{rad}</text></g>"##, r(self.kam.w / 2.0), r(-b / 2.0), r(b), r(b - 24.0));
    }
}

/// en bana som text: en rad per sak (det som klistras in i chatten och blir en riktig nivå)
pub fn bana_text(block: &[Block], saker: &[(V3, &'static str, Option<usize>)], flagga: Option<V3>, start: Option<V3>) -> String {
    let mut s = String::from("# nivå (meter; block: mitt x y z, halva bredd höjd djup)\n");
    for b in block { let kod = match b.sort { varld::HUS => "HUS", varld::LADA => "LADA", varld::TRAPPA => "TRAPPSTEG", _ => "STEN" }; let _ = writeln!(s, "{kod} {:.2} {:.2} {:.2} {:.3} {:.2} {:.2}", b.c.x, b.c.y, b.c.z, b.h.x, b.h.y, b.h.z); }
    for f in saker.iter().filter(|f| f.2.is_none()) { let _ = writeln!(s, "SAK {} {:.1} {:.1}", f.1, f.0.x, f.0.z); }
    if let Some(p) = flagga { let _ = writeln!(s, "FLAGGA {:.2} {:.2} {:.2}", p.x, p.y, p.z); }
    if let Some(p) = start { let _ = writeln!(s, "START {:.1} {:.1}", p.x, p.z); }
    s
}

impl Spel {
    /// FOLK-raderna (antal, x0, x1, z0, z1): personer i rutan, på marken eller på ett tak; var femte går till andra sidan
    /// av rutan. Förra banans personer flyttas bort (de finns kvar i listan men syns inte och är utanför världen).
    pub fn satt_folk(&mut self, folk: &[(usize, f32, f32, f32, f32)]) {
        for a in std::mem::take(&mut self.bana_folk) { self.v.aktorer[a].synlig = false; self.teleport(a, v3(-900.0, 0.0, -60.0)); }
        let beskr = ["man, skägg, brun tunika", "kvinna, grå tunika, huvudduk", "man, kort skägg, vit tunika, blå mantel", "kvinna, röd tunika, vit huvudduk", "man, grått skägg, beige tunika", "pojke, kort tunika"];
        let mut nr = 0usize;
        for &(n, x0, x1, z0, z1) in folk {
            for i in 0..n {
                // fast slump per person (samma bana ger samma folk)
                let h = |m: u32| { let x = (nr as u32 + 1).wrapping_mul(2_654_435_761).wrapping_add(m.wrapping_mul(40_503)); ((x ^ (x >> 15)).wrapping_mul(2_246_822_519) >> 8) as f32 / 16_777_216.0 };
                let (x, z) = (x0 + (x1 - x0) * h(1), z0 + (z1 - z0) * h(2));
                let ut = match crate::utseende::utseende_ur(beskr[nr % beskr.len()], "Folket") { Some(u) => u, None => continue };
                let y = self.v.golv_y(x, z);
                let a = self.v.ny_aktor("Folket", crate::varld::Slag::Person, ut, v3(x, y + 0.05, z));
                self.v.aktorer[a].vand = if h(3) < 0.5 { -1.0 } else { 1.0 };
                if i % 5 == 4 { self.v.aktorer[a].mal = crate::varld::Mal::Punkt(v3(x0 + x1 - x, 0.0, z)); }
                self.bana_folk.push(a); nr += 1;
            }
        }
    }
}

/// en kuliss ur banans text: penselns recept (design/recept.rs) eller KLAD:s motiv ("klad:egyhus"), som statisk text
pub fn kuliss_namn(n: &str) -> Option<&'static str> {
    if let Some(k) = crate::recept::KLAD_KULISS.iter().find(|k| **k == n) { return Some(k); }
    crate::recept::alla().into_iter().map(|r| r.0).find(|r| *r == n)
}
