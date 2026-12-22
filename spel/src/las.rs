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

/// Bibeltexten och talarna läses en gång per körning, inte en gång per bok (2026-12-22): de ändras aldrig medan ett program kör
fn text() -> Result<&'static str, String> {
    static T: std::sync::OnceLock<Result<String, String>> = std::sync::OnceLock::new();
    T.get_or_init(|| std::fs::read_to_string(format!("{DATA}/verser.tsv")).map_err(|e| format!("verser.tsv: {e}"))).as_deref().map_err(|e| e.clone())
}
/// bokens rader i verser.tsv, i ordning
fn bokens(bok: &str) -> Result<&'static [&'static str], String> {
    static T: std::sync::OnceLock<std::collections::HashMap<&'static str, Vec<&'static str>>> = std::sync::OnceLock::new();
    let t = text()?;
    Ok(T.get_or_init(|| { let mut m: std::collections::HashMap<&'static str, Vec<&'static str>> = Default::default(); for l in t.lines() { m.entry(l.split('\t').next().unwrap_or("")).or_default().push(l); } m }).get(bok).map(|v| v.as_slice()).unwrap_or(&[]))
}
type Talare = std::collections::HashMap<(String, u32, u32), Vec<String>>;
fn talarna() -> Result<&'static Talare, String> {
    static T: std::sync::OnceLock<Result<Talare, String>> = std::sync::OnceLock::new();
    T.get_or_init(|| delning::las_talare(DATA, "lib").map(|t| delning::talare_per_vers(&t))).as_ref().map_err(|e| e.clone())
}

/// verserna i [fran, till] ur boken. Läser från bokens början så att repliker som fortsätter över versgränser delas rätt.
pub fn rader(bok: &str, fran: (u32, u32), till: (u32, u32)) -> Result<Vec<Rad>, String> {
    let (verser, tal) = (bokens(bok)?, talarna()?);
    let (mut ut, mut fort) = (vec![], None::<String>);
    for l in verser {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 4 || c[0] != bok { continue; }
        let (k, v): (u32, u32) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
        if (k, v) > till { break; }
        let t = tal.get(&(bok.to_string(), k, v)).cloned().unwrap_or_default();
        let nasta = tal.get(&(bok.to_string(), k, v + 1)).map(|n| n.iter().any(|x| t.contains(x))).unwrap_or(false);
        let (mut delar, f2) = delning::dela(c[3], &t, fort.as_deref(), nasta);
        fort = f2;
        // talaren: bokens rollnamn för personen (en figur per person – "Johannes" i Mark 1:4 är Johannes döparen)
        for d in &mut delar { d.1 = person(bok, k, v, crate::plats::bokplats::talare(bok, &d.1)); }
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
    // planens egna rättelser (gen/plan_ratt.rs, 2026-12-16): plats som figur (beslut B), osäker ort
    ratta(bok, &mut plan, &std::fs::read_to_string(PLAN_RATTELSER).unwrap_or_default());
    // en figur per person: varje namn blir personens rollnamn i boken, och samma person står bara en gång i versen
    for ((k, v), p) in plan.iter_mut() {
        let mut ut: Vec<String> = vec![];
        for f in &p.figurer { let n = person(bok, *k, *v, f); if !ut.contains(&n) { ut.push(n); } }
        p.figurer = ut;
    }
    // namnskyltarna (design/namnbyten.rs): i varje vers namnet texten använder om personen – längsta formen först, och
    // bara där persontabellen säger att det är samma person (rollens eget namn gäller alltid)
    let rader_nb: Vec<_> = crate::namnbyten::i_bok(bok).collect();
    if !rader_nb.is_empty() {
        let mut roller: Vec<&str> = rader_nb.iter().map(|r| r.roll).collect(); roller.sort(); roller.dedup();
        let verser = bokens(bok).unwrap_or(&[]);
        for l in verser {
            let c: Vec<&str> = l.split('\t').collect();
            if c.len() < 4 || c[0] != bok { continue; }
            let (Ok(k), Ok(v)) = (c[1].parse::<u32>(), c[2].parse::<u32>()) else { continue };
            let Some(p) = plan.get_mut(&(k, v)) else { continue };
            for roll in &roller {
                let mut former: Vec<&str> = rader_nb.iter().filter(|r| r.roll == *roll).flat_map(|r| r.namn.iter().copied()).collect();
                former.sort_by_key(|f| std::cmp::Reverse(f.len())); former.dedup();
                if let Some(f) = former.iter().find(|f| crate::namnbyten::i_texten(c[3], f) && (**f == *roll || person(bok, k, v, f) == *roll)) { p.skyltar.push((roll.to_string(), f.to_string())); }
            }
        }
    }
    // föremålen berättaren nämner (föremålsregistret → src/gen/textsaker.rs), bara i berättande böcker och bara i
    // berättarens delar (samma delning som texten: en replik som fortsätter över versgränsen, Mark 6:35–36, är fortfarande
    // en replik). "tolv korgar" ställer ut tolv korgar, "boskap" en blandad hjord. Repliker, bilder och syner ställs inte ut.
    if crate::gen::textsaker::BERATTANDE.contains(&bok) {
        for (k, v, delar) in rader(bok, (0, 0), (u32::MAX, u32::MAX)).unwrap_or_default() {
            let Some(p) = plan.get_mut(&(k, v)) else { continue };
            let ber: String = delar.iter().filter(|d| d.0 == "ber").map(|d| d.2.as_str()).collect::<Vec<_>>().join(" ");
            p.saker = saker_i(&ber);
        }
    }
    // orten byter bara med stöd i texten (2026-12-16, rad 2 på projektkartan). Seriens plan bytte ofta ort utan att
    // texten gör det, och då behålls orten från versen före (kvitto A, Plan::ort_regel):
    //   - replik: planens nya ort står bara i en replik ("Egypten" i Stefanus tal, Apg 7; "Nasaret" hos ängeln, Mark 16:6);
    //   - för tidigt: berättaren nämner orten, eller att någon går, först några verser senare (rutan i serien täckte flera verser);
    // (En "studs" – till en annan ort och tillbaka – ärvs inte: stickprov visade att orten före ofta var lika fel.)
    // Ett byte har stöd när berättaren nämner den nya orten eller säger att någon går. Bibeldatans säkra ort går alltid före.
    if crate::gen::textsaker::BERATTANDE.contains(&bok) {
        struct V { k: u32, v: u32, ort: String, stod: bool, i_tal: bool, sakert: bool }
        let mut vs: Vec<V> = vec![];
        for (k, v, delar) in rader(bok, (0, 0), (u32::MAX, u32::MAX)).unwrap_or_default() {
            let Some(p) = plan.get(&(k, v)) else { continue };
            let ber: String = delar.iter().filter(|d| d.0 == "ber").map(|d| d.2.as_str()).collect::<Vec<_>>().join(" ");
            let tal: String = delar.iter().filter(|d| d.0 == "tal").map(|d| d.2.as_str()).collect::<Vec<_>>().join(" ");
            let o = p.ort.trim_start_matches('?').to_string();
            let gar = ber.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| RORELSE.contains(&w));
            vs.push(V { k, v, stod: gar || nämner(&ber, &o), i_tal: nämner(&tal, &o), sakert: p.ort_regel == "bibeldatan" || platshallare(&o), ort: o });
        }
        let mut eff: Vec<String> = vs.iter().map(|x| x.ort.clone()).collect();
        let mut regel: Vec<&'static str> = vec![""; vs.len()];
        let mut i = 1;
        while i < vs.len() {
            let forra = eff[i - 1].clone();
            let x = &vs[i];
            if x.sakert || x.ort.is_empty() || forra.is_empty() || platshallare(&forra) || x.ort == forra || x.stod { i += 1; continue; }
            // hur länge planen står kvar på den nya orten utan stöd
            let mut j = i;
            while j < vs.len() && vs[j].ort == x.ort && !vs[j].stod && !vs[j].sakert { j += 1; }
            let r = if x.i_tal { Some("ärvd: planens ort kom ur en replik") }
                else if j < vs.len() && j - i <= 5 && vs[j].ort == x.ort && vs[j].stod { Some("ärvd: planens ort kom för tidigt") }
                else { None };
            if let Some(r) = r { for n in i..j { eff[n] = forra.clone(); regel[n] = r; } i = j; } else { i += 1; }
        }
        for (n, x) in vs.iter().enumerate() {
            if regel[n].is_empty() { continue; }
            if let Some(p) = plan.get_mut(&(x.k, x.v)) { p.ort = eff[n].clone(); p.ort_regel = regel[n]; }
        }
    }
    // namnen i texten → personens roll (en figur per person, också för namn som regissören läser ur texten)
    let verser = bokens(bok).unwrap_or(&[]);
    for l in verser {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 4 || c[0] != bok { continue; }
        let (Ok(k), Ok(v)) = (c[1].parse::<u32>(), c[2].parse::<u32>()) else { continue };
        if let Some(p) = plan.get_mut(&(k, v)) { p.namn = namn_i(bok, k, v, c[3]); }
    }
    plan
}

/// ord hos berättaren som säger att någon går eller förs någonstans (då får orten byta)
const RORELSE: &[&str] = &["gick", "kom", "drog", "for", "reste", "vände", "återvände", "flydde", "begav", "seglade", "vandrade", "förde", "fördes", "ledde", "sände", "tågade", "red", "steg", "kommit", "gått", "dragit", "rest", "flytt", "drev", "hämtade", "följde", "bröt", "nådde", "anlände"];
/// planens platshållare för "ingen ort": bokens kod och kapitlet ("GEN1", "ACT7")
pub fn platshallare(o: &str) -> bool { o.len() >= 4 && o[..3].chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) && o[3..].chars().all(|c| c.is_ascii_digit()) }
/// nämner texten orten ("Egypten", "Egyptens")? Ett ord som börjar med ortens namn
fn nämner(text: &str, ort: &str) -> bool { !ort.is_empty() && text.split(|c: char| !(c.is_alphanumeric() || c == '-')).any(|w| w.starts_with(ort)) }

/// föremålen i berättarens text: (sort, antal), varje sort en gång med det största antalet
pub fn saker_i(text: &str) -> Vec<(String, u32)> {
    use crate::gen::textsaker::{TAL, TEXTSAKER};
    let ber = text.to_lowercase();
    let ord: Vec<&str> = ber.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).collect();
    let mut ut: Vec<(String, u32)> = vec![];
    for (i, w) in ord.iter().enumerate() {
        let Some((_, sorter, standard)) = TEXTSAKER.iter().find(|t| t.0 == *w) else { continue };
        let n = i.checked_sub(1).and_then(|j| TAL.iter().find(|t| t.0 == ord[j])).map(|t| t.1).unwrap_or(*standard).min(12);
        let per = n.div_ceil(sorter.len() as u32).max(1);
        for s in sorter.iter() { match ut.iter_mut().find(|x| x.0 == *s) { Some(x) => x.1 = x.1.max(per), None => ut.push((s.to_string(), per)) } }
    }
    ut
}

/// En figur per person (gen/personer.rs → lib/personer.tsv, 2026-12-15): samma person under två namn ("Johannes" och
/// "Johannes döparen") blir en roll, och två personer med samma namn (döparen och Sebedaios son) hålls isär – avgjort
/// vers för vers av vem texten nämner närmast. Namn som inte står i tabellen är oförändrade.
pub const PERSONER: &str = "lib/personer.tsv";
type Personer = std::collections::HashMap<(String, String), Vec<((u32, u32), (u32, u32), String)>>;
/// tabellen ur texten (`bok namn från_k från_v till_k till_v rollnamn person`)
pub fn personer_ur(text: &str) -> Personer {
    let mut t: Personer = Default::default();
    for l in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() < 7 { continue; }
        let tal = |i: usize| c[i].parse::<u32>().unwrap_or(0);
        t.entry((c[0].to_string(), c[1].to_string())).or_default().push(((tal(2), tal(3)), (tal(4), tal(5)), c[6].to_string()));
    }
    t
}
/// namnet i boken vid versen → personens rollnamn (oförändrat om tabellen inte säger annat)
pub fn person_i(t: &Personer, bok: &str, k: u32, v: u32, namn: &str) -> String {
    t.get(&(bok.to_string(), namn.to_string())).and_then(|l| l.iter().find(|(a, b, _)| *a <= (k, v) && (k, v) <= *b)).map(|x| x.2.clone()).unwrap_or_else(|| namn.to_string())
}
fn tabell() -> &'static Personer {
    static T: std::sync::OnceLock<Personer> = std::sync::OnceLock::new();
    T.get_or_init(|| personer_ur(&std::fs::read_to_string(PERSONER).unwrap_or_default()))
}
pub fn person(bok: &str, k: u32, v: u32, namn: &str) -> String { person_i(tabell(), bok, k, v, namn) }
/// namnen i versens text som persontabellen gör till en annan roll: (namnet, rollnamnet). Namnet räknas som ord
/// ("Johannes" men inte "Johannesbrevet"); ett längre namn som står i texten ("Johannes döparen") går före.
pub fn namn_i(bok: &str, k: u32, v: u32, text: &str) -> Vec<(String, String)> {
    static PER_BOK: std::sync::OnceLock<std::collections::HashMap<String, Vec<String>>> = std::sync::OnceLock::new();
    let per_bok = PER_BOK.get_or_init(|| { let mut m: std::collections::HashMap<String, Vec<String>> = Default::default(); for (b, n) in tabell().keys() { m.entry(b.clone()).or_default().push(n.clone()); } m });
    let ord: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut ut = vec![];
    for namn in per_bok.get(bok).into_iter().flatten() {
        let nw: Vec<&str> = namn.split_whitespace().collect();
        if !ord.windows(nw.len()).any(|w| w == nw.as_slice()) { continue; }
        let r = person(bok, k, v, namn);
        if r != *namn && !ut.iter().any(|(t, _): &(String, String)| t == namn) { ut.push((namn.clone(), r)); }
    }
    ut.sort();
    ut
}

/// rättelser ur bibeldatan (gen/bibeldata.rs): där de öppna källorna är säkra rättas seriens plan
pub const RATTELSER: &str = "lib/bibeldata_rattelser.tsv";
/// planens rättelser ur gen/plan_ratt.rs (samma format)
pub const PLAN_RATTELSER: &str = "lib/plan_rattelser.tsv";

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
            // beslut C (2026-12-16): bibeldatans säkra ort; "ort?" märker planens ort som osäker
            "ort" => { p.ort = c[4].to_string(); p.ort_regel = "bibeldatan"; }
            "ort?" => { if !p.ort.starts_with('?') && !p.ort.is_empty() { p.ort = format!("?{}", p.ort); } }
            _ => {}
        }
    }
}

/// takterna för ett avsnitt ur valfri bok
pub fn takter(bok: &str, fran: (u32, u32), till: (u32, u32)) -> Result<Vec<Takt>, String> {
    let reserv = crate::plats::ur_namn(crate::plats::bokplats::for_bok(bok));
    Ok(crate::regi::regional(bok, crate::regi::takter_ur_plan(bok, rader(bok, fran, till)?.into_iter(), true, reserv, &plan(bok))))
}
