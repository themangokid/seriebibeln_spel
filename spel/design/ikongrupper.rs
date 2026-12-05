// SEED: hur ikonerna i kalla/ grupperas (spel/gen/ikongrupper.rs). Ingen ikon tas bort: moderna hamnar i arkivet.
// Emojier grupperas efter emojibase-undergrupp (svenska namn och taggar), övriga ikonsamlingar efter ordet i namnet.
// Grupper: "biblisk" (fanns troligen), "kontrollera" (undergruppen har båda sorter: ordlistorna avgör, annars en människa),
// "modern" (arkivet), "människor", "uttryck", "symbol" (tecken, flaggor, pilar – inga föremål).

/// samlingar med gränssnittsikoner (knappar, symboler): utan ett ord ur listorna blir de "gränssnitt", inte "kontrollera"
pub const GRANSSNITT: &[&str] = &["mdi", "ph", "fa6-solid", "healthicons"];
/// emojibase-undergrupp → grupp ("kontrollera" = ordlistorna nedan avgör)
pub const UNDERGRUPP: &[(&str, &str)] = &[
    ("animal-mammal", "biblisk"), ("animal-bird", "biblisk"), ("animal-amphibian", "biblisk"), ("animal-reptile", "biblisk"),
    ("animal-marine", "biblisk"), ("animal-bug", "biblisk"), ("plant-flower", "biblisk"), ("plant-other", "biblisk"),
    ("food-fruit", "biblisk"), ("food-vegetable", "kontrollera"), ("food-prepared", "kontrollera"), ("food-asian", "modern"),
    ("food-marine", "kontrollera"), ("food-sweet", "kontrollera"), ("drink", "kontrollera"), ("dishware", "kontrollera"),
    ("place-map", "modern"), ("place-geographic", "biblisk"), ("place-building", "kontrollera"), ("place-religious", "kontrollera"),
    ("place-other", "kontrollera"), ("transport-ground", "modern"), ("transport-water", "kontrollera"), ("transport-air", "modern"),
    ("hotel", "modern"), ("time", "kontrollera"), ("sky-weather", "biblisk"), ("event", "kontrollera"), ("award-medal", "modern"),
    ("sport", "modern"), ("game", "modern"), ("arts-crafts", "kontrollera"), ("clothing", "kontrollera"), ("sound", "kontrollera"),
    ("music", "modern"), ("musical-instrument", "kontrollera"), ("phone", "modern"), ("computer", "modern"), ("light-video", "kontrollera"),
    ("book-paper", "kontrollera"), ("money", "kontrollera"), ("mail", "modern"), ("writing", "kontrollera"), ("office", "modern"),
    ("lock", "kontrollera"), ("tool", "kontrollera"), ("science", "modern"), ("medical", "modern"), ("household", "kontrollera"),
    ("other-object", "kontrollera"),
];
/// undergrupper som börjar så här är människor, uttryck eller tecken (inga föremål)
pub const PREFIX: &[(&str, &str)] = &[
    ("person", "människor"), ("family", "människor"), ("hand", "människor"), ("body", "människor"), ("hair", "människor"), ("skin", "människor"),
    ("face", "uttryck"), ("cat-face", "uttryck"), ("monkey-face", "uttryck"), ("heart", "uttryck"), ("emotion", "uttryck"),
    ("flag", "symbol"), ("country", "symbol"), ("subdivision", "symbol"), ("arrow", "symbol"), ("religion", "symbol"), ("zodiac", "symbol"),
    ("av-symbol", "symbol"), ("gender", "symbol"), ("math", "symbol"), ("punctuation", "symbol"), ("currency", "symbol"), ("other-symbol", "symbol"),
    ("keycap", "symbol"), ("alphanum", "symbol"), ("geometric", "symbol"), ("transport-sign", "symbol"), ("warning", "symbol"),
];
/// ord (svenska etiketter/taggar och engelska ikonnamn) som säger att saken fanns på biblisk tid
pub const ANTIKT: &[&str] = &[
    "bröd", "vin", "druv", "olja", "oliv", "fikon", "dadel", "honung", "mjölk", "ost", "fisk", "lamm", "kött", "säd", "vete", "korn", "linser", "bönor", "lök", "vitlök", "gurka", "melon", "granatäpple",
    "lampa", "levande ljus", "ljus", "eld", "fackla", "skriftrulle", "rulle", "bok", "pergament", "fjäderpenna", "mynt", "pengapåse", "silver", "guld",
    "svärd", "kniv", "dolk", "sköld", "båge", "pil", "spjut", "yxa", "hammare", "spik", "kedja", "rep", "nyckel", "lås", "våg", "timglas", "krona", "spira",
    "harpa", "lyra", "trumpet", "horn", "trumma", "cymbal", "flöjt", "tält", "korg", "kruka", "amfora", "kanna", "skål", "bägare", "kalk", "sked", "pall",
    "båt", "segelbåt", "kanot", "åra", "nät", "sandal", "mantel", "klänning", "kimono", "slöja", "sjal", "ring", "halsband", "pärla", "ädelsten",
    "hus", "hydda", "slott", "borg", "tempel", "pelare", "brunn", "mur", "port", "sten", "berg", "öken", "ö", "vulkan", "dal",
    "sword", "dagger", "shield", "bow", "arrow", "spear", "axe", "hammer", "scroll", "crown", "chalice", "goblet", "amphora", "jug", "vase", "pot", "basket",
    "tent", "camel", "donkey", "horse", "ox", "cow", "bull", "sheep", "ram", "goat", "lamb", "lion", "eagle", "dove", "raven", "fish", "snake", "serpent",
    "olive", "wheat", "grape", "fig", "wine", "bread", "oil", "lamp", "candle", "torch", "harp", "lyre", "trumpet", "horn", "drum", "altar", "pillar",
    "temple", "well", "boat", "ship", "sail", "oar", "net", "anchor", "chariot", "wheel", "coin", "ring", "necklace", "gem", "sandal", "robe", "cloak",
    "staff", "rod", "sling", "stone", "rock", "mountain", "tree", "palm", "cedar", "vine", "flower", "lily", "fire", "flame", "cloud", "rain", "star", "moon", "sun",
];
/// ord som säger att saken är modern (arkivet), går före ANTIKT
pub const MODERNT: &[&str] = &[
    "bil", "buss", "tåg", "spårvagn", "flyg", "helikopter", "raket", "motor", "cykel", "skoter", "taxi", "polis", "ambulans", "brandbil", "lastbil", "traktor",
    "telefon", "mobil", "dator", "tangentbord", "mus", "skrivare", "tv", "radio", "kamera", "video", "film", "cd", "dvd", "diskett", "batteri", "kontakt", "glödlampa", "elektr",
    "pizza", "hamburgare", "korv", "pommes", "popcorn", "glass", "kaffe", "te", "läsk", "öl", "cocktail", "sushi", "nudlar", "taco", "burrito", "smörgås", "croissant", "bagel", "våffla", "pannkaka",
    "napp", "nappflaska", "plast", "pistol", "gevär", "bomb", "satellit", "robot", "atom", "mikroskop", "teleskop", "magnet", "sax", "paraply", "glasögon", "slips", "jeans", "kostym", "bikini", "keps", "sneaker", "högklackat",
    "car", "bus", "train", "tram", "plane", "airplane", "helicopter", "rocket", "engine", "bike", "bicycle", "motorcycle", "truck", "tractor", "tank", "submarine",
    "phone", "smartphone", "computer", "laptop", "keyboard", "mouse", "printer", "tv", "television", "radio", "camera", "video", "film", "disc", "battery", "plug", "bulb", "electric", "wifi", "bluetooth", "usb",
    "gun", "pistol", "rifle", "revolver", "bullet", "bomb", "grenade", "missile", "laser", "robot", "atom", "satellite", "microscope", "telescope", "magnet", "rocket",
    "pizza", "burger", "hamburger", "hotdog", "fries", "popcorn", "coffee", "soda", "cocktail", "beer", "sushi", "noodles", "taco",
    "glasses", "sunglasses", "tie", "jeans", "suit", "bikini", "cap", "sneaker", "high-heel", "umbrella", "scissors", "clock", "watch", "alarm", "credit", "card", "dollar", "euro", "yen", "bitcoin", "barcode", "qr",
];
