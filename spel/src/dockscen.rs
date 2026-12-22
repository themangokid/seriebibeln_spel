//! Inspirationsscenerna som spelbara scener: samma värld, fysik, styrning och rörelser som filmen och banorna, men med KLAD:s kuliss
//! och en stilla kamera. Djuren strövar och betar, människorna gör en gest då och då; Tab byter figur (också till djuren).
use crate::{docka::{self, Docka, DockLage, DJUP, HOJD, HZ, PXM, SCENER}, rigg::Klipp, utseende, v3::{v3, V3}, varld::{Mal, Slag, Varld}, Spel};
/// scenens punkt (1600 × 900) → golvet i världen
fn golv(x: f32, y: f32) -> V3 { let d = HOJD * PXM * DJUP / (y - HZ).max(60.0); v3((x - 800.0) * d / (PXM * DJUP), 0.0, DJUP - d) }
impl Spel {
    pub fn ny_dockscen(w: f32, h: f32, nr: usize) -> Spel {
        let nr = nr.min(SCENER.len() - 1); let sc = &SCENER[nr]; let mut s = Spel::ny_bana(w, h); let plats = s.v.plats; s.v = Varld::ny(plats, sc.id); s.r = crate::regi::bygg_scen(&mut s.v, &s.takter, 0, plats);
        for a in s.v.aktorer.iter_mut() { a.synlig = false; }
        let (bak, fram) = docka::kuliss(nr); let mut dl = DockLage { nr, saker: vec![], liv: vec![], bak, fram }; let bas = utseende::utseende_ur("man", "docka").expect("utseende"); let (mut forst, mut storst) = (None, 0.0f32); let mut z = (0.0f32, 0.0f32);
        for (i, &(slag, id, x, y, skala, flip, vr)) in sc.figurer.iter().enumerate() {
            let i_luften = y < 430.0; let p = if i_luften { let d = PXM * DJUP / (80.0 * skala).max(20.0); v3((x - 800.0) * d / (PXM * DJUP), HOJD - (y - HZ) * d / (PXM * DJUP), DJUP - d) } else { golv(x, y) };
            let pxm = PXM * DJUP / (DJUP - p.z); // scenenheter per meter där figuren står
            match slag {
                'P' | 'D' => { let mut u = bas.clone(); u.docka = if slag == 'P' { Docka::Person(docka::PERSONER.iter().position(|q| q.id == id).unwrap_or(0) as u16) } else { Docka::Djur(docka::DJUR.iter().position(|q| q.id == id).unwrap_or(0) as u16) };
                    // förlagan är 140 enheter hög för en vuxen; djurets naturliga mått är cm per enhet
                    let (namn, naturlig) = match u.docka { Docka::Person(q) => (docka::PERSONER[q as usize].sv, 175.0 / 140.0), Docka::Djur(q) => (docka::DJUR[q as usize].sv, docka::DJUR[q as usize].cm), _ => ("", 1.0) }; u.storlek = skala * 100.0 / (pxm * naturlig);
                    if id == "goliath" { u.storlek /= 1.45 / 1.06; } if id == "child" { u.storlek *= 0.97; }
                    let a = s.v.ny_aktor(namn, Slag::Person, u, p); let ak = &mut s.v.aktorer[a]; ak.vand = if flip { -1.0 } else { 1.0 }; ak.vand_vis = ak.vand; ak.svavar = i_luften || matches!(id, "whale" | "fish"); ak.fas = (i as f32 * 0.37).fract();
                    if !i_luften { z.0 = z.0.min(p.z); z.1 = z.1.max(p.z); } dl.liv.push((a, p, 1.0 + (i as f32 * 1.7) % 5.0, 0.0));
                    if id == "jesus" { s.r.jesus = a; } else if slag == 'P' && !i_luften && id != "goliath" && skala > storst { storst = skala; forst = Some(a); } else if forst.is_none() && !i_luften { forst = Some(a); } }
                _ => { let Some(n) = docka::SAKER.iter().position(|q| q.id == id) else { continue }; let q = &docka::SAKER[n]; let f = skala * 100.0 / (pxm * q.cm);
                    // det man kan hålla ligger löst (E tar upp), i sin naturliga storlek om scenen inte gjort det mycket större
                    if q.grepp.is_some() && !i_luften && vr.abs() < 40.0 && f < 2.2 { s.v.foremal.push((p, q.id, None)); } else { dl.saker.push((p, n, f, flip, vr)); } }
            }
        }
        // alla vända mot den som står i mitten av samlingen om förlagan inte sagt annat: den som står till höger om mitten ser åt vänster
        let mitt = dl.liv.iter().map(|l| l.1.x).sum::<f32>() / dl.liv.len().max(1) as f32; for l in &dl.liv { let a = &mut s.v.aktorer[l.0]; if matches!(a.ut.docka, Docka::Person(_)) && !a.svavar && (l.1.x - mitt).abs() > 0.4 { a.vand = if l.1.x > mitt { -1.0 } else { 1.0 }; a.vand_vis = a.vand; } }
        s.v.granser = Some([-7.4, 7.4, z.0 - 1.2, (z.1 + 0.6).min(1.0)]); s.v.dockscen = Some(dl); s.byte = None; s.ko.clear(); s.bana = true; s.zoom = 1.0; s.valt = forst.unwrap_or(usize::MAX); s.forsta_bild = true; s.tona = 0.0; s
    }
    /// kameran står still och hela scenen syns; zoom under 1 går närmare den valda figuren
    pub fn dock_kamera(&mut self) {
        let (w, h) = (self.kam.w, self.kam.h); let z = self.zoom.clamp(0.35, 1.0); self.zoom = self.zoom.min(1.0); let u = (w / 1600.0).min(h / 900.0) / z;
        self.kam.f = PXM * DJUP * u; self.kam.pos = v3(0.0, HOJD, DJUP); self.kam.hor = h / 2.0 + (HZ - 450.0) * u; let k = &mut self.kam; k.skak = (0.0, 0.0);
        let mal = if z < 0.99 { self.v.aktorer.get(self.valt).and_then(|a| k.proj(a.pos + v3(0.0, 0.9, 0.0))).map(|(x, y, _)| (w / 2.0 - x, h / 2.0 - y)).unwrap_or((0.0, 0.0)) } else { (0.0, 0.0) };
        let (mx, my) = ((800.0 * u - w / 2.0).max(0.0), (450.0 * u - h / 2.0).max(0.0)); k.skak = (mal.0.clamp(-mx, mx), mal.1.clamp(-my, my));
    }
    /// djuren strövar nära hemmet, människorna gör en gest ibland; den man styr lämnas i fred
    pub fn dock_steg(&mut self, dt: f32) {
        let Some(mut dl) = self.v.dockscen.take() else { return }; let valt = self.valt;
        for (n, l) in dl.liv.iter_mut().enumerate() { l.2 -= dt; let sl = self.v.slump.f(); let sl2 = self.v.slump.f(); let a = &mut self.v.aktorer[l.0];
            if l.3 > 0.0 { l.3 -= dt; if l.3 <= 0.0 && l.0 != valt { a.over = None; } } if l.0 == valt || l.2 > 0.0 { continue; }
            match a.ut.docka {
                Docka::Djur(_) => { let vidd = if a.svavar { 3.2 } else { 0.9 }; a.mal = Mal::Punkt(l.1 + v3((sl * 2.0 - 1.0) * vidd, 0.0, if a.svavar { 0.0 } else { (sl2 * 2.0 - 1.0) * 0.35 })); l.2 = 4.0 + sl2 * 9.0; }
                _ => { let g = [Klipp::Tala, Klipp::Peka, Klipp::Vinka, Klipp::Tala, Klipp::BeLyft, Klipp::Ge]; a.over = Some(g[(sl * g.len() as f32) as usize % g.len()]); l.3 = 1.6 + sl2; l.2 = 5.0 + sl2 * 9.0 + n as f32 * 0.3; } } }
        self.v.dockscen = Some(dl);
    }
}
