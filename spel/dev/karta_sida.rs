#!/usr/bin/env rx
//! use: js
//! Kartan i spelsidan: öppnar ut/spelet.html med en bok, går fram några takter, trycker M och kontrollerar att kartan
//! ritas (land, platser, rubriken med versen), att den går att dra och zooma, att spelet står still medan den är öppen
//! och att M stänger den igen. Skärmbilder: /tmp/karta-sida-{oppen,zoom}.png. `rx dev/karta_sida.rs [BOK] [TAKTER]`
//! (standard JON 3: Jona 1:3 nämner Tarsis och Jafo)
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
#[path = "webblasare_gl.rs"] mod webblasare;
let bok = arg(0).unwrap_or("JON".into());
let takter: u32 = arg(1).and_then(|t| t.parse().ok()).unwrap_or(3);
need_file("ut/spelet.html")?;
let mut f = webblasare::Flik::oppna(&format!("ut/spelet.html?bok={bok}"), 1300, 820).map_err(Error::msg)?;
let laddad: js::Tokens = quote! { document.getElementById("status").textContent.indexOf("takt") >= 0 };
check!(f.vanta(&js_text(&laddad)?, 40.0).map_err(Error::msg)?, "boken laddades inte");
let tangent = |kod: &str| -> Result<String> { let q: js::Tokens = quote! { (function () { window.dispatchEvent(new KeyboardEvent("keydown", { code: $(quoted(kod)), key: "x", bubbles: true })); return 1; })() }; js_text(&q) };
let pausa: js::Tokens = quote! { (function () { document.getElementById("spela").click(); return 1; })() };
f.varde(&js_text(&pausa)?).map_err(Error::msg)?;
for _ in 0..takter { f.varde(&tangent("Space")?).map_err(Error::msg)?; std::thread::sleep(std::time::Duration::from_millis(150)); }
std::thread::sleep(std::time::Duration::from_millis(600));
let status: js::Tokens = quote! { document.getElementById("status").textContent };
let fore = f.varde(&js_text(&status)?).map_err(Error::msg)?.as_str().unwrap_or("").to_string();
f.varde(&tangent("KeyM")?).map_err(Error::msg)?;
std::thread::sleep(std::time::Duration::from_millis(500));
let las: js::Tokens = quote! { (function () { var s = document.getElementById("kartsvg"); return [document.getElementById("kartvy").style.display, s.innerHTML.length, s.querySelectorAll("text").length, s.textContent.slice(0, 120), document.getElementById("spela").textContent.indexOf("Pausa") >= 0 ? 1 : 0]; })() };
let v = f.varde(&js_text(&las)?).map_err(Error::msg)?;
println!("före: {fore}\nkartan: visas {} · {} tecken SVG · {} namn · {:?} · spelar {}", v[0], v[1], v[2], v[3].as_str().unwrap_or(""), v[4]);
check!(v[0] == "flex" && v[1].as_u64().unwrap_or(0) > 2000 && v[2].as_u64().unwrap_or(0) >= 2, "kartan ritades inte");
check!(v[4] == 0, "spelet ska stå still medan kartan är öppen");
f.skarmbild("/tmp/karta-sida-oppen.png").map_err(Error::msg)?;
// dra och zooma med musen
let mus: js::Tokens = quote! { (function () { var s = document.getElementById("kartsvg"); var r = s.getBoundingClientRect(); var x = r.left + r.width / 2, y = r.top + r.height / 2;
    var fore = s.innerHTML;
    s.dispatchEvent(new MouseEvent("mousedown", { button: 0, clientX: x, clientY: y, bubbles: true }));
    window.dispatchEvent(new MouseEvent("mousemove", { clientX: x + 200, clientY: y + 80, bubbles: true }));
    window.dispatchEvent(new MouseEvent("mouseup", { button: 0, clientX: x + 200, clientY: y + 80, bubbles: true }));
    for (var i = 0; i < 4; i++) { s.dispatchEvent(new WheelEvent("wheel", { deltaY: -100, clientX: x, clientY: y, bubbles: true, cancelable: true })); }
    window.kartaFore = fore; return 1; })() };
f.varde(&js_text(&mus)?).map_err(Error::msg)?;
std::thread::sleep(std::time::Duration::from_millis(400));
let andrad: js::Tokens = quote! { document.getElementById("kartsvg").innerHTML !== window.kartaFore };
check!(f.varde(&js_text(&andrad)?).map_err(Error::msg)? == true, "dra/zooma ändrade inte kartan");
f.skarmbild("/tmp/karta-sida-zoom.png").map_err(Error::msg)?;
f.varde(&tangent("KeyM")?).map_err(Error::msg)?;
std::thread::sleep(std::time::Duration::from_millis(300));
let stangd: js::Tokens = quote! { document.getElementById("kartvy").style.display };
check!(f.varde(&js_text(&stangd)?).map_err(Error::msg)? == "none", "M stängde inte kartan");
let jsfel = f.js_fel().to_vec();
check!(jsfel.is_empty(), "js-fel: {jsfel:?}");
println!("karta-sidan {bok}: öppnas, ritas, dras, zoomas och stängs; inga js-fel");
