// Versregistret (prompter/PLAN-VERSREGISTER.md, planerat 2026-12-09, påbörjat 2026-12-16): ett beslut per vers, med
// kvitto. Steg 1–3 i planen: kolumnerna (vad spelet bestämmer per vers och var det räknas i dag), registret utan ändrat
// beteende (byggt ur samma `las::takter` som spelets manus), reglerna med spärrhake och facit. Spelet läser inte
// registret än (steg 5) – det visar vad spelet redan gör och varför.

/// Källorna, i den ordning de ska gälla (planen steg 4; i dag avgör regissörens egen ordning, kvittot visar vilken som vann)
pub const KALLOR: &[(char, &str)] = &[
    ('F', "facit: granskat av dig, låst (lib/register_facit.tsv)"),
    ('T', "texten: ord i versen (\"gick till\", \"i båten\") eller berättarens föremål"),
    ('D', "öppna data: bibeldatan (ort, personer) och talardatan"),
    ('P', "seriens plan (../bibel/manus/bocker)"),
    ('A', "ärvt: samma scen, samma värde som versen före (tomt fält i registret)"),
    ('R', "reserv: avsnittets eller bokens plats, dag när planen saknas"),
];

/// Kolumnerna: (namn, vad, var det räknas i dag, möjliga kvitton)
pub const KOLUMNER: &[(&str, &str, &str, &str)] = &[
    ("scen", "scenens nummer i boken; ny scen = ny plats", "src/regi.rs takter_ur_plan (H::Plats först i takten)", "T P R"),
    ("plats", "platssorten som ritas (stad, öken, sjöstrand …)", "src/regi.rs plats_byte/plats_ur/serieplats, src/regi.rs regional", "T P R A"),
    ("ort", "orten (Jerusalem, Babel); \"?\" = osäker; A = ärvd där planens ort kom ur en replik", "src/las.rs plan (Plan::ort, Plan::ort_regel), lib/bibeldata_rattelser.tsv", "D P A ?"),
    ("tid", "tid på dygnet som spelet visar (dag, morgon, kväll/natt)", "src/regi.rs tid_i, tid_ur_texten (Takt::kvall, Takt::tid_kvitto)", "T A P R"),
    ("i_bild", "personerna i bild i scenen", "src/regi.rs scenens_roller (planens figurer eller texten)", "P T"),
    ("talare", "vem som talar i versen", "src/delning.rs las_talare + lib/talare_rattelser.tsv", "D"),
    ("saker", "föremålen berättaren nämner (sort*antal)", "spel/gen/foremal.rs → src/gen/textsaker.rs → Plan::saker", "T"),
    ("kommer", "resan: de som kommer gående in i en ny scen (\"X drog till Y\")", "src/regi.rs reser → H::Anlander, src/lib.rs", "T"),
    ("gor", "vad: regissörens handlingar i versen; kvitto T = subjektet står med namn vid verbet, P = han/hon/de som bara kan vara en person, D = talardatan (meningen som leder in en replik), G = gissat, R = texten rättade gissningen", "src/regi.rs subjekt, strikt_subjekt, strikt_objekt, fran_verb", "T G"),
    ("undantag", "verser där ett bokfört undantag (design/syftar.rs) användes", "design/syftar.rs", "U"),
    ("relativ_bort", "verb direkt efter 'som' om någon som inte är en roll ('alla dem som kom'): visas inte", "src/regi.rs", "T"),
    ("doda_utan_offer", "'dödade', 'slog', 'grep' där den det gäller inte nämns i satsen: ingen gissad person läggs ner, slås eller grips", "src/regi.rs", "T"),
    ("regelsubjekt", "satser där frasreglerna fick subjektet ur texten (namn eller grupp) i stället för gissningen", "src/regi.rs regler + strikt_subjekt", "T"),
    ("objekt", "verb vars objekt (vem det riktas mot) texten säger med ett namn", "src/regi.rs strikt_objekt", "T"),
    ("subjekt", "antal verb med subjekt ur texten (T) och gissade (G), och där texten rättade gissningen (gissning→texten)", "src/regi.rs Takt::subjekt", "T G"),
    ("forslag", "förslag från läget över tiden (inget beslut)", "examples/lage.rs → ut/lage/forslag.tsv", "–"),
];

/// Reglerna som kollar varje vers: (namn, vad, krav). Ett krav måste vara 0; de andra har ett tak (TAK) som bara får gå ner.
pub const REGLER: &[(&str, &str, bool)] = &[
    ("texten_annan", "texten spelet visar är inte bibeltexten bokstav för bokstav (delarna ihop mot verser.tsv)", true),
    ("vers_saknas", "en vers saknas, finns två gånger eller står i fel ordning i spelet", true),
    ("spelet_annat", "spelet (manus-texten genom regissören) ger en annan plats eller andra personer än registret", true),
    ("gud_i_bild", "Gud i bild (får aldrig ske: röst och ljus)", true),
    ("jesus_i_gt", "Jesus i bild i Gamla testamentet", true),
    ("talare_tom", "en replik utan talare", true),
    ("plats_reserv", "en ny scen vars plats bara är en reserv (ingen text, ingen plan)", false),
    ("ort_saknas", "ingen ort för versen", false),
    ("ort_osaker", "orten är osäker (planen säger en, bibeldatan hittar den inte)", false),
    ("ort_hopp", "orten hoppar mer än HOPP_KM från versen före, och berättaren varken nämner den nya orten eller säger att någon går (berättande böcker)", false),
    ("subjekt_rattat", "texten sa någon annan än regissörens gissning (rättat; visas för granskning)", false),
    ("forslag", "versen ligger i en scen med ett förslag från läget över tiden", false),
];

/// Hopp på kartan: två städer längre isär än så här, eller ett landområde (dess mitt) längre än HOPP_KM_OMRADE
pub const HOPP_KM: f64 = 30.0;
pub const HOPP_KM_OMRADE: f64 = 150.0;
/// ord som säger att någon går eller förs någonstans (då är ett hopp i orten väntat)
pub const RORELSE: &[&str] = &["gick", "kom", "drog", "for", "reste", "vände", "återvände", "flydde", "begav", "seglade", "vandrade", "förde", "fördes", "ledde", "sände", "tågade", "red", "steg", "kommit", "gått", "dragit", "rest", "flytt", "drev", "jagade", "tog", "hämtade", "följde", "ut", "upp", "ner"];

/// Spärrhaken: taket per regel, satt efter första körningen 2026-12-16. Får bara sänkas (när något rättas).
pub const TAK: &[(&str, usize)] = &[
    ("plats_reserv", 0),
    ("ort_saknas", 6825),
    ("ort_osaker", 465),
    // 287 → 137 (2026-12-16): orten ärvs där planens ort kom ur en replik eller för tidigt (src/las.rs)
    ("ort_hopp", 137),
    // förslagen är inga fel: verktyget får hitta fler när det blir bättre – inget tak
    ("forslag", usize::MAX),
    // rättningar är inga fel – de visar var regissören gissade fel förut
    ("subjekt_rattat", usize::MAX),
];
