#!/usr/bin/env rx
//! Effekterna i spelets riktiga scener, i Chrome med WebGL: `rx dev/effekt_bild.rs [SEK] BOK:K:V …` → /tmp/fx-BOK-K-V.png,
//! JavaScript-fel, spelets och ritningens tid. Utan argument: menyns alla scener (design/effekter.rs, VISA).
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
#[path = "webblasare_gl.rs"] mod webblasare;
#[path = "../design/effekter.rs"] mod effekter;
let mut a = args(); let sek: f64 = match a.first().and_then(|x| x.parse().ok()) { Some(s) => { a.remove(0); s } None => 6.0 };
if a.is_empty() { a = effekter::VISA.iter().map(|v| format!("{}:{}:{}", v.1, v.2, v.3)).collect(); }
let mut fel = 0;
for x in &a { let d: Vec<&str> = x.split(':').collect(); let mut f = webblasare::Flik::oppna(&format!("ut/spelet.html?bok={}&vers={}:{}", d[0], d[1], d[2]), 1280, 760).map_err(Error::msg)?;
    let ok = f.vanta("typeof glPa !== 'undefined' && glPa && fxP !== null || (typeof glLogg !== 'undefined' && glLogg.nd > 40 && performance.now() > 9000)", 40.0).map_err(Error::msg)?;
    std::thread::sleep(std::time::Duration::from_secs_f64(sek)); f.skarmbild(&format!("/tmp/fx-{}-{}-{}.png", d[0], d[1], d[2])).map_err(Error::msg)?;
    let r = f.varde("(glFel ? 'FEL ' + glFel : 'ok') + ' · ' + document.getElementById('fps').textContent + ' · partiklar ' + (typeof fxAntal == 'number' ? fxAntal : 0) + ' · delar ' + glLogg.nd").map_err(Error::msg)?; let j = f.js_fel().to_vec();
    if !ok || !j.is_empty() || r.as_str().unwrap_or("").starts_with("FEL") { fel += 1; } println!("{x:12} {} {}", r.as_str().unwrap_or(""), if j.is_empty() { String::new() } else { format!("{j:?}") }); }
println!("effekterna i scenerna: {} scener, {fel} fel", a.len()); check!(fel == 0, "effekter med fel");
