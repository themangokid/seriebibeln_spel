//! Manus vid körning (bara native, inte wasm): valfri bok och vers ur bibeltexten, utan att kompilera om.
//! Samma delning (gen/delning.rs) och samma regissör som det inkompilerade manuset, så Markus blir likadant
//! oavsett väg. Ordalydelsen orörd: delarna tillsammans är exakt versens text.
#[path = "../gen/delning.rs"]
mod delning;
use crate::regi::Takt;

/// bibeldatan sett från spel/ (där verktygen körs)
pub const DATA: &str = "../../bibel/data";

/// en rad per vers: (kapitel, vers, delar = (\"ber\"|\"tal\", talare, text))
pub use crate::manus::Rad;

/// verserna i [fran, till] ur boken. Läser från bokens början så att repliker som fortsätter över versgränser delas rätt.
pub fn rader(bok: &str, fran: (u32, u32), till: (u32, u32)) -> Result<Vec<Rad>, String> {
    let verser = std::fs::read_to_string(format!("{DATA}/verser.tsv")).map_err(|e| format!("verser.tsv: {e}"))?;
    let talare = std::fs::read_to_string(format!("{DATA}/talare_ext.tsv")).map_err(|e| format!("talare_ext.tsv: {e}"))?;
    let tal = delning::talare_per_vers(&talare);
    let (mut ut, mut fort) = (vec![], None::<String>);
    for l in verser.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 4 || c[0] != bok { continue; }
        let (k, v): (u32, u32) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
        if (k, v) > till { break; }
        let t = tal.get(&(bok.to_string(), k, v)).cloned().unwrap_or_default();
        let nasta = tal.get(&(bok.to_string(), k, v + 1)).map(|n| n.iter().any(|x| t.contains(x))).unwrap_or(false);
        let (mut delar, f2) = delning::dela(c[3], &t, fort.as_deref(), nasta);
        fort = f2;
        for d in &mut delar { d.1 = crate::plats::bokplats::talare(bok, &d.1).to_string(); }
        let delar = match crate::regi::brev(bok) { Some(f) => crate::regi::som_brev(f, delar), None => delar };
        if (k, v) >= fran { ut.push((k, v, delar)); }
    }
    if ut.is_empty() { return Err(format!("{bok} {}:{}–{}:{} finns inte i verser.tsv", fran.0, fran.1, till.0, till.1)); }
    Ok(ut)
}

/// seriens plan för boken (bibel/manus/bocker/NN-BOK.txt, gen/scenplan.rs): tom om filen saknas
pub fn plan(bok: &str) -> std::collections::HashMap<(u32, u32), crate::manus::Plan> {
    let kat = format!("{DATA}/../manus/bocker");
    let fil = std::fs::read_dir(&kat).ok().and_then(|d| d.flatten().map(|e| e.path()).find(|p| p.file_name().map(|n| n.to_string_lossy().ends_with(&format!("-{bok}.txt"))).unwrap_or(false)));
    let mut plan = fil.and_then(|f| std::fs::read_to_string(f).ok()).map(|t| crate::manus::las_serie(&t)).unwrap_or_default();
    ratta(bok, &mut plan, &std::fs::read_to_string(RATTELSER).unwrap_or_default());
    plan
}

/// rättelser ur bibeldatan (gen/bibeldata.rs): där de öppna källorna är säkra rättas seriens plan
pub const RATTELSER: &str = "lib/bibeldata_rattelser.tsv";

/// `bok kap vers typ värde skäl`: figur+ (en närvarande person som planen saknar), figur- (samma person två gånger),
/// plats (händelsen sker på ett berg eller vid en flod, inte i en stad). Bara verser som planen redan har rättas.
pub fn ratta(bok: &str, plan: &mut std::collections::HashMap<(u32, u32), crate::manus::Plan>, rattelser: &str) {
    for l in rattelser.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 5 || c[0] != bok { continue; }
        let (Ok(k), Ok(v)) = (c[1].parse::<u32>(), c[2].parse::<u32>()) else { continue };
        let Some(p) = plan.get_mut(&(k, v)) else { continue };
        match c[3] {
            "figur+" => { if !p.figurer.iter().any(|f| f == c[4]) { p.figurer.push(c[4].to_string()); } }
            "figur-" => p.figurer.retain(|f| f != c[4]),
            "plats" => p.plats = c[4].to_string(),
            _ => {}
        }
    }
}

/// takterna för ett avsnitt ur valfri bok
pub fn takter(bok: &str, fran: (u32, u32), till: (u32, u32)) -> Result<Vec<Takt>, String> {
    let reserv = crate::plats::ur_namn(crate::plats::bokplats::for_bok(bok));
    Ok(crate::regi::regional(bok, crate::regi::takter_ur_plan(rader(bok, fran, till)?.into_iter(), true, reserv, &plan(bok))))
}
