//! inputs: src/ruta.rs src/text.rs src/sida.rs
//! BIBELTEXTEN I RUTAN (allvarligaste kontrollen): läser varje renderad sida och kontrollerar för varje text-
//! och pratbubbla (data-tb) i varje ruta (data-mark ger rutans bredd och höjd):
//!   ruta_utanför   – textrutan/bubblan går utanför rutan (klipps av)
//!   rad_för_bred   – en rads låsta bredd (textLength) är bredare än rutans insida
//!   rad_utanför    – en rads baslinje ligger utanför sin ruta
//!   rad_olåst      – en rad saknar textLength (kan bli bredare med ett annat typsnitt)
//!   rad_utan_kontur– en rad ritas inte med bokstävernas konturer (då beror den på läsarens typsnitt)
//! Användning: rx dev/checks/text.rs [KATALOG]   (utan katalog: dev/ovning/ovning.txt → /tmp/ov)

fn tal(s: &str, nyckel: &str) -> Option<f32> {
    let i = s.find(&format!(" {nyckel}=\""))? + nyckel.len() + 3;
    s[i..].split('"').next()?.parse().ok()
}
let dir = std::env::args().nth(1).unwrap_or_else(|| {
    let _ = sh_full("./target/release/serieverk rita dev/ovning/ovning.txt --ut /tmp/ov");
    "/tmp/ov".to_string()
});
let mut fel: std::collections::BTreeMap<&str, (usize, Vec<String>)> = Default::default();
let (mut rutor, mut boxar, mut rader) = (0usize, 0usize, 0usize);
let mut filer: Vec<String> = std::fs::read_dir(&dir)?.filter_map(|e| e.ok()).map(|e| e.path().display().to_string()).filter(|p| p.ends_with(".svg") && p.contains("sida-")).collect();
filer.sort();
for fil in &filer {
    let svg = read(fil)?;
    let namn = fil.rsplit('/').next().unwrap_or(fil).trim_end_matches(".svg").to_string();
    for (r, del) in svg.split("<clipPath id=\"").skip(1).enumerate() {
        rutor += 1;
        let mark: Vec<f32> = del.split("data-mark=\"").nth(1).and_then(|s| s.split('"').next()).map(|s| s.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default();
        let mut noter = |regel: &'static str, txt: String| { let e = fel.entry(regel).or_default(); e.0 += 1; if e.1.len() < 8 { e.1.push(format!("{namn} ruta {}: {txt}", r + 1)); } };
        if mark.len() < 4 { if del.contains("data-tb=") { noter("ruta_utan_mått", String::new()); } continue; }
        let (bh, bw) = (mark[1], mark[3]);
        for tb in del.split("<g data-tb=\"").skip(1) {
            boxar += 1;
            let Some(v) = tb.split('"').next() else { continue };
            let b: Vec<f32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
            if b.len() != 4 { continue; }
            let (x, y, w, h) = (b[0], b[1], b[2], b[3]);
            let utdrag: String = tb.split("<tspan").nth(1).and_then(|s| s.split('>').nth(1)).map(|s| s.split('<').next().unwrap_or("").chars().take(40).collect()).unwrap_or_default();
            if x < -0.5 || y < -0.5 || x + w > bw + 0.5 || y + h > bh + 0.5 { noter("ruta_utanför", format!("[{x:.0},{y:.0} {w:.0}×{h:.0}] i ruta {bw:.0}×{bh:.0}: «{utdrag}»")); }
            let hel = tb.split("</text>").next().unwrap_or("");
            let (former, text) = hel.split_once("<text").map(|(a, b)| (a, b)).unwrap_or(("", hel));
            let n_former = former.matches("<g transform=\"translate(").count();
            if n_former != text.matches("<tspan").count() { noter("rad_utan_kontur", format!("{} konturrader, {} textrader: «{utdrag}»", n_former, text.matches("<tspan").count())); }
            let fs = tal(text, "font-size").unwrap_or(12.0);
            let mut ylinje = tal(text.split("<tspan").next().unwrap_or(""), "y").unwrap_or(y);
            for ts in text.split("<tspan").skip(1) {
                rader += 1;
                ylinje += tal(ts, "dy").unwrap_or(0.0);
                let rad: String = ts.split('>').nth(1).map(|s| s.split('<').next().unwrap_or("").to_string()).unwrap_or_default();
                match tal(ts, "textLength") {
                    None => noter("rad_olåst", format!("«{rad}»")),
                    Some(l) => if l > w - fs * 0.3 + 0.5 { noter("rad_för_bred", format!("{l:.0} px i ruta {w:.0} px: «{rad}»")); },
                }
                if ylinje < y + fs * 0.5 || ylinje > y + h + 0.5 || ylinje > bh { noter("rad_utanför", format!("baslinje {ylinje:.0} utanför [{y:.0}..{:.0}]: «{rad}»", y + h)); }
            }
        }
    }
}
let mut summa = 0;
for (regel, (n, ex)) in &fel { summa += n; println!("{regel}: {n}"); for e in ex { println!("    {e}"); } }
println!("text: {} sidor, {rutor} rutor, {boxar} textrutor/bubblor, {rader} rader, {summa} fel", filer.len());
check!(summa == 0, "bibeltext utanför sin ruta: {summa} fel");
