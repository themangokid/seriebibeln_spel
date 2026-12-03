// SEED: regi – ord i berättartexten som styr kameran, posen och ansiktsuttrycket.
// Kameraspråket följer seriernas/filmens grammatik: etablering, närbild, insert, högvinkel (liten, sårbar),
// lågvinkel (mäktig), över axeln (samtal), lutning (kaos/våld), siluett (natt/eld), fokuslinjer (uppenbarelse).
// Orden jämförs som ordbörjan ("slog" träffar "slogs").

/// händelse → kamera
pub const VALD: &[&str] = &["slog ihjäl", "slog dem", "slog honom", "slog henne", "slog ner", "slogs", "slog till", "slår", "dödade", "dräpte", "stred", "strid", "kämpade", "kastade", "stenade", "piskade", "misshandla", "förstörde", "brände", "storm", "jordbävning", "skakade", "jagade", "anföll", "överföll", "högg", "krossade", "korsfäste", "rasade"];
pub const ODMJUK: &[&str] = &["föll ner", "föll på sitt ansikte", "bugade", "knäböjde", "tillbad", "grät", "sörjde", "fastade", "klädde sig i säck", "ödmjukade", "bad till", "ropade till herren", "rädd", "förskräck", "fruktade", "bävade"];
pub const MAKT: &[&str] = &["ängel", "härlighet", "uppenbara", "syn ", "synen", "skinande", "tron", "smorde", "kröntes", "uppstod", "uppstånden", "förvandla", "molnstod", "eldstod", "åska", "blixt", "jätte", "goljat", "goliat", "kämpe", "himlen öppna"];
pub const UPPENBARELSE: &[&str] = &["ängel", "härlighet", "uppenbara", "syn ", "synen", "skinande", "förvandla", "himlen öppna", "eld från himlen", "brinnande"];
pub const NATT: &[&str] = &["natt", "natten", "mörker", "mörkret", "kväll"];
pub const ELD: &[&str] = &["eld", "elden", "brann", "lågor", "fackl"];
/// verb där ett föremål är huvudsaken (insert)
pub const GE: &[&str] = &["tog ", "gav ", "räckte", "höll ", "bar ", "lade ", "satte ", "visade", "skrev", "bröt ", "hällde", "smorde", "kastade "];

/// verb → pose för den som gör det (första personen i rutan)
pub const POSE: &[(&str, &str)] = &[
    ("föll ner", "knäböjer"), ("knäböjde", "knäböjer"), ("tillbad", "knäböjer"), ("bugade", "knäböjer"), ("föll på", "knäböjer"),
    ("sprang", "springer"), ("flydde", "springer"), ("skyndade", "springer"), ("jagade", "springer"),
    ("gick", "går"), ("vandrade", "går"), ("drog ", "går"), ("for ", "går"), ("kom ", "går"), ("steg upp", "går"),
    ("satt ", "sitter"), ("satte sig", "sitter"), ("låg ", "ligger"), ("sov", "ligger"), ("somnade", "ligger"), ("dog", "ligger"),
    ("lyfte sina händer", "armarna upp"), ("räckte ut", "pekar"), ("pekade", "pekar"), ("jublade", "jublar"), ("bad ", "ber"),
];
/// känsla → ansiktsuttryck
pub const KANSLA: &[(&str, &str)] = &[
    ("grät", "ledsen"), ("sörjde", "ledsen"), ("bedröva", "ledsen"), ("klagade", "ledsen"), ("vred", "arg"), ("vrede", "arg"), ("förbittra", "arg"), ("harm", "arg"),
    ("gladde", "glad"), ("glädje", "glad"), ("jublade", "glad"), ("log", "glad"), ("rädd", "rädd"), ("fruktade", "rädd"), ("förskräck", "rädd"), ("bävade", "rädd"),
    ("förundra", "förvånad"), ("häpna", "förvånad"), ("förvåna", "förvånad"),
];
