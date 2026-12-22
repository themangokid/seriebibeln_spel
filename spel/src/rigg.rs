//! Skelett, rörelser och figurer (efter Spine: ben i ett träd, ritordning över delarna).
//! Gången är fyra nyckelposer per steg (kontakt, ner, passage, upp) gånger två. Fötterna sätts med tvåbens-IK
//! (cosinussatsen). Munnen har de åtta standardformerna (A–G, X). Mantlar släpar efter (följdrörelse).
//! Riggen är i cm med origo på marken under höften, y uppåt, figuren tittar åt +x.
use serieverk::svg::{N, N4};
use std::fmt::Write;
macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }

pub const KONTUR: &str = "#2a211c";
#[path = "../design/lager.rs"]
mod lager;
use lager::LAGER;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub hx: f32, pub hy: f32, pub kropp: f32, pub hals: f32,
    /// [främre, bakre] × [axel, armbåge, hand] i grader, 0 = rakt ner, + = framåt
    pub arm: [[f32; 3]; 2],
    /// [främre, bakre] × [höft, knä, fot]; knä + = böjt bakåt
    pub ben: [[f32; 3]; 2],
    /// hela kroppens vridning (ligga = -90)
    pub rot: f32,
    /// fötterna ställs på marken
    pub planta: bool,
    /// 1 = gång: figuren följer höften (som rör sig jämnt), så står foten i marken still; 0 = till 70 % efter fötternas mitt
    pub gang: f32,
}
impl Pose {
    pub fn blanda(&self, o: &Pose, t: f32) -> Pose {
        let l = |a: f32, b: f32| a + (b - a) * t;
        let mut p = *self;
        p.hx = l(self.hx, o.hx); p.hy = l(self.hy, o.hy); p.kropp = l(self.kropp, o.kropp); p.hals = l(self.hals, o.hals); p.rot = l(self.rot, o.rot); p.gang = l(self.gang, o.gang);
        for s in 0..2 { for j in 0..3 { p.arm[s][j] = l(self.arm[s][j], o.arm[s][j]); p.ben[s][j] = l(self.ben[s][j], o.ben[s][j]); } }
        p.planta = if t < 0.5 { self.planta } else { o.planta };
        p
    }
}

/// Rörelser som tidsfunktioner (t i sekunder, fas 0..1 för cykler)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Klipp { Sta, Ga, Springa, Sitta, SittaMark, Knaboja, Ligga, Befalla, Tala, Be, Rad, Skrika, Vacka, Hoppa, Peka, Ge, Ta, Bara, Ata, Rora, AtaSta, LiggaTillBords, BeLyft, Prostrera, BaraAxel, BaraHuvud,
    Huka, HukaGa, Krypa, LiggaMage, Sova, Bunden, Stota, Vinka, Simma, Falla, Kasta, Landa, Lyfta,
    /// på korset: armarna rakt ut åt båda hållen, huvudet sänkt. Korset och blodet ritas av docka::rita
    Korsfast }
/// alla rörelser (kontaktarket `verk led`)
pub const ALLA_KLIPP: [Klipp; 40] = [Klipp::Sta, Klipp::Ga, Klipp::Springa, Klipp::Sitta, Klipp::SittaMark, Klipp::Knaboja, Klipp::Ligga, Klipp::Befalla, Klipp::Tala, Klipp::Be, Klipp::Rad, Klipp::Skrika, Klipp::Vacka, Klipp::Hoppa, Klipp::Peka, Klipp::Ge, Klipp::Ta, Klipp::Bara, Klipp::Ata, Klipp::Rora, Klipp::AtaSta, Klipp::LiggaTillBords, Klipp::BeLyft, Klipp::Prostrera, Klipp::BaraAxel, Klipp::BaraHuvud,
    Klipp::Huka, Klipp::HukaGa, Klipp::Krypa, Klipp::LiggaMage, Klipp::Sova, Klipp::Bunden, Klipp::Stota, Klipp::Vinka, Klipp::Simma, Klipp::Falla, Klipp::Kasta, Klipp::Landa, Klipp::Lyfta, Klipp::Korsfast];

fn p(arm: [[f32; 3]; 2], ben: [[f32; 3]; 2], kropp: f32, hy: f32) -> Pose { Pose { arm, ben, kropp, hy, planta: true, ..Default::default() } }

/// Gångens nyckelposer för ett steg: (höft A, knä A, fot A, höft B, knä B, fot B, höjd)
const GA_NYCKLAR: [[f32; 7]; 4] = [
    [24.0, 4.0, -12.0, -22.0, 8.0, 18.0, 0.0],   // kontakt
    [18.0, 18.0, 0.0, -14.0, 35.0, 25.0, -3.0],  // ner
    [0.0, 6.0, 0.0, 10.0, 55.0, 10.0, 1.0],      // passage
    [-12.0, 2.0, 20.0, 26.0, 20.0, -8.0, 3.0],   // upp
];
fn cykel(n: &[[f32; 7]; 4], fas: f32, amp: f32) -> ([f32; 3], [f32; 3], f32) {
    let f = fas.rem_euclid(1.0) * 8.0;
    let (steg, del) = (f as usize, f.fract());
    let k = |i: usize| -> ([f32; 3], [f32; 3], f32) {
        let r = n[i % 4];
        let (a, b) = ([r[0] * amp, r[1] * amp, r[2]], [r[3] * amp, r[4] * amp, r[5]]);
        if (i / 4) % 2 == 0 { (a, b, r[6] * amp) } else { (b, a, r[6] * amp) }
    };
    let (a0, b0, h0) = k(steg); let (a1, b1, h1) = k(steg + 1);
    let l = |x: [f32; 3], y: [f32; 3]| [x[0] + (y[0] - x[0]) * del, x[1] + (y[1] - x[1]) * del, x[2] + (y[2] - x[2]) * del];
    (l(a0, a1), l(b0, b1), h0 + (h1 - h0) * del)
}

pub fn klipp(k: Klipp, t: f32, fas: f32) -> Pose {
    let andas = (t * 1.7).sin();
    match k {
        Klipp::Sta => p([[6.0 + andas, -12.0, 0.0], [3.0 - andas, -10.0, 0.0]], [[3.0, 3.0, 0.0], [-3.0, 3.0, 0.0]], 1.0 + andas * 0.6, 0.0),
        Klipp::Ga => { let (a, b, h) = cykel(&GA_NYCKLAR, fas, 1.35); let mut q = p([[-b[0] * 0.8, -18.0, 0.0], [-a[0] * 0.8, -15.0, 0.0]], [a, b], 4.0, h); q.gang = 1.0; q }
        Klipp::Springa => { let (a, b, h) = cykel(&GA_NYCKLAR, fas, 1.7); let mut q = p([[-b[0] * 1.1, -85.0, 0.0], [-a[0] * 1.1, -80.0, 0.0]], [[a[0], a[1] * 1.4, a[2]], [b[0], b[1] * 1.4, b[2]]], 15.0, h * 1.5); q.gang = 1.0; q }
        Klipp::Sitta => { let mut q = p([[25.0, -40.0, 0.0], [20.0, -40.0, 0.0]], [[88.0, 88.0, 0.0], [84.0, 92.0, 0.0]], 4.0 + andas * 0.5, -44.0); q.planta = false; q }
        Klipp::SittaMark => { let mut q = p([[30.0, -30.0, 0.0], [20.0, -30.0, 0.0]], [[80.0, 30.0, 0.0], [75.0, 40.0, 0.0]], 8.0, -80.0); q.planta = false; q }
        Klipp::Knaboja => p([[55.0, -35.0, 0.0], [50.0, -35.0, 0.0]], [[2.0, 92.0, 30.0], [-2.0, 92.0, 30.0]], 14.0, 0.0),
        Klipp::Ligga => { let mut q = p([[4.0, -8.0, 0.0], [-4.0, -8.0, 0.0]], [[6.0, 10.0, 0.0], [2.0, 6.0, 0.0]], 0.0, 0.0); q.rot = -88.0 + andas * 0.6; q }
        Klipp::Befalla => p([[150.0, -10.0, 0.0], [-12.0, -10.0, 0.0]], [[8.0, 2.0, 0.0], [-10.0, 4.0, 0.0]], -6.0, 0.0),
        Klipp::Tala => p([[38.0 + andas * 6.0, -55.0, 0.0], [-6.0, -12.0, 0.0]], [[4.0, 3.0, 0.0], [-4.0, 3.0, 0.0]], 2.0, 0.0),
        Klipp::Be => p([[70.0, -30.0, 0.0], [64.0, -34.0, 0.0]], [[4.0, 6.0, 0.0], [-4.0, 6.0, 0.0]], 16.0, 0.0),
        Klipp::Rad => p([[115.0, -105.0, 0.0], [100.0, -100.0, 0.0]], [[6.0, 14.0, 0.0], [-8.0, 14.0, 0.0]], -10.0, -3.0),
        Klipp::Skrika => p([[-40.0, -20.0, 0.0], [60.0, -10.0, 0.0]], [[10.0, 6.0, 0.0], [-12.0, 6.0, 0.0]], -10.0, 0.0),
        Klipp::Vacka => p([[62.0 + (t * 14.0).sin() * 10.0, -15.0, 0.0], [40.0, -20.0, 0.0]], [[14.0, 20.0, 0.0], [-18.0, 16.0, 0.0]], 32.0, -4.0),
        Klipp::Hoppa => { let mut q = p([[70.0, -60.0, 0.0], [60.0, -60.0, 0.0]], [[40.0, 80.0, 0.0], [30.0, 85.0, 0.0]], 10.0, 0.0); q.planta = false; q }
        Klipp::Peka => p([[85.0, -4.0, 0.0], [-8.0, -12.0, 0.0]], [[6.0, 3.0, 0.0], [-6.0, 3.0, 0.0]], 0.0, 0.0),
        // ge: båda händerna fram med något i dem; ta: framåtlutad, räcker ner; bära: armarna böjda framför bröstet
        Klipp::Ge => p([[75.0, -10.0, 0.0], [70.0, -15.0, 0.0]], [[6.0, 4.0, 0.0], [-6.0, 4.0, 0.0]], 6.0, 0.0),
        Klipp::Ta => p([[52.0, -5.0, 0.0], [46.0, -5.0, 0.0]], [[10.0, 22.0, 0.0], [-6.0, 18.0, 0.0]], 24.0, -3.0),
        Klipp::Bara => p([[40.0, -80.0, 0.0], [36.0, -84.0, 0.0]], [[5.0, 4.0, 0.0], [-5.0, 4.0, 0.0]], -4.0 + andas * 0.4, 0.0),
        // äta: sitter på marken med handen mot munnen (handen går upp och ner)
        Klipp::Ata => { let mut q = p([[30.0 + (t * 2.2).sin().max(0.0) * 25.0, -120.0, 0.0], [20.0, -30.0, 0.0]], [[80.0, 30.0, 0.0], [75.0, 40.0, 0.0]], 8.0, -80.0); q.planta = false; q }
        // äta stående (påsken i hast, ax på vägen): handen upp till munnen och ner igen
        Klipp::AtaSta => p([[25.0 + (t * 2.2).sin().max(0.0) * 20.0, -125.0, 0.0], [10.0, -25.0, 0.0]], [[4.0, 3.0, 0.0], [-4.0, 3.0, 0.0]], 3.0, 0.0),
        // ligga till bords: på vänster sida, uppstödd på armbågen, äter med höger hand, benen bort från bordet
        // (i bild från sidan: sitter på marken/bädden, överkroppen lutad bakåt, bakre armen stöder mot underlaget)
        Klipp::LiggaTillBords => { let mut q = p([[30.0 + (t * 2.0).sin().max(0.0) * 25.0, -115.0, 0.0], [-35.0, 5.0, 0.0]], [[85.0, 15.0, 0.0], [80.0, 25.0, 0.0]], -32.0, -84.0); q.hals = 30.0; q.planta = false; q }
        // be stående med lyfta händer och blicken uppåt (1 Tim 2:8, Joh 17:1)
        Klipp::Korsfast => { let mut q = p([[102.0, 0.0, 0.0], [-102.0, 0.0, 0.0]], [[7.0, 14.0, 42.0], [3.0, 12.0, 42.0]], 0.0, andas * 0.4); q.hals = 26.0 + andas; q.planta = false; q }
        Klipp::BeLyft => { let mut q = p([[155.0, -20.0, 0.0], [125.0, -30.0, 0.0]], [[3.0, 3.0, 0.0], [-3.0, 3.0, 0.0]], -5.0, 0.0); q.hals = -18.0; q }
        // falla ner på sitt ansikte: på knä, överkroppen ner mot marken, armarna framåt på marken
        // (sitter på hälarna, böjer sig fram tills pannan nästan når marken, händerna i marken framför)
        Klipp::Prostrera => { let mut q = p([[25.0, 5.0, 0.0], [15.0, 5.0, 0.0]], [[85.0, 160.0, 0.0], [80.0, 160.0, 0.0]], 70.0, -62.0); q.hals = 10.0; q.planta = false; q }
        // bära på axeln (kors, bädd): främre handen håller vid axeln, lätt framåtlutad
        Klipp::BaraAxel => p([[155.0, -165.0, 0.0], [20.0, -20.0, 0.0]], [[5.0, 4.0, 0.0], [-5.0, 4.0, 0.0]], 10.0, 0.0),
        // bära på huvudet (kruka, korg): ena handen uppe och stöder bördan, rak rygg
        Klipp::BaraHuvud => p([[170.0, -35.0, 0.0], [-6.0, -12.0, 0.0]], [[4.0, 3.0, 0.0], [-4.0, 3.0, 0.0]], -2.0, 0.0),
        // röra vid: främre handen fram, lägre än att peka (bota, smörja, tvätta, döpa)
        Klipp::Rora => p([[68.0, -22.0, 0.0], [-6.0, -12.0, 0.0]], [[8.0, 6.0, 0.0], [-6.0, 4.0, 0.0]], 10.0, 0.0),
        // ---- spelets rörelser (och fler för regin) ----
        // huka: djupt böjda knän, överkroppen fram, armarna framför för balansen
        Klipp::Huka => p([[35.0 + andas, -40.0, 0.0], [25.0 - andas, -45.0, 0.0]], [[85.0, 120.0, -10.0], [60.0, 125.0, 0.0]], 42.0 + andas * 0.5, -46.0),
        // smyga hukad: gångcykeln med böjda knän, korta steg
        Klipp::HukaGa => { let (a, b, h) = cykel(&GA_NYCKLAR, fas, 0.9); let mut q = p([[30.0 - b[0] * 0.4, -45.0, 0.0], [25.0 - a[0] * 0.4, -45.0, 0.0]], [[a[0] + 55.0, a[1] + 85.0, a[2]], [b[0] + 55.0, b[1] + 85.0, b[2]]], 40.0, -42.0 + h); q.gang = 1.0; q }
        // ligga på magen: kroppen vriden framåt, armarna under huvudet
        Klipp::LiggaMage => { let mut q = p([[172.0, 45.0, 0.0], [160.0, 35.0, 0.0]], [[2.0, 4.0, -85.0], [-2.0, 6.0, -85.0]], 0.0, 0.0); q.rot = -88.0 + andas * 0.4; q.hals = -72.0; q }
        // åla: på magen, armarna drar växelvis och knäna växelvis upp
        Klipp::Krypa => { let s = (fas * std::f32::consts::TAU).sin(); let mut q = p([[172.0 + s * 14.0, 45.0 + s * 30.0, 0.0], [165.0 - s * 14.0, 35.0 - s * 30.0, 0.0]], [[2.0 + s * 10.0, 4.0 + s.max(0.0) * 35.0, -85.0], [-2.0 - s * 10.0, 4.0 + (-s).max(0.0) * 35.0, -85.0]], 0.0, 0.0); q.rot = -88.0; q.hals = -72.0; q }
        // sova: på sidan, knäna uppdragna, händerna under kinden
        Klipp::Sova => { let mut q = p([[100.0, -120.0, 0.0], [70.0, -100.0, 0.0]], [[55.0, 70.0, 0.0], [45.0, 80.0, 0.0]], 8.0, 0.0); q.rot = -86.0 + andas * 0.5; q.hals = 12.0; q }
        // bunden (i kedjor): händerna samman framför, låga, lätt framåtböjd
        Klipp::Bunden => p([[28.0, -50.0, 0.0], [32.0, -48.0, 0.0]], [[3.0, 3.0, 0.0], [-3.0, 3.0, 0.0]], 8.0 + andas * 0.6, 0.0),
        // stöta till (i sidan, Apg 12:7): en kort knuff med främre handen, framåtlutad
        Klipp::Stota => { let k = ((t * 3.0).fract() * 2.0 - 1.0).abs(); p([[40.0 + k * 35.0, -40.0 + k * 35.0, 0.0], [-10.0, -15.0, 0.0]], [[20.0, 15.0, 0.0], [-15.0, 10.0, 0.0]], 18.0 + k * 6.0, -4.0) }
        // vinka: främre armen uppe, handen svänger
        Klipp::Vinka => p([[150.0 + (t * 6.0).sin() * 15.0, -30.0 + (t * 6.0).sin() * 25.0, 0.0], [-6.0, -12.0, 0.0]], [[4.0, 3.0, 0.0], [-4.0, 3.0, 0.0]], -3.0, 0.0),
        // simma: liggande i vattnet, crawl (armarna växelvis runt), benen sparkar
        Klipp::Simma => { let a = fas * 360.0; let s = (fas * std::f32::consts::TAU * 2.0).sin(); let mut q = p([[a, -20.0, 0.0], [a + 180.0, -20.0, 0.0]], [[-s * 15.0, 10.0, 30.0], [s * 15.0, 10.0, 30.0]], 0.0, 0.0); q.rot = -80.0; q.hals = -65.0; q.planta = false; q }
        // falla bakåt: armarna upp och ut, ena benet lyft
        Klipp::Falla => { let mut q = p([[130.0, -20.0, 0.0], [-60.0, -20.0, 0.0]], [[45.0, 30.0, 0.0], [-5.0, 10.0, 0.0]], -25.0, 0.0); q.rot = -25.0; q.planta = false; q }
        // kasta (sten, nät, lott): armen bakåt och sedan fram över axeln, en gång per sekund
        Klipp::Kasta => { let k = t.fract(); let s = if k < 0.6 { k / 0.6 } else { 1.0 - (k - 0.6) / 0.4 }; let s = s * s * (3.0 - 2.0 * s); p([[-60.0 + (1.0 - s) * 230.0, -40.0 - (1.0 - s) * 20.0, 0.0], [30.0, -30.0, 0.0]], [[25.0, 10.0, 0.0], [-25.0, 10.0, 0.0]], -10.0 + (1.0 - s) * 30.0, -3.0) }
        // landa: djupt i knäna efter hoppet, armarna ut
        Klipp::Landa => p([[60.0, -20.0, 0.0], [50.0, -25.0, 0.0]], [[75.0, 110.0, -10.0], [55.0, 115.0, 0.0]], 36.0, -34.0),
        // lyfta upp något från marken (böjda knän, rak rygg, händerna nere framför)
        Klipp::Lyfta => p([[45.0, -10.0, 0.0], [40.0, -10.0, 0.0]], [[70.0, 95.0, -10.0], [50.0, 100.0, 0.0]], 35.0, -25.0),
    }
}

/// Riggens leder i cm (figuren tittar åt +x)
#[derive(Clone, Copy, Debug, Default)]
pub struct Leder {
    /// höftlederna (låret börjar här, så att det har samma längd i varje pose)
    pub hoftled: [(f32, f32); 2], pub hoft: (f32, f32), pub nacke: (f32, f32), pub huvud: (f32, f32), pub huvud_v: f32,
    pub axel: [(f32, f32); 2], pub armb: [(f32, f32); 2], pub hand: [(f32, f32); 2],
    pub knä: [(f32, f32); 2], pub fotled: [(f32, f32); 2], pub ta: [(f32, f32); 2] }

fn rikt(grader: f32) -> (f32, f32) { let a = grader.to_radians(); (a.sin(), -a.cos()) }
fn plus(a: (f32, f32), d: (f32, f32), l: f32) -> (f32, f32) { (a.0 + d.0 * l, a.1 + d.1 * l) }

pub const LAR: f32 = 44.0; pub const SKEN: f32 = 44.0; pub const FOT: f32 = 21.0;
pub const OVERARM: f32 = 29.0; pub const UNDERARM: f32 = 25.0; pub const RYGG: f32 = 50.0;

/// Tvåbens-IK i 2D med cosinussatsen (Juckett): vinklar (från lodrätt nedåt) för ben 1 och 2 så att änden når målet.
/// `bak` väljer böjriktning (knän bakåt, armbågar framåt).
pub fn ik2(rot: (f32, f32), mal: (f32, f32), l1: f32, l2: f32, bak: bool) -> (f32, f32) {
    let (dx, dy) = (mal.0 - rot.0, mal.1 - rot.1);
    let d = (dx * dx + dy * dy).sqrt().clamp((l1 - l2).abs() + 0.01, l1 + l2 - 0.01);
    let bas = dx.atan2(-dy).to_degrees(); // 0 = nedåt
    let a1 = ((l1 * l1 + d * d - l2 * l2) / (2.0 * l1 * d)).clamp(-1.0, 1.0).acos().to_degrees();
    let a2 = ((l1 * l1 + l2 * l2 - d * d) / (2.0 * l1 * l2)).clamp(-1.0, 1.0).acos().to_degrees();
    if bak { (bas + a1, bas + a1 - (180.0 - a2)) } else { (bas - a1, bas - a1 + (180.0 - a2)) }
}

pub fn leder(p: &Pose) -> Leder {
    let mut l = Leder::default();
    let hoft = (p.hx, 95.0 + p.hy);
    l.hoft = hoft;
    let rygg = (p.kropp.to_radians().sin(), p.kropp.to_radians().cos());
    l.nacke = plus(hoft, rygg, RYGG);
    let hv = p.kropp + p.hals;
    l.huvud_v = hv;
    l.huvud = plus(l.nacke, (hv.to_radians().sin(), hv.to_radians().cos()), 13.0);
    for s in 0..2 {
        let ax = plus(plus(l.nacke, rygg, -5.0), (1.0, 0.0), if s == 0 { 2.5 } else { -3.0 });
        l.axel[s] = ax;
        let a1 = p.kropp + p.arm[s][0];
        l.armb[s] = plus(ax, rikt(a1), OVERARM);
        l.hand[s] = plus(l.armb[s], rikt(a1 - p.arm[s][1]), UNDERARM);
        let hp = plus(hoft, (1.0, 0.0), if s == 0 { 2.0 } else { -2.0 });
        l.hoftled[s] = hp;
        let t = p.ben[s][0];
        l.knä[s] = plus(hp, rikt(t), LAR);
        let sk = t - p.ben[s][1];
        l.fotled[s] = plus(l.knä[s], rikt(sk), SKEN);
        l.ta[s] = plus(l.fotled[s], rikt(sk + 90.0 + p.ben[s][2]), FOT);
    }
    if p.rot.abs() > 0.1 {
        let (s, c) = p.rot.to_radians().sin_cos();
        let r = |q: (f32, f32)| { let (x, y) = (q.0 - hoft.0, q.1 - hoft.1); (hoft.0 + x * c - y * s, hoft.1 + x * s + y * c) };
        l.nacke = r(l.nacke); l.huvud = r(l.huvud); l.huvud_v -= p.rot;
        for s_ in 0..2 { l.axel[s_] = r(l.axel[s_]); l.armb[s_] = r(l.armb[s_]); l.hand[s_] = r(l.hand[s_]); l.knä[s_] = r(l.knä[s_]); l.fotled[s_] = r(l.fotled[s_]); l.ta[s_] = r(l.ta[s_]); l.hoftled[s_] = r(l.hoftled[s_]); }
    }
    // ställ på marken: lägsta punkten (fot, tå, knä, huvud) på y = 0
    if p.planta || p.rot.abs() > 0.1 {
        let mut lag = f32::MAX;
        for s in 0..2 { for q in [l.fotled[s].1 - 6.0, l.ta[s].1 - 3.0, l.knä[s].1 - 6.0, l.hand[s].1 - 4.0] { lag = lag.min(q); } }
        lag = lag.min(l.huvud.1 - 13.0).min(l.hoft.1 - 12.0);
        let d = -lag;
        let fl = |q: &mut (f32, f32)| q.1 += d;
        fl(&mut l.hoft); fl(&mut l.nacke); fl(&mut l.huvud);
        for s in 0..2 { fl(&mut l.axel[s]); fl(&mut l.armb[s]); fl(&mut l.hand[s]); fl(&mut l.knä[s]); fl(&mut l.fotled[s]); fl(&mut l.ta[s]); fl(&mut l.hoftled[s]); }
    }
    // tyngdpunkten: figuren står där fötterna står (förut där höften var – lutade han sig fram kom han för långt fram, och i huk
    // stack knäna ut framför). Till 70 % efter fötternas mitt, resten efter höften, så att gången inte gungar.
    if p.planta && p.rot.abs() < 10.0 {
        let stod = (0..2).map(|s| (l.fotled[s].0 + l.ta[s].0) * 0.5).sum::<f32>() * 0.5;
        let d = -stod * 0.7 * (1.0 - p.gang);
        let fx = |q: &mut (f32, f32)| q.0 += d;
        fx(&mut l.hoft); fx(&mut l.nacke); fx(&mut l.huvud);
        for s in 0..2 { fx(&mut l.axel[s]); fx(&mut l.armb[s]); fx(&mut l.hand[s]); fx(&mut l.knä[s]); fx(&mut l.fotled[s]); fx(&mut l.ta[s]); fx(&mut l.hoftled[s]); }
    }
    l
}

/// Utseende
#[derive(Clone, Debug)]
pub struct Utseende {
    pub hud: &'static str, pub har: &'static str, pub frisyr: Frisyr, pub skagg: bool,
    pub tunika: &'static str, pub mantel: Option<&'static str>, pub balte: &'static str, pub trasor: bool, pub alder: f32,
    pub huvud: Huvud, pub kvinna: bool,
    /// en av KLAD målad docka i stället för figuren ur delarna ovan (src/docka.rs), och hennes storlek mot verkligheten
    pub docka: crate::docka::Docka, pub storlek: f32,
}
impl Utseende {
    /// allt som syns på figuren: ingår i ritcachens nyckel. Förut gällde nyckeln bara figurens nummer, så när en ny scen gav numret till
    /// någon annan kunde den förras kläder och färger komma tillbaka i en pose som redan var ritad (2026-12-22).
    pub fn nyckel(&self) -> u64 {
        use std::hash::{Hash, Hasher}; let mut h = crate::bild::Fx(0);
        (self.hud, self.har, self.tunika, self.mantel, self.balte).hash(&mut h); (self.skagg, self.trasor, self.kvinna, self.frisyr as u8, self.alder.to_bits(), self.storlek.to_bits()).hash(&mut h);
        match self.huvud { Huvud::Bar => 0u8.hash(&mut h), Huvud::Duk(c) => (1u8, c).hash(&mut h), Huvud::Sloja(c) => (2u8, c).hash(&mut h), Huvud::Krona => 3u8.hash(&mut h), Huvud::Hjalm => 4u8.hash(&mut h) }
        match self.docka { crate::docka::Docka::Person(p) => (1u8, p).hash(&mut h), crate::docka::Docka::Djur(p) => (2u8, p).hash(&mut h), _ => 0u8.hash(&mut h) } h.finish()
    }
}
/// Huvudbonad: huvudduk (män), slöja (kvinnor), krona (kungar, drottningar), hjälm (soldater)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Huvud { Bar, Duk(&'static str), Sloja(&'static str), Krona, Hjalm }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Frisyr { Kort, Lang, Vild, Lockig }

/// Munformerna (Toon Boom/Rhubarb): A m b p, B s d k t i, C e, D a ä, E o å, F u y ö, G f v, X tyst
pub fn munform(c: char) -> u8 {
    match c.to_lowercase().next().unwrap_or(' ') {
        'm' | 'b' | 'p' => 0, 's' | 'd' | 'j' | 'i' | 'k' | 't' | 'n' | 'l' | 'r' | 'g' | 'h' | 'c' | 'z' | 'x' | 'q' => 1,
        'e' | 'é' => 2, 'a' | 'ä' => 3, 'o' | 'å' => 4, 'u' | 'y' | 'ö' | 'w' => 5, 'f' | 'v' => 6, _ => 7,
    }
}

pub struct Ansikte { pub mun: u8, pub blink: bool, pub min: i8 /* -1 rädd, 0, 1 sträng, 2 glad */, pub sover: bool, /// blicken: bakåt/framåt och ner/upp (src/blick.rs)
    pub oga: (i8, i8) }

/// En avsmalnande kapsel (lem) som path-data.
fn kapsel_d(d: &mut String, a: (f32, f32), b: (f32, f32), ra: f32, rb: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    // en punkt (handen): en cirkel med två bågar (en båge till samma punkt ritas inte i SVG)
    if dx.abs() + dy.abs() < 0.01 { let r = ra.max(rb); w!(d, "M{} {}a{} {} 0 1 0 {} 0a{} {} 0 1 0 {} 0Z", N(a.0 - r), N(a.1), N(r), N(r), N(2.0 * r), N(r), N(r), N(-2.0 * r)); return; }
    let l = (dx * dx + dy * dy).sqrt().max(0.01);
    let (nx, ny) = (-dy / l, dx / l);
    // ändarna buktar utåt: i skärmkoordinater (y nedåt) går bågen från +n via riktningen till −n moturs, alltså
    // sweep = 0. Med sweep = 1 buktade båda ändarna inåt och gav hack vid häl, tå och ärmslut.
    w!(d, "M{} {}L{} {}A{} {} 0 0 0 {} {}L{} {}A{} {} 0 0 0 {} {}Z",
        N(a.0 + nx * ra), N(a.1 + ny * ra), N(b.0 + nx * rb), N(b.1 + ny * rb), N(rb), N(rb), N(b.0 - nx * rb), N(b.1 - ny * rb), N(a.0 - nx * ra), N(a.1 - ny * ra), N(ra), N(ra), N(a.0 + nx * ra), N(a.1 + ny * ra));
}
thread_local! { static KAPSLAR: std::cell::RefCell<std::collections::HashMap<(u32, u32, u32), String>> = Default::default(); }
/// En kapsel som grafikkortet ritar utan text (WebGL-läget, 2026-12-09): formen (längd och radier i lokala
/// koordinater), konturen eller färgen, och matrisen som vrider och flyttar den på plats i figuren.
#[derive(Clone)]
pub struct Lem { pub form: (u32, u32, u32), pub kontur: bool, pub farg: String, pub bredd: f32, pub mat: [f32; 6] }
thread_local! {
    /// Some: lem() samlar kapslarna här och skriver bara en markör "<!--L i-->" som egen del (bild::rita_aktor_gl)
    pub static LEMMAR: std::cell::RefCell<Option<Vec<Lem>>> = const { std::cell::RefCell::new(None) };
}
/// kapselns text (bara när grafikkortet inte redan har formen)
pub fn lem_text(l: &Lem) -> String {
    let d = KAPSLAR.with(|k| { let mut k = k.borrow_mut(); if k.len() > 4000 { k.clear(); } k.entry(l.form).or_insert_with(|| { let mut d = String::new(); kapsel_d(&mut d, (0.0, 0.0), (f32::from_bits(l.form.0), 0.0), f32::from_bits(l.form.1), f32::from_bits(l.form.2)); d }).clone() });
    if l.kontur { format!(r##"<path d="{d}" fill="{KONTUR}" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"##, N(l.bredd)) } else { format!(r##"<path d="{d}" fill="{}"/>"##, l.farg) }
}
/// En hel lem (överarm + underarm + hand, eller ben + fot) ritad som i Toon Boom: först konturlagret för alla
/// delar (en path, konturfärg, linjen utanför formen), sedan färglagret ovanpå (en path per färg). Färgen täcker
/// konturen där delarna möts, så leden syns inte som skarvar – armen blir en sammanhängande form.
/// Lemmar (armar, ben, händer, fötter): kapslar mellan leder, först alla konturer, sedan färgerna. Varje kapsel ritas i
/// sina egna koordinater (från 0 0 längs x, så lång som benet) med en transform som vrider och flyttar den till leden
/// (2026-12-08): formen är då densamma bild efter bild – bara vridningen ändras när figuren rör sig – så att WebGL kan
/// återanvända trianglarna (förut var varje pose nya former i skärmkoordinater). Bilden blir densamma.
fn lem(s: &mut String, delar: &[((f32, f32), (f32, f32), f32, f32, &str)], lw: f32) {
    let lokal = |a: (f32, f32), b: (f32, f32), ra: f32, rb: f32| -> (String, String) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt();
        let (c, sn) = if l > 1e-4 { (dx / l, dy / l) } else { (1.0, 0.0) };
        // längden avrundad till en kvarts bildpunkt, så att samma ben ger samma form (avrundningsfel i vridningen gav
        // annars nya former bild efter bild)
        // (2026-12-09) och i steg om 3 % (ett ben som förkortas när figuren rör sig gav ändå en ny form var tredje bild):
        // matrisen sträcker formen till rätt längd, rundningen i ändarna blir högst 1,5 % oval – syns inte
        let lq = if l > 8.0 { 1.03f32.powf((l.ln() / 1.03f32.ln()).round()) } else { ((l * 4.0).round() / 4.0).max(0.25) };
        let sx = l / lq;
        // (2026-12-09) kapselns bana ihågkommen per längd och radier (radierna på en tjugondels bildpunkt): att skriva
        // bågarna som text var den största kostnaden när figurerna ritades om
        let (qa, qb) = ((ra * 20.0).round() / 20.0, (rb * 20.0).round() / 20.0);
        let d = KAPSLAR.with(|k| { let mut k = k.borrow_mut(); if k.len() > 4000 { k.clear(); } k.entry((lq.to_bits(), qa.to_bits(), qb.to_bits())).or_insert_with(|| { let mut d = String::new(); kapsel_d(&mut d, (0.0, 0.0), (lq, 0.0), qa, qb); d }).clone() });
        (d, format!("matrix({} {} {} {} {} {})", N4(c * sx), N4(sn * sx), N4(-sn), N4(c), N(a.0), N(a.1)))
    };
    // varje kapsel en egen del i bilden (bild::DEL): en del med bara en transform kan WebGL rita ur sparade trianglar
    // WebGL-läget: kapslarna som data (ingen text), en markör per kapsel i samma ordning som texten skulle ha haft
    let samlar = LEMMAR.with(|l| l.borrow().is_some());
    if samlar {
        let geo: Vec<((u32, u32, u32), [f32; 6])> = delar.iter().map(|(a, b, ra, rb, _)| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt();
            let (c, sn) = if l > 1e-4 { (dx / l, dy / l) } else { (1.0, 0.0) };
            let lq = if l > 8.0 { 1.03f32.powf((l.ln() / 1.03f32.ln()).round()) } else { ((l * 4.0).round() / 4.0).max(0.25) };
            let sx = l / lq;
            let (qa, qb) = ((ra * 20.0).round() / 20.0, (rb * 20.0).round() / 20.0);
            ((lq.to_bits(), qa.to_bits(), qb.to_bits()), [c * sx, sn * sx, -sn, c, a.0, a.1])
        }).collect();
        LEMMAR.with(|l| { let mut l = l.borrow_mut(); let v = l.as_mut().unwrap();
            for (form, mat) in &geo { s.push_str(crate::bild::DEL); w!(s, "<!--L {}-->", v.len()); v.push(Lem { form: *form, kontur: true, farg: String::new(), bredd: lw * 2.0, mat: *mat }); }
            for ((form, mat), (_, _, _, _, c)) in geo.iter().zip(delar) { s.push_str(crate::bild::DEL); w!(s, "<!--L {}-->", v.len()); v.push(Lem { form: *form, kontur: false, farg: c.to_string(), bredd: 0.0, mat: *mat }); }
        });
        s.push_str(crate::bild::DEL);
        return;
    }
    // varje kapsel räknas en gång (förut två: en för konturen, en för fyllningen)
    let lokala: Vec<(String, String)> = delar.iter().map(|(a, b, ra, rb, _)| lokal(*a, *b, *ra, *rb)).collect();
    let bredd = N(lw * 2.0);
    for (d, t) in &lokala { s.push_str(crate::bild::DEL); w!(s, r#"<path d="{d}" transform="{t}" fill="{KONTUR}" stroke="{KONTUR}" stroke-width="{bredd}" stroke-linejoin="round"/>"#); }
    for ((d, t), (_, _, _, _, c)) in lokala.iter().zip(delar) { s.push_str(crate::bild::DEL); w!(s, r#"<path d="{d}" transform="{t}" fill="{c}"/>"#); }
    s.push_str(crate::bild::DEL);
}
/// en lins från a till b, bredast på mitten (w = halva bredden): veck, ljuskanter. Skärmkoordinater.
fn lins(d: &mut String, a: (f32, f32), b: (f32, f32), w: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = (dx * dx + dy * dy).sqrt().max(0.01);
    let (nx, ny) = (-dy / l * w * 2.0, dx / l * w * 2.0); let (mx, my) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    w!(d, "M{} {}Q{} {} {} {}Q{} {} {} {}Z", N(a.0), N(a.1), N(mx + nx), N(my + ny), N(b.0), N(b.1), N(mx - nx), N(my - ny), N(a.0), N(a.1));
}
fn kapsel(s: &mut String, a: (f32, f32), b: (f32, f32), ra: f32, rb: f32, fyll: &str, lw: f32) { lem(s, &[(a, b, ra, rb, fyll)], lw); }
/// blanda c mot en annan färg (t = 0..1): ljuspunkter i mörkt hår blir varmare, inte bara ljusare
fn blanda(c: &str, mot: (f32, f32, f32), t: f32) -> String {
    let h = c.trim_start_matches('#'); if h.len() != 6 { return c.to_string(); }
    let v = |i: usize, m: f32| (u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f32 * (1.0 - t) + m * t) as u8;
    format!("#{:02x}{:02x}{:02x}", v(0, mot.0), v(2, mot.1), v(4, mot.2))
}
fn morkare(c: &str, k: f32) -> String {
    let h = c.trim_start_matches('#');
    if h.len() != 6 { return c.to_string(); }
    let v = |i: usize| (u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0) as f32 * k).min(255.0) as u8;
    format!("#{:02x}{:02x}{:02x}", v(0), v(2), v(4))
}

/// Ritar en person. `x, y` = fötternas skärmläge, `k` = px per cm, `vand` = ±1. `mantel_slap` = mantelns eftersläpning (cm).
pub fn rita_person(s: &mut String, u: &Utseende, pose: &Pose, x: f32, y: f32, k: f32, vand: f32, a: &Ansikte, mantel_slap: f32, lw: f32) {
    if crate::docka::rita_om(s, u, pose, x, y, k, vand, a, mantel_slap, lw) { return; }
    let l = leder(pose);
    let sk = |q: (f32, f32)| (x + q.0 * k * vand, y - q.1 * k);
    let hud_b = morkare(u.hud, 0.86);
    let tun_b = morkare(u.tunika, 0.82);
    let r = |cm: f32| cm * k;
    // Armen som i Toon Boom (classical articulation): underarm + hand är en sammanhängande form (kontur först,
    // färg ovanpå). Ärmen är ett rör ovanpå: färgen täcker axeln utan någon kontur där (ärmen hör till tunikan,
    // så ingen söm syns över axeln), konturen ritas bara längs ärmens sidor och vid manschetten, som är rak och
    // lite vidare än underarmen – så att armen kommer ut ur ärmen i stället för att se avkapad ut.
    let arm = |s: &mut String, i: usize, tun: &str, hud: &str| {
        let (a, e, h) = (l.axel[i], l.armb[i], l.hand[i]);
        lem(s, &[(sk(e), sk(h), r(3.6), r(3.0), hud), (sk(h), sk(h), r(3.9), r(3.9), hud)], lw);
        let m = (e.0 + (h.0 - e.0) * 0.22, e.1 + (h.1 - e.1) * 0.22); // manschetten strax nedanför armbågen
        let (dx, dy) = (m.0 - a.0, m.1 - a.1); let len = (dx * dx + dy * dy).sqrt().max(0.01);
        let (nx, ny) = (-dy / len, dx / len);
        let (ra, rm) = (5.2, 5.6);
        let p = |q: (f32, f32), n: f32| sk((q.0 + nx * n, q.1 + ny * n));
        let (a1, a2, m1, m2) = (p(a, ra), p(a, -ra), p(m, rm), p(m, -rm));
        let (ax, ay) = sk(a);
        // WebGL-läget: ärmen i egna koordinater längs armen (längden i steg om 3 %, matrisen vrider och sträcker), så
        // att samma ärm blir samma form i alla poser (2026-12-09). Ärmen är symmetrisk kring armen, så vändningen
        // spelar ingen roll.
        if samlar() {
            let (sa, sm) = ((ax, ay), sk(m)); let (dx, dy) = (sm.0 - sa.0, sm.1 - sa.1); let l = (dx * dx + dy * dy).sqrt();
            let (c, sn) = if l > 1e-4 { (dx / l, dy / l) } else { (1.0, 0.0) };
            let lq = if l > 8.0 { 1.03f32.powf((l.ln() / 1.03f32.ln()).round()) } else { ((l * 4.0).round() / 4.0).max(0.25) };
            let sx = l / lq;
            let (qa, qm) = ((r(ra) * 20.0).round() / 20.0, (r(rm) * 20.0).round() / 20.0);
            let b = |p: f32, q: f32| p + (q - p) * 0.35;
            s.push_str(crate::bild::DEL);
            w!(s, r#"<g transform="matrix({} {} {} {} {} {})"><path d="M0 {}L{} {}L{} {}L0 {}Z" fill="{tun}"/><circle cx="0" cy="0" r="{}" fill="{tun}"/><path d="M{} {}L{} {}L{} {}L{} {}" fill="none" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round" stroke-linecap="round"/></g>"#,
                c * sx, sn * sx, -sn, c, ax, ay, N(qa), N(lq), N(qm), N(lq), N(-qm), N(-qa), N(qa), N(b(0.0, lq)), N(b(qa, qm)), N(lq), N(qm), N(lq), N(-qm), N(b(0.0, lq)), N(b(-qa, -qm)), N(lw));
            s.push_str(crate::bild::DEL);
            return;
        }
        w!(s, r#"<path d="M{} {}L{} {}L{} {}L{} {}Z" fill="{tun}"/><circle cx="{}" cy="{}" r="{}" fill="{tun}"/>"#, N(a1.0), N(a1.1), N(m1.0), N(m1.1), N(m2.0), N(m2.1), N(a2.0), N(a2.1), N(ax), N(ay), N(r(ra)));
        // sidolinjerna börjar en bit ner på ärmen: närmast axeln ligger ärmen över tunikan och ska inte ha någon söm
        let fr = |p: (f32, f32), q: (f32, f32)| (p.0 + (q.0 - p.0) * 0.35, p.1 + (q.1 - p.1) * 0.35);
        let (b1, b2) = (fr(a1, m1), fr(a2, m2));
        w!(s, r#"<path d="M{} {}L{} {}L{} {}L{} {}" fill="none" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round" stroke-linecap="round"/>"#, N(b1.0), N(b1.1), N(m1.0), N(m1.1), N(m2.0), N(m2.1), N(b2.0), N(b2.1), N(lw));
    };
    let ben = |s: &mut String, i: usize, hud: &str| {
        // foten är en sko från hälen (bakom fotleden) till tån: hälen fyller hörnet mellan underben och fot, så att
        // det inte blir något hack bakom hälen (två rundade delar som möts i rät vinkel lämnar annars ett hack)
        let (fl, ta) = (l.fotled[i], l.ta[i]);
        let (dx, dy) = (ta.0 - fl.0, ta.1 - fl.1); let len = (dx * dx + dy * dy).sqrt().max(0.01);
        // hälen bakom fotleden, förskjuten vinkelrätt mot foten (förut rakt nedåt: då ändrades fotens längd med vinkeln)
        let hal = (fl.0 - dx / len * 3.4 + dy / len * 0.8, fl.1 - dy / len * 3.4 - dx / len * 0.8);
        let mut d = vec![(sk(l.knä[i]), sk(fl), r(5.0), r(3.8), hud), (sk(hal), sk(ta), r(3.6), r(2.6), "#6b4a2b")];
        // låret syns bara där inget plagg täcker det (trasor); annars ligger det dolt under tunikan
        // (förut ritades låret bara för trasor – när knät gick fram ur tunikan, i huk och hopp, saknade benet sin övre del)
        d.insert(0, (sk(l.hoftled[i]), sk(l.knä[i]), r(7.0), r(5.4), if u.trasor { hud } else { u.tunika }));
        lem(s, &d, lw);
    };
    // delarna i den ordning som design/lager.rs anger (längst bak först)
    for (del, _) in LAGER { match *del {
    "mantel_bak" => if let Some(m) = u.mantel {
        let ax = sk(l.axel[1]); let h = sk((l.hoft.0 - 10.0 - mantel_slap, (l.knä[1].1 - 18.0).max(8.0)));
        let h2 = sk((l.hoft.0 + 4.0 - mantel_slap * 0.6, (l.knä[0].1 - 16.0).max(10.0)));
        let n = sk(plus(l.nacke, (0.0, 1.0), -2.0));
        w!(s, r#"<path d="M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z" fill="{}" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"#,
            N(n.0), N(n.1), N(ax.0 - r(14.0) * vand), N((ax.1 + h.1) / 2.0), N(h.0), N(h.1), N(h2.0), N(h2.1), N(ax.0 + r(4.0) * vand), N((ax.1 + h2.1) / 2.0), N(n.0 + r(6.0) * vand), N(n.1), morkare(m, 0.8), N(lw));
    },
    "bakre_arm" => arm(s, 1, &tun_b, &hud_b),
    "bakre_ben" => ben(s, 1, &hud_b),
    "bar_kropp" => if u.trasor { kapsel(s, sk(l.hoft), sk(l.nacke), r(11.0), r(10.0), u.hud, lw); },
    "framre_ben" => ben(s, 0, u.hud),
    // tunika: axlar → midja → fåll som följer knäna (täcker båda låren)
    "plagg" => if !u.trasor {
        let (n, a0, a1) = (l.nacke, l.axel[0], l.axel[1]);
        let lang = if u.kvinna { 0.9 } else { 0.45 };
        let fåll = |i: usize| { let k_ = l.knä[i]; let f = l.fotled[i]; (k_.0 + (f.0 - k_.0) * lang, k_.1 + (f.1 - k_.1) * lang) };
        let midja_f = plus(l.hoft, (1.0, 0.0), 12.0); let midja_b = plus(l.hoft, (1.0, 0.0), -12.0);
        let (fa, fb) = (fåll(0), fåll(1));
        let (fram, bak) = if fa.0 > fb.0 { (fa, fb) } else { (fb, fa) };
        let pts = [plus(n, (1.0, 0.0), 6.0), plus(a0, (1.0, 0.0), 5.0), midja_f, (fram.0 + 7.0, fram.1), (bak.0 - 7.0, bak.1), midja_b, plus(a1, (1.0, 0.0), -6.0), plus(n, (1.0, 0.0), -5.0)];
        // målad som penselns motiv: 1 skuggtonen över hela plagget (med kontur), 2 grundfärgen något mindre och
        // förskjuten mot ljuset (skärmens övre vänster, oavsett vart figuren vänder sig), 3 en ljuskant på sidan mot
        // ljuset, 4 veck från höften mot varje fåll – de följer benen när man går
        let sp: Vec<(f32, f32)> = pts.iter().map(|q| sk(*q)).collect();
        let c = (sp.iter().map(|q| q.0).sum::<f32>() / sp.len() as f32, sp.iter().map(|q| q.1).sum::<f32>() / sp.len() as f32);
        let mut d = String::new(); let mut dm = String::new();
        for (i, q) in sp.iter().enumerate() { w!(d, "{}{} {}", if i == 0 { "M" } else { "L" }, N(q.0), N(q.1)); w!(dm, "{}{} {}", if i == 0 { "M" } else { "L" }, N(c.0 + (q.0 - c.0) * 0.82 - r(2.2)), N(c.1 + (q.1 - c.1) * 0.9 - r(1.4))); }
        w!(s, r#"<path d="{d}Z" fill="{tun_b}" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/><path d="{dm}Z" fill="{}"/>"#, N(lw), u.tunika);
        let ljus_t = morkare(u.tunika, 1.14);
        let (kant_a, kant_b) = if sp[1].0 < sp[6].0 { (sp[1], sp[2]) } else { (sp[6], sp[5]) };
        let mut dl = String::new(); lins(&mut dl, (kant_a.0 + r(2.2), kant_a.1 + r(1.5)), (kant_b.0 + r(1.5), kant_b.1 - r(2.0)), r(1.1));
        w!(s, r#"<path d="{dl}" fill="{ljus_t}"/>"#);
        let mut dv = String::new();
        for i in 0..2 { let h = sk(plus(l.hoft, (1.0, 0.0), if i == 0 { 5.0 } else { -5.0 })); let f = sk(fåll(i)); let f = (h.0 + (f.0 - h.0) * 0.92, h.1 + (f.1 - h.1) * 0.92); lins(&mut dv, (h.0, h.1 + r(4.0)), f, r(1.2)); }
        w!(s, r#"<path d="{dv}" fill="{}"/>"#, morkare(u.tunika, 0.62));
        let (b0, b1) = (sk(midja_b), sk(midja_f));
        w!(s, r#"<path d="M{} {}L{} {}" stroke="{}" stroke-width="{}" stroke-linecap="round"/>"#, N(b0.0), N(b0.1), N(b1.0), N(b1.1), u.balte, N(r(3.2)));
    } else {
        // trasor: höftskynke över låren
        let (h0, h1) = (sk(plus(l.hoft, (1.0, 0.0), -12.0)), sk(plus(l.hoft, (1.0, 0.0), 12.0)));
        let (k0, k1) = (sk(plus(l.knä[1], (0.0, 1.0), 14.0)), sk(plus(l.knä[0], (0.0, 1.0), 12.0)));
        w!(s, r#"<path d="M{} {}L{} {}L{} {}L{} {}L{} {}L{} {}Z" fill="{}" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"#,
            N(h0.0), N(h0.1), N(h1.0), N(h1.1), N(k1.0), N(k1.1), N((k0.0 + k1.0) / 2.0), N((k0.1 + k1.1) / 2.0 - r(5.0)), N(k0.0), N(k0.1), N(h0.0), N(h0.1), u.tunika, N(lw));
    },
    // mantelns band över den närmre axeln
    "mantel_fram" => if let Some(m) = u.mantel {
        let (a0, h) = (sk(plus(l.axel[0], (0.0, 1.0), 3.0)), sk((l.hoft.0 - 6.0 - mantel_slap * 0.4, l.hoft.1 - 22.0)));
        let a1 = sk(plus(l.axel[0], (1.0, 0.0), -9.0));
        w!(s, r#"<path d="M{} {}Q{} {} {} {}L{} {}Q{} {} {} {}Z" fill="{m}" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"#,
            N(a1.0), N(a1.1), N(a1.0 - r(4.0) * vand), N((a1.1 + h.1) / 2.0), N(h.0), N(h.1), N(h.0 + r(9.0) * vand), N(h.1 - r(6.0)), N(a0.0 + r(2.0) * vand), N((a0.1 + h.1) / 2.0), N(a0.0), N(a0.1), N(lw));
        let (mut dl, mut dv) = (String::new(), String::new());
        lins(&mut dl, (a1.0 + r(1.5) * vand, a1.1 + r(3.0)), (h.0 + r(2.0) * vand, h.1 - r(4.0)), r(1.0));
        lins(&mut dv, (a0.0 - r(1.0) * vand, a0.1 + r(4.0)), (h.0 + r(5.0) * vand, h.1 - r(5.0)), r(0.8));
        w!(s, r#"<path d="{dl}" fill="{}"/><path d="{dv}" fill="{}"/>"#, morkare(m, 1.15), morkare(m, 0.72));
    },
    "hals" => kapsel(s, sk(l.nacke), sk(plus(l.nacke, (l.huvud_v.to_radians().sin(), l.huvud_v.to_radians().cos()), 7.0)), r(4.2), r(4.0), u.hud, lw),
    "huvud" => { let (hx, hy) = sk(l.huvud); s.push_str(crate::bild::DEL); rita_huvud(s, u, hx, hy, k, vand, -(l.huvud_v) * vand, a, lw); s.push_str(crate::bild::DEL); }
    // bördan (kruka på huvudet, bjälke på axeln) – syns bara i de poserna
    "borda" => {
    if pose.arm[0][0] > 165.0 && pose.arm[0][1] > -40.0 && pose.kropp.abs() < 5.0 {
        let (hx, hy) = sk(plus(l.huvud, (0.0, 1.0), 13.0));
        w!(s, r##"<use href="#pkruka0" transform="translate({} {}) scale({:.4})"/>"##, N(hx), N(hy), k * 0.6);
    }
    if pose.arm[0][1] < -160.0 {
        let a = l.axel[0];
        let (b0, b1) = (sk((a.0 - 42.0, a.1 - 22.0)), sk((a.0 + 38.0, a.1 + 5.0)));
        w!(s, r##"<path d="M{} {}L{} {}" stroke="{KONTUR}" stroke-width="{}" stroke-linecap="round"/><path d="M{} {}L{} {}" stroke="#8a6040" stroke-width="{}" stroke-linecap="round"/>"##, N(b0.0), N(b0.1), N(b1.0), N(b1.1), N(r(7.0) + lw * 2.0), N(b0.0), N(b0.1), N(b1.0), N(b1.1), N(r(7.0)));
    }
    }
    "framre_arm" => arm(s, 0, u.tunika, u.hud),
    annat => debug_assert!(false, "okänd del i design/lager.rs: {annat}"),
    } }
}

/// Huvudet i lokala cm (radie ~12), profil åt höger, roteras med `vrid` grader
pub fn rita_huvud(s: &mut String, u: &Utseende, x: f32, y: f32, k: f32, vand: f32, vrid: f32, a: &Ansikte, lw: f32) {
    let lwl = lw / k;
    w!(s, r#"<g transform="translate({} {}) rotate({}) scale({} {})" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round" stroke-linecap="round">"#, N(x), N(y), N(vrid), N4(k * vand), N4(k), N(lwl));
    let har = u.har;
    // hår bak (långt/vilt)
    match u.frisyr {
        Frisyr::Lang => { w!(s, r#"<path d="M-6 -12Q-16 -8 -15 6Q-15 16 -9 20L-3 16Q-5 6 -2 -2Z" fill="{har}"/>"#); }
        Frisyr::Vild => { w!(s, r#"<path d="M-4 -13L-14 -14L-11 -7L-19 -2L-12 2L-17 10L-9 9L-11 18L-3 13L-2 0Z" fill="{har}"/>"#); }
        _ => {}
    }
    // skalle och öra
    w!(s, r#"<ellipse cx="0" cy="0" rx="10.5" ry="12" fill="{}"/>"#, u.hud);
    w!(s, r#"<path d="M9 -2Q13 0 12.5 3L10 4Z" fill="{}"/>"#, u.hud); // näsa
    // skugga under käken och bakhuvudets nedre del (ljuset ovanifrån), utan kontur
    w!(s, r#"<path d="M-9.5 3Q-5 11.5 5 11.6Q9.5 11 10.5 7Q5 9.6 -1 8.6Q-6 7.2 -9.5 3Z" fill="{}" stroke="none"/>"#, morkare(u.hud, 0.86));
    w!(s, r#"<ellipse cx="-2" cy="1" rx="2.2" ry="3" fill="{}"/>"#, morkare(u.hud, 0.9));
    // skägg
    if u.skagg { w!(s, r#"<path d="M-3 4Q-2 14 5 15Q10 15 11 8L9 8Q6 9 4 7Q1 7 -1 3Z" fill="{har}"/><path d="M0 7Q1.5 11 5 13M3 8Q5 11 8.5 12" fill="none" stroke="{}" stroke-width="{}"/>"#, morkare(har, 0.7), N(lwl * 0.7)); }
    // hår topp
    match u.frisyr {
        Frisyr::Kort => { w!(s, r#"<path d="M-10 -2Q-12 -13 0 -13Q9 -13 10 -6Q4 -9 -2 -7Q-4 -3 -6 0Z" fill="{har}"/>"#); }
        Frisyr::Lockig => { w!(s, r#"<path d="M-10 0Q-13 -6 -9 -10Q-7 -15 -1 -13Q4 -16 8 -11Q12 -9 9 -6Q4 -9 -2 -7Q-4 -2 -6 1Z" fill="{har}"/>"#); }
        Frisyr::Lang => { w!(s, r#"<path d="M-10 0Q-12 -13 0 -13Q9 -13 10 -6Q4 -9 -1 -8Q-3 -4 -5 1Z" fill="{har}"/>"#); }
        Frisyr::Vild => { w!(s, r#"<path d="M-10 0L-13 -9L-7 -10L-6 -16L-1 -12L3 -17L5 -11L11 -10L9 -6Q4 -9 -1 -8Q-3 -4 -5 1Z" fill="{har}"/>"#); }
    }
    // hårslingor på sidan mot ljuset (skärmens vänster: i huvudets egna koordinater -vand)
    if matches!(u.huvud, Huvud::Bar | Huvud::Krona) {
        let slinga = if vand > 0.0 { "M-8 -6Q-6 -11 -1 -12M-9 -2Q-9 -7 -6 -9" } else { "M1 -12Q5 -12.5 8 -9M-2 -10Q2 -11.5 5 -10.5" };
        w!(s, r#"<path d="{slinga}" fill="none" stroke="{}" stroke-width="{}"/>"#, blanda(har, (176.0, 132.0, 92.0), 0.45), N(lwl * 0.9));
    }
    // huvudbonad över håret
    match u.huvud {
        Huvud::Bar => {}
        Huvud::Duk(c) => { w!(s, r#"<path d="M-11 2Q-14 -14 0 -15Q11 -15 11 -5L8 -6Q0 -9 -4 -4L-6 6L-12 18L-16 10Z" fill="{c}"/><path d="M-10 -6Q0 -12 10 -7" fill="none" stroke="{}" stroke-width="2"/>"#, morkare(c, 0.7)); }
        Huvud::Sloja(c) => { w!(s, r#"<path d="M-12 4Q-15 -14 0 -15Q11 -15 11 -5L8 -6Q0 -9 -5 -4L-7 8L-6 24L-18 22L-16 8Z" fill="{c}"/>"#); }
        Huvud::Krona => { s.push_str(r##"<path d="M-9 -10L-9 -17L-5 -13L-1 -19L3 -13L7 -17L7 -9Q0 -12 -9 -10Z" fill="#e0b23a"/>"##); }
        Huvud::Hjalm => { s.push_str(r##"<path d="M-11 0Q-12 -15 0 -15Q11 -15 11 -3L7 -4Q0 -7 -6 -2L-7 4Z" fill="#8a8a86"/><path d="M-8 -14Q0 -22 8 -14" fill="none" stroke="#a8322a" stroke-width="3"/>"##); }
    }
    rita_ansikte(s, har, a, lwl);
    s.push_str("</g>");
}

/// det levande i ansiktet: öga, ögonbryn och mun, i huvudets koordinater (också dockornas, src/docka.rs)
pub fn rita_ansikte(s: &mut String, har: &str, a: &Ansikte, lwl: f32) {
    // öga, ögonbryn
    if a.blink || a.sover { w!(s, r#"<path d="M4 -2Q6 -0.5 8 -2" fill="none"/>"#); }
    else {
        w!(s, r##"<ellipse cx="6" cy="-2" rx="2.1" ry="2.5" fill="#fff" stroke-width="{}"/><circle cx="{}" cy="{}" r="1.2" fill="{KONTUR}" stroke="none"/>"##, N(lwl * 0.6), if a.oga.0 < 0 { "5.1" } else if a.min < 0 { "6.8" } else { "7" }, match a.oga.1 { 1 => "-3", -1 => "-0.9", _ => "-1.8" });
    }
    let bryn = match a.min { -1 => "M3 -6L8 -7", 1 => "M3 -7L8 -5", 2 => "M3 -7Q6 -9 9 -7", _ => "M3 -6Q6 -7.5 9 -6" };
    w!(s, r#"<path d="{bryn}" fill="none" stroke="{har}" stroke-width="{}"/>"#, N(lwl * 1.2));
    // munnen
    let mun = match if a.sover { 7 } else { a.mun } {
        0 => r#"<path d="M5.5 7.5L9.5 7.2" fill="none"/>"#,
        1 => r##"<path d="M5.5 7Q7.5 8.4 9.6 7L9.4 8Q7.5 9.4 5.6 8Z" fill="#5a2420"/>"##,
        2 => r##"<path d="M5.4 6.8Q7.5 7.6 9.8 6.6Q9.4 9.2 7.4 9.4Q5.8 9.2 5.4 6.8Z" fill="#5a2420"/>"##,
        3 => r##"<path d="M5.2 6.5Q7.6 7 10 6.3Q9.8 10.6 7.5 10.8Q5.4 10.4 5.2 6.5Z" fill="#5a2420"/>"##,
        4 => r##"<ellipse cx="7.8" cy="8.2" rx="1.6" ry="2" fill="#5a2420"/>"##,
        5 => r##"<ellipse cx="8.2" cy="8" rx="1" ry="1.2" fill="#5a2420"/>"##,
        6 => r#"<path d="M5.5 7.4Q7.5 8.6 9.8 7.4" fill="none"/>"#,
        _ if a.min >= 2 => r#"<path d="M5.2 6.6Q7.5 9.6 10 6.4" fill="none"/>"#,
        _ => if a.min < 0 { r#"<path d="M5.6 8.2Q7.5 7 9.4 8.2" fill="none"/>"# } else { r#"<path d="M5.6 7.6Q7.5 8.6 9.4 7.4" fill="none"/>"# },
    };
    s.push_str(mun);
}

/// Ett svin: kropp, huvud med tryne, fyra ben i trav (diagonala par), knorr.
pub fn rita_svin(s: &mut String, x: f32, y: f32, k: f32, vand: f32, fas: f32, fart: f32, lw: f32, farg: &str) {
    let sk = |cx: f32, cy: f32| (x + cx * k * vand, y - cy * k);
    let amp = (fart * 9.0).min(28.0);
    let mork = morkare(farg, 0.75);
    for (i, (bx, ph)) in [(-28.0f32, 0.5f32), (26.0, 0.0), (-24.0, 0.0), (30.0, 0.5)].iter().enumerate() {
        let a = ((fas + ph) * std::f32::consts::TAU).sin() * amp;
        let top = sk(*bx, 30.0);
        let fot = sk(bx + a * 0.5, 2.0);
        kapsel(s, top, fot, 4.0 * k, 3.0 * k, if i < 2 { &mork } else { farg }, lw);
        if i == 1 { // kroppen mellan bakre och främre benparet
            let (cx, cy) = sk(0.0, 44.0);
            w!(s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{farg}" stroke="{KONTUR}" stroke-width="{}"/>"#, N(cx), N(cy), N(48.0 * k), N(21.0 * k), N(lw));
            let (hx, hy) = sk(50.0, 46.0);
            w!(s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{farg}" stroke="{KONTUR}" stroke-width="{}"/>"#, N(hx), N(hy), N(16.0 * k), N(13.0 * k), N(lw));
            let (tx, ty) = sk(66.0, 42.0);
            w!(s, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{mork}" stroke="{KONTUR}" stroke-width="{}"/>"#, N(tx), N(ty), N(4.0 * k), N(6.0 * k), N(lw));
            let (ex, ey) = sk(54.0, 50.0);
            w!(s, r#"<circle cx="{}" cy="{}" r="{}" fill="{KONTUR}"/>"#, N(ex), N(ey), N(1.6 * k));
            let (o0, o1, o2) = (sk(44.0, 56.0), sk(40.0, 68.0), sk(50.0, 58.0));
            w!(s, r#"<path d="M{} {}L{} {}L{} {}Z" fill="{mork}" stroke="{KONTUR}" stroke-width="{}" stroke-linejoin="round"/>"#, N(o0.0), N(o0.1), N(o1.0), N(o1.1), N(o2.0), N(o2.1), N(lw));
            let (t0, t1, t2) = (sk(-48.0, 50.0), sk(-58.0, 56.0), sk(-54.0, 46.0));
            w!(s, r#"<path d="M{} {}Q{} {} {} {}" fill="none" stroke="{KONTUR}" stroke-width="{}" stroke-linecap="round"/>"#, N(t0.0), N(t0.1), N(t1.0), N(t1.1), N(t2.0), N(t2.1), N(lw));
        }
    }
}

#[cfg(test)]
mod lagertest {
    use super::*;
    /// Lagerordningen (design/lager.rs) håller: benen ritas före tunikan, så att tunikan täcker låren och bara
    /// underbenen syns; den närmre armen ritas efter huvudet.
    #[test]
    fn ben_under_tunikan_arm_framfor() {
        let u = Utseende { docka: Default::default(), storlek: 1.0, hud: "#111111", har: "#333333", frisyr: Frisyr::Kort, skagg: false, tunika: "#222222", mantel: None, balte: "#444444", trasor: false, alder: 0.3, huvud: Huvud::Bar, kvinna: false };
        let a = Ansikte { mun: 7, blink: false, min: 0, sover: false, oga: (0, 0) };
        for k in [Klipp::Sta, Klipp::Ga, Klipp::Sitta, Klipp::SittaMark, Klipp::Knaboja, Klipp::Prostrera, Klipp::LiggaTillBords] {
            let mut s = String::new();
            rita_person(&mut s, &u, &klipp(k, 0.3, 0.2), 0.0, 0.0, 1.0, 1.0, &a, 0.0, 1.0);
            let framre_ben = s.find("fill=\"#111111\"").expect("ben");
            // tunikans kropp: konturen och den mörkare skuggfärgen under (morkare 0,82), sedan ljusa fältet ovanpå
            let tunika = s.find(&format!("fill=\"{}\" stroke", morkare(u.tunika, 0.82))).expect("tunika");
            let huvud = s.find("<ellipse cx=\"0\" cy=\"0\"").expect("huvud");
            let arm = s.rfind("fill=\"#222222\"/>").expect("ärm");
            assert!(framre_ben < tunika, "{k:?}: benet ritas ovanpå tunikan");
            assert!(huvud < arm, "{k:?}: den närmre armen ritas bakom huvudet");
        }
    }
    /// Huvudets skala avrundas inte till en decimal (då ändrade huvudet storlek i hopp när kameran zoomade)
    #[test]
    fn huvudet_foljer_zoomen_mjukt() {
        let u = Utseende { docka: Default::default(), storlek: 1.0, hud: "#111111", har: "#333333", frisyr: Frisyr::Kort, skagg: false, tunika: "#222222", mantel: None, balte: "#444444", trasor: false, alder: 0.3, huvud: Huvud::Bar, kvinna: false };
        let a = Ansikte { mun: 7, blink: false, min: 0, sover: false, oga: (0, 0) };
        let mut s = String::new();
        rita_huvud(&mut s, &u, 0.0, 0.0, 0.437, 1.0, 0.0, &a, 1.0);
        assert!(s.contains("scale(0.4370 0.4370)"), "{}", &s[..120]);
    }
}

/// Rörelsen i en stil (design/stilar.rs): benens och armarnas sving skalas runt rörelsens medelläge, lutning och huvud
/// läggs till, studsen skalas, och foten rullar (tårna upp när knät böjs). Medelläget räknas ur åtta prov av rörelsen.
pub fn med_stil(k: Klipp, p: Pose, s: &crate::stilar::Stil) -> Pose {
    if s.namn == 'A' { return p; }
    let n = 8;
    let mut m = Pose::default();
    for j in 0..n { let q = klipp(k, j as f32 * 0.25, j as f32 / n as f32); for i in 0..2 { for d in 0..3 { m.ben[i][d] += q.ben[i][d] / n as f32; m.arm[i][d] += q.arm[i][d] / n as f32; } } m.hy += q.hy / n as f32; }
    let mut u = p;
    for i in 0..2 {
        for d in 0..2 { u.ben[i][d] = m.ben[i][d] + (p.ben[i][d] - m.ben[i][d]) * s.ben; u.arm[i][d] = m.arm[i][d] + (p.arm[i][d] - m.arm[i][d]) * s.arm; }
        u.ben[i][1] = u.ben[i][1].max(0.0);
        u.ben[i][2] = p.ben[i][2] - s.fot * u.ben[i][1];
    }
    u.kropp += s.lut; u.hals += s.hals;
    u.hy = m.hy + (p.hy - m.hy) * s.studs;
    u
}
/// stilen som användaren valt för rörelsen (design/stilar.rs::VALDA), annars A
pub fn vald_stil(k: Klipp) -> crate::stilar::Stil {
    let namn = format!("{k:?}");
    let v = crate::stilar::VALDA.iter().find(|(r, _)| *r == namn).map(|(_, c)| *c).unwrap_or('A');
    crate::stilar::STILAR.iter().copied().find(|s| s.namn == v).unwrap_or(crate::stilar::STILAR[0])
}

/// Fötter som står still (fotlås genom tidsförvrängning): för gå, springa och smyga en tabell över hur långt kroppen
/// ska ha kommit vid varje fas (m), räknat ur hur fort den lägre foten går bakåt i den ritade rörelsen. Fasen drivs sedan
/// av sträckan, inte av tiden, så att foten i marken följer marken. Där ingen fot sveper (bytet mellan fötterna) går
/// fasen med minst 30 % av medelfarten, annars skulle den stanna. Springa har en kort svävfas: faktor 1,15 på hela tabellen.
const FAS_N: usize = 96;
fn fas_tabell(k: Klipp) -> Option<&'static [f32; FAS_N + 1]> {
    static T: std::sync::OnceLock<[[f32; FAS_N + 1]; 3]> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| {
        let en = |k: Klipp, faktor: f32| {
            let mark = |l: &Leder, s: usize| (l.fotled[s].1 - 6.0).min(l.ta[s].1 - 3.0);
            let ls: Vec<Leder> = (0..=FAS_N).map(|i| { let f = i as f32 / FAS_N as f32; leder(&med_stil(k, klipp(k, 0.0, f), &vald_stil(k))) }).collect();
            let mut d = vec![0f32; FAS_N];
            for i in 0..FAS_N { let s = if mark(&ls[i], 0) <= mark(&ls[i], 1) { 0 } else { 1 }; d[i] = ((kontakt_x(&ls[i], s) - ls[i].hoft.0) - (kontakt_x(&ls[i + 1], s) - ls[i + 1].hoft.0)).max(0.0) / 100.0; }
            let medel = d.iter().sum::<f32>() / FAS_N as f32;
            let mut c = [0f32; FAS_N + 1];
            for i in 0..FAS_N { c[i + 1] = c[i] + d[i].max(medel * 0.3) * faktor; }
            c
        };
        [en(Klipp::Ga, 1.0), en(Klipp::Springa, 1.15), en(Klipp::HukaGa, 1.0)]
    });
    match k { Klipp::Ga => Some(&t[0]), Klipp::Springa => Some(&t[1]), Klipp::HukaGa => Some(&t[2]), _ => None }
}
/// Sträckan per cykel (m)
pub fn steg_per_cykel(k: Klipp) -> f32 { fas_tabell(k).map(|c| c[FAS_N]).unwrap_or(if k == Klipp::Krypa { 0.7 } else { 1.5 }) }
/// Fasen efter att kroppen gått `ds` meter
pub fn fas_fram(k: Klipp, fas: f32, ds: f32) -> f32 {
    let Some(c) = fas_tabell(k) else { return fas + ds / steg_per_cykel(k) };
    let (n, f) = (fas.floor(), fas - fas.floor());
    let i = ((f * FAS_N as f32) as usize).min(FAS_N - 1);
    let u = f * FAS_N as f32 - i as f32;
    let l = c[FAS_N];
    let mut s = c[i] + (c[i + 1] - c[i]) * u + ds;
    let mut varv = 0.0;
    while s >= l { s -= l; varv += 1.0; }
    let j = c.partition_point(|&x| x <= s).clamp(1, FAS_N) - 1;
    let u2 = if c[j + 1] > c[j] { (s - c[j]) / (c[j + 1] - c[j]) } else { 0.0 };
    n + varv + (j as f32 + u2) / FAS_N as f32
}

/// Var foten rör marken (x): hälen (fotleden) eller tån, den som är lägst
pub fn kontakt_x(l: &Leder, s: usize) -> f32 { if l.fotled[s].1 - 6.0 <= l.ta[s].1 - 3.0 { l.fotled[s].0 } else { l.ta[s].0 } }

/// samlar lem() kapslarna som data (WebGL-läget)?
pub fn samlar() -> bool { LEMMAR.with(|l| l.borrow().is_some()) }
