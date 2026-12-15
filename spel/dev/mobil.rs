#!/usr/bin/env rx
//! use: js
//! Prov: spelet på en telefon (2026-12-15). Huvudlös Chrome låtsas vara en telefon med pekskärm (Emulation i
//! DevTools-protokollet), och fingrarna är riktiga pekhändelser (Input.dispatchTouchEvent). Kontrollerar:
//!   liggande – pekläget slås på, sidans rader göms, bilden fyller skärmen, raden överst syns;
//!   joysticken – åt höger ger "höger", ut mot kanten även "spring", uppåt "fram", släppt ingenting;
//!   knapparna – hoppa hålls in som en tangent; ett tryck i bilden ger "använd"; två fingrar (nyp) ger inga fel;
//!   stående – uppmaningen att vrida syns, "Spela stående ändå" tar bort den;
//!   inga JavaScript-fel. Skärmbilder: /tmp/mobil-liggande.png, /tmp/mobil-staende.png.
//! `rx dev/mobil.rs [bana N]` (förval: bana 3) – efter `rx dev/spela.rs` eller hela kedjan
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
#[path = "webblasare_gl.rs"] mod webblasare;
#[path = "../design/kontroller.rs"] mod kontroller;
use serde_json::json;
need_file("ut/spelet.html")?;
let bana: u32 = if arg(0).as_deref() == Some("bana") { arg(1).and_then(|n| n.parse().ok()).unwrap_or(3) } else { 3 };
let e = |s: String| Error::msg(s);
let (bred, hog) = (844u32, 390u32); // en vanlig telefon liggande (CSS-bildpunkter)
let mut f = webblasare::Flik::oppna("ut/spelet.html", bred, hog).map_err(e)?;
let _ = f.vanta("document.getElementById('pekinfo') && document.getElementById('pekinfo').textContent.length > 0", 20.0);
let dator = f.varde("[document.body.classList.contains('pek') ? 1 : 0, document.getElementById('pekinfo').textContent, document.querySelector('#meny .styr').textContent]").map_err(e)?;
println!("datorn: {dator}");
check_eq!(dator[0].as_i64(), Some(0), "pekläget är på på en dator utan pekskärm");
check!(dator[2].as_str().unwrap_or("").contains("Version: "), "versionen syns inte i menyn");
let telefon = |f: &mut webblasare::Flik, w: u32, h: u32| -> Result<()> {
    f.anrop("Emulation.setDeviceMetricsOverride", json!({ "width": w, "height": h, "deviceScaleFactor": 2, "mobile": true, "screenOrientation": if w > h { json!({ "type": "landscapePrimary", "angle": 90 }) } else { json!({ "type": "portraitPrimary", "angle": 0 }) } })).map_err(|s| Error::msg(s))?;
    f.anrop("Emulation.setTouchEmulationEnabled", json!({ "enabled": true, "maxTouchPoints": 5 })).map_err(|s| Error::msg(s))?;
    f.anrop("Emulation.setUserAgentOverride", json!({ "userAgent": "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1" })).map_err(|s| Error::msg(s))?;
    Ok(())
};
telefon(&mut f, bred, hog)?;
f.anrop("Page.reload", json!({})).map_err(e)?;
let klar: js::Tokens = quote! { typeof window.pekprov === "function" && document.getElementById("status").textContent.indexOf("Laddar") < 0 };
check!(f.vanta(&js_text(&klar)?, 40.0).map_err(e)?, "sidan laddades inte");
let klick: js::Tokens = quote! { (function () { var b = document.querySelector($(quoted(format!("#meny button[data-bana=\"{bana}\"]")))); if (b) { b.click(); return 1; } return 0; })() };
check_eq!(f.varde(&js_text(&klick)?).map_err(e)?.as_i64(), Some(1));
std::thread::sleep(std::time::Duration::from_millis(2500));
let varde = |f: &mut webblasare::Flik, t: js::Tokens| -> Result<serde_json::Value> { f.varde(&js_text(&t)?).map_err(|s| Error::msg(s)) };
let finger = |f: &mut webblasare::Flik, typ: &str, pkt: &[(f64, f64, u32)]| -> Result<()> {
    let p: Vec<serde_json::Value> = pkt.iter().map(|(x, y, id)| json!({ "x": x, "y": y, "id": id, "radiusX": 6, "radiusY": 6, "force": 1 })).collect();
    // tiden när fingret rör sig (som en riktig telefon stämplar den), inte när Chrome hinner köa händelsen
    let nu = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0);
    f.anrop("Input.dispatchTouchEvent", json!({ "type": typ, "touchPoints": p, "timestamp": nu })).map_err(|s| Error::msg(s))?;
    std::thread::sleep(std::time::Duration::from_millis(60)); Ok(())
};
// vänta (högst 2 s) tills bitarna uppfyller villkoret – pekrörelser levereras en gång per bildruta, och bildrutorna är
// långsamma med WebGL i mjukvara; sedan läses de
let vanta = |f: &mut webblasare::Flik, har: u32, inte: u32| -> Result<u32> { let _ = f.vanta(&format!("(window.pekprov() & {har}) == {har} && (window.pekprov() & {inte}) == 0"), 2.0); Ok(f.varde("window.pekprov()").map_err(|s| Error::msg(s))?.as_u64().unwrap_or(9999) as u32) };

// ---- liggande ----
// inget finger än: pekläget ska redan vara på (2026-12-15: "den verkar inte registrera att det är mobil")
let info = f.varde("document.getElementById('pekinfo').textContent").map_err(e)?; println!("telefonen: {info}");
let lage = varde(&mut f, quote! { (function () { var r = document.getElementById("film").getBoundingClientRect(); return [document.body.classList.contains("pek") ? 1 : 0, getComputedStyle(document.querySelector("header")).display, Math.round(r.width), Math.round(r.height), getComputedStyle(document.getElementById("pekrad")).display, getComputedStyle(document.getElementById("vrid")).display, document.querySelectorAll(".pekknapp").length]; })() })?;
println!("liggande: {lage}");
check_eq!(lage[0].as_i64(), Some(1), "pekläget slogs inte på");
check_eq!(lage[1].as_str(), Some("none"), "huvudraden syns i liggande");
check!(lage[2].as_i64() == Some(bred as i64) && lage[3].as_i64() == Some(hog as i64), "bilden fyller inte skärmen: {lage}");
check_eq!(lage[4].as_str(), Some("flex"), "raden överst syns inte");
check_eq!(lage[5].as_str(), Some("none"), "vrid-uppmaningen syns i liggande");
// 2026-12-15 (hans skärmbild): statusraden låg över spelets versruta, raden överst täckte den, mätaren låg under duken
let plats = varde(&mut f, quote! { (function () { var r = document.getElementById("rad").getBoundingClientRect(); var p = document.getElementById("pekrad").getBoundingClientRect(); var fp = document.getElementById("fps"); var m = fp.getBoundingClientRect(); var duk = document.querySelector("canvas"); var over = !duk ? "ingen duk" : (parseInt(getComputedStyle(fp).zIndex) > parseInt(getComputedStyle(duk).zIndex) ? "fps" : "duken"); return [Math.round(r.top), Math.round(p.width), over]; })() })?;
println!("statusraden överst vid {}, raden överst {} bred, ovanpå mätaren: {}", plats[0], plats[1], plats[2]);
check!(plats[0].as_i64().unwrap_or(0) > (hog / 2) as i64, "statusraden ligger i övre halvan – över spelets versruta");
check!(plats[1].as_i64().unwrap_or(9999) <= (bred as f64 * 0.45) as i64, "raden överst är för bred (täcker versrutan)");
check!(plats[2].as_str() == Some("fps"), "mätaren ligger under WebGL-duken ({})", plats[2]);
let knappar = kontroller::HANDLINGAR.iter().filter(|h| !h.pek.is_empty()).count() as i64;
check_eq!(lage[6].as_i64(), Some(knappar), "en knapp per handling i tabellen");

// joysticken (vänstra delen av skärmen, där tummen landar)
let (sx, sy) = (130.0, 300.0);
finger(&mut f, "touchStart", &[(sx, sy, 1)])?;
finger(&mut f, "touchMove", &[(sx + 40.0, sy, 1)])?;
let b = vanta(&mut f, kontroller::HOGER, kontroller::SPRINGA)?; println!("joystick höger: {b}");
check!(b & kontroller::HOGER != 0 && b & kontroller::SPRINGA == 0, "joysticken åt höger ger inte höger (bitar {b})");
finger(&mut f, "touchMove", &[(sx + 80.0, sy, 1)])?;
let b = vanta(&mut f, kontroller::HOGER | kontroller::SPRINGA, 0)?; println!("joystick höger, ute vid kanten: {b}");
check!(b & kontroller::HOGER != 0 && b & kontroller::SPRINGA != 0, "ut mot kanten ger inte spring (bitar {b})");
finger(&mut f, "touchMove", &[(sx, sy - 45.0, 1)])?;
let b = vanta(&mut f, kontroller::FRAM, kontroller::HOGER)?; println!("joystick upp: {b}");
check!(b & kontroller::FRAM != 0 && b & kontroller::HOGER == 0, "joysticken uppåt ger inte fram (bitar {b})");
finger(&mut f, "touchMove", &[(sx + 40.0, sy, 1)])?;
f.skarmbild("/tmp/mobil-liggande.png").map_err(e)?;
finger(&mut f, "touchEnd", &[])?;
check_eq!(vanta(&mut f, 0, 0xffff)?, 0, "joysticken släppt ger ändå handlingar");

// knappen "hoppa": hålls in som en tangent – med joysticken samtidigt (två fingrar)
let hopp = varde(&mut f, quote! { (function () { var b = document.querySelector($(quoted(format!(".pekknapp[data-bit=\"{}\"]", kontroller::HOPPA)))); var r = b.getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })() })?;
let (hx, hy) = (hopp[0].as_f64().unwrap_or(0.0), hopp[1].as_f64().unwrap_or(0.0));
finger(&mut f, "touchStart", &[(sx, sy, 1)])?;
finger(&mut f, "touchMove", &[(sx + 40.0, sy, 1)])?;
finger(&mut f, "touchStart", &[(sx + 40.0, sy, 1), (hx, hy, 2)])?;
let b = vanta(&mut f, kontroller::HOPPA | kontroller::HOGER, 0)?; println!("joystick + hoppa: {b}");
check!(b & kontroller::HOPPA != 0 && b & kontroller::HOGER != 0, "hoppa samtidigt med joysticken fungerar inte (bitar {b})");
finger(&mut f, "touchEnd", &[(hx, hy, 2)])?; // touchEnd: fingrarna som släpps
let b = vanta(&mut f, kontroller::HOGER, kontroller::HOPPA)?; check!(b & kontroller::HOPPA == 0 && b & kontroller::HOGER != 0, "hoppa släpps inte (bitar {b})");
finger(&mut f, "touchEnd", &[(sx + 40.0, sy, 1)])?;
check_eq!(vanta(&mut f, 0, 0xffff)?, 0);

// ett kort tryck i bilden: använd
let fore = f.varde("window.pekanvand()").map_err(e)?.as_i64().unwrap_or(-1);
finger(&mut f, "touchStart", &[(560.0, 160.0, 3)])?;
finger(&mut f, "touchEnd", &[(560.0, 160.0, 3)])?;
let _ = f.vanta(&format!("window.pekanvand() > {fore}"), 2.0);
let efter = f.varde("window.pekanvand()").map_err(e)?.as_i64().unwrap_or(-1); println!("tryck i bilden: använd {fore} → {efter}");
check_eq!(efter, fore + 1, "ett tryck i bilden ger inte använd");
check_eq!(vanta(&mut f, 0, kontroller::ANVAND)? & kontroller::ANVAND, 0, "använd släpps inte efter trycket");
// två fingrar: nyp och dra (zoom och kamera) – inga fel
finger(&mut f, "touchStart", &[(500.0, 200.0, 4), (600.0, 200.0, 5)])?;
for i in 1..6 { let d = i as f64 * 15.0; finger(&mut f, "touchMove", &[(500.0 - d, 200.0 + d * 0.3, 4), (600.0 + d, 200.0 + d * 0.3, 5)])?; }
finger(&mut f, "touchEnd", &[])?;

// ---- stående ----
telefon(&mut f, hog, bred)?;
std::thread::sleep(std::time::Duration::from_millis(600));
let st = varde(&mut f, quote! { getComputedStyle(document.getElementById("vrid")).display })?;
println!("stående: vrid-uppmaningen {st}");
check_eq!(st.as_str(), Some("flex"), "vrid-uppmaningen syns inte i stående");
varde(&mut f, quote! { (function () { document.getElementById("staende").click(); return 1; })() })?;
std::thread::sleep(std::time::Duration::from_millis(400));
let st = varde(&mut f, quote! { [getComputedStyle(document.getElementById("vrid")).display, getComputedStyle(document.getElementById("pek")).display] })?;
println!("stående ändå: {st}");
check_eq!(st[0].as_str(), Some("none"), "\"Spela stående ändå\" tar inte bort uppmaningen");
check_eq!(st[1].as_str(), Some("block"), "pekkontrollerna syns inte i stående");
f.skarmbild("/tmp/mobil-staende.png").map_err(e)?;
// knappen Pekläge: av, och valet står kvar efter omladdning; ?pek=1 tvingar på
telefon(&mut f, bred, hog)?;
varde(&mut f, quote! { (function () { document.getElementById("peklage").click(); return 1; })() })?;
check_eq!(varde(&mut f, quote! { document.body.classList.contains("pek") ? 1 : 0 })?.as_i64(), Some(0), "knappen Pekläge slår inte av");
f.anrop("Page.reload", json!({})).map_err(e)?;
let _ = f.vanta("document.getElementById('pekinfo') && document.getElementById('pekinfo').textContent.length > 0", 20.0);
let kvar = varde(&mut f, quote! { [document.body.classList.contains("pek") ? 1 : 0, document.getElementById("pekinfo").textContent] })?;
println!("efter knappen och omladdning: {kvar}");
check_eq!(kvar[0].as_i64(), Some(0), "valet med knappen sparas inte");
f.anrop("Page.navigate", json!({ "url": format!("file://{}?pek=1", std::fs::canonicalize("ut/spelet.html")?.display()) })).map_err(e)?;
let _ = f.vanta("document.getElementById('pekinfo') && document.getElementById('pekinfo').textContent.length > 0", 20.0);
check_eq!(varde(&mut f, quote! { document.body.classList.contains("pek") ? 1 : 0 })?.as_i64(), Some(1), "?pek=1 slår inte på pekläget");
varde(&mut f, quote! { (function () { try { localStorage.removeItem("pek"); } catch (x) {} return 1; })() })?;
// spelet kan inte starta (en äldre webbläsare utan DecompressionStream): pekläget ska ändå vara på och felet synas
f.anrop("Page.enable", json!({})).map_err(e)?;
f.anrop("Page.addScriptToEvaluateOnNewDocument", json!({ "source": "Object.defineProperty(window, 'DecompressionStream', { value: undefined, configurable: true });" })).map_err(e)?;
f.anrop("Page.reload", json!({})).map_err(e)?;
let _ = f.vanta("document.getElementById('status') && document.getElementById('status').textContent.indexOf('Fel') >= 0", 20.0);
let trasig = varde(&mut f, quote! { [document.body.classList.contains("pek") ? 1 : 0, document.getElementById("status").textContent] })?;
println!("spelet startar inte: {trasig}");
check_eq!(trasig[0].as_i64(), Some(1), "pekläget beror på att spelet startat");
check!(trasig[1].as_str().unwrap_or("").starts_with("Fel: "), "felet syns inte (står: {})", trasig[1]);
let fel_nu: Vec<String> = f.js_fel().iter().filter(|x| !x.contains("DecompressionStream")).cloned().collect();
for x in &fel_nu { println!("JS-fel: {x}"); }
check!(fel_nu.is_empty(), "JavaScript-fel på telefonen");
checks_done();
std::process::exit(0);
for fel in f.js_fel() { println!("JS-fel: {fel}"); }
check!(f.js_fel().is_empty(), "JavaScript-fel på telefonen");
checks_done();
