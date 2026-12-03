---
[dependencies]
serieverk = { path = "/home/claude/serieverk" }
---
// en figur som fristående SVG (för import i klad): tre kvart och framifrån bredvid varandra
use serieverk::manus::figur_mods;
let mut mods = figur_mods("man, skägg, grått hår, blå tunika, brun mantel, blå ögon");
mods.biblisk = true;
let a = serieverk::former::figur("Petrus", &mods, "sta", "neutral");
let b = serieverk::former::figur("Petrus", &mods, "sta@fram", "neutral");
let k = 5.0;
let (w, h) = (900.0, (a.h * k + 80.0).ceil());
let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" fill="#f4eee2"/><g id="tre" transform="translate(250 {}) scale({k})">{}</g><g id="fram" transform="translate(650 {}) scale({k})">{}</g></svg>"##, h - 40.0, a.svg, h - 40.0, b.svg);
write("/home/claude/klad_test/petrus.svg", &svg)?;
println!("{} B, {}x{}", svg.len(), w, h);
