// SEED: extra tid (sekunder) som en takt får stanna kvar när spelet går av sig självt, för att läsaren ska hinna
// känna det som händer. Ord i takten (gemener). Den högsta träffen gäller. Läshastigheten för vuxna är ungefär
// 240 ord/min (Brysbaert 2019), men serien går långsammare (15 tecken/s för repliker, 18 för berättelse) eftersom
// bilden också ska ses.
pub const DRAMATIK: &[(&str, f32)] = &[
    ("korsfäst", 3.5), ("gav upp andan", 4.0), ("dog", 3.0), ("döda honom", 2.5), ("dödade", 2.5),
    ("förrådde", 2.5), ("spottade", 2.0), ("hånade", 2.0), ("slog honom", 2.0), ("gisslade", 2.5),
    ("mörker", 2.5), ("grät", 2.5), ("ropade med hög röst", 2.5), ("förskräckta", 1.5), ("rädda", 1.0),
    ("uppstått", 3.0), ("är inte här", 2.5), ("stenen var bortvältrad", 2.0), ("förklarades", 2.0), ("älskade son", 2.0),
];
