#!/usr/bin/env rx
//! gen: pack: granskningslista för talare — bibel/manus/ALLA-noter.tsv + ALLA-andrade-talare.tsv → ut/Talare-att-granska.xlsx (att granska, ändrade av källorna, källor)
---
[dependencies]
rust_xlsxwriter = "0.79"
---
use rust_xlsxwriter::{Format, Workbook, Color, FormatBorder};
let e = |x: rust_xlsxwriter::XlsxError| std::io::Error::other(x);
let las = |fil: &str| -> Result<Vec<Vec<String>>> { Ok(lines(fil)?.iter().skip(1).filter(|l| !l.trim().is_empty()).map(|l| l.split('\t').map(|s| s.to_string()).collect()).collect()) };
let mut noter = las("../bibel/manus/ALLA-noter.tsv")?;
let andrade = las("../bibel/manus/ALLA-andrade-talare.tsv")?;
let prio = |s: &str| match s { "okänd" => 0, "låg" => 1, _ => 2 };
noter.sort_by_key(|r| prio(&r[1]));
let boknamn: HashMap<String, String> = lines("../bibel/data/bocker.tsv")?.iter().filter_map(|l| { let f: Vec<&str> = l.split('\t').collect(); (f.len() >= 2).then(|| (f[0].to_string(), f[1].to_string())) }).collect();
let bok = |r: &str| { let b = r.split_whitespace().next().unwrap_or(""); boknamn.get(b).cloned().unwrap_or(b.to_string()) };

let mut wb = Workbook::new();
let rubrik = Format::new().set_bold().set_background_color(Color::RGB(0xEFE6D8)).set_border_bottom(FormatBorder::Thin);
let fyll = Format::new().set_background_color(Color::RGB(0xFFF6CC));
let bryt = Format::new().set_text_wrap();
let mut flik = |namn: &str, kol: &[(&str, f64)], rader: Vec<Vec<String>>, fyll_kol: u16, bryt_kol: &[u16]| -> Result<()> {
    let ws = wb.add_worksheet().set_name(namn).map_err(e)?;
    for (c, (t, b)) in kol.iter().enumerate() { ws.write_with_format(0, c as u16, *t, &rubrik).map_err(e)?; ws.set_column_width(c as u16, *b).map_err(e)?; }
    for (i, r) in rader.iter().enumerate() { for (c, v) in r.iter().enumerate() { let c = c as u16; if c == fyll_kol { ws.write_with_format((i + 1) as u32, c, v.as_str(), &fyll).map_err(e)?; } else if bryt_kol.contains(&c) { ws.write_with_format((i + 1) as u32, c, v.as_str(), &bryt).map_err(e)?; } else { ws.write((i + 1) as u32, c, v.as_str()).map_err(e)?; } } }
    ws.set_freeze_panes(1, 1).map_err(e)?;
    Ok(())
};
// 1) det som källorna inte avgör
flik("Att granska", &[("Ref", 11.0), ("Förslag", 16.0), ("Rätt talare (fyll i)", 18.0), ("Inledning", 32.0), ("Talets början", 46.0), ("Skäl", 26.0), ("Säkerhet", 9.0), ("Bok", 18.0)],
    noter.iter().map(|r| vec![r[0].clone(), r[2].clone(), String::new(), r[4].clone(), r[5].clone(), r[3].clone(), r[1].clone(), bok(&r[0])]).collect(), 2, &[3, 4])?;
// 2) ändringar som källorna gjorde (för stickprov)
flik("Ändrade av källorna", &[("Ref", 11.0), ("Enligt källorna", 18.0), ("Rätt talare om fel (fyll i)", 20.0), ("Min gissning", 16.0), ("Talets början", 48.0), ("Bok", 18.0)],
    andrade.iter().map(|r| vec![r[0].clone(), r[2].clone(), String::new(), r[1].clone(), r[3].clone(), bok(&r[0])]).collect(), 2, &[4])?;
// 3) källor och licenser
flik("Källor", &[("Källa", 60.0), ("Licens", 30.0)], vec![
    vec!["Talare per vers: SIL Glyssen CharacterVerse.txt, © 2014–2020 SIL LSDev och Faith Comes By Hearing".into(), "MIT".into()],
    vec!["Ordning och citat: MACULA Quotation and Speaker Data, © 2023 Clear Bible, Inc, github.com/Clear-Bible/speaker-quotations".into(), "CC BY 4.0".into()],
    vec!["Versifikation: SIL libpalaso eng.vrs".into(), "MIT".into()],
    vec!["Engelska namn → SRB: tabell (design/bibel/talare_en_sv.rs) + likhet mot egennamnen i kapitlet".into(), "".into()],
], 99, &[0])?;
mkdir("ut")?;
wb.save("ut/Talare-att-granska.xlsx").map_err(e)?;
println!("{} att granska, {} ändrade av källorna → ut/Talare-att-granska.xlsx", noter.len(), andrade.len());
checks_done();
