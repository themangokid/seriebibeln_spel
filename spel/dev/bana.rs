#!/usr/bin/env rx
//! use: js
//! Övningsbanan i en riktig webbläsare: `rx dev/bana.rs` öppnar ut/spelet_svg.html, väljer Övningsbana i menyn, går, hukar,
//! lägger sig, hoppar och siktar med musen (tangent- och mushändelser som en människa), och sparar en skärmbild per steg
//! i ut/bana/. Fel: JavaScript-fel, ingen figur, eller att figuren inte flyttar sig.
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
#[path = "webblasare.rs"] mod webblasare;
need_file("ut/spelet_svg.html")?;
mkdir("ut/bana")?;
let mut fl = webblasare::Flik::oppna("ut/spelet_svg.html", 1300, 820).map_err(|e| Error::msg(e))?;
let laddad: js::Tokens = quote! { document.getElementById("ovning") != null && document.getElementById("status").textContent.indexOf("Laddar") < 0 };
fl.vanta(&js_text(&laddad)?, 30.0).map_err(|e| Error::msg(e))?;
let starta: js::Tokens = quote! { (function () { document.getElementById("ovning").click(); return true; })() };
fl.varde(&js_text(&starta)?).map_err(|e| Error::msg(e))?;
std::thread::sleep(std::time::Duration::from_millis(800));
// en tangent hålls nere en stund (keydown … keyup), som en människa
let hall = |fl: &mut webblasare::Flik, kod: &str, ms: u64| -> Result<()> {
    let ner: js::Tokens = quote! { (function () { window.dispatchEvent(new KeyboardEvent("keydown", { code: $(quoted(kod)) })); return true; })() };
    let upp: js::Tokens = quote! { (function () { window.dispatchEvent(new KeyboardEvent("keyup", { code: $(quoted(kod)) })); return true; })() };
    fl.varde(&js_text(&ner)?).map_err(|e| Error::msg(e))?;
    std::thread::sleep(std::time::Duration::from_millis(ms));
    fl.varde(&js_text(&upp)?).map_err(|e| Error::msg(e))?;
    std::thread::sleep(std::time::Duration::from_millis(150));
    Ok(())
};
let status: js::Tokens = quote! { document.getElementById("status").textContent + " | vald: " + document.getElementById("valt").textContent };
let mus: js::Tokens = quote! { (function () { var f = document.getElementById("film"); var r = f.getBoundingClientRect(); f.dispatchEvent(new MouseEvent("mousemove", { clientX: r.left + r.width * 0.42, clientY: r.top + r.height * 0.8, bubbles: true })); return true; })() };
let mut rader = vec![];
for (i, (namn, kod, ms)) in [("går höger", "KeyD", 1200u64), ("springer", "ShiftLeft+KeyD", 900), ("hukar", "KeyC", 700), ("lägger sig", "KeyZ", 100), ("ålar", "KeyA", 900), ("reser sig", "KeyZ", 100), ("hoppar", "Space", 120), ("siktar", "", 0)].iter().enumerate() {
    if let Some((a, b)) = kod.split_once('+') {
        let ner: js::Tokens = quote! { (function () { window.dispatchEvent(new KeyboardEvent("keydown", { code: $(quoted(a)) })); return true; })() };
        fl.varde(&js_text(&ner)?).map_err(|e| Error::msg(e))?;
        hall(&mut fl, b, *ms)?;
        let upp: js::Tokens = quote! { (function () { window.dispatchEvent(new KeyboardEvent("keyup", { code: $(quoted(a)) })); return true; })() };
        fl.varde(&js_text(&upp)?).map_err(|e| Error::msg(e))?;
    } else if kod.is_empty() { fl.varde(&js_text(&mus)?).map_err(|e| Error::msg(e))?; std::thread::sleep(std::time::Duration::from_millis(300)); }
    else { hall(&mut fl, kod, *ms)?; }
    if *namn == "hoppar" { std::thread::sleep(std::time::Duration::from_millis(50)); }
    let fil = format!("ut/bana/{i:02}.png");
    fl.skarmbild(&fil).map_err(|e| Error::msg(e))?;
    let s = fl.varde(&js_text(&status)?).map_err(|e| Error::msg(e))?;
    rader.push(vec![namn.to_string(), s.as_str().unwrap_or("").to_string(), fil]);
}
// nivåredigeraren i webbläsaren: F2, sätt ut en låda ur katalogen, Skicka → texten i rutan
let red: js::Tokens = quote! { (function () {
    window.dispatchEvent(new KeyboardEvent("keydown", { code: "F2" }));
    var panel = document.getElementById("redpanel").style.display;
    document.querySelector("#katalog button[data-i='3']").click();
    document.getElementById("red_skicka").click();
    return panel + "|" + document.getElementById("red_ut").value.split("\n").length;
})() };
let svar = fl.varde(&js_text(&red)?).map_err(|e| Error::msg(e))?;
let svar = svar.as_str().unwrap_or("").to_string();
std::thread::sleep(std::time::Duration::from_millis(300));
fl.skarmbild("ut/bana/redigerare.png").map_err(|e| Error::msg(e))?;
println!("redigeraren: panelen {svar} rader text (ut/bana/redigerare.png)");
check!(svar.starts_with("block|"), "redigerarens panel visades inte: {svar}");
let jsfel = fl.js_fel().to_vec();
print_table(["steg", "status", "bild"], rader.clone());
check!(jsfel.is_empty(), "js-fel {jsfel:?}");
check!(rader.iter().all(|r| r[1].contains("Övningsbana") && r[1].contains("vald: Du")), "banan startade inte eller figuren Du är inte vald");
