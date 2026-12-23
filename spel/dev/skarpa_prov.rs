#!/usr/bin/env rx
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
//! prov: skärpan på en låtsad Retina-skärm: `rx dev/skarpa_prov.rs SIDA UT [JS]` – dukens egna bildpunkter, i vanlig vy och inzoomat, som PNG
#[path = "webblasare_gl.rs"] mod webblasare;
use base64::Engine;
let a = args(); let mut f = webblasare::Flik::oppna(&format!("{}?bok=JOL&vers=1:9", a[0]), 1280, 860).map_err(Error::msg)?; let sov = |s: f64| std::thread::sleep(std::time::Duration::from_secs_f64(s));
f.varde("(Object.defineProperty(window, 'devicePixelRatio', { get: function () { return window.tat || 2; }, configurable: true }), 1)").map_err(Error::msg)?;
f.vanta("typeof fxP !== 'undefined' && fxP !== null", 40.0).map_err(Error::msg)?; if a.len() > 2 { f.varde(&a[2]).map_err(Error::msg)?; } sov(7.0); f.varde("(document.getElementById('spela').click(), 1)").map_err(Error::msg)?; sov(1.0);
let mut ta = |f: &mut webblasare::Flik, namn: &str| -> Result<()> { let s = f.varde("(function(){ glRita(); return glDuk.toDataURL('image/png').split(',')[1]; })()").map_err(Error::msg)?; let s = s.to_string(); let s = s.trim_matches('"'); std::fs::write(format!("{}-{namn}.png", a[1]), base64::engine::general_purpose::STANDARD.decode(s)?)?; Ok(()) };
println!("{}", f.varde("glDuk.width + 'x' + glDuk.height + ' samples ' + gl.getParameter(gl.SAMPLES) + ' | ' + ((document.getElementById('i_skarpa_matt') || {}).textContent || '')").map_err(Error::msg)?);
ta(&mut f, "0")?; f.varde("(glEx.zooma(0.35), 1)").map_err(Error::msg)?; sov(3.0); ta(&mut f, "1")?;
// webbläsarens zoom: tätheten ändras mitt i spelet
f.varde("(window.tat = 2.3, 1)").map_err(Error::msg)?; sov(2.0); println!("täthet 2,3: {}", f.varde("glDuk.width + ' av ' + Math.round(glDuk.getBoundingClientRect().width * 2.3)").map_err(Error::msg)?); println!("fel {:?}", f.js_fel());
