//! Alla platsbyten i hela Bibeln med källa (text, plan, reserv). Ingen verstext.
use spel::{regi::H, varld::Plats};
fn main() { let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").unwrap(); let mut b: Vec<String> = vec![];
 for l in verser.lines() { let x = l.split('\t').next().unwrap_or(""); if !x.is_empty() && !b.iter().any(|y| y == x) { b.push(x.to_string()); } }
 for x in &b { let Ok(t) = spel::las::takter(x, (0,0),(u32::MAX,u32::MAX)) else {continue}; let mut nu = String::new();
  for (i,k) in t.iter().enumerate() { if let Some(H::Plats(p)) = k.handlingar.first() { let n = match p { Plats::Typ(i) => spel::plats::PLATSER[*i as usize].namn.to_string(), q => format!("{q:?}") }; let kv = k.plats_kvitto.unwrap_or((' ',"")); println!("{x}\t{}:{}\t{nu}\t{n}\t{}\t{}\t{}", k.kap,k.vers,kv.0,kv.1,i); nu = n; } } } }
