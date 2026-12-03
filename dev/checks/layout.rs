#!/usr/bin/env rx
//! inputs: src/**/*.rs design/*.rs exempel/demo.txt lib/bibliotek.bin
//! Facit för demoserien: antal objekt, bubblor, pilar och ikoner per sida. Ändras layouten oavsiktligt syns det här.
---
[dependencies]
serieverk = { path = "../.." }
---
let data: &'static [u8] = Box::leak(read_bytes("lib/bibliotek.bin")?.into_boxed_slice());
let bib = serieverk::pack::las(data).map_err(std::io::Error::other)?;
let s = serieverk::rendera(&read("exempel/demo.txt")?, &bib);
let mut rader = Vec::new();
for (i, svg) in s.sidor.iter().enumerate() {
    let n = |pat: &str| svg.matches(pat).count();
    rader.push(format!("sida {}: {} objekt, {} ikonanrop, {} symboler, {} textrader, {} bytes", i + 1, n("filter=\"url(#kontur)\""), n("<use "), n("<symbol"), n("<tspan"), svg.len() / 100 * 100));
}
rader.push(format!("varningar: {}", s.varningar.len()));
check_snap("demo", rader.join("\n"));
checks_done();
