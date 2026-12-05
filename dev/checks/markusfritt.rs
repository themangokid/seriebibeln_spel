#!/usr/bin/env rx
//! inputs: spel/src/**/*.rs
//! Spärrhake mot Markus-antaganden i spelets kod (hela Bibeln ska fungera): för varje mönster ett tak = antalet idag.
//! Fler än taket → fel. Färre → sänk taket (raden skrivs ut). Det genererade (src/gen/) räknas inte.
// (mönster, tak, varför)
let tak: &[(&str, usize, &str)] = &[
    ("Markusevangeliet", 0, "bokens namn ur boklistan (bokens_namn)"),
    ("\"MRK\"", 0, "boken är en parameter (Spel::bok, verk/kor BOK)"),
    ("gen::manus::BOK", 1, "bara som startvärde i Spel::med_takter; annars self.bok"),
    ("unwrap_or(Plats::Strand)", 0, "reservplats per bok (design/bokplats.rs)"),
    ("Plats::Strand)", 1, "Strand bara som Markus-ingång (takter_ur_med)"),
    ("Roll::Jesus", 18,"huvudpersonen ur texten (huvud), Jesus bara där han är med"),
];
let mut text = String::new();
let filer = glob("spel/src/**/*.rs")?;
check!(filer.len() > 10, "hittar inte spel/src (kör från projektroten)");
for f in filer { let s = f.s(); if s.contains("/gen/") { continue; } text.push_str(&read(&s)?); }
let mut fel = vec![];
for (m, t, varfor) in tak {
    let n = text.matches(m).count();
    println!("{m:<28} {n:>3} (tak {t})");
    if n > *t { fel.push(format!("{m}: {n} > {t} – {varfor}")); }
    if n < *t { println!("  sänk taket för {m} till {n}"); }
}
check!(fel.is_empty(), "Markus-antaganden har ökat:\n  {}", fel.join("\n  "));
