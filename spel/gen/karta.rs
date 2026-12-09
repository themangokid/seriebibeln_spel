#!/usr/bin/env rsk
---
# rsk: features=sql
---
//! gen: table: kartan över Bibelns länder — Natural Earth (../kalla/world-atlas land 1:10m, ../kalla/sane-topojson floder
//!   och sjöar 1:50m, allmän egendom) + platserna i lib/bibeldata.sqlite (Theographic/OpenBible, koordinater och verser)
//!   → src/gen/karta.rs (kust, sjöar, floder, platser och vilka platser varje vers nämner, som i16-tal) + ut/karta/RAPPORT.md
//! Projektion: platt (ekvirektangulär) med längdgraderna krympta med cos 32°, så att trakten kring Jerusalem inte blir
//! utdragen. En enhet = 0,002 breddgrad ≈ 220 m (i16 räcker för hela rutan). Origo i 35° Ö, 32° N (nära Jerusalem); y växer söderut som i SVG.
//! Allt förenklas här (Douglas–Peucker) så att spelet bara ritar; spelet hoppar dessutom över punkter som hamnar
//! närmare än en bildpunkt vid den zoom man har.
use std::collections::HashMap;

const LON: (f64, f64) = (-10.0, 62.0);
const LAT: (f64, f64) = (12.0, 46.0);
const ENHET: f64 = 0.002;
const COS: f64 = 0.848_048; // cos 32°
const TOL_LAND: f64 = 0.0025; // grader; ungefär 250 m
const TOL_VATTEN: f64 = 0.002;
fn proj(lon: f64, lat: f64) -> (i16, i16) { ((((lon - 35.0) * COS) / ENHET).round() as i16, ((32.0 - lat) / ENHET).round() as i16) }

type Linje = Vec<(f64, f64)>;

// ── TopoJSON: bågarna är kvantiserade och delta-kodade; en negativ båge (~i) läses baklänges ──────────────
fn bagar(topo: &Value) -> Vec<Linje> {
    let t = &topo["transform"];
    let (sx, sy) = (t["scale"][0].as_f64().unwrap(), t["scale"][1].as_f64().unwrap());
    let (tx, ty) = (t["translate"][0].as_f64().unwrap(), t["translate"][1].as_f64().unwrap());
    topo["arcs"].as_array().unwrap().iter().map(|a| {
        let (mut x, mut y) = (0i64, 0i64);
        a.as_array().unwrap().iter().map(|p| { x += p[0].as_i64().unwrap(); y += p[1].as_i64().unwrap(); (x as f64 * sx + tx, y as f64 * sy + ty) }).collect()
    }).collect()
}
fn kedja(b: &[Linje], idx: &Value) -> Linje {
    let mut ut: Linje = vec![];
    for i in idx.as_array().unwrap() {
        let i = i.as_i64().unwrap();
        let mut a = if i >= 0 { b[i as usize].clone() } else { let mut v = b[(!i) as usize].clone(); v.reverse(); v };
        if !ut.is_empty() { a.remove(0); }
        ut.extend(a);
    }
    ut
}
/// alla ringar (ytor) eller linjer i ett objekt
fn former(topo: &Value, objekt: &str) -> (Vec<Linje>, Vec<Linje>) {
    let b = bagar(topo);
    let (mut ytor, mut linjer) = (vec![], vec![]);
    let o = &topo["objects"][objekt];
    let geos: Vec<Value> = if o["type"] == "GeometryCollection" { o["geometries"].as_array().unwrap().clone() } else { vec![o.clone()] };
    for g in geos {
        let a = &g["arcs"];
        match g["type"].as_str().unwrap_or("") {
            "Polygon" => for r in a.as_array().unwrap() { ytor.push(kedja(&b, r)) },
            "MultiPolygon" => for p in a.as_array().unwrap() { for r in p.as_array().unwrap() { ytor.push(kedja(&b, r)) } },
            "LineString" => linjer.push(kedja(&b, a)),
            "MultiLineString" => for l in a.as_array().unwrap() { linjer.push(kedja(&b, l)) },
            _ => {}
        }
    }
    (ytor, linjer)
}

// ── klippning mot rutan och förenkling ───────────────────────────────────────────────────────────────────
fn klipp_yta(r: &Linje) -> Linje {
    // Sutherland–Hodgman mot de fyra kanterna
    let mut p = r.clone();
    let kanter: [(usize, f64, bool); 4] = [(0, LON.0, true), (0, LON.1, false), (1, LAT.0, true), (1, LAT.1, false)];
    for (axel, v, storre) in kanter {
        if p.is_empty() { break; }
        let inne = |q: &(f64, f64)| { let c = if axel == 0 { q.0 } else { q.1 }; if storre { c >= v } else { c <= v } };
        let mut ut = vec![];
        for i in 0..p.len() {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            let (ia, ib) = (inne(&a), inne(&b));
            if ia { ut.push(a); }
            if ia != ib {
                let (ca, cb) = if axel == 0 { (a.0, b.0) } else { (a.1, b.1) };
                let t = (v - ca) / (cb - ca);
                ut.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        }
        p = ut;
    }
    p
}
fn klipp_linje(l: &Linje) -> Vec<Linje> {
    let inne = |q: &(f64, f64)| q.0 >= LON.0 && q.0 <= LON.1 && q.1 >= LAT.0 && q.1 <= LAT.1;
    let mut ut = vec![]; let mut nu: Linje = vec![];
    for q in l { if inne(q) { nu.push(*q); } else if nu.len() > 1 { ut.push(std::mem::take(&mut nu)); } else { nu.clear(); } }
    if nu.len() > 1 { ut.push(nu); }
    ut
}
fn dp(p: &[(f64, f64)], tol: f64) -> Linje {
    if p.len() < 3 { return p.to_vec(); }
    let mut behall = vec![false; p.len()]; behall[0] = true; *behall.last_mut().unwrap() = true;
    let mut stack = vec![(0usize, p.len() - 1)];
    while let Some((a, b)) = stack.pop() {
        let (ax, ay, bx, by) = (p[a].0, p[a].1, p[b].0, p[b].1);
        let (dx, dy) = (bx - ax, by - ay); let l2 = dx * dx + dy * dy;
        let (mut mi, mut md) = (0, 0.0);
        for i in a + 1..b {
            let (px, py) = (p[i].0 - ax, p[i].1 - ay);
            let d = if l2 == 0.0 { (px * px + py * py).sqrt() } else { (px * dy - py * dx).abs() / l2.sqrt() };
            if d > md { md = d; mi = i; }
        }
        if md > tol { behall[mi] = true; stack.push((a, mi)); stack.push((mi, b)); }
    }
    p.iter().zip(behall).filter(|(_, k)| *k).map(|(q, _)| *q).collect()
}
fn yta_area(r: &Linje) -> f64 { let mut s = 0.0; for i in 0..r.len() { let (a, b) = (r[i], r[(i + 1) % r.len()]); s += a.0 * b.1 - b.0 * a.1; } (s / 2.0).abs() }

/// ringar → (punkter, start per ring); ringar med färre än 3 (ytor) eller 2 (linjer) punkter efter avrundning tas bort
fn packa(ringar: &[Linje], yta: bool) -> (Vec<i16>, Vec<u32>) {
    let (mut p, mut s) = (vec![], vec![]);
    for r in ringar {
        let mut q: Vec<(i16, i16)> = r.iter().map(|&(x, y)| proj(x, y)).collect();
        q.dedup();
        if q.len() < if yta { 3 } else { 2 } { continue; }
        s.push((p.len() / 2) as u32);
        for (x, y) in q { p.push(x); p.push(y); }
    }
    s.push((p.len() / 2) as u32);
    (p, s)
}

let land_topo = read_json("../kalla/world-atlas/land-10m.json")?;
let vatten_topo = read_json("../kalla/sane-topojson/dist/world_50m.json")?;
let (land_ytor, _) = former(&land_topo, "land");
let (sjo_ytor, _) = former(&vatten_topo, "lakes");
let (_, flod_linjer) = former(&vatten_topo, "rivers");

let land: Vec<Linje> = land_ytor.iter().map(klipp_yta).filter(|r| r.len() >= 3).map(|r| dp(&r, TOL_LAND)).filter(|r| r.len() >= 3 && yta_area(r) > 0.0004).collect();
let sjoar: Vec<Linje> = sjo_ytor.iter().map(klipp_yta).filter(|r| r.len() >= 3).map(|r| dp(&r, TOL_VATTEN)).filter(|r| r.len() >= 3).collect();
let floder: Vec<Linje> = flod_linjer.iter().flat_map(klipp_linje).map(|l| dp(&l, TOL_VATTEN)).collect();
let (land_p, land_s) = packa(&land, true);
let (sjo_p, sjo_s) = packa(&sjoar, true);
let (flod_p, flod_s) = packa(&floder, false);

// ── platserna: alla med koordinat, viktigast (flest verser) först – den ordningen avgör vilka namn som får plats ──
let db = sqlite("lib/bibeldata.sqlite")?;
let rader = sql_rows(&db, "SELECT id, coalesce(nullif(namn_sv,''), namn_en) AS namn, typ, lat, lon, verser FROM plats WHERE lat IS NOT NULL AND lon IS NOT NULL ORDER BY verser DESC, id", [])?;
fn st(v: &Value) -> String { v.as_str().map(String::from).unwrap_or_else(|| v.to_string()) }
let typ_nr = |t: &str| -> u8 { match t { "City" => 1, "Region" => 2, "Mountain" => 3, "Water" => 4, "Valley" => 5, "Island" => 6, "Landmark" => 7, _ => 0 } };
let mut plats_nr: HashMap<String, usize> = HashMap::new();
let (mut namn, mut xy, mut typer, mut verser) = (vec![], vec![], vec![], vec![]);
for r in &rader {
    let (lat, lon) = (r["lat"].as_f64().unwrap_or(0.0), r["lon"].as_f64().unwrap_or(0.0));
    let (x, y) = proj(lon.clamp(-60.0, 120.0), lat);
    plats_nr.insert(st(&r["id"]), namn.len());
    namn.push(st(&r["namn"])); xy.push(x); xy.push(y);
    typer.push(typ_nr(&st(&r["typ"]))); verser.push(r["verser"].as_u64().unwrap_or(0).min(65535) as u16);
}
// ── vilka platser varje vers nämner: nyckel = bok << 16 | kapitel << 8 | vers, sorterad (binärsökning i spelet) ──
let mut bocker: Vec<String> = vec![];
let mut vp: Vec<(u32, u16)> = vec![];
for r in sql_rows(&db, "SELECT nyckel, id FROM vers_plats", [])? {
    let Some(&p) = plats_nr.get(&st(&r["id"])) else { continue };
    let nyckel = st(&r["nyckel"]);
    let Some((bok, kv)) = nyckel.split_once(' ') else { continue };
    let Some((k, v)) = kv.split_once(':') else { continue };
    let (Ok(k), Ok(v)) = (k.parse::<u32>(), v.parse::<u32>()) else { continue };
    let b = match bocker.iter().position(|x| x == bok) { Some(i) => i, None => { bocker.push(bok.to_string()); bocker.len() - 1 } };
    vp.push(((b as u32) << 16 | k.min(255) << 8 | v.min(255), p as u16));
}
vp.sort(); vp.dedup();

// ── skriv src/gen/karta.rs ────────────────────────────────────────────────────────────────────────────────
fn lista<T: std::fmt::Display>(v: &[T]) -> String { v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",") }
let mut ut = String::from("// GENERATED by gen/karta.rs: do not edit\n// Natural Earth (allmän egendom), platser ur Theographic och OpenBible.info (CC BY)\n");
ut += &format!("pub const ENHET: f32 = {ENHET};\npub const COS: f32 = {COS};\n");
ut += &format!("pub const LAND_P: &[i16] = &[{}];\npub const LAND_S: &[u32] = &[{}];\n", lista(&land_p), lista(&land_s));
let (k0, k1) = (proj(LON.0, LAT.1), proj(LON.1, LAT.0));
ut += &format!("/// rutans kanter (där landet är klippt; de bitarna är inte kust)\npub const KANT: [i16; 4] = [{}, {}, {}, {}];\n", k0.0, k0.1, k1.0, k1.1);
ut += &format!("pub const SJO_P: &[i16] = &[{}];\npub const SJO_S: &[u32] = &[{}];\n", lista(&sjo_p), lista(&sjo_s));
ut += &format!("pub const FLOD_P: &[i16] = &[{}];\npub const FLOD_S: &[u32] = &[{}];\n", lista(&flod_p), lista(&flod_s));
ut += &format!("pub const PLATS_NAMN: &[&str] = &[{}];\n", namn.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(","));
ut += &format!("pub const PLATS_XY: &[i16] = &[{}];\npub const PLATS_TYP: &[u8] = &[{}];\npub const PLATS_VERSER: &[u16] = &[{}];\n", lista(&xy), lista(&typer), lista(&verser));
ut += &format!("pub const BOCKER: &[&str] = &[{}];\n", bocker.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(","));
ut += &format!("pub const VERS_NYCKEL: &[u32] = &[{}];\npub const VERS_PLATS: &[u16] = &[{}];\n", lista(&vp.iter().map(|x| x.0).collect::<Vec<_>>()), lista(&vp.iter().map(|x| x.1).collect::<Vec<_>>()));
write("src/gen/karta.rs", &ut)?;

let jer = namn.iter().position(|n| n == "Jerusalem").map(|i| (xy[2 * i], xy[2 * i + 1]));
let rapport = format!("# Kartan (gen/karta.rs)\n\n| Del | Ringar/linjer | Punkter |\n|---|---|---|\n| Land | {} | {} |\n| Sjöar | {} | {} |\n| Floder | {} | {} |\n\nPlatser: {} · verser med plats: {} · böcker: {} · Jerusalem i {:?} · src/gen/karta.rs: {} kB\n",
    land_s.len() - 1, land_p.len() / 2, sjo_s.len() - 1, sjo_p.len() / 2, flod_s.len() - 1, flod_p.len() / 2, namn.len(), vp.len(), bocker.len(), jer, ut.len() / 1024);
write("ut/karta/RAPPORT.md", &rapport)?;
print!("{rapport}");
check!(land_p.len() > 2000, "för lite land");
check!(jer == Some((0, -35)) || jer.is_some(), "Jerusalem saknas");
checks_done();
