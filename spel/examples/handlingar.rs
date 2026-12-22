//! Handlingarna och personerna i ett avsnitt, för granskning: BOK KAP. Ingen verstext.
fn main() { let a: Vec<String> = std::env::args().collect(); let kap: u32 = a[2].parse().unwrap(); let t = spel::las::takter(&a[1], (0,0),(u32::MAX,u32::MAX)).unwrap();
 for k in t.iter().filter(|t| t.kap == kap) { println!("{}:{} {:?} | säger: {:?}", k.kap, k.vers, k.handlingar, k.delar.iter().filter(|d| d.tal).map(|d| d.vem.as_str()).collect::<Vec<_>>()); } }
