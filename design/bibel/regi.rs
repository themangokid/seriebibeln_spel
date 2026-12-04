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

/// Vem som "talar" i böcker utan handling (poesi, vishet, profeter, brev): visas när en ruta annars blir tom,
/// i en miljö som passar (undervisar, ber, skriver). Psalmerna: psalmisten med harpa.
pub const BOKTALARE: &[(&str, &str)] = &[
    ("DEU", "Mose"), ("PSA", "David"), ("PRO", "Salomo"), ("ECC", "Predikaren"), ("SNG", "Salomo"), ("JOB", "Job"), ("LAM", "Jeremia"),
    ("ISA", "Jesaja"), ("JER", "Jeremia"), ("EZK", "Hesekiel"), ("DAN", "Daniel"), ("HOS", "Hosea"), ("JOL", "Joel"), ("AMO", "Amos"),
    ("OBA", "Obadja"), ("JON", "Jona"), ("MIC", "Mika"), ("NAM", "Nahum"), ("HAB", "Habackuk"), ("ZEP", "Sefanja"), ("HAG", "Haggai"),
    ("ZEC", "Sakarja"), ("MAL", "Malaki"),
    ("ROM", "Paulus"), ("1CO", "Paulus"), ("2CO", "Paulus"), ("GAL", "Paulus"), ("EPH", "Paulus"), ("PHP", "Paulus"), ("COL", "Paulus"),
    ("1TH", "Paulus"), ("2TH", "Paulus"), ("1TI", "Paulus"), ("2TI", "Paulus"), ("TIT", "Paulus"), ("PHM", "Paulus"), ("HEB", "Brevskrivaren"),
    ("JAS", "Jakob"), ("1PE", "Petrus"), ("2PE", "Petrus"), ("1JN", "Johannes"), ("2JN", "Johannes"), ("3JN", "Johannes"), ("JUD", "Judas"), ("REV", "Johannes"),
];
/// Personer i liknelser och bilder: första ordet som finns i texten blir liknelsens huvudperson.
pub const LIKNELSEFOLK: &[(&str, &str)] = &[
    ("såningsmannen", "Såningsmannen"), ("en såningsman", "Såningsmannen"), ("en man som sådde", "Såningsmannen"), ("bonden", "Bonden"), ("herden", "Herden"), ("fadern", "Fadern"),
    ("sonen", "Sonen"), ("kvinnan", "Kvinnan"), ("en kvinna", "Kvinnan"), ("änkan", "Änkan"), ("kungen", "Kungen"), ("tjänaren", "Tjänaren"),
    ("tjänarna", "Tjänarna"), ("köpmannen", "Köpmannen"), ("fiskaren", "Fiskaren"), ("domaren", "Domaren"), ("den rike", "Den rike"),
    ("vingårdsmannen", "Vingårdsmannen"), ("arbetarna", "Arbetarna"), ("jungfrurna", "Jungfrurna"), ("en man", "Mannen"),
];
/// Ord som visar att det finns folk i en ruta utan namngivna personer.
pub const FOLKORD: &[&str] = &["folket", "folk", "alla", "människor", "människorna", "israeliterna", "männen", "kvinnorna", "barnen", "de", "dem", "man"];

/// Böcker där bildspråket inte ska flytta scenen: fast miljö för talaren.
pub const FAST_PLATS: &[(&str, &str)] = &[
    ("LEV", "tabernakel"), ("PSA", "ang"), ("PRO", "rum"), ("ECC", "rum"), ("SNG", "vingard"), ("LAM", "antik_stad"),
    ("ROM", "rum"), ("1CO", "rum"), ("2CO", "rum"), ("GAL", "rum"), ("EPH", "rum"), ("PHP", "rum"),
    ("COL", "rum"), ("1TH", "rum"), ("2TH", "rum"), ("1TI", "rum"), ("2TI", "rum"), ("TIT", "rum"),
    ("PHM", "rum"), ("HEB", "rum"), ("JAS", "rum"), ("1PE", "rum"), ("2PE", "rum"), ("1JN", "rum"),
    ("2JN", "rum"), ("3JN", "rum"), ("JUD", "rum"),
];

/// Orter: ett namn i texten efter i/till/in/mot/vid/från ger scenen en identitet. Samma ort ser likadan ut
/// (samma synagoga, samma hus, samma ljus), olika orter ser olika ut även när miljön är av samma slag.
pub const ORTER: &[&str] = &[
    "Jerusalem", "Kapernaum", "Nasaret", "Betania", "Betlehem", "Jeriko", "Kana", "Betsaida", "Korasin", "Gerasa", "Gadara", "Tyrus", "Sidon",
    "Samaria", "Sykar", "Emmaus", "Nain", "Magdala", "Caesarea", "Cesarea", "Hebron", "Bet-El", "Betel", "Silo", "Gibea", "Rama", "Gilgal", "Mispa",
    "Sikem", "Beer-Seba", "Ai", "Gaza", "Askelon", "Gat", "Ekron", "Asdod", "Jisreel", "Megiddo", "Dan", "Babylon", "Ninive", "Susa", "Damaskus",
    "Antiokia", "Efesus", "Korint", "Filippi", "Tessalonike", "Berea", "Athen", "Rom", "Troas", "Ikonium", "Lystra", "Derbe", "Jafo", "Lydda",
    "Getsemane", "Olivberget", "Betfage", "Golgata", "Dalmanuta", "Genesaret", "Idumeen", "Dekapolis",
    "Ur", "Haran", "Sodom", "Gomorra", "Egypten", "Gosen", "Sinai", "Horeb", "Kades", "Moab", "Edom", "Ammon", "Gilead", "Karmel", "Tabor", "Patmos",
];
