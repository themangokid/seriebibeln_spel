//! gen: bridge: uppläsningen – design/upplasning.rs → sidans JavaScript (YouTubes inbäddade spelare, versernas tider, Synka)
#[path = "../design/upplasning.rs"] mod upplasning;
pub fn js() -> String {
    use upplasning::*; let tider = TIDER.iter().map(|t| format!("\"{}:{}\":{}", t.0, t.1, t.2)).collect::<Vec<_>>().join(",");
    format!("var UPPL = {{ bok: {BOK:?}, video: {VIDEO:?}, kap: {KAPITEL:?}, fore: {FORE:?}, tider: {{{tider}}} }};\n{JS}")
}
const JS: &str = r#####"
// o: ex (wasm), text() (senaste texten ur wasm), bok(), visa(pa) (Spela-knappen)
function upplasning(o) {
  function las(n, d) { try { var v = localStorage.getItem(n); return v === null ? d : v; } catch (x) { return d; } }
  function spara(n, v) { try { localStorage.setItem(n, v); } catch (x) {} }
  var pa = las("uppl", "1") !== "0", fi = parseInt(las("uppl_fore", "0")) % UPPL.fore.length || 0, egna = {};
  try { egna = JSON.parse(las("uppl_tider", "{}")) || {}; } catch (x) {}
  var aktiv = false, sp = null, redo = false, gar = false, kl = 0, rep = -1, t0 = 0, vl = [], synk = false, si = -1, nr = -1, vill = 0, ruta = null, hopp = 0;
  function el(t, s, x) { var e = document.createElement(t); if (s) { e.style.cssText = s; } if (x) { e.textContent = x; } return e; }
  function sag(x) { if (ruta && ruta.rad.textContent !== x) { ruta.rad.textContent = x; } }
  function nyckel(i) { return vl[i].k + ":" + vl[i].v; }
  function ankare(i) { var n = nyckel(i); return n in egna ? egna[n] : (n in UPPL.tider ? UPPL.tider[n] : null); }
  function finns() { return vl.some(function (x, i) { return ankare(i) !== null; }); }
  // verserna och deras vikt (tecken, med paus för skiljetecken: src/lib.rs, ljudvikt)
  function verser() { vl = []; UPPL.kap.forEach(function (k) { for (var v = 1; v < 200; v++) { var w = o.ex.vers_vikt(k, v); if (w <= 0) { break; } vl.push({ k: k, v: v, w: w, t: 0 }); } }); }
  // tiden för varje vers: mellan två kända verser delas tiden efter vikten, utanför efter läsarens medelfart
  function rakna() {
    var a = [], s = 0, tid = 0, vikt = 0; vl.forEach(function (x, i) { x.c = s; s += x.w; var t = ankare(i); if (t !== null) { a.push(i); } });
    for (var j = 1; j < a.length; j++) { tid += ankare(a[j]) - ankare(a[j - 1]); vikt += vl[a[j]].c - vl[a[j - 1]].c; }
    var fart = tid > 0 && vikt > 0 ? vikt / tid : 16; var b = a.length ? a[0] : 0, tb = a.length ? ankare(b) : 0;
    vl.forEach(function (x, i) { var f = -1, e = -1; for (var j = 0; j < a.length; j++) { if (a[j] <= i) { f = a[j]; } else { e = a[j]; break; } }
      if (f < 0) { x.t = Math.max(0, tb - (vl[b].c - x.c) / fart); } else if (e < 0) { x.t = ankare(f) + (x.c - vl[f].c) / fart; } else { x.t = ankare(f) + (ankare(e) - ankare(f)) * (x.c - vl[f].c) / (vl[e].c - vl[f].c); } });
    vl.forEach(function (x, i) { x.slut = i + 1 < vl.length ? vl[i + 1].t : x.t + x.w / fart; });
  }
  function nu(k, v) { for (var i = 0; i < vl.length; i++) { if (vl[i].k == k && vl[i].v == v) { return i; } } return -1; }
  function bygg_ruta() {
    if (ruta) { return; }
    var r = el("div", "position:fixed;right:12px;bottom:44px;z-index:20;width:280px;background:#1d1712;color:#f2e6d0;border:1px solid #6b5535;border-radius:6px;padding:8px;font:13px system-ui,sans-serif"); r.id = "uppl";
    r.spelare = el("div"); r.hallare = el("div", "width:264px;height:200px;background:#000;margin-bottom:6px"); r.hallare.appendChild(r.spelare); r.appendChild(r.hallare);
    r.rad = el("div", "min-height:34px;margin-bottom:6px;line-height:1.3"); r.appendChild(r.rad);
    var rad = el("div", "display:flex;gap:6px;flex-wrap:wrap"); r.appendChild(rad);
    function knapp(id, namn, gor) { var b = el("button", "font:inherit;padding:4px 8px;cursor:pointer", namn); b.id = id; b.addEventListener("click", function () { gor(); b.blur(); }); rad.appendChild(b); return b; }
    r.nu = knapp("uppl_nu", "Nu!", tryck); r.nu.style.fontWeight = "bold"; r.angra = knapp("uppl_angra", "Ångra", angra);
    r.synka = knapp("uppl_synka", "Synka", function () { if (synk) { synk_slut(); } else { synk_start(); } });
    knapp("uppl_kopiera", "Kopiera tiderna", kopiera); knapp("uppl_stang", "✕", stang);
    document.body.appendChild(r); ruta = r; synk_visa();
  }
  function synk_visa() { if (ruta) { ruta.nu.style.display = ruta.angra.style.display = synk ? "" : "none"; ruta.synka.textContent = synk ? "Klar" : "Synka"; } }
  function ord(i) { o.ex.vers_borjan(vl[i].k, vl[i].v); return o.text(); }
  function synk_text() { sag(si + 1 < vl.length ? "Tryck Nu! (eller Enter) när han börjar läsa " + nyckel(si + 1) + ": ”" + ord(si + 1) + " …”" : "Alla verser är synkade."); }
  // synka: en tryckning i början av varje vers. Från den vers man är på, så att man kan göra om en bit
  function synk_start() { var har = finns(); synk = true; si = har ? Math.max(0, nr) : -1; for (var i = si + 1; i < vl.length; i++) { if (nyckel(i) in egna) { delete egna[nyckel(i)]; } } synk_visa(); synk_text(); }
  function synk_slut() { synk = false; rakna(); synk_visa(); sag(""); }
  function tryck() { if (!synk || !redo || si + 1 >= vl.length) { return; } si = si + 1; egna[nyckel(si)] = Math.max(0, Math.round((sp.getCurrentTime() - 0.15) * 100) / 100); /* 0,15 s: tiden det tar att trycka */ spara("uppl_tider", JSON.stringify(egna)); rakna(); synk_text(); if (si + 1 >= vl.length) { synk_slut(); } }
  function angra() { if (!synk || si < 0) { return; } delete egna[nyckel(si)]; spara("uppl_tider", JSON.stringify(egna)); si = si - 1; rakna(); sok(si >= 0 ? vl[si].t : 0); synk_text(); }
  function kopiera() { var r = []; vl.forEach(function (x, i) { var t = ankare(i); if (t !== null) { r.push("(" + x.k + ", " + x.v + ", " + t.toFixed(2) + ")"); } }); var s = r.join(", "); function klart() { sag(r.length + " tider kopierade."); }
    function reserv() { var a = el("textarea"); a.value = s; document.body.appendChild(a); a.select(); document.execCommand("copy"); a.remove(); klart(); }
    if (navigator.clipboard && navigator.clipboard.writeText) { navigator.clipboard.writeText(s).then(klart, reserv); } else { reserv(); } }
  function sok(t) { kl = t; rep = -1; hopp = performance.now(); if (redo) { sp.seekTo(t, true); } }
  function skapa() {
    if (sp || !aktiv) { return; }
    sp = new YT.Player(ruta.spelare, { width: 264, height: 200, videoId: UPPL.video, playerVars: { autoplay: vill ? 1 : 0, start: Math.floor(kl), playsinline: 1, rel: 0 },
      events: { onReady: function () { redo = true; sp.seekTo(kl, true); if (vill) { sp.playVideo(); } else { sp.pauseVideo(); } setTimeout(function () { if (aktiv && vill && !gar) { sag("Tryck på ▶ i videon för att starta uppläsningen."); } }, 2500); },
        onStateChange: function (e) { if (!aktiv) { return; } if (e.data == 1) { gar = true; vill = 1; o.visa(true); if (synk) { synk_text(); } else { sag(""); } } else if (e.data == 2 || e.data == 0) { gar = false; vill = 0; o.visa(false); } else { gar = false; } },
        onError: function (e) { gar = false; sag(e.data == 101 || e.data == 150 ? "Den som äger videon tillåter inte att den spelas på andra sidor." : e.data == 153 ? "YouTube kräver att spelet öppnas från en adress, inte som fil." : "Videon gick inte att spela (fel " + e.data + ")."); slapp(); } } });
  }
  // utan ljud går spelet som vanligt igen
  function slapp() { o.ex.ljud(0, 0, 0); aktiv = false; o.visa(true); }
  function hamta() {
    if (window.YT && YT.Player) { skapa(); return; }
    if (location.protocol == "file:") { sag("Uppläsningen kräver att spelet öppnas från en adress (http), inte som fil. Spelet går utan ljud."); slapp(); return; }
    var fore = window.onYouTubeIframeAPIReady; window.onYouTubeIframeAPIReady = function () { if (fore) { fore(); } skapa(); };
    if (!document.getElementById("yt_api")) { var s = el("script"); s.id = "yt_api"; s.src = "https://www.youtube.com/iframe_api"; s.onerror = function () { s.remove(); sag("Ingen kontakt med YouTube. Spelet går utan ljud."); slapp(); }; document.head.appendChild(s); }
  }
  function stang() { if (aktiv) { o.ex.ljud(0, 0, 0); } aktiv = false; gar = false; redo = false; synk = false; nr = -1; if (sp) { try { sp.destroy(); } catch (x) {} sp = null; } if (ruta) { ruta.remove(); ruta = null; } }
  // boken eller kapitlet byttes: är vi i uppläsningen startar den i versen vi står på
  function byt(auto) {
    var k = o.ex.kapitel_nu(); if (!pa || o.bok() != UPPL.bok || UPPL.kap.indexOf(k) < 0) { stang(); return; }
    verser(); rakna(); var i = nu(k, o.ex.vers_nu()); if (i < 0) { stang(); return; }
    bygg_ruta(); aktiv = true; nr = i; vill = auto ? 1 : 0; t0 = performance.now(); if (!finns()) { synk = true; si = -1; synk_visa(); synk_text(); sok(0); } else { if (synk) { synk_slut(); } sok(vl[i].t); } o.ex.ljud(vl[synk ? 0 : i].k, vl[synk ? 0 : i].v, 0);
    if (redo) { if (vill) { sp.playVideo(); } } else { hamta(); }
  }
  function bild() {
    if (!aktiv) { return; } var t = performance.now(), dt = Math.min(0.25, (t - t0) / 1000); t0 = t;
    if (redo) { if (gar) { kl += dt; } var r = sp.getCurrentTime() || 0; if (r !== rep && t - hopp > 400) { rep = r; var e = r - kl; if (Math.abs(e) > 0.35) { kl = r; } else { kl += e * 0.15; } } }
    var T = kl + UPPL.fore[fi] / 1000, i = 0; while (i + 1 < vl.length && vl[i + 1].t <= T) { i++; } if (synk) { i = Math.max(0, Math.min(i, si)); }
    var a = synk && si < 0 ? 0 : Math.max(0, Math.min(1, (T - vl[i].t) / Math.max(0.3, vl[i].slut - vl[i].t))); nr = i;
    if (!synk && i == vl.length - 1 && T > vl[i].slut + 0.6) { var forts = gar; stang(); if (forts) { o.visa(true); } return; }
    o.ex.ljud(vl[i].k, vl[i].v, a);
  }
  // nästa och förra versen; false: uppläsningen är inte igång
  function steg(n) { if (!aktiv) { return false; } if (synk) { if (n > 0) { tryck(); } else { angra(); } return true; } var i = nr + n; if (i < 0) { i = 0; } if (i >= vl.length) { stang(); return false; } nr = i; sok(vl[i].t); return true; }
  function spela(x) { if (!aktiv) { return; } vill = x ? 1 : 0; if (redo) { if (x && !gar) { sp.playVideo(); } else if (!x && gar) { sp.pauseVideo(); } } }
  function installningar() { var b = document.getElementById("i_uppl"), f = document.getElementById("i_fore"); b.textContent = pa ? "på" : "av"; f.textContent = (UPPL.fore[fi] / 1000).toFixed(2).replace(".", ",") + " s"; }
  document.getElementById("i_uppl").addEventListener("click", function () { pa = !pa; spara("uppl", pa ? "1" : "0"); installningar(); if (o.bok()) { if (pa) { byt(false); } else { var g = gar; stang(); if (g) { o.visa(true); } } } });
  document.getElementById("i_fore").addEventListener("click", function () { fi = (fi + 1) % UPPL.fore.length; spara("uppl_fore", String(fi)); installningar(); });
  installningar();
  return { byt: byt, bild: bild, steg: steg, spela: spela, prov: function () { return { aktiv: aktiv, kl: kl, nr: nr, synk: synk, vl: vl, redo: redo }; } };
}
"#####;
