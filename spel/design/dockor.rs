// SEED: verkliga mått och hur saker rör sig för dockorna (gen/dockor.rs). Förlagorna är alla ritade i en ruta om 160 enheter,
// så storleken måste sägas här. Det som inte står här får standardvärdet.
/// djuren: (id, cm per enhet, rörelse). Rörelse: 'g' går på fyra ben, 'f' fågel som går, 'v' vingar i luften, 's' slingrar, 'm' simmar, 'h' hoppar, 'k' kryper
pub const DJUR: &[(&str, f32, char)] = &[
    ("sheep", 1.15, 'g'), ("lamb", 0.85, 'g'), ("ram", 1.2, 'g'), ("goat", 1.0, 'g'), ("kid", 0.8, 'g'), ("ox", 1.75, 'g'), ("bull", 1.8, 'g'), ("cow", 1.65, 'g'), ("calf", 1.35, 'g'),
    ("horse", 1.9, 'g'), ("donkey", 1.35, 'g'), ("camel", 2.2, 'g'), ("mule", 1.6, 'g'), ("colt", 1.6, 'g'), ("pig", 1.0, 'g'), ("dog", 0.8, 'g'), ("wolf", 0.95, 'g'), ("fox", 0.7, 'g'),
    ("lion", 1.45, 'g'), ("lioness", 1.35, 'g'), ("young-lion", 1.3, 'g'), ("leopard", 1.15, 'g'), ("bear", 1.6, 'g'), ("deer", 1.4, 'g'), ("badger", 0.6, 'g'), ("elephant", 3.4, 'g'),
    ("hare", 0.45, 'h'), ("mouse", 0.16, 'h'), ("frog", 0.16, 'h'), ("dragon", 2.6, 'g'), ("lizard", 0.3, 'k'), ("turtle", 0.4, 'k'), ("scorpion", 0.15, 'k'), ("louse", 0.12, 'k'),
    ("serpent", 0.9, 's'), ("worm", 0.12, 's'), ("fish", 0.5, 'm'), ("whale", 9.0, 'm'),
    ("dove", 0.38, 'v'), ("eagle", 0.9, 'v'), ("bat", 0.25, 'v'), ("moth", 0.12, 'v'), ("bee", 0.1, 'v'), ("hornet", 0.12, 'v'), ("locust", 0.14, 'v'),
    ("raven", 0.5, 'f'), ("hen", 0.45, 'f'), ("rooster", 0.55, 'f'), ("bird", 0.25, 'f'), ("quail", 0.28, 'f'), ("ostrich", 1.9, 'f'), ("stork", 0.95, 'f'), ("owl", 0.45, 'f'), ("peacock", 0.9, 'f'), ("pelican", 1.1, 'f'), ("heron", 0.9, 'f'), ("bittern", 0.6, 'f'),
];
/// djur där formerna inte går att dela efter läge: en roll per form i förlagans ordning. k kropp, h huvud, s svans, 3/4 ben, v/w bakre/främre
/// vinge (slår upp och ner), x/y vinge åt var sitt håll (djuret ses framifrån)
pub const ROLLER: &[(&str, &str)] = &[("dove", "sssvkwwwhhhk"), ("eagle", "kkkkksssvkwwwwkhhhk"), ("bat", "xxxxyyyykhhhhhhhhkk"), ("moth", "hhhhxxxxxyyyyyxxyykkkkkkhhhh"), ("owl", "hhkkkkkhhhhhhhh333444")];
/// det man håller i: (id, cm per enhet, greppets läge i förlagans ruta, vinkel mot underarmen: None = hålls upprätt)
pub const GREPP: &[(&str, f32, (f32, f32), Option<f32>)] = &[
    ("staff", 1.25, (80.0, 72.0), None), ("rod", 1.05, (80.0, 70.0), None), ("spear", 1.5, (80.0, 82.0), None), ("scepter", 0.95, (80.0, 88.0), None),
    ("sword", 0.72, (80.0, 128.0), Some(100.0)), ("bow", 0.95, (74.0, 80.0), Some(0.0)), ("axe", 0.55, (72.0, 112.0), Some(80.0)), ("hammer", 0.45, (80.0, 118.0), Some(80.0)), ("sickle", 0.42, (92.0, 108.0), Some(70.0)), ("sling", 0.5, (80.0, 60.0), None),
    ("scroll", 0.36, (80.0, 80.0), None), ("book", 0.3, (80.0, 100.0), None), ("tablet", 0.42, (80.0, 100.0), None), ("letter", 0.24, (80.0, 100.0), None),
    ("jar", 0.42, (80.0, 72.0), None), ("pitcher", 0.4, (104.0, 72.0), None), ("basket", 0.42, (80.0, 42.0), None), ("bread", 0.26, (80.0, 90.0), None), ("bowl", 0.28, (80.0, 96.0), None), ("cup", 0.2, (80.0, 92.0), None),
    ("censer", 0.36, (80.0, 24.0), None), ("lamp", 0.24, (80.0, 96.0), None), ("harp", 0.5, (80.0, 110.0), None), ("trumpet", 0.75, (62.0, 118.0), Some(35.0)), ("flute", 0.4, (80.0, 80.0), Some(20.0)), ("tambourine", 0.3, (80.0, 112.0), None),
    ("shield", 0.62, (80.0, 80.0), None), ("grain-sheaf", 0.6, (80.0, 120.0), None), ("net", 0.8, (80.0, 40.0), None), ("coin", 0.05, (80.0, 80.0), None), ("wineskin", 0.32, (80.0, 48.0), None), ("cross", 1.9, (80.0, 60.0), Some(140.0)),
];
/// långa saker i handen: bredden mot höjden (förlagan är ritad tjock för att synas liten); minus = vänd framåt
pub const SMAL: &[(&str, f32)] = &[("staff", -0.5), ("spear", 0.55), ("rod", 0.55), ("scepter", 0.75)];
/// övriga saker: cm per enhet (annars 0.5)
pub const SAKER: &[(&str, f32)] = &[("altar-stone", 1.4), ("altar-gold", 0.9), ("anchor", 1.1), ("ark-bulrushes", 0.7), ("ark-covenant", 1.0), ("ark-noah", 18.0), ("bed", 1.9), ("boat", 5.0), ("ship", 9.0), ("chariot", 1.7), ("coffin", 1.6), ("door", 1.6), ("gate", 3.6), ("furnace", 2.2), ("lampstand", 1.3), ("laver", 1.3), ("manger", 1.0), ("millstone", 0.8), ("pillar", 2.6), ("plow", 1.2), ("seat", 0.7), ("table", 1.2), ("table-showbread", 1.1), ("tent", 2.6), ("throne", 1.3), ("veil", 2.6), ("well", 1.3), ("wheel", 0.9), ("yoke", 0.9), ("reed", 1.4), ("idol", 1.4), ("stone", 0.7), ("grain-sack", 0.7), ("footstool", 0.5)];
/// inspirationsscenerna: (fil, svensk titel) – först händelserna i bibelns ordning, sist begreppen
pub const SCENER: &[(&str, &str)] = &[
    ("eden", "Edens lustgård"), ("noah", "Noas ark"), ("redsea", "Genom Röda havet"), ("leviticus", "Försoningsdagen"), ("numbers", "Kopparormen"), ("deuteronomy", "Mose på berget Nebo"),
    ("joshua", "Jerikos murar"), ("judges", "Gideons facklor"), ("ruth", "Rut plockar ax"), ("david", "David och Goliat"), ("2samuel", "David dansar inför arken"), ("1kings", "Elia på Karmel"),
    ("2kings", "Elia tas upp"), ("1chronicles", "Musik inför arken"), ("2chronicles", "Salomo inviger templet"), ("ezra", "Altaret byggs upp"), ("nehemiah", "Murarna byggs upp"), ("esther", "Ester inför kungen"),
    ("job", "Job och stormvinden"), ("shepherd", "Den gode herden"), ("proverbs", "De två vägarna"), ("ecclesiastes", "Allt har sin tid"), ("song", "Vår i vingården"), ("isaiah", "Jesajas syn"),
    ("jeremiah", "Krukmakarens hus"), ("lamentations", "Jeremia gråter över Jerusalem"), ("ezekiel", "Dalen med benen"), ("daniel", "Daniel i lejongropen"), ("hosea", "Hosea"), ("joel", "Joel: Herrens dag"),
    ("amos", "Amos och lodlinan"), ("obadiah", "Obadja: domen över Edom"), ("jonah", "Jona och den stora fisken"), ("micah", "Svärd till plogbillar"), ("nahum", "Nineves fall"), ("habakkuk", "Väktaren på tornet"),
    ("zephaniah", "Sefanja"), ("haggai", "Bygg upp templet"), ("zechariah", "Ryttaren bland myrtenträden"), ("malachi", "Rättfärdighetens sol"),
    ("nativity", "Jesu födelse"), ("matthew", "Bergspredikan"), ("mark", "Jesus stillar stormen"), ("john", "Lasarus uppväcks"), ("acts", "Pingstdagen"), ("romans", "Trons väg"), ("1corinthians", "Störst är kärleken"),
    ("2corinthians", "En skatt i lerkärl"), ("galatians", "Frihet i Kristus"), ("ephesians", "Hela vapenrustningen"), ("philippians", "Paulus och Silas sjunger i fängelset"), ("colossians", "Kristus över allt"),
    ("1thessalonians", "Herren kommer"), ("2thessalonians", "Stå fasta"), ("1timothy", "En god Kristi stridsman"), ("2timothy", "Rättfärdighetens krona"), ("titus", "Paulus och Titus på Kreta"), ("philemon", "Onesimus återvänder"),
    ("hebrews", "Vår överstepräst"), ("james", "Tro som syns i gärningar"), ("1peter", "Den levande stenen"), ("2peter", "Herrens dag"), ("1john", "Gud är ljus"), ("2john", "Vandra i sanning"), ("3john", "Gajus tar emot de resande"),
    ("jude", "Kämpa för tron"), ("revelation", "Det nya Jerusalem"),
    ("adoption", "Barnaskap"), ("atonement", "Försoningen"), ("covenant", "Förbundet"), ("faith", "Tro"), ("forgiveness", "Förlåtelse"), ("grace", "Nåd"), ("hope", "Hopp"), ("incarnation", "Gud med oss"), ("justification", "Rättfärdiggjord"),
    ("mission", "Till alla folk"), ("peace", "Frid"), ("prayer", "Bön"), ("redemption", "Friköpt"), ("repentance", "Omvändelse"), ("sanctification", "Helgelse"), ("sin", "Synd"), ("trinity", "Treenigheten"), ("union", "Vinstocken och grenarna"),
];
