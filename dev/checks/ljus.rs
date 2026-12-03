//! inputs: src/**/*.rs design/**/*.rs
//! Ljuskontroll: varje figurs skuggsida (data-skugga) ska ligga bort från rutans ljus (data-ljus).
//! Ritar ett stickprov av bokmanus (första kapitlet i var tionde bok) och räknar avvikelser.
let bin = "target/release/serieverk";
let mut filer: Vec<String> = std::fs::read_dir("../bibel/manus/bocker")?.filter_map(|e| e.ok()).map(|e| e.path().display().to_string()).filter(|p| p.ends_with(".txt")).collect();
filer.sort();
let (mut rutor, mut fig, mut fel) = (0, 0, 0);
for f in filer.iter().step_by(10) {
    let text = std::fs::read_to_string(f)?;
    // första kapitlet (fram till andra "nytt kapitel")
    let mut delar = text.splitn(3, "nytt kapitel");
    let huvud = delar.next().unwrap_or("");
    let kap = delar.next().unwrap_or("");
    std::fs::write("/tmp/ljus_prov.txt", format!("{huvud}nytt kapitel{kap}"))?;
    let (c, _, e) = sh_full(&format!("{bin} rita /tmp/ljus_prov.txt --ut /tmp/ljus_prov"))?;
    check!(c == 0, "{f}: {e}");
    for s in std::fs::read_dir("/tmp/ljus_prov")?.filter_map(|e| e.ok()).filter(|e| e.path().extension().map(|x| x == "svg").unwrap_or(false)) {
        let svg = std::fs::read_to_string(s.path())?;
        // varje ruta börjar med sin bakgrund: data-ljus gäller figurerna fram till nästa data-ljus
        for del in svg.split("data-ljus=\"").skip(1) {
            rutor += 1;
            let ljus: i32 = del.split('"').next().unwrap_or("1").parse().unwrap_or(1);
            for f in del.split("data-skugga=\"").skip(1) {
                fig += 1;
                let sk: i32 = f.split('"').next().unwrap_or("0").parse().unwrap_or(0);
                if sk != -ljus { fel += 1; }
            }
        }
    }
}
println!("ljus: {rutor} rutor, {fig} figurer, {fel} med skuggan mot solen");
check!(rutor > 50 && fig > 50, "för litet stickprov");
check!(fel == 0, "{fel} figurer har skuggan på solsidan");
