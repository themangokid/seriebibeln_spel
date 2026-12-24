//! Världen: platser, fysik (Rapier), aktörer med karaktärskontroller och styrbeteenden (Reynolds),
//! båtar som gungar på Gerstnervågor, partiklar (regn, skum, mörker, stänk) och saker som går sönder (kedjor).
use crate::rigg::{Klipp, Pose, Utseende};
use crate::v3::*;
use rapier3d::control::{CharacterLength, KinematicCharacterController};
use rapier3d::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
/// Strand, Sjo och Gerasa har egna byggare (båtar, klippa, gravar); Typ(i) är en plats ur platstabellen
/// (design/platser.rs) som byggs generiskt: plan mark, ev. vatten längst bak, inne = väggar.
pub enum Plats { Strand, Sjo, Gerasa, Typ(u8) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slag { Person, Svin }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mal { Ingen, Punkt(V3), Aktor(usize, f32), FlyFran(usize), Riktning(V3) }

/// En namnskylt som kan byta namn (design/namnbyten.rs): namnet texten använder, det gamla inom parentes resten av
/// scenen efter ett namnbyte, och bytet som en kort animation (det gamla glider upp och bleknar, det nya glider upp på
/// plats; vid själva namnbytet även en varm ljusring)
#[derive(Clone, Debug, Default)]
pub struct Skylt { pub visa: String, pub tillagg: Option<String>, pub forra: Option<String>, pub byt_t: f32, pub ring: bool }

pub struct Aktor {
    pub namn: String, pub slag: Slag, pub ut: Utseende,
    pub pos: V3, pub vel: V3, pub vy: f32, pub vand: f32, pub mark: bool,
    pub kropp: RigidBodyHandle,
    pub mal: Mal, pub springer: bool, pub framme: bool,
    pub klipp: Klipp, pub over: Option<Klipp>, pub forra: Pose, pub blend: f32, pub fas: f32,
    pub ombord: Option<(usize, V3)>, pub titta: Option<usize>,
    pub mun: u8, pub blink: f32, pub min: i8, pub sover: bool, pub talar: bool,
    pub besatt: f32, pub synlig: bool, pub sjunker: f32, pub slap: f32, pub kedjor: bool,
    /// tas upp (H::Upptas): sekunder sedan det började; stiger, ett moln täcker, borta efter 7 s
    pub stiger: f32,
    /// riktningen som den ritas: följer `vand` på 0,16 s (en vändning i stället för ett hopp)
    pub vand_vis: f32,
    /// hållning när spelaren styr: 0 stå, 1 huka, 2 ligga på magen
    pub hallning: u8,
    /// sekunder kvar av en kort rörelse (landa efter ett hopp, lyfta upp något)
    pub landar: f32,
    /// sekunder som fysiken hoppat över (folket som inte styrs går i varannan bild, se flytta_aktorer)
    pub vantat: f32,
    /// en representation: texten nämner inte personen här och datan säger inte att hen handlar (en liten ring ovanför)
    pub gissad: bool,
    /// svävar (fåglar, änglar i himlen, ett dockdjur i vattnet): ingen tyngd
    pub svavar: bool,
    /// får gå ut i vattnet, och hur nedsänkt den som döps är just nu (0–1)
    pub vadar: bool, pub dopp: f32, pub firas: f32, /// under vattenytan (m), och målet
    pub under: f32, pub under_mal: f32, /// lindebarnet i famnen
    pub famn: bool, /// bär sitt eller en annans kors på axeln (Luk 23:26)
    pub korset: bool, pub marke: u16, /// firas fort (faller, Apg 20:9)
    pub fall: bool, /// platsen hen senast ställdes på (läst för hand): dit kommer hen när hen kommer tillbaka
    pub hem: Option<V3>, /// blickarna (src/blick.rs): vad hen ser på, sedan när, ögonen (−1 bakåt/ner … 1 framåt/upp), huvudet lyft, sidan som syns (0 profil, 1 framifrån, 2 bakifrån)
    pub blick_ny: Option<crate::blick::Blick>, pub blick_t: f32, pub oga: (i8, i8), pub lyft: u8, pub sida: u8, /// väntar med en ny pose (var och en lite olika länge), när hen senast talade, och när hen kom i bild
    pub drojer: f32, pub talade: f32, pub sedd: f32,
}

pub struct Bat { pub pos: V3, pub roll: f32, pub mal_x: Option<(f32, f32)>, pub fart: f32, pub langd: f32, pub bredd: f32, pub liten: bool, /// 0 båt, 1 handelsskepp för segel, 2 seglen nerfirade, 3 aktern bruten (Apg 27)
    pub skepp: u8 }

#[derive(Clone, Copy)]
pub struct Partikel { pub pos: V3, pub vel: V3, pub liv: f32, pub max: f32, pub typ: u8, pub r: f32 }
pub const REGN: u8 = 0; pub const SKUM: u8 = 1; pub const MORKER: u8 = 2; pub const STANK: u8 = 3; pub const DAMM: u8 = 4; pub const VIND: u8 = 5; pub const KASTAD: u8 = 6;

pub struct Bit { pub kropp: RigidBodyHandle, pub agare: usize }

pub struct Fysik {
    pub kroppar: RigidBodySet, pub kolliderare: ColliderSet, pub leder: ImpulseJointSet, pub multi: MultibodyJointSet,
    pub ip: IntegrationParameters, pub pl: PhysicsPipeline, pub isl: IslandManager, pub bf: DefaultBroadPhase, pub nf: NarrowPhase, pub ccd: CCDSolver,
    pub kontroll: KinematicCharacterController,
}
impl Fysik {
    fn ny() -> Fysik {
        let mut kontroll = KinematicCharacterController::default();
        kontroll.snap_to_ground = Some(CharacterLength::Absolute(0.3));
        kontroll.max_slope_climb_angle = 50f32.to_radians();
        kontroll.offset = CharacterLength::Absolute(0.02);
        // trappsteg upp till 0,3 m går man upp för utan att hoppa
        kontroll.autostep = Some(rapier3d::control::CharacterAutostep { max_height: CharacterLength::Absolute(0.3), min_width: CharacterLength::Absolute(0.12), include_dynamic_bodies: false });
        Fysik { kroppar: RigidBodySet::new(), kolliderare: ColliderSet::new(), leder: ImpulseJointSet::new(), multi: MultibodyJointSet::new(),
            ip: IntegrationParameters::default(), pl: PhysicsPipeline::new(), isl: IslandManager::new(), bf: DefaultBroadPhase::new(), nf: NarrowPhase::new(), ccd: CCDSolver::new(), kontroll }
    }
}

pub struct Varld {
    pub fys: Fysik, pub aktorer: Vec<Aktor>, pub batar: Vec<Bat>, pub partiklar: Vec<Partikel>, pub bitar: Vec<Bit>,
    pub plats: Plats, pub storm: f32, pub storm_mal: f32, pub tid: f32, pub kvall: f32, pub kvall_mal: Option<f32>, pub stjarna: bool, pub skalv: f32, pub hand: bool, pub blixt: f32, pub slump: Slump,
    pub morker_fran: Option<(usize, Vec<usize>, f32)>,
    /// ljuset från himlen (vem, hur starkt 0–1, på väg till), stormvinden (s), stenarna som kastas (vilka, på vem, s), linneduken (s sedan den började, på väg ner, var)
    pub himmel: Option<(usize, f32, f32)>, pub vind: f32, /// drömbubblan (src/referens.rs)
    pub referens: crate::referens::Lage, pub stenar: Option<(Vec<usize>, usize, f32)>, pub duk: Option<(f32, bool, V3)>,
    /// namnskyltarna för roller som byter namn i boken (design/namnbyten.rs): roll → skylt (Spel::starta sätter dem)
    pub skyltar: std::collections::HashMap<String, Skylt>,
    /// lösa föremål som spelaren kan plocka upp (E): (plats, sort, bärs av aktör)
    pub foremal: Vec<(V3, &'static str, Option<usize>)>,
    /// scenens gränser för människor (x0, x1, z0, z1): ingen går ut ur scenen, hur länge man än håller en tangent
    pub granser: Option<[f32; 4]>,
    /// block att klättra på (nivåer): stenar, lådor, hus
    pub block: Vec<Block>,
    /// fysikens bildrutor (varannan bild för folket som inte styrs)
    pub ruta: u32,
    /// blockens kolliderare (byggs om när redigeraren flyttar ett block)
    pub block_handtag: Vec<ColliderHandle>,
    /// nivåns mål (läge, nått): ritas i världen
    pub malflagga: Option<(V3, bool)>,
    /// regn: 0 = inget, 1 = kraftigt (droppar i världen, bild.rs)
    pub regn: f32,
    /// kulisser ur banans text (MOTIV-rader): penselns eller KLAD:s motiv, (sort, x, z, skala)
    pub kuliss: Vec<(&'static str, f32, f32, f32)>,
    /// föremålen texten nämner i scenen (Spel::satt_saker): (sort, x, z, storlek), ritas som kulisserna
    pub textsaker: Vec<(&'static str, f32, f32, f32)>,
    /// släktled (Spel::satt_led): figurer som går ut åt vänster och göms när de passerat x-gränsen
    pub led_ut: Vec<(usize, f32)>,
    /// släktledens namn i den ordning texten nämner dem (bandet längst ner i bilden)
    pub led_namn: Vec<String>,
    /// kameran ur banans text (KAMERA-rad): höjd över marken (m) och horisontens läge (andel av bildens höjd) – ovanifrån
    pub kamera: Option<(f32, f32)>,
    /// det kameran ser i sidled (x från–till, med marginal): banornas folk utanför simuleras inte fullt (spel.rs sätter det)
    pub syns_x: (f32, f32),
    /// en dockscen (docka::SCENER): kulissen målas av KLAD, kameran står still
    pub dockscen: Option<crate::docka::DockLage>,
    /// dopet som pågår (src/dop.rs), och duvan (aktör) med den hon sänker sig över
    pub fx: crate::effekt::Minne,
    /// scenens text nämner ett skepp: bara då ligger det ett vid platsen "havet"
    pub skeppstext: bool,
    /// Noa och Mose: inga fiskebåtar vid stranden (arken är inte ritad än)
    pub utan_batar: bool,
    /// de generella reglerna gäller (blickar, egna rörelser, väntande verser): inte i evangelierna, banorna och KLAD-scenerna
    pub generellt: bool,
    pub dop: Option<crate::dop::Dop>, pub duva: Option<(usize, usize)>,
}

// ---------------- platsernas mark ----------------
/// Gerasa: stranden (x > 0, z > -14), sjön till vänster och i viken framför klippan, platån (y = 9) bakom (z < -22).
pub fn i_vatten(plats: Plats, x: f32, z: f32) -> bool {
    match plats {
        Plats::Sjo => true,
        Plats::Strand => z < -6.0,
        Plats::Gerasa => x < -2.0 || (z < -8.0 && z > -22.0 && x < 22.0),
        Plats::Typ(t) => crate::plats::PLATSER[t as usize].vatten && z < -14.0,
    }
}
pub fn mark_y(plats: Plats, x: f32, z: f32) -> f32 {
    match plats {
        Plats::Gerasa if z <= -22.0 && x > -6.0 => 9.0,
        Plats::Gerasa if x >= 22.0 && z < -12.0 => (9.0 * ((-12.0 - z) / 10.0)).clamp(0.0, 9.0),
        _ => 0.0,
    }
}
/// vattnets höjd: summa av Gerstnervågor (GPU Gems kap. 1), förstärkta av stormen
pub fn vag(x: f32, z: f32, t: f32, storm: f32) -> f32 {
    // lugnare dyning när det inte stormar (vågorna gick för fort)
    let t = t * (0.6 + storm * 0.4);
    let a = 0.08 + storm * 0.85;
    let mut h = 0.0;
    for (i, (kx, kz, w, amp)) in [(0.55f32, 0.12f32, 1.3f32, 0.5f32), (0.31, -0.2, 0.9, 0.7), (0.9, 0.35, 2.1, 0.25), (0.17, 0.05, 0.6, 1.0)].iter().enumerate() {
        h += amp * a * (kx * x + kz * z - w * t + i as f32 * 1.7).sin();
    }
    h
}

impl Varld {
    pub fn ny(plats: Plats, fro: &str) -> Varld {
        let mut v = Varld { fx: Default::default(), skeppstext: false, utan_batar: false, generellt: false, himmel: None, vind: 0.0, referens: Default::default(), stenar: None, duk: None, dockscen: None, kvall_mal: None, stjarna: false, skalv: 0.0, hand: false, dop: None, duva: None, fys: Fysik::ny(), aktorer: vec![], batar: vec![], partiklar: vec![], bitar: vec![], plats, storm: 0.0, storm_mal: 0.0, tid: 0.0, kvall: 0.0, blixt: 0.0, slump: Slump::ny(fro), morker_fran: None, skyltar: Default::default(), foremal: vec![], granser: None, block: vec![], block_handtag: vec![], malflagga: None, regn: 0.0, kuliss: vec![], textsaker: vec![], led_ut: vec![], led_namn: vec![], kamera: None, syns_x: (f32::MIN, f32::MAX), ruta: 0 };
        // några lösa föremål på land (stenar, krukor, korgar) – samma för samma plats
        // (förut: åtta lösa stenar, krukor, korgar och bröd i varje scen – de hör hemma i spelbara scener, inte i berättelsen)
        v.bygg_mark();
        v
    }
    /// statiska kolliderare för platsen (marken, platån, sluttningen, gravklipporna, en botten under vattnet)
    pub fn bygg_mark(&mut self) {
        let f = &mut self.fys;
        let mut lagg = |b: ColliderBuilder| { f.kolliderare.insert(b.build()); };
        lagg(ColliderBuilder::cuboid(400.0, 0.5, 400.0).translation(Vector::new(0.0, -2.2, 0.0))); // botten under vattnet
        match self.plats {
            Plats::Strand => { lagg(ColliderBuilder::cuboid(200.0, 0.5, 43.0).translation(Vector::new(0.0, -0.5, 37.0))); }
            Plats::Sjo => {}
            // land från vattenkanten (z = -14) eller långt bort fram till kameran
            Plats::Typ(t) => { let zmin = if crate::plats::PLATSER[t as usize].vatten { -14.0 } else { -120.0 }; lagg(ColliderBuilder::cuboid(400.0, 0.5, (80.0 - zmin) / 2.0).translation(Vector::new(0.0, -0.5, (80.0 + zmin) / 2.0))); }
            Plats::Gerasa => {
                lagg(ColliderBuilder::cuboid(101.0, 0.5, 34.0).translation(Vector::new(99.0, -0.5, 26.0)));
                lagg(ColliderBuilder::cuboid(89.0, 0.5, 7.0).translation(Vector::new(111.0, -0.5, -15.0)));
                lagg(ColliderBuilder::cuboid(60.0, 4.5, 30.0).translation(Vector::new(54.0, 4.5, -52.0)));
                for (x, z, r) in [(12.0, -3.0, 1.6), (15.5, -4.5, 2.0), (9.0, -5.5, 1.3)] { lagg(ColliderBuilder::ball(r).translation(Vector::new(x, r * 0.5, z))); }
            }
        }
    }
    /// flytta en aktör direkt (ett klipp, inte en promenad): läget och den kinematiska kroppen
    pub fn flytta(&mut self, a: usize, p: V3) {
        let k = self.aktorer[a].kropp;
        if let Some(b) = self.fys.kroppar.get_mut(k) { let y = b.translation().y - self.aktorer[a].pos.y; b.set_translation(Vector::new(p.x, p.y + y, p.z), true); b.set_next_kinematic_translation(Vector::new(p.x, p.y + y, p.z)); }
        self.aktorer[a].pos = p; self.aktorer[a].vel = v3(0.0, 0.0, 0.0);
    }
    pub fn ny_aktor(&mut self, namn: &str, slag: Slag, ut: Utseende, pos: V3) -> usize {
        let (hh, r) = if slag == Slag::Person { (0.55, 0.28) } else { (0.2, 0.32) };
        let kropp = self.fys.kroppar.insert(RigidBodyBuilder::kinematic_position_based().translation(Vector::new(pos.x, pos.y + hh + r, pos.z)).build());
        self.fys.kolliderare.insert_with_parent(ColliderBuilder::capsule_y(hh, r).build(), kropp, &mut self.fys.kroppar);
        let vand = 1.0;
        let mut ut = ut; if ut.docka == crate::docka::Docka::Ingen { ut.docka = crate::docka::for_namn(namn, &ut); }
        self.aktorer.push(Aktor { namn: namn.into(), slag, ut, pos, vel: V3::default(), vy: 0.0, vand, mark: true, kropp, mal: Mal::Ingen, springer: false, framme: true,
            klipp: Klipp::Sta, over: None, forra: crate::rigg::klipp(Klipp::Sta, 0.0, 0.0), blend: 1.0, fas: 0.0, ombord: None, titta: None, blick_ny: None, blick_t: 0.0, oga: (0, 0), lyft: 0, sida: 0, drojer: 0.0, talade: -99.0, sedd: -1.0,
            mun: 7, blink: 2.0 + self.slump.f() * 3.0, min: 0, sover: false, talar: false, besatt: 0.0, synlig: true, sjunker: 0.0, slap: 0.0, kedjor: false, stiger: 0.0, hallning: 0, landar: 0.0, vand_vis: 1.0, vantat: 0.0, gissad: false, svavar: false, vadar: false, dopp: 0.0, firas: 0.0, under: 0.0, under_mal: 0.0, famn: false, korset: false, marke: 0, fall: false, hem: None });
        self.aktorer.len() - 1
    }
    pub fn ny_bat(&mut self, pos: V3, liten: bool) -> usize {
        self.batar.push(Bat { pos, roll: 0.0, mal_x: None, fart: 0.0, langd: if liten { 5.0 } else { 8.2 }, bredd: if liten { 1.6 } else { 2.3 }, liten, skepp: 0 });
        self.batar.len() - 1
    }
    pub fn gor_skepp(&mut self, b: usize, n: u8) { let b = &mut self.batar[b]; b.skepp = n; b.langd = 20.0; b.bredd = 4.6; }
    /// platser ombord: i rader längs båten, aktern (bakre änden) först
    pub fn bat_plats(&self, b: usize, nr: usize) -> V3 {
        let bat = &self.batar[b];
        // på skeppet: från mitten och utåt, varannan närmare kameran
        if bat.skepp > 0 { let s = if nr % 2 == 0 { 1.0 } else { -1.0 } * ((nr + 1) / 2) as f32; return v3(s * 0.95 - 1.2, 1.5, if (nr / 2) % 2 == 0 { 0.7 } else { -0.6 }); }
        let rad = (nr / 2) as f32; let sida = if nr % 2 == 0 { 0.35 } else { -0.35 };
        v3(-bat.langd * 0.36 + rad * 1.3, 0.25, sida * bat.bredd)
    }
    /// kedjor på handlederna: länkar som dynamiska kroppar sammanfogade med leder
    pub fn ge_kedjor(&mut self, a: usize) {
        self.aktorer[a].kedjor = true;
        let p = self.aktorer[a].pos;
        for i in 0..7 {
            let h = self.fys.kroppar.insert(RigidBodyBuilder::dynamic().translation(Vector::new(p.x + 0.2, p.y + 1.0 - i as f32 * 0.09, p.z + 0.1)).linear_damping(0.6).build());
            self.fys.kolliderare.insert_with_parent(ColliderBuilder::ball(0.035).density(6.0).collision_groups(InteractionGroups::new(Group::GROUP_2, Group::GROUP_1)).build(), h, &mut self.fys.kroppar);
            self.bitar.push(Bit { kropp: h, agare: a });
        }
    }
    /// kedjorna slits: länkarna får en impuls och faller (förfrakturerat: hela kedjan byts mot lösa länkar)
    pub fn bryt_kedjor(&mut self, a: usize) {
        self.aktorer[a].kedjor = false; self.aktorer[a].marke &= !512;
        let mut s = self.slump.clone();
        for b in self.bitar.iter_mut().filter(|b| b.agare == a) {
            b.agare = usize::MAX;
            if let Some(k) = self.fys.kroppar.get_mut(b.kropp) { k.apply_impulse(Vector::new(s.mellan(-0.08, 0.08), s.mellan(0.05, 0.15), s.mellan(-0.05, 0.08)), true); }
        }
        self.slump = s;
    }

    // ---------------- ett tidssteg ----------------
    pub fn steg(&mut self, dt: f32) {
        self.tid += dt;
        self.storm = mot(self.storm, self.storm_mal, if self.storm_mal < self.storm { 0.6 } else { 3.0 }, dt);
        self.blixt = (self.blixt - dt * 3.0).max(0.0);
        if self.storm > 0.6 && self.slump.f() < dt * 0.25 { self.blixt = 1.0; }
        self.styr(dt);
        self.flytta_batar(dt);
        self.ruta = self.ruta.wrapping_add(1);
        self.flytta_aktorer(dt);
        self.fysik_steg(dt);
        self.partiklar_steg(dt);
        self.animera(dt);
    }
    /// styrbeteenden: söka/ankomst, förfölja, fly, separation (Reynolds 1999)
    fn styr(&mut self, dt: f32) {
        let n = self.aktorer.len();
        let poser: Vec<(V3, Slag, bool)> = self.aktorer.iter().map(|a| (a.pos, a.slag, a.synlig && a.ombord.is_none())).collect();
        // läst för hand: den som står still knuffas inte undan av den som går förbi (Luk 10:30: berättaren sköts in i liknelsen)
        let gar: Vec<bool> = self.aktorer.iter().map(|a| self.malflagga.is_none() && !matches!(a.mal, Mal::Ingen) && a.vel.plan().len() > 0.3).collect();
        for i in 0..n {
            let a = &self.aktorer[i];
            if a.ombord.is_some() || a.sjunker > 0.0 || a.stiger > 0.0 { continue; }
            let spelare = matches!(a.mal, Mal::Riktning(_));
            let max = match (a.slag, a.springer) { (Slag::Svin, true) => 6.5, (Slag::Svin, false) => 0.9, (_, true) => if spelare { 5.2 } else { 4.2 }, _ => if spelare { 2.0 } else { 1.35 } };
            let max = max * [1.0, 0.45, 0.28][a.hallning.min(2) as usize];
            let mut onskad = V3::default();
            let mut framme = true;
            match a.mal {
                Mal::Punkt(_) | Mal::Aktor(_, _) => {
                    let (p, stopp) = match a.mal { Mal::Aktor(j, d) => { let q = poser[j].0; let r = (a.pos - q).plan(); (q + r.norm() * d, 0.15) } Mal::Punkt(p) => (p, 0.15), _ => unreachable!() };
                    let d = (p - a.pos).plan();
                    let l = d.len();
                    if l > stopp { framme = false; let fart = (max * (l / 1.2).min(1.0)).max(0.5); onskad = d.norm() * fart; }
                }
                Mal::FlyFran(j) => { let d = (a.pos - poser[j].0).plan(); framme = false; onskad = d.norm() * max; }
                Mal::Riktning(r) => { framme = false; onskad = r.norm() * max; }
                _ => {}
            }
            // separation från grannar
            // läst för hand: den som har en bit kvar att gå tar sig förbi den som står på samma linje (Joh 4:47: mannen fastnade bakom Jesus)
            let forbi = self.malflagga.is_none() && onskad.len() > if self.hand { 1.0 } else { 0.3 };
            let mut sep = V3::default();
            for (j, (q, sl, syns)) in poser.iter().enumerate() {
                if j == i || !*syns || *sl != a.slag && a.slag == Slag::Svin || gar[j] && matches!(a.mal, Mal::Ingen) { continue; }
                let d = (a.pos - *q).plan(); let l = d.len();
                // den som står still flyttar sig bara när någon verkligen står i vägen (2026-12-22: "ibland rör sig folk random")
                let r = if a.slag == Slag::Svin { 1.1 } else if matches!(a.mal, Mal::Ingen) && self.malflagga.is_none() { 0.42 } else { 0.75 };
                if l < r && l > 1e-3 { sep = sep + d.norm() * ((r - l) / r * if forbi { if self.hand { 0.6 } else { 0.2 } } else { 1.6 }); }
            }
            let a = &mut self.aktorer[i];
            let mal_v = onskad + sep;
            let tau = if spelare { 0.06 } else { 0.18 }; // spelarens figur svarar direkt, förut gled den
            a.vel.x = mot(a.vel.x, mal_v.x, tau, dt); a.vel.z = mot(a.vel.z, mal_v.z, tau, dt);
            a.framme = framme;
            if framme && sep.len() < 0.05 && matches!(a.mal, Mal::Punkt(_) | Mal::Aktor(_, _)) { a.vel.x *= 0.8; a.vel.z *= 0.8; }
        }
    }
    fn flytta_batar(&mut self, dt: f32) {
        let (t, s) = (self.tid, self.storm);
        for b in &mut self.batar {
            // båten styr mot målet (ankomst: saktar in sista biten), fören åt färdriktningen i x
            if let Some((mx, mz)) = b.mal_x {
                let (dx, dz) = (mx - b.pos.x, mz - b.pos.z); let l = (dx * dx + dz * dz).sqrt();
                b.fart = mot(b.fart, (l / 4.0).min(1.0) * 2.6, 1.5, dt);
                if l > 0.05 { b.pos.x += dx / l * b.fart * dt; b.pos.z += dz / l * b.fart * dt; }
                if l < 0.15 { b.mal_x = None; }
            } else { b.fart = mot(b.fart, 0.0, 0.8, dt); }
            let h0 = vag(b.pos.x - b.langd * 0.4, b.pos.z, t, s); let h1 = vag(b.pos.x + b.langd * 0.4, b.pos.z, t, s);
            b.pos.y = (h0 + h1) * 0.5;
            b.roll = ((h1 - h0) / (b.langd * 0.8)).atan().to_degrees() * 0.8;
            // det som gått på grund står snett och stilla
            if b.skepp == 3 { b.pos.y = 0.15; b.roll = 4.0 + (t * 2.1).sin() * 0.5 * s; }
        }
    }
    fn flytta_aktorer(&mut self, dt: f32) {
        let g = 18.0;
        // (2026-12-09) allt som en figur kan stöta i (lådor i världen, utom marken under fötterna): den som går på jämn
        // mark utan något inom räckhåll flyttas rakt (samma resultat som kontrollern där), utan formkast. Med 50
        // personer tog kontrollerns kast en sjundedel av tiden per bild.
        let hinder: Vec<(Aabb, Option<RigidBodyHandle>)> = self.fys.kolliderare.iter().filter(|(_, c)| c.collision_groups().memberships.intersects(Group::GROUP_1)).map(|(_, c)| (c.compute_aabb(), c.parent())).collect();
        for i in 0..self.aktorer.len() {
            if let Some((b, lokal)) = self.aktorer[i].ombord {
                let bat = &self.batar[b];
                let (s, c) = bat.roll.to_radians().sin_cos();
                // den som sover ligger på en dyna på det upphöjda akterdäcket (syns över relingen)
                let ly = if self.aktorer[i].sover { 0.72 } else { lokal.y };
                let p = v3(bat.pos.x + lokal.x * c, bat.pos.y + ly + lokal.x * s, bat.pos.z + lokal.z);
                let a = &mut self.aktorer[i];
                a.vel = v3(bat.fart, 0.0, 0.0); a.pos = p; a.mark = true;
                if let Some(k) = self.fys.kroppar.get_mut(a.kropp) { k.set_next_kinematic_translation(Vector::new(p.x, p.y + 0.83, p.z)); }
                continue;
            }
            if self.aktorer[i].stiger > 0.0 {
                let a = &mut self.aktorer[i];
                // långsamt i början, sedan fortare: 0,25 → 1,2 m/s
                a.stiger += dt; // molnet är Jesu himmelsfärd (Apg 1:9); änglarna far upp i ljus och är snart ur bild (Luk 2:15)
                let jesus = a.namn == "Jesus"; a.pos.y += dt * if jesus { (0.25 + 0.15 * a.stiger).min(1.2) } else { (0.3 + 1.1 * a.stiger).min(6.0) }; a.vel = V3::default(); a.vy = 0.0; a.mal = Mal::Ingen;
                if a.stiger > if jesus { 7.0 } else { 5.0 } { a.synlig = false; }
                if let Some(k) = self.fys.kroppar.get_mut(a.kropp) { k.set_next_kinematic_translation(Vector::new(a.pos.x, a.pos.y + 0.83, a.pos.z)); }
                continue;
            }
            // den som vadar går på bottnen (marken tar slut vid strandkanten, där sjönk de rakt ner)
            // och hindras inte av dem som står vid stranden: avståndet hålls av separationen ovan
            // läst för hand: den som ska till någon kommer fram, också genom en folkhop (Mark 9:20: fadern stod kvar bakom den)
            let fram = { let a = &self.aktorer[i]; (self.hand || self.malflagga.is_none() && self.block.is_empty()) && a.slag == Slag::Person && !a.svavar && a.pos.y.abs() < 0.05 && a.pos.z > -5.0 && self.plats != Plats::Gerasa && matches!(a.mal, Mal::Punkt(_) | Mal::Aktor(..)) };
            if self.aktorer[i].vadar || fram {
                let a = &mut self.aktorer[i]; a.pos.x += a.vel.x * dt; a.pos.z += a.vel.z * dt; a.pos.y = 0.0; a.vy = 0.0; a.mark = true;
                if let Some(k) = self.fys.kroppar.get_mut(a.kropp) { k.set_next_kinematic_translation(Vector::new(a.pos.x, 0.83, a.pos.z)); }
                continue;
            }
            if self.aktorer[i].svavar {
                let g = self.granser; let a = &mut self.aktorer[i]; a.pos.x += a.vel.x * dt; if let Some(g) = g { a.pos.x = a.pos.x.clamp(g[0] * 1.6, g[1] * 1.6); } a.mark = true; a.vy = 0.0;
                if let Some(k) = self.fys.kroppar.get_mut(a.kropp) { k.set_next_kinematic_translation(Vector::new(a.pos.x, a.pos.y + 0.83, a.pos.z)); }
                continue;
            }
            if self.aktorer[i].sjunker > 0.0 {
                let a = &mut self.aktorer[i];
                a.sjunker += dt; a.pos.y -= dt * 0.5; a.vel = a.vel * 0.9;
                if a.sjunker > 3.0 { a.synlig = false; }
                continue;
            }
            let (hh, r) = if self.aktorer[i].slag == Slag::Person { (0.55f32, 0.28f32) } else { (0.2, 0.32) };
            // gränserna räknas en gång per scen ur där människorna står: 45 m åt sidorna, 25 m bakåt, 14 m framåt
            if self.granser.is_none() {
                let ps: Vec<V3> = self.aktorer.iter().filter(|a| a.slag == Slag::Person && a.synlig).map(|a| a.pos).collect();
                if !ps.is_empty() { let (x0, x1) = ps.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.x), a.1.max(p.x))); let (z0, z1) = ps.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p.z), a.1.max(p.z))); self.granser = Some([x0 - 130.0, x1 + 130.0, z0 - 25.0, z1 + 14.0]) /* var 45: det tog slut när man sprang ut ur Sodom (2026-12-22) */; }
            }
            if let (Some([gx0, gx1, gz0, gz1]), Slag::Person) = (self.granser, self.aktorer[i].slag) {
                let a = &mut self.aktorer[i];
                let (nx, nz) = (a.pos.x + a.vel.x * dt, a.pos.z + a.vel.z * dt);
                if (nx < gx0 && a.vel.x < 0.0) || (nx > gx1 && a.vel.x > 0.0) { a.vel.x = 0.0; }
                if (nz < gz0 && a.vel.z < 0.0) || (nz > gz1 && a.vel.z > 0.0) { a.vel.z = 0.0; }
            }
            // människor går inte ut i sjön: steget stoppas vid strandkanten (djuren som störtar ner gör det)
            {
                let plats = self.plats;
                let a = &mut self.aktorer[i];
                if a.slag == Slag::Person && a.mark && !a.vadar {
                    if i_vatten(plats, a.pos.x + a.vel.x * dt * 6.0, a.pos.z) { a.vel.x = 0.0; }
                    if i_vatten(plats, a.pos.x, a.pos.z + a.vel.z * dt * 6.0) { a.vel.z = 0.0; }
                }
            }
            // (2026-12-09) folket som går på marken utan att styras av spelaren: kontrollern (tre formkast per steg) i
            // varannan bild med dubbla tiden; bilden däremellan flyttas figuren rakt fram med sin fart. Med 50 personer
            // var kontrollern en sjättedel av tiden per bild.
            {
                let a = &mut self.aktorer[i];
                let folk = a.slag == Slag::Person && a.mark && a.vy == 0.0 && !matches!(a.mal, Mal::Riktning(_));
                let utanfor = a.pos.x < self.syns_x.0 || a.pos.x > self.syns_x.1;
                if folk && utanfor && matches!(a.mal, Mal::Ingen) && a.vel.x.abs() + a.vel.z.abs() < 0.05 { continue; }
                if folk && (i as u32 + self.ruta) % 2 == 1 && a.vantat == 0.0 { a.vantat = dt; a.pos.x += a.vel.x * dt; a.pos.z += a.vel.z * dt; continue; }
            }
            let dt = dt + std::mem::take(&mut self.aktorer[i].vantat);
            let a = &self.aktorer[i];
            // den som står still på marken står still: förut kröp höjden några tiondels mm per bild (kontrollerns
            // marksnäppning) och figuren ritades om varje bild
            if a.mark && a.vy == 0.0 && a.vel.x.abs() < 1e-3 && a.vel.z.abs() < 1e-3 && (a.pos.y - self.golv_y(a.pos.x, a.pos.z)).abs() < 0.03 { continue; }
            let onskad = Vector::new(a.vel.x * dt, (a.vy - g * dt) * dt, a.vel.z * dt);
            let kropp = a.kropp;
            let pos = *self.fys.kroppar[kropp].position();
            if a.mark && a.vy == 0.0 && a.slag == Slag::Person && !i_vatten(self.plats, a.pos.x, a.pos.z) {
                let (nx, nz) = (a.pos.x + onskad.x, a.pos.z + onskad.z);
                let golv = self.golv_y(a.pos.x, a.pos.z);
                let jamn = (a.pos.y - golv).abs() < 0.03 && (self.golv_y(nx, nz) - golv).abs() < 1e-3 && !i_vatten(self.plats, nx, nz);
                let marg = r + (onskad.x.abs() + onskad.z.abs()) + 0.06;
                // en annan figur (kapsel): avståndet mellan mitterna i stället för lådan (folk står ofta nära varandra)
                let fritt = jamn && hinder.iter().all(|(b, agare)| {
                    if *agare == Some(kropp) || b.maxs.y <= a.pos.y + 0.05 || b.mins.y >= a.pos.y + 2.0 * (hh + r) { return true; }
                    if agare.is_some() { let (cx, cz) = ((b.mins.x + b.maxs.x) / 2.0, (b.mins.z + b.maxs.z) / 2.0); let rb = (b.maxs.x - b.mins.x) / 2.0; let (dx, dz) = (nx - cx, nz - cz); let m = r + rb + 0.04; return dx * dx + dz * dz > m * m && { let (ex, ez) = (a.pos.x - cx, a.pos.z - cz); ex * ex + ez * ez > m * m }; }
                    b.maxs.x < a.pos.x - marg || b.mins.x > a.pos.x + marg || b.maxs.z < a.pos.z - marg || b.mins.z > a.pos.z + marg
                });
                if fritt {
                    let ny = pos.translation.vector + Vector::new(onskad.x, 0.0, onskad.z);
                    self.fys.kroppar[kropp].set_next_kinematic_translation(ny);
                    let a = &mut self.aktorer[i];
                    a.pos = v3(ny.x, ny.y - hh - r, ny.z);
                    continue;
                }
            }
            let form = SharedShape::capsule_y(hh, r);
            let qp = self.fys.bf.as_query_pipeline(self.fys.nf.query_dispatcher(), &self.fys.kroppar, &self.fys.kolliderare, QueryFilter::new().exclude_rigid_body(kropp).groups(InteractionGroups::new(Group::GROUP_1, Group::GROUP_1)));
            let rorelse = self.fys.kontroll.move_shape(dt, &qp, &*form, &pos, onskad, |_| {});
            let ny = pos.translation.vector + rorelse.translation;
            self.fys.kroppar[kropp].set_next_kinematic_translation(ny);
            let a = &mut self.aktorer[i];
            // på väg uppåt (hopp) räknas man inte som på marken, även om kontrollern fortfarande känner marken under sig
            let pa_marken = rorelse.grounded && a.vy <= 0.0;
            if pa_marken && !a.mark && a.vy < -3.0 { a.landar = 0.22; }
            a.mark = pa_marken;
            a.vy = if pa_marken { 0.0 } else { a.vy - g * dt };
            a.pos = v3(ny.x, ny.y - hh - r, ny.z);
            // i vattnet (svinen som störtar ner): sjunker och drunknar
            if i_vatten(self.plats, a.pos.x, a.pos.z) && a.pos.y < -0.4 && a.sjunker == 0.0 { a.sjunker = 0.01; let p = a.pos; self.stank(p, 26); }
        }
    }
    /// en fysiksteg utan rörelse, så att kollisionsvärlden finns innan någon går (annars faller alla första bilden)
    pub fn forbered(&mut self) { self.fysik_steg(1e-4); }
    fn fysik_steg(&mut self, dt: f32) {
        // kedjelänkar som fortfarande sitter fast följer handleden (fjäder mot handens läge)
        for b in &self.bitar {
            if b.agare == usize::MAX { continue; }
            let a = &self.aktorer[b.agare];
            let mal = a.pos + v3(0.28 * a.vand, 0.95, 0.12);
            if let Some(k) = self.fys.kroppar.get_mut(b.kropp) {
                let p = k.translation();
                let d = Vector::new(mal.x - p.x, mal.y - p.y, mal.z - p.z);
                if d.norm() > 0.12 { k.apply_impulse(d * 0.004, true); }
            }
        }
        let f = &mut self.fys;
        f.ip.dt = dt;
        f.pl.step(&Vector::new(0.0, -9.81, 0.0), &f.ip, &mut f.isl, &mut f.bf, &mut f.nf, &mut f.kroppar, &mut f.kolliderare, &mut f.leder, &mut f.multi, &mut f.ccd, &(), &());
    }
    pub fn stank(&mut self, p: V3, n: usize) {
        for _ in 0..n { let v = v3(self.slump.mellan(-2.0, 2.0), self.slump.mellan(2.0, 5.5), self.slump.mellan(-1.0, 1.0)); self.partiklar.push(Partikel { pos: p + v3(0.0, 0.1, 0.0), vel: v, liv: 0.0, max: self.slump.mellan(0.6, 1.2), typ: STANK, r: self.slump.mellan(0.04, 0.1) }); }
    }
    fn partiklar_steg(&mut self, dt: f32) {
        let mut s = self.slump.clone();
        let (storm, plats) = (self.storm, self.plats);
        // regn kring kameran (läggs i en låda kring båtarna/aktörerna)
        let mitt = self.batar.first().map(|b| b.pos).or(self.aktorer.first().map(|a| a.pos)).unwrap_or_default();
        // i WebGL-läget räknar grafikkortet regnet (src/effekt.rs)
        let n_regn = if crate::bild::gl_lage_pa() { 0 } else { (storm * 900.0 * dt) as usize };
        for _ in 0..n_regn { self.partiklar.push(Partikel { pos: mitt + v3(s.mellan(-14.0, 14.0), s.mellan(6.0, 10.0), s.mellan(-10.0, 8.0)), vel: v3(-6.0 * storm, -14.0, 0.0), liv: 0.0, max: 1.2, typ: REGN, r: 0.0 }); }
        // stormvinden i rummet (Apg 2:2): långa ljusa drag åt höger, kring dem som är där
        if self.vind > 0.0 { self.vind -= dt; let n = self.aktorer.iter().filter(|a| a.synlig).count().max(1) as f32; let m = self.aktorer.iter().filter(|a| a.synlig).fold(V3::default(), |s, a| s + a.pos * (1.0 / n));
            if s.f() < dt * 45.0 { self.partiklar.push(Partikel { pos: m + v3(s.mellan(-13.0, 3.0), s.mellan(0.3, 4.5), s.mellan(-3.0, 1.5)), vel: v3(s.mellan(11.0, 17.0), s.mellan(-0.6, 0.6), 0.0), liv: 0.0, max: s.mellan(0.4, 0.8), typ: VIND, r: 0.0 }); } }
        // stenarna (Apg 7:58, 14:19): från händerna i en båge mot den de kastas på
        if let Some((vilka, mal, t)) = self.stenar.as_mut() { *t -= dt; if s.f() < dt * 7.0 && !vilka.is_empty() { let a = self.aktorer[vilka[(s.u() as usize) % vilka.len()]].pos + v3(0.0, 1.6, 0.05); let b = self.aktorer[*mal].pos + v3(s.mellan(-0.5, 0.5), s.mellan(0.0, 0.7), s.mellan(0.0, 0.4)); let fl = 0.6; let d = b - a;
            self.partiklar.push(Partikel { pos: a, vel: v3(d.x / fl, d.y / fl + 9.8 * fl * 0.5, d.z / fl), liv: 0.0, max: 0.6, typ: KASTAD, r: s.mellan(0.05, 0.09) }); } if *t <= 0.0 { self.stenar = None; } }
        if let Some((_, k, m)) = self.himmel.as_mut() { let d = *m - *k; *k += d.signum() * (dt * 1.6).min(d.abs()); if *m <= 0.0 && *k <= 0.0 { self.himmel = None; } }
        if let Some((t, ned, _)) = self.duk.as_mut() { *t += dt; if !*ned && *t > 5.0 { self.duk = None; } }
        // skum på vågtopparna kring båtarna
        for b in &self.batar { if storm > 0.3 && s.f() < dt * 25.0 * storm { let x = b.pos.x + s.mellan(-b.langd, b.langd); self.partiklar.push(Partikel { pos: v3(x, vag(x, b.pos.z + 1.4, self.tid, storm) + 0.2, b.pos.z + b.bredd * 0.6), vel: v3(s.mellan(-2.0, 1.0), s.mellan(1.5, 4.0), s.mellan(0.0, 1.0)), liv: 0.0, max: 0.9, typ: SKUM, r: s.mellan(0.05, 0.14) }); } }
        // mörker kring den besatte; när andarna far ut strömmar mörkret till svinen
        for (i, a) in self.aktorer.iter().enumerate() {
            if a.besatt > 0.05 && a.synlig && s.f() < dt * (if self.morker_fran.is_some() { 40.0 } else { 9.0 }) * a.besatt {
                let mal = match &self.morker_fran { Some((fran, till, _)) if *fran == i && !till.is_empty() => Some(till[(s.u() as usize) % till.len()]), _ => None };
                let vel = match mal { Some(j) => (self.aktorer[j].pos + v3(0.0, 0.6, 0.0) - a.pos).norm() * 7.0, None => v3(s.mellan(-0.3, 0.3), s.mellan(0.3, 0.8), s.mellan(-0.2, 0.2)) };
                // mörkret syns som tunna slöjor kring kroppen, inte ett moln som döljer honom
                let sida = if s.f() < 0.5 { -1.0 } else { 1.0 };
                self.partiklar.push(Partikel { pos: a.pos + v3(sida * s.mellan(0.25, 0.45), s.mellan(0.4, 1.8), -0.3), vel, liv: 0.0, max: if mal.is_some() { 2.4 } else { 1.1 }, typ: MORKER, r: s.mellan(0.05, 0.12) });
            }
        }
        self.slump = s;
        let tid = self.tid;
        self.partiklar.retain_mut(|p| {
            p.liv += dt;
            if matches!(p.typ, STANK | SKUM | KASTAD) { p.vel.y -= 9.8 * dt; }
            if p.typ == MORKER { p.vel = p.vel * (1.0 - dt * 0.2); }
            p.pos = p.pos + p.vel * dt;
            let golv = if i_vatten(plats, p.pos.x, p.pos.z) { vag(p.pos.x, p.pos.z, tid, storm) } else { mark_y(plats, p.pos.x, p.pos.z) };
            p.liv < p.max && !(p.typ == REGN && p.pos.y < golv)
        });
        if self.partiklar.len() > 2500 { let n = self.partiklar.len() - 2500; self.partiklar.drain(0..n); }
    }
    fn animera(&mut self, dt: f32) {
        let tid = self.tid;
        let poser: Vec<V3> = self.aktorer.iter().map(|a| a.pos).collect();
        for (i, a) in self.aktorer.iter_mut().enumerate() {
            let fart = a.vel.plan().len();
            if fart > 0.15 && a.ombord.is_none() { a.vand = if a.vel.x.abs() > 0.05 { a.vel.x.signum() } else { a.vand }; }
            else if self.generellt && a.slag == Slag::Person {}
            else if let Some(j) = a.titta { let dx = poser[j].x - a.pos.x; if dx.abs() > 0.1 { a.vand = dx.signum(); } }
            { let steg = dt / 0.16 * 2.0; a.vand_vis = if (a.vand - a.vand_vis).abs() <= steg { a.vand } else { a.vand_vis + steg * (a.vand - a.vand_vis).signum() }; }
            a.landar = (a.landar - dt).max(0.0);
            if a.landar == 0.0 && a.over == Some(Klipp::Lyfta) { a.over = None; }
            let ny = if a.sover { Klipp::Ligga }
                else if a.ombord.is_none() && !a.mark && a.vy.abs() > 0.5 { Klipp::Hoppa }
                else if a.landar > 0.0 && a.over != Some(Klipp::Lyfta) { Klipp::Landa }
                else if a.hallning == 2 { if fart > 0.1 { Klipp::Krypa } else { Klipp::LiggaMage } }
                else if a.hallning == 1 { if fart > 0.15 { Klipp::HukaGa } else { Klipp::Huka } }
                else if a.ombord.is_none() && fart > 2.4 { Klipp::Springa } else if a.ombord.is_none() && fart > 0.25 { Klipp::Ga } else if let Some(o) = a.over { o } else if a.talar { Klipp::Tala } else { Klipp::Sta };
            // en grupp byter inte pose i samma bild: var och en dröjer upp till en halv sekund
            let ny = if self.generellt && ny != a.klipp && a.over == Some(ny) && a.drojer < 0.55 * crate::blick::egen(i, 7) { a.drojer += dt; a.klipp } else { a.drojer = 0.0; ny };
            if a.talar { a.talade = tid; } if a.synlig && a.sedd < 0.0 { a.sedd = tid; }
            if ny != a.klipp { a.forra = a.forra.blanda(&crate::rigg::klipp(a.klipp, tid + i as f32 * 0.7, a.fas), jamn(a.blend)); a.klipp = ny; a.blend = 0.0; }
            a.blend = (a.blend + dt / 0.25).min(1.0);
            a.fas = crate::rigg::fas_fram(a.klipp, a.fas, fart * dt);
            a.blink -= dt; if a.blink < -0.12 { a.blink = blinkpaus(self.tid, a.pos.x + a.pos.z * 3.1); }
            a.slap = mot(a.slap, (fart * 6.0).min(14.0), 0.35, dt);
        }
    }
    pub fn pose(&self, i: usize) -> Pose {
        let a = &self.aktorer[i];
        // stillastående rörelser (andas, gestikulera) i 12 steg per sekund: skillnaden syns inte, men en figur som står
        // still byggs då inte om i varje bild. Gång, språng, hopp och rodd följer varje bild.
        // Varje figur i sin egen fas (2026-12-08): förut byttes alla stilla figurer i samma bild, och med 50 personer blev
        // var tolfte bild en topp; nu sprids de över bilderna och tiden per bild blir jämn.
        let rorlig = matches!(a.klipp, crate::rigg::Klipp::Ga | crate::rigg::Klipp::Springa | crate::rigg::Klipp::Hoppa | crate::rigg::Klipp::Rora);
        let fas = (i % 12) as f32 / 144.0;
        // (2026-12-09) folket som går utan att styras: gångcykeln i 40 steg (och tiden i 48 steg per sekund), så att
        // samma poser kommer igen varje cykel och grafikkortet har formerna kvar (bild::FIG_POSER). Den man styr
        // följer varje bild.
        let folk = rorlig && !matches!(a.mal, Mal::Riktning(_));
        let t = if rorlig { if folk { (self.tid * 48.0).floor() / 48.0 } else { self.tid } } else { ((self.tid + fas) * 12.0).floor() / 12.0 } + i as f32 * 0.7;
        let fas_q = if folk { (a.fas * 40.0).round() / 40.0 } else { a.fas };
        let mal = crate::rigg::klipp(a.klipp, t, fas_q);
        let mal = crate::rigg::med_stil(a.klipp, mal, &crate::rigg::vald_stil(a.klipp));
        let mal = if self.generellt && a.slag == Slag::Person { let mut q = mal; let e = |k: u32| crate::blick::egen(i, k) * 2.0 - 1.0; use crate::rigg::Klipp as K;
            // var och en gör rörelsen på sitt sätt: lite högre eller lägre, lite mer eller mindre
            if !matches!(a.klipp, K::Ga | K::Springa | K::Korsfast | K::Ligga | K::Sova | K::LiggaMage | K::Krypa | K::Simma | K::Prostrera) { let m = 1.0 + 0.16 * e(1); for s in 0..2 { q.arm[s][0] = q.arm[s][0] * m + 7.0 * e(2 + s as u32); q.arm[s][1] += 9.0 * e(4 + s as u32); } q.kropp += 2.2 * e(6); q.hals += 3.0 * e(7); }
            // den som ligger ligger på rygg, med tårna uppåt (förut nedåt: de lyfte kroppen från marken)
            if matches!(a.klipp, K::Ligga | K::Sova) { q.rot = -q.rot; q.hals = 6.0; if matches!(a.klipp, K::Ligga) { q.arm = [[5.0, -9.0, 0.0], [2.0, -6.0, 0.0]]; q.ben = [[7.0, 9.0, 0.0], [2.0, 5.0, 0.0]]; } }
            // faller ner: på knä med pannan mot marken och händerna framför (förut svävade knäna)
            if matches!(a.klipp, K::Prostrera) { q.hy = -72.0; q.kropp = 80.0; q.hals = 14.0; q.arm = [[-8.0, -4.0, 0.0], [-14.0, -4.0, 0.0]]; q.ben = [[80.0, 168.0, -85.0], [76.0, 164.0, -85.0]]; }
            // på marken: knäna uppdragna och fötterna i marken (förut hängde benen, som på en stol som inte fanns)
            if matches!(a.klipp, K::SittaMark | K::Ata) { q.hy = -78.0; q.ben = [[122.0 + 6.0 * e(8), 112.0 + 6.0 * e(8), 0.0], [108.0 + 6.0 * e(9), 100.0, 0.0]]; }
            if a.lyft > 0 && !a.sover { q.hals -= 15.0; } q } else { mal };
        let mut p = a.forra.blanda(&mal, jamn(a.blend));
        // den som döps lutas bakåt ner i vattnet
        if a.dopp > 0.0 { p.kropp -= 34.0 * a.dopp; p.hals -= 14.0 * a.dopp; }
        // (2026-12-09) folket som inte styrs: lederna i steg om en halv grad (höften en halv centimeter) – andningen
        // och gesterna går då runt bland samma poser i stället för att bli nya former varje gång (en halv grad är en
        // tredjedels bildpunkt på en arm)
        if matches!(a.mal, Mal::Riktning(_)) { return p; }
        let q = |x: f32| (x * 2.0).round() / 2.0;
        crate::rigg::Pose { hx: q(p.hx), hy: q(p.hy), kropp: q(p.kropp), hals: q(p.hals), rot: q(p.rot), arm: p.arm.map(|s| s.map(q)), ben: p.ben.map(|s| s.map(q)), ..p }
    }
}

/// Tid till nästa blinkning: log-normalfördelad med medel 5,2 s och standardavvikelse 3,1 s (spontana blinkningar
/// är kraftigt högerskeva, PubMed 21345986), 0,8–20 s. Ögat är stängt 120 ms (Wikipedia/Blink: 100–150 ms).
/// Slumpen kommer ur tid och plats, så varje figur blinkar i sin egen otakt.
pub fn blinkpaus(tid: f32, salt: f32) -> f32 {
    let h = |x: f32| ((x.sin() * 43758.547).fract()).abs().max(1e-4);
    let (u1, u2) = (h(tid * 12.989 + salt * 78.233), h(tid * 39.346 + salt * 11.135));
    let z = (-2.0 * u1.ln()).sqrt() * (std::f32::consts::TAU * u2).cos();
    (1.4966 + 0.5515 * z).exp().clamp(0.8, 20.0)
}
/// Ett block att klättra på (sten, hus, låda): statisk kolliderare + ritas som en låda i perspektiv (bild::rita_block)
#[derive(Clone, Copy, Debug)]
pub struct Block { pub c: V3, pub h: V3, pub sort: u8 }
pub const STEN: u8 = 0; pub const HUS: u8 = 1; pub const LADA: u8 = 2;
/// trappsteg: husets lera, utan dörrar och fönster
pub const TRAPPA: u8 = 3;
impl Varld {
    /// lägger ett block med mitten `c` och halva måtten `h`
    pub fn lagg_block(&mut self, c: V3, h: V3, sort: u8) {
        let hd = self.fys.kolliderare.insert(ColliderBuilder::cuboid(h.x, h.y, h.z).translation(Vector::new(c.x, c.y, c.z)).build());
        self.block_handtag.push(hd);
        self.block.push(Block { c, h, sort });
    }
    /// en trappa av block (husets lera) från marken vid `fot` upp till höjden `h`, stigande åt `dx` (±1) längs x; stegen 0,26 m höga, 0,27 m djupa
    pub fn lagg_trappa(&mut self, fot: V3, h: f32, dx: f32, bredd: f32) {
        let n = (h / 0.26).round().max(1.0) as usize; let sh = h / n as f32;
        for i in 0..n { let y = (i + 1) as f32 * sh; self.lagg_block(v3(fot.x + dx * 0.27 * (i as f32 + 0.5), y / 2.0, fot.z), v3(0.135, y / 2.0, bredd / 2.0), TRAPPA); }
        self.bygg_om_block();
    }
    /// trappornas osynliga ramper, ur trappstegen: steg som står kant i kant längs x, lika djupa och stigande, är en
    /// trappa; rampen går genom stegens framkanter. (Kontrollerns trappsteg, autostep, fastnade på sjunde steget.)
    pub fn ramper(&self) -> Vec<(V3, V3, f32)> {
        let mut steg: Vec<&Block> = self.block.iter().filter(|b| b.sort == TRAPPA).collect();
        steg.sort_by(|a, b| a.c.z.total_cmp(&b.c.z).then(a.c.x.total_cmp(&b.c.x)));
        let mut ut = vec![];
        let mut i = 0;
        while i < steg.len() {
            let mut j = i + 1;
            while j < steg.len() && (steg[j].c.z - steg[i].c.z).abs() < 1e-3 && (steg[j].h.z - steg[i].h.z).abs() < 1e-3 && ((steg[j].c.x - steg[j - 1].c.x) - (steg[j].h.x + steg[j - 1].h.x)).abs() < 0.02 { j += 1; }
            let g = &steg[i..j];
            if g.len() >= 2 {
                // stigande åt höger eller vänster
                let upp = g.last().unwrap().h.y > g[0].h.y;
                let ord: Vec<&&Block> = if upp { g.iter().collect() } else { g.iter().rev().collect() };
                let dx = if upp { 1.0 } else { -1.0 };
                let (f, l) = (ord[0], ord[ord.len() - 1]);
                let p0 = (f.c.x - dx * f.h.x, f.c.y + f.h.y); let p1 = (l.c.x - dx * l.h.x, l.c.y + l.h.y);
                let (lx, ly) = (p1.0 - p0.0, p1.1 - p0.1); let len = (lx * lx + ly * ly).sqrt();
                let (nx, ny) = (-dx * ly / len, lx.abs() / len); // normalen uppåt
                let c = v3((p0.0 + p1.0) / 2.0 - nx * 0.05, (p0.1 + p1.1) / 2.0 - ny * 0.05, f.c.z);
                ut.push((c, v3(len / 2.0, 0.05, f.h.z), dx * (ly / lx.abs()).atan()));
            }
            i = j;
        }
        ut
    }
    fn lagg_ramp(&mut self, (c, h, vinkel): (V3, V3, f32)) -> ColliderHandle { self.fys.kolliderare.insert(ColliderBuilder::cuboid(h.x, h.y, h.z).translation(Vector::new(c.x, c.y, c.z)).rotation(Vector::new(0.0, 0.0, vinkel)).build()) }
    /// alla blockens kolliderare på nytt, efter blocklistan (redigeraren)
    pub fn bygg_om_block(&mut self) {
        for hd in self.block_handtag.drain(..) { self.fys.kolliderare.remove(hd, &mut self.fys.isl, &mut self.fys.kroppar, true); }
        for b in &self.block { let hd = self.fys.kolliderare.insert(ColliderBuilder::cuboid(b.h.x, b.h.y, b.h.z).translation(Vector::new(b.c.x, b.c.y, b.c.z)).build()); self.block_handtag.push(hd); }
        for r in self.ramper() { let hd = self.lagg_ramp(r); self.block_handtag.push(hd); }
    }
    /// markens höjd under en punkt, med blocken (det högsta blocktaket under punkten)
    pub fn golv_y(&self, x: f32, z: f32) -> f32 {
        self.block.iter().filter(|b| (x - b.c.x).abs() <= b.h.x && (z - b.c.z).abs() <= b.h.z).map(|b| b.c.y + b.h.y).fold(mark_y(self.plats, x, z), f32::max)
    }
}
