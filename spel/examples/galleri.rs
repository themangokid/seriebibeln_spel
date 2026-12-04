//! Rollgalleri: alla roller i NT med kropp, i ordning efter antal repliker – för att granska utseendet.
//! Skriver /tmp/galleri.svg. Roller utan kropp (Gud, röster) listas under bilden i stället för att ritas.
use spel::gen::rollista::{RollSlag, ROLLER};
use spel::rigg::{klipp, rita_person, Ansikte, Klipp};
use spel::utseende::utseende_ur;
fn main() {
    let mut roller: Vec<_> = ROLLER.iter().collect();
    roller.sort_by(|a, b| b.repliker.cmp(&a.repliker));
    let (kol, bw, bh) = (12usize, 110.0f32, 190.0f32);
    let synliga: Vec<_> = roller.iter().filter(|r| matches!(r.slag, RollSlag::Person | RollSlag::Grupp)).take(84).collect();
    let rader = (synliga.len() + kol - 1) / kol;
    let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}" font-family="sans-serif"><rect width="100%" height="100%" fill="#f4efe6"/>"##, kol as f32 * bw, rader as f32 * bh + 60.0);
    let pose = klipp(Klipp::Sta, 0.0, 0.0);
    let a = Ansikte { mun: 7, blink: false, min: 0, sover: false };
    for (i, r) in synliga.iter().enumerate() {
        let (x, y) = ((i % kol) as f32 * bw + bw / 2.0, (i / kol) as f32 * bh + bh - 30.0);
        if let Some(u) = utseende_ur(r.besk, r.namn) {
            if r.slag == RollSlag::Grupp { if let Some(u2) = utseende_ur(r.besk, &format!("{}#2", r.namn)) { rita_person(&mut s, &u2, &pose, x - 18.0, y - 6.0, 0.8, 1.0, &a, 0.0, 1.0); } }
            rita_person(&mut s, &u, &pose, x, y, 0.85, 1.0, &a, 0.0, 1.2);
        }
        let namn: String = r.namn.chars().take(18).collect();
        s.push_str(&format!(r#"<text x="{x}" y="{}" font-size="10" text-anchor="middle">{}</text>"#, y + 16.0, namn.replace('&', "&amp;")));
    }
    let utan: Vec<String> = roller.iter().filter(|r| !matches!(r.slag, RollSlag::Person | RollSlag::Grupp)).map(|r| format!("{} ({:?})", r.namn, r.slag)).collect();
    s.push_str(&format!(r#"<text x="10" y="{}" font-size="11">Utan kropp: {}</text></svg>"#, rader as f32 * bh + 30.0, utan.iter().take(14).cloned().collect::<Vec<_>>().join(" · ").replace('&', "&amp;")));
    std::fs::write("/tmp/galleri.svg", s).unwrap();
    println!("{} ritade, {} utan kropp", synliga.len(), utan.len());
}
