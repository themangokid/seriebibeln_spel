#!/usr/bin/env rx
//! gen: table: framstegsstaplar ur de uppmätta rapporterna – ut/ordlista.md + ut/tackning.md + ut/nt_rapport.md → FRAMSTEG.md
// Siffrorna skrivs aldrig för hand: de läses ur probernas utdata. Sessionslistan nedan är det enda handskrivna.
const SESSIONER: &[(&str, &[(&str, bool)])] = &[
    ("Session 1 – grund: ord, verb, regissör, täckning", &[
        ("Ordinventering av hela Bibeln (gen/ordlista.rs)", true),
        ("Verbtabell med sammanhangsregler: nekad sats, sak som subjekt, att-sats ärver subjekt (src/verb.rs)", true),
        ("Regissören generisk: regi::takter_ur för vilken bok som helst, plats ur texten", true),
        ("Täckningsprob med den riktiga regissören över hela NT (examples/tackning.rs)", true),
        ("Talardatan som facit för meningen som leder in en replik", true),
        ("noise-crate: berg som funktion av världens x", true),
        ("Avsnittet 0 fel, facit 3/3, spelaren byggd", true),
    ]),
    ("Session 2 – gestalter, utseende, platser, röster", &[
        ("Talardatan rättad: rollord bara i huvudfrasen (\"Jews\" blev \"Jesus\", tjänsteflickan blev \"Översteprästen\")", true),
        ("Rollistan: 228 roller i NT i stället för Mark 5:s sex (gen/rollista.rs)", true),
        ("Utseende per roll ur beskrivning + frö: huvudduk, slöja, krona, hjälm, kvinnors dräkt, glad min", true),
        ("Kroppslösa röster: Gud, rösten, Skriften – ingen mun, ingen svans; Guds röst som ljus ovanifrån", true),
        ("Breven som författarens röst (KJV vid osäkerhet: Hebreerbrevet = Paulus)", true),
        ("Engelska talaretiketter i NT: alla översatta", true),
        ("Platstabell (design/platser.rs) med lägesprepositioner och brusfrön", true),
        ("Huvudserien: 4:39 rättad – samma replikregel som spelet (delning.rs)", true),
    ]),
    ("Session 3 – generiska scener och hela Markus", &[
        ("Platsbyte per takt: rörelseverb + plats, den sista platsen i takten (39 byten i Markus)", true),
        ("Generisk scen ur platstabellen: mark, vatten, inomhusväggar, saker (hus, pelare, träd, sten, bord …)", true),
        ("Rollerna i scenen ställs ut ur rollistan; den man bara går till dras inte in", true),
        ("Nya rörelser: ge, ta, bära, äta, röra vid; glad min", true),
        ("En läsare av talardatan för alla (Glyssens osäkra 'Rare'/'Potential' blir inte repliker)", true),
        ("Kameran klipper till en talare utanför bild; perspektivregeln gäller den verkliga kameran", true),
        ("Hela Markus huvudlöst: 678 takter, 0 fel; spelaren: kapitelval och serie per kapitel", true),
    ]),
];

fn stapel(a: f32) -> String { let n = ((a * 20.0).round() as usize).min(20); format!("{}{} {:>3.0} %", "█".repeat(n), "░".repeat(20 - n), a * 100.0) }
fn tal_efter(t: &str, nyckel: &str) -> Option<f32> {
    let i = t.find(nyckel)? + nyckel.len();
    let s: String = t[i..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    s.parse().ok()
}

let ord = read("ut/ordlista.md")?;
let tack = read("ut/tackning.md")?;
let nt = read("ut/nt_rapport.md")?;
let rad = |t: &str, start: &str| t.lines().find(|l| l.starts_with(start)).unwrap_or("").to_string();
let nt_ber = tal_efter(&rad(&ord, "| NT berättelse"), "█").or_else(|| rad(&ord, "| NT berättelse").rsplit(' ').nth(2).and_then(|x| x.parse().ok())).unwrap_or(0.0);
let gt = rad(&ord, "| GT (allt)").rsplit(' ').nth(2).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
let nt_ber = if nt_ber > 0.0 { nt_ber } else { rad(&ord, "| NT berättelse").rsplit(' ').nth(2).and_then(|x| x.parse().ok()).unwrap_or(0.0) };
let ber = rad(&tack, "berättelse ");
let brev = rad(&tack, "brev ");
let platser = read("ut/platser.md")?;
let pct0 = |l: &str| -> f32 { l.split('%').next().and_then(|s| s.split_whitespace().last()).and_then(|x| x.parse().ok()).unwrap_or(0.0) };
let blind = pct0(&rad(&tack, "subjekt utan talardata"));
let exakt = pct0(&rad(&tack, "talare (exakt roll)"));
let plats = pct0(&rad(&platser, "alla plats känd"));
let bok = read("ut/kor_bok.txt").unwrap_or_default();
let bokv = |k: &str| bok.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_whitespace().nth(1)).unwrap_or("?").to_string();
let (bok_takter, bok_repl, bok_fel) = (bokv("takter"), bokv("repliker"), bokv("fel"));
let bok_andel = bok_repl.split_once('/').and_then(|(a, b)| Some(a.parse::<f32>().ok()? / b.parse::<f32>().ok()?)).unwrap_or(0.0);
let talare = rad(&tack, "talare ");
let pct = |l: &str, n: usize| -> f32 { l.split('%').nth(n).and_then(|s| s.split_whitespace().last()).and_then(|x| x.parse().ok()).unwrap_or(0.0) };
let (b_h, b_k, br_k, t_r) = (pct(&ber, 0), pct(&ber, 1), pct(&brev, 1), pct(&talare, 0));
let summa = nt.lines().find(|l| l.starts_with("| **NT**")).unwrap_or("");
let f: Vec<&str> = summa.split('|').map(|s| s.trim().trim_matches('*')).collect();
let (repl, forl, andrad): (f32, f32, f32) = (f[3].parse()?, f[5].parse()?, f[6].parse()?);

let mut md = String::from("# Framsteg\n\n<!-- GENERATED by gen/framsteg.rs: do not edit -->\n\nAllt nedan är uppmätt av proberna; inget är skattat.\n\n## Sessioner\n\n```\n");
let mut lista = String::new();
for (namn, punkter) in SESSIONER {
    let klara = punkter.iter().filter(|p| p.1).count();
    md.push_str(&format!("{:<52} {}\n", namn, stapel(klara as f32 / punkter.len() as f32)));
    lista.push_str(&format!("\n### {namn}\n\n"));
    for (p, k) in punkter.iter() { lista.push_str(&format!("- [{}] {p}\n", if *k { "x" } else { " " })); }
}
md.push_str("```\n");
md.push_str(&lista);
md.push_str("\n## Texten rätt återgiven (viktigast)\n\n```\n");
md.push_str(&format!("{:<44} {}\n", "ordalydelsen oförändrad (NT, alla verser)", stapel(if andrad == 0.0 { 1.0 } else { 0.0 })));
md.push_str(&format!("{:<44} {}   ({forl} av {} saknas)\n", "repliker som talardatan har och som visas", stapel(repl / (repl + forl)), repl + forl));
md.push_str(&format!("{:<44} {}\n", "regissörens talare = datans (Jesus/annan)", stapel(t_r / 100.0)));
md.push_str(&format!("{:<44} {}\n", "regissörens talare = datans (exakt roll)", stapel(exakt / 100.0)));
md.push_str(&format!("{:<44} {}   (utan talardata: \"han\", namn, rollord)\n", "subjektsupplösningen ensam", stapel(blind / 100.0)));
md.push_str(&format!("{:<44} {}   ({bok_repl}, {bok_takter} takter, {bok_fel} fel)\n", "Markus spelat: repliker som visas helt", stapel(bok_andel)));
md.push_str("```\n\n## Förståelse av orden\n\n```\n");
md.push_str(&format!("{:<44} {}\n", "kända ord, NT berättelse", stapel(nt_ber / 100.0)));
md.push_str(&format!("{:<44} {}\n", "kända ord, GT", stapel(gt / 100.0)));
md.push_str(&format!("{:<44} {}\n", "berättande verser med någon handling", stapel(b_h / 100.0)));
md.push_str(&format!("{:<44} {}\n", "berättande verser med kroppslig handling", stapel(b_k / 100.0)));
md.push_str(&format!("{:<44} {}   (brev är författarens röst)\n", "brevverser med kroppslig handling", stapel(br_k / 100.0)));
md.push_str(&format!("{:<44} {}\n", "berättande verser med känd plats", stapel(plats / 100.0)));
md.push_str("```\n\nKällor: `ut/ordlista.md`, `ut/tackning.md`, `ut/nt_rapport.md`, `ut/platser.md`, `ut/rollista.md`.\n");
write("FRAMSTEG.md", &md)?;
println!("{}", md.split("## Förståelse").next().unwrap_or("").lines().filter(|l| l.contains('%')).collect::<Vec<_>>().join("\n"));
check!(t_r > 90.0 && andrad == 0.0, "talare {t_r} % eller ändrad text {andrad}");
