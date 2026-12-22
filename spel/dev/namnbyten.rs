#!/usr/bin/env rx
//! Prov: namnbytena (design/namnbyten.rs, 2026-12-15). Spelet spelas genom kända ställen (`verk scen`, som skriver
//! skyltarna per bildruta) och skylten ska följa texten:
//!   Apg 13:8 "Saulus" → 13:9 namnbytet "Paulus (Saulus)" → 13:13 ny scen "Paulus";
//!   Mark 3:15 "Simon" → 3:16 "Petrus (Simon)" → 3:18 inte "Simon" (där är det Simon seloten, en annan person);
//!   1 Mos 32:28 "Israel (Jakob)" → 32:29 "Jakob" (texten fortsätter säga Jakob);
//!   4 Mos 13:17 "Josua (Hosea)" (vår text: 13:17, inte 13:16).
//! I namnbytesversen ritas ljusringen, och det gamla namnet glider ut (ingen överstrykning). Fel → exit 1.
//! rx dev/namnbyten.rs   (i spel/, efter att verktygen byggts)
need_file("target/snabb/verk")?;
// "Paulus=Paulus (Saulus)" per vers ur verk scen (sista bildrutan per vers räcker: skylten sätts när takten börjar)
let skyltar = |bok: &str, omr: &str| -> Result<BTreeMap<String, String>> {
    let (k, ut, e) = sh_full(&format!("UTAN_BILD=1 ./target/snabb/verk scen {bok} {omr} 60"))?;
    check!(k == 0, "verk scen {bok} {omr}:\n{e}");
    let mut m = BTreeMap::new();
    for l in ut.lines() {
        let Some((vanster, sk)) = l.split_once(" | ") else { continue };
        let Some(vers) = vanster.split_whitespace().find(|w| w.contains(':') && w.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)) else { continue };
        m.insert(vers.to_string(), sk.to_string());
    }
    Ok(m)
};
let har = |m: &BTreeMap<String, String>, vers: &str, roll_visa: &str| m.get(vers).map(|s| s.split("; ").any(|x| x == roll_visa)).unwrap_or(false);
let act = skyltar("ACT", "13:8-13:13")?;
check!(har(&act, "13:8", "Paulus=Saulus"), "Apg 13:8 ska visa Saulus ({:?})", act.get("13:8"));
check!(har(&act, "13:9", "Paulus=Paulus (Saulus)"), "Apg 13:9 namnbytet ({:?})", act.get("13:9"));
check!(har(&act, "13:13", "Paulus=Paulus"), "Apg 13:13 (ny scen) ska visa bara Paulus ({:?})", act.get("13:13"));
let mrk = skyltar("MRK", "3:15-3:18")?;
check!(har(&mrk, "3:15", "Petrus=Simon"), "Mark 3:15 ska visa Simon ({:?})", mrk.get("3:15"));
check!(har(&mrk, "3:16", "Petrus=Petrus (Simon)"), "Mark 3:16 namnbytet ({:?})", mrk.get("3:16"));
check!(!har(&mrk, "3:18", "Petrus=Simon"), "Mark 3:18: Simon där är seloten, inte Petrus ({:?})", mrk.get("3:18"));
let gen = skyltar("GEN", "32:28-32:29")?;
check!(har(&gen, "32:28", "Jakob=Israel (Jakob)"), "1 Mos 32:28 namnbytet ({:?})", gen.get("32:28"));
check!(har(&gen, "32:29", "Jakob=Jakob"), "1 Mos 32:29: texten säger Jakob ({:?})", gen.get("32:29"));
let num = skyltar("NUM", "13:17-13:17")?;
check!(har(&num, "13:17", "Josua=Josua (Hosea)"), "4 Mos 13:17 namnbytet ({:?})", num.get("13:17"));
// ljusringen i namnbytesversen, och ingen överstrykning någonstans i skylten
let _ = sh_full("rm -f /tmp/scen-*.svg")?;
let (k, _, e) = sh_full("./target/snabb/verk scen ACT 13:9-13:9 3")?; check!(k == 0, "{e}");
let bilder = glob("/tmp/scen-*.svg")?;
let ring = bilder.iter().filter(|b| read(b).map(|t| t.contains(r##"stroke="#ffd75e""##)).unwrap_or(false)).count();
check!(ring > 0, "ingen ljusring vid namnbytet i Apg 13:9");
check!(!bilder.iter().any(|b| read(b).map(|t| t.contains("line-through")).unwrap_or(false)), "överstrykning i skylten");
println!("namnbytena: skylten följer texten (Saulus → Paulus, Simon → Petrus men inte seloten, Jakob/Israel, Hosea → Josua), ljusring i {ring} bildrutor");
checks_done();
