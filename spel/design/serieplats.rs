//! Frö: seriens platssorter (bibel/manus/bocker, "ruta: SORT, …", gjorda av gen/scenplan.rs för hela Bibeln) → spelets
//! platser (design/platser.rs). Seriens plan går före bokens reservplats; att texten säger att någon går till en plats går först.
pub const SERIEPLATS: &[(&str, &str)] = &[
    ("rymd", "rymd"), ("ang", "äng"), ("aker", "åker"), ("oken", "öken"), ("sinai", "berg"), ("berg", "berg"),
    ("stad", "stad"), ("stadsvy", "stad"), ("antik_stad", "stad"), ("antik_by", "stad"), ("rum", "hus"),
    ("tabernakel", "templet"), ("tempel", "templet"), ("synagoga", "synagoga"), ("hav", "havet"), ("jordan", "flod"),
    ("grotta", "grav"), ("vingard", "örtagård"), ("galilee", "sjöstrand"), ("strand", "sjöstrand"), ("sjo", "på sjön"),
];
pub fn spelplats(sort: &str) -> Option<&'static str> { SERIEPLATS.iter().find(|x| x.0 == sort).map(|x| x.1) }
