//! Blickarna: varje figur har hela tiden något hen ser på (2026-12-23: "alla måste kolla på rätt person … sätt upp något system för det").
//! Den översta regeln som passar gäller: 1 manuset ("mot A>B"), 2 det hen gör med någon (går till), 3 den som talar ser på den hen talar till,
//! 4 den tilltalade ser på den som talar, 5 det stora som händer (elden, stoden, ängeln), 6 de andra ser på den som talar, 7 den som gör något,
//! 8 den närmaste. Gud syns inte: då ser man uppåt. Var och en har sin egen fördröjning; ögonen först, sedan huvudet, sist kroppen.
//! Gäller inte evangelierna (regi::evangelium), övningsbanorna och KLAD-scenerna. Provet: examples/blick_prov.rs.
use crate::{regi::{self, Roll, RollSlag, H}, v3::V3, varld::{Mal, Slag}, Spel};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blick { Person(usize), Punkt(V3), Upp }
/// ett tal mellan 0 och 1 som hör till figuren
pub fn egen(i: usize, k: u32) -> f32 { let mut x = (i as u32 + 1).wrapping_mul(0x9E37_79B1) ^ k.wrapping_mul(0x85EB_CA6B); x ^= x >> 15; x = x.wrapping_mul(0x2C1B_3C6D); x ^= x >> 13; (x & 0xFFFF) as f32 / 65536.0 }
/// vem repliken riktas till enligt berättarens ord före den: "sa till Mose", "svarade honom", "ropade till HERREN". None = står inte där
pub enum Till { Roll(Roll), Honom, Gud }
pub fn till_vem(fore: &str, talare: Roll) -> Option<Till> {
    let mening = fore.rsplit(['.', '!', '?']).find(|m| m.split_whitespace().count() > 1).unwrap_or(fore).to_lowercase();
    let ord: Vec<&str> = mening.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    for i in (0..ord.len()).rev() {
        if !matches!(ord[i], "till" | "åt" | "svarade" | "frågade" | "bad" | "befallde" | "mot") { continue; }
        let Some(n) = ord.get(i + 1) else { continue };
        if matches!(*n, "herren" | "gud") { return Some(Till::Gud); }
        if matches!(*n, "honom" | "henne" | "dem" | "varandra" | "mig") { return Some(Till::Honom); }
        // längsta namnet först: "Israels barn" före "Israel"
        for l in (1..=3).rev() { if i + 1 + l > ord.len() { continue; } let namn = ord[i + 1..i + 1 + l].join(" ");
            if let Some(r) = crate::gen::rollista::ROLLER.iter().find(|r| matches!(r.slag, RollSlag::Person | RollSlag::Grupp) && (r.namn.to_lowercase() == namn || r.alias.contains(&namn.as_str()))).and_then(|r| Roll::ur_namn(r.namn)) { if r != talare { return Some(Till::Roll(r)); } } }
    }
    None
}
impl Spel {
    /// den som repliken `seg` i takten talar till, och om det är till Gud
    pub fn tilltalad(&self, talare: Option<usize>, vem: &str) -> (Option<usize>, bool) {
        let t = &self.takter[self.k]; let r = regi::rost(vem);
        let mut fore: String = t.delar[..self.seg.min(t.delar.len())].iter().rev().find(|d| !d.tal).map(|d| d.text.clone()).unwrap_or_default();
        if fore.is_empty() && self.k > 0 { fore = self.takter[self.k - 1].delar.last().filter(|d| !d.tal).map(|d| d.text.clone()).unwrap_or_default(); }
        let nara = |l: Vec<usize>| -> Option<usize> { l.into_iter().filter(|&a| Some(a) != talare && self.v.aktorer[a].synlig).min_by(|&a, &b| { let p = talare.map(|t| self.v.aktorer[t].pos).unwrap_or_default(); (self.v.aktorer[a].pos - p).len().total_cmp(&(self.v.aktorer[b].pos - p).len()) }) };
        match till_vem(&fore, r) {
            Some(Till::Gud) => return (None, true),
            Some(Till::Roll(x)) => if let Some(a) = nara(self.roller(x)) { return (Some(a), false); },
            _ => {} }
        // den som talade förut, annars den närmaste som regin eller manuset vänt talaren mot, annars den närmaste
        if let Some(a) = self.forra_talare.filter(|a| Some(*a) != talare && self.v.aktorer.get(*a).map_or(false, |x| x.synlig)) { return (Some(a), false); }
        if let Some(a) = talare.and_then(|t| self.v.aktorer[t].titta).filter(|&a| self.v.aktorer[a].synlig) { return (Some(a), false); }
        (nara((0..self.v.aktorer.len()).filter(|&a| self.v.aktorer[a].slag == Slag::Person).collect()), false)
    }
    /// den som gör något i versen: den de andra ser på medan berättaren talar
    fn gor_nagot(&self) -> Option<usize> { self.takter[self.k].handlingar.iter().find_map(|h| match h { H::Over(r, Some(_)) | H::GaTill(r, ..) | H::Stall(r, ..) | H::Lop(r, ..) | H::Kom(r) | H::Anlander(r) | H::Firas(r) => self.roller(*r).first().copied(), _ => None }).filter(|&a| self.v.aktorer[a].synlig) }
    /// vad figur `a` ser på just nu (None = rakt fram, som hen står)
    pub fn blick(&self, a: usize) -> Option<Blick> {
        let ak = &self.v.aktorer[a]; let syns = |i: usize| i != a && self.v.aktorer.get(i).map_or(false, |x| x.synlig);
        let talar = self.bubblor.last().filter(|b| self.seg < self.takter[self.k].delar.len() || b.visat > 0.0 && self.klar_t < 1.5);
        if self.v.hand { if let Some(j) = ak.titta.filter(|&j| syns(j)) { if talar.map_or(true, |b| b.vem != Some(a)) || self.tilltal.0.is_none() || self.takter[self.k].handlingar.iter().any(|h| matches!(h, H::Vand(r, _) if self.roller(*r).contains(&a))) { return Some(Blick::Person(j)); } } }
        if let Mal::Aktor(j, _) = ak.mal { if !ak.framme && syns(j) { return Some(Blick::Person(j)); } }
        if let Some(b) = talar { let (till, gud) = self.tilltal;
            if b.vem == Some(a) { if gud { return Some(Blick::Upp); } if let Some(j) = till.filter(|&j| syns(j)) { return Some(Blick::Person(j)); } }
            else if b.vem.is_none() { if b.himmel { return Some(Blick::Upp); } }
            else if till == Some(a) { return b.vem.map(Blick::Person); } }
        if let Some(p) = crate::effekt::blickpunkt(&self.v) { return Some(Blick::Punkt(p)); }
        if let Some(v) = talar.and_then(|b| b.vem).filter(|&v| syns(v)) { return Some(Blick::Person(v)); }
        if let Some(j) = ak.titta.filter(|&j| syns(j)) { return Some(Blick::Person(j)); }
        if let Some(j) = self.gor_nagot().filter(|&j| syns(j)) { return Some(Blick::Person(j)); }
        (0..self.v.aktorer.len()).filter(|&j| syns(j) && self.v.aktorer[j].slag == Slag::Person && (self.v.aktorer[j].pos - ak.pos).len() < 5.0).min_by(|&x, &y| (self.v.aktorer[x].pos - ak.pos).len().total_cmp(&(self.v.aktorer[y].pos - ak.pos).len())).map(Blick::Person)
    }
    /// ett steg: målen, fördröjningen, ögonen, huvudet och vilken sida av figuren som syns
    pub fn blickar(&mut self, dt: f32) {
        if !self.v.generellt { return; }
        for a in 0..self.v.aktorer.len() {
            { let ak = &self.v.aktorer[a]; if ak.slag != Slag::Person || !ak.synlig || ak.sover { let ak = &mut self.v.aktorer[a]; ak.sida = 0; ak.lyft = 0; ak.oga = (0, 0); continue; } }
            let ny = self.blick(a);
            let ak = &mut self.v.aktorer[a];
            if ny != ak.blick_ny { ak.blick_ny = ny; ak.blick_t = 0.0; } ak.blick_t += dt;
            let trog = 0.08 + 0.55 * egen(a, self.k as u32 % 97);
            let p = self.v.aktorer[a].pos; let mal = match ny { Some(Blick::Person(j)) => Some(self.v.aktorer[j].pos), Some(Blick::Punkt(q)) => Some(q), _ => None };
            let ak = &mut self.v.aktorer[a]; let gar = ak.vel.plan().len() > 0.15; let fri = !gar && ak.ombord.is_none() && a != self.valt.min(if self.styr_t > 0.0 { usize::MAX } else { 0 });
            let (dx, dz) = mal.map_or((0.0, 0.0), |q| (q.x - p.x, q.z - p.z));
            let upp = matches!(ny, Some(Blick::Upp)) || mal.map_or(false, |q| q.y > 2.5);
            // ögonen genast, huvudet strax efter, kroppen sist
            ak.oga = if gar { (0, 0) } else { (if dx.abs() > 0.15 && dx.signum() != ak.vand.signum() { -1 } else if mal.is_some() { 1 } else { 0 }, if upp { 1 } else if mal.is_some() && p.y > 1.0 { -1 } else { 0 }) };
            if ak.blick_t > trog * 0.6 { ak.lyft = if upp && !gar { 1 } else { 0 }; }
            if ak.blick_t > trog && fri {
                if dx.abs() > 0.15 { ak.vand = dx.signum(); }
                // målet rakt bakom eller framför: framsidan, eller ryggen när det är något långt bort man ser på
                let stadig = matches!(ak.klipp, crate::rigg::Klipp::Sta | crate::rigg::Klipp::Tala | crate::rigg::Klipp::Be | crate::rigg::Klipp::BeLyft | crate::rigg::Klipp::Ge | crate::rigg::Klipp::Bara | crate::rigg::Klipp::Rad);
                // (gränsen är lite vidare för den som redan står så, annars kunde hen fladdra mellan två sidor); den som ser upp mot himlen: var och en olika
                let nu = if ak.sida > 0 { 1.25 } else { 1.0 }; let f = dx.abs() < dz * 1.5 * nu && dz > 0.45 / nu; let r = dx.abs() < -dz * 1.0 * nu && dz < -1.4 / nu && !ak.talar;
                ak.sida = if !stadig { 0 } else if matches!(ny, Some(Blick::Upp)) || ny.is_none() { (egen(a, 5) < 0.5) as u8 } else if f { 1 } else if r { 2 } else { 0 };
            }
            if gar { ak.sida = 0; }
        }
    }
}
