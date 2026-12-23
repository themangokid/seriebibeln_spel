# Protokoll: en bok i Bibeln från text till spel

**Målet är spelet för varje bok.** Ingen egen serie görs: serien är skärmbilder ur spelet när boken är klar (spelets "Visa som serie" och `verk scen`). Den gamla seriekedjan används bara som data – seriens plan per vers.

Användarens anvisning 2026-12-05. Markus var ett **test av arbetssättet**; allt som gjordes för Markus görs för
varje bok, genom samma program och samma väg (boken är alltid en parameter). Pilot: **Apostlagärningarna kapitel 1**
→ användaren granskar → protokollet förfinas → resten av Apostlagärningarna → Moseböckerna → övriga berättande böcker.
Poesi, vishet, profetior och brev: markeras nu (bara text eller en talare räcker), görs senare.

Diagrammet (`protokoll.mmd` genereras ur blocket nedan, ritas till `ut/protokoll.html` av `rsk dev/protokoll.rs`):

```mermaid
flowchart TD
  G0["En gång för hela Bibeln<br/>ordlistan byggs ut: föremål, djur, platser i alla 66 böcker<br/>→ vad är återanvändbart (generator) och vad är unikt (recept)"]
  G0 --> A1

  subgraph A["A · Läsa och förstå boken"]
    A1["A1 Läs boken från början till slut<br/>text + talardata + seriens plan<br/>→ bokprotokoll (genereras)"]
    A2["A2 Dela kapitlen<br/>berättelse · tal · bara text"]
    A3["A3 Lista vad boken behöver<br/>roller · platser/orter · föremål (föremålsregistret) · djur<br/>rörelser · effekter · svåra ställen"]
    A4["A4 Sök på nätet och verifiera<br/>orter, arkeologi, kläder, fartyg …<br/>→ FORSKNING.md med källor"]
    A1 --> A2 --> A3 --> A4
  end

  subgraph B["B · Tillgångar (i beroendeordning)"]
    B1["B1 Roller<br/>varje talare och den som handlar: roll + utseende<br/>grupper · röster · djur<br/>Gud syns aldrig · Jesus aldrig spelbar"]
    B2["B2 Platser och orter<br/>platstyp, mark, vatten, inomhus, landmärken<br/>ytor och hinder (sitta, stå på)"]
    B3["B3 Föremål och djur som platshållare<br/>rätt mått och form, inte målade än<br/>återanvändbart → generator · unikt → eget recept"]
    B4["B4 Fysik för tillgångarna<br/>kolliderare · ytor · det som går sönder<br/>vatten, storm, eld, ljus"]
    B1 --> B2 --> B3 --> B4
  end

  subgraph C["C · Handling, tal och regi"]
    C1["C1 Verb → handlingar<br/>nya rörelser i riggen när de saknas"]
    C2["C2 Tal<br/>tal och berättelse delas · rätt talare (talardatan)<br/>bubblor · röster · granskningslista för talare"]
    C3["C3 Regi<br/>texten bestämmer · seriens plan fyller i<br/>otydligt byte → svart bild med berättartext<br/>kamera, scenbyten, syner och liknelser, dramatiska pauser"]
    C1 --> C2 --> C3
  end

  subgraph D["D · Prov utan ögon"]
    D1["D1 Fysik för hela boken: 0 fel<br/>ingen svävar, ingen i vattnet, talaren syns<br/>alla repliker visas, rätt storlek"]
    D2["D2 Texten oförändrad (även mot PDF:en) · talare mot facit<br/>inga Markus-antaganden · budgetar"]
    D3["D3 Spelets bild: texten alltid läsbar och inne i bilden<br/>inga tomma bilder, inga kapade huvuden"]
    D1 --> D2 --> D3
  end

  subgraph E["E · Granskning som Markus"]
    E1["E1 Bild per scen ur spelet, kapitel för kapitel<br/>rätt personer · rätt plats · föremålen syns<br/>storlek, hållning, händer, bubblor"]
    E2["E2 Rätta i tabeller, aldrig per bild<br/>användarens flyttar i spelet blir rader, sedan regler"]
    E3["E3 Referens för bokens viktiga scener"]
    E1 --> E2 --> E3
  end

  M["M · Måla (när fysik och regi håller)<br/>penseln, KLAD som lärare, SVG, tre detaljnivåer<br/>minst tre omgångar · parallellt, en sak i taget"]

  A4 --> B1
  B4 --> C1
  C3 --> D1
  D3 -- fel --> B1
  D3 --> M --> E1
  E2 -- saknas en tillgång --> B1
  E2 -- fel regi --> C1
  E3 --> F["F · Leverans<br/>spelet (manus per bok)<br/>serien = skärmbilder ur spelet<br/>kedjan, logg, FRAMSTEG, incheckning"]
  F --> U{"Användaren granskar<br/>(pilot: Apg 1)"}
  U -- ändringar --> P["Protokollet förfinas"] --> A1
  U -- godkänt --> N["Nästa kapitel / nästa bok"]
```

## Arbetets takt
- **A görs en gång per bok.** B–E görs **kapitel för kapitel** (`kor … BOK K:1-K:999`, `rx dev/scen.rs BOK K:1-K:999`, sekunder i stället för minuter); fysiken för hela boken (`rx dev/fysik.rs 0 BOK`) är provet när alla kapitel är klara.
- **Det som inte ändrats körs inte om:** kedjan hoppar över oförändrade steg; fysiken per bok körs om bara när koden ändrats (kodens hash i `ut/fysik_bocker.tsv`).
- **Bokprotokollet är arbetslistan:** det som saknas (roll, plats, föremål, verb) står där som rader, och raderna försvinner när de är gjorda.

## Steg i detalj (vad, med vilket program, när det är klart)

### En gång för hela Bibeln
| Steg | Program | Klart när |
|---|---|---|
| Inventering av föremål, djur och platser i alla böcker, med antal och böcker | `verk bok BOK` räknar seriens plan för alla 66 böcker (böjningar ihop, namn skilda från saker) på 0,2 s och skriver det i varje bokprotokoll; orden i texten: `spel/gen/ordlista.rs` | varje sak har "återanvändbar" (≥ 3 böcker eller ≥ 10 ställen) eller "unik" |

| Bibeldata offline: personer, platser, händelser och talare (NT) per vers ur fyra öppna källor, jämförda mot varandra och mot seriens plan | `gen/bibeldata.rs` → `lib/bibeldata.sqlite`, uppslag `tools/vers.rs BOK K:V`; platsnamnen till `gen/rollista.rs`; rättelser till seriens plan i `lib/bibeldata_rattelser.tsv`, som `src/las.rs` läser (närvarande person som saknas, samma person två gånger, berg/flod i stället för stad) | 9 s för hela Bibeln; oenigheterna i `ut/bibeldata/RAPPORT.md` |
| Ritkön: vad som ska ritas, i vilken ordning och på vilken nivå (RITPROTOKOLL.md) | `gen/ritko.rs BOK`, sakerna i `src/saker.rs`, titta med `dev/ritbord.rs` | varje sak har nivå och status |

### A · Läsa och förstå
| Steg | Program | Klart när |
|---|---|---|
| A1 Bokprotokoll: kapitel, scener (platsbyten), talare, roller, namn utan roll, nämnda saker, berättande verser utan handling, svåra ställen (död/våld, tecken, röster) | `verk bok BOK` (`src/bokprotokoll.rs`) → `ut/protokoll/BOK.md`; verb och talare i NT även `spel/gen/nt_rapport.rs`, seriens plan ur `gen/scenplan.rs` | genererat, inget skrivet för hand |
| A2 Kapitlens sort: berättelse / tal / bara text | samma | varje kapitel har en sort |
| A3 Behovslista: roller, platser och orter, föremål, djur, rörelser, effekter | samma (`verk bok BOK`: [ ] = saknas) | varje behov har en rad: finns / saknas |
| A4 Sök och verifiera hur det såg ut | WebSearch → `FORSKNING.md` | varje ny tillgång har minst en källa |

### B · Tillgångar
| Steg | Program och frö | Klart när |
|---|---|---|
| B1 Roller och utseende | `gen/rollista.rs`, `design/roller.rs`, `src/utseende.rs`, `src/rigg.rs`, ritordning `design/lager.rs`, `examples/galleri.rs`, `verk led` | alla talare har roll; röster utan kropp; Gud aldrig figur |
| B2 Platser och orter | `design/platser.rs`, `design/serieplats.rs`, `design/bokplats.rs`, `src/plats.rs`; orter ur seriens plan (`ort:`); kartan (M i spelet): `gen/karta.rs` (Natural Earth + platserna i bibeldatan → `src/gen/karta.rs`), ritas av `src/karta.rs`, bilder `cargo run --example karta` (`examples/karta.rs` → ut/karta/), i Chrome `rx dev/karta_sida.rs [BOK]`; vittnena (källorna rå per vers, versindelningen, inventeringen) `rsk gen/vittnen.rs` → ut/vittnen/, ett avsnitt med diff, krockar och resor `rsk tools/vittnen.rs BOK K:V-K:V`; scenbehovet (personer, djur, saker, liv, grafikläge, ms, visningssätt per scen) `rx gen/behov.rs` med antagandena i `design/behov.rs` → ut/behov/; vårt SVG-bibliotek `rsk gen/svgbibliotek.rs` (fröt `design/svgbibliotek.rs`: former ur Fluent/Noto/OpenMoji → `design/recept_svg.rs`, målade av penseln i spelets stil, källor i lib/svg/KREDIT.md); regionen (Nilen för "floden" i Egypten, Faraos hov i vitt linne) `design/region.rs`; IMPROV-Test (egyptisk stad ovanifrån, KLAD-målade hus ur `gen/klad_bak.rs` → ut/klad.bin → förenklade för spelet av `gen/klad_spel.rs` → lib/klad_egypten.bin) `rx gen/improv.rs` → design/banor_improv.txt; snabbt till spelbart `rx dev/spela.rs [bana N | BOK]` (profilen wasmsnabb, inga prov) | varje scen har en plats; samma ort ser likadan ut; kartan ringar bara in platser som versen nämner |
| B3 Föremål och djur (platshållare först: rätt mått och form; målas i steg M när fysik och regi håller) | `design/recept.rs`, `src/pensel.rs`, `src/forankrat.rs`, `verk mala`, `verk ark`, `verk forslag` (rörelserna i fem stilar A–E, animerade i ut/forslag.svg; valen i `design/stilar.rs::VALDA`), `verk nivaer` (samma form nära och fjärran), `verk flimmer bana|BOK K:V` (motiv byter inte form när kameran zoomar eller figuren går), `dev/svep.rs`, `design/mangd.rs`, `design/normalt.rs` (mått), symboler `gen/miljo.rs`, kostnad `gen/ritkostnad.rs`; KLAD som lärare: `gen/klad_bak.rs`, `design/klad_motiv.rs`, `src/klad_drag.rs`, stilar `gen/klad_stil.rs` och `gen/klad_gravyr.rs` | minst tre målningsomgångar; inom budget (`verk mala`); verklig storlek |
| B4 Fysik för tillgångarna | `src/varld.rs` (Rapier), ytor och hinder | står på marken, sitter på något, går sönder där texten säger |

### M · Måla (efter D, före E)
Platshållarna målas när kapitlets fysik och regi håller – annars målas det som sedan flyttas eller tas bort.
Varje sak målas för sig och parallellt (`verk mala SORT`, `dev/svep.rs`), minst tre omgångar, inom budget.

### C · Handling, tal och regi
| Steg | Program och frö | Klart när |
|---|---|---|
| C1 Verb → handlingar, nya rörelser | `src/verb.rs`, `src/rigg.rs`, `verk led` | bokens vanligaste verb har handling |
| C2 Tal | `gen/delning.rs`, talardatan (`gen/talare_ext.rs` → `talare_ext.tsv`), granskningslista `gen/talare_xlsx.rs`, bubblor | alla repliker visas, talaren rätt |
| C3 Regi | `src/regi.rs` (`takter_ur_plan`), `verk takt BOK K:V-K:V`, pauser `design/dramatik.rs`, tid `verk tid` | texten bestämmer, seriens plan fyller i, otydligt → svart bild med text |

### D · Prov utan ögon
| Steg | Program | Klart när |
|---|---|---|
| D1 Fysik för hela boken | `rx dev/fysik.rs 0 BOK` (kör `src/bin/kor.rs`: `kor … BOK alla`) | 0 fel |
| D2 Text, talare, budgetar | `dev/checks/*` (`rx verify`), `examples/bibel.rs`, `examples/tackning.rs`, `dev/checks/markusfritt.rs`, `dev/stada.rs`, `verk mangd`; texten mot den satta PDF:en `gen/bibel_pdf.rs` | allt grönt |
| D2b Spelet i webbläsaren: laddar utan fel, flyter | `rx dev/sida.rs BOK` (JavaScript-fel), `rx dev/prestanda.rs BOK:KAP` (bilder/s, ms i spelet och i ritningen, hur ofta varje lager byts; sidans mätare visas med F), `verk lager BOK K:V-K:V` (vilka lager och delar som byts och varför, utan webbläsare) | inga fel; bilder/s inte sämre än förut; en stilla bild byter inga lager |
| D2c Spelbart: styrning, rörelser, bana | handlingarna i `design/kontroller.rs` (en bit per handling; tangentkartan och hjälptexten genereras, mobilen mappar till samma bitar), rörelserna i `src/rigg.rs` (`verk led`: alla i ett ark), övningsbanan `verk bana` (tangenter som en människa, utan webbläsare), nivåredigeraren (F2; katalogen i `design/katalog.rs`, logiken i `src/redigera.rs`, banor ur skickad text i `design/banor.rs`, prov `verk redigera`) och `rx dev/bana.rs` (i Chrome, skärmbilder i ut/bana/) | varje steg på banan blir rätt rörelse; inga JavaScript-fel; stressbanan (`gen/stressbana.rs`: den stora banan ×10, prov för jämna 144 bilder/s) |
| D2d Spelbara stunder i hela Bibeln | mallarna i `design/nivaer.rs` (vandra, fly, smyga, följa, samla, bära, bygga; ord som väcker dem, strukna ställen), `gen/nivaer.rs` → `src/gen/nivaer.rs`, `lib/nivaer.tsv`, `ut/nivaer/RAPPORT.md`; `verk nivaprov [BOK K:V]` (en enkel spelare klarar nivån) | varje mall går att klara; utgången ändras aldrig (takten väntar, Nästa hoppar över) |
| D3 Spelets bild | samma principer som seriens kontroller hade (texten aldrig utanför bilden, inga kapade huvuden, inga tomma bilder) – **byggs** i `kor` (spelets bilder), förebild: `dev/checks/text.rs`, `dev/checks/text_webblasare.rs`, `dev/checks/djup.rs`, `dev/checks/ljus.rs` | 0 fel |

### E · Granskning som Markus
| Steg | Program | Klart när |
|---|---|---|
| E1 Bild per scen | spelet: `rx dev/scen.rs BOK K:V-K:V [STEG]` (kör `verk scen`, verktyget `src/bin/verk.rs`) → `ut/scen/*.png`, ett kontaktark per kapitel `rsk dev/kontaktark.rs ut/scen` (alla bilder i en granskning), regins spår `REGI_SPAR=1 verk takt|spara …` (subjekt, fokus, grupp, huvudperson, rollerna per scen), `rx dev/sida.rs BOK` (Chrome via `dev/webblasare.rs`); felsökning: `examples/folk.rs`, `examples/ram.rs`, `examples/takter.rs`, `verk spara` | varje scen tittad på: personer, plats, föremål, storlek, hållning, händer, bubblor (checklistan i `dok/arkiv/NASTA-RUNDA.md`) |
| E2 Rätta | tabellerna i `design/`; användarens flyttar i spelet (Tab + WASD) samlas i `Spel::rattelser` – **byggs**: sparas som rader i en rättelsetabell som läggs på manuset | rättelsen är en regel, inte en bild |
| E3 Referens | `rx dev/referenser.rs ny BOK K:V-K:V` → `ut/ref/BOK_K.V-K.V.txt`; kedjan jämför alla referenser i alla böcker på under en sekund (`rx dev/referenser.rs`) | nyckelscenerna låsta |

### F · Leverans
`rx gen/spelare.rs` (spelet + `ut/manus/` via `verk manus`); serien = skärmbilder ur det färdiga spelet ("Visa som serie" per kapitel, `verk scen`); kedjan `dev/make.rs`, `LOGG.md`, `FRAMSTEG.md` (`rx gen/framsteg.rs`), incheckning.

## Avstickare: Ikonverkstan (inte per bok, IKONVERKSTAN.md)

Görs en gång och körs om vid behov: `gen/ikongrupper.rs` (frö `design/ikongrupper.rs`), `gen/ikonstil.rs`, `gen/ikontackning.rs`, `gen/ikongalleri.rs`. Titta och jämföra: `dev/varianter.rs`, `dev/svgark.rs`, `dev/emoji.rs`, `dev/forlaga.rs`.

## Det som inte görs per bok (grunden, redan byggd)
- **Den gamla seriekedjan** (Rust-programmet i roten) görs inte längre som leverans. Den behövs bara som data: `gen/scenplan.rs` → `bibel/manus/bocker` (seriens plan: plats, tid, vilka som är i bild). Dess övriga verktyg står kvar orörda: `gen/bibel_html.rs`, kontrollerna `dev/checks/layout.rs`, `dev/checks/exempel.rs`, `dev/checks/hastighet.rs`, granskningen `dev/testsidor.rs`, `dev/stickprov.rs`, `gen/miljoer.rs`.
- Seriens bokstäver och bredder: `gen/glyfer.rs`, `gen/typsnitt.rs`. Bokförda undantag (ord som syftar på en person, stavningar): `design/syftar.rs` → `ut/undantag/UNDANTAG.md`. Uppsättning och GitHub Actions: `dev/actions.rs` (workflowet), `dev/hamta_kallor.rs` (öppna källor), `dev/data_repo.rs` (det privata repot), se `dok/SATT-UPP.md`. Ikonbiblioteket: `dev/hamta.rs`, `gen/bibliotek.rs`, `gen/uppslag.rs`, `gen/lite.rs`. Redigeraren: `gen/redigerare.rs`. Ett exempelmanus: `gen/bibelscen.rs`.
- Spelets gamla väg: `spel/gen/manus.rs` kompilerar in Markus (startbok i spelet och Markus-referensen). Ska gå samma väg som övriga böcker (`verk manus`) – spärrhaken `dev/checks/markusfritt.rs` håller det från att växa.
- Kontrollen `dev/checks/protokoll.rs` fäller kedjan om ett verktyg i projektet inte står i det här protokollet, eller om en sökväg här inte finns. Dokumenten: `dev/checks/dokument.rs`.

## Regler som gäller i varje steg
- Tecken: bara det texten beskriver (moln, eld, vind, ljus, syner), aldrig en gestalt för Gud eller Anden.
- Död och våld: som texten säger, plus en mildare variant (utan detaljer) för varje händelse; en inställning i spelet byter mellan dem.
- Kända personer: pil över huvudet med namnet, mindre än Jesu pil; utseende ur den äldsta bildtraditionen och tidens normala (B1, med källor).
- Ordalydelsen ändras aldrig; texten på skärmen är det man kan lita på.
- Gud syns aldrig (röst, ljus). Jesus kan aldrig spelas. I GT finns Jesus inte i bild.
- Allt genereras ur tabeller i Rust; inga specialfall per bild eller per bok; bara SVG.
- Mät först; budgetar och om-så-regler i `dok/STRATEGI.md`; avbryt det som tar för lång tid.
- Vem som säger vad i de handlästa verserna: `examples/vem_talar.rs BOK` (en rad per vers).
- WebGL (standard sedan 2026-12-09, spelet är `ut/spelet.html`): `src/bin/webgl_prov.rs`, `dev/webgl_jamfor.rs` `gen/spelare_webgl.rs` (provsidan ut/spelet.html, ritad med `src/webgl.rs`) och `dev/webgl_sida.rs` (provsidan i Chrome med WebGL i mjukvara, via `dev/webblasare_gl.rs`) – spelets bild genom scenlistan (`src/scen.rs`), jämförd bildpunkt för bildpunkt; se `WEBGL.md`. Inget som syns får saknas: `rsk dev/kullning.rs [N]` går igenom bana N och jämför bilden med kullning, utan kullning och den WebGL ritar (kullningen: `bild::sak_i_bild`; prov-läget `KULL=N` i webgl_prov), och bilden med originalmotiven mot den med detaljnivåerna. Detaljnivåer för målade motiv: `gen/lod.rs` (lätta versioner per oktav av skärmstorleken, bevisade mot originalet, → `lib/klad_lod.bin`). Grundsanningen (rad 1, 2026-12-16): BibleData som tredje vittne `rsk gen/bibledata.rs` (körs av gen/bibeldata.rs; personer, titlar och släktskap per vers i lib/bibeldata.sqlite), talarnas rättelser `rsk gen/talare_ratt.rs` → lib/talare_rattelser.tsv (läses av `delning::las_talare` – spelet, manus, proven), planens rättelser `rx gen/plan_ratt.rs` → lib/plan_rattelser.tsv (plats som figur, osäker ort; läses av `las::plan`). Källorna mätta (talarna mot ett andra vittne – TAHOT i GT, MACULA i NT –, täckning per vers, planens oenigheter; ingen verstext) `rsk gen/kallor.rs` → ut/kallor/KALLOR.md, talare_oenighet.tsv. Verben i berättelsen som spelet inte visar (arbetslistan, flest först) `examples/verbluckor.rs`, `design/hand/` (böckerna lästa för hand: `mod.rs`, `MAT.rs`, `MRK.rs`), `src/hand.rs` (formatet), `examples/hand_prov.rs` (provet), `examples/hand_las.rs` (läsunderlag, bara skärmen), `examples/hand_forslag.rs` (förslag för nästa bok), `dev/andra.rs` (ändrar en låst rad och provar), `design/dop.rs`, `src/dop.rs`, `examples/dop_prov.rs` (dopet: vilka 16 verser, och provet att den som döps är ute i vattnet, går upp igen och syns), `gen/dockor.rs` och `gen/dockscener.rs` (KLAD målar inspirationsbiblioteket i rörliga delar; modulerna `gen/docka/`, frö `design/dockor.rs`), `dev/dockor.rs`, `examples/dockark.rs`, `examples/dockscenbild.rs`, `gen/gt_i_nt.rs` (GT-personer som NT bara nämner), `gen/handelser.rs` (vilka verser som är samma händelse), `examples/platsbyten.rs`, `examples/talare_ordning.rs` (repliker där texten säger en annan talare; tak 4), `examples/repliker.rs`, `examples/rollbesattning.rs`, `examples/handlingar.rs`, `gen/macula_subjekt.rs` (MACULA: vem gör verben i NT, vittne där regissören gissar), `examples/macula_prov.rs` (regissören mot MACULA, precision i NT) → ut/verb/LUCKOR.md; kamerans rörelse i filmen (andel tid, meter per minut, hopp) `examples/kamera_prov.rs`. Översikten – hela projektet på en sida (ersätter tavlan, 2026-12-16): `rx ../gen/oversikt.rs` → ut/oversikt/index.html, artifact. Projektkartan för planeringsrundan (whiteboard med två sidor: kartan och dina prompter, ur `../design/projektkarta.rs`, LOGG.md och rapporterna) `rx ../gen/projektkarta.rs` → ut/projektkarta/, skrivs till tavlan med db_write_files. Vem som gör vad (2026-12-16): regissören använder ett namn vid verbet (`regi::strikt_subjekt`) och "han"/"hon"/"de" där bara en kan avses (`regi::pronomen_subjekt`, egennamnen ur bibeldatan `gen/egennamn.rs` → src/gen/egennamn.rs; prov för en mening `examples/prov_pronomen.rs`). Versregistret (2026-12-16, steg 1–3 i `../prompter/PLAN-VERSREGISTER.md`): ett beslut per vers med kvitto (T text, D data, P plan, R reserv, tomt = ärvt), kolumnerna och reglerna i `design/register.rs`, `examples/register.rs` → `register/BOK.tsv` (incheckad: `git diff` visar vilka verser en ändring påverkar) och ut/register/REGISTER.md; beviset att spelets väg ger samma plats och personer i varje vers och att texten spelet visar är bibeltexten bokstav för bokstav (alla 31 170 verser, ingen saknas eller står dubbelt), krav (Gud i bild, Jesus i GT, replik utan talare) och spärrhake (orten saknas, osäker, hoppar). Läget över tiden – bara förslag: `examples/lage.rs` läser varje berättande bok i ordning och håller ett läge per person (i fängelse, död, med versen som kvitto; två med samma namn skiljs genom `gen/vers_personer.rs`), och föreslår var någon står i bild fast texten säger annat → ut/lage/FORSLAG.md, forslag.tsv, handelser.tsv (status Förslag; spelet ändras inte). Resorna (vem gick vart, 2026-12-16: "följa var folk är och vart de går"): målet ur bibeldatans platser per vers (`gen/vers_personer.rs` skriver också ut/lage/vers_platser.tsv och platser.tsv med läge), → ut/lage/resor.tsv; förslag när planens ort i versen efter säger emot resan eller när någon står i bild på en annan ort än dit hen just gick. Reglerna och facit står i `design/lage.rs` (ordlistor per händelse; facit med krav som måste hålla och mål att nå – kedjan stoppar om ett krav brister). Granskning av figurerna i hela Bibeln (samma person två gånger, i bild utan stöd i texten, saknas, Jesus i GT; ingen verstext) `examples/granska_figurer.rs` (`cargo run --profile snabb --example granska_figurer [BOK [K:V-K:V]]`) → ut/granskning/FIGURER.md, spärrhake i kedjan. Alltid en figur vald (Esc släpper, Tab väljer) och textstorleken (T): prov `rx dev/standardfigur.rs`, `dev/titel.rs` (titelskärmen, inställningarna och alla 66 böcker, på filen ensam). Sidans utseende (bokmenyn, menyraden, ⋯ utfällt) som skärmbilder att titta på: `rx dev/sidbild.rs [BOK]`. Spelet på en telefon (pekskärm: joystick, knappar ur `design/kontroller.rs`, tryck, nyp, helskärm, liggande/stående): `dev/mobil.rs`. En figur per person (samma person under två namn = en roll, två med samma namn hålls isär, vers för vers ur bibeldatan): `gen/personer.rs` → `lib/personer.tsv`, prov `dev/personer.rs`. Namnbyten (Abram → Abraham, Saulus → Paulus …): `design/namnbyten.rs`, prov `dev/namnbyten.rs`. Föremålsregistret (varje föremål i hela Bibeln per vers, med antal, berättare/replik och visningssätt; manuella beslut går före): `rsk gen/foremal.rs` med besluten i `../design/foremal.rs` → ut/foremal/ (FOREMAL.md, GRANSKA.md), uppslag `rsk tools/foremal.rs BOK K:V` / `ord korg`. Täckningen (hur mycket som går att visa och arbetslistan, flest scener först): `rsk gen/tackning.rs` → ut/tackning/TACKNING.md. Föremålen ur texten i scenen (bron `src/gen/textsaker.rs`, `las::saker_i`, `Spel::satt_saker`): prov `dev/textsaker.rs`. Triangelbudget per bana: `dev/trianglar.rs` (14–30 000 per bild, högst 50 000; se `../dok/LOSTA-PROBLEM.md`).
- Mätprovet (WebGL-grenen): stegen i `design/matprov.rs` (bana, regn, folk, styrning; ritvägar), körs av `src/matprov.rs` när man väljer Mätprov i menyn; sidan loggar varje bildruta och visar en rapport att kopiera. `dev/matprov_sida.rs` kör det i Chrome, `PROV=1 webgl_prov` nativt.

## Effekterna (2026-12-22)
- Var i Bibeln en effekt syns: `spel/design/effekter.rs`; provas mot texten med `rx dev/effekt_prov.rs`.
- Hur de ritas: `spel/src/effekt.rs` och skuggarna i `spel/gen/effekt_skuggor.rs` (modul till `gen/spelare_webgl.rs`).
- Bilder ur de riktiga scenerna och alla KLAD-scener i Chrome: `rx dev/effekt_bild.rs [SEK] BOK:K:V …`.
- Musen, siktet, zoomen och himlen efter en nattscen, med riktiga musknappar i Chrome: `rx dev/mus_prov.rs`.

### Prov för de generella sakerna (2026-12-23)
- `examples/blick_prov.rs [BOK…]` – ser talaren och den tilltalade på varandra?
- `examples/hack_prov.rs BOK [K:V] [SEK]` – arbetet per bildruta vid 144 bilder/s, de värsta med vers
- `examples/evlik.rs` – kontrollsummor av evangelierna; diffas mellan två grenar (ska vara lika)
- `rx dev/ark.rs BOK` (`examples/ark.rs`) – granskningsark med alla scener, röd ram där något är fel → `ut/granskning/ark-BOK-N.png`
- `rx dev/skarpa_prov.rs SIDA UT [JS]` – skärpan på en låtsad Retina-skärm, i vanlig vy och inzoomat, och när webbläsarens zoom ändras
- `examples/referens_ark.rs BOK MAPP` – varje skriftrulle i en bok med sin riktiga scen, en bild (SVG) per ställe
- `examples/moln_prov.rs [BOK …]` – blir något svart eller får fel ljus? Alla böcker och varje rulle, som sidan ritar
- `examples/ljud_prov.rs` och `dev/upplasning_prov.rs` – uppläsningen följer verserna; tiderna står i `design/upplasning.rs`, sidans del skrivs av `gen/upplasning_js.rs`
- `gen/lank_js.rs` – länken till en vers: `#joh-3-16`, eller `#joh-3-16@4.5` för ett ögonblick
- `examples/versark.rs BOK MAPP` – en bild av varje vers i en handläst bok, med prov av bubblor, drömmar och talare
