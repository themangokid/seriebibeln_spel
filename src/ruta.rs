//! Layout och rendering av en ruta: objekt, bubblor, pilar, effekter.
use crate::begrepp::{ikon, sla_upp, Form as BForm, Plats};
use crate::former::{self, Form};
use crate::manus::{Enhet, Ruta};
use crate::pack::{Bibliotek, Ikon};
use crate::palett::p;
use crate::svg::{esc, hash, Slump, N};
use crate::text::{balanserad, bredd, TYPSNITT};
use std::collections::BTreeSet;
use std::fmt::Write;
#[path = "../design/ytor.rs"] mod ytor;
macro_rules! w { ($s:expr, $($a:tt)*) => { let _ = write!($s, $($a)*); } }

pub struct Stil { pub kontur: f32, pub skugga: bool }
pub fn stil(namn: &str) -> Stil {
    match namn { "tjock" => Stil { kontur: 3.4, skugga: true }, "tunn" => Stil { kontur: 1.3, skugga: true }, "platt" => Stil { kontur: 0.0, skugga: false }, _ => Stil { kontur: 2.2, skugga: true } }
}

pub struct Kontext<'a> {
    pub bib: &'a Bibliotek, pub stil: Stil, pub anvanda: BTreeSet<u32>, pub varningar: Vec<String>, pub fro: String,
    /// seriens standard för väder/årstid och licensval
    pub vader: &'static str, pub arstid: &'static str, pub utan_sa: bool, pub biblisk: bool,
    /// årstidens kronfärger i aktuell ruta
    pub krona: &'static [&'static str], pub kala: bool,
}

pub fn font() -> String { format!("'{TYPSNITT}','Comic Sans MS','Chalkboard SE',sans-serif") }

enum Grafik { Form(Form), Ikon(Ikon, Option<&'static str>) }
struct Obj<'a> {
    e: &'a Enhet,
    g: Grafik,
    hm: f32, aspekt: f32, plats: Plats, figur: bool, stor_krona: bool,
    /// byggnad: står i bakre raden, bakom staket och personer
    bygg: bool,
    h: f32, w: f32, x: f32, y: f32, placerad: bool, vand: f32, flyg: bool, z: f32,
    rel: Option<usize>, halls: Option<usize>, ligger: bool,
    /// avstånd från kameran (1 = huvudraden, större = längre bort)
    z_djup: f32,
    /// i en grupp: läge och storlek relativt föräldern (dx/bredd, dy/höjd, h/höjd), så att barnet följer med
    relpos: Option<(f32, f32, f32)>,
    /// biblisk formnamn (bat, bord …): nyckel till ytor/socklar
    slag: &'static str,
}
impl<'a> Obj<'a> {
    fn lokal(&self) -> Option<&Form> { if let Grafik::Form(f) = &self.g { Some(f) } else { None } }
    /// punkt relativt fotpunkt i px
    /// sadelpunkt på ett egenritat djur (Form.hand), om det har en
    fn sadel(&self) -> Option<(f32, f32)> {
        if self.figur { return None; }
        match &self.g { Grafik::Form(f) if f.hand.1 < 0.0 => { let k = self.h / f.h; Some((self.x + f.hand.0 * k * self.vand, self.y + f.hand.1 * k)) } _ => None }
    }
    fn punkt(&self, vad: &str) -> (f32, f32) {
        match self.lokal() {
            Some(f) => {
                let k = self.h / f.h;
                let (px, py) = if vad == "hand" { f.hand } else { f.huvud };
                if self.figur || vad == "huvud" { (self.x + px * k * self.vand, self.y + py * k) } else { (self.x, self.y - self.h * 0.9) }
            }
            None => if vad == "hand" { (self.x + self.w * 0.3 * self.vand, self.y - self.h * 0.5) } else { (self.x, self.y - self.h * 0.85) },
        }
    }
    /// figurens främre hand, ritad med samma transform som figuren (läggs ovanpå hållna föremål)
    fn hand(&self) -> Option<String> {
        let Grafik::Form(f) = &self.g else { return None };
        let hs = f.hand_svg.as_ref()?;
        if self.ligger { return None; }
        let s = self.h / f.h;
        Some(format!(r#"<g transform="translate({} {}) scale({} {})">{hs}</g>"#, N(self.x), N(self.y), (s * self.vand * 1000.0).round() / 1000.0, (s * 1000.0).round() / 1000.0))
    }
    fn krona(&self) -> Option<[f32; 4]> { self.lokal().and_then(|f| f.krona.map(|k| { let s = self.h / f.h; [k[0] * s, k[1] * s, k[2] * s, k[3] * s] })) }
    fn rita(&self, x: f32, y: f32, ctx: &Kontext) -> String {
        match &self.g {
            Grafik::Form(f) if self.ligger => { let s = self.w / f.h; format!(r#"<g transform="translate({} {}) scale({} {}) translate(0 -14) rotate(-90)">{}</g>"#, N(x + self.w * 0.45 * self.vand), N(y), (s * self.vand * 1000.0).round() / 1000.0, (s * 1000.0).round() / 1000.0, f.svg) }
            Grafik::Form(f) => { let s = self.h / f.h; format!(r#"<g transform="translate({} {}) scale({} {})">{}</g>"#, N(x), N(y), (s * self.vand * 1000.0).round() / 1000.0, (s * 1000.0).round() / 1000.0, f.svg) }
            Grafik::Ikon(ik, farg) => {
                let flip = if self.vand < 0.0 { " scale(-1 1)" } else { "" };
                let c = farg.map(|c| format!(r#" color="{c}""#)).unwrap_or_default();
                format!(r##"<g transform="translate({} {}){flip}"><use href="#{}" x="{}" y="{}" width="{}" height="{}"{c}/></g>"##, N(x), N(y), ctx.bib.sym_id(ik), N(-self.w / 2.0), N(-self.h), N(self.w), N(self.h))
            }
        }
    }
}

/// ord som blir en egenritad flod i bakgrunden
const FLODORD: &[&str] = &["flod", "floden", "floder", "älv", "älven", "ström", "strömmen", "bäck", "bäcken"];
const MONOFARG: &[&str] = &["brun", "gra_mork", "rod", "bla", "gron_mork", "lila", "orange_mork", "turkos"];
fn komp_h(h: f32) -> f32 { if h < 1.0 { h.sqrt() * 0.9 + 0.1 * h } else if h > 2.5 { 2.5 + (h - 2.5) * 0.32 } else { h } }

/// samma person i en annan vy ("sta@bak", "prata@fram" …)
fn figur_i_vy(e: &Enhet, ctx: &Kontext, pose: &str, uttryck: &str) -> Option<crate::former::Form> {
    let (namn0, mods0) = e.figur.as_ref()?;
    let mut m2 = mods0.clone(); if ctx.biblisk && mods0.byxa.is_none() { m2.biblisk = true; }
    let namn = if namn0.ends_with('#') { format!("{namn0}{}", e.id) } else { namn0.clone() };
    Some(former::figur(&namn, &m2, pose, uttryck))
}

fn skapa<'a>(e: &'a Enhet, ruta: &Ruta, ctx: &mut Kontext) -> Option<Obj<'a>> {
    let talar = ruta.repliker.iter().any(|r| r.vem == e.id);
    let ny = |g: Grafik, hm: f32, aspekt: f32, plats: Plats, figur: bool| Obj { e, g, hm, aspekt, plats, figur, stor_krona: false, bygg: false, h: 0.0, w: 0.0, x: 0.0, y: 0.0, placerad: false, vand: 1.0, flyg: false, z: 0.0, rel: None, halls: None, ligger: false, z_djup: 1.0, relpos: None, slag: "" };
    if let Some((namn0, mods0)) = &e.figur {
        let mut m2 = mods0.clone(); if ctx.biblisk && mods0.byxa.is_none() { m2.biblisk = true; }
        let mods = &m2;
        // namnlösa figurer ("rövare") får eget utseende per exemplar
        let namn = if namn0.ends_with('#') { format!("{namn0}{}", e.id) } else { namn0.clone() };
        // rider på ett djur => ridpose; annars en stående variant så att folk inte står likadant
        let rider = e.rel.map(|(t, m)| t == "pa" && ruta.enheter.get(m).map(|x| matches!(x.nyckel.as_str(), "åsna" | "åsnan" | "häst" | "hästen" | "kamel" | "kamelen" | "lastdjur" | "åsnefölet")).unwrap_or(false)).unwrap_or(false);
        let variant = *["sta", "sta", "vila", "hoft", "lyssna"].get((hash(&format!("{namn}{}", ctx.fro)) % 5) as usize).unwrap_or(&"sta");
        // talaren gestikulerar ibland mot den hen talar till (armen pekar framåt = dit figuren vänds)
        let gest = if hash(&format!("{namn}{}g", ctx.fro)) % 5 < 2 { "tala" } else { "sta" };
        let pose = if rider { "rida" } else { e.pose.unwrap_or(if talar { gest } else { variant }) };
        // närbild på en ensam talare: ansiktet rakt framifrån (tilltal), annars tre kvart
        let ensam = ruta.enheter.iter().filter(|x| x.figur.is_some()).count() == 1;
        let pose_vy = if ruta.bild == Some("narbild") && talar && ensam && !rider { format!("{pose}@fram") } else { pose.to_string() };
        let f = former::figur(&namn, mods, &pose_vy, e.uttryck.unwrap_or(if talar { "prata" } else { "neutral" }));
        let hm = if former::ar_barn(&namn, mods) { 1.25 } else { 1.7 };
        let a = f.w / f.h;
        let mut o = ny(Grafik::Form(f), hm, a, Plats::Mark, true);
        if e.pose == Some("ligga") { o.ligger = true; }
        return Some(o);
    }
    if FLODORD.contains(&e.nyckel.as_str()) { return None; }
    // Gud visas aldrig i bild (gammalt manus kan ha "gudsljus")
    if e.fras == "gudsljus" || e.nyckel == "gudsljus" { return None; }
    if ctx.biblisk {
        let hit = crate::begrepp::bibelord::bibelord(&e.nyckel).or_else(|| crate::begrepp::bibelord::bibelord(&e.fras));
        if let Some((namn, h, plats)) = hit {
            if let Some(f) = crate::bibliskt::form_for(namn, &format!("{}{}{}", e.nyckel, ctx.fro, e.id)) {
                let a = f.w / f.h; let person = matches!(namn, "angel" | "kerub");
                let mut o = ny(Grafik::Form(f), h, a, plats, person);
                o.bygg = h >= 4.0;
                o.slag = namn;
                return Some(o);
            }
        }
    }
    let b = sla_upp(&e.fras, ctx.bib);
    let fro = format!("{}{}{}", e.nyckel, ctx.fro, e.id);
    let form = match b.form {
        Some(BForm::Lovtrad) => Some(former::trad(&fro, false, None, e.farg, ctx.krona, ctx.kala)),
        Some(BForm::Fruktrad(f)) => Some(former::trad(&fro, false, if ctx.kala { None } else { Some(f) }, e.farg, ctx.krona, ctx.kala)),
        Some(BForm::Gran) => Some(former::trad(&fro, true, None, e.farg, ctx.krona, ctx.kala)),
        Some(BForm::Buske) => Some(former::buske(&fro, None, e.farg.or(ctx.krona.first().copied().filter(|_| ctx.krona[0] != "gron")))),
        Some(BForm::Rosbuske) => Some(former::buske(&fro, if ctx.kala { None } else { Some("rosa") }, e.farg.or(ctx.krona.first().copied().filter(|_| ctx.krona[0] != "gron")))),
        Some(BForm::Moln) => Some(former::moln(&fro)),
        Some(BForm::Lampa) => Some(former::lampa()),
        Some(BForm::Hus) => Some(former::hus(&fro, ctx.biblisk)),
        Some(BForm::Gudsljus) => Some(former::gudsljus()),
        Some(BForm::Orm) => Some(former::orm(&fro, e.langd, e.farg)),
        Some(BForm::Boll(f)) => Some(former::boll(e.farg.unwrap_or(f))),
        Some(BForm::Figur) => Some(former::figur(&format!("{}#", e.fras), &crate::manus::Mods { biblisk: ctx.biblisk, ..Default::default() }, e.pose.unwrap_or("sta"), e.uttryck.unwrap_or("neutral"))),
        None => None,
    };
    if let Some(f) = form {
        let a = f.w / f.h; let kr = f.krona.is_some();
        let mut o = ny(Grafik::Form(f), b.h, a, b.plats, matches!(b.form, Some(BForm::Figur))); o.stor_krona = kr;
        o.bygg = matches!(b.form, Some(BForm::Hus));
        return Some(o);
    }
    let ik = ikon(&b, ctx.bib).and_then(|ik| {
        // licensval: undvik share-alike-set (t.ex. OpenMoji) om manuset säger "licens: utan sa"
        if ctx.utan_sa && ctx.bib.set[ik.set as usize].licens.contains("SA") {
            crate::sok::sok_lista(ctx.bib, &b.sok, 40).into_iter().find(|i| !ctx.bib.set[i.set as usize].licens.contains("SA"))
        } else { Some(ik) }
    });
    let Some(ik) = ik else {
        ctx.varningar.push(format!("rad {}: hittade ingen bild för \"{}\"", e.rad, e.fras));
        return None;
    };
    if b.okand { ctx.varningar.push(format!("rad {}: \"{}\" finns inte i ordlistan, använde {}", e.rad, e.fras, ctx.bib.nyckel(ik))); }
    ctx.anvanda.insert(ik.id);
    let farg = if let Some(f) = e.farg { Some(p(f)) } else if ctx.bib.mono(ik) { Some(p(b.farg.unwrap_or(MONOFARG[(hash(&e.nyckel) as usize) % MONOFARG.len()]))) } else { None };
    let mut o = ny(Grafik::Ikon(*ik, farg), b.h, ik.w as f32 / ik.h as f32, b.plats, false);
    o.bygg = b.h >= 5.0 && b.plats == Plats::Mark;
    Some(o)
}

struct Bubbla { x: f32, y: f32, w: f32, h: f32 }
fn krock(a: &Bubbla, b: &Bubbla, m: f32) -> f32 {
    let dx = (a.x + a.w + m).min(b.x + b.w + m) - a.x.max(b.x);
    let dy = (a.y + a.h + m).min(b.y + b.h + m) - a.y.max(b.y);
    if dx > 0.0 && dy > 0.0 { dx * dy } else { 0.0 }
}

pub fn rita_ruta(ruta: &Ruta, bw: f32, bh: f32, ctx: &mut Kontext) -> String {
    let miljo = ruta.miljo.unwrap_or("ang");
    // biblisk epok: by/stad/rum blir antika (lertegel) i stället för moderna
    let miljo = if ctx.biblisk { match miljo { "by" => "antik_by", "stad" | "gata" => "antik_stad", "rum" | "kok" | "sovrum" | "hall" => "antik_rum", m => m } } else { miljo };
    let utan_sol = ruta.enheter.iter().any(|e| matches!(e.nyckel.as_str(), "sol" | "måne"));
    let med_flod = ruta.enheter.iter().any(|e| FLODORD.contains(&e.nyckel.as_str()));
    // kameravinkel: ovanifrån lyfter horisonten (mycket mark, små figurer), underifrån sänker den (himmel, stora figurer)
    let vinkel = ruta.vinkel.unwrap_or("");
    let skift = match vinkel { "hog" => 0.3, "lag" => -0.2, _ => 0.0 };
    let tid = if ruta.bildeffekter.contains(&"siluett") && ruta.tid == "dag" { "kvall" } else { ruta.tid };
    let bg = crate::bakgrund::bakgrund_med(bw, bh, miljo, tid, ruta.vader.unwrap_or(ctx.vader), ruta.arstid.unwrap_or(ctx.arstid), ruta.ort.as_deref().unwrap_or(&ctx.fro), utan_sol, med_flod, skift);
    ctx.krona = bg.krona; ctx.kala = bg.kala;
    let mark_y = if vinkel == "hog" { (bg.mark_y + bh * 0.2).min(bh * 0.86) } else { bg.mark_y };
    let mut ob: Vec<Obj> = Vec::new();
    let mut av_id = vec![usize::MAX; ruta.enheter.len()];
    for e in &ruta.enheter { if let Some(o) = skapa(e, ruta, ctx) { av_id[e.id] = ob.len(); ob.push(o); } }
    let idx = |id: usize| -> Option<usize> { av_id.get(id).copied().filter(|i| *i != usize::MAX) };

    // ---- skala ----
    let har_text = !ruta.repliker.is_empty() || !ruta.texter.is_empty();
    let pa_mark = |o: &Obj| o.e.rel.is_none() && o.plats != Plats::Luft && !(o.e.luft && o.plats != Plats::Pinne);
    let har_folk = ob.iter().any(|o| o.figur);
    let bak_bygg = |o: &Obj| o.bygg && o.e.rel.is_none() && o.e.djup == 0 && (har_folk || bg.staket_y.is_some() || ob.len() > 1) && !(bg.vatten_y.is_some() && o.plats == Plats::Flyter);
    let bak_bygg_v: Vec<bool> = ob.iter().map(|o| bak_bygg(o)).collect();
    let max_h = ob.iter().enumerate().filter(|(i, o)| pa_mark(o) && !bak_bygg_v[*i]).map(|(_, o)| o).map(|o| komp_h(o.hm) * o.e.skala).fold(1.7f32, f32::max);
    // plats ovanför huvudena: minst lika mycket som berättarrutorna uppe faktiskt tar (mätt med samma radbrytning)
    let text_topp = if har_text { (bh * 0.27).max(7.0 + textblock_h(ruta, bw, bh) + bh * 0.05) } else { bh * 0.13 };
    let ppm = ((mark_y - bh * 0.06) / max_h).min(((mark_y - text_topp) / 1.7).max(bh * 0.1));
    for o in ob.iter_mut() {
        o.h = (komp_h(o.hm) * ppm * o.e.skala).max(bh * 0.06);
        if o.figur { o.h = o.h.max(bh * if o.hm < 1.5 { 0.28 } else { 0.36 } * o.e.skala); }
        o.z_djup = match o.e.djup { d if d <= -2 => 4.0, -1 => 2.2, 1 => 0.72, _ => 1.0 };
        o.h /= o.z_djup;
        if (o.plats == Plats::Luft || o.e.luft) && o.e.rel.is_none() { o.h = o.h.min(bh * 0.3); }
        o.w = o.h * o.aspekt;
        if o.ligger { o.w = o.h; o.h *= 0.36; }
        o.vand = if o.e.vand != 0 { o.e.vand as f32 } else { 1.0 };
    }
    // vinkelns storlek: ovanifrån ser allt mindre ut, underifrån tornar det upp sig
    let vf = match vinkel { "hog" => 0.6, "lag" => 1.32, _ => 1.0 };
    if vf != 1.0 { for o in ob.iter_mut() { o.h *= vf; o.w *= vf; } }
    let vatten = bg.vatten_y.is_some();
    // ---- markraden ----
    let mut rad: Vec<usize> = (0..ob.len()).filter(|&i| {
        let o = &ob[i];
        pa_mark(o) && o.e.djup == 0 && !bak_bygg_v[i] && !(o.e.ordning.is_none() && ((vatten && matches!(o.plats, Plats::Vatten | Plats::Flyter)) || (bg.inne && o.plats == Plats::Vagg)))
    }).collect();
    let nyckel = |o: &Obj, i: usize| -> f32 { o.e.ordning.map(|v| v as f32).unwrap_or(match o.e.sida { Some('v') => -100.0, Some('h') => 1000.0, _ => 100.0 + i as f32 }) };
    rad.sort_by(|&a, &b| nyckel(&ob[a], a).total_cmp(&nyckel(&ob[b], b)));
    for i in 0..ob.len() {
        let Some((typ, mal)) = ob[i].e.rel else { continue };
        if !matches!(typ, "bredvid" | "vanster" | "hoger") { continue; }
        let Some(m) = idx(mal) else { continue };
        let pos = match rad.iter().position(|&x| x == m) { Some(p) => p, None => { rad.push(m); rad.len() - 1 } };
        rad.insert(if typ == "vanster" { pos } else { pos + 1 }, i);
    }
    let plats_b = |o: &Obj| o.w * if o.e.antal > 1 && o.e.rel.is_none() { (o.e.antal.min(4) as f32) * if o.figur { 1.08 } else { 0.75 } + 0.25 } else { 1.0 };
    // ---- 3D: huvudraden står i ett rum (meter) och fotograferas av en kamera (se scen3d.rs) ----
    let kam = crate::scen3d::Kamera::ny(ppm, mark_y, bg.horisont, bw);
    // 180-gradersregeln: utan uttrycklig ordning står varje person på samma sida i alla rutor på orten
    if let Some(ort) = ruta.ort.as_deref() {
        if rad.iter().all(|&i| ob[i].e.ordning.is_none() && ob[i].e.sida.is_none() && ob[i].e.rel.is_none()) {
            rad.sort_by_key(|&i| crate::scen3d::sidrang(ort, &ob[i].e.namn));
        }
    }
    // bredd i meter (på djupet 1) och mellanrum: två som talar med varandra står ca 1 m isär, andra lite tätare
    let bredd_m: Vec<f32> = rad.iter().map(|&i| plats_b(&ob[i]) / ppm).collect();
    let glapp_m: Vec<f32> = rad.windows(2).map(|w| {
        let (a, b) = (&ob[w[0]], &ob[w[1]]);
        let samtal = a.figur && b.figur && (a.e.titta == Some(b.e.id) || b.e.titta == Some(a.e.id));
        if samtal { 0.9 } else if a.figur && b.figur { 0.45 } else { 0.35 }
    }).chain(std::iter::once(0.0)).collect();
    let tot_m: f32 = bredd_m.iter().sum::<f32>() + glapp_m.iter().sum::<f32>();
    // får raden inte plats flyttas den bakåt (samma perspektiv för alla), i stället för att krympas på markraden
    let djup = crate::scen3d::djup_for(&kam, tot_m, bw, 0.92);
    let mut xs = crate::scen3d::rad_x(&bredd_m, &glapp_m);
    let ensam_figur = rad.len() == 1 && ob[rad[0]].figur;
    if ensam_figur { xs[0] = (bw / 3.0 - kam.cx) * djup / kam.f; }
    for (n, &i) in rad.iter().enumerate() {
        let o = &mut ob[i];
        let z = djup * if o.hm > 3.0 { 1.12 } else if n % 2 == 1 { 0.96 } else { 1.0 };
        let (sx, fy, _) = kam.projicera(xs[n] * z / djup, z, o.hm);
        o.x = sx; o.y = fy; o.h /= z; o.w /= z; o.z_djup = z;
        o.placerad = true;
    }
    // ---- djup, vatten, vägg, luft ----
    let bak: Vec<usize> = (0..ob.len()).filter(|&i| pa_mark(&ob[i]) && ob[i].e.djup < 0).collect();
    // perspektiv: fötterna på markplanet mellan horisont och huvudrad, y = horisont + (mark - horisont) / z
    let horisont = bg.horisont;
    let fot_y = |z: f32| horisont + (mark_y - horisont) / z;
    let mut upptagna: Vec<(f32, f32)> = (0..ob.len()).filter(|&i| ob[i].placerad).map(|i| (ob[i].x, plats_b(&ob[i]) * 0.5 + if ob[i].ligger { ob[i].w * 0.2 } else { 0.0 })).collect();
    for &i in &bak {
        let mut r = Slump::ny(&format!("{}{}", ctx.fro, i));
        let halv = ob[i].w * 0.6;
        let mut bast = (f32::MIN, bw / 2.0);
        for c in 0..17 { let x = bw * (0.08 + 0.84 * c as f32 / 16.0) + (r.f() - 0.5) * 6.0; let fri = upptagna.iter().map(|(ux, ub)| (x - ux).abs() - ub - halv).fold(f32::MAX, f32::min); if fri > bast.0 { bast = (fri, x); } }
        let o = &mut ob[i]; o.x = bast.1; o.y = fot_y(o.z_djup); o.placerad = true;
        upptagna.push((o.x, halv));
    }
    // byggnader: foten precis bakom staketet (eller en bit in i bilden), storlek efter perspektivet på den platsen
    let bygg: Vec<usize> = (0..ob.len()).filter(|&i| bak_bygg_v[i]).collect();
    for (k, &i) in bygg.iter().enumerate() {
        let mut r = Slump::ny(&format!("b{}{}", ctx.fro, i));
        let y = bg.staket_y.map(|s| s - 3.0).unwrap_or(fot_y(2.0)).max(horisont + 6.0);
        let z = ((mark_y - horisont) / (y - horisont)).max(1.0);
        let o = &mut ob[i];
        o.h /= z; o.w /= z; o.y = y; o.z_djup = z;
        let n = bygg.len() as f32;
        o.x = (bw * (k as f32 + 0.5) / n + (r.f() - 0.5) * bw * 0.15 / n).max(o.w * 0.3).min((bw - o.w * 0.3).max(o.w * 0.3));
        o.placerad = true;
    }
    let fram: Vec<usize> = (0..ob.len()).filter(|&i| pa_mark(&ob[i]) && ob[i].e.djup > 0).collect();
    for (k, &i) in fram.iter().enumerate() { let o = &mut ob[i]; o.x = bw * (k + 1) as f32 / (fram.len() + 1) as f32; o.y = fot_y(o.z_djup).min(bh - 4.0); o.placerad = true; }
    if let Some(vy) = bg.vatten_y {
        let (mut k, mut kb) = (0, 0);
        for i in 0..ob.len() {
            let o = &mut ob[i];
            if !pa_mark(o) || o.e.djup > 0 { continue; }
            // ordnade (från vänster) behåller sin x-plats men flyttas ut på vattnet
            if o.placerad && o.e.ordning.is_some() {
                match o.plats { Plats::Flyter => { o.h = o.h.min(bh * 0.5); o.w = o.h * o.aspekt; o.y = vy + bh * 0.04; o.flyg = true; } Plats::Vatten => { o.h = o.h.min(bh * 0.18); o.w = o.h * o.aspekt; o.y = vy + o.h * 0.6; o.flyg = true; } _ => {} }
                continue;
            }
            if o.plats == Plats::Vatten { o.h = o.h.min(bh * 0.18); o.w = o.h * o.aspekt; o.x = bw * (0.1 + ((k as f32 * 0.29 + Slump::ny(&format!("v{i}")).f() * 0.2) % 0.45)); o.y = vy + o.h * 0.6 + (k % 3) as f32 * bh * 0.05; o.flyg = true; o.placerad = true; k += 1; }
            if o.plats == Plats::Flyter { o.h = o.h.min(bh * 0.55); o.w = o.h * o.aspekt; o.x = bw * if kb % 2 == 1 { 0.3 } else { 0.68 }; o.y = vy + bh * 0.06; o.flyg = true; o.placerad = true; kb += 1; }
        }
    }
    if bg.inne {
        let vagg: Vec<usize> = (0..ob.len()).filter(|&i| ob[i].plats == Plats::Vagg && ob[i].e.ordning.is_none() && pa_mark(&ob[i])).collect();
        for (k, &i) in vagg.iter().enumerate() { let o = &mut ob[i]; o.h = o.h.min(bh * 0.16); o.w = o.h * o.aspekt; o.x = bw * (0.12 + 0.76 * (k as f32 + 0.5) / vagg.len() as f32); o.y = mark_y * 0.42; o.flyg = true; o.placerad = true; }
    }
    let pinnar: Vec<usize> = (0..ob.len()).filter(|&i| ob[i].placerad && (ob[i].krona().is_some() || ob[i].hm >= 3.0)).collect();
    let mut pinne_n = 0;
    for i in 0..ob.len() {
        if ob[i].plats != Plats::Pinne || ob[i].e.rel.is_some() || ob[i].placerad && !ob[i].e.luft { continue; }
        if let Some(&m) = pinnar.get(pinne_n % pinnar.len().max(1)).filter(|_| !pinnar.is_empty()) {
            let (mx, my, mh, mw, kr) = (ob[m].x, ob[m].y, ob[m].h, ob[m].w, ob[m].krona());
            let o = &mut ob[i];
            o.h = o.h.min(mh * 0.22); o.w = o.h * o.aspekt;
            match kr { Some(k) => { o.x = mx + (pinne_n as f32 * 0.37 % 1.0 - 0.5) * k[2]; o.y = my + k[1] - k[3] * 0.75; } None => { o.x = mx - mw * 0.2; o.y = my - mh * 0.98; } }
            o.placerad = true; o.flyg = true; o.rel = Some(m); o.z = 1.0; pinne_n += 1;
        }
    }
    let luft: Vec<usize> = (0..ob.len()).filter(|&i| ob[i].e.rel.is_none() && (ob[i].plats == Plats::Luft || ob[i].e.luft) && ob[i].plats != Plats::Pinne && !ob[i].placerad).collect();
    // Gudsljus: högt upp på motsatt sida om personerna, så att ljuset aldrig ligger över ett huvud
    let folk_x: Vec<f32> = ob.iter().filter(|o| o.figur && o.placerad).map(|o| o.x).collect();
    let folk_mitt = if folk_x.is_empty() { None } else { Some(folk_x.iter().sum::<f32>() / folk_x.len() as f32) };
    for (k, &i) in luft.iter().enumerate() { let mut r = Slump::ny(&format!("l{}{}", ctx.fro, i)); let o = &mut ob[i];
        if o.e.fras == "gudsljus" { if let Some(fm) = folk_mitt { o.x = if fm < bw / 2.0 { bw * 0.8 } else { bw * 0.2 }; o.y = bh * 0.14 + o.h; o.flyg = true; o.placerad = true; continue; } } o.x = (bw * (k + 1) as f32 / (luft.len() + 1) as f32 + (r.f() - 0.5) * 60.0).max(o.w / 2.0).min((bw - o.w / 2.0).max(o.w / 2.0)); o.y = bh * (0.18 + (k % 2) as f32 * 0.08) + o.h; o.flyg = true; o.placerad = true; }
    // ---- relationer (kedjor löses i flera varv) ----
    let ob_vand: Vec<f32> = ob.iter().map(|o| o.vand).collect();
    for _ in 0..3 {
        for i in 0..ob.len() {
            let Some((typ, mal)) = ob[i].e.rel else { continue };
            if matches!(typ, "bredvid" | "vanster" | "hoger") { continue; }
            let Some(m0) = idx(mal) else { continue };
            if !ob[m0].placerad || m0 == i { continue; }
            // flera saker med samma namn (två båtar): barnen fördelas på dem i tur och ordning
            let barn_av = |q: usize| ob[q].e.rel.map(|r| r.1 == mal && matches!(r.0, "pa" | "i")).unwrap_or(false);
            let inst: Vec<usize> = (0..ob.len()).filter(|&q| q != i && ob[q].placerad && !ob[q].figur && ob[q].rel.is_none() && ob[q].e.nyckel == ob[m0].e.nyckel).collect();
            let barn: Vec<usize> = (0..ob.len()).filter(|&q| barn_av(q)).collect();
            let valj = |q: usize| -> usize { if inst.len() > 1 { inst[barn.iter().position(|&b| b == q).unwrap_or(0) % inst.len()] } else { m0 } };
            let m = if matches!(typ, "pa" | "i") && inst.len() > 1 { valj(i) } else { m0 };
            let pyta = if matches!(typ, "pa" | "i") { ytor::yta(ob[m].slag) } else { None };
            if let Some(yt) = pyta {
                let mina: Vec<usize> = barn.iter().copied().filter(|&q| valj(q) == m).collect();
                let (si, sn) = (mina.iter().position(|&q| q == i).unwrap_or(0), mina.len().max(1));
                let (mx, my, mw, mh) = (ob[m].x, ob[m].y, ob[m].w, ob[m].h);
                let mast = matches!(ob[m].slag, "bat" | "skepp");
                let a = if mast && sn == 1 { -0.3 } else if mast { yt.x0 + (yt.x1 - yt.x0) * si as f32 / (sn - 1) as f32 } else { yt.x0 + (yt.x1 - yt.x0) * (si as f32 + 0.5) / sn as f32 };
                let o = &mut ob[i];
                o.rel = Some(m);
                let plats_b = (yt.x1 - yt.x0) * mw * 0.5 / sn as f32;
                if !o.figur { o.h = o.h.min(mh * yt.max_h).min(plats_b * 0.95 / o.aspekt.max(0.01)); o.w = o.h * o.aspekt; }
                let sitter = o.figur && matches!(o.e.pose, Some("sitta"));
                o.x = mx + a * mw * 0.5;
                o.y = if sitter { my + 2.0 } else { my - mh * yt.y };
                // en sak i en behållare sticker upp över kanten (fisken i båten syns)
                if !o.figur && yt.framsida { o.y = o.y.min(my - mh * yt.kant + o.h * 0.55); }
                o.z = if yt.framsida { -1.0 } else { 1.0 };
                o.placerad = true;
                continue;
            }
            let (mx, my, mh, mw, mhm, mfig, krona) = (ob[m].x, ob[m].y, ob[m].h, ob[m].w, ob[m].hm, ob[m].figur, ob[m].krona());
            let sadel = ob[m].sadel();
            let syskon: Vec<usize> = (0..ob.len()).filter(|&q| ob[q].e.rel.map(|r| r.1 == mal && r.0 == typ).unwrap_or(false)).collect();
            let (si, sn) = (syskon.iter().position(|&q| q == i).unwrap_or(0), syskon.len());
            let o = &mut ob[i];
            o.rel = Some(m);
            match typ {
                "i" | "pa" if krona.is_some() => {
                    let k = krona.unwrap();
                    o.h = o.h.min(mh * 0.3); o.w = o.h * o.aspekt;
                    let a = (si as f32 + 0.5) / sn as f32;
                    o.x = mx + (a - 0.5) * 2.0 * k[2] * 0.85; o.y = my + k[1] + k[3] * 0.55 + o.h * 0.5; o.z = 1.0;
                }
                "pa" if o.figur && !mfig => {
                    // en person på ett djur behåller sin storlek: höften på ryggen (~68 % upp), en bit bak från huvudet,
                    // benet hänger längs djurets sida. Djurikonerna tittar åt vänster, så ryttaren vänds samma väg.
                    let dv = ob_vand.get(m).copied().unwrap_or(1.0);
                    let rida = mhm < 3.0;
                    let sid = if sn > 1 { (si as f32 - (sn - 1) as f32 / 2.0) * o.w * 1.05 } else { 0.0 };
                    match sadel { Some((sx, sy)) => { o.x = sx + sid; o.y = sy + if rida { o.h * 0.46 } else { 0.0 }; } None => { o.x = mx + mw * 0.08 * dv + sid; o.y = my - mh * 0.68 + if rida { o.h * 0.46 } else { 0.0 }; } }
                    if !rida { o.vand = 1.0; }
                    o.z = 1.0; o.vand = -dv;
                }
                "pa" | "i" if !o.figur && sadel.is_some() => {
                    let (sx, sy) = sadel.unwrap();
                    let dv = ob_vand.get(m).copied().unwrap_or(1.0);
                    o.h = o.h.min(mh * 0.32); o.w = o.h * o.aspekt;
                    o.x = sx + dv * mw * 0.22; o.y = sy + o.h * 0.35; o.z = 1.0;
                }
                "pa" | "i" if typ == "pa" || mfig => {
                    o.h = o.h.min(mh * if mhm > 2.5 { 0.45 } else { 0.7 }); o.w = o.h * o.aspekt;
                    o.x = mx + if sn > 1 { (si as f32 / (sn - 1) as f32 - 0.5) * mw * 0.6 } else { 0.0 };
                    o.y = my - mh * if mfig { 0.92 } else if mhm > 2.5 { 0.45 } else { 0.96 }; o.z = 1.0;
                }
                "i" => { o.h = o.h.min(mh * 0.65); o.w = o.h * o.aspekt; o.x = mx; o.y = my - mh * 0.55; o.z = -1.0; }
                "under" => { o.x = mx + if krona.is_some() { mw * 0.25 } else { 0.0 }; o.y = if krona.is_some() { my + bh * 0.02 } else { my }; if krona.is_none() { o.h = o.h.min(mh * 0.6); o.w = o.h * o.aspekt; } o.z = if krona.is_some() { 1.0 } else { -1.0 }; }
                "over" => { o.x = mx; o.y = my - mh - bh * 0.04; o.z = 1.0; }
                "framfor" => { o.x = mx + mw * 0.15; o.y = my + bh * 0.05; o.z = 1.0; }
                "bakom" => { o.x = mx - mw * 0.2; o.y = my - bh * 0.04; o.z = -1.0; o.h *= 0.9; o.w *= 0.9; }
                "haller" => { o.h = o.h.min(mh * 0.32).min(mh * 0.28 / o.aspekt.max(0.01)); o.w = o.h * o.aspekt; o.halls = Some(m); o.z = 1.0; o.x = mx; o.y = my; }
                _ => {}
            }
            o.placerad = true;
        }
    }
    // ---- grupper: varje barn (på, i, håller, rider, under, över …) sparar sitt läge relativt föräldern ----
    for i in 0..ob.len() {
        if let Some(m) = ob[i].rel { if ob[m].w > 0.0 && ob[m].h > 0.0 {
            let (p, o) = (&ob[m], &ob[i]);
            let rp = ((o.x - p.x) / p.w, (o.y - p.y) / p.h, o.h / p.h);
            ob[i].relpos = Some(rp);
        } }
    }
    // ---- perspektivregel ----
    // Allt som står på marken följer samma markplan: storleken växer linjärt med avståndet från horisonten
    // till fötterna (h = verklig höjd × ppm × (y - horisont) / (mark - horisont)). Inga figurer ovanför
    // horisonten, ingen jätte eller dvärg utan skäl (skala i manus, barn och djur har egen verklig höjd).
    // Avvikelser större än 30 % rättas och räknas (PERSPEKTIV_RATTAT), så att hela Bibeln kan kontrolleras.
    {
        let hor = bg.horisont;
        let djup = (mark_y - hor).max(1.0);
        for o in ob.iter_mut() {
            if !o.placerad || o.flyg || o.e.rel.is_some() || !pa_mark(o) || o.ligger || o.bygg { continue; }
            if o.y < hor + bh * 0.02 { o.y = hor + bh * 0.02; PERSPEKTIV_RATTAT.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
            // människor står på stranden, inte i vattnet (båt och "går på vattnet" har egen relation/flyger)
            if o.figur { if let Some(vy) = bg.vatten_y { if o.y < vy - bh * 0.02 && o.y > hor + bh * 0.02 { o.y = vy + bh * 0.04; } } }
            let t = ((o.y - hor) / djup).clamp(0.05, 1.6);
            let ratt = (komp_h(o.hm) * ppm * o.e.skala * vf * t).max(bh * 0.02);
            let kvot = o.h / ratt;
            if !(0.7..=1.43).contains(&kvot) {
                o.h = ratt; o.w = o.h * o.aspekt * if o.ligger { 2.8 } else { 1.0 };
                PERSPEKTIV_RATTAT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            PERSPEKTIV_KOLLADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
    }
    // ingen står i vattnet (utom i en båt eller när texten säger det, t.ex. går på vattnet)
    if let Some(vy) = bg.vatten_y { if ob.iter().any(|o| o.placerad && o.figur && o.e.rel.is_none() && o.y < vy - bh * 0.02 && o.y > bg.horisont + bh * 0.02) { granska(&ctx.fro, ruta, "står_i_vattnet", 0.9); } }
    // ---- bildutsnitt: zooma kameran mot figurernas huvuden (halvbild/närbild) ----
    let zoom = match ruta.bild { Some("total") => 0.75, Some("halvbild") => 1.45, Some("narbild") => 2.2, _ => 1.0 };
    if zoom != 1.0 {
        // kameran siktar på personerna och på alla som talar (ormen, en åsna …) så att talaren aldrig hamnar utanför bild
        let talande: Vec<usize> = ruta.repliker.iter().filter_map(|r| idx(r.vem)).collect();
        let fig: Vec<usize> = (0..ob.len()).filter(|&i| ob[i].placerad && (ob[i].figur || talande.contains(&i))).collect();
        let mal: Vec<usize> = if fig.is_empty() { (0..ob.len()).filter(|&i| ob[i].placerad).collect() } else { fig };
        if !mal.is_empty() {
            let cx = mal.iter().map(|&i| ob[i].x).sum::<f32>() / mal.len() as f32;
            let cy = mal.iter().map(|&i| ob[i].y - ob[i].h * 0.85).sum::<f32>() / mal.len() as f32;
            // huvudena hamnar på övre tredjedelslinjen (plats för bubblor ovanför)
            let (ax, ay) = (if mal.len() == 1 { bw / 3.0 } else { bw / 2.0 }, bh * if zoom > 2.0 { 0.45 } else { 0.4 });
            // huvudena får inte hamna under berättarrutorna: sänk siktpunkten så att hjässan ligger under texten
            let hz = mal.iter().map(|&i| ob[i].h).sum::<f32>() / mal.len() as f32 * zoom;
            let ay = ay.max(7.0 + textblock_h(ruta, bw, bh) + hz * 0.17 + 6.0);
            for o in ob.iter_mut().filter(|o| o.placerad) {
                o.x = ax + (o.x - cx) * zoom; o.y = ay + (o.y - cy) * zoom; o.h *= zoom; o.w *= zoom;
            }
        }
    }
    // ---- marken bär: efter zoomen får ingen fristående sak på marken ha foten ovanför horisonten ----
    // (bakgrunden zoomas inte, så hela markgruppen flyttas ner tills den översta foten står på marken; ordningen i djup behålls)
    {
        let mark_min = bg.horisont + bh * 0.03;
        let pa_marken = |o: &Obj| o.placerad && o.rel.is_none() && o.halls.is_none() && !o.flyg && !o.bygg && !matches!(o.plats, Plats::Vatten | Plats::Flyter);
        let hogst = ob.iter().filter(|o| pa_marken(o)).map(|o| o.y).fold(f32::MAX, f32::min);
        if hogst < mark_min && hogst > -1e5 {
            let d = mark_min - hogst;
            for o in ob.iter_mut().filter(|o| pa_marken(o)) { o.y += d; }
            granska(&ctx.fro, ruta, "flyttad_ner_på_marken", 0.2);
        }
    }
    // ---- det som flyter (båtar) ligger i vattnet: baslinjen mellan horisonten och strandkanten ----
    if let Some(vy) = bg.vatten_y {
        for o in ob.iter_mut().filter(|o| o.placerad && o.rel.is_none() && !o.flyg && matches!(o.plats, Plats::Flyter)) {
            let (lo, hi) = (bg.horisont + bh * 0.02, vy - bh * 0.012);
            if hi > lo && (o.y > hi || o.y < lo) {
                let ny = o.y.clamp(lo, hi);
                let k = ((ny - bg.horisont) / (o.y - bg.horisont).max(1.0)).clamp(0.3, 1.5);
                o.y = ny; o.h *= k; o.w *= k;
            }
        }
    }
    // Gudsljuset efter zoomen: alltid i bild, högt upp på motsatt sida om personerna, samma storlek i alla utsnitt
    {
        let fx: Vec<f32> = ob.iter().filter(|o| o.figur && o.placerad).map(|o| o.x).collect();
        let mitt = if fx.is_empty() { bw / 2.0 } else { fx.iter().sum::<f32>() / fx.len() as f32 };
        for o in ob.iter_mut().filter(|o| o.e.fras == "gudsljus" && o.placerad) {
            o.h = bh * 0.3; o.w = o.h * o.aspekt;
            o.x = if mitt < bw / 2.0 { bw * 0.8 } else { bw * 0.2 };
            o.y = bh * 0.1 + o.h;
        }
    }
    // ---- över axeln: lyssnaren i förgrunden (stor, mörk, beskuren av kanten), talaren mitt i bilden ----
    let mut axel_idx: Option<usize> = None;
    if vinkel == "axel" {
        let figs: Vec<usize> = (0..ob.len()).filter(|&i| ob[i].placerad && ob[i].figur && ob[i].rel.is_none()).collect();
        let talare = ruta.repliker.first().and_then(|r| idx(r.vem)).filter(|i| figs.contains(i)).or(figs.first().copied());
        if let (Some(t), true) = (talare, figs.len() >= 2) {
            let lyss = *figs.iter().find(|&&i| i != t).unwrap();
            let vanster = ob[lyss].x < ob[t].x; // 180°-regeln: lyssnaren behåller sin sida
            let (th, lh) = (ob[t].h, ob[lyss].h);
            { let o = &mut ob[t]; let k = (bh * 0.62) / th; o.h *= k; o.w *= k; o.x = if vanster { bw * 0.64 } else { bw * 0.36 }; o.y = bh * 0.97; }
            { let o = &mut ob[lyss]; let k = (bh * 1.55) / lh; o.h *= k; o.w *= k; o.x = if vanster { bw * 0.08 } else { bw * 0.92 }; o.y = bh * 1.32; }
            for &i in &figs { if i != t && i != lyss { ob[i].placerad = false; } }
            // lyssnaren bakifrån (ingen siluett längre)
            if let Some(fb) = figur_i_vy(ob[lyss].e, ctx, &format!("{}@bak", ob[lyss].e.pose.unwrap_or("sta")), "neutral") { let o = &mut ob[lyss]; o.aspekt = fb.w / fb.h; o.w = o.h * o.aspekt; o.g = Grafik::Form(fb); }
            axel_idx = Some(lyss);
        }
    }
    // ---- detalj (insert): ett föremål stort i bild, resten bort ----
    if vinkel == "detalj" {
        if let Some(d) = (0..ob.len()).find(|&i| ob[i].placerad && !ob[i].figur && ob[i].rel.is_none() && ob[i].e.fras != "gudsljus") {
            let k = (bh * 0.5) / ob[d].h.max(1.0);
            let k = k.min((bw * 0.7) / ob[d].w.max(1.0));
            let o = &mut ob[d]; o.h *= k; o.w *= k; o.x = bw / 2.0; o.y = bh * 0.86; o.flyg = false;
            for i in 0..ob.len() { if i != d && ob[i].rel != Some(d) && ob[i].e.fras != "gudsljus" { ob[i].placerad = false; } }
        }
    }
    // huvudet ska vara i bild: en för stor figur (jätte, låg vinkel) krymps så att hjässan får plats
    if zoom <= 1.0 {
        for i in 0..ob.len() {
            if !ob[i].figur || !ob[i].placerad || axel_idx == Some(i) || ob[i].rel.is_some() { continue; }
            let topp = ob[i].y - ob[i].h;
            if topp < bh * 0.04 { let k = (ob[i].y - bh * 0.04) / ob[i].h.max(1.0); if k > 0.3 { ob[i].h *= k; ob[i].w *= k; } }
        }
    }
    // ---- ingen står ovanpå en möbel i bakgrunden: fötterna flyttas fram framför den (efter zoomen) ----
    for o in ob.iter_mut().filter(|o| o.placerad && o.figur && o.e.rel.is_none() && !o.flyg) {
        for &(x0, x1, topp, fot) in &bg.hinder {
            if o.x > x0 - o.w * 0.2 && o.x < x1 + o.w * 0.2 && o.y > topp - 2.0 && o.y < fot + 4.0 {
                let ny = fot + 6.0 + bh * 0.03;
                let k = ((ny - bg.horisont) / (o.y - bg.horisont).max(1.0)).clamp(1.0, 1.6);
                o.y = ny; o.h *= k; o.w *= k;
                granska(&ctx.fro, ruta, "flyttad_framför_möbel", 0.2);
            }
        }
    }
    // ---- blickriktning: lyssnarna vänds mot den som talar, talaren mot närmaste andra person ----
    let talare_i: Vec<usize> = ruta.repliker.iter().filter_map(|r| idx(r.vem)).filter(|&i| ob[i].figur && ob[i].placerad).collect();
    for i in 0..ob.len() {
        if !ob[i].figur || ob[i].e.vand != 0 || !ob[i].placerad { continue; }
        if ob[i].e.rel.map(|r| r.0 == "pa").unwrap_or(false) && ob[i].rel.map(|m| !ob[m].figur).unwrap_or(false) { continue; }
        let narmaste_talare = talare_i.iter().copied().filter(|&q| q != i).min_by(|&a, &b| (ob[a].x - ob[i].x).abs().total_cmp(&(ob[b].x - ob[i].x).abs()));
        let mal = ob[i].e.titta.and_then(idx).or(if talare_i.contains(&i) { None } else { narmaste_talare }).or_else(|| {
            let mut andra: Vec<usize> = (0..ob.len()).filter(|&q| q != i && ob[q].placerad && ob[q].halls.is_none() && ob[q].rel.is_none()).collect();
            andra.sort_by(|&a, &b| (ob[a].x - ob[i].x).abs().total_cmp(&(ob[b].x - ob[i].x).abs()));
            andra.iter().copied().find(|&q| ob[q].figur).or(andra.first().copied())
        });
        ob[i].vand = match mal { Some(m) if ob[m].placerad => if ob[m].x < ob[i].x { -1.0 } else { 1.0 }, _ => if ob[i].x > bw / 2.0 { -1.0 } else { 1.0 } };
    }
    for i in 0..ob.len() { if let Some(m) = ob[i].halls { let (hx, hy) = ob[m].punkt("hand"); ob[i].x = hx; ob[i].y = hy + ob[i].h * 0.5; } }

    // ---- byggnader i bakre lagret står bakom alla som står framför dem: baslinjen flyttas bakåt (perspektiviskt) ----
    for b in 0..ob.len() {
        if !(ob[b].placerad && bak_bygg_v[b] && ob[b].rel.is_none() && !ob[b].flyg) { continue; }
        let (bx, by, bw_) = (ob[b].x, ob[b].y, ob[b].w);
        let min_fot = (0..ob.len()).filter(|&q| q != b && ob[q].placerad && !bak_bygg_v[q] && ob[q].rel.is_none() && ob[q].halls.is_none() && !ob[q].flyg && (ob[q].x - bx).abs() < (ob[q].w + bw_) * 0.5 * 0.85).map(|q| ob[q].y).fold(f32::MAX, f32::min);
        if min_fot < by - 6.0 && by > bg.horisont + 2.0 {
            let ny = (min_fot - 4.0).max(bg.horisont + 2.0);
            let k = ((ny - bg.horisont) / (by - bg.horisont)).clamp(0.25, 1.0);
            let o = &mut ob[b]; o.y = ny; o.h *= k; o.w *= k;
        }
    }
    // ---- grupper följer föräldern; innehåll hålls inom behållaren ----
    for _ in 0..3 {
        for i in 0..ob.len() {
            let (Some(m), Some((dx, dy, hk))) = (ob[i].rel, ob[i].relpos) else { continue };
            if ob[i].halls.is_some() { continue; }
            let (px, py, pw, ph) = (ob[m].x, ob[m].y, ob[m].w, ob[m].h);
            let typ = ob[i].e.rel.map(|r| r.0).unwrap_or("");
            let o = &mut ob[i];
            o.h = hk * ph; o.w = o.h * o.aspekt * if o.ligger { 2.8 } else { 1.0 };
            o.x = px + dx * pw; o.y = py + dy * ph;
            if matches!(typ, "pa" | "i") && !o.figur { let halv = (pw - o.w).max(0.0) / 2.0; o.x = o.x.clamp(px - halv, px + halv); }
        }
    }
    // ---- rita objekt i djupordning ----
    let mut bak_lager: Vec<bool> = ob.iter().enumerate().map(|(i, o)| o.bygg && bak_bygg_v[i] || (o.e.djup < 0 && o.rel.is_none())).collect();
    for _ in 0..3 { for i in 0..ob.len() { if let Some(m) = ob[i].rel.or(ob[i].halls) { if bak_lager[m] { bak_lager[i] = true; } } } }
    // målarens algoritm: varje grupp sorteras på rotens baslinje (fötternas y); det som står längre ner (närmare) ritas sist.
    // Ett barn får förälderns nyckel ± ett halvt steg (framför/bakom föräldern), så gruppen aldrig delas av något annat.
    // Himmel och flygande först, gudsljus sist.
    let rot_nyckel = |o: &Obj| o.y + if o.e.fras == "gudsljus" { 1e6 } else if o.flyg { -5000.0 } else { 0.0 };
    let mut nyckel: Vec<f32> = ob.iter().map(|o| rot_nyckel(o)).collect();
    for _ in 0..3 { for i in 0..ob.len() {
        if let Some(m) = ob[i].rel { nyckel[i] = nyckel[m] + ob[i].z.signum() * 0.01 * (1.0 + ob[i].z.abs()); }
        else if let Some(m) = ob[i].halls { nyckel[i] = nyckel[m] + 0.02; }
    } }
    let mut ordning: Vec<(f32, usize)> = (0..ob.len()).filter(|&i| ob[i].placerad).map(|i| (nyckel[i], i)).collect();
    ordning.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut objekt = String::new();
    let mut objekt_bak = String::new();
    let kontur = if ctx.stil.kontur > 0.0 { r#" filter="url(#kontur)""# } else { "" };
    for (_, i) in &ordning {
        let o = &ob[*i];
        let bak_nu = bak_lager[*i];
        let fore = objekt.len();
        // scendump för kontrollerna: index, x, fot-y, bredd, höjd, förälder, relation, flaggor (f = flyger, b = bakre lagret)
        w!(objekt, r#"<g data-o="{},{},{},{},{},{},{},{}{}">"#, i, N(o.x), N(o.y), N(o.w), N(o.h), o.rel.or(o.halls).map(|m| m as i64).unwrap_or(-1), o.e.rel.map(|r| r.0).unwrap_or(if o.figur { "figur" } else { "sak" }), if o.flyg { "f" } else { "" }, if bak_nu { "b" } else { "-" });
        let n = o.e.antal.max(1);
        for k in 0..n {
            let (mut x, mut y) = (o.x, o.y);
            if n > 1 {
                let mut r = Slump::ny(&format!("{}{}", o.e.id, k));
                if let Some(kr) = o.rel.and_then(|m| ob[m].krona()) { let m = &ob[o.rel.unwrap()]; let pts = former::spridning(n as usize, kr[2] * 0.8, kr[3] * 0.75, r.f()); x = m.x + kr[0] + pts[k as usize].0; y = m.y + kr[1] + pts[k as usize].1 + o.h / 2.0; }
                else if o.rel.is_some() { x = o.x + (k as f32 - (n - 1) as f32 / 2.0) * o.w * 0.8; }
                else if o.figur {
                    // personer i grupp: aldrig ovanpå varandra – en hel kroppsbredd emellan, varannan ett steg bakåt
                    let kol = n.min(4); x = o.x + ((k % kol) as f32 - (kol - 1) as f32 / 2.0) * o.w * 1.08 + (r.f() - 0.5) * o.w * 0.12;
                    y = o.y - (k % 2) as f32 * o.h * 0.035 - (k / kol) as f32 * o.h * 0.08;
                }
                else { let kol = n.min(4); x = o.x + ((k % kol) as f32 - (kol - 1) as f32 / 2.0) * o.w * 0.75; y = o.y + (k / kol) as f32 * o.h * 0.25 + (k % 2) as f32 * 3.0; }
            }
            // besatt av en oren ande: mörkt, oroligt skuggsken bakom figuren (ondskan syns, utan att någon gestalt ritas)
            if o.figur && matches!(o.e.pose, Some("sitta")) && o.e.rel.is_none() {
                let (sh, sw) = (o.h * 0.3, o.w * 0.62);
                let sx = x - o.vand * o.w * 0.08;
                w!(objekt, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}" stroke="{}" stroke-width="{}"/><rect x="{}" y="{}" width="{}" height="{}" fill="{}" opacity=".35"/>"#,
                    N(sx - sw / 2.0), N(y - sh), N(sw), N(sh), N(sh * 0.12), p(if ctx.biblisk { "gra_ljus" } else { "brun" }), p("gra"), N((o.h * 0.012).max(1.0)),
                    N(if bg.ljus > 0.0 { sx - sw / 2.0 } else { sx + sw * 0.25 }), N(y - sh), N(sw * 0.25), N(sh), p("gra"));
            }
            if o.e.besatt && o.figur && k == 0 {
                let (cx, cy) = (x, y - o.h * 0.55);
                for (i, (rx, ry, op)) in [(0.62f32, 0.62f32, 0.22f32), (0.48, 0.52, 0.3), (0.36, 0.42, 0.38)].iter().enumerate() {
                    w!(objekt, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}" opacity="{}"/>"#, N(cx + (i as f32 - 1.0) * o.w * 0.04), N(cy), N(o.h * rx), N(o.h * ry), p("lila_mork"), op);
                }
                for i in 0..5 { let a = -1.9 + i as f32 * 0.55; let (sx, sy) = (cx + a.cos() * o.h * 0.42, cy + a.sin() * o.h * 0.5);
                    w!(objekt, r#"<path d="M{} {}q{} {} {} {}" stroke="{}" stroke-width="{}" fill="none" opacity=".55" stroke-linecap="round"/>"#, N(sx), N(sy), N(a.cos() * o.h * 0.08), N(-o.h * 0.1), N(a.cos() * o.h * 0.02), N(-o.h * 0.2), p("svart"), N(o.h * 0.025)); }
            }
            if ctx.stil.skugga && !o.flyg && o.rel.is_none() && o.halls.is_none() {
                w!(objekt, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{}" opacity=".18"/>"#, N(x - bg.ljus * o.w * 0.28), N(y), N(o.w * 0.55), N((o.h * 0.04).max(3.0)), p("svart"));
            }
            let kopia = if k > 0 && o.figur { o.e.figur.as_ref().map(|(nm, md)| {
                let mut md = md.clone(); if ctx.biblisk { md.biblisk = true; }
                let pose = ["lyssna", "vila", "hoft", "sta"][k as usize % 4];
                former::figur(&format!("{nm}{}", k * 7 + o.e.id as u32), &md, pose, "neutral")
            }) } else { None };
            match kopia {
                Some(f) => { let s = o.h / f.h; let v = if k % 2 == 1 { -o.vand } else { o.vand }; w!(objekt, r#"<g{kontur}><g transform="translate({} {}) scale({} {})">{}</g></g>"#, N(x), N(y), (s * v * 1000.0).round() / 1000.0, (s * 1000.0).round() / 1000.0, skala_linjer(&ljussida(&f.svg, v, bg.ljus), (1.45 / s).clamp(0.3, 2.5))); }
                None => {
                    let k_ = if o.e.fras == "gudsljus" { "" } else { kontur };
                    // över axeln: förgrundsfiguren som mörk siluett
                    w!(objekt, "<g{k_}>{}</g>", ljussida(&o.rita(x, y, ctx), o.vand, bg.ljus));
                }
            }
        }
        // handen över det som hålls (fingrarna runt föremålet, inte bakom)
        if let Some(m) = o.halls { if let Some(hs) = ob[m].hand() { w!(objekt, "<g{kontur}>{hs}</g>"); } }
        objekt.push_str("</g>");
        if bak_nu { let seg = objekt.split_off(fore); objekt_bak.push_str(&seg); }
    }
    let ef = effekter(ruta, &ob, &idx, bw, bh, ctx);
    let pi = pilar(ruta, &ob, &idx);
    let bu = bubblor(ruta, &ob, &idx, bw, bh, &ctx.fro.clone());
    let fx = &ruta.bildeffekter;
    let siluett = fx.contains(&"siluett");
    let mut pre = String::new();
    if siluett { w!(pre, r#"<filter id="siluett{}" x="-5%" y="-5%" width="110%" height="110%"><feFlood flood-color="{}"/><feComposite in2="SourceAlpha" operator="in"/></filter>"#, ctx.fro.len(), p("mork")); }
    let mut objekt = if siluett { format!(r#"<g filter="url(#siluett{})">{objekt}</g>"#, ctx.fro.len()) } else { objekt };
    // scendump: bakgrundens möbler (x0, x1, topp, fot) för djupkontrollen
    for &(x0, x1, topp, fot) in &bg.hinder { w!(objekt, r#"<g data-h="{},{},{},{}"/>"#, N(x0), N(x1), N(topp), N(fot)); }
    w!(objekt, r#"<g data-mark="{},{},{},{}"/>"#, N(bg.horisont), N(bh), if bg.inne { 1 } else { 0 }, N(bw));
    // detalj: bakgrunden tonas bort (skärpedjup)
    let tona = if vinkel == "detalj" { format!(r#"<rect width="{}" height="{}" fill="{}" opacity=".45"/>"#, N(bw), N(bh), p("vit")) } else { String::new() };
    // fokuslinjer: strålar från kanten mot motivet (uppenbarelse, under, dramatik)
    let mut fokus = String::new();
    if fx.contains(&"fokus") {
        let mal = (0..ob.len()).filter(|&i| ob[i].placerad).max_by(|&a, &b| ob[a].h.total_cmp(&ob[b].h)).map(|i| ob[i].punkt("huvud")).unwrap_or((bw / 2.0, bh / 2.0));
        let mut r = Slump::ny(&format!("fokus{}", ctx.fro));
        let n = 56; let rad = (bw * bw + bh * bh).sqrt();
        w!(fokus, r#"<g fill="{}" opacity=".7">"#, p("svart"));
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU + r.f() * 0.05; let inner = rad * (0.34 + r.f() * 0.12); let b = 0.010 + r.f() * 0.012;
            w!(fokus, r#"<path d="M{} {}L{} {}L{} {}Z"/>"#, N(mal.0 + a.cos() * inner), N(mal.1 + a.sin() * inner), N(mal.0 + (a - b).cos() * rad), N(mal.1 + (a - b).sin() * rad), N(mal.0 + (a + b).cos() * rad), N(mal.1 + (a + b).sin() * rad));
        }
        fokus.push_str("</g>");
    }
    if axel_idx.is_some() { w!(pre, r#"<filter id="axel{}"><feFlood flood-color="{}"/><feComposite in2="SourceAlpha" operator="in"/></filter>"#, ctx.fro.len(), p("mork")); }
    let scen = format!("<g>{}</g>{tona}<g>{objekt_bak}</g>{}<g>{objekt}</g><g>{}</g>{}", bg.svg, bg.mellan, bg.forgrund, bg.overlay);
    // sned (dutch angle): bilden lutar och skalas upp så att rutan fortfarande täcks
    let scen = if fx.contains(&"liknelse") { format!(r##"{scen}<rect width="{}" height="{}" fill="#c89a5a" opacity=".18"/><rect x="6" y="6" width="{}" height="{}" rx="22" fill="none" stroke="#8a5a2a" stroke-width="3" stroke-dasharray="10 6" opacity=".7"/>"##, N(bw), N(bh), N(bw - 12.0), N(bh - 12.0)) } else { scen };
    // sneda bilder används inte: även ett "sned" i manus ritas rakt
    let scen = if false && fx.contains(&"sned") { let a = if ctx.fro.len() % 2 == 0 { 4.0 } else { -4.0 }; format!(r#"<g transform="translate({} {}) rotate({a}) scale(1.08) translate({} {})">{scen}</g>"#, N(bw / 2.0), N(bh / 2.0), N(-bw / 2.0), N(-bh / 2.0)) } else { scen };
    format!("{pre}{scen}{fokus}<g>{ef}</g><g>{pi}</g>{bu}")
}

// ---------- bubblor ----------
fn bubblor(ruta: &Ruta, ob: &[Obj], idx: &dyn Fn(usize) -> Option<usize>, bw: f32, bh: f32, fro: &str) -> String {
    let fs = (bw * 0.034).clamp(13.0, 21.0);
    let lh = fs * 1.18;
    let mut placerade: Vec<Bubbla> = Vec::new();
    let (mut s_kontur, mut s_fyll, mut s_text) = (String::new(), String::new(), String::new());
    let mut topp = 0.0;
    let mut botten = 0.0;
    let mut textrutor: Vec<Bubbla> = Vec::new();
    // ansikten som text helst inte ska täcka
    let ansikten0: Vec<Bubbla> = ob.iter().filter(|o| o.placerad && o.figur).map(|o| { let (hx, hy) = o.punkt("huvud"); let r = o.h * 0.16; Bubbla { x: hx - r, y: hy - r, w: 2.0 * r, h: 2.0 * r } }).collect();
    let fs_bubbla = fs;
    {
    let fs = text_fs(ruta, bw, bh);
    let lh = fs * 1.18;
    for t in &ruta.texter {
        let rader = textrader(&t.text, fs, bw);
        if !samma_ord(&rader, &t.text) { granska(fro, ruta, "TEXT_ÄNDRAD", 1.0); }
        let tw = rader.iter().map(|r| bredd(r, fs * 0.95)).fold(0.0, f32::max);
        let (w0, h0) = ((tw + fs * 1.4).min(bw - 14.0), rader.len() as f32 * lh + fs * 0.9);
        // berättartext uppe; täcker den ett ansikte och rutan saknar repliker läggs den nertill i stället
        let uppe = Bubbla { x: 7.0, y: 7.0 + topp, w: w0, h: h0 };
        let kroppar: Vec<Bubbla> = ob.iter().filter(|o| o.placerad && o.figur).map(|o| Bubbla { x: o.x - o.w * 0.5, y: o.y - o.h, w: o.w, h: o.h }).collect();
        let nere_b = Bubbla { x: 7.0, y: bh - h0 - 7.0 - botten, w: w0, h: h0 };
        let flytta = !t.nere && ruta.repliker.is_empty() && ansikten0.iter().any(|a| krock(&uppe, a, 2.0) > 0.0) && !kroppar.iter().any(|k| krock(&nere_b, k, 0.0) > 0.0);
        let nere = t.nere || flytta;
        let y = if nere { bh - h0 - 7.0 - botten } else { 7.0 + topp };
        if nere { botten += h0 + 4.0; }
        textrutor.push(Bubbla { x: 7.0, y, w: w0, h: h0 });
        // berättad av en person: annan färg + namnetikett (etiketten är inte bibeltext)
        // Guds ord: berättarröst i guldram, annars vit (person) eller gul (berättare)
        let gud = t.talare.as_deref() == Some("Gud");
        let fyll = if gud { p("gul_ljus") } else if t.talare.is_some() { p("vit") } else { p("gul_ljus") };
        w!(s_text, r#"<rect x="7" y="{}" width="{}" height="{}" fill="{fyll}" stroke="{}" stroke-width="{}"/>"#, N(y), N(w0), N(h0), if gud { p("gul_mork") } else { p("svart") }, if gud { "4" } else { "2.5" });
        // Guds ord: dubbel guldram (berättarröst, ingen gestalt)
        if gud { w!(s_text, r#"<rect x="11" y="{}" width="{}" height="{}" fill="none" stroke="{}" stroke-width="1.2"/>"#, N(y + 4.0), N(w0 - 8.0), N(h0 - 8.0), p("gul_mork")); }
        if let Some(namn) = &t.talare {
            let lw = bredd(namn, fs * 0.7) + fs * 0.8;
            // etiketten sitter inne i rutan, nedre högra hörnet av textrutan
            w!(s_text, r#"<g class="etikett"><rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="{}"/><text x="{}" y="{}" font-size="{}" fill="{}">{}</text></g>"#, N(w0 - lw + 3.0), N(y + h0 - fs * 0.5), N(lw), N(fs * 0.95), p("bla_mork"), N(w0 - lw + 3.0 + fs * 0.4), N(y + h0 + fs * 0.27), N(fs * 0.7), p("vit"), esc(namn));
        }
        // bibeltexten: konturer (syns likadant överallt) + osynlig riktig text ovanpå (sökbar, kopierbar)
        let (tx, ty0) = (7.0 + fs * 0.7, y + fs * 0.45 + lh * 0.8);
        let former: Option<Vec<String>> = rader.iter().enumerate().map(|(i, r)| crate::text::kontur_rad(r, tx, ty0 + i as f32 * lh, fs * 0.95, false, true)).collect();
        w!(s_text, r#"<g data-tb="{},{},{},{}">{}<text x="{x}" y="{}" font-size="{}" font-style="italic"{}>"#, N(7.0), N(y), N(w0), N(h0), former.as_ref().map(|f| f.concat()).unwrap_or_default(), N(ty0), N(fs * 0.95), if former.is_some() { r#" fill-opacity="0""# } else { "" }, x = N(tx));
        for (i, r) in rader.iter().enumerate() { s_text.push_str(&textrad(tx, if i == 0 { 0.0 } else { lh }, r, fs * 0.95)); }
        s_text.push_str("</text></g>");
        placerade.push(Bubbla { x: 7.0, y, w: w0, h: h0 });
        if !nere { topp += h0 + 4.0 + if t.talare.is_some() { fs * 0.5 } else { 0.0 }; }
    }
    }
    let fs = fs_bubbla;
    for a in &ansikten0 {
        if textrutor.iter().any(|t| krock(t, a, 0.0) > a.w * a.h * 0.25) { granska(fro, ruta, "textruta_över_huvud", 1.0); break; }
    }
    for a in &ansikten0 { if a.y < -a.h * 0.25 || a.x + a.w < 0.0 || a.x > bw { granska(fro, ruta, "huvud_kapat_av_kanten", 0.8); break; } }
    if !ob.iter().any(|o| o.placerad) { granska(fro, ruta, "tom_ruta", 0.6); }
    // en insert (detalj) av ett föremål är avsiktlig; annars ska föremål höra till någon
    else if ruta.vinkel != Some("detalj") && !ruta.texter.iter().any(|t| t.text.contains("Gud") || t.text.contains("HERREN")) && !ob.iter().any(|o| o.placerad && o.figur) && ob.iter().any(|o| o.placerad && !o.bygg) { granska(fro, ruta, "lösa_föremål_utan_personer", 0.7); }
    if ruta.bildeffekter.contains(&"sned") { granska(fro, ruta, "snett_perspektiv", 0.3); }
    for o in ob.iter().filter(|o| o.placerad && o.figur) {
        // sittande utan föremål får en sittsten i ritningen; här räknas bara de som sitter på något som inte bär (djur/vatten)
        if matches!(o.e.pose, Some("sitta")) && o.e.rel.is_none() && o.y < bh * 0.5 { granska(fro, ruta, "sitter_i_luften", 1.0); break; }
    }
    let maxfig = ob.iter().filter(|o| o.placerad && o.figur).map(|o| o.h).fold(0.0f32, f32::max);
    if maxfig > 0.0 { for o in ob.iter().filter(|o| o.placerad && !o.figur && !o.bygg && o.hm < 1.2) { if o.h > maxfig * 1.1 { granska(fro, ruta, "föremål_större_än_person", o.h / maxfig); break; } } }
    // ansikten som bubblor helst inte ska täcka
    let ansikten: Vec<Bubbla> = ob.iter().filter(|o| o.placerad).map(|o| { let (hx, hy) = o.punkt("huvud"); let r = if o.figur { o.h * 0.16 } else { o.h * 0.25 }; Bubbla { x: hx - r, y: hy - r, w: 2.0 * r, h: 2.0 * r } }).collect();
    let n = ruta.repliker.len();
    for (i, rp) in ruta.repliker.iter().enumerate() {
        let Some(oi) = idx(rp.vem) else { granska(fro, ruta, "REPLIK_SAKNAS", 1.0); continue };
        let o = &ob[oi];
        if !o.placerad { granska(fro, ruta, "REPLIK_SAKNAS", 1.0); continue; }
        let (ax, ay) = o.punkt("huvud");
        let mut fs_t = match rp.typ { "skrik" => fs * 1.1, "visk" => fs * 0.85, _ => fs };
        let mut max = (bw * if n > 1 { 0.42 } else { 0.5 }).min(290.0);
        let mut rader = balanserad(&rp.text, fs_t, max);
        // GUDS ORD SKA RYMMAS: bredare bubbla först, sedan mindre text, tills bubblan ryms i rutan
        for _ in 0..40 {
            let tw = rader.iter().map(|r| bredd(r, fs_t)).fold(0.0, f32::max);
            let h = rader.len() as f32 * fs_t * 1.18 + fs;
            if (tw + fs * 3.0 <= bw - 8.0 && h + fs * 1.2 <= (bh - 8.0 - topp) * 0.95) || fs_t <= 6.0 { break; }
            if max < bw * 0.85 - fs * 3.0 && tw + fs * 3.0 <= bw - 8.0 { max = (max * 1.25).min(bw * 0.85 - fs * 3.0); } else { fs_t *= 0.94; }
            rader = balanserad(&rp.text, fs_t, max);
        }
        if !samma_ord(&rader, &rp.text) { granska(fro, ruta, "TEXT_ÄNDRAD", 1.0); }
        let lh = fs_t * 1.18;
        let tw = rader.iter().map(|r| bredd(r, fs_t)).fold(0.0, f32::max);
        let mut w0 = tw + fs * 1.6; let mut h0 = rader.len() as f32 * lh + fs;
        if rp.typ == "tanke" { w0 += fs; h0 += fs * 0.6; }
        if rp.typ == "skrik" { w0 += fs * 1.4; h0 += fs * 1.2; }
        w0 = w0.min(bw - 8.0);
        // välj bästa läge på ett rutnät: inga krockar, inga ansikten, nära talaren, högt upp, läsordning
        let ymin = 4.0 + topp + if rp.typ == "tanke" { fs * 0.9 } else if rp.typ == "skrik" { fs * 0.3 } else { 0.0 };
        let huvud_r = if o.figur { o.h * 0.16 } else { o.h * 0.2 };
        // helst ovanför huvudet; finns ingen plats där (närbild) får bubblan stå bredvid huvudet
        let ymax = { let ovan = ay - huvud_r - h0 - fs * 0.9; if ovan < ymin + fs { (ay - h0 * 0.5).max(ymin) } else { ovan } };
        let eget = Bubbla { x: ax - huvud_r * 1.1, y: ay - huvud_r * 1.2, w: huvud_r * 2.2, h: huvud_r * 2.6 };
        let mut bast = (f32::MAX, Bubbla { x: 4.0, y: ymin, w: w0, h: h0 });
        // även lägen bredvid huvudet prövas, så att en bubbla aldrig behöver en lång svans tvärs över rutan
        let ymax2 = (ay - h0 * 0.5).max(ymax).min(bh - h0 - 4.0).max(ymin);
        for yi in 0..16 {
            let y = ymin + (ymax2 - ymin) * yi as f32 / 15.0;
            for xi in 0..13 {
                let x = 4.0 + (bw - w0 - 8.0).max(0.0) * xi as f32 / 12.0;
                let b = Bubbla { x, y, w: w0, h: h0 };
                let mut k = placerade.iter().map(|p| krock(&b, p, 8.0)).sum::<f32>() * 50.0;
                k += ansikten.iter().map(|a| krock(&b, a, 2.0)).sum::<f32>() * 6.0;
                // talarens eget ansikte får aldrig täckas
                k += krock(&b, &eget, 4.0) * 400.0;
                if x + w0 < 0.0 || x > bw { k += 1e7; }
                // nära talarens huvud: helst rakt ovanför, kort svans (inte uppe i rutans kant)
                k += ((x + w0 / 2.0) - ax).abs() * 1.2 + (ymax - y).max(0.0) * 1.4 + (y - ymax).max(0.0) * 0.6;
                // svansen som den faktiskt ritas (ovanför: från underkanten, bredvid: från sidan)
                let (sx, sy) = if y + h0 > ay - huvud_r {
                    (if ax > x + w0 { x + w0 } else if ax < x { x } else { ax.clamp(x + w0 * 0.2, x + w0 * 0.8) }, ay.clamp(y + h0 * 0.3, y + h0 * 0.8))
                } else { (ax.max(x + w0 * 0.2).min(x + w0 * 0.8), y + h0) };
                let svans = ((sx - ax).powi(2) + (sy - ay).powi(2)).sqrt() - huvud_r;
                // lång svans kostar mycket: bubblan ska sitta vid talaren
                k += (svans - bh * 0.18).max(0.0) * 30.0;
                // svansen får inte gå över någon annans ansikte
                for a in ansikten.iter().filter(|a| ((a.x + a.w / 2.0 - ax).powi(2) + (a.y + a.h / 2.0 - ay).powi(2)).sqrt() > huvud_r * 1.5) {
                    let (c0, c1, r) = (a.x + a.w / 2.0, a.y + a.h / 2.0, a.w / 2.0);
                    let t = (((c0 - sx) * (ax - sx) + (c1 - sy) * (ay - sy)) / ((ax - sx).powi(2) + (ay - sy).powi(2)).max(1.0)).clamp(0.0, 1.0);
                    if ((sx + (ax - sx) * t - c0).powi(2) + (sy + (ay - sy) * t - c1).powi(2)).sqrt() < r { k += 600.0; }
                }
                // läsordning: senare repliker helst till höger om/under tidigare
                if let Some(f) = placerade.last() { if i > 0 && x + w0 < f.x && y < f.y + f.h { k += 80.0; } }
                if k < bast.0 { bast = (k, b); }
            }
        }
        let mut b = bast.1;
        // reservregel: blev svansen ändå lång ställs bubblan direkt bredvid talarens huvud (den sida som får plats)
        {
            let (sx, sy) = (ax.clamp(b.x, b.x + w0), ay.clamp(b.y, b.y + h0));
            if ((sx - ax).powi(2) + (sy - ay).powi(2)).sqrt() - huvud_r > bh * 0.22 {
                let hoger = ax + huvud_r * 1.3 + w0 < bw - 4.0;
                b.x = if hoger { ax + huvud_r * 1.3 } else { (ax - huvud_r * 1.3 - w0).max(4.0) };
                b.y = (ay - h0 * 0.6).clamp(ymin.min(bh - h0 - 4.0), (bh - h0 - 4.0).max(ymin));
            }
        }
        // bubblan (och därmed Guds ord) ligger alltid helt inne i rutan
        let (bx, by) = (b.x.clamp(4.0, (bw - 4.0 - w0).max(4.0)), b.y.clamp(4.0, (bh - 4.0 - h0).max(4.0)));
        if placerade.iter().any(|p| krock(&b, p, 0.0) > w0 * h0 * 0.08) { granska(fro, ruta, "bubbla_över_text", 0.7); }
        if ansikten.iter().filter(|a| ((a.x + a.w / 2.0 - ax).powi(2) + (a.y + a.h / 2.0 - ay).powi(2)).sqrt() > huvud_r * 1.5).any(|a| krock(&b, a, 0.0) > a.w * a.h * 0.3) { granska(fro, ruta, "bubbla_över_ansikte", 0.8); }
        placerade.push(b);
        let (cx, cy) = (bx + w0 / 2.0, by + h0 / 2.0);
        // svansen startar på bubblans kant närmast talaren och slutar vid huvudets kant (munnen), aldrig mitt i luften
        let bredvid = by + h0 > ay - huvud_r;
        let (sx, sy) = if bredvid {
            if ax > bx + w0 { (bx + w0 - 2.0, (ay).clamp(by + h0 * 0.3, by + h0 * 0.8)) } else if ax < bx { (bx + 2.0, (ay).clamp(by + h0 * 0.3, by + h0 * 0.8)) } else { (ax.clamp(bx + w0 * 0.2, bx + w0 * 0.8), by + h0 - 2.0) }
        } else { (ax.clamp(bx + w0 * 0.2, bx + w0 * 0.8), by + h0 - 2.0) };
        let (dx, dy) = (ax - sx, ay - sy); let dl = (dx * dx + dy * dy).sqrt().max(1.0);
        // talaren utanför bild: svansen pekar ut mot kanten (kort), som i tecknade serier
        let utanfor = ax < 0.0 || ax > bw || ay < 0.0 || ay > bh;
        let sl = (dl - huvud_r * 0.95).max(fs * 0.7);
        let sl = if utanfor { sl.min(bh * 0.12).min(fs * 3.0) } else { sl };
        if utanfor { granska(fro, ruta, "talare_utanför_bild", 0.5); }
        let (tx, ty) = (sx + dx / dl * sl, sy + dy / dl * sl);
        if rp.typ != "tanke" && sl > bh * 0.3 { granska(fro, ruta, "lång_svans", sl / bh); }
        // svansen får inte passera över någon annans ansikte
        for a in ansikten.iter().filter(|a| ((a.x + a.w / 2.0 - ax).powi(2) + (a.y + a.h / 2.0 - ay).powi(2)).sqrt() > huvud_r * 1.5) {
            let (cx0, cy0, r) = (a.x + a.w / 2.0, a.y + a.h / 2.0, a.w / 2.0);
            let t = (((cx0 - sx) * (tx - sx) + (cy0 - sy) * (ty - sy)) / ((tx - sx).powi(2) + (ty - sy).powi(2)).max(1.0)).clamp(0.0, 1.0);
            if ((sx + (tx - sx) * t - cx0).powi(2) + (sy + (ty - sy) * t - cy0).powi(2)).sqrt() < r * 0.8 { granska(fro, ruta, "svans_över_huvud", 1.0); break; }
        }
        let (nx, ny) = (-dy / dl, dx / dl); let bas = fs * 0.55;
        let mut form = String::new();
        match rp.typ {
            "tanke" => {
                let nn = ((w0 + h0) / (fs * 1.2)).round().max(8.0) as usize;
                w!(form, r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}"/>"#, N(cx), N(cy), N(w0 * 0.48), N(h0 * 0.44));
                for k in 0..nn { let a = k as f32 / nn as f32 * std::f32::consts::TAU; w!(form, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(cx + a.cos() * w0 * 0.46), N(cy + a.sin() * h0 * 0.42), N(fs * 0.85)); }
                for k in 1..=3 { let f = k as f32 / 3.4; w!(form, r#"<circle cx="{}" cy="{}" r="{}"/>"#, N(sx + dx / dl * sl * f), N(sy + dy / dl * sl * f), N(fs * (0.5 - k as f32 * 0.1))); }
            }
            "skrik" => {
                let mut d = String::from("M");
                for k in 0..36 { let a = k as f32 / 36.0 * std::f32::consts::TAU; let rr = if k % 2 == 1 { 0.5 } else { 0.62 }; if k > 0 { d.push('L') } w!(d, "{} {}", N(cx + a.cos() * w0 * rr), N(cy + a.sin() * h0 * rr * 1.04)); }
                w!(form, r#"<path d="{d}Z"/><path d="M{} {}L{} {}L{} {}Z"/>"#, N(sx - nx * bas), N(sy - ny * bas - fs * 0.3), N(tx), N(ty), N(sx + nx * bas), N(sy + ny * bas - fs * 0.3));
            }
            _ => {
                w!(form, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}"/><path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z"/>"#, N(bx), N(by), N(w0), N(h0), N((h0 / 2.0).min(fs * 1.4)),
                    N(sx - nx * bas), N(sy - ny * bas), N((sx + tx) / 2.0), N((sy + ty) / 2.0), N(tx), N(ty), N((sx + tx) / 2.0 + nx * bas * 0.2), N((sy + ty) / 2.0), N(sx + nx * bas), N(sy + ny * bas));
            }
        }
        let streck = if rp.typ == "visk" { r#" stroke-dasharray="6 5""# } else { "" };
        w!(s_kontur, "<g{streck}>{form}</g>"); s_fyll.push_str(&form);
        let y0 = cy - (rader.len() as f32 - 1.0) * lh / 2.0 + fs_t * 0.35;
        let former: Option<Vec<String>> = rader.iter().enumerate().map(|(k, r)| crate::text::kontur_rad(r, cx, y0 + k as f32 * lh, fs_t, true, rp.typ == "visk")).collect();
        w!(s_text, r#"<g data-tb="{},{},{},{}">{}<text x="{x}" y="{}" text-anchor="middle" font-size="{}"{}{}>"#, N(bx), N(by), N(w0), N(h0), former.as_ref().map(|f| f.concat()).unwrap_or_default(), N(y0), N(fs_t), if rp.typ == "visk" { r#" font-style="italic""# } else { "" }, if former.is_some() { r#" fill-opacity="0""# } else { "" }, x = N(cx));
        for (k, r) in rader.iter().enumerate() { s_text.push_str(&textrad(cx, if k == 0 { 0.0 } else { lh }, r, fs_t)); }
        s_text.push_str("</text></g>");
    }
    format!(r##"<g stroke="{s}" stroke-width="5" fill="{s}" stroke-linejoin="round">{s_kontur}</g><g fill="#fff">{s_fyll}</g><g fill="{s}" font-family="{}" font-weight="700">{s_text}</g>"##, esc(&font()), s = p("svart"))
}

// ---------- pilar ----------
fn pilar(ruta: &Ruta, ob: &[Obj], idx: &dyn Fn(usize) -> Option<usize>) -> String {
    let mut s = String::new();
    for pl in &ruta.pilar {
        let (Some(a), Some(b)) = (idx(pl.fran), idx(pl.till)) else { continue };
        let (a, b) = (&ob[a], &ob[b]);
        if !a.placerad || !b.placerad { continue; }
        let (ac, bc) = ((a.x, a.y - a.h * 0.55), (b.x, b.y - b.h * 0.55));
        let (dx, dy) = (bc.0 - ac.0, bc.1 - ac.1); let d = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ra, rb) = (a.w.min(a.h) * 0.45 + 6.0, b.w.min(b.h) * 0.45 + 8.0);
        let p0 = (ac.0 + dx / d * ra, ac.1 + dy / d * ra); let p1 = (bc.0 - dx / d * rb, bc.1 - dy / d * rb);
        let bage = if pl.typ == "kast" { 0.35 } else { 0.18 };
        let k = ((p0.0 + p1.0) / 2.0, (p0.1 + p1.1) / 2.0 - d * bage);
        let (tx, ty) = (p1.0 - k.0, p1.1 - k.1); let tl = (tx * tx + ty * ty).sqrt().max(1.0); let (ux, uy) = (tx / tl, ty / tl);
        let bas = (p1.0 - ux * 18.0, p1.1 - uy * 18.0);
        let spets = format!("M{} {}L{} {}L{} {}Z", N(p1.0), N(p1.1), N(bas.0 - uy * 10.0), N(bas.1 + ux * 10.0), N(bas.0 + uy * 10.0), N(bas.1 - ux * 10.0));
        let d0 = format!("M{} {}Q{} {} {} {}", N(p0.0), N(p0.1), N(k.0), N(k.1), N(bas.0), N(bas.1));
        let farg = p(match pl.typ { "rorelse" => "vit", "kast" => "orange", _ => "rod" });
        let dash = if pl.typ == "rorelse" { r#" stroke-dasharray="14 10""# } else { "" };
        let sv = p("svart");
        w!(s, r#"<g fill="none" stroke-linecap="round"><path d="{d0}" stroke="{sv}" stroke-width="11"{dash}/><path d="{spets}" fill="{sv}" stroke="{sv}" stroke-width="5" stroke-linejoin="round"/><path d="{d0}" stroke="{farg}" stroke-width="6"{dash}/><path d="{spets}" fill="{farg}"/></g>"#);
        if !pl.etikett.is_empty() {
            let (lx, ly) = ((p0.0 + 2.0 * k.0 + bas.0) / 4.0, (p0.1 + 2.0 * k.1 + bas.1) / 4.0 - 12.0);
            let w0 = bredd(&pl.etikett, 15.0) + 14.0;
            w!(s, r##"<g font-family="{}" font-weight="700" font-size="15"><rect x="{}" y="{}" width="{}" height="22" rx="6" fill="#fff" stroke="{sv}" stroke-width="2"/><text x="{}" y="{}" text-anchor="middle" fill="{sv}">{}</text></g>"##, esc(&font()), N(lx - w0 / 2.0), N(ly - 13.0), N(w0), N(lx), N(ly + 3.0), esc(&pl.etikett));
        }
    }
    s
}

// ---------- effekter ----------
fn stjarna(cx: f32, cy: f32, r: f32, n: usize, inre: f32) -> String {
    let mut d = String::from("M");
    for i in 0..n * 2 { let a = i as f32 / (n * 2) as f32 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2; let rr = if i % 2 == 1 { r * inre } else { r }; if i > 0 { d.push('L'); } w!(d, "{} {}", N(cx + a.cos() * rr), N(cy + a.sin() * rr)); }
    d.push('Z'); d
}
fn hjarta(x: f32, y: f32, s: f32) -> String {
    format!(r#"<path d="M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}Z" fill="{}" stroke="{}" stroke-width="2"/>"#, N(x), N(y + s * 0.9), N(x - s * 1.6), N(y - s * 0.1), N(x - s * 0.7), N(y - s * 1.3), N(x), N(y - s * 0.4), N(x + s * 0.7), N(y - s * 1.3), N(x + s * 1.6), N(y - s * 0.1), N(x), N(y + s * 0.9), p("rod"), p("svart"))
}
fn effekter(ruta: &Ruta, ob: &[Obj], idx: &dyn Fn(usize) -> Option<usize>, bw: f32, bh: f32, ctx: &mut Kontext) -> String {
    let mut s = String::new();
    let sv = p("svart");
    let txt = |x: f32, y: f32, t: &str, fs: f32, f: &str, rot: f32| format!(r#"<text x="{x}" y="{y}" font-family="{}" font-weight="700" font-size="{}" fill="{f}" stroke="{sv}" stroke-width="2" paint-order="stroke" text-anchor="middle" transform="rotate({} {x} {y})">{}</text>"#, esc(&font()), N(fs), rot, esc(t), x = N(x), y = N(y));
    for ef in &ruta.effekter {
        let Some(oi) = idx(ef.vid) else { continue }; let o = &ob[oi]; if !o.placerad { continue; }
        let (hx, hy) = o.punkt("huvud"); let u = o.h * 0.12 + 6.0; let t = ef.typ.as_str();
        let har = |l: &[&str]| l.iter().any(|k| t.contains(k));
        // sidan som slaget kommer ifrån: närmaste andra figur
        let slag = ob.iter().enumerate().filter(|(q, x)| *q != oi && x.figur && x.placerad).min_by(|a, b| { let v = |q: usize, x: &Obj| (x.x - o.x).abs() - if ob.iter().any(|h| h.halls == Some(q)) { 1e4 } else { 0.0 }; v(a.0, a.1).total_cmp(&v(b.0, b.1)) }).map(|(_, x)| if x.x < o.x { -1.0 } else { 1.0 }).unwrap_or(o.vand);
        if har(&["hjärt", "kär"]) { s += &hjarta(hx - u * 1.6, hy - u * 1.8, u * 0.55); s += &hjarta(hx + u * 0.2, hy - u * 2.6, u * 0.7); s += &hjarta(hx + u * 1.8, hy - u * 1.6, u * 0.5); }
        else if har(&["smäll", "pang", "krock", "explosion", "bom"]) { w!(s, r#"<path d="{}" fill="{}" stroke="{sv}" stroke-width="3"/><path d="{}" fill="{}"/>"#, stjarna(o.x + o.w * 0.62 * slag, o.y - o.h * if o.ligger { 0.9 } else { 0.62 }, (o.h * 0.13).max(o.w * 0.1) + 5.0, 10, 0.55), p("gul"), stjarna(o.x + o.w * 0.62 * slag, o.y - o.h * if o.ligger { 0.9 } else { 0.62 }, (o.h * 0.08).max(o.w * 0.06) + 3.0, 8, 0.55), p("orange")); }
        else if har(&["svett", "nervös", "stress"]) { for k in 0..3 { let (x, y) = (hx + (k as f32 - 1.0) * u * 1.1 - u, hy - u * (1.2 + (k % 2) as f32 * 0.5)); w!(s, r#"<path d="M{} {}Q{} {} {} {}Q{} {} {} {}Z" fill="{}" stroke="{sv}" stroke-width="1.5"/>"#, N(x), N(y - u * 0.6), N(x + u * 0.4), N(y), N(x), N(y + u * 0.25), N(x - u * 0.4), N(y), N(x), N(y - u * 0.6), p("bla_ljus")); } }
        else if har(&["fråg"]) { s += &txt(hx + u, hy - u * 1.4, "?", u * 3.0, p("gul"), 12.0); }
        else if har(&["utrop", "chock", "!"]) { s += &txt(hx + u, hy - u * 1.4, "!", u * 3.0, p("rod"), 8.0); }
        else if har(&["zzz", "sover", "sömn"]) { s += &txt(hx + u, hy - u, "Z", u * 1.6, p("bla_ljus"), -10.0); s += &txt(hx + u * 2.2, hy - u * 2.2, "z", u * 1.3, p("bla_ljus"), -10.0); s += &txt(hx + u * 3.0, hy - u * 3.2, "z", u, p("bla_ljus"), -10.0); }
        else if har(&["gnist", "stjärn", "glitter", "magi", "glans"]) { let mut r = Slump::ny(&format!("{}{}", ef.vid, t)); for _ in 0..5 { w!(s, r#"<path d="{}" fill="{}" stroke="{}" stroke-width="1.5"/>"#, stjarna(o.x + (r.f() - 0.5) * o.w * 1.3, o.y - o.h * (0.2 + r.f() * 0.9), u * (0.4 + r.f() * 0.5), 4, 0.3), p("gul_ljus"), p("gul_mork")); } }
        else if har(&["fart", "snabb", "spring"]) { for k in 0..4 { let y = o.y - o.h * (0.2 + k as f32 * 0.2); let x0 = o.x - o.vand * o.w * 0.6; w!(s, r#"<path d="M{} {}h{}" stroke="{sv}" stroke-width="3" stroke-linecap="round"/>"#, N(x0), N(y), N(-o.vand * (o.w * 0.6 + k as f32 * 8.0))); } }
        else if har(&["arg", "ilsk"]) { w!(s, r#"<path d="M{} {}q{} {} {} 0M{} {}q{} {} {} 0" stroke="{}" stroke-width="{}" stroke-linecap="round" fill="none"/>"#, N(hx + u * 0.6), N(hy - u * 1.6), N(u * 0.5), N(u * 0.5), N(u), N(hx + u * 0.6), N(hy - u * 0.9), N(u * 0.5), N(-u * 0.5), N(u), p("rod"), N(u * 0.35)); }
        else if har(&["idé", "lampa"]) {
            if let Some(ik) = crate::sok::sok(ctx.bib, &["light bulb".into()]) { ctx.anvanda.insert(ik.id); w!(s, r##"<use href="#{}" x="{}" y="{}" width="{}" height="{}" filter="url(#kontur)"/>"##, ctx.bib.sym_id(ik), N(hx - u), N(hy - u * 3.6), N(u * 2.0), N(u * 2.4)); }
        }
        else if har(&["dam", "puff"]) { for k in 0..4 { w!(s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}" stroke="{sv}" stroke-width="1.5"/>"#, N(o.x - o.vand * (o.w * 0.4 + k as f32 * u * 0.8)), N(o.y - u * 0.4 - (k % 2) as f32 * u * 0.3), N(u * (0.8 - k as f32 * 0.12)), p("gra_ljus")); } }
        else if har(&["ljus", "sken", "glöd"]) { w!(s, r#"<circle cx="{}" cy="{}" r="{}" fill="{}" opacity=".5"/>"#, N(o.x), N(o.y - o.h / 2.0), N(o.h * 0.75), p("gul_ljus")); }
        else { ctx.varningar.push(format!("okänd effekt \"{t}\" (finns: hjärtan smäll svett fråga utrop zzz gnistor fart arg idé dam ljus)")); }
    }
    for lj in &ruta.ljud {
        let o = lj.vid.and_then(idx).map(|i| &ob[i]).filter(|o| o.placerad);
        let n = lj.text.chars().count() as f32;
        let fs = (bw * 0.09).min(26.0 + 90.0 / n.max(3.0));
        let rad = (bredd(&lj.text.to_uppercase(), fs) * 0.62 + fs * 0.6).max(fs * 1.2);
        let (mut x, mut y) = o.map(|o| (o.x, o.y - o.h - rad * 0.55)).unwrap_or((bw / 2.0, bh * 0.4));
        x = x.max(rad * 0.8).min((bw - rad * 0.8).max(rad * 0.8)); y = y.max(rad * 0.7 + fs * 0.35);
        w!(s, r#"<path d="{}" fill="{}" stroke="{sv}" stroke-width="3"/>"#, stjarna(x, y - fs * 0.35, rad, 11, 0.72), p("gul"));
        s += &txt(x, y, &lj.text.to_uppercase(), fs, p("rod"), -8.0);
    }
    s
}

/// Figurens skuggremsa ska ligga bort från solen. Figuren ritas med ljus från sin egen +x-sida (data-sk="b" syns);
/// när den speglas eller solen står på andra sidan (riktning < 0) byts remsorna. Data-attributet `data-ljus`
/// talar om vilken sida i rutan ljuset kommer från, så att dev/checks/ljus.rs kan kontrollera hela Bibeln.
pub fn ljussida(svg: &str, vand: f32, ljus: f32) -> String {
    if !svg.contains("data-sk=") { return svg.to_string(); }
    let byt = vand * ljus < 0.0;
    // skuggans sida i rutan: baksidan (lokal -x) blir -vand; framsidan +vand
    let skugga = if byt { vand.signum() } else { -vand.signum() };
    let inne = if byt { svg.replace(r#"data-sk="b">"#, r#"data-sk="b" display="none">"#).replace(r#"data-sk="f" display="none">"#, r#"data-sk="f">"#) } else { svg.to_string() };
    format!(r#"<g data-skugga="{}">{inne}</g>"#, skugga as i32)
}

/// Räknare för perspektivregeln (skrivs ut efter en körning).
pub static PERSPEKTIV_RATTAT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub static PERSPEKTIV_KOLLADE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Seriegranskaren: varje regel som en ruta bryter mot sparas (sida-ruta, regel, grad, textens början).
/// Reglerna kommer från granskningen (dok/arkiv/NASTA-RUNDA.md); main skriver dem till ut/granskning.tsv och .html.
pub static GRANSKNING: std::sync::Mutex<Vec<(String, &'static str, f32, String)>> = std::sync::Mutex::new(Vec::new());
pub fn granska(fro: &str, ruta: &Ruta, regel: &'static str, grad: f32) {
    let text: String = ruta.texter.first().map(|t| t.text.chars().take(50).collect()).or_else(|| ruta.repliker.first().map(|r| r.text.chars().take(50).collect())).unwrap_or_default();
    if let Ok(mut g) = GRANSKNING.lock() { g.push((fro.to_string(), regel, grad, text)); }
}

/// Höjden på berättarrutorna som ligger uppe i rutan (samma mått som i bubblor()).
fn textblock_h(ruta: &Ruta, bw: f32, bh: f32) -> f32 {
    let fs = text_fs(ruta, bw, bh);
    ruta.texter.iter().filter(|t| !t.nere).map(|t| texthojd(&t.text, fs, bw) + 4.0 + if t.talare.is_some() { fs * 0.5 } else { 0.0 }).sum()
}

/// Raderna sagda i följd är exakt samma ord som texten (radbrytningen får inte tappa eller ändra något).
fn samma_ord(rader: &[String], text: &str) -> bool { rader.join(" ").split_whitespace().eq(text.split_whitespace()) }

/// Radbrytning av berättartext (bibeltext) vid teckenstorlek fs (texten ritas i fs × 0.95).
fn textrader(t: &str, fs: f32, bw: f32) -> Vec<String> { crate::text::radbryt(t, fs * 0.95, bw * 0.92 - fs * 1.4) }
fn texthojd(t: &str, fs: f32, bw: f32) -> f32 { textrader(t, fs, bw).len() as f32 * fs * 1.18 + fs * 0.9 }

/// GUDS ORD SKA ALLTID RYMMAS I RUTAN: berättarrutornas teckenstorlek krymps tills alla rader ryms på bredden
/// (även ett långt ord) och alla rutor tillsammans ryms på höjden, med plats kvar för bilden.
fn text_fs(ruta: &Ruta, bw: f32, bh: f32) -> f32 {
    let mut fs = (bw * 0.034).clamp(13.0, 21.0);
    for _ in 0..40 {
        let bredast = ruta.texter.iter().flat_map(|t| textrader(&t.text, fs, bw)).map(|r| bredd(&r, fs * 0.95)).fold(0.0, f32::max);
        let hojd: f32 = ruta.texter.iter().map(|t| texthojd(&t.text, fs, bw) + 4.0 + if t.talare.is_some() { fs * 0.5 } else { 0.0 }).sum();
        if (bredast <= bw - 14.0 - fs * 1.4 && hojd <= (bh - 14.0) * 0.9) || fs <= 6.0 { break; }
        fs *= 0.94;
    }
    fs
}

/// En rad bibeltext: textLength låser radens bredd till det uppmätta måttet, så att raden aldrig blir bredare
/// än sin ruta – även om läsaren saknar typsnittet och ett bredare reservtypsnitt används.
fn textrad(x: f32, dy: f32, rad: &str, fs: f32) -> String {
    format!(r#"<tspan x="{}" dy="{}" textLength="{}" lengthAdjust="spacingAndGlyphs">{}</tspan>"#, N(x), (dy * 10.0).round() / 10.0, N(bredd(rad, fs)), esc(rad))
}

/// Skalar alla stroke-width i en SVG-bit med k. Figurer ritas i egen skala och zoomas; utan detta blir
/// konturer extremt tjocka i närbilder och försvinner i totalbilder. Ytterkonturen (filtret) ligger utanför
/// skalningen och är redan konstant.
pub fn skala_linjer(svg: &str, k: f32) -> String {
    if (k - 1.0).abs() < 0.03 { return svg.to_string(); }
    let mut ut = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(p) = rest.find("stroke-width=\"") {
        let (fore, efter) = rest.split_at(p + 14);
        ut.push_str(fore);
        let slut = efter.find('"').unwrap_or(0);
        let v: f32 = efter[..slut].parse().unwrap_or(1.0);
        ut.push_str(&crate::svg::N(v * k).to_string());
        rest = &efter[slut..];
    }
    ut.push_str(rest);
    ut
}
