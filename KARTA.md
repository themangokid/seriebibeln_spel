# Karta: var vi är och vart vi kan gå (2026-12-08)

## Git: gjort, på prov, och nästa steg

Heldragna punkter finns i git. Punkterna efter "NU" är förslag, inte gjorda.

```mermaid
gitGraph TB:
  commit id: "rörelser + kontroller + övningsbana"
  commit id: "nivåer i hela Bibeln (624)"
  branch fix/mindre-spel
  commit id: "3,19 → 2,16 MB"
  checkout main
  merge fix/mindre-spel
  branch fix/flimmer
  commit id: "föremål flimrar inte"
  checkout main
  merge fix/flimmer
  branch test-tak
  commit id: "klätternivå Mark 2:4"
  checkout main
  merge test-tak
  branch funktion/kontroll
  commit id: "ingen glidning, vändning, snabb kamera"
  checkout main
  merge funktion/kontroll
  branch funktion/forslag
  commit id: "rörelsestilar A–E"
  checkout main
  merge funktion/forslag
  branch fix/perspektiv
  commit id: "flaggan i världen, lådan bakom huset"
  checkout main
  merge fix/perspektiv
  branch funktion/redigerare
  commit id: "nivåredigerare F2 + banor ur text"
  checkout main
  merge funktion/redigerare
  commit id: "stor bana + exakt ordning för husen" tag: "NU"
  branch dok/studie-gubbe
  commit id: "studie: gubbe och hopp (ej ihop)"
  checkout main
  branch dok/studie-hus
  commit id: "studie: redigerare, hus, berättelse (ej ihop)"
  checkout main
  commit id: "1. figurer + saker exakt ordning (klar)"
  commit id: "2. coyote time, hoppbuffert, korta hopp (klar)"
  commit id: "3. färre steg, fötter som inte glider (klar)"
  commit id: "4a. Mark 2:4 som det står: trappa, folket, bädden (klar)"
  commit id: "4b. Mark 2 resten: hålet i taket, ljud, mät tiden" type: HIGHLIGHT
  commit id: "5. botens omdöme + Föreslå i redigeraren" type: HIGHLIGHT
  commit id: "6. gårdshus, trappa, tak (förlagor)" type: HIGHLIGHT
  commit id: "7. mallarna → 300–400 riktiga nivåer" type: HIGHLIGHT
```

## Snabbt in (liten insats, syns direkt)

| Sak | Varför först | Ungefär |
|---|---|---|
| Coyote time, hoppbuffert, korta hopp | klätterbanorna blir rättvisa | 1 omgång |
| Färre steg per minut | gubben ser lugnare ut | under 1 omgång |
| Figurer och saker i den exakta ordningen | "perspektiv är det viktigaste" | 1 omgång |
| Studierna in i `main` | bara dokument, inget kan gå sönder | minuter |

## Större (lite på varje ställe nu, rejält sedan)

- **Gubben:** runda leder, fötter som inte glider, och en stil F byggd på riktiga rörelsedata (CMU).
- **Redigeraren:** datorspelarens omdöme direkt i redigeraren, och "Föreslå" som ger varianter A–E av en bana.
- **Hus och platser efter förlagor:** basalt, puts, gårdshus, trappa och takvält.
- **Mark 2 helt färdigt:** visar hur lång tid allt annat tar.
- **De 624 stunderna:** bättre mallar och grafik (cirka 2–4 veckor).
- **Kvar i PLAN-2027:** prompterna 4–12, till exempel film eller spel per stund, miljöer, figurer och GitHub Actions. Du väljer ordningen.
- **BibleData:** att fråga dig när massproduktionen börjar.

## Effektivitet (rx/rsk-verktygen)

Allt är fortfarande ett kompilerat verktyg (`verk`) med underkommandon, kedjat i `dev/make.rs`. Hela kedjan med 25 steg tar cirka 55 s, och steg som inte ändrats hoppas över. Tre saker är verkligen ineffektiva och kan rättas utan att något tas bort:

1. **Vald rörelsestil:** räknar fram sitt medelläge ur åtta prov för varje figur i varje bild. Det borde räknas en gång och sparas.
2. **Två Chrome-prov** (`sida.rs` och `bana.rs`) startar var sin webbläsare. De kan dela en.
3. **`LOGG.md`** växer utan slut. En sammanfattning per vecka skulle göra den snabbare att läsa.

## Det du har sagt (urval, dina ord)

- **Text och talare:** "Rätt talare är det viktigaste av allt".
- **Perspektiv:** "Perspektiv är det viktigaste bortsätt från bibelns text och att platserna är korrekta".
- **Buggar:** "det får inte egentligen vara någon bugg alls", "i alla fall inte fysikbuggsaktigt".
- **Arbetssätt:** "Extremt effektivt, men inte slarvigt", "Vi kan inte sluta vara effektiva bara för att vi gjorde det effektivt från början".
- **Ordning:** "ordningen spelar roll", "ibland så är det viktigt att göra lite på varje ställe".
- **Git:** "vi vill bara kunna backa".
- **Redigeraren:** "level-editor med sane defaults", "Jag vill egentligen inte sitta och redigera på detaljnivå".
- **Gubben:** "gubben mycket finare", "du ska inte kunna springa ifrån kameran".
- **Planerna:** "Min plan är viktigare än din plan".
