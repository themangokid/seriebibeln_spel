#!/usr/bin/env rx
//! Hela kedjan: hämta → generera → testa → bygga CLI → wasm → redigerare → spelet → kontroller. En rad per steg.
//! Ett steg körs bara när dess indata har ändrats (innehållets hash, sparad i target/make/), annars "oförändrat".
//!   rx dev/make.rs          allt som ändrats
//!   rx dev/make.rs snabb    bara de snabba stegen (ingen wasm, ingen redigerare, inga bilder): för att prova
//!   rx dev/make.rs alla     allt, även det oförändrade
//!   rx dev/make.rs plan     kör inget: vad som skulle köras, i fyra grupper, och hur lång tid det tog senast
//!   rx dev/make.rs bygga|bibeln|spelet|webben    bara den gruppen (och det som måste byggas före)
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
let start = std::time::Instant::now();
let lage = args().get(0).cloned().unwrap_or_default();
let (snabbt, allt) = (lage == "snabb", lage == "alla");

// indata: kärnan (serieverk), spelet, bibeln
const KARNA: &[&str] = &["src/**/*.rs", "gen/*.rs", "design/*.rs", "Cargo.toml", "lib/*", "exempel/*"];
const SPEL: &[&str] = &["spel/src/**/*.rs", "spel/gen/*.rs", "spel/design/*.rs", "spel/design/hand/*.rs", "spel/design/*.txt", "spel/lib/*.tsv", "spel/lib/*.bin", "spel/Cargo.toml", "spel/examples/*.rs"];
const BIBEL: &[&str] = &["../bibel/data/*.tsv"];
let k = |extra: &[&'static str]| -> Vec<&'static str> { KARNA.iter().chain(extra).cloned().collect() };
let s = |extra: &[&'static str]| -> Vec<&'static str> { KARNA.iter().chain(SPEL).chain(BIBEL).chain(extra).cloned().collect() };
// (namn, kommando, indata, med i snabbläget)
let steg: Vec<(&str, String, Vec<&'static str>, bool)> = vec![
    ("hämta källor", "rx dev/hamta.rs".into(), vec!["dev/hamta.rs"], true),
    ("gen typsnitt", "rx gen/typsnitt.rs".into(), vec!["gen/typsnitt.rs"], false),
    ("gen glyfer", "rx gen/glyfer.rs".into(), vec!["gen/glyfer.rs", "lib/comic-neue-700.ttf"], false),
    ("gen bibliotek", "rx gen/bibliotek.rs".into(), k(&[]), false),
    ("gen uppslag", "rx gen/uppslag.rs".into(), k(&[]), false),
    ("enhetstester", "cargo test --release -q".into(), k(&[]), false),
    ("bygg CLI", "cargo build --release -q".into(), k(&[]), false),
    ("gen miljöer", "rx gen/miljoer.rs".into(), k(&[]), false),
    ("gen lite", "rx gen/lite.rs".into(), k(&[]), false),
    ("bygg wasm", "cargo build --profile wasm --target wasm32-unknown-unknown --lib --no-default-features --features redigerare -Zbuild-std=std,panic_abort -q".into(), k(&[]), false),
    ("gen redigerare", "rx gen/redigerare.rs".into(), k(&[]), false),
    ("demo", "target/release/serieverk rita exempel/demo.txt --png".into(), k(&[]), false),
    ("provark", "target/release/serieverk rita exempel/provark.txt --png".into(), k(&[]), false),
    // bibeln: importen kräver PDF:en i ../bibel/kalla/srb.pdf (hoppas över annars)
    ("gen bibel (PDF-kontroll)", "test -f ../bibel/kalla/srb.pdf && rx gen/bibel_pdf.rs || echo hoppar över: ingen PDF".into(), k(&["../bibel/kalla/srb.pdf"]), false),
    ("gen bibel (USX)", "test -d ../bibel/kalla/usx && rx gen/bibel.rs || echo hoppar över: ingen USX".into(), k(&["../bibel/kalla/usx/*"]), true),
    ("gen bibelscen", "test -f ../bibel/data/verser.tsv && rx gen/bibelscen.rs || echo hoppar över".into(), k(BIBEL), false),
    ("bibeltext i rutan", "rx dev/checks/text.rs".into(), k(BIBEL), false),
    ("spel: rollista", "cd spel && rx gen/rollista.rs".into(), s(&[]), true),
    ("spel: miljöns symboler", "cd spel && rx gen/miljo.rs".into(), s(&[]), true),
    ("spel: penseln målar motiven", "cd spel && rx gen/mala.rs".into(), s(&[]), true),
    ("spel: Markus som takter", "cd spel && rx gen/manus.rs MRK 1:1-16:20".into(), s(&[]), true),
    // alla spelets program byggs i ett svep med snabbprofilen (ingen länktidsoptimering: 1 s i stället för 13 s)
    // detaljnivåer för målade motiv (2026-12-15): lätta versioner per oktav av skärmstorleken, bevisade mot originalet;
    // byggs in i wasm (lib/klad_lod.bin), så före bygget
    // en figur per person (2026-12-15): samma person under två namn blir en roll, två med samma namn hålls isär
    ("spel: planens rättelser (gen/plan_ratt.rs)", "cd spel && rx gen/plan_ratt.rs | tail -1".into(), s(&["spel/gen/plan_ratt.rs", "spel/lib/bibeldata.sqlite", "spel/lib/bibeldata_rattelser.tsv"]), false),
    ("spel: talarnas rättelser (gen/talare_ratt.rs)", "cd spel && rsk gen/talare_ratt.rs | tail -1".into(), s(&["spel/gen/talare_ratt.rs", "spel/lib/bibeldata.sqlite", "spel/src/gen/rollista.rs"]), false),
    ("spel: en figur per person (gen/personer.rs)", "cd spel && rsk gen/personer.rs | tail -1".into(), vec!["spel/gen/personer.rs", "spel/lib/bibeldata.sqlite", "spel/src/gen/rollista.rs", "spel/design/namnbyten.rs"], false),
    ("spel: detaljnivåer (gen/lod.rs)", "cd spel && rx gen/lod.rs | tail -1".into(), vec!["spel/lib/klad_egypten.bin", "spel/gen/lod.rs", "spel/src/klad_drag.rs"], false),
    ("spel: MACULA-vittnet (vem gör verben i NT)", "cd spel && rsk gen/macula_subjekt.rs | tail -1".into(), s(&["spel/gen/macula_subjekt.rs", "spel/lib/bibeldata.sqlite", "../bibel/data/talare_ext.tsv", "../bibel/kalla/oppna/macula-hebrew-tsv/macula-hebrew.tsv"]), true),
    ("spel: egennamnen (regissören: vem är ett namn)", "cd spel && rx gen/egennamn.rs | tail -1".into(), s(&["spel/gen/egennamn.rs", "spel/lib/bibeldata.sqlite", "../bibel/data/verser.tsv"]), true),
    ("spel: GT-personer i NT (syns inte när de bara nämns)", "cd spel && rsk gen/gt_i_nt.rs | tail -1".into(), s(&["spel/gen/gt_i_nt.rs", "spel/lib/bibeldata.sqlite", "../bibel/data/verser.tsv"]), false),
    ("spel: händelserna (gen/handelser.rs)", "cd spel && rx gen/handelser.rs | tail -1".into(), s(&["spel/gen/handelser.rs", "spel/lib/bibeldata.sqlite"]), false),
    ("spel: bygg verktygen", "cd spel && env -u CARGO_INCREMENTAL cargo build -q --profile snabb --bins --examples".into(), s(&[]), true),
    // triangelbudgeten per bana (dok/LOSTA-PROBLEM.md): 14–30 000 per bild, högst 50 000; undantag med tak (spärrhake)
    ("spel: föremålsregistret (gen/foremal.rs)", "cd spel && rsk gen/foremal.rs | tail -1".into(), s(&["spel/gen/foremal.rs", "spel/design/recept.rs", "spel/design/recept_svg.rs", "design/foremal.rs", "design/textslag.rs", "design/bibelord.rs", "design/ordlista.rs"]), false),
    ("spel: täckningen (gen/tackning.rs)", "cd spel && rsk gen/tackning.rs | tail -1".into(), s(&["spel/gen/tackning.rs", "spel/src/gen/textsaker.rs", "spel/ut/foremal/foremal.sqlite", "spel/ut/behov/behov.sqlite", "spel/design/recept.rs", "spel/src/saker.rs", "spel/design/platser.rs"]), false),
    ("spel: föremålen ur texten (prov)", "cd spel && rx dev/textsaker.rs | tail -1".into(), s(&["spel/dev/textsaker.rs", "spel/src/gen/textsaker.rs", "spel/src/las.rs", "spel/src/lib.rs", "spel/src/manus.rs"]), false),
    ("spel: en figur per person (prov)", "cd spel && rx dev/personer.rs | tail -1".into(), s(&["spel/dev/personer.rs", "spel/lib/personer.tsv", "spel/src/las.rs"]), false),
    // namnbytena (2026-12-15): skylten följer texten, namnbytet med ljusring och mjuk övergång
    ("spel: namnbyten (prov)", "cd spel && rx dev/namnbyten.rs | tail -1".into(), s(&["spel/dev/namnbyten.rs", "spel/design/namnbyten.rs", "spel/src/lib.rs", "spel/src/las.rs", "spel/src/bild.rs", "spel/lib/personer.tsv"]), false),
    ("spel: triangelbudget per bana", "cd spel && rx dev/trianglar.rs | tail -6".into(), s(&["spel/dev/trianglar.rs", "spel/lib/*.bin"]), false),
    ("spel: mängder rimliga, inom budget", "cd spel && ./target/snabb/verk mangd | tail -1".into(), s(&[]), true),
    ("spel: spelbara stunder i hela Bibeln", "cd spel && rx gen/nivaer.rs | tail -1".into(), s(&["spel/design/nivaer.rs", "spel/gen/nivaer.rs"]), true),
    ("spel: övningsbanan (gå, huka, ligg, hoppa, sikta, ta upp)", "cd spel && ./target/snabb/verk bana | tail -1".into(), s(&[]), true),
    ("spel: övning 1 går att klara", "cd spel && ./target/snabb/verk nivaprov bana 0 | tail -1".into(), s(&[]), true),
    ("spel: övning 2 (klättra) går att klara", "cd spel && ./target/snabb/verk nivaprov klatterbana | tail -1".into(), s(&[]), true),
    ("spel: nivåerna går att klara (en per mall)", "cd spel && ./target/snabb/verk nivaprov | tail -1".into(), s(&[]), true),
    ("spel: fötter som står still (gå, spring, smyg)", "cd spel && ./target/snabb/verk steg | tail -1".into(), s(&[]), true),
    ("spel: inget flimmer vid zoom och gång (övningsbanan, Apg 12)", "cd spel && ./target/snabb/verk flimmer bana && ./target/snabb/verk flimmer ACT 12:1-12:5 | tail -1".into(), s(&[]), true),
    ("spel: förslag på rörelser (fem stilar)", "cd spel && ./target/snabb/verk forslag".into(), s(&[]), true),
    ("spel: nivåredigeraren (välja, dra, höjd, katalog, ångra, skicka)", "cd spel && ./target/snabb/verk redigera | tail -1".into(), s(&[]), true),
    ("spel: samma form på alla detaljnivåer", "cd spel && ./target/snabb/verk nivaer 4".into(), s(&[]), true),
    ("spel: delning NT + facit", "cd spel && rx gen/nt_rapport.rs".into(), s(&[]), true),
    ("spel: ordlista", "cd spel && rx gen/ordlista.rs".into(), s(&[]), true),
    ("spel: täckning NT (regissören)", "cd spel && ./target/snabb/examples/tackning".into(), s(&[]), true),
    ("spel: platser NT", "cd spel && ./target/snabb/examples/platser".into(), s(&[]), true),
    ("spel: källorna mätta (talare mot vittne, täckning)", "cd spel && rx gen/kallor.rs | tail -1".into(), s(&["spel/gen/kallor.rs", "spel/gen/delning.rs", "spel/lib/talare_rattelser.tsv", "spel/lib/bibeldata.sqlite"]), false),
    ("spel: läget över tiden – bara förslag (examples/lage.rs)", "cd spel && rx gen/vers_personer.rs | tail -1 && ./target/snabb/examples/lage | tail -1".into(), s(&[]), true),
    ("spel: Versregistret (ett beslut per vers med kvitto; spelet = registret)", "cd spel && ./target/snabb/examples/register | tail -1".into(), s(&[]), true),
    ("spel: verben i berättelsen (vad folk gör)", "cd spel && ./target/snabb/examples/verbluckor | tail -1".into(), s(&[]), true),
    ("spel: regissören mot MACULA (NT, precision)", "cd spel && ./target/snabb/examples/macula_prov | tail -1".into(), s(&[]), true),
    ("spel: kameran i filmen (still, få hopp)", "cd spel && ./target/snabb/examples/kamera_prov | tail -1".into(), s(&[]), true),
    ("GitHub Actions (workflowet ur dev/actions.rs)", "rx dev/actions.rs | tail -1".into(), s(&["dev/actions.rs"]), true),
    ("översikten (hela projektet på en sida)", "rx gen/oversikt.rs | tail -1".into(), s(&[]), true),
    ("spel: läst för hand, ACT", "cd spel && ./target/snabb/examples/hand_prov ACT | tail -1".into(), s(&[]), true),
    ("spel: läst för hand, LUK", "cd spel && ./target/snabb/examples/hand_prov LUK | tail -1".into(), s(&[]), true),
    ("spel: läst för hand, MRK", "cd spel && ./target/snabb/examples/hand_prov MRK | tail -1".into(), s(&[]), true),
    ("spel: läst för hand, MAT", "cd spel && ./target/snabb/examples/hand_prov MAT | tail -1".into(), s(&[]), true),
    ("spel: läst för hand, JHN", "cd spel && ./target/snabb/examples/hand_prov JHN | tail -1".into(), s(&[]), true),
    ("spel: dopen", "cd spel && ./target/snabb/examples/dop_prov | tail -1".into(), s(&[]), true),
    ("spel: talarna i textens ordning", "cd spel && ./target/snabb/examples/talare_ordning | tail -1".into(), s(&[]), true),
    ("spel: figurerna i hela Bibeln (granskning)", "cd spel && ./target/snabb/examples/granska_figurer | tail -1".into(), s(&[]), true),
    ("spel: hela Bibeln (regi + fysik)", "cd spel && ./target/snabb/examples/bibel | head -1".into(), s(&[]), true),
    ("spel: referenser (granskade avsnitt, alla böcker)", "cd spel && rx dev/referenser.rs".into(), s(&["spel/ut/ref/*.txt"]), true),
    // fysik för hela böcker, 4 per körning i rotation (aldrig provade och äldre kod först); fel står i ut/fysik_bocker.tsv
    // (2026-12-15) bara när spelets kod eller fysikprovet ändrats – förut varje körning, 20 s även när inget ändrats.
    // Alla böcker på en gång: `rx dev/fysik.rs 66` i spel/.
    ("spel: fysik per bok (rotation)", "cd spel && rx dev/fysik.rs 2 | tail -1".into(), s(&["spel/dev/fysik.rs"]), false),
    ("spel: framsteg", "cd spel && rx gen/framsteg.rs".into(), s(&["spel/ut/fysik_bocker.tsv", "spel/ut/bibel_prov.md"]), true),
    ("spel: spelaren", "cd spel && rx gen/spelare.rs".into(), s(&[]), false),
    // WebGL är standard sedan 2026-12-09: spelet är ut/spelet.html (SVG kvar som reserv i samma sida); ut/spelet_svg.html
    // är bara ett mellanled för proven i webbläsaren
    ("spel: effekternas ställen mot texten", "cd spel && rx dev/effekt_prov.rs | head -1".into(), s(&["spel/dev/effekt_prov.rs", "spel/design/effekter.rs"]), true),
    ("spel: spelet (WebGL)", "cd spel && rx gen/spelare_webgl.rs".into(), s(&[]), false),
    // spelet på en telefon (2026-12-15): Chrome som telefon med pekskärm – joystick, knappar, tryck, nyp, liggande/stående
    ("spel: telefonen (pekskärm)", "cd spel && rx dev/mobil.rs | tail -1".into(), s(&["spel/dev/mobil.rs", "spel/gen/spelare.rs", "spel/gen/spelare_webgl.rs", "spel/design/kontroller.rs", "spel/dev/webblasare_gl.rs"]), false),
    ("spel: spelsidan i Chrome (4 böcker)", "cd spel && rx dev/sida.rs | tail -1".into(), s(&["spel/dev/sida.rs", "spel/dev/webblasare.rs"]), false),
    ("spel: alltid en figur, Esc släpper, textstorlek (B4, C4)", "cd spel && rx dev/standardfigur.rs | tail -1".into(), s(&["spel/dev/standardfigur.rs", "spel/dev/webblasare_gl.rs"]), false),
    // titelskärmen, menyn och inställningarna på filen ensam i en tom mapp (2026-12-21): alla 66 böcker öppnas, ~2 min
    ("spel: titeln, inställningarna och alla böcker i en fil", "cd spel && rx dev/titel.rs ALLA | tail -1".replace("ALLA", if lage == "alla" { "alla" } else { "" }), s(&["spel/dev/titel.rs", "spel/dev/webblasare_gl.rs"]), false),
    ("spel: kartan i spelsidan (M)", "cd spel && rx dev/karta_sida.rs | tail -1".into(), s(&["spel/dev/karta_sida.rs", "spel/dev/webblasare_gl.rs"]), false),
    ("2.5D-övning", "rx dev/checks/djup.rs".into(), k(&[]), false),
    ("kontroller", "rx verify".into(), s(&["dev/checks/**"]), true),
    ("storlekar (städar själv över budget)", "rx dev/stada.rs auto | tail -3".into(), vec![], false),
];
// Vad ett steg inte kan bero på (2026-12-22, "kan du inte köra igenom endast det som är uppdaterat"): filerna som bara gör sidan och
// effekterna, och filerna som bara ritar. Förut räknades varje ändrad fil i spelet som en ändring för alla steg. `alla` kör ändå allt.
const SIDA: &[&str] = &["spel/gen/spelare.rs", "spel/gen/spelare_webgl.rs", "spel/gen/effekt_skuggor.rs", "spel/gen/karta.rs", "spel/src/webgl.rs", "spel/src/effekt.rs", "spel/src/karta.rs", "spel/src/matprov.rs", "spel/design/effekter.rs", "spel/design/kontroller.rs", "spel/design/matprov.rs"];
const RITAR: &[&str] = &["spel/src/bild.rs", "spel/src/pensel.rs", "spel/src/scen.rs", "spel/src/rigg.rs", "spel/src/docka.rs", "spel/src/dockscen.rs", "spel/src/saker.rs", "spel/src/klad_drag.rs", "spel/src/forankrat.rs", "spel/src/redigera.rs"];
const HAND: &[&str] = &["spel/design/hand/ACT.rs", "spel/design/hand/LUK.rs", "spel/design/hand/MRK.rs", "spel/design/hand/MAT.rs", "spel/design/hand/JHN.rs"];
fn utan(namn: &str, cmd: &str) -> Vec<&'static str> {
    let har = |l: &[&str]| l.iter().any(|x| cmd.contains(x));
    // telefonen, kartan, tangenterna och övningsbanorna är desamma vilken bok som än lästs för hand
    if har(&["mobil.rs", "dev/sida.rs", "standardfigur.rs", "karta_sida.rs", "trianglar.rs"]) { return HAND.to_vec(); }
    // bygger, ritar eller öppnar sidan: beror på allt
    if har(&["cargo ", "spelare", "effekt", "mobil.rs", "sida.rs", "titel.rs", "standardfigur.rs", "trianglar.rs", "oversikt.rs", "rx verify"]) { return vec![]; }
    let mut u = SIDA.to_vec();
    let motor = har(&["snabb/verk ", "mala.rs", "miljo.rs", "lod.rs", "tackning.rs", "namnbyten.rs"]);
    if !motor && namn.starts_with("spel:") { u.extend_from_slice(RITAR); }
    // en annan boks handläsning rör inte den här bokens prov
    if let Some(b) = namn.strip_prefix("spel: läst för hand, ") { u.extend(HAND.iter().filter(|x| !x.contains(b))); }
    u
}
/// prov som bara läser: två i taget
fn bredvid(cmd: &str) -> bool { ["snabb/verk ", "snabb/examples/", "dev/textsaker.rs", "dev/personer.rs", "dev/namnbyten.rs", "dev/trianglar.rs", "dev/fysik.rs", "dev/referenser.rs"].iter().any(|x| cmd.contains(x)) && !cmd.contains("gen/") }
// uppslag inkluderas av kärnan: en tom stubbe gör att första bygget går igenom
if !exists("src/gen/uppslag.rs") { write("src/gen/uppslag.rs", "pub const UPPSLAG: &[&str] = &[];\n")?; }
mkdir("target/make")?;
// filernas innehållshash, en gång per fil och körning
let mut cache: std::collections::HashMap<String, u64> = Default::default();
fn fingeravtryck(cache: &mut std::collections::HashMap<String, u64>, cmd: &str, indata: &[&str], utan: &[&str]) -> Result<u64> {
    let mut h = DefaultHasher::new(); cmd.replace(" alla ", "  ").hash(&mut h);
    for m in indata {
        for p in glob(m)? {
            // manus.rs skrivs av kedjan själv ur Markus (och återställs före incheckning): ingen ändring
            let ps = p.s(); if utan.contains(&ps.as_str()) || ps == "spel/src/gen/manus.rs" { continue; }
            let v = match cache.get(&ps) { Some(v) => *v, None => { let mut fh = DefaultHasher::new(); std::fs::read(&p).unwrap_or_default().hash(&mut fh); let v = fh.finish(); cache.insert(ps.clone(), v); v } };
            ps.hash(&mut h); v.hash(&mut h);
        }
    }
    Ok(h.finish())
}
// Kända fel (2026-12-15): steg som fäller av ett känt, utrett skäl som väntar på en egen gren. De skrivs ut som
// KÄNT FEL varje gång och stoppar inte kedjan; går ett av dem igenom fäller kedjan tills raden tas bort härifrån.
// Allt annat fäller som vanligt (pipefail – förut doldes fel av `| tail -1`).
const KANDA_FEL: &[(&str, &str)] = &[
];
let mut kanda = vec![];
let (mut korda, mut hoppade) = (0, 0);
// grupperna (2026-12-22, "så jag kan avgöra om det är värt att vänta"): vad steget gör, ur kommandot
const GRUPPER: [(&str, &str); 4] = [("bygga", "Bygga: kod, bilder och spelsidan"), ("bibeln", "Bibeln: rätt talare, rätt personer, texten orörd"), ("spelet", "Spelet: nivåer, fysik, figurer, prestandabudget"), ("webben", "Webbläsaren: sidan, menyn, telefonen")];
let grupp = |cmd: &str| -> usize { let har = |l: &[&str]| l.iter().any(|x| cmd.contains(x)); if har(&["dev/sida.rs", "mobil.rs", "titel.rs", "karta_sida.rs", "standardfigur.rs"]) { 3 } else if har(&["snabb/verk ", "trianglar.rs", "fysik.rs", "kamera_prov", "djup.rs", "nivaer.rs"]) { 2 } else if har(&["cargo ", " gen/", "hamta.rs", "rita exempel", "stada.rs", "actions.rs"]) { 0 } else { 1 } };
let vald = GRUPPER.iter().position(|g| g.0 == lage);
// tiderna från förra gången (inte genom rx: de ska finnas kvar när kedjan stannar på ett fel)
let tidfil = "target/make/tider.txt"; let mut tider: std::collections::BTreeMap<String, f64> = std::fs::read_to_string(tidfil).unwrap_or_default().lines().filter_map(|l| { let (n, t) = l.rsplit_once('\t')?; Some((n.to_string(), t.parse().ok()?)) }).collect();
let stampel_for = |namn: &str| format!("target/make/{:016x}.txt", { let mut h = DefaultHasher::new(); namn.hash(&mut h); h.finish() });
let minut = |s: f64| if s < 60.0 { format!("{s:.0} s") } else { format!("{:.0} min", (s / 60.0).ceil()) };
let mut kvar = 0.0f64;
{ let mut rader: [Vec<(&str, f64)>; 4] = Default::default();
  for (namn, cmd, indata, snabb) in &steg { let g = grupp(cmd); if snabbt && !snabb || vald.is_some_and(|v| v != g && g != 0) { continue; } let fa = fingeravtryck(&mut cache, cmd, indata, &utan(namn, cmd))?;
      if !allt && !indata.is_empty() && std::fs::read_to_string(stampel_for(namn)).map(|s| s.trim() == format!("{fa:x}")).unwrap_or(false) { continue; } let t = tider.get(*namn).copied().unwrap_or(5.0); let t = if bredvid(cmd) { t / 2.0 } else { t }; /* två i taget */ kvar += t; rader[g].push((namn, t)); }
  println!("PLAN: {} av {} steg, ungefär {}", rader.iter().map(|r| r.len()).sum::<usize>(), steg.len(), minut(kvar));
  for (i, r) in rader.iter_mut().enumerate() { if r.is_empty() { println!("  {}: inget ändrat", GRUPPER[i].1); continue; } r.sort_by(|a, b| b.1.total_cmp(&a.1)); let sum: f64 = r.iter().map(|x| x.1).sum(); println!("  {} – {} steg, {}. Längst: {}", GRUPPER[i].1, r.len(), minut(sum), r.iter().take(3).map(|x| format!("{} ({})", x.0.trim_start_matches("spel: ").split(" (").next().unwrap_or(""), minut(x.1))).collect::<Vec<_>>().join(", ")); }
  if lage == "plan" { std::process::exit(0); } }
// proven som bara läser samlas och körs två i taget, efter bygget och före sidan
let kor = |cmd: &str| -> Result<(i32, String, String, f64)> { let t = std::time::Instant::now(); let (k, u, f) = sh_full(&format!("set -o pipefail; RUSTC_BOOTSTRAP=1 {cmd}"))?; Ok((k as i32, u, f, t.elapsed().as_secs_f64())) };
let mut vantar: Vec<(&str, String, Vec<&'static str>)> = vec![];
let mut fallna: Vec<String> = vec![];
let steg: Vec<_> = steg.into_iter().filter(|(_, cmd, _, snabb)| !(snabbt && !snabb || vald.is_some_and(|v| v != grupp(cmd) && grupp(cmd) != 0))).collect(); let sista_steg = steg.len();
for (nr, (namn, cmd, indata, _)) in steg.into_iter().enumerate() {
    if bredvid(&cmd) { vantar.push((namn, cmd.clone(), indata.clone())); }
    let mut nu: Vec<(&str, String, Vec<&'static str>)> = vec![];
    if !vantar.is_empty() && (["spel: framsteg", "spel: spelaren"].contains(&namn) || nr + 1 == sista_steg) { nu = std::mem::take(&mut vantar); }
    if !bredvid(&cmd) { nu.push((namn, cmd, indata)); }
    // vilka av dem är ändrade?
    cache.clear(); let mut kors = vec![];
    for (namn, cmd, indata) in nu { let fa = fingeravtryck(&mut cache, &cmd, &indata, &utan(namn, &cmd))?; let stampel = stampel_for(namn);
        if !allt && !indata.is_empty() && std::fs::read_to_string(&stampel).map(|s| s.trim() == format!("{fa:x}")).unwrap_or(false) { hoppade += 1; continue; } kors.push((namn, cmd, indata, stampel)); }
    let (par, ensam): (Vec<_>, Vec<_>) = kors.into_iter().partition(|k| bredvid(&k.1));
    let mut svar: Vec<Option<Result<(i32, String, String, f64)>>> = par.iter().map(|_| None).collect();
    if !par.is_empty() { let mut ord: Vec<usize> = (0..par.len()).collect(); ord.sort_by(|a, b| tider.get(par[*b].0).unwrap_or(&5.0).total_cmp(tider.get(par[*a].0).unwrap_or(&5.0))); let kon = std::sync::Mutex::new(ord.into_iter()); let ut = std::sync::Mutex::new(&mut svar);
        std::thread::scope(|sc| { for _ in 0..2 { sc.spawn(|| loop { let Some(i) = kon.lock().unwrap().next() else { break }; let r = kor(&par[i].1); ut.lock().unwrap()[i] = Some(r); }); } }); }
    let alla_nu = par.into_iter().zip(svar).map(|(p, s)| (p, s)).chain(ensam.into_iter().map(|e| (e, None)));
    for ((namn, cmd, indata, stampel), svar) in alla_nu {
        let (kod, ut, fel, tog) = match svar { Some(r) => r?, None => kor(&cmd)? };
        let sista = ut.lines().chain(fel.lines()).filter(|l| !l.trim().is_empty() && !l.starts_with("rx: ok") && !l.trim_start().starts_with(['=', '|', '-']) && !l.starts_with("warning")).last().unwrap_or("").to_string();
        if let Some((_, skal)) = KANDA_FEL.iter().find(|k| k.0 == namn) { check!(kod != 0, "{namn} går igenom nu – ta bort raden ur KANDA_FEL i dev/make.rs"); println!("{namn:<16} {tog:>6.1} s  KÄNT FEL: {sista} – {skal}"); kanda.push(namn.to_string()); korda += 1; continue; }
        println!("{namn:<16} {tog:>6.1} s  {}", if kod == 0 { sista } else { format!("FEL\n{ut}\n{fel}") });
        if kod != 0 { fallna.push(namn.to_string()); continue; }
        tider.insert(namn.to_string(), tog); std::fs::write(tidfil, tider.iter().map(|(n, t)| format!("{n}\t{t:.1}\n")).collect::<String>())?;
        // stämpeln efter körningen: indata som steget själv skriver (genererad kod) räknas med. std::fs, inte rx: annars glöms den vid ett senare fel
        cache.clear(); let efter = fingeravtryck(&mut cache, &cmd, &indata, &utan(namn, &cmd))?; std::fs::write(&stampel, format!("{efter:x}"))?; korda += 1;
    }
    check!(fallna.is_empty(), "misslyckades: {}", fallna.join(", "));
}
println!("klart på {:.0} s ({korda} steg körda, {hoppade} oförändrade och överhoppade){}", start.elapsed().as_secs_f64(), if kanda.is_empty() { String::new() } else { format!(" – {} KÄNDA FEL: {}", kanda.len(), kanda.join(", ")) });
