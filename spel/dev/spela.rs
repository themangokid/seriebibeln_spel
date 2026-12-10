#!/usr/bin/env rx
//! Snabbt till spelbart (användaren 2026-12-10: "skapa och uppdatera filerna snabbare … bara kompilera vissa delar"):
//! bygger bara det som behövs för att spela – wasm utan länktidsoptimering (profilen wasmsnabb), sidan, WebGL-sidan och
//! zippen – och tar en skärmbild om man vill. Inga prov, ingen fysik för hela Bibeln, inga Chrome-prov.
//!   rx dev/spela.rs                 bygg (~5–10 s efter en ändring i koden, ~3 s efter en ändring bara i data)
//!   rx dev/spela.rs bana N          + öppna bana N (Öva-menyn, 0 = första i design/banor.rs) och ta en skärmbild
//!   rx dev/spela.rs BOK             + öppna boken och ta en skärmbild
//!   MANUS=1 rx dev/spela.rs         gör också om manus (66 böcker; behövs när regin, texten eller planen ändrats)
//! Bildtakten mäts ALDRIG på det här bygget (sidans titel säger det); kedjan `rx dev/make.rs` bygger det riktiga och
//! kör alla prov – den körs före varje sammanslagning.
let t0 = std::time::Instant::now();
let steg = |namn: &str, kmd: &str| -> Result<()> {
    let t = std::time::Instant::now();
    let (c, ut, fel) = sh_full(kmd)?;
    let rad = ut.lines().filter(|l| !l.starts_with("rx:")).last().unwrap_or("").to_string();
    check!(c == 0, "{namn} misslyckades:\n{fel}{ut}");
    println!("{namn:<10} {:>5.1} s  {}", t.elapsed().as_secs_f64(), rad.chars().take(110).collect::<String>());
    Ok(())
};
steg("sidan", "SNABB=1 rx gen/spelare.rs")?;
steg("webgl", "rx gen/spelare_webgl.rs")?;
let a: Vec<String> = args();
if !a.is_empty() {
    let bok = if a[0] == "bana" { "MRK".to_string() } else { a[0].clone() };
    let extra = if a[0] == "bana" { format!(" bana {}", a.get(1).cloned().unwrap_or("0".into())) } else { String::new() };
    steg("bild", &format!("rx dev/webgl_sida.rs {bok}{extra}"))?;
    println!("skärmbild: /tmp/webgl-sida-gl.png");
}
println!("spelbart på {:.1} s → ut/spelet.html, ut/spelet.zip (snabbygge)", t0.elapsed().as_secs_f64());
