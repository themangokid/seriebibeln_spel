#!/usr/bin/env rx
//! inputs: src/**/*.rs design/*.rs exempel/*.txt lib/bibliotek.bin
//! Varje exempelmanus ritas utan saknade bilder, med rätt antal sidor, och SVG:erna är giltiga (resvg tolkar dem).
---
[dependencies]
serieverk = { path = "../.." }
resvg = "0.45"
---
let data: &'static [u8] = Box::leak(read_bytes("lib/bibliotek.bin")?.into_boxed_slice());
let bib = serieverk::pack::las(data).map_err(std::io::Error::other)?;
for (fil, sidor_vantat) in [("exempel/demo.txt", 2), ("exempel/miljoer.txt", 2), ("exempel/test.txt", 1), ("exempel/20-sidor.txt", 20), ("exempel/platser.txt", 2)] {
    let s = serieverk::rendera(&read(fil)?, &bib);
    let saknas: Vec<&String> = s.varningar.iter().filter(|v| v.contains("ingen bild")).collect();
    check!(saknas.is_empty(), "{fil}: {saknas:?}");
    check_eq!(s.sidor.len(), sidor_vantat);
    for (i, svg) in s.sidor.iter().enumerate() {
        check!(resvg::usvg::Tree::from_str(svg, &Default::default()).is_ok(), "{fil} sida {} är inte giltig SVG", i + 1);
        check!(!svg.contains("NaN") && !svg.contains("inf"), "{fil} sida {}: ogiltiga tal", i + 1);
    }
}
// licensval: med "licens: utan sa" får inga share-alike-set (OpenMoji) användas
let sa: Vec<u8> = bib.set.iter().enumerate().filter(|(_, s)| s.licens.contains("SA")).map(|(i, _)| i as u8).collect();
check!(!sa.is_empty(), "inget share-alike-set i biblioteket");
let ord = "ruta: äng\nfrån vänster: Eva, orm, äpple, hund, katt, raket, gitarr, kamera, drake, robot, svamp, pingvin";
let med = serieverk::rendera(&format!("{ord}"), &bib);
let utan = serieverk::rendera(&format!("licens: utan sa\n{ord}"), &bib);
check!(!utan.anvanda_set.iter().any(|s| sa.contains(s)), "utan sa använde ändå share-alike");
check_eq!(med.varningar.len(), utan.varningar.len());
checks_done();
