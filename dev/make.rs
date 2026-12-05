#!/usr/bin/env rx
//! Hela kedjan: hämta → generera → testa → bygga CLI → wasm → redigerare → kontroller. En rad per steg.
let start = std::time::Instant::now();
let steg: Vec<(&str, String)> = vec![
    ("hämta källor", "rx dev/hamta.rs".into()),
    ("gen typsnitt", "rx gen/typsnitt.rs".into()),
    ("gen glyfer", "rx gen/glyfer.rs".into()),
    ("gen bibliotek", "rx gen/bibliotek.rs".into()),
    ("gen uppslag", "rx gen/uppslag.rs".into()),
    ("enhetstester", "cargo test --release -q".into()),
    ("bygg CLI", "cargo build --release -q".into()),
    ("gen miljöer", "rx gen/miljoer.rs".into()),
    ("gen lite", "rx gen/lite.rs".into()),
    ("bygg wasm", "cargo build --profile wasm --target wasm32-unknown-unknown --lib --no-default-features -Zbuild-std=std,panic_abort -q".into()),
    ("gen redigerare", "rx gen/redigerare.rs".into()),
    ("demo", "target/release/serieverk rita exempel/demo.txt --png".into()),
    ("provark", "target/release/serieverk rita exempel/provark.txt --png".into()),
    // bibeln: importen kräver PDF:en i ../bibel/kalla/srb.pdf (hoppas över annars)
    ("gen bibel (PDF-kontroll)", "test -f ../bibel/kalla/srb.pdf && rx gen/bibel_pdf.rs || echo hoppar över: ingen PDF".into()),
    ("gen bibel (USX)", "test -d ../bibel/kalla/usx && rx gen/bibel.rs || echo hoppar över: ingen USX".into()),
    ("gen bibelscen", "test -f ../bibel/data/verser.tsv && rx gen/bibelscen.rs || echo hoppar över".into()),
    ("bibeltext i rutan", "rx dev/checks/text.rs".into()),
    ("spel: rollista", "cd spel && rx gen/rollista.rs".into()),
    ("spel: miljöns symboler", "cd spel && rx gen/miljo.rs".into()),
    ("spel: penseln målar motiven", "cd spel && rx gen/mala.rs".into()),
    ("spel: mängder rimliga, inom budget", "cd spel && cargo build -q --release --bin verk && ./target/release/verk mangd | tail -1".into()),
    ("spel: Markus som takter", "cd spel && rx gen/manus.rs MRK 1:1-16:20".into()),
    ("spel: delning NT + facit", "cd spel && rx gen/nt_rapport.rs".into()),
    ("spel: ordlista", "cd spel && rx gen/ordlista.rs".into()),
    ("spel: täckning NT (regissören)", "cd spel && cargo run --release -q --example tackning".into()),
    ("spel: platser NT", "cd spel && cargo run --release -q --example platser".into()),
    ("spel: avsnittet Mark 4:35–5:20", "cd spel && cargo run --release -q --bin kor -- /tmp/spel 240".into()),
    ("spel: hela Markus", "cd spel && cargo run --release -q --bin kor -- /tmp/spel 90 alla".into()),
    ("spel: framsteg", "cd spel && rx gen/framsteg.rs".into()),
    ("spel: spelaren", "cd spel && rx gen/spelare.rs".into()),
    ("2.5D-övning", "rx dev/checks/djup.rs".into()),
    ("kontroller", "rx verify".into()),
];
// uppslag inkluderas av kärnan: en tom stubbe gör att första bygget går igenom
if !exists("src/gen/uppslag.rs") { write("src/gen/uppslag.rs", "pub const UPPSLAG: &[&str] = &[];\n")?; }
for (namn, cmd) in steg {
    let t = std::time::Instant::now();
    let full = format!("RUSTC_BOOTSTRAP=1 {cmd}");
    let (kod, ut, fel) = sh_full(&full)?;
    let sista = ut.lines().chain(fel.lines()).filter(|l| !l.trim().is_empty() && !l.starts_with("rx: ok")).last().unwrap_or("").to_string();
    println!("{:<16} {:>6.1} s  {}", namn, t.elapsed().as_secs_f64(), if kod == 0 { sista } else { format!("FEL\n{ut}\n{fel}") });
    check!(kod == 0, "{namn} misslyckades");
}
println!("klart på {:.0} s", start.elapsed().as_secs_f64());
