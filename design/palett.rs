// SEED: den gemensamma paletten. Allt grafiskt (bibliotek, egna former,
// bakgrunder, bubblor) använder bara dessa färger => en sammanhängande stil.
pub const PALETT: &[(&str, u32)] = &[
    ("svart", 0x26201c), ("mork", 0x3b332e), ("gra_mork", 0x6b625b), ("gra", 0x9a918a), ("gra_ljus", 0xcfc8c0), ("vit", 0xfbf7f0),
    ("hud1", 0xfde0c4), ("hud2", 0xf2c299), ("hud3", 0xd99a6c), ("hud4", 0xa8693f), ("hud5", 0x6e4126),
    ("rod_mork", 0xa3262e), ("rod", 0xd93a3a), ("rod_ljus", 0xf0706a), ("rosa", 0xf4a3b5), ("rosa_ljus", 0xfbd3dc), ("magenta", 0xc2407e),
    ("orange_mork", 0xc8601d), ("orange", 0xf28c28), ("orange_ljus", 0xf9b45c), ("gul_mork", 0xd9a11a), ("gul", 0xf7cd3c), ("gul_ljus", 0xfbe58c),
    ("gron_mork", 0x2f6b3a), ("gron", 0x4a9a48), ("gron_ljus", 0x86c35a), ("lime", 0xbddb6a), ("oliv", 0x7f8a3a), ("mint", 0xa9dcc0),
    ("bla_mork", 0x24457a), ("bla", 0x3b74c4), ("bla_ljus", 0x7fb2e5), ("himmel", 0xbfe0f5), ("turkos", 0x2fa3a3), ("turkos_ljus", 0x8ad6d0),
    ("lila_mork", 0x4b3578), ("lila", 0x7b5cb8), ("lila_ljus", 0xb7a3e0),
    ("brun_mork", 0x5a3825), ("brun", 0x8a5a3a), ("brun_ljus", 0xb98a5e), ("sand", 0xe6cf9c), ("sand_ljus", 0xf3e6c4),
];

// Svenska färgord i manus -> palettnamn
pub const FARGORD: &[(&str, &str)] = &[
    ("röd", "rod"), ("rött", "rod"), ("röda", "rod"), ("blå", "bla"), ("blått", "bla"), ("blåa", "bla"),
    ("grön", "gron"), ("grönt", "gron"), ("gröna", "gron"), ("gul", "gul"), ("gult", "gul"), ("gula", "gul"),
    ("svart", "mork"), ("svarta", "mork"), ("vit", "vit"), ("vitt", "vit"), ("vita", "vit"), ("rosa", "rosa"),
    ("lila", "lila"), ("orange", "orange"), ("brun", "brun"), ("brunt", "brun"), ("bruna", "brun"), ("sand", "sand"), ("sandfärgad", "sand"), ("beige", "sand"),
    ("grå", "gra"), ("grått", "gra"), ("gråa", "gra"), ("turkos", "turkos"), ("guld", "gul_mork"), ("silver", "gra_ljus"),
];
