// SEED: var i Bibeln en effekt syns. En rad: bok, från vers, till vers, effekten, vem den gäller (tom = mitt i scenen) och ett ord som
// ska stå i den första versen (dev/effekt_prov.rs kontrollerar raderna mot texten, så att ingen effekt hamnar fel).
// Regn, eld på marken, lampor, facklor och altare behöver ingen rad: de följer orden och sakerna i scenen (src/effekt.rs).
// Gud syns aldrig: bara ljus, moln och eld (2026-12-06). Antalen: src/effekt.rs, ANTAL.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum E { Regn, Hagel, Storm, Blixt, Sandstorm, Stjarnor, Morker, Regnbage, Molnstod, Eldstod, Sky, Grashoppor, Flugor, Getingar, Faglar, EldNer, Eldregn, Berg, Bergeld, Saltstod, Rokpelare, Hav, HavGang, HavStangs, Skalv, Spricka, Klippa, Ljus, Helande, Uppstandelse, StavOrm, OrmStav, Buske }
use E::*;
pub type Rad = (&'static str, (u32, u32), (u32, u32), E, &'static str, &'static str);
pub const RADER: &[Rad] = &[
    // regn, hagel, storm
    ("GEN", (7, 11), (7, 24), Regn, "", "himlens"), ("1SA", (12, 18), (12, 18), Storm, "", "åska"), ("1KI", (18, 45), (18, 46), Storm, "", "regn"), ("EZR", (10, 9), (10, 9), Regn, "", "regn"), ("ACT", (28, 2), (28, 2), Regn, "", "regn"),
    ("EXO", (9, 23), (9, 33), Hagel, "", "hagel"), ("JOS", (10, 11), (10, 11), Hagel, "", "hagel"), ("GEN", (9, 13), (9, 17), Regnbage, "", "båge"),
    ("1KI", (19, 11), (19, 11), Sandstorm, "", "storm"), ("1KI", (19, 12), (19, 12), Buske, "", "eld"),
    // Sinai, molnstoden och eldstoden, härligheten i tältet och templet
    ("EXO", (3, 2), (4, 17), Buske, "", "busken"), ("EXO", (13, 21), (13, 22), Molnstod, "", "molnpelar"), ("EXO", (14, 19), (14, 20), Eldstod, "", "molnpelar"), ("EXO", (14, 24), (14, 24), Eldstod, "", "eld"),
    ("EXO", (16, 10), (16, 12), Sky, "", "härlighet"), ("EXO", (19, 16), (19, 25), Berg, "", "blixt"), ("EXO", (19, 18), (19, 25), Bergeld, "", "eld"), ("EXO", (20, 18), (20, 21), Berg, "", "blixt"), ("EXO", (24, 15), (24, 18), Berg, "", "berg"), ("EXO", (24, 17), (24, 18), Bergeld, "", "eld"),
    ("EXO", (33, 9), (33, 10), Molnstod, "", "moln"), ("EXO", (34, 5), (34, 7), Sky, "", "moln"), ("EXO", (40, 34), (40, 38), Sky, "", "härlighet"), ("LEV", (9, 23), (9, 24), Sky, "", "härlighet"),
    ("NUM", (12, 5), (12, 10), Molnstod, "", "moln"), ("NUM", (14, 10), (14, 10), Sky, "", "härlighet"), ("NUM", (16, 19), (16, 21), Sky, "", "härlighet"), ("NUM", (16, 42), (16, 45), Sky, "", "härlighet"), ("NUM", (20, 6), (20, 8), Sky, "", "härlighet"),
    ("DEU", (31, 15), (31, 15), Molnstod, "", "moln"), ("1KI", (8, 10), (8, 11), Sky, "", "moln"), ("2CH", (5, 13), (5, 14), Sky, "", "moln"), ("2CH", (7, 1), (7, 3), EldNer, "altare", "eld"),
    // plågorna, öknen
    ("EXO", (4, 3), (4, 3), StavOrm, "Mose", "orm"), ("EXO", (4, 4), (4, 4), OrmStav, "Mose", "stav"), ("EXO", (7, 10), (7, 12), StavOrm, "Aron", "orm"), ("EXO", (8, 24), (8, 24), Flugor, "", "flug"), ("EXO", (10, 13), (10, 15), Grashoppor, "", "gräshopp"),
    ("EXO", (10, 22), (10, 23), Morker, "", "mörker"), ("EXO", (16, 13), (16, 13), Faglar, "", "vaktl"), ("NUM", (11, 31), (11, 32), Faglar, "", "vaktl"), ("EXO", (23, 28), (23, 28), Getingar, "", "geting"), ("JOS", (24, 12), (24, 12), Getingar, "", "geting"),
    ("EXO", (14, 21), (14, 21), Hav, "", "havet"), ("EXO", (14, 22), (14, 25), HavGang, "", "vattnet"), ("EXO", (14, 26), (14, 26), Hav, "öppet", "havet"), ("EXO", (14, 27), (14, 28), HavStangs, "", "havet"), ("EXO", (17, 6), (17, 7), Klippa, "Mose", "vatten"), ("NUM", (20, 11), (20, 11), Klippa, "Mose", "vatten"),
    ("NUM", (16, 31), (16, 34), Spricka, "Datan och Abiram", "marken"),
    // elden från himlen
    ("GEN", (19, 24), (19, 26), Eldregn, "", "svavel"), ("GEN", (19, 27), (19, 28), Rokpelare, "", "morgonen"), ("GEN", (19, 26), (19, 26), Saltstod, "Lots hustru", "saltstod"), ("1KI", (18, 38), (18, 39), EldNer, "altare", "eld"), ("2KI", (1, 10), (1, 10), EldNer, "", "eld"), ("2KI", (1, 12), (1, 12), EldNer, "", "eld"), ("1CH", (21, 26), (21, 26), EldNer, "altare", "eld"), ("JOB", (1, 16), (1, 16), EldNer, "", "eld"),
    // ljuset från ovan
    ("GEN", (21, 17), (21, 18), Ljus, "Hagar", "himlen"), ("GEN", (22, 11), (22, 12), Ljus, "Abraham", "himlen"), ("GEN", (22, 15), (22, 18), Ljus, "Abraham", "himlen"), ("GEN", (28, 12), (28, 15), Ljus, "Jakob", "himlen"), ("NUM", (22, 31), (22, 35), Ljus, "", "ängel"),
    ("JDG", (6, 21), (6, 21), Buske, "", "eld"), ("JDG", (13, 20), (13, 20), Ljus, "", "ängel"), ("1KI", (19, 5), (19, 7), Ljus, "Elia", "ängel"), ("DAN", (4, 28), (4, 29), Ljus, "", "himlen"), ("EZK", (1, 1), (1, 1), Ljus, "", "himlen"),
    ("MAT", (3, 16), (3, 17), Ljus, "Jesus", "himlarna"), ("MAT", (17, 2), (17, 5), Ljus, "Jesus", "ansikte"), ("MRK", (1, 10), (1, 11), Ljus, "Jesus", "himlarna"), ("MRK", (9, 3), (9, 7), Ljus, "Jesus", "kläder"), ("LUK", (2, 9), (2, 14), Ljus, "Ängeln", "härlighet"),
    ("LUK", (3, 21), (3, 22), Ljus, "Jesus", "himlen"), ("LUK", (9, 29), (9, 35), Ljus, "Jesus", "ansikte"), ("LUK", (22, 43), (22, 43), Ljus, "Jesus", "ängel"), ("JHN", (1, 32), (1, 33), Ljus, "Jesus", "himlen"), ("JHN", (12, 28), (12, 30), Ljus, "Jesus", "himlen"),
    ("ACT", (1, 9), (1, 11), Ljus, "Jesus", "sky"), ("ACT", (10, 11), (10, 16), Ljus, "Petrus", "himlen"), ("ACT", (12, 7), (12, 10), Ljus, "Petrus", "ljus"), ("ACT", (22, 6), (22, 11), Ljus, "Paulus", "ljus"),
    // natt, mörker, skalv
    ("GEN", (15, 5), (15, 5), Stjarnor, "", "stjärnorna"), ("LUK", (2, 8), (2, 15), Stjarnor, "", "natten"), ("GEN", (28, 11), (28, 15), Stjarnor, "", "sol"), ("MAT", (2, 2), (2, 2), Stjarnor, "", "stjärna"), ("MAT", (2, 9), (2, 10), Stjarnor, "", "stjärnan"),
    ("MAT", (27, 45), (27, 50), Morker, "", "mörker"), ("MRK", (15, 33), (15, 37), Morker, "", "mörker"), ("LUK", (23, 44), (23, 46), Morker, "", "mörk"),
    ("MAT", (27, 51), (27, 53), Skalv, "", "jorden"), ("MAT", (28, 2), (28, 2), Skalv, "", "jordbävning"), ("ACT", (16, 26), (16, 26), Skalv, "", "jordbävning"),
    // de som blir uppväckta från de döda, och ljuset vid graven
    ("1KI", (17, 22), (17, 23), Uppstandelse, "", "liv"), ("2KI", (4, 35), (4, 35), Uppstandelse, "", "pojken"), ("MAT", (9, 25), (9, 25), Uppstandelse, "Flickan", "flickan"), ("MRK", (5, 42), (5, 42), Uppstandelse, "Flickan", "flickan"), ("LUK", (7, 15), (7, 15), Uppstandelse, "", "döde"), ("LUK", (8, 55), (8, 55), Uppstandelse, "Flickan", "ande"),
    ("JHN", (11, 44), (11, 44), Uppstandelse, "Lasarus", "dött"), ("ACT", (9, 40), (9, 41), Uppstandelse, "Tabita", "Tabita"), ("MAT", (28, 3), (28, 7), Uppstandelse, "", "blixt"), ("MRK", (16, 5), (16, 7), Uppstandelse, "", "vit"), ("LUK", (24, 4), (24, 7), Uppstandelse, "", "skinande"), ("JHN", (20, 12), (20, 13), Uppstandelse, "", "änglar"),
    // de som blir helade: ett kort, stilla skimmer kring den det gäller
    ("2KI", (5, 14), (5, 14), Helande, "Naaman", "ren"), ("MAT", (8, 3), (8, 3), Helande, "Den spetälske", "ren"), ("MAT", (8, 15), (8, 15), Helande, "", "febern"), ("MAT", (9, 7), (9, 7), Helande, "Den lame", "stod"), ("MAT", (9, 22), (9, 22), Helande, "Kvinnan", "frisk"), ("MAT", (9, 30), (9, 30), Helande, "", "ögon"), ("MAT", (12, 13), (12, 13), Helande, "Mannen", "hand"), ("MAT", (20, 34), (20, 34), Helande, "", "ögon"),
    ("MRK", (1, 31), (1, 31), Helande, "", "febern"), ("MRK", (1, 42), (1, 42), Helande, "Den spetälske", "spetälska"), ("MRK", (2, 12), (2, 12), Helande, "Den lame", "reste"), ("MRK", (3, 5), (3, 5), Helande, "Mannen", "hand"), ("MRK", (5, 29), (5, 29), Helande, "Kvinnan", "blod"), ("MRK", (7, 35), (7, 35), Helande, "", "öron"), ("MRK", (8, 25), (8, 25), Helande, "", "ögon"), ("MRK", (10, 52), (10, 52), Helande, "Bartimeus", "tro"),
    ("LUK", (4, 39), (4, 39), Helande, "", "febern"), ("LUK", (5, 13), (5, 13), Helande, "", "spetälska"), ("LUK", (5, 25), (5, 25), Helande, "", "ställde"), ("LUK", (6, 10), (6, 10), Helande, "", "hand"), ("LUK", (8, 44), (8, 44), Helande, "Kvinnan", "blöd"), ("LUK", (13, 13), (13, 13), Helande, "Kvinnan", "händer"), ("LUK", (14, 4), (14, 4), Helande, "", "botade"), ("LUK", (17, 14), (17, 14), Helande, "", "rena"), ("LUK", (18, 43), (18, 43), Helande, "", "se "), ("LUK", (22, 51), (22, 51), Helande, "", "öra"),
    ("JHN", (5, 9), (5, 9), Helande, "", "frisk"), ("JHN", (9, 7), (9, 7), Helande, "", "seende"), ("ACT", (3, 7), (3, 8), Helande, "", "fötter"), ("ACT", (9, 18), (9, 18), Helande, "Paulus", "ögon"), ("ACT", (9, 34), (9, 34), Helande, "Aeneas", "steg"), ("ACT", (14, 10), (14, 10), Helande, "", "fötter"), ("ACT", (28, 8), (28, 8), Helande, "", "feber"),
];
/// menyn "Effekterna i scenerna": (namn, bok, kapitel, vers)
pub const VISA: &[(&str, &str, u32, u32)] = &[
    ("Hagel och eld", "EXO", 9, 23), ("Gräshoppor", "EXO", 10, 13), ("Flugor", "EXO", 8, 24), ("Staven blir en orm", "EXO", 7, 10), ("Busken som brinner", "EXO", 3, 2), ("Molnstoden", "EXO", 13, 21), ("Eldstoden", "EXO", 14, 20), ("Havet delas", "EXO", 14, 21), ("Folket går igenom havet", "EXO", 14, 22), ("Vaktlarna", "EXO", 16, 13), ("Vatten ur klippan", "EXO", 17, 6), ("Sinai", "EXO", 19, 16), ("Skyn över tältet", "EXO", 40, 34), ("Jorden öppnar sig", "NUM", 16, 31),
    ("Regnet i Noas tid", "GEN", 7, 11), ("Regnbågen", "GEN", 9, 13), ("Stjärnorna", "GEN", 15, 5), ("Sodom", "GEN", 19, 24), ("Åska och regn", "1SA", 12, 18), ("Elias altare", "1KI", 18, 38), ("Storm i öknen", "1KI", 19, 11), ("Getingar", "JOS", 24, 12), ("Dopet", "MAT", 3, 16), ("Mörkret vid korset", "MAT", 27, 45), ("Jordbävningen", "MAT", 27, 51), ("Den spetälske blir ren", "MRK", 1, 42), ("Flickan uppväcks", "MRK", 5, 42), ("Stormen på sjön", "MRK", 4, 37), ("Härligheten på berget", "MRK", 9, 3), ("Herdarna", "LUK", 2, 9), ("Lasarus", "JHN", 11, 44), ("Himmelsfärden", "ACT", 1, 9), ("Tungor av eld", "ACT", 2, 3), ("Petrus och duken", "ACT", 10, 11),
];
