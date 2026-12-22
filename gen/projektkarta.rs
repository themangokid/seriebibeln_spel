#!/usr/bin/env rx
---
[dependencies]
serde_json = "1"
---
//! gen: table: projektkartan som whiteboard — design/projektkarta.rs + LOGG.md + rapporterna → ut/projektkarta/*.json
//! (2026-12-16: "gör en hemsida som jag kan redigera och anteckna på … allting ska vara representerat … visa hur mycket
//! som är klart och inte klart … ge mig äldre prompts"). Två sidor: Projektet (kartan i fyra rader, det jag tror att jag
//! missat som frågor med svarsrader, förslag framåt, siffror, de tolv prompterna) och Dina prompter (varje rad i
//! LOGG.md: vad du skrev, vad som gjordes, läget). Ingen verstext. Dokumenten skrivs till tavlan med db_write_files.
//!   rx gen/projektkarta.rs   → ut/projektkarta/board__meta.json, board__pages.json, elements__eN.json
#[path = "../design/projektkarta.rs"] mod karta;
use karta::*;
use serde_json::{json, Value};

let ut = "ut/projektkarta";
let _ = std::fs::remove_dir_all(ut);
mkdir(ut)?;
let mut el: Vec<(String, Value)> = vec![];
let mut ny = |v: Value, el: &mut Vec<(String, Value)>| -> String { let id = format!("e{}", el.len() + 1); el.push((id.clone(), v)); id };
let farg = |l: Lage| match l { Lage::Klart => "green", Lage::Delvis => "yellow", Lage::Saknas => "pink" };
let ord = |l: Lage| match l { Lage::Klart => "Klart", Lage::Delvis => "Delvis", Lage::Saknas => "Saknas eller fel" };
let kort = |s: &str, n: usize| -> String { let s: String = s.replace('`', "").replace("**", ""); if s.chars().count() > n { format!("{}…", s.chars().take(n - 1).collect::<String>().trim_end()) } else { s } };

// ---------------- sida 1: Projektet ----------------
let p = "p1";
ny(json!({"type":"text","page":p,"x":0,"y":-300,"text":"Seriebibelspelet – hela projektet på en karta","size":"title"}), &mut el);
ny(json!({"type":"text","page":p,"x":0,"y":-220,"wrap":1900,"size":"body","text":"Fyra rader uppifrån och ner: **källorna** (vad som är sant) → **besluten per vers** (vem, var, när, vad) → **spelet** (världen som ritas) → **ut till dig**. Det jag tror att jag har missat står till höger som frågor: den största är att varje beslut per vers fattas på flera ställen – det var därför Johannes blev två figurer. Rita, flytta, skriv och sätt lappar var som helst; jag kan läsa tavlan direkt, en skärmbild behövs inte."}), &mut el);
// nyckeln: fyra märken
for (i, (f, t)) in [("green", "Klart"), ("yellow", "Delvis"), ("pink", "Saknas eller fel"), ("blue", "Fråga till dig")].iter().enumerate() {
    ny(json!({"type":"shape","kind":"rounded","page":p,"x":2100 + i as i64 * 228,"y":-290,"w":204,"h":48,"color":f,"size":"small","text":t}), &mut el);
}
let (bw, bh, gx) = (300i64, 168i64, 24i64);
let lane_h = bh + 48;
let mut lanes: Vec<String> = vec![];
for (ri, (rubrik, delar)) in RADER.iter().enumerate() {
    let top = 60 + ri as i64 * (lane_h + 144);
    lanes.push(ny(json!({"type":"container","page":p,"x":-24,"y":top,"w":6 * bw + 5 * gx + 48,"h":lane_h,"text":rubrik}), &mut el));
    for (di, d) in delar.iter().enumerate() {
        ny(json!({"type":"shape","kind":"rounded","page":p,"x":di as i64 * (bw + gx),"y":top + 24,"w":bw,"h":bh,"color":farg(d.lage),"size":"small","textAlign":"left",
            "text":format!("**{}** · {}\n{}\n`{}`", d.namn, ord(d.lage), d.nu, d.fil)}), &mut el);
    }
}
for (a, b, etikett) in PILAR { ny(json!({"type":"arrow","page":p,"from":lanes[*a],"to":lanes[*b],"fromSide":"bottom","toSide":"top","label":etikett}), &mut el); }
// det jag tror att jag har missat: frågor med svarsrader
let mx = 2100i64;
let mut y = 60i64;
let missat_top = y;
let fraga_h = 196i64;
let sektion = ny(json!({"type":"container","page":p,"x":mx - 24,"y":missat_top,"w":948,"h":24 + MISSAT.len() as i64 * (fraga_h + 12 + 58 + 24),"text":"Det jag tror att jag har missat – svara på raderna"}), &mut el);
let _ = sektion;
y += 24;
for (i, (rubrik, forklaring, fraga)) in MISSAT.iter().enumerate() {
    let g = format!("q{}", i + 1);
    ny(json!({"type":"shape","kind":"rounded","page":p,"x":mx,"y":y,"w":900,"h":fraga_h,"color":"blue","size":"small","textAlign":"left","groups":[g],
        "text":format!("**{}**\n{}\n\n**Fråga:** {}", rubrik, forklaring, fraga)}), &mut el);
    ny(json!({"type":"text","page":p,"x":mx,"y":y + fraga_h + 12,"wrap":900,"text":"","placeholder":"Ditt svar – ja, nej eller hur du tänker","groups":[g]}), &mut el);
    y += fraga_h + 12 + 58 + 24;
}
// förslag framåt
let fy = 60 + 4 * (lane_h + 144) - 60;
ny(json!({"type":"container","page":p,"x":-24,"y":fy,"w":6 * bw + 5 * gx + 48,"h":250,"text":"Mitt förslag på ordning framåt (du väljer)"}), &mut el);
ny(json!({"type":"text","page":p,"x":0,"y":fy + 24,"wrap":1900,"size":"body","text":NASTA.iter().map(|s| format!("- {s}")).collect::<Vec<_>>().join("\n")}), &mut el);
// siffror ur rapporterna
let figurer = read("spel/ut/granskning/FIGURER.md").unwrap_or_default();
let tal = |slag: &str| figurer.lines().find(|l| l.starts_with(&format!("| {slag} |"))).and_then(|l| l.split('|').nth(2)).map(|s| s.trim().to_string()).unwrap_or("?".into());
let scener = figurer.split(" scener").next().and_then(|s| s.rsplit(' ').next()).filter(|s| s.chars().all(|c| c.is_ascii_digit()) && !s.is_empty()).unwrap_or("?").to_string();
let tack = read("spel/ut/tackning/TACKNING.md").unwrap_or_default();
let typer = tack.split("hittat **").nth(1).and_then(|s| s.split("**").next()).unwrap_or("?").to_string();
let visas = tack.split("platshållare: ").nth(1).and_then(|s| s.split("**").next()).unwrap_or("?").to_string();
let fys = read("spel/ut/fysik_bocker.tsv").unwrap_or_default();
let fys_rader: Vec<Vec<&str>> = fys.lines().skip(1).map(|l| l.split('\t').collect()).filter(|c: &Vec<&str>| c.len() > 4).collect();
let fys_ok = fys_rader.iter().filter(|c| c[4] == "0").count();
let siffror: Vec<(String, String, String)> = vec![
    ("Scener i hela Bibeln".into(), scener.clone(), "granskningen".into()),
    ("Samma person två gånger".into(), tal("dubbel"), "granskningen".into()),
    ("I bild utan stöd i texten".into(), tal("utan_stod"), "granskningen".into()),
    ("Saknas i bild".into(), tal("saknas"), "granskningen".into()),
    ("Jesus i bild i GT".into(), tal("jesus_gt"), "granskningen".into()),
    ("Scener som kan visas".into(), visas, "täckningen".into()),
    ("Olika saker hittade (av ~1 000)".into(), typer, "täckningen".into()),
    ("Böcker utan fel i fysiken".into(), format!("{fys_ok} av {}", fys_rader.len()), "fysik_bocker.tsv".into()),
];
let sy = missat_top + 24 + MISSAT.len() as i64 * (fraga_h + 12 + 58 + 24) + 80;
ny(json!({"type":"container","page":p,"x":mx - 24,"y":sy,"w":948,"h":24 + 44 * (siffror.len() as i64 + 1) + 24,"text":"Siffror just nu (ur rapporterna)"}), &mut el);
let mut rows = serde_json::Map::new();
rows.insert("r0".into(), json!({"at":0,"a":"Mätning","b":"Värde","c":"Källa"}));
for (i, (a, b, c)) in siffror.iter().enumerate() { rows.insert(format!("r{}", i + 1), json!({"at":i + 1,"a":a,"b":b,"c":c})); }
ny(json!({"type":"table","page":p,"x":mx,"y":sy + 24,"size":"small","cols":{"a":{"at":0,"w":460},"b":{"at":1,"w":200},"c":{"at":2,"w":240}},"aligns":{"b":"right"},"rows":rows}), &mut el);
// de tolv prompterna
let py = fy + 250 + 100;
let mut rows = serde_json::Map::new();
let mut fills = serde_json::Map::new();
rows.insert("r0".into(), json!({"at":0,"n":"#","p":"Prompt (plan 2027)","l":"Läge","k":"Kvar"}));
for (i, (n, namn, l, kvar)) in PROMPTER_2027.iter().enumerate() {
    let r = format!("r{}", i + 1);
    rows.insert(r.clone(), json!({"at":i + 1,"n":n,"p":namn,"l":ord(*l),"k":kvar}));
    fills.insert(r, json!({"l":farg(*l)}));
}
ny(json!({"type":"container","page":p,"x":-24,"y":py,"w":1300,"h":24 + 44 * 13 + 24,"text":"Dina tolv prompter (prompter/PLAN-2027.md) – läget idag"}), &mut el);
ny(json!({"type":"table","page":p,"x":0,"y":py + 24,"size":"small","cols":{"n":{"at":0,"w":60},"p":{"at":1,"w":420},"l":{"at":2,"w":180},"k":{"at":3,"w":580}},"rows":rows,"fills":fills}), &mut el);

// ---------------- rad 1 i detalj (till vänster om raden, 2026-12-16) ----------------
// läggs sist i listan så att de första 70 delarnas id står kvar på tavlan
let p1_detalj: Vec<Value> = {
    let mut v: Vec<Value> = vec![];
    let (dx, dy, dw) = (-1420i64, 60i64, 1348i64);
    let tabell_h = 44 * (KALLOR_DETALJ.len() as i64 + 1);
    let fraga_h2 = 150i64;
    let h = 24 + tabell_h + 24 + KALLOR_FRAGOR.len() as i64 * (fraga_h2 + 12 + 58 + 24);
    v.push(json!({"type":"container","page":"p1","x":dx,"y":dy,"w":dw,"h":h,"text":"1. Grundsanningen i detalj – klar 16 dec (spel/gen/kallor.rs)"}));
    let mut rows = serde_json::Map::new();
    rows.insert("r0".into(), json!({"at":0,"a":"Källa","b":"Kontrollerat","c":"Siffran","d":"Kvar"}));
    for (i, (a, b, c, d)) in KALLOR_DETALJ.iter().enumerate() { rows.insert(format!("r{}", i + 1), json!({"at":i + 1,"a":a,"b":b,"c":c,"d":d})); }
    v.push(json!({"type":"table","page":"p1","x":dx + 24,"y":dy + 24,"size":"small","cols":{"a":{"at":0,"w":210},"b":{"at":1,"w":380},"c":{"at":2,"w":290},"d":{"at":3,"w":420}},"rows":rows}));
    let mut y = dy + 24 + tabell_h + 24;
    for (i, (rubrik, hittat, fraga, forslag)) in KALLOR_FRAGOR.iter().enumerate() {
        let g = format!("k{}", i + 1);
        v.push(json!({"type":"shape","kind":"rounded","page":"p1","x":dx + 24,"y":y,"w":dw - 48,"h":fraga_h2,"color":"blue","size":"small","textAlign":"left","groups":[g],
            "text":format!("**{rubrik}**\n{hittat}\n**Fråga:** {fraga}\n*Gäller nu:* {forslag} – skriv på raden under om du vill ändra")}));
        v.push(json!({"type":"text","page":"p1","x":dx + 24,"y":y + fraga_h2 + 12,"wrap":dw - 48,"text":"","placeholder":"Ditt svar – ja, nej eller hur du tänker","groups":[g]}));
        y += fraga_h2 + 12 + 58 + 24;
    }
    v
};

// ---------------- sida 2: Dina prompter ----------------
let p = "p2";
ny(json!({"type":"text","page":p,"x":0,"y":-260,"text":"Allt du bett om, dag för dag","size":"title"}), &mut el);
let logg = read("LOGG.md")?;
let mut dagar: Vec<(String, Vec<(String, String, Lage, String)>)> = vec![];
for l in logg.lines() {
    if let Some(d) = l.strip_prefix("## ") { dagar.push((d.trim().to_string(), vec![])); continue; }
    let Some(rad) = l.strip_prefix("- ") else { continue };
    let Some(dag) = dagar.last_mut() else { continue };
    let mut r = rad.to_string();
    if r.starts_with("2026-") { r = r.splitn(2, ' ').nth(1).unwrap_or("").to_string(); }
    if r.starts_with("(gren") { if let Some(i) = r.find(") ") { r = r[i + 2..].to_string(); } }
    let (fore, efter) = r.split_once('→').map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).unwrap_or((r.clone(), String::new()));
    let skrev = fore.split('"').nth(1).filter(|s| s.len() > 3).map(|s| format!("\"{s}\"")).unwrap_or(fore.clone());
    let (lage, text) = LOGG_LAGE.iter().find(|(o, _, _)| r.to_lowercase().contains(&o.to_lowercase())).map(|(_, l, t)| (*l, t.to_string())).unwrap_or((Lage::Klart, "Gjort".into()));
    dag.1.push((kort(&skrev, 92), kort(&efter, 92), lage, text));
}
let antal: usize = dagar.iter().map(|d| d.1.len()).sum();
ny(json!({"type":"text","page":p,"x":0,"y":-180,"wrap":2900,"text":format!("{antal} rader ur LOGG.md, i den ordning du skrev dem. Läget är **Gjort** om loggen inte säger annat; rosa och gult är det som väntar. Stryk, ringa in eller skriv bredvid – jag läser tavlan.")}), &mut el);
// två spalter, varje dag i den kortaste
let mut hojd = [0i64; 2];
let radh = 40i64;
for (dag, rader) in dagar.iter().filter(|d| !d.1.is_empty()) {
    let s = if hojd[0] <= hojd[1] { 0 } else { 1 };
    let (x, y) = (s as i64 * 1560, hojd[s]);
    ny(json!({"type":"text","page":p,"x":x,"y":y,"text":dag,"size":"large"}), &mut el);
    let mut rows = serde_json::Map::new();
    let mut fills = serde_json::Map::new();
    rows.insert("r0".into(), json!({"at":0,"a":"Du skrev","b":"Vad som gjordes","c":"Läge"}));
    for (i, (a, b, l, t)) in rader.iter().enumerate() {
        let r = format!("r{}", i + 1);
        rows.insert(r.clone(), json!({"at":i + 1,"a":a,"b":b,"c":t}));
        if *l != Lage::Klart { fills.insert(r, json!({"c":farg(*l)})); }
    }
    ny(json!({"type":"table","page":p,"x":x,"y":y + 56,"size":"small","cols":{"a":{"at":0,"w":640},"b":{"at":1,"w":640},"c":{"at":2,"w":200}},"rows":rows,"fills":fills}), &mut el);
    hojd[s] += 56 + radh * (rader.len() as i64 + 1) + 90;
}

// ---------------- skriv ----------------
for v in p1_detalj { ny(v, &mut el); }
let order: Vec<String> = el.iter().map(|(id, _)| id.clone()).collect();
write(&format!("{ut}/board__meta.json"), &serde_json::to_string(&json!({"v":1,"title":"Seriebibelspelet – projektkartan","order":order}))?)?;
write(&format!("{ut}/board__pages.json"), &serde_json::to_string(&json!({"pages":{"p1":{"name":"Projektet","at":1,"parent":null},"p2":{"name":"Dina prompter","at":2,"parent":null}}}))?)?;
for (id, v) in &el { write(&format!("{ut}/elements__{id}.json"), &serde_json::to_string(v)?)?; }
println!("projektkartan: {} element, {antal} prompter på {} dagar → {ut}/", el.len(), dagar.len());
