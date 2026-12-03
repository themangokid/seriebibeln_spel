#!/usr/bin/env rx
//! gen: pack: granskningslista för talare — bibel/manus/ALLA-noter.tsv → ut/Talare-att-granska.xlsx (okända/osäkra först, troliga på egen flik)
---
[dependencies]
rust_xlsxwriter = "0.79"
---
use rust_xlsxwriter::{Format, Workbook, Color, FormatBorder};

let rader: Vec<Vec<String>> = lines("../bibel/manus/ALLA-noter.tsv")?.iter().skip(1).filter(|l| !l.trim().is_empty()).map(|l| l.split('\t').map(|s| s.to_string()).collect()).collect();
let boknamn: HashMap<String, String> = lines("../bibel/data/bocker.tsv")?.iter().filter_map(|l| { let f: Vec<&str> = l.split('\t').collect(); (f.len() >= 2).then(|| (f[0].to_string(), f[1].to_string())) }).collect();
let (forst, troliga): (Vec<&Vec<String>>, Vec<&Vec<String>>) = rader.iter().partition(|r| r[1] == "okänd" || r[1] == "låg");

let mut wb = Workbook::new();
let rubrik = Format::new().set_bold().set_background_color(Color::RGB(0xEFE6D8)).set_border_bottom(FormatBorder::Thin);
let fyll = Format::new().set_background_color(Color::RGB(0xFFF6CC));
let radbryt = Format::new().set_text_wrap();
// viktigast först: referens, förslag, rätt talare (fylls i), sedan underlaget
let kolumner = [("Ref", 11.0), ("Förslag", 14.0), ("Rätt talare (fyll i)", 18.0), ("Inledning", 34.0), ("Talets början", 48.0), ("Skäl", 26.0), ("Säkerhet", 9.0), ("Bok", 18.0)];
for (namn, lista) in [("Okända och osäkra", &forst), ("Troliga", &troliga)] {
    let ws = wb.add_worksheet().set_name(namn).map_err(std::io::Error::other)?;
    for (c, (t, b)) in kolumner.iter().enumerate() {
        ws.write_with_format(0, c as u16, *t, &rubrik).map_err(std::io::Error::other)?;
        ws.set_column_width(c as u16, *b).map_err(std::io::Error::other)?;
    }
    for (i, r) in lista.iter().enumerate() {
        let rad = (i + 1) as u32;
        let bok = r[0].split_whitespace().next().unwrap_or("");
        let celler = [r[0].as_str(), r[2].as_str(), "", r[4].as_str(), r[5].as_str(), r[3].as_str(), r[1].as_str(), boknamn.get(bok).map(|s| s.as_str()).unwrap_or(bok)];
        for (c, v) in celler.iter().enumerate() {
            match c { 2 => { ws.write_with_format(rad, 2, *v, &fyll).map_err(std::io::Error::other)?; } 3 | 4 => { ws.write_with_format(rad, c as u16, *v, &radbryt).map_err(std::io::Error::other)?; } _ => { ws.write(rad, c as u16, *v).map_err(std::io::Error::other)?; } }
        }
    }
    ws.set_freeze_panes(1, 1).map_err(std::io::Error::other)?;
    ws.autofilter(0, 0, lista.len() as u32, (kolumner.len() - 1) as u16).map_err(std::io::Error::other)?;
}
mkdir("ut")?;
wb.save("ut/Talare-att-granska.xlsx").map_err(std::io::Error::other)?;
check_eq!(forst.len() + troliga.len(), rader.len());
println!("{} att granska först, {} troliga → ut/Talare-att-granska.xlsx", forst.len(), troliga.len());
checks_done();
