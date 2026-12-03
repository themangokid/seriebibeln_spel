#!/usr/bin/env rx
//! gen: probe: ritar varje miljö och varianter (väder, tid, årstid) som galleri — design/miljoer.rs → ut/galleri/ (HTML + PNG) + varningar
---
[dependencies]
serieverk = { path = ".." }
resvg = "0.45"
---
let data: &'static [u8] = Box::leak(read_bytes("lib/bibliotek.bin")?.into_boxed_slice());
let bib = serieverk::pack::las(data).map_err(std::io::Error::other)?;
let ttf = read_bytes("lib/comic-neue-700.ttf")?;
// svenskt visningsnamn per miljö (första ordet i språktabellen som pekar dit)
let namn_for = |m: &str| serieverk::begrepp::sprak::MILJOORD.iter().find(|(_, v)| *v == m).map(|(k, _)| k.to_string()).unwrap_or(m.to_string());
let mut manus = String::from("titel: Miljögalleri\nrutor per sida: 9\nfigur: Kim = kvinna, gul tröja\n");
let miljoer: Vec<&str> = serieverk::bakgrund::alla().collect();
for m in &miljoer {
    let n = namn_for(m);
    manus += &format!("ruta: {n}\ntext: {n}\nKim\n");
}
// varianter: tid, väder, årstid
for (spec, text) in [("äng, natt", "äng · natt"), ("äng, kväll", "äng · kväll"), ("äng, morgon", "äng · morgon"), ("by, regn", "by · regn"), ("stad, åska", "stad · åska"), ("skog, dimma", "skog · dimma"),
    ("äng, snöfall, vinter", "äng · snöfall · vinter"), ("park, höst, blåst", "park · höst · blåst"), ("by, vår", "by · vår"), ("strand, kväll", "strand · kväll"), ("stad, natt", "stad · natt"), ("sjö, vinter", "sjö · vinter")] {
    manus += &format!("ruta: {spec}\ntext: {text}\nKim\nträd\nbuske\n");
}
write("ut/galleri/galleri.txt", &manus)?;
let s = serieverk::rendera(&manus, &bib);
let mut opt = resvg::usvg::Options::default();
opt.fontdb_mut().load_font_data(ttf);
for (i, svg) in s.sidor.iter().enumerate() {
    let tree = resvg::usvg::Tree::from_str(svg, &opt)?;
    let mut pm = resvg::tiny_skia::Pixmap::new(1000, 1414).context("pixmap")?;
    resvg::render(&tree, resvg::tiny_skia::Transform::default(), &mut pm.as_mut());
    pm.save_png(format!("ut/galleri/sida-{:02}.png", i + 1))?;
}
let html = format!("<!DOCTYPE html><meta charset=\"utf-8\"><title>Miljögalleri</title><body style=\"background:#3b332e;display:flex;flex-direction:column;align-items:center;gap:24px\">{}</body>", s.sidor.join(""));
write("ut/galleri/galleri.html", html)?;
println!("{} miljöer + 12 varianter, {} sidor, {} varningar", miljoer.len(), s.sidor.len(), s.varningar.len());
for v in &s.varningar { println!("  {v}"); }
check!(s.varningar.is_empty(), "galleriet gav varningar");
