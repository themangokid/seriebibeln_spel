# serieverk – stående anvisningar (läs först, varje session)

Detta är användarens anvisningar samlade på ett ställe, så att han aldrig behöver upprepa sig.
Ny anvisning från användaren → skriv in den här samma tur (med datum). Varje tur → en rad i `LOGG.md`.

## Vad projektet är
Hela Bibeln, ord för ord och med rätt talare, som spel (och film); serien är skärmbilder ur spelet (`spel/`: Rust → wasm, SVG, Rapier-fysik).
Markus är spelbar; målet är **hela Bibeln** – allt byggs för att fungera för alla 66 böcker.

## Får aldrig brytas
- Ändra ALDRIG ordalydelse eller något i källan (srb_bibeln/usx/*/chNNN.txt, kallor/USX_1/*.usx, books.tex), inte ens tillfälligt.
- Återge ALDRIG anfangsord som versaler.
- Bibeltexten är upphovsrättsskyddad, men användaren har tillstånd att använda den (2026-12-06). Publicera den ändå inte som artifact utan att han ber om det; filer lämnas med SendUserFile.
- Repot `seriebibeln_spel` är publikt tills vidare (2026-12-06: "public for a while and then close it") – annars når jag det inte. KLAD får användas för indie och icke-kommersiellt bruk; lägg aldrig ut KLAD-binären som release.
- Gud kan man inte se, han får inte vara i bild (röst/ljus).
- Jesus ska INTE kunna väljas att spela som. I GT finns Jesus inte i bild (bara röst, `design/bokplats.rs`).
- Rätt talare är det viktigaste av allt.
- Bara SVG, inga pixlar sparade (PNG bara för att titta). ALDRIG rita i pixlar: spelet är i vektorer. Ikoner stiliseras som vektorer i Rust (`spel/gen/ikonstil.rs`), KLAD bara som lärare på ett urval.
- Allt genereras; inga specialfall per bild eller per bok.
- rx/rsk: bara Rust, generatorer, ingen handskriven JS/CSS/HTML/JSON/bash. JS-bibliotek får bara sökas efter, aldrig användas.

## Arbetssätt (användarens ord, 2026-12)
- **Extremt effektivt, men inte slarvigt** (2026-12-05). Att lägga till saker som hela Bibeln senare använder är INTE ineffektivt. Det farliga är det som inte går att automatisera: varje tillägg ska vara generellt, i tabeller och kedjat, så att påsen kan knytas ihop och resten av Bibeln göras snabbt. Fråga för varje tillägg: går det här att köra för alla 66 böcker utan att jag rör det igen?
- **Generella rx-program för hela Bibeln, inte Markus-lösningar.** Boken är alltid en parameter (`verk BOK …`, `kor … BOK`, `dev/scen.rs BOK K:V`). Spärrhaken `dev/checks/markusfritt.rs` får inte gå upp.
- Färdiga kompilerade verktyg som styrs av parametrar och kedjas med rx-skript – inte omkompilering, inte engångsskript.
- **Snabbt till spelbart** (2026-12-10: "skapa och uppdatera filerna snabbare … bara kompilera vissa delar"): `rx dev/spela.rs [bana N | BOK]` bygger bara sidan (wasm utan länktidsoptimering, profilen `wasmsnabb`), WebGL-sidan och zippen – ~5 s efter en kodändring, ~7 s efter en ändring i en bana – och tar en skärmbild om man vill. Manus görs bara om med `MANUS=1`. Bildtakten mäts aldrig på det bygget (titeln säger det). Hela kedjan `rx dev/make.rs` (LTO-bygget och alla prov, ~1,5 min) körs före sammanslagning och före varje zip som ska mätas.
- Mät först. Avbryt det som tar för lång tid. Tre saker är oacceptabla: gigabyte data, extrem bygg-/renderingstid, ett segt spel. Budgetar och om-så-regler: `STRATEGI.md`.
- Kolla processer då och då; inga osnabba eller fladdrande loopar.
- Sök på nätet och verifiera källor innan en ny lösning byggs.
- Iterera över tid; överarbeta inte en bild. Minst tre omgångar per motiv när det målas.
- **Markus var ett test, inte målet** (2026-12-05): allt som gjordes för Markus (fysik, granskning, platser, föremål) görs för varje kapitel som går att visa. Arbetssättet följer `spel/PROTOKOLL.md`: Moseböckerna först, poesi markeras och görs senare (bara text räcker), varje bok läses från början till slut, allt som behövs inventeras, söks upp och byggs (återanvändbart → generator, unikt → eget recept).
- **Texten bestämmer, sedan seriens plan.** Blir bilden fel står ändå texten på skärmen – den kan man lita på. Otydligt byte av plats → svart bild med berättartext.
- **Målet är spelet för varje bok** (2026-12-05). Ingen egen serie: serien är skärmbilder ur spelet när boken är klar. Den gamla seriekedjan används bara som data (seriens plan).
- Protokollet: `spel/PROTOKOLL.md` (diagram: `rsk dev/protokoll.rs`). Pilot: Apostlagärningarna kapitel 1; ingen bok börjar utan protokollet.
- Använd /rx och /rsk för allt eget arbete.
- **Ikonverkstan** (tidigare Bildoptimering, 2026-12-05): en avstickare, inget protokoll – görs en gång, körs om vid behov, upprepas inte per bok – uppsökning online (var finns info och bilder, inte kopiera listor), måla på förlagan (original → målat → original, jämfört i siffror) (ibland behövs ingen förlaga: rita från början eller gör något eget; en förlaga är ändå bra att utgå från för att veta ungefär vad som ska göras – inspiration, inte facit), resultat in i receptabellerna. Även: texten mer mänsklig (hur folk beskriver scenerna), film där det inte går att spela ("jorden" → glob, "hösten" → höstträd). En sak i taget. Se `spel/IKONVERKSTAN.md`.
- **Ritprotokollet** (2026-12-05): hur ofta en sak syns och hur många exemplar som behövs avgör omsorgen. Nivå 1 generator (2–3 handritade förebilder → 20–100 varianter i Rust), nivå 2 handgjord familj (3–5 varianter på samma bas i KLAD), nivå 3 ikonbasen tills vidare ("blir det fel så blir det fel"), nivå 0 unikt. **Allt ska ritas till slut** – nivåerna är ordningen (viktigast först, för att spara tokens), inte ett slutbetyg; ritandet blir effektivare med tiden (sök upp hur man ritar effektivt). Det som används genom hela Bibeln måste bli fint. Måla gärna på förlagan, men det behövs inte alltid. Hela scener för hand i Apostlagärningarna: himmelsfärden (1), pingsten (2), vägen till Damaskus (9), skeppsbrottet (27) (beslut 2026-12-05); andra hela scener: fråga först. Användaren sållar inte; proven gör det. Se `spel/RITPROTOKOLL.md`.
- GitHub: `origin` = github.com/themangokid/seriebibeln_spel (gren `main`). Pusha efter varje incheckning.
- **Git för allt, en gren per funktion** (2026-12-08): varje sak användaren ber om får en egen gren från `main` (`funktion/…`, `fix/…`, `dok/…`) innan något ändras; små incheckningar med tydliga meddelanden, pushas; sammanslagning till `main` med `--no-ff` när proven är gröna (ofta går bra – målet är att kunna gå fram och tillbaka, `git revert` på sammanslagningen ångrar en hel funktion). `main` går alltid att bygga och spela; det som är på prov (t.ex. `test-tak`) stannar på sin gren tills användaren sagt ja. Blanda aldrig två funktioner på en gren.
- **En fil** (2026-12-08: "It is confusing to have 2 files"; 2026-12-09: "ta bort alla versioner som inte är bra"): spelet är `ut/spelet.html` (WebGL, SVG som reserv i samma sida) och bara den lämnas. `ut/spelet_svg.html` är ett mellanled för proven, inget att lämna ut.
- **WebGL** (2026-12-09: sammanslagen med `main` efter användarens ja och stabila 144 bilder/s i mätprovet; nytt arbete på `main` med en gren per funktion som vanligt). Historik: `funktion/webgl` (lyon-tessellering + WebGL2, som Ruffle) slogs inte ihop förrän den var KLAR och användaren sagt ja. Vektorer hela vägen till skärmen (grafikkortet gör om dem till pixlar precis som webbläsaren gör med SVG) – godkänt 2026-12-08; Vello väntar tills det är moget. Mät tunga tillägg med Mätprov i menyn (`design/matprov.rs`); målet är högst ~4 ms arbete per bild med 50 personer, så att 144 bilder/s har marginal.
- **Beslut 2026-12-05 (gäller hela Bibeln):**
  - *Tecken:* bara det texten beskriver (molnsky, tungor av eld, vinddrag, ljus från himlen, syner) – aldrig en gestalt för Gud eller den Helige Ande.
  - *Död och våld:* som texten säger, men varje sådan händelse har också en mildare variant (händelsen utan detaljer) och det är lätt att byta, t.ex. en inställning i spelet. Båda varianterna sparas (animationer är billiga att spara).
  - *Spelet i piloten:* se, välja figur (aldrig Jesus) och flytta den räcker; mer efter granskningen.
  - *Kända personer:* den äldsta bildtraditionen kombinerad med vad som var normalt för tiden. Viktigast: en pil över huvudet med namnet utskrivet, mindre än Jesu pil.

- **Använd det som redan är genererat för hela Bibeln** (2026-12-05: "Du har ju redan genererat hela bibeln, varför använder du inte det"). Seriens plan `../bibel/manus/bocker/NN-BOK.txt` (gen/scenplan.rs) har per vers plats, tid på dygnet, vilka som är i bild och handlingar; spelet läser den (`spel::las::plan`, `design/serieplats.rs`) i stället för att räkna fram allt på nytt med Markus-regler. Räkna inte fram det som serien redan vet; ingen blandning mellan böcker.
- KLAD är läraren/referensen, `pensel` är verktyget. "Kopiera allt du behöver."
- Var effektiv: använd programmen som finns.
- "Gamla prompter" = det användaren skrivit i **den här chatten**. Leta inte i andra chattar eller filer på disken utan att bli ombedd.
- **Kedjan döljer inga fel** (2026-12-15): `dev/make.rs` kör varje steg med `set -o pipefail`; förut gav `| tail -1` felkoden 0 och tre fel låg dolda. Ett utrett fel som väntar på en egen gren står i `KANDA_FEL` med skäl: det syns som KÄNT FEL varje gång, och kedjan fäller när det går igenom tills raden tas bort. Kör `rx dev/make.rs alla` när kedjan ändrats.
- Håll dokumenten i takt med koden: `LOGG.md` varje tur, `spel/FASER.md` och `spel/FRAMSTEG.md` (genereras: `rx gen/framsteg.rs` i `spel/`) när läget ändras. `dev/checks/dokument.rs` fäller kedjan när de släpar.

## Resurser som redan finns (glöm inte – skannat 2026-12-05)
- `kalla/` (125 MB): öppna ikonsamlingar i SVG via Iconify – fluent-emoji-flat, noto, twemoji, openmoji, streamline-emojis, game-icons, healthicons, mdi, ph, fa6-solid (~15 700 i de fyra största) – och `emojibase-data` (emojins namn på svenska och engelska, för att hitta samma emoji i alla varianter). Hämtas från npm av `dev/hamta.rs` (fler samlingar = fler rader där).
- `lib/bibliotek.bin` (husstil, `gen/bibliotek.rs`), `lib/lite.bin`, och `gen/uppslag.rs`: varje ord i ordlistan är redan länkat till en ikon, med täckningsrapport – utgångspunkten för föremål → ikon.
- KLAD: `/home/claude/klad_bygg/klad/target/linux/release/klad` (CLI: new, add, apply, paint, hatch, ink, foliage, render …); stilar i `gen/klad_stil.rs`, `gen/klad_gravyr.rs`; facit för penseln i `spel/gen/klad_bak.rs`.
- Vår egen pensel i Rust (`spel/src/pensel.rs`, recept i `spel/design/recept.rs`): målar i wasm utan KLAD – den som ska rita i stor skala.
- `../bibel/`: bibeltexten, talardata, seriens plan för hela Bibeln (`manus/bocker`).
- Förlagor till föremål: `spel/dev/forlaga.rs` (pixelbild → silhuett → delar → KLAD), `spel/dev/emoji.rs` (vektorikon → KLAD).

## GitHub Actions (plan 2026-12-06)
- Verktygslåda (Rust, rx, rsk, rsvg-convert, cache) → **kontroll** vid varje push (`dev/make.rs` snabbt), **ritbord** och **KLAD** för hand (KLAD ger vektor = dragen som data + SVG, och pixlar = PNG som facit), **bok** per bok parallellt, **natt** för hela Bibeln. Bara små textrapporter checkas in av boten; bilder blir nedladdningsbara körresultat. KLAD byggs en gång och läggs i cachen. `klad-app/klad` är publikt (ingen token); bygge: apt-paket (pkg-config, libfreetype-dev, libfontconfig1-dev, libxkbcommon-dev, libwayland-dev) + `just compile` (~10 min, sedan cache). Licensen förbjuder spridning av byggen: KLAD-binären bara i Actions-cachen, aldrig som körresultat eller release. Kvar: `../bibel` (data + manus, ~26 MB) in i ett repo som Actions når.

## Bibelspelet 2027 (2026-12-07)
- Användarens stora prompt sparad ordagrant i `prompter/bibelspelet-2027.md`; planen i `prompter/PLAN-2027.md`: tolv numrerade prompter. **Han väljer vilka och i vilken ordning; kör inget innan.** Minst en incheckning per prompt. Grundregel: texten och rätt talare först, spelet får aldrig arbeta emot oss; avancerad spelmekanik dokumenteras men byggs inte än.

## En sanning (2026-12-09)
- **Bibeltexten är den enda sanningen** och ändras aldrig. Alla andra källor (Theographic, STEPBible, OpenBible, MACULA, BibleData, seriens plan) är vittnen som kopplas till versnyckeln; krockar mellan dem dokumenteras alltid, även när de kan lösas.
- Två nivåer: det texten säger (resor "från X till Y", platser som nämns, talare) får **aldrig** vara fel i spelet. Var en vers utspelar sig när texten inte säger det får vara en gissning – då visar spelet en not ("Platsen anges inte i texten – vi visar …").
- Arbeta med program (rx/rsk, metaprogram, diffar), inte genom att läsa allt själv.
- **Research-rutin:** behöver något kollas på nätet, fråga: "Kan du slå på research?"
- BibleData får användas (2026-12-09, ja från användaren).

## Nivåernas riktning (2026-12-10)
- Nästan alla nivåer går från vänster till höger (framåt). Där texten flyttar någon (staden → floden) börjar man till vänster och går åt höger; byggnader placeras efter det (`Fast(x, z)` i `design/mangd.rs`).
- Bara det texten nämner eller det som hör till platsen: inga krukor utan att någon hämtar vatten, inga djur som texten inte ger skäl till (inte åsna eller katt vid Nilen i 2 Mos 2).

## Bildtakten är löst (2026-12-15) – läs `LOSTA-PROBLEM.md` innan du rör renderingen
- `main` kör versionen som inte laggade: bygget från `fix/utan-index`, byte för byte samma `spelet.html` som `spelet_9.zip` (144 bilder/s hos användaren). Provet med tre ritlägen är ångrat.
- Ett element per del med läget i `transform`, aldrig skärmkoordinater i formen. Skriv aldrig till en indexbuffert medan spelet går (Mac/Metal tappar då en hel bild). Ingenting tas bort för prestandans skull.
- Synprovet tar ~1,7 min (förut 10–20 min: rsvg på en 42 MB SVG; nu rastreras WebGL-bilden i Rust). Kedjan utan ändringar: 0 s. Tabell i `LOSTA-PROBLEM.md`.
- **Triangelbudget per bild: 14 000–30 000, högst ~50 000.** Kedjan mäter varje bana (`dev/trianglar.rs`, spärrhake med tak per undantag).
- **Detaljnivå efter skärmstorleken** (2026-12-15, "en generell lösning … över allt", gren `funktion/detaljniva` tills användaren sagt ja):
  - renderaren förenklar varje form till en halv bildpunkt (`webgl.rs: lod_bana`);
  - målade motiv får lätta versioner per oktav, bevisade mot originalet (`gen/lod.rs`: ΔE under JND, inga fläckar);
  - versionen väljs efter verkliga bildpunkter.
  - IMPROV gick från 258 000 till 80 000 trianglar. Resten är husens ~1 000 synliga penseldrag. Lättare målning ändrar utseendet och är hans beslut.
  - Nya målade motiv läggs i KLAD-formatet, så får de detaljnivåer av sig själva.

## Telefonen (2026-12-15)
- "Lägg till fullscreen, joystick och andra mobilanpassade kontroller, rotation och allt som behövs": pekstyrningen är en del av sidan (`gen/spelare.rs`). Knapparna och raden överst genereras ur `design/kontroller.rs` (`HANDLINGAR.pek`, `PEKRAD`): en ny handling får en knapp av sig själv. Samma bitar som tangenterna, så spelet ser ingen skillnad.
- Inga tidsgränser i gester: ett tryck i bilden är "använd" i två bildrutor, inte i en tid, och ett tryck räknas oavsett längd. På en långsam telefon kommer händelserna sent.
- **Pekläget avgörs först i sidan, oberoende av spelet** (2026-12-15: "den verkar inte registrera att det är mobil"):
  - tecken: pekskärm som pekare, mobil webbläsare, iPad, pekpunkter på liten skärm, ett finger;
  - knappen 📱 Pekläge (sparas) och `?pek=1`/`?pek=0` går före allt;
  - menyn visar version (byggtid + incheckning) och om pekläget är på och varför;
  - startar spelet inte, syns felet i stället för "Laddar …".
- Proven: `rx dev/mobil.rs` (Chrome som en iPhone, riktiga pekhändelser, 28 kontroller, även dator utan pekskärm och spel som inte startar) i kedjan.

## En figur per person (2026-12-15)
- "Johannes" och "Johannes döparen" var två figurer i Mark 1. `gen/personer.rs` kopplar varje namn i planen och talardatan till en person (Theographic i bibeldatan: den med namnet som nämns närmast, högst 15 verser bort). Varje person får ett rollnamn per bok, och `las::plan` och `las::rader` byter namnet, så figur, talare och utseende blir samma roll.
- Bara samma namn med eller utan tillnamn slås ihop (Johannes/Johannes döparen, Herodes/Herodes den store). Rollnamnet är det med tillnamn. Ett namn som boken använder för flera personer blir aldrig rollnamn.
- **Namnbyten** (2026-12-15: "de ska se likadana ut, men när de byter namn bör det vara en animation och illustrerat"; "stryka kan indikera att någon har dött – kör på något annat"):
  - `design/namnbyten.rs` är en granskad tabell, kontrollerad mot vår text (4 Mos 13:17; Sarai/Sarah; Saulus). Där blir namnen en roll med ett utseende, men bara där texten handlar om samma person (persontabellen: Simon seloten blir aldrig Petrus).
  - Skylten följer namnet texten använder om personen i versen och behåller det tills texten nämner ett annat; namnet räknas nativt när manus görs (`las::plan` → fjärde fältet på planraden).
  - I namnbytesversen glider det gamla namnet upp och bleknar, det nya glider upp på plats, och en varm ljusring syns. **Ingen överstrykning.** Resten av scenen (minst tre verser) visar "Paulus (Saulus)". Där Gud ger namnet syns bara ljus.
  - Prov: `dev/namnbyten.rs`.
- **Också namnen regissören läser ur texten** (2026-12-16: "Fixade du inte problemet med namnen? … gå igenom all data för att se om det är något liknande fel"): "Johannes trädde fram" gav en egen figur via rollistans alias, förbi persontabellen. Varje vers har nu en namnlista ur persontabellen (manus, sjätte fältet på planraden; `las::namn_i`), och varje roll regissören hittar i texten går genom den (`regi::genom_namn`). Ett alias som är en annan rolls eget namn hör till den rollen (`regi::eget_alias`: "Abraham" är aldrig Abram). Granskningen `examples/granska_figurer.rs` går igenom varje scen i hela Bibeln på ~9 s → `spel/ut/granskning/FIGURER.md` (spärrhake: dubbletter får inte bli fler, Jesus i GT 0).
- **Läget över tiden – bara förslag** (2026-12-16: "felet kommer ju av att du inte läser hela stycken eller kapitel … skapa ett verktyg som håller koll på objekt över den tiden" + "bara använda detta för att ge förslag, nämligen för att annars kan saker komma in som ej sker"): `spel/examples/lage.rs` läser varje berättande bok (berättelse, evangelium, lag – inte profetia, poesi, brev) i ordning, med spelets delning, och håller ett läge per person: i fängelse, död, med versen som kvitto; ur berättarens ord, aldrig ur repliker. Förslag (`ut/lage/FORSLAG.md`, `forslag.tsv`): i bild fast i fängelse, i bild fast död, i bild fast bara nämnd i en replik; tillbakablickar märks. **Spelet ändras aldrig av verktyget** – ett förslag gör något först när användaren har bekräftat det. Reglerna är försiktiga (hellre inget förslag än ett fel): namnet närmast fängelseverbet, "satte honom" är inte namnet före, "dödade X" bara med pronomen som subjekt eller "lät", kungalängder räknas inte, en fängelsescen enligt planen ger inget förslag, två med samma namn skiljs genom bibeldatan (`gen/vers_personer.rs`). Första körningen: 34 förslag, de flesta rätt (Mark 1:14 Johannes i fängelse, Mose efter 5 Mos 34:5).
- Theographic märker folket Israel som patriarken, så automatiska sammanslagningar av olika namn görs aldrig. Bara tabellen gör det.
- Prov: `dev/personer.rs` (fäller utan tabellen).

## Ta aldrig bort något för prestandans skull (2026-12-10)
- "Du tog bort massor och det får du inte göra" / "do not REMOVE houses permanently": prestanda löses aldrig genom att ta bort, förenkla bort eller byta ut något i en bana (hus, tempel, folk, detaljer). Det som inte syns får låta bli att ritas – men bara det som med säkerhet ligger utanför bilden (`bild::sak_i_bild`: verklig bredd × 1,5 + en femtedel av bildens bredd).
- Varje ändring i kullning eller rendering bevisas med `rsk dev/kullning.rs N`: banan gås igenom, och bilden med kullning, utan kullning och den WebGL ritar ska vara densamma. Fäller provet: fixa, lämna inte ut.

## Eget SVG-bibliotek (2026-12-09)
- Bygg ett eget SVG-bibliotek för projektet ur öppna källor (sök brett och djupt), i prioritetsordning efter scenbehovet (`spel/ut/behov/BEHOV.md`). Stil: inte ikoner, inte fotorealism – tecknat men trovärdigt och bibliskt/historiskt riktigt. Handritning (KLAD) så lite som möjligt i början: enkel version först, förfining senare. Användarens tips: github.com/kazuhito84455/QGISsvgAnimals (bra), github.com/anto1/city-icons (bara inspiration), svgrepo.com (insekter; svgrepo.com/vectors/DJUR). Licensen kontrolleras för varje källa (repot är publikt). CC BY-SA är tillåtet (2026-12-10: "You can use this"); ändrade filer förblir CC BY-SA och står i kreditfilen. Stilen ska vara densamma som spelets nuvarande även med nya SVG:er.

## Bibeldata (prompt 3, 2026-12-07/08)
- `spel/gen/bibeldata.rs` → `spel/lib/bibeldata.sqlite`, uppslag `rsk tools/vers.rs BOK K:V`. Zip-filerna i `../bibel/kalla/oppna` (utanför repot). Talare: MACULA (NT) och STEPBible TAHOT (GT, berättande "och han sa X").
- **Grundsanningen** (2026-12-16: "Du kan nu använda all data (som är relevant) och slutföra hela raden som har etiketten sanningen, dvs det som vi kallar för grundsanning"): rad 1 på projektkartan (källorna) görs klar med alla relevanta källor. Besluten som följde (mina förslag A–C på tavlan, inga svar där): **A** talaren i ett citat är den som talar nu (Mose när han säger "Herren sa till mig"); **B** en plats som figur blir folket från platsen där texten låter dem handla, annars bort, och en person med samma namn som en plats (Saba i 1 Mos 10:7) behålls; **C** orten ur bibeldatan gäller där den är säker. **D** BibleData används nu (`spel/gen/bibledata.rs`). Gjort: talarnas rättelser `spel/gen/talare_ratt.rs` → `lib/talare_rattelser.tsv` (läses av allt genom `delning::las_talare`; en osäker talare sätts aldrig – hellre berättelse än fel talare), planens rättelser `spel/gen/plan_ratt.rs` → `lib/plan_rattelser.tsv`, orten i planen (`Plan::ort`, manus sjunde fältet), föremålskön klassad (`GRUNDKLASS`, Förslag), mätningen `spel/gen/kallor.rs`. Vittnena går före bara där de inte säger emot Theographic (BibleData räknar Filippus i Apg 8 som aposteln).
- **BibleData** (Brady Stephenson, CC BY 4.0, `bible-data-main.zip`) – används sedan 2026-12-16 (se Grundsanningen); förut väntade den: tredje källa för personer per vers, namn/titlar till samma person, släktskap, livslängder (åldrande), Naves ämnen (trådar). Användaren 2026-12-08: "vänta, men fråga när vi kommer dit" – **fråga honom när massproduktionen av material börjar.**
- Foton ur bibeldatan: får kopieras om licensen tillåter, men bedöm först (suddiga bilder och dåliga motiv används inte).

## Arbete utan AI
- `FRAGOR.md` (2026-12-05, omgjord): 350 frågor, var och en med **Nu:** = det som gäller om han inte svarar; han svarar med meningar (vad, hur, hur han tänker). Inget om publicering, mobil eller teknik – "något som funkar för tillfället". **Läs den först varje session**; för in svaren som beslut här och fråga aldrig om det som är besvarat. Hans felrapporter: `GRANSKNING.md`, förebilder: `forlagor/`.

## Var saker finns
- **Projektkartan** (2026-12-16: "gör en hemsida som jag kan redigera och anteckna på … allting ska vara representerat … visa vad som är klart och inte … ge mig äldre prompts"): en whiteboard (https://claude.ai/artifact/28DBtr7AjHR9dH3aSCzZit, slug 091adb27-0d3a-403a-bd5f-b0b6ce32e875) med två sidor – Projektet (fyra rader: källorna → besluten per vers → spelet → ut till dig; vad jag tror att jag missat som frågor med svarsrader; förslag framåt; siffror; de tolv prompterna) och Dina prompter (varje rad i LOGG.md med läget). Genereras av `gen/projektkarta.rs` ur `design/projektkarta.rs`. **Läs tavlan (db_list elements) innan nästa planering: hans svar, streck och lappar står där.** Rad 1 (grundsanningen) är klar sedan 2026-12-16; i detaljen (e71–e80) står besluten A–D med en tom rad var om han vill ändra dem. Skriv aldrig om den hela – bara det som ändrats.
- `LOGG.md` – vad användaren bad om och vad som gjordes, per dag (nyast sist).
- `STRATEGI.md` – budgetar, om-så-regler, kända problem.
- `spel/FASER.md` – läget per område och faserna framåt.
- `spel/FRAMSTEG.md` – uppmätta staplar (genererad).
- `spel/MALA.md` – målarstrategierna; `spel/FORSKNING.md` – källor.
- `spel/PERSPECTIVE.md` – perspektiv och ritordning (2026-12-08): allt med ett läge i världen går genom djupsorteringen, bara skärmens gränssnitt ritas ovanpå; regelboken och checklistan för nya sorters föremål.
- `NASTA-RUNDA.md` – seriens buggar och principer (granskning 2026-12-04).

## Föremålsregistret (2026-12-15)
- "Kan du komma på ett state där vi kan ta fram och räkna alla objekt i Bibeln, både manuellt och med generatorer?" + "vi måste manuellt rätta till dem för att få den korrekta bibliska representationen" + "koda generatorer först":
  - `spel/gen/foremal.rs` läser hela vår text: ordformer → grundformer (böjningar ihop), klass (beslut → kända ord → MACULA-förslag i NT → kön), varje omnämnande per vers med antal ("tolv korgar"), berättare/replik och textslag (`design/textslag.rs`), och ett förslag på visningssätt (Scen, Tal, Bild, Syn, Föreskrift, Minne, BaraText).
  - `design/foremal.rs` är det manuella lagret och går före allt: `Ord` (former och klass), `Visa` (visningssätt per Allt/Slag/Bok/Vers, mest precis vinner, med motiv och skäl). Status Förslag/Granskad/Bekräftad; bara användaren bekräftar en tolkning.
  - Ut: `spel/ut/foremal/FOREMAL.md` (räkningen), `GRANSKA.md` (kön, störst påverkan först, med **Nu:**), `foremal.sqlite`; uppslag `rsk tools/foremal.rs BOK K:V[-V]` och `rsk tools/foremal.rs ord korg`. Inga verstexter och inga MACULA-koder i rapporterna.
  - UBS (bara realia, fauna, flora) läggs till senare som vittne, inget annat från UBS.
- **Täckningen** (2026-12-15: "se över scenerna, samt se hur mycket vi behöver göra tills allting är representerat"): `spel/gen/tackning.rs` lägger ihop registret med scenbehovet och det vi kan rita (figuren, miljön, målat, handritat, ikon, saknas) → `spel/ut/tackning/TACKNING.md` med arbetslistan, flest scener först. Riktmärke ~1 000 olika saker i hela Bibeln (research 2026-12-15: ACAI 546 som golv, UBS realia 500+, ~100–130 djur och lika många växter); framsteg mäts i typer, inte omnämnanden.
- **Föremålen ur texten står i scenen** (2026-12-15, "kör det lätta först"): `design/foremal.rs` `Rita` säger vilken av penselns sorter som ritar ett ord (boskap → oxar, får och getter turvis; vin/olja → amfora; silver → pengar); ord vars grundform redan är en sort behöver ingen rad. `gen/foremal.rs` skriver bron `spel/src/gen/textsaker.rs`; `las::plan` lägger berättarens föremål med antal i planradens femte fält (bara berättande böcker, aldrig ur repliker); `Spel::satt_saker` ställer ut dem nära dem som är i bild resten av scenen, aldrig på öppet vatten. Landskap och byggnader kommer ur platsen, inte ur ord ("Israels hus" är en släkt). Bara berättarens delar räknas, med samma delning som texten (en replik som fortsätter över versgränsen är fortfarande en replik). Prov: `dev/textsaker.rs`.
- **Landskapen** (2026-12-15, "ja, kör"): nya platstyper äng, åker, dal, bergsbygd och offerhöjd i `spel/design/platser.rs` med mängder i `design/mangd.rs` (inom budgeten 220 saker per bild). Seriens "ang" (8 914 rutor) blir äng och "aker" (975) åker – förut ritades båda som väg. Texten väljer dem bara med entydiga ord ("höjden" är också ett mått, "marken" det man faller till). Gräset texten nämner ställs ut som grästuvor. Säd saknas som sort (åkern är tuvor tills vidare).
- **Femton vardagsföremål** (2026-12-15, "sök upp bilder online … ta inspiration, inte kopiera … inte fler än 15"): vagn (oxkärra med skivhjul, stridsvagn med sexekrade hjul), brunn (sten över öppningen), bägare, skål/fat, rökelsekar (panna, litet hornaltare), lotter, basun (shofar, silvertrumpet), oljehorn, spjut, stav (krok, mandelstav), lyra (kinnor: asymmetrisk, nio strängar), cymbaler, ok, sigill, ugn (tabun: stympad kon av lera). Handritade i `spel/src/saker.rs` efter förlagor (Megiddo-elfenbenet, Tutankhamons vagnar, tannur-rekonstruktioner); orden i `recept::motiv_for`. Första omgången – shofaren och sigillets snöre kan förfinas. Funnet och rättat: "bröder" blev bröd i bron (fruktar, fåror, koret, stolt, vinna också).
- **Andra omgången** (2026-12-15, "du kan fortsätta göra saker"): säd (kärve, ax, tröskad hög), avgud (bronsstatyett, rest sten, Asherapåle), tamburin, gräshoppa ritade; Rita-rader för getter, påskalamm, kärl, mjölk, dryck, krydda, rökelse, törne, fikonträd, boja, vete/korn/ax/kärve; abstrakta ord (stoft, bild, måltid, trä, järn, dödsrike) ur räkningen; miljöordet hem, rum, templet, förgård, vingård m.fl. räknas som miljön. Täckningen 89 % – det mesta av ökningen är bokföring, inte ritning.
- **Alldagliga saker först** (2026-12-15: "förbundsarken är inte super viktig, den har mått och bilder online. Det är viktigare att du gör alldagliga saker … se vad som gör mest vinst"): tabernaklets och templets unika föremål väntar. Täckningen har två arbetslistor: det som saknas och det som bara syns som ikon, flest scener först. Tredje omgången: häst, hund, svin, tupp, bokrulle (SVG-biblioteket, Fluent; skorpionen gick över penselns budget och väntar) och sköld, säck, krona (diadem, inte europeisk juvelkrona), båge med koger, vakttorn (Rust). Lejon, varg och björn finns bara som ansikten i samlingarna – ritas senare.
- **Fjärde omgången** (2026-12-15, "fortsätt och gör fler"): en generator för fyrfotadjur (`saker.rs: fyrfota`, nivå 1) ger lejon, varg, björn och räv ur samma kropp; kvarnsten, skära, yxa, vinpress, kista/fotpall/offerkista, tyg, lövhydda, alabasterflaska ritade. Beslutstabellen har ett beslut per ord – `gen/foremal.rs` stoppar vid dubbletter (fett, stoft och sol fanns två gånger, och den sista vann tyst).
- **Femte omgången** (2026-12-15, "gör de"): gren (palmkvist, lövgren), blomma (liljor), stentavlor (hela, sönderslagna) ritade; den långa svansen löst med beslut (svinhjord, fårhjord, linnebindlar, purpur, spira, cittra …). Generatorn stoppar också vid två Rita-rader för samma ord. Täckningen 96 %.
- **Att gå i land** (2026-12-15, "rätta först"): på sjön och texten säger att någon går i land eller kliver ur båten (`regi::i_land`: förflyttningsverb + "i land", "ur båten" …) flyttar scenen till stranden. Förut satte "i båten" (Mark 6:32) platsen för resten av kapitlet, och bespisningen hamnade på sjön. "Han var ensam på land" (6:47) är ingen förflyttning.

## Spelets gränssnitt (2026-12-15, ordagrant i `prompter/2026-12-15-spelets-granssnitt.md`)
- "Det är viktigare att du inte försöker fixa saker och sen så blir det fel": se över, fråga, gör sedan. Önskelistan och vad som är gjort står i `UI-LISTA.md`.
- Spelet ska räknas med fullskärm, mycket större; kanske en Tauri-app senare. Koordinater och "Dina flyttar" får inte synas i en spelbar version (GitHub Pages). "Visa som serie" tas bort helt (en annan app).
- **Beslut 2026-12-15:** Enter = nästa vers, mellanslag = hoppa; vänster musknapp = kameran (dra), använd/ta upp/släpp på E, högerklick ledigt; namnet är **Seriebibelspelet**; i släktled står bara de som nämns kvar som figurer, och ett namnband längst ner växer led för led (`Spel::satt_led`, `bild::rita_ledband`; känns igen på "födde"/"son till" minst fyra gånger i scenen) ("de är uppräknade så de bör vara animerade").
- **Versrutan som förut** (2026-12-16: "jag tycker inte det blev så mycket snyggare med den här texten … själva verserna … återgå tillbaka till att ha samma layout på versrutan"): texten i bilden (versrutan, bubblorna, skyltarna) är Comic Neue kursiv i den ljusa rutan med mörk kontur igen; sidan runt spelet behåller Garamond, läder och guld.
- **Utseendet** (2026-12-15: "gör hela appen snyggare, kanske mer biblisk, garamond, mer bibel lik"): EB Garamond på sidan runt spelet (inbäddad ur `@fontsource/eb-garamond`; texten i bilden är Comic Neue igen sedan 2026-12-16), mörkt läder, guld; bokmenyn är en innehållsförteckning. Skärmbilder: `rx dev/sidbild.rs [BOK]`.
- **Allt som inte är bibeltext märks** (2026-12-15: "visa tydligt att det inte är med i bibeln"): namnbandet i släktled står på ett mörkt band med "Släktleden – inte bibeltext:" och kursiva namn – aldrig i versrutans stil.
- **Alltid en figur, textstorlek** (2026-12-16, "fortsätt" med Nu:-lägena i UI-LISTA): den som står närmast bildens mitt är vald från början (aldrig Jesus); Esc släpper, Tab väljer. T byter textstorlek (normal, stor, störst; sparas). Prov `dev/standardfigur.rs`.
- **Ligga ner:** tas bort ur knapparna för tillfället, men koden tas inte bort – påminn användaren om det.
- Bildtakten (två loggar från hans Mac): 144 bilder/s upp till ~800 delar per bild, 48 bilder/s vid 2 800 (troligen Matt 1, där alla förfäder står kvar i bild – skärmbilden visar det, loggen säger inte var).
