#!/usr/bin/env rx
//! Hela kedjan: hämta → generera → testa → bygga CLI → wasm → redigerare → spelet → kontroller. En rad per steg.
//! Ett steg körs bara när något det läser har ändrats. Kedjan tar själv reda på vad (2026-12-22, "det tog ca 40 minuter"): steget körs under
//! strace, och filerna det läser och skriver sparas i target/make/ – ingen lista att hålla i takt för hand, och en ändring i menyn kör
//! inte om textanalysen. Steg som inte rör varandras filer körs samtidigt (en per kärna; en Chrome åt gången). Fäller ett steg körs resten
//! ändå klart, alla fel visas på en gång, och det som blev klart är klart nästa gång.
//!   rx dev/make.rs          allt som ändrats
//!   rx dev/make.rs snabb    bara de snabba stegen (ingen wasm, ingen redigerare, inga bilder): för att prova
//!   rx dev/make.rs alla     allt, även det oförändrade
use std::collections::{hash_map::DefaultHasher, BTreeSet, HashMap};
use std::hash::{Hash, Hasher};
let start = std::time::Instant::now();
let lage = args().get(0).cloned().unwrap_or_default();
let (snabbt, allt) = (lage == "snabb", lage == "alla");

// (namn, kommando, med i snabbläget)
let steg: Vec<(&str, &str, bool)> = vec![
    // först det som är snabbt och oftast glöms: dokumenten i takt med koden (förut sist, efter en halvtimme)
    ("dokumenten i takt", "rx dev/checks/dokument.rs && rx dev/checks/protokoll.rs | tail -1", true),
    ("hämta källor", "rx dev/hamta.rs", true),
    ("gen typsnitt", "rx gen/typsnitt.rs", false),
    ("gen glyfer", "rx gen/glyfer.rs", false),
    ("gen bibliotek", "rx gen/bibliotek.rs", false),
    ("gen uppslag", "rx gen/uppslag.rs", false),
    ("enhetstester", "cargo test --release -q", false),
    ("bygg CLI", "cargo build --release -q", false),
    ("gen miljöer", "rx gen/miljoer.rs", false),
    ("gen lite", "rx gen/lite.rs", false),
    ("bygg wasm", "cargo build --profile wasm --target wasm32-unknown-unknown --lib --no-default-features --features redigerare -Zbuild-std=std,panic_abort -q", false),
    ("gen redigerare", "rx gen/redigerare.rs", false),
    ("demo", "target/release/serieverk rita exempel/demo.txt --png", false),
    ("provark", "target/release/serieverk rita exempel/provark.txt --png", false),
    // bibeln: importen kräver PDF:en i ../bibel/kalla/srb.pdf (hoppas över annars)
    ("gen bibel (PDF-kontroll)", "test -f ../bibel/kalla/srb.pdf && rx gen/bibel_pdf.rs || echo hoppar över: ingen PDF", false),
    ("gen bibel (USX)", "test -d ../bibel/kalla/usx && rx gen/bibel.rs || echo hoppar över: ingen USX", true),
    ("gen bibelscen", "test -f ../bibel/data/verser.tsv && rx gen/bibelscen.rs || echo hoppar över", false),
    ("bibeltext i rutan", "rx dev/checks/text.rs", false),
    ("spel: rollista", "cd spel && rx gen/rollista.rs", true),
    ("spel: miljöns symboler", "cd spel && rx gen/miljo.rs", true),
    ("spel: penseln målar motiven", "cd spel && rx gen/mala.rs", true),
    ("spel: Markus som takter", "cd spel && rx gen/manus.rs MRK 1:1-16:20", true),
    // alla spelets program byggs i ett svep med snabbprofilen (ingen länktidsoptimering: 1 s i stället för 13 s)
    // detaljnivåer för målade motiv (2026-12-15): lätta versioner per oktav av skärmstorleken, bevisade mot originalet;
    // byggs in i wasm (lib/klad_lod.bin), så före bygget
    // en figur per person (2026-12-15): samma person under två namn blir en roll, två med samma namn hålls isär
    ("spel: planens rättelser (gen/plan_ratt.rs)", "cd spel && rx gen/plan_ratt.rs | tail -1", false),
    ("spel: talarnas rättelser (gen/talare_ratt.rs)", "cd spel && rsk gen/talare_ratt.rs | tail -1", false),
    ("spel: en figur per person (gen/personer.rs)", "cd spel && rsk gen/personer.rs | tail -1", false),
    ("spel: detaljnivåer (gen/lod.rs)", "cd spel && rx gen/lod.rs | tail -1", false),
    ("spel: MACULA-vittnet (vem gör verben i NT)", "cd spel && rsk gen/macula_subjekt.rs | tail -1", true),
    ("spel: egennamnen (regissören: vem är ett namn)", "cd spel && rx gen/egennamn.rs | tail -1", true),
    ("spel: bygg verktygen", "cd spel && cargo build -q --profile snabb --bins --examples", true),
    // triangelbudgeten per bana (LOSTA-PROBLEM.md): 14–30 000 per bild, högst 50 000; undantag med tak (spärrhake)
    ("spel: föremålsregistret (gen/foremal.rs)", "cd spel && rsk gen/foremal.rs | tail -1", false),
    ("spel: täckningen (gen/tackning.rs)", "cd spel && rsk gen/tackning.rs | tail -1", false),
    ("spel: föremålen ur texten (prov)", "cd spel && rx dev/textsaker.rs | tail -1", false),
    ("spel: en figur per person (prov)", "cd spel && rx dev/personer.rs | tail -1", false),
    // namnbytena (2026-12-15): skylten följer texten, namnbytet med ljusring och mjuk övergång
    ("spel: namnbyten (prov)", "cd spel && rx dev/namnbyten.rs | tail -1", false),
    ("spel: triangelbudget per bana", "cd spel && rx dev/trianglar.rs | tail -6", false),
    ("spel: mängder rimliga, inom budget", "cd spel && ./target/snabb/verk mangd | tail -1", true),
    ("spel: spelbara stunder i hela Bibeln", "cd spel && rx gen/nivaer.rs | tail -1", true),
    ("spel: övningsbanan (gå, huka, ligg, hoppa, sikta, ta upp)", "cd spel && ./target/snabb/verk bana | tail -1", true),
    ("spel: övning 1 går att klara", "cd spel && ./target/snabb/verk nivaprov bana 0 | tail -1", true),
    ("spel: övning 2 (klättra) går att klara", "cd spel && ./target/snabb/verk nivaprov klatterbana | tail -1", true),
    ("spel: nivåerna går att klara (en per mall)", "cd spel && ./target/snabb/verk nivaprov | tail -1", true),
    ("spel: fötter som står still (gå, spring, smyg)", "cd spel && ./target/snabb/verk steg | tail -1", true),
    ("spel: inget flimmer vid zoom och gång (övningsbanan, Apg 12)", "cd spel && ./target/snabb/verk flimmer bana && ./target/snabb/verk flimmer ACT 12:1-12:5 | tail -1", true),
    ("spel: förslag på rörelser (fem stilar)", "cd spel && ./target/snabb/verk forslag", true),
    ("spel: nivåredigeraren (välja, dra, höjd, katalog, ångra, skicka)", "cd spel && ./target/snabb/verk redigera | tail -1", true),
    ("spel: samma form på alla detaljnivåer", "cd spel && ./target/snabb/verk nivaer 4", true),
    ("spel: delning NT + facit", "cd spel && rx gen/nt_rapport.rs", true),
    ("spel: ordlista", "cd spel && rx gen/ordlista.rs", true),
    ("spel: täckning NT (regissören)", "cd spel && ./target/snabb/examples/tackning", true),
    ("spel: platser NT", "cd spel && ./target/snabb/examples/platser", true),
    ("spel: källorna mätta (talare mot vittne, täckning)", "cd spel && rx gen/kallor.rs | tail -1", false),
    ("spel: läget över tiden – bara förslag (examples/lage.rs)", "cd spel && rx gen/vers_personer.rs | tail -1 && ./target/snabb/examples/lage | tail -1", true),
    ("spel: Versregistret (ett beslut per vers med kvitto; spelet = registret)", "cd spel && ./target/snabb/examples/register | tail -1", true),
    ("spel: verben i berättelsen (vad folk gör)", "cd spel && ./target/snabb/examples/verbluckor | tail -1", true),
    ("spel: regissören mot MACULA (NT, precision)", "cd spel && ./target/snabb/examples/macula_prov | tail -1", true),
    ("spel: kameran i filmen (still, få hopp)", "cd spel && ./target/snabb/examples/kamera_prov | tail -1", true),
    ("GitHub Actions (workflowet ur dev/actions.rs)", "rx dev/actions.rs | tail -1", true),
    ("översikten (hela projektet på en sida)", "rx gen/oversikt.rs | tail -1", true),
    ("spel: figurerna i hela Bibeln (granskning)", "cd spel && ./target/snabb/examples/granska_figurer | tail -1", true),
    ("spel: hela Bibeln (regi + fysik)", "cd spel && ./target/snabb/examples/bibel | head -1", true),
    ("spel: referenser (granskade avsnitt, alla böcker)", "cd spel && rx dev/referenser.rs", true),
    // fysik för hela böcker, 4 per körning i rotation (aldrig provade och äldre kod först); fel står i ut/fysik_bocker.tsv
    // (2026-12-15) bara när spelets kod eller fysikprovet ändrats – förut varje körning, 20 s även när inget ändrats.
    // Alla böcker på en gång: `rx dev/fysik.rs 66` i spel/.
    ("spel: fysik per bok (rotation)", "cd spel && rx dev/fysik.rs 4 | tail -1", false),
    ("spel: framsteg", "cd spel && rx gen/framsteg.rs", true),
    ("spel: spelaren", "cd spel && rx gen/spelare.rs", false),
    // WebGL är standard sedan 2026-12-09: spelet är ut/spelet.html (SVG kvar som reserv i samma sida); ut/spelet_svg.html
    // är bara ett mellanled för proven i webbläsaren
    ("spel: spelet (WebGL)", "cd spel && rx gen/spelare_webgl.rs", false),
    // spelet på en telefon (2026-12-15): Chrome som telefon med pekskärm – joystick, knappar, tryck, nyp, liggande/stående
    ("spel: telefonen (pekskärm)", "cd spel && rx dev/mobil.rs | tail -1", false),
    ("spel: spelsidan i Chrome (4 böcker)", "cd spel && rx dev/sida.rs | tail -1", false),
    ("spel: alltid en figur, Esc släpper, textstorlek (B4, C4)", "cd spel && rx dev/standardfigur.rs | tail -1", false),
    // titelskärmen, menyn och inställningarna på filen ensam i en tom mapp (2026-12-21): alla 66 böcker öppnas, ~2 min
    ("spel: titeln, inställningarna och alla böcker i en fil", "cd spel && rx dev/titel.rs | tail -1", false),
    ("spel: kartan i spelsidan (M)", "cd spel && rx dev/karta_sida.rs | tail -1", false),
    ("2.5D-övning", "rx dev/checks/djup.rs", false),
    ("kontroller", "rx verify", true),
    ("storlekar (städar själv över budget)", "rx dev/stada.rs auto | tail -3", false),
];
// uppslag inkluderas av kärnan: en tom stubbe gör att första bygget går igenom
if !exists("src/gen/uppslag.rs") { write("src/gen/uppslag.rs", "pub const UPPSLAG: &[&str] = &[];\n")?; }
std::fs::create_dir_all("target/make")?;

// Kända fel (2026-12-15): steg som fäller av ett känt, utrett skäl som väntar på en egen gren. De skrivs ut som
// KÄNT FEL varje gång och stoppar inte kedjan; går ett av dem igenom fäller kedjan tills raden tas bort härifrån.
const KANDA_FEL: &[(&str, &str)] = &[
];
/// filer som ett steg skriver men som inte ska hållas oförändrade: fysikens rotation återställs före varje incheckning
const EGET_LAGE: &[&str] = &["spel/ut/fysik_bocker.tsv"];

/// vad steget rörde förra gången: läste, skrev (alla gånger), startade Chrome, tog så här lång tid
#[derive(Clone, Default)]
struct Spar { finns: bool, las: BTreeSet<String>, skrev: BTreeSet<String>, chrome: bool, tid: f64, stampel: String }
fn sparfil(namn: &str) -> String { let mut h = DefaultHasher::new(); namn.hash(&mut h); format!("target/make/{:016x}.spar", h.finish()) }
fn las_spar(namn: &str) -> Spar {
    let mut s = Spar::default();
    let Ok(t) = std::fs::read_to_string(sparfil(namn)) else { return s };
    s.finns = true;
    for l in t.lines() { let Some((k, v)) = l.split_once(' ') else { continue }; match k {
        "r" => { s.las.insert(v.into()); } "w" => { s.skrev.insert(v.into()); } "c" => s.chrome = true, "t" => s.tid = v.parse().unwrap_or(0.0), "s" => s.stampel = v.into(), _ => {} } }
    s
}
fn skriv_spar(namn: &str, s: &Spar) -> std::io::Result<()> {
    // std::fs, inte rx: rx ångrar sina filer när kedjan fäller, och då glömdes allt som redan var klart
    let mut t = format!("n {namn}\ns {}\nt {:.2}\n", s.stampel, s.tid);
    if s.chrome { t.push_str("c 1\n"); }
    for x in &s.las { t.push_str(&format!("r {x}\n")); }
    for x in &s.skrev { t.push_str(&format!("w {x}\n")); }
    std::fs::write(sparfil(namn), t)
}
/// sökvägen utan "." och ".."
fn rak(p: &str) -> String { let mut d: Vec<&str> = vec![]; for x in p.split('/') { match x { "" | "." => {} ".." => { d.pop(); } _ => d.push(x) } } format!("/{}", d.join("/")) }
/// räknas filen? Projektet och bibeldatan (och /tmp, bara för att inte köra två steg som delar en fil samtidigt)
fn egen(p: &str, rot: &str, bibel: &str) -> bool {
    if p.starts_with("/tmp/") { return !p.starts_with("/tmp/chrome-cdp-") && !p.starts_with("/tmp/rx-") && !p.starts_with("/tmp/.") && !p.starts_with("/tmp/make-"); }
    if p.starts_with(bibel) { return true; }
    let Some(r) = p.strip_prefix(rot).and_then(|r| r.strip_prefix('/')) else { return false };
    !(r.is_empty() || r.starts_with(".git/") || r == ".git" || r.starts_with("target") || r.starts_with("spel/target") || r.ends_with(".log") || r.ends_with(".lock"))
}
/// straces rader → läst, skrivet, Chrome
fn tolka(fil: &str, rot: &str, bibel: &str) -> (BTreeSet<String>, BTreeSet<String>, bool) {
    let (mut las, mut skrev, mut chrome) = (BTreeSet::new(), BTreeSet::new(), false);
    let t = String::from_utf8_lossy(&std::fs::read(fil).unwrap_or_default()).to_string();
    for l in t.lines() {
        let Some(l) = l.split_once(' ').map(|x| x.1.trim_start()) else { continue };
        let citat: Vec<&str> = l.split('"').collect();
        let Some(p) = citat.get(1) else { continue };
        let i = |fd: &str| -> String { if p.starts_with('/') { rak(p) } else { let k = fd.rfind('<').map(|a| &fd[a + 1..]).and_then(|x| x.split('>').next()).unwrap_or(rot); rak(&format!("{k}/{p}")) } };
        if l.starts_with("execve") {
            if p.ends_with("google-chrome") { chrome = true; }
            // programmen som kedjan själv bygger är indata; vilken mapp steget stod i syns inte här
            if p.contains("target/") { for k in [rot.to_string(), format!("{rot}/spel")] { let q = if p.starts_with('/') { rak(p) } else { rak(&format!("{k}/{p}")) }; if q.starts_with(rot) && std::path::Path::new(&q).is_file() { las.insert(q); break; } } }
        } else if l.starts_with("rename") || l.starts_with("link") {
            // målet är det andra namnet
            let (Some(m), Some(fd)) = (citat.get(3), citat.get(2)) else { continue };
            let q = if m.starts_with('/') { rak(m) } else { let k = fd.rfind('<').map(|a| &fd[a + 1..]).and_then(|x| x.split('>').next()).unwrap_or(rot); rak(&format!("{k}/{m}")) };
            if egen(&q, rot, bibel) { skrev.insert(q); }
        } else {
            let q = i(citat[0]);
            if !egen(&q, rot, bibel) { continue; }
            let resten = citat.get(2).copied().unwrap_or("");
            if l.starts_with("openat") && (resten.contains("O_WRONLY") || resten.contains("O_RDWR") || resten.contains("O_CREAT")) { skrev.insert(q); } else { las.insert(q); }
        }
    }
    (las, skrev, chrome)
}
/// innehållets hash; en mapp är namnen i den, en fil som inte finns är också ett svar (den kan dyka upp)
type Hashar = std::sync::Mutex<HashMap<String, (std::time::SystemTime, u64, u64)>>;
fn innehall(p: &str, h: &Hashar) -> u64 {
    let Ok(m) = std::fs::metadata(p) else { return 1 };
    if m.is_dir() { let mut n: Vec<String> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| !n.ends_with(".log") && !n.ends_with("-journal") && n != "target" && n != ".git").collect(); n.sort(); let mut s = DefaultHasher::new(); n.hash(&mut s); return s.finish(); }
    let tid = m.modified().unwrap_or(std::time::UNIX_EPOCH);
    if let Some((t, l, v)) = h.lock().unwrap().get(p) { if *t == tid && *l == m.len() { return *v; } }
    let mut s = DefaultHasher::new(); std::fs::read(p).unwrap_or_default().hash(&mut s); let v = s.finish();
    h.lock().unwrap().insert(p.to_string(), (tid, m.len(), v)); v
}
/// stegets stämpel: kommandot, det steget läser och det steget skriver (så att en återställd eller borttagen utfil görs om)
fn stampel(cmd: &str, s: &Spar, h: &Hashar) -> String {
    let mut f = DefaultHasher::new(); cmd.hash(&mut f);
    for p in s.las.union(&s.skrev) { if p.starts_with("/tmp/") || EGET_LAGE.iter().any(|e| p.ends_with(e)) { continue; } p.hash(&mut f); innehall(p, h).hash(&mut f); }
    format!("{:016x}", f.finish())
}
/// måste b vänta på a? Den ena skriver något den andra läser eller skriver; okända steg och byggen väntar på allt
fn krock(a: &Spar, b: &Spar, bygge: bool) -> bool {
    if bygge || !a.finns || !b.finns { return true; }
    let ror = |x: &Spar, y: &Spar| x.skrev.iter().any(|p| y.las.contains(p) || y.skrev.contains(p) || p.rsplit_once('/').map(|m| y.las.contains(m.0)).unwrap_or(false));
    ror(a, b) || ror(b, a)
}

let rot = std::env::current_dir()?.display().to_string();
let bibel = rak(&format!("{rot}/../bibel"));
let strace = sh_full("command -v strace")?.0 == 0;
if !strace { println!("strace saknas: allt körs, ett steg i taget"); }
let hashar: Hashar = Default::default();
let steg: Vec<_> = steg.into_iter().filter(|s| !snabbt || s.2).collect();
let mut spar: Vec<Spar> = steg.iter().map(|s| las_spar(s.0)).collect();
let bygge: Vec<bool> = steg.iter().map(|s| s.1.contains("cargo ") || s.1.contains("stada.rs")).collect(); // byggen och städning: ensamma
#[derive(Clone, Copy, PartialEq)] enum L { Vantar, Kor, Klart, Fel, Hoppat }
let mut lage = vec![L::Vantar; steg.len()];
let platser = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(4);
let (tx, rx_) = std::sync::mpsc::channel::<(usize, i32, String, String, f64)>();
let (mut korda, mut hoppade) = (0, 0);
let (mut kanda, mut fel_ut): (Vec<String>, Vec<String>) = (vec![], vec![]);
let mut summa = 0.0;
loop {
    // starta det som kan startas: inget tidigare steg som är kvar får röra samma filer; längst först
    loop {
        let igang: Vec<usize> = (0..steg.len()).filter(|i| lage[*i] == L::Kor).collect();
        if igang.len() >= if strace { platser } else { 1 } { break; }
        let mut kan: Vec<usize> = vec![];
        for i in 0..steg.len() {
            if lage[i] != L::Vantar { continue; }
            if (0..i).any(|j| matches!(lage[j], L::Vantar | L::Kor) && krock(&spar[j], &spar[i], bygge[j] || bygge[i])) { continue; }
            if igang.iter().any(|j| bygge[*j] || bygge[i] || (spar[*j].chrome && spar[i].chrome) || krock(&spar[*j], &spar[i], false)) { continue; }
            kan.push(i);
        }
        // ett steg som läser det ett fällt steg skulle ha skrivit provas inte
        if let Some(&i) = kan.iter().find(|&&i| (0..i).any(|j| lage[j] == L::Fel && (bygge[j] || spar[j].skrev.iter().any(|p| spar[i].las.contains(p))))) { lage[i] = L::Hoppat; println!("{:<16}          väntar på ett steg som fällde", steg[i].0); continue; }
        // oförändrade steg först (de tar ingen plats)
        if let Some(&i) = kan.iter().find(|&&i| !allt && spar[i].finns && !spar[i].stampel.is_empty() && stampel(steg[i].1, &spar[i], &hashar) == spar[i].stampel) { lage[i] = L::Klart; hoppade += 1; continue; }
        let Some(&i) = kan.iter().max_by(|a, b| spar[**a].tid.total_cmp(&spar[**b].tid).then(b.cmp(a))) else { break };
        lage[i] = L::Kor;
        // pipefail (2026-12-15): ett steg som `rx prov.rs | tail -1` fäller kedjan när provet fäller
        let kommando = format!("set -o pipefail; export RUSTC_BOOTSTRAP=1; {}", steg[i].1);
        let (tx, logg) = (tx.clone(), format!("/tmp/make-{}-{i}.txt", std::process::id()));
        std::thread::spawn(move || {
            let t = std::time::Instant::now();
            let mut c = if strace { let mut c = std::process::Command::new("strace"); c.args(["-f", "-y", "--seccomp-bpf", "-qq", "-s", "0", "-e", "trace=openat,execve,statx,newfstatat,rename,renameat,renameat2,link,linkat", "-e", "signal=none", "-o", &logg, "bash", "-c", &kommando]); c } else { let mut c = std::process::Command::new("bash"); c.args(["-c", &kommando]); c };
            let r = c.stdin(std::process::Stdio::null()).output();
            let (k, u, e) = match r { Ok(o) => (o.status.code().unwrap_or(-1), String::from_utf8_lossy(&o.stdout).to_string(), String::from_utf8_lossy(&o.stderr).to_string()), Err(e) => (-1, String::new(), e.to_string()) };
            let _ = tx.send((i, k, u, e, t.elapsed().as_secs_f64()));
        });
    }
    if !lage.iter().any(|l| *l == L::Kor) { break; }
    let (i, kod, ut, fel, tid) = rx_.recv()?;
    let namn = steg[i].0;
    let logg = format!("/tmp/make-{}-{i}.txt", std::process::id());
    summa += tid; korda += 1;
    if strace { let (las, skrev, chrome) = tolka(&logg, &rot, &bibel); let _ = std::fs::remove_file(&logg); let s = &mut spar[i]; s.finns = true; s.las = las; s.skrev.extend(skrev); let sk = s.skrev.clone(); s.las.retain(|p| !sk.contains(p)); s.chrome = chrome; s.tid = tid; }
    let sista = ut.lines().chain(fel.lines()).filter(|l| !l.trim().is_empty() && !l.starts_with("rx: ok") && !l.trim_start().starts_with(['=', '|', '-']) && !l.starts_with("warning")).last().unwrap_or("").to_string();
    let kand = KANDA_FEL.iter().find(|k| k.0 == namn);
    let ok = (kod == 0) != kand.is_some();
    lage[i] = if ok { L::Klart } else { L::Fel };
    spar[i].stampel = if kod == 0 && ok { stampel(steg[i].1, &spar[i], &hashar) } else { String::new() };
    skriv_spar(namn, &spar[i])?;
    match (kand, kod) {
        (Some((_, skal)), k) if k != 0 => { println!("{namn:<16} {tid:>6.1} s  KÄNT FEL: {sista} – {skal}"); kanda.push(namn.to_string()); }
        (Some(_), _) => { println!("{namn:<16} {tid:>6.1} s  FEL: går igenom nu – ta bort raden ur KANDA_FEL i dev/make.rs"); fel_ut.push(namn.to_string()); }
        (None, 0) => println!("{namn:<16} {tid:>6.1} s  {sista}"),
        _ => { println!("{namn:<16} {tid:>6.1} s  FEL\n{ut}\n{fel}"); fel_ut.push(namn.to_string()); }
    }
}
let kvar: Vec<&str> = (0..steg.len()).filter(|i| lage[*i] == L::Hoppat).map(|i| steg[i].0).collect();
println!("klart på {:.0} s ({korda} steg körda, tillsammans {summa:.0} s; {hoppade} oförändrade){}", start.elapsed().as_secs_f64(), if kanda.is_empty() { String::new() } else { format!(" – {} KÄNDA FEL: {}", kanda.len(), kanda.join(", ")) });
check!(fel_ut.is_empty(), "{} steg fällde: {}{}", fel_ut.len(), fel_ut.join(", "), if kvar.is_empty() { String::new() } else { format!(" (inte provade: {})", kvar.join(", ")) });
