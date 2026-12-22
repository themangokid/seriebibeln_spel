#!/usr/bin/env rx
//! use: js
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
//! Prov i Chrome på den riktiga sidan: KLAD-scenerna öppnas ur menyn, en figur är vald, högerpil flyttar den, Tab byter figur, inga
//! js-fel; och filmen (Markus) ritas med KLAD-figurerna. Skärmbilder: /tmp/dockor_1.png (scen), _2 (styrd), _3 (filmen).
#[path = "webblasare_gl.rs"] mod webblasare;
need_file("ut/spelet.html")?;
let e = |m: String| Error::msg(m); let vila = |ms: u64| std::thread::sleep(std::time::Duration::from_millis(ms));
let t0 = std::time::Instant::now(); let mut f = webblasare::Flik::oppna("ut/spelet.html", 1300, 820).map_err(e)?;
let redo: js::Tokens = quote! { !document.getElementById("t_bok").disabled }; check!(f.vanta(&js_text(&redo)?, 40.0).map_err(e)?, "sidan blev inte klar"); let start = t0.elapsed().as_secs_f32();
let antal: js::Tokens = quote! { document.querySelectorAll("#meny button[data-scen]").length }; let n = f.varde(&js_text(&antal)?).map_err(e)?.as_u64().unwrap_or(0); check_eq!(n, 85);
let valt: js::Tokens = quote! { document.getElementById("valt").textContent }; let vt = js_text(&valt)?;
let klick = |i: u32| -> Result<String> { let q: js::Tokens = quote! { document.querySelector("#meny button[data-scen='" + $i + "']").click() }; js_text(&q) };
let tangent = |typ: &str, kod: &str| -> Result<String> { let q: js::Tokens = quote! { window.dispatchEvent(new KeyboardEvent($(quoted(typ)), { code: $(quoted(kod)), key: "x", bubbles: true })) }; js_text(&q) };
f.varde(&klick(9)?).map_err(e)?; vila(2500); f.skarmbild("/tmp/dockor_1.png").map_err(e)?; let a = f.varde(&vt).map_err(e)?.as_str().unwrap_or("").to_string(); check!(!a.contains("ingen") && !a.is_empty(), "ingen figur vald: {a}");
f.varde(&tangent("keydown", "KeyD")?).map_err(e)?; vila(2500); f.skarmbild("/tmp/dockor_2.png").map_err(e)?; f.varde(&tangent("keyup", "KeyD")?).map_err(e)?;
let mut namn = vec![a]; for _ in 0..5 { f.varde(&tangent("keydown", "Tab")?).map_err(e)?; f.varde(&tangent("keyup", "Tab")?).map_err(e)?; vila(500); namn.push(f.varde(&vt).map_err(e)?.as_str().unwrap_or("").to_string()); } check!(namn.iter().unique_antal() > 2, "Tab byter inte figur: {namn:?}");
check!(f.js_fel().is_empty(), "js-fel: {:?}", f.js_fel()); drop(f);
let mut g = webblasare::Flik::oppna("ut/spelet.html?bok=MRK", 1300, 820).map_err(e)?; let takt: js::Tokens = quote! { document.getElementById("status").textContent.indexOf("takt") >= 0 }; check!(g.vanta(&js_text(&takt)?, 40.0).map_err(e)?, "Markus laddades inte"); vila(4000); g.skarmbild("/tmp/dockor_3.png").map_err(e)?; check!(g.js_fel().is_empty(), "js-fel: {:?}", g.js_fel());
println!("dockor: {n} scener i menyn, sidan klar på {start:.1} s, Tab ger {}, inga js-fel", namn.join(" → "));
trait Unika { fn unique_antal(self) -> usize; } impl<'a, I: Iterator<Item = &'a String>> Unika for I { fn unique_antal(self) -> usize { self.collect::<std::collections::HashSet<_>>().len() } }
