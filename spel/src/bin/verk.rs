//! Internt verktyg: en sak per underkommando, delar byggcache med spelet (startar på millisekunder när inget ändrats).
//!   verk scen K:V-K:V [VAR]     rendera var VAR:e bild av ett avsnitt till /tmp/scen-NNN.svg (+ plats per bild)
//!   verk led                    närbild av en figur i alla rörelser → /tmp/led.svg, och lagerkontroll
//!   verk takt K:V-K:V [REF]     regissörens handlingar per vers; med REF: diff mot en sparad referens (fel → exit 1)
//!                               REGI_SPAR=1 skriver varje sats med subjekt, fokus, grupp och huvudperson (felsökning)
//!   verk spara K:V-K:V [NAMN]   var aktörerna står vid varje takts början (för den som sjunker eller driver iväg)
//!   (scen, takt, spara, tid tar en valfri bok först: verk scen GEN 3:8-3:13 – läses vid körning, ingen omkompilering)
//!   verk tid K:V-K:V [LÄSFART]  var tiden går: regi, fysik (tick) och bild (rita) per takt, i ms
//!   verk mala SORT [fro=A..B] [lov= budget= gras= ojamn=] [farg=#a,#b] [ut=FIL]
//!                               måla ett motiv med valfria frön och reglage → kontaktark (SVG) + element/kB per frö
//!   verk ark [SORT,SORT…] [frön=4] [detalj=0] [ut=FIL]  alla (eller valda) sorter i ett ark, varje motiv anpassat till sin ruta
//!   verk manus [BOK…] [ut=KAT]  böckernas manus som data (src/manus.rs) → KAT/BOK.txt (utan BOK: alla 66), kontrollerat fram och tillbaka
//!   verk bok BOK…               bokprotokollet (steg A): kapitlens sort, scener, roller, platser, föremål ur hela Bibeln, svåra ställen → ut/protokoll/BOK.md
//!   verk lager K:V-K:V [BILDER]  hur ofta bildens lager (himmel/mark/figurer/text) byts, och var det första bytet i varje lager skiljer
//!   verk nivaer [FRÖN]       detaljnivåerna: ritas samma form på alla nivåer? (fjärrans delar som saknas nära = formen hoppar vid zoom; fel → exit 1)
//!   verk bana                 övningsbanan provas med tangenter (gå, spring, huka, ligg, hoppa, sikta, ta upp, släpp) → /tmp/bana-NN.svg (fel → exit 1)
//!   verk nivaprov [BOK K:V]   varje mall i design/nivaer.rs provas på sin första plats i Bibeln: en enkel spelare ska klara nivån (fel → exit 1)
//!   verk flimmer K:V-K:V      zoomar ±4 % och räknar bilder där motiv byter form (variant/detaljnivå): flimmerprovet (fel → exit 1)
//!   verk forslag              förslagsgeneratorn: rörelserna i design/stilar.rs i fem stilar (A–E), animerade → ut/forslag.svg
//!   verk redigera             nivåredigeraren provas utan webbläsare (välja, dra, höjd, katalogen, ta bort, ångra, skicka) → /tmp/red-NN.svg
//!   verk mangd                  är mängderna rimliga (design/mangd.rs) och håller en bild budgeten? (fel → exit 1)
use spel::rigg::*;

fn omrade(s: &str) -> ((u32, u32), (u32, u32)) {
    let (fr, ti) = s.split_once('-').expect("K:V-K:V");
    let kv = |x: &str| { let (k, v) = x.split_once(':').expect("K:V"); (k.parse().unwrap(), v.parse().unwrap()) };
    (kv(fr), kv(ti))
}

/// valfri bok efter underkommandot (GEN, MRK, 1CO …): läses ur bibeltexten vid körning, utan omkompilering
fn bok_ur(a: &mut Vec<String>) -> Option<String> {
    let ar_bok = |s: &str| s.len() == 3 && s.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) && !spel::bokens_namn(s).is_empty();
    if a.len() > 1 && ar_bok(&a[1]) { Some(a.remove(1)) } else { None }
}
fn ny_spel(bok: &Option<String>, f: (u32, u32), t: (u32, u32)) -> spel::Spel {
    match bok { Some(b) => spel::Spel::ur_bok(1280.0, 720.0, b, f, t).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }), None => spel::Spel::avsnitt(1280.0, 720.0, f, t) }
}

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let bok = bok_ur(&mut a);
    match a.first().map(|s| s.as_str()) {
        Some("bok") => {
            let mut bocker: Vec<String> = bok.into_iter().collect();
            bocker.extend(a[1..].iter().cloned());
            let t = std::time::Instant::now();
            let bibeln = spel::bokprotokoll::foremal_i_bibeln();
            std::fs::create_dir_all("ut/protokoll").unwrap();
            for b in &bocker {
                let md = spel::bokprotokoll::skriv(b, &bibeln).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) });
                std::fs::write(format!("ut/protokoll/{b}.md"), &md).unwrap();
                let rad = md.lines().find(|l| l.contains("berättelse ·")).unwrap_or("");
                println!("ut/protokoll/{b}.md: {rad}");
            }
            println!("{} böcker på {:.1} s ({} föremål i hela Bibeln)", bocker.len(), t.elapsed().as_secs_f32(), bibeln.len());
        }
        Some("manus") => {
            let mut ut = "ut/manus".to_string();
            let mut bocker: Vec<String> = bok.into_iter().collect();
            for x in &a[1..] { if let Some(k) = x.strip_prefix("ut=") { ut = k.into(); } else { bocker.push(x.clone()); } }
            if bocker.is_empty() { bocker = include_str!("../../../../bibel/data/bocker.tsv").lines().filter_map(|l| l.split('\t').next()).map(String::from).collect(); }
            std::fs::create_dir_all(&ut).unwrap();
            let (mut n, mut kb) = (0, 0);
            for b in &bocker {
                let r = spel::las::rader(b, (1, 1), (999, 999)).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) });
                let plan = spel::las::plan(b);
                if plan.is_empty() { eprintln!("{b}: ingen serieplan (bibel/manus/bocker)"); }
                let s = spel::manus::skriv_med_plan(&r, &plan);
                if spel::manus::las(&s) != r { eprintln!("{b}: manuset blir inte detsamma tillbaka"); std::process::exit(1) }
                std::fs::write(format!("{ut}/{b}.txt"), &s).unwrap();
                n += 1; kb += s.len() / 1024;
            }
            println!("{n} böcker → {ut}/ ({kb} kB)");
        }
        Some("scen") => {
            let (f, t) = omrade(&a[1]);
            let var: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(300);
            let mut s = ny_spel(&bok, f, t);
            let defs = spel::Spel::defs();
            // UTAN_BILD=1: bara raderna (proven som läser vem och vad som är i scenen); annars ritas bara de bilder som sparas (2026-12-22: alla
            // ritades förut, 80 s för Mark 6:30–50)
            let utan = std::env::var("UTAN_BILD").is_ok();
            let mut n = 0;
            loop {
                s.tick(spel::DT, false);
                if n % var != 0 || utan { s.bara_bubblor(spel::DT); }
                if n % var == 0 { if !utan { let b = s.rita_platt(spel::DT); std::fs::write(format!("/tmp/scen-{:03}.svg", n / var), format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 720"><defs>{defs}</defs>{b}</svg>"#)).unwrap(); } println!("{:03} {} {:?}{}{}{}", n / var, s.rubrik(), s.v.plats, { let mut k: Vec<String> = s.v.skyltar.iter().map(|(r, x)| format!("{r}={}{}", x.visa, x.tillagg.as_ref().map(|g| format!(" ({g})")).unwrap_or_default())).collect(); k.sort(); if k.is_empty() { String::new() } else { format!(" | {}", k.join("; ")) } }, { let mut m: std::collections::BTreeMap<&str, usize> = Default::default(); for t in &s.v.textsaker { *m.entry(t.0).or_default() += 1; } if m.is_empty() { String::new() } else { format!(" || {}", m.iter().map(|(s, n)| format!("{s}×{n}")).collect::<Vec<_>>().join(" ")) } }, if std::env::var("FIGURER").is_err() { String::new() } else { let mut f: Vec<&str> = s.v.aktorer.iter().filter(|a| a.synlig && a.slag == spel::varld::Slag::Person).map(|a| a.namn.as_str()).collect(); f.sort(); f.dedup(); format!(" ## {}", f.join(", ")) }); }
                n += 1;
                if s.klar() { if s.k + 1 >= s.takter.len() { break; } s.nasta(); }
                if n > 60 * 600 { break; }
            }
        }
        Some("lager") => {
            let (f, t) = omrade(&a[1]);
            let bilder: usize = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(600);
            let mut s = ny_spel(&bok, f, t);
            let mut forra: Vec<String> = vec![];
            let mut byten = [0usize; 4];
            let mut visat = [0usize; 4];
            let mut delbyten = [0usize; 4]; let mut delelement = [0usize; 4];
            let mut storlek = [0usize; 4]; let mut element = [0usize; 4];
            for n in 0..bilder {
                s.tick(spel::DT, false);
                let b = s.rita_platt(spel::DT);
                let delar: Vec<String> = b.split(spel::bild::LAGER).map(String::from).collect();
                if n > 0 { for i in 0..4.min(delar.len()) { let (nya, gamla): (Vec<&str>, Vec<&str>) = (delar[i].split(spel::bild::DEL).collect(), forra[i].split(spel::bild::DEL).collect());
                    for (j, d) in nya.iter().enumerate() { if gamla.get(j) != Some(d) { delbyten[i] += 1; delelement[i] += d.matches('<').count() - d.matches("</").count(); } } }
                    for i in 0..4.min(delar.len()) { if delar[i] != forra[i] { byten[i] += 1;
                    if visat[i] < 2 && n > std::env::var("FRAN").ok().and_then(|x| x.parse().ok()).unwrap_or(30) { visat[i] += 1; let (x, y) = (&forra[i], &delar[i]); let (x, y) = { let (a, b): (Vec<&str>, Vec<&str>) = (x.split(spel::bild::DEL).collect(), y.split(spel::bild::DEL).collect()); let j = (0..a.len().min(b.len())).find(|&j| a[j] != b[j]).unwrap_or(0); (a[j].to_string(), b[j].to_string()) }; let (x, y) = (&x, &y);
                        let p = x.bytes().zip(y.bytes()).take_while(|(a, b)| a == b).count();
                        let fran = x[..p].rfind('<').unwrap_or(0);
                        let kort = |t: &str| t.chars().skip(fran).take(160).collect::<String>();
                        println!("lager {i} bild {n}: kam {:?}\n  före: {}\n  nu:   {}", s.kam.pos, kort(x), kort(y)); } } } }
                for i in 0..4.min(delar.len()) { storlek[i] += delar[i].len(); element[i] += delar[i].matches('<').count() - delar[i].matches("</").count(); }
                if std::env::var("AKT").is_ok() && n >= 240 && n < 246 { for a in s.v.aktorer.iter().filter(|a| a.synlig).take(4) { print!("[{} {:.4} {:.4} {:.4} b{:.3} {:?}] ", a.namn, a.pos.x, a.pos.y, a.pos.z, a.blend, a.klipp); } println!(); }
                if std::env::var("KAM").is_ok() && n % 20 == 0 { println!("{n:4} kam {:6.2} {:5.2} {:6.2}  mål {:6.2} {:5.2} {:6.2}  glider {:?}", s.kam.pos.x, s.kam.pos.y, s.kam.pos.z, s.kam_mal.x, s.kam_mal.y, s.kam_mal.z, s.kam_glider); }
                forra = delar;
                if s.klar() { if s.k + 1 >= s.takter.len() { break; } s.nasta(); }
            }
            println!("byts (av {bilder} bilder): himmel {} · mark {} · figurer {} · text {}", byten[0], byten[1], byten[2], byten[3]);
            println!("delar som byts per bild: {}", (0..4).map(|i| format!("{} {:.1} ({} element)", ["himmel", "mark", "figurer", "text"][i], delbyten[i] as f32 / bilder as f32, delelement[i] / bilder)).collect::<Vec<_>>().join(" · "));
            println!("per bild: {}", (0..4).map(|i| format!("{} {} kB {} element", ["himmel", "mark", "figurer", "text"][i], storlek[i] / bilder / 1024, element[i] / bilder)).collect::<Vec<_>>().join(" · "));
        }
        Some("bana") => {
            use spel::kontroller::*;
            use spel::rigg::Klipp as K;
            let mut s = spel::Spel::ny_bana(1280.0, 720.0);
            let defs = spel::Spel::defs();
            let du = s.valt;
            let mut fel = vec![];
            // (tangenter, sekunder, namn); en tangent som växlar (Z, E, hopp) hålls bara första bilden
            let steg: &[(u32, f32, &str)] = &[(0, 0.5, "står"), (HOGER, 1.0, "går"), (HOGER | SPRINGA, 1.0, "springer"), (HUKA, 0.6, "hukar"), (HUKA | VANSTER, 1.0, "smyger"),
                (LIGGA, 0.1, "lägger sig"), (0, 0.5, "ligger"), (VANSTER, 1.0, "ålar"), (HOPPA, 0.1, "reser sig"), (0, 0.4, "står igen"), (HOPPA, 0.25, "hoppar"), (0, 0.8, "landar"),
                (0, 0.1, "sikta"), (ANVAND, 0.1, "tar upp"), (0, 0.5, "bär"), (ANVAND, 0.1, "släpper")];
            let mut bild = 0;
            for &(t, sek, namn) in steg {
                if namn == "sikta" {
                    let p = s.v.aktorer[du].pos;
                    let narmast = s.v.foremal.iter().enumerate().filter(|(_, f)| f.2.is_none()).min_by(|a, b| (a.1 .0 - p).plan().len().total_cmp(&(b.1 .0 - p).plan().len())).map(|(i, _)| i);
                    if let Some(i) = narmast {
                        // gå fram till den först
                        for _ in 0..400 {
                            let d = s.v.foremal[i].0 - s.v.aktorer[du].pos;
                            if d.plan().len() < 1.2 { break; }
                            let mut k = 0;
                            if d.x > 0.3 { k |= HOGER } else if d.x < -0.3 { k |= VANSTER }
                            if d.z > 0.3 { k |= BAK } else if d.z < -0.3 { k |= FRAM }
                            s.styr_vald(k); s.tick(spel::DT, false);
                        }
                        s.styr_vald(SLAPP); s.tick(spel::DT, false);
                        if let Some((x, y, sc)) = s.kam.proj(s.v.foremal[i].0) { s.sikte = Some((x, y - 0.1 * sc)); }
                    }
                }
                let n = ((sek / spel::DT) as usize).max(1);
                for j in 0..n { s.styr_vald(if j == 0 { t } else { t & !(ANVAND | LIGGA) }); s.tick(spel::DT, false); }
                s.styr_vald(SLAPP);
                let a = &s.v.aktorer[du];
                let bar = s.v.foremal.iter().any(|f| f.2 == Some(du));
                println!("{namn:12} {:?} hållning {} mark {} x {:.2} y {:.2} z {:.2} siktat {:?} bär {bar}", a.klipp, a.hallning, a.mark, a.pos.x, a.pos.y, a.pos.z, s.siktat);
                let ok = match namn {
                    "går" => a.klipp == K::Ga, "springer" => a.klipp == K::Springa, "hukar" => matches!(a.klipp, K::Huka | K::HukaGa), "smyger" => a.klipp == K::HukaGa,
                    "ligger" => a.klipp == K::LiggaMage, "ålar" => a.klipp == K::Krypa, "står igen" => a.hallning == 0, "hoppar" => !a.mark && a.pos.y > 0.2, "landar" => a.mark,
                    "sikta" => s.siktat.is_some(), "bär" => bar, "släpper" => !bar, _ => true };
                if !ok { fel.push(namn); }
                let b = s.rita_platt(spel::DT);
                let svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1280 720\"><defs>") + &defs + "</defs>" + &b + "</svg>";
                std::fs::write(format!("/tmp/bana-{bild:02}.svg"), svg).unwrap(); bild += 1;
            }
            // kort och långt hopp: håller man hopptangenten 0,4 s går det högre än om man släpper efter en bild
            let topp = |hall: usize| { let mut s = spel::Spel::ny_bana(1280.0, 720.0); for _ in 0..30 { s.styr_vald(0); s.tick(spel::DT, false); } let du = s.valt; let mut h = 0f32; for j in 0..90 { s.styr_vald(if j < hall { HOPPA } else { 0 }); s.tick(spel::DT, false); h = h.max(s.v.aktorer[du].pos.y); } h };
            let (kort, lang) = (topp(1), topp(24));
            if !(kort > 0.2 && lang > kort * 1.5) { fel.push("kort och långt hopp"); }
            println!("hopp: kort {kort:.2} m, långt {lang:.2} m");
            // vänster + höger samtidigt: den som trycktes sist gäller (figuren står inte still)
            { let mut s = spel::Spel::ny_bana(1280.0, 720.0); let du = s.valt; for _ in 0..20 { s.styr_vald(0); s.tick(spel::DT, false); }
              for _ in 0..20 { s.styr_vald(VANSTER); s.tick(spel::DT, false); } let x0 = s.v.aktorer[du].pos.x;
              for _ in 0..40 { s.styr_vald(VANSTER | HOGER); s.tick(spel::DT, false); } let x1 = s.v.aktorer[du].pos.x;
              if !(x1 > x0 + 0.5) { fel.push("vänster + höger"); } println!("vänster + höger: {:+.2} m (höger trycktes sist)", x1 - x0); }
            // kameran följer upp på taket: fötterna ska synas i bildens mitt, inte nere vid kanten eller ovanför
            { let mut s = spel::Spel::ny_bana_ur_text(1280.0, 720.0, spel::banor::BANOR[0].1); let du = s.niva.as_ref().unwrap().du;
              for _ in 0..120 { s.styr_vald(0); s.tick(spel::DT, false); } let mark = s.kam.proj(s.v.aktorer[du].pos).unwrap().1 / s.kam.h;
              let m = s.niva.as_ref().unwrap().mal; s.teleport(du, spel::v3::v3(m.x - 1.0, m.y + 0.05, m.z));
              for _ in 0..240 { s.styr_vald(if s.v.aktorer[du].pos.x < m.x { HOGER } else { 0 }); s.tick(spel::DT, false); }
              let p = s.v.aktorer[du].pos; let (_, y, _) = s.kam.proj(p).unwrap(); let andel = y / s.kam.h;
              if (andel - mark).abs() > 0.08 || p.y < 3.0 { fel.push("kameran på taket"); } println!("kameran på taket ({:.1} m): fötterna {:.0} % ner i bilden (på marken {:.0} %)", p.y, andel * 100.0, mark * 100.0);
              // höger musknapp: dra 300 px åt vänster → kameran går åt höger
              let x0 = s.kam.pos.x; s.kam_skjut = spel::v3::v3(3.0, 0.0, 0.0); for _ in 0..90 { s.styr_vald(0); s.tick(spel::DT, false); }
              if !(s.kam.pos.x > x0 + 2.0) { fel.push("kameran dras"); } println!("kameran dras: {:+.1} m", s.kam.pos.x - x0); }
            if fel.is_empty() { println!("banan: alla {} steg som de ska, {bild} bilder i /tmp/bana-NN.svg", steg.len()); } else { println!("banan: fel i {fel:?}"); std::process::exit(1) }
        }
        Some("nivaprov") => {
            // varje mall provas på sin första plats i Bibeln (eller BOK K:V): en enkel spelare (bot) ska klara nivån
            use spel::kontroller::*;
            use spel::v3::v3;
            // `verk nivaprov klatterbana`: övningsbanans klätterdel
            let klatter = a.get(1).map(|x| x.as_str()) == Some("klatterbana");
            // `verk nivaprov bana N`: bana N ur design/banor.rs
            let ur_tabell: Option<usize> = if a.get(1).map(|x| x.as_str()) == Some("bana") { a.get(2).and_then(|x| x.parse().ok()) } else { None };
            let klatter = klatter || ur_tabell.is_some();
            let fall: Vec<(String, u32, u32)> = if klatter { vec![("övningsbanan".into(), 2, 1)] } else { match (&bok, a.get(1)) {
                (Some(b), Some(kv)) => { let (k, v) = kv.split_once(':').expect("K:V"); vec![(b.clone(), k.parse().unwrap(), v.parse().unwrap())] }
                _ => (0..spel::nivaer::MALLAR.len()).filter_map(|m| spel::gen::nivaer::NIVAER.iter().find(|n| n.3 as usize == m).map(|n| (n.0.to_string(), n.1 as u32, n.2 as u32))).collect(),
            } };
            let mut fel = vec![];
            for (b, k, v) in fall {
                let mut s = if let Some(nr) = ur_tabell { spel::Spel::ny_bana_ur_text(1280.0, 720.0, spel::banor::BANOR[nr].1) } else if klatter { spel::Spel::ny_klatterbana(1280.0, 720.0) } else { let mut s = spel::Spel::ur_bok(1280.0, 720.0, &b, (k, v), (k, v + 2)).unwrap_or_else(|e| { eprintln!("{e}"); std::process::exit(2) }); s.nivaer_pa = true; s.niva_vantar = s.niva_for_takt(0); s };
                let mut t = 0.0; let mut e_forra = false;
                while s.niva.is_none() && t < 8.0 { s.tick(spel::DT, false); t += spel::DT; }
                let Some(mall) = s.niva.as_ref().map(|n| n.mall) else { println!("{b} {k}:{v}: ingen nivå byggdes"); fel.push(format!("{b} {k}:{v}")); continue };
                let m = &spel::nivaer::MALLAR[mall];
                let mut sedd = 0;
                let t0 = t;
                let (mut fas, mut fast, mut forra_x, mut hall) = (0, 0, f32::MAX, 0);
                while t - t0 < 150.0 {
                    let n = s.niva.as_ref().unwrap();
                    if n.klar { break; }
                    if n.sedd > 1.95 { sedd += 1; }
                    let du = n.du; let p = s.v.aktorer[du].pos;
                    let bar = s.v.foremal.iter().any(|f| f.2 == Some(du));
                    let mal = if m.satt == spel::nivaer::Satt::Na || bar { n.mal } else {
                        n.saker.iter().filter_map(|&i| s.v.foremal.get(i)).filter(|f| f.2.is_none() && (f.0 - n.mal).plan().len() >= 2.0).map(|f| f.0).min_by(|x, y| (*x - p).plan().len().total_cmp(&(*y - p).plan().len())).unwrap_or(n.mal) };
                    // klätterbygget: först fram till stenarnas rad, sedan åt höger; står man still mot ett block hoppar man ur huk
                    // Markus 2: med bädden förbi folket (framför dem), till trappans fot, uppför, sedan till målet på taket
                    let x0 = n.start.x;
                    let vag = [v3(x0 + 12.4, 0.0, -1.2), v3(x0 + 13.6, 0.0, -2.6), v3(x0 + 10.6, 2.6, -2.6)];
                    // banorna ur text ("taken"): först fram till stenarnas rad, sedan åt höger; står man still mot ett block hoppar man ur huk
                    let hopp = m.namn == "taken";
                    let mal = if hopp { if fas == 0 && ((p - v3(n.start.x + 2.4, 0.0, -3.2)).plan().len() < 0.5 || (p.z + 3.2).abs() < 0.3) { fas = 1; } if fas == 0 { v3(n.start.x + 2.4, 0.0, -3.2) } else if p.y < 2.0 { v3(mal.x, 0.0, -3.2) } else { mal } } else { mal };
                    // framme vid en etapp: inom 0,45 m – tangenterna släpps redan inom 0,3 m per axel (upp till 0,42 m snett), så med
                    // 0,35 m stod figuren still uppe på taket 0,4 m från etappen (2026-12-16: "klätterfelet" var provets, inte fysikens)
                    let mal = if m.bygge && bar { if fas < 3 && (p - vag[fas]).plan().len() < 0.45 && (fas < 2 || p.y > 2.3) { fas += 1; } if fas < 3 { vag[fas] } else { mal } } else { mal };
                    let d = mal - p;
                    let mut tangent = if m.vakter { HUKA } else { 0 };
                    if (hopp && fas == 1) || (m.bygge && fas == 2) { let a = &s.v.aktorer[du]; if a.mark && (p.x - forra_x).abs() < 0.004 && d.x > 0.5 { fast += 1; } else { fast = 0; } forra_x = p.x; if fast > 8 { tangent |= HUKA | HOPPA | HOGER; fast = 0; hall = 40; } }
                    if hall > 0 { hall -= 1; tangent |= HOPPA; }
                    if d.x > 0.3 { tangent |= HOGER } else if d.x < -0.3 { tangent |= VANSTER }
                    if d.z > 0.3 { tangent |= BAK } else if d.z < -0.3 { tangent |= FRAM }
                    let nara = d.plan().len() < if bar { 1.0 } else { 0.9 };
                    if m.satt == spel::nivaer::Satt::Bara && nara && !e_forra && !(m.bygge && bar && fas < 3) { tangent = ANVAND; e_forra = true; } else { e_forra = false; }
                    s.styr_vald(tangent); s.tick(spel::DT, false); t += spel::DT;
                    if std::env::var("SPAR").is_ok() && ((t - t0) / spel::DT) as usize % 60 == 0 { println!("  t {:5.1} fas {fas} p {:6.2} {:5.2} {:6.2} mål {:6.2} {:5.2} {:6.2} tangent {tangent} mark {} vel {:.2} {:.2} håll {} vy {:.2}", t - t0, p.x, p.y, p.z, mal.x, mal.y, mal.z, s.v.aktorer[du].mark, s.v.aktorer[du].vel.x, s.v.aktorer[du].vel.z, s.v.aktorer[du].hallning, s.v.aktorer[du].vy); }
                    // BILD=1: en bild mitt i nivån → /tmp/niva.svg
                    if std::env::var("BILD").is_ok() && ((t - t0) / spel::DT) as usize == std::env::var("BILD").ok().and_then(|x| x.parse().ok()).unwrap_or(360) { let defs = spel::Spel::defs(); let bild = s.rita_platt(spel::DT); std::fs::write("/tmp/niva.svg", String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1280 720\"><defs>") + &defs + "</defs>" + &bild + "</svg>").unwrap(); }
                }
                let n = s.niva.as_ref().unwrap();
                println!("{b} {k}:{v} {:7} {} på {:.0} s{}", m.namn, if n.klar { "klarad" } else { "INTE klarad" }, t - t0, if sedd > 0 { format!(", sedd {sedd} gånger") } else { String::new() });
                if !n.klar { fel.push(format!("{b} {k}:{v} {}", m.namn)); }
            }
            if fel.is_empty() { println!("nivåerna: alla klarade"); } else { println!("nivåerna: fel i {fel:?}"); std::process::exit(1) }
        }
        Some("flimmer") => {
            // flimmerprovet: på flera zoomnivåer zoomar kameran sakta ±4 % medan den valda figuren går fram och tillbaka;
            // räknar bilder där något motiv byter form (variant eller detaljnivå) utan att antalet motiv ändras. 0 = inget flimmer.
            // `verk flimmer bana` = övningsbanan (lösa föremål), annars BOK K:V-K:V.
            let mut s = if a.get(1).map(|x| x.as_str()) == Some("bana") { spel::Spel::ny_bana(1280.0, 720.0) } else { let (f, t) = omrade(&a[1]); ny_spel(&bok, f, t) };
            for _ in 0..120 { s.tick(spel::DT, false); }
            let motiv = |b: &str| { let mut v: Vec<String> = b.match_indices("href=\"#p").map(|(i, _)| b[i + 7..].split('"').next().unwrap_or("").to_string()).collect(); v.sort(); v };
            let (mut byten, mut bilder) = (0, 0);
            for bas in [0.6f32, 0.8, 1.0, 1.3, 1.7, 2.2] {
                s.zoom = bas;
                for _ in 0..40 { s.tick(spel::DT, false); }
                let mut forra: Option<Vec<String>> = None;
                for n in 0..240 {
                    s.zoom = bas * (1.0 + 0.04 * (n as f32 * 0.07).sin());
                    s.styr_vald(if (n / 40) % 2 == 0 { spel::kontroller::HOGER } else { spel::kontroller::VANSTER });
                    s.tick(spel::DT, false);
                    let m = motiv(&s.rita_platt(spel::DT));
                    if let Some(fo) = &forra { if fo.len() == m.len() && *fo != m { byten += 1; if std::env::var("VISA").is_ok() { let ut: Vec<_> = fo.iter().filter(|x| !m.contains(x)).collect(); let inn: Vec<_> = m.iter().filter(|x| !fo.contains(x)).collect(); println!("  zoom {bas} bild {n}: {ut:?} → {inn:?}"); } } }
                    forra = Some(m); bilder += 1;
                }
            }
            // enstaka byten är riktiga (något kommer närmare och byter nivå en gång, något går ut ur bilden när något annat kommer in); flimmer är när det händer hela tiden
            println!("flimmer: {byten} av {bilder} bilder byter något motivs form (zoom ±4 % på sex nivåer, figuren går fram och tillbaka)");
            if byten * 40 > bilder { std::process::exit(1) }
        }
        Some("forslag") => {
            // förslagsgeneratorn: varje rörelse i design/stilar.rs::MED_FORSLAG i fem stilar (A–E), animerade (SVG, 12 bilder per
            // varv), med namn som "Ga-C" → ut/forslag.svg. Användaren svarar med namnen; valen skrivs in i stilar::VALDA.
            use spel::rigg::{klipp, med_stil, rita_person, Ansikte, ALLA_KLIPP};
            let u = spel::utseende::utseende_ur("man, kort skägg, blå tunika, brun mantel, barhuvad", "forslag").unwrap();
            let an = Ansikte { mun: 7, blink: false, min: 0, sover: false, oga: (0, 0) };
            let (bw, bh, n) = (230.0f32, 300.0f32, 12);
            let rader = spel::stilar::MED_FORSLAG;
            let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}"><rect width="100%" height="100%" fill="#efe6d0"/>"##, 140.0 + 5.0 * bw, 60.0 + rader.len() as f32 * bh);
            for (k, st) in spel::stilar::STILAR.iter().enumerate() { s.push_str(&format!(r##"<text x="{}" y="40" font-size="28" font-family="sans-serif" text-anchor="middle" fill="#2a211c">{}</text>"##, 140.0 + (k as f32 + 0.5) * bw, st.namn)); }
            for (r, namn) in rader.iter().enumerate() {
                let Some(kl) = ALLA_KLIPP.iter().copied().find(|k| format!("{k:?}") == *namn) else { continue };
                let cyklisk = matches!(namn, &"Ga" | &"Springa" | &"HukaGa" | &"Krypa");
                let y0 = 60.0 + r as f32 * bh;
                s.push_str(&format!(r##"<text x="20" y="{}" font-size="24" font-family="sans-serif" fill="#2a211c">{namn}</text>"##, y0 + bh * 0.5));
                for (k, st) in spel::stilar::STILAR.iter().enumerate() {
                    let (x, y) = (140.0 + (k as f32 + 0.5) * bw, y0 + bh - 40.0);
                    s.push_str(&format!(r##"<line x1="{}" x2="{}" y1="{y}" y2="{y}" stroke="#9a8a6a" stroke-width="2"/><text x="{x}" y="{}" font-size="18" font-family="sans-serif" text-anchor="middle" fill="#6a5a40">{namn}-{}</text>"##, x - 95.0, x + 95.0, y + 26.0, st.namn));
                    for j in 0..n {
                        let (t, fas) = if cyklisk { (j as f32 / n as f32, j as f32 / n as f32) } else { (j as f32 * 2.0 / n as f32, 0.0) };
                        let p = med_stil(kl, klipp(kl, t, fas), st);
                        let mut fig = String::new();
                        rita_person(&mut fig, &u, &p, x, y, 1.15, 1.0, &an, 0.0, 2.5);
                        let varden: Vec<&str> = (0..n).map(|i| if i == j { "1" } else { "0" }).collect();
                        s.push_str(&format!(r##"<g opacity="{}">{fig}<animate attributeName="opacity" values="{}" dur="{}s" calcMode="discrete" repeatCount="indefinite"/></g>"##, if j == 0 { 1 } else { 0 }, varden.join(";"), if cyklisk { 1.0 } else { 2.0 }));
                    }
                }
            }
            s.push_str("</svg>");
            std::fs::write("ut/forslag.svg", &s).unwrap();
            println!("förslag: {} rörelser × {} stilar → ut/forslag.svg ({} kB)", rader.len(), spel::stilar::STILAR.len(), s.len() / 1024);
        }
        Some("redigera") => {
            // nivåredigeraren provas utan webbläsare: välj ett block med musen, dra det, ändra höjden, sätt ut allt i katalogen,
            // ta bort, ångra, skicka; bilder i /tmp/red-NN.svg (fel → exit 1)
            let mut s = spel::Spel::ny_klatterbana(1280.0, 720.0);
            for _ in 0..60 { s.tick(spel::DT, false); }
            let defs = spel::Spel::defs();
            let mut fel: Vec<String> = vec![];
            let mut bild = 0;
            let mut spara = |s: &mut spel::Spel| { let b = s.rita_platt(spel::DT); std::fs::write(format!("/tmp/red-{bild:02}.svg"), String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1280 720\"><defs>") + &defs + "</defs>" + &b + "</svg>").unwrap(); bild += 1; };
            s.red_vaxla(); if !s.red { fel.push("F2 slog inte på".into()); }
            spara(&mut s);
            // klicka mitt på det första blocket (stenen)
            let b0 = s.v.block[0];
            let (x, y, _) = s.kam.proj(spel::v3::v3(b0.c.x, b0.c.y, b0.c.z + b0.h.z)).unwrap();
            if !s.red_klick(x, y) || s.red_val != Some(spel::redigera::RObj::Block(0)) { fel.push(format!("klicket valde {:?}", s.red_val)); }
            // dra 2 m åt höger: musen dit marken är 2 m längre bort
            let (x2, y2, _) = s.kam.proj(spel::v3::v3(b0.c.x + 2.0, 0.0, b0.c.z)).unwrap();
            s.red_dra(x2, y2); s.red_slapp();
            if (s.v.block[0].c.x - (b0.c.x + 2.0)).abs() > 0.15 { fel.push(format!("dra: x {:.2} (väntat {:.2})", s.v.block[0].c.x, b0.c.x + 2.0)); }
            s.red_hojd(2.0);
            if (s.v.block[0].h.y - (b0.h.y + 0.1)).abs() > 0.01 { fel.push("höjden ändrades inte".into()); }
            spara(&mut s);
            let (nb, nf) = (s.v.block.len(), s.v.foremal.len());
            for i in 0..spel::katalog::KATALOG.len() { s.red_placera(i); }
            let blockposter = spel::katalog::KATALOG.iter().filter(|p| matches!(p.sort, spel::katalog::Sort::Block(..))).count();
            let sakposter = spel::katalog::KATALOG.iter().filter(|p| matches!(p.sort, spel::katalog::Sort::Sak(_))).count();
            if s.v.block.len() != nb + blockposter || s.v.foremal.len() != nf + sakposter { fel.push(format!("katalogen satte ut {} block och {} saker", s.v.block.len() - nb, s.v.foremal.len() - nf)); }
            for _ in 0..30 { s.tick(spel::DT, false); }
            spara(&mut s);
            s.red_ta_bort();
            for _ in 0..spel::katalog::KATALOG.len() + 3 { s.red_angra(); }
            if s.v.block.len() != nb { fel.push(format!("ångra: {} block (väntat {nb})", s.v.block.len())); }
            let t = s.red_text();
            let rader = t.lines().filter(|l| !l.starts_with('#')).count();
            if !t.contains("FLAGGA") || !t.contains("START") || rader < nb + 2 { fel.push(format!("texten saknar rader:\n{t}")); }
            s.red_vaxla();
            spara(&mut s);
            println!("{t}");
            let s2 = spel::Spel::ny_bana_ur_text(1280.0, 720.0, &t);
            if s2.v.block.len() != s.v.block.len() || s2.v.malflagga.is_none() { fel.push(format!("texten byggdes om till {} block (väntat {})", s2.v.block.len(), s.v.block.len())); }
            for (namn, bt) in spel::banor::BANOR { let b = spel::Spel::ny_bana_ur_text(1280.0, 720.0, bt); if (b.v.block.is_empty() && b.v.kuliss.is_empty()) || b.v.malflagga.is_none() { fel.push(format!("banan \"{namn}\" i design/banor.rs byggdes inte (inga block eller kulisser, eller ingen flagga)")); } match b.red_dom() { Some(d) if d.klar => println!("omdöme {namn}: {}", d.text), d => fel.push(format!("omdöme {namn}: {:?}", d.map(|d| d.text))) } }
            // botens omdöme och förslagen: klätterbanan går, varianterna går, en flagga 9 m upp går inte
            let mut s3 = spel::Spel::ny_bana_ur_text(1280.0, 720.0, spel::banor::BANOR[0].1);
            match s3.red_dom() { Some(d) if d.klar => println!("omdöme {}: {}", spel::banor::BANOR[0].0, d.text), d => fel.push(format!("omdöme bana 1: {:?}", d.map(|d| d.text))) }
            let forslag = s3.red_foresla(); print!("{forslag}");
            let n = forslag.lines().count();
            if n < 2 { fel.push(format!("Föreslå gav {n} förslag")); }
            let nb3 = s3.v.block.len();
            s3.red_valj(n - 1);
            if !s3.red_dom().map(|d| d.klar).unwrap_or(false) { fel.push("det valda förslaget går inte".into()); }
            s3.red_angra(); if s3.v.block.len() != nb3 { fel.push("ångra efter förslaget".into()); }
            if let Some((p, _)) = s3.v.malflagga { s3.v.malflagga = Some((spel::v3::v3(p.x, 9.0, p.z), false)); }
            match s3.red_dom() { Some(d) if !d.klar => println!("omdöme flagga 9 m: {}", d.text), d => fel.push(format!("flagga 9 m upp sades gå: {:?}", d.map(|d| d.text))) }
            if fel.is_empty() { println!("redigeraren: välja, dra, höjd, katalogen ({} poster), ta bort, ångra, skicka, omdöme och Föreslå fungerar; {bild} bilder i /tmp/red-NN.svg", spel::katalog::KATALOG.len()); } else { println!("redigeraren: fel: {fel:?}"); std::process::exit(1) }
        }
        Some("tid") => {
            // tid per bild i banorna (spelet och ritningen var för sig), figuren går fram och tillbaka
            use spel::kontroller::*;
            let mut banor: Vec<(String, spel::Spel)> = vec![("klätterbanan".into(), spel::Spel::ny_klatterbana(1280.0, 720.0)), ("övningsbanan".into(), spel::Spel::ny_bana(1280.0, 720.0))];
            for (n, t) in spel::banor::BANOR { banor.push((n.to_string(), spel::Spel::ny_bana_ur_text(1280.0, 720.0, t))); }
            for (namn, mut s) in banor {
                let (mut ts, mut tr, mut kb) = (0.0f64, 0.0f64, 0usize); let mut forra: Vec<String> = vec![]; let mut byt = 0usize; let mut fig_forra: Vec<u64> = vec![]; let mut lager_byt = [0usize; 8];
                for i in 0..600 {
                    let t = if (i / 120) % 2 == 0 { HOGER } else { VANSTER };
                    let a = std::time::Instant::now(); s.styr_vald(t); s.tick(spel::DT, false); let b = std::time::Instant::now();
                    let bild = s.rita(spel::DT).to_string(); let c = std::time::Instant::now();
                    // det som sidan byter: delarna (lager och del) som skiljer sig från förra bilden
                    let delar: Vec<String> = bild.split(spel::bild::LAGER).flat_map(|l| l.split(spel::bild::DEL).map(|d| d.to_string()).collect::<Vec<_>>()).collect();
                    if i >= 60 { ts += (b - a).as_secs_f64(); tr += (c - b).as_secs_f64(); kb += bild.len(); let inne = |d: &str| -> String { if d.starts_with("<!--t ") { d.splitn(2, "-->").nth(1).unwrap_or("").to_string() } else { d.to_string() } };
                    for (j, d) in delar.iter().enumerate() { if forra.get(j) != Some(d) { let bara_flytt = forra.get(j).map(|f| inne(f) == inne(d) && d.starts_with("<!--t ")).unwrap_or(false); let d = if bara_flytt { "<!--t 0 0-->" } else { d.as_str() }; byt += d.len(); let l = bild.split(spel::bild::LAGER).scan(0usize, |acc, l| { let n = l.split(spel::bild::DEL).count(); *acc += n; Some(*acc) }).position(|e| e > j).unwrap_or(7).min(7); lager_byt[l] += d.len(); } } }
                    if i == 300 && std::env::var("DELAR").is_ok() { let mut v: Vec<(usize, String, bool)> = delar.iter().enumerate().map(|(j, d)| (d.len(), d.chars().take(70).collect(), forra.get(j) == Some(d))).collect(); v.sort_by(|a, b| b.0.cmp(&a.0)); for x in v.iter().take(12) { println!("  {:6} {} {}", x.0, if x.2 { "samma" } else { "ny   " }, x.1); } }
                    if std::env::var("KAM").is_ok() && (290..296).contains(&i) { println!("  kam {:.5} {:.5} {:.5} f {}", s.kam.pos.x, s.kam.pos.y, s.kam.pos.z, s.kam.f); }
                    if std::env::var("FIGURER").is_ok() && i % 60 == 0 { let nycklar: Vec<u64> = (0..s.v.aktorer.len()).map(|a| spel::bild::aktor_nyckel(&s.v, a)).collect(); let byt = nycklar.iter().zip(fig_forra.iter()).filter(|(a, b)| a != b).count(); let ga = s.v.aktorer.iter().filter(|a| a.vel.plan().len() > 0.05).count(); println!("  bild {i}: {byt} av {} figurer ändrade, {ga} går", nycklar.len()); }
                    if std::env::var("FALT").is_ok() && i > 100 && i < 106 { if let Some(j) = (0..s.v.aktorer.len()).find(|&j| s.v.aktorer[j].namn == "Folket" && s.v.aktorer[j].vel.plan().len() < 0.01 && s.v.aktorer[j].synlig) { let a = &s.v.aktorer[j]; let p = s.v.pose(j); println!("  {j}: pos {:.5} {:.5} {:.5} vand_vis {:.4} blink {:.3} slap {:.3} hy {:.4} kropp {:.4} arm {:.4} klipp {:?} blend {:.3}", a.pos.x, a.pos.y, a.pos.z, a.vand_vis, a.blink, a.slap, p.hy, p.kropp, p.arm[0][0], a.klipp, a.blend); } }
                    if std::env::var("FIGURER").is_ok() { fig_forra = (0..s.v.aktorer.len()).map(|a| spel::bild::aktor_nyckel(&s.v, a)).collect(); }
                    forra = delar;
                }
                let td = spel::bild::tider(); let nb = 600.0; println!("  delar av ritningen (ms per bild): himlen {:.2}, marken {:.2}, listan och ordningen {:.2}, delarna {:.2}, resten {:.2}", td[0] / nb, td[1] / nb, td[2] / nb, td[3] / nb, td[4] / nb);
                { let t0 = std::time::Instant::now(); let mut x = 0u64; for _ in 0..100 { for a in 0..s.v.aktorer.len() { x ^= spel::bild::aktor_nyckel(&s.v, a); } } println!("  figurernas nycklar: {:.3} ms per bild ({} figurer) {}", t0.elapsed().as_secs_f64() * 10.0, s.v.aktorer.len(), x % 2); }
                let sl = spel::bild::slag_tider(); println!("  delarna per slag: block {:.2}, figurer {:.2}, saker {:.2}, föremål {:.2}, regn {:.2}, övrigt {:.2}", sl[0] / nb, sl[1] / nb, sl[2] / nb, sl[3] / nb, sl[4] / nb, sl[5] / nb);
                println!("{namn:28} spelet {:.2} ms, ritningen {:.2} ms, {:.0} kB per bild, byts {:.0} kB (per lager {:?})", ts / 540.0 * 1000.0, tr / 540.0 * 1000.0, kb as f64 / 540.0 / 1000.0, byt as f64 / 540.0 / 1000.0, lager_byt.iter().map(|x| x / 540 / 1000).collect::<Vec<_>>());
            }
        }
        Some("steg") => {
            // steglängd ur den ritade rörelsen, och steg per minut vid spelarens fart (gå 2,0, spring 5,2, smyg 1,0 m/s)
            use spel::rigg::Klipp as K;
            for (k, fart) in [(K::Ga, 2.0f32), (K::Springa, 5.2), (K::HukaGa, 1.0), (K::Krypa, 0.6)] { let c = spel::rigg::steg_per_cykel(k); println!("{k:?}: cykel {c:.2} m, {:.0} steg/min vid {fart} m/s", fart / c * 120.0); }
            // glidning i spelet: spelaren går och springer åt höger; foten som står på marken ska stå still i världen
            // (springa: figuren ritas alltid med en fot i marken fast löparen svävar en kort stund, därav högre gräns)
            use spel::kontroller::*;
            let mut fel = vec![];
            for (namn, t, grans) in [("gå", HOGER, 0.12f32), ("spring", HOGER | SPRINGA, 0.27), ("smyg", HOGER | HUKA, 0.15)] {
                let mut s = spel::Spel::ny_bana(1280.0, 720.0); let du = s.valt;
                for _ in 0..60 { s.styr_vald(t); s.tick(spel::DT, false); }
                let (mut forra, mut glid, mut gatt): (Option<(usize, f32)>, f32, f32) = (None, 0.0, 0.0); let x0 = s.v.aktorer[du].pos.x;
                for _ in 0..120 {
                    s.styr_vald(t); s.tick(spel::DT, false);
                    let a = &s.v.aktorer[du]; let l = spel::rigg::leder(&s.v.pose(du));
                    let mk = |f: usize| (l.fotled[f].1 - 6.0).min(l.ta[f].1 - 3.0);
                    let f0 = if mk(0) <= mk(1) { 0 } else { 1 }; let f = f0 * 2 + (l.fotled[f0].1 - 6.0 > l.ta[f0].1 - 3.0) as usize; // fot och häl/tå
                    let fx = a.pos.x + spel::rigg::kontakt_x(&l, f0) / 100.0 * a.vand.signum();
                    if let Some((ff, fx0)) = forra { if ff == f && mk(f0) < 2.0 { glid += (fx - fx0).abs(); } }
                    if std::env::var("SPAR").is_ok() { println!("  {namn} fot {f} x {fx:.3} mk {:.1} klipp {:?} fas {:.2}", mk(f0), a.klipp, a.fas); }
                    forra = Some((f, fx));
                }
                gatt = gatt.max(s.v.aktorer[du].pos.x - x0);
                let andel = glid / gatt.max(0.01);
                println!("{namn}: foten glider {:.0} cm på {:.1} m ({:.0} %)", glid * 100.0, gatt, andel * 100.0);
                if andel > grans { fel.push(namn); }
            }
            if !fel.is_empty() { println!("steg: glider för mycket: {fel:?}"); std::process::exit(1) } else { let spm = |k: K, v: f32| v / spel::rigg::steg_per_cykel(k) * 120.0; println!("steg: fötterna står still i marken; gå {:.0}, spring {:.0}, smyg {:.0} steg/min", spm(K::Ga, 2.0), spm(K::Springa, 5.2), spm(K::HukaGa, 1.0)); }
        }
        Some("led") => {
            let u = spel::utseende::utseende_ur("man, skägg, grön tunika, brun mantel, barhuvad", "led").unwrap();
            let an = Ansikte { mun: 7, blink: false, min: 0, sover: false, oga: (0, 0) };
            let mut poser: Vec<(Klipp, f32)> = vec![];
            for k in ALLA_KLIPP { poser.push((k, 0.1)); if matches!(k, Klipp::Ga | Klipp::Springa | Klipp::HukaGa | Klipp::Krypa | Klipp::Simma) { poser.push((k, 0.6)); } }
            let rader = (poser.len() + 8) / 9;
            let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2700 {}"><rect width="100%" height="100%" fill="#e8dcc0"/>"##, rader * 560);
            for (i, (k, f)) in poser.iter().enumerate() {
                let (x, y) = (150.0 + (i % 9) as f32 * 300.0, 450.0 + (i / 9) as f32 * 560.0); s.push_str(&format!(r##"<line x1="{}" x2="{}" y1="{y}" y2="{y}" stroke="#9a8a6a"/>"##, x - 140.0, x + 140.0));
                rita_person(&mut s, &u, &klipp(*k, 0.3, *f), x, y, 2.2, 1.0, &an, 0.0, 3.0);
                s.push_str(&format!(r#"<text x="{x}" y="{}" font-size="26" text-anchor="middle" font-family="sans-serif">{k:?} {f}</text>"#, y + 40.0));
            }
            s.push_str("</svg>");
            std::fs::write("/tmp/led.svg", &s).unwrap();
            println!("/tmp/led.svg: {} poser, {} kB", poser.len(), s.len() / 1024);
        }
        Some("takt") => {
            let (f, t) = omrade(&a[1]);
            let s = ny_spel(&bok, f, t);
            let ut: String = s.takter.iter().map(|t| format!("{}:{} {:?}\n", t.kap, t.vers, t.handlingar)).collect();
            match a.get(2) {
                Some(r) => {
                    let ref_text = std::fs::read_to_string(r).unwrap_or_default();
                    let mut fel = 0;
                    for (x, y) in ref_text.lines().zip(ut.lines()) { if x != y { fel += 1; println!("- {x}\n+ {y}"); } }
                    if ref_text.lines().count() != ut.lines().count() { fel += 1; println!("olika antal takter"); }
                    println!("{} takter, {fel} skillnader mot {r}", s.takter.len());
                    if fel > 0 { std::process::exit(1); }
                }
                None => print!("{ut}"),
            }
        }
        Some("spara") => {
            let (f, t) = omrade(&a[1]);
            let mut s = ny_spel(&bok, f, t);
            let namn = a.get(2).cloned();
            loop {
                println!("{} plats {:?}", s.rubrik(), s.v.plats);
                for ak in s.v.aktorer.iter().filter(|x| x.synlig && namn.as_ref().map(|n| &x.namn == n).unwrap_or(true)) { println!("   {} ({:.1},{:.2},{:.1}) {:?}", ak.namn, ak.pos.x, ak.pos.y, ak.pos.z, ak.mal); }
                let k = s.k; let mut n = 0;
                while s.k == k && n < 60 * 45 { s.tick(spel::DT, false); if s.klar() { s.nasta(); } n += 1; }
                if s.k == k { break; }
            }
        }
        Some("tid") => {
            use std::time::Instant;
            let (f, t) = omrade(&a[1]);
            let t0 = Instant::now();
            let mut s = ny_spel(&bok, f, t);
            s.lasfart = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(1.0);
            let regi = t0.elapsed().as_secs_f64();
            let (mut tick, mut rita, mut n) = (0.0f64, 0.0f64, 0u64);
            loop {
                let a = Instant::now(); s.tick(spel::DT, false); tick += a.elapsed().as_secs_f64();
                if n % 4 == 0 { let b = Instant::now(); let _ = s.rita(spel::DT).len(); rita += b.elapsed().as_secs_f64(); }
                n += 1;
                if s.klar() { if s.k + 1 >= s.takter.len() { break; } s.nasta(); }
            }
            let takter = s.takter.len() as f64;
            println!("{} takter, {} bilder ({:.0} s speltid): regi {:.0} ms, fysik {:.0} ms ({:.3} ms/bild), rita {:.0} ms ({:.2} ms/ritad bild)", takter, n, n as f64 / 60.0, regi * 1e3, tick * 1e3, tick * 1e3 / n as f64, rita * 1e3, rita * 1e3 / (n / 4) as f64);
        }
        Some("mala") => {
            use spel::pensel;
            let sort = a.get(1).cloned().unwrap_or("busk".into());
            let mut reg = pensel::Reglage::default();
            let (mut fran, mut till) = (0u64, 8u64);
            let mut farger: Vec<String> = spel::recept::alla().into_iter().find(|r| r.0 == sort).map(|r| r.2.iter().map(|s| s.to_string()).collect()).unwrap_or(vec!["#5a7a42".into()]);
            let mut ut = format!("/tmp/mala-{sort}.svg");
            for x in &a[2..] {
                let Some((k, v)) = x.split_once('=') else { continue };
                let f = || v.parse::<f32>().unwrap_or(1.0);
                match k {
                    "detalj" => reg.detalj = v.parse().unwrap_or(0), "lov" => reg.lov = f(), "budget" => reg.budget = f(), "gras" => reg.gras = f(), "ojamn" => reg.ojamn = f(),
                    "fro" => { let (p, q) = v.split_once("..").unwrap_or((v, v)); fran = p.parse().unwrap_or(0); till = q.parse::<u64>().map(|q| q.max(fran + 1)).unwrap_or(fran + 1); }
                    "farg" => farger = v.split(',').map(|s| s.to_string()).collect(),
                    "ut" => ut = v.to_string(),
                    _ => eprintln!("okänt reglage {k}"),
                }
            }
            let fargref: Vec<&str> = farger.iter().map(|s| s.as_str()).collect();
            let skala = match sort.as_str() { "trad" | "palm" => 0.5, "oliv" => 0.6, "hus" => 0.45, _ => 1.0 };
            let n = (till - fran) as usize; let kol = n.min(6);
            let mut svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}"><rect width="100%" height="100%" fill="#e8dcc0"/>"##, kol * 300, (n + kol - 1) / kol * 300);
            for (i, fro) in (fran..till).enumerate() {
                let m = pensel::mala_med(&sort, &fargref, pensel::fro(&sort, fro as usize), spel::recept::LJUS, reg);
                let inne = pensel::drag::motiv_svg(&m);
                println!("frö {fro:>3}: {:>3} element, {:>5.1} kB", inne.matches("<path").count(), inne.len() as f32 / 1024.0);
                svg.push_str(&format!(r##"<g transform="translate({} {}) scale({skala})">{inne}</g><text x="{}" y="{}" font-size="18" fill="#555">{fro}</text>"##, (i % kol) * 300 + 150, (i / kol) * 300 + 260, (i % kol) * 300 + 10, (i / kol) * 300 + 290));
            }
            svg.push_str("</svg>");
            std::fs::write(&ut, svg).unwrap();
            println!("→ {ut}  ({sort}, frön {fran}..{till}, {reg:?})");
        }
        Some("nivaer") => {
            use spel::pensel;
            let fron: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(4);
            // formen med färgen utskriven (palettens ordning kan skilja mellan nivåerna)
            let nyckel = |m: &pensel::drag::Motiv, d: &pensel::drag::Del| { use pensel::drag::Del::*; let c = m.palett.get(d.farg() as usize).copied().unwrap_or_default(); match d { Yta { ringar, .. } => format!("Y{c:?}{ringar:?}"), Band { pkt, .. } => format!("B{c:?}{pkt:?}"), Blad { a, b, w, .. } => format!("L{c:?}{a:?}{b:?}{w}") } };
            let (mut fel, mut alla) = (vec![], 0);
            for (namn, _, farger) in spel::recept::alla().into_iter() {
                for i in 0..fron {
                    let m = |n: u8| pensel::mala_med(namn, farger, pensel::fro(namn, i as usize), (-0.6, -0.8), pensel::Reglage { detalj: n, ..Default::default() });
                    let (nara, fjarr) = (m(0), m(2));
                    let har: std::collections::HashSet<String> = nara.delar.iter().map(|d| nyckel(&nara, d)).collect();
                    let saknas = fjarr.delar.iter().filter(|d| !har.contains(&nyckel(&fjarr, d))).count();
                    alla += 1;
                    if saknas > 0 { fel.push(format!("{namn}#{i}: {saknas} av {} delar", fjarr.delar.len())); }
                }
            }
            println!("{} av {alla} motiv byter form mellan nära och fjärran{}", fel.len(), if fel.is_empty() { String::new() } else { format!(": {}", fel.iter().take(30).cloned().collect::<Vec<_>>().join(", ")) });
            if !fel.is_empty() { std::process::exit(1) }
        }
        Some("ark") => {
            use spel::pensel::{self, drag::Del};
            let valda: Option<Vec<String>> = a.get(1).filter(|s| !s.contains('=')).map(|s| s.split(',').map(|x| x.to_string()).collect());
            let opt = |k: &str| a.iter().find_map(|x| x.strip_prefix(&format!("{k}=")).map(|s| s.to_string()));
            let fron: usize = opt("fron").and_then(|s| s.parse().ok()).unwrap_or(4);
            let detalj: u8 = opt("detalj").and_then(|s| s.parse().ok()).unwrap_or(0);
            let ut = opt("ut").unwrap_or("/tmp/ark/alla.svg".into());
            let recept: Vec<_> = spel::recept::alla().into_iter().filter(|r| valda.as_ref().map(|v| v.iter().any(|x| x == r.0)).unwrap_or(true)).collect();
            let (cw, ch) = (260.0f32, 220.0f32);
            let mut svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}"><style>{}</style><rect width="100%" height="100%" fill="#8fb4d8"/>"##, 110.0 + fron as f32 * cw, recept.len() as f32 * ch, spel::bild::toner_dag());
            for (rad, (namn, _, farger)) in recept.iter().enumerate() {
                svg.push_str(&format!(r##"<text x="8" y="{}" font-size="20" fill="#444">{namn}</text>"##, rad as f32 * ch + ch / 2.0));
                for i in 0..fron {
                    let m = pensel::mala_med(namn, farger, pensel::fro(namn, i), spel::recept::LJUS, pensel::Reglage { detalj, ..Default::default() });
                    // motivets utsträckning → skala som fyller rutan
                    let mut bb = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
                    let mut ta = |p: (f32, f32)| { bb = (bb.0.min(p.0), bb.1.min(p.1), bb.2.max(p.0), bb.3.max(p.1)); };
                    for d in &m.delar { match d { Del::Yta { ringar, .. } => ringar.iter().flatten().for_each(|p| ta(*p)), Del::Band { pkt, .. } => pkt.iter().for_each(|p| ta((p.0, p.1))), Del::Blad { a, b, .. } => { ta(*a); ta(*b); } } }
                    let s = ((cw - 30.0) / (bb.2 - bb.0).max(1.0)).min((ch - 30.0) / (bb.3 - bb.1).max(1.0));
                    let (x, y) = (110.0 + i as f32 * cw + cw / 2.0 - (bb.0 + bb.2) / 2.0 * s, rad as f32 * ch + ch - 15.0 - bb.3 * s);
                    svg.push_str(&format!(r##"<g transform="translate({x:.1} {y:.1}) scale({s:.4})">{}</g>"##, pensel::drag::motiv_svg(&m)));
                }
            }
            svg.push_str("</svg>");
            std::fs::write(&ut, svg).unwrap();
            println!("→ {ut} ({} sorter × {fron} frön, detalj {detalj})", recept.len());
        }
        Some("mangd") => {
            use spel::plats::{mangd::{self, Hur}, saker, sakernas_z_for, PLATSER};
            let mut fel = vec![];
            println!("{:<13} {:<12} {:>22} {:>9}   källa", "plats", "sort", "rimligt (låg–hög)", "placerat");
            for (ti, t) in PLATSER.iter().enumerate().filter(|t| t.1.bygge.is_empty()) {
                // placerat på en lång sträcka (utom scenens mitt): täthet per hektar, eller antal
                let alla = saker(ti, -3000.0, 3000.0);
                for r in mangd::MANGD.iter().filter(|r| r.plats == t.namn) {
                    let n = alla.iter().filter(|s| s.0 == r.sort).count() as f32;
                    let (rimligt, placerat, ok) = match r.hur {
                        Hur::Tathet(l, _, h) => { let (za, zb) = sakernas_z_for(t, r.sort); let ha = (6000.0 - 14.0) * (zb - za) / 10_000.0; let d = n / ha; (format!("{l:.0}–{h:.0} /ha"), format!("{d:.0} /ha"), d >= l * 0.85 && d <= h * 1.15) }
                        Hur::Antal(l, _, h) => (format!("{l}–{h} st"), format!("{n:.0} st"), n >= l as f32 && n <= h as f32),
                        Hur::Rad(steg) => (format!("var {steg} m"), format!("{n:.0} st"), n > 0.0),
                        // en fast placering: precis en av sorten vid sin plats (förut jämfördes alla av sorten med 1 – två
                        // avsiktliga lerhus vid Nilen gav fel, som pipefail avslöjade 2026-12-15)
                        Hur::Fast(x, z) => { let vid = alla.iter().filter(|s| s.0 == r.sort && (s.1 - x).abs() < 1.5 && (s.2 - z).abs() < 1.5).count(); (format!("vid ({x}, {z})"), format!("{vid} st där"), vid == 1) }
                    };
                    println!("{:<13} {:<12} {:>22} {:>9} {} {}", t.namn, r.sort, rimligt, placerat, if ok { " " } else { "!" }, r.kalla.chars().take(70).collect::<String>());
                    if !ok { fel.push(format!("{} {}: {placerat}, rimligt {rimligt}", t.namn, r.sort)); }
                }
                // en bild: kameran i normalläge på några ställen; räkna det som syns
                let mut mest = (0usize, 0usize);
                for kx in [0.0f32, 37.0, 150.0, -420.0] {
                    let mut k = spel::v3::Kamera::ny(1280.0, 720.0); k.pos.x = kx;
                    let halv = k.synligt(k.djup(spel::v3::v3(0.0, 0.0, -90.0))) / 2.0 + 12.0;
                    let syns: Vec<_> = saker(ti, kx - halv, kx + halv).into_iter().filter(|s| k.proj(spel::v3::v3(s.1, 0.0, s.2)).map(|p| p.0 > -150.0 && p.0 < 1430.0 && spel::recept::motiv_for(s.0).map(|m| spel::recept::bredd(m) * p.2 / 100.0 * s.3 * 2.0 >= spel::recept::MIN_PX).unwrap_or(true)).unwrap_or(false)).collect();
                    // element med detaljnivå: samma val som bilden gör (recept::niva efter bredden på skärmen)
                    let el: usize = syns.iter().map(|s| match spel::recept::motiv_for(s.0) { Some(m) => { let sc = k.proj(spel::v3::v3(s.1, 0.0, s.2)).map(|p| p.2).unwrap_or(1.0); let px = spel::recept::bredd(m) * sc / 100.0 * s.3 * 2.0; if px < spel::recept::MIN_PX { 0 } else { spel::recept::element(m, spel::recept::niva(px)) } } None => mangd::element(s.0) }).sum();
                    if syns.len() > mest.0 { mest = (syns.len(), el); }
                }
                if mest.0 > 0 { println!("{:<13} {:<12} {:>22} {:>9}   ≈ {} element", t.namn, "(en bild)", format!("högst {} saker", mangd::MAX_SAKER_I_BILD), format!("{} st", mest.0), mest.1); }
                if mest.0 > mangd::MAX_SAKER_I_BILD || mest.1 > mangd::MAX_ELEMENT_I_BILD { fel.push(format!("{}: {} saker, ≈{} element i en bild (budget {} / {})", t.namn, mest.0, mest.1, mangd::MAX_SAKER_I_BILD, mangd::MAX_ELEMENT_I_BILD)); }
            }
            if !fel.is_empty() { eprintln!("\nutanför det rimliga eller över budgeten:\n  {}", fel.join("\n  ")); std::process::exit(1); }
            println!("\nalla mängder rimliga och inom budget");
        }
        _ => { eprintln!("verk scen|led|takt|spara|mangd – se början av src/bin/verk.rs"); std::process::exit(2); }
    }
}
