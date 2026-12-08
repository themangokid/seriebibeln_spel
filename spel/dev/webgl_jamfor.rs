#!/usr/bin/env rsk
// WebGL-grenen: jämför /tmp/webgl-NN-a.svg (spelets bild) med -b.svg (ur scenlistan) bildpunkt för bildpunkt.
// rsvg-convert ritar båda; andelen punkter som skiljer mer än 8/255 i någon kanal skrivs ut. Gräns: 0,5 %.
// scenerna: sjön i storm, Gerasa, kväll, skeppsbrottet, en stad på natten, skapelsen, Getsemane
let scener = "MRK 4:37-4:39 MRK 5:11-5:13 MRK 1:32-1:34 ACT 27:41-27:43 ACT 12:6-12:8 GEN 1:1-1:3 MRK 14:32-14:34";
sh!("rm -f /tmp/webgl-*")?;
sh!("cd {} && cargo build -q --profile snabb --bin webgl_prov 2>/dev/null && ./target/snabb/webgl_prov {scener}", quote(&cwd().s()))?;
let mut fel = 0;
for a in glob("/tmp/webgl-*-a.svg")? {
    let b = a.s().replace("-a.svg", "-b.svg");
    let (pa, pb) = (a.s().replace(".svg", ".png"), b.replace(".svg", ".png"));
    sh!("rsvg-convert -w 1280 {} -o {}", quote(&a.s()), quote(&pa))?;
    sh!("rsvg-convert -w 1280 {} -o {}", quote(&b), quote(&pb))?;
    let (ia, ib) = (image::open(&pa)?.to_rgba8(), image::open(&pb)?.to_rgba8());
    let mut olika = 0usize;
    for (x, y) in ia.pixels().zip(ib.pixels()) { if (0..4).any(|i| (x[i] as i32 - y[i] as i32).abs() > 8) { olika += 1; } }
    let andel = olika as f64 / (ia.width() * ia.height()) as f64 * 100.0;
    println!("{}  {:.3} % olika", a.name(), andel);
    if andel > 0.5 { fel += 1; }
}
if fel > 0 { die!("webgl: {fel} bilder skiljer sig"); }
println!("webgl: scenlistan ger samma bild som SVG:n");
