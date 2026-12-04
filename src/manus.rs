//! Tolkar manus (svensk text) till sidor/rutor/enheter. Ingen regex => liten wasm.
use crate::begrepp::{former, kand, sprak::*, ur};
use crate::palett::fargord;
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Mods {
    pub kvinna: Option<bool>, pub barn: bool, pub gammal: bool, pub hatt: Option<&'static str>, pub ogon: Option<&'static str>,
    pub har: Option<&'static str>, pub troja: Option<&'static str>, pub byxa: Option<&'static str>,
    pub langt_har: Option<bool>, pub kjol: Option<bool>, pub glasogon: Option<bool>, pub skagg: Option<bool>,
    /// biblisk klädsel: tunika (färg), mantel (färg), huvudduk/slöja (färg)
    pub biblisk: bool, pub tunika: Option<&'static str>, pub mantel: Option<&'static str>, pub duk: Option<&'static str>, pub utan_duk: bool,
}
#[derive(Clone, Debug)]
pub enum FigurDef { Figur { namn: String, mods: Mods }, Sak { besk: String } }

#[derive(Clone, Debug, Default)]
pub struct Enhet {
    pub id: usize, pub namn: String, pub nyckel: String, pub rad: usize,
    pub antal: u32, pub skala: f32, pub farg: Option<&'static str>, pub pose: Option<&'static str>, pub uttryck: Option<&'static str>,
    pub djup: i8, pub vand: i8, pub luft: bool, pub sida: Option<char>, pub ordning: Option<usize>,
    pub rel: Option<(&'static str, usize)>, pub titta: Option<usize>,
    /// besatt av en oren ande: mörkt skuggsken bakom figuren
    pub besatt: bool,
    /// förlängning för förlängbara former (1 = normal)
    pub langd: f32,
    /// Some => figur (människa): (frö för utseende, mods)
    pub figur: Option<(String, Mods)>,
    /// fras att slå upp (för saker)
    pub fras: String,
}
#[derive(Clone, Debug)] pub struct Replik { pub vem: usize, pub text: String, pub typ: &'static str }
#[derive(Clone, Debug)] pub struct Textruta { pub text: String, pub nere: bool, pub talare: Option<String> }
#[derive(Clone, Debug)] pub struct Pil { pub fran: usize, pub till: usize, pub etikett: String, pub typ: &'static str }
#[derive(Clone, Debug)] pub struct Effekt { pub typ: String, pub vid: usize }
#[derive(Clone, Debug)] pub struct Ljud { pub text: String, pub vid: Option<usize> }

#[derive(Clone, Debug, Default)]
pub struct Ruta {
    pub rad: usize, pub miljo: Option<&'static str>, pub tid: &'static str, pub bred: bool, pub vader: Option<&'static str>, pub arstid: Option<&'static str>,
    /// bildutsnitt: total, helbild, halvbild, närbild
    pub bild: Option<&'static str>,
    /// kameravinkel (hog, lag, axel, detalj) och bildeffekter (siluett, sned, fokus)
    pub vinkel: Option<&'static str>, pub bildeffekter: Vec<&'static str>,
    /// ortens identitet ("Kapernaum" eller en anonym scen): samma ort = samma bakgrund
    pub ort: Option<String>,
    /// rutans storlek på sidan: helsida, halvsida, hog (lodrät, två rutor bredvid), liten (tre i rad)
    pub storlek: Option<&'static str>,
    pub enheter: Vec<Enhet>, pub repliker: Vec<Replik>, pub texter: Vec<Textruta>, pub pilar: Vec<Pil>, pub effekter: Vec<Effekt>, pub ljud: Vec<Ljud>,
}
#[derive(Clone, Debug, Default)]
pub struct Sida { pub rutor: Vec<Ruta>, pub manuell: bool }
#[derive(Clone, Debug, Default)]
pub struct Dokument { pub titel: String, pub stil: String, pub arstid: &'static str, pub vader: &'static str, pub utan_sa: bool, pub biblisk: bool, pub per_sida: usize, pub figurer: BTreeMap<String, FigurDef>, pub sidor: Vec<Sida>, pub varningar: Vec<String> }

// ---------- små strängverktyg ----------
fn lc(s: &str) -> String { s.to_lowercase() }
/// "nyckel: värde" (skiftlägesokänsligt) -> värde
fn nyckel<'a>(rad: &'a str, nycklar: &[&str]) -> Option<&'a str> {
    let l = lc(rad);
    for k in nycklar {
        if let Some(rest) = l.strip_prefix(k) {
            let rest_t = rest.trim_start();
            if let Some(v) = rest_t.strip_prefix(':') { let off = rad.len() - v.len(); return Some(rad[off..].trim()); }
        }
    }
    None
}
fn utan_citat(s: &str) -> String { s.trim().trim_matches(|c| c == '"' || c == '“' || c == '”' || c == '\'').trim().to_string() }
/// Delar på kommatecken / " och " utanför parenteser
fn dela_lista(s: &str, pilar: bool) -> Vec<String> {
    let mut ut = Vec::new(); let mut nu = String::new(); let mut djup = 0;
    let t: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < t.len() {
        let c = t[i];
        if c == '(' { djup += 1 } else if c == ')' { djup -= 1 }
        let rest: String = t[i..].iter().take(5).collect();
        if djup == 0 && (c == ',' || (pilar && (c == '→' || rest.starts_with("->")))) {
            ut.push(std::mem::take(&mut nu)); i += if c == '-' { 2 } else { 1 }; continue;
        }
        if djup == 0 && rest.to_lowercase() == " och " { ut.push(std::mem::take(&mut nu)); i += 5; continue; }
        nu.push(c); i += 1;
    }
    ut.push(nu);
    ut.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}
/// Hittar " ord " som helt ord; returnerar (före, efter)
fn dela_ord<'a>(rad: &'a str, ord: &str) -> Option<(&'a str, &'a str)> {
    let l = lc(rad);
    let pat = format!(" {ord} ");
    let i = l.find(&pat)?;
    Some((rad[..i].trim(), rad[i + pat.len()..].trim()))
}
fn statiskt(s: &str) -> &'static str { Box::leak(s.to_string().into_boxed_str()) }

pub fn figur_mods(t: &str) -> Mods {
    let t = lc(t);
    let mut m = Mods::default();
    let har = |o: &[&str]| o.iter().any(|x| t.contains(x));
    if har(&["kvinna", "flicka", "tjej", "mamma", "mormor", "farmor", "drottning", "prinsessa", "häxa", "gumma", "dam"]) { m.kvinna = Some(true); }
    if t == "man" || har(&["pojke", "kille", "pappa", "morfar", "farfar", "kung", "prins ", "gubbe"]) || t.starts_with("man,") || t.starts_with("man ") { m.kvinna = Some(false); }
    if har(&["barn", "pojke", "flicka"]) { m.barn = true; }
    // ögonfärg: "blå ögon", "gröna ögon" …
    for (o, f) in [("blå ögon", "bla"), ("gröna ögon", "gron_mork"), ("bruna ögon", "brun"), ("grå ögon", "gra"), ("mörka ögon", "mork")] { if t.contains(o) { m.ogon = Some(f); } }
    if har(&["gubbe", "gumma", "mormor", "morfar", "farmor", "farfar"]) { m.gammal = true; }
    if har(&["kung", "drottning", "prinsessa", "prins"]) { m.hatt = Some("krona"); }
    if har(&["polis"]) { m.hatt = Some("keps"); m.troja = Some("bla_mork"); }
    let ord: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).collect();
    for w in ord.windows(2) {
        if let Some(f) = fargord(w[0]) {
            match w[1] { "hår" => m.har = Some(f), "tröja" | "skjorta" | "klänning" | "jacka" => m.troja = Some(f), "byxor" | "kjol" | "jeans" => m.byxa = Some(f),
                "tunika" | "dräkt" | "kåpa" => { m.tunika = Some(f); m.biblisk = true } "mantel" | "manteln" => { m.mantel = Some(f); m.biblisk = true } "huvudduk" | "slöja" | "turban" => { m.duk = Some(f); m.biblisk = true } _ => {} }
        }
    }
    if t.contains("långt hår") { m.langt_har = Some(true); }
    if t.contains("kort hår") || t.contains("flint") { m.langt_har = Some(false); }
    if har(&["kjol", "klänning"]) { m.kjol = Some(true); }
    if har(&["glasögon"]) { m.glasogon = Some(true); }
    if har(&["skägg"]) { m.skagg = Some(true); }
    if har(&["tunika", "mantel", "huvudduk", "slöja", "turban", "dräkt"]) { m.biblisk = true; }
    if har(&["barhuvad", "utan huvudduk"]) { m.utan_duk = true; }
    if har(&["keps"]) { m.hatt = Some("keps"); } else if har(&["hatt"]) && m.hatt.is_none() { m.hatt = Some("hatt"); }
    m
}
fn ar_figurord(t: &str) -> bool { former(&lc(t)).iter().any(|f| crate::begrepp::ORDLISTA[0].sv.contains(&f.as_str())) }

// ---------- enhetsbeskrivning ----------
fn enhet_spec(txt: &str, figurer: &mut BTreeMap<String, FigurDef>) -> Enhet {
    let mut e = Enhet { antal: 1, skala: 1.0, langd: 1.0, ..Default::default() };
    let mut mods: Vec<String> = Vec::new();
    let mut t = String::new(); let mut i_par = false; let mut par = String::new();
    for c in txt.chars() {
        match c { '(' => { i_par = true; par.clear(); } ')' => { i_par = false; mods.extend(par.split(',').map(|s| lc(s.trim()))); } _ if i_par => par.push(c), _ => t.push(c) }
    }
    let mut t = format!(" {} ", t.trim());
    let fras = |t: &mut String, f: &str| -> bool {
        let l = lc(t); let p = format!(" {f} ");
        if let Some(i) = l.find(&p) { t.replace_range(i..i + p.len(), " "); true } else { false }
    };
    let m_har = |m: &Vec<String>, s: &str| m.iter().any(|x| x == s);
    if fras(&mut t, "i bakgrunden") || fras(&mut t, "långt bort") || m_har(&mods, "i bakgrunden") { e.djup = -1; }
    if fras(&mut t, "i förgrunden") || fras(&mut t, "nära") || m_har(&mods, "i förgrunden") { e.djup = 1; }
    if fras(&mut t, "i luften") || fras(&mut t, "på himlen") || fras(&mut t, "i himlen") || fras(&mut t, "i skyn") { e.luft = true; }
    if fras(&mut t, "till vänster") || m_har(&mods, "till vänster") { e.sida = Some('v'); }
    if fras(&mut t, "till höger") || m_har(&mods, "till höger") { e.sida = Some('h'); }
    if fras(&mut t, "i mitten") { e.sida = Some('m'); }
    if fras(&mut t, "vänd vänster") || fras(&mut t, "vänd åt vänster") || m_har(&mods, "vänd vänster") { e.vand = -1; }
    if fras(&mut t, "vänd höger") || fras(&mut t, "vänd åt höger") || m_har(&mods, "vänd höger") { e.vand = 1; }
    if fras(&mut t, "armarna upp") || m_har(&mods, "armarna upp") { e.pose = Some("armar_upp"); }
    // ett definierat figurnamn går före tal-, färg- och poseord ("Några", "Rut", "Svart" kan vara namn)
    let ar_namn = matches!(figurer.get(&lc(t.trim())), Some(FigurDef::Figur { .. }));
    let ord: Vec<String> = t.split_whitespace().map(|s| s.to_string()).collect();
    let mut rest: Vec<String> = Vec::new();
    for (i, w0) in ord.iter().chain(mods.iter()).enumerate() {
        let w = lc(w0);
        let fran_mods = i >= ord.len();
        if ar_namn && !fran_mods { rest.push(w0.clone()); continue; }
        if let Ok(n) = w.parse::<u32>() { e.antal = n; }
        else if let (Some(n), true) = (TAL.iter().find(|(a, _)| *a == w).map(|x| x.1), rest.is_empty() && !fran_mods) { e.antal = n; }
        else if let Some(s) = STORLEK.iter().find(|(a, _)| *a == w) { e.skala *= s.1; }
        else if let Some(l) = LANGD.iter().find(|(a, _)| *a == w) { e.langd *= l.1; }
        else if let Some(l) = w.strip_prefix("längd").map(|x| x.trim()).and_then(|x| x.replace(',', ".").parse::<f32>().ok()) { e.langd = l.max(0.3); }
        else if let Some(f) = fargord(&w) { if !fran_mods || true { e.farg = Some(f); } }
        else if let Some(p) = ur(POSER, &w) { e.pose = Some(p); }
        else if let Some(u) = ur(UTTRYCK, &w) { e.uttryck = Some(u); }
        else if w == "vänd" { e.vand = -1; }
        else if !fran_mods { rest.push(w0.clone()); }
    }
    // "guld", "silver" … ensamma: substantivet, inte en färg
    if rest.is_empty() && e.farg.is_some() && !ord.is_empty() { if let Some(sista) = ord.iter().rev().find(|w| fargord(&lc(w)).is_some()) { rest.push(sista.clone()); e.farg = None; } }
    let namn = rest.join(" ");
    let nyck = lc(&namn);
    e.namn = namn.clone();
    if let Some(def) = figurer.get(&nyck) {
        e.nyckel = nyck.clone();
        match def { FigurDef::Figur { namn, mods } => e.figur = Some((namn.clone(), mods.clone())), FigurDef::Sak { besk } => e.fras = besk.clone() }
        return e;
    }
    let stor_bokstav = namn.chars().next().map(|c| c.is_uppercase()).unwrap_or(false);
    if stor_bokstav && !kand(&nyck) {
        figurer.insert(nyck.clone(), FigurDef::Figur { namn: namn.clone(), mods: Mods::default() });
        e.nyckel = nyck; e.figur = Some((namn, Mods::default()));
        return e;
    }
    // böj till grundform för nyckeln ("äpplen" -> "äpple") så att referenser hittar varandra
    e.nyckel = crate::begrepp::grundform(&nyck).unwrap_or(nyck.clone());
    e.fras = nyck.clone();
    if ar_figurord(&nyck) { e.figur = Some((format!("{nyck}#"), figur_mods(&nyck))); }
    e
}

pub fn tolka(text: &str) -> Dokument {
    let mut doc = Dokument { stil: "serie".into(), per_sida: 4, arstid: "sommar", vader: "klart", ..Default::default() };
    let mut ruta: Option<Ruta> = None;
    let mut sida: Option<Sida> = None;

    fn spar(doc: &mut Dokument, sida: &mut Option<Sida>, ruta: &mut Option<Ruta>) {
        if let Some(r) = ruta.take() {
            // rutor med mycket text tar mer plats: berättarröst och repliker ska få rum ovanför huvudena
            let plats = |r: &Ruta| match r.storlek { Some("halvsida") => 2.5, Some("hog") => 2.0, Some("liten") => 0.67, _ => textlast(r, 1) };
            if r.storlek == Some("helsida") {
                if let Some(s) = sida.take() { if !s.rutor.is_empty() { doc.sidor.push(s); } }
                doc.sidor.push(Sida { rutor: vec![r], manuell: true });
                return;
            }
            let fullt = sida.as_ref().map(|s| !s.manuell && s.rutor.iter().map(plats).sum::<f32>() + plats(&r) > doc.per_sida as f32 + 0.01).unwrap_or(true);
            if fullt {
                if let Some(s) = sida.take() { if !s.rutor.is_empty() { doc.sidor.push(s); } }
                *sida = Some(Sida::default());
            }
            sida.as_mut().unwrap().rutor.push(r);
        }
    }
    fn ny_ruta(spec: &str, rad: usize) -> Ruta {
        let mut r = Ruta { rad, tid: "dag", ..Default::default() };
        for w in spec.split(|c: char| c == ',' || c.is_whitespace()).filter(|x| !x.is_empty()) {
            let w = lc(w);
            // miljöns id ("oken", "sjo", "aker" …) gäller också, inte bara svenska ord
            let id = MILJOORD.iter().find(|(_, id)| *id == w.as_str()).map(|x| x.1);
            if let Some(m) = ur(MILJOORD, &w).or(id) { r.miljo = Some(m) } else if let Some(t) = ur(TIDORD, &w) { r.tid = t } else if let Some(v) = ur(VADERORD, &w) { r.vader = Some(v) } else if let Some(a) = ur(ARSTIDORD, &w) { r.arstid = Some(a) } else if w == "bred" || w == "hel" { r.bred = true } else if w == "helsida" || w == "splash" { r.storlek = Some("helsida") } else if w == "halvsida" { r.storlek = Some("halvsida") } else if w == "hög" || w == "lodrät" { r.storlek = Some("hog") } else if w == "liten" { r.storlek = Some("liten") } else if let Some(b) = ur(BILDORD, &w) { r.bild = Some(b) } else if let Some(v) = ur(VINKELORD, &w) { r.vinkel = Some(v) } else if let Some(x) = ur(BILDEFFEKTORD, &w) { r.bildeffekter.push(x) }
        }
        r
    }
    // hitta/skapa enhet
    fn referens(r: &mut Ruta, txt: &str, figurer: &mut BTreeMap<String, FigurDef>, rad: usize, ny: bool) -> usize {
        let spec = enhet_spec(txt, figurer);
        if !ny {
            if let Some(hit) = r.enheter.iter_mut().find(|e| e.nyckel == spec.nyckel || lc(&e.namn) == lc(&spec.namn)) {
                if spec.pose.is_some() { hit.pose = spec.pose }
                if spec.uttryck.is_some() { hit.uttryck = spec.uttryck }
                if spec.vand != 0 { hit.vand = spec.vand }
                if spec.farg.is_some() { hit.farg = spec.farg }
                if spec.skala != 1.0 { hit.skala = spec.skala }
                if spec.djup != 0 { hit.djup = spec.djup }
                if spec.antal != 1 { hit.antal = spec.antal }
                if spec.luft { hit.luft = true }
                if spec.langd != 1.0 { hit.langd = spec.langd }
                return hit.id;
            }
        }
        let id = r.enheter.len();
        r.enheter.push(Enhet { id, rad, ..spec });
        id
    }

    for (nr, rå) in text.lines().enumerate() {
        let radnr = nr + 1;
        let mut rad = rå.trim().to_string();
        if rad.starts_with('#') { continue; }
        if let Some(i) = rad.find(" # ") { rad.truncate(i); }
        let rad = rad.trim_start_matches(|c| c == '-' || c == '•' || c == '*').trim().to_string();
        if rad.is_empty() { continue; }
        let l = lc(&rad);
        if let Some(v) = nyckel(&rad, &["titel"]) { doc.titel = v.into(); continue; }
        if let Some(v) = nyckel(&rad, &["stil"]) { doc.stil = lc(v); continue; }
        if let Some(v) = nyckel(&rad, &["rutor per sida"]) { doc.per_sida = v.parse().unwrap_or(4).clamp(1, 9); continue; }
        if let Some(v) = nyckel(&rad, &["licens"]) { doc.utan_sa = lc(v).contains("utan"); continue; }
        if let Some(v) = nyckel(&rad, &["epok", "tid och plats"]) { doc.biblisk = lc(v).contains("bibl") || lc(v).contains("antik"); continue; }
        // årstid/väder: före första rutan = standard för hela serien, annars bara rutan
        if let Some(v) = nyckel(&rad, &["årstid", "väder"]) {
            let w = lc(v);
            match (ruta.as_mut(), ur(ARSTIDORD, &w), ur(VADERORD, &w)) {
                (Some(r), Some(a), _) => r.arstid = Some(a), (Some(r), _, Some(v)) => r.vader = Some(v),
                (None, Some(a), _) => doc.arstid = a, (None, _, Some(v)) => doc.vader = v,
                _ => doc.varningar.push(format!("rad {radnr}: okänt väder/årstid \"{v}\"")),
            }
            continue;
        }
        if let Some(v) = nyckel(&rad, &["figur", "karaktär"]) {
            let (namn, besk) = if let Some((a, b)) = v.split_once('=') { (a, b) } else if let Some((a, b)) = dela_ord(v, "är en").or(dela_ord(v, "är ett")) { (a, b) } else { (v, "") };
            let (namn, besk) = (namn.trim(), besk.trim());
            let huvud = besk.split(',').next().unwrap_or("").trim();
            let figurlik = ar_figurord(huvud) || ["hår", "tröja", "glasögon", "skägg", "kjol"].iter().any(|x| besk.contains(x));
            doc.figurer.insert(lc(namn), if figurlik { FigurDef::Figur { namn: namn.into(), mods: figur_mods(besk) } } else { FigurDef::Sak { besk: lc(huvud) } });
            continue;
        }
        if l == "sida" || l.starts_with("ny sida") || l.starts_with("sida ") || (l.starts_with("===") && l.contains("sida")) {
            spar(&mut doc, &mut sida, &mut ruta);
            if let Some(s) = sida.take() { if !s.rutor.is_empty() { doc.sidor.push(s); } }
            sida = Some(Sida { manuell: true, ..Default::default() });
            continue;
        }
        // nytt kapitel: ny sida, men rutorna flödar vidare automatiskt (rutor per sida)
        if l == "nytt kapitel" || l == "kapitel" {
            spar(&mut doc, &mut sida, &mut ruta);
            if let Some(s) = sida.take() { if !s.rutor.is_empty() { doc.sidor.push(s); } }
            sida = Some(Sida::default());
            continue;
        }
        let ruta_start = ["ruta", "bild", "panel"].iter().find_map(|k| l.strip_prefix(k).filter(|r| r.is_empty() || r.starts_with([' ', ':']) || r.starts_with(|c: char| c.is_ascii_digit())).map(|_| k.len()));
        if let Some(n) = ruta_start {
            spar(&mut doc, &mut sida, &mut ruta);
            let spec = rad[n..].trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ' || c == ':');
            ruta = Some(ny_ruta(spec, radnr));
            continue;
        }
        let r = ruta.get_or_insert_with(|| ny_ruta("", radnr));
        let figurer = &mut doc.figurer;
        if let Some(v) = nyckel(&rad, &["plats", "miljö"]) { let n = ny_ruta(v, radnr); if n.miljo.is_some() { r.miljo = n.miljo } r.tid = n.tid; if n.vader.is_some() { r.vader = n.vader } if n.arstid.is_some() { r.arstid = n.arstid } continue; }
        if let Some(v) = nyckel(&rad, &["text nere", "textruta nere"]) { r.texter.push(Textruta { text: utan_citat(v), nere: true, talare: None }); continue; }
        if let Some(v) = nyckel(&rad, &["text", "berättare", "textruta"]) { r.texter.push(Textruta { text: utan_citat(v), nere: false, talare: None }); continue; }
        // "text (Jesus): …" = berättande text som någon säger (t.ex. en liknelse) – talaren visas som etikett
        if l.starts_with("text (") { if let (Some(a), Some(b)) = (rad.find('('), rad.find("):")) { r.texter.push(Textruta { text: utan_citat(&rad[b + 2..]), nere: false, talare: Some(rad[a + 1..b].trim().to_string()) }); continue; } }
        // pilar
        let pil_v = nyckel(&rad, &["pil", "rörelse"]);
        if pil_v.is_some() || rad.contains("->") || rad.contains('→') {
            let v = pil_v.unwrap_or(&rad);
            let (huvud, etikett) = match v.rfind(':') { Some(i) if i > v.find("->").or(v.find('→')).unwrap_or(0) => (&v[..i], v[i + 1..].trim()), _ => (v, "") };
            let delar = dela_lista(&huvud.replace('→', "->").replace(',', " "), true);
            if delar.len() >= 2 {
                let ids: Vec<usize> = delar.iter().map(|d| referens(r, d, figurer, radnr, false)).collect();
                for w in ids.windows(2) { r.pilar.push(Pil { fran: w[0], till: w[1], etikett: etikett.into(), typ: if l.starts_with("rörelse") { "rorelse" } else { "pil" } }); }
                continue;
            }
        }
        if let Some(v) = nyckel(&rad, &["effekt"]) {
            if let Some((typ, vid)) = ["vid", "på", "runt", "över"].iter().find_map(|p| dela_ord(v, p)) {
                let id = referens(r, vid, figurer, radnr, false); r.effekter.push(Effekt { typ: lc(typ), vid: id });
            } else { doc.varningar.push(format!("rad {radnr}: effekt utan \"vid …\"")); }
            continue;
        }
        if let Some(v) = nyckel(&rad, &["ljud"]) {
            match ["vid", "på"].iter().find_map(|p| dela_ord(v, p)) {
                Some((t, vid)) => { let id = referens(r, vid, figurer, radnr, false); r.ljud.push(Ljud { text: utan_citat(t), vid: Some(id) }) }
                None => r.ljud.push(Ljud { text: utan_citat(v), vid: None }),
            }
            continue;
        }
        if let Some(v) = nyckel(&rad, &["ort"]) { if let Some(rr) = ruta.as_mut() { rr.ort = Some(v.trim().to_string()); } continue; }
        if let Some(v) = nyckel(&rad, &["handling"]) {
            let vl = lc(v);
            for h in crate::handlingar::HANDLINGAR {
                let Some((fras, pos)) = h.fraser.iter().find_map(|f| vl.find(&format!(" {f}")).map(|p| (*f, p))) else { continue };
                let a_txt = v[..pos].trim();
                let b_txt = v[pos + 1 + fras.len()..].trim();
                let a = referens(r, a_txt, figurer, radnr, false);
                let b = if b_txt.is_empty() { None } else { Some(referens(r, b_txt, figurer, radnr, false)) };
                if h.klass == "besatt" { r.enheter[a].besatt = true; break; }
                if let Some(b) = b {
                    if a != b {
                        r.enheter[a].titta = Some(b);
                        if h.klass != "tala" && h.klass != "folja" && h.klass != "fly" && h.klass != "jaga" { r.enheter[b].titta = Some(a); }
                        if !h.ordning.is_empty() && r.enheter[b].rel.is_none() { r.enheter[b].rel = Some((h.ordning, a)); }
                        if h.vand_b != 0 { r.enheter[b].vand = h.vand_b; }
                        if !h.pose_b.is_empty() { r.enheter[b].pose = Some(h.pose_b); }
                    }
                }
                if h.vand_a != 0 { r.enheter[a].vand = h.vand_a; }
                if !h.pose_a.is_empty() { r.enheter[a].pose = Some(h.pose_a); }
                if h.klass == "tala" && r.enheter[a].pose.is_none() { r.enheter[a].pose = Some("tala"); }
                break;
            }
            continue;
        }
        if let Some(v) = nyckel(&rad, &["från vänster", "vänster till höger", "rad", "i ordning"]) {
            let start = r.enheter.iter().filter(|e| e.ordning.is_some()).count();
            for (i, d) in dela_lista(v, true).iter().enumerate() {
                let mut id = referens(r, d, figurer, radnr, false);
                let namngiven = r.enheter[id].figur.as_ref().map(|f| !f.0.ends_with('#')).unwrap_or(false);
                if r.enheter[id].ordning.is_some() && !namngiven { id = referens(r, d, figurer, radnr, true); }
                r.enheter[id].ordning = Some(start + i);
            }
            continue;
        }
        // repliker med verb: "Eva säger: …"
        let mut klar = false;
        for (verb, typ) in REPLIKVERB {
            if let Some(i) = l.find(&format!(" {verb}")) {
                let vem = &rad[..i];
                let efter = rad[i + verb.len() + 1..].trim_start();
                if vem.split_whitespace().count() <= 4 && !vem.contains('"') && (efter.starts_with(':') || efter.starts_with('"') || efter.starts_with('“')) {
                    let id = referens(r, vem, figurer, radnr, false);
                    r.repliker.push(Replik { vem: id, text: utan_citat(efter.trim_start_matches(':')), typ });
                    klar = true; break;
                }
            }
        }
        if klar { continue; }
        // "Eva: …" / "Eva (glad): …"
        if let Some(i) = rad.find(':') {
            let vem = &rad[..i];
            if vem.chars().count() <= 40 && !vem.contains('"') && !rad[i + 1..].trim().is_empty() {
                let text = utan_citat(&rad[i + 1..]);
                let skrik = text.ends_with('!') && text.chars().any(|c| c.is_alphabetic()) && text == text.to_uppercase();
                let id = referens(r, vem, figurer, radnr, false);
                r.repliker.push(Replik { vem: id, text, typ: if skrik { "skrik" } else { "tal" } });
                continue;
            }
        }
        // rörelse: "Eva kastar äpple till papperskorg", "Kalle springer mot buss"
        let mut klar = false;
        for (verb, pose) in RORELSEVERB {
            let Some((subj, rest)) = dela_ord(&rad, verb) else { continue };
            let Some((sak, mal, _)) = ["mot", "till", "på", "åt"].iter().find_map(|p| {
                if let Some(m) = lc(rest).strip_prefix(&format!("{p} ")) { return Some(("", &rest[rest.len() - m.len()..], *p)); }
                dela_ord(rest, p).map(|(a, b)| (a, b, *p))
            }) else { continue };
            if subj.is_empty() { continue; }
            let e = referens(r, subj, figurer, radnr, false);
            if r.enheter[e].pose.is_none() { r.enheter[e].pose = Some(pose); }
            let m = referens(r, mal, figurer, radnr, false);
            if !sak.trim().is_empty() {
                let s = referens(r, sak, figurer, radnr, false);
                r.pilar.push(Pil { fran: s, till: m, etikett: String::new(), typ: "kast" });
                if r.enheter[s].rel.is_none() { r.enheter[s].rel = Some(("haller", e)); }
            } else {
                r.pilar.push(Pil { fran: e, till: m, etikett: String::new(), typ: "rorelse" });
            }
            r.enheter[e].titta = Some(m);
            klar = true; break;
        }
        if klar { continue; }
        for verb in ["pekar", "tittar", "ser", "ler", "skrattar", "vinkar"] {
            let Some((subj, rest)) = dela_ord(&rad, verb) else { continue };
            let Some(mal) = ["på ", "mot ", "åt ", "till "].iter().find_map(|p| lc(rest).strip_prefix(p).map(|m| rest[rest.len() - m.len()..].to_string())) else { continue };
            let e = referens(r, subj, figurer, radnr, false);
            match verb { "pekar" => r.enheter[e].pose = Some("peka"), "vinkar" => r.enheter[e].pose = Some("vinka"), "ler" | "skrattar" => r.enheter[e].uttryck = Some("glad"), _ => {} }
            let m = referens(r, &mal, figurer, radnr, false);
            r.enheter[e].titta = Some(m);
            klar = true; break;
        }
        if klar { continue; }
        // relationer
        for (rel, kod) in RELATIONER {
            let Some((subj, mal)) = dela_ord(&rad, rel) else { continue };
            if ["bakgrunden", "förgrunden", "luften", "himlen", "mitten", "skyn"].contains(&lc(mal).as_str()) { continue; }
            let subj = ["sitter", "står", "ligger", "hänger", "är", "finns"].iter().fold(subj.to_string(), |s, v| s.strip_suffix(&format!(" {v}")).map(|x| x.to_string()).unwrap_or(s));
            if subj.is_empty() { continue; }
            let mut m = referens(r, mal, figurer, radnr, false);
            // "Eva håller äpple" när det redan finns 3 äpplen i trädet => ett eget äpple i handen
            if *kod == "haller" && r.enheter[m].antal > 1 && !mal.trim().starts_with(|c: char| c.is_ascii_digit()) { m = referens(r, mal, figurer, radnr, true); r.enheter[m].antal = 1; r.enheter[m].rel = None; }
            let s = referens(r, &subj, figurer, radnr, false);
            if *kod == "haller" { r.enheter[m].rel = Some(("haller", s)); if r.enheter[s].pose.is_none() { r.enheter[s].pose = Some("halla"); } }
            else {
                r.enheter[s].rel = Some((statiskt(kod), m));
                // en person på en sittplats (bänk, pall, stol, tron) sitter; på en säng eller bår ligger hen
                let plats = r.enheter[m].nyckel.to_lowercase();
                if *kod == "pa" && r.enheter[s].figur.is_some() && r.enheter[s].pose.is_none() {
                    if ["bänk", "stenbänk", "pall", "stol", "tron"].iter().any(|p| plats.starts_with(p)) { r.enheter[s].pose = Some("sitta"); }
                    else if ["säng", "bår", "bädd", "liggbädd"].iter().any(|p| plats.starts_with(p)) { r.enheter[s].pose = Some("ligga"); }
                }
            }
            klar = true; break;
        }
        if klar { continue; }
        for d in dela_lista(&rad, false) {
            let d = d.replace(" är ", " ");
            referens(r, &d, figurer, radnr, false);
        }
    }
    spar(&mut doc, &mut sida, &mut ruta);
    if let Some(s) = sida.take() { if !s.rutor.is_empty() { doc.sidor.push(s); } }
    doc
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grundfall() {
        let d = tolka("titel: T\nfigur: Eva = kvinna, rött hår\nruta: äng, kväll\nfrån vänster: Eva, buske, gran, svamp, gran\norm i gran\n3 äpplen i gran\nEva (glad, pekar)\nEva: Hej!\npil: Eva -> buske : går\nEva kastar äpple till buske\neffekt: hjärtan vid Eva");
        let r = &d.sidor[0].rutor[0];
        assert_eq!(r.miljo, Some("ang")); assert_eq!(r.tid, "kvall");
        let namn: Vec<&str> = r.enheter.iter().map(|e| e.namn.as_str()).collect();
        assert_eq!(&namn[..5], &["Eva", "buske", "gran", "svamp", "gran"], "{namn:?}");
        let eva = &r.enheter[0];
        assert_eq!((eva.pose, eva.uttryck), (Some("peka"), Some("glad")));
        assert_eq!(r.repliker[0].text, "Hej!");
        assert_eq!(r.pilar[0].etikett, "går");
        assert_eq!(r.pilar[1].typ, "kast");
        assert!(r.enheter.iter().any(|e| e.nyckel == "äpple" && e.antal == 3), "{:?}", r.enheter.iter().map(|e| (&e.nyckel, e.antal, e.rel)).collect::<Vec<_>>());
        assert_eq!(r.effekter[0].typ, "hjärtan");
    }
}

/// Hur mycket plats en ruta behöver för sin text, som vikt (1 = vanlig ruta, upp till 2,2).
/// Uppskattning: antal tecken i berättartext och repliker, och hur många rutor som delar raden.
pub fn textlast(r: &Ruta, per_rad: usize) -> f32 {
    let tecken: usize = r.texter.iter().map(|t| t.text.chars().count()).sum::<usize>() + r.repliker.iter().map(|p| p.text.chars().count() * 3 / 2).sum::<usize>();
    (1.0 + (tecken as f32 * per_rad.max(1) as f32 - 150.0) / 260.0).clamp(1.0, 2.2)
}
