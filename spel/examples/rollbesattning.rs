//! Rollerna i varje scen (för jämförelser). Ingen verstext.
use spel::regi::H;
fn main() {
    let verser = std::fs::read_to_string("../../bibel/data/verser.tsv").unwrap(); let mut b: Vec<String> = vec![];
    for l in verser.lines() { let x = l.split('\t').next().unwrap_or(""); if !x.is_empty() && !b.iter().any(|y| y == x) { b.push(x.to_string()); } }
    let bara = std::env::args().nth(1);
    for x in b.iter().filter(|x| bara.as_ref().map(|y| y == *x).unwrap_or(true)) { let Ok(t) = spel::las::takter(x, (0, 0), (u32::MAX, u32::MAX)) else { continue };
        let st: Vec<usize> = (0..t.len()).filter(|&k| k == 0 || matches!(t[k].handlingar.first(), Some(H::Plats(_)))).collect();
        for (i, &k) in st.iter().enumerate() { let e = st.get(i + 1).copied().unwrap_or(t.len()) - 1; let r = spel::regi::scenens_roller(&t, k);
            println!("{x}\t{}:{}\t{}:{}\t{}\t{}\t{:?}\t{}", t[k].kap, t[k].vers, t[e].kap, t[e].vers, e - k + 1, r.len(), t[k].handlingar.first(), r.iter().map(|r| r.info().namn).collect::<Vec<_>>().join(", ")); } }
}
