# Gränssnittet – önskelistan (2026-12-15)

Användarens ord ordagrant: `prompter/2026-12-15-spelets-granssnitt.md`. Inget görs förrän frågorna är besvarade; det
som inte behöver beslut görs först. **Nu:** = det som gäller om han inte svarar. Status: ☐ kvar · ◐ pågår · ☑ klart.

## A. Går att göra direkt (inga beslut)
| # | Önskemål | Hur | Status |
|---|---|---|---|
| A1 | Siktet och muspekaren syns samtidigt | Muspekaren dold över bilden (siktet är spelets hårkors) | ☑ |
| A2 | Högerklick "ballar ur" | Högerklick gör inget längre (ingen meny, släpper tangenterna); kameran på vänster knapp | ☑ |
| A3 | Zooma ut mer och gå högre upp (under provtiden) | Zoom ut till 8× (var 3×), kameran upp till 60 m (var 12) | ☑ |
| A4 | Koordinaterna och "Dina flyttar" ska inte synas | Dolda; F9 visar utvecklarraden. Spelbar version utan raden alls: när GitHub Pages blir aktuellt | ◐ |
| A5 | Kartan laggar mycket | Kartan (upp till 400 KB SVG) ritades om för varje musrörelse; nu flyttas den med en transform och ritas om en gång när rörelsen tar slut | ☑ |
| A6 | Pixligt vid webbläsarens zoom (Ctrl +/−), texten blir dålig | Den adaptiva upplösningen gick ned till 0,75 bildpunkt per CSS-punkt; nu aldrig under 1 | ☑ |
| A7 | Zooma in och ut kan vara en knapp | En knapp: − Zoom + | ☑ |
| A8 | "Visa som serie" ska bort | Borttagen ur sidan | ☑ |
| A9 | Pekläget på datorn: spaken hoppar 0 → 150 → 0 | Musen startade textval/drag och fångsten släpptes; avstängt på pekytorna – behöver provas på hans dator | ◐ |
| A10 | Svårt att förstå hur man går ur pekläget; knapparna för små | Större knappar; ⋯ fäller ut med text, bl.a. "🖱 Mus och tangenter (går ur pekläget)" | ☑ |
| A11 | Spring-knappen behövs inte; ligga är dålig | Borta ur pekknapparna (spring: spaken ut mot kanten; ligga: koden och Z kvar – påminn) | ☑ |

## B. Behöver ett beslut (frågor ställda 2026-12-15)
| # | Önskemål | Fråga | Nu: |
|---|---|---|---|
| B1 | Hoppa med mellanslag i stället för J | **Beslut:** Enter = nästa vers, mellanslag = hoppa | ☑ |
| B2 | Vrida/dra kameran med vänsterklick i stället för högerklick | **Beslut:** vänster knapp = kameran; använd/ta upp/släpp ligger på E ("Har vi inte E som equip?"); högerklick ledigt | ☑ |
| B3 | Byt namn på "Bibeln – spelet" | **Beslut:** Seriebibelspelet | ☑ |
| B4 | Alltid en figur vald, slippa klicka på porträttet; "släpp figur" i stället | Vilken figur är vald från början? | ☑ 2026-12-16 (Nu: gällde): den som står närmast bildens mitt (aldrig Jesus, bara den som syns); Esc eller ⋯ → "Släpp figur", Tab väljer igen |
| B5 | Troligen Matt 1 som laggar (alla förfäder står kvar: 2 800 delar, 48 bilder/s) | **Beslut:** "de är uppräknade så de bör vara animerade … kör på A": bara de som texten nämner i versen och versen före står kvar, den äldre generationen går ut åt vänster; ett band längst ner visar hela kedjan i textens ordning. Känns igen på texten ("födde"/"son till" minst fyra gånger) | ☑ |

## C. Större (efter A och B)
| # | Önskemål | Plan | Status |
|---|---|---|---|
| C1 | Menyn: snyggare knappar, mindre text under "Öva" | Ny meny i samma stil som spelet; kortkommandon under en egen rubrik | ☑ 2026-12-15: innehållsförteckning på pergament (GT och NT i två spalter, uppifrån och ned), kortkommandon och övningar i hopfällda avsnitt |
| C2 | Menyraden har för mycket | En meny (≡) med det som sällan används; kvar på raden: föregående/nästa, paus, zoom | ☑ 2026-12-15: Meny, kapitel · ◀ Spela ▶ · zoom, Karta, ⛶, ⋯ (välj figur, pekläge) |
| C1b | Versrutan blev inte snyggare med Garamond (2026-12-16) | Versrutan, bubblorna och skyltarna i Comic Neue som förut; sidan runt behåller den nya stilen | ☑ |
| C3 | Hela upplägget räknar med fullskärm, mycket större | Bilden fyller nu fönstret i 16:9 (förut högst 1280 punkter); resten av layouten och Tauri senare | ◐ |
| C4 | Bibeltexten större, ibland | En inställning för textstorlek (normal/stor), större som standard i fullskärm | ◐ 2026-12-16: T eller ⋯ → normal, stor (1,3×), störst (1,6×) för versrutan och pratbubblorna, sparas i webbläsaren. Kvar: "stor när det är viktigt" – vad som är viktigt är ditt beslut |
| C5 | Kontrollerna i pekläget ska gå att förstå (mus/pek) | Samma utseende på alla knappar, text under ikonerna | ☐ |

## Att komma ihåg
- Ligga ner tas bort ur knapparna men inte ur koden – påminn användaren innan det tas bort helt.
- Bildtakten: 144 bilder/s upp till ~800 delar per bild på hans Mac. En budget för delar per bild behövs i kedjan (som trianglarna).
