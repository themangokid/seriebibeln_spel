#!/usr/bin/env rx
//! gen: pack: live-redigerare i en enda HTML-fil — target/…/serieverk.wasm + exempel/platser.txt → ut/redigerare.html (wasm base64 + genererad laddare)
//! use: html css js
// Gränssnittet mot wasm (samma namn som #[no_mangle] i src/wasm.rs). Kontrolleras i självtestet nedan.
const ALLOC: &str = "alloc";
const RITA: &str = "rita";
const FRIGOR: &str = "frigor";

let wasm = read_bytes("target/wasm32-unknown-unknown/wasm/serieverk.wasm")?;
let woff2 = read_bytes("lib/comic-neue-700.woff2")?;
let demo = read("exempel/platser.txt")?;
fn b64(d: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len() * 4 / 3 + 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { s.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); }
    }
    s
}

let stil = css(r#"
$bg: #3b332e; $papper: #fbf7f0; $text: #26201c; $accent: #d93a3a;
@font-face { font-family: 'Comic Neue'; font-weight: 700; src: url(data:font/woff2;base64,WOFF2) format('woff2'); }
* { box-sizing: border-box; }
body { margin: 0; background: $bg; color: $papper; font-family: 'Comic Neue', system-ui, sans-serif; height: 100vh; display: grid; grid-template-columns: minmax(320px, 34%) 1fr; }
aside { display: flex; flex-direction: column; padding: 14px; gap: 10px; border-right: 2px solid #000; min-height: 0;
  h1 { margin: 0; font-size: 26px; }
  p { margin: 0; font-size: 14px; opacity: .8; }
  textarea { flex: 1; width: 100%; resize: none; background: $papper; color: $text; border: 3px solid #000; border-radius: 8px; padding: 10px; font: 15px/1.45 ui-monospace, Menlo, monospace; }
  #varningar { font-size: 13px; color: #fbe58c; white-space: pre-wrap; max-height: 9em; overflow: auto; }
  #status { font-size: 13px; opacity: .85; }
  button { font: inherit; font-weight: 700; background: $accent; color: #fff; border: 3px solid #000; border-radius: 8px; padding: 6px 12px; cursor: pointer; }
}
main { overflow: auto; padding: 24px; display: flex; flex-direction: column; align-items: center; gap: 24px;
  svg { width: min(100%, 760px); height: auto; aspect-ratio: 1000 / 1414; flex-shrink: 0; box-shadow: 0 6px 24px rgba(0,0,0,.45); border-radius: 3px; background: #fff; }
}
@media (max-width: 800px) { body { grid-template-columns: 1fr; grid-template-rows: 45vh 1fr; height: auto; } }
"#.replace("WOFF2", &b64(&woff2)).as_str())?;

let laddare: js::Tokens = quote! {
    const el = function (id) { return document.getElementById(id); };
    const data = atob(el("wasm").textContent.trim());
    const bytes = new Uint8Array(data.length);
    for (let i = 0; i < data.length; i++) { bytes[i] = data.charCodeAt(i); }
    const enc = new TextEncoder();
    const dec = new TextDecoder();
    const SEP = String.fromCharCode(1);
    let ex = null;
    let senaste = "";
    function rita() {
        const b = enc.encode(el("manus").value);
        const t0 = performance.now();
        const p = ex.$(ALLOC)(b.length);
        new Uint8Array(ex.memory.buffer, p, b.length).set(b);
        const r = ex.$(RITA)(p, b.length);
        const len = new DataView(ex.memory.buffer).getUint32(r, true);
        const svar = dec.decode(new Uint8Array(ex.memory.buffer, r + 4, len));
        ex.$(FRIGOR)(p, b.length);
        const delar = svar.split(SEP);
        senaste = delar[0];
        el("ut").innerHTML = delar[0];
        el("varningar").textContent = delar[1];
        const n = el("ut").querySelectorAll("svg").length;
        el("status").textContent = n + " sidor ritade på " + (performance.now() - t0).toFixed(1) + " ms (WebAssembly)";
        return n;
    }
    let timer = 0;
    WebAssembly.instantiate(bytes, {}).then(function (m) {
        ex = m.instance.exports;
        el("manus").addEventListener("input", function () { clearTimeout(timer); timer = setTimeout(rita, 120); });
        el("ladda").addEventListener("click", function () {
            const html = "<!DOCTYPE html><meta charset=\"utf-8\"><body style=\"background:#3b332e;display:flex;flex-direction:column;align-items:center;gap:24px\">" + senaste + "</body>";
            const a = document.createElement("a");
            a.href = URL.createObjectURL(new Blob([html], { type: "text/html" }));
            a.download = "serie.html";
            a.click();
        });
        const n = rita();
        if (location.search.indexOf("selftest") >= 0) {
            // självtest: ritar, ändrar manus, ritar igen och kontrollerar resultatet
            const ok1 = n >= 1 && el("ut").querySelector("use") !== null;
            el("manus").value = "ruta: rymd\nraket\nalien: Hej!";
            const n2 = rita();
            const ok2 = n2 == 1 && el("ut").textContent.indexOf("Hej!") >= 0;
            el("status").textContent = (ok1 && ok2) ? "PASS" : ("FAIL " + ok1 + " " + ok2);
        }
    });
};

let sida = html! {
    (DOCTYPE)
    html lang="sv" {
        head { meta charset="utf-8"; meta name="viewport" content="width=device-width,initial-scale=1"; title { "serieverk – redigerare" } style { (PreEscaped(stil)) } }
        body {
            aside {
                h1 { "serieverk" }
                p { "Skriv manus – serien ritas om direkt i webbläsaren (Rust → WebAssembly)." }
                textarea id="manus" spellcheck="false" { (demo) }
                div id="varningar" {}
                div { button id="ladda" { "Ladda ner HTML" } " " span id="status" { "laddar…" } }
            }
            main id="ut" {}
            script id="wasm" type="application/octet-stream" { (b64(&wasm)) }
            (script(&laddare)?)
        }
    }
};
let fil = "ut/redigerare.html";
write(fil, sida.into_string())?;
println!("{fil}: {:.1} MB (wasm {:.2} MB)", std::fs::metadata(fil)?.len() as f64 / 1e6, wasm.len() as f64 / 1e6);
// bevis: sidan startar utan fel, självtestet går igenom i en riktig webbläsare
let fel = page_errors(&format!("{fil}?selftest"))?;
check!(fel.is_empty(), "JS-fel: {fel:?}");
let dom = rendered_dom(&format!("{fil}?selftest"))?;
check!(dom.contains(">PASS<"), "självtestet gick inte igenom");
screenshot_state(fil, "ut/redigerare.png", 1400, 900)?;
