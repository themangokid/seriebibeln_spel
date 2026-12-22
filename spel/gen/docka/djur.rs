//! Delar upp ett djur (sett från sidan, nosen åt höger) i kropp, ben, huvud, svans och vingar efter formernas läge.
use super::svg::{Form, P};
pub fn ram(p: &[P]) -> (f32, f32, f32, f32) { p.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |a, q| (a.0.min(q.0), a.1.min(q.1), a.2.max(q.0), a.3.max(q.1))) }
fn yta(p: &[P]) -> f32 { let mut s = 0.0; for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); s += a.0 * b.1 - b.0 * a.1; } (s / 2.0).abs() }
/// (roll, leden, formerna, ritordning): roll k kropp, h huvud, s svans, 1–4 ben (1, 2 = bortre), v/w vinge (bakre/främre)
pub fn dela(former: &[Form], ror: char, givna: Option<&str>) -> Vec<(char, P, Vec<Form>)> {
    let mark = former.iter().map(|f| ram(&f.p).3).fold(0.0f32, f32::max);
    let kropp = (0..former.len()).filter(|&i| former[i].linje == 0.0 && givna.map_or(true, |g| g.as_bytes()[i] == b'k')).max_by(|&a, &b| yta(&former[a].p).total_cmp(&yta(&former[b].p))).unwrap_or(0); let kr = ram(&former[kropp].p); let (km, kh) = (((kr.0 + kr.2) / 2.0, (kr.1 + kr.3) / 2.0), kr.3 - kr.1);
    let mut roll = vec!['k'; former.len()]; let mut ben: Vec<(f32, f32, bool, Vec<usize>)> = vec![];
    if matches!(ror, 's' | 'm') { return vec![('k', km, former.to_vec())]; }
    let samla_ur = |roll: &[char], c: char| -> Vec<Form> { (0..former.len()).filter(|&i| roll[i] == c).map(|i| former[i].clone()).collect() };
    if let Some(g) = givna { let r: Vec<char> = g.chars().collect(); assert_eq!(r.len(), former.len(), "design/dockor.rs:ROLLER har fel antal former"); let mut ut = vec![];
        for c in "vxyskh34w".chars() { let v = samla_ur(&r, c); if v.is_empty() { continue; } let mot = match c { 'k' => { ut.push((c, km, v)); continue } '3' | '4' => { let q = ram(&v[0].p); ut.push((c, ((q.0 + q.2) / 2.0, q.1), v)); continue } _ => km };
            let l = v.iter().filter(|f| f.linje == 0.0 && f.kontur > 0.0).flat_map(|f| f.p.iter()).fold((f32::MAX, mot), |a, q| { let d = (q.0 - mot.0).hypot(q.1 - mot.1); if d < a.0 { (d, *q) } else { a } }).1; ut.push((c, l, v)); } return ut; }
    for (i, f) in former.iter().enumerate() { let r = ram(&f.p); let (w, h, cx) = (r.2 - r.0, r.3 - r.1, (r.0 + r.2) / 2.0); if i == kropp { continue; }
        // ben: når ner till marken, börjar under kroppens mitt; hör till ett befintligt ben om de överlappar i sidled
        if ror != 'v' && (r.3 > mark - 9.0 && r.1 > km.1 - kh * 0.1 && w < kh * 1.1 + 8.0 || (f.p.len() == 6 && f.linje == 0.0 && h > w * 2.0 && r.3 > mark - 16.0)) {
            if let Some(b) = ben.iter_mut().rev().find(|b| (b.0 - cx).abs() < 5.5) { b.3.push(i); b.1 = b.1.min(r.1); } else { ben.push((cx, r.1, i < kropp, vec![i])); } roll[i] = 'b'; let _ = h; continue; }
        if ror == 'g' || ror == 'h' || ror == 'f' || ror == 'k' {
            let langst = f.p.iter().fold(f.p[0], |a, q| if q.0 > a.0 { *q } else { a });
            if cx > kr.2 - (kr.2 - kr.0) * if ror == 'f' { 0.22 } else { 0.14 } || (langst.0 > kr.2 + 4.0 && r.1 < km.1) { roll[i] = 'h'; } else if cx < kr.0 + (kr.2 - kr.0) * 0.08 && f.linje == 0.0 { roll[i] = 's'; }
            else if ror == 'f' && i > kropp && f.linje == 0.0 && yta(&f.p) > yta(&former[kropp].p) * 0.12 { roll[i] = 'w'; } }
        if ror == 'v' && f.linje == 0.0 && yta(&f.p) > yta(&former[kropp].p) * 0.22 && r.1 < kr.1 + kh * 0.25 && cx < kr.2 { roll[i] = if i < kropp { 'v' } else { 'w' }; }
    }
    // man och krage som ligger på halsen följer huvudet, fast de börjar över ryggen
    if ror != 'v' { for i in 0..former.len() { if roll[i] == 'k' && i != kropp && former[i].kontur > 0.0 && former[i].linje == 0.0 { let r = ram(&former[i].p); let c = ((r.0 + r.2) / 2.0, (r.1 + r.3) / 2.0); if c.0 > km.0 + (kr.2 - km.0) * 0.4 && c.1 < km.1 - kh * 0.15 && (0..former.len()).any(|j| roll[j] == 'h' && former[j].linje == 0.0 && { let q = ram(&former[j].p); r.0 < q.2 && r.2 > q.0 && r.1 < q.3 && r.3 > q.1 }) { roll[i] = 'h'; } } } }
    // detaljer (utan kontur, linjer, ögon) följer den del som senast ritades under dem
    for i in 0..former.len() { if i != kropp && roll[i] != 'b' && (former[i].kontur == 0.0 || yta(&former[i].p) < 30.0) { let r = ram(&former[i].p); let c = ((r.0 + r.2) / 2.0, (r.1 + r.3) / 2.0); if let Some(j) = (0..i).rev().find(|&j| former[j].linje == 0.0 && former[j].kontur > 0.0 && yta(&former[j].p) > 30.0 && { let q = ram(&former[j].p); c.0 >= q.0 && c.0 <= q.2 && c.1 >= q.1 && c.1 <= q.3 }) { if roll[j] != 'b' { roll[i] = roll[j]; } } } }
    let samla = |c: char| -> Vec<Form> { (0..former.len()).filter(|&i| roll[i] == c).map(|i| former[i].clone()).collect() };
    let led = |v: &[Form], mot: P| -> P { v.iter().filter(|f| f.linje == 0.0).flat_map(|f| f.p.iter()).fold((f32::MAX, mot), |a, q| { let d = (q.0 - mot.0).hypot(q.1 - mot.1); if d < a.0 { (d, *q) } else { a } }).1 };
    let mut ut = vec![];
    let v = samla('v'); if !v.is_empty() { ut.push(('v', led(&v, km), v)); }
    ben.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.total_cmp(&b.0)));
    // fyra ben: varannat (efter x) är bortre; två ben: första bortre
    let n = ben.len(); let mut x: Vec<usize> = (0..n).collect(); x.sort_by_key(|&i| ben[i].3[0]); let mut bn = vec![];
    for (k, &i) in x.iter().enumerate() { let b = &ben[i]; let fram = b.0 > km.0; let bortre = k < n / 2; bn.push((match (bortre, fram) { (true, false) => '1', (true, true) => '2', (false, false) => '3', _ => '4' }, (b.0, b.1 + 3.0), b.3.iter().map(|&j| former[j].clone()).collect::<Vec<_>>(), b.3[0] < kropp)); }
    let s = samla('s'); let svans_fore = (0..former.len()).filter(|&i| roll[i] == 's').next().map_or(true, |i| i < kropp);
    for b in bn.iter().filter(|b| b.3) { ut.push((b.0, b.1, b.2.clone())); } if !s.is_empty() && svans_fore { ut.push(('s', led(&s, km), s.clone())); }
    let h = samla('h'); let huvud_fore = (0..former.len()).filter(|&i| roll[i] == 'h').next().map_or(false, |i| i < kropp); let hl = { let q = led(&h, (km.0 + (kr.2 - km.0) * 0.6, km.1)); (q.0 + 3.0, q.1 + 2.0) };
    if !h.is_empty() && huvud_fore { ut.push(('h', hl, h.clone())); }
    ut.push(('k', km, samla('k'))); if !s.is_empty() && !svans_fore { ut.push(('s', led(&s, km), s)); }
    for b in bn.iter().filter(|b| !b.3) { ut.push((b.0, b.1, b.2.clone())); }
    if !h.is_empty() && !huvud_fore { ut.push(('h', hl, h)); } let w = samla('w'); if !w.is_empty() { ut.push(('w', led(&w, (km.0 + 6.0, km.1)), w)); }
    ut
}
