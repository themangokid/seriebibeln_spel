// SEED: scenplan för Luk 10:25–37. Texten skrivs ALDRIG här – varje del pekar bara ut var i versen den börjar
// och vem som talar. Generatorn skär ut exakt bibeltext ur bibel/data/verser.tsv och kontrollerar att allt kommer med.
//
// Talare (ur texten själv): v25 "en laglärd … sa" · v26 "Då sa han [Jesus, svarar]" · v27 "han svarade [laglärd]"
// v28 Jesus · v29 "sa till Jesus" [laglärd] · v30–36 "Då svarade Jesus och sa" – liknelsen är Jesu tal,
// inne i den talar samariten (v35) · v37 "Då svarade han" [laglärd], "Då sa Jesus".
pub enum Del {
    /// berättande text (bibelns berättare)
    Ber(u32, &'static str),
    /// pratbubbla: talare, vers, början
    Tal(&'static str, u32, &'static str),
    /// berättande text som någon säger (liknelse): talare, vers, början
    Las(&'static str, u32, &'static str),
}
pub struct Ruta { pub spec: &'static str, pub scen: &'static str, pub delar: &'static [Del] }
use Del::*;

pub const BOK: &str = "LUK";
pub const KAPITEL: u32 = 10;
pub const VERSER: (u32, u32) = (25, 37);
pub const TITEL: &str = "Den barmhärtige samariten";
pub const FIGURER: &str = "figur: Jesus = man, långt hår, brunt hår, skägg, vit tunika, blå mantel, barhuvad
figur: Laglärd = man, gammal, skägg, lila tunika, grön huvudduk
figur: Mannen = man, sand tunika, barhuvad
figur: Präst = man, vit tunika, vit huvudduk, skägg
figur: Levit = man, brun tunika, brun huvudduk
figur: Samarit = man, rod tunika, svart mantel, vit huvudduk, skägg
figur: Värd = man, gul tunika, barhuvad
figur: Lärjunge = man, sand tunika";

pub const RUTOR: &[Ruta] = &[
    Ruta { spec: "äng", scen: "från vänster: Jesus, Laglärd\n2 lärjungar i bakgrunden", delar: &[Ber(25, "Och se, en laglärd"), Tal("Laglärd", 25, "Mästare, vad ska")] },
    Ruta { spec: "äng", scen: "från vänster: Jesus, Laglärd\nJesus (pekar)", delar: &[Ber(26, "Då sa han till honom:"), Tal("Jesus", 26, "Vad står det skrivet")] },
    Ruta { spec: "äng", scen: "från vänster: Jesus, Laglärd\nLaglärd (fundersam)", delar: &[Ber(27, "Och han svarade och sa:"), Tal("Laglärd", 27, "Du ska älska Herren")] },
    Ruta { spec: "äng", scen: "från vänster: Jesus, Laglärd\nJesus (glad)", delar: &[Ber(28, "Då sa han till honom:"), Tal("Jesus", 28, "Du svarade rätt.")] },
    Ruta { spec: "äng", scen: "från vänster: Jesus, Laglärd", delar: &[Ber(29, "Då ville han rättfärdiga"), Tal("Laglärd", 29, "Och vem är min nästa?")] },
    // v30 är en händelsekedja – tre rutor: överfallet kommer, misshandeln, mannen ligger kvar ensam
    Ruta { spec: "öken, bred", scen: "från vänster: Mannen (går), rövare (arg), rövare (arg)\nrövare håller påk", delar: &[Ber(30, "Då svarade Jesus och sa:"), Las("Jesus", 30, "En man var på väg")] },
    Ruta { spec: "öken, bred", scen: "från vänster: rövare (arg), Mannen (knäböjer, rädd), rövare (arg)\nrövare håller påk\neffekt: smäll vid Mannen", delar: &[Las("Jesus", 30, "som tog av honom kläderna")] },
    Ruta { spec: "öken", scen: "från vänster: Mannen, sten\nMannen (ligger)\nrövare i bakgrunden", delar: &[Las("Jesus", 30, "och lämnade honom där")] },
    Ruta { spec: "öken", scen: "från vänster: Mannen, sten\nMannen (ligger)\nPräst i bakgrunden", delar: &[Las("Jesus", 31, "Och en präst råkade")] },
    Ruta { spec: "öken", scen: "från vänster: Mannen, Levit\nMannen (ligger)\nLevit (förvånad)", delar: &[Las("Jesus", 32, "Och på samma sätt en levit.")] },
    Ruta { spec: "öken", scen: "från vänster: Mannen, Samarit, åsna\nMannen (ligger)\nSamarit (knäböjer)\nSamarit håller olja", delar: &[Las("Jesus", 33, "Men en samarit som var")] },
    Ruta { spec: "by", scen: "från vänster: Samarit, åsna, värdshus\nMannen (sitter) på åsna", delar: &[Las("Jesus", 34, "Sedan lyfte han upp honom")] },
    Ruta { spec: "by", scen: "från vänster: Samarit, Värd, värdshus\nSamarit håller denar", delar: &[Las("Jesus", 35, "Dagen därpå när han"), Tal("Samarit", 35, "Sköt om honom,")] },
    Ruta { spec: "äng", scen: "från vänster: Jesus, Laglärd\nJesus (pekar)", delar: &[Tal("Jesus", 36, "Så, vilken av dessa tre")] },
    Ruta { spec: "äng, kväll", scen: "från vänster: Jesus, Laglärd\nLaglärd (fundersam)", delar: &[Ber(37, "Då svarade han:"), Tal("Laglärd", 37, "Den som visade honom"), Ber(37, "Då sa Jesus till honom:"), Tal("Jesus", 37, "Gå du och gör")] },
];
