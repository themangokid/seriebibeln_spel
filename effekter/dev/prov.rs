#!/usr/bin/env rx
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
//! Prov: varje sida öppnas i Chrome, spelas fram och får en skärmbild per version → /tmp/eff-ID-V.png; stoppar vid JavaScript-fel.
#[path = "../../spel/dev/webblasare_gl.rs"] mod webblasare;
let ids: Vec<String> = if args().is_empty() { "ljus eld moln regn vatten skepp tyg rep stenar fall".split(' ').map(String::from).collect() } else { args() };
for id in &ids { let mut f = webblasare::Flik::oppna(&format!("ut/{id}.html"), 1280, 940).map_err(Error::msg)?;
    let ok = f.vanta("!!window.effekt", 20.0).map_err(Error::msg)?; if !ok { let t = f.varde("document.getElementById('fel').textContent"); die!("{id} startade inte: {t:?} {:?}", f.js_fel()); }
    let n = f.varde("document.querySelectorAll('[data-v]').length").map_err(Error::msg)?.as_u64().unwrap_or(1);
    for v in 0..n { for (k, s) in [("a", 1.6), ("b", 3.2)] { let klick = if id == "skepp" && k == "b" { "effekt.x.mus(8,4,1);effekt.x.mus(8,4,0);" } else if id == "rep" && k == "b" { "effekt.x.mus(8,4,1);effekt.x.mus(8,4,0);" } else { "" }; if k == "a" { f.varde(&format!("(effekt.valj({v}),1)")).map_err(Error::msg)?; } f.varde(&format!("({{r:(()=>{{{klick}effekt.hopp({s});return 1}})()}}).r")).map_err(Error::msg)?; std::thread::sleep(std::time::Duration::from_millis(700)); f.skarmbild(&format!("/tmp/eff-{id}-{v}{k}.png")).map_err(Error::msg)?; } }
    println!("{id}: {n} versioner, fel {:?}", f.js_fel()); }
if args().is_empty() { let mut f = webblasare::Flik::oppna("ut/index.html", 1280, 1500).map_err(Error::msg)?; check!(f.vanta("!!(window.klar && klar())", 60.0).map_err(Error::msg)?, "index: {:?}", f.js_fel()); std::thread::sleep(std::time::Duration::from_millis(600)); f.skarmbild("/tmp/eff-index.png").map_err(Error::msg)?; println!("index klar"); }
