//! Svenska ord -> begrepp (storlek, placering, egen form eller ikon).
#[path = "../design/ordlista.rs"]
mod seed;
#[path = "../design/sprak.rs"]
pub mod sprak;
#[path = "../design/bibelord.rs"]
pub mod bibelord;
mod gen { include!("gen/uppslag.rs"); }
pub use seed::{Form, Ord, Plats, ORDLISTA};
use crate::pack::{Bibliotek, Ikon};

#[derive(Clone, Debug)]
pub struct Begrepp {
    pub ord: String,
    pub sok: Vec<String>,
    pub h: f32,
    pub plats: Plats,
    pub form: Option<Form>,
    pub farg: Option<&'static str>,
    /// index i ORDLISTA (för förlänkad ikon), eller None
    pub post: Option<usize>,
    pub direkt: Option<String>,
    pub okand: bool,
}

/// Enkel svensk singularisering/böjning
pub fn former(w: &str) -> Vec<String> {
    let mut ut = vec![w.to_string()];
    const SUFF: &[(&str, &str)] = &[("arna", ""), ("orna", "a"), ("erna", ""), ("ena", ""), ("na", ""), ("ar", "e"), ("ar", ""), ("or", "a"), ("er", ""), ("en", ""), ("et", ""), ("n", ""), ("t", ""), ("r", ""), ("s", "")];
    for (s, e) in SUFF {
        if let Some(stam) = w.strip_suffix(s) { if stam.chars().count() >= 2 { ut.push(format!("{stam}{e}")); } }
    }
    ut
}

fn post(ord: &str) -> Option<usize> { ORDLISTA.iter().position(|o| o.sv.contains(&ord)) }
fn fran_post(i: usize, ord: &str, extra: Vec<String>) -> Begrepp {
    let o = &ORDLISTA[i];
    let mut sok = extra; sok.extend(o.sok.iter().map(|s| s.to_string()));
    Begrepp { ord: ord.to_string(), sok, h: o.h, plats: o.plats, form: o.form, farg: o.farg, post: Some(i), direkt: None, okand: false }
}
pub fn kand(ord: &str) -> bool { grundform(ord).is_some() }
/// "äpplen" -> Some("äpple") om någon böjningsform finns i ordlistan
pub fn grundform(ord: &str) -> Option<String> { former(ord).into_iter().find(|f| post(f).is_some()) }

/// Slår upp en fras ("röd bil", "äpplen", "brandbil", "#fl:snake").
pub fn sla_upp(fras: &str, b: &Bibliotek) -> Begrepp {
    let fras = fras.trim().to_lowercase();
    if let Some(d) = fras.strip_prefix('#') {
        return Begrepp { ord: fras.clone(), sok: vec![], h: 0.8, plats: Plats::Mark, form: None, farg: None, post: None, direkt: Some(d.to_string()), okand: false };
    }
    // egna importerade bilder vinner alltid över ordlista och egna former
    for f in former(&fras) {
        if let Some((i, _)) = b.postings(&f).find(|(i, w)| *w >= 9 && b.kort(&b.ikoner[*i as usize]).starts_with('e')) {
            let ik = &b.ikoner[i as usize];
            let mut be = post(&f).map(|p| fran_post(p, &f, vec![])).unwrap_or(Begrepp { ord: f.clone(), sok: vec![], h: 0.8, plats: Plats::Mark, form: None, farg: None, post: None, direkt: None, okand: false });
            be.form = None; be.post = None; be.direkt = Some(format!("{}:{}", b.kort(ik), ik.namn));
            return be;
        }
    }
    for f in former(&fras) { if let Some(i) = post(&f) { return fran_post(i, &f, vec![]); } }
    let delar: Vec<&str> = fras.split_whitespace().collect();
    if delar.len() > 1 {
        let s = sla_upp(delar[delar.len() - 1], b);
        if !s.okand { let mut s = s; s.sok.insert(0, fras.clone()); s.post = None; return s; }
    }
    // sammansättning: längsta kända efterled ger storlek ("brandbil" -> bil)
    let tecken: Vec<char> = fras.chars().collect();
    for i in 1..tecken.len().saturating_sub(2) {
        let ef: String = tecken[i..].iter().collect();
        if ef.chars().count() < 3 { break; }
        for f in former(&ef) {
            if let Some(p) = post(&f) {
                let helt = b.har_ord(&fras);
                let mut s = fran_post(p, &fras, if helt { vec![fras.clone()] } else { vec![] });
                if helt && !matches!(s.form, Some(Form::Lovtrad | Form::Gran | Form::Fruktrad(_))) { s.form = None; s.post = None; }
                return s;
            }
        }
    }
    let kand: Vec<String> = former(&fras).into_iter().filter(|f| b.har_ord(f)).collect();
    let okand = kand.is_empty();
    Begrepp { ord: fras.clone(), sok: if okand { vec![fras.clone()] } else { kand }, h: 0.7, plats: Plats::Mark, form: None, farg: None, post: None, direkt: None, okand }
}

/// Ikon för ett begrepp: förlänkad vid byggtid (gen/uppslag.rs) om möjligt, annars sökning.
pub fn ikon<'a>(be: &Begrepp, b: &'a Bibliotek) -> Option<&'a Ikon> {
    if let Some(d) = &be.direkt {
        let (k, n) = d.split_once(':').unwrap_or(("tw", d));
        return b.hitta(k, n);
    }
    if let Some(i) = be.post {
        if let Some(nyckel) = gen::UPPSLAG.iter().find(|(o, _)| *o == ORDLISTA[i].sv[0]).map(|(_, k)| k) {
            let (k, n) = nyckel.split_once(':').unwrap_or(("", ""));
            if let Some(ik) = b.hitta(k, n) { return Some(ik); }
        }
    }
    crate::sok::sok(b, &be.sok)
}

pub fn ur<'a>(tabell: &'a [(&'a str, &'a str)], k: &str) -> Option<&'a str> { tabell.iter().find(|(a, _)| *a == k).map(|(_, b)| *b) }
