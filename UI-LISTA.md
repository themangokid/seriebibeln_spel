# Gränssnittet – önskelistan (2026-12-15)

Användarens ord ordagrant: `prompter/2026-12-15-spelets-granssnitt.md`. Inget görs förrän frågorna är besvarade; det
som inte behöver beslut görs först. **Nu:** = det som gäller om han inte svarar. Status: ☐ kvar · ◐ pågår · ☑ klart.

## A. Går att göra direkt (inga beslut)
| # | Önskemål | Hur | Status |
|---|---|---|---|
| A1 | Siktet och muspekaren syns samtidigt | Dölj muspekaren över spelet när siktet visas | ☐ |
| A2 | Högerklick "ballar ur" | Ingen webbläsarmeny, inga kvarhängande drag-lägen; högerklick blir ledigt (se B2) | ☐ |
| A3 | Zooma ut mer och gå högre upp (under provtiden) | Större gränser för kamerans avstånd och höjd | ☐ |
| A4 | Koordinaterna och "Dina flyttar" ska inte synas | Bara i utvecklarläget (en tangent), aldrig i en spelbar version | ☐ |
| A5 | Kartan laggar mycket | Mäta först: hur mycket ritas om per bildruta, hur stor kartan är | ☐ |
| A6 | Pixligt vid webbläsarens zoom (Ctrl +/−), texten blir dålig | Följ `devicePixelRatio` när den ändras: rita om i full upplösning | ☐ |
| A7 | Zooma in och ut kan vara en knapp | En knapp med + och − | ☐ |
| A8 | "Visa som serie" ska bort | Tas bort helt (en annan app) | ☐ |
| A9 | Pekläget på datorn: spaken hoppar 0 → 150 → 0 | Fel i hur musen följs när pekläget är på med mus | ☐ |
| A10 | Svårt att förstå hur man går ur pekläget; knapparna för små | Tydlig knapp med text ("Pekläge på/av") och större ikoner | ☐ |
| A11 | Spring-knappen behövs inte; ligga är dålig | Ta bort spring och ligga ur pekknapparna (ligga: koden kvar, påminn) | ☐ |

## B. Behöver ett beslut (frågor ställda 2026-12-15)
| # | Önskemål | Fråga | Nu: |
|---|---|---|---|
| B1 | Hoppa med mellanslag i stället för J | Vilken tangent blir "nästa vers" (i dag mellanslag)? | Enter |
| B2 | Vrida/dra kameran med vänsterklick i stället för högerklick | Vad gör ett vanligt vänsterklick (utan att dra), som i dag är "använd/ta upp"? | Klick = använd, dra = kamera |
| B3 | Byt namn på "Bibeln – spelet"; ordet seriebibelspelet får användas | Vilket namn? | Seriebibeln – spelet |
| B4 | Alltid en figur vald, slippa klicka på porträttet; "släpp figur" i stället | Vilken figur är vald från början? | Den första som är i bild (aldrig Jesus) |
| B5 | Troligen Matt 1 som laggar (alla förfäder står kvar: 2 800 delar, 48 bilder/s) | Släktled: bara de som nämns står kvar, eller slå ihop ritningen? | Bara de som nämns i versen |

## C. Större (efter A och B)
| # | Önskemål | Plan | Status |
|---|---|---|---|
| C1 | Menyn: snyggare knappar, mindre text under "Öva" | Ny meny i samma stil som spelet; kortkommandon under en egen rubrik | ☐ |
| C2 | Menyraden har för mycket | En meny (≡) med det som sällan används; kvar på raden: föregående/nästa, paus, zoom | ☐ |
| C3 | Hela upplägget räknar med fullskärm, mycket större | Layout för fullskärm först; Tauri-app senare | ☐ |
| C4 | Bibeltexten större, ibland | En inställning för textstorlek (normal/stor), större som standard i fullskärm | ☐ |
| C5 | Kontrollerna i pekläget ska gå att förstå (mus/pek) | Samma utseende på alla knappar, text under ikonerna | ☐ |

## Att komma ihåg
- Ligga ner tas bort ur knapparna men inte ur koden – påminn användaren innan det tas bort helt.
- Bildtakten: 144 bilder/s upp till ~800 delar per bild på hans Mac. En budget för delar per bild behövs i kedjan (som trianglarna).
