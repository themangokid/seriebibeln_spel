#!/usr/bin/env rx
//! use: js
//! Mätprovet i huvudlös Chrome (WebGL i mjukvara, SwiftShader): klickar "Mätprov" i menyn, väntar tills rapporten
//! visas och skriver dess sammanfattning (hela rapporten i /tmp/matprov.txt, skärmbilder /tmp/matprov-{gl,svg}.png).
//! Siffrorna säger inget om en riktig dator; provet visar att provet går igenom, utan JavaScript-fel, med alla steg.
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
#[path = "webblasare_gl.rs"] mod webblasare;
need_file("ut/spelet_webgl.html")?;
let mut f = webblasare::Flik::oppna("ut/spelet_webgl.html?bok=MRK", 1300, 820).map_err(|e| Error::msg(e))?;
let startad: js::Tokens = quote! { typeof glPa !== "undefined" && glPa && document.getElementById("matprov") != null };
let ok = f.vanta(&js_text(&startad)?, 40.0).map_err(|e| Error::msg(e))?;
check!(ok, "sidan startade inte med WebGL och en mätprovsknapp");
let klick: js::Tokens = quote! { (function () { document.getElementById("matprov").click(); return 1; })() };
f.varde(&js_text(&klick)?).map_err(|e| Error::msg(e))?;
std::thread::sleep(std::time::Duration::from_millis(3000));
f.skarmbild("/tmp/matprov-skylt.png").map_err(|e| Error::msg(e))?;
// en bit in i WebGL-vägens sista steg, och i SVG-vägen
let steg: js::Tokens = quote! { glEx.prov_steg() };
let vanta_steg = |f: &mut webblasare::Flik, mal: i64| -> Result<()> { for _ in 0..600 { let v = f.varde(&js_text(&steg)?).map_err(|e| Error::msg(e))?.as_i64().unwrap_or(-9); if v >= mal || v == -1 { return Ok(()); } std::thread::sleep(std::time::Duration::from_millis(500)); } bail!("provet kom inte till steg {mal}") };
vanta_steg(&mut f, 7)?; std::thread::sleep(std::time::Duration::from_millis(2000)); f.skarmbild("/tmp/matprov-gl.png").map_err(|e| Error::msg(e))?;
vanta_steg(&mut f, 207)?; std::thread::sleep(std::time::Duration::from_millis(2000)); f.skarmbild("/tmp/matprov-svg.png").map_err(|e| Error::msg(e))?;
let klar: js::Tokens = quote! { document.getElementById("matprov_rapport") != null };
let ok = f.vanta(&js_text(&klar)?, 300.0).map_err(|e| Error::msg(e))?;
check!(ok, "rapporten visades inte");
f.skarmbild("/tmp/matprov-rapport.png").map_err(|e| Error::msg(e))?;
let text: js::Tokens = quote! { document.getElementById("matprov_rapport").value };
let rapport = f.varde(&js_text(&text)?).map_err(|e| Error::msg(e))?.as_str().unwrap_or("").to_string();
write("/tmp/matprov.txt", &rapport)?;
let jsfel = f.js_fel().to_vec();
let rader = rapport.lines().take_while(|l| !l.starts_with("rådata")).collect::<Vec<_>>().join("\n");
println!("{rader}\n(rådata: {} rader){}", rapport.lines().count(), if jsfel.is_empty() { String::new() } else { format!("\njs-fel: {jsfel:?}") });
check!(jsfel.is_empty(), "JavaScript-fel under provet");
check!(rapport.lines().filter(|l| l.contains(" | ")).count() > 3 * 11, "rapporten saknar steg");
