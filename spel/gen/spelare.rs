#!/usr/bin/env rx
//! gen: pack: spelaren i en HTML-fil – spel (Rust → WebAssembly) + genererad laddare + sida → ut/spelet.html
//! use: html css js
---
[dependencies]
flate2 = "1"
---
// Bygger spelet för wasm32, bäddar in det (base64) och genererar laddaren (genco) och sidan (maud, grass).
// Laddaren anropar ett litet C-gränssnitt: init, tick, nasta, forra, spela, valj, defs, info, serie, kapitel,
// kapitel_antal, kapitel_nu, zooma, text_ptr/len.
let (c, _, e) = sh_full("RUSTC_BOOTSTRAP=1 cargo build --profile wasm --target wasm32-unknown-unknown --lib -Zbuild-std=std,panic_abort -q")?;
check!(c == 0, "wasm-bygget misslyckades:\n{e}");
let rå = std::fs::read("target/wasm32-unknown-unknown/wasm/spel.wasm")?;
// gzip (läses upp i webbläsaren med DecompressionStream): mindre fil, samma spel
let wasm = { use std::io::Write; let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best()); e.write_all(&rå)?; e.finish()? };
let b64 = {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(wasm.len() * 4 / 3 + 4);
    for ch in wasm.chunks(3) { let n = (ch[0] as u32) << 16 | (*ch.get(1).unwrap_or(&0) as u32) << 8 | *ch.get(2).unwrap_or(&0) as u32;
        for k in 0..4 { if k <= ch.len() { s.push(T[(n >> (18 - 6 * k) & 63) as usize] as char); } else { s.push('='); } } }
    s
};
let (w, h) = (1280, 720);
let laddare: js::Tokens = quote! {
    var W = $w; var H = $h;
    var bin = atob(document.getElementById("wasm").textContent);
    var bytes = new Uint8Array(bin.length);
    for (var i = 0; i < bin.length; i++) { bytes[i] = bin.charCodeAt(i); }
    var packat = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
    new Response(packat).arrayBuffer().then(function (buf) { return WebAssembly.instantiate(buf, {}); }).then(function (r) {
        var ex = r.instance.exports;
        var dec = new TextDecoder();
        function text() { return dec.decode(new Uint8Array(ex.memory.buffer, ex.text_ptr(), ex.text_len())); }
        ex.init(W, H);
        ex.defs(); document.getElementById("defs").innerHTML = text();
        var scen = document.getElementById("scen");
        var status = document.getElementById("status");
        var valt = document.getElementById("valt");
        var ratt = document.getElementById("rattelser");
        var tangenter = 0; var slapp = 0; var spelar = false;
        var bit = { "KeyW": 1, "KeyA": 2, "KeyS": 4, "KeyD": 8, "KeyJ": 16, "ShiftLeft": 32, "ShiftRight": 32 };
        function knapp(id, f) { document.getElementById(id).addEventListener("click", function (e) { f(); e.target.blur(); }); }
        function spela(pa) { spelar = pa; ex.spela(pa ? 1 : 0); document.getElementById("spela").textContent = pa ? "❚❚ Pausa" : "▶ Spela"; }
        knapp("nasta", function () { ex.nasta(); });
        knapp("forra", function () { ex.forra(); });
        knapp("spela", function () { spela(!spelar); });
        knapp("valj", function () { ex.valj(); });
        var kapval = document.getElementById("kapitel");
        for (var i = 1; i <= ex.kapitel_antal(); i++) { var o = document.createElement("option"); o.value = i; o.textContent = "Kapitel " + i; kapval.appendChild(o); }
        function kap(n) { if (n >= 1 && n <= ex.kapitel_antal()) { status.textContent = "Går till kapitel " + n + " …"; setTimeout(function () { ex.kapitel(n); kapval.value = n; }, 10); } }
        kapval.addEventListener("change", function () { kap(parseInt(kapval.value)); kapval.blur(); });
        knapp("narmare", function () { ex.zooma(0.85); });
        knapp("langre", function () { ex.zooma(1.18); });
        document.getElementById("film").addEventListener("wheel", function (e) { ex.zooma(e.deltaY < 0 ? 0.92 : 1.09); e.preventDefault(); }, { passive: false });
        knapp("serie", function () {
            var o = document.getElementById("serievy");
            o.innerHTML = "<p>Ritar serien …</p>"; o.style.display = "block";
            setTimeout(function () { ex.serie(); o.innerHTML = "<button id=\"stang\">Stäng</button><main>" + text() + "</main>"; document.getElementById("stang").addEventListener("click", function () { o.style.display = "none"; }); }, 30);
        });
        window.addEventListener("keydown", function (e) {
            if (bit[e.code]) { tangenter = tangenter | bit[e.code]; e.preventDefault(); }
            else if (e.code == "Space" || e.code == "ArrowRight") { ex.nasta(); e.preventDefault(); }
            else if (e.code == "ArrowLeft") { ex.forra(); e.preventDefault(); }
            else if (e.code == "KeyP") { spela(!spelar); }
            else if (e.code == "PageDown") { kap(ex.kapitel_nu() + 1); e.preventDefault(); }
            else if (e.code == "PageUp") { kap(ex.kapitel_nu() - 1); e.preventDefault(); }
            else if (e.code == "Tab") { ex.valj(); e.preventDefault(); }
            else if (e.key == "+" || e.code == "NumpadAdd") { ex.zooma(0.85); }
            else if (e.key == "-" || e.code == "NumpadSubtract") { ex.zooma(1.18); }
        });
        window.addEventListener("keyup", function (e) { if (bit[e.code]) { tangenter = tangenter & ~bit[e.code]; if (tangenter == 0) { slapp = 128; } } });
        var forra_t = performance.now(); var n = 0;
        function bild(t) {
            var dt = Math.min(50, t - forra_t); forra_t = t;
            ex.tick(dt, tangenter | slapp); slapp = 0;
            scen.innerHTML = text();
            n = n + 1;
            if (n % 10 == 0) { ex.info(); var d = text().split("\t"); kapval.value = ex.kapitel_nu(); status.textContent = d[0] + "  ·  takt " + d[1] + (d[2] ? "  ·  klar – tryck Nästa" : ""); valt.textContent = d[3]; ratt.textContent = d[4] || ""; }
            requestAnimationFrame(bild);
        }
        requestAnimationFrame(bild);
    });
};
let js = js_text(&laddare)?;
js_check(&js)?;
let stil = css(r#"
$mork: #1d1a17; $ljus: #f6efe0;
body { margin: 0; background: $mork; color: $ljus; font-family: "Comic Neue", system-ui, sans-serif; }
header { display: flex; gap: .5rem; align-items: center; padding: .5rem .8rem; flex-wrap: wrap;
  button { background: #3a332c; color: $ljus; border: 1px solid #6a5a48; border-radius: 6px; padding: .35rem .8rem; font-size: .95rem; cursor: pointer; &:hover { background: #4a4038; } }
  #status { margin-left: auto; opacity: .85; } }
#film { width: 100%; max-width: 1280px; display: block; margin: 0 auto; background: #000; aspect-ratio: 16 / 9; }
footer { max-width: 1280px; margin: .4rem auto; padding: 0 .8rem; font-size: .85rem; opacity: .8; display: grid; grid-template-columns: 1fr 1fr; gap: 1rem;
  pre { white-space: pre-wrap; margin: 0; } }
#serievy { display: none; position: fixed; inset: 0; overflow: auto; background: #111; padding: 1rem;
  main { display: grid; grid-template-columns: repeat(2, 1fr); gap: 8px; }
  figure { margin: 0; background: #fff; color: #222; } svg { width: 100%; height: auto; display: block; }
  figcaption { font-size: .8rem; padding: 2px 6px; } button { margin-bottom: .6rem; } }
"#)?;
let sida = html! {
    (DOCTYPE)
    html lang="sv" {
        head { meta charset="utf-8"; meta name="viewport" content="width=device-width,initial-scale=1"; title { "Markusevangeliet – spelet" } style { (PreEscaped(stil)) } }
        body {
            header {
                select id="kapitel" {}
                button id="forra" { "◀ Föregående" } button id="nasta" { "Nästa ▶" } button id="spela" { "▶ Spela" }
                button id="valj" { "Välj figur (Tab)" } button id="narmare" { "＋ Zooma in" } button id="langre" { "－ Zooma ut" } button id="serie" { "Visa som serie" }
                span id="status" { "Laddar …" }
            }
            svg id="film" xmlns="http://www.w3.org/2000/svg" viewBox=(format!("0 0 {w} {h}")) { defs id="defs" {} g id="scen" {} }
            footer {
                div { "Nästa/mellanslag: nästa takt · ◀: en takt bakåt · P: spela/pausa · Tab: välj figur (Jesus kan inte väljas) · WASD: styr den valda (skift = spring, J = hopp) · +/− eller hjulet: zooma · PgUp/PgDn eller listan: byt kapitel" br; "Vald: " span id="valt" {} }
                div { "Dina flyttar (rättelser som kan läggas på manuset):" pre id="rattelser" {} }
            }
            div id="serievy" {}
            script id="wasm" type="application/octet-stream" { (b64) }
            script { (PreEscaped(js)) }
        }
    }
};
std::fs::create_dir_all("ut")?;
write("ut/spelet.html", &sida.into_string())?;
println!("ut/spelet.html: wasm {} KB ({} KB packat), sida {} KB", rå.len() / 1024, wasm.len() / 1024, std::fs::metadata("ut/spelet.html")?.len() / 1024);
