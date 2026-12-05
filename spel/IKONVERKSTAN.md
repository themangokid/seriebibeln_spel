# Ikonverkstan – en avstickare, inte ett protokoll

Användarens anvisning 2026-12-05 (namnet 2026-12-05): en egen komponent vid sidan av huvudprotokollet. Den görs en gång
(och körs om vid behov) och matar föremål in i det stora systemet; den upprepas inte per bok. Tidigare namn: Bildoptimering.

**Kör hela verkstan** (från `spel/`, under en sekund per steg):
1. `rx gen/ikongrupper.rs` – 41 670 ikoner → biblisk / kontrollera / modern (arkiv) …
2. `rsk gen/ikonstil.rs biblisk` – de bibliska i spelets stil, bara vektorer → `ut/ikoner/stil/`
3. `rsk gen/ikontackning.rs` – vilket bibelord som får vilken ikon (`ut/ikoner/ordikon.tsv`) och hur mycket av Bibeln det täcker (`ut/ikoner/TACKNING.md`)
4. `rsk gen/ikongalleri.rs` – original bredvid spelets stil att granska (`ut/ikoner/galleri_urval.html`, `galleri_alla.html`)

## 1. Uppsökning (research)
- Utgångspunkt: vår egen inventering (`verk bok` → 268 föremål i hela Bibeln, plus platser och djur).
- Sök online efter liknande listor och uppslagsverk (bibellexikon, arkeologiska samlingar, museers öppna samlingar,
  Wikimedia Commons) – **inte för att kopiera** dem, utan för att veta *var* det finns mer om varje sak och bilder.
- Resultat per sak, som Rust-tabell (frö): källor (webbsida), bilder (adress, licens, upphov). Bara bilder som får
  användas som förlaga (fri licens/allmän egendom). Förlagan sparas aldrig i spelet.

## 2. Måla på förlagan
- Eget program: läs in förlagan (pixlar) som bakgrund, måla ovanpå med penseln/KLAD i SVG (vektor, inga pixlar ut).
- Tre steg som jämförs: **original → det målade → original**. Jämförelsen görs i siffror (silhuett, färg, kanter)
  på små bilder, inte genom att titta på varje bild. Bilder tittas på bara vid granskning (kontaktark).
- Resultatet blir ett recept/motiv i tabellerna (`design/recept.rs` m.fl.) med tre detaljnivåer och verkliga mått.
- Flödet optimeras självt: vilka ändringar i receptet som minskar skillnaden mot förlagan mest.

## 3. Texten – mer mänsklig
- Sök hur människor beskriver scenerna (äldre kommentarer i allmän egendom, bildtraditionen) för att ge regin
  känsla, gester och miljö – som tabeller till regissören. Ordalydelsen ändras aldrig.

## 4. Film där det inte går att spela
- Samma motor, men ingen figur att spela. Bilden visar det texten talar om: "jorden" → en illustrerad jordglob,
  "hösten" → höstträd. Bokprotokollets kapitelsorter avgör: berättelse = spel, tal och bara text = film.

## 5. Sparsamt (tokens och tid)
- Allt som Rust-program (rsk/rx), körda med parametrar. Bilder läses in små; jämförelser blir siffror.
- Begränsning att pröva först: skalet når bara paketregister och GitHub. Om bildsidor (t.ex. Wikimedia) inte går att
  hämta därifrån behövs en annan väg (webbverktygen, eller att användaren bifogar bilder).

## Första test (2026-12-05)
`rsk dev/forlaga.rs BILD X Y B H NAMN [FÄRG]`: en åsna ur ett ikonblad → silhuett (spårad, förenklad, avrundad) → delar i proportion till formen (mule, buk, man, hovar, öron, svans, öga) → KLAD målar (form och ljus, päls, tusch) → jämförelse i tre bilder och IoU (0,94). Delarna är regioner i andelar av formen, så samma program fungerar för andra fyrfota djur i profil.

Flera förlagor ("det bästa från varje ikon"): `huvud=X,Y,B,H farg=X,Y,B,H ansikte=X,Y,B,H`. Proportionerna kommer ur profilikonen; en annan ikons huvud ger bara detaljerna (byta hela huvudet gav fel vinkel och sämre form); färgerna mäts i samma andelar av formen i färgikonen.

Vektorikoner direkt (2026-12-05): `rsk dev/emoji.rs SAMLING NAMN` tar en ikon ur de öppna samlingarna som redan finns i `kalla/` (Fluent, Noto, OpenMoji, Game Icons, ~15 700 ikoner) och låter KLAD måla varje del i spelets stil. Nästa steg: slå upp varje föremål i inventeringen mot samlingarnas namn (en tabell), och välja pose (stående i profil) per samling.

## Ikonerna i stor skala (användarens anvisning 2026-12-05)
- Ett specialfall utanför protokollet: göra om ikonerna till vår egen stil automatiskt. Ikonen är inspiration, inte kopia.
- Alla varianter av samma emoji (Apple som användaren ser, Noto, Fluent, Twemoji, OpenMoji …) hittas via emojins kod/namn (`emojibase-data`); Apples är bara förebild (inte öppen licens).
- Gruppera alla ikoner (inte ta bort): troligen bibliska / moderna (dator, bil …) → modernt arkiv som sparas.
- Bara det som behövs: åsnan ska kunna gå och bära Jesus (intåget i Jerusalem), inte sparka.
- Effektivt: inte KLAD per ikon. Vektorer i Rust, parallellt (rayon), vår pensel för mängden; KLAD som lärare/facit.

## Ordning
En sak i taget: 1 och 2 först (föremålen), sedan 3 (texten), sedan 4 (film).
