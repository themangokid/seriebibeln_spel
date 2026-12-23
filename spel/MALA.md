# Måla billigt: hela Bibeln i vektorer, ommålad på under 20 sekunder

Koncept, december 2026. Byggt på mätningar (gen/ritkostnad.rs, gen/klad_bak.rs) och källor (nederst).

## 1. Vad som faktiskt kostar (mätt, inte gissat)

`rx gen/ritkostnad.rs` ritar samma bild i olika former med resvg (CPU, som en webbläsare utan grafikkort):

| fall | element | punkter | rita ms | data |
|---|---|---|---|---|
| 1000 löv, 1000 element | 1000 | 3000 | 8,4 | 76 kB |
| 1000 löv, 1 element | 1 | 3000 | 6,0 | 49 kB |
| blockning: 3 klumpar + 120 kantlöv | 4 | 411 | **1,9** | **6 kB** |
| långt drag, 1000 raka segment | 1 | 1000 | 1,4 | 11 kB |
| samma drag, 30 kurvsegment | 1 | 30 | 1,0 | 1 kB |
| 40 stora halvgenomskinliga ytor | 40 | 160 | **111** | 3 kB |
| 40 små halvgenomskinliga ytor | 40 | 160 | 1,5 | 3 kB |

Slutsatser, i ordning efter vikt:
1. **Täckt yta gånger lager (overdraw) kostar mest**, särskilt halvgenomskinligt. Samma antal element: 75 gånger dyrare när de täcker stora ytor ovanpå varandra.
2. **Antal element** kostar näst mest (i webbläsaren varje DOM-nod för sig). Slå ihop samma färg till ett element.
3. **Punkter** kostar minst vid ritning, men mycket i data och tolkning: ett långt drag som 30 kurvor är 11 gånger mindre än som 1000 punkter. Lagra kurvor, inte punkter.
4. **Färre drag på rätt ställen** slår allt: blockningen ger samma intryck som 1000 löv till en fjärdedel av ritkostnaden och en tolftedel av datan.

## 2. Hur en människa målar, och varför det är billigast

Källorna säger samma sak, från akvarell till olja:
- **Stort först, smått sist.** Måla de stora formerna och några få valörer, detaljerna sist.
- **Detaljer bara där de bär.** Där ljus och skugga möts, vid hårda kanter, vid starka färger och mörka accenter. Resten lämnas enkelt.
- **Löv antyds.** En färgmassa är lövverket, några representativa löv målas bara på vissa ställen, mest i silhuetten.
- **Långa, få drag.** En stam och dess grenar kan målas i ett enda drag.
- **Avstånd förenklar.** Ju längre bort, desto mindre detalj.

Det är samma metod som Hertzmanns målningsalgoritm (SIGGRAPH 98): en stor pensel först, en mindre pensel bara där målningen skiljer sig från förlagan, långa böjda drag längs formen. Människans sätt att måla *är* det billiga sättet att måla.

Vår första KLAD-omgång gjorde tvärtom: hela ytor täckta av hundratals små drag (husväggen: underlag + 800 drag + halvgenomskinliga skuggor = flera lager över hela väggen).

## 3. Arkitekturen: recept, inte drag

```
frö (recept, ~50 byte/motiv)  →  pensel (Rust, egen, deterministisk)  →  kurvor per färg  →  SVG-symboler
        design/*.rs                  wasm vid start, eller bygget              <defs> en gång
```

- **Lagra receptet, inte dragen.** Ett motiv = form + frö + stil + detaljnivå, ett femtiotal byte. Hela Bibelns bilder blir några kB recept. Dragen räknas fram när de behövs, alltid lika (samma frö, samma bild).
- **Egen pensel i Rust, KLAD som lärare.** KLAD:s målningsalgoritmer är rena geometrifunktioner (`ink`, `hatch`, `scatter`, `shade`, `paint_form` i crates/render, ~1600 rader). Biblioteket drar dock in skia och bildkodare, så vi länkar det inte. Vi skriver en liten `pensel`-modul utan beroenden (fungerar i wasm) med samma idéer. KLAD-binären blir **facit**: ett prov jämför våra drag med KLAD:s (täckning, valörer, antal), inte en del av bygget. Bakningen idag tar 3,9 s för 26 motiv (~150 ms/motiv, mest processtart och JSON); en egen pensel är millisekunder.
- **Målningsordning = människans:**
  1. *Blockning:* silhuett + 2–3 valörmassor (mörk, mellan, ljus) som opaka ytor. Ljuset räknas fram som opaka färger med snitt (KLAD:s `shade`), aldrig halvgenomskinliga lager.
  2. *Formning:* skuggform och ljuskant.
  3. *Accenter:* drag bara i silhuetten, där ljus möter skugga och i fokus. En budget per motiv, inte en täthet per yta.
  4. *Tusch:* få långa drag, sparade som kubiska kurvor (KLAD anpassar redan kurvor: fältet `path`).
- **Detaljnivå efter storlek på skärmen:** samma recept målat i 2–3 nivåer; långt bort bara blockning.
- **Budgetar som bygget kontrollerar:** en kostnadsmodell `kostnad ≈ a·element + b·segment + c·täckt yta·lager` med a, b, c kalibrerade av ritkostnad.rs. Bygget stoppar ett motiv eller en ruta som går över budgeten, som storleksgränsen gör idag.

## 4. Måla om allt på under 20 sekunder, och behålla det bästa

- **Motiv återanvänds; rutor komponeras.** Bilderna i Bibeln består av några hundra motiv (buskar, hus, berg, båtar, kläder) i varianter. Ommålning = måla om motiven (parallellt, rayon, ett motiv per kärna) + placera dem i rutorna (billigt). Med en pensel på några ms per motiv blir 1000 motiv × 4 frön under 10 s på 8 kärnor.
- **Bara det som ändrats målas om:** nyckeln är en hash av receptet; resultatet ligger i en cache.
- **Många förslag, behåll de bästa:** `verk mala MOTIV [antal]` målar N frön per motiv, gör ett kontaktark (SVG) och poängsätter automatiskt: budget, valörkontrast mellan massorna, silhuettens brutenhet, dragantal. Du (eller jag) väljer; valet sparas som ett frö i `design/valda.rs`. Nästa ommålning börjar från de valda.
- **Den riktiga flaskhalsen är inte målningen.** Steget "hela Markus" tar 114 s i kedjan (bygge medräknat): regi och fysik per takt. För 20 s för hela Bibeln måste scenkörningen också parallelliseras per kapitel (varje kapitel börjar från ett känt läge) och mätas för sig.

## 5. Lära sig måla bättre

- FORSKNING.md får ett avsnitt om målningsmetod (källorna nedan) som receptens regler bygger på.
- Förlagor: KLAD har `compare` (valörer, mättnad, textur, kanter, färg per region mot en bild). Med fria målningar som förlagor (t.ex. offentlig egendom från Wikimedia, bifogade av dig, eftersom nätet härifrån inte når bildsidor) kan ett prov mäta våra motivs valörstruktur mot förlagan, utan att någon pixel hamnar i spelet.
- Serieformen behålls: platt färg + skuggform + tusch är redan det billigaste receptet (4 element per föremål) och känns som serie. Målerisk textur blir en accent, inte standard. Stilen kan bytas senare genom att byta recept; motiven och kompositionen ligger kvar.

## 6. Faser

| fas | innehåll | mått |
|---|---|---|
| M1 | Kostnadsmodell och budget i bygget; opaka skuggor; kurvor i stället för punkter; blockning + accenter som standardrecept | data och ritkostnad per motiv ned 5–10× |
| M2 | `pensel`: egen målare i Rust (blockning, löv i kanten, gräs, tusch, skraffering, ljus/skugga), KLAD som facit i ett prov | recept i wasm i stället för drag; ms per motiv |
| M3 | `verk mala`: parallell ommålning, kontaktark, poäng, val till design/valda.rs, cache | alla motiv < 10 s |
| M4 | Detaljnivåer efter skärmstorlek | ritkostnad per bildruta inom budget |
| M5 | Kläder och veck med samma pensel, fästa vid benen i riggen | — |
| M6 | Parallell scenkörning per kapitel | hela Bibeln < 20 s |
| senare | Grafikkort (samma recept, annan rastrering) | — |

## Källor
- Hertzmann, *Painterly Rendering with Curved Brush Strokes of Multiple Sizes*, SIGGRAPH 98 (mrl.cs.nyu.edu/publications/painterly98)
- Hertzmann & Perlin, painterly rendering (mrl.cs.nyu.edu/projects/npr/painterly): stor pensel först, liten bara där det skiljer
- Dudley & Grimm 2007 (scitepress): en färgmassa är lövverket, representativa löv bara på vissa ställen
- Gurney Journey, Foliage part 1 (2012): stora former först, mjukt först, skarpt sist
- Draw Paint Academy: big simple shapes; How to paint grass (detaljer där informationen finns)
- Creative Bloq: fewer colours and bigger brush strokes
- The Artist (Paul Weaver): economy of brushwork; '20 miles into 20 inches'
- Watercolour Workout: stam och grenar i ett drag
- css-tricks (färre punkter), ApexCharts render cost lab (kostnad per DOM-nod)
- Egen mätning: gen/ritkostnad.rs → ut/ritkostnad.txt

## Läge (5 dec 2026)

- **M2 gjord, första omgången:** `src/pensel.rs` (inga beroenden) målar ur `design/recept.rs` i wasm vid start. KLAD:s slump, färgrymd (OKLab), ljusmodell och lövkant är porterade; blockning med opaka valörer i stället för lövrutnät.
- **Mätt (`rx gen/mala.rs`):** 37 motiv målade på 1,6 ms; 151 kB SVG i DOM (KLAD-bakningen: 26 motiv, 3,9 s, 1164 kB). Hus 3,3 kB i stället för ~200 kB. Alla motiv inom budget (≤ 40 element, ≤ 24 kB, ≤ 1,5 ms att rastrera).
- **Spelet:** sidan 1943 kB (förut 2155 kB) med 11 fler motiv; `klad.bin` borta ur wasm. KLAD-bakningen (`gen/klad_bak.rs`) ligger kvar som facit, utanför kedjan.
- **M1 delvis:** opaka skuggor och budgetar i bygget är gjorda; kurvor i stället för punkter återstår.
- **Nästa:** frö-ark att välja ur (`rx gen/mala.rs 8` → ut/pensel_fron.svg, val till design/valda.rs); kurvor; detaljnivåer; komposition (en örtagård med fler träd, buskage i grupper); berg och mark med samma pensel.

## Strategierna vi kommit fram till (samlade 5 dec 2026)

1. **Recept, inte drag.** Ett motiv = sort + frö + färger + reglage (några byte). Dragen räknas fram i wasm vid start; samma frö ger samma bild.
2. **Måla som en människa.** Stort först (silhuett, 2–3 opaka valörer), accenter bara i silhuetten och där ljus möter skugga, tusch sist. En budget per motiv, inte en täthet per yta.
3. **Det dyra är överlapp och antal element**, inte punkterna (mätt i gen/ritkostnad.rs). Opakt, samma färg i ett element, inga stora halvgenomskinliga lager.
4. **Förankra allt i världen.** Ingen egen parallaxfaktor: projektionen ger rätt fart. Mönster på skärmen ger duschdörrseffekten.
5. **Rimliga mängder med källa** (design/mangd.rs): täthet per hektar, antal ur texten (tre kors), rader (pelare). `verk mangd` kontrollerar rimlighet och budget.
6. **Detaljnivåer:** samma recept i tre nivåer (nära, mellan, fjärran). Fjärran = bara blockningen. Så kan en lund gå djupt utan att bilden blir dyr.
7. **Delbibliotek och variationer (Photoshops smarta objekt):** måla en del en gång (stam, krona, dörr, fönster), återanvänd med spegling, sträckning, böjning, omfärgning, beskärning. `<symbol>` + `<use>`.
8. **Unikt mot återanvändbart:** det du beskrivit särskilt (ett visst berg, en viss plats) är ett eget fast recept och varieras aldrig automatiskt; träd, buskar, stenar är baser som varieras.
9. **Din hand som frö:** dina drag (SVG eller punkter) mäts – vingel, tryck, riktning, längd, lyft – och blir penselns handstil och frö. Ingen kopia av bilden.
10. **KLAD som lärare och facit,** penseln som verktyget: KLAD:s algoritmer porteras när de behövs, KLAD själv jämför.
11. **Iterera över tiden, överarbeta inte en bild.** Många förslag (frö-ark), behåll de bästa, nästa omgång börjar därifrån.
12. **Färdiga verktyg + rx-kedjor:** tal, färger, frön och reglage är parametrar (`verk mala …`, `rx dev/svep.rs …`); kompilera bara för nytt beteende, då med profilen snabb.
13. **Budgetar med varning och fel i bygget, mät först, optimera bara det som går över** (dok/STRATEGI.md).
14. **Grafikkort senare:** samma recept, annan rastrering.
