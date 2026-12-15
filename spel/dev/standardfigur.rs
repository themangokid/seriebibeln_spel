#!/usr/bin/env rx
//! use: js
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
//! Prov (2026-12-15, UI-LISTA B4 och C4) i Chrome på den riktiga sidan:
//!   – en figur är vald från början utan att man klickar (aldrig Jesus), Esc släpper den, Tab väljer igen;
//!   – T byter textstorlek (normal → stor → störst → normal), knappen under ⋯ säger vilken, och valet sparas.
//!   rx dev/standardfigur.rs [BOK]   (Markus: Jesus finns i bild och får aldrig bli vald)
#[path = "webblasare_gl.rs"] mod webblasare;
let bok = arg(0).unwrap_or("MRK".into());
need_file("ut/spelet.html")?;
let mut f = webblasare::Flik::oppna(&format!("ut/spelet.html?bok={bok}"), 1300, 820).map_err(Error::msg)?;
let laddad: js::Tokens = quote! { document.getElementById("status").textContent.indexOf("takt") >= 0 };
check!(f.vanta(&js_text(&laddad)?, 40.0).map_err(Error::msg)?, "boken laddades inte");
let vald: js::Tokens = quote! { document.getElementById("valt").textContent };
let namn = |f: &mut webblasare::Flik| -> Result<String> { Ok(f.varde(&js_text(&vald)?).map_err(Error::msg)?.as_str().unwrap_or("").to_string()) };
// låt några bilder gå: valet görs i spelets bildruta
let nagon: js::Tokens = quote! { document.getElementById("valt").textContent.length > 0 && document.getElementById("valt").textContent.indexOf("ingen") < 0 };
let fanns = f.vanta(&js_text(&nagon)?, 10.0).map_err(Error::msg)?;
let nu = namn(&mut f)?;
check!(fanns, "ingen figur vald från början: {nu}");
let forsta = namn(&mut f)?;
check!(!forsta.starts_with("Jesus"), "Jesus blev vald: {forsta}");
let tangent = |kod: &str| -> Result<String> { let q: js::Tokens = quote! { (function () { window.dispatchEvent(new KeyboardEvent("keydown", { code: $(quoted(kod)), key: "x", bubbles: true })); window.dispatchEvent(new KeyboardEvent("keyup", { code: $(quoted(kod)), key: "x", bubbles: true })); return 1; })() }; js_text(&q) };
f.varde(&tangent("Escape")?).map_err(Error::msg)?;
std::thread::sleep(std::time::Duration::from_millis(600));
let efter = namn(&mut f)?;
check!(efter.contains("ingen"), "Esc släppte inte figuren (vald: {efter})");
f.varde(&tangent("Tab")?).map_err(Error::msg)?;
check!(f.vanta(&js_text(&nagon)?, 5.0).map_err(Error::msg)?, "Tab valde ingen efter Esc");
let andra = namn(&mut f)?;
check!(!andra.starts_with("Jesus"), "Tab valde Jesus");
// textstorleken
let knapp: js::Tokens = quote! { document.getElementById("textstorlek").textContent };
let steg = |f: &mut webblasare::Flik| -> Result<String> { Ok(f.varde(&js_text(&knapp)?).map_err(Error::msg)?.as_str().unwrap_or("").to_string()) };
let mut sett = vec![steg(&mut f)?];
for _ in 0..3 { f.varde(&tangent("KeyT")?).map_err(Error::msg)?; sett.push(steg(&mut f)?); }
check_eq!(sett.iter().map(|s| s.replace(" (T)", "").replace("Text: ", "")).collect::<Vec<_>>(), vec!["normal", "stor", "störst", "normal"].iter().map(|s| s.to_string()).collect::<Vec<_>>());
f.varde(&tangent("KeyT")?).map_err(Error::msg)?;
let sparat: js::Tokens = quote! { (function () { try { return localStorage.getItem("textstorlek"); } catch (x) { return "?"; } })() };
let sparad = f.varde(&js_text(&sparat)?).map_err(Error::msg)?;
check_eq!(sparad.as_str(), Some("1"), "textstorleken sparas inte");
f.skarmbild("/tmp/standardfigur.png").map_err(Error::msg)?;
println!("standardfigur: {forsta} vald från början, Esc släpper, Tab väljer; textstorlek normal → stor → störst, sparad (/tmp/standardfigur.png)");
