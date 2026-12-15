#!/usr/bin/env rsk
// Prov: inget som syns får saknas. Bana N (förval 3, IMPROV-Test) gås igenom åt höger; varje sekund:
//   a = spelets bild med kullning, b = samma bild utan kullning, c = det WebGL ritar (scenlistan, med delarna som ligger kvar
//   i grafikkortet – precis som i sidan), d = samma bild med originalmotiven i stället för detaljnivåerna (gen/lod.rs). a och b ritas med rsvg-convert; c rastreras direkt i Rust (`Gl::som_bild`, samma
//   regler som crispEdges – förut rsvg på en 42 MB SVG, 29 s per bild och 10–20 min för provet; jämfört 2026-12-15: högst
//   8 av 36 punkter i en ruta skiljer, gränsen är 29) – och jämförs bildpunkt för bildpunkt.
// Gränser: a och b exakt lika (ingen punkt skiljer mer än 8/255); c får inte sakna något som a har (inga fläckar
// med tydligt annan färg, minst två rutor om 6×6 i 640 punkters bredd ≈ föremål större än 24 punkter på skärmen;
// gradienter, skuggor och kanter skiljer lite, det är tillåtet). Den sämsta bilden sparas som /tmp/kull-samst.png (överst a, under c, rött = skiljer).
let bana = arg(0).unwrap_or("3".into());
let sek = env_or("SEK", "40");
sh!("cd {} && cargo build -q --profile snabb --bin webgl_prov 2>&1 | tail -3", quote(&cwd().s()))?;
println!("{}", sh!("cd {} && KULL={bana} SEK={sek} ./target/snabb/webgl_prov", quote(&cwd().s()))?);
let skiljer = |p: &image::Rgba<u8>, q: &image::Rgba<u8>| p.0.iter().zip(q.0.iter()).any(|(x, y)| (*x as i32 - *y as i32).abs() > 8);
let resultat: Vec<(String, usize, f64, usize)> = glob("/tmp/kull/*-a.svg")?.par_iter().map(|a| {
    let (b, c) = (a.s().replace("-a.svg", "-b.svg"), a.s().replace("-a.svg", "-c.rgba"));
    let png = |s: &str| { let p = s.replace(".svg", ".png"); let _ = sh!("rsvg-convert -w 640 {} -o {}", quote(s), quote(&p)); image::open(&p).map(|i| i.to_rgba8()).ok() };
    let ic = read_bytes(&c).ok().and_then(|v| image::RgbaImage::from_raw(640, 360, v));
    if let Some(i) = &ic { let _ = i.save(c.replace(".rgba", ".png")); }
    let (ia, ib) = (png(&a.s()), png(&b));
    let ab = match (&ia, &ib) { (Some(x), Some(y)) => x.pixels().zip(y.pixels()).filter(|(p, q)| skiljer(p, q)).count(), _ => usize::MAX };
    // WebGL: ett saknat föremål = en sammanhängande fläck med tydligt annan färg. Rutor om 6×6 punkter där minst 80 %
    // skiljer mer än 48/255 räknas (en pyramid ≈ tio rutor); gradienter och kanter (skuggor) skiljer mindre och spritt; himlen (blå i båda) räknas inte – WebGL tecknar dess
    // gradient i trappsteg. Ett föremål mot himlen räknas, för då är den ena punkten inte blå.
    let ac = match (&ia, &ic) { (Some(x), Some(y)) => { let (w, h) = x.dimensions(); let mut n = 0usize;
        for by in 0..h / 6 { for bx in 0..w / 6 { let mut k = 0; for yy in 0..6 { for xx in 0..6 { let (p, q) = (x.get_pixel(bx * 6 + xx, by * 6 + yy), y.get_pixel(bx * 6 + xx, by * 6 + yy)); let bla = |r: &image::Rgba<u8>| r.0[2] as i32 > r.0[0] as i32 + 20; if !(bla(p) && bla(q)) && p.0.iter().zip(q.0.iter()).any(|(m, j)| (*m as i32 - *j as i32).abs() > 48) { k += 1; } } } if k >= 29 { n += 1; } } }
        n as f64 }, _ => 1.0e9 };
    // d: originalmotiven i stället för detaljnivåerna (gen/lod.rs) – inga fläckar får skilja
    let id = png(&a.s().replace("-a.svg", "-d.svg"));
    let ad = match (&ia, &id) { (Some(x), Some(y)) => { let (w, h) = x.dimensions(); let mut n = 0usize;
        for by in 0..h / 6 { for bx in 0..w / 6 { let mut k = 0; for yy in 0..6 { for xx in 0..6 { let (p, q) = (x.get_pixel(bx * 6 + xx, by * 6 + yy), y.get_pixel(bx * 6 + xx, by * 6 + yy)); if p.0.iter().zip(q.0.iter()).any(|(m, j)| (*m as i32 - *j as i32).abs() > 48) { k += 1; } } } if k >= 29 { n += 1; } } }
        n }, _ => usize::MAX };
    (a.name(), ab, ac, ad)
}).collect();
let fel_ab: Vec<_> = resultat.iter().filter(|r| r.1 > 0).collect();
// en enstaka ruta är en skugga eller gradient som tecknas lite annorlunda; ett saknat föremål blir en klunga (pyramiden: 6)
let fel_ac: Vec<_> = resultat.iter().filter(|r| r.2 >= 2.0).collect();
let samst = resultat.iter().max_by(|x, y| x.2.total_cmp(&y.2)).unwrap();
println!("{} bilder: med/utan kullning skiljer i {}, WebGL saknar något i {} (sämst {}: {} rutor)", resultat.len(), fel_ab.len(), fel_ac.len(), samst.0, samst.2);
for r in &fel_ab { println!("  kullning {}: {} punkter", r.0, r.1); }
for r in &fel_ac { println!("  webgl {}: {} rutor", r.0, r.2); }
// den sämsta WebGL-bilden: a över c, rött där de skiljer
{ let a = format!("/tmp/kull/{}", samst.0).replace(".svg", ".png"); let c = a.replace("-a.png", "-c.png");
  if let (Ok(ia), Ok(ic)) = (image::open(&a), image::open(&c)) { let (ia, ic) = (ia.to_rgba8(), ic.to_rgba8()); let (w, h) = ia.dimensions(); let mut ut = image::RgbaImage::new(w, h * 2);
    for y in 0..h { for x in 0..w { let (p, q) = (ia.get_pixel(x, y), ic.get_pixel(x, y)); ut.put_pixel(x, y, *p); ut.put_pixel(x, y + h, if skiljer(p, q) { image::Rgba([255, 0, 0, 255]) } else { *q }); } }
    ut.save("/tmp/kull-samst.png")?; } }
let fel_ad: Vec<_> = resultat.iter().filter(|r| r.3 > 0).collect();
println!("detaljnivåerna (lätta versioner mot originalen): skiljer i {} bilder", fel_ad.len());
for r in &fel_ad { println!("  detaljnivå {}: {} rutor", r.0, r.3); }
check!(fel_ad.is_empty(), "de lätta versionerna (gen/lod.rs) ändrar något som syns");
check!(fel_ab.is_empty(), "kullningen tar bort något som syns");
check!(fel_ac.is_empty(), "WebGL ritar inte samma sak som spelet");
checks_done();
