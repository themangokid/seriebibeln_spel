#!/usr/bin/env rx
//! use: js
//! Prestanda i en riktig webbläsare: `rx dev/prestanda.rs [BOK:KAP …] [SEK]` spelar sidan (ut/spelet_svg.html) i huvudlös Chrome
//! och läser sidans mätare (window.matning): bildrutor per sekund, ms i spelet (wasm) och i webbläsarens ritning, sidans storlek.
//! Huvudlös Chrome utan grafikkort: siffrorna jämförs före och efter, de är inte vad en vanlig dator får.
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
#[path = "webblasare.rs"] mod webblasare;
let mut a = args();
let sek: f32 = a.last().and_then(|s| s.parse().ok()).unwrap_or(6.0);
a.retain(|s| s.parse::<f32>().is_err());
let fall: Vec<String> = if a.is_empty() { ["JON:1", "MRK:4", "GEN:1", "ACT:12"].iter().map(|s| s.to_string()).collect() } else { a };
need_file("ut/spelet_svg.html")?;
let mut rader = vec![];
for f in &fall {
    let (bok, kap) = f.split_once(':').unwrap_or((f.as_str(), "1"));
    let mut fl = webblasare::Flik::oppna(&format!("ut/spelet_svg.html?bok={bok}"), 1300, 820).map_err(|e| Error::msg(e))?;
    let laddad: js::Tokens = quote! { document.querySelectorAll("#kapitel option").length > 1 || document.getElementById("status").textContent.indexOf("takt") >= 0 };
    fl.vanta(&js_text(&laddad)?, 30.0).map_err(|e| Error::msg(e))?;
    let byt: js::Tokens = quote! { (function () { var k = document.getElementById("kapitel"); k.value = $(quoted(kap)); k.dispatchEvent(new Event("change")); return true; })() };
    fl.varde(&js_text(&byt)?).map_err(|e| Error::msg(e))?;
    std::thread::sleep(std::time::Duration::from_millis(1500));
    let nollst: js::Tokens = quote! { (function () { var m = window.matning; m.n = 0; m.wasm = 0; m.dom = 0; m.lager = 0; m.delar = 0; m.per = m.per.map(function () { return 0; }); m.start = performance.now(); return true; })() };
    fl.varde(&js_text(&nollst)?).map_err(|e| Error::msg(e))?;
    std::thread::sleep(std::time::Duration::from_secs_f32(sek));
    let las: js::Tokens = quote! { (function () { var m = window.matning; var s = (performance.now() - m.start) / 1000; return [m.n / s, m.wasm / Math.max(1, m.n), m.dom / Math.max(1, m.n), m.kb, document.getElementById("scen").getElementsByTagName("*").length, m.per.map(function (x) { return Math.round(100 * x / Math.max(1, m.n)); }).join(" / "), m.delar / Math.max(1, m.n)]; })() };
    let v = fl.varde(&js_text(&las)?).map_err(|e| Error::msg(e))?;
    let g = |i: usize| v[i].as_f64().unwrap_or(0.0);
    rader.push(vec![f.clone(), format!("{:.0}", g(0)), format!("{:.1}", g(1)), format!("{:.1}", g(2)), format!("{:.0}", g(3)), format!("{:.0}", g(4)), v[5].as_str().unwrap_or("").to_string(), format!("{:.0}", g(6))]);
    let jsfel = fl.js_fel().to_vec(); check!(jsfel.is_empty(), "{f}: js-fel {jsfel:?}");
}
print_table(["scen", "bilder/s", "spelet ms", "ritning ms", "kB per bild", "element", "% bilder lagret byts (himmel/mark/figurer/text/sikte)", "delar bytta per bild"], rader);
