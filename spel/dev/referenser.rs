#!/usr/bin/env rx
//! Referenser för alla böcker: varje fil `ut/ref/BOK_K.V-K.V.txt` är regissörens handlingar för ett avsnitt som
//! granskats och godkänts. `rx dev/referenser.rs` jämför dagens regi mot alla (verk takt, ~0,1 s per avsnitt).
//! Ny referens: `rx dev/referenser.rs ny BOK K:V-K:V` (skriver filen ur dagens regi – bara efter granskning).
//! Den automatiska regin provas (UTAN_HAND=1): böckerna som är lästa för hand har egna prov (hand_prov, dop_prov).
need_file("target/snabb/verk")?;
let a = args();
if a.first().map(|s| s.as_str()) == Some("ny") {
    let (bok, omr) = (a.get(1).cloned().unwrap_or_default(), a.get(2).cloned().unwrap_or_default());
    check!(!bok.is_empty() && omr.contains('-'), "rx dev/referenser.rs ny BOK K:V-K:V");
    let ut = sh(&format!("UTAN_HAND=1 ./target/snabb/verk takt {bok} {omr}"))?;
    write(&format!("ut/ref/{bok}_{}.txt", omr.replace(':', ".")), &format!("{ut}\n"))?;
    println!("ut/ref/{bok}_{}.txt", omr.replace(':', "."));
} else {
    let mut fel = vec![];
    let filer = glob("ut/ref/*.txt")?;
    for f in &filer {
        let stam = f.stem();
        let Some((bok, omr)) = stam.split_once('_') else { continue };
        let omr = omr.replace('.', ":");
        let (kod, ut, _) = sh_full(&format!("UTAN_HAND=1 ./target/snabb/verk takt {bok} {omr} {}", f.s()))?;
        let sista = ut.lines().last().unwrap_or("").to_string();
        if kod != 0 { fel.push(format!("{stam}: {sista}")); }
    }
    println!("{} referenser, {} avviker{}", filer.len(), fel.len(), if fel.is_empty() { String::new() } else { format!(": {}", fel.join("; ")) });
    check!(fel.is_empty(), "regin avviker från granskade referenser");
}
