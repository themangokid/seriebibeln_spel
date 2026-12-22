#!/usr/bin/env rx
//! Musen och himlen i den färdiga sidan, med riktiga musknappar: siktet syns utan vald figur, hjulet zoomar, ctrl + klick lämnar inte
//! kameran fast i musen, och himlen får tillbaka sina färger efter en nattscen. Bilderna: /tmp/mus-N.png. `rx dev/mus_prov.rs`
---
[dependencies]
tungstenite = "0.24"
serde_json = "1"
base64 = "0.22"
image = "0.25"
---
#[path = "webblasare_gl.rs"] mod webblasare;
use serde_json::json;
fn mus(f: &mut webblasare::Flik, typ: &str, x: f64, y: f64, knapp: &str, nere: u32, mod_: u32, hjul: f64) { f.anrop("Input.dispatchMouseEvent", json!({"type": typ, "x": x, "y": y, "button": knapp, "buttons": nere, "modifiers": mod_, "clickCount": if typ == "mouseMoved" || typ == "mouseWheel" { 0 } else { 1 }, "deltaX": 0, "deltaY": hjul})).unwrap(); }
fn bild(f: &mut webblasare::Flik, n: &str) -> image::RgbImage { let p = format!("/tmp/mus-{n}.png"); f.skarmbild(&p).unwrap(); image::open(&p).unwrap().to_rgb8() }
/// hur mycket marken och folket skiljer mellan två bilder (0–255 i medeltal)
fn skillnad(a: &image::RgbImage, b: &image::RgbImage) -> f64 { let (mut s, mut n) = (0.0, 0.0); for y in (330..500).step_by(3) { for x in (260..1000).step_by(3) { for k in 0..3 { s += (a.get_pixel(x, y)[k] as f64 - b.get_pixel(x, y)[k] as f64).abs(); n += 1.0; } } } s / n }
let vila = |ms: u64| std::thread::sleep(std::time::Duration::from_millis(ms));
let mut f = webblasare::Flik::oppna("ut/spelet.html?bok=EXO&vers=14:24", 1280, 760).map_err(Error::msg)?;
f.vanta("typeof fxP !== 'undefined' && fxP !== null", 40.0).map_err(Error::msg)?; vila(4000); bild(&mut f, "0natt");
// himlen: från natten till dagen, samma sida
f.varde("(document.querySelector('#meny button[data-effekt=\"EXO\"][data-vers=\"16:13\"]').click(), 1)").map_err(Error::msg)?; vila(7000);
let dag = bild(&mut f, "1dag"); let h = dag.get_pixel(1000, 190); println!("himlen efter natten: {h:?}"); check!(h[2] > 140 && h[2] > h[0], "himlen är fortfarande mörk: {h:?}");
// stoppa filmen; ingen vald figur; siktet
f.varde("(spela(false), 1)").map_err(Error::msg)?;
mus(&mut f, "mouseMoved", 700.0, 300.0, "none", 0, 0, 0.0); vila(700); let a = bild(&mut f, "2sikte"); mus(&mut f, "mouseMoved", 500.0, 300.0, "none", 0, 0, 0.0); vila(700); let b = bild(&mut f, "3sikte");
let ljus = |i: &image::RgbImage, x: u32, y: u32| (0..26).any(|d| { let p = i.get_pixel(x - 13 + d, y - 1); p[0] > 205 && p[1] > 205 && p[2] > 205 }); println!("siktet: {} {}", ljus(&a, 700, 300), ljus(&b, 500, 300)); check!(ljus(&a, 700, 300) && ljus(&b, 500, 300), "siktet syns inte");
// hjulet
for _ in 0..3 { mus(&mut f, "mouseWheel", 640.0, 400.0, "none", 0, 0, -100.0); vila(60); } vila(1500); let c = bild(&mut f, "4in"); println!("hjulet in: {:.1}", skillnad(&b, &c)); check!(skillnad(&b, &c) > 4.0, "hjulet zoomar inte in");
for _ in 0..6 { mus(&mut f, "mouseWheel", 640.0, 400.0, "none", 0, 0, 100.0); vila(60); } vila(1500); let d = bild(&mut f, "5ut"); println!("hjulet ut: {:.1}", skillnad(&c, &d)); check!(skillnad(&c, &d) > 4.0, "hjulet zoomar inte ut");
// ctrl + klick (högerklick på en Mac): musen får inte dra kameran efteråt; vanlig dragning ska göra det
mus(&mut f, "mousePressed", 640.0, 400.0, "left", 1, 2, 0.0); vila(50); mus(&mut f, "mouseMoved", 900.0, 400.0, "none", 0, 0, 0.0); vila(900); let e = bild(&mut f, "6ctrl"); println!("efter ctrl + klick: {:.1}", skillnad(&d, &e)); check!(skillnad(&d, &e) < 3.0, "kameran sitter fast i musen");
mus(&mut f, "mousePressed", 640.0, 400.0, "right", 2, 0, 0.0); mus(&mut f, "mouseReleased", 640.0, 400.0, "right", 0, 0, 0.0); mus(&mut f, "mouseMoved", 800.0, 400.0, "none", 0, 0, 0.0); vila(700); let g = bild(&mut f, "7hoger"); check!(skillnad(&e, &g) < 3.0, "högerklick flyttar kameran");
mus(&mut f, "mousePressed", 640.0, 400.0, "left", 1, 0, 0.0); mus(&mut f, "mouseMoved", 840.0, 400.0, "left", 1, 0, 0.0); vila(100); mus(&mut f, "mouseReleased", 840.0, 400.0, "left", 0, 0, 0.0); vila(1500); let i = bild(&mut f, "8drag"); println!("dragning: {:.1}", skillnad(&g, &i)); check!(skillnad(&g, &i) > 3.0, "dragningen flyttar inte kameran");
check!(f.js_fel().is_empty(), "{:?}", f.js_fel()); println!("musen och himlen: ok");
