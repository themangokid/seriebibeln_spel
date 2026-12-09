#!/usr/bin/env rx
//! use: js
//! Spelsidan i en riktig webbläsare: `rx dev/sida.rs [BOK …]` öppnar ut/spelet_svg.html?bok=BOK i huvudlös Chrome,
//! väntar (verklig tid, högst 30 s) tills boken är laddad och spelar – rubriken bär bokens namn och kapitellistan
//! har bokens antal kapitel – och kontrollerar att inga JavaScript-fel kom. Skärmbild: /tmp/spelsida-BOK.png.
//! Utan BOK: GEN, PSA, MRK, REV (början, poesi, den inkompilerade boken, slutet).
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
#[path = "webblasare.rs"] mod webblasare;
let a = args();
let bocker: Vec<String> = if a.is_empty() { ["GEN", "PSA", "MRK", "REV"].iter().map(|s| s.to_string()).collect() } else { a };
need_file("ut/spelet_svg.html")?;
let namn_tsv = read("../../bibel/data/bocker.tsv")?;
let kapitel_i = |bok: &str| -> usize { read(&format!("/tmp/spel_manus/{bok}.txt")).unwrap_or_default().lines().filter_map(|l| l.split_once(':')?.0.parse::<u32>().ok()).max().unwrap_or(0) as usize };
let mut fel = vec![];
for bok in &bocker {
    let namn = namn_tsv.lines().find(|l| l.starts_with(&format!("{bok}\t"))).and_then(|l| l.split('\t').nth(1)).unwrap_or("?").to_string();
    let t = std::time::Instant::now();
    let mut f = webblasare::Flik::oppna(&format!("ut/spelet_svg.html?bok={bok}"), 1300, 820).map_err(|e| Error::msg(e))?;
    let klar: js::Tokens = quote! { document.getElementById("status").textContent.indexOf($(quoted(namn.as_str()))) >= 0 };
    let laddad = f.vanta(&js_text(&klar)?, 30.0).map_err(|e| Error::msg(e))?;
    let antal: js::Tokens = quote! { document.querySelectorAll("#kapitel option").length };
    let status: js::Tokens = quote! { document.getElementById("status").textContent };
    let kap = f.varde(&js_text(&antal)?).map_err(|e| Error::msg(e))?.as_u64().unwrap_or(0) as usize;
    let st = f.varde(&js_text(&status)?).map_err(|e| Error::msg(e))?.as_str().unwrap_or("").to_string();
    std::thread::sleep(std::time::Duration::from_millis(800));
    f.skarmbild(&format!("/tmp/spelsida-{bok}.png")).map_err(|e| Error::msg(e))?;
    let jsfel = f.js_fel().to_vec();
    let ok = laddad && kap == kapitel_i(bok) && jsfel.is_empty();
    println!("{bok:<4} {}  {:.1} s  kapitel {kap}/{}  status: {st}{}", if ok { "ok " } else { "FEL" }, t.elapsed().as_secs_f32(), kapitel_i(bok), if jsfel.is_empty() { String::new() } else { format!("  js-fel: {jsfel:?}") });
    if !ok { fel.push(bok.clone()); }
}
check!(fel.is_empty(), "spelsidan laddar inte: {fel:?}");
