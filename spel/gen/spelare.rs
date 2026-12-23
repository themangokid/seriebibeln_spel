#!/usr/bin/env rx
//! gen: pack: spelaren i en HTML-fil – spel (Rust → WebAssembly) + genererad laddare + sida → ut/spelet_svg.html (mellanled: gen/spelare_webgl.rs gör spelet, ut/spelet.html)
//! use: html css js
---
[dependencies]
flate2 = "1"
---
// Bygger spelet för wasm32, bäddar in det (base64) och genererar laddaren (genco) och sidan (maud, grass).
// Laddaren anropar ett litet C-gränssnitt: init, tick, nasta, forra, spela, valj, defs, info, serie, kapitel,
// kapitel_antal, kapitel_nu, zooma, text_ptr/len.
#[path = "../design/kontroller.rs"] mod kontroller;
#[path = "../design/katalog.rs"] mod katalog;
#[path = "../design/banor.rs"] mod banor;
#[path = "../design/effekter.rs"] mod effekter;
#[path = "../design/dockor.rs"] mod dockor;
// SNABB=1 (dev/spela.rs): wasm utan länktidsoptimering (4–6 s i stället för 17 s efter en ändring) och manus bara om verk ändrats.
// Det bygget är för att se och prova; bildtakten mäts på det vanliga bygget (kedjan).
let snabb = env("SNABB").is_some();
let profil = if snabb { "wasmsnabb" } else { "wasm" };
let (c, _, e) = sh_full(&format!("RUSTC_BOOTSTRAP=1 cargo build --profile {profil} --target wasm32-unknown-unknown --lib -Zbuild-std=std,panic_abort -q"))?;
check!(c == 0, "wasm-bygget misslyckades:\n{e}");
let rå = std::fs::read(format!("target/wasm32-unknown-unknown/{profil}/spel.wasm"))?;
// manus per bok (ut/manus/BOK.b64): verk manus → gzip → base64. Alla 66 läggs i själva sidan (2026-12-21: filen ensam hade bara
// Markus, de andra låg i en mapp bredvid) som overksamma script-block; en bok packas upp först när den väljs
// i snabbläget görs manus bara om när det saknas eller MANUS=1 (regin, texten eller planen ändrad); kedjan gör alltid om dem
let manus_aktuellt = snabb && env("MANUS").is_none() && exists("ut/manus/MRK.b64");
if !manus_aktuellt { let (c, _, e) = sh_full("cargo build -q --profile snabb --bin verk && ./target/snabb/verk manus ut=/tmp/spel_manus")?; check!(c == 0, "verk manus:\n{e}"); }
fn gz(b: &[u8]) -> Result<Vec<u8>> { use std::io::Write; let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best()); e.write_all(b)?; Ok(e.finish()?) }
fn b64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len() * 4 / 3 + 4);
    for ch in b.chunks(3) { let n = (ch[0] as u32) << 16 | (*ch.get(1).unwrap_or(&0) as u32) << 8 | *ch.get(2).unwrap_or(&0) as u32;
        for k in 0..4 { if k <= ch.len() { s.push(T[(n >> (18 - 6 * k) & 63) as usize] as char); } else { s.push('='); } } }
    s
}
if !manus_aktuellt { let _ = std::fs::remove_dir_all("ut/manus"); }
std::fs::create_dir_all("ut/manus")?;
let mut manus_kb = 0;
for p in if manus_aktuellt { vec![] } else { glob("/tmp/spel_manus/*.txt")? } {
    let bok = p.s().rsplit('/').next().unwrap().trim_end_matches(".txt").to_string();
    let data = b64(&gz(&std::fs::read(p.s())?)?);
    write(&format!("ut/manus/{bok}.b64"), &data)?;
}
let mut manus_i_sidan: Vec<(String, String)> = vec![];
for p in glob("ut/manus/*.b64")? { let t = read(p.s())?; manus_kb += t.len(); manus_i_sidan.push((p.stem(), t)); }
let manus_kb = manus_kb / 1024;
// gzip (läses upp i webbläsaren med DecompressionStream): mindre fil, samma spel
let wasm = gz(&rå)?;
// 2026-12-15 ("mer biblisk, Garamond, mer bibel-lik"): EB Garamond (SIL OFL) inbäddat för sidan runt spelet; texten i bilden (versrutan, bubblorna, skyltarna) är Comic Neue som förut (2026-12-16: "återgå till samma layout på versrutan")
let fonter: String = [("500", "normal"), ("500", "italic"), ("600", "normal")].iter().map(|(v, st)| { let f = std::fs::read(format!("../kalla/@fontsource__eb-garamond/files/eb-garamond-latin-{v}-{st}.woff2")).expect("EB Garamond (rx dev/hamta.rs)"); format!("@font-face{{font-family:'EB Garamond';font-weight:{v};font-style:{st};src:url(data:font/woff2;base64,{}) format('woff2')}}", b64(&f)) }).collect();
let b64 = b64(&wasm);
let (w, h) = (1280, 720);
// tangentkartan och hjälptexten ur handlingstabellen (design/kontroller.rs): samma bitar som spelet läser
let karta = |bana: bool| -> String { let mut d = vec![]; for h in kontroller::HANDLINGAR { for t in if bana { h.bara_bana } else { h.tangenter } { d.push(format!("\"{t}\": {}", h.bit)); } } format!("{{ {} }}", d.join(", ")) };
let (bit_js, bana_js) = (karta(false), karta(true));
let hjalp = kontroller::hjalp();
let hjalp_pek = kontroller::hjalp_pek();
// version i menyn (2026-12-15: "jag får en gammal version"): när sidan byggdes och från vilken incheckning
let ur = |p: &str, a: &[&str]| std::process::Command::new(p).args(a).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
let andrad = !ur("git", &["status", "--porcelain", "--", "src", "gen", "design"]).is_empty();
let version = format!("{} · {}{}", ur("date", &["+%Y-%m-%d %H:%M"]), ur("git", &["rev-parse", "--short", "HEAD"]), if andrad { " + ändringar" } else { "" });
// Det tidiga skriptet, först i sidan (2026-12-15: "den verkar inte registrera att det är mobil"): pekläget avgörs innan
// spelet laddats – kommer wasm aldrig igång syns ändå kontrollerna och felet. Pekläge om:
//   adressen säger det (?pek=1 / ?pek=0), knappen Pekläge valt det (sparas), annars något tecken på en telefon eller
//   platta: pekskärm som pekare, en mobil webbläsare, en iPad (säger sig vara Mac men har pekpunkter), pekpunkter på en
//   liten skärm – och alltid när ett finger rör skärmen (om ingen valt av).
let tidig: js::Tokens = quote! {
    (function () {
        var q = null; try { q = new URLSearchParams(location.search).get("pek"); } catch (x) {}
        var sparat = null; try { sparat = localStorage.getItem("pek"); } catch (x) {}
        function mm(m) { try { return window.matchMedia(m).matches; } catch (x) { return false; } }
        var ua = navigator.userAgent || ""; var punkter = navigator.maxTouchPoints || 0;
        var liten = Math.min(screen.width || 9999, screen.height || 9999) <= 1024;
        var skal = [];
        if (mm("(pointer: coarse)")) { skal.push("pekskärm som pekare"); }
        if (/iPhone|iPad|iPod|Android|Mobile|Silk|Kindle/i.test(ua)) { skal.push("mobil webbläsare"); }
        if (/Macintosh/.test(ua) && punkter > 1) { skal.push("iPad"); }
        if (liten && (punkter > 0 || mm("(any-pointer: coarse)") || ("ontouchstart" in window))) { skal.push("pekskärm på liten skärm"); }
        var valt = null; var orsak;
        if (q === "1" || q === "0") { valt = q === "1"; orsak = "valt i adressen (?pek=" + q + ")"; }
        else if (sparat === "1" || sparat === "0") { valt = sparat === "1"; orsak = "valt med knappen Pekläge"; }
        var pa = valt !== null ? valt : skal.length > 0;
        if (valt === null) { orsak = pa ? skal.join(", ") : "ingen pekskärm hittad – knappen 📱 Pekläge slår på det"; }
        function visa() { var i = document.getElementById("pekinfo"); if (i) { i.textContent = "Pekläge: " + (pa ? "på" : "av") + " (" + orsak + ")"; } }
        window.pekLage = function (p, o) { pa = p; orsak = o; if (p) { document.body.classList.add("pek"); } else { document.body.classList.remove("pek"); } visa(); };
        window.pekLage(pa, orsak);
        document.addEventListener("DOMContentLoaded", visa);
        // ett finger på skärmen slår på pekläget – utom när någon valt av det
        function finger() { if (!pa && valt !== false) { window.pekLage(true, "ett finger rörde skärmen"); } }
        window.addEventListener("touchstart", finger, { passive: true, capture: true });
        window.addEventListener("pointerdown", function (e) { if (e.pointerType == "touch") { finger(); } }, true);
        // knappen Pekläge (huvudraden; raden överst trycker samma knapp): byter och sparar valet
        document.addEventListener("click", function (e) {
            var b = e.target && e.target.closest ? e.target.closest("#peklage") : null; if (!b) { return; }
            valt = !pa; try { localStorage.setItem("pek", valt ? "1" : "0"); } catch (x) {}
            window.pekLage(valt, "valt med knappen Pekläge"); b.blur();
        });
        // fel syns i stället för "Laddar …" för evigt
        function fel(t) { var s = document.getElementById("status"); if (s) { s.textContent = "Fel: " + t; } var i = document.getElementById("pekinfo"); if (i) { i.textContent = i.textContent + " · Fel: " + t; } }
        window.addEventListener("error", function (e) { fel(e.message || String(e.error || e)); });
        window.addEventListener("unhandledrejection", function (e) { fel(String(e.reason)); });
    })();
};
let tidig_js = js_text(&tidig)?;
js_check(&tidig_js)?;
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
        var bit = $(bit_js.as_str()); var bana_bit = $(bana_js.as_str()); var bana = false;
        function bit_for(e) { return bit[e.code] || (bana ? (bana_bit[e.code] || 0) : 0); }
        function knapp(id, f) { document.getElementById(id).addEventListener("click", function (e) { f(); e.target.blur(); }); }
        function vaxla_fps() { var f = document.getElementById("fps"); var pa = f.style.display == "none"; f.style.display = pa ? "block" : "none"; try { localStorage.setItem("fps", pa ? "1" : "0"); } catch (x) {} }
        var uppl = null; // uppläsningen (gen/upplasning_js.rs)
        function visa_spelar(pa) { spelar = pa; if (pa) { fryst = false; } ex.spela(pa ? 1 : 0); document.getElementById("spela").textContent = pa ? "❚❚ Pausa" : "▶ Spela"; }
        function spela(pa) { visa_spelar(pa); if (uppl) { uppl.spela(pa); } }
        function nasta_vers() { fryst = false; if (!uppl || !uppl.steg(1)) { ex.nasta(); } }
        function forra_vers() { fryst = false; if (!uppl || !uppl.steg(-1)) { ex.forra(); } }
        knapp("nasta", function () { nasta_vers(); });
        knapp("forra", function () { forra_vers(); });
        knapp("spela", function () { spela(!spelar); });
        knapp("valj", function () { ex.valj(); });
        knapp("slapp", function () { ex.slapp(); });
        // textstorleken (C4): normal, stor, störst – sparas i webbläsaren (kan saknas: privat läge, en förhandsvisning)
        var TEXTSTEG = [[1.0, "normal"], [1.3, "stor"], [1.6, "störst"]], textsteg = 0;
        try { textsteg = parseInt(localStorage.getItem("textstorlek") || "0") % 3 || 0; } catch (x) {}
        function satt_text_steg(n) { textsteg = n % 3; ex.textstorlek(TEXTSTEG[textsteg][0]); document.getElementById("textstorlek").textContent = "Text: " + TEXTSTEG[textsteg][1] + " (T)"; try { localStorage.setItem("textstorlek", String(textsteg)); } catch (x) {} }
        satt_text_steg(textsteg);
        knapp("textstorlek", function () { satt_text_steg(textsteg + 1); });
        var kapval = document.getElementById("kapitel");
        function fyll_kapitel() { kapval.innerHTML = ""; for (var i = 1; i <= ex.kapitel_antal(); i++) { var o = document.createElement("option"); o.value = i; o.textContent = "Kapitel " + i; kapval.appendChild(o); } }
        fyll_kapitel();
        var nu_bok = ""; var senast_stalle = ""; var spara_stalle = function () {}; var till = null; var fryst = false; var forra_lank = ""; var laddas = false; var laddning = 0; // den senast valda boken gäller, också om en större bok packas upp långsammare
        function packa_upp(bok, data, nr) {
            var bin = atob(data); var b = new Uint8Array(bin.length);
            for (var i = 0; i < bin.length; i++) { b[i] = bin.charCodeAt(i); }
            new Response(new Blob([b]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer().then(function (buf) {
                if (nr != laddning) { return; }
                var huvud = new TextEncoder().encode(bok + "\n"); var text = new Uint8Array(buf);
                var p = ex.in_buffert(huvud.length + text.length);
                var minne = new Uint8Array(ex.memory.buffer, p, huvud.length + text.length);
                minne.set(huvud, 0); minne.set(text, huvud.length);
                var n = ex.ladda();
                if (n == 0) { status.textContent = "Kunde inte läsa " + bok; return; }
                // inställningen "Spela av sig själv" gäller när boken är laddad, inte när man klickar
                nu_bok = bok; laddas = false; fyll_kapitel(); kapval.value = 1; fryst = false; var ogonblick = null; if (till) { ex.ga_till(till[0], till[1]); kapval.value = till[0]; if (till[2]) { ogonblick = till; } till = null; } visa_spelar(false); rullar(nr, function () { if (ogonblick) { visa_ogonblick(ogonblick); return; } visa_spelar(auto); if (uppl) { uppl.byt(auto); } });
            });
        }
        // skriftrullens scener (src/referens.rs): böckerna som breven syftar på packas upp en i taget innan brevet börjar (0,1–0,3 s per bok, en gång)
        function rullar(nr, klart) {
            ex.ref_bocker(); var kvar = text().split(" ").filter(function (x) { return x.length > 0; });
            function nasta_bok() {
                if (nr != laddning) { return; } if (kvar.length == 0) { klart(); return; } var bok = kvar.shift(); var m = document.getElementById("manus-" + bok); if (!m) { nasta_bok(); return; }
                var bin = atob(m.textContent); var b = new Uint8Array(bin.length); for (var i = 0; i < bin.length; i++) { b[i] = bin.charCodeAt(i); }
                new Response(new Blob([b]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer().then(function (buf) {
                    if (nr != laddning) { return; }
                    var huvud = new TextEncoder().encode(bok + "\n"); var t = new Uint8Array(buf); var p = ex.in_buffert(huvud.length + t.length);
                    var minne = new Uint8Array(ex.memory.buffer, p, huvud.length + t.length); minne.set(huvud, 0); minne.set(t, huvud.length); ex.ref_ladda(); setTimeout(nasta_bok, 0);
                }).catch(function () { nasta_bok(); });
            }
            nasta_bok();
        }
        // länken till en vers (gen/lank_js.rs): #joh-3-16 öppnar versen, #joh-3-16@4.5 visar bilden 4,5 sekunder in i den och står still tills man trycker Spela
        function visa_ogonblick(m) { visa_spelar(false); if (uppl) { uppl.byt(false); } ex.ga_till_tid(m[0], m[1], m[2]); fryst = true; }
        function folj_lank(l) { var m = [l[1], l[2], l[3]]; if (nu_bok == l[0]) { fryst = false; ex.ga_till(m[0], m[1]); if (m[2]) { visa_ogonblick(m); } else if (uppl) { uppl.byt(spelar); } } else { till = m; ladda_bok(l[0]); } }
        function adressen() { if (typeof lankText != "function" || !nu_bok || bana || laddas || titel_pa()) { return; } var l = lankText(nu_bok, ex.kapitel_nu(), ex.vers_nu()); if (l && l != forra_lank) { if (forra_lank || location.hash.split("@")[0] != l) { try { history.replaceState(null, "", l); } catch (x) {} } forra_lank = l; } }
        function kopiera_lank(ogonblick) { if (!nu_bok || bana) { lankSag("Öppna en bok först."); return; } var k = ex.kapitel_nu(), v = ex.vers_nu(); ex.info(); var namn = text().split("\t")[0]; lankKopiera(lankText(nu_bok, k, v, ogonblick ? ex.vers_tid() : null), ogonblick ? "det här ögonblicket i " + namn : namn); }
        function ladda_bok(bok) {
            status.textContent = "Laddar " + bok + " …";
            var m = document.getElementById("manus-" + bok);
            if (!m) { status.textContent = "Boken " + bok + " finns inte i filen"; return; }
            laddas = true; laddning = laddning + 1; packa_upp(bok, m.textContent, laddning);
        }
        function kap(n) { if (n >= 1 && n <= ex.kapitel_antal()) { status.textContent = "Går till kapitel " + n + " …"; setTimeout(function () { ex.kapitel(n); kapval.value = n; if (uppl) { uppl.byt(spelar); } }, 10); } }
        kapval.addEventListener("change", function () { kap(parseInt(kapval.value)); kapval.blur(); });
        knapp("narmare", function () { ex.zooma(0.85); });
        knapp("langre", function () { ex.zooma(1.18); });
        document.getElementById("film").addEventListener("wheel", function (e) { var dy = e.deltaY * (e.deltaMode == 1 ? 33 : (e.deltaMode == 2 ? 400 : 1)); /* ett hack på hjulet ≈ 25 %, styrplattan följer fingrarna, nyp (ctrl) är känsligare */ ex.zooma(Math.exp(Math.max(-120, Math.min(120, dy)) * (e.ctrlKey ? 0.012 : 0.0022))); e.preventDefault(); }, { passive: false });
        window.addEventListener("keydown", function (e) {
            if (bit_for(e)) { tangenter = tangenter | bit_for(e); e.preventDefault(); }
            else if (e.code == "Enter" || e.code == "NumpadEnter" || e.code == "ArrowRight") { nasta_vers(); e.preventDefault(); }
            else if (e.code == "ArrowLeft") { forra_vers(); e.preventDefault(); }
            else if (e.code == "KeyP") { spela(!spelar); }
            else if (e.code == "KeyF") { vaxla_fps(); }
            else if (e.code == "PageDown") { kap(ex.kapitel_nu() + 1); e.preventDefault(); }
            else if (e.code == "PageUp") { kap(ex.kapitel_nu() - 1); e.preventDefault(); }
            else if (e.code == "Tab") { ex.valj(); e.preventDefault(); }
            else if (e.code == "Escape" && !karta_pa) { ex.slapp(); }
            else if (e.code == "KeyT") { satt_text_steg(textsteg + 1); }
            else if (e.key == "+" || e.code == "NumpadAdd") { ex.zooma(0.85); }
            else if (e.key == "-" || e.code == "NumpadSubtract") { ex.zooma(1.18); }
        });
        var merl = document.getElementById("mer_lista");
        knapp("mer", function () { merl.classList.toggle("visa"); });
        merl.querySelectorAll("button").forEach(function (b) { b.addEventListener("click", function () { merl.classList.remove("visa"); }); });
        var meny = document.getElementById("meny");
        document.querySelectorAll("#meny button[data-bok], #meny button[data-effekt]").forEach(function (b) { b.addEventListener("click", function () { meny.style.display = "none"; var tv = b.getAttribute("data-vers"); if (tv) { till = tv.split(":").map(Number); } ladda_bok(b.getAttribute("data-bok") || b.getAttribute("data-effekt")); }); });
        var fraga = new URLSearchParams(location.search).get("bok"); var fran_lank = location.hash.length > 1 && typeof lankLas == "function" ? lankLas(location.hash) : null;
        var fv = new URLSearchParams(location.search).get("vers"); if (fv) { till = fv.split(":").map(Number); }
        if (fran_lank) { fraga = fran_lank[0]; till = [fran_lank[1], fran_lank[2], fran_lank[3]]; } else if (location.hash.length > 1 && typeof lankSag == "function") { lankSag("Länken " + location.hash + " pekar inte på någon vers. Skriv till exempel #joh-3-16."); }
        if (fraga) { meny.style.display = "none"; ladda_bok(fraga); }
        var spelade = false;
        document.getElementById("menyknapp").addEventListener("click", function (e) { spelade = spelar; spela(false); meny.style.display = "flex"; e.target.blur(); });
        document.getElementById("tillbaka").addEventListener("click", function (e) { meny.style.display = "none"; if (spelade) { spela(true); } e.target.blur(); });
        // titelskärm, inställningar, hur man spelar (2026-12-17): sidan runt spelet, spelet självt är oförändrat
        var titel = document.getElementById("titel"), panel = document.getElementById("panel");
        var auto = true; try { auto = localStorage.getItem("auto") !== "0"; } catch (x) {}
        // när titeln tonat bort tas den ur bilden helt (2026-12-22): osynlig låg den kvar över spelet och bergen rörde sig i varje bild
        function titel_bort() { titel.classList.add("borta"); setTimeout(function () { if (titel.classList.contains("borta")) { titel.style.display = "none"; } }, 600); }
        // täcker titeln hela spelet ritas inte spelet bakom den, utom de första bilderna (de förbereder formerna i grafikkortet)
        var titel_bilder = 0;
        function titel_tacker() { if (!titel_pa()) { return false; } titel_bilder = titel_bilder + 1; return titel_bilder > 60; }
        function visa_panel(flik) { panel.querySelectorAll("[data-flik]").forEach(function (d) { d.style.display = d.getAttribute("data-flik") == flik ? "block" : "none"; }); panel.classList.add("visa"); install_text(); }
        function stang_panel() { panel.classList.remove("visa"); }
        function install_text() {
            document.getElementById("i_text").textContent = TEXTSTEG[textsteg][1];
            document.getElementById("i_auto").textContent = auto ? "på" : "av";
            document.getElementById("i_klad").textContent = klad ? "på" : "av";
            document.getElementById("i_pek").textContent = document.body.classList.contains("pek") ? "på" : "av";
            document.getElementById("i_fps").textContent = document.getElementById("fps").style.display == "none" ? "av" : "på";
        }
        function oppna_bok(bok) { titel_bort(); meny.style.display = "none"; ladda_bok(bok); }
        if (fraga) { titel.style.display = "none"; } else { meny.style.display = "none"; }
        document.querySelectorAll(".titelval button").forEach(function (b) { b.disabled = false; });
        document.getElementById("t_laddar").textContent = "Klart att spela";
        knapp("t_borja", function () { oppna_bok("MRK"); });
        // fortsätt där du slutade (2026-12-23): boken, kapitlet och versen sparas i webbläsaren medan man spelar
        function sparat_stalle() { try { var s = (localStorage.getItem("stalle") || "").split("|"); return s.length == 4 && document.getElementById("manus-" + s[0]) ? s : null; } catch (x) { return null; } }
        function fortsatt_visa() { var s = sparat_stalle(); var b = document.getElementById("t_fortsatt"); b.style.display = s ? "" : "none"; if (s) { b.textContent = "▶  Fortsätt: " + s[3]; document.getElementById("t_borja").classList.remove("huvud"); } }
        knapp("t_fortsatt", function () { var s = sparat_stalle(); if (s) { till = [parseInt(s[1]), parseInt(s[2])]; oppna_bok(s[0]); } });
        spara_stalle = function (namn) { if (!nu_bok || titel_pa()) { return; } var v = nu_bok + "|" + ex.kapitel_nu() + "|" + ex.vers_nu() + "|" + namn; if (v != senast_stalle) { senast_stalle = v; try { localStorage.setItem("stalle", v); } catch (x) {} } };
        fortsatt_visa();
        // skriver man om adressen medan spelet är öppet går det dit
        window.addEventListener("hashchange", function () { var l = lankLas(location.hash); if (!l) { lankSag("Den länken pekar inte på någon vers. Skriv till exempel #joh-3-16."); return; } forra_lank = ""; panel.classList.remove("visa"); titel_bort(); meny.style.display = "none"; folj_lank(l); });
        knapp("lank_vers", function () { kopiera_lank(false); }); knapp("lank_bild", function () { kopiera_lank(true); });
        document.querySelectorAll("#meny button[data-bok], #meny button[data-effekt], #meny button[data-bana], #ovning, #ovning_klattra").forEach(function (b) { b.addEventListener("click", titel_bort); });
        knapp("t_bok", function () { titel_bort(); meny.style.display = "flex"; });
        knapp("m_titel", function () { meny.style.display = "none"; spela(false); fortsatt_visa(); titel.classList.remove("borta"); titel.style.display = "flex"; forra_lank = ""; try { history.replaceState(null, "", location.href.split("#")[0]); } catch (x) {} });
        ["t_install", "m_install", "mer_install"].forEach(function (id) { knapp(id, function () { visa_panel("install"); }); });
        ["t_hjalp", "m_hjalp"].forEach(function (id) { knapp(id, function () { visa_panel("hjalp"); }); });
        knapp("t_om", function () { visa_panel("om"); });
        panel.querySelectorAll("[data-stang]").forEach(function (b) { b.addEventListener("click", stang_panel); });
        panel.addEventListener("click", function (e) { if (e.target == panel) { stang_panel(); } });
        knapp("i_text", function () { satt_text_steg(textsteg + 1); install_text(); });
        knapp("i_auto", function () { auto = !auto; try { localStorage.setItem("auto", auto ? "1" : "0"); } catch (x) {} install_text(); });
        var klad = true; try { klad = localStorage.getItem("klad") !== "0"; } catch (x) {} ex.dockor_i_filmen(klad ? 1 : 0);
        knapp("i_klad", function () { klad = !klad; ex.dockor_i_filmen(klad ? 1 : 0); try { localStorage.setItem("klad", klad ? "1" : "0"); } catch (x) {} install_text(); });
        knapp("i_pek", function () { document.getElementById("peklage").click(); install_text(); });
        knapp("i_fps", function () { document.getElementById("matare").click(); install_text(); });
        knapp("i_hel", function () { document.getElementById("helskarm").click(); });
        // ligger titelskärmen, menyn eller en panel över spelet får spelet inga tangenter (2026-12-21: Enter bytte vers bakom titeln);
        // knapparna fungerar med Tab och Enter som på en vanlig sida, och det som ligger under går inte att nå med Tab
        function panel_pa() { return panel.classList.contains("visa"); }
        function titel_pa() { return titel.style.display != "none" && !titel.classList.contains("borta"); }
        function meny_pa() { return meny.style.display != "none"; }
        function lager() {
            var p = panel_pa(), t = titel_pa(), m = meny_pa();
            titel.inert = p || !t; meny.inert = p || t;
            document.querySelector("header").inert = p || t || m; document.querySelector("footer").inert = p || t || m;
        }
        var vakt = new MutationObserver(lager);
        [titel, meny, panel].forEach(function (x) { vakt.observe(x, { attributes: true, attributeFilter: ["class", "style"] }); });
        lager();
        window.addEventListener("keydown", function (e) {
            if (!panel_pa() && !titel_pa() && !meny_pa()) { return; }
            if (e.code == "Escape") { if (panel_pa()) { stang_panel(); } else if (!titel_pa()) { document.getElementById("tillbaka").click(); } }
            e.stopImmediatePropagation();
        }, true);
        window.addEventListener("keyup", function (e) { if (bit_for(e)) { tangenter = tangenter & ~bit_for(e); slapp = 128; } });
        // musen siktar (hårkorset); vänster musknapp drar kameran, använd ligger på E (2026-12-15)
        var film = document.getElementById("film");
        // en punkt på skärmen → bildens 1280 × 720, med de svarta kanterna när rutan inte är 16:9 (helskärm på en telefon)
        function bildpos(e) { var r = film.getBoundingClientRect(); var k = Math.min(r.width / W, r.height / H); return [(e.clientX - r.left - (r.width - W * k) / 2) / k, (e.clientY - r.top - (r.height - H * k) / 2) / k]; }
        function bildskala() { var r = film.getBoundingClientRect(); return 1 / Math.max(0.0001, Math.min(r.width / W, r.height / H)); }
        function sikta(e) { var p = bildpos(e); ex.sikte(p[0], p[1]); }
        film.addEventListener("mousemove", sikta);
        film.addEventListener("mouseleave", function () { ex.sikte(-1, -1); });
        // nivåredigeraren: all logik i spelet (src/redigera.rs); här bara musen, tangenterna och panelen
        var red = false; var red_dra = false; var redpanel = document.getElementById("redpanel"); var red_ut = document.getElementById("red_ut");
        function red_uppdatera() { red = ex.ar_red() == 1; redpanel.style.display = red ? "block" : "none"; }
        function red_pos(e) { return bildpos(e); }
        film.addEventListener("mousedown", function (e) { if (!red || e.button != 0) { return; } var p = red_pos(e); ex.red_klick(p[0], p[1]); red_dra = true; e.preventDefault(); e.stopImmediatePropagation(); }, true);
        window.addEventListener("mousemove", function (e) { if (red && red_dra) { var p = red_pos(e); ex.red_dra(p[0], p[1]); } });
        window.addEventListener("mouseup", function () { if (red) { ex.red_slapp(); red_dra = false; } });
        film.addEventListener("wheel", function (e) { if (red && ex.red_valt() == 1) { ex.red_hojd(e.deltaY < 0 ? 1 : -1); e.preventDefault(); e.stopImmediatePropagation(); } }, { passive: false, capture: true });
        window.addEventListener("keydown", function (e) {
            if (e.code == "F2") { ex.red_vaxla(); red_uppdatera(); e.preventDefault(); e.stopImmediatePropagation(); return; }
            if (!red) { return; }
            if ((e.ctrlKey || e.metaKey) && e.code == "KeyZ") { ex.red_angra(); }
            else if (e.code == "Delete" || e.code == "Backspace") { ex.red_ta_bort(); }
            e.preventDefault(); e.stopImmediatePropagation();
        }, true);
        var sok = document.getElementById("sok");
        sok.addEventListener("keydown", function (e) { e.stopPropagation(); });
        sok.addEventListener("input", function () { var q = sok.value.toLowerCase(); document.querySelectorAll("#katalog button").forEach(function (b) { b.style.display = b.getAttribute("data-sok").indexOf(q) >= 0 ? "" : "none"; }); });
        document.querySelectorAll("#katalog button").forEach(function (b) { b.addEventListener("click", function () { ex.red_placera(parseInt(b.getAttribute("data-i"))); b.blur(); }); });
        document.getElementById("red_spela").addEventListener("click", function (e) { ex.red_vaxla(); red_uppdatera(); e.target.blur(); });
        document.getElementById("red_angra").addEventListener("click", function (e) { ex.red_angra(); e.target.blur(); });
        // Föreslå: varianter A–E som boten klarar; en knapp per förslag, omdömet som hjälptext
        var red_fl = document.getElementById("red_forslag");
        document.getElementById("red_foresla").addEventListener("click", function (e) { ex.red_foresla(); red_fl.textContent = ""; text().split("\n").filter(function (r) { return r.length > 0; }).forEach(function (r, i) { var d = r.split("\t"); var b = document.createElement("button"); b.textContent = d[0]; b.title = d[1]; b.addEventListener("click", function () { ex.red_valj(i); b.blur(); }); red_fl.appendChild(b); }); if (!red_fl.firstChild) { red_fl.textContent = "Inga förslag (sätt ut flagga och start)"; } e.target.blur(); });
        document.getElementById("red_bort").addEventListener("click", function (e) { ex.red_ta_bort(); e.target.blur(); });
        document.getElementById("red_skicka").addEventListener("click", function (e) { ex.red_text(); red_ut.value = text(); red_ut.select(); if (navigator.clipboard) { navigator.clipboard.writeText(red_ut.value).catch(function () {}); } e.target.blur(); });
        document.getElementById("ovning").addEventListener("click", function () { meny.style.display = "none"; ex.bana(); fyll_kapitel(); spela(false); bana = true; });
        document.querySelectorAll("#meny button[data-bana]").forEach(function (b) { b.addEventListener("click", function () { meny.style.display = "none"; ex.bana_ur(parseInt(b.getAttribute("data-bana"))); fyll_kapitel(); spela(false); bana = true; }); });
        document.querySelectorAll("#meny button[data-scen]").forEach(function (b) { b.addEventListener("click", function () { titel_bort(); meny.style.display = "none"; ex.dockscen(parseInt(b.getAttribute("data-scen"))); fyll_kapitel(); spela(false); bana = true; }); });
        document.getElementById("ovning_klattra").addEventListener("click", function () { meny.style.display = "none"; ex.klatterbana(); fyll_kapitel(); spela(false); bana = true; });
        function slapp_alla() { tangenter = 0; slapp = 128; }
        window.addEventListener("blur", function () { slapp_alla(); hdra = null; });
        // + och − zoomar
        window.addEventListener("keydown", function (e) { if (panel_pa() || titel_pa() || meny_pa() || e.metaKey || e.ctrlKey || e.altKey) { return; } if (e.key == "+" || e.key == "=") { ex.zooma(0.85); } else if (e.key == "-") { ex.zooma(1.18); } });
        // högerklick gör ingenting i spelet: ingen meny, och den man styr går vidare. På en Mac är ctrl + klick också ett högerklick:
        // då kommer inget mouseup, och kameran satt fast i musen (2026-12-22)
        window.addEventListener("contextmenu", function (e) { hdra = null; if (!(e.target.closest && e.target.closest("input, textarea, a"))) { e.preventDefault(); } });
        // vänster musknapp: dra i bilden för att flytta kameran (2026-12-15: förut höger, högerklick är nu ledigt)
        var hdra = null;
        film.addEventListener("mousedown", function (e) { if (e.button == 0 && !e.ctrlKey) { sikta(e); hdra = [e.clientX, e.clientY]; e.preventDefault(); } });
        window.addEventListener("mousemove", function (e) { if (hdra && !(e.buttons & 1)) { hdra = null; } if (hdra) { var s = bildskala(); ex.kam_dra((e.clientX - hdra[0]) * s, (e.clientY - hdra[1]) * s); hdra = [e.clientX, e.clientY]; } });
        window.addEventListener("mouseup", function (e) { if (e.button == 0) { hdra = null; } });
        // F9: utvecklarraden (hjälptexten, den valda, dina flyttar) – syns inte annars, aldrig i en spelbar version
        window.addEventListener("keydown", function (e) { if (e.code == "F9") { document.body.classList.toggle("utv"); e.preventDefault(); } });
        document.addEventListener("visibilitychange", slapp_alla);
        // kartan (src/karta.rs ritar; här bara musen och tangenterna). Spelet pausas medan kartan är öppen.
        var kartvy = document.getElementById("kartvy"); var ksvg = document.getElementById("kartsvg"); var karta_pa = false; var kspelade = false;
        var kdra = null;
        // 2026-12-15 ("kartan laggar jättemycket"): förut ritade wasm om hela kartan (upp till 400 KB SVG) för varje
        // musrörelse och sidan tolkade om den varje bildruta. Nu flyttas och skalas den ritade kartan med en transform
        // medan man drar eller zoomar, och ritas om en gång när rörelsen tar slut.
        var kflytt = { s: 1, tx: 0, ty: 0 }; var kklar = null;
        function karta_ritad() { ksvg.innerHTML = "<g id=\"kflytt\">" + text() + "</g>"; kflytt = { s: 1, tx: 0, ty: 0 }; }
        function karta_visa_flytt() { var g = document.getElementById("kflytt"); if (g) { g.setAttribute("transform", "translate(" + kflytt.tx + " " + kflytt.ty + ") scale(" + kflytt.s + ")"); } }
        function karta_klar() { if (kklar) { clearTimeout(kklar); kklar = null; } if (kflytt.s == 1 && kflytt.tx == 0 && kflytt.ty == 0) { return; } var f = kflytt; if (f.s != 1) { ex.karta_zooma(f.s, 0, 0); } ex.karta_dra(f.tx, f.ty); karta_ritad(); }
        function karta_snart() { if (kklar) { clearTimeout(kklar); } kklar = setTimeout(karta_klar, 150); }
        function karta_visa(pa) {
            if (pa == karta_pa) { return; }
            karta_pa = pa;
            if (pa) { kspelade = spelar; spela(false); slapp_alla(); kartvy.style.display = "flex"; var r = ksvg.getBoundingClientRect(); ksvg.setAttribute("viewBox", "0 0 " + r.width + " " + r.height); ex.karta_oppna(r.width, r.height); karta_ritad(); }
            else { kartvy.style.display = "none"; if (kspelade) { spela(true); } }
        }
        knapp("kartknapp", function () { karta_visa(true); });
        knapp("karta_stang", function () { karta_visa(false); });
        knapp("karta_hem", function () { karta_klar(); ex.karta_hem(); karta_ritad(); });
        function kmitt() { var r = ksvg.getBoundingClientRect(); return [r.width / 2, r.height / 2]; }
        knapp("karta_in", function () { karta_klar(); var m = kmitt(); ex.karta_zooma(1.4, m[0], m[1]); karta_ritad(); });
        knapp("karta_ut", function () { karta_klar(); var m = kmitt(); ex.karta_zooma(1 / 1.4, m[0], m[1]); karta_ritad(); });
        ksvg.addEventListener("mousedown", function (e) { if (e.button == 0) { kdra = [e.clientX, e.clientY]; ksvg.style.cursor = "grabbing"; e.preventDefault(); } });
        window.addEventListener("mousemove", function (e) { if (kdra && karta_pa) { kflytt.tx += e.clientX - kdra[0]; kflytt.ty += e.clientY - kdra[1]; kdra = [e.clientX, e.clientY]; karta_visa_flytt(); } });
        window.addEventListener("mouseup", function () { if (kdra) { kdra = null; ksvg.style.cursor = "grab"; karta_klar(); } });
        ksvg.addEventListener("wheel", function (e) { var r = ksvg.getBoundingClientRect(); var x = e.clientX - r.left, y = e.clientY - r.top; var f = e.deltaY < 0 ? 1.15 : 1 / 1.15; kflytt = { s: kflytt.s * f, tx: f * kflytt.tx + (1 - f) * x, ty: f * kflytt.ty + (1 - f) * y }; karta_visa_flytt(); karta_snart(); e.preventDefault(); }, { passive: false });
        ksvg.addEventListener("dblclick", function (e) { karta_klar(); var r = ksvg.getBoundingClientRect(); ex.karta_zooma(1.8, e.clientX - r.left, e.clientY - r.top); karta_ritad(); });
        window.addEventListener("resize", function () { if (karta_pa) { karta_pa = false; karta_visa(true); } });
        window.addEventListener("keydown", function (e) {
            if (e.target && e.target.tagName == "INPUT") { return; }
            if (e.code == "KeyM") { karta_visa(!karta_pa); e.preventDefault(); e.stopImmediatePropagation(); return; }
            if (!karta_pa) { return; }
            if (e.code == "Escape") { karta_visa(false); }
            e.preventDefault(); e.stopImmediatePropagation();
        }, true);
        // ---- pekskärm (2026-12-15): joystick, knapparna ur handlingstabellen, gester, helskärm, liggande ----
        // Bitarna är desamma som tangenterna ger (design/kontroller.rs); spelet ser ingen skillnad.
        var FRAM = $(kontroller::FRAM); var VANSTER = $(kontroller::VANSTER); var BAK = $(kontroller::BAK); var HOGER = $(kontroller::HOGER);
        var SPRINGA = $(kontroller::SPRINGA); var ANVAND = $(kontroller::ANVAND);
        var spak_bitar = 0; var knapp_bitar = 0;
        function pek_satt(spak_ny, knapp_ny) { var fore = spak_bitar | knapp_bitar; spak_bitar = spak_ny; knapp_bitar = knapp_ny; if ((fore & ~(spak_bitar | knapp_bitar)) != 0) { slapp = 128; } }
        // ett tryck i bilden är "använd" i två bildrutor (inte en tid: går spelet långsamt får det ändå se trycket)
        var anvand_puls = 0; var anvand_antal = 0;
        function pek_bitar() { return spak_bitar | knapp_bitar | (anvand_puls > 0 ? ANVAND : 0); }
        function pek_ram() { if (anvand_puls > 0) { anvand_puls = anvand_puls - 1; if (anvand_puls == 0) { slapp = 128; } } }
        // för provet dev/mobil.rs: vilka handlingar pekstyrningen ger just nu
        window.pekprov = pek_bitar; window.pekanvand = function () { return anvand_antal; };
        // (pekläget slås på av det tidiga skriptet först i sidan – oberoende av att spelet laddats)
        // joysticken: dyker upp där tummen landar; åtta riktningar, ut mot kanten = spring
        var spakyta = document.getElementById("spakyta"); var spakbas = document.getElementById("spakbas"); var spakknopp = document.getElementById("spakknopp");
        var spak = null; var SPAK_R = 56;
        var SEKTOR = [HOGER, HOGER | BAK, BAK, BAK | VANSTER, VANSTER, VANSTER | FRAM, FRAM, FRAM | HOGER];
        function spak_flytta(e) {
            var dx = e.clientX - spak.x, dy = e.clientY - spak.y; var l = Math.sqrt(dx * dx + dy * dy); var k = l > SPAK_R ? SPAK_R / l : 1;
            spakknopp.style.transform = "translate(" + (dx * k) + "px," + (dy * k) + "px)";
            var b = 0;
            if (l > SPAK_R * 0.25) { var s = Math.round(Math.atan2(dy, dx) / (Math.PI / 4)); b = SEKTOR[(s + 8) % 8]; if (l > SPAK_R * 0.92) { b = b | SPRINGA; } }
            pek_satt(b, knapp_bitar);
        }
        spakyta.addEventListener("dragstart", function (e) { e.preventDefault(); });
        spakyta.addEventListener("mousedown", function (e) { e.preventDefault(); });
        spakyta.addEventListener("pointerdown", function (e) { if (spak) { return; } spak = { id: e.pointerId, x: e.clientX, y: e.clientY }; spakyta.setPointerCapture(e.pointerId); spakbas.style.left = e.clientX + "px"; spakbas.style.top = e.clientY + "px"; spakbas.style.display = "block"; spak_flytta(e); e.preventDefault(); });
        spakyta.addEventListener("pointermove", function (e) { if (spak && e.pointerId == spak.id) { spak_flytta(e); e.preventDefault(); } });
        function spak_slapp(e) { if (spak && e.pointerId == spak.id) { spak = null; spakbas.style.display = "none"; spakknopp.style.transform = ""; pek_satt(0, knapp_bitar); } }
        spakyta.addEventListener("pointerup", spak_slapp); spakyta.addEventListener("pointercancel", spak_slapp); spakyta.addEventListener("lostpointercapture", spak_slapp);
        // knapparna till höger: hålls in som en tangent
        document.querySelectorAll(".pekknapp").forEach(function (k) {
            var bitk = parseInt(k.getAttribute("data-bit")); var id = null;
            k.addEventListener("pointerdown", function (e) { id = e.pointerId; k.setPointerCapture(e.pointerId); k.classList.add("nere"); pek_satt(spak_bitar, knapp_bitar | bitk); if (navigator.vibrate) { navigator.vibrate(8); } e.preventDefault(); });
            function upp(e) { if (id === e.pointerId) { id = null; k.classList.remove("nere"); pek_satt(spak_bitar, knapp_bitar & ~bitk); } }
            k.addEventListener("pointerup", upp); k.addEventListener("pointercancel", upp); k.addEventListener("lostpointercapture", upp);
        });
        // raden överst (helskärm/liggande): trycker sidans egna knappar (design/kontroller.rs: PEKRAD)
        var pekrad = document.getElementById("pekrad");
        document.querySelectorAll("#pekrad button[data-klick]").forEach(function (b) { b.addEventListener("click", function (e) { var mal = document.getElementById(b.getAttribute("data-klick")); if (mal) { mal.click(); } pekrad.classList.remove("visa_mer"); b.blur(); e.preventDefault(); }); });
        knapp("pekmer", function () { pekrad.classList.toggle("visa_mer"); });
        // ett kort tryck i bilden: sikta och "använd" (som ett musklick); två fingrar: nyp = zooma, dra = flytta kameran
        var fingrar = {}; var tryck = null; var nyp = null;
        function antal_fingrar() { return Object.keys(fingrar).length; }
        film.addEventListener("pointerdown", function (e) { if (e.pointerType != "touch" || red) { return; } fingrar[e.pointerId] = [e.clientX, e.clientY]; if (antal_fingrar() == 1) { tryck = { x: e.clientX, y: e.clientY, t: e.timeStamp }; sikta(e); } else { tryck = null; nyp = null; } e.preventDefault(); });
        film.addEventListener("pointermove", function (e) {
            if (!(e.pointerId in fingrar)) { return; }
            fingrar[e.pointerId] = [e.clientX, e.clientY];
            var ids = Object.keys(fingrar);
            if (ids.length == 2) {
                var a = fingrar[ids[0]], b = fingrar[ids[1]]; var d = Math.hypot(a[0] - b[0], a[1] - b[1]); var m = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
                if (nyp) { var s = bildskala(); ex.kam_dra((m[0] - nyp.m[0]) * s, (m[1] - nyp.m[1]) * s); if (nyp.d > 0 && d > 0 && Math.abs(d / nyp.d - 1) > 0.04) { ex.zooma(nyp.d / d); nyp.d = d; } nyp.m = m; } else { nyp = { d: d, m: m }; }
            } else if (tryck && Math.hypot(e.clientX - tryck.x, e.clientY - tryck.y) > 14) { tryck = null; }
        });
        function film_slapp(e) {
            if (!(e.pointerId in fingrar)) { return; }
            delete fingrar[e.pointerId]; if (antal_fingrar() < 2) { nyp = null; }
            // ett finger som släpps där det sattes ner (och inget andra finger kom) är "använd" – ingen tidsgräns: på en
            // långsam telefon kan händelserna komma sent, och ett långt tryck i bilden betyder inget annat
            if (tryck) { sikta(e); anvand_puls = 2; anvand_antal = anvand_antal + 1; }
            tryck = null;
        }
        film.addEventListener("pointerup", film_slapp); film.addEventListener("pointercancel", film_slapp);
        // kartan med fingrarna: dra med ett, nyp med två
        var kf = {}; var knyp = null;
        ksvg.addEventListener("pointerdown", function (e) { if (e.pointerType != "touch") { return; } kf[e.pointerId] = [e.clientX, e.clientY]; ksvg.setPointerCapture(e.pointerId); knyp = null; e.preventDefault(); });
        ksvg.addEventListener("pointermove", function (e) {
            if (!(e.pointerId in kf)) { return; }
            var f = kf[e.pointerId]; var ids = Object.keys(kf);
            if (ids.length == 1) { kflytt.tx += e.clientX - f[0]; kflytt.ty += e.clientY - f[1]; karta_visa_flytt(); }
            kf[e.pointerId] = [e.clientX, e.clientY];
            if (ids.length == 2) { var a = kf[ids[0]], b = kf[ids[1]]; var d = Math.hypot(a[0] - b[0], a[1] - b[1]); var r = ksvg.getBoundingClientRect(); var mx = (a[0] + b[0]) / 2 - r.left, my = (a[1] + b[1]) / 2 - r.top; if (knyp) { var z = d / knyp; kflytt = { s: kflytt.s * z, tx: z * kflytt.tx + (1 - z) * mx, ty: z * kflytt.ty + (1 - z) * my }; karta_visa_flytt(); } knyp = d; }
        });
        function karta_slapp(e) { delete kf[e.pointerId]; knyp = null; if (Object.keys(kf).length == 0) { karta_klar(); } }
        ksvg.addEventListener("pointerup", karta_slapp); ksvg.addEventListener("pointercancel", karta_slapp);
        // helskärm (och liggande där webbläsaren tillåter att låsa det; på iPhone: lägg sidan på hemskärmen)
        function i_helskarm() { return !!(document.fullscreenElement || document.webkitFullscreenElement); }
        knapp("helskarm", function () {
            if (i_helskarm()) { var ut = document.exitFullscreen || document.webkitExitFullscreen; if (ut) { ut.call(document); } return; }
            var d = document.documentElement; var in_ = d.requestFullscreen || d.webkitRequestFullscreen;
            if (!in_) { status.textContent = "Helskärm går inte i den här webbläsaren – på iPhone: Dela → Lägg till på hemskärmen"; return; }
            var p = in_.call(d, { navigationUI: "hide" });
            var las = function () { if (screen.orientation && screen.orientation.lock) { screen.orientation.lock("landscape").catch(function () {}); } };
            if (p && p.then) { p.then(las).catch(function () {}); } else { las(); }
        });
        function helskarm_andrad() { if (i_helskarm()) { document.body.classList.add("hel"); } else { document.body.classList.remove("hel"); } slapp_alla(); pek_satt(0, 0); }
        document.addEventListener("fullscreenchange", helskarm_andrad); document.addEventListener("webkitfullscreenchange", helskarm_andrad);
        knapp("matare", vaxla_fps);
        knapp("staende", function () { document.body.classList.add("staende"); });
        // vrids skärmen: släpp allt (ett finger som var nere när bilden vreds får inte fastna)
        window.addEventListener("orientationchange", function () { slapp_alla(); pek_satt(0, 0); spak = null; spakbas.style.display = "none"; fingrar = {}; kf = {}; });
        var hk = { i: 0, mell: [], takt: 0, antal: 0, sena: 0, rad: [], start: performance.now() };
        knapp("i_hack", function () {
            var r = ["Seriebibelspelet, hacklogg", navigator.userAgent, "fönster " + innerWidth + "x" + innerHeight + " x" + devicePixelRatio + ", skärmens takt " + hk.takt.toFixed(2) + " ms, bildrutor " + hk.antal + ", sena " + hk.sena, "sekund · vers · ms mellan bilderna · spelet ms · ritningen ms"];
            hk.rad.forEach(function (x) { r.push(x[0] + " · " + x[1] + " · " + x[2].toFixed(1) + " · " + x[3].toFixed(1) + " · " + x[4].toFixed(1)); });
            var s = r.join("\n"); var b = document.getElementById("i_hack"); function klart() { b.textContent = "kopierad (" + hk.sena + ")"; }
            function reserv() { var a = document.createElement("textarea"); a.value = s; document.body.appendChild(a); a.select(); document.execCommand("copy"); a.remove(); klart(); }
            if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(s).then(klart, reserv); } else { reserv(); }
        });
        if (window.upplasning) { uppl = window.upplasning({ ex: ex, text: text, bok: function () { return nu_bok; }, visa: visa_spelar }); window.uppl_prov = uppl; }
        var forra_t = performance.now(); var n = 0;
        // mätaren (F visar den): bildrutor per sekund, tid i spelet (wasm) och i webbläsarens ritning, sidans storlek
        var matt = { n: 0, wasm: 0, dom: 0, kb: 0, lager: 0, delar: 0, per: [0, 0, 0, 0], start: performance.now(), fonster: [] }; window.matning = matt;
        // bildens lager (himmel, mark, figurer, text): bara de som ändrats byts
        var lagren = scen.children; var forra_lager = []; var forra_delar = []; for (var l0 = 0; l0 < lagren.length; l0++) { forra_delar.push([]); matt.per[l0] = 0; } var svgns = "http://www.w3.org/2000/svg";
        // ett lager i delar (en figur, en sak, ett vågband …): bara de delar som ändrats byts
        function byt_lager(g, gamla, text) { var d = text.split("<!--del-->"); while (g.children.length < d.length) { g.appendChild(document.createElementNS(svgns, "g")); gamla.push(null); } while (g.children.length > d.length) { g.removeChild(g.lastChild); gamla.pop(); } var n = 0; for (var j = 0; j < d.length; j++) { var t = d[j]; var tr = ""; if (t.lastIndexOf("<!--t ", 0) === 0) { var e = t.indexOf("-->"); tr = t.substring(6, e); t = t.substring(e + 3); } var c = g.children[j]; if (gamla[j] !== t) { c.innerHTML = t; gamla[j] = t; n = n + 1; } if (c.flytt !== tr) { if (tr === "") { c.removeAttribute("transform"); } else { c.setAttribute("transform", "translate(" + tr + ")"); } c.flytt = tr; } } return n; }
        var fps = document.getElementById("fps");
        function bild(t) {
            var dt = Math.min(50, t - forra_t); forra_t = t;
            var t0 = performance.now();
            if (uppl) { uppl.bild(); }
            if (fryst && (tangenter | pek_bitar())) { fryst = false; } ex.tick(fryst ? 0 : dt, tangenter | pek_bitar() | slapp); slapp = 0; pek_ram();
            var s = text(); var t1 = performance.now();
            var delar = s.split("<!--lager-->");
            for (var li = 0; li < lagren.length; li++) { var ny = delar[li] || ""; if (ny !== forra_lager[li]) { matt.delar = matt.delar + byt_lager(lagren[li], forra_delar[li], ny); forra_lager[li] = ny; matt.lager = matt.lager + 1; matt.per[li] = matt.per[li] + 1; } }
            var t2 = performance.now();
            matt.n = matt.n + 1; matt.wasm = matt.wasm + (t1 - t0); matt.dom = matt.dom + (t2 - t1); matt.kb = s.length / 1024;
            // fps-mätaren: den senaste sekunden, inte medel sedan sidan laddades. Bildrutans tid (från förra bildrutan,
            // som skärmen ser den), arbetet i wasm och på sidan, och den sämsta bildrutan (det som känns som hack).
            // "sena": bildrutor som kom mer än 1,5 gånger skärmens takt (medianen) efter förra, alltså missade en
            // uppdatering, vilken frekvens skärmen än har (60, 144 …); "tyngsta arbete":
            // det längsta som spelet + ritningen tog i en bildruta. Är tyngsta arbete litet men sena många ligger tiden
            // utanför vår kod (webbläsarens målning, skräpsamling, andra flikar).
            // hackloggen (2026-12-23): varje bildruta som kom mer än 1,5 gånger skärmens takt för sent, med vers och vad som tog tid.
            // Takten (medianen) räknas om varannan sekund; dolda flikar och de första sekunderna räknas inte
            if (matt.t0) { var gick = t - matt.t0; hk.mell[hk.i % 288] = gick; hk.i = hk.i + 1; if (hk.i % 288 == 0) { var ord = hk.mell.slice().sort(function (a, b) { return a - b; }); hk.takt = ord[144]; } if (hk.takt > 0 && !titel_pa() && document.visibilityState == "visible") { hk.antal = hk.antal + 1; if (gick > hk.takt * 1.5 && gick < 1000) { hk.sena = hk.sena + 1; if (hk.rad.length >= 400) { hk.rad.shift(); } hk.rad.push([Math.round((t - hk.start) / 100) / 10, nu_bok + " " + ex.kapitel_nu() + ":" + ex.vers_nu(), gick, matt.w0, matt.d0]); } } }
            matt.t0 = t; matt.w0 = t1 - t0; matt.d0 = t2 - t1;
            matt.fonster.push([t, t1 - t0, t2 - t1]); while (matt.fonster.length > 0 && t - matt.fonster[0][0] > 1000) { matt.fonster.shift(); }
            if (matt.n % 15 == 0 && fps.style.display != "none") { var f = matt.fonster; var nf = f.length; var w = 0, d = 0, varst = 0, sena = 0, arbmax = 0; var mellan = []; for (var i = 1; i < nf; i++) { mellan.push(f[i][0] - f[i - 1][0]); } mellan.sort(function (a, b) { return a - b; }); var takt = mellan.length > 0 ? mellan[Math.floor(mellan.length / 2)] : 16.7; for (var i = 0; i < nf; i++) { w = w + f[i][1]; d = d + f[i][2]; arbmax = Math.max(arbmax, f[i][1] + f[i][2]); if (i > 0) { var dt_b = f[i][0] - f[i - 1][0]; varst = Math.max(varst, dt_b); if (dt_b > takt * 1.5) { sena = sena + 1; } } } var sek = nf > 1 ? (f[nf - 1][0] - f[0][0]) / 1000 : 1; fps.textContent = Math.round((nf - 1) / Math.max(sek, 0.001)) + " bilder/s · sena " + sena + " · sämsta " + varst.toFixed(1) + " ms · tyngsta arbete " + arbmax.toFixed(1) + " ms · spelet " + (w / Math.max(nf, 1)).toFixed(1) + " ms · ritning " + (d / Math.max(nf, 1)).toFixed(1) + " ms · " + Math.round(matt.kb) + " kB"; }
            n = n + 1;
            if (n % 10 == 0) { red_uppdatera(); bana = ex.ar_bana() == 1; ex.info(); var d = text().split("\t"); kapval.value = ex.kapitel_nu(); var takt = d[1].split("/"); var sist = takt[0] == takt[1]; status.textContent = bana ? d[0] + "  ·  " + (document.body.classList.contains("pek") ? $(quoted(hjalp_pek.as_str())) : $(quoted(hjalp.as_str()))) : d[0] + "  ·  takt " + d[1] + (d[2] ? (sist ? "  ·  slut på boken – välj nästa bok i menyn" : "  ·  klar – tryck Nästa") : ""); valt.textContent = d[3]; ratt.textContent = d[4] || ""; if (n % 60 == 0 && !bana) { spara_stalle(d[0]); } adressen(); }
            requestAnimationFrame(bild);
        }
        requestAnimationFrame(bild);
    });
};
let js = js_text(&laddare)?;
js_check(&js)?;
let stil = css(r#"
/* 2026-12-15 ("snyggare, mer biblisk, Garamond"): mörkt läder, pergament, guld och rubrikrött – som en tryckt bibel */
$mork: #17110c; $ljus: #efe4cc; $guld: #c8a050; $brun: #6b4a2a; $rod: #a8262a; $perg: #f4ead2; $sepia: #2b1d12;
body { margin: 0; background: radial-gradient(ellipse at center, #221a13 0%, $mork 70%); color: $ljus; font-family: 'EB Garamond', 'Garamond', Georgia, serif; font-weight: 500; min-height: 100vh; }
button, select { font-family: inherit; }
header { display: flex; gap: .45rem; align-items: center; padding: .45rem .9rem; flex-wrap: nowrap; height: 2.5rem; overflow: visible; white-space: nowrap;
  background: linear-gradient(#2a1f16, #1c150f); border-bottom: 1px solid rgba(200,160,80,.45); box-shadow: 0 1px 0 rgba(0,0,0,.6);
  button { background: transparent; color: $ljus; border: 1px solid rgba(200,160,80,.4); border-radius: 4px; padding: .3rem .75rem; font-size: 1.05rem; letter-spacing: .02em; cursor: pointer;
    &:hover { background: rgba(200,160,80,.14); border-color: $guld; } }
  select { background: #241a12; color: $ljus; border: 1px solid rgba(200,160,80,.4); border-radius: 4px; padding: .25rem .4rem; font-size: 1rem; }
  .mitt { display: flex; gap: .35rem; margin: 0 auto; } .hoger { display: flex; gap: .35rem; align-items: center; position: relative; }
  #mer_lista { display: none; position: fixed; right: .6rem; top: 3.1rem; z-index: 20; flex-direction: column; gap: .3rem; padding: .5rem; background: #1c150f; border: 1px solid $guld; border-radius: 6px; box-shadow: 0 6px 18px rgba(0,0,0,.6);
    button { text-align: left; } }
  #mer_lista.visa { display: flex; }
}
#rad { width: var(--filmb); max-width: none; box-sizing: border-box; margin: .3rem auto 0; padding: 0 .8rem; height: 1.4rem; line-height: 1.4rem; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; opacity: .85; }
#titel { position: fixed; inset: 0; z-index: 30; overflow: hidden; display: flex; align-items: center; justify-content: center; background: $mork;
  .himmel { position: absolute; inset: 0; background: linear-gradient(#1b2a44 0%, #6a4a52 45%, #d98e4a 72%, #f1c37a 80%); animation: gry 9s ease-out both; }
  .sol { position: absolute; left: 50%; top: 66%; width: 22vmin; height: 22vmin; margin-left: -11vmin; border-radius: 50%; background: radial-gradient(#fff3c8, #f6c66a 55%, rgba(246,198,106,0) 72%); animation: stig 9s ease-out both; }
  .berg { position: absolute; left: -10%; right: -10%; bottom: 0; z-index: 1; }
  .titelruta { z-index: 2; }
  .b1 { height: 38%; background: #4a3426; clip-path: polygon(0 60%, 12% 30%, 24% 55%, 38% 18%, 52% 50%, 66% 25%, 80% 52%, 92% 34%, 100% 48%, 100% 100%, 0 100%); animation: drift 40s linear infinite alternate; }
  .b2 { height: 24%; background: #2a1c13; clip-path: polygon(0 50%, 18% 28%, 34% 60%, 50% 32%, 70% 62%, 86% 30%, 100% 55%, 100% 100%, 0 100%); animation: drift 26s linear infinite alternate-reverse; }
  .titelruta { position: relative; text-align: center; padding: 2.4rem 3.4rem 1.8rem; color: $sepia; background: radial-gradient(ellipse at 50% 40%, #f8f0dc 0%, $perg 60%, #e6d6b2 100%); border: 1px solid $brun; outline: 1px solid #b8956a; outline-offset: -8px; border-radius: 3px; box-shadow: 0 14px 50px rgba(0,0,0,.75); animation: in 1.6s ease-out .4s both; }
  .fore { margin: 0; letter-spacing: .3em; text-transform: uppercase; font-size: .8rem; color: $brun; }
  h1 { margin: .2rem 0 0; font-weight: 600; font-size: clamp(2.2rem, 6vw, 4rem); letter-spacing: .08em; font-variant: small-caps; color: $sepia; }
  .undertitel { margin: .2rem 0 1.4rem; font-style: italic; color: $rod; font-size: 1.1rem; }
  .titelval { display: flex; flex-direction: column; gap: .5rem; align-items: stretch; width: min(320px, 70vw); margin: 0 auto; }
  .titelval button { font: inherit; font-size: 1.15rem; padding: .55rem 1rem; text-align: left; color: $sepia; background: rgba(255,255,255,.35); border: 1px solid #b8956a; border-radius: 3px; cursor: pointer; transition: background .15s, transform .15s; }
  .titelval button:hover:not(:disabled), .titelval button:focus-visible { background: #fff8e6; border-color: $brun; transform: translateX(4px); }
  .titelval button.huvud { background: $rod; color: $perg; border-color: #6e1518; }
  .titelval button.huvud:hover:not(:disabled) { background: #c0302f; }
  .titelval button:disabled { opacity: .45; cursor: wait; }
  .laddar { margin: .9rem 0 0; font-size: .85rem; opacity: .7; }
  .titelfot { position: absolute; bottom: .6rem; right: .9rem; margin: 0; font-size: .75rem; color: $ljus; opacity: .55; }
}
#titel.borta { animation: ut .5s ease-in forwards; pointer-events: none; }
@keyframes in { from { opacity: 0; transform: translateY(18px); } to { opacity: 1; transform: none; } }
@keyframes ut { to { opacity: 0; visibility: hidden; } }
@keyframes gry { from { filter: brightness(.35); } to { filter: none; } }
@keyframes stig { from { transform: translateY(14vmin); opacity: .4; } to { transform: none; opacity: 1; } }
@keyframes drift { from { transform: translateX(-3%); } to { transform: translateX(3%); } }
.panel { position: fixed; inset: 0; z-index: 40; display: none; align-items: center; justify-content: center; background: rgba(12, 9, 6, .75);
  section { position: relative; width: min(560px, 92vw); max-height: 90vh; overflow: auto; box-sizing: border-box; padding: 1.8rem 2.2rem 1.4rem; color: $sepia; background: $perg; border: 1px solid $brun; outline: 1px solid #b8956a; outline-offset: -7px; border-radius: 3px; box-shadow: 0 10px 40px rgba(0,0,0,.7); animation: in .3s ease-out both; }
  h2 { margin: 0 0 1rem; font-variant: small-caps; letter-spacing: .06em; font-weight: 600; text-align: center; }
  .stang { position: absolute; top: .6rem; right: .7rem; font: inherit; background: none; border: 0; font-size: 1.2rem; cursor: pointer; color: $brun; }
  .rad { display: flex; justify-content: space-between; align-items: center; gap: 1rem; padding: .55rem 0; border-bottom: 1px solid rgba(107,74,42,.25); }
  .rad button { font: inherit; min-width: 6.5rem; padding: .3rem .8rem; background: #fff8e6; color: $sepia; border: 1px solid #b8956a; border-radius: 3px; cursor: pointer; }
  .rad button:hover { border-color: $brun; background: #fff; }
  .steg li { margin: .45rem 0; line-height: 1.45; }
  .not { font-size: .85rem; opacity: .75; margin-top: 1rem; }
  [data-flik] { display: none; }
}
.panel.visa { display: flex; }
#meny .menyrad { display: flex; justify-content: center; gap: .5rem; margin: -.4rem 0 1rem; flex-wrap: wrap;
  button { font: inherit; padding: .3rem .8rem; background: rgba(255,255,255,.4); color: $sepia; border: 1px solid #b8956a; border-radius: 3px; cursor: pointer; } }
#fps { position: fixed; right: .5rem; bottom: .5rem; z-index: 5; background: rgba(0,0,0,.6); padding: .2rem .5rem; border-radius: 4px; font: 12px monospace; }
/* 2026-12-15 ("räkna med att man spelar det i fullskärm, mycket större"): bilden fyller fönstret i 16:9 – så bred som
   fönstret medger, eller så hög som höjden under menyraden och statusraden medger – inte längre högst 1280 punkter */
:root { --filmb: min(100vw - 1rem, (100vh - 5.4rem) * 16 / 9); }
#film { width: var(--filmb); max-width: none; display: block; margin: 0 auto; background: #000; aspect-ratio: 16 / 9; }
footer { max-width: 1280px; margin: .4rem auto; padding: 0 .8rem; font-size: .85rem; opacity: .8; display: grid; grid-template-columns: 1fr 1fr; gap: 1rem;
  pre { white-space: pre-wrap; margin: 0; } }
#meny { position: fixed; inset: 0; z-index: 10; display: flex; align-items: center; justify-content: center; background: rgba(12, 9, 6, .9);
  section { position: relative; max-height: 92vh; overflow: auto; width: min(980px, 94vw); box-sizing: border-box; padding: 2.2rem 3rem 1.6rem; color: $sepia;
    background: radial-gradient(ellipse at 50% 40%, #f8f0dc 0%, $perg 60%, #e6d6b2 100%); border: 1px solid $brun; outline: 1px solid #b8956a; outline-offset: -8px; border-radius: 3px; box-shadow: 0 10px 40px rgba(0,0,0,.7); }
  h1 { margin: 0; text-align: center; font-weight: 600; font-size: 2.6rem; letter-spacing: .08em; font-variant: small-caps; color: $sepia; }
  .undertitel { text-align: center; margin: .2rem 0 1.2rem; font-style: italic; color: $rod; font-size: 1.1rem; }
  .testamenten { display: grid; grid-template-columns: 1fr 1fr; gap: 2.4rem; }
  h2 { margin: .4rem 0 .4rem; text-align: center; font-weight: 600; font-variant: small-caps; letter-spacing: .06em; font-size: 1.3rem; color: $rod; border-bottom: 1px solid #b8956a; padding-bottom: .2rem; }
  /* uppifrån och ned i två spalter, som i en biblisk innehållsförteckning */
  .bocker { column-count: 2; column-gap: 1.2rem; margin: .4rem 0 1rem; }
  .bocker button { display: block; width: 100%; break-inside: avoid; text-align: left; background: none; border: 0; color: $sepia; font-size: 1.08rem; padding: .12rem 0; cursor: pointer; border-bottom: 1px dotted transparent; &:hover { color: $rod; border-bottom-color: $rod; } }
  .bocker button:disabled { opacity: .35; cursor: default; }
  details { margin: .6rem 0; border-top: 1px solid #b8956a; padding-top: .5rem; } summary { cursor: pointer; font-variant: small-caps; letter-spacing: .05em; font-size: 1.1rem; color: $brun; }
  .ova { display: flex; flex-wrap: wrap; gap: .4rem; margin-top: .5rem; button { background: none; color: $sepia; border: 1px solid #b8956a; border-radius: 3px; padding: .2rem .6rem; font-size: .98rem; cursor: pointer; &:hover { border-color: $rod; color: $rod; } } }
  #tillbaka { position: absolute; right: 1.2rem; top: 1rem; background: none; border: 0; color: $brun; font-size: 1.05rem; cursor: pointer; &:hover { color: $rod; } }
  .styr { font-size: .92rem; color: #5a4632; margin: .3rem 0; } }
#redpanel { position: fixed; right: .6rem; top: 3.2rem; width: 17rem; max-height: 80vh; overflow: auto; z-index: 8; background: #2a231c; border: 2px solid #ffd75e; border-radius: 10px; padding: .6rem .8rem;
  h3 { margin: 0 0 .4rem; } input { width: 100%; box-sizing: border-box; padding: .3rem; margin-bottom: .4rem; }
  #katalog { display: flex; flex-wrap: wrap; gap: .25rem; } button { background: #3a332c; color: $ljus; border: 1px solid #6a5a48; border-radius: 6px; padding: .25rem .5rem; cursor: pointer; &:hover { background: #4a4038; } }
  .hjalp { font-size: .8rem; opacity: .8; } .knappar { display: flex; flex-wrap: wrap; gap: .25rem; margin: .4rem 0; }
  textarea { width: 100%; box-sizing: border-box; height: 7rem; font: 11px monospace; } }
#kartvy { position: fixed; inset: 0; z-index: 12; background: #1d1a17; display: flex; flex-direction: column;
  .kartrad { display: flex; gap: .4rem; align-items: center; padding: .4rem .6rem; span { flex: 1; opacity: .75; font-size: .9rem; }
    button { background: #3a332c; color: $ljus; border: 1px solid #6a5a48; border-radius: 6px; padding: .3rem .8rem; font-size: .95rem; cursor: pointer; &:hover { background: #4a4038; } } }
  #kartsvg { flex: 1; width: 100%; display: block; cursor: grab; user-select: none; } }
// ---- pekskärm (2026-12-15) ----
.dold, #pek, #pekrad, #vrid, .pektext { display: none; }
body.pek .pektext { display: block; }
// mätaren (WebGL-sidan visar den från start) uppe till vänster, under statusraden – inte under knapparna
// mätaren (WebGL-sidan visar den från start): liggande uppe till vänster under statusraden, stående nere till vänster –
// aldrig under knapparna eller över huvudraden; tangenthjälpen i sidfoten betyder inget på en pekskärm
body.pek #fps { left: calc(.5rem + env(safe-area-inset-left)); right: auto; max-width: 42vw; white-space: normal; font-size: 10px; pointer-events: none; z-index: 9; }
body.pek footer { display: none; }
// liggande: spelets versruta ligger uppe till vänster – statusraden och mätaren nere till vänster (mätaren ovanför)
@media (orientation: landscape) { body.pek #fps { top: auto; bottom: calc(2.3rem + env(safe-area-inset-bottom)); } }
@media (orientation: portrait) { body.pek #fps { top: auto; bottom: calc(.4rem + env(safe-area-inset-bottom)); } }
body.pek { overscroll-behavior: none; -webkit-user-select: none; user-select: none; -webkit-touch-callout: none; -webkit-tap-highlight-color: transparent; }
body.pek #film, body.pek #kartsvg, #pek, #pekrad { touch-action: none; }
/* 2026-12-15: med mus i pekläget startade webbläsaren ett textval eller drag, fångsten släpptes och spaken hoppade tillbaka */
#pek, #pek *, #pekrad, #pekrad * { user-select: none; -webkit-user-select: none; -webkit-user-drag: none; }
header { overflow-x: auto; scrollbar-width: none; &::-webkit-scrollbar { display: none; } }
body.pek #pek { display: block; position: fixed; inset: 0; z-index: 7; pointer-events: none; }
#spakyta { position: absolute; left: 0; bottom: 0; width: 42%; height: 65%; pointer-events: auto; }
#spakbas { display: none; position: absolute; width: 124px; height: 124px; margin: -62px 0 0 -62px; border-radius: 50%; background: rgba(246,239,224,.16); border: 2px solid rgba(246,239,224,.45); pointer-events: none; }
#spakknopp { position: absolute; left: 35px; top: 35px; width: 50px; height: 50px; border-radius: 50%; background: rgba(246,239,224,.7); }
#pekknappar { position: absolute; right: calc(.8rem + env(safe-area-inset-right)); bottom: calc(.8rem + env(safe-area-inset-bottom)); display: grid; grid-template-columns: repeat(3, 64px); gap: .5rem; direction: rtl; pointer-events: auto; }
.pekknapp { direction: ltr; width: 64px; height: 64px; border-radius: 50%; border: 2px solid rgba(246,239,224,.55); background: rgba(29,26,23,.45); color: $ljus; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 0; touch-action: none;
  .ikon { font-size: 1.5rem; line-height: 1; } .ord { font-size: .6rem; opacity: .85; }
  &.nere { background: rgba(255,215,94,.55); border-color: #ffd75e; } }
#pekrad { position: fixed; top: calc(.35rem + env(safe-area-inset-top)); right: calc(.4rem + env(safe-area-inset-right)); z-index: 8; flex-direction: column; align-items: flex-end; gap: .3rem;
  .rad { display: flex; gap: .3rem; } .mer { display: none; flex-direction: column; align-items: stretch; } &.visa_mer .mer { display: flex; }
  button { width: 48px; height: 48px; border-radius: 10px; border: 1px solid rgba(246,239,224,.4); background: rgba(29,26,23,.7); color: $ljus; font-size: 1.45rem; padding: 0; }
  /* den utfällda raden: ikon och text, så att man ser vad knappen gör ("Mus och tangenter" går ur pekläget) */
  .mer button { width: auto; height: 44px; display: flex; align-items: center; gap: .5rem; padding: 0 .8rem; font-size: 1rem; text-align: left; } .mer button .ikon { font-size: 1.35rem; } }
#vrid { position: fixed; inset: 0; z-index: 15; background: rgba(20,16,12,.94); align-items: center; justify-content: center; text-align: center; padding: 2rem;
  .stor { font-size: 4rem; margin: 0; } button { margin-top: 1rem; background: #3a332c; color: $ljus; border: 1px solid #6a5a48; border-radius: 8px; padding: .6rem 1.2rem; font-size: 1rem; } }
// liggande på pekskärm (eller helskärm): bilden fyller skärmen, sidans rader göms, raden överst tar över
@media (orientation: landscape) {
  body.pek { header, footer { display: none; } #film { position: fixed; inset: 0; width: 100vw; height: 100vh; height: 100dvh; max-width: none; aspect-ratio: auto; margin: 0; } #pekrad { display: flex; }
    #rad { position: fixed; top: auto; bottom: calc(.4rem + env(safe-area-inset-bottom)); left: calc(.6rem + env(safe-area-inset-left)); max-width: 48vw; margin: 0; padding: .1rem .5rem; z-index: 6; font-size: .8rem; background: rgba(0,0,0,.45); border-radius: 6px; pointer-events: none; } }
}
@media (orientation: portrait) {
  body.pek:not(.staende) #vrid { display: flex; }
  body.pek #spakyta { height: 45%; }
}
body.hel { header, footer { display: none; } #film { position: fixed; inset: 0; width: 100vw; height: 100vh; height: 100dvh; max-width: none; aspect-ratio: auto; margin: 0; } #pekrad { display: flex; } }
/* 2026-12-15: muspekaren döljs över bilden (siktet är spelets hårkors); utvecklarraden bara med F9 */
body:not(.pek) #film { cursor: none; }
footer { display: none; } body.utv footer { display: block; }
.zoom { display: inline-flex; align-items: center; gap: 0; border: 1px solid rgba(200,160,80,.4); border-radius: 4px; overflow: hidden;
  button { border: 0; border-radius: 0; padding: .35rem .7rem; } span { padding: 0 .4rem; font-size: .85rem; opacity: .8; } }
"#)?;
// böckerna i menyn: alla 66 i boklistans ordning (GT till och med MAL), namnen ur bocker.tsv
let bocker_tsv = read("../../bibel/data/bocker.tsv")?;
let alla: Vec<(String, String)> = bocker_tsv.lines().filter_map(|l| { let c: Vec<&str> = l.split('\t').collect(); (c.len() >= 2).then(|| (c[0].to_string(), c[1].to_string())) }).collect();
let delning = alla.iter().position(|(k, _)| k == "MAT").unwrap_or(alla.len());
let (gt_bocker, nt_bocker) = alla.split_at(delning);
for (kod, namn) in &alla { check!(manus_i_sidan.iter().any(|m| m.0 == *kod), "{namn} ({kod}) saknas i ut/manus – menyn skulle öppna en bok som inte finns i filen (MANUS=1)"); }
let sida = html! {
    (DOCTYPE)
    html lang="sv" {
        head { meta charset="utf-8"; meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no,viewport-fit=cover"; meta name="mobile-web-app-capable" content="yes"; meta name="apple-mobile-web-app-capable" content="yes"; meta name="apple-mobile-web-app-status-bar-style" content="black-translucent"; meta name="theme-color" content="#1d1a17"; title { "Seriebibelspelet" (if snabb { " (snabbygge – mät inte bildtakten)" } else { "" }) } style { (PreEscaped(fonter.as_str())) } style { (PreEscaped(stil)) } }
        body {
            script { (PreEscaped(tidig_js.as_str())) }
            header {
                button id="menyknapp" { "☰ Meny" }
                select id="kapitel" {}
                div class="mitt" { button id="forra" title="Föregående vers (←)" { "◀" } button id="spela" { "▶ Spela" } button id="nasta" title="Nästa vers (Enter)" { "▶" } }
                div class="hoger" { span class="zoom" { button id="langre" title="Zooma ut (−)" { "－" } span { "Zoom" } button id="narmare" title="Zooma in (+)" { "＋" } } button id="kartknapp" title="Karta (M)" { "Karta" } button id="helskarm" title="Helskärm" { "⛶" } button id="mer" title="Mer" { "⋯" }
                div id="mer_lista" { button id="valj" { "Välj figur (Tab)" } button id="slapp" { "Släpp figur (Esc)" } button id="lank_vers" { "Kopiera länk till versen" } button id="lank_bild" { "Kopiera länk till ögonblicket" } button id="textstorlek" { "Text: normal (T)" } button id="peklage" { "Pekläge (pekskärm)" } button id="matare" class="dold" { "Mätaren" } button id="mer_install" { "⚙ Inställningar" } }
                }
            }
            div id="titel" {
                div class="himmel" {} div class="berg b1" {} div class="berg b2" {} div class="sol" {}
                section class="titelruta" {
                    p class="fore" { "Hela Bibeln · vers för vers" }
                    h1 { "Seriebibelspelet" }
                    p class="undertitel" { "Varje vers ordagrant ur Svenska Reformationsbibeln" }
                    nav class="titelval" {
                        button id="t_fortsatt" class="huvud" style="display:none" disabled { "▶  Fortsätt där du slutade" }
                        button id="t_borja" class="huvud" disabled { "▶  Börja med Markus" }
                        button id="t_bok" disabled { "📖  Välj bok" }
                        button id="t_install" { "⚙  Inställningar" }
                        button id="t_hjalp" { "❔  Hur man spelar" }
                        button id="t_om" { "ℹ  Om spelet" }
                    }
                    p class="laddar" id="t_laddar" { "Laddar spelet …" }
                }
                p class="titelfot" { "Version " (version) }
            }
            div id="panel" class="panel" { section {
                button class="stang" data-stang="panel" { "✕" }
                div data-flik="install" {
                    h2 { "Inställningar" }
                    div class="rad" { span { "Textstorlek i bilden" } button id="i_text" { "normal" } }
                    div class="rad" { span { "Spela av sig själv när en bok öppnas" } button id="i_auto" { "på" } }
                    div class="rad" { span { "Uppläsning (Lukas 1–3, via YouTube)" } button id="i_uppl" { "på" } }
                    div class="rad" { span { "Orden kommer så här långt före rösten" } button id="i_fore" { "0,25 s" } }
                    div class="rad" { span { "Pekskärmskontroller" } button id="i_pek" { "byt" } }
                    div class="rad" { span { "Skärpa" } button id="i_skarpa" { "högsta" } }
                    p class="not" id="i_skarpa_matt" { "" }
                    div class="rad" { span { "Oskärpa i bakgrunden (B)" } button id="i_osk" { "på" } }
                    div class="rad" { span { "KLAD-målade figurer i filmen" } button id="i_klad" { "på" } }
                    div class="rad" { span { "Visa bildtakt (F)" } button id="i_fps" { "av" } }
                    div class="rad" { span { "Hackloggen: var bilden hackade" } button id="i_hack" { "kopiera" } }
                    div class="rad" { span { "Helskärm" } button id="i_hel" { "⛶" } }
                    p class="not" { "Inställningarna sparas i webbläsaren." }
                }
                div data-flik="hjalp" {
                    h2 { "Hur man spelar" }
                    ol class="steg" {
                        li { b { "Välj en bok." } " Spelet visar varje vers i ordning, med texten överst i bilden." }
                        li { b { "Låt det gå eller ta över." } " Enter eller ▶ tar nästa vers, ◀ går tillbaka, P pausar." }
                        li { b { "Gå omkring." } " En figur är vald från början (aldrig Jesus). Tab väljer en annan, Esc släpper. " (hjalp) }
                        li { b { "Titta närmare." } " Hjulet eller + och − zoomar, M visar kartan, PgUp/PgDn byter kapitel." }
                    }
                    p class="not pektext" { "Pekskärm: " (hjalp_pek) }
                }
                div data-flik="om" {
                    h2 { "Om spelet" }
                    p { "Seriebibelspelet visar hela Bibeln som ett spel: varje vers står ordagrant på skärmen, och figurerna gör det texten säger. Texten är alltid sanningen – blir bilden fel, gäller texten." }
                    p { "Gud syns aldrig i bild, bara som röst eller ljus. Jesus kan inte väljas som spelfigur." }
                    p class="not" { "Bibeltext: Svenska Reformationsbibeln, med tillstånd. Ikoner och data ur öppna källor (se kreditfilen)." }
                }
            } }
            div id="meny" { section {
                button id="tillbaka" { "✕ Stäng" }
                div class="menyrad" { button id="m_titel" { "⌂ Titelskärmen" } button id="m_install" { "⚙ Inställningar" } button id="m_hjalp" { "❔ Hur man spelar" } }
                h1 { "Seriebibelspelet" }
                p class="undertitel" { "Varje vers ordagrant ur Svenska Reformationsbibeln" }
                div class="testamenten" {
                    div { h2 { "Gamla testamentet" } div class="bocker" { @for (kod, namn) in gt_bocker { button data-bok=(kod) { (namn) } } } }
                    div { h2 { "Nya testamentet" } div class="bocker" { @for (kod, namn) in nt_bocker { button data-bok=(kod) { (namn) } } } }
                }
                details { summary { "KLAD-scener: 85 scener att spela i" }
                    p class="styr" { "Gå, hoppa och ta upp saker som vanligt. Tab byter figur – också till djuren. Hjulet zoomar in." }
                    div class="ova" { @for (i, (_, namn)) in dockor::SCENER.iter().enumerate() { button data-scen=(i) { (namn) } } } }
                details { summary { "Effekterna i scenerna" }
                    p class="styr" { "Går till versen i boken. Därifrån fortsätter filmen som vanligt." }
                    div class="ova" { @for (namn, bok, k, v) in effekter::VISA { button data-effekt=(bok) data-vers=(format!("{k}:{v}")) { (namn) } } } }
                details { summary { "Kortkommandon" }
                    p class="styr" { "Spelet går av sig självt; du kan när som helst ta en figur och gå omkring (Jesus kan inte väljas)." }
                    p class="styr" { "En figur är vald från början (aldrig Jesus) · Tab: välj en annan · Esc: släpp figuren · T: textstorlek · " (hjalp) " · hjulet eller +/−: zooma · Enter: nästa · P: paus · PgUp/PgDn: kapitel · M: karta" }
                    p class="styr pektext" { "Pekskärm: " (hjalp_pek) " · ⛶: helskärm" } }
                details { summary { "Öva och prov" }
                    div class="ova" { button id="ovning" { "1. Gå, hoppa, ta upp" } button id="ovning_klattra" { "2. Klättra upp på taket" } @for (i, (namn, _)) in banor::BANOR.iter().enumerate() { button data-bana=(i) { (namn) } } }
                    p class="styr" id="version" { "F2 i en övning: nivåredigeraren · F9: utvecklarraden · Version: " (version) " · " span id="pekinfo" {} } }
            } }
            div id="fps" style="display:none" {}
            div id="pek" {
                div id="spakyta" {}
                div id="spakbas" { div id="spakknopp" {} }
                div id="pekknappar" { @for h in kontroller::HANDLINGAR.iter().filter(|h| !h.pek.is_empty()) { button class="pekknapp" data-bit=(h.bit) title=(h.namn) { span class="ikon" { (h.pek) } span class="ord" { (h.namn.split(' ').next().unwrap_or("")) } } } }
            }
            div id="pekrad" {
                div class="rad" { @for (id, ikon, text, _) in kontroller::PEKRAD.iter().filter(|k| k.3) { button data-klick=(id) title=(text) aria-label=(text) { (ikon) } } button id="pekmer" title="Mer" aria-label="Mer" { "⋯" } }
                div class="rad mer" { @for (id, ikon, text, _) in kontroller::PEKRAD.iter().filter(|k| !k.3) { button data-klick=(id) title=(text) aria-label=(text) { span class="ikon" { (ikon) } span { (text) } } } }
            }
            div id="vrid" { div { p class="stor" { "⟳" } p { "Vrid telefonen till liggande – då fyller spelet skärmen." } button id="staende" { "Spela stående ändå" } } }
            div id="redpanel" style="display:none" {
                h3 { "Nivåredigerare" }
                input id="sok" type="search" placeholder="Sök (sten, låda, hus, kruka, flagga …)";
                div id="katalog" { @for (i, p) in katalog::KATALOG.iter().enumerate() { button data-i=(i) data-sok=(format!("{} {} {}", p.namn, p.ord, p.kod).to_lowercase()) { (p.namn) } } }
                p class="hjalp" { "Klicka på något för att välja det, dra för att flytta. Hjulet: höjd på valt block. Nytt sätts där musen pekar." }
                div class="knappar" { button id="red_spela" { "▶ Spela (F2)" } button id="red_angra" { "↶ Ångra" } button id="red_bort" { "✕ Ta bort" } button id="red_skicka" { "Skicka" } button id="red_foresla" { "Föreslå" } }
                div id="red_forslag" class="knappar" {}
                textarea id="red_ut" readonly placeholder="Tryck Skicka – texten kopieras och kan klistras in i chatten" {}
            }
            svg id="film" xmlns="http://www.w3.org/2000/svg" viewBox=(format!("0 0 {w} {h}")) { defs id="defs" {} g id="scen" { g {} g {} g {} g {} g {} } }
            div id="rad" { span id="status" { "Laddar …" } }
            footer {
                div { "Nästa/Enter: nästa takt · ◀: en takt bakåt · P: spela/pausa · Tab: välj figur (Jesus kan inte väljas) · Esc: släpp · T: textstorlek · den valda: " (hjalp) " · +/− eller hjulet: zooma · PgUp/PgDn eller listan: byt kapitel · M: karta" br; "Vald: " span id="valt" {} }
                div { "Dina flyttar (rättelser som kan läggas på manuset):" pre id="rattelser" {} }
            }
            div id="kartvy" style="display:none" {
                div class="kartrad" { button id="karta_hem" { "⌖ Versen" } button id="karta_in" { "＋" } button id="karta_ut" { "－" } span { "Dra för att flytta · hjulet zoomar · M eller Esc stänger" } button id="karta_stang" { "✕ Stäng" } }
                svg id="kartsvg" xmlns="http://www.w3.org/2000/svg" {}
            }
            script id="wasm" type="application/octet-stream" { (b64) }
            @for (bok, data) in &manus_i_sidan { script id=(format!("manus-{bok}")) type="application/octet-stream" { (data) } }
            script { (PreEscaped(js)) }
        }
    }
};
std::fs::create_dir_all("ut")?;
write("ut/spelet_svg.html", &sida.into_string())?;
let _ = std::fs::remove_file("ut/spelet.zip");
println!("ut/spelet_svg.html: wasm {} KB ({} KB packat), sida {} KB; varav manus {} böcker {manus_kb} KB{}", rå.len() / 1024, wasm.len() / 1024, std::fs::metadata("ut/spelet_svg.html")?.len() / 1024, manus_i_sidan.len(), if manus_aktuellt { " oförändrade (MANUS=1 gör om)" } else { "" });
