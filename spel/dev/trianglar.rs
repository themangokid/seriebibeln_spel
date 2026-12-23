#!/usr/bin/env rx
//! Kontroll: triangelbudgeten per bana (2026-12-15, dok/LOSTA-PROBLEM.md). Varje bana i menyn Öva (design/banor.rs) spelas
//! 4 s i provet (webgl_prov, HACK=N PERSEK=1, dukens faktor 2 = en Retina-skärm i helskärm) och trianglarna i sista
//! bilden räknas. Målet är 14 000–30 000, högst 50 000. En bana som ännu ligger över har ett tak i UNDANTAG med skälet –
//! taket får bara sänkas (en spärrhake: blir det värre fälls kedjan). Varje rad i ut/trianglar.tsv.
//! rx dev/trianglar.rs   (i spel/, efter "spel: bygg verktygen")
const MAL: (usize, usize) = (14_000, 30_000);
const MAX: usize = 50_000;
// (bana i menyn, tak, skäl) – sänk taket när banan blivit lättare, ta bort raden när den ligger under MAX
const UNDANTAG: &[(&str, usize, &str)] = &[
    ("IMPROV-Test", 85_000, "160 KLAD-hus, ~20 i bild, ~1 000 synliga penselfläckar per hus även i den lätta versionen (gen/lod.rs: 258 000 → 80 000); lättare målning av husen väntar på användarens beslut"),
];
need_file("target/snabb/webgl_prov")?;
let mut rader = String::from("bana\ttrianglar\tdelar\tstatus\n");
let mut fel = vec![];
for n in 0..32 {
    let (_, ut, _) = sh_full(&format!("HACK={n} SEK=4 PERSEK=1 ./target/snabb/webgl_prov 2>&1"))?;
    let Some(rad) = ut.lines().find(|l| l.starts_with("sista bilden:")) else { break };
    let namn = ut.lines().next().unwrap_or("").trim().to_string();
    let tal: Vec<usize> = rad.split(|c: char| !c.is_ascii_digit()).filter_map(|t| t.parse().ok()).collect();
    let (delar, tri) = (tal[0], tal[1]);
    let undantag = UNDANTAG.iter().find(|u| namn.contains(u.0));
    let status = match undantag {
        Some((_, tak, _)) if tri > *tak => { fel.push(format!("{namn}: {tri} trianglar, över taket {tak}")); "ÖVER TAKET" }
        Some(_) => "undantag (under taket)",
        None if tri > MAX => { fel.push(format!("{namn}: {tri} trianglar, över {MAX}")); "ÖVER" }
        None if tri > MAL.1 => "över målet",
        None => "inom målet",
    };
    println!("{namn:40} {tri:>8} trianglar {delar:>5} delar  {status}");
    rader.push_str(&format!("{namn}\t{tri}\t{delar}\t{status}\n"));
}
write("ut/trianglar.tsv", &rader)?;
for f in &fel { println!("FEL: {f}"); }
check!(fel.is_empty(), "triangelbudgeten är bruten (dok/LOSTA-PROBLEM.md)");
checks_done();
