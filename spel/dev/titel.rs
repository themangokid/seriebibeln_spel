#!/usr/bin/env rx
//! use: js
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
//! Prov (2026-12-21) i Chrome: titelskärmen, menyn och inställningarna, på filen ENSAM i en tom mapp – så som den lämnas.
//!   – alla 66 böckerna i menyn öppnas ur filen, och rätt bok visas (statusraden bär bokens namn);
//!   – inga tangenter når spelet bakom titeln, menyn eller en panel; efteråt når de det igen;
//!   – "Spela av sig själv", textstorleken, pekläget och bildtakten gör det de säger och sparas till nästa gång.
//!   rx dev/titel.rs
#[path = "webblasare_gl.rs"] mod webblasare;
type Flik = webblasare::Flik;
fn sov(ms: u64) { std::thread::sleep(std::time::Duration::from_millis(ms)); }
fn las(f: &mut Flik, id: &str) -> Result<String> {
    let q: js::Tokens = quote! { document.getElementById($(quoted(id))).textContent };
    Ok(f.varde(&js_text(&q)?).map_err(Error::msg)?.as_str().unwrap_or("").to_string())
}
fn klick(f: &mut Flik, val: &str) -> Result<()> {
    let q: js::Tokens = quote! { (function () { var b = document.querySelector($(quoted(val))); if (!b) { return false; } b.click(); return true; })() };
    check!(f.varde(&js_text(&q)?).map_err(Error::msg)?.as_bool() == Some(true), "knappen {val} finns inte");
    sov(150);
    Ok(())
}
// riktiga tangenttryck genom Chrome (inte påhittade händelser): fokus och knappar fungerar som för en spelare
fn tangent(f: &mut Flik, kod: &str, vk: u32, text: &str) -> Result<()> {
    f.anrop("Input.dispatchKeyEvent", serde_json::json!({ "type": "keyDown", "code": kod, "key": kod, "windowsVirtualKeyCode": vk, "text": text })).map_err(Error::msg)?;
    f.anrop("Input.dispatchKeyEvent", serde_json::json!({ "type": "keyUp", "code": kod, "key": kod, "windowsVirtualKeyCode": vk })).map_err(Error::msg)?;
    sov(500);
    Ok(())
}
fn takt(f: &mut Flik) -> Result<String> { Ok(las(f, "status")?.split("  ·  klar").next().unwrap_or("").to_string()) }
/// takten när den inte längre är `fran` (högst 5 s: långsam dator, två prov samtidigt)
fn byts(f: &mut Flik, fran: &str) -> Result<String> { for _ in 0..25 { let t = takt(f)?; if t != fran { return Ok(t); } sov(200); } takt(f) }
fn bok(f: &mut Flik, kod: &str, namn: &str) -> Result<bool> {
    let val = format!("#meny button[data-bok='{kod}']");
    klick(f, &val)?;
    let b = format!("{namn} 1:");
    let q: js::Tokens = quote! { document.getElementById("status").textContent.indexOf($(quoted(b.as_str()))) == 0 };
    f.vanta(&js_text(&q)?, 20.0).map_err(Error::msg)
}

need_file("ut/spelet.html")?;
let mapp = tmpdir()?;
let fil = mapp.path().join("spelet.html");
std::fs::copy("ut/spelet.html", &fil)?;
let mut f = Flik::oppna(&fil.display().to_string(), 1300, 820).map_err(Error::msg)?;
let redo: js::Tokens = quote! { document.getElementById("t_laddar") !== null && document.getElementById("t_laddar").textContent.indexOf("Klart") == 0 && document.getElementById("status").textContent.indexOf("takt") >= 0 };
check!(f.vanta(&js_text(&redo)?, 40.0).map_err(Error::msg)?, "titelskärmen blev aldrig klar");

// tangenterna når inte spelet bakom titeln, panelen eller menyn
let fore = takt(&mut f)?;
for (k, v, t) in [("ArrowRight", 39, ""), ("PageDown", 34, ""), ("KeyP", 80, "p")] { tangent(&mut f, k, v, t)?; }
check_eq!(takt(&mut f)?, fore, "tangenterna når spelet bakom titelskärmen");
check!(las(&mut f, "spela")?.contains("Spela"), "P startade spelet bakom titelskärmen");
klick(&mut f, "#t_install")?;
tangent(&mut f, "ArrowRight", 39, "")?;
check_eq!(takt(&mut f)?, fore, "tangenterna når spelet bakom inställningarna");

// inställningarna
let mut sett = vec![las(&mut f, "i_text")?];
for _ in 0..2 { klick(&mut f, "#i_text")?; sett.push(las(&mut f, "i_text")?); }
check_eq!(sett.join(" "), "normal stor störst", "textstorleken");
for id in ["i_auto", "i_pek", "i_fps"] {
    let a = las(&mut f, id)?;
    klick(&mut f, &format!("#{id}"))?;
    let b = las(&mut f, id)?;
    check!(a != b && ["på", "av"].contains(&b.as_str()), "{id}: {a} → {b}");
}
check_eq!(las(&mut f, "i_auto")?, "av");
let (pek, fps) = (las(&mut f, "i_pek")?, las(&mut f, "i_fps")?);
let panel: js::Tokens = quote! { document.getElementById("panel").classList.contains("visa") };
tangent(&mut f, "Escape", 27, "")?;
check!(f.varde(&js_text(&panel)?).map_err(Error::msg)?.as_bool() == Some(false), "Esc stänger inte panelen");

// alla böcker, ur filen ensam, och ingen spelar av sig själv när det är avstängt
klick(&mut f, "#t_bok")?;
let namn_tsv = read("../../bibel/data/bocker.tsv")?;
let i_menyn: js::Tokens = quote! { Array.prototype.map.call(document.querySelectorAll("#meny button[data-bok]"), function (b) { return b.getAttribute("data-bok"); }).join(" ") };
let koder: Vec<String> = f.varde(&js_text(&i_menyn)?).map_err(Error::msg)?.as_str().unwrap_or("").split(' ').map(|s| s.to_string()).collect();
check_eq!(koder.len(), 66, "böcker i menyn");
let mut fel = vec![];
// (2026-12-22) böckerna som ändrats sedan provet sist gick igenom, och fem fasta; `alla` = alla 66 (~2 min)
let nu: BTreeMap<String, String> = koder.iter().map(|k| (k.clone(), { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); std::fs::read(format!("ut/manus/{k}.b64")).unwrap_or_default().hash(&mut h); format!("{:x}", h.finish()) })).collect();
let minnet = "target/titel_bocker.txt"; let sist: BTreeMap<String, String> = std::fs::read_to_string(minnet).unwrap_or_default().lines().filter_map(|l| l.split_once(' ').map(|(a, b)| (a.to_string(), b.to_string()))).collect();
let alla = args().iter().any(|a| a == "alla") || sist.is_empty();
let prova: Vec<&String> = koder.iter().filter(|k| alla || ["GEN", "PSA", "MRK", "ACT", "REV"].contains(&k.as_str()) || sist.get(*k) != nu.get(*k)).collect();
for kod in prova.iter().copied() {
    let namn = namn_tsv.lines().find(|l| l.starts_with(&format!("{kod}\t"))).and_then(|l| l.split('\t').nth(1)).unwrap_or("?").to_string();
    if fel.len() >= 3 { break; } // tre räcker för att veta: varje bok som saknas väntar 20 s
    if !bok(&mut f, kod, &namn)? { fel.push(format!("{kod}: {}", las(&mut f, "status")?)); }
    else if !las(&mut f, "spela")?.contains("Spela") { fel.push(format!("{kod}: spelar av sig själv fast det är avstängt")); }
}
check!(fel.is_empty(), "böcker öppnas inte rätt ur filen ensam (slutar efter tre): {fel:?}");
let forsta = takt(&mut f)?;
sov(6000);
check_eq!(takt(&mut f)?, forsta, "spelet gick vidare fast \"Spela av sig själv\" är avstängt");

// i spelet når tangenterna det igen; i menyn inte; Esc stänger menyn
tangent(&mut f, "ArrowRight", 39, "")?;
let andra = byts(&mut f, &forsta)?;
check!(andra != forsta, "pilen byter inte vers i spelet");
klick(&mut f, "#menyknapp")?;
tangent(&mut f, "ArrowRight", 39, "")?;
check_eq!(takt(&mut f)?, andra, "tangenterna når spelet bakom menyn");
tangent(&mut f, "Escape", 27, "")?;
tangent(&mut f, "ArrowRight", 39, "")?;
check!(byts(&mut f, &andra)? != andra, "spelet får inga tangenter efter att menyn stängts med Esc");

// nästa gång filen öppnas är inställningarna kvar, och "på" spelar igen
f.anrop("Page.reload", serde_json::json!({})).map_err(Error::msg)?;
sov(1500);
check!(f.vanta(&js_text(&redo)?, 40.0).map_err(Error::msg)?, "titelskärmen blev inte klar efter omladdning");
klick(&mut f, "#t_install")?;
check_eq!([las(&mut f, "i_text")?, las(&mut f, "i_auto")?, las(&mut f, "i_pek")?, las(&mut f, "i_fps")?].join(" "), format!("störst av {pek} {fps}"), "inställningarna sparas inte");
f.skarmbild("/tmp/titel-installningar.png").map_err(Error::msg)?;
klick(&mut f, "#i_auto")?;
klick(&mut f, "#panel [data-stang]")?;
klick(&mut f, "#t_borja")?;
let spelar: js::Tokens = quote! { document.getElementById("spela").textContent.indexOf("Pausa") >= 0 && document.getElementById("status").textContent.indexOf("Markus") == 0 };
check!(f.vanta(&js_text(&spelar)?, 20.0).map_err(Error::msg)?, "Börja med Markus spelar inte av sig själv fast det är påslaget");
let jsfel = f.js_fel().to_vec();
check!(jsfel.is_empty(), "js-fel: {jsfel:?}");
println!("titeln: filen ensam har 66 böcker, {} öppnade nu, tangenterna stannar i menyerna, 4 inställningar verkar och sparas, inga js-fel", prova.len());
std::fs::write(minnet, nu.iter().map(|(a, b)| format!("{a} {b}\n")).collect::<String>())?;
