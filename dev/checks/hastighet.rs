#!/usr/bin/env rx
//! inputs: src/**/*.rs exempel/20-sidor.txt
//! 20 sidor / 80 rutor ska ritas på under 100 ms (inklusive inläsning av biblioteket).
---
[dependencies]
serieverk = { path = "../.." }
---
let data: &'static [u8] = Box::leak(read_bytes("lib/bibliotek.bin")?.into_boxed_slice());
let manus = read("exempel/20-sidor.txt")?;
let t0 = std::time::Instant::now();
let bib = serieverk::pack::las(data).map_err(std::io::Error::other)?;
let t1 = t0.elapsed();
let mut bast = f64::MAX;
for _ in 0..5 { let t = std::time::Instant::now(); let s = serieverk::rendera(&manus, &bib); check_eq!(s.rutor, 80); bast = bast.min(t.elapsed().as_secs_f64() * 1e3); }
println!("inläsning {:.1} ms, 20 sidor bästa av 5: {bast:.1} ms", t1.as_secs_f64() * 1e3);
check!(t1.as_secs_f64() * 1e3 + bast < 100.0, "för långsamt: {:.1} + {bast:.1} ms", t1.as_secs_f64() * 1e3);
checks_done();
