//! Frö: vårt eget SVG-bibliotek (gen/svgbibliotek.rs → design/recept_svg.rs). En rad per motiv: källa, höjd, vänd, ton.
//! Formerna hämtas ur öppna samlingar (bara npm/GitHub; licensen står på raden och i lib/svg/KREDIT.md) och målas sedan
//! av penseln med samma valörer och tusch som allt annat i spelet – så stilen blir spelets, inte källans.
//! Källor: "fluent:NAMN" = Microsoft Fluent Emoji Flat (MIT, kalla/@iconify-json__fluent-emoji-flat), "noto:NAMN" =
//! Google Noto Emoji (Apache-2.0, kalla/@iconify-json__noto), "openmoji:NAMN" (CC BY-SA 4.0, tillåtet 2026-12-10).

pub struct Bild {
    /// motivets namn i spelet (det som står i mängdtabellen och platstyperna)
    pub namn: &'static str,
    /// källor i ordning; den första som finns och klarar kontrollen används
    pub kallor: &'static [&'static str],
    /// höjd i cm (verklig storlek)
    pub hojd: f32,
    /// spegla så att motivet tittar åt höger
    pub spegla: bool,
    /// ton: None = källans färger, dämpade mot spelets jordfärger; Some((nyans°, mättnad)) = allt i en ton med källans valörer
    pub ton: Option<(f32, f32)>,
    /// varianter (penseln målar dem med små skillnader i färg och form)
    pub varianter: usize,
}
const fn b(namn: &'static str, kallor: &'static [&'static str], hojd: f32, spegla: bool, ton: Option<(f32, f32)>) -> Bild { Bild { namn, kallor, hojd, spegla, ton, varianter: 2 } }

pub const BILDER: &[Bild] = &[
    // fåglar och djur vid floden (2 Mos 2; liv i bakgrunden enligt design/behov.rs)
    b("häger", &["fluent:flamingo", "noto:flamingo"], 110.0, false, Some((40.0, 0.06))), // flamingons form, hägerns vita/grå ton
    b("anka", &["fluent:duck", "noto:duck"], 40.0, false, None),
    b("fisk", &["fluent:fish", "noto:fish"], 35.0, false, None),
    b("åsna", &["fluent:donkey", "noto:donkey"], 125.0, false, None),
    b("oxe", &["fluent:ox", "noto:ox"], 150.0, false, None),
    b("vattenbuffel", &["fluent:water-buffalo", "noto:water-buffalo"], 150.0, false, None),
    b("katt", &["fluent:cat", "noto:cat"], 30.0, false, None),
    b("kamel", &["fluent:camel", "noto:camel"], 200.0, false, None),
    b("get", &["fluent:goat", "noto:goat"], 80.0, false, None),
    b("tacka", &["fluent:ewe", "noto:ewe"], 80.0, false, None),
    b("duva", &["fluent:dove", "noto:dove"], 30.0, false, None),
    b("örn", &["fluent:eagle", "noto:eagle"], 80.0, false, None),
    b("orm2", &["fluent:snake", "noto:snake"], 40.0, false, None),
    b("groda", &["fluent:frog", "noto:frog"], 12.0, false, None),
    // tredje omgången (2026-12-15, ikoner som syns i flest scener): helfigurer; lejon, varg och björn finns bara som ansikten
    b("häst", &["fluent:horse", "noto:horse"], 160.0, false, None),
    b("hund", &["fluent:dog", "noto:dog"], 55.0, false, None),
    b("svin", &["fluent:pig", "noto:pig"], 70.0, false, None),
    b("tupp", &["fluent:rooster", "noto:rooster"], 40.0, false, None),
    b("rulle", &["fluent:scroll", "noto:scroll"], 30.0, false, None),
    // växter och saker
    b("lotus", &["fluent:lotus", "noto:lotus"], 45.0, false, None),
    b("amfora", &["fluent:amphora", "noto:amphora"], 70.0, false, None),
    b("tunnbröd", &["fluent:flatbread", "noto:flatbread"], 20.0, false, None),
];
