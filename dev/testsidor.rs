//! Fasta testsidor: samma tio kapitel ur olika delar av Bibeln ritas varje runda (SVG), sparas under
//! ut/testsidor/<ETIKETT>/ och ställs bredvid förra rundans i ut/testsidor/jamfor.html (före | efter).
//! rx dev/testsidor.rs ETIKETT        (t.ex. v2.13)
const TEST: &[(&str, usize)] = &[("GEN", 3), ("EXO", 14), ("RUT", 1), ("1SA", 17), ("PSA", 23), ("PRO", 1), ("ISA", 6), ("MRK", 6), ("LUK", 15), ("ACT", 2)];
let etikett = std::env::args().nth(1).unwrap_or_else(|| "ny".into());
let bin = "target/release/serieverk";
let rot = "ut/testsidor";
std::fs::create_dir_all(format!("{rot}/{etikett}"))?;
let bocker: Vec<String> = std::fs::read_dir("../bibel/manus/bocker")?.filter_map(|e| e.ok()).map(|e| e.path().display().to_string()).collect();
let mut sammanfattning = vec![];
for (kod, kap) in TEST {
    let fil = bocker.iter().find(|b| b.ends_with(&format!("-{kod}.txt")));
    check!(fil.is_some(), "bok {kod} saknas");
    let text = std::fs::read_to_string(fil.unwrap())?;
    let delar: Vec<&str> = text.split("nytt kapitel").collect();
    check!(*kap < delar.len(), "{kod} {kap} saknas");
    std::fs::write("/tmp/testsida.txt", format!("{}nytt kapitel{}", delar[0], delar[*kap]))?;
    let (c, ut, e) = sh_full(&format!("{bin} rita /tmp/testsida.txt --ut /tmp/testsida"))?;
    check!(c == 0, "{kod} {kap}: {e}");
    let g = ut.lines().find(|l| l.starts_with("granskning")).unwrap_or("").to_string();
    // första sidan (efter en ev. etableringsbild tas sida 1 ändå: den ska också bli bra)
    std::fs::copy("/tmp/testsida/sida-01.svg", format!("{rot}/{etikett}/{kod}-{kap}.svg"))?;
    sammanfattning.push(format!("{kod} {kap}: {g}"));
}
std::fs::write(format!("{rot}/{etikett}/granskning.txt"), sammanfattning.join("\n") + "\n")?;
// jämförelse med förra etiketten (senast ändrade mappen före denna)
let mut mappar: Vec<(std::time::SystemTime, String)> = std::fs::read_dir(rot)?.filter_map(|e| e.ok()).filter(|e| e.path().is_dir()).map(|e| (e.metadata().unwrap().modified().unwrap(), e.file_name().to_string_lossy().to_string())).collect();
mappar.sort();
let fore = mappar.iter().rev().map(|m| m.1.clone()).find(|m| *m != etikett);
let mut html = format!("<!doctype html><meta charset=utf-8><title>Testsidor</title><style>body{{font-family:sans-serif;background:#eee}}.par{{display:flex;gap:10px;margin:14px 0}}.par div{{flex:1}}img{{width:100%;background:#fff}}</style><h1>Testsidor: {} → {etikett}</h1>", fore.clone().unwrap_or("–".into()));
for (kod, kap) in TEST {
    let f = fore.as_ref().map(|f| format!("<div><b>före ({f})</b><img src=\"{f}/{kod}-{kap}.svg\"></div>")).unwrap_or_default();
    html += &format!("<h2>{kod} {kap}</h2><div class=par>{f}<div><b>efter ({etikett})</b><img src=\"{etikett}/{kod}-{kap}.svg\"></div></div>");
}
std::fs::write(format!("{rot}/jamfor.html"), html)?;
for s in &sammanfattning { println!("{s}"); }
println!("-> {rot}/{etikett}/ och {rot}/jamfor.html (jämfört med {})", fore.unwrap_or("–".into()));
