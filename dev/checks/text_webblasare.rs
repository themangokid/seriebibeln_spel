//! use: html js
//! inputs: src/ruta.rs src/text.rs
//! BIBELTEXTEN I EN RIKTIG WEBBLÄSARE: headless Chrome ritar de sidor som har mest text i minst rutor
//! (och ett slumpurval), mäter varje textrads verkliga yta (getBBox) och jämför med textrutan/bubblan och rutan.
//! Körs två gånger: med rätt typsnitt (Comic Neue, inbäddat) och med ett mycket bredare reservtypsnitt
//! (DejaVu Sans) – textLength ska hålla raden inne i rutan även då.
//! Användning: rx dev/checks/text_webblasare.rs [KATALOG] [ANTAL]

let dir = std::env::args().nth(1).unwrap_or("/tmp/alla".into());
let antal: usize = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(120);
// urval: flest textrader per sida först, sedan var 97:e sida
let mut sidor: Vec<(usize, String)> = std::fs::read_dir(&dir)?.filter_map(|e| e.ok()).map(|e| e.path().display().to_string()).filter(|p| p.ends_with(".svg") && p.contains("sida-")).map(|p| { let n = read(&p).map(|s| s.matches("<tspan").count()).unwrap_or(0); (n, p) }).collect();
sidor.sort();
let mut urval: Vec<String> = sidor.iter().rev().take(antal / 2).map(|(_, p)| p.clone()).collect();
urval.extend(sidor.iter().step_by(97).take(antal - antal / 2).map(|(_, p)| p.clone()));
let woff = std::fs::read("lib/comic-neue-700.woff2")?;
let b64 = {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::new();
    for c in woff.chunks(3) { let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 { if k <= c.len() { s.push(T[(n >> (18 - 6 * k) & 63) as usize] as char); } else { s.push('='); } } }
    s
};
let matning: js::Tokens = quote! {
    var ut = [];
    var sidor = document.querySelectorAll("div.sida");
    for (var si = 0; si < sidor.length; si++) {
        var paneler = sidor[si].querySelectorAll("g[data-tb]");
        for (var i = 0; i < paneler.length; i++) {
            var g = paneler[i];
            var b = g.getAttribute("data-tb").split(",").map(Number);
            var t = g.querySelector("text");
            var tspans = t.querySelectorAll("tspan");
            for (var k = 0; k < tspans.length; k++) {
                var n = tspans[k].getNumberOfChars();
                if (n == 0) { continue; }
                var a = tspans[k].getStartPositionOfChar(0);
                var e = tspans[k].getEndPositionOfChar(n - 1);
                var x0 = Math.min(a.x, e.x); var x1 = Math.max(a.x, e.x);
                if (x0 < b[0] - 0.5 || x1 > b[0] + b[2] + 0.5) {
                    ut.push(sidor[si].getAttribute("data-namn") + " | " + x0.toFixed(1) + ".." + x1.toFixed(1) + " utanför " + b[0] + ".." + (b[0] + b[2]) + " | " + tspans[k].textContent);
                }
            }
        }
    }
    document.getElementById("ut").textContent = "FEL " + ut.length + "\n" + ut.slice(0, 30).join("\n");
};
let js = js_text(&matning)?;
js_check(&js)?;
let mut summa = 0;
for (namn, familj) in [("Comic Neue (rätt typsnitt)", "'Comic Neue'"), ("DejaVu Sans (bredare reserv)", "'DejaVu Sans'")] {
    let mut kropp = String::new();
    for p in &urval {
        let svg = read(p)?;
        let svg = svg.replace("'Comic Neue','Comic Sans MS','Chalkboard SE',sans-serif", &familj.replace('\'', "&apos;"));
        kropp.push_str(&format!("<div class=\"sida\" data-namn=\"{}\">{}</div>", p.rsplit('/').next().unwrap_or(""), svg.split_once("<svg").map(|(_, r)| format!("<svg{r}")).unwrap_or_default()));
    }
    let sida = format!("<!DOCTYPE html><html><head><meta charset=\"utf-8\"><style>@font-face{{font-family:'Comic Neue';font-weight:700;src:url(data:font/woff2;base64,{b64})}} div.sida svg{{width:800px;height:auto}}</style></head><body><pre id=\"ut\">ej körd</pre>{kropp}<script>document.fonts.ready.then(function(){{{js}}});</script></body></html>");
    write("/tmp/text_webblasare.html", &sida)?;
    let dom = rendered_dom("/tmp/text_webblasare.html")?;
    let ut = dom.split("<pre id=\"ut\">").nth(1).and_then(|s| s.split("</pre>").next()).unwrap_or("ingen mätning").to_string();
    let n: usize = ut.strip_prefix("FEL ").and_then(|s| s.split_whitespace().next()).and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
    println!("{namn}: {} sidor, {} rader utanför", urval.len(), if n == usize::MAX { "?".to_string() } else { n.to_string() });
    for rad in ut.lines().skip(1).take(8) { println!("    {rad}"); }
    summa += if n == usize::MAX { 1 } else { n };
}
check!(summa == 0, "bibeltext utanför sin ruta i webbläsaren");
