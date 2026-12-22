#!/usr/bin/env rx
//! Prov: varje rad i design/effekter.rs mot bibeltexten: versen finns, och ordet står i den första versen.
#[path = "../design/effekter.rs"] mod effekter;
let mut v = HashMap::new(); for l in lines("../../bibel/data/verser.tsv")? { let c: Vec<&str> = l.split('\t').collect(); v.insert((c[0].to_string(), c[1].parse::<u32>()?, c[2].parse::<u32>()?), c[3].to_lowercase()); }
let mut fel = vec![]; for (b, a, e, s, _, o) in effekter::RADER { match v.get(&(b.to_string(), a.0, a.1)) { Some(t) if t.contains(&o.to_lowercase()) => {} _ => fel.push(format!("{b} {}:{} {s:?} {o:?}", a.0, a.1)) } if !v.contains_key(&(b.to_string(), e.0, e.1)) || e < a { fel.push(format!("{b} slut {e:?}")); } }
println!("effekter: {} rader, {} fel {}", effekter::RADER.len(), fel.len(), fel.join(" · ")); check!(fel.is_empty(), "effektraderna stämmer inte med texten");
