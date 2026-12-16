#!/usr/bin/env rx
//! use: html
//! gen: pack: översikten – hela projektet på en sida (2026-12-16: "gör ett eget rx-program som ersätter både rapporterna
//!   och tavlan … HTML och CSS … tydligt illustrera var vi är, hur långt vi har kommit och vart vi ska … absolut inte
//!   överplottrigt"). Läser projektets egna data och ritar läget: design/projektkarta.rs (raderna och nästa steg),
//!   spel/ut/register/REGISTER.md (kvittona per beslut, reglerna), spel/ut/tackning/TACKNING.md (föremålen),
//!   spel/ut/lage/forslag.tsv (förslagen), spel/ut/kallor/KALLOR.md (talarna), LOGG.md (dina senaste önskemål).
//!   Ingen verstext. → ut/oversikt/index.html (publiceras som artifact).
//!   rx gen/oversikt.rs
#[path = "../design/projektkarta.rs"] mod karta;
use karta::*;

// ---------- data ----------
let reg = read("spel/ut/register/REGISTER.md").unwrap_or_default();
let tack = read("spel/ut/tackning/TACKNING.md").unwrap_or_default();
let kallor = read("spel/ut/kallor/KALLOR.md").unwrap_or_default();
let logg = read("LOGG.md").unwrap_or_default();
let forslag = read("spel/ut/lage/forslag.tsv").unwrap_or_default();

// en tabellrad i en rapport: cellerna mellan |
let celler = |rad: &str| -> Vec<String> { rad.trim().trim_matches('|').split('|').map(|c| c.trim().to_string()).collect() };
let rad_med = |text: &str, borjan: &str| -> Option<Vec<String>> { text.lines().find(|l| l.starts_with(borjan)).map(|l| celler(l)) };
// "P 870, T 646" → [(P, 870), (T, 646)]
let fordelning = |s: &str| -> Vec<(String, f64)> { s.split(',').filter_map(|x| { let mut d = x.trim().split_whitespace(); Some((d.next()?.to_string(), d.next()?.parse().ok()?)) }).collect() };
let tal = |s: &str| -> f64 { s.chars().filter(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0.0) };

let kvitto = |kol: &str| -> Vec<(String, f64)> { rad_med(&reg, &format!("| {kol} |")).and_then(|c| c.get(3).map(|x| fordelning(x))).unwrap_or_default() };
let regel = |namn: &str| -> f64 { rad_med(&reg, &format!("| {namn} |")).and_then(|c| c.get(2).map(|x| tal(x))).unwrap_or(0.0) };
let verser = reg.lines().find(|l| l.contains(" verser, ")).and_then(|l| l.split_whitespace().nth(2).map(tal)).unwrap_or(0.0);
let talare: Vec<(String, f64)> = ["| GT", "| NT"].iter().filter_map(|b| rad_med(&kallor, b).map(|c| (c[0].clone(), tal(c.last().unwrap())))).collect();
let tackning: Vec<(String, f64)> = ["figuren", "miljön", "målat", "handritat", "ikon", "saknas"].iter().filter_map(|s| rad_med(&tack, &format!("| {s} |")).map(|c| (s.to_string(), tal(&c[1])))).collect();
let mut forslag_slag: BTreeMap<String, f64> = BTreeMap::new();
for l in forslag.lines().skip(1) { if let Some(s) = l.split('\t').nth(2) { let k = if s.starts_with("orten kan vara") { "orten kan vara en annan" } else if s.starts_with("i bild i ") { "i bild på annan ort" } else { s }; *forslag_slag.entry(k.to_string()).or_default() += 1.0; } }

// ---------- rita ----------
// färgerna: klart, delvis, saknas – och kvittonas källor (säkert → gissat)
let farg_lage = |l: &Lage| match l { Lage::Klart => "#2f9e5b", Lage::Delvis => "#e0a91f", Lage::Saknas => "#d9485f" };
let farg_kalla = |k: &str| match k { "T" => "#1f6f8b", "D" => "#3a9bbd", "P" => "#8cc5d8", "A" => "#b9c6cc", "?" => "#e0a91f", "-" => "#d9485f", "G" => "#d9485f", "R" => "#e0a91f", _ => "#9aa5ab" };
let namn_kalla = |k: &str| match k { "T" => "texten", "D" => "data", "P" => "planen / pronomen", "A" => "ärvt", "?" => "osäker", "-" => "saknas", "G" => "gissat", "R" => "rättat", _ => "annat" };
// en stapel i delar: (etikett, värde, färg)
let stapel = |delar: &[(String, f64, &str)]| -> Markup {
    let summa: f64 = delar.iter().map(|d| d.1).sum::<f64>().max(1.0);
    html! {
        div style="display:flex;height:22px;border-radius:5px;overflow:hidden;margin:4px 0 2px" {
            @for (t, v, f) in delar { @if *v > 0.0 { div title={ (t) ": " (*v as i64) } style={ "background:" (f) ";width:" (v / summa * 100.0) "%" } {} } }
        }
        div style="display:flex;flex-wrap:wrap;gap:4px 14px;font-size:13px;opacity:.85" {
            @for (t, v, f) in delar { @if *v > 0.0 { span { span style={ "display:inline-block;width:10px;height:10px;border-radius:2px;margin-right:5px;background:" (f) } {} (t) " " ((*v as i64).to_string()) " (" (format!("{:.0}", v / summa * 100.0)) " %)" } } }
        }
    }
};
// P betyder planen för plats, ort och tid, men "han/hon/de" för vem som gör vad
let kvitto_stapel = |kol: &str, ordning: &[&str]| -> Markup {
    let d = kvitto(kol);
    let namn = |k: &str| -> String { if kol == "gor" { match k { "T" => "namn i texten", "D" => "talardatan", "P" => "han/hon/de", "G" => "gissat", _ => "annat" }.to_string() } else if k == "P" { "planen".to_string() } else { namn_kalla(k).to_string() } };
    let delar: Vec<(String, f64, &str)> = ordning.iter().filter_map(|k| d.iter().find(|x| x.0 == *k).map(|x| (namn(k), x.1, farg_kalla(k)))).collect();
    stapel(&delar)
};

// 1. nyckeltal
let gor = kvitto("gor");
let saker_verb: f64 = gor.iter().filter(|x| matches!(x.0.as_str(), "T" | "P" | "D")).map(|x| x.1).sum();
let alla_verb: f64 = gor.iter().filter(|x| x.0 != "R").map(|x| x.1).sum::<f64>().max(1.0);
let typer: f64 = tackning.iter().map(|x| x.1).sum::<f64>().max(1.0);
let saknas_typer = tackning.iter().find(|x| x.0 == "saknas").map(|x| x.1).unwrap_or(0.0);
let fel = regel("texten_annan") + regel("vers_saknas") + regel("spelet_annat") + regel("gud_i_bild") + regel("jesus_i_gt");
let nyckel = kpis(&[
    kpi("Bibeltexten i spelet", format!("{} / {}", (verser - regel("texten_annan")) as i64, verser as i64)).icon("book-open").note("verser bokstav för bokstav"),
    kpi("Talare som vittnet", talare.iter().map(|t| format!("{:.0} %", t.1)).collect::<Vec<_>>().join(" / ")).icon("message-circle").note("GT mot TAHOT / NT mot MACULA"),
    kpi("Vem gör vad – säkert", format!("{:.0} %", saker_verb / alla_verb * 100.0)).icon("user-check").note(format!("{} av {} verb", saker_verb as i64, alla_verb as i64)),
    kpi("Föremål som kan ritas", format!("{:.0} %", (typer - saknas_typer) / typer * 100.0)).icon("shapes").note(format!("{} av {} typer", (typer - saknas_typer) as i64, typer as i64)),
], "13rem")?;

// 2. de fyra raderna
let rader = html! {
    @for (rubrik, delar) in RADER {
        @let klara = delar.iter().filter(|d| matches!(d.lage, Lage::Klart)).count();
        div style="margin:14px 0 18px" {
            div style="display:flex;justify-content:space-between;align-items:baseline;gap:12px" {
                strong { (rubrik) }
                span style="font-size:13px;opacity:.75" { (klara) " av " (delar.len()) " klara" }
            }
            div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:6px;margin-top:6px" {
                @for d in delar.iter() {
                    div title=(d.nu) style={ "border-left:6px solid " (farg_lage(&d.lage)) ";padding:6px 9px;border-radius:5px;background:color-mix(in srgb," (farg_lage(&d.lage)) " 12%,transparent)" } {
                        div style="font-weight:600;font-size:14px" { (d.namn) }
                        div style="font-size:12px;opacity:.8" { (match d.lage { Lage::Klart => "klart", Lage::Delvis => "delvis", Lage::Saknas => "saknas" }) }
                    }
                }
            }
        }
    }
    div style="font-size:12px;opacity:.7" { "Håll musen över en ruta för vad som är gjort och vad som saknas." }
};

// 3. besluten per vers
let beslut = html! {
    p style="margin:0 0 8px" { "Varje beslut i spelet har ett kvitto. Ju mer blått, desto säkrare; rött är gissat eller saknas." }
    div style="display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:18px" {
        div { strong { "Vem gör vad (verb)" } (kvitto_stapel("gor", &["T", "D", "P", "G"])) }
        div { strong { "Platsen (scener)" } (kvitto_stapel("plats", &["T", "D", "P", "A", "R"])) }
        div { strong { "Orten (verser)" } (kvitto_stapel("ort", &["D", "P", "A", "?", "-"])) }
        div { strong { "Tiden på dygnet (verser)" } (kvitto_stapel("tid", &["T", "A", "P", "R"])) }
    }
};

// 4. kontrollerna
let krav: Vec<(&str, f64)> = vec![("Texten ändrad", regel("texten_annan")), ("Vers saknas", regel("vers_saknas")), ("Spelet ≠ registret", regel("spelet_annat")), ("Gud i bild", regel("gud_i_bild")), ("Jesus i GT", regel("jesus_i_gt")), ("Replik utan talare", regel("talare_tom"))];
let kontroller = html! {
    div style="display:flex;flex-wrap:wrap;gap:6px;margin-bottom:12px" {
        @for (n, v) in &krav { (badge(format!("{n}: {}", *v as i64), Some(if *v == 0.0 { Tone::Ok } else { Tone::Bad }))) }
    }
    p style="margin:4px 0" { "Kvar att rätta (spärrhake – får bara gå ner):" }
    (bars(&[("Ingen ort", regel("ort_saknas")), ("Osäker ort", regel("ort_osaker")), ("Orten hoppar utan stöd", regel("ort_hopp"))], " verser"))
};

// 5. föremålen
let foremal = {
    let f = |s: &str| match s { "figuren" | "miljön" => "#2f9e5b", "målat" => "#1f6f8b", "handritat" => "#3a9bbd", "ikon" => "#e0a91f", _ => "#d9485f" };
    let delar: Vec<(String, f64, &str)> = tackning.iter().map(|(s, v)| (s.clone(), *v, f(s))).collect();
    html! { p style="margin:0 0 6px" { "Olika saker i Bibeln och hur de ritas i dag (typer):" } (stapel(&delar)) }
};

// 6. förslagen
let forslag_html = { let r: Vec<(String, f64)> = forslag_slag.iter().map(|(k, v)| (k.clone(), *v)).collect(); html! { p style="margin:0 0 6px" { "Förslag från läget över tiden – inget ändras förrän du säger ja:" } (bars(&r, "")) } };

// 7. vad som är på gång och dina senaste önskemål
let nasta = html! { ol style="margin:0;padding-left:20px" { @for n in NASTA_NU { li style="margin:4px 0" { (n) } } } };
let senaste: Vec<String> = logg.lines().filter(|l| l.starts_with("- 2026")).map(|l| l.to_string()).collect();
let onskemal = html! {
    ul style="margin:0;padding-left:18px;font-size:14px" {
        @for l in senaste.iter().rev().take(6) {
            @let citat = l.split('"').nth(1).unwrap_or("").chars().take(150).collect::<String>();
            li style="margin:5px 0" { (l.get(2..12).unwrap_or("")) " – ”" (citat) "”" }
        }
    }
};

let idag = sh!("date +%Y-%m-%d")?;
// den här omgången: före och efter, som staplar sida vid sida
let omgang = html! {
    ul style="margin:0 0 10px;padding-left:18px" { @for g in OMGANGEN_GJORT { li style="margin:3px 0" { (g) } } }
    @for (vad, fore, efter, enhet, battre, _) in OMGANGEN {
        @let max = fore.max(*efter).max(1.0);
        @let bra = if *battre == "upp" { efter > fore } else { efter < fore };
        div style="margin:8px 0" {
            div style="font-size:14px;font-weight:600" { (vad) }
            div style="display:grid;grid-template-columns:4em 1fr 5em;gap:6px;align-items:center;font-size:13px" {
                span { "före" } div style={ "height:12px;border-radius:3px;background:#9aa5ab;width:" (fore / max * 100.0) "%" } {} span { (fore) " " (enhet) }
                span { "nu" } div style={ "height:12px;border-radius:3px;background:" (if bra { "#2f9e5b" } else { "#d9485f" }) ";width:" (efter / max * 100.0) "%" } {} strong { (efter) " " (enhet) }
            }
        }
    }
};
let body = html! {
    (nyckel)
    h2 { "Den här omgången" } (omgang)
    h2 { "Var vi är: projektet i fyra rader" } (rader)
    h2 { "Besluten per vers – hur säkra är de?" } (beslut)
    h2 { "Kontrollerna" } (kontroller)
    h2 { "Föremålen" } (foremal)
    h2 { "Förslag som väntar på dig" } (forslag_html)
    h2 { "Vart vi ska: nästa steg" } (nasta)
    h2 { "Dina senaste önskemål" } (onskemal)
    p style="font-size:12px;opacity:.6;margin-top:24px" { "Genereras av gen/oversikt.rs ur projektets egna data (registret, täckningen, källorna, LOGG.md). Ingen verstext. Alla fel = " (fel as i64) "." }
};
mkdir("ut/oversikt")?;
let sida = article("Seriebibelspelet – läget", "Hela projektet på en sida: var vi är, hur långt vi kommit och vart vi ska").date(&idag).lang("sv").accent("#1f6f8b").render(body)?;
// titeln och beskrivningen som sidan behöver när den publiceras
let sida = sida.replacen("</title>", "</title><meta name=\"claude:search\" content=\"En översikt över ett projekt som gör hela Bibeln till ett spel: nyckeltal, staplar över hur säkra besluten per vers är, kontroller, föremål och nästa steg. Liknar en lägesrapport eller instrumentpanel.\">", 1);
write("ut/oversikt/index.html", &sida)?;
check!(sida.contains("Vem gör vad"), "sidan har besluten");
println!("översikten: {} rader, {} verb, {} typer → ut/oversikt/index.html ({} kB)", RADER.len(), alla_verb as i64, typer as i64, sida.len() / 1024);
