#!/usr/bin/env rsk
---
# rsk: features=sql
---
//! Uppslag i föremålsregistret (ut/foremal/foremal.sqlite, byggt av gen/foremal.rs), offline, millisekunder.
//!   rsk tools/foremal.rs MRK 6:38-44   → föremålen per vers: antal, berättare/replik, visningssätt, regel, status
//!   rsk tools/foremal.rs MRK 6         → hela kapitlet
//!   rsk tools/foremal.rs ord korg      → var ordet står, hur många gånger, per bok och visningssätt
//! Visar ord och ställen, aldrig verstext.
let db = sqlite("ut/foremal/foremal.sqlite").context("kör först: rsk gen/foremal.rs")?;
let a = args();
if a.first().map(|s| s == "ord").unwrap_or(false) {
    let o = a.get(1).cloned().unwrap_or_default().to_lowercase();
    let g: String = sql_one(&db, "SELECT coalesce((SELECT grund FROM grund WHERE grund = ?1), (SELECT grund FROM grund WHERE ','||former||',' LIKE '%,'||?1||',%' LIMIT 1), ?1)", [o.clone()])?;
    print_records(&sql_rows(&db, "SELECT grund, klass, kalla, status, antal, former FROM grund WHERE grund = ?1", [g.clone()])?);
    print_records(&sql_rows(&db, "SELECT bok, visning, del, count(*) omn, group_concat(kap||':'||vers, ' ') stallen FROM (SELECT rowid r, * FROM omnamnande WHERE grund = ?1 ORDER BY rowid) GROUP BY bok, visning, del ORDER BY min(r)", [g])?);
} else {
    let bok = a.first().cloned().unwrap_or("MRK".into()).to_uppercase();
    let st = a.get(1).cloned().unwrap_or("1".into());
    let (fr, till) = st.split_once('-').map(|(x, y)| (x.to_string(), y.to_string())).unwrap_or((st.clone(), st.clone()));
    let kv = |s: &str, slut: bool| -> (i64, i64) { match s.split_once(':') { Some((k, v)) => (k.parse().unwrap_or(1), v.parse().unwrap_or(1)), None => (s.parse().unwrap_or(1), if slut { 999 } else { 1 }) } };
    let (k1, v1) = kv(&fr, false);
    let (mut k2, mut v2) = kv(&till, true);
    if !till.contains(':') && fr.contains(':') && st.contains('-') { k2 = k1; v2 = till.parse().unwrap_or(999); }
    let rader = sql_rows(&db, "SELECT kap||':'||vers stalle, grund, form, coalesce(antal,'') antal, del, visning, regel, status FROM omnamnande WHERE bok = ?1 AND kap*1000+vers BETWEEN ?2 AND ?3 ORDER BY rowid", rusqlite::params![bok, k1 * 1000 + v1, k2 * 1000 + v2])?;
    if rader.is_empty() { println!("inga föremål i {bok} {st}"); } else { print_records(&rader); }
}
