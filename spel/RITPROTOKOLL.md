# Ritprotokollet – hur föremål och djur ritas för hela Bibeln

Användarens anvisning 2026-12-05. Gäller allt som ska synas i spelet: föremål, djur, växter, byggnader.
Ikonverkstan (`IKONVERKSTAN.md`) är grunden. Huvudprotokollet (`PROTOKOLL.md`, steg B3 och M) hämtar härifrån.

## Grundtanken

**Allt ska ritas till slut.** Nivåerna nedan är **ordningen**, inte ett slutbetyg: det viktigaste först, så att tokens
räcker och inget görs halvt. **Hur ofta en sak syns och hur många olika exemplar som behövs** avgör när och hur den görs.
Det som används genom hela Bibeln måste bli fint och kan inte lämnas åt ikonbasen. Det som syns sällan tas ur ikonbasen
tills vidare (blir det fel så blir det fel) och ritas när turen kommer. Ritandet ska bli effektivare för varje omgång:
sök upp hur man ritar effektivt (tekniker, förenkling, återanvändning) och skriv in lärdomarna här.

**Alltid vektorer.** KLAD ritar i vektorer och Rust räknar i vektorer. Aldrig pixlar.

**Förlagan.** Det går bra att måla på förlagan (original → målat → original). Ibland behövs den inte: rita från början
eller gör något eget. Det är ändå bra att ha något att utgå från för att veta ungefär vad som ska göras – inspiration,
inte facit. Ordet och bilden är två olika saker: en bild på en häst visar vad som menas med "häst".

**Hela scener** får ritas för hand (inte bara föremål var för sig) när det lönar sig, t.ex. en nyckelscen. Det kostar
många tokens, så fråga först.

## Fyra nivåer

| nivå | när | antal varianter | hur | exempel |
|---|---|---|---|---|
| **1 · Generator** | står överallt (≥ 300 ställen eller ≥ 20 böcker) **och** många syns samtidigt | 20–100 | 2–3 handritade förebilder i KLAD → Rust-generator med parametrar (proportion, material, mönster, slitage, färg inom paletten) | träd, kruka, hus, sten, får, moln, tält, buske |
| **2 · Handgjord familj** | ofta (30–300 ställen) eller flera syns i samma bild | 3–5 | en bas i KLAD → varianterna handgjorda på samma bas, tydligt olika | marknadsstånd, bord, stol, korg, båt, säng, svärd, lampa, åsna, kamel |
| **3 · Ikonbas tills vidare** | sällan (< 30 ställen) | 1 | ikonen i spelets stil, automatiskt (`gen/ikonstil.rs`); ritas för hand när turen kommer | harpa, korp, cypress, tamburin |
| **0 · Unik** | en bestämd sak i en berättelse | 1 | handritad en gång, med omsorg | förbundsarken, brinnande busken, Goliats rustning, kopparormen |

Nivån räknas fram, den väljs inte för hand. Ett undantag: nivå 0 markeras i ett frö.

**Antal varianter** räknas också fram: det största antal som syns i samma bild (seriens plan, `design/mangd.rs`) gånger 1,5.
Minst 3 för nivå 2 och minst 20 för nivå 1. Tio krukor i samma bild får inte se kopierade ut.

## Flödet

```mermaid
flowchart TD
    K["Ritkön (genereras)<br/>gen/ritko.rs: varje sak i Bibeln med ställen, böcker,<br/>flest samtidigt i bild, nivå, antal varianter, status"]
    K --> N{nivå}
    N -->|3| I["Ikonbasen<br/>gen/ikonstil.rs · automatiskt, ingen granskning"]
    N -->|0, 2| F
    N -->|1| F
    F["1 · Förstå (inspiration, inte kopia)<br/>2–3 förlagor: ikonvarianter + en bild på nätet<br/>→ en rad: form, material, typiska drag, mått ur design/normalt.rs"]
    F --> B["2 · Bas i KLAD<br/>silhuett + delar, i vektor<br/>delar ur delbiblioteket (handtag, ben, hjul, tak …)"]
    B --> V2["3a · Nivå 2: varianterna för hand<br/>3–5 på samma bas: proportion, material, dekor, slitage"]
    B --> V1["3b · Nivå 1: förebilder → generator<br/>2–3 handritade → parametrar i design/recept.rs<br/>src/pensel.rs gör 20–100 (KLAD = facit)"]
    V2 --> P
    V1 --> P
    P["4 · Prov utan ögon (Rust, automatiskt)<br/>läsbar i spelets storlek · rätt mått · inom ritbudgeten<br/>varianterna tillräckligt olika · stilen som resten"]
    P -->|fel| B
    P -->|ok| L["5 · In i biblioteket<br/>SVG + recept → spelet hämtar via ordikon"]
    I --> L
    L --> G["6 · Ett ark per omgång till användaren<br/>bara nivå 0–2, frivilligt; tystnad = godkänt"]
```

## Stegen

**Ritkön.** `gen/ritko.rs` (probe, under 1 s). Indata: inventeringen för alla 66 böcker (`verk bok`), ordikon
(`ut/ikoner/ordikon.tsv`), seriens plan (flest samtidigt i bild) och vad som redan finns (`design/recept.rs`,
`design/bibelord.rs`, `design/bibel/foremal_lista.rs`). Utdata är `ut/ritko.md`: varje sak med nivå, antal varianter,
status och ordning. Ordningen är **behov**: ställen i Bibeln, gånger synlighet, viktat mot Moseböckerna först
(protokollets ordning). Det är den enda listan att arbeta efter.

**1 · Förstå.** Läs 2–3 förlagor: ikonens varianter i samlingarna, och för nivå 0–2 en bild på nätet av den antika saken
(arkeologi, museum). Skriv en rad i fröet `design/motiv/SAK.rs` om vad som gör saken till den saken.
Förlagan får målas på, men behövs inte alltid. Foton ur bibeldatan (`ut/bibeldata/FORLAGOR.md`, OpenBible) får kopieras när licensen tillåter (PD, CC BY, CC BY-SA, GFDL – med upphov), annars bara inspiration. **Bedöm fotot först:** suddiga bilder och dåliga motiv (moderna hus, satellitbilder, fel vinkel) används inte.

**2 · Bas.** En bas i KLAD: silhuett och delar som egna former, i verklig storlek. Delar som återkommer (handtag, ben,
hjul, tak, segel, öra, svans) hämtas ur ett **delbibliotek** och ritas inte om. Det är där tiden sparas när
Bibeln växer. KLAD-dragen skrivs som Rust-värden i fröet, och en generator gör KLAD-filen av dem.

**3a · Nivå 2: varianter.** På samma bas, för hand, 3–5 stycken. Varje variant ändrar minst två av:
proportion, material, dekor, slitage, tillbehör. Ett marknadsstånd med frukt, ett med tyg, ett med krukor och ett tomt.

**3b · Nivå 1: generator.** 2–3 förebilder ritas för hand. Det som skiljer dem blir parametrar i receptet.
`src/pensel.rs` målar varianterna i wasm vid start, och KLAD-förebilderna är facit (`gen/klad_bak.rs`).
Ett recept är några byte, så hundra krukor kostar nästan ingenting.

**4 · Prov utan ögon.** Ett Rust-prov per sak, inga ögon behövs:
- läsbar som silhuett i spelets storlek (yta och kontur mot ikonens IoU)
- rätt mått (`design/normalt.rs`)
- inom ritbudgeten (`gen/ritkostnad.rs`)
- varianterna parvis tillräckligt olika
- färgerna inom paletten

Faller provet går saken tillbaka till steg 2. Högst tre omgångar, sedan vidare med det bästa.

**5 · Biblioteket.** SVG och recept in i spelet. Ordikon kopplar varje bibelord (med böjningar och sammansättningar)
till saken. Den handritade ersätter ikonen när den finns.

**6 · Ett ark per omgång.** En omgång är cirka 10 saker. Användaren får ett ark (nivå 0–2, original-ikon bredvid ny)
och behöver inte svara. Tystnad betyder godkänt. Sålla aldrig hela ikonbasen för hand.

## Flaskhalsar och hur de undviks

| flaskhals | lösning |
|---|---|
| användaren sållar | proven sållar; ett frivilligt ark per omgång; nivå 3 granskas inte alls |
| KLAD tar tid per motiv | bara nivå 0–2 ritas; delbiblioteket; varianter på samma bas; högst tre omgångar |
| tokens | KLAD-drag som Rust-frön (korta), generatorn skriver KLAD-filen; titta på PNG bara när provet är osäkert |
| att välja vad som ritas | ritkön räknar fram det; ingen lista skrivs för hand |
| fel ikon för ett ord | ordikons regler (böjning, efterled, tvetydiga ord); blir det fel så blir det fel, rättas när det syns |
| omkompilering | frön är data; pensel och prov är färdiga program som tar parametrar |

## Lärdomar (fylls på varje omgång)

- 2026-12-05, omgång 1 (15 saker, Apg): rita varje sak som **basformer** (rektangel, ellips, valv, klump) och låt varianterna byta delar, inte bara mått (port: torn / krenelering / öppna portar / pelare). Ett ljus, en riktning. Skuggförskjutningen ska följa formens *minsta* mått, annars glider ljuset ut ur smala saker (svärd). Runda former behöver ≥ 18 punkter i närbild.
- Verktyg: `src/saker.rs` (sakerna), `rx dev/ritbord.rs SAK …` (alla varianter stora, 1 s), `rx gen/mala.rs` (budgeten). Inredning av rum = rader i `design/mangd.rs` (Rad längs väggen), väggens material i `design/platser.rs` INNEVAGG.
- Det som syns mest i en bok är oftast **miljön**, inte föremålen: kontrollera en scen i spelet innan fler saker ritas.

## Vad som redan finns (används, byggs inte om)

Ikonverkstan (`gen/ikongrupper.rs`, `gen/ikonstil.rs`, `gen/ikontackning.rs`, `gen/ikongalleri.rs`),
`design/recept.rs` + `src/pensel.rs` (generatorn för nivå 1 finns redan för träd, sten, hus, moln …),
KLAD + `gen/klad_bak.rs` (facit), `design/normalt.rs` (mått), `design/mangd.rs` (hur många),
`gen/ritkostnad.rs` (budget), `dev/forlaga.rs` och `dev/emoji.rs` (förlagor).

## Att bygga när protokollet körs

1. `gen/ritko.rs`: ritkön.
2. `design/motiv/` + en generator som skriver KLAD-filen ur fröet.
3. Delbiblioteket: delar som Rust-värden, återanvända i varje bas.
4. `dev/checks/motiv.rs`: provet utan ögon.

Först nivå 1 för de mest förekommande (träd, kruka, hus, får, sten), sedan nivå 2 i ritköns ordning.
