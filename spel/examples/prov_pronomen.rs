//! Prov: "han"/"hon"/"de" i en mening (regi::pronomen_subjekt) – för felsökning av regeln.
//!   cargo run --profile snabb --example prov_pronomen -- "mening före" "mening"
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (fore, m) = (a[0].to_lowercase(), a[1].to_lowercase());
    let mut tidigare = String::new();
    for sats in m.split(',') {
        let o: Vec<&str> = sats.split(|c: char| !(c.is_alphanumeric() || c == '-')).filter(|w| !w.is_empty()).collect();
        for (i, w) in o.iter().enumerate() {
            if spel::verb::sla_upp(w).is_some() { println!("{w}: {:?}", spel::regi::pronomen_subjekt(&o, i, &fore, &tidigare, false, &[], (None, None), (None, None)).map(|r| r.info().namn)); }
        }
        tidigare.push_str(sats);
    }
}
