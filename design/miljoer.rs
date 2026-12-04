// SEED: miljöer som lagerlistor (ritas bakifrån och fram). Höjder är andelar av rutans höjd.
// Nya platser = nya rader här; ritkoden för varje lagertyp finns i src/bakgrund.rs.
#[derive(Clone, Copy, Debug)]
pub enum Lager {
    /// himmel med sol/måne/stjärnor/moln enligt tid och väder; (nedre färg, övre färg)
    Himmel(&'static str, &'static str),
    /// tom bakgrundsfärg (ingen himmel)
    Fyllning(&'static str),
    /// bergskedja: y (fot), höjd, färg, snötoppar
    Berg(f32, f32, &'static str, bool),
    /// rullande kullar: y, amplitud, färg
    Kullar(f32, f32, &'static str),
    /// rad av granar: y, höjd, färg
    Granrad(f32, f32, &'static str),
    /// rad av lövträd: y, höjd, färg
    Lovrad(f32, f32, &'static str),
    /// stadssiluett med fönster: y, höjd
    Skyline(f32, f32),
    /// små hus med tak: y, höjd
    Byhus(f32, f32),
    /// hav till horisonten: y (horisont), y (strandlinje)
    Hav(f32, f32),
    /// dis (luftperspektiv): opacitet, i himlens färg
    Dis(f32),
    /// mark från y och nedåt: färg, ljusare/mörkare band
    Mark(f32, &'static str, &'static str),
    /// väg med mittlinje vid y
    Vag(f32),
    /// slingrande stig
    Stig(&'static str),
    /// grässtrån
    Gras,
    /// blomprickar: färg
    Blommor(&'static str),
    /// stenar i förgrunden
    Stenar,
    /// staket vid y
    Staket(f32),
    /// lyktstolpar
    Lyktor,
    /// brygga ut i vattnet
    Brygga,
    /// åkerrader
    Aker(&'static str),
    /// ladugård
    Ladugard,
    /// vass vid vattenkant
    Vass,
    /// palmer i bakgrunden
    Palmer,
    /// lianer uppifrån
    Lianer,
    /// gravstenar
    Gravstenar,
    /// rad av lertegelhus med platta tak: y (fot), höjd
    Lerhus(f32, f32),
    /// templet: fasad med portik, pelare och trappa: y (fot), höjd
    Tempel(f32, f32),
    /// pelarrad (förgård/pelarhall): y, höjd
    Pelare(f32, f32),
    /// tabernaklet: förgårdens linneförhängen och uppenbarelsetältet bakom: y (fot), höjd
    Tabernakel(f32, f32),
    /// vinrader i perspektiv
    Vinrader,
    /// antikt rum: välvd fönsteröppning i tjock mur (x), med himmel och kullar utanför; nisch med oljelampa; takbjälkar
    Valvrum(f32),
    /// synagoga (efter Magdala/Gamla, 1000-talet f.Kr.–70 e.Kr.): stenhall med pelarrader, stenbänkar i tre steg längs väggarna,
    /// målad puts, mosaikgolv med rosett och ett snidat stenbord i mitten (menora-relief) där skriftrullen läses
    Synagoga,
    /// etableringsbild: antik stad med mur på en kulle (Jerusalem m.fl.), hus som belysta kuber, tempel, väg, olivlundar
    Stadsvy,
    /// flod genom landskapet (Jordan)
    Flodband,
    /// pariserhjul + tält
    Nojesfalt,
    /// slottsmur med torn: y, höjd
    Slottsmur(f32, f32),
    /// grottvalv (mörk ram)
    Grotta,
    /// undervatten: ljusstrålar, bubblor, sjögräs, sandbotten
    Undervatten,
    /// planeter i rymden
    Planeter,
    /// månyta med kratrar vid y
    Manyta(f32),
    /// ---- inomhus ----
    Vagg(&'static str),
    Tapet(&'static str),
    Golv(f32, &'static str, Golvtyp),
    Fonster(f32),
    Dorr(f32),
    Skoltavla,
    Bankrader,
    Bokhyllor,
    Disk(&'static str),
    Koksskap,
    Hyllor,
    Takbalkar,
    Tagfonster,
    Rymdskepp,
    Tavlor,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Golvtyp { Tra, Kakel, Matta, Sten, Metall }

#[derive(Clone, Copy)]
pub struct Miljo {
    pub namn: &'static str,
    /// var fötterna står (andel av höjd)
    pub mark: f32,
    pub inne: bool,
    /// vattenyta för fiskar/båtar (andel av höjd), om miljön har vatten
    pub vatten: Option<f32>,
    pub lager: &'static [Lager],
}

use Golvtyp::*;
use Lager::*;
const HIMMEL: Lager = Himmel("himmel", "bla_ljus");

pub const MILJOER: &[Miljo] = &[
    // ---------- ute ----------
    Miljo { namn: "ang", mark: 0.78, inne: false, vatten: None, lager: &[HIMMEL, Berg(0.55, 0.1, "gra_ljus", false), Dis(0.4), Kullar(0.6, 0.06, "lime"), Lovrad(0.62, 0.06, "gron"), Dis(0.15), Mark(0.72, "gron_ljus", "gron"), Gras, Blommor("gul")] },
    Miljo { namn: "park", mark: 0.8, inne: false, vatten: None, lager: &[HIMMEL, Skyline(0.6, 0.22), Dis(0.35), Lovrad(0.64, 0.16, "gron"), Mark(0.7, "gron_ljus", "gron"), Stig("sand"), Lyktor, Gras] },
    Miljo { namn: "skog", mark: 0.8, inne: false, vatten: None, lager: &[Himmel("mint", "himmel"), Granrad(0.55, 0.22, "gron_mork"), Dis(0.3), Granrad(0.66, 0.3, "gron_mork"), Mark(0.72, "gron", "gron_mork"), Gras] },
    Miljo { namn: "skogsstig", mark: 0.82, inne: false, vatten: None, lager: &[Himmel("mint", "himmel"), Lovrad(0.5, 0.2, "gron_mork"), Dis(0.25), Lovrad(0.64, 0.32, "gron"), Mark(0.7, "gron", "gron_mork"), Stig("brun_ljus"), Stenar, Gras] },
    Miljo { namn: "stad", mark: 0.8, inne: false, vatten: None, lager: &[HIMMEL, Skyline(0.5, 0.3), Dis(0.3), Skyline(0.7, 0.42), Mark(0.72, "gra_ljus", "gra"), Vag(0.9), Lyktor] },
    Miljo { namn: "gata", mark: 0.78, inne: false, vatten: None, lager: &[HIMMEL, Skyline(0.72, 0.55), Mark(0.72, "gra_ljus", "gra"), Vag(0.9)] },
    Miljo { namn: "by", mark: 0.8, inne: false, vatten: None, lager: &[HIMMEL, Kullar(0.55, 0.08, "gron_ljus"), Dis(0.2), Byhus(0.68, 0.2), Lovrad(0.69, 0.12, "gron"), Mark(0.7, "gron_ljus", "gron"), Staket(0.74), Gras] },
    Miljo { namn: "hamn", mark: 0.82, inne: false, vatten: Some(0.66), lager: &[HIMMEL, Byhus(0.55, 0.14), Dis(0.2), Hav(0.56, 0.75), Brygga, Mark(0.76, "brun_ljus", "brun")] },
    Miljo { namn: "bondgard", mark: 0.8, inne: false, vatten: None, lager: &[HIMMEL, Kullar(0.55, 0.06, "lime"), Dis(0.2), Ladugard, Mark(0.68, "gron_ljus", "oliv"), Staket(0.72), Gras] },
    Miljo { namn: "aker", mark: 0.82, inne: false, vatten: None, lager: &[HIMMEL, Lovrad(0.55, 0.08, "gron_mork"), Dis(0.2), Mark(0.58, "gul", "gul_mork"), Aker("gul_mork")] },
    Miljo { namn: "sjo", mark: 0.84, inne: false, vatten: Some(0.68), lager: &[HIMMEL, Granrad(0.55, 0.14, "gron_mork"), Dis(0.25), Hav(0.58, 0.76), Vass, Brygga, Mark(0.76, "gron", "gron_mork"), Gras] },
    Miljo { namn: "strand", mark: 0.8, inne: false, vatten: Some(0.66), lager: &[HIMMEL, Hav(0.6, 0.72), Mark(0.7, "sand_ljus", "sand"), Stenar] },
    Miljo { namn: "hav", mark: 0.8, inne: false, vatten: Some(0.72), lager: &[HIMMEL, Hav(0.6, 1.0)] },
    Miljo { namn: "undervatten", mark: 0.86, inne: false, vatten: Some(0.5), lager: &[Fyllning("bla"), Undervatten] },
    Miljo { namn: "grotta", mark: 0.8, inne: false, vatten: None, lager: &[Fyllning("gra_mork"), Mark(0.72, "gra", "gra_mork"), Stenar, Grotta] },
    Miljo { namn: "slott", mark: 0.82, inne: false, vatten: None, lager: &[HIMMEL, Kullar(0.62, 0.05, "gron_ljus"), Slottsmur(0.74, 0.5), Mark(0.74, "gra_ljus", "gra")] },
    Miljo { namn: "djungel", mark: 0.82, inne: false, vatten: None, lager: &[Himmel("mint", "turkos_ljus"), Lovrad(0.5, 0.3, "gron_mork"), Dis(0.2), Palmer, Lovrad(0.7, 0.36, "gron"), Mark(0.72, "gron", "gron_mork"), Gras, Lianer] },
    Miljo { namn: "trask", mark: 0.84, inne: false, vatten: Some(0.74), lager: &[Himmel("gra_ljus", "mint"), Lovrad(0.55, 0.18, "oliv"), Dis(0.35), Hav(0.62, 0.8), Vass, Mark(0.8, "oliv", "gron_mork")] },
    Miljo { namn: "berg", mark: 0.8, inne: false, vatten: None, lager: &[HIMMEL, Berg(0.62, 0.42, "gra", true), Dis(0.25), Kullar(0.68, 0.06, "gron_ljus"), Mark(0.72, "gron_ljus", "oliv"), Stenar] },
    Miljo { namn: "fjalltopp", mark: 0.78, inne: false, vatten: None, lager: &[Himmel("himmel", "bla"), Berg(0.7, 0.3, "gra_ljus", true), Dis(0.4), Berg(0.9, 0.35, "gra", true), Mark(0.74, "vit", "gra_ljus"), Stenar] },
    Miljo { namn: "oken", mark: 0.8, inne: false, vatten: None, lager: &[Himmel("gul_ljus", "himmel"), Berg(0.6, 0.14, "orange_ljus", false), Dis(0.35), Kullar(0.62, 0.08, "orange_ljus"), Dis(0.15), Palmer, Mark(0.68, "sand", "orange_ljus"), Stenar] },
    Miljo { namn: "oas", mark: 0.82, inne: false, vatten: Some(0.7), lager: &[Himmel("gul_ljus", "himmel"), Kullar(0.6, 0.07, "orange_ljus"), Palmer, Mark(0.66, "sand", "orange_ljus"), Hav(0.68, 0.74)] },
    Miljo { namn: "kyrkogard", mark: 0.82, inne: false, vatten: None, lager: &[Himmel("gra_ljus", "lila_ljus"), Lovrad(0.58, 0.18, "gron_mork"), Dis(0.3), Mark(0.66, "gron", "gron_mork"), Gravstenar, Staket(0.72)] },
    Miljo { namn: "nojespark", mark: 0.82, inne: false, vatten: None, lager: &[HIMMEL, Nojesfalt, Mark(0.72, "sand_ljus", "sand"), Lyktor] },
    Miljo { namn: "sno", mark: 0.78, inne: false, vatten: None, lager: &[Himmel("gra_ljus", "himmel"), Berg(0.6, 0.25, "gra_ljus", true), Granrad(0.66, 0.16, "gron_mork"), Dis(0.2), Mark(0.7, "vit", "gra_ljus")] },
    Miljo { namn: "rymd", mark: 0.82, inne: false, vatten: None, lager: &[Himmel("svart", "lila_mork"), Planeter, Manyta(0.74)] },
    Miljo { namn: "manen", mark: 0.8, inne: false, vatten: None, lager: &[Himmel("svart", "bla_mork"), Planeter, Manyta(0.66)] },
    // ---------- antiken (används automatiskt med "epok: biblisk") ----------
    Miljo { namn: "antik_by", mark: 0.8, inne: false, vatten: None, lager: &[HIMMEL, Berg(0.52, 0.12, "gra_ljus", false), Dis(0.35), Kullar(0.55, 0.07, "oliv"), Lovrad(0.58, 0.05, "oliv"), Dis(0.2), Lerhus(0.68, 0.2), Lovrad(0.69, 0.1, "oliv"), Mark(0.68, "sand_ljus", "sand"), Stig("sand"), Stenar, Gras] },
    Miljo { namn: "synagoga", mark: 0.86, inne: true, vatten: None, lager: &[Vagg("sand_ljus"), Synagoga] },
    Miljo { namn: "stadsvy", mark: 0.95, inne: false, vatten: None, lager: &[HIMMEL, Berg(0.5, 0.16, "gra_ljus", false), Dis(0.35), Kullar(0.56, 0.05, "oliv"), Dis(0.15), Stadsvy] },
    Miljo { namn: "tempel", mark: 0.84, inne: false, vatten: None, lager: &[HIMMEL, Kullar(0.58, 0.05, "oliv"), Dis(0.15), Tempel(0.74, 0.46), Mark(0.74, "sand_ljus", "sand"), Pelare(0.76, 0.5)] },
    Miljo { namn: "tabernakel", mark: 0.82, inne: false, vatten: None, lager: &[HIMMEL, Berg(0.6, 0.22, "brun_ljus", false), Dis(0.2), Mark(0.66, "sand_ljus", "sand"), Tabernakel(0.7, 0.3), Stenar] },
    Miljo { namn: "sinai", mark: 0.82, inne: false, vatten: None, lager: &[Himmel("gra", "gra_mork"), Berg(0.7, 0.62, "brun", false), Dis(0.2), Mark(0.72, "sand_ljus", "sand"), Stenar] },
    Miljo { namn: "galilee", mark: 0.84, inne: false, vatten: Some(0.66), lager: &[HIMMEL, Berg(0.5, 0.1, "gra_ljus", false), Dis(0.3), Kullar(0.5, 0.06, "oliv"), Lovrad(0.53, 0.04, "oliv"), Dis(0.25), Hav(0.56, 0.74), Mark(0.74, "sand_ljus", "oliv"), Stenar, Gras] },
    Miljo { namn: "jordan", mark: 0.8, inne: false, vatten: None, lager: &[HIMMEL, Berg(0.52, 0.12, "gra_ljus", false), Dis(0.35), Kullar(0.56, 0.07, "oliv"), Lovrad(0.6, 0.06, "oliv"), Dis(0.2), Mark(0.66, "sand_ljus", "oliv"), Flodband, Vass, Gras, Stenar] },
    Miljo { namn: "vingard", mark: 0.82, inne: false, vatten: None, lager: &[HIMMEL, Kullar(0.56, 0.06, "oliv"), Dis(0.15), Mark(0.64, "brun_ljus", "oliv"), Vinrader, Gras] },
    Miljo { namn: "antik_stad", mark: 0.82, inne: false, vatten: None, lager: &[HIMMEL, Slottsmur(0.6, 0.3), Dis(0.25), Lerhus(0.66, 0.26), Lerhus(0.72, 0.3), Mark(0.7, "sand_ljus", "sand"), Stenar] },
    Miljo { namn: "antik_rum", mark: 0.78, inne: true, vatten: None, lager: &[Vagg("sand"), Valvrum(0.62), Golv(0.74, "gra_ljus", Sten)] },
    Miljo { namn: "vit", mark: 0.86, inne: false, vatten: None, lager: &[Fyllning("vit")] },
    // ---------- inne ----------
    Miljo { namn: "rum", mark: 0.76, inne: true, vatten: None, lager: &[Vagg("sand_ljus"), Tapet("sand"), Fonster(0.25), Tavlor, Golv(0.74, "brun_ljus", Tra)] },
    Miljo { namn: "sovrum", mark: 0.76, inne: true, vatten: None, lager: &[Vagg("lila_ljus"), Tapet("rosa_ljus"), Fonster(0.6), Tavlor, Golv(0.74, "brun_ljus", Matta)] },
    Miljo { namn: "kok", mark: 0.78, inne: true, vatten: None, lager: &[Vagg("mint"), Koksskap, Fonster(0.62), Golv(0.76, "gra_ljus", Kakel)] },
    Miljo { namn: "skola", mark: 0.8, inne: true, vatten: None, lager: &[Vagg("gul_ljus"), Skoltavla, Golv(0.72, "brun_ljus", Tra), Bankrader] },
    Miljo { namn: "butik", mark: 0.8, inne: true, vatten: None, lager: &[Vagg("vit"), Hyllor, Golv(0.74, "gra_ljus", Kakel), Disk("rod")] },
    Miljo { namn: "kafe", mark: 0.8, inne: true, vatten: None, lager: &[Vagg("brun_ljus"), Tavlor, Fonster(0.15), Golv(0.74, "brun", Tra), Disk("brun_mork")] },
    Miljo { namn: "bibliotek", mark: 0.78, inne: true, vatten: None, lager: &[Vagg("sand"), Bokhyllor, Golv(0.74, "rod_mork", Matta)] },
    Miljo { namn: "kontor", mark: 0.78, inne: true, vatten: None, lager: &[Vagg("gra_ljus"), Fonster(0.2), Fonster(0.62), Golv(0.74, "bla_ljus", Matta)] },
    Miljo { namn: "vind", mark: 0.78, inne: true, vatten: None, lager: &[Vagg("brun_ljus"), Takbalkar, Golv(0.74, "brun", Tra)] },
    Miljo { namn: "tag", mark: 0.8, inne: true, vatten: None, lager: &[Vagg("gra_ljus"), Tagfonster, Golv(0.76, "gra", Metall)] },
    Miljo { namn: "rymdskepp", mark: 0.8, inne: true, vatten: None, lager: &[Vagg("gra_mork"), Rymdskepp, Golv(0.76, "gra", Metall)] },
    Miljo { namn: "hall", mark: 0.78, inne: true, vatten: None, lager: &[Vagg("sand_ljus"), Dorr(0.2), Dorr(0.65), Tavlor, Golv(0.74, "gra_ljus", Sten)] },
];

pub struct Tid { pub namn: &'static str, pub tona: Option<(&'static str, f32)>, pub himmel: Option<(&'static str, &'static str)>, pub natt: bool }
pub const TIDER: &[Tid] = &[
    Tid { namn: "dag", tona: None, himmel: None, natt: false },
    Tid { namn: "morgon", tona: Some(("orange_ljus", 0.18)), himmel: Some(("gul_ljus", "himmel")), natt: false },
    Tid { namn: "kvall", tona: Some(("orange", 0.28)), himmel: Some(("orange_ljus", "rosa")), natt: false },
    Tid { namn: "natt", tona: Some(("bla_mork", 0.55)), himmel: Some(("bla_mork", "svart")), natt: true },
];

/// Årstider färgar om mark och träd (även trädobjekt i rutan).
pub struct Arstid { pub namn: &'static str, pub krona: &'static [&'static str], pub mark: Option<(&'static str, &'static str)>, pub sno: bool, pub kala: bool }
pub const ARSTIDER: &[Arstid] = &[
    Arstid { namn: "sommar", krona: &["gron", "gron_ljus"], mark: None, sno: false, kala: false },
    Arstid { namn: "var", krona: &["lime", "gron_ljus"], mark: Some(("lime", "gron_ljus")), sno: false, kala: false },
    Arstid { namn: "host", krona: &["orange", "rod", "gul_mork", "orange_mork"], mark: Some(("oliv", "brun_ljus")), sno: false, kala: false },
    Arstid { namn: "vinter", krona: &["vit", "gra_ljus"], mark: Some(("vit", "gra_ljus")), sno: true, kala: true },
];

/// Väder läggs ovanpå allt (utom bubblor).
pub const VADER: &[&str] = &["klart", "molnigt", "regn", "sno", "dimma", "aska", "blast"];
