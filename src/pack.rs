//! Binärt bibliotekspaket (ingen JSON): skrivs av gen/bibliotek.rs, läses utan kopiering.
//! Layout: "SVK2" | set | ikoner (meta) | sökindex (sorterat) | blob med alla SVG-kroppar.

pub const MAGI: &[u8; 4] = b"SVK2";

#[derive(Clone, Debug)]
pub struct Set { pub id: String, pub kort: String, pub prio: i8, pub mono: bool, pub licens: String }

/// En ikon i paketet. `kropp` är färdig SVG-markup i ett rutnät 0..w × 0..h.
#[derive(Clone, Copy, Debug)]
pub struct Ikon {
    pub namn: &'static str,
    pub sv: &'static str,
    pub set: u8,
    pub w: u16,
    pub h: u16,
    pub kropp: &'static str,
    pub id: u32,
}

pub struct Bibliotek {
    pub set: Vec<Set>,
    pub ikoner: Vec<Ikon>,
    /// (sökord, postings-bytes: n × [u32 index, u8 vikt]) sorterat på sökord
    pub index: Vec<(&'static str, &'static [u8])>,
}

impl Bibliotek {
    pub fn prio(&self, ik: &Ikon) -> i8 { self.set[ik.set as usize].prio }
    pub fn mono(&self, ik: &Ikon) -> bool { self.set[ik.set as usize].mono }
    pub fn kort(&self, ik: &Ikon) -> &str { &self.set[ik.set as usize].kort }
    pub fn nyckel(&self, ik: &Ikon) -> String { format!("{}:{}", self.kort(ik), ik.namn) }
    /// Unikt SVG-id för symbolen
    pub fn sym_id(&self, ik: &Ikon) -> String { format!("i{}", ik.id) }
    pub fn postings(&self, ord: &str) -> impl Iterator<Item = (u32, u8)> + '_ {
        let p: &[u8] = match self.index.binary_search_by(|(t, _)| (*t).cmp(ord)) { Ok(i) => self.index[i].1, Err(_) => &[] };
        p.chunks_exact(5).map(|c| (u32::from_le_bytes([c[0], c[1], c[2], c[3]]), c[4]))
    }
    pub fn har_ord(&self, ord: &str) -> bool { self.index.binary_search_by(|(t, _)| (*t).cmp(ord)).is_ok() }
    pub fn hitta(&self, kort: &str, namn: &str) -> Option<&Ikon> {
        self.ikoner.iter().find(|i| i.namn == namn && self.kort(i) == kort)
    }
    pub fn licenser(&self, anvanda: &[u8]) -> Vec<String> {
        let mut v: Vec<u8> = anvanda.to_vec(); v.sort(); v.dedup();
        v.iter().map(|s| { let s = &self.set[*s as usize]; format!("{} ({})", s.id, s.licens) }).collect()
    }
}

// ---------- läsning ----------
struct L { d: &'static [u8], p: usize }
impl L {
    fn u8(&mut self) -> u8 { let v = self.d[self.p]; self.p += 1; v }
    fn u16(&mut self) -> u16 { let v = u16::from_le_bytes([self.d[self.p], self.d[self.p + 1]]); self.p += 2; v }
    fn u32(&mut self) -> u32 { let b = &self.d[self.p..self.p + 4]; self.p += 4; u32::from_le_bytes([b[0], b[1], b[2], b[3]]) }
    fn bytes(&mut self, n: usize) -> &'static [u8] { let b = &self.d[self.p..self.p + n]; self.p += n; b }
    fn str(&mut self) -> &'static str { let n = self.u16() as usize; std::str::from_utf8(self.bytes(n)).unwrap_or("") }
}

pub fn las(data: &'static [u8]) -> Result<Bibliotek, String> {
    if data.len() < 8 || &data[..4] != MAGI { return Err("inte ett SVK2-paket".into()); }
    let mut l = L { d: data, p: 4 };
    let ns = l.u32() as usize;
    let mut set = Vec::with_capacity(ns);
    for _ in 0..ns {
        let id = l.str().to_string(); let kort = l.str().to_string(); let prio = l.u8() as i8; let mono = l.u8() == 1; let licens = l.str().to_string();
        set.push(Set { id, kort, prio, mono, licens });
    }
    let ni = l.u32() as usize;
    let mut meta = Vec::with_capacity(ni);
    for _ in 0..ni {
        let namn = l.str(); let sv = l.str(); let s = l.u8(); let w = l.u16(); let h = l.u16(); let off = l.u32(); let len = l.u32();
        meta.push((namn, sv, s, w, h, off, len));
    }
    let nt = l.u32() as usize;
    let mut index = Vec::with_capacity(nt);
    for _ in 0..nt { let t = l.str(); let n = l.u32() as usize; index.push((t, l.bytes(n * 5))); }
    let bl = l.u32() as usize;
    let blob = l.bytes(bl);
    let ikoner = meta.into_iter().enumerate().map(|(i, (namn, sv, s, w, h, off, len))| Ikon {
        namn, sv, set: s, w, h, id: i as u32,
        kropp: std::str::from_utf8(&blob[off as usize..(off + len) as usize]).unwrap_or(""),
    }).collect();
    Ok(Bibliotek { set, ikoner, index })
}

// ---------- skrivning (används av generatorerna) ----------
pub struct NyIkon { pub namn: String, pub sv: String, pub set: u8, pub w: u16, pub h: u16, pub kropp: String, pub ord: Vec<(String, u8)> }

pub fn skriv(set: &[Set], ikoner: &[NyIkon]) -> Vec<u8> {
    let mut o = Vec::new();
    let s = |o: &mut Vec<u8>, t: &str| { let b = t.as_bytes(); let n = b.len().min(u16::MAX as usize); o.extend((n as u16).to_le_bytes()); o.extend(&b[..n]); };
    o.extend(MAGI);
    o.extend((set.len() as u32).to_le_bytes());
    for x in set { s(&mut o, &x.id); s(&mut o, &x.kort); o.push(x.prio as u8); o.push(x.mono as u8); s(&mut o, &x.licens); }
    o.extend((ikoner.len() as u32).to_le_bytes());
    let mut off = 0u32;
    for i in ikoner {
        s(&mut o, &i.namn); s(&mut o, &i.sv); o.push(i.set); o.extend(i.w.to_le_bytes()); o.extend(i.h.to_le_bytes());
        o.extend(off.to_le_bytes()); o.extend((i.kropp.len() as u32).to_le_bytes()); off += i.kropp.len() as u32;
    }
    let mut idx: std::collections::BTreeMap<&str, Vec<(u32, u8)>> = Default::default();
    for (n, i) in ikoner.iter().enumerate() { for (t, w) in &i.ord { idx.entry(t.as_str()).or_default().push((n as u32, *w)); } }
    o.extend((idx.len() as u32).to_le_bytes());
    for (t, p) in idx { s(&mut o, t); o.extend((p.len() as u32).to_le_bytes()); for (n, w) in p { o.extend(n.to_le_bytes()); o.push(w); } }
    let blob: usize = ikoner.iter().map(|i| i.kropp.len()).sum();
    o.extend((blob as u32).to_le_bytes());
    for i in ikoner { o.extend(i.kropp.as_bytes()); }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rundtur() {
        let set = vec![Set { id: "x".into(), kort: "x".into(), prio: 1, mono: true, licens: "MIT".into() }];
        let ik = vec![NyIkon { namn: "orm".into(), sv: "orm".into(), set: 0, w: 10, h: 20, kropp: "<path d=\"M0 0h1\"/>".into(), ord: vec![("orm".into(), 9), ("snake".into(), 6)] }];
        let b = las(Box::leak(skriv(&set, &ik).into_boxed_slice())).unwrap();
        assert_eq!(b.ikoner[0].kropp, "<path d=\"M0 0h1\"/>");
        assert_eq!(b.postings("snake").collect::<Vec<_>>(), vec![(0, 6)]);
        assert!(!b.har_ord("katt"));
    }
}

impl Bibliotek {
    /// Lägger till ett andra paket (t.ex. egna importerade SVG:er). Egna set får sina id efter de befintliga.
    pub fn sammanfoga(mut self, b: Bibliotek) -> Bibliotek {
        let (so, io) = (self.set.len() as u8, self.ikoner.len() as u32);
        self.set.extend(b.set);
        self.ikoner.extend(b.ikoner.into_iter().map(|mut i| { i.set += so; i.id += io; i }));
        let mut idx: std::collections::BTreeMap<&'static str, Vec<u8>> = self.index.iter().map(|(t, p)| (*t, p.to_vec())).collect();
        for (t, p) in b.index {
            let e = idx.entry(t).or_default();
            for c in p.chunks_exact(5) { let n = u32::from_le_bytes([c[0], c[1], c[2], c[3]]) + io; e.extend(n.to_le_bytes()); e.push(c[4]); }
        }
        self.index = idx.into_iter().map(|(t, p)| (t, &*Box::leak(p.into_boxed_slice()))).collect();
        self
    }
    /// Tillbaka till skrivbar form (för att lägga till fler egna ikoner)
    pub fn till_nya(&self) -> Vec<NyIkon> {
        let mut v: Vec<NyIkon> = self.ikoner.iter().map(|i| NyIkon { namn: i.namn.into(), sv: i.sv.into(), set: i.set, w: i.w, h: i.h, kropp: i.kropp.into(), ord: vec![] }).collect();
        for (t, p) in &self.index { for c in p.chunks_exact(5) { v[u32::from_le_bytes([c[0], c[1], c[2], c[3]]) as usize].ord.push((t.to_string(), c[4])); } }
        v
    }
}
