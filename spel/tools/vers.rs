#!/usr/bin/env rsk
---
# rsk: features=sql
---
//! Uppslag i bibeldatan (lib/bibeldata.sqlite, byggd av gen/bibeldata.rs), offline, millisekunder.
//! rsk tools/vers.rs BOK K:V[-K:V]        t.ex. rsk tools/vers.rs ACT 12:6-12:16
//! rsk tools/vers.rs namn TEXT            personer och platser vars svenska eller engelska namn innehåller TEXT
let t = std::time::Instant::now();
let a = args();
let db = rusqlite::Connection::open_with_flags("lib/bibeldata.sqlite", rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
if a.first().map(|s| s.as_str()) == Some("namn") {
    let q = format!("%{}%", a.get(1).cloned().unwrap_or_default());
    for (tab, typ) in [("person", "kon"), ("plats", "typ")] {
        let mut s = db.prepare(&format!("SELECT id, namn_sv, namn_en, {typ}, verser FROM {tab} WHERE namn_sv LIKE ?1 OR namn_en LIKE ?1 ORDER BY verser DESC LIMIT 25"))?;
        let rader = s.query_map([&q], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, i64>(4)?)))?;
        for r in rader { let r = r?; println!("{tab:6} {:28} {:16} {:20} {:10} {} verser", r.0, r.1, r.2, r.3, r.4); }
    }
} else {
    let (Some(bok), Some(spann)) = (a.first(), a.get(1)) else { die!("rsk tools/vers.rs BOK K:V[-K:V]  |  rsk tools/vers.rs namn TEXT") };
    let del = |s: &str| -> (i64, i64) { let mut p = s.split(':'); (p.next().and_then(|x| x.parse().ok()).unwrap_or(0), p.next().and_then(|x| x.parse().ok()).unwrap_or(0)) };
    let (fran, till) = spann.split_once('-').map(|(x, y)| (del(x), del(y))).unwrap_or((del(spann), del(spann)));
    let mut s = db.prepare("SELECT nyckel, kap, vers, handelse FROM vers WHERE bok = ?1 AND (kap * 1000 + vers) BETWEEN ?2 AND ?3 ORDER BY kap, vers")?;
    let verser: Vec<(String, i64, i64, String)> = s.query_map(rusqlite::params![bok.to_uppercase(), fran.0 * 1000 + fran.1, till.0 * 1000 + till.1], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<std::result::Result<_, _>>()?;
    let lista = |sql: &str, k: &str| -> Result<String> { let mut s = db.prepare(sql)?; let v: Vec<String> = s.query_map([k], |r| r.get::<_, String>(0))?.collect::<std::result::Result<_, _>>()?; Ok(v.join(", ")) };
    for (k, kap, v, hand) in &verser {
        println!("{kap}:{v}  {}", if hand.is_empty() { String::new() } else { format!("[{hand}]") });
        let rader = [
            ("personer", lista("SELECT COALESCE(NULLIF(p.namn_sv, ''), p.namn_en) || ' (' || p.id || ')' FROM vers_person v JOIN person p ON p.id = v.id WHERE v.nyckel = ?1", k)?),
            ("platser", lista("SELECT COALESCE(NULLIF(p.namn_sv, ''), p.namn_en) || ' (' || p.typ || ')' FROM vers_plats v JOIN plats p ON p.id = v.id WHERE v.nyckel = ?1", k)?),
            ("grupper", lista("SELECT grupp FROM vers_grupp WHERE nyckel = ?1", k)?),
            ("talar", lista("SELECT namn || ' (' || kalla || ')' FROM talare WHERE nyckel = ?1", k)?),
            ("planen", lista("SELECT 'ort: ' || ort || ' · figurer: ' || figurer || ' · talare: ' || talare FROM plan WHERE nyckel = ?1", k)?),
            ("⚠", lista("SELECT typ || ': ' || a || ' / ' || b FROM konflikt WHERE nyckel = ?1", k)?),
        ];
        for (n, v) in rader { if !v.is_empty() { println!("   {n}: {v}"); } }
    }
}
eprintln!("({:.0} ms)", t.elapsed().as_secs_f64() * 1000.0);
