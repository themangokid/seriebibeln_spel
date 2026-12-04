// SEED: handlingar – "vem gör vad mot vem". En rad i manus: `handling: A <verbfras> B` (B kan saknas).
// Varje handlingsklass har en iscensättning som alltid följer samma logik, så att serien går att läsa:
//   ordning  = var B står i förhållande till A ("hoger" = B till höger om A, "vanster" = B till vänster)
//   vand_a / vand_b = åt vilket håll de vänds (1 = höger, -1 = vänster, 0 = mot den andre via blicken)
//   pose_a / pose_b = poser ("" = ingen ändring)
// Regler (inspirerade av serietecknares berättarlogik, men gjorda för att vara konsekventa):
// - flykt och jakt: båda springer ÅT SAMMA HÅLL, den som flyr står FRAMFÖR (längre åt rörelsens håll)
// - strid: ansikte mot ansikte, angriparen höjer vapnet/armen, den andre skyddar sig
// - ge, hela, tillbe, tala: vända mot varandra, den som handlar sträcker armen mot den andre
// - följa: samma riktning, den som följer står bakom
pub struct Handlingsklass { pub klass: &'static str, pub fraser: &'static [&'static str], pub ordning: &'static str, pub vand_a: i8, pub vand_b: i8, pub pose_a: &'static str, pub pose_b: &'static str }
pub const HANDLINGAR: &[Handlingsklass] = &[
    Handlingsklass { klass: "fly", fraser: &["flyr från", "flyr"], ordning: "vanster", vand_a: 1, vand_b: 1, pose_a: "springa", pose_b: "springa" },
    Handlingsklass { klass: "jaga", fraser: &["jagar", "förföljer"], ordning: "hoger", vand_a: 1, vand_b: 1, pose_a: "springa", pose_b: "springa" },
    Handlingsklass { klass: "strid", fraser: &["slår", "anfaller", "strider mot", "dräper"], ordning: "hoger", vand_a: 1, vand_b: -1, pose_a: "hugga", pose_b: "skydd" },
    Handlingsklass { klass: "ge", fraser: &["ger", "räcker"], ordning: "hoger", vand_a: 1, vand_b: -1, pose_a: "halla", pose_b: "halla" },
    Handlingsklass { klass: "hela", fraser: &["helar", "rör vid", "lägger händerna på"], ordning: "hoger", vand_a: 1, vand_b: -1, pose_a: "hela", pose_b: "" },
    Handlingsklass { klass: "tillbe", fraser: &["faller ner för", "tillber", "bugar för"], ordning: "hoger", vand_a: 1, vand_b: -1, pose_a: "knaboja", pose_b: "" },
    Handlingsklass { klass: "folja", fraser: &["följer"], ordning: "hoger", vand_a: 1, vand_b: 1, pose_a: "ga", pose_b: "ga" },
    Handlingsklass { klass: "tala", fraser: &["talar till"], ordning: "", vand_a: 0, vand_b: 0, pose_a: "", pose_b: "" },
    Handlingsklass { klass: "besatt", fraser: &["är besatt"], ordning: "", vand_a: 0, vand_b: 0, pose_a: "", pose_b: "" },
];

/// Upptäckt i bibeltexten (scenplanen): ordbörjan i berättelsen → handlingsklass. A = person före ordet, B = person efter.
pub const UPPTACK: &[(&str, &str)] = &[
    ("flydde", "fly"), ("flyr", "fly"), ("jagade", "jaga"), ("förföljde", "jaga"),
    ("slog ", "strid"), ("anföll", "strid"), ("stred mot", "strid"), ("dräpte", "strid"), ("högg", "strid"),
    ("gav ", "ge"), ("räckte", "ge"),
    ("rörde vid", "hela"), ("lade händerna på", "hela"), ("tog henne i handen", "hela"), ("tog honom i handen", "hela"), ("botade", "hela"), ("helade", "hela"),
    ("föll ner för", "tillbe"), ("föll ner inför", "tillbe"), ("tillbad", "tillbe"), ("bugade", "tillbe"),
    ("följde", "folja"),
];
/// Ord som visar att någon är besatt: personen får ett mörkt skuggsken i bilden.
pub const BESATT: &[&str] = &["oren ande", "orena ande", "orena andar", "ond ande", "onda anden", "onda andar", "besatt", "demon"];
