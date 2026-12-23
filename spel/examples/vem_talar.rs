//! Vem som säger vad i de handlästa verserna: vem_talar BOK → en rad per vers "kap:vers [berättaren] text | [namn] text" (bara för mig; texten sparas inte)
use spel::Spel;
fn main() { let bok = std::env::args().nth(1).unwrap(); let s = Spel::ur_bok(1280.0, 720.0, &bok, (0, 0), (u32::MAX, u32::MAX)).unwrap();
    for t in s.takter.iter().filter(|t| t.hand.is_some() && t.delar.iter().any(|d| d.tal)) { println!("{}:{} {}", t.kap, t.vers, t.delar.iter().map(|d| format!("[{}] {}", if d.tal { d.vem.as_str() } else { "ber" }, d.text.trim())).collect::<Vec<_>>().join(" | ")); } }
