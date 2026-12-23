#!/usr/bin/env rx
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
---
//! prov: uppläsningen i den färdiga sidan med en låtsasspelare i stället för YouTubes: synka verserna, spela, nästa vers, paus, stäng av
#[path = "webblasare_gl.rs"] mod webblasare;
let mut f = webblasare::Flik::oppna("ut/spelet.html", 1280, 860).map_err(Error::msg)?; let sov = |s: f64| std::thread::sleep(std::time::Duration::from_secs_f64(s));
f.vanta("typeof fxP !== 'undefined' && fxP !== null && window.uppl_prov", 40.0).map_err(Error::msg)?;
let falsk = "(window.YT = { Player: function (e, o) { var s = this; s.t = 0; s.g = false; s.s0 = 0; s.getCurrentTime = function () { return Math.floor((s.t + (s.g ? (performance.now() - s.s0) / 1000 : 0)) * 5) / 5; }; s.playVideo = function () { if (!s.g) { s.g = true; s.s0 = performance.now(); o.events.onStateChange({ data: 1 }); } }; s.pauseVideo = function () { s.t = s.getCurrentTime(); s.g = false; o.events.onStateChange({ data: 2 }); }; s.seekTo = function (x) { s.t = x; s.s0 = performance.now(); }; s.destroy = function () {}; window.falsk = s; setTimeout(function () { o.events.onReady(); }, 200); } }, 1)";
f.varde(falsk).map_err(Error::msg)?;
let mut v = |f: &mut webblasare::Flik, js: &str| -> Result<String> { Ok(f.varde(js).map_err(Error::msg)?.to_string()) };
v(&mut f, "(document.querySelector('#meny button[data-bok=LUK]').click(), 1)")?; sov(4.0); f.skarmbild("/tmp/u0.png").map_err(Error::msg)?;
let lage = "(function(){ var p = uppl_prov.prov(); return 'aktiv ' + p.aktiv + ' synk ' + p.synk + ' klocka ' + p.kl.toFixed(1) + ' vers ' + (p.nr >= 0 ? p.vl[p.nr].k + ':' + p.vl[p.nr].v : '-') + ' knapp ' + document.getElementById('spela').textContent + ' | ' + (document.getElementById('uppl') ? document.getElementById('uppl').rad.textContent : 'ingen ruta'); })()";
println!("start      {}", v(&mut f, lage)?);
for i in 0..4 { v(&mut f, "(document.getElementById('uppl_nu').click(), 1)")?; sov(3.0); println!("tryck {}    {}", i + 1, v(&mut f, lage)?); }
v(&mut f, "(document.getElementById('uppl_synka').click(), 1)")?; println!("tider      {}", v(&mut f, "localStorage.getItem('uppl_tider')")?);
v(&mut f, "(falsk.seekTo(uppl_prov.prov().vl[1].t), 1)")?; sov(1.5); f.skarmbild("/tmp/u1.png").map_err(Error::msg)?; println!("spelar     {}", v(&mut f, lage)?);
v(&mut f, "(document.getElementById('nasta').click(), 1)")?; sov(1.0); println!("nästa      {}", v(&mut f, lage)?);
v(&mut f, "(document.getElementById('spela').click(), 1)")?; sov(0.5); let a = v(&mut f, lage)?; sov(1.5); println!("paus       {a}\n  1,5 s sen {}", v(&mut f, lage)?);
v(&mut f, "(document.getElementById('spela').click(), 1)")?; sov(1.0); println!("igång      {}", v(&mut f, lage)?);
v(&mut f, "(function(){ var k = document.getElementById('kapitel'); k.value = 3; k.dispatchEvent(new Event('change')); return 1; })()")?; sov(3.0); f.skarmbild("/tmp/u2.png").map_err(Error::msg)?; println!("kapitel 3  {}", v(&mut f, lage)?);
v(&mut f, "(document.getElementById('i_uppl').click(), 1)")?; sov(1.0); println!("avslagen   {} / {}", v(&mut f, lage)?, v(&mut f, "document.getElementById('i_uppl').textContent")?);
println!("js-fel {:?}", f.js_fel());
