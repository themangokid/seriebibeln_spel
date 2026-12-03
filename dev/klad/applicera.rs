//! Kör en klad apply-fil rad för rad. En rad som KLAD vägrar ("nothing to draw": formen är mindre än penseln)
//! görs om med en tredjedel så stor pensel, skrafferingsavstånd och längd; vägrar den igen hoppas den över.
//! Sist sparas en kopia utan ångerhistorik (save-as), annars blir bunten hundratals MB.
//! rx dev/klad/applicera.rs BUNDLE OPS.jsonl UT   (ger UT.klad)
let a: Vec<String> = std::env::args().collect();
let k = "/home/claude/klad_bygg/klad/target/linux/release/klad";
let mut rader: Vec<String> = std::fs::read_to_string(&a[2])?.lines().map(|s| s.to_string()).collect();
let tmp = format!("{}.kor.jsonl", a[2]);
let mut fran = 1usize;
let (mut krympta, mut hoppade) = (0, vec![]);
let mut forsokt = std::collections::HashSet::new();
fn krymp(rad: &str) -> String {
    let mut j = parse_json(rad).unwrap();
    for f in ["weight", "spacing"] { if let Some(v) = j[f].as_f64() { j[f] = (v / 3.0).max(0.8).into(); } }
    if !j["length"].as_arr().is_empty() { j["length"] = parse_json("[4,14]").unwrap(); }
    j.to_string()
}
let t = std::time::Instant::now();
loop {
    std::fs::write(&tmp, rader.join("\n") + "\n")?;
    let (kod, _, err) = sh_full(&format!("{k} apply {} --file {tmp} --steps --from {fran}", a[1]))?;
    if kod == 0 { break; }
    // "error: line 40 stopped the steps; ..."
    let n: usize = err.split("line ").nth(1).and_then(|r| r.split(' ').next()).and_then(|x| x.trim().parse().ok()).unwrap_or(0);
    check!(n >= fran && n <= rader.len(), "okänt fel (från {fran}): {err}");
    if forsokt.insert(n) && err.contains("nothing to draw") {
        rader[n - 1] = krymp(&rader[n - 1]);
        krympta += 1;
        fran = n;
    } else {
        hoppade.push(n);
        fran = n + 1;
        if fran > rader.len() { break; }
    }
}
let _ = std::fs::remove_dir_all(format!("{}.klad", a[3])); // save-as lägger till .klad
let (kod, _, err) = sh_full(&format!("{k} save-as {} {}", a[1], a[3]))?;
check!(kod == 0, "save-as: {err}");
println!("{}: {} rader, {} krympta, {} överhoppade, {:.1} s", a[3], rader.len(), krympta, hoppade.len(), t.elapsed().as_secs_f64());
