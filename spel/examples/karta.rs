//! Kartan som filer att titta på: ut/karta/{namn}.svg för några verser och zoomnivåer (cargo run --example karta)
use spel::karta::Vy;

fn main() {
    std::fs::create_dir_all("ut/karta").unwrap();
    let mut fall = vec![
        ("markus-1-21", Vy::over("MRK", 1, 21, "Markus 1:21".into(), 1280.0, 720.0)),
        ("jona-1-3", Vy::over("JON", 1, 3, "Jona 1:3".into(), 1280.0, 720.0)),
        ("markus-1-22", Vy::over("MRK", 1, 22, "Markus 1:22".into(), 1280.0, 720.0)),
    ];
    let mut hela = Vy::over("", 0, 0, "Bibelns länder".into(), 1280.0, 720.0);
    hela.zooma(0.05, 640.0, 360.0);
    fall.push(("hela", hela));
    let mut nara = Vy::over("", 0, 0, "Jerusalem".into(), 1280.0, 720.0);
    nara.zooma(4.0, 640.0, 360.0);
    fall.push(("jerusalem-nara", nara));
    let mut narmast = Vy::over("", 0, 0, "Jerusalem".into(), 1280.0, 720.0);
    narmast.zooma(100.0, 640.0, 360.0);
    fall.push(("jerusalem-narmast", narmast));
    for (namn, v) in fall {
        let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="1280" height="720" viewBox="0 0 1280 720">{}</svg>"#, v.svg());
        println!("{namn}: {} kB, skala {:.2}", svg.len() / 1024, v.skala);
        std::fs::write(format!("ut/karta/{namn}.svg"), svg).unwrap();
    }
}
