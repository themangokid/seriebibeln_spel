#!/usr/bin/env rx
//! Ritbordet: valda penselmotiv stora, alla varianter i en rad per sak, i närbildsnivå – att titta på medan man ritar.
//! Samma kod som spelet (src/pensel.rs + src/saker.rs). Ut: ut/ritbord.svg (vektor) och /tmp/ritbord.png (bara för att titta).
//! rx dev/ritbord.rs SAK [SAK …]   (utan SAK: alla saker i src/saker.rs)
#[path = "../src/pensel.rs"] mod pensel;
#[path = "../design/recept.rs"] mod recept;
let mut namn: Vec<String> = args();
if namn.is_empty() { namn = recept::alla().into_iter().map(|r| r.0.to_string()).filter(|n| pensel::saker::har(n)).collect(); }
let (cell_b, cell_h) = (360.0f32, 300.0f32);
let mut kropp = String::new();
let mut max_var = 1;
for (rad, n) in namn.iter().enumerate() {
    let Some((_, antal, farger)) = recept::alla().into_iter().find(|r| r.0 == n.as_str()) else { println!("okänt recept: {n}"); continue };
    max_var = max_var.max(*antal);
    let halv = recept::bredd(n);
    // skalan ur den största varianten (verklig utsträckning, inte bara bredden)
    let mut lada = (0.0f32, 0.0f32);
    for i in 0..*antal { for del in &pensel::mala(n, farger, pensel::fro(n, i), recept::LJUS).delar { let pkt: Vec<(f32, f32)> = match del { pensel::drag::Del::Yta { ringar, .. } => ringar.iter().flatten().copied().collect(), pensel::drag::Del::Band { pkt, .. } => pkt.iter().map(|q| (q.0, q.1)).collect(), pensel::drag::Del::Blad { a, b, .. } => vec![*a, *b] }; for q in pkt { lada = (lada.0.max(q.0.abs()), lada.1.max(-q.1)); } } }
    let skala = (cell_b * 0.45 / lada.0.max(1.0)).min(cell_h * 0.78 / lada.1.max(1.0));
    let y = (rad as f32 + 1.0) * cell_h - 30.0;
    kropp.push_str(&format!(r##"<text x="8" y="{}" font-size="16" fill="#5a4a3a">{n}</text>"##, y - cell_h + 50.0));
    for i in 0..*antal {
        let m = pensel::mala(n, farger, pensel::fro(n, i), recept::LJUS);
        let x = 120.0 + i as f32 * cell_b + cell_b / 2.0;
        kropp.push_str(&format!(r##"<ellipse cx="{x}" cy="{y}" rx="{}" ry="{}" fill="#00000022"/><g transform="translate({x} {y}) scale({skala})">{}</g>"##, halv * skala, halv * skala * 0.12, pensel::drag::motiv_svg(&m)));
    }
}
let (b, h) = (120.0 + max_var as f32 * cell_b, namn.len() as f32 * cell_h + 20.0);
let svg = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {b} {h}" width="{b}" height="{h}"><rect width="{b}" height="{h}" fill="#efe4c8"/>{kropp}</svg>"##);
write("ut/ritbord.svg", &svg)?;
sh!("rsvg-convert -w {} ut/ritbord.svg -o /tmp/ritbord.png", (b as usize).min(1800))?;
println!("ritbord: {} saker → ut/ritbord.svg, /tmp/ritbord.png", namn.len());
