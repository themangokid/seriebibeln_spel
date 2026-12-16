//! Probe: läget över tiden – bara FÖRSLAG (2026-12-16: "felet kommer av att du inte läser hela stycken eller kapitel …
//! skapa ett verktyg som håller koll på objekt över den tiden" + "bara använda detta för att ge förslag, för annars kan
//! saker komma in som ej sker"). Spelet ändras aldrig av det här programmet: ett förslag gör något först när användaren
//! har bekräftat det.
//!
//! Läser varje bok i ordning, vers för vers, med spelets egen delning (las::takter) och håller ett läge per person:
//! fri, i fängelse (sedan vers X), död (sedan vers X) – ur berättarens ord, aldrig ur repliker. Jämför sedan med vem
//! regissören ställer i bild (regi::scenens_roller) och föreslår:
//!   i_fangelse – i bild fast texten har satt personen i fängelse (Mark 1:14)
//!   dod        – i bild fast personen har dött
//!   bara_namnd – i bild fast personen bara nämns i en replik eller ett skriftcitat, och planen inte har den
//! Scener med en möjlig tillbakablick ("hade nämligen", "hade låtit") märks – där kan den döde vara på plats.
//! Ut: ut/lage/FORSLAG.md, ut/lage/forslag.tsv (status Förslag), en rad. Ingen verstext.
//!   cargo run --profile snabb --example lage [BOK]
use spel::regi::{eget_alias, genom_namn, Roll, RollSlag, Takt, H, ROLLER};
use std::collections::{BTreeMap, HashMap};

/// läget, med kvittot (versen) och vilka personer namnet var i den versen (ut/lage/vers_personer.tsv, gen/vers_personer.rs):
/// två personer med samma namn (Joas i 2 Kung 12:20 och 13:1) skiljs åt när bibeldatan vet vem som avses
#[derive(Clone, Debug, PartialEq)]
enum Lage { Fangslad(String, Vec<String>), Dod(String, Vec<String>) }

/// titlar, folk och länder är ingen enskild person – deras läge följs aldrig ("Kungen" dör i ett kapitel och är en annan i nästa)
const ALLMANNA: &[&str] = &["Folket", "Mannen", "Kvinnan", "Kungen", "Drottningen", "Prästen", "Profeten", "Israel", "Juda", "Egypten", "Efraim", "Edom", "Moab", "Assur", "Babel", "Aram", "Kungens tjänare", "Tjänaren", "Ängeln", "Officeren", "Soldaterna", "Vakten", "Domaren"];
fn ord(t: &str) -> Vec<String> { t.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect() }
/// personerna som nämns i en sats, med plats (ordindex) – samma alias som regissören, genom versens namnlista
fn namnda(o: &[String], namn: &[(String, String)]) -> Vec<(usize, Roll)> {
    let mut ut = vec![];
    for (ri, r) in ROLLER.iter().enumerate() {
        if !matches!(r.slag, RollSlag::Person) || !spel::utseende::har_kropp(r.besk) || ALLMANNA.contains(&r.namn) { continue; }
        for a in r.alias.iter().filter(|a| eget_alias(r, a) && !matches!(**a, "herren" | "herre" | "jesu")) {
            let aw: Vec<&str> = a.split_whitespace().collect();
            if let Some(i) = o.windows(aw.len()).position(|w| w.iter().zip(&aw).all(|(x, y)| x == y)) { ut.push((i, genom_namn(Roll(ri as u16), namn))); break; }
        }
    }
    ut.sort_by_key(|x| x.0);
    ut
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").expect("verser.tsv");
    let mut bocker: Vec<String> = vec![];
    for l in verser.lines() { let b = l.split('\t').next().unwrap_or(""); if !b.is_empty() && !bocker.iter().any(|x| x == b) { bocker.push(b.to_string()); } }
    let fangelse_in = ["satt", "sattes", "satte", "kastade", "kastades", "kastat", "satts", "låg", "hölls", "fängslade", "fängslades", "fängslad", "fängslat", "sitter", "spärrades", "spärrade", "kasta", "sätta", "satts"];
    let dodsord = ["dog", "avled", "dödades", "halshöggs", "stenades", "dödad", "dött"];
    let doda = ["halshögg", "dödade", "stenade", "dräpte", "halshugga", "döda", "stena"];
    let start = std::time::Instant::now();
    let mut identitet: HashMap<(String, u32, u32, String), Vec<String>> = HashMap::new();
    for l in std::fs::read_to_string("ut/lage/vers_personer.tsv").unwrap_or_default().lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if c.len() == 5 { identitet.entry((c[0].into(), c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0), c[3].into())).or_default().push(c[4].into()); }
    }
    // bara berättande böcker: Jeremia går inte i tidsordning, poesi och lag har ingen handling att följa (design/textslag.rs)
    let textslag = std::fs::read_to_string("../design/textslag.rs").unwrap_or_default();
    // berättelse, evangelier och lagböckerna (5 Mos 34: Mose dör) har en handling i tidsordning; profetia, poesi, vishet, brev och syn följs inte
    let berattande = |b: &str| ["Berattelse", "Evangelium", "Lag"].iter().any(|s| textslag.contains(&format!("(\"{b}\", {s})")));
    let mut forslag: Vec<(String, String, String, String, String)> = vec![]; // (bok, scen, roll, slag, kvitto)
    let mut per_slag: BTreeMap<&str, usize> = BTreeMap::new();
    for bok in &bocker {
        if let Some(v) = a.first() { if v != bok { continue; } }
        if !berattande(bok) { continue; }
        let Ok(takter) = spel::las::takter(bok, (0, 0), (u32::MAX, u32::MAX)) else { continue };
        let plan = spel::las::plan(bok);
        let mut lage: HashMap<Roll, Lage> = HashMap::new();
        let starter: Vec<usize> = (0..takter.len()).filter(|&k| k == 0 || matches!(takter[k].handlingar.first(), Some(H::Plats(_)))).collect();
        for (si, &k) in starter.iter().enumerate() {
            let slut = starter.get(si + 1).copied().unwrap_or(takter.len());
            let scen: &[Takt] = &takter[k..slut];
            let i_bild: Vec<Roll> = spel::regi::scenens_roller(&takter, k).into_iter().filter(|r| matches!(r.info().slag, RollSlag::Person) && spel::utseende::har_kropp(r.info().besk)).collect();
            let ref_ = format!("{} {}:{}–{}:{}", bok, scen[0].kap, scen[0].vers, scen[scen.len() - 1].kap, scen[scen.len() - 1].vers);
            let berattelse: String = scen.iter().flat_map(|t| t.delar.iter().filter(|d| !d.tal).map(|d| d.text.to_lowercase())).collect::<Vec<_>>().join(" ");
            // en tillbakablick förklarar något som redan hänt: "hade nämligen", "hade låtit", "för Herodes hade själv …" (Mark 6:17)
            let tillbaka = berattelse.contains("hade nämligen") || berattelse.contains("hade låtit") || berattelse.contains("hade själv") || berattelse.split(|c| c == '.' || c == ';').any(|s| { let s = s.trim_start(); s.starts_with("för ") && s.contains(" hade ") });
            // scenen utspelar sig i fängelset enligt planen (Josef i 1 Mos 40) – inte bara för att ordet står i texten (Mark 1:14)
            let i_fangelset = scen.iter().any(|t| plan.get(&(t.kap, t.vers)).map(|p| { let s = p.plats.to_lowercase(); s.contains("fang") || s.contains("fäng") || s.contains("vaktgard") }).unwrap_or(false));
            // läget i början av scenen (det som hänt i tidigare verser) – jämförs med vem som står i bild
            let fore = lage.clone();
            // händelser i scenen, i ordning; en händelse i pluskvamperfekt ("hade blivit satt") gäller redan i sin vers
            let mut redan: HashMap<Roll, Lage> = HashMap::new();
            let mut senast: Option<Roll> = None;
            for t in scen {
                for d in t.delar.iter().filter(|d| !d.tal) {
                    for sats in d.text.split(|c| c == '.' || c == ';' || c == '!' || c == '?') {
                        let o = ord(sats);
                        if o.is_empty() { continue; }
                        let n = namnda(&o, &t.namn);
                        if let Some((_, r)) = n.last() { senast = Some(*r); }
                        let kvitto = format!("{bok} {}:{}", t.kap, t.vers);
                        let vem = |r: &Roll| identitet.get(&(bok.clone(), t.kap, t.vers, r.info().namn.to_string())).cloned().unwrap_or_default();
                        let hade = o.iter().any(|w| w == "hade");
                        if let Some(fi) = o.iter().position(|w| w.starts_with("fängelse")) {
                            // "hämtade honom ur fängelsehålan" (1 Mos 41:14): ut – också när personen bara är "honom" och nämnts nyss
                            let ut = o.iter().any(|w| w == "ur" || w == "släpptes" || w == "släppte" || w == "frigiven" || w == "befriade") || (fi > 0 && o[fi - 1] == "från");
                            if ut && n.is_empty() { if let Some(r) = senast { lage.remove(&r); } }
                            if ut { for (_, r) in &n { lage.remove(r); } }
                            else if o[..fi].iter().any(|w| fangelse_in.contains(&w.as_str())) || o[fi.saturating_sub(3)..fi].iter().any(|w| w == "i") {
                                // den som sätts i fängelse: namnet närmast före fängelseverbet (och de som är bundna till det med "och"),
                                // utom den som låter göra det. "När Jesus hörde att Johannes hade blivit satt i fängelse": bara Johannes.
                                let vi = o[..fi].iter().rposition(|w| fangelse_in.contains(&w.as_str())).unwrap_or(fi);
                                // "satte honom i fängelse" (2 Krön 16:10): den som sätts är "honom", inte namnet före (Asa)
                                let objekt = matches!(o.get(vi + 1).map(|s| s.as_str()), Some("honom" | "henne" | "dem"));
                                let fore: Vec<&(usize, Roll)> = n.iter().filter(|(i, _)| *i < vi && vi - *i <= 5).collect();
                                let mut valda: Vec<(usize, Roll)> = vec![];
                                if let Some(&&(i0, r0)) = fore.last() { valda.push((i0, r0)); let mut j = fore.len() - 1; while j > 0 && o.get(fore[j].0.saturating_sub(1)).map(|s| s == "och").unwrap_or(false) { j -= 1; valda.push(*fore[j]); } }
                                if objekt { valda.clear(); }
                                for (i, r) in valda.iter().chain(n.iter().filter(|(i, _)| *i > vi && *i < fi)) {
                                    // "Herodes hade själv sänt … och låtit gripa": den som låter göra det; "Johannes hade blivit satt" är den som sätts
                                    if o[i + 1..(i + 4).min(fi)].iter().any(|w| matches!(w.as_str(), "lät" | "låtit" | "befallde" | "skickade" | "sände" | "sänt")) { continue; }
                                    lage.insert(*r, Lage::Fangslad(kvitto.clone(), vem(r)));
                                    if hade { redan.insert(*r, Lage::Fangslad(kvitto.clone(), vem(r))); }
                                }
                            }
                        }
                        if let Some(di) = o.iter().position(|w| dodsord.contains(&w.as_str())) {
                            // "Pilatus blev förvånad över att han … hade dött": ett pronomen emellan – verbet hör till det, inte till namnet
                            // kungalängder ("Saul dog, och Baal-Hanan blev kung i hans ställe", 1 Mos 36:38): en annan Saul – räknas inte
                            let langd = o.windows(3).any(|w| w[0] == "i" && w[1] == "hans" && w[2] == "ställe");
                            if let Some((i, r)) = n.iter().filter(|(i, _)| *i < di && di - *i <= 3 && !langd).last() { if !o[i + 1..di].iter().any(|w| matches!(w.as_str(), "han" | "hon" | "de" | "den" | "det" | "som")) { lage.insert(*r, Lage::Dod(kvitto.clone(), vem(r))); if hade { redan.insert(*r, Lage::Dod(kvitto.clone(), vem(r))); } } }
                        }
                        if let Some(di) = o.iter().position(|w| doda.contains(&w.as_str())) {
                            // "dödade Abner": namnet direkt efter verbet; "stenade honom … som HERREN hade befallt Mose" dödar inte Mose
                            // bara med ett pronomen som subjekt före verbet ("han dödade Jakob"): "Så dödade Joab … Abner" har omvänd ordföljd
                            // … eller "lät halshugga Johannes" (Matt 14:10)
                            // grundformerna ("döda" är också "de döda", Apg 4:2) bara efter "lät"
                            let grundform = matches!(o[di].as_str(), "döda" | "stena" | "halshugga");
                            let subjekt = di > 0 && if grundform { o[di - 1] == "lät" } else { matches!(o[di - 1].as_str(), "han" | "hon" | "de" | "lät") };
                            if let Some((_, r)) = n.iter().find(|(i, _)| subjekt && *i > di && *i <= di + 2) { lage.insert(*r, Lage::Dod(kvitto.clone(), vem(r))); if hade { redan.insert(*r, Lage::Dod(kvitto.clone(), vem(r))); } }
                        }
                    }
                }
            }
            // förslagen
            for r in &i_bild {
                let l = fore.get(r).cloned().or_else(|| redan.get(r).cloned());
                // en annan person med samma namn: bibeldatan vet vem som avses i scenen, och det är inte den i läget
                let i_scen: Vec<String> = scen.iter().flat_map(|t| identitet.get(&(bok.clone(), t.kap, t.vers, r.info().namn.to_string())).cloned().unwrap_or_default()).collect();
                let annan = |ids: &Vec<String>| !ids.is_empty() && !i_scen.is_empty() && !i_scen.iter().any(|x| ids.contains(x));
                let l = match l { Some(Lage::Fangslad(_, ref ids)) | Some(Lage::Dod(_, ref ids)) if annan(ids) => None, x => x };
                let namn = r.info().namn.to_string();
                match l {
                    // en scen i fängelset (Josef i 1 Mos 40, Jeremia på vaktgården): där är den fängslade på plats
                    Some(Lage::Fangslad(..)) if i_fangelset => {}
                    Some(Lage::Fangslad(kv, _)) => { let s = if tillbaka { "i_fangelse (tillbakablick?)" } else { "i_fangelse" }; forslag.push((bok.clone(), ref_.clone(), namn.clone(), s.into(), kv)); }
                    Some(Lage::Dod(kv, _)) => { let s = if tillbaka { "dod (tillbakablick?)" } else { "dod" }; forslag.push((bok.clone(), ref_.clone(), namn.clone(), s.into(), kv)); }
                    None => {}
                }
                // bara nämnd: aldrig talare, inte i planen, inte nämnd i berättelsen utanför ett skriftcitat
                let talar = scen.iter().any(|t| t.delar.iter().any(|d| d.tal && d.vem == namn));
                let i_plan = scen.iter().any(|t| plan.get(&(t.kap, t.vers)).map(|p| p.figurer.iter().any(|f| *f == namn)).unwrap_or(false));
                let i_berattelse = scen.iter().any(|t| t.delar.iter().filter(|d| !d.tal).any(|d| {
                    d.text.split(|c| c == '.' || c == ';' || c == ':').filter(|s| { let s = s.to_lowercase(); !(s.contains("skrivet") || s.contains("har sagt") || s.contains("sagt genom")) })
                        .any(|s| namnda(&ord(s), &t.namn).iter().any(|(_, x)| x == r))
                }));
                let i_tal = scen.iter().any(|t| t.delar.iter().filter(|d| d.tal).any(|d| namnda(&ord(&d.text), &t.namn).iter().any(|(_, x)| x == r)));
                // allmänna rollord ("en man" i Mark 5:2 är mannen på plats) föreslås aldrig
                if matches!(namn.as_str(), "Folket" | "Mannen" | "Kvinnan") { continue; }
                if !talar && !i_plan && !i_berattelse && i_tal { forslag.push((bok.clone(), ref_.clone(), namn.clone(), "bara_namnd".into(), "nämns bara i repliker eller citat".into())); }
            }
        }
    }
    for f in &forslag { *per_slag.entry(f.3.split(' ').next().unwrap_or("")).or_default() += 1; }
    std::fs::create_dir_all("ut/lage").unwrap();
    let mut tsv = String::from("bok\tscen\troll\tförslag\tkvitto\tstatus\n");
    for (b, s, r, sl, kv) in &forslag { tsv.push_str(&format!("{b}\t{s}\t{r}\t{sl}\t{kv}\tFörslag\n")); }
    std::fs::write("ut/lage/forslag.tsv", &tsv).unwrap();
    let mut md = format!("# Läget över tiden – förslag\n\nGENERATED by examples/lage.rs. **Bara förslag:** spelet ändras inte förrän ett förslag är bekräftat. Ingen verstext.\n\n| förslag | antal |\n|---|---|\n");
    for (s, n) in &per_slag { md.push_str(&format!("| {s} | {n} |\n")); }
    md.push_str("\n## Alla förslag\n\n| scen | roll | förslag | kvitto |\n|---|---|---|---|\n");
    for (_, s, r, sl, kv) in &forslag { md.push_str(&format!("| {s} | {r} | {sl} | {kv} |\n")); }
    std::fs::write("ut/lage/FORSLAG.md", &md).unwrap();
    println!("läget: {} förslag på {:.1} s ({}) → ut/lage/FORSLAG.md, ut/lage/forslag.tsv", forslag.len(), start.elapsed().as_secs_f64(), per_slag.iter().map(|(s, n)| format!("{s} {n}")).collect::<Vec<_>>().join(" · "));
}
