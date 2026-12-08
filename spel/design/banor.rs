//! Banor som användaren gjort i nivåredigeraren: texten från "Skicka" klistras in här, en rad per bana. Menyn (Öva) visar dem,
//! spelet bygger dem med `Spel::ny_bana_ur_text`.
pub const BANOR: &[(&str, &str)] = &[
    ("3. Taket igen (exempel)", "STEN -1.5 0.45 -3.2 0.70 0.45 1.00\nLADA 1.2 0.70 -3.4 0.55 0.70 0.60\nHUS 5.0 1.30 -5.5 3.10 1.30 2.60\nSAK kruka 0.0 -1.0\nFLAGGA 5.5 2.60 -5.5\nSTART -5.0 -1.0"),
];
