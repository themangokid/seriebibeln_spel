#!/usr/bin/env rx
//! Ändrar ett låst beslut i design/hand/BOK.rs, bygger och provar boken. Går något fel läggs filen tillbaka.
//!   rx dev/andra.rs MRK 1:9                       visar scenen och raden
//!   rx dev/andra.rs MRK 1:9 plats=flod            platsen (också tid=natt, med="Jesus, Folket") för scenen versen hör till
//!   rx dev/andra.rs MRK 1:9 "kommer Jesus; …"     hela versens rad (tom = inget händer)
//!   rx dev/andra.rs MRK alla "gammalt" "nytt"     samma ändring överallt i boken (BOK = ALLA: i alla lästa böcker)
let a = args(); check!(a.len() >= 2, "rx dev/andra.rs BOK K:V|alla [ändring]");
let mut filer: Vec<String> = vec![];
if a[1] == "alla" {
    check!(a.len() == 4, "alla \"gammalt\" \"nytt\"");
    filer = if a[0] == "ALLA" { glob("design/hand/???.rs")?.iter().map(|p| p.display().to_string()).filter(|p| !p.ends_with("mod.rs")).collect() } else { vec![format!("design/hand/{}.rs", a[0])] };
    let mut n = 0; for f in &filer { let t = read(f)?; let k = t.matches(a[2].as_str()).count(); if k > 0 { write(f, t.replace(a[2].as_str(), a[3].as_str()))?; n += k; } }
    println!("{n} ställen"); check!(n > 0, "hittades inte");
} else {
    let f = format!("design/hand/{}.rs", a[0]); need_file(&f)?; let t = read(&f)?;
    let (k, v) = a[1].split_once(':').expect("K:V"); let (k, v): (u32, u32) = (k.parse()?, v.parse()?);
    // scenen: den sista raden "s(K,V, …" som börjar vid eller före versen
    let mut start = None; let mut slut = t.len(); let mut pos = 0;
    for rad in t.split_inclusive('\n') { if let Some(r) = rad.strip_prefix("s(") { let mut d = r.split(',').map(|x| x.trim().parse::<u32>()); let (Some(Ok(x)), Some(Ok(y))) = (d.next(), d.next()) else { bail!("kan inte läsa {rad}") }; if (x, y) <= (k, v) { start = Some(pos); } else { slut = pos; break; } } pos += rad.len(); }
    let Some(start) = start else { bail!("ingen scen för {k}:{v}") }; let scen = t[start..slut].to_string(); let nyckel = format!("({k},{v},\"");
    let rad_nu = scen.find(&nyckel).map(|i| { let i = i + nyckel.len(); (i, i + scen[i..].find('"').unwrap()) });
    if a.len() == 2 { println!("{}\n{}", scen.split("&[").next().unwrap_or(""), rad_nu.map_or("(inget händer)".into(), |(i, j)| scen[i..j].to_string())); return Ok(()); }
    let d: Vec<String> = scen.splitn(8, '"').map(String::from).collect(); let mut ny = scen.clone();
    let falt = [("plats=", 1usize), ("tid=", 3), ("med=", 5)].iter().find(|x| a[2].starts_with(x.0)).copied();
    if let Some((n, i)) = falt { let mut d2 = d.clone(); d2[i] = a[2][n.len()..].to_string(); ny = d2.join("\""); }
    else if let Some((i, j)) = rad_nu { ny = format!("{}{}{}", &scen[..i], a[2], &scen[j..]); }
    else { // en ny rad på rätt plats i scenen
        let bas = scen.find("&[").unwrap() + 2; let mut vid = scen.rfind("])").unwrap(); let mut p = bas;
        while let Some(i) = scen[p..vid].find('(') { let i = p + i; let mut x = scen[i + 1..].split(','); let kv = (x.next().and_then(|x| x.trim().parse::<u32>().ok()), x.next().and_then(|x| x.trim().parse::<u32>().ok())); if let (Some(x), Some(y)) = kv { if (x, y) > (k, v) { vid = i; break; } } let q = i + scen[i..].find('"').unwrap() + 1; p = q + scen[q..].find('"').unwrap() + 2; }
        let fore = &scen[..vid]; let efter = &scen[vid..]; let sist = efter.starts_with("])"); let tom = fore.ends_with("&[");
        ny = format!("{}{}({k},{v},\"{}\"){}{}", fore, if sist && !tom { "," } else { "" }, a[2], if sist { "" } else { "," }, efter); }
    write(&f, format!("{}{}{}", &t[..start], ny, &t[slut..]))?; filer.push(f);
}
let (kod, _, fel) = sh_full("cargo build -q --profile snabb --example hand_prov --bin verk")?; check!(kod == 0, "går inte att bygga:\n{fel}");
let bok = if a[0] == "ALLA" { "" } else { a[0].as_str() }; let (kod, ut, _) = sh_full(&format!("target/snabb/examples/hand_prov {bok}"))?; println!("{}", ut.trim()); check!(kod == 0, "provet säger nej, filen är återställd");
