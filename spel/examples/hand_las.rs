//! Underlag för genomgången för hand: BOK [KAP-KAP]. Versens text, scenerna och vad regissören gör i dag. Bara till skärmen, sparas aldrig.
use spel::regi::{scenens_roller, H};
fn main() { let a: Vec<String> = std::env::args().collect(); let (f, t) = a.get(2).and_then(|x| x.split_once('-')).map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap())).unwrap_or((1u32, 999u32));
    let ts = spel::las::takter(&a[1], (0, 0), (u32::MAX, u32::MAX)).unwrap();
    for (k, t0) in ts.iter().enumerate() { if t0.kap < f || t0.kap > t { continue; }
        if let Some(H::Plats(p)) = t0.handlingar.first() { let kv = match t0.kvall { Some(x) if x >= 0.9 => "natt", Some(x) if x > 0.1 => "morgon", _ => "dag" }; println!("\n# {} {kv} [{}]", spel::plats::namn(*p), scenens_roller(&ts, k).iter().map(|r| r.info().namn).collect::<Vec<_>>().join(",")); }
        let text = t0.delar.iter().map(|d| if d.tal { format!("<{}: {}>", d.vem, d.text.trim()) } else { d.text.trim().to_string() }).collect::<Vec<_>>().join(" ");
        let h = t0.handlingar.iter().filter(|h| !matches!(h, H::Plats(_))).map(|h| format!("{h:?}").replace(", ", ",").replace("Some", "")).collect::<Vec<_>>().join(" "); let s = t0.saker.iter().map(|s| format!("{}*{}", s.0, s.1)).collect::<Vec<_>>().join(",");
        println!("{}:{} {text}\n   {h} {{{s}}}", t0.kap, t0.vers); } }
