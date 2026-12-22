#!/usr/bin/env rx
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
//! Prov: varje sida öppnas i Chrome, spelas fram och får en skärmbild per version → /tmp/eff-ID-V.png; stoppar vid JavaScript-fel.
//!   rx dev/prov.rs 2 [ID …]: Effekter 2 (ut2/), /tmp/ef2-ID-V.png
#[path = "../../spel/dev/webblasare_gl.rs"] mod webblasare;
let tva = args().first().map(|s| s == "2").unwrap_or(false); let (mapp, pre) = if tva { ("ut2", "ef2") } else { ("ut", "eff") }; let val: Vec<String> = args().into_iter().skip(tva as usize).collect(); let alla = val.is_empty();
let ids: Vec<String> = if tva && alla { "blixt sand steg gras hagel stod svarm lampor eldned havet skalv klippan himlen regnbage agnar ovan".split(' ').map(String::from).collect() } else if alla { "ljus eld moln regn vatten skepp tyg rep stenar fall".split(' ').map(String::from).collect() } else { val };
for id in &ids { let mut f = webblasare::Flik::oppna(&format!("{mapp}/{id}.html"), 1280, 940).map_err(Error::msg)?;
    let ok = f.vanta("!!window.effekt", 20.0).map_err(Error::msg)?; if !ok { let t = f.varde("document.getElementById('fel').textContent"); die!("{id} startade inte: {t:?} {:?}", f.js_fel()); }
    let n = f.varde("document.querySelectorAll('[data-v]').length").map_err(Error::msg)?.as_u64().unwrap_or(1);
    for v in 0..n { for (k, s) in (if id == "blixt" { [("a", 0.68), ("b", 3.45)] } else if tva { [("a", 2.0), ("b", 4.2)] } else { [("a", 1.6), ("b", 3.2)] }) { let klick = if id == "skepp" && k == "b" { "effekt.x.mus(8,4,1);effekt.x.mus(8,4,0);" } else if id == "rep" && k == "b" { "effekt.x.mus(8,4,1);effekt.x.mus(8,4,0);" } else { "" }; if k == "a" { f.varde(&format!("(effekt.valj({v}),1)")).map_err(Error::msg)?; } f.varde(&format!("({{r:(()=>{{{klick}effekt.hopp({s});return 1}})()}}).r")).map_err(Error::msg)?; std::thread::sleep(std::time::Duration::from_millis(700)); f.skarmbild(&format!("/tmp/{pre}-{id}-{v}{k}.png")).map_err(Error::msg)?; } }
    println!("{id}: {n} versioner, fel {:?}", f.js_fel()); }
if alla { let mut f = webblasare::Flik::oppna(&format!("{mapp}/index.html"), 1280, 1900).map_err(Error::msg)?; check!(f.vanta("!!(window.klar && klar())", 60.0).map_err(Error::msg)?, "index: {:?}", f.js_fel()); std::thread::sleep(std::time::Duration::from_millis(600)); f.skarmbild(&format!("/tmp/{pre}-index.png")).map_err(Error::msg)?; println!("index klar"); }
