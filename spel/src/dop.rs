//! Dopet: en i taget går ut i vattnet till den som döper, sänks ner, kommer upp och går tillbaka till sin plats. Vilka och var står i
//! design/dop.rs. Utan vattendrag i texten går var och en fram och böjer knä.
use crate::{regi::{Roll, Takt, H}, rigg::Klipp, v3::{v3, V3}, varld::{Mal, Slag, Varld}, Spel};
#[path = "../design/dop.rs"] pub mod seed;
/// strandkanten och platsen där den som döper står (i_vatten: floden börjar vid z = −14)
const KANT: f32 = -13.4; const UTE: f32 = -14.95; const DX: f32 = 1.1;
pub struct Dop { pub dopare: usize, pub ko: std::collections::VecDeque<usize>, pub nu: Option<(usize, V3, u8, f32)>, pub vatten: bool, pub enskild: bool, pub tid: f32 }
/// regins efterpass: H::Dop i versen, platsen vid vattnet, och tillbaka efteråt
pub fn i_regin(bok: &str, takter: &mut [Takt]) {
    let flod = crate::plats::ur_namn("flod");
    for d in seed::DOP.iter().filter(|d| d.bok == bok) {
        let Some(j) = takter.iter().position(|t| (t.kap, t.vers) == (d.kap, d.vers)) else { continue }; let (Some(a), Some(b)) = (Roll::ur_namn(d.dopare), Roll::ur_namn(d.dops)) else { continue };
        let plats_vid = |takter: &[Takt], i: usize| takter[..=i].iter().rev().find_map(|t| match t.handlingar.first() { Some(H::Plats(p)) => Some(*p), _ => None });
        if d.vid_vatten_till > 0 && plats_vid(takter, j) != Some(flod) {
            let forr = plats_vid(takter, j); if matches!(takter[j].handlingar.first(), Some(H::Plats(_))) { takter[j].handlingar[0] = H::Plats(flod); } else { takter[j].handlingar.insert(0, H::Plats(flod)); }
            takter[j].plats_kvitto = Some(('D', "design/dop.rs: vid vattnet"));
            // tillbaka när dopet är över, om inte texten redan byter plats där
            if let (Some(p), Some(n)) = (forr, takter.iter().position(|t| (t.kap, t.vers) == (d.kap, d.vid_vatten_till + 1))) { if !matches!(takter[n].handlingar.first(), Some(H::Plats(_))) { takter[n].handlingar.insert(0, H::Plats(p)); takter[n].plats_kvitto = Some(('D', "design/dop.rs: efter dopet")); } }
        }
        // gissningarna om vem som går till vem i versen ersätts: dopet är rörelsen
        // och den som just döpts står kvar i vattnet medan himlen öppnas
        for t in takter[j..].iter_mut().take(if b.grupp() { 1 } else { 3 }) { if t.kap == d.kap { t.handlingar.retain(|h| !matches!(h, H::GaTill(x, ..) | H::Vand(x, _) if *x == a || *x == b)); } }
        takter[j].handlingar.push(H::Dop(a, b, d.vid_vatten_till > 0));
    }
    for (b, k, v, r) in seed::DUVA.iter().filter(|x| x.0 == bok) { let _ = b; if let (Some(t), Some(r)) = (takter.iter_mut().find(|t| (t.kap, t.vers) == (*k, *v)), Roll::ur_namn(r)) { t.saker.retain(|s| s.0 != "duva"); t.handlingar.push(H::Duva(r)); } }
}
/// dopet i scenen som byggs: döparen står i vattnet från början och alla andra vid stranden
pub fn stall_ut(v: &mut Varld, takter: &[Takt], k: usize, alla: &dyn Fn(Roll) -> Vec<usize>) {
    let Some(a) = takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).find_map(|(_, t)| t.handlingar.iter().find_map(|h| match h { H::Dop(a, _, true) => Some(*a), _ => None })) else { return };
    if !crate::varld::i_vatten(v.plats, 0.0, -20.0) { return; }
    for i in 0..v.aktorer.len() { let ak = &v.aktorer[i]; if ak.slag != Slag::Person { continue; } let p = v3(ak.pos.x, 0.0, -10.7 + ak.pos.z * 0.45); v.flytta(i, p); }
    if let Some(&d) = alla(a).first() { v.flytta(d, v3(DX, 0.0, UTE)); v.aktorer[d].vadar = true; v.aktorer[d].vand = -1.0; }
}
/// hur djupt figuren står (m): stranden sluttar, och den som döps sänks ner
pub fn djup(a: &crate::varld::Aktor) -> f32 { if a.under > 0.01 { return a.under; } if !a.vadar || !crate::docka::ar_docka(&a.ut) { return 0.0; } ((-13.95 - a.pos.z) / 0.8).clamp(0.0, 1.0) * 0.58 + a.dopp * 1.0 }
impl Spel {
    pub fn borja_dop(&mut self, a: Vec<usize>, b: Vec<usize>, vatten: bool) {
        let Some(&dopare) = a.first() else { return }; let vatten = vatten && crate::varld::i_vatten(self.v.plats, 0.0, -20.0); let v = &mut self.v;
        // pågår ett annat dop får den som är i vattnet gå upp först; barnen döps inte (texten säger det inte)
        if let Some(d) = v.dop.take() { if let Some((n, hem, _, _)) = d.nu { let ak = &mut v.aktorer[n]; ak.dopp = 0.0; ak.over = None; ak.mal = Mal::Punkt(hem); } }
        let ko: std::collections::VecDeque<usize> = b.iter().copied().filter(|&i| i != dopare && crate::utseende::langd(&v.aktorer[i].ut) > 0.7).take(6).collect(); let enskild = ko.len() == 1;
        v.aktorer[dopare].vadar = vatten; v.aktorer[dopare].over = None; v.dop = Some(Dop { dopare, ko, nu: None, vatten, enskild, tid: 0.0 });
    }
    /// den som ensam döps hinner upp innan nästa vers (högst 16 s)
    pub fn dop_vantar(&self) -> bool { self.v.dop.as_ref().map_or(false, |d| d.enskild && d.tid < 16.0 && (!d.ko.is_empty() || d.nu.map_or(false, |n| n.2 < 3))) }
    pub fn dop_steg(&mut self, dt: f32) {
        // duvan sänker sig över den som blivit döpt
        if let Some((n, m)) = self.v.duva { let mal = self.v.aktorer[m].pos; let ak = &mut self.v.aktorer[n]; let till = v3(mal.x + 0.45, 2.25 - djup_av(mal.z), mal.z + 0.05); let d = till - ak.pos; let l = d.len(); let steg = (l * 0.9).clamp(0.0, 1.3) * dt; if l > 0.02 { ak.pos = ak.pos + d * (steg / l); } ak.vand = -1.0; ak.vel = V3::default(); }
        let Some(mut d) = self.v.dop.take() else { return }; d.tid += dt; let styrs = |i: usize| i == self.valt && self.styr_t > 0.0;
        let dp = self.v.aktorer[d.dopare].pos; let plats = if d.vatten { v3(DX, 0.0, UTE) } else { dp };
        if !styrs(d.dopare) && d.vatten { let ak = &mut self.v.aktorer[d.dopare]; ak.mal = if (ak.pos - plats).plan().len() > 0.2 { Mal::Punkt(plats) } else { Mal::Ingen }; }
        if d.nu.is_none() { if let Some(n) = d.ko.pop_front() { if self.v.aktorer[n].synlig && self.v.aktorer[n].ombord.is_none() { let hem = match self.v.aktorer[n].mal { Mal::Punkt(p) => p, _ => self.v.aktorer[n].pos }; d.nu = Some((n, hem, 0, 0.0)); } } }
        if let Some((n, hem, fas, t)) = d.nu.as_mut() {
            *t += dt; let sida = if hem.x > plats.x { 1.0 } else { -1.0 }; let p = self.v.aktorer[*n].pos; let fram = |q: V3| (p - q).plan().len();
            let ute = plats + v3(sida * 0.78, 0.0, 0.05); let kant = if d.vatten { v3(plats.x + sida * 0.9, 0.0, KANT) } else { ute };
            let byt = |f: &mut u8, t: &mut f32, n: u8| { *f = n; *t = 0.0; };
            match *fas {
                0 => { self.v.aktorer[*n].vadar = d.vatten; self.v.aktorer[*n].mal = Mal::Punkt(kant); self.v.aktorer[*n].over = None; if fram(kant) < 0.35 || *t > 9.0 { byt(fas, t, 1); } }
                1 => { let ak = &mut self.v.aktorer[*n]; ak.vadar = d.vatten; ak.mal = Mal::Punkt(ute); if fram(ute) < 0.3 || *t > 8.0 { byt(fas, t, 2); } }
                2 => { let lang = if d.vatten { 2.4 } else { 2.2 }; { let ak = &mut self.v.aktorer[*n]; ak.mal = Mal::Ingen; ak.titta = Some(d.dopare); if d.vatten { ak.dopp = ((*t / 0.7).min((lang - *t) / 0.8)).clamp(0.0, 1.0); } else { ak.over = Some(Klipp::Knaboja); } }
                    let dk = &mut self.v.aktorer[d.dopare]; dk.titta = Some(*n); dk.over = Some(Klipp::Rora);
                    if d.vatten && *t > 0.5 && *t < 0.5 + dt * 1.5 { let q = v3(p.x, 0.0, p.z + 0.2); self.v.stank(q, 14); }
                    if *t > lang { let ak = &mut self.v.aktorer[*n]; ak.dopp = 0.0; ak.over = None; self.v.aktorer[d.dopare].over = None; byt(fas, t, 3); } }
                // den som just döpts stannar en stund i vattnet när texten berättar vidare om honom (himlen, duvan)
                _ => { if d.enskild { let ak = &mut self.v.aktorer[*n]; ak.mal = if fram(ute) > 0.25 { Mal::Punkt(ute) } else { Mal::Ingen }; } else { self.v.aktorer[*n].mal = Mal::Punkt(*hem); d.nu = None; } }
            }
        }
        // den som är klar går alltid upp på land, och ingen ställer sig framför dopet
        let nu = d.nu.as_ref().map(|n| n.0);
        for i in 0..self.v.aktorer.len() {
            if i == d.dopare || Some(i) == nu || styrs(i) || !d.vatten { continue; } let a = &mut self.v.aktorer[i]; if a.slag != Slag::Person || !a.synlig || a.ombord.is_some() { continue; }
            let sida = if a.pos.x >= plats.x { 1.0 } else { -1.0 };
            if a.vadar { if a.pos.z > KANT { a.vadar = false; } else if !matches!(a.mal, Mal::Punkt(p) if p.z > KANT + 0.5) { a.mal = Mal::Punkt(v3(plats.x + sida * 2.6, 0.0, KANT + 1.2)); } }
            else if (a.pos.x - plats.x).abs() < 2.0 { a.mal = Mal::Punkt(v3(plats.x + sida * 2.6, 0.0, a.pos.z)); }
        }
        self.v.dop = Some(d);
    }
}
fn djup_av(z: f32) -> f32 { ((-13.95 - z) / 0.8).clamp(0.0, 1.0) * 0.58 }
