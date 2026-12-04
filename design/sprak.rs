// SEED: manusspråkets ord. Allt som tolken känner igen står här, inget annanstans.
pub const POSER: &[(&str, &str)] = &[
    ("står", "sta"), ("går", "ga"), ("gående", "ga"), ("springer", "springa"), ("springande", "springa"), ("pekar", "peka"),
    ("vinkar", "vinka"), ("sitter", "sitta"), ("hoppar", "hoppa"), ("jublar", "armar_upp"), ("tänker", "tanka"),
    ("fundersam", "tanka"), ("håller", "halla"), ("armarna upp", "armar_upp"), ("ligger", "ligga"), ("liggande", "ligga"), ("halvdöd", "ligga"), ("knäböjer", "knaboja"), ("böjer", "knaboja"), ("ber", "be"), ("bedjande", "be"), ("rider", "rida"), ("ridande", "rida"),
];
pub const UTTRYCK: &[(&str, &str)] = &[
    ("glad", "glad"), ("ler", "glad"), ("ledsen", "ledsen"), ("gråter", "ledsen"), ("arg", "arg"), ("sur", "arg"),
    ("förvånad", "forvanad"), ("chockad", "forvanad"), ("rädd", "radd"), ("kär", "kar"), ("nöjd", "kar"), ("neutral", "neutral"), ("pratar", "prata"),
];
pub const TAL: &[(&str, u32)] = &[("en", 1), ("ett", 1), ("två", 2), ("tre", 3), ("fyra", 4), ("fem", 5), ("sex", 6), ("sju", 7), ("åtta", 8), ("nio", 9), ("tio", 10), ("några", 3), ("många", 6)];
pub const STORLEK: &[(&str, f32)] = &[
    ("jättestor", 2.0), ("jättestora", 2.0), ("enorm", 2.3), ("stor", 1.45), ("stort", 1.45), ("stora", 1.45),
    ("liten", 0.65), ("litet", 0.65), ("lilla", 0.65), ("små", 0.65), ("pytteliten", 0.4), ("pyttesmå", 0.4),
];
pub const MILJOORD: &[(&str, &str)] = &[
    ("stadsvy", "stadsvy"), ("synagoga", "synagoga"), ("synagogan", "synagoga"), ("panorama", "stadsvy"), ("templet", "tempel"), ("tempel", "tempel"), ("tabernaklet", "tabernakel"), ("uppenbarelsetältet", "tabernakel"), ("sinai", "sinai"), ("horeb", "sinai"),
    ("galileiska sjön", "galilee"), ("genesarets sjö", "galilee"), ("jordan", "jordan"), ("vingård", "vingard"), ("vingården", "vingard"),
    ("äng", "ang"), ("ängen", "ang"), ("trädgård", "ang"), ("lustgård", "ang"), ("utomhus", "ang"), ("park", "park"), ("parken", "park"),
    ("skog", "skog"), ("skogen", "skog"), ("skogsstig", "skogsstig"), ("stig", "skogsstig"), ("stad", "stad"), ("staden", "stad"), ("gata", "gata"), ("gatan", "gata"),
    ("by", "by"), ("byn", "by"), ("hamn", "hamn"), ("hamnen", "hamn"), ("bondgård", "bondgard"), ("gård", "bondgard"), ("åker", "aker"), ("fält", "aker"),
    ("sjö", "sjo"), ("sjön", "sjo"), ("strand", "strand"), ("stranden", "strand"), ("hav", "hav"), ("havet", "hav"), ("undervatten", "undervatten"), ("havsbotten", "undervatten"),
    ("grotta", "grotta"), ("grottan", "grotta"), ("slott", "slott"), ("slottet", "slott"), ("borg", "slott"), ("djungel", "djungel"), ("djungeln", "djungel"), ("regnskog", "djungel"),
    ("träsk", "trask"), ("träsket", "trask"), ("myr", "trask"), ("berg", "berg"), ("fjäll", "berg"), ("fjälltopp", "fjalltopp"), ("bergstopp", "fjalltopp"),
    ("öken", "oken"), ("öknen", "oken"), ("oas", "oas"), ("oasen", "oas"), ("kyrkogård", "kyrkogard"), ("kyrkogården", "kyrkogard"), ("nöjespark", "nojespark"), ("tivoli", "nojespark"),
    ("snö", "sno"), ("snölandskap", "sno"), ("rymd", "rymd"), ("rymden", "rymd"), ("månen", "manen"), ("månytan", "manen"),
    ("rum", "rum"), ("inomhus", "rum"), ("hemma", "rum"), ("vardagsrum", "rum"), ("sovrum", "sovrum"), ("kök", "kok"), ("köket", "kok"),
    ("klassrum", "skola"), ("skola", "skola"), ("butik", "butik"), ("affär", "butik"), ("affären", "butik"), ("kafé", "kafe"), ("café", "kafe"), ("kafe", "kafe"),
    ("bibliotek", "bibliotek"), ("biblioteket", "bibliotek"), ("kontor", "kontor"), ("kontoret", "kontor"), ("vind", "vind"), ("vinden", "vind"), ("vindsvåning", "vind"),
    ("tåg", "tag"), ("tåget", "tag"), ("buss", "tag"), ("rymdskepp", "rymdskepp"), ("rymdskeppet", "rymdskepp"), ("hall", "hall"), ("hallen", "hall"), ("korridor", "hall"),
    ("vit", "vit"), ("tom", "vit"),
];
pub const VADERORD: &[(&str, &str)] = &[("klart", "klart"), ("sol", "klart"), ("molnigt", "molnigt"), ("mulet", "molnigt"), ("regn", "regn"), ("regnar", "regn"), ("snöfall", "sno"), ("snöar", "sno"), ("dimma", "dimma"), ("dimmigt", "dimma"), ("åska", "aska"), ("storm", "aska"), ("blåst", "blast"), ("blåsigt", "blast")];
pub const ARSTIDORD: &[(&str, &str)] = &[("sommar", "sommar"), ("vår", "var"), ("höst", "host"), ("vinter", "vinter")];
pub const TIDORD: &[(&str, &str)] = &[("dag", "dag"), ("morgon", "morgon"), ("kväll", "kvall"), ("solnedgång", "kvall"), ("natt", "natt")];
pub const REPLIKVERB: &[(&str, &str)] = &[("säger", "tal"), ("frågar", "tal"), ("svarar", "tal"), ("tänker", "tanke"), ("skriker", "skrik"), ("ropar", "skrik"), ("viskar", "visk")];
// längsta först (matchas i ordning)
pub const RELATIONER: &[(&str, &str)] = &[
    ("till vänster om", "vanster"), ("till höger om", "hoger"), ("vänster om", "vanster"), ("höger om", "hoger"),
    ("ovanför", "over"), ("bredvid", "bredvid"), ("framför", "framfor"), ("bakom", "bakom"), ("håller", "haller"),
    ("under", "under"), ("över", "over"), ("med", "haller"), ("vid", "bredvid"), ("på", "pa"), ("i", "i"),
];
pub const RORELSEVERB: &[(&str, &str)] = &[
    ("går", "ga"), ("springer", "springa"), ("flyger", "ga"), ("kör", "ga"), ("simmar", "ga"), ("hoppar", "hoppa"),
    ("kryper", "ga"), ("cyklar", "ga"), ("kastar", "peka"), ("skjuter", "peka"), ("sparkar", "springa"), ("ger", "halla"),
];
pub const KVINNLIGT: &[&str] = &[
    "eva", "anna", "maria", "sara", "emma", "lisa", "karin", "lena", "elsa", "alice", "maja", "ella", "ida", "wilma", "ebba", "julia",
    "klara", "greta", "stina", "sofia", "lina", "moa", "tova", "nora", "astrid", "vera", "alma", "frida", "kvinna", "flicka", "tjej",
    "dam", "mamma", "mormor", "farmor", "gumma", "prinsessa", "drottning", "häxa", "kvinnor", "kvinnorna", "döttrar", "syster", "systrar", "mödrar", "änka", "änkor", "hustru", "tjänarinna", "jungfru", "flickor", "dotter", "moder", "kvinnan", "marta", "rut", "rebecka", "rakel", "lea", "hanna", "ester", "debora", "mirjam", "batseba", "elisabet", "sarai", "noomi", "orpa", "hagar", "tamar", "dina", "sippora", "abigajil", "jael", "mikal", "isebel", "vasti", "lydia", "tabita", "susanna", "salome", "priskilla", "febe", "milka", "bilha", "silpa", "jokebed", "rahab", "naama", "atalja", "hulda", "sara", "anna", "magdalena", "martha", "dorkas", "drusilla", "bernice", "kvinnan", "drottningen",
];
/// längd för förlängbara former (t.ex. orm): faktor
pub const LANGD: &[(&str, f32)] = &[("kort", 0.6), ("lång", 1.8), ("långa", 1.8), ("långt", 1.8), ("jättelång", 3.0), ("enormt lång", 4.0)];
/// bildutsnitt (kamera): hur nära figurerna är
/// kameravinkel: hög (ovanifrån), låg (underifrån), över axeln, detalj (insert)
pub const VINKELORD: &[(&str, &str)] = &[("ovanifrån", "hog"), ("fågelperspektiv", "hog"), ("högvinkel", "hog"), ("underifrån", "lag"), ("grodperspektiv", "lag"), ("lågvinkel", "lag"), ("överaxel", "axel"), ("detalj", "detalj"), ("insert", "detalj")];
/// bildeffekter som kan kombineras med vinkeln
pub const BILDEFFEKTORD: &[(&str, &str)] = &[("siluett", "siluett"), ("sned", "sned"), ("lutning", "sned"), ("fokus", "fokus"), ("fokuslinjer", "fokus"), ("liknelse", "liknelse")];
pub const BILDORD: &[(&str, &str)] = &[("total", "total"), ("totalbild", "total"), ("helbild", "helbild"), ("halvbild", "halvbild"), ("närbild", "narbild"), ("närbilden", "narbild"), ("closeup", "narbild")];
