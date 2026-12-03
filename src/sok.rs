//! Sökning i biblioteket: fraser i prioritetsordning -> bästa ikon.
use crate::pack::{Bibliotek, Ikon};
use std::collections::HashMap;

/// Poängsatta träffar, bäst först.
pub fn sok_lista<'a>(b: &'a Bibliotek, fraser: &[String], n: usize) -> Vec<&'a Ikon> {
    let mut poang: HashMap<u32, f32> = HashMap::new();
    for (fi, f) in fraser.iter().enumerate() {
        let f = f.to_lowercase();
        let f = f.trim();
        if f.is_empty() { continue; }
        let mut traffar: Vec<(String, f32)> = vec![(f.to_string(), 1.0)];
        let delar: Vec<&str> = f.split_whitespace().collect();
        if delar.len() > 1 { for d in delar { traffar.push((d.to_string(), 0.35)); } }
        for (t, vikt) in traffar {
            for (i, w) in b.postings(&t) { *poang.entry(i).or_default() += w as f32 * vikt * 10.0 / (1.0 + fi as f32 * 0.25); }
        }
    }
    let mut v: Vec<(&Ikon, f32)> = poang.into_iter().map(|(i, p)| {
        let ik = &b.ikoner[i as usize];
        // föredra platta färgset, enkla ikoner (få bytes) och exakt namnträff
        let mut s = p - b.prio(ik) as f32 * 4.0 - (ik.kropp.len().max(2) as f32).log2() * 1.2;
        for (fi, f) in fraser.iter().enumerate() {
            let f = f.to_lowercase();
            if ik.namn == f.replace(' ', "-") || ik.sv == f { s += if fi == 0 { 30.0 } else { 12.0 }; }
        }
        (ik, s)
    }).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.id.cmp(&b.0.id)));
    v.into_iter().take(n).map(|x| x.0).collect()
}

pub fn sok<'a>(b: &'a Bibliotek, fraser: &[String]) -> Option<&'a Ikon> { sok_lista(b, fraser, 1).into_iter().next() }
