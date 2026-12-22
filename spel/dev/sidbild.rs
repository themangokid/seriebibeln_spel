#!/usr/bin/env rx
//! use: js
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
//! Skärmbilder av sidans utseende (2026-12-15, "gör hela appen snyggare"): bokmenyn som den möter en ny spelare, och en
//! bok med menyraden och ⋯ utfällt – i ett stort fönster, som man spelar det. Inga prov, bara bilder att titta på.
//!   rx dev/sidbild.rs [BOK] [bredd] [höjd] [takter framåt]   → /tmp/sida-meny.png, /tmp/sida-spel.png, /tmp/sida-mer.png
#[path = "webblasare_gl.rs"] mod webblasare;
let bok = arg(0).unwrap_or("MAT".into());
let bredd: u32 = arg(1).and_then(|t| t.parse().ok()).unwrap_or(1600);
let hojd: u32 = arg(2).and_then(|t| t.parse().ok()).unwrap_or(1000);
let framat: u32 = arg(3).and_then(|t| t.parse().ok()).unwrap_or(0);
need_file("ut/spelet.html")?;
let mut m = webblasare::Flik::oppna("ut/spelet.html", bredd, hojd).map_err(Error::msg)?;
std::thread::sleep(std::time::Duration::from_millis(1500));
m.skarmbild("/tmp/sida-meny.png").map_err(Error::msg)?;
// samma flik: klicka på boken i menyn (en ny flik gav skärmbilden från den första)
let mut f = m;
let valj = format!("#meny button[data-bok='{bok}']");
let oppna: js::Tokens = quote! { (function () { document.querySelector($(quoted(valj.as_str()))).click(); return 1; })() };
f.varde(&js_text(&oppna)?).map_err(Error::msg)?;
let laddad: js::Tokens = quote! { document.getElementById("status").textContent.indexOf("takt") >= 0 && document.getElementById("meny").style.display == "none" };
check!(f.vanta(&js_text(&laddad)?, 40.0).map_err(Error::msg)?, "boken laddades inte");
std::thread::sleep(std::time::Duration::from_millis(2500));
let enter: js::Tokens = quote! { (function () { window.dispatchEvent(new KeyboardEvent("keydown", { code: "Enter", key: "Enter", bubbles: true })); return 1; })() };
for _ in 0..framat { f.varde(&js_text(&enter)?).map_err(Error::msg)?; std::thread::sleep(std::time::Duration::from_millis(900)); }
if framat > 0 { std::thread::sleep(std::time::Duration::from_millis(2000)); }
f.skarmbild("/tmp/sida-spel.png").map_err(Error::msg)?;
let mer: js::Tokens = quote! { (function () { document.getElementById("mer").click(); return 1; })() };
f.varde(&js_text(&mer)?).map_err(Error::msg)?;
std::thread::sleep(std::time::Duration::from_millis(300));
f.skarmbild("/tmp/sida-mer.png").map_err(Error::msg)?;
println!("skärmbilder: /tmp/sida-meny.png, /tmp/sida-spel.png, /tmp/sida-mer.png ({bredd}×{hojd})");
