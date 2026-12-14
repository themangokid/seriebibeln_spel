#!/usr/bin/env rx
//! use: js
//! WebGL-grenen: provsidan ut/spelet.html i huvudlös Chrome med WebGL i mjukvara (SwiftShader). Kontrollerar att
//! WebGL startar och ritar (inga JavaScript-fel), tar skärmbilder med WebGL och med SVG (/tmp/webgl-sida-{gl,svg}.png)
//! och skriver fps-mätarens rad. Mjukvaru-WebGL säger inget om hastigheten på en riktig dator.
//! `rx dev/webgl_sida.rs [BOK] [bana N]` (standard MRK); med `bana N` öppnas bana N ur menyn och figuren går åt höger i
//! tre sekunder (tangenten D) innan mätaren läses
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
#[path = "webblasare_gl.rs"] mod webblasare;
let bok = arg(0).unwrap_or("MRK".into());
need_file("ut/spelet.html")?;
let mut f = webblasare::Flik::oppna(&format!("ut/spelet.html?bok={bok}"), 1300, 820).map_err(|e| Error::msg(e))?;
let startad: js::Tokens = quote! { typeof glPa !== "undefined" && glPa && document.getElementById("fps").textContent.indexOf("WebGL") >= 0 };
let ok = f.vanta(&js_text(&startad)?, 40.0).map_err(|e| Error::msg(e))?;
if let (Some(b), Some(n)) = (arg(1), arg(2)) { if b == "bana" {
    let n: u32 = n.parse().unwrap_or(0);
    let klick: js::Tokens = quote! { (function () { var b = document.querySelector($(quoted(format!("#meny button[data-bana=\"{n}\"]")))); if (b) { b.click(); return 1; } return 0; })() };
    f.varde(&js_text(&klick)?).map_err(|e| Error::msg(e))?;
    std::thread::sleep(std::time::Duration::from_millis(2500));
    let ner: js::Tokens = quote! { (function () { window.dispatchEvent(new KeyboardEvent("keydown", { code: "KeyD", key: "d" })); return 1; })() };
    f.varde(&js_text(&ner)?).map_err(|e| Error::msg(e))?;
    std::thread::sleep(std::time::Duration::from_millis(3000));
} }
// RITLAGE=M: byt ritläge (0 index/kopia, 1 utan index, 2 index/direkt; tangenten I i sidan) innan skärmbilden
if let Some(m) = env("RITLAGE").and_then(|v| v.parse::<u32>().ok()) {
    let satt: js::Tokens = quote! { (function () { glEx.gl_satt_ritlage($(m.to_string())); return glEx.gl_ritlage(); })() };
    let fick = f.varde(&js_text(&satt)?).map_err(|e| Error::msg(e))?;
    println!("ritläge {}", fick);
    std::thread::sleep(std::time::Duration::from_millis(2500));
}
std::thread::sleep(std::time::Duration::from_millis(1500));
// WebGL:s egen felflagga (fel i ritanropen kastar inga JS-fel)
let glfel: js::Tokens = quote! { (gl ? gl.getError() : -1) };
let glf = f.varde(&js_text(&glfel)?).map_err(|e| Error::msg(e))?.as_i64().unwrap_or(-1);
println!("gl.getError() = {glf}");
check!(glf == 0, "WebGL-fel {glf}");
let fps: js::Tokens = quote! { document.getElementById("fps").textContent };
let rad = f.varde(&js_text(&fps)?).map_err(|e| Error::msg(e))?.as_str().unwrap_or("").to_string();
f.skarmbild("/tmp/webgl-sida-gl.png").map_err(|e| Error::msg(e))?;
let byt: js::Tokens = quote! { (function () { glPa = false; glDuk.style.display = "none"; return 1; })() };
f.varde(&js_text(&byt)?).map_err(|e| Error::msg(e))?;
std::thread::sleep(std::time::Duration::from_millis(1500));
f.skarmbild("/tmp/webgl-sida-svg.png").map_err(|e| Error::msg(e))?;
let jsfel = f.js_fel().to_vec();
println!("webgl-sidan {bok}: WebGL {}, {rad}{}", if ok { "startade" } else { "STARTADE INTE" }, if jsfel.is_empty() { String::new() } else { format!("  js-fel: {jsfel:?}") });
check!(ok && jsfel.is_empty(), "webgl-sidan fungerar inte");
