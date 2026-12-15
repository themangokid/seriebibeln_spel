//! WebGL-grenen, steg 1: bilden som spelet skriver läses till en scenlista (src/scen.rs) och skrivs tillbaka som SVG.
//! Båda sparas (originalet utan text, och ur listan) så att dev/webgl_jamfor.rs kan jämföra dem bildpunkt för bildpunkt.
//! `webgl_prov [BOK K:V-K:V …]`: övningsbanorna och scenerna; bilderna i /tmp/webgl-NN-{a,b}.svg
use spel::scen;

fn utan_text(s: &str) -> String {
    let mut ut = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("<text") {
        ut.push_str(&rest[..i]);
        match rest[i..].find("</text>") { Some(e) => rest = &rest[i + e + 7..], None => rest = "" }
    }
    ut.push_str(rest);
    ut
}

fn main() {
    // PROV: mätprovet (design/matprov.rs) som i sidan, nativt: tid per steg för spelet (tick + SVG-text) och WebGL-bygget
    if let Ok(f) = std::env::var("ENDEL") {
        let d = std::fs::read_to_string(f).unwrap(); let mut g = spel::webgl::Gl::ny();
        for i in 0..5 { let t = std::time::Instant::now(); g.bygg(&format!("{}{}", if i % 2 == 0 { "" } else { " " }, d.trim())); println!("{:.3} ms", t.elapsed().as_secs_f64() * 1000.0); }
        return;
    }
    if std::env::var("PROV").is_ok() {
        spel::init(1280.0, 720.0); let bara: Option<usize> = std::env::var("STEG").ok().and_then(|v| v.parse().ok()); match bara { Some(b) => spel::matprov::prov_start_fran(b), None => spel::matprov::prov_start_rs() } let g = spel::webgl::global(); spel::bild::gl_lage(if std::env::var("SVGLAGE").is_ok() { 0 } else { 1 });
        let mut per: std::collections::BTreeMap<i32, (usize, f64, f64, f64)> = Default::default();
        let mut bilder: std::collections::BTreeMap<i32, Vec<(f64, usize, usize)>> = Default::default();
        loop {
            let st = spel::matprov::prov_steg_rs(); if st == -1 { break; } if let Some(b) = bara { if st != b as i32 { break; } }
            let t0 = std::time::Instant::now(); let (tt, tx) = spel::tick_delat(1000.0 / 144.0, 0); let td = spel::bild::tider(); let om = spel::bild::omritade_ta(); let ts = t0.elapsed().as_secs_f64() * 1000.0;
            let t1 = std::time::Instant::now(); g.bygg(&spel::text_rs()); let tg = t1.elapsed().as_secs_f64() * 1000.0;
            let tr = spel::bild::TRAFF.with(|t| std::mem::take(&mut *t.borrow_mut())); if std::env::var("TRAFF").is_ok() && st >= 5 && st < 100 && spel::matprov::prov_tid_rs() > 2.0 && spel::matprov::prov_tid_rs() < 2.01 { println!("steg {st}: träffar {}, omritade {} (varav ändrade {}, kameran {})", tr[0], tr[1], tr[2], tr[3]); }
            if st >= 0 && spel::matprov::prov_tid_rs() >= spel::matprov_tabell::UPPVARM && st < 100 { bilder.entry(st).or_default().push((ts + tg, g.uppladdning().1, om)); let e = per.entry(st).or_default(); e.0 += 1; e.1 += ts; e.2 += tg; e.3 = e.3.max(ts + tg); if std::env::var("SPIK").is_ok() && ts + tg > 6.0 { let (dr, nd, kb) = g.uppladdning(); println!("spik steg {st} (steget {tt:.2}, text {tx:.2} = himmel {:.2} mark {:.2} lista {:.2} delar {:.2} rest {:.2}): spelet {ts:.2} webgl {tg:.2} (läsa {:.2}, trianglar {:.2}, {} former), {nd} nya delar av {dr}, {kb:.0} kB", td[0], td[1], td[2], td[3], td[4], g.tid_las, g.tid_nya, g.nya); } }
        }
        println!("former i minnet: {}", g.antal_former());
        // GLBILD: sista bildens ritlista som SVG (/tmp/glbild-b.svg) och SVG-vägens bild av samma läge (-a.svg)
        if std::env::var("GLBILD").is_ok() {
            std::fs::write("/tmp/glbild-b.svg", g.som_svg(1280.0, 720.0)).unwrap();
            spel::bild::gl_lage(0); let t = spel::rita_nu(); spel::bild::gl_lage(1);
            std::fs::write("/tmp/glbild-a.svg", format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1280 720\" shape-rendering=\"crispEdges\"><rect width=\"1280\" height=\"720\" fill=\"#fff\"/><defs>{}</defs>{}</svg>", spel::Spel::defs(), utan_text(&spel::bild::platt(&t)))).unwrap();
        }
        // per steg: bildernas tid (median, 99 %), nya delar per bild (median, max) och omritade delar per bild (max)
        for (st, v) in &bilder { let mut t: Vec<f64> = v.iter().map(|x| x.0).collect(); t.sort_by(|a, b| a.total_cmp(b)); let mut nd: Vec<usize> = v.iter().map(|x| x.1).collect(); nd.sort(); let mut oms: Vec<usize> = v.iter().map(|x| x.2).collect(); oms.sort(); let om = format!("median {} 99 % {} max {}", oms[oms.len() / 2], oms[(oms.len() - 1) * 99 / 100], oms[oms.len() - 1]); let q = |a: &Vec<f64>, p: f64| a[((a.len() - 1) as f64 * p) as usize]; println!("{:28} median {:.2} ms, 99 % {:.2} ms, nya delar median {} max {}, omritade max {om}", spel::matprov_tabell::STEG[*st as usize % 100].namn, q(&t, 0.5), q(&t, 0.99), nd[nd.len() / 2], nd[nd.len() - 1]); }
        for (st, (n, ts, tg, mx)) in per { println!("{:28} spelet {:.2} ms, webgl {:.2} ms, sämsta {:.2} ms ({n} bilder)", spel::matprov_tabell::STEG[st as usize % 100].namn, ts / n as f64, tg / n as f64, mx); }
        return;
    }
    // TID: banan i 1500 bildrutor, figuren går fram och tillbaka; WebGL-vägens tid per 100 bildrutor (blir den långsammare?)
    // HACK=N [SEK=60]: bana N som i sidan (WebGL-läget, global ritning), 10 s still, 10 s höger, 10 s vänster …;
    // skriver bilderna som tar mer än dubbla medianen, med tid i sekunder och vad som var nytt (för hack med jämna mellanrum)
    // KULL=N [SEK=40]: bana N, gå åt höger hela vägen; varje sekund samma bild två gånger – med kullning (a) och utan (b) –
    // till /tmp/kull-NNN-{a,b}.svg. dev/kullning.rs jämför dem bildpunkt för bildpunkt: inget som syns får saknas.
    if let Ok(nr) = std::env::var("KULL") {
        let nr: usize = nr.parse().unwrap_or(0); let sek: usize = std::env::var("SEK").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
        spel::init(1280.0, 720.0); spel::ladda_bana(nr); spel::bild::gl_lage(1); let g = spel::webgl::global();
        let _ = std::fs::create_dir_all("/tmp/kull"); for f in std::fs::read_dir("/tmp/kull").unwrap().flatten() { let _ = std::fs::remove_file(f.path()); }
        let sida = |t: &str| format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1280 720\" shape-rendering=\"crispEdges\"><rect width=\"1280\" height=\"720\" fill=\"#fff\"/><defs>{}</defs>{}</svg>", spel::Spel::defs(), utan_text(&spel::bild::platt(t)));
        for i in 0..sek * 144 {
            let t = if i < 144 { 0 } else { spel::kontroller::HOGER };
            let _ = spel::tick_delat(1000.0 / 144.0, t); g.bygg(&spel::text_rs());
            if i % 144 == 143 {
                // c: det WebGL ritar (scenlistan som SVG), med grafikkortets delar som de ligger kvar – som i sidan
                let t = spel::rita_nu(); g.bygg(&t);
                // rå bildpunkter 640×360 (som_bild: samma som rsvg på som_svg, ~100× snabbare); KULLSVG=1 skriver även SVG:en
                let (_, _, px) = g.som_bild(1280.0, 720.0, 640); std::fs::write(format!("/tmp/kull/{:03}-c.rgba", i / 144), px).unwrap();
                if std::env::var("KULLSVG").is_ok() { std::fs::write(format!("/tmp/kull/{:03}-c.svg", i / 144), g.som_svg(1280.0, 720.0)).unwrap(); }
                spel::bild::gl_lage(0); spel::bild::kullning(true); let a = spel::rita_nu(); spel::bild::kullning(false); let b = spel::rita_nu(); spel::bild::kullning(true);
                std::fs::write(format!("/tmp/kull/{:03}-a.svg", i / 144), sida(&a)).unwrap(); std::fs::write(format!("/tmp/kull/{:03}-b.svg", i / 144), sida(&b)).unwrap();
                // d: samma bild med originalmotiven (ingen detaljnivå) – de lätta versionerna får inte ändra något som syns
                spel::bild::detaljniva(false); let d = spel::rita_nu(); spel::bild::detaljniva(true); std::fs::write(format!("/tmp/kull/{:03}-d.svg", i / 144), sida(&d)).unwrap(); spel::bild::gl_lage(1);
            }
        }
        println!("{} bilder i /tmp/kull", sek);
        return;
    }
    if let Ok(nr) = std::env::var("HACK") {
        let nr: usize = nr.parse().unwrap_or(0); let sek: usize = std::env::var("SEK").ok().and_then(|v| v.parse().ok()).unwrap_or(60);
        spel::init(1280.0, 720.0); spel::ladda_bana(nr); spel::bild::gl_lage(1); let g = spel::webgl::global();
        println!("{}", spel::banor::BANOR[nr].0);
        let mut tider = vec![];
        for i in 0..sek * 144 {
            let fas = (i / (144 * 10)) % 4; let djup = std::env::var("DJUP").is_ok(); let t = match (fas, djup) { (1, false) => spel::kontroller::HOGER, (3, false) => spel::kontroller::VANSTER, (1, true) => spel::kontroller::FRAM, (3, true) => spel::kontroller::BAK, _ => 0 };
            let t0 = std::time::Instant::now(); let (tt, _) = spel::tick_delat(1000.0 / 144.0, t); let t1 = std::time::Instant::now();
            g.bygg(&spel::text_rs()); let tg = t1.elapsed().as_secs_f64() * 1000.0; let ts = (t1 - t0).as_secs_f64() * 1000.0;
            let (_, nd, kb) = g.uppladdning(); let om = spel::bild::omritade_ta();
            tider.push((i, ts, tt, tg, nd, kb, om, g.tid_las, g.tid_nya, g.nya));
        }
        let mut m: Vec<f64> = tider.iter().map(|x| x.1 + x.3).collect(); m.sort_by(|a, b| a.total_cmp(b)); let med = m[m.len() / 2];
        println!("median {med:.2} ms, 99 % {:.2}, max {:.2}", m[m.len() * 99 / 100], m[m.len() - 1]);
        // per sekund: medel och nya delar (som loggen i sidan)
        for s in 0..sek { let v: Vec<_> = tider.iter().filter(|x| x.0 / 144 == s).collect(); let m = v.iter().map(|x| x.1 + x.3).sum::<f64>() / v.len() as f64; let nd = v.iter().map(|x| x.4).sum::<usize>() as f64 / v.len() as f64; let om = v.iter().map(|x| x.6).sum::<usize>() as f64 / v.len() as f64; println!("{s:3} s: {m:.2} ms, nya delar {nd:.0}, omritade {om:.1}"); }
        if std::env::var("GLBILD").is_ok() {
            std::fs::write("/tmp/glbild-b.svg", g.som_svg(1280.0, 720.0)).unwrap();
            spel::bild::gl_lage(0); let t = spel::rita_nu(); spel::bild::gl_lage(1);
            std::fs::write("/tmp/glbild-a.svg", format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1280 720\" shape-rendering=\"crispEdges\"><rect width=\"1280\" height=\"720\" fill=\"#fff\"/><defs>{}</defs>{}</svg>", spel::Spel::defs(), utan_text(&spel::bild::platt(&t)))).unwrap();
        }
        if std::env::var("PERSEK").is_ok() { let (dr, _, _) = g.uppladdning(); println!("sista bilden: {} delar, {} trianglar, {} hörn i arenan", dr, g.trianglar(), g.horn.len() / 5); return; }
        for x in &tider { if x.1 + x.3 > (2.0 * med).max(med + 1.0) && x.0 > 144 { println!("{:6.2} s (bild {}): {:.2} ms = spelet {:.2} (steg {:.2}) + webgl {:.2} (läsa {:.2} trianglar {:.2} former {}), nya delar {}, {:.0} kB, omritade {}", x.0 as f64 / 144.0, x.0, x.1 + x.3, x.1, x.2, x.3, x.7, x.8, x.9, x.4, x.5, x.6); } }
        return;
    }
    if std::env::var("TID").is_ok() {
        // TID=N: bana N i design/banor.rs (standard 0; stressbanan är den sista)
        let nb = std::env::var("TID").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(spel::banor::BANOR.len() - 1);
        let mut s = spel::Spel::ny_bana_ur_text(1280.0, 720.0, spel::banor::BANOR[nb].1); println!("{}", spel::banor::BANOR[nb].0); let mut g = spel::webgl::Gl::ny(); let mut sum = 0.0;
        let (mut still, mut gang, mut varst_s, mut varst_g) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for i in 0..1500 { let t = if i < 300 { 0 } else if (i / 150) % 2 == 0 { spel::kontroller::HOGER } else { spel::kontroller::VANSTER }; s.styr_vald(t); s.tick(spel::DT, false); let tr = std::time::Instant::now(); let bild = s.rita(spel::DT).to_string(); let rms = tr.elapsed().as_secs_f64() * 1000.0; let t0 = std::time::Instant::now(); g.bygg(&bild); let ms = t0.elapsed().as_secs_f64() * 1000.0 + rms; if std::env::var("RITA").is_ok() && i % 50 == 0 { println!("bild {i}: svg {rms:.2} ms, gl {:.2} ms, {} kB text", ms - rms, bild.len() / 1024); } sum += ms; if std::env::var("SPIK").is_ok() && ms > 4.0 { let (dr, nd, kb) = g.uppladdning(); println!("spik bild {i}: {ms:.2} ms, {} nya former på {:.2} ms, läsa {:.2} ms, {nd} nya delar av {dr}, {kb:.0} kB", g.nya, g.tid_nya, g.tid_las); }
            if i >= 100 { if t == 0 { still += ms / 200.0; varst_s = varst_s.max(ms); } else { gang += ms / 1200.0; varst_g = varst_g.max(ms); } } if (i + 1) % 100 == 0 { let (dr, nd, kb) = g.uppladdning(); println!("bild {:4}: {:.2} ms per bild (läsa {:.2}, nya trianglar {:.2} för {} former), {} trianglar i {dr} delar, {nd} nya delar = {kb:.0} kB upp", i + 1, sum / 100.0, g.tid_las, g.tid_nya, g.nya, g.trianglar()); sum = 0.0; } }
        println!("står still: {still:.2} ms per bild (sämsta {varst_s:.2}); går: {gang:.2} ms (sämsta {varst_g:.2})");
        return;
    }
    let (w, h) = (1280.0f32, 720.0f32);
    let defs_text = spel::Spel::defs();
    let t0 = std::time::Instant::now();
    let mut defs = scen::Defs::ur(&defs_text);
    println!("defs: {} motiv, {} gradienter på {:.0} ms", defs.symboler.len(), defs.gradienter.len(), t0.elapsed().as_secs_f64() * 1000.0);
    let mut fall: Vec<(String, spel::Spel)> = vec![("övningsbanan".into(), spel::Spel::ny_bana(w, h)), ("klätterbanan".into(), spel::Spel::ny_klatterbana(w, h))];
    for (n, t) in spel::banor::BANOR { fall.push((n.to_string(), spel::Spel::ny_bana_ur_text(w, h, t))); }
    // scener ur böckerna, som argument: BOK K:V-K:V … (boken är en parameter; listan står i dev/webgl_jamfor.rs)
    let a: Vec<String> = std::env::args().skip(1).collect();
    for par in a.chunks(2) {
        let (Some(b), Some(om)) = (par.first(), par.get(1)) else { continue };
        let kv = |x: &str| x.split_once(':').map(|(k, v)| (k.parse().unwrap_or(1), v.parse().unwrap_or(1))).unwrap_or((1, 1));
        let (f, t) = om.split_once('-').map(|(f, t)| (kv(f), kv(t))).unwrap_or(((1, 1), (1, 1)));
        if let Ok(s) = spel::Spel::ur_bok(w, h, b, f, t) { fall.push((format!("{b} {om}"), s)); }
    }
    for (nr, (namn, mut s)) in fall.into_iter().enumerate() {
        // en bit in i banan; figuren går så att kameran rör sig (delarna flyttas med "<!--t dx dy-->")
        for i in 0..400 { if s.bana { s.styr_vald(if i > 60 { spel::kontroller::HOGER } else { 0 }); } s.tick(spel::DT, false); if i >= 150 && s.bana { break; } }
        let bild = s.rita(spel::DT).to_string();
        let t1 = std::time::Instant::now();
        let lista = scen::las(&bild, &mut defs);
        let ms = t1.elapsed().as_secs_f64() * 1000.0;
        let a = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\"><defs>{defs_text}</defs>{}</svg>", utan_text(&spel::bild::platt(&bild)));
        let b = scen::till_svg(&lista, &defs, w, h);
        std::fs::write(format!("/tmp/webgl-{nr:02}-a.svg"), a).unwrap();
        std::fs::write(format!("/tmp/webgl-{nr:02}-b.svg"), b).unwrap();
        // trianglarna (lyon), som WebGL-vägen gör varje bildruta
        let mut g = spel::webgl::Gl::ny(); g.bygg(&bild); let t2 = std::time::Instant::now(); for _ in 0..5 { g.bygg(&bild); } let tms = t2.elapsed().as_secs_f64() * 1000.0 / 5.0;
        println!("{nr:02} {namn:28} {} ritningar, läst på {ms:.1} ms; trianglar {} på {tms:.1} ms", lista.len(), g.trianglar());
    }
}
