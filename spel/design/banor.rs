//! Banor som användaren gjort i nivåredigeraren: texten från "Skicka" klistras in här, en rad per bana. Menyn (Öva) visar dem,
//! spelet bygger dem med `Spel::ny_bana_ur_text`.
pub const BANOR: &[(&str, &str)] = &[
    // husen står vägg i vägg: ingen springa att falla ner i och fastna (provet hittade en)
    // tre hus i trappa, en låda på taket, en mur på marken, saker att hitta; sista klivet (1,2 m) bara ur huk
    ("4. Över taken (stor)", "STEN -5.0 0.45 -3.2 0.70 0.45 1.00\nLADA -3.4 0.70 -3.3 0.55 0.70 0.60\nHUS -0.4 1.00 -4.0 2.20 1.00 2.00\nLADA 1.0 2.35 -3.6 0.50 0.35 0.50\nHUS 4.0 1.60 -4.5 2.20 1.60 2.00\nHUS 8.2 2.20 -6.0 2.00 2.20 1.80\nSTEN 9.5 0.60 -1.6 2.00 0.60 0.40\nSAK kruka -6.5 -2.0\nSAK korg 0.0 -3.0\nSAK bröd 4.0 -4.0\nSAK sten 12.5 -1.0\nFLAGGA 8.4 4.40 -6.0\nSTART -8.0 -3.2"),
    ("3. Taket igen (exempel)", "STEN -1.5 0.45 -3.2 0.70 0.45 1.00\nLADA 1.2 0.70 -3.4 0.55 0.70 0.60\nHUS 5.0 1.30 -5.5 3.10 1.30 2.60\nSAK kruka 0.0 -1.0\nFLAGGA 5.5 2.60 -5.5\nSTART -5.0 -1.0"),
    // stressprov (gen/stressbana.rs): den stora banan tio gånger, i rader bakåt så att allt syns samtidigt, och regn –
    // målet är jämna 144 bilder/s även här
    ("5. Över taken ×10 i regn (stressprov)", include_str!("banor_stress.txt")),
    // IMPROV-Test (gen/improv.rs, 2026-12-10): en egyptisk stad ovanifrån med KLAD-målade hus – ett prov på hur mycket som går att generera
    ("6. IMPROV-Test: Egypten ovanifrån", include_str!("banor_improv.txt")),
];
