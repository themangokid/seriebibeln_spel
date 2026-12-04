//! Skriver ut takterna och deras handlingar (för att granska regeltabellen).
fn main() { for t in spel::regi::takter() { println!("{}:{} {:?}", t.kap, t.vers, t.handlingar); } }
