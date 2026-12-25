//! Spelet: världen + regi + kamera + bild. Används av webbläsaren (WebAssembly) och av körningar i terminalen.
pub mod bild;
pub mod redigera;
pub mod bedom;
pub mod scen;
pub mod webgl;
pub mod regi;
pub mod rigg;
pub mod docka;
pub mod dockscen;
pub mod dop;
pub mod hand;
pub mod v3;
pub mod verb;
pub mod varld;
pub mod effekt; pub mod referens;
pub mod blick;
pub mod utseende;
pub mod plats;
pub mod pensel;
pub mod forankrat;
pub mod manus;
#[cfg(not(target_arch = "wasm32"))]
pub mod las;
#[cfg(not(target_arch = "wasm32"))]
pub mod bokprotokoll;
#[path = "../design/recept.rs"] pub mod recept;
#[path = "../design/region.rs"] pub mod region;
/// KLAD:s målade egyptiska hus (gen/klad_bak.rs), packade drag → SVG-symboler "kegyhus0..3"
pub const KLAD_EGYPTEN: &[u8] = include_bytes!("../lib/klad_egypten.bin");
/// detaljnivåer av KLAD-motiven, en per oktav av bredden på skärmen (gen/lod.rs, bevisade mot originalet): k{namn}{variant}o{oktav}
pub const KLAD_LOD: &[u8] = include_bytes!("../lib/klad_lod.bin");
#[path = "../design/kontroller.rs"] pub mod kontroller;
#[path = "../design/namnbyten.rs"] pub mod namnbyten;
#[path = "../design/nivaer.rs"] pub mod nivaer;
#[path = "../design/stilar.rs"] pub mod stilar;
#[path = "../design/katalog.rs"] pub mod katalog;
#[path = "../design/banor.rs"] pub mod banor;
#[path = "../design/matprov.rs"] pub mod matprov_tabell;
pub mod matprov;
pub mod gen { pub mod manus; pub mod rollista; pub mod miljo; pub mod nivaer; pub mod karta; pub mod textsaker; pub mod egennamn; pub mod macula_subjekt; pub mod gt_i_nt; pub mod handelser; pub mod dockor; pub mod dockscener; }
pub mod karta;

use bild::{Bubbla, Textruta};
use regi::*;
use rigg::Klipp;
use v3::*;
use varld::*;

/// `vem = None`: en röst utan kropp (Gud, rösten från himlen, Skriften) – ingen mun talar, bubblan har ingen svans
pub struct BubblaTillstand { pub vem: Option<usize>, pub text: String, pub visat: f32, pub lage: (f32, f32), pub mork: bool, pub himmel: bool, pub ny: bool, pub rop: bool }

pub struct Spel {
    /// läsfart: 1 i spelet; proven kör texten fortare (personerna går ändå i fysikens tid)
    pub lasfart: f32,
    /// uppläsningen: (kapitel, vers, hur långt in i versen 0–1). Då styr ljudet vilken vers som visas och hur mycket av texten; None: som vanligt
    pub ljud: Option<(u32, u32, f32)>, ruta_visat: usize,
    /// bokens id (MRK, GEN …): rubriken och reglerna tar den härifrån, inte från en konstant
    pub bok: String,
    pub takter: Vec<Takt>, pub k: usize, pub tt: f32,
    pub v: Varld, pub r: Rollista, pub kam: Kamera,
    pub ko: Vec<H>, pub vanta: f32, pub ombord_vantar: Vec<(usize, usize, usize)>, pub ombord_tid: f32,
    pub seg: usize, pub seg_t: f32, pub ruta: String, pub bubblor: Vec<BubblaTillstand>,
    pub klar_t: f32, pub spelar: bool, pub tona: f32, pub byte: Option<Plats>,
    /// användarens zoom (1 = regins val; mindre = närmare)
    /// vem repliken riktas till (figuren, eller Gud), och den som talade före den här (src/blick.rs)
    pub tilltal: (Option<usize>, bool), pub forra_talare: Option<usize>,
    /// den som just nu går för tangenterna
    pub styrd: usize,
    pub zoom: f32,
    /// dit hjulet eller nypet vill: zoomen glider dit på en tiondels sekund
    pub zoom_mal: Option<f32>,
    /// kamerans valda avstånd: hålls kvar så länge regins nya val bara skiljer lite (ingen zoom in och ut för varje replik)
    pub kam_d: f32,
    /// kameran glider i x / z (eftersläpning): börjar när målet är en bit bort, slutar först när den är framme
    pub kam_glider: [bool; 2],
    pub ko_vantat: f32,
    /// kamerans mål och de i fokus (för felsökning och kontroller)
    pub kam_mal: V3, pub i_fokus: Vec<usize>,
    pub valt: usize, pub slappt: bool, pub rattelser: Vec<String>, pub serie: Vec<Option<String>>, pub ut: String, pub mun_t: f32,
    pub forsta_bild: bool,
    /// steg kvar att vänta i svart på den nya platsens former
    pub varma: u32,
    /// sekunder kvar som kameran följer den figur spelaren styr; E-tangentens förra läge
    pub styr_t: f32, pub e_nere: bool,
    /// en bana (övning, senare spelbara stunder): ingen text, en egen figur som spelaren styr
    pub bana: bool,
    /// musens hårkors i bildens koordinater, och föremålet man siktar på; Z-tangentens förra läge
    pub sikte: Option<(f32, f32)>, pub siktat: Option<usize>, pub z_nere: bool,
    /// spelbara stunder (design/nivaer.rs): på i webbläsaren, av i proven; den som pågår och den som väntar på platsbytet
    pub nivaer_pa: bool, pub niva: Option<Niva>, pub niva_vantar: Option<usize>,
    /// nivåredigeraren (src/redigera.rs): på/av, det valda, om det dras, lägen att ångra till
    pub red: bool, pub red_val: Option<redigera::RObj>, pub red_drar: bool, pub red_angra: Vec<redigera::RLage>, pub red_forslag: Vec<(String, String)>, /** personerna som en bana ur text satt ut (FOLK-rader) */ pub bana_folk: Vec<usize>,
    /// förlåtande hopp (Celeste): ett hopp tryckt strax före landningen sparas (buffert), och man kan hoppa en kort stund efter en kant (coyote time)
    pub hopp_buffert: f32, pub coyote: f32, pub hopp_nere: bool, pub hopp_haller: bool, pub forra_tangenter: u32, pub senast: [f32; 2], pub kam_skjut: V3,
}

pub const DT: f32 = 1.0 / 60.0;

impl Spel {
    /// hela boken (src/gen/manus.rs)
    pub fn ny(w: f32, h: f32) -> Spel { Spel::med_takter(w, h, takter()) }
    /// ett avsnitt, t.ex. (4, 35)..=(5, 20)
    pub fn avsnitt(w: f32, h: f32, fran: (u32, u32), till: (u32, u32)) -> Spel {
        let t: Vec<Takt> = takter_ur(crate::gen::manus::TAKTER.iter().filter(|(k, v, _)| (*k, *v) >= fran && (*k, *v) <= till).map(|(k, v, d)| (*k, *v, d.iter().map(|x| (x.0.to_string(), x.1.to_string(), x.2.to_string())).collect())));
        Spel::med_takter(w, h, t)
    }
    /// ett avsnitt ur valfri bok, läst ur bibeltexten vid körning (ingen omkompilering)
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ur_bok(w: f32, h: f32, bok: &str, fran: (u32, u32), till: (u32, u32)) -> Result<Spel, String> {
        let mut s = Spel::med_takter(w, h, las::takter(bok, fran, till)?); s.bok = bok.to_string(); s.satt_skyltar(s.k); Ok(s)
    }
    pub fn takter_ur_manus(bok: &str, text: &str) -> Vec<Takt> { let reserv = plats::ur_namn(plats::bokplats::for_bok(bok)); regi::regional(bok, regi::takter_ur_plan(bok, manus::las(text).into_iter(), true, reserv, &manus::las_plan(text))) }
    /// en hel bok ur manus som data (src/manus.rs) – så laddar webbläsaren vilken bok som helst
    pub fn ur_manus(w: f32, h: f32, bok: &str, text: &str) -> Option<Spel> {
        let t = Spel::takter_ur_manus(bok, text); if t.is_empty() { return None; }
        let mut s = Spel::med_takter(w, h, t); s.bok = bok.to_string(); s.satt_skyltar(s.k); Some(s)
    }
    pub fn med_takter(w: f32, h: f32, takter: Vec<Takt>) -> Spel {
        let p = match takter[0].handlingar.first() { Some(H::Plats(p)) => *p, _ => Plats::Strand };
        let mut v = Varld::ny(p, "plats");
        let r = bygg_scen(&mut v, &takter, 0, p);
        v.forbered();
        let n = takter.len();
        let mut s = Spel { lasfart: 1.0, ljud: None, ruta_visat: usize::MAX, bok: gen::manus::BOK.to_string(), takter, k: 0, tt: 0.0, v, r, kam: Kamera::ny(w, h), ko: vec![], vanta: 0.0, ombord_vantar: vec![], ombord_tid: 0.0, seg: 0, seg_t: 0.0, ruta: String::new(), bubblor: vec![],
            klar_t: 0.0, varma: 0, spelar: false, tona: 0.0, byte: None, valt: usize::MAX, slappt: false, styrd: usize::MAX, tilltal: (None, false), forra_talare: None, zoom: 1.0, zoom_mal: None, kam_d: 0.0, kam_glider: [false; 2], ko_vantat: 0.0, kam_mal: V3::default(), i_fokus: vec![], rattelser: vec![], serie: vec![None; n], ut: String::new(), mun_t: 0.0, forsta_bild: true, styr_t: 0.0, e_nere: false, bana: false, sikte: None, siktat: None, z_nere: false, nivaer_pa: false, niva: None, niva_vantar: None, red: false, red_val: None, red_drar: false, red_angra: vec![], red_forslag: vec![], bana_folk: vec![], hopp_buffert: 0.0, coyote: 0.0, hopp_nere: false, hopp_haller: false, forra_tangenter: 0, senast: [0.0; 2], kam_skjut: V3::default() };
        s.starta(0);
        s
    }
    /// Övningsbanan: en väg i dagsljus, en figur att styra ("Du") och lösa saker att ta upp. Ingen text, inget manus.
    /// Samma värld, fysik och kamera som berättelsen – bara utan regi.
    pub fn ny_bana(w: f32, h: f32) -> Spel {
        let t = Takt { kap: 1, vers: 1, delar: vec![], handlingar: vec![], med: Some(vec![]), skyltar: vec![], saker: vec![], namn: vec![], kvall: Some(0.0), plats_kvitto: None, subjekt: (0, 0, 0), subjekt_pd: (0, 0), objekt_t: 0, regel_subjekt: 0, doda_utan_offer: 0, subjekt_arvt: 0, syftar_anv: vec![], subjekt_m: 0, relativ_bort: 0, subjekt_byten: vec![], tid_kvitto: 'R', hand: None };
        let mut s = Spel::med_takter(w, h, vec![t]);
        let typ = crate::plats::PLATSER.iter().position(|p| p.namn == "väg").unwrap_or(0) as u8;
        s.v = Varld::ny(Plats::Typ(typ), "bana");
        s.r = bygg_scen(&mut s.v, &s.takter, 0, Plats::Typ(typ));
        let ut = utseende::utseende_ur("man, kort skägg, blå tunika, brun mantel, barhuvad", "Du").unwrap_or_else(|| s.v.aktorer.first().map(|a| a.ut.clone()).expect("utseende"));
        let du = s.v.ny_aktor("Du", Slag::Person, ut, v3(0.0, 0.0, -2.0));
        for (i, sort) in ["sten", "kruka", "korg", "bröd", "sten", "kruka", "sten", "korg"].iter().enumerate() {
            let x = -9.0 + i as f32 * 2.7; let z = if i % 2 == 0 { -1.0 } else { -4.5 };
            s.v.foremal.push((v3(x, 0.0, z), sort, None));
        }
        s.v.forbered();
        s.byte = None; s.ko.clear(); s.bana = true; s.zoom = 1.7; s.valt = du; s.styr_t = 2.5; s.forsta_bild = true;
        s
    }
    /// Övningsbanans andra del: klättra upp på taket (samma klätterbygge som Markus 2:4), i staden, utan text
    pub fn ny_klatterbana(w: f32, h: f32) -> Spel {
        let t = Takt { kap: 2, vers: 1, delar: vec![], handlingar: vec![], med: Some(vec![]), skyltar: vec![], saker: vec![], namn: vec![], kvall: Some(0.0), plats_kvitto: None, subjekt: (0, 0, 0), subjekt_pd: (0, 0), objekt_t: 0, regel_subjekt: 0, doda_utan_offer: 0, subjekt_arvt: 0, syftar_anv: vec![], subjekt_m: 0, relativ_bort: 0, subjekt_byten: vec![], tid_kvitto: 'R', hand: None };
        let mut s = Spel::med_takter(w, h, vec![t]);
        let typ = crate::plats::PLATSER.iter().position(|p| p.namn == "stad").unwrap_or(0) as u8;
        s.v = Varld::ny(Plats::Typ(typ), "klatterbana");
        s.r = bygg_scen(&mut s.v, &s.takter, 0, Plats::Typ(typ));
        s.v.forbered();
        s.byte = None; s.ko.clear(); s.bana = true; s.forsta_bild = true;
        if let Some(m) = nivaer::MALLAR.iter().position(|m| m.bygge) { s.bygg_niva(m); }
        s
    }
    pub fn rubrik(&self) -> String { if let Some(d) = &self.v.dockscen { return docka::SCENER[d.nr].titel.into(); } if self.bana { return if self.niva.is_some() { "Övningsbana: klättra upp på taket".into() } else { "Övningsbana".into() }; } let t = &self.takter[self.k]; format!("{} {}:{}", bokens_namn(&self.bok), t.kap, t.vers) }

    pub fn starta(&mut self, k: usize) {
        self.k = k; self.tt = 0.0; self.seg = 0; self.seg_t = 0.0; self.klar_t = 0.0; self.vanta = 0.0;
        self.bubblor.clear(); self.ruta.clear(); self.ruta_visat = usize::MAX;
        // 1 Mos 1:3–5: "varde ljus", och det blir ljust i samma scen (förut låg natten kvar); afton i 1:5
        if self.bok == "GEN" && self.takter[k].kap == 1 { match self.takter[k].vers { 3 | 4 => self.v.kvall_mal = Some(0.0), 5 => self.v.kvall_mal = Some(0.7), _ => {} } }
        self.avsluta_niva();
        self.niva_vantar = if self.nivaer_pa && !self.bana { self.niva_for_takt(k) } else { None }; if self.ljud.is_some() { self.niva_vantar = None; }
        let mut ko = self.takter[k].handlingar.clone();
        // regissören skriver H::Plats bara vid en ny scen – även samma platstyp i en ny ort (Cesarea → Jerusalem) är en ny scen
        if let Some(H::Plats(p)) = ko.first().cloned() { ko.remove(0); if p != self.v.plats || k > 0 || self.v.tid > 0.0 { self.byte = Some(p); } }
        // tillfälliga rörelser släpps vid ny takt
        for a in &mut self.v.aktorer { if matches!(a.over, Some(Klipp::Vacka | Klipp::Skrika | Klipp::Befalla | Klipp::Ge | Klipp::Ta | Klipp::Rora | Klipp::Peka)) { a.over = None; } a.talar = false; a.mun = 7; }
        // regins "vänder sig" gäller versen den står i; manusets gäller tills något annat sägs
        if self.v.generellt && !self.v.hand { for a in &mut self.v.aktorer { a.titta = None; } } self.tilltal = (None, false); if self.byte.is_some() { self.forra_talare = None; }
        self.ko = ko;
        self.satt_skyltar(k);
        self.satt_saker(k);
        self.satt_led(k, false);
    }
    /// Släktled (2026-12-15: "de är uppräknade så de bör vara animerade"; Matt 1 hade alla förfäder i bild samtidigt,
    /// 2 800 delar och 48 bilder/s): i en släktled står bara
    /// de som nämns i versen och i versen före kvar. Den äldre generationen går ut åt vänster och göms när den lämnat
    /// bilden; de som nämns kommer fram till mitten, i den ordning texten nämner dem.
    fn satt_led(&mut self, k: usize, direkt: bool) {
        if self.bana || k >= self.takter.len() { return; }
        let s0 = (0..=k).rev().find(|&j| matches!(self.takter[j].handlingar.first(), Some(H::Plats(_)))).unwrap_or(0);
        let personer: Vec<Roll> = regi::scenens_roller(&self.takter, s0).into_iter().filter(|r| matches!(r.info().slag, gen::rollista::RollSlag::Person)).collect();
        // en släktled känns igen på texten, inte på antalet: "födde" eller "son till" minst fyra gånger i scenen (Matt 1,
        // Luk 3, 1 Mos 5, 1 Krön 1–9). En vanlig scen med många personer, som alla är där, rörs inte.
        let led_ord: usize = (s0..self.takter.len()).take_while(|&j| j == s0 || !matches!(self.takter[j].handlingar.first(), Some(H::Plats(_)))).flat_map(|j| self.takter[j].delar.iter().filter(|d| !d.tal).map(|d| { let l = d.text.to_lowercase(); l.matches("födde").count() + l.matches("son till").count() })).sum();
        if led_ord < 4 || personer.len() < 3 { return; }
        // de som texten nämner i versen (samma regler som för scenen, men bara för en takt) – inte planens lista, som tar
        // med fler än versen nämner; nämner versen ingen som har en roll står de förra kvar
        let namnda = |j: usize| -> Vec<Roll> { regi::scenens_roller(&self.takter[j..=j], 0).into_iter().filter(|r| personer.contains(r)).collect() };
        let nu = namnda(k);
        // bandet: alla som nämnts hittills i scenen, i textens ordning (vid ombygge mitt i scenen: från scenens början)
        for j in if direkt { s0..=k } else { k..=k } { for r in namnda(j) { let n = r.info().namn.to_string(); if !self.v.led_namn.contains(&n) { self.v.led_namn.push(n); } } }
        if nu.is_empty() && !direkt { return; }
        let mut kvar: Vec<Roll> = vec![];
        if k > s0 { for r in namnda(k - 1) { if !kvar.contains(&r) { kvar.push(r); } } }
        for r in &nu { if !kvar.contains(r) { kvar.push(*r); } }
        let synliga: Vec<f32> = self.v.aktorer.iter().filter(|a| a.synlig).map(|a| a.pos.x).collect();
        let mitt = if synliga.is_empty() { 0.0 } else { synliga.iter().sum::<f32>() / synliga.len() as f32 };
        let mut plats = 0usize;
        for r in &personer {
            let med = kvar.contains(r);
            for a in self.roller(*r) {
                let ak = &mut self.v.aktorer[a];
                if med {
                    let x = mitt - (kvar.len() as f32 - 1.0) * 0.9 + plats as f32 * 1.8;
                    ak.synlig = true; ak.mal = Mal::Punkt(v3(x, 0.0, if plats % 2 == 0 { 0.0 } else { -0.8 })); ak.framme = false;
                    self.v.led_ut.retain(|(i, _)| *i != a);
                } else if direkt { ak.synlig = false; ak.mal = Mal::Ingen;
                } else if ak.synlig && !self.v.led_ut.iter().any(|(i, _)| *i == a) {
                    ak.mal = Mal::Riktning(v3(-1.0, 0.0, 0.05)); ak.over = None; ak.framme = false;
                    self.v.led_ut.push((a, mitt - 14.0));
                }
            }
            if med { plats += 1; }
        }
    }
    /// Föremålen texten nämner vid takt `k` (Takt::saker) ställs ut nära dem som är i bild och står kvar resten av scenen;
    /// samma sort läggs bara till upp till det största antalet texten nämnt. Platsen ur sortens och ordningens frö.
    fn satt_saker(&mut self, k: usize) { self.satt_saker_(k);
        // ingen står i elden eller altaret (hans fil, 2026-12-22): det som brinner flyttas dit det är fritt
        let folk: Vec<V3> = self.v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person).map(|a| a.pos).collect();
        for t in self.v.textsaker.iter_mut().filter(|t| matches!(t.0, "eld" | "altare" | "ugn")) { let r = if t.0 == "eld" { 1.5 } else { 2.0 }; let x0 = t.1;
            for i in 0..24 { let x = x0 + ((i + 1) / 2) as f32 * 0.7 * if i % 2 == 0 { 1.0 } else { -1.0 }; if folk.iter().all(|p| (p.x - x).abs() > r || (p.z - t.2).abs() > 3.0) { t.1 = x; break; } } }
    }
    /// säger berättaren i versen att någon går, kommer, springer …? Bara då går folk (hans ord 2026-12-22: "de får gå men det ska vara med i manuset")
    fn gang_i_texten(&self) -> bool {
        const ORD: &[&str] = &["gick", "går", "gå", "kom", "kommer", "sprang", "springer", "skyndade", "närmade", "vandrade", "drog", "steg", "sprungit", "gått", "kommit", "återvände", "vände", "flydde", "förde", "ledde", "följde", "trädde", "rusade", "begav", "reste", "hämtade", "mötes", "möta"];
        self.takter.get(self.k).map_or(false, |t| t.delar.iter().filter(|d| !d.tal).any(|d| d.text.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|o| ORD.contains(&o))))
    }
    fn satt_saker_(&mut self, k: usize) {
        // aldrig på öppet vatten (sjön): där flyter de; platsen kan vara fel i planen (Mark 6:39 "i det gröna gräset" står på sjön)
        self.v.utan_batar = !self.bana && matches!(self.bok.as_str(), "GEN" | "EXO"); // också på öppet vatten: bara arken (1 Mos 7:17)
        if self.bana || self.v.plats == varld::Plats::Sjo { return; }
        let Some(t) = self.takter.get(k) else { return };
        self.v.generellt = !self.bana && !self.bok.is_empty() && !regi::evangelium(&self.bok);  if !self.v.skeppstext { self.v.skeppstext = self.takter.iter().enumerate().skip(k).take_while(|(j, t)| *j == k || !matches!(t.handlingar.first(), Some(H::Plats(_)))).any(|(_, t)| t.delar.iter().any(|d| d.text.to_lowercase().contains("skepp"))); }
        if t.delar.iter().any(|d| { let x = d.text.to_lowercase(); ["offrade", "brännoffer", "offereld"].iter().any(|o| x.contains(o)) }) { self.v.fx.offer = true; }
        let synliga: Vec<f32> = self.v.aktorer.iter().filter(|a| a.synlig).map(|a| a.pos.x).collect();
        let mitt = if synliga.is_empty() { 0.0 } else { synliga.iter().sum::<f32>() / synliga.len() as f32 };
        for (sort, n) in t.saker.clone() {
            let Some(st) = gen::textsaker::TEXTSAKER.iter().flat_map(|x| x.1.iter()).find(|s| **s == sort).copied() else { continue };
            let har = self.v.textsaker.iter().filter(|x| x.0 == st).count() as u32;
            for i in har..n {
                let mut s = Slump::ny(&format!("{st}{i}"));
                let x = { let d = s.mellan(3.0, 11.0); if s.mellan(0.0, 1.0) < 0.5 { -d } else { d } };
                // nära, bland och framför dem som är i bild: längre bak börjar vattnet på en strand
                self.v.textsaker.push((st, mitt + x, s.mellan(-5.5, -1.5), s.mellan(0.9, 1.1)));
            }
        }
    }
    /// Namnskyltarna för roller som byter namn i boken (design/namnbyten.rs), vid takt `k`: namnet texten använder i den
    /// senaste versen som nämner personen (Jakob heter Jakob långt efter 1 Mos 32), i namnbytesversen det nya namnet. Det
    /// gamla namnet står inom parentes i scenen där bytet skedde (minst tre verser). Räknas ur texten varje gång – samma
    /// skylt oavsett om man spelat dit eller hoppat. Byts skylten startar animationen; i namnbytesversen med ljusring.
    fn satt_skyltar(&mut self, k: usize) {
        let rader: Vec<&namnbyten::Namnbyte> = namnbyten::i_bok(&self.bok).collect();
        if rader.is_empty() || self.bana {
            self.v.skyltar.clear();
            // breven kallar dem bara Jakob (Jak 1:1) och Markus (1 Pet 5:13); rollerna har längre namn för att vara rätt person
            for (bok, roll, visa) in [("JAS", "Jakob Herrens bror", "Jakob"), ("1PE", "Johannes Markus", "Markus"),
                ("2JN", "Johannes", "Den äldste"), ("3JN", "Johannes", "Den äldste"), ("3JN", "Demetrius i brevet", "Demetrius"), ("JUD", "Judas Jakobs bror", "Judas")] {
                if self.bok == bok && !self.bana { self.v.skyltar.insert(roll.into(), varld::Skylt { visa: visa.into(), byt_t: -100.0, ..Default::default() }); }
            }
            return;
        }
        // bara bokens roller (spelet skapas med standardboken och får sin bok efteråt)
        self.v.skyltar.retain(|r, _| rader.iter().any(|x| x.roll == r));
        let namnbyte_i = |j: usize, roll: &str| rader.iter().find(|r| r.roll == roll && (r.kap, r.vers) == (self.takter[j].kap, self.takter[j].vers)).copied();
        let mut roller: Vec<&str> = rader.iter().map(|r| r.roll).collect(); roller.dedup();
        for roll in roller {
            // senaste versen som nämner personen (eller ett namnbyte), bakåt från k
            let mut visa: Option<String> = None;
            for j in (0..=k).rev() {
                if let Some(r) = namnbyte_i(j, roll) { visa = Some(r.till.to_string()); break; }
                // namnet texten använder om personen i versen (räknat när manus gjordes: las::plan)
                if let Some((_, n)) = self.takter[j].skyltar.iter().find(|x| x.0 == roll) { visa = Some(n.clone()); break; }
            }
            // ingen vers ännu: före bokens första namnbyte det gamla namnet, annars rollens
            let forsta = rader.iter().filter(|r| r.roll == roll).min_by_key(|r| (r.kap, r.vers));
            let visa = visa.unwrap_or_else(|| forsta.map(|r| if (self.takter[k].kap, self.takter[k].vers) < (r.kap, r.vers) { r.fran } else { roll }).unwrap_or(roll).to_string());
            // det gamla namnet inom parentes: senaste namnbytet före eller i takten, i samma scen eller högst två takter sedan
            let tillagg = (0..=k).rev().find_map(|j| namnbyte_i(j, roll).map(|r| (j, r))).and_then(|(j, r)| {
                let samma_scen = !self.takter[j + 1..=k].iter().any(|t| matches!(t.handlingar.first(), Some(H::Plats(_))));
                (visa == r.till && (samma_scen || k - j < 3)).then(|| r.fran.to_string())
            });
            let ceremoni = namnbyte_i(k, roll);
            let forra = self.v.skyltar.get(roll).map(|s| s.visa.clone());
            let ny = match (forra, ceremoni) {
                // namnbytet: alltid med animation och ljusring, även när man hoppat direkt hit
                (_, Some(r)) => Skylt { visa, tillagg, forra: Some(r.fran.to_string()), byt_t: self.v.tid, ring: true },
                (Some(f), None) if f != visa => Skylt { visa, tillagg, forra: Some(f), byt_t: self.v.tid, ring: false },
                (_, None) => { let gammal = self.v.skyltar.get(roll).cloned().unwrap_or_default(); Skylt { visa, tillagg, ..gammal } }
            };
            self.v.skyltar.insert(roll.to_string(), ny);
        }
    }
    /// en del av versen börjar: repliken får sin bubbla, berättelsen läggs i rutan
    fn borja_del(&mut self, delar: &[regi::Del], seg: usize) {
        let d = &delar[seg];
                if d.tal {
                    let mut vem = self.rost_aktor(&d.vem);
                    if vem.is_none() && !regi::bara_rost(&d.vem, self.takter[self.k].kap, self.takter[self.k].vers) { if let Some(&a) = self.roller(rost(&d.vem)).first() { if self.v.aktorer[a].slag == Slag::Person { self.v.aktorer[a].synlig = true; vem = Some(a); } } }
                    let slag = Roll::ur_namn(&d.vem).map(|r| r.info().slag);
                    self.bubblor.push(BubblaTillstand { vem, text: d.text.clone(), visat: 0.0, lage: (0.0, 0.0), mork: slag == Some(regi::RollSlag::Ande), himmel: vem.is_none() && (d.vem == "Gud" || regi::bara_rost(&d.vem, self.takter[self.k].kap, self.takter[self.k].vers)), ny: true, rop: seg > 0 && regi::rop(&delar[seg - 1].text) && !delar[seg - 1].tal });
                    if self.v.generellt { self.tilltal = self.tilltalad(vem, &d.vem); }
                    if let Some(v) = vem { self.iscensatt(v); self.forra_talare = Some(v); if self.v.referens.oppen == 0.0 { self.v.referens.vem = Some(v); } }
                    if self.ruta.is_empty() { self.ruta = format!("[{}]", self.takter[self.k].vers); }
                } else {
                    if self.ruta.is_empty() { self.ruta = format!("[{}] {}", self.takter[self.k].vers, d.text); } else { self.ruta.push(' '); self.ruta.push_str(&d.text); }
                }
    }
    /// uppläsningen säger var den är: rätt vers i bild (nästa vers är ett vanligt steg, längre bort ett hopp)
    pub fn folj_ljudet(&mut self, nu: Option<(u32, u32, f32)>) {
        if nu.is_none() { if self.ljud.take().is_some() { self.ruta_visat = usize::MAX; self.seg_t = 0.001; if self.seg < self.takter[self.k].delar.len() && self.takter[self.k].delar[self.seg].tal && self.bubblor.is_empty() { self.seg_t = 0.0; } } return; }
        self.ljud = nu; let (kap, vers, _) = nu.unwrap(); let t = &self.takter[self.k]; if (t.kap, t.vers) == (kap, vers) { self.niva_vantar = None; return; }
        if let Some(j) = self.takter.iter().position(|t| (t.kap, t.vers) == (kap, vers)) { if j == self.k + 1 { self.starta(j); } else { self.hoppa(j); } }
    }
    /// texten i takt med rösten: orden fram till dit läsaren hunnit, i rutan och i bubblorna (munnen rör sig som vanligt)
    fn las_med_ljudet(&mut self, delar: &[regi::Del], dt: f32) {
        let Some((_, _, andel)) = self.ljud else { return }; let total: f32 = delar.iter().map(|d| ljudvikt(&d.text)).sum(); let mut kvar = andel * total;
        for (i, d) in delar.iter().enumerate() {
            if i > self.seg { break; } let v = ljudvikt(&d.text); if i < self.seg { kvar -= v; continue; } if kvar < 0.0 { break; }
            if self.seg_t == 0.0 { self.borja_del(delar, i); }
            self.seg_t += dt; let n = d.text.chars().count(); let visat = if kvar >= v { n } else { lasta_tecken(&d.text, kvar) };
            if d.tal { if let Some(b) = self.bubblor.last_mut() { b.visat = visat as f32; if let Some(a) = b.vem { self.mun_t -= dt; if self.mun_t <= 0.0 { let c = d.text.chars().nth(((kvar / v.max(1.0)) * n as f32) as usize).unwrap_or(' '); self.v.aktorer[a].mun = if kvar >= v { 7 } else { rigg::munform(c) }; self.mun_t = 0.07; } self.v.aktorer[a].talar = kvar < v; } } }
            else { let hela = self.ruta.chars().count(); self.ruta_visat = if visat >= n { usize::MAX } else { hela - n + visat }; }
            if kvar >= v { if d.tal { if let Some(a) = self.bubblor.last().and_then(|b| b.vem) { self.v.aktorer[a].talar = false; self.v.aktorer[a].mun = 7; } } self.seg += 1; self.seg_t = 0.0; kvar -= v; }
        }
        if self.seg >= delar.len() { self.klar_t += dt; }
    }
    pub fn nasta(&mut self) { if self.k + 1 < self.takter.len() { self.starta(self.k + 1); } }
    /// en takt bakåt: spelet är deterministiskt, så världen byggs om och spolas fram
    pub fn forra(&mut self) { let mal = self.k.saturating_sub(1); self.hoppa(mal); }
    /// till takt `mal`: scenen där den börjar byggs om (spelet är deterministiskt) och spolas fram till takten
    /// (spolningen går utan uppläsningen: annars väntade texten på rösten för alltid)
    pub fn hoppa(&mut self, mal: usize) { let lj = self.ljud.take(); self.hoppa_(mal); self.ljud = lj; if lj.is_some() { self.niva_vantar = None; } }
    fn hoppa_(&mut self, mal: usize) {
        let mal = mal.min(self.takter.len() - 1);
        let start = (0..=mal).rev().find(|&j| matches!(self.takter[j].handlingar.first(), Some(H::Plats(_)))).unwrap_or(0);
        let p = match self.takter[start].handlingar.first() { Some(H::Plats(p)) => *p, _ => Plats::Strand };
        self.v = Varld::ny(p, "plats");
        self.r = bygg_scen(&mut self.v, &self.takter, start, p);
        self.v.forbered();
        self.ombord_vantar.clear(); self.byte = None; self.styrd = usize::MAX; self.forsta_bild = true; self.tona = 0.0;
        // nära scenens början: spola fram (exakt samma läge som när man spelade dit); långt in i en scen: börja
        // direkt i takten med scenens roller utställda (snabbt även i webbläsaren)
        // läst för hand: alltid genom hela scenen (skeppet, ljuset, vem som gått ut hör till den), långa scener utan lästid
        if mal - start <= 8 || self.takter[start].hand.is_some() { let lf = self.lasfart; if mal - start > 8 { self.lasfart = 40.0; } self.starta(start); while self.k < mal { self.spola_takt(); } self.lasfart = lf; } else { self.starta(mal); }
    }
    /// första takten i kapitel `kap`
    pub fn kapitel(&mut self, kap: u32) { if let Some(i) = self.takter.iter().position(|t| t.kap == kap) { self.hoppa(i); } }
    /// kör färdigt den här takten utan att rita och gå till nästa
    pub fn spola_takt(&mut self) {
        let start = self.k;
        let mut n = 0;
        while self.k == start && n < 60 * 40 { self.tick(DT * 2.0, true); if self.klar() { self.nasta(); } n += 1; }
    }

    fn roller(&self, r: Roll) -> Vec<usize> { self.r.alla(r) }
    fn kan_koras(&self, h: &H) -> bool {
        if self.vanta > 0.0 || self.byte.is_some() { return false; }
        match h {
            // den som är på väg någonstans gör det först; den som sitter i båten är redan "framme"
            H::Over(r, Some(Klipp::Knaboja | Klipp::Be | Klipp::SittaMark)) => self.ko_vantat > 6.0 || self.roller(*r).iter().all(|&a| (self.v.aktorer[a].framme || self.v.aktorer[a].ombord.is_some()) && !self.ombord_vantar.iter().any(|o| o.0 == a)),
            H::Vanta(r) => self.ko_vantat > 6.0 || self.roller(*r).iter().all(|&a| self.v.aktorer[a].framme || self.v.aktorer[a].ombord.is_some()),
            // läst för hand: den som är på väg till någon rör vid, ger eller tar först när hen är framme
            H::Over(r, Some(k)) if self.takter[self.k].hand.is_some() && !matches!(k, Klipp::Tala | Klipp::BaraAxel) => self.ko_vantat > 6.0 || self.roller(*r).iter().all(|&a| self.v.aktorer[a].framme || self.v.aktorer[a].ombord.is_some() || matches!(self.v.aktorer[a].mal, Mal::Ingen | Mal::Riktning(_))),
            // man kliver ur först när båten ligger still vid stranden; båten far först när alla är ombord
            H::KlivUr(_) if !self.r.har_bat() => true,
            H::KlivUr(_) => { let b = &self.v.batar[self.r.bat]; b.mal_x.is_none() && b.fart.abs() < 0.3 }
            H::Fard(_) => self.ombord_vantar.is_empty(),
            _ => true,
        }
    }
    fn kor(&mut self, h: H) {
        match h {
            H::Plats(_) => {}
            H::KlivI(_) | H::KlivUr(_) | H::Fard(_) if !self.r.har_bat() => {}
            H::KlivI(r) => {
                let b = self.r.bat;
                for (n, a) in self.roller(r).into_iter().enumerate() {
                    if self.v.aktorer[a].ombord.is_some() { continue; }
                    // en ledig plats: förut hamnade Petrus, Jakob och Johannes på samma (Luk 5:4)
                    let mut plats = if r == Roll::Jesus { 0 } else { n + 2 };
                    while plats > 0 && plats < if self.v.batar[b].skepp > 0 { 17 } else { 11 } && { let l = self.v.bat_plats(b, plats); self.ombord_vantar.iter().any(|o| (o.1, o.2) == (b, plats)) || self.v.aktorer.iter().any(|x| x.ombord.map_or(false, |(c, q)| c == b && (q - l).plan().len() < 0.3)) } { plats += 1; }
                    let lokal = self.v.bat_plats(b, plats);
                    let bat = &self.v.batar[b];
                    let strand = if self.v.plats == Plats::Strand { v3(bat.pos.x + lokal.x, 0.0, -5.6) } else { v3(-1.4, 0.0, bat.pos.z + lokal.z) };
                    self.v.aktorer[a].mal = Mal::Punkt(strand); self.v.aktorer[a].springer = false;
                    self.ombord_vantar.push((a, b, plats));
                }
            }
            H::KlivUr(r) => {
                for (n, a) in self.roller(r).into_iter().enumerate() {
                    if self.v.aktorer[a].ombord.is_none() { continue; }
                    let p = v3(-1.0, 0.0, -0.6 + n as f32 * 0.6);
                    self.teleport(a, p);
                    let mal = if r == Roll::Jesus { v3(2.6, 0.0, 0.8) } else { v3(1.2 - n as f32 * 0.9, 0.0, -0.4 + n as f32 * 0.8) };
                    let ak = &mut self.v.aktorer[a]; ak.ombord = None; ak.mal = Mal::Punkt(mal);
                }
            }
            // ut från stranden och över sjön (kameran följer, stranden försvinner bakom kameran)
            H::Fard(dx) => { for b in std::iter::once(self.r.bat).chain(self.r.smabatar.clone()) { let p = self.v.batar[b].pos; self.v.batar[b].mal_x = Some((p.x + dx * 0.35, p.z - 48.0)); } }
            H::Storm(x) => self.v.storm_mal = x,
            // på korset: Jesus i mitten där han står, de andra en på var sida (Matt 27:38)
            H::Over(r, Some(Klipp::Korsfast)) => { let j = self.r.jesus; let m = self.v.aktorer[j].pos; let alla = self.roller(r); let ensam = alla.len() == 1; for (n, a) in alla.into_iter().enumerate() { if a != j { let s = if ensam { if self.v.aktorer[a].pos.x < m.x { -1.0 } else { 1.0 } } else if n % 2 == 0 { -1.0 } else { 1.0 }; self.teleport(a, v3(m.x + s * 3.0, 0.0, m.z - 0.4)); } let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.over = Some(Klipp::Korsfast); ak.svavar = true; ak.pos.y = 1.0; ak.mal = Mal::Ingen; ak.titta = None; ak.vel = v3(0.0, 0.0, 0.0); } }
            H::Over(r, k) => { let j = self.r.jesus; for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.over = k; if self.v.hand { continue; } ak.titta = if a != j && matches!(k, Some(Klipp::Vacka | Klipp::Be | Klipp::Knaboja | Klipp::Rad | Klipp::Skrika)) { Some(j) } else { None }; } }
            H::Sova(r, b) => for a in self.roller(r) { self.v.aktorer[a].sover = b; if b && self.v.hand { self.v.aktorer[a].mal = Mal::Ingen; } },
            H::Min(r, m) => for a in self.roller(r) { self.v.aktorer[a].min = m; },
            H::GaTill(r, t, d, spring) => { let Some(&mal) = self.roller(t).first() else { return };
                // den som inte har kommit än går ingen till
                if !self.v.aktorer[mal].synlig && self.v.aktorer[mal].slag == Slag::Person { return; }
                // två som går mot varandra jagar varandra över hela kartan: den som redan är på väg mot den andra stannar
                let subj = self.roller(r);
                if let Mal::Aktor(m, _) = self.v.aktorer[mal].mal { if subj.contains(&m) { self.v.aktorer[mal].mal = Mal::Ingen; } } for (n, a) in self.roller(r).into_iter().enumerate() { if a == mal || self.v.aktorer[a].ombord.is_some() || self.v.aktorer[mal].ombord.is_some() && self.v.aktorer[a].ombord.is_none() { continue; }
                    // (2026-12-22: "ibland går gubbar runt utan anledning") regin räknar ut "går till" ur verben, ofta mellan två som redan står
                    // tillsammans: då vänder de sig bara mot varandra. Bara den som är en bit bort går. Scener lästa för hand gör som det står
                    if !self.v.hand && !self.bana && !self.gang_i_texten() && self.v.aktorer[a].synlig && (self.v.aktorer[a].pos - self.v.aktorer[mal].pos).plan().len() < 9.0 { self.v.aktorer[a].titta = Some(mal); self.v.aktorer[a].mal = Mal::Ingen; continue; }
                    let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.mal = Mal::Aktor(mal, d + n as f32 * 0.7); ak.springer = spring; ak.framme = false; } }
            H::Kom(r) => { let j = self.r.jesus; for (n, a) in self.roller(r).into_iter().enumerate() { let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.mal = Mal::Aktor(j, 3.4 + n as f32 * 0.55); ak.framme = false; } }
            H::Fly(r) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.springer = true; ak.mal = Mal::Riktning(v3(1.0, 0.0, -0.15)); },
            H::Hjord => { let mut s = Slump::ny("hjord"); for a in self.roller(Roll::Svin) { let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.springer = true; ak.mal = Mal::Riktning(v3(s.mellan(-0.35, 0.2), 0.0, 1.0)); } }
            H::Ande => { if let Some(m) = self.r.mannen { self.v.morker_fran = Some((m, self.r.svin.clone(), 0.0)); } self.vanta = 2.6; }
            H::Kla(r) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.ut.trasor = false; ak.ut.tunika = "#d8cdb0"; ak.ut.frisyr = rigg::Frisyr::Lang; ak.besatt = 0.0; ak.min = 0; },
            H::Bryt(r) => for a in self.roller(r) { self.v.bryt_kedjor(a); },
            H::Visa(r) => for a in self.roller(r) { self.v.aktorer[a].synlig = true; },
            H::Vand(r, t) => { if let Some(&m) = self.roller(t).first().filter(|&&m| self.v.aktorer[m].synlig) { for a in self.roller(r) { if a != m { self.v.aktorer[a].titta = Some(m); } } } }
            // en folkmassa går bara när scenen är läst för hand: ur verben blev det folk som gick runt utan anledning (2 Mos 16:20)
            H::GaBort(r) if !self.v.hand && r.grupp() && !self.gang_i_texten() => {}
            H::GaBort(r) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.mal = Mal::Riktning(v3(1.0, 0.0, 0.1)); ak.over = None; },
            // scener lästa för hand (src/hand.rs)
            H::Stall(r, x, z) => { let forsta = matches!(self.takter[self.k].handlingar.first(), Some(H::Plats(_))); for (n, a) in self.roller(r).into_iter().enumerate() { let p = regi::grupp_punkt(x, z, n); let ak = &mut self.v.aktorer[a]; ak.hem = Some(p); if ak.ombord.is_some() || forsta && (ak.pos - p).plan().len() < 0.6 { continue; } ak.synlig = true; ak.over = None; ak.mal = Mal::Punkt(p); ak.framme = false; } }
            H::Lop(r, x, z) => for (n, a) in self.roller(r).into_iter().enumerate() { let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.over = None; ak.springer = true; ak.mal = Mal::Punkt(regi::grupp_punkt(x, z, n)); ak.framme = false; },
            H::PaVattnet(r) => { let b = self.v.batar.first().map(|b| b.pos).unwrap_or(v3(0.0, 0.0, -6.0)); for a in self.roller(r) { self.teleport(a, v3(b.x - 8.5, 0.0, b.z + 1.3)); let ak = &mut self.v.aktorer[a]; ak.ombord = None; ak.synlig = true; ak.svavar = true; ak.mal = Mal::Punkt(v3(b.x - 4.8, 0.0, b.z + 1.3)); ak.framme = false; ak.over = None; } }
            H::Goms(r) => for a in self.roller(r) { self.v.aktorer[a].synlig = false; },
            H::Vanta(_) => {}
            H::Paus(t) => self.vanta = t,
            H::Firas(r) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.svavar = true; ak.firas = if ak.pos.y > 0.5 { ak.pos.y } else { 2.6 }; ak.pos.y = ak.firas; ak.mal = Mal::Ingen; },
            H::Barn(r) => for a in self.roller(r) { self.v.aktorer[a].ut.docka = docka::barn(); },
            H::Marke(r, m) => for a in self.roller(r) { self.v.aktorer[a].marke |= m; },
            H::Avmarke(r, m) => for a in self.roller(r) { self.v.aktorer[a].marke &= !m; },
            H::Hojd(r, y) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.svavar = true; ak.pos.y = y; ak.mal = Mal::Ingen; ak.vel = v3(0.0, 0.0, 0.0); },
            H::Faller(r) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.svavar = true; ak.fall = true; ak.over = Some(Klipp::Falla); ak.firas = ak.pos.y.max(0.6); ak.mal = Mal::Ingen; },
            H::Himmelsljus(Some(r)) => if let Some(&a) = self.roller(r).first() { let k = self.v.himmel.map_or(0.0, |h| if h.0 == a { h.1 } else { 0.0 }); self.v.himmel = Some((a, k, 1.0)); },
            H::Himmelsljus(None) => if let Some(h) = self.v.himmel.as_mut() { h.2 = 0.0; },
            H::Vind(t) => self.v.vind = t,
            H::Referens(_) => {} // följer versen (tick)
            H::Stenar(a, b) => { let (a, b) = (self.roller(a), self.roller(b)); if let Some(&b) = b.first() { for &i in &a { self.v.aktorer[i].over = Some(Klipp::Kasta); self.v.aktorer[i].titta = Some(b); } self.v.stenar = Some((a, b, 3.0)); } }
            H::Skepp(n) => if self.r.har_bat() { self.v.batar[self.r.bat].skepp = n; },
            H::Duk(ned) => { for a in self.v.aktorer.iter_mut().filter(|a| a.namn == "Petrus") { a.titta = None; a.vand = 1.0; } let p = self.v.aktorer.iter().find(|a| a.synlig && a.namn == "Petrus").map_or(v3(0.0, 0.0, 0.0), |a| a.pos); let p = self.v.duk.map_or(v3(p.x + 3.4, 0.0, p.z - 0.4), |d| d.2); self.v.duk = Some((0.0, ned, p)); }
            H::Boja(r) => for a in self.roller(r) { if !self.v.aktorer[a].kedjor { self.v.ge_kedjor(a); } self.v.aktorer[a].marke |= 512; },
            // från skeppet i land: i vattnet framför skeppet, till bröstet, upp på stranden
            H::Simmar(r) => { let b = self.v.batar.first().map(|b| b.pos).unwrap_or(v3(0.0, 0.0, -12.0)); for (n, a) in self.roller(r).into_iter().enumerate() { let x = b.x + (self.v.aktorer[a].pos.x - b.x) * 0.5 + (n % 5) as f32 * 0.7 - 1.4; self.teleport(a, v3(x, 0.0, b.z + 3.2 - (n % 3) as f32 * 0.7)); let ak = &mut self.v.aktorer[a]; ak.ombord = None; ak.synlig = true; ak.vadar = true; ak.over = None; ak.under = 0.95; ak.under_mal = 0.95; ak.mal = Mal::Punkt(v3(b.x - 7.5 + ((a * 5) % 13) as f32 * 1.1, 0.0, -3.2 + (a % 4) as f32 * 0.9)); ak.framme = false; } }
            H::BarKors(r, b) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.korset = b; ak.over = if b { Some(Klipp::BaraAxel) } else { None }; },
            H::Uppe(r) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.svavar = true; ak.pos.y = 1.9; ak.mal = Mal::Ingen; ak.vel = v3(0.0, 0.0, 0.0); },
            H::Undan(st) => self.v.textsaker.retain(|t| t.0 != st),
            H::Lagg(st, x, z) => if !self.v.textsaker.iter().any(|t| t.0 == st && t.1 == x && t.2 == z) { self.v.textsaker.push((st, x, z, 1.0)); },
            H::Famn(r, b) => for a in self.roller(r) { self.v.aktorer[a].famn = b; },
            H::Stjarna(b) => self.v.stjarna = b,
            H::Skaka(t) => self.v.skalv = t,
            H::UtPaVattnet(r) => { let b = self.v.batar.first().map(|b| b.pos).unwrap_or(v3(0.0, 0.0, -6.0)); for a in self.roller(r) { self.teleport(a, v3(b.x - 1.6, 0.0, b.z + 1.35)); let ak = &mut self.v.aktorer[a]; ak.ombord = None; ak.synlig = true; ak.svavar = true; ak.mal = Mal::Punkt(v3(b.x - 3.5, 0.0, b.z + 1.35)); ak.framme = false; ak.over = None; } }
            H::Sjunk(r, b) => for a in self.roller(r) { self.v.aktorer[a].under_mal = if b { 0.85 } else { 0.0 }; },
            H::Ljus(k) => self.v.kvall_mal = Some(k),
            H::Upptas(r) => for a in self.roller(r) { let ak = &mut self.v.aktorer[a]; if ak.stiger == 0.0 { ak.stiger = 0.01; ak.over = None; } },
            // resan ("Abram drog ner till Egypten"): den som reser kommer gående in från vänster till sin plats i den nya
            // scenen – nivåernas riktning är vänster till höger – och kameran följer (hen handlar, så hen är i fokus)
            H::Dop(a, b, vatten) => { let (a, b) = (self.roller(a), self.roller(b)); self.borja_dop(a, b, vatten); }
            H::Duva(r) => if let Some(&m) = self.roller(r).first() { if self.v.duva.is_none() { let p = self.v.aktorer[m].pos; let mut u = self.v.aktorer[m].ut.clone(); if let Some(i) = docka::DJUR.iter().position(|d| d.id == "dove") { u.docka = docka::Docka::Djur(i as u16); u.storlek = 1.7; let n = self.v.ny_aktor("duva", Slag::Person, u, p + v3(2.6, 5.2, -0.1)); self.v.aktorer[n].svavar = true; self.v.duva = Some((n, m)); } } },
            H::Anlander(r) => for a in self.roller(r) {
                if self.v.aktorer[a].ombord.is_some() { continue; }
                // den som gått ut kommer tillbaka till sin plats, inte till där hen försvann (Apg 5:10)
                let p = { let ak = &self.v.aktorer[a]; match ak.hem { Some(h) if (h - ak.pos).plan().len() > 9.0 => h, _ => ak.pos } };
                self.teleport(a, v3(p.x - 7.5, p.y, p.z));
                let ak = &mut self.v.aktorer[a]; ak.synlig = true; ak.mal = Mal::Punkt(p); ak.framme = false; ak.over = None;
            },
        }
    }
    pub fn teleport(&mut self, a: usize, p: V3) {
        let ak = &mut self.v.aktorer[a]; ak.pos = p; ak.vy = 0.0; ak.vel = V3::default();
        if let Some(kb) = self.v.fys.kroppar.get_mut(ak.kropp) { kb.set_translation(rapier3d::prelude::Vector::new(p.x, p.y + 0.83, p.z), true); kb.set_next_kinematic_translation(rapier3d::prelude::Vector::new(p.x, p.y + 0.83, p.z)); }
    }
    /// talaren: vems mun repliken kommer ur (en grupp talar genom den som står närmast kameran).
    /// En röst utan kropp har ingen mun (None). En talare som inte står i scenen får inte heller någon annans mun –
    /// förr föll en okänd talare tillbaka på Jesus, vilket hade lagt fel ord i hans mun.
    pub fn rost_aktor(&self, vem: &str) -> Option<usize> {
        let r = rost(vem);
        if matches!(r.info().slag, regi::RollSlag::Rost | regi::RollSlag::Sak) { return None; }
        self.roller(r).iter().copied().filter(|&a| self.v.aktorer[a].synlig).max_by(|&a, &b| self.v.aktorer[a].pos.z.total_cmp(&self.v.aktorer[b].pos.z))
    }
    pub fn klar(&self) -> bool { self.seg >= self.takter[self.k].delar.len() && self.ko.is_empty() && self.ombord_vantar.is_empty() && self.byte.is_none() && !self.dop_vantar() && self.klar_t > 1.2 / self.lasfart.min(4.0) }

    pub fn tick(&mut self, dt: f32, snabb: bool) {
        let mut kvar = dt.min(0.1);
        while kvar > 1e-4 { let d = kvar.min(DT * if snabb { 2.0 } else { 1.0 }); self.steg(d, snabb); kvar -= d; }
        // läst för hand: ingen lyfts upp på någon annan i trängseln (Joh 3:23, 21:12); den man spelar som får klättra
        if self.v.hand && !matches!(self.v.plats, Plats::Gerasa) { for i in 0..self.v.aktorer.len() { let a = &self.v.aktorer[i]; if i != self.valt && a.slag == Slag::Person && a.synlig && a.ombord.is_none() && !a.svavar && a.firas <= 0.0 && a.stiger <= 0.0 && a.pos.y > 0.12 { let (p, v) = (a.pos, a.vel); self.teleport(i, v3(p.x, 0.0, p.z)); self.v.aktorer[i].vel = v; } } }
        // släktled: de som gått ut åt vänster göms när de lämnat bilden
        if !self.v.led_ut.is_empty() { let ut = std::mem::take(&mut self.v.led_ut); for (a, grans) in ut { if self.v.aktorer[a].pos.x < grans { self.v.aktorer[a].synlig = false; self.v.aktorer[a].mal = Mal::Ingen; } else { self.v.led_ut.push((a, grans)); } } }
        // drömbubblan följer versen (här och inte i starta: en ny scen har en ny värld)
        if self.byte.is_none() { let r = &mut self.v.referens; r.vill = self.takter.get(self.k).and_then(|t| t.handlingar.iter().find_map(|h| if let H::Referens(i) = h { Some(*i) } else { None })).filter(|_| !self.bana); if r.vem.is_some() || r.vill.is_none() { r.steg(dt.min(0.1)); } let r = *r; if !self.bana && !snabb { referens::spela(&r, &self.takter, self.k, dt); } }
        if self.byte.is_none() && !self.bana { if let Some(t) = self.takter.get(self.k) { let (kap, vers) = (t.kap as u32, t.vers as u32); let bok = self.bok.clone(); effekt::steg(&mut self.v, &bok, kap, vers, dt.min(0.1)); } } else if self.bana { effekt::steg(&mut self.v, "", 0, 1, dt.min(0.1)); }
        if !snabb { self.kamera(dt); }
    }
    fn steg(&mut self, dt: f32, snabb: bool) {
        self.tt += dt;
        self.dock_steg(dt);
        self.dop_steg(dt);
        // läst för hand: den som är framme hos någon som står still stannar där, och ingen följer efter den som flyr eller går sin väg (Mark 14:50)
        if self.v.hand { for i in 0..self.v.aktorer.len() { if let Mal::Aktor(m, _) = self.v.aktorer[i].mal { let t = &self.v.aktorer[m]; let (still, flyr) = (t.vel.plan().len() < 0.15 && matches!(t.mal, Mal::Ingen), matches!(t.mal, Mal::Riktning(_)) && m != self.valt); if flyr || still && self.v.aktorer[i].framme { self.v.aktorer[i].mal = Mal::Ingen; } } } }
        self.v.skalv = (self.v.skalv - dt).max(0.0);
        for a in self.v.aktorer.iter_mut().filter(|a| a.under != a.under_mal) { let d = a.under_mal - a.under; let s = (dt * 0.7).min(d.abs()); a.under += s * d.signum(); if (a.under_mal - a.under).abs() < 1e-3 { a.under = a.under_mal; } }
        for a in self.v.aktorer.iter_mut().filter(|a| a.firas > 0.0) { a.firas -= dt * if a.fall { 4.5 } else { 0.8 }; a.pos.y = a.firas.max(0.0); if a.firas <= 0.0 { a.svavar = false; if a.fall { a.fall = false; a.over = Some(Klipp::Ligga); } } }
        for a in self.v.aktorer.iter_mut().filter(|a| a.under_mal == 0.95 && a.pos.z > -6.8) { a.under_mal = 0.0; a.marke &= !64; }
        if let Some(m) = self.v.kvall_mal { let d = m - self.v.kvall; let s = (dt * 0.4).min(d.abs()); self.v.kvall += s * d.signum(); if (m - self.v.kvall).abs() < 1e-3 { self.v.kvall = m; self.v.kvall_mal = None; } }
        // platsbyte: tona ut, bygg den nya platsen, tona in
        if let Some(p) = self.byte {
            self.tona = (self.tona + dt / 0.6).min(1.0);
            if self.tona >= 1.0 || snabb {
                // skyltarna följer med till den nya platsen; en animation som inte hunnit spelas börjar när scenen tonar in
                let (mut skyltar, gammal_tid) = (std::mem::take(&mut self.v.skyltar), self.v.tid);
                for x in skyltar.values_mut() { x.byt_t = if gammal_tid - x.byt_t < 1.0 { 0.0 } else { -100.0 }; }
                self.v = Varld::ny(p, "plats");
                self.v.skyltar = skyltar;
                self.r = bygg_scen(&mut self.v, &self.takter, self.k, p);
                self.satt_saker(self.k);
                self.satt_led(self.k, true);
                self.v.forbered();
                self.ombord_vantar.clear();
                self.byte = None; self.styrd = usize::MAX; self.forsta_bild = true;
                // den nya platsens former hinner in i grafikkortet medan det är svart (webgl::far_skapa), högst 0,6 s
                self.varma = if snabb || !bild::gl_lage_pa() { 0 } else { 36 }; webgl::VANTAR.store(1, std::sync::atomic::Ordering::Relaxed);
            }
            return;
        }
        if self.varma > 0 { if webgl::VANTAR.load(std::sync::atomic::Ordering::Relaxed) > 0 && !snabb { self.varma -= 1; self.tt -= dt; return; } self.varma = 0; }
        if self.tona > 0.0 { self.tona = (self.tona - dt / 0.6).max(0.0); }
        self.vanta = (self.vanta - dt).max(0.0);
        // kön: en handling som väntar längre än 6 s körs ändå (robust: en takt fastnar aldrig)
        self.ko_vantat += dt;
        while let Some(h) = self.ko.first().cloned() { if self.kan_koras(&h) { self.ko.remove(0); self.kor(h); self.ko_vantat = 0.0; } else { break; } }
        // ombordstigning: framme vid båten → in i båten
        if self.ombord_vantar.is_empty() { self.ombord_tid = 0.0; } else { self.ombord_tid += dt; }
        let mut i = 0;
        while i < self.ombord_vantar.len() {
            let (a, b, plats) = self.ombord_vantar[i];
            // framme vid båten (eller nära nog när andra står i vägen, eller efter en stund): kliv i
            let nara = match self.v.aktorer[a].mal { Mal::Punkt(p) => (p - self.v.aktorer[a].pos).plan().len() < 0.9, _ => true };
            if self.v.aktorer[a].framme || nara || self.ombord_tid > 8.0 { let lok = self.v.bat_plats(b, plats); let ak = &mut self.v.aktorer[a]; ak.ombord = Some((b, lok)); ak.mal = Mal::Ingen; self.ombord_vantar.remove(i); } else { i += 1; }
        }
        // andarna far ut: mörkret lämnar mannen och går in i svinen
        if let Some((m, svin, t)) = self.v.morker_fran.as_mut() { *t += dt; let (m, t) = (*m, *t); let svin = svin.clone(); self.v.aktorer[m].besatt = (1.0 - t / 2.4).max(0.0); for s in svin { self.v.aktorer[s].besatt = (t / 2.4).min(0.7); } if t > 4.0 { self.v.morker_fran = None; } }
        // text: berättelse i rutan, repliker i bubblor (munnen följer bokstäverna)
        let delar = self.takter[self.k].delar.clone();
        if self.ljud.is_some() { self.las_med_ljudet(&delar, dt); }
        else if self.seg < delar.len() {
            let d = &delar[self.seg];
            if self.seg_t == 0.0 {
                self.borja_del(&delar, self.seg);
            }
            self.seg_t += dt;
            let n = d.text.chars().count() as f32;
            let tid = if d.tal { n / 15.0 + 1.0 } else { (n / 18.0).max(1.6) } / self.lasfart;
            if d.tal {
                let b = self.bubblor.last_mut().unwrap();
                b.visat = (self.seg_t * 15.0 * self.lasfart).min(n);
                let c = d.text.chars().nth(b.visat as usize).unwrap_or(' ');
                let (visat, vem) = (b.visat, b.vem);
                // en röst utan kropp: alla synliga lyssnar uppåt/mot kameran, ingen mun rör sig
                if let Some(a) = vem {
                self.mun_t -= dt;
                if self.mun_t <= 0.0 { self.v.aktorer[a].mun = if visat >= n { 7 } else { rigg::munform(c) }; self.mun_t = 0.07; }
                self.v.aktorer[a].talar = visat < n;
                // lyssnarna vänder sig mot talaren
                let ax = self.v.aktorer[a].pos.x;
                for (j, l) in self.v.aktorer.iter_mut().enumerate() { if !self.v.generellt && j != a && l.slag == Slag::Person && l.vel.plan().len() < 0.2 && l.ombord.is_none() && !(self.v.hand && l.titta.is_some()) { l.vand = if ax < l.pos.x { -1.0 } else { 1.0 }; } }
                }
            }
            if self.seg_t >= tid { if d.tal { if let Some(a) = self.bubblor.last().unwrap().vem { self.v.aktorer[a].talar = false; self.v.aktorer[a].mun = 7; } } self.seg += 1; self.seg_t = 0.0; }
        } else { self.klar_t += dt; }
        // de som flyr ut ur bilden försvinner
        let kx = self.kam.pos.x;
        for a in &mut self.v.aktorer { if matches!(a.mal, Mal::Riktning(_)) && a.slag == Slag::Person && (a.pos.x - kx).abs() > 60.0 { a.synlig = false; } }
        { let k = &self.kam; let halv = k.synligt(k.djup(v3(0.0, 0.0, -70.0))) / 2.0 + 12.0; self.v.syns_x = (k.pos.x - halv, k.pos.x + halv); }
        self.v.steg(dt);
        self.blickar(dt);
        self.niva_steg(dt);
        for f in self.v.foremal.iter_mut() { if let Some(a) = f.2 { let ak = &self.v.aktorer[a]; f.0 = v3(ak.pos.x + 0.35 * ak.vand, ak.pos.y + 0.95, ak.pos.z + 0.05); } }
        // spelet går av sig självt: takten stannar kvar 2,2 s efter att allt visats, längre när det som händer är svårt
        if self.spelar && self.ljud.is_none() && self.klar() && self.niva.as_ref().map(|n| n.klar).unwrap_or(self.niva_vantar.is_none()) && self.klar_t > 2.2 + regi::dramatik(&self.takter[self.k]) && (!self.v.generellt || self.klar_t > 14.0 || self.handelsen_klar()) { self.nasta(); }
    }

    /// versen väntar på det som händer (2026-12-23): ingen är på väg någonstans i bild, och ingen effekt håller på att börja eller sluta.
    /// Den som fastnat står stilla och räknas inte; den man själv styr räknas aldrig. Högst 14 s (steg)
    pub fn handelsen_klar(&self) -> bool {
        !self.v.aktorer.iter().enumerate().any(|(i, a)| a.synlig && i != self.styrd && !(i == self.valt && !matches!(a.mal, Mal::Riktning(_))) && a.vel.plan().len() > 0.35 && !a.framme && !matches!(a.mal, Mal::Ingen) && a.pos.x > self.v.syns_x.0 && a.pos.x < self.v.syns_x.1)
            && !self.v.aktorer.iter().any(|a| a.synlig && (a.stiger > 0.0 || a.sjunker > 0.0 && a.vel.len() > 0.2))
            && !self.v.fx.pagar()
    }
    /// Kameran ramar in det som händer: talaren och den som lyssnar, eller handlingens aktörer (död zon + utjämning)
    pub fn kamera(&mut self, dt: f32) {
        if self.v.dockscen.is_some() { if let Some(m) = self.zoom_mal { self.zoom += (m - self.zoom) * (1.0 - (-dt / 0.09).exp()); if (self.zoom / m - 1.0).abs() < 0.003 { self.zoom = m; self.zoom_mal = None; } } self.dock_kamera(); return; }
        let mut intressanta: Vec<usize> = vec![];
        self.styr_t = (self.styr_t - dt).max(0.0);
        let foljer = self.styr_t > 0.0 && self.far_styras(self.valt);
        // under ett dop: döparen, den som döps och de två som står på tur (och duvan)
        let dopet: Vec<usize> = self.v.dop.as_ref().filter(|d| d.nu.is_some() || !d.ko.is_empty()).map(|d| std::iter::once(d.dopare).chain(d.nu.map(|n| n.0)).chain(d.ko.iter().copied().take(2)).collect()).unwrap_or_default();
        // den som lyssnar: talar Jesus är det lärjungarna (närmast först), annars Jesus; först därefter den som står närmast
        if let Some((b, bv)) = self.bubblor.last().and_then(|b| b.vem.map(|v| (b, v))) { let _ = b; intressanta.push(bv); let j = self.r.jesus;
            if bv == j { if let Some(l) = self.r.larj.iter().copied().filter(|&l| self.v.aktorer[l].synlig).min_by(|&x, &y| (self.v.aktorer[x].pos - self.v.aktorer[j].pos).len().total_cmp(&(self.v.aktorer[y].pos - self.v.aktorer[j].pos).len())) { intressanta.push(l); } }
            else if self.v.aktorer[j].synlig { intressanta.push(j); } else if let Some(n) = self.narmast_person(bv) { intressanta.push(n); } }
        // den som talar men står långt från alla andra (gick bort tidigare och har inte hunnit tillbaka) kommer in i bild
        // som efter ett klipp i en serie: bredvid den närmaste, i stället för att gå 100 m medan repliken pågår
        if let Some(bv) = self.bubblor.last().and_then(|b| b.vem) {
            if let Some(n) = self.narmast_person(bv) {
                let (p, q) = (self.v.aktorer[bv].pos, self.v.aktorer[n].pos);
                if !self.v.hand && (p - q).len() > 25.0 { let sida = if p.x > q.x { 1.0 } else { -1.0 }; self.v.flytta(bv, v3(q.x + 3.0 * sida, q.y, q.z + 0.4)); self.v.aktorer[bv].mal = crate::varld::Mal::Ingen; }
            }
        }
        // lyssnaren ramas in bara om hen står nära talaren; långt borta (Laban som hinner upp Jakob, 1 Mos 31) blir
        // rutan talarens egen – annars hamnar talaren utanför när kameran inte kan backa tillräckligt
        let talare_i_takten: Vec<usize> = self.bubblor.iter().filter_map(|b| b.vem).fold(vec![], |mut v, a| { if !v.contains(&a) { v.push(a); } v });
        for &a in &talare_i_takten { if !intressanta.contains(&a) { intressanta.push(a); } }
        if let Some(bv) = self.bubblor.last().and_then(|b| b.vem) { let p = self.v.aktorer[bv].pos; intressanta.retain(|&a| a == bv || (self.v.aktorer[a].pos - p).len() < 12.0); }
        // läst för hand: medan någon talar syns också de som gör något i versen (liknelserna spelas upp medan Jesus berättar), annars de i versen före
        if self.v.hand { if let Some(bv) = self.bubblor.last().and_then(|b| b.vem) {
            let p = self.v.aktorer[bv].pos; let mut k = self.k; let mut med: Vec<usize> = vec![];
            loop {
                let rs = std::cell::RefCell::new(Vec::<Roll>::new()); for h in &self.takter[k].handlingar { h.clone().byt_roller(&|r| { rs.borrow_mut().push(r); r }); }
                for r in rs.into_inner() { let mut g: Vec<usize> = self.roller(r).into_iter().filter(|&a| a != bv && self.v.aktorer[a].synlig && (self.v.aktorer[a].pos - p).len() < 14.0).collect(); g.sort_by(|&x, &y| (self.v.aktorer[x].pos - p).len().total_cmp(&(self.v.aktorer[y].pos - p).len())); med.extend(g.into_iter().take(4)); }
                if !med.is_empty() || k == 0 || matches!(self.takter[k].handlingar.first(), Some(H::Plats(_))) { break; } k -= 1;
            }
            if !med.is_empty() { intressanta = vec![bv]; for a in talare_i_takten.iter().copied().chain(med) { if !intressanta.contains(&a) && (self.v.aktorer[a].pos - p).len() < 14.0 { intressanta.push(a); } } }
        } }
        let mut roller: Vec<Roll> = vec![];
        for h in &self.takter[self.k].handlingar { match h { H::Over(r, _) | H::Sova(r, _) | H::GaTill(r, _, _, _) | H::Kom(r) | H::Fly(r) | H::Kla(r) | H::Bryt(r) | H::Visa(r) | H::GaBort(r) | H::KlivI(r) | H::KlivUr(r) | H::Upptas(r) | H::Anlander(r) => { roller.push(*r); if let H::GaTill(_, b, _, _) = h { roller.push(*b); } } H::Vand(a, b) => { roller.push(*a); roller.push(*b); } H::Hjord | H::Ande => { roller.push(Roll::Svin); roller.push(Roll::Mannen); } _ => {} } }
        if intressanta.is_empty() { for r in roller { intressanta.extend(self.roller(r)); }
            if !dopet.is_empty() { intressanta = dopet.clone(); }
            // berättaren talar: alla som versen nämner, och i scenens första vers alla som är med, ska synas (hans ord 2026-12-22: alla är
            // med i bild) – så långt som de står i närheten av det som händer
            intressanta.retain(|&a| self.v.aktorer[a].synlig);
            let forsta = self.k == 0 || matches!(self.takter[self.k].handlingar.first(), Some(H::Plats(_)));
            let text: String = self.takter[self.k].delar.iter().filter(|d| !d.tal).map(|d| d.text.to_lowercase()).collect::<Vec<_>>().join(" ");
            let ord: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).collect();
            let kring: Option<f32> = if intressanta.is_empty() { None } else { Some(intressanta.iter().map(|&a| self.v.aktorer[a].pos.x).sum::<f32>() / intressanta.len() as f32) };
            for (i, a) in self.v.aktorer.iter().enumerate() {
                if !dopet.is_empty() || !a.synlig || a.slag != Slag::Person || a.ombord.is_some() || intressanta.contains(&i) || (a.pos.x - kring.unwrap_or(a.pos.x)).abs() > 9.0 { continue; }
                if forsta || Roll::ur_namn(&a.namn).map(|r| !r.grupp() && r.info().alias.iter().any(|x| ord.contains(x))).unwrap_or(false) { intressanta.push(i); }
            }
        }
        // ingen talar och ingen handlar: Jesus och lärjungarna när han är med (evangelierna), annars alla i scenen (Apg 1:13–14)
        let jesus_med = self.v.aktorer.get(self.r.jesus).map(|a| a.namn == "Jesus" && a.synlig).unwrap_or(false);
        if intressanta.is_empty() && jesus_med { intressanta.push(self.r.jesus); intressanta.extend(self.r.larj.iter()); }
        if intressanta.is_empty() { intressanta.extend((0..self.v.aktorer.len()).filter(|&i| self.v.aktorer[i].synlig && self.v.aktorer[i].slag == Slag::Person)); }
        intressanta.retain(|&a| self.v.aktorer[a].synlig);
        // läst för hand: den som har gått ut eller flytt ur scenen följs inte längre än 11 m från dem som är kvar (Joh 10:12, Luk 8:34)
        if self.v.hand && !foljer {
            let ute = |a: usize| matches!(self.v.aktorer[a].mal, Mal::Riktning(_));
            let kvar: Vec<usize> = (0..self.v.aktorer.len()).filter(|&i| { let a = &self.v.aktorer[i]; a.synlig && a.slag == Slag::Person && a.ombord.is_none() && !ute(i) }).collect();
            if !kvar.is_empty() {
                let nara = |x: f32| kvar.iter().any(|&i| (self.v.aktorer[i].pos.x - x).abs() < 11.0);
                intressanta.retain(|&a| !ute(a) || nara(self.v.aktorer[a].pos.x));
                if intressanta.is_empty() { let m = if jesus_med { self.v.aktorer[self.r.jesus].pos.x } else { self.v.aktorer[kvar[0]].pos.x }; intressanta.extend(kvar.into_iter().filter(|&i| (self.v.aktorer[i].pos.x - m).abs() < 12.0)); }
            }
        }
        if foljer { intressanta = vec![self.valt]; }
        let mut pts: Vec<V3> = intressanta.iter().map(|&a| self.v.aktorer[a].pos).collect();
        // linneduken (Apg 10:11) är med i bilden medan den är nere
        if let Some((t, ned, p)) = self.v.duk { if ned || t < 4.0 { pts.push(v3(p.x + 1.6, 1.2, p.z)); } }
        pts.extend(effekt::med_i_bild(&self.v));
        if pts.is_empty() { return; }
        let (mut x0, mut x1, mut y1, mut zs) = (f32::MAX, f32::MIN, 0.0f32, 0.0);
        for p in &pts { x0 = x0.min(p.x); x1 = x1.max(p.x); y1 = y1.max(p.y); zs += p.z; }
        let z = zs / pts.len() as f32;
        let bat = self.v.batar.get(self.r.bat);
        let pa_sjon = self.v.storm > 0.25 || bat.map(|b| b.fart.abs() > 0.3).unwrap_or(false);
        if let (true, Some(bat)) = (pa_sjon, bat) { x0 = x0.min(bat.pos.x - bat.langd * 0.6); x1 = x1.max(bat.pos.x + bat.langd * 0.6); }
        let bredd = (x1 - x0) + 2.2;
        // samma inramning hela takten: beror på vilka som talar i takten, inte på om en bubbla syns just nu
        let till_folket = talare_i_takten.iter().any(|&t| self.r.folket.iter().any(|&a| self.v.aktorer[a].synlig && (self.v.aktorer[a].pos - self.v.aktorer[t].pos).len() < 6.0));
        let ensam_talare = intressanta.len() <= 2 && talare_i_takten.len() == 1 && !pa_sjon;
        let mut d = (bredd * self.kam.f / (self.kam.w * 0.72)).clamp(if till_folket { 8.0 } else if ensam_talare { 4.6 } else { 6.5 }, 48.0);
        let talar = !talare_i_takten.is_empty();
        if pa_sjon { d = d.max(if talar { 8.5 } else { 13.0 + self.v.storm * 4.0 }); }
        // den man styr: kameran följer upp på taket (fötternas höjd), annars som förr
        let mut fokus = v3((x0 + x1) / 2.0, if foljer { y1 } else { y1 * 0.6 }, z);
        // hjorden som störtar ner: en totalbild av branten och viken (regi per handling)
        if self.takter[self.k].handlingar.iter().any(|h| matches!(h, H::Hjord)) && self.v.plats == Plats::Gerasa { fokus = v3(9.0, 3.5, -16.0); d = 34.0; }
        // dödzon: ett nytt avstånd som bara skiljer lite från det förra behålls inte (kameran står still)
        if self.kam_d > 0.0 && !foljer && (d / self.kam_d - 1.0).abs() < 0.25 { d = self.kam_d; } else { self.kam_d = d; }
        // zoomen gäller genast, också när filmen annars står still (förut hände inget förrän den ändrats 40 %)
        if let Some(m) = self.zoom_mal { let fore = self.zoom; self.zoom += (m - self.zoom) * (1.0 - (-dt / 0.09).exp()); if (self.zoom / m - 1.0).abs() < 0.003 { self.zoom = m; self.zoom_mal = None; }
            let q = self.zoom / fore; let y0 = fokus.y + 1.3; self.kam.pos.z = fokus.z + (self.kam.pos.z - fokus.z).max(1.0) * q; self.kam.pos.y = y0 + (self.kam.pos.y - y0) * q; }
        d = (d * self.zoom).clamp(1.6, 300.0);
        let mut mal = v3(fokus.x, fokus.y + 1.3 + d * 0.075, fokus.z + d);
        // Perspektivregel: ingen i bild som inte är med i handlingen får synas mer än dubbelt så stor som de i fokus
        // (annars skymmer en åskådare i förgrunden). Kameran backar: avstånd till åskådaren ≥ avstånd till fokus / 2,
        // dvs. kamerans z ≥ (2·z_åskådare − z_fokus) / (2 − 1).
        let r = 1.8;
        let z_fokus = pts.iter().map(|p| p.z).fold(f32::MAX, f32::min); // den i fokus som är längst bort
        let halv = self.kam.synligt(d) * 0.6;
        // upprepas tills kameran står still: när den backar kommer nya åskådare framför den
        for _ in 0..4 { for (i, a) in self.v.aktorer.iter().enumerate() {
            if self.zoom < 0.95 || !a.synlig || a.slag != Slag::Person || intressanta.contains(&i) || a.ombord.is_some() { continue; }
            if (a.pos.x - mal.x).abs() < halv && a.pos.z > z_fokus && a.pos.z < mal.z - 0.3 { let min_z = (r * a.pos.z - z_fokus) / (r - 1.0); if mal.z < min_z { mal.z = min_z.min(fokus.z + 60.0); } }
        } }
        // höger musknapp: kameran dras åt sidan och uppåt/nedåt (stannar där tills man går)
        mal = mal + self.kam_skjut;
        // filmen står still (2026-12-16: "kameran hoppar … håll den still när det är film"): syns alla den följer redan väl
        // i bilden (fötter och huvud innanför kanterna) och kameran inte redan är på väg, flyttas den inte – den ramar om först
        // när någon är på väg ut. Styr man en figur följer den som förut.
        if !foljer && !self.forsta_bild && !self.kam_glider[0] && !self.kam_glider[1] {
            let (w_, h_) = (self.kam.w, self.kam.h);
            let syns = |p: V3| self.kam.proj(p).map(|(x, y, _)| x > w_ * 0.1 && x < w_ * 0.9 && y > h_ * 0.06 && y < h_ * 0.97).unwrap_or(false);
            // men inte på dubbla avståndet: när en eller två talar efter en vidbild går kameran närmare
            let nu = self.kam.pos.z - fokus.z;
            // en ny pratbubbla ramar inte om bilden när den som talar redan syns väl (2026-12-22: "varje pratbubbla fokuserar om
            // kameran … ibland är det ok men inte alltid"): då räcker det att hen är i bild; är hen liten går kameran närmare
            let talar_nu = self.bubblor.last().and_then(|b| b.vem).filter(|&b| self.v.aktorer[b].synlig).map(|b| self.v.aktorer[b].pos);
            let hel = |p: &V3| syns(*p) && syns(v3(p.x, p.y + 1.75, p.z));
            let racker = match talar_nu { Some(p) => hel(&p) && d > nu * 0.42, None => d > nu * 0.6 && pts.iter().all(hel) };
            if !pts.is_empty() && racker { mal = self.kam.pos; }
        }
        self.kam_mal = mal; self.i_fokus = intressanta.clone();
        // en replik från någon utanför bilden: klipp dit (som en ny ruta i en serie) i stället för att panorera efter
        // drömbubblan: den som berättar flyttas åt sidan, så att bubblan får plats bredvid
        if let (true, Some(i)) = (self.v.referens.vill.is_some() || self.v.referens.oppen > 0.0, self.v.referens.vem) { if !foljer { let p = self.v.aktorer[i].pos; let sk = self.kam.f / (mal.z - p.z).max(0.5); mal.x = p.x + (0.5 - 0.235) * self.kam.w / sk; } }
        let utanfor = self.bubblor.last().and_then(|b| b.vem).map(|v| match huvud_av(&self.v, &self.kam, v) { Some((x, y, _)) => x < 0.0 || x > self.kam.w || y < 0.0 || y > self.kam.h, None => true }).unwrap_or(false);
        // klipp bara när talaren står långt bort; nära glider kameran dit i stället (färre hopp i filmen)
        let langt = ((mal.x - self.kam.pos.x).powi(2) + (mal.z - self.kam.pos.z).powi(2)).sqrt() > 12.0;
        // i filmen klipper kameran hellre än den sveper: ett mål långt bort (någon har gått iväg) är ett klipp, inte en
        // svepning i 70 m/s (1 Mos 12:9)
        let svep = !foljer && langt;
        if self.forsta_bild || (utanfor && langt) || svep { self.kam.pos = mal; self.forsta_bild = false; } else if utanfor { self.kam_glider = [true, true]; }
        // filmen glider långsamt; när man spelar följer kameran snabbt
        let tau = if foljer { 0.16 } else { 1.1 };
        // stilla kamera: den rör sig inte för små förflyttningar av målet (förut drev den några cm i varje bild och hela bilden
        // byggdes om), men när den väl börjat glida gör den det ända fram. Styr man en figur följer den direkt.
        let band = if foljer { 0.05 } else { (self.kam.synligt(self.kam.pos.z - mal.z.min(self.kam.pos.z - 1.0)) * 0.1).max(0.4) };
        for (i, (fr, ti)) in [(self.kam.pos.x, mal.x), (self.kam.pos.z, mal.z)].into_iter().enumerate() {
            let dd = (ti - fr).abs();
            if dd > band * if i == 1 { 1.5 } else { 1.0 } { self.kam_glider[i] = true; } else if dd < 0.04 { self.kam_glider[i] = false; }
        }
        // glidningen i x är snabbare än förr (utan lång svans: framme på ungefär en sekund)
        // i filmen högst 6 m/s i sidled: en lugn panorering
        if self.kam_glider[0] { let fore = self.kam.pos.x; self.kam.pos.x = mot(self.kam.pos.x, mal.x, if foljer { tau } else { 0.45 }, dt); if !foljer { let max = 6.0 * dt; self.kam.pos.x = fore + (self.kam.pos.x - fore).clamp(-max, max); } if (mal.x - self.kam.pos.x).abs() < 0.04 { self.kam.pos.x = mal.x; } }
        // höjden glider också bara när skillnaden syns: förut närmade den sig målet utan slut och hela bilden byggdes om varje bild
        let mal = if let Some((y, hor)) = self.v.kamera { self.kam.hor = self.kam.h * hor; v3(mal.x, y, mal.z) } else { mal };
        if (mal.y - self.kam.pos.y).abs() > 0.05 { self.kam.pos.y = mot(self.kam.pos.y, mal.y, tau, dt); }
        if self.kam_glider[1] { self.kam.pos.z = mot(self.kam.pos.z, mal.z, tau * 1.3, dt); if (mal.z - self.kam.pos.z).abs() < 0.04 { self.kam.pos.z = mal.z; } }
        // perspektivregeln gäller den verkliga kameran, inte bara målet: en åskådare framför kameran får inte
        // fylla bilden medan kameran glider – kameran backar direkt (en kort åkning bakåt syns mindre än ett jättehuvud)
        if let Some(zf) = self.i_fokus.iter().filter(|_| self.zoom >= 0.95).map(|&i| self.v.aktorer[i].pos.z).reduce(f32::min) {
            // upprepas: när kameran backar kommer de som stod bakom den in i bild
            for _ in 0..4 {
            let halv = self.kam.synligt(self.kam.pos.z - zf) * 0.6;
            for a in self.v.aktorer.iter().enumerate().filter(|(i, a)| a.synlig && a.slag == Slag::Person && !self.i_fokus.contains(i) && a.ombord.is_none()).map(|(_, a)| a) {
                // bara de som står i scenen (inom 20 m från fokus): folket kvar på stranden när båten är ute på sjön räknas inte
                if (a.pos.x - self.kam.pos.x).abs() < halv && a.pos.z > zf && a.pos.z < zf + 20.0 && a.pos.z < self.kam.pos.z - 0.3 { let min_z = (r * a.pos.z - zf) / (r - 1.0); if self.kam.pos.z < min_z { self.kam.pos.z = min_z.min(zf + 60.0); } }
            }
            }
        }
        let sk = self.v.storm * 3.0;
        let sk = sk + if self.v.skalv > 0.0 { 7.0 * self.v.skalv.min(1.0) } else { 0.0 };
        self.kam.skak = ((self.v.tid * 37.0).sin() * sk, (self.v.tid * 29.0).cos() * sk * 0.6);
    }
    /// Iscensättning: de som står mellan talaren och den som lyssnar (eller skymmer dem för kameran) går åt sidan,
    /// bakom den närmaste av de två – så att samtalet syns.
    fn iscensatt(&mut self, talare: usize) {
        let j = self.r.jesus;
        let lyss = if talare != j && self.v.aktorer[j].synlig { j } else { match self.narmast_person(talare) { Some(n) => n, None => return } };
        let (a, b) = (self.v.aktorer[talare].pos, self.v.aktorer[lyss].pos);
        if self.v.aktorer[talare].ombord.is_some() || self.v.aktorer[lyss].ombord.is_some() { return; }
        for i in 0..self.v.aktorer.len() {
            let p = &self.v.aktorer[i];
            if i == talare || i == lyss || !p.synlig || p.slag != Slag::Person || p.ombord.is_some() || !p.framme || p.over.is_some() { continue; }
            // bara den som verkligen står framför en av de två flyttar sig, och bara ett steg åt sidan (2026-12-22: "ibland rör sig folk
            // random" – förut gick alla mellan talaren och lyssnaren undan vid varje ny replik)
            let framfor = [a, b].into_iter().find(|q| p.pos.z > q.z + 0.15 && (p.pos.x - q.x).abs() < 0.4);
            let Some(q) = framfor else { continue };
            let mal = v3(q.x + if p.pos.x >= q.x { 0.95 } else { -0.95 }, 0.0, p.pos.z);
            self.v.aktorer[i].mal = Mal::Punkt(mal); self.v.aktorer[i].titta = Some(talare);
        }
    }
    fn narmast_person(&self, a: usize) -> Option<usize> {
        let p = self.v.aktorer[a].pos;
        self.v.aktorer.iter().enumerate().filter(|(j, b)| *j != a && b.synlig && b.slag == Slag::Person).min_by(|x, y| (x.1.pos - p).len().total_cmp(&(y.1.pos - p).len())).map(|(j, _)| j)
    }

    /// Bubblornas läge: flera kandidater runt huvudet, kostnad för ansikten, andra bubblor, kant och lång svans; fjäderdämpat
    fn placera_bubblor(&mut self, dt: f32) -> Vec<Bubbla> {
        let (w, h) = (self.kam.w, self.kam.h);
        let huvuden: Vec<(f32, f32, f32)> = (0..self.v.aktorer.len()).filter(|&i| self.v.aktorer[i].synlig && self.v.aktorer[i].slag == Slag::Person).filter_map(|i| self.huvud(i)).collect();
        let mut ut = vec![];
        // utom i evangelierna (2026-12-23): textrutans verkliga mått, och en bubbla täcker aldrig ett ansikte eller det som händer
        let gen = self.v.generellt; let kost = if gen { 60.0 } else { 6.0 };
        let mut tagna: Vec<(f32, f32, f32, f32)> = vec![if gen { bild::textruta_matt(&self.ruta, w, h) } else { (10.0, 10.0, w * 0.64, if self.ruta.is_empty() { 0.0 } else { h * 0.16 }) }];
        if self.v.referens.oppen > 0.0 { if let Some(hu) = self.v.referens.vem.and_then(|i| huvud_av(&self.v, &self.kam, i)) { tagna.push(referens::yta(w, h, hu.0)); } }
        let antal = huvuden.len(); let topp = huvuden.iter().map(|q| q.1 - q.2 * 1.8).fold(h * 0.45, f32::min); let mut huvuden = huvuden; if gen { if let Some((x, y, sc)) = effekt::blickpunkt(&self.v).and_then(|p| self.kam.proj(p)) { huvuden.push((x, y, (1.1 * sc).min(h * 0.14))); } }
        for (bi, b) in self.bubblor.iter_mut().enumerate() {
            let (bw, bh, _, _) = bild::bubbla_matt(&b.text, w, h);
            // röst utan kropp: "huvudet" är en punkt ovanför bildens mitt, och bubblan får ingen svans
            let hd = match b.vem { Some(v) => match huvud_av(&self.v, &self.kam, v) { Some(x) => Some(x), None => continue }, None => None };
            let (hx, hy, hr) = hd.unwrap_or((w / 2.0, h * 0.24, 0.0));
            let kand = [(hx - bw * 0.85, hy - hr * 1.6 - bh), (hx - bw / 2.0, hy - hr * 1.8 - bh), (hx - bw * 0.15, hy - hr * 1.6 - bh), (hx - hr * 1.6 - bw, hy - bh / 2.0), (hx + hr * 1.6, hy - bh / 2.0), (hx - bw / 2.0, hy + hr * 1.8)];
            let mut kand = kand.to_vec();
            if gen { for dy in [0.5f32, 1.0, 1.7] { for dx in [-1.3f32, -0.85, -0.5, -0.15, 0.3] { kand.push((hx + bw * dx, hy - hr * 1.6 - bh - bh * dy * 0.6)); } } for dy in [-0.9f32, 0.2, 0.8] { kand.push((hx - hr * 1.8 - bw, hy + bh * dy)); kand.push((hx + hr * 1.8, hy + bh * dy)); } for dx in [-1.0f32, 0.0] { kand.push((hx + bw * dx, hy + hr * 7.0)); } /* i himlen, ovanför alla huvuden */ for dx in [-0.85f32, -0.5, -0.15] { kand.insert(3, (hx + bw * dx, topp - bh - h * 0.03)); } }
            if self.v.referens.oppen > 0.0 { let q = referens::yta(w, h, hx); let x = if q.0 > hx { q.0 - bw - 8.0 } else { q.0 + q.2 + 8.0 }; for dy in [0.0f32, 0.25, 0.6] { kand.insert(0, (x, hy - hr * 1.7 - bh - bh * dy)); } }
            let mut bast = (f32::MAX, kand[0]);
            for (ki, (x, y)) in kand.iter().enumerate() {
                let (cx, cy) = (x.clamp(4.0, w - bw - 4.0), y.clamp(4.0, h - bh - 4.0));
                let mut c = ((cx - x).abs() + (cy - y).abs()) * 3.0 + ki as f32 * 8.0;
                for (ox, oy, or) in &huvuden { let ov = overlapp((cx, cy, bw, bh), (ox - or, oy - or, or * 2.0, or * 2.0)); c += ov * kost; }
                if gen { for (oi, (ox, oy, or)) in huvuden.iter().enumerate() { if oi < antal { c += overlapp((cx, cy, bw, bh), (ox - or * 1.4, oy + or, or * 2.8, or * 9.0)) * 9.0; } } }
                for t in &tagna { c += overlapp((cx, cy, bw, bh), *t) * if gen { 20.0 } else { 4.0 }; }
                if !b.ny { c += ((cx - b.lage.0).abs() + (cy - b.lage.1).abs()) * 0.6; }
                if c < bast.0 { bast = (c, (cx, cy)); }
            }
            if b.ny { b.lage = bast.1; b.ny = false; } else { b.lage.0 = mot(b.lage.0, bast.1 .0, 0.25, dt); b.lage.1 = mot(b.lage.1, bast.1 .1, 0.25, dt); }
            tagna.push((b.lage.0, b.lage.1, bw, bh));
            let _ = bi;
            ut.push(Bubbla { huvud: hd, text: b.text.clone(), visat: b.visat as usize, mork: b.mork, himmel: b.himmel, lage: b.lage, id: b.vem.map(|v| v as u32).unwrap_or(u32::MAX), rop: b.rop });
        }
        ut
    }
    fn huvud(&self, i: usize) -> Option<(f32, f32, f32)> { huvud_av(&self.v, &self.kam, i) }

    /// ritar en bild (SVG utan omslag) och lägger den i `ut`
    /// bara bubblornas placering, utan att bygga bilden (proven behöver lägen och bubblor, inte SVG)
    /// prov: tecken av bibeltexten som syns nu (utan versnumret)
    pub fn synliga_tecken(&self) -> usize { let d = &self.takter[self.k].delar; let hela: usize = d.iter().take(self.seg + (self.seg_t > 0.0) as usize).filter(|d| !d.tal).map(|d| d.text.chars().count()).sum(); let dolda = if self.ruta_visat == usize::MAX { 0 } else { self.ruta.chars().count().saturating_sub(self.ruta_visat) }; hela.saturating_sub(dolda) + self.bubblor.iter().map(|b| b.visat as usize).sum::<usize>() }
    pub fn huvuden(&self) -> Vec<(f32, f32, f32)> { (0..self.v.aktorer.len()).filter(|&i| self.v.aktorer[i].synlig && self.v.aktorer[i].slag == Slag::Person).filter_map(|i| self.huvud(i)).collect() }
    pub fn placerade(&mut self) -> Vec<Bubbla> { self.placera_bubblor(0.0) }
    pub fn ruta_text(&self) -> &str { &self.ruta }
    pub fn bara_bubblor(&mut self, dt: f32) { let _ = self.placera_bubblor(dt); }
    /// bilden som vanlig SVG (flyttade delar i <g transform>), för allt som sparar den
    pub fn rita_platt(&mut self, dt: f32) -> String { bild::platt(self.rita(dt)) }
    pub fn rita(&mut self, dt: f32) -> &str {
        let b = self.placera_bubblor(dt);
        let ruta = if self.ruta.is_empty() { None } else { Some(Textruta { text: self.ruta.clone(), visat: self.ruta_visat }) };
        self.ut = bild::rita(&self.v, &self.kam, &b, ruta.as_ref(), self.tona);
        self.ut.push_str(bild::LAGER);
        let mut sk = String::new(); self.rita_niva(&mut sk); if self.red { self.rita_red(&mut sk); } self.rita_sikte(&mut sk); self.ut.push_str(&sk);
        if self.klar() && self.serie[self.k].is_none() { self.serie[self.k] = Some(self.ut.clone()); }
        &self.ut
    }
    /// allt som ritas många gånger finns en gång här: bokstäverna och miljöns symboler (gen/miljo.rs)
    pub fn defs() -> String { format!("{}{}{}{}{}", serieverk::text::alla_glyf_defs(), gen::miljo::SYMBOLER, pensel::symboler(&recept::alla(), recept::LJUS), pensel::drag::symboler(KLAD_EGYPTEN), pensel::drag::symboler(KLAD_LOD)) + &docka::symboler() }

    // ---------------- redigeraren: styr den valda figuren ----------------
    /// Vem man får styra: lärjungar, folk, herdar – aldrig Jesus (och inte djuren).
    pub fn far_styras(&self, a: usize) -> bool { a < self.v.aktorer.len() && a != self.r.jesus && self.v.aktorer[a].slag == Slag::Person && self.v.aktorer[a].synlig && self.v.duva.map_or(true, |d| d.0 != a) }
    pub fn styr_vald(&mut self, tangenter: u32) {
        use kontroller::*;
        // bara den valda går efter tangenterna; den man släppte får inte bli kvar med en riktning. Bara hen: förut stannades alla, så i
        // webbläsaren kom ingen som flydde eller gick ut ur scenen någonstans (proven kör utan tangenter och såg det inte, 2026-12-22)
        let valt = self.valt;
        if self.styrd != valt { if let Some(ak) = self.v.aktorer.get_mut(self.styrd) { if matches!(ak.mal, Mal::Riktning(_)) { ak.mal = Mal::Ingen; } } self.styrd = usize::MAX; }
        self.siktat = None;
        if !self.far_styras(self.valt) { return; }
        let a = self.valt;
        self.siktat = self.siktat_foremal();
        // E / klick: släpp det man bär (där man siktar, om det är nära), annars ta upp det man siktar på, annars det närmaste inom 1,3 m
        if tangenter & ANVAND != 0 && !self.e_nere {
            let p = self.v.aktorer[a].pos; let vand = self.v.aktorer[a].vand;
            // uppe på ett tak siktar hårkorset på marken långt nedanför: där läggs saken framför fötterna. Saken hamnar på
            // golvet där (marken, ett tak, en låda), men aldrig högre upp än man själv står
            let dit = if p.y > 0.3 { None } else { self.sikte_pa_marken().filter(|q| (*q - p).plan().len() < 2.5) }.unwrap_or(v3(p.x + 0.5 * vand, 0.0, p.z));
            let golv = self.v.golv_y(dit.x, dit.z);
            let dit = if golv > p.y + 0.3 { v3(p.x, self.v.golv_y(p.x, p.z), p.z) } else { v3(dit.x, golv, dit.z) };
            if let Some(f) = self.v.foremal.iter_mut().find(|f| f.2 == Some(a)) { f.2 = None; f.0 = dit; }
            else if let Some(i) = self.siktat { self.v.foremal[i].2 = Some(a); self.v.aktorer[a].over = Some(Klipp::Lyfta); self.v.aktorer[a].landar = 0.35; }
            else if let Some(f) = self.v.foremal.iter_mut().filter(|f| f.2.is_none()).min_by(|x, y| (x.0 - p).plan().len().total_cmp(&(y.0 - p).plan().len())) { if (f.0 - p).plan().len() < 1.3 && (f.0.y - p.y).abs() < 1.0 { f.2 = Some(a); } }
        }
        self.e_nere = tangenter & ANVAND != 0;
        // Z: ligga ner / resa sig (växlar); C: huka så länge den hålls
        let z = tangenter & LIGGA != 0;
        { let ak = &mut self.v.aktorer[a]; if z && !self.z_nere { ak.hallning = if ak.hallning == 2 { 0 } else { 2 }; ak.sover = false; ak.over = None; }
          if ak.hallning != 2 { ak.hallning = if tangenter & HUKA != 0 { 1 } else { 0 }; } }
        self.z_nere = z;
        // när spelaren styr följer kameran den valda figuren (man kan gå långt bort, i förgrund och bakgrund)
        if tangenter & RIKTNING != 0 || self.bana { self.styr_t = 2.5; }
        let (mut dx, mut dz) = (0.0, 0.0);
        // vänster och höger (fram och bak) samtidigt: den som trycktes sist gäller, som i de flesta spel ("last input priority")
        let ny_ner = tangenter & !self.forra_tangenter;
        for (minus, plus, i) in [(VANSTER, HOGER, 0), (FRAM, BAK, 1)] { if ny_ner & minus != 0 { self.senast[i] = -1.0; } if ny_ner & plus != 0 { self.senast[i] = 1.0; } }
        self.forra_tangenter = tangenter;
        let axel = |minus: u32, plus: u32, senast: f32| match (tangenter & minus != 0, tangenter & plus != 0) { (true, true) => senast, (true, false) => -1.0, (false, true) => 1.0, _ => 0.0 };
        dx += axel(VANSTER, HOGER, self.senast[0]); dz += axel(FRAM, BAK, self.senast[1]);
        // gående: kameran som man dragit med höger musknapp glider tillbaka till figuren
        if tangenter & RIKTNING != 0 { self.kam_skjut = self.kam_skjut * (1.0 - (DT / 0.5)).max(0.0); }
        // den som sitter i båten kliver bara ur när båten ligger vid land, och då upp på stranden (aldrig ut i sjön)
        if (dx != 0.0 || dz != 0.0) && self.v.aktorer[a].ombord.is_some() && self.r.har_bat() {
            let b = &self.v.batar[self.r.bat];
            let land = [v3(b.pos.x + b.langd * 0.6, 0.0, b.pos.z), v3(b.pos.x, 0.0, b.pos.z + b.bredd + 0.6)].into_iter().find(|p| !i_vatten(self.v.plats, p.x, p.z));
            match land { Some(p) if b.fart.abs() < 0.2 => { self.teleport(a, p); self.v.aktorer[a].ombord = None; } _ => return }
        }
        let ak = &mut self.v.aktorer[a];
        if dx != 0.0 || dz != 0.0 { self.styrd = a; ak.over = None; ak.sover = false; ak.mal = Mal::Riktning(v3(dx, 0.0, dz)); ak.springer = tangenter & SPRINGA != 0 && ak.hallning == 0; }
        else if self.styrd == a && matches!(ak.mal, Mal::Riktning(_)) && ak.slag == Slag::Person { self.styrd = usize::MAX; ak.mal = Mal::Ingen; ak.vel.x *= 0.25; ak.vel.z *= 0.25; if !self.bana { let t = &self.takter[self.k]; self.rattelser.push(format!("{} {}:{} {} står vid x={:.1} z={:.1}", self.bok, t.kap, t.vers, ak.namn, ak.pos.x, ak.pos.z)); } }
        // hopp: från marken; den som ligger reser sig först, den som hukar tar sats (högre hopp)
        // hopp: nytt tryck sparas 0,12 s (buffert); från marken eller upp till 0,1 s efter en kant (coyote time)
        let nytt = tangenter & HOPPA != 0 && !self.hopp_nere;
        if nytt { self.hopp_buffert = 0.12; } else { self.hopp_buffert = (self.hopp_buffert - DT).max(0.0); }
        if ak.mark { self.coyote = 0.1; } else { self.coyote = (self.coyote - DT).max(0.0); }
        if self.hopp_buffert > 0.0 && (ak.mark || self.coyote > 0.0) && ak.vy <= 0.0 {
            if ak.hallning == 2 { ak.hallning = 0; } else { ak.vy = if ak.hallning == 1 { 7.2 } else { 6.0 }; ak.hallning = 0; ak.mark = false; self.hopp_haller = true; }
            self.hopp_buffert = 0.0; self.coyote = 0.0;
        }
        if self.hopp_haller && (ak.vy <= 0.0 || ak.mark) { self.hopp_haller = false; }
        if self.hopp_haller && tangenter & HOPPA == 0 { ak.vy *= 0.5; self.hopp_haller = false; }
        self.hopp_nere = tangenter & HOPPA != 0;
    }
    /// hårkorsets punkt på marken (y = 0), om musen pekar under horisonten
    pub fn sikte_pa_marken(&self) -> Option<V3> {
        let (sx, sy) = self.sikte?;
        self.kam.mot_marken(sx, sy)
    }
    /// föremålet man siktar på: lös, inom 2,5 m från figuren och nära hårkorset i bilden (det närmaste i bilden vinner)
    fn siktat_foremal(&self) -> Option<usize> {
        let (sx, sy) = self.sikte?;
        let p = self.v.aktorer.get(self.valt)?.pos;
        self.v.foremal.iter().enumerate().filter(|(_, f)| f.2.is_none() && (f.0 - p).plan().len() < 2.5)
            .filter_map(|(i, f)| { let (x, y, sc) = self.kam.proj(f.0)?; let d = ((x - sx).powi(2) + (y - sy + 0.15 * sc).powi(2)).sqrt(); (d < (0.45 * sc).max(28.0)).then_some((i, d)) })
            .min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i)
    }
    /// hårkorset och det man siktar på (eget lager: det rör sig med musen)
    fn rita_sikte(&self, s: &mut String) {
        use std::fmt::Write;
        let Some((x, y)) = self.sikte else { return };
        // alltid när musen är över bilden: muspekaren är dold där (2026-12-22: förut försvann siktet när ingen figur var vald)
        let n = |v: f32| (v * 10.0).round() / 10.0;
        if let Some(i) = self.siktat { if let Some((fx, fy, sc)) = self.kam.proj(self.v.foremal[i].0) {
            let r = (0.32 * sc).max(14.0);
            let _ = write!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="none" stroke="#fff3c4" stroke-width="3" stroke-dasharray="6 4"/>"##, n(fx), n(fy - r * 0.35), n(r), n(r * 0.75));
            let _ = write!(s, r##"<g transform="translate({} {})"><rect x="-38" y="-14" width="76" height="22" rx="6" fill="#2a211c" opacity=".8"/><text x="0" y="2" font-size="13" font-family="sans-serif" fill="#fff3c4" text-anchor="middle">E: ta upp</text></g>"##, n(fx), n(fy - r * 1.3));
        } }
        let c = if self.siktat.is_some() { "#fff3c4" } else { "#ffffff" };
        let _ = write!(s, r##"<g transform="translate({} {})" stroke-linecap="round"><path d="M-14 0h8M6 0h8M0 -14v8M0 6v8" stroke="#2a211c" stroke-width="5" opacity=".55"/><path d="M-14 0h8M6 0h8M0 -14v8M0 6v8" stroke="{c}" stroke-width="2"/><circle r="1.6" fill="{c}"/></g>"##, n(x), n(y));
    }
    /// alltid en figur (2026-12-15, B4: "du ska inte behöva klicka på den första gången, sen ska man kunna gå ut … cancel
    /// character"): har spelaren inte släppt figuren och ingen går att styra, väljs den som står närmast bildens mitt
    /// (aldrig Jesus, bara den som syns). Väljs ingen (ingen i bild) görs ett nytt försök nästa bild.
    pub fn valj_standard(&mut self) {
        if self.slappt || self.far_styras(self.valt) { return; }
        let mitt = self.kam.w / 2.0;
        let i = (0..self.v.aktorer.len()).filter(|&i| self.far_styras(i))
            .filter_map(|i| { let (x, _, _) = self.kam.proj(self.v.aktorer[i].pos)?; (x > 0.0 && x < self.kam.w).then_some((i, (x - mitt).abs())) })
            .min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i);
        if let Some(i) = i { self.valt = i; }
    }
    /// "släpp figur": ingen vald tills spelaren väljer igen (Tab)
    pub fn slapp(&mut self) {
        if let Some(ak) = self.v.aktorer.get_mut(self.valt) { if matches!(ak.mal, Mal::Riktning(_)) { ak.mal = Mal::Ingen; } }
        self.valt = usize::MAX; self.slappt = true; self.styr_t = 0.0;
    }
    pub fn valj_nasta(&mut self) {
        self.slappt = false;
        // den man släpper stannar (annars går den vidare i all oändlighet med den sista riktningen)
        if let Some(ak) = self.v.aktorer.get_mut(self.valt) { if matches!(ak.mal, Mal::Riktning(_)) { ak.mal = Mal::Ingen; } }
        let n = self.v.aktorer.len();
        let start = if self.valt >= n { n - 1 } else { self.valt };
        for k in 1..=n { let i = (start + k) % n; if self.far_styras(i) { self.valt = i; return; } }
        self.valt = usize::MAX;
    }
}

fn overlapp(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> f32 {
    let ox = (a.0 + a.2).min(b.0 + b.2) - a.0.max(b.0); let oy = (a.1 + a.3).min(b.1 + b.3) - a.1.max(b.1);
    if ox > 0.0 && oy > 0.0 { ox * oy / (b.2 * b.3).max(1.0) * 100.0 } else { 0.0 }
}
/// huvudets skärmläge och radie (px) för en figur, ur skelettet
pub fn huvud_av(v: &Varld, k: &Kamera, i: usize) -> Option<(f32, f32, f32)> {
    let a = &v.aktorer[i];
    let (x, y, sc) = k.proj(a.pos)?;
    if a.slag == Slag::Svin { return Some((x + a.vand * 0.5 * sc, y - 0.46 * sc, 0.16 * sc)); }
    let l = rigg::leder(&v.pose(i));
    Some((x + a.vand * l.huvud.0 * sc / 100.0, y - l.huvud.1 * sc / 100.0, 0.13 * sc))
}

// ---------------- WebAssembly: utan bindgen, ett litet C-gränssnitt ----------------
static mut SPEL: Option<Spel> = None;
static mut TEXT: String = String::new();
#[allow(static_mut_refs)]
fn spel() -> &'static mut Spel { unsafe { SPEL.as_mut().expect("init") } }
#[allow(static_mut_refs)]
fn satt_text(s: String) { unsafe { TEXT = s; } }
/// tecken med pauser: komma ≈ 5 tecken, punkt ≈ 11 (prov mot riktig läsning återstår)
fn paus(c: char) -> f32 { match c { ',' => 5.0, ';' | ':' => 7.0, '.' | '!' | '?' => 11.0, _ => 0.0 } }
fn ljudvikt(t: &str) -> f32 { t.chars().map(|c| 1.0 + paus(c)).sum() }
/// hur många tecken som ska synas när rösten hunnit `kvar` (vikt) in i texten: alltid hela ord, ordet som läses är med
fn lasta_tecken(t: &str, kvar: f32) -> usize { let (mut s, mut ut, mut syns, mut fore) = (0.0, 0, false, ' '); for (i, c) in t.chars().enumerate() { if !c.is_whitespace() { if fore.is_whitespace() { syns = s <= kvar; } if syns { ut = i + 1; } } s += 1.0 + paus(c); fore = c; } ut }
#[test] fn hela_ord() { let t = "I dagarna då"; assert_eq!(lasta_tecken(t, 0.0), 1); assert_eq!(lasta_tecken(t, 3.0), 9); assert_eq!(lasta_tecken(t, 99.0), t.chars().count()); }
#[no_mangle] pub extern "C" fn init(w: f32, h: f32) { unsafe { SPEL = Some(Spel::ny(w, h)); } }
#[no_mangle] pub extern "C" fn tick(dt_ms: f32, tangenter: u32) { let tangenter = matprov::fore(dt_ms, tangenter); let s = spel(); if !s.nivaer_pa { s.nivaer_pa = true; let k = s.k; if !s.bana { s.niva_vantar = s.niva_for_takt(k); } } if !s.bana && !s.red { s.valj_standard(); } s.styr_vald(if s.red { kontroller::SLAPP } else { tangenter }); s.tick(dt_ms / 1000.0, false); let r = s.rita(dt_ms / 1000.0).to_string(); satt_text(r); }
#[no_mangle] pub extern "C" fn slapp() { spel().slapp(); }
#[no_mangle] pub extern "C" fn textstorlek(f: f32) { bild::satt_textskala(f); }
#[no_mangle] pub extern "C" fn nasta() { spel().nasta(); }
#[no_mangle] pub extern "C" fn forra() { spel().forra(); }
#[no_mangle] pub extern "C" fn spela(pa: u32) { spel().spelar = pa != 0; }
#[no_mangle] pub extern "C" fn valj() { spel().valj_nasta(); }
#[no_mangle] pub extern "C" fn bana() { let s = spel(); let (w, h) = (s.kam.w, s.kam.h); unsafe { SPEL = Some(Spel::ny_bana(w, h)); } }
/// en av KLAD-scenerna (design/dockor.rs: SCENER)
#[no_mangle] pub extern "C" fn dockscen(i: u32) { let s = spel(); let (w, h) = (s.kam.w, s.kam.h); unsafe { SPEL = Some(Spel::ny_dockscen(w, h, i as usize)); } }
/// inställningen KLAD-figurer i filmen
#[no_mangle] pub extern "C" fn dockor_i_filmen(pa: u32) { docka::I_FILMEN.store(pa != 0, std::sync::atomic::Ordering::Relaxed); }
#[no_mangle] pub extern "C" fn klatterbana() { let s = spel(); let (w, h) = (s.kam.w, s.kam.h); unsafe { SPEL = Some(Spel::ny_klatterbana(w, h)); } }
/// höger musknapp dragen (px): kameran följer musen åt motsatt håll, som när man drar i en karta
#[no_mangle] pub extern "C" fn kam_dra(dx: f32, dy: f32) { let s = spel(); let m = (s.kam_d * s.zoom).max(3.0) / s.kam.f; /* meter per pixel ungefär där figuren står */ let fore = s.kam_skjut; s.kam_skjut = v3((s.kam_skjut.x - dx * m).clamp(-60.0, 60.0), (s.kam_skjut.y + dy * m).clamp(-1.0, 60.0) /* högre upp (var 12) */, s.kam_skjut.z); /* kameran följer handen direkt; förut bytte den dessutom till den valda figuren medan man drog */ s.kam.pos = s.kam.pos + v3(s.kam_skjut.x - fore.x, s.kam_skjut.y - fore.y, 0.0); }
#[no_mangle] pub extern "C" fn red_vaxla() { spel().red_vaxla(); }
#[no_mangle] pub extern "C" fn ar_red() -> u32 { spel().red as u32 }
#[no_mangle] pub extern "C" fn red_klick(x: f32, y: f32) -> u32 { spel().red_klick(x, y) as u32 }
#[no_mangle] pub extern "C" fn red_dra(x: f32, y: f32) { spel().red_dra(x, y); }
#[no_mangle] pub extern "C" fn red_valt() -> u32 { match spel().red_val { None => 0, Some(redigera::RObj::Block(_)) => 1, _ => 2 } }
#[no_mangle] pub extern "C" fn red_slapp() { spel().red_slapp(); }
#[no_mangle] pub extern "C" fn red_hojd(steg: f32) { spel().red_hojd(steg); }
#[no_mangle] pub extern "C" fn red_placera(i: u32) { spel().red_placera(i as usize); }
#[no_mangle] pub extern "C" fn red_ta_bort() { spel().red_ta_bort(); }
#[no_mangle] pub extern "C" fn red_angra() { spel().red_angra(); }
#[no_mangle] pub extern "C" fn red_foresla() { let t = spel().red_foresla(); satt_text(t); }
#[no_mangle] pub extern "C" fn red_valj(i: u32) { spel().red_valj(i as usize); }
#[no_mangle] pub extern "C" fn red_text() { let t = spel().red_text(); satt_text(t); }
#[no_mangle] pub extern "C" fn ar_bana() -> u32 { spel().bana as u32 }
#[no_mangle] pub extern "C" fn sikte(x: f32, y: f32) { spel().sikte = if x < 0.0 { None } else { Some((x, y)) }; }
#[no_mangle] pub extern "C" fn defs() { satt_text(Spel::defs()); }
#[no_mangle] pub extern "C" fn info() { let s = spel(); let namn = if s.far_styras(s.valt) { let a = &s.v.aktorer[s.valt]; format!("{}{}", a.namn, if a.ombord.is_some() { " (i båten – kliver ur när båten ligger vid land)" } else { "" }) } else { "ingen (Tab väljer)".into() }; satt_text(format!("{}\t{}/{}\t{}\t{}\t{}", s.rubrik(), s.k + 1, s.takter.len(), if s.klar() { "klar" } else { "" }, namn, s.rattelser.join("\n"))); }
#[no_mangle] pub extern "C" fn kapitel(n: u32) { spel().kapitel(n); }
/// till en vers (menyn "Effekterna i scenerna", sidans ?vers=K:V); finns inte versen: den närmast före
#[no_mangle] pub extern "C" fn ga_till(kap: u32, vers: u32) { let s = spel(); if let Some(i) = s.takter.iter().rposition(|t| (t.kap as u32, t.vers as u32) <= (kap, vers)) { s.hoppa(i); } }
/// ett ögonblick i en vers (länken #joh-3-16@4.5): versens början, och spelet framåt `sek` sekunder utan att rita
#[no_mangle] pub extern "C" fn ga_till_tid(kap: u32, vers: u32, sek: f32) { ga_till(kap, vers); let s = spel(); let pa = std::mem::replace(&mut s.spelar, false); let k = s.k; let mut n = 0; while s.tt < sek.min(60.0) && s.k == k && n < 60 * 90 { s.tick(1.0 / 60.0, false); n += 1; } s.spelar = pa; }
/// sekunder in i versen
#[no_mangle] pub extern "C" fn vers_tid() -> f32 { spel().tt }
#[no_mangle] pub extern "C" fn kapitel_antal() -> u32 { spel().takter.iter().map(|t| t.kap).max().unwrap_or(1) }
/// uppläsningen: var rösten är (kapitel, vers, 0–1); kapitel 0: ingen uppläsning
#[no_mangle] pub extern "C" fn ljud(kap: u32, vers: u32, andel: f32) { spel().folj_ljudet(if kap == 0 { None } else { Some((kap, vers, andel)) }); }
/// hur länge versen tar att läsa, i tecken med pauser (0: versen finns inte)
#[no_mangle] pub extern "C" fn vers_vikt(kap: u32, vers: u32) -> f32 { spel().takter.iter().filter(|t| (t.kap, t.vers) == (kap, vers)).flat_map(|t| t.delar.iter()).map(|d| ljudvikt(&d.text)).sum() }
/// versens första ord, för synkningen
#[no_mangle] pub extern "C" fn vers_borjan(kap: u32, vers: u32) { let t = spel().takter.iter().find(|t| (t.kap, t.vers) == (kap, vers)).map(|t| t.delar.iter().map(|d| d.text.as_str()).collect::<Vec<_>>().join(" ").split_whitespace().take(5).collect::<Vec<_>>().join(" ")).unwrap_or_default(); satt_text(t); }
/// versen man är på, för "Fortsätt där du slutade"
#[no_mangle] pub extern "C" fn vers_nu() -> u32 { let s = spel(); s.takter[s.k].vers as u32 }
#[no_mangle] pub extern "C" fn kapitel_nu() -> u32 { let s = spel(); s.takter[s.k].kap }
// kartan (src/karta.rs): sidan skickar musen, spelet ritar kartan som SVG-text
static mut KARTA: Option<karta::Vy> = None;
#[allow(static_mut_refs)]
fn karta_rita() { if let Some(v) = unsafe { KARTA.as_ref() } { satt_text(v.svg()); } }
#[allow(static_mut_refs)]
#[no_mangle] pub extern "C" fn karta_oppna(w: f32, h: f32) { let s = spel(); let (bok, kap, vers, rubrik) = if s.bana || s.takter.is_empty() { (String::new(), 0, 0, "Bibelns länder".to_string()) } else { let t = &s.takter[s.k]; (s.bok.clone(), t.kap, t.vers, s.rubrik()) }; unsafe { KARTA = Some(karta::Vy::over(&bok, kap, vers, rubrik, w, h)); } karta_rita(); }
#[allow(static_mut_refs)]
#[no_mangle] pub extern "C" fn karta_dra(dx: f32, dy: f32) { if let Some(v) = unsafe { KARTA.as_mut() } { v.dra(dx, dy); } karta_rita(); }
#[allow(static_mut_refs)]
#[no_mangle] pub extern "C" fn karta_zooma(f: f32, x: f32, y: f32) { if let Some(v) = unsafe { KARTA.as_mut() } { v.zooma(f, x, y); } karta_rita(); }
#[allow(static_mut_refs)]
#[no_mangle] pub extern "C" fn karta_hem() { if let Some(v) = unsafe { KARTA.as_mut() } { v.hem(); } karta_rita(); }
#[no_mangle] pub extern "C" fn zooma(faktor: f32) { let s = spel(); s.zoom_mal = Some((s.zoom_mal.unwrap_or(s.zoom) * faktor).clamp(0.25, 10.0)); /* 2026-12-15: längre ut under provtiden (var 3.0) */ }
#[no_mangle] pub extern "C" fn serie() {
    // serien för kapitlet man är i (hela boken är för stor för en sida)
    let s = spel(); let (w, h) = (s.kam.w, s.kam.h); let kap = s.takter[s.k].kap;
    let mut t = Spel::med_takter(w, h, s.takter.clone()); t.bok = s.bok.clone();
    t.kapitel(kap);
    let mut ut = String::new();
    loop {
        let start = t.k; let mut n = 0;
        while t.k == start && !t.klar() && n < 60 * 40 { t.tick(DT, false); n += 1; }
        for _ in 0..20 { t.tick(DT, false); }
        let bild = t.rita_platt(DT);
        ut.push_str(&format!("<figure><svg viewBox=\"0 0 {} {}\">{}</svg><figcaption>{}</figcaption></figure>", w, h, bild, t.rubrik()));
        if t.k + 1 >= t.takter.len() || t.takter[t.k + 1].kap != kap { break; }
        t.nasta();
    }
    satt_text(ut);
}
// en bok som data: laddaren skriver "BOK\n" + manuset i bufferten och anropar ladda (svar: antal takter, 0 = fel)
static mut IN: Vec<u8> = Vec::new();
#[allow(static_mut_refs)]
#[no_mangle] pub extern "C" fn in_buffert(n: usize) -> *mut u8 { unsafe { IN = vec![0; n]; IN.as_mut_ptr() } }
#[allow(static_mut_refs)]
#[no_mangle] pub extern "C" fn ladda() -> u32 {
    let text = unsafe { String::from_utf8_lossy(&IN).into_owned() };
    let (bok, manus) = text.split_once('\n').unwrap_or(("", ""));
    let (w, h) = { let s = spel(); (s.kam.w, s.kam.h) };
    match Spel::ur_manus(w, h, bok.trim(), manus) { Some(s) => { let n = s.takter.len() as u32; unsafe { SPEL = Some(s); IN = Vec::new(); } n } None => 0 }
}
#[allow(static_mut_refs)]
/// böckerna som den öppna bokens rullar hämtar sina scener ur, med mellanslag emellan (sidan packar upp dem och anropar ref_ladda)
#[no_mangle] pub extern "C" fn ref_bocker() { satt_text(referens::bocker(&spel().takter)); }
/// en sådan bok, i samma form som till ladda (BOK, ny rad, manuset): scenerna klipps ut och boken släpps
#[allow(static_mut_refs)]
#[no_mangle] pub extern "C" fn ref_ladda() { let text = unsafe { String::from_utf8_lossy(&std::mem::take(&mut IN)).into_owned() }; let (bok, manus) = text.split_once('\n').unwrap_or(("", "")); let t = Spel::takter_ur_manus(bok.trim(), manus); referens::ta_emot(bok.trim(), t, &spel().takter); regi::satt_bok(&spel().bok); }
#[no_mangle] pub extern "C" fn text_ptr() -> *const u8 { unsafe { TEXT.as_ptr() } }
#[allow(static_mut_refs)]
#[no_mangle] pub extern "C" fn text_len() -> usize { unsafe { TEXT.len() } }

/// bokens svenska namn ur boklistan (../bibel/data/bocker.tsv: id, namn, förkortning)
pub fn bokens_namn(id: &str) -> &'static str {
    include_str!("../../../bibel/data/bocker.tsv").lines().find_map(|l| { let mut f = l.split('\t'); (f.next()? == id).then(|| f.next()).flatten() }).unwrap_or("")
}

/// En spelbar stund i berättelsen (design/nivaer.rs): figuren "Du" dyker upp, ett mål i bilden, ibland saker att bära
/// eller vakter att smyga förbi. Takten väntar tills målet är nått; Nästa hoppar över. Utgången ändras aldrig.
pub struct Niva { pub forra_plats: Option<Plats>, pub zoom: f32, pub mall: usize, pub du: usize, pub start: V3, pub mal: V3, pub vakter: Vec<usize>, pub folk: Vec<usize>, pub saker: Vec<usize>, pub klar: bool, pub sedd: f32 }

impl Spel {
    /// mallen för takten (bok, kapitel, vers) om stunden är spelbar
    pub fn niva_for_takt(&self, k: usize) -> Option<usize> {
        let t = self.takter.get(k)?;
        gen::nivaer::NIVAER.iter().find(|n| n.0 == self.bok && n.1 as u32 == t.kap && n.2 as u32 == t.vers).map(|n| n.3 as usize)
    }
    /// bygger nivån i den värld som står (anropas när platsbytet är klart)
    fn bygg_niva(&mut self, mall: usize) {
        let m = &nivaer::MALLAR[mall];
        // nivån utomhus på en annan plats: världen byggs om med takten (samma roller), och platsen tas tillbaka efteråt
        let mut forra_plats = None;
        if !m.plats.is_empty() { if let Some(t) = crate::plats::PLATSER.iter().position(|p| p.namn == m.plats) { let p = Plats::Typ(t as u8); if self.v.plats != p { forra_plats = Some(self.v.plats); self.v = Varld::ny(p, "niva"); self.r = bygg_scen(&mut self.v, &self.takter, self.k, p); self.v.forbered(); self.forsta_bild = true; if bild::gl_lage_pa() { self.tona = 1.0; self.varma = 36; webgl::VANTAR.store(1, std::sync::atomic::Ordering::Relaxed); } } } }
        let x0 = self.v.aktorer.iter().filter(|a| a.synlig && a.slag == Slag::Person).map(|a| a.pos.x).fold(f32::MAX, f32::min);
        let x0 = if x0 == f32::MAX { self.kam.pos.x } else { x0 } - if m.bygge { 16.5 } else { 5.0 }; // huset med trappan (13,6 m) står till vänster om scenens folk, annars stänger de trappans fot
        let start = v3(x0, 0.0, -1.0);
        let mut mal = v3(x0 + m.langd, 0.0, -2.5);
        if m.bygge {
            // stenblock i trappsteg (0,6 m, 1,2 m), en låda (1,8 m) mot husets vägg, huset 2,6 m med platt tak; ett hopp når 1 m, ett hopp ur huk 1,4 m
            let z = -3.2;
            // svårare (2026-12-08): luckor mellan blocken (faller man ner börjar man nerifrån), stenen 0,9 m, lådan 1,4 m, taket 2,6 m:
            // sista klivet (1,2 m) går bara med hopp ur huk (1,4 m)
            self.v.lagg_block(v3(x0 + 3.5, 0.45, z), v3(0.7, 0.45, 1.0), varld::STEN); // bredare och djupare sten (2026-12-08)
            self.v.lagg_block(v3(x0 + 6.25, 0.7, z - 0.2), v3(0.55, 0.7, 0.6), varld::LADA);
            self.v.lagg_block(v3(x0 + 10.0, 1.3, -5.5), v3(3.1, 1.3, 2.6), varld::HUS);
            // trappan längs husets framsida, från högra hörnet upp till taket (2,6 m)
            self.v.lagg_trappa(v3(x0 + 13.1, 0.0, -2.6), 2.6, -1.0, 0.6);
            mal = v3(x0 + 9.5, 2.6, -5.0);
        }
        let ut = utseende::utseende_ur("man, kort skägg, blå tunika, brun mantel, barhuvad", "Du").unwrap_or_else(|| self.v.aktorer[0].ut.clone());
        let du = self.v.ny_aktor("Du", Slag::Person, ut.clone(), start);
        let mut vakter = vec![];
        if m.vakter { for i in 0..3 { let u = utseende::utseende_ur("man, soldat, röd tunika, hjälm", "Vakten").unwrap_or_else(|| ut.clone()); let a = self.v.ny_aktor("Vakten", Slag::Person, u, v3(x0 + 9.0 + i as f32 * 7.0, 0.0, -2.0 - (i % 2) as f32 * 1.5)); self.v.aktorer[a].vand = -1.0; vakter.push(a); } }
        // folket framför dörren (Mark 2:2): de står i vägen
        let mut folk = vec![];
        if m.bygge { for i in 0..8 { let u = utseende::utseende_ur(if i % 3 == 1 { "kvinna, grå tunika, huvudduk" } else { "man, skägg, brun tunika" }, "Folket").unwrap_or_else(|| ut.clone()); let a = self.v.ny_aktor("Folket", Slag::Person, u, v3(x0 + 8.0 + (i / 2) as f32 * 0.6 + (i % 2) as f32 * 0.3, 0.0, -2.05 - (i % 2) as f32 * 0.55)); self.v.aktorer[a].vand = if i % 3 == 0 { -1.0 } else { 1.0 }; folk.push(a); } }
        let mut saker = vec![];
        for i in 0..m.antal as usize { saker.push(self.v.foremal.len()); self.v.foremal.push((v3(x0 + 1.5 + i as f32 * 1.3, 0.0, -0.3 - (i % 3) as f32 * 1.3), m.sak, None)); }
        self.v.forbered();
        self.valt = du; self.styr_t = 2.5;
        let zoom = self.zoom; self.zoom = self.zoom.max(1.6);
        self.niva = Some(Niva { forra_plats, zoom, mall, du, start, mal, vakter, folk, saker, klar: false, sedd: 0.0 });
    }
    /// nivån tas bort (ny takt): figuren, vakterna och sakerna försvinner
    fn avsluta_niva(&mut self) {
        self.v.malflagga = None;
        if let Some(n) = self.niva.take() {
            self.zoom = n.zoom;
            if let Some(p) = n.forra_plats { self.byte = Some(p); }
            for a in std::iter::once(n.du).chain(n.vakter.iter().copied()).chain(n.folk.iter().copied()) { if let Some(ak) = self.v.aktorer.get_mut(a) { ak.synlig = false; ak.mal = Mal::Ingen; } }
            let mut s = n.saker.clone(); s.sort(); for i in s.into_iter().rev() { if i < self.v.foremal.len() { self.v.foremal.remove(i); } }
            if self.valt == n.du { self.valt = usize::MAX; }
        }
    }
    /// varje steg: målet nått? vakterna ser den som står upp nära dem
    fn niva_steg(&mut self, dt: f32) {
        if let Some(mall) = self.niva_vantar { if self.byte.is_none() { self.niva_vantar = None; self.bygg_niva(mall); } }
        let Some(n) = self.niva.as_mut() else { return };
        let m = &nivaer::MALLAR[n.mall];
        self.styr_t = 2.5;
        let p = self.v.aktorer[n.du].pos;
        n.sedd = (n.sedd - dt).max(0.0);
        if !n.klar && n.vakter.iter().any(|&g| (self.v.aktorer[g].pos - p).plan().len() < 3.0) && self.v.aktorer[n.du].hallning == 0 {
            n.sedd = 2.0;
            let s = n.start; let du = n.du;
            for f in self.v.foremal.iter_mut() { if f.2 == Some(du) { f.2 = None; } }
            self.teleport(du, s);
            return;
        }
        self.v.malflagga = Some((n.mal, n.klar));
        if n.klar { return; }
        n.klar = match m.satt {
            nivaer::Satt::Na => (p - n.mal).plan().len() < if n.mal.y > 0.0 { 2.4 } else { 1.6 } && p.y > n.mal.y - 0.3,
            nivaer::Satt::Bara => n.saker.iter().filter(|&&i| self.v.foremal.get(i).map(|f| f.2.is_none() && (f.0 - n.mal).plan().len() < 2.0 && f.0.y > n.mal.y - 0.5).unwrap_or(false)).count() >= m.antal as usize,
        };
    }
    /// hur många saker som är framme (Satt::Bara)
    pub fn niva_framme(&self) -> usize {
        self.niva.as_ref().map(|n| n.saker.iter().filter(|&&i| self.v.foremal.get(i).map(|f| f.2.is_none() && (f.0 - n.mal).plan().len() < 2.0 && f.0.y > n.mal.y - 0.5).unwrap_or(false)).count()).unwrap_or(0)
    }
    /// målet i bilden och rutan med uppgiften (i hårkorsets lager)
    fn rita_niva(&self, s: &mut String) {
        use std::fmt::Write;
        let Some(n) = self.niva.as_ref() else { return };
        let m = &nivaer::MALLAR[n.mall];
        let r = |v: f32| (v * 10.0).round() / 10.0;
        for &g in &n.vakter { if let Some((x, y, sc)) = self.kam.proj(self.v.aktorer[g].pos) { let _ = write!(s, r##"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="#c0392b" opacity=".13" stroke="#c0392b" stroke-dasharray="8 6" stroke-width="2"/>"##, r(x), r(y), r(3.0 * sc), r(0.9 * sc)); } }
        let rad = if n.klar { "Klart! Tryck Nästa (eller vänta) för att gå vidare".to_string() }
            else if n.sedd > 0.0 { "Vakten såg dig – börja om (huka: C, ligg: Z)".to_string() }
            else if m.satt == nivaer::Satt::Bara { format!("{} · {}/{}", m.mal, self.niva_framme(), m.antal) } else { m.mal.to_string() };
        let b = serieverk::text::bredd(&rad, 17.0) * 1.12 + 28.0;
        let _ = write!(s, r##"<g transform="translate({} {})"><rect x="{}" y="-20" width="{}" height="32" rx="8" fill="#2a211c" opacity=".85"/><text x="0" y="2" font-size="17" font-family="sans-serif" fill="#fff3c4" text-anchor="middle" textLength="{}" lengthAdjust="spacingAndGlyphs">{}</text></g>"##, r(self.kam.w / 2.0), r(self.kam.h - 34.0), r(-b / 2.0), r(b), r(b - 28.0), rad);
    }
}

impl Spel {
    /// En bana ur redigerarens text ("Skicka"): staden, figuren Du vid START, blocken, sakerna och målet.
    pub fn ny_bana_ur_text(w: f32, h: f32, text: &str) -> Spel {
        let mut s = Spel::ny_klatterbana(w, h);
        s.v.block.clear(); s.v.bygg_om_block(); s.v.foremal.clear();
        // ingen bädd och inget folk: banan ur text har bara block, saker och flaggan (mallen "taken")
        if let Some(n) = s.niva.as_mut() { n.saker.clear(); let folk = std::mem::take(&mut n.folk); if let Some(i) = nivaer::MALLAR.iter().position(|m| m.namn == "taken") { n.mall = i; } for a in folk { s.v.aktorer[a].synlig = false; s.teleport(a, v3(-900.0, 0.0, -50.0)); } }
        s.tillampa_text(text);
        s
    }
}
#[no_mangle] pub extern "C" fn bana_ur(i: u32) { let s = spel(); let (w, h) = (s.kam.w, s.kam.h); if let Some((_, t)) = banor::BANOR.get(i as usize) { unsafe { SPEL = Some(Spel::ny_bana_ur_text(w, h, t)); } } }

/// bildrutans text (nativt prov)
#[allow(static_mut_refs)]
/// prov: spela det här spelet som sidan gör
pub fn satt_spel(s: Spel) { unsafe { SPEL = Some(s); } }
pub fn spel_rs() -> &'static mut Spel { spel() }
pub fn text_rs() -> String { unsafe { TEXT.clone() } }

/// nativt prov: bildens text i SVG-läget för samma läge (utan att spelet går framåt)
#[cfg(not(target_arch = "wasm32"))]
pub fn rita_nu() -> String { spel().rita(0.0).to_string() }

/// nativt prov: som tick, men tiden för spelets steg och för bildens text var för sig (ms)
#[cfg(not(target_arch = "wasm32"))]
pub fn tick_delat(dt_ms: f32, tangenter: u32) -> (f64, f64) { let tangenter = matprov::fore(dt_ms, tangenter); let s = spel(); s.styr_vald(tangenter); let t0 = std::time::Instant::now(); s.tick(dt_ms / 1000.0, false); let a = t0.elapsed().as_secs_f64() * 1000.0; let t1 = std::time::Instant::now(); let r = s.rita(dt_ms / 1000.0).to_string(); let b = t1.elapsed().as_secs_f64() * 1000.0; satt_text(r); (a, b) }

/// nativt prov: bana nr ur design/banor.rs som det globala spelet (som när man väljer den i menyn)
#[cfg(not(target_arch = "wasm32"))]
#[allow(static_mut_refs)]
pub fn ladda_bana(nr: usize) { let (w, h) = (1280.0, 720.0); unsafe { SPEL = Some(Spel::ny_bana_ur_text(w, h, banor::BANOR[nr].1)); } }
