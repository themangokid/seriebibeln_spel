#!/usr/bin/env rx
//! granskningsark: `rx dev/ark.rs BOK` → ut/granskning/ark-BOK-N.png: alla scener i boken som små bilder, röd ram där proven hittade något
//! (examples/ark.rs: talaren utanför bild, bubbla eller textruta över ett ansikte, tal utan någon i bild, Jesus i GT). ALLA=1 behövs inte:
//! bilderna innehåller bibeltext och stannar i ut/ (utanför git)
let bok = arg(0).unwrap_or("GEN".into()); let bin = env_or("ARK_BIN", "/tmp/tkvick3/snabb/examples/ark"); need_file(&bin)?;
let mapp = format!("/tmp/ark-{bok}"); if exists(&mapp) { rm(&mapp)?; } let (kod, ut, fel) = sh_full(&format!("{bin} {bok} {mapp}"))?; check!(kod == 0, "ark: {fel}"); println!("{}", ut.trim());
let defs = read(format!("{mapp}/defs.txt"))?; let rader: Vec<Vec<String>> = read(format!("{mapp}/lista.tsv"))?.lines().map(|l| l.split('\t').map(String::from).collect()).collect();
const KOL: usize = 6; const PER: usize = 48; mkdir("ut/granskning")?;
let nr: Vec<String> = rader.iter().map(|r| r[0].clone()).collect();
std::thread::scope(|t| { for d in 0..2 { let (nr, defs, mapp) = (&nr, &defs, &mapp); t.spawn(move || for n in nr.iter().skip(d).step_by(2) { let p = format!("{mapp}/{n}.svg"); let s = read(&p).unwrap().replacen("{DEFS}", defs, 1); write(&p, &s).unwrap(); let _ = sh(&format!("rsvg-convert --unlimited -w 400 {p} -o {mapp}/{n}.png")); rm(&p).unwrap(); }); } });
for (sida, del) in rader.chunks(PER).enumerate() {
    let (bw, bh) = (410, 268); let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{}\" height=\"{}\"><rect width=\"100%\" height=\"100%\" fill=\"#efe6d0\"/>", KOL * bw + 10, del.len().div_ceil(KOL) * bh + 10);
    for (i, r) in del.iter().enumerate() { let (x, y) = (10 + (i % KOL) * bw, 10 + (i / KOL) * bh); let f = r.get(3).cloned().unwrap_or_default();
        s.push_str(&format!("<image x=\"{x}\" y=\"{y}\" width=\"400\" height=\"225\" href=\"{mapp}/{}.png\"/><rect x=\"{x}\" y=\"{y}\" width=\"400\" height=\"225\" fill=\"none\" stroke=\"{}\" stroke-width=\"{}\"/><text x=\"{x}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"13\">{bok} {}–{}</text><text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"11\" fill=\"#b00020\">{}</text>", r[0], if f.is_empty() { "#8a7a5c" } else { "#d00020" }, if f.is_empty() { 1 } else { 5 }, y + 241, r[1], r[2], x + 130, y + 241, f)); }
    s.push_str("</svg>"); let p = format!("{mapp}/ark{sida}.svg"); write(&p, &s)?; let u = format!("ut/granskning/ark-{bok}-{}.png", sida + 1); sh(&format!("rsvg-convert --unlimited {p} -o {u}"))?; println!("{u}");
}
