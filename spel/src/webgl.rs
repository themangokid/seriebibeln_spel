//! WebGL-grenen, provversion: bildrutan (spelets SVG-text, samma som SVG-vägen visar) → scenlistan (scen.rs) →
//! trianglar med lyon → en hörnbuffert i wasm-minnet som sidan laddar upp till WebGL2 och ritar i ett enda anrop.
//! Hörn (20 byte, packa): x y (f32), r g b a (4 byte, förmultiplicerad alfa), u v (halva flyttal), g (i16), i bildens
//! koordinater (1280 × 720). Förut 9 flyttal (36 byte).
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
/// en del i grafikkortet: hörnen (packade) och indexen (redan förskjutna till delens hörn i den stora bufferten), och var de ligger
/// (2026-12-14) en del som en ren triangellista: tre hörn per triangel, inget index. Ritas med drawArrays (första hörnet
/// h_off, n hörn). Förut ritades delarna ur en gemensam indexbuffert, och varje ny del i den fick webbläsaren att läsa
/// tillbaka och kontrollera indexen innan nästa bild – på Mac (Chrome/Safari via ANGLE och Metal) en hel bild för varje
/// uppladdning, hur liten den än var. Utan index finns inget att kontrollera.
struct DelNat { id: u32, horn: Vec<u32>, h_off: u32, n: u32 }

fn hash<T: std::hash::Hash + ?Sized>(t: &T) -> u64 { use std::hash::Hasher; let mut h = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut h); h.finish() }

/// bildrutor som en del som inte syns ligger kvar i grafikkortet (3 s vid 144 bilder/s)
const KVAR: u32 = 432;
pub struct Gl { defs: scen::Defs, /** hörnen packade: 5 ord à 4 byte (HORN_ORD) */ pub horn: Vec<u32>, pub index: Vec<u32>, fyll: FillTessellator, kontur: StrokeTessellator, pub ms: f32, /** prov: ms att läsa SVG-texten, ms för nya trianglar, antal nya former (senaste bildrutan) */ pub tid_las: f32, pub tid_nya: f32, pub nya: usize, nat: std::collections::HashMap<(u64, i32, u32), Nat>, /** former som syntes för första gången i den här bildrutan, och i förra: sparas först när de syns igen */ ny: std::collections::HashSet<(u64, i32, u32)>, forra_ny: std::collections::HashSet<(u64, i32, u32)>, /** en form som syns för första gången: trianglarna här, återanvänds (ingen ny minnesplats) */ tmp: Nat, tmp_nyckel: Option<(u64, i32, u32)>, bild_nr: u32, /** delarnas trianglar (färdiga, utan flytt) och när de sågs */ delnat: std::collections::HashMap<u64, (DelNat, u32)>, /** bildrutans delar: id och matris (a b c d e f) */ pub rita: Vec<f32>, del_skala: f32, nya_delar: Vec<u64>, pub borta: Vec<u32>, nasta_id: u32, /** definitionsdelar som redan lästs */ defdelar: std::collections::HashSet<u64>, forra_defs: Vec<u64>, def_agare: std::collections::HashMap<u64, u64>, rader: std::collections::HashMap<String, usize>, pub tabell: Vec<u8>, ny_def: bool, id_hash: u64, tabell_ver: u32, /** delarnas plats i grafikkortets två stora buffertar (hörn, index) */ arena_h: Arena, arena_i: Arena, /** bildrutans ritanrop: byte-offset i indexbufferten, antal index, matris (8 tal: a b c d e f 0 0) */ pub rita_off: Vec<i32>, pub rita_n: Vec<i32>, pub rita_mat: Vec<f32>, /** bildrutans nya delar i följd (hörn, index) och var varje del börjar där */ upp_h: Vec<u32>, upp_i: Vec<u32>, upp_fran: Vec<(u32, u32)>, /** delens text (hash) → nyckel, matris, skala */ minne: std::collections::HashMap<u64, (u64, [f32; 6], f32, bool)>, /** fyllningen täcker: flera konvexa delbanor får ritas var för sig */ flera_ok: bool, /** förvärmda delar (bild::forvarm): ligger kvar hela banan */ fast: std::collections::HashSet<u64>, fast_bild: u32,
    /** bilden i bilden (skriftrullen): egna gradienter och färgklasser, för där kan vara natt medan det är dag här. Två platser: den öppna rullen och nästa, som läggs in i förväg */ inre: [Sida; 2], /** 1 för delar som klipps mot rullens ruta */ klipp: f32, /** den inre bilden läggs bara in, osynligt (referens::forvarm) */ varmer: bool }
/// det som hör till en bilds ljus: byts mot den inre bildens medan dess delar läses
#[derive(Default)] struct Sida { gradienter: std::collections::HashMap<String, Gradient>, klasser: std::collections::HashMap<String, [f32; 4]>, defdelar: std::collections::HashSet<u64>, forra_defs: Vec<u64>, def_agare: std::collections::HashMap<u64, u64>, rader: std::collections::HashMap<String, usize>, id_hash: u64 }
static mut KLIPP: [f32; 4] = [0.0; 4]; pub fn satt_klipp(k: [f32; 4]) { unsafe { KLIPP = k; } }
#[no_mangle] pub extern "C" fn gl_klipp_ptr() -> *const f32 { &raw const KLIPP as *const f32 }

impl Gl {
    /// prov: har varje bild i bilden färgerna ur sin egen <style>? (senaste bildrutan)
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ljus_fel(&self, bild: &str) -> Option<String> { let (delar, _) = dela(bild); let mut sida = 0usize; let mut sedda = [false; 3];
        for d in delar { if d.starts_with("<!--i ") && !d.contains(" y") { sida = 1 + d.contains(" b") as usize; } if d.starts_with("<!--/i") { sida = 0; }
            if let Some(i) = d.find(".t2{fill:") { let vill = d[i + 9..].split('}').next().unwrap_or(""); let k = if sida == 0 { &self.defs.klasser } else { &self.inre[sida - 1].klasser }; let nu = k.get("t2").map(|c| format!("#{:02x}{:02x}{:02x}", (c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8)); if sedda[sida] { return Some(format!("två bilder på plats {sida}")); } sedda[sida] = true; if nu.as_deref() != Some(&vill.to_lowercase()) { return Some(format!("plats {sida}: ljuset {nu:?} men himlen säger {vill}")); } } } None }
    fn byt_sida(&mut self, n: usize) { use std::mem::swap; let i = &mut self.inre[n]; if i.gradienter.is_empty() { i.gradienter = self.defs.gradienter.clone(); i.klasser = self.defs.klasser.clone(); } swap(&mut self.defs.gradienter, &mut i.gradienter); swap(&mut self.defs.klasser, &mut i.klasser); swap(&mut self.defdelar, &mut i.defdelar); swap(&mut self.forra_defs, &mut i.forra_defs); swap(&mut self.def_agare, &mut i.def_agare); swap(&mut self.rader, &mut i.rader); swap(&mut self.id_hash, &mut i.id_hash); }
    pub fn ny() -> Gl { Gl { defs: scen::Defs::ur(&crate::Spel::defs()), horn: vec![], index: vec![], fyll: FillTessellator::new(), kontur: StrokeTessellator::new(), ms: 0.0, tid_las: 0.0, tid_nya: 0.0, nya: 0, nat: std::collections::HashMap::new(), ny: std::collections::HashSet::new(), forra_ny: std::collections::HashSet::new(), tmp: Nat { horn: vec![], index: vec![], bbox: lyon::math::Box2D::zero(), sedd: 0 }, tmp_nyckel: None, bild_nr: 0, delnat: std::collections::HashMap::new(), rita: vec![], del_skala: 1.0, nya_delar: vec![], borta: vec![], nasta_id: 0, defdelar: std::collections::HashSet::new(), forra_defs: vec![], def_agare: std::collections::HashMap::new(), rader: std::collections::HashMap::new(), tabell: vec![], ny_def: false, id_hash: 0, tabell_ver: 0, arena_h: Arena::ny(1 << 18), arena_i: Arena::ny(1 << 20), rita_off: vec![], rita_n: vec![], rita_mat: vec![], upp_h: vec![], upp_i: vec![], upp_fran: vec![], minne: std::collections::HashMap::with_capacity(60_000), flera_ok: false, fast: std::collections::HashSet::new(), fast_bild: 0, inre: Default::default(), klipp: 0.0, varmer: false } }

    /// en bildruta: delarna (bild.rs skriver bilden i delar; en del som bara flyttats skrivs "<!--t dx dy-->" + samma
    /// text som förut) → trianglar. En del vars text inte ändrats återanvänds helt, bara förskjuten; bara delar som
    /// ändrats (figurer i rörelse, block nära kameran) läses och styckas. Förut lästes hela bilden varje bildruta.
    pub fn bygg(&mut self, bild: &str) {
        self.horn.clear(); self.index.clear();
        self.tid_nya = 0.0; self.nya = 0; self.bild_nr += 1; VANTAR.store(0, std::sync::atomic::Ordering::Relaxed);
        #[cfg(not(target_arch = "wasm32"))] let t0 = std::time::Instant::now();
        // (2026-12-09) bilden delas i ett svep över '<' (memchr), och samtidigt märks delarna med definitioner: förut
        // söktes hela texten (500 kB) igenom sex gånger med strängsökning, 9 % av tiden
        let (delar_text, med_def) = dela(bild);
        let mut delar: Vec<([f32; 6], &str)> = Vec::with_capacity(delar_text.len());
        // den inre bildens delar (mellan "<!--i skala x y-->" och "<!--/i-->"): vilka de är
        let mut del_inre: Vec<usize> = Vec::with_capacity(delar_text.len()); let mut i_inre = 0;
        for d in delar_text {
            if d.starts_with("<!--i ") && !d.contains(" y") { i_inre = if d.contains(" b") { 2 } else { 1 }; } del_inre.push(i_inre); if d.starts_with("<!--/i") { i_inre = 0; }
            // förvärmning (bild::forvarm): samma väg som alla delar, men med nollmatris – görs och laddas upp, syns inte
            if d.starts_with("<!--e ") { delar.push(([0.0; 6], d)); continue; }
            if let Some(r) = d.strip_prefix("<!--v-->") { delar.push(([0.0; 6], r)); continue; }
            // "<!--t dx dy-->": flyttad; "<!--m a b c d e f-->": ett plan som kameran sett från ett nytt håll (bild::cachad_plan)
            if let Some(r) = d.strip_prefix("<!--t ").or_else(|| d.strip_prefix("<!--m ")) { if let Some(e) = r.find("-->") { let tal: Vec<f32> = r[..e].split_whitespace().filter_map(|x| x.parse::<f32>().ok()).collect(); let m = if tal.len() == 6 { [tal[0], tal[1], tal[2], tal[3], tal[4], tal[5]] } else { [1.0, 0.0, 0.0, 1.0, tal.first().copied().unwrap_or(0.0), tal.get(1).copied().unwrap_or(0.0)] }; delar.push((m, &r[e + 3..])); continue; } }
            delar.push(([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], d));
        }
        // först delarna med definitioner (textens tecken, gradienter, färgklasser), när de ändrats; deras text ingår i
        // nyckeln för varje del, så att en del ritas om när tecknen eller färgerna bytts
        let mut stilar = [0u64; 3];
        for sida in 0..3 { if sida > 0 { if !del_inre.contains(&sida) { continue; } self.byt_sida(sida - 1); }
        let mut stil = 0u64; let mut nu_defs: Vec<u64> = vec![];
        for (j, (_, d)) in delar.iter().enumerate() {
            if med_def[j] && del_inre[j] == sida {
                // bara definitionerna själva: delen kan också rita (himlen, molnen som driver) och ändras då varje bildruta
                let h = hash(&definitioner(d)); stil = stil.rotate_left(5) ^ h;
                nu_defs.push(h);
                // förut lästes en definition bara första gången den syntes: kom en scen tillbaka till en himmel som visats förut låg
                // den andra himlens färger kvar (2026-12-22). Nu läses den om när någon annan har skrivit över den sedan dess.
                let ny = self.defdelar.insert(h); let over = !ny && !self.forra_defs.contains(&h) && id_i(d).iter().any(|i| self.def_agare.get(i).map_or(false, |x| *x != h));
                if ny || over { for i in id_i(d) { self.def_agare.insert(i, h); }
                    #[cfg(not(target_arch = "wasm32"))] let td = std::time::Instant::now();
                    let _ = scen::las_del(d, &mut self.defs); self.ny_def = true;
                    #[cfg(not(target_arch = "wasm32"))] if std::env::var("DEFS").is_ok() { eprintln!("bild {} defs {:.2} ms, {} kB: {}", self.bild_nr, td.elapsed().as_secs_f32() * 1000.0, d.len() / 1024, definitioner(d).chars().take(160).collect::<String>()); }
                }
            }
        }
        self.forra_defs = nu_defs; stilar[sida] = stil;
        if self.defdelar.len() > 2000 { self.defdelar.clear(); hand(self.bild_nr, "definitionsdelar tömda"); }
        if sida > 0 { self.byt_sida(sida - 1); } }
        // gradienternas färgtabell: en rad om 256 punkter per gradient
        // (förut byggdes och laddades tabellen upp varje bildruta; nu bara när en definitionsdel lästs)
        if self.ny_def || self.bild_nr == 1 { self.ny_def = false; hand(self.bild_nr, "ny definition: färgtabell och stil");
        self.tabell_ver += 1; self.tabell.clear(); let mut bas = 0;
        for sida in 0..3 { // den inre bildens rader efter den stora bildens
        if sida > 0 { if self.inre[sida - 1].gradienter.is_empty() { continue; } self.byt_sida(sida - 1); }
        let mut id: Vec<&String> = self.defs.gradienter.keys().collect(); id.sort();
        self.id_hash = hash(&id) ^ if sida > 0 { hash(&(bas, 0x1Fu8 + sida as u8)) } else { 0 };
        self.rader = id.iter().enumerate().map(|(i, k)| (k.to_string(), bas + i)).collect(); bas += id.len();
        for k in &id { let st = match &self.defs.gradienter[*k] { Gradient::Linjar { stopp, .. } | Gradient::Radiell { stopp, .. } => stopp };
            for i in 0..256 { let c = if st.is_empty() { [0.0; 4] } else { stopp_vid(st, i as f32 / 255.0) }; let a = c[3]; self.tabell.extend_from_slice(&[(c[0] * a * 255.0).round() as u8, (c[1] * a * 255.0).round() as u8, (c[2] * a * 255.0).round() as u8, (a * 255.0).round() as u8]); } }
        if sida > 0 { self.byt_sida(sida - 1); } } }
        stilar[0] ^= self.id_hash; stilar[1] ^= self.inre[0].id_hash; stilar[2] ^= self.inre[1].id_hash; let mut stil = stilar[0]; let mut yttre: Option<([f32; 6], Option<usize>)> = None;
        if std::env::var("DELAR").is_ok() && self.bild_nr % 100 == 0 { let defd: Vec<usize> = delar.iter().filter(|(_, d)| d.contains("<defs") || d.contains("<symbol") || d.contains("<style") || d.contains("Gradient")).map(|(_, d)| d.len()).collect(); let traff = delar.iter().filter(|(_, d)| self.delnat.contains_key(&hash(&(*d, stil)))).count(); eprintln!("bild {}: {} delar, {} träffar, stil {:x}, definitionsdelar {:?}", self.bild_nr, delar.len(), traff, stil, defd); }
        #[cfg(not(target_arch = "wasm32"))] { self.tid_las = 0.0; let _ = t0; }
        // Delarna ligger kvar i grafikkortet (sidan har en buffert per del): här bara vilka delar som ritas och var
        // (`rita`: id, dx, dy), vilka som är nya och ska laddas upp (`nya_delar`) och vilka som inte syntes och tas bort
        // (`borta`). Förut laddades alla trianglar upp varje bildruta (1,3 MB).
        self.rita.clear(); self.nya_delar.clear(); self.borta.clear(); self.rita_off.clear(); self.rita_n.clear(); self.rita_mat.clear();
        let n = self.bild_nr;
        let poster = crate::bild::poster();
        for (fl, d) in delar {
            if let Some(r) = d.strip_prefix("<!--i ") { let t: Vec<f32> = r.trim_end_matches("-->").split(' ').filter_map(|x| x.parse().ok()).collect(); if t.len() >= 3 { let sida = if d.contains(" y") { None } else { Some(d.contains(" b") as usize) }; self.varmer = d.ends_with("v-->"); yttre = Some(([t[0], 0.0, 0.0, t[0], t[1], t[2]], sida)); if let Some(n) = sida { self.byt_sida(n); stil = stilar[1 + n]; self.klipp = 1.0; } } continue; }
            if d.starts_with("<!--/i") { if let Some((_, sida)) = yttre.take() { if let Some(n) = sida { self.byt_sida(n); } stil = stilar[0]; self.klipp = 0.0; self.varmer = false; } continue; }
            let fl = match &yttre { Some((y, _)) => mul6(y, &fl), None => fl };
            // en effekt (src/effekt.rs): ritas här, mellan delarna före och efter
            if let Some(r) = d.strip_prefix("<!--e ") { if let Some(o) = r.split('-').next().and_then(|x| x.parse::<usize>().ok()).and_then(|i| crate::effekt::lista().op.get_mut(i)) { o.vid = self.rita_off.len() as u32; } continue; }
            if let Some(r) = d.strip_prefix("<!--p ") {
                let mut it = r.split(|c: char| c == ' ' || c == '-').filter_map(|x| x.parse::<usize>().ok());
                let (a, b) = (it.next().unwrap_or(0), it.next().unwrap_or(0));
                for p in poster.get(a..b).unwrap_or(&[]) {
                    let mat = mul6(&fl, &p.mat);
                    if !self.rita_kand(p.nyckel, &mat, n) && self.far_skapa() {
                        if let Some((st, farg, bredd)) = &p.streck { self.skapa_streck(p.nyckel, st, *farg, *bredd, &mat, n); }
                        else if let Some(text) = &p.text { self.skapa(p.nyckel, text, &mat, skala_av(&mat), n); }
                    }
                }
                continue;
            }
            // en del som är ett enda element med en transform (en kroppsdel, ett huvud, ett moln): formen utan
            // transformen är nyckeln, transformen blir delens matris i grafikkortet. Samma kroppsdel i en ny pose är då
            // samma trianglar, bara vridna – ingenting läses eller styckas om när figurerna rör sig.
            // (2026-12-09) delens hela text → nyckel och matris, ihågkommet: samma text nästa bild behöver inte läsas igen
            // (transformen lästes förut för varje del i varje bild: 11 % av tiden)
            let hd = snabb_hash(d.as_bytes(), 1);
            let (nyckel, t, skala, bero) = match self.minne.get(&hd) { Some(&v) => v, None => {
                let (t, delar2) = match egen_transform(d) { Some((t, b)) => (t, Some(b)), None => ([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], None) };
                let skala = (t[0] * t[3] - t[1] * t[2]).abs().sqrt().max(1e-4);
                // nyckeln: delens text utan transformen, stilen och skalans steg (snabb hash, ingen kopia av texten)
                let (b0, b1) = delar2.unwrap_or((d, ""));
                let nyckel = snabb_hash(b1.as_bytes(), snabb_hash(b0.as_bytes(), ((skala.log2().floor() as i32 + 64 * crate::bild::pixsteg()) as u64).wrapping_mul(0x9E37_79B9)));
                if self.minne.len() > 50_000 { self.minne.clear(); hand(self.bild_nr, "minnet tömt"); }
                // (2026-12-23) bara delar som använder färgklasser, gradienter eller penselns motiv beror på stilen. Förut gjordes ALLA delar om
                // varje bildruta när himlens färg gled (gryning, storm), också textrutan: 48 former per bildruta
                let bero = ["url(#", "class=", "<defs", "<style", "<symbol"].iter().any(|x| d.contains(x)) || d.match_indices("href=\"#").any(|(i, _)| !d[i + 7..].starts_with('q'));
                self.minne.insert(hd, (nyckel, t, skala, bero)); (nyckel, t, skala, bero) } };
            let nyckel = if bero { (nyckel ^ stil).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(17) } else { nyckel };
            let mat = mul6(&fl, &t);
            if fl == [0.0; 6] { if self.fast_bild != n { self.fast_bild = n; self.fast.clear(); } self.fast.insert(nyckel); }
            if !self.rita_kand(nyckel, &mat, n) && self.far_skapa() {
                let utan: std::borrow::Cow<str> = match egen_transform(d).map(|x| x.1) { Some((b0, b1)) => format!("{b0}{b1}").into(), None => d.into() };
                #[cfg(not(target_arch = "wasm32"))] let tf = std::time::Instant::now();
                self.skapa(nyckel, &utan, &mat, skala, n);
                #[cfg(not(target_arch = "wasm32"))] if std::env::var("TUNGA").is_ok() { let ms = tf.elapsed().as_secs_f32() * 1000.0; if ms > 2.5 { eprintln!("TUNG {ms:.1} ms {} kB skala {skala:.2}: {}", utan.len() / 1024, utan.chars().take(170).collect::<String>()); } }
            }
        }
        // delar som inte ritades den här bildrutan tas bort (en figur som flyttat sig är en ny del)
        let (borta, ah) = (&mut self.borta, &mut self.arena_h);
        // (2026-12-10) kvar i grafikkortet i KVAR bilder efter att de syntes sist: går man fram och tillbaka eller kommer ett
        // hus in i bilden igen ritas det direkt, utan att läsas, styckas och laddas upp på nytt
        let fast = &self.fast;
        self.delnat.retain(|k, v| { if n.wrapping_sub(v.1) > KVAR && !fast.contains(k) { if v.0.n > 0 { borta.push(v.0.id); ah.ge(v.0.h_off, v.0.n); } false } else { true } });
        // matriserna som en textur: 1024 delar per rad, två RGBA-punkter var
        let rader = self.rita_n.len().div_ceil(1024).max(1); self.rita_mat.resize(rader * 1024 * 8, 0.0);
        // de nya delarna i en följd: sidan laddar upp dem med ett anrop och låter grafikkortet kopiera dem på plats
        // (att skriva direkt i en buffert som grafikkortet just ritar ur kan få drivrutinen att vänta eller kopiera allt)
        self.upp_h.clear(); self.upp_i.clear(); self.upp_fran.clear();
        for k in &self.nya_delar { if let Some((d, _)) = self.delnat.get(k) { self.upp_fran.push(((self.upp_h.len() / 5) as u32, 0)); self.upp_h.extend_from_slice(&d.horn); } }
        // former som bara syntes en bildruta sparas inte; sparade former som inte syntes på länge glöms
        self.forra_ny = std::mem::take(&mut self.ny);
        if n % 300 == 0 { let fore = self.nat.len(); self.nat.retain(|_, v| n - v.sedd < 600); hand(n, &format!("former rensade {} av {fore}", fore - self.nat.len())); }
    }
    /// trianglar i bilden (prov)
    pub fn trianglar(&self) -> usize { self.delnat.values().filter(|v| v.1 == self.bild_nr).map(|v| v.0.n as usize / 3).sum() }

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
        // skalan till skärmen: ritningens egen och delens (en kroppsdel ritas i egna koordinater och skalas av matrisen)
        let skala = (m[0] * m[3] - m[1] * m[2]).abs().sqrt().max(1e-4) * self.del_skala;
        // toleransen i formens egna koordinater: 0,25 bildpunkter; sparas per fördubbling av skalan
        // (2026-12-23) skärmens täthet är med: förut räknades en bildpunkt som en enhet i bilden, och på Retina blev kanterna dubbelt så kantiga
        let steg = skala.log2().floor() as i32 + crate::bild::pixsteg();
        let tol = (0.25 / 2f32.powi(steg + 1)).max(1e-4);
        let tr = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
        if let Some(f) = r.fyll.clone() {
            // täckande fyllning: flera konvexa delbanor (stenar, fläckar) kan ritas som solfjädrar var för sig
            let tacker = matches!(&f, Farg::Fast(c) if c[3] * r.opacitet >= 0.999);
            let nyckel = (r.form, steg, if tacker { 0u32 } else { 2u32 });
            self.flera_ok = tacker;
            self.nat_for(nyckel, r, tol, None);
            self.flera_ok = false;
            if let Farg::Fast(c) = &f { let a = c[3] * r.opacitet; self.lagg_fast(nyckel, &m, [c[0] * a, c[1] * a, c[2] * a, a]); }
            else { self.lagg_nat(nyckel, |s, x, y, bbox| { let (sx, sy) = tr(x, y); (sx, sy, s.farg_vid(&f, r.opacitet, bbox, x, y)) }); }
        }
        if let Some(k) = &r.kontur {
            let nyckel = (r.form, steg, k.bredd.to_bits() ^ ((k.rund_fog as u32) << 30) ^ ((k.rund_ande as u32) << 31) | 1);
            self.nat_for(nyckel, r, tol, Some(k));
            let c = Farg::Fast(k.farg);
            let a = k.farg[3] * r.opacitet; let _ = c; self.lagg_fast(nyckel, &m, [k.farg[0] * a, k.farg[1] * a, k.farg[2] * a, a]);
        }
    }
    /// en del som redan finns i grafikkortet: rita den med matrisen (false: den finns inte)
    fn rita_kand(&mut self, nyckel: u64, mat: &[f32; 6], n: u32) -> bool {
        let Some(m) = self.delnat.get_mut(&nyckel) else { return false };
        m.1 = n;
        if m.0.n > 0 { self.rita.push(m.0.id as f32); self.rita.extend_from_slice(mat); self.rita_off.push(m.0.h_off as i32); self.rita_n.push(m.0.n as i32); self.rita_mat.extend_from_slice(if self.varmer { &[0.0; 6] } else { mat }); self.rita_mat.extend_from_slice(&[self.klipp, 0.0]); }
        true
    }
    /// en ny del: läs texten (utan transform), stycka den i trianglar med toleransen för skalan, lägg den i de stora
    /// buffertarna och rita den
    fn skapa(&mut self, nyckel: u64, text: &str, mat: &[f32; 6], skala: f32, n: u32) {
        #[cfg(not(target_arch = "wasm32"))] let t1 = std::time::Instant::now();
        let lista = scen::las_del(text, &mut self.defs);
        #[cfg(not(target_arch = "wasm32"))] { self.tid_las += t1.elapsed().as_secs_f32() * 1000.0; }
        self.horn.clear(); self.index.clear();
        self.del_skala = skala;
        for r in &lista { self.ritning(r); }
        self.del_skala = 1.0;
        // NYALOGG=1: varje ny del, en rad (bild, kB, början av texten) – för att se vad som byggs om när man går
        #[cfg(not(target_arch = "wasm32"))] if std::env::var("NYALOGG").is_ok() { eprintln!("NY\t{}\t{}\t{}", n, self.horn.len() * 4 / 1024, text.chars().take(140).collect::<String>().replace('\n', " ")); }
        #[cfg(not(target_arch = "wasm32"))] if std::env::var("NYA").ok().and_then(|v| v.parse::<u32>().ok()).map_or(false, |b| n == b) { eprintln!("ny del {} kB: {}", self.horn.len() * 4 / 1024, text.chars().take(3000).collect::<String>()); }
        self.lagg_in(nyckel, mat, n);
    }
    /// Streck direkt som trianglar (regnet, 2026-12-09): varje streck en fyrhörning med fast färg – ingen text, ingen
    /// läsning, ingen lyon. `farg` förmultiplicerad.
    fn skapa_streck(&mut self, nyckel: u64, streck: &[[f32; 4]], farg: [f32; 4], bredd: f32, mat: &[f32; 6], n: u32) {
        self.horn.clear(); self.index.clear();
        let b = |v: f32| ((v.clamp(0.0, 1.0) * 255.0).round() as u32) & 0xff;
        let fg = b(farg[0]) | b(farg[1]) << 8 | b(farg[2]) << 16 | b(farg[3]) << 24;
        let gz = (-1i16) as u16 as u32;
        for s in streck {
            let (dx, dy) = (s[2] - s[0], s[3] - s[1]); let l = (dx * dx + dy * dy).sqrt().max(1e-4);
            let (nx, ny) = (-dy / l * bredd * 0.5, dx / l * bredd * 0.5);
            let bas = (self.horn.len() / HORN_ORD) as u32;
            for (x, y) in [(s[0] + nx, s[1] + ny), (s[2] + nx, s[3] + ny), (s[2] - nx, s[3] - ny), (s[0] - nx, s[1] - ny)] { self.horn.extend_from_slice(&[x.to_bits(), y.to_bits(), fg, 0, gz]); }
            self.index.extend_from_slice(&[bas, bas + 1, bas + 2, bas, bas + 2, bas + 3]);
        }
        self.lagg_in(nyckel, mat, n);
    }
    /// delens trianglar (i self.horn, self.index) in i de stora buffertarna, och ritas
    fn lagg_in(&mut self, nyckel: u64, mat: &[f32; 6], n: u32) {
        self.nasta_id += 1; let id = self.nasta_id;
        // platsen i de stora buffertarna; indexen pekar på delens egna hörn där
        // triangellistan: hörnen i trianglarnas ordning (indexen löses upp här, en gång)
        let mut horn = Vec::with_capacity(self.index.len() * 5);
        for &i in &self.index { let j = i as usize * 5; horn.extend_from_slice(&self.horn[j..j + 5]); }
        let nh = self.index.len() as u32;
        let h_off = if nh == 0 { 0 } else { self.arena_h.ta(nh) };
        if nh > 0 { self.rita.push(id as f32); self.rita.extend_from_slice(mat); self.nya_delar.push(nyckel); self.rita_off.push(h_off as i32); self.rita_n.push(nh as i32); self.rita_mat.extend_from_slice(if self.varmer { &[0.0; 6] } else { mat }); self.rita_mat.extend_from_slice(&[self.klipp, 0.0]); }
        self.delnat.insert(nyckel, (DelNat { id, horn, h_off, n: nh }, n));
    }
    /// formens trianglar: sparade; eller gjorda nu (en snabb solfjäder för konvexa former, annars lyon). En form som
    /// syns för första gången sparas inte (den ritas ur `tmp`); syns den igen i nästa bildruta sparas den.
    fn nat_for(&mut self, nyckel: (u64, i32, u32), r: &Ritning, tol: f32, kontur: Option<&scen::Kontur>) {
        if let Some(n) = self.nat.get_mut(&nyckel) { n.sedd = self.bild_nr; return; }
        #[cfg(not(target_arch = "wasm32"))] let t0 = std::time::Instant::now();
        let mut n = std::mem::replace(&mut self.tmp, Nat { horn: vec![], index: vec![], bbox: lyon::math::Box2D::zero(), sedd: 0 });
        n.horn.clear(); n.index.clear();
        // detaljnivå efter skärmstorleken (lod_bana): hörn under en halv bildpunkt blir inga trianglar
        let lod = if LOD.load(std::sync::atomic::Ordering::Relaxed) { lod_bana(&r.bana, tol, kontur.is_none()) } else { None };
        let bana = lod.as_ref().unwrap_or(&r.bana);
        let snabb = kontur.is_none() && konvex_solfjader(bana, tol, &mut n.horn, &mut n.index, self.flera_ok);
        if !snabb {
            n.horn.clear(); n.index.clear();
            let mut buf: VertexBuffers<[f32; 2], u32> = VertexBuffers { vertices: std::mem::take(&mut n.horn), indices: std::mem::take(&mut n.index) };
            let ok = match kontur {
                None => self.fyll.tessellate_path(bana, &FillOptions::tolerance(tol).with_fill_rule(FillRule::NonZero), &mut BuffersBuilder::new(&mut buf, |v: FillVertex| v.position().to_array())).is_ok(),
                Some(k) => { let o = StrokeOptions::tolerance(tol).with_line_width(k.bredd).with_line_join(if k.rund_fog { LineJoin::Round } else { LineJoin::Miter }).with_line_cap(if k.rund_ande { LineCap::Round } else { LineCap::Butt }); self.kontur.tessellate_path(bana, &o, &mut BuffersBuilder::new(&mut buf, |v: StrokeVertex| v.position().to_array())).is_ok() }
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
    /// en form i en fast färg: färgordet packas en gång, bara läget räknas per hörn (det vanliga fallet)
    fn lagg_fast(&mut self, nyckel: (u64, i32, u32), m: &scen::Matris, c: [f32; 4]) {
        let n = match self.nat.get(&nyckel) { Some(n) => n, None if self.tmp_nyckel == Some(nyckel) => &self.tmp, None => return };
        let bas = (self.horn.len() / HORN_ORD) as u32;
        let b = |v: f32| ((v.clamp(0.0, 1.0) * 255.0).round() as u32) & 0xff;
        let farg = b(c[0]) | b(c[1]) << 8 | b(c[2]) << 16 | b(c[3]) << 24;
        let gz = (-1i16) as u16 as u32;
        self.horn.reserve(n.horn.len() * HORN_ORD);
        for p in &n.horn { let (x, y) = (m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]); self.horn.extend_from_slice(&[x.to_bits(), y.to_bits(), farg, 0, gz]); }
        self.index.extend(n.index.iter().map(|i| i + bas));
    }
    fn lagg_nat(&mut self, nyckel: (u64, i32, u32), f: impl Fn(&Gl, f32, f32, &lyon::math::Box2D) -> (f32, f32, ([f32; 4], [f32; 3]))) {
        let n = match self.nat.get(&nyckel) { Some(n) => n, None if self.tmp_nyckel == Some(nyckel) => &self.tmp, None => return };
        let bas = (self.horn.len() / HORN_ORD) as u32;
        let mut horn = std::mem::take(&mut self.horn);
        for p in &n.horn { let (x, y, (c, g)) = f(self, p[0], p[1], &n.bbox); packa(&mut horn, x, y, c, g); }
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
/// sidan: bygg bildrutan som tick() just skrev; antal delar att rita tillbaka (gl_rita_ptr: id och matris, 7 tal per del)
#[no_mangle]
#[allow(static_mut_refs)]
pub extern "C" fn gl_bygg() -> u32 { let bild = unsafe { &crate::TEXT }; let g = gl(); g.bygg(bild); (g.rita.len() / 7) as u32 }
#[no_mangle] pub extern "C" fn gl_rita_ptr() -> *const f32 { gl().rita.as_ptr() }
/// nya delar att ladda upp: antal, och för del i: id, hörn (9 tal vardera) och index
#[no_mangle] pub extern "C" fn gl_nya() -> u32 { gl().nya_delar.len() as u32 }
fn ny_del(i: u32) -> Option<&'static DelNat> { let g = gl(); let k = *g.nya_delar.get(i as usize)?; g.delnat.get(&k).map(|v| &v.0) }
#[no_mangle] pub extern "C" fn gl_ny_id(i: u32) -> u32 { ny_del(i).map(|d| d.id).unwrap_or(0) }
#[no_mangle] pub extern "C" fn gl_ny_horn_ptr(i: u32) -> *const u32 { ny_del(i).map(|d| d.horn.as_ptr()).unwrap_or(std::ptr::null()) }
#[no_mangle] pub extern "C" fn gl_ny_horn_len(i: u32) -> u32 { ny_del(i).map(|d| d.horn.len() as u32).unwrap_or(0) }
#[no_mangle] pub extern "C" fn gl_ny_index_ptr(_i: u32) -> *const u32 { std::ptr::null() }
#[no_mangle] pub extern "C" fn gl_ny_index_len(_i: u32) -> u32 { 0 }
/// delar att ta bort ur grafikkortet
#[no_mangle] pub extern "C" fn gl_borta() -> u32 { gl().borta.len() as u32 }
#[no_mangle] pub extern "C" fn gl_borta_id(i: u32) -> u32 { gl().borta.get(i as usize).copied().unwrap_or(0) }
#[no_mangle] pub extern "C" fn gl_tabell_ptr() -> *const u8 { gl().tabell.as_ptr() }
#[no_mangle] pub extern "C" fn gl_tabell_rader() -> u32 { (gl().tabell.len() / 1024) as u32 }
/// färgtabellens version: sidan laddar upp den bara när den ändrats
#[no_mangle] pub extern "C" fn gl_tabell_ver() -> u32 { gl().tabell_ver }
/// de stora buffertarnas storlek (hörn, index): växer de gör sidan större buffertar och kopierar över
#[no_mangle] pub extern "C" fn gl_kap_horn() -> u32 { gl().arena_h.kap }
/// dukens verkliga bildpunkter per enhet i bildens 1280 (detaljnivån väljs efter dem, bild::klad_symbol)
#[no_mangle] pub extern "C" fn gl_pixlar(f: f32) { crate::bild::satt_pixlar(f); }
#[no_mangle] pub extern "C" fn gl_kap_index() -> u32 { gl().arena_i.kap }
#[no_mangle] pub extern "C" fn gl_ny_horn_off(i: u32) -> u32 { ny_del(i).map(|d| d.h_off).unwrap_or(0) }
#[no_mangle] pub extern "C" fn gl_ny_index_off(_i: u32) -> u32 { 0 }
/// samlad uppladdning: alla nya delars hörn och index i följd, och var del i börjar (hörn, index)
#[no_mangle] pub extern "C" fn gl_upp_h_ptr() -> *const u32 { gl().upp_h.as_ptr() }
#[no_mangle] pub extern "C" fn gl_upp_h_len() -> u32 { gl().upp_h.len() as u32 }
#[no_mangle] pub extern "C" fn gl_upp_i_ptr() -> *const u32 { gl().upp_i.as_ptr() }
#[no_mangle] pub extern "C" fn gl_upp_i_len() -> u32 { gl().upp_i.len() as u32 }
#[no_mangle] pub extern "C" fn gl_ny_horn_fran(i: u32) -> u32 { gl().upp_fran.get(i as usize).map(|f| f.0).unwrap_or(0) }
#[no_mangle] pub extern "C" fn gl_ny_index_fran(i: u32) -> u32 { gl().upp_fran.get(i as usize).map(|f| f.1).unwrap_or(0) }
/// bildrutans ritanrop (ett enda multiDraw): offset, antal, och matriserna (rader à 1024 delar)
#[no_mangle] pub extern "C" fn gl_off_ptr() -> *const i32 { gl().rita_off.as_ptr() }
#[no_mangle] pub extern "C" fn gl_n_ptr() -> *const i32 { gl().rita_n.as_ptr() }
#[no_mangle] pub extern "C" fn gl_mat_ptr() -> *const f32 { gl().rita_mat.as_ptr() }
#[no_mangle] pub extern "C" fn gl_mat_rader() -> u32 { (gl().rita_mat.len() / 8192) as u32 }

/// Platser i en stor buffert (förut en egen buffert och VAO per del: tusentals ritanrop och nya buffertar varje
/// bildruta). Fria luckor sorterade; första som räcker tas; växer genom fördubbling (sidan kopierar då över).
struct Arena { fri: Vec<(u32, u32)>, kap: u32 }
impl Arena {
    fn ny(kap: u32) -> Arena { Arena { fri: vec![(0, kap)], kap } }
    fn ta(&mut self, n: u32) -> u32 {
        loop {
            if let Some(i) = self.fri.iter().position(|f| f.1 >= n) { let s = self.fri[i].0; self.fri[i].0 += n; self.fri[i].1 -= n; if self.fri[i].1 == 0 { self.fri.remove(i); } return s; }
            let ny = (self.kap * 2).max(self.kap + n); let gammal = self.kap; self.kap = ny; self.ge(gammal, ny - gammal);
        }
    }
    fn ge(&mut self, s: u32, n: u32) {
        if n == 0 { return; }
        let i = self.fri.partition_point(|f| f.0 < s);
        self.fri.insert(i, (s, n));
        if i + 1 < self.fri.len() && self.fri[i].0 + self.fri[i].1 == self.fri[i + 1].0 { self.fri[i].1 += self.fri[i + 1].1; self.fri.remove(i + 1); }
        if i > 0 && self.fri[i - 1].0 + self.fri[i - 1].1 == self.fri[i].0 { self.fri[i - 1].1 += self.fri[i].1; self.fri.remove(i); }
    }
}
#[test] fn arena_prov() { let mut a = Arena::ny(10); let x = a.ta(4); let y = a.ta(4); let z = a.ta(5); assert_eq!((x, y, z), (0, 4, 8)); assert_eq!(a.kap, 20); a.ge(4, 4); a.ge(0, 4); assert_eq!(a.fri, vec![(0, 8), (13, 7)]); a.ge(8, 5); assert_eq!(a.fri, vec![(0, 20)]); }
/// Mjukt scenbyte (2026-12-22): scenen byts när bilden är helt svart. Då läggs den nya platsens former in några i taget i stället för
/// 100–190 (900 kB) i en enda bildruta, och intoningen börjar när alla är på plats (Spel::steg). Inget som syns hoppas över: det är svart.
pub static SVART: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub static VANTAR: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
const PER_BILD: usize = 14; const HORN_PER_BILD: usize = 60_000 / 20;
impl Gl {
    /// får en ny form göras i den här bilden? (i svart: högst PER_BILD former och ungefär 60 kB)
    fn far_skapa(&self) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        if self.varmer { let horn: usize = self.nya_delar.iter().filter_map(|k| self.delnat.get(k)).map(|d| d.0.horn.len() / 5).sum(); if self.nya_delar.len() < 4 && horn < 1500 { return true; } crate::referens::varm().kvar += 1; return false; }
        if !SVART.load(Relaxed) { return true; }
        let horn: usize = self.nya_delar.iter().filter_map(|k| self.delnat.get(k)).map(|d| d.0.horn.len() / 5).sum();
        if self.nya_delar.len() < PER_BILD && horn < HORN_PER_BILD { return true; }
        VANTAR.fetch_add(1, Relaxed); false
    }
}
impl Gl {
    /// prov: vad grafikkortet får göra i bildrutan: (trianglar, trianglar under en skärmpunkt, hur många gånger varje bildpunkt målas i snitt, de tyngsta delarnas yta)
    pub fn arbete(&self, pixlar: f32) -> (usize, usize, f32, Vec<(f32, usize)>) {
        let per: std::collections::HashMap<u32, &DelNat> = self.delnat.values().map(|v| (v.0.id, &v.0)).collect(); let (mut n, mut sma, mut yta, mut tunga) = (0, 0, 0.0f64, vec![]);
        for r in self.rita.chunks_exact(7) { let Some(d) = per.get(&(r[0] as u32)) else { continue }; let mut dy = 0.0f64; let mut dn = 0;
            for t in d.horn.chunks_exact(15) { let p: Vec<(f32, f32)> = (0..3).map(|i| { let (x, y) = (f32::from_bits(t[i * 5]), f32::from_bits(t[i * 5 + 1])); ((r[1] * x + r[3] * y + r[5]).clamp(0.0, 1280.0), (r[2] * x + r[4] * y + r[6]).clamp(0.0, 720.0)) }).collect();
                let a = ((p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1)).abs() / 2.0; dn += 1; if a * pixlar * pixlar < 1.0 { sma += 1; } dy += a as f64; }
            n += dn; yta += dy; tunga.push(((dy / 921600.0) as f32, dn)); }
        tunga.sort_by(|a, b| b.0.total_cmp(&a.0)); tunga.truncate(8); (n, sma, (yta / 921600.0) as f32, tunga)
    }
}
impl Gl { /** hur många formers trianglar som är sparade (prov) */ pub fn antal_former(&self) -> usize { self.nat.len() } }

/// en sluten, konvex form med en enda delbana → solfjäder av trianglar i `p` och `idx` (false: lyon får göra det)
static LOD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// prov: detaljnivån av (false) eller på (true, förval) – synprovet jämför bilderna
pub fn lod(pa: bool) { LOD.store(pa, std::sync::atomic::Ordering::Relaxed); }
/// Detaljnivå efter skärmstorleken (2026-12-15, generellt för alla motiv: KLAD, penseln, SVG-biblioteket): en bana av
/// raka linjestycken förenklas (Douglas–Peucker) med toleransen `tol` – formens egna enheter för ~0,25–0,5 bildpunkter
/// på skärmen – så att hörn som flyttar formen mindre än en halv bildpunkt inte blir trianglar. En sluten delbana som är
/// mindre än `tol` åt alla håll (en fläck under en halv bildpunkt) fyller ingen bildpunkt och hoppas över (bara fyllningar;
/// ett streck har sin bredd). Nära kameran är toleransen liten och allt kommer tillbaka: inget som syns tas bort.
/// Delbanor med kurvor lämnas orörda (lyon delar dem redan efter toleransen). `None`: inget att förenkla.
pub fn lod_bana(bana: &lyon::path::Path, tol: f32, fyll: bool) -> Option<lyon::path::Path> {
    use lyon::path::Event;
    if tol <= 0.0 { return None; }
    let mut ut = lyon::path::Path::builder();
    let (mut pkt, mut bara_linjer, mut andrat) = (Vec::<lyon::math::Point>::new(), true, false);
    let mut kurvor: Vec<Event<lyon::math::Point, lyon::math::Point>> = vec![];
    for e in bana.iter() {
        match e {
            Event::Begin { at } => { pkt.clear(); pkt.push(at); bara_linjer = true; kurvor.clear(); kurvor.push(e); }
            Event::Line { to, .. } => { pkt.push(to); kurvor.push(e); }
            Event::Quadratic { .. } | Event::Cubic { .. } => { bara_linjer = false; kurvor.push(e); }
            Event::End { close, .. } => {
                kurvor.push(e);
                if !bara_linjer {
                    // orörd: samma händelser
                    for k in &kurvor { match *k {
                        Event::Begin { at } => { ut.begin(at); }
                        Event::Line { to, .. } => { ut.line_to(to); }
                        Event::Quadratic { ctrl, to, .. } => { ut.quadratic_bezier_to(ctrl, to); }
                        Event::Cubic { ctrl1, ctrl2, to, .. } => { ut.cubic_bezier_to(ctrl1, ctrl2, to); }
                        Event::End { close, .. } => { ut.end(close); }
                    } }
                    continue;
                }
                let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
                for p in &pkt { x0 = x0.min(p.x); x1 = x1.max(p.x); y0 = y0.min(p.y); y1 = y1.max(p.y); }
                if fyll && (x1 - x0).max(y1 - y0) < tol { andrat = true; continue; }
                let kvar = dp_punkter(&pkt, tol);
                if kvar.len() < pkt.len() { andrat = true; }
                if kvar.len() < 2 { continue; }
                ut.begin(kvar[0]); for p in &kvar[1..] { ut.line_to(*p); } ut.end(close);
            }
        }
    }
    if andrat { Some(ut.build()) } else { None }
}
fn dp_punkter(p: &[lyon::math::Point], tol: f32) -> Vec<lyon::math::Point> {
    if p.len() < 4 { return p.to_vec(); }
    let mut behall = vec![false; p.len()]; behall[0] = true; *behall.last_mut().unwrap() = true;
    let mut st = vec![(0usize, p.len() - 1)];
    while let Some((a, b)) = st.pop() {
        if b <= a + 1 { continue; }
        let (dx, dy) = (p[b].x - p[a].x, p[b].y - p[a].y); let l = (dx * dx + dy * dy).sqrt();
        let (mut mi, mut md) = (0, 0.0f32);
        for i in a + 1..b { let d = if l < 1e-6 { ((p[i].x - p[a].x).powi(2) + (p[i].y - p[a].y).powi(2)).sqrt() } else { ((p[i].x - p[a].x) * dy - (p[i].y - p[a].y) * dx).abs() / l }; if d > md { md = d; mi = i; } }
        if md > tol { behall[mi] = true; st.push((a, mi)); st.push((mi, b)); }
    }
    p.iter().zip(behall).filter(|x| x.1).map(|x| *x.0).collect()
}
fn konvex_solfjader(bana: &lyon::path::Path, tol: f32, p: &mut Vec<[f32; 2]>, idx: &mut Vec<u32>, flera: bool) -> bool {
    use lyon::path::iterator::PathIterator;
    // (2026-12-09) flera delbanor (markens stenar och fläckar: många ellipser i en bana) när fyllningen täcker: varje
    // delbana konvex och alla åt samma håll – då är NonZero-fyllningen deras union, och solfjädrarna ger samma bild.
    // Förut gick sådana banor till lyon (17 % av tiden när kameran rörde sig).
    let mut start = 0usize; let mut tecken_alla = 0.0f32; let mut delbanor = 0;
    let mut avsluta = |p: &mut Vec<[f32; 2]>, idx: &mut Vec<u32>, start: usize, tecken_alla: &mut f32| -> bool {
        let mut n = p.len() - start;
        if n > 1 && (p[start][0] - p[p.len() - 1][0]).abs() < 1e-4 && (p[start][1] - p[p.len() - 1][1]).abs() < 1e-4 { p.pop(); n -= 1; }
        if n < 3 { p.truncate(start); return true; }
        // konvex: alla kryssprodukter (som inte är noll) har samma tecken
        let mut tecken = 0.0f32;
        for i in 0..n {
            let (a, b, c) = (p[start + i], p[start + (i + 1) % n], p[start + (i + 2) % n]);
            let k = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]);
            if k.abs() < 1e-6 { continue; }
            if tecken == 0.0 { tecken = k.signum(); } else if k.signum() != tecken { return false; }
        }
        if tecken != 0.0 { if *tecken_alla == 0.0 { *tecken_alla = tecken; } else if tecken != *tecken_alla { return false; } }
        let s = start as u32;
        for i in 1..n as u32 - 1 { idx.extend_from_slice(&[s, s + i, s + i + 1]); }
        true
    };
    for ev in bana.iter().flattened(tol) {
        match ev {
            lyon::path::Event::Begin { at } => { delbanor += 1; if delbanor > 1 && !flera { return false; } start = p.len(); p.push(at.to_array()); }
            lyon::path::Event::Line { to, .. } => p.push(to.to_array()),
            lyon::path::Event::End { .. } => { if !avsluta(p, idx, start, &mut tecken_alla) { return false; } start = p.len(); }
            _ => return false,
        }
    }
    if start < p.len() && !avsluta(p, idx, start, &mut tecken_alla) { return false; }
    !idx.is_empty()
}

/// det i en del som definierar (<defs>, <style>, gradienter), inte det som ritas
/// namnen på det en del definierar (id i <defs>, gradienter och stilmallar)
fn id_i(d: &str) -> Vec<u64> { let t = definitioner(d); let mut ut: Vec<u64> = t.split(" id=\"").skip(1).filter_map(|r| r.split('"').next()).map(|i| hash(&i.to_string())).collect(); for r in t.split("<style").skip(1) { for k in r.split('}') { if let Some(n) = k.split('{').next() { if n.contains('.') { ut.push(hash(&n.rsplit('>').next().unwrap_or(n).trim().to_string())); } } } } ut }
fn definitioner(d: &str) -> String {
    let mut ut = String::new();
    for (start, slut) in [("<defs", "</defs>"), ("<style", "</style>"), ("<linearGradient", "</linearGradient>"), ("<radialGradient", "</radialGradient>")] {
        let mut rest = d;
        while let Some(i) = rest.find(start) { let r = &rest[i..]; let e = r.find(slut).map(|e| e + slut.len()).unwrap_or(r.len()); ut.push_str(&r[..e]); rest = &r[e..]; }
    }
    ut
}
impl Gl { /** prov: delar som ritas, nya delar och kB som laddas upp i bildrutan */ pub fn uppladdning(&self) -> (usize, usize, f32) { let kb: usize = self.nya_delar.iter().filter_map(|k| self.delnat.get(k)).map(|v| v.0.horn.len() * 4).sum(); (self.rita.len() / 7, self.nya_delar.len(), kb as f32 / 1024.0) } }

/// en del som är ett enda element (med innehåll) vars starttagg har en transform → (transformen, delen utan den)
fn egen_transform(d: &str) -> Option<([f32; 6], (&str, &str))> {
    let d = d.trim();
    if !d.starts_with('<') || d.starts_with("<!") { return None; }
    // bara en rot: räkna element på djup 0 (kommentarer hoppas över)
    let b = d.as_bytes(); let (mut i, mut djup, mut rotter) = (0usize, 0i32, 0);
    while i < b.len() {
        // nästa '<' med memchr (förut byte för byte)
        match d[i..].find('<') { Some(p) => i += p, None => break }
        if d[i..].starts_with("<!--") { i = d[i..].find("-->").map(|e| i + e + 3).unwrap_or(b.len()); continue; }
        let e = match d[i..].find('>') { Some(e) => i + e, None => return None };
        if b[i + 1] == b'/' { djup -= 1; } else { if djup == 0 { rotter += 1; } if b[e - 1] != b'/' { djup += 1; } }
        i = e + 1;
    }
    if rotter != 1 { return None; }
    let tagg_slut = d.find('>')?;
    let a = d[..tagg_slut].find(" transform=\"")?;
    let v0 = a + 12; let v1 = v0 + d[v0..].find('"')?;
    let m = match las_transform(&d[v0..v1]) { Some(m) => m, None => { let m: svgtypes::Transform = d[v0..v1].parse().ok()?; [m.a as f32, m.b as f32, m.c as f32, m.d as f32, m.e as f32, m.f as f32] } };
    Some((m, (&d[..a], &d[v1 + 1..])))
}

/// ord (4 byte) per hörn
pub const HORN_ORD: usize = 5;
/// ett hörn packat: x y, färgen i fyra byte, gradientens u v som halva flyttal, g som i16
fn packa(ut: &mut Vec<u32>, x: f32, y: f32, c: [f32; 4], g: [f32; 3]) {
    let b = |v: f32| ((v.clamp(0.0, 1.0) * 255.0).round() as u32) & 0xff;
    ut.push(x.to_bits()); ut.push(y.to_bits());
    ut.push(b(c[0]) | b(c[1]) << 8 | b(c[2]) << 16 | b(c[3]) << 24);
    ut.push(f16(g[0]) as u32 | (f16(g[1]) as u32) << 16);
    ut.push((g[2] as i16) as u16 as u32);
}
/// f32 → halvt flyttal (IEEE 754 binary16), avrundat; utanför ±65504 blir det ±65504
fn f16(v: f32) -> u16 {
    let v = v.clamp(-65504.0, 65504.0);
    let bits = v.to_bits();
    let tecken = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32 - 127 + 15;
    let mant = bits & 0x7f_ffff;
    if exp <= 0 { if exp < -10 { return tecken; } let m = (mant | 0x80_0000) >> (1 - exp) as u32; return tecken | ((m + 0x1000) >> 13) as u16; }
    if exp >= 31 { return tecken | 0x7bff; }
    let h = ((exp as u32) << 10) | (mant >> 13);
    let h = if mant & 0x1000 != 0 { h + 1 } else { h };
    tecken | h.min(0x7bff) as u16
}

/// snabb hash över bytes (åtta åt gången, som FxHash): delarnas text hashas varje bild (~0,5 MB i stressbanan)
fn snabb_hash(b: &[u8], fro: u64) -> u64 {
    const K: u64 = 0x517c_c1b7_2722_0a95;
    let mut h = fro ^ (b.len() as u64);
    let mut c = b.chunks_exact(8);
    for w in &mut c { h = (h.rotate_left(5) ^ u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]])).wrapping_mul(K); }
    for &x in c.remainder() { h = (h.rotate_left(5) ^ x as u64).wrapping_mul(K); }
    h
}

/// Bilden i delar ("<!--lager-->" och "<!--del-->" skiljer), och för varje del om den har definitioner (<defs>, <style>,
/// <symbol>, gradienter). Ett svep: bara vid varje '<' (memchr) jämförs några byte.
fn dela(bild: &str) -> (Vec<&str>, Vec<bool>) {
    let b = bild.as_bytes();
    let (mut delar, mut def) = (Vec::with_capacity(2048), Vec::with_capacity(2048));
    let (mut start, mut i, mut har) = (0usize, 0usize, false);
    while let Some(p) = bild[i..].find('<') {
        let j = i + p; let r = &b[j..];
        let skilje = if r.starts_with(b"<!--del-->") { 10 } else if r.starts_with(b"<!--lager-->") { 12 } else { 0 };
        if skilje > 0 { delar.push(&bild[start..j]); def.push(har); har = false; start = j + skilje; i = start; continue; }
        if !har && (r.starts_with(b"<defs") || r.starts_with(b"<symbol") || r.starts_with(b"<style") || r.starts_with(b"<linearGradient") || r.starts_with(b"<radialGradient")) { har = true; }
        i = j + 1;
    }
    delar.push(&bild[start..]); def.push(har);
    (delar, def)
}

/// En transformlista som bilden skriver den (matrix, translate, scale, rotate med tal), utan svgtypes: den lästes för
/// varje del i varje bildruta och tog 11 % av tiden. Något annat → None (då får svgtypes läsa den).
fn las_transform(t: &str) -> Option<[f32; 6]> {
    let mul = |a: [f32; 6], b: [f32; 6]| [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]];
    let mut m = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut rest = t.trim();
    while !rest.is_empty() {
        let o = rest.find('(')?; let s = rest.find(')')?; if s < o { return None; }
        let namn = rest[..o].trim();
        let mut tal = [0f32; 6]; let mut n = 0;
        for x in rest[o + 1..s].split(|c: char| c == ' ' || c == ',').filter(|x| !x.is_empty()) { if n == 6 { return None; } tal[n] = x.parse().ok()?; n += 1; }
        let f = match (namn, n) {
            ("matrix", 6) => tal,
            ("translate", 1) => [1.0, 0.0, 0.0, 1.0, tal[0], 0.0],
            ("translate", 2) => [1.0, 0.0, 0.0, 1.0, tal[0], tal[1]],
            ("scale", 1) => [tal[0], 0.0, 0.0, tal[0], 0.0, 0.0],
            ("scale", 2) => [tal[0], 0.0, 0.0, tal[1], 0.0, 0.0],
            ("rotate", 1) => { let (s, c) = tal[0].to_radians().sin_cos(); [c, s, -s, c, 0.0, 0.0] }
            _ => return None,
        };
        m = mul(m, f);
        rest = rest[s + 1..].trim_start_matches([' ', ',']);
    }
    Some(m)
}
#[test] fn transform_prov() {
    for t in ["matrix(0.5 0.1 -0.1 0.5 10 20)", "translate(3 4) translate(1.5 -2) rotate(30) scale(2 1.5)", "translate(7)", "scale(2)", "translate(1,2) rotate(-12.5)"] {
        let s: svgtypes::Transform = t.parse().unwrap(); let a = las_transform(t).unwrap();
        for (x, y) in a.iter().zip([s.a, s.b, s.c, s.d, s.e, s.f]) { assert!((x - y as f32).abs() < 1e-4, "{t}: {a:?}"); }
    }
    assert!(las_transform("skew(3)").is_none());
    let (d, f) = dela("a<!--del-->b<defs/><!--lager-->c<!--del--><linearGradient/>"); assert_eq!(d, vec!["a", "b<defs/>", "c", "<linearGradient/>"]); assert_eq!(f, vec![false, true, false, true]);
}

/// skalan i en matris (för toleransen när en del styckas)
pub fn skala_av(m: &[f32; 6]) -> f32 { (m[0] * m[3] - m[1] * m[2]).abs().sqrt().max(1e-4) }
/// en posts nyckel: delens egen nyckel och skalans steg (en del styckas om när den blivit dubbelt så stor eller liten)
pub fn post_nyckel(bas: u64, mat: &[f32; 6]) -> u64 { snabb_hash(&(skala_av(mat).log2().floor() as i32 + 64 * crate::bild::pixsteg()).to_le_bytes(), bas) /* floor som i ritning: med round återanvändes en liten figur förstorad nästan tre gånger när man zoomade in */ }
/// finns delen redan i grafikkortet? (bild.rs: då behövs ingen text för den)
pub fn har(nyckel: u64) -> bool { gl().delnat.contains_key(&nyckel) }
/// gradienternas uppsättning (en del med gradient beror på färgtabellens rader)
pub fn id_hash() -> u64 { if crate::bild::nast() { gl().inre[crate::bild::nast_sida()].id_hash } else { gl().id_hash } }
/// den gemensamma (sidan och provet använder samma)
pub fn global() -> &'static mut Gl { gl() }
/// snabb hash för bild.rs
pub fn hash_bytes(b: &[u8], fro: u64) -> u64 { snabb_hash(b, fro) }
/// en del med en enda rot som har en transform: matrisen och texten utan transformen (bild.rs, figurernas delar)
pub fn dela_transform(d: &str) -> Option<([f32; 6], String)> { egen_transform(d).map(|(m, (a, b))| (m, format!("{a}{b}"))) }

/// a · b (matriser a b c d e f som i SVG)
fn mul6(a: &[f32; 6], b: &[f32; 6]) -> [f32; 6] { [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]] }

impl Gl {
    /// Prov (nativt): bildrutans ritlista som SVG – varje triangel med sin färg, efter delens matris, som grafikkortet
    /// ritar den. Jämförs med SVG-vägens bild av samma läge (webgl_prov GLBILD).
    #[cfg(not(target_arch = "wasm32"))]
    /// prov: scenen som SVG (en `<path>` per triangel – stor, bara för att titta; proven använder `som_bild`)
    pub fn som_svg(&self, w: f32, h: f32) -> String {
        use std::fmt::Write;
        let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" shape-rendering="crispEdges"><rect width="{w}" height="{h}" fill="#fff"/>"##);
        self.for_varje_triangel(|[p0, p1, p2], [r, g, b, a]| {
            let _ = write!(s, r#"<path d="M{:.2} {:.2}L{:.2} {:.2}L{:.2} {:.2}Z" fill="rgb({},{},{})" fill-opacity="{:.3}"/>"#, p0.0, p0.1, p1.0, p1.1, p2.0, p2.1, (r / a * 255.0).round().min(255.0), (g / a * 255.0).round().min(255.0), (b / a * 255.0).round().min(255.0), a);
        });
        s.push_str("</svg>"); s
    }
    #[cfg(not(target_arch = "wasm32"))]
    /// prov: scenen rastrerad direkt, `ut_b` punkter bred, RGBA. Samma som rsvg ger för `som_svg` (crispEdges: en punkt
    /// hör till triangeln om dess mitt gör det; färgen avrundad som i SVG-texten), men ~100 gånger snabbare – ingen 40 MB text att tolka
    pub fn som_bild(&self, w: f32, h: f32, ut_b: u32) -> (u32, u32, Vec<u8>) {
        let k = ut_b as f32 / w; let ut_h = (h * k).round() as u32;
        let mut px = vec![1.0f32; (ut_b * ut_h * 3) as usize];
        self.for_varje_triangel(|hp, [r, g, b, a]| {
            let q = hp.map(|(x, y)| (x * k, y * k));
            let kant = |a: (f32, f32), b: (f32, f32), x: f32, y: f32| (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0);
            let yta = kant(q[0], q[1], q[2].0, q[2].1); if yta.abs() < 1e-9 { return; }
            let (x0, x1) = (q.iter().map(|p| p.0).fold(f32::MAX, f32::min), q.iter().map(|p| p.0).fold(f32::MIN, f32::max));
            let (y0, y1) = (q.iter().map(|p| p.1).fold(f32::MAX, f32::min), q.iter().map(|p| p.1).fold(f32::MIN, f32::max));
            let (bx0, bx1) = ((x0 - 0.5).ceil().max(0.0) as i64, ((x1 - 0.5).floor() as i64).min(ut_b as i64 - 1));
            let (by0, by1) = ((y0 - 0.5).ceil().max(0.0) as i64, ((y1 - 0.5).floor() as i64).min(ut_h as i64 - 1));
            let a = (a * 1000.0).round() / 1000.0; if a <= 0.0 { return; }
            let ra = |c: f32| (c / a * 255.0).round().min(255.0) / 255.0; let (r, g, b) = (ra(r), ra(g), ra(b));
            for y in by0..=by1 { for x in bx0..=bx1 {
                let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                let (e0, e1, e2) = (kant(q[0], q[1], cx, cy), kant(q[1], q[2], cx, cy), kant(q[2], q[0], cx, cy));
                let inne = if yta > 0.0 { e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0 } else { e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0 };
                if !inne { continue; }
                let i = ((y as u32 * ut_b + x as u32) * 3) as usize;
                px[i] = r * a + px[i] * (1.0 - a); px[i + 1] = g * a + px[i + 1] * (1.0 - a); px[i + 2] = b * a + px[i + 2] * (1.0 - a);
            } }
        });
        let mut ut = Vec::with_capacity((ut_b * ut_h * 4) as usize);
        for c in px.chunks_exact(3) { ut.extend(c.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)); ut.push(255); }
        (ut_b, ut_h, ut)
    }
    #[cfg(not(target_arch = "wasm32"))]
    /// prov: varje triangel i scenen – tre hörn i skärmens punkter och färgen (rgba, förmultiplicerad), efter samma regler
    /// som grafikkortet: fast färg eller ur gradienttabellen vid triangelns mitt
    fn for_varje_triangel(&self, mut f: impl FnMut([(f32, f32); 3], [f32; 4])) {
        let per_id: std::collections::HashMap<u32, &DelNat> = self.delnat.values().map(|v| (v.0.id, &v.0)).collect();
        let rader = (self.tabell.len() / 1024).max(1);
        for d in self.rita.chunks_exact(7) {
            let Some(del) = per_id.get(&(d[0] as u32)) else { continue };
            let m = [d[1], d[2], d[3], d[4], d[5], d[6]];
            for t in del.horn.chunks_exact(15) {
                let v = [&t[0..5], &t[5..10], &t[10..15]];
                let p = |x: &[u32]| { let (x, y) = (f32::from_bits(x[0]), f32::from_bits(x[1])); (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]) };
                let c = v[0][2]; let fa = |k: u32| ((c >> (8 * k)) & 0xff) as f32 / 255.0;
                let gz = (v[0][4] & 0xffff) as u16 as i16 as f32;
                // färgen: fast, eller ur gradienttabellen vid triangelns mitt
                let (r, g, b, a) = if gz > -1.5 && gz < -0.5 { (fa(0), fa(1), fa(2), fa(3)) } else {
                    let uv = |x: &[u32]| (half(x[3] as u16), half((x[3] >> 16) as u16));
                    let (u, vv) = { let q: Vec<(f32, f32)> = v.iter().map(|x| uv(x)).collect(); ((q[0].0 + q[1].0 + q[2].0) / 3.0, (q[0].1 + q[1].1 + q[2].1) / 3.0) };
                    let sv = if gz >= 0.0 { u } else { (u * u + vv * vv).sqrt() }; let rad = if gz >= 0.0 { gz } else { -gz - 2.0 } as usize;
                    let i = (rad.min(rader - 1) * 256 + (sv.clamp(0.0, 1.0) * 255.0) as usize) * 4;
                    let t = |k: usize| self.tabell.get(i + k).copied().unwrap_or(0) as f32 / 255.0;
                    let va = fa(3); (t(0) * va, t(1) * va, t(2) * va, t(3) * va)
                };
                if a < 0.002 { continue; }
                f([p(v[0]), p(v[1]), p(v[2])], [r, g, b, a]);
            }
        }
    }
}
fn half(h: u16) -> f32 { let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 }; let e = ((h >> 10) & 0x1f) as i32; let m = (h & 0x3ff) as f32; s * if e == 0 { m / 1024.0 * 2f32.powi(-14) } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) } }

/// prov (nativt, HAND): en händelse i grafikkortets lager, med bildnummer
fn hand(n: u32, vad: &str) { #[cfg(not(target_arch = "wasm32"))] if std::env::var("HAND").is_ok() { println!("  händelse {:6.2} s (bild {n}): {vad}", n as f64 / 144.0); } #[cfg(target_arch = "wasm32")] { let _ = (n, vad); } }
