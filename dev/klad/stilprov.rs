//! Stilprov: en serieruta (importerad KLAD-bunt med vektorlager) målas i flera stilar.
//! Färg: paintover (följer bildens former, behåller alla detaljer). Linjer: gen/klad_stil.rs i tusch/blyerts-läge
//! (raderar bakom varje form innan den tuschas, så dolda linjer inte syns). Gravyr: helt från gen/klad_stil.rs.
//! rx dev/klad/stilprov.rs MAPP BAS.klad VEKTORLAGER STIL...
let a: Vec<String> = std::env::args().collect();
let k = "/home/claude/klad_bygg/klad/target/linux/release/klad";
let (mapp, bas, vlager) = (&a[1], &a[2], &a[3]);
let sv = "/home/claude/serieverk";
std::env::set_current_dir(mapp)?;
let kor = |c: &str| -> Result<String> {
    let (kod, ut, err) = sh_full(c)?;
    check!(kod == 0, "{c}\n{err}");
    Ok(ut)
};
let lager_id = |b: &str, namn: &str| -> Result<String> {
    let ls = kor(&format!("{k} ls {b}"))?;
    let rad = ls.lines().find(|l| l.split_whitespace().nth(2) == Some(namn));
    check!(rad.is_some(), "lager {namn} saknas");
    let rad = rad.unwrap();
    Ok(rad.split_whitespace().next().unwrap().to_string())
};
kor(&format!("{k} show {bas} {vlager} > vektor.json"))?;
let mut tabell = vec![];
for stil in &a[4..] {
    let t = std::time::Instant::now();
    let arb = format!("arb_{stil}.klad");
    let _ = std::fs::remove_dir_all(&arb);
    kor(&format!("cp -r {bas} {arb}"))?;
    // (färgpensel, storlekar, tröskel, vary, linjestil)
    let (pensel, storlek, trosk, vary, linjer): (&str, &str, f64, f64, Option<&str>) = match stil.as_str() {
        "akvarell" => ("wet", "24,12,6", 7.0, 0.04, Some("tusch")),
        "olja" => ("oil-load", "30,16,8,4", 5.0, 0.025, None),
        "krita" => ("chalk", "18,9,5", 7.0, 0.03, Some("blyerts")),
        "gravyr" => ("", "", 0.0, 0.0, None),
        _ => { check!(false, "okänd stil {stil}"); unreachable!() }
    };
    let mut ops = 0;
    let ut = format!("stil-{stil}");
    let _ = std::fs::remove_dir_all(format!("{ut}.klad"));
    if stil == "gravyr" {
        kor(&format!("{k} add {arb} layer paint name=gravyr"))?;
        let id = lager_id(&arb, "gravyr")?;
        kor(&format!("rx {sv}/gen/klad_stil.rs gravyr vektor.json {id} gravyr.jsonl"))?;
        kor(&format!("rx {sv}/dev/klad/applicera.rs {arb} gravyr.jsonl {ut}"))?;
        ops += std::fs::read_to_string("gravyr.jsonl")?.lines().count();
    } else {
        kor(&format!("{k} add {arb} layer paint name=farg"))?;
        kor(&format!("{k} paintover {arb} farg --sizes {storlek} --threshold {trosk} --brush {pensel} --vary {vary}"))?;
        if stil == "olja" { kor(&format!("{k} effect {arb} farg relief strength=4 softness=3.5"))?; }
        if let Some(l) = linjer {
            kor(&format!("{k} add {arb} layer paint name=linjer"))?;
            let id = lager_id(&arb, "linjer")?;
            kor(&format!("rx {sv}/gen/klad_stil.rs {l} vektor.json {id} {l}.jsonl"))?;
            kor(&format!("rx {sv}/dev/klad/applicera.rs {arb} {l}.jsonl {ut}"))?;
            ops += std::fs::read_to_string(format!("{l}.jsonl"))?.lines().count();
        } else {
            let _ = std::fs::remove_dir_all(format!("{ut}"));
            kor(&format!("{k} save-as {arb} {ut}"))?;
        }
    }
    let _ = std::fs::remove_dir_all(&arb);
    kor(&format!("{k} render {ut}.klad --frame 0 -o {ut}.png"))?;
    let info = kor(&format!("{k} info {ut}.klad"))?;
    let streck: usize = info.split_whitespace().collect::<Vec<_>>().windows(2).filter(|w| w[1].starts_with("stroke")).filter_map(|w| w[0].parse::<usize>().ok()).sum();
    let mb = kor(&format!("du -sk {ut}.klad"))?.split_whitespace().next().unwrap().parse::<f64>()? / 1024.0;
    let png = std::fs::metadata(format!("{ut}.png"))?.len() as f64 / 1e6;
    tabell.push(format!("{stil:9} {:6.1} s  {mb:5.1} MB bunt  {png:4.1} MB png  {streck:6} streck  {ops:4} op-rader", t.elapsed().as_secs_f64()));
    println!("{}", tabell.last().unwrap());
}
std::fs::write("stilprov.txt", tabell.join("\n") + "\n")?;
