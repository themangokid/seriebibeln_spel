# Plan: Versregistret – ett beslut per vers, med kvitto (2026-12-09)

**Läge 2026-12-16: steg 1–3 gjorda** ("fortsätt med vad du vill men se över projektet"): kolumnerna och reglerna i `spel/design/register.rs`, registret `spel/examples/register.rs` → `spel/register/BOK.tsv` (incheckad ögonblicksbild, ~1 MB för hela Bibeln) och `spel/ut/register/REGISTER.md`. Regissören sparar nu varför platsen byttes (`Takt::plats_kvitto`); inget beteende ändrat, och registret bevisar varje körning att spelets väg (manus-texten genom regissören) ger samma plats och samma personer i alla 31 170 verser. Spärrhake och facit (`lib/register_facit.tsv`, tom tills du granskar) i kedjan. Tid: ~12 s för hela Bibeln med beviset (planens budget 2 s gällde registret utan bevis; regissören själv tar ~6 s). **Steg 4 gjort samma dag** ("fokusera på regissören, tid och rörelse och versregistret"): ordningen texten → data → plan → arv → reserv gäller nu platsen (regissören, som förut), orten (bibeldatan, sedan planen, ärvd där planen saknar stöd i texten), tiden (`regi::tid_i`: berättarens tidsord före planens tid, ärvd i scenen) och vem som gör vad (`regi::strikt_subjekt`: ett namn vid verbet före regissörens gissning). Registret visar handlingarna per vers (`gor`) och subjektens kvitto (`subjekt`: T ur texten, G gissat, och rättningarna). Steg 5 i praktiken: spelet och registret går genom samma regissör, och beviset fäller kedjan om de skiljer sig – två sanningar kan inte uppstå. Steg 6–8 väntar.

**Ursprungligen bara en plan.** Du väljer om och när stegen körs.

## Problemet

Spelet fattar i dag sina beslut per vers på många ställen samtidigt: platsen i `regi.rs`, `plats.rs`,
`design/serieplats.rs` och `design/bokplats.rs`, figurerna i `rollista.rs`, tiden på dygnet ur seriens plan och
föremålen ur ordlistan. Varje beslut räknas fram på nytt varje gång, och ingenstans står *varför* det blev så.
Därför är fel dyra: man ser dem bara genom att spela, och när en regel ändras vet man inte vilka verser som
påverkades.

Källorna vi har täcker olika mycket och säger ibland emot varandra:

| Källa | Täcker |
|---|---|
| Bibeltexten (vår svenska) | alla 31 170 verser |
| Seriens plan (`../bibel/manus/bocker`, 29 551 rutor) | 25 231 verser med ort, platssort, tid och figurer – men grov (hela Jona står i "Jafo", Jona 1:1–2 "på havet") |
| Bibeldatan, platser (Theographic/OpenBible) | 4 878 verser (16 %) nämner en plats med koordinat |
| Bibeldatan, personer | 16 522 verser |
| Talare (MACULA, TAHOT) | 3 456 verser |
| Konflikter som redan hittats | 7 179 (mest "nämnd men inte i planen", 1 221 om ort) |

84 % av verserna nämner alltså ingen plats. Där måste platsen ärvas, och det är där felen uppstår.

## Idén: Versregistret

**En tabell, en rad per vers, en kolumn per beslut som spelet behöver.** Varje värde har ett *kvitto*:
vilken källa det kommer från och hur säkert det är. Spelet läser bara registret. Kontrollen läser samma register.
Det finns alltså en sanning, inte två.

En rad (Jona 1:3) skulle se ut ungefär så här:

| Kolumn | Värde | Kvitto |
|---|---|---|
| plats (geo) | Jafo | **T** texten: "begav sig ner till Jafo" |
| platstyp (bakgrund) | hamn → `sjöstrand` | **D** bibeldatan: Jafo = stad vid kusten |
| scen | JON-03 (ny: platsbyte) | **R** regel: ny plats |
| inne/ute, tid, väder | ute, dag, klart | **P** seriens plan / **A** ärvt |
| i bild | Jona, skepp | **T** + **P** |
| talare | berättaren | **D** |
| föremål | skepp → `recept: båt` | **T** ord i versen → ordlistan |
| tillgångar (SVG) | bakgrund `sjöstrand#jafo`, `båt`, figur Jona | **R** härledda ur raden |
| visas som | film | **R** (prompt 4, senare) |

Kvittona är **T** text, **D** öppna data, **P** seriens plan, **A** ärvt från förra versen i samma scen,
**R** regel/reserv och **F** facit (granskat av dig). Ett värde utan kvitto finns inte.

### Ordningen mellan källorna (fast, i en tabell)

1. **F** facit: det du har granskat vinner alltid och är låst.
2. **T** texten: ord i versen ("gick till Jerusalem", "i båten", "på kvällen").
3. **D** öppna data: platser och personer per vers, talare.
4. **P** seriens plan: där den inte säger emot 2–3.
5. **A** arv: samma scen, samma plats tills texten säger något annat.
6. **R** reserv: bokens plats (`bokplats.rs`).

Det är redan principen i CLAUDE.md ("texten bestämmer, sedan seriens plan"). Skillnaden är att den står på
ett ställe och att varje vers visar vilket steg som avgjorde.

## Kontrollen: regler som kollar varje vers

Reglerna är en tabell i Rust (`design/register_regler.rs`). Varje regel är en rad med ett namn, ett test och hur
allvarligt det är. Exempel:

- **Gud aldrig i bild; Jesus inte i GT; Jesus aldrig spelbar** (finns redan, flyttas hit).
- **Platsen måste ha stöd:** en geo-plats kommer från versen själv eller ärvs inom en scen, aldrig från ingenstans.
  (Jona 1:1–2 "på havet" fångas: ingen vers har nämnt havet än.)
- **Hopp på kartan:** två verser i rad med platser mer än ~30 km isär utan ett rörelseverb (gick, drog, for,
  seglade) flaggas.
- **Typen stämmer med platsen:** en stad i bibeldatan blir inte "öken"; en sjö blir "sjöstrand" eller "på sjön".
- **Källorna säger emot varandra:** listas (konflikttabellen finns redan) och avgörs av ordningen ovan, med
  kvittot synligt.
- **Varje tillgång finns:** varje id (bakgrund, recept, figur) går att slå upp. Annars blir det en platshållare
  och en rad i ritkön.
- **Budget per scen:** antal delar och kB inom det som klarar 144 bilder/s (siffrorna ur Mätprov).

### Tre skydd mot att det glider

1. **Ögonblicksbild per bok** (`ut/register/BOK.tsv`, incheckad): när en regel ändras visar `git diff` exakt
   vilka verser som ändrades. Ändras 400 verser i 1 Mosebok av en regel som gällde Jona syns det direkt, och
   `git revert` tar tillbaka det.
2. **Spärrhake** (som `markusfritt`): antalet flaggor per sort får bara gå ner. Kedjan fäller annars.
3. **Facit**: verser du har granskat (`lib/register_facit.tsv`) jämförs vid varje körning. Avviker registret
   från facit fälls kedjan.

## Snabbt: några sekunder för hela Bibeln

- **Ett kompilerat verktyg** (`verk register [BOK]`), inte ett skript. Allt i minnet, böckerna parallellt
  (rayon). Bibeldatan läses en gång. Hela Bibeln i regi och fysik tar redan 3,4 s; registret ska klara sig
  under 2 s. Mätt, och med en regel om att avbryta och tänka om om det inte går.
- **Bara det som ändrats:** varje bok får en hash av sina indata (text, plan, data och regler). En oförändrad
  bok hoppas över, som i `dev/make.rs`.
- **Litet:** 31 170 rader × några tal ≈ 0,5 MB. Registret följer med varje boks manus, som redan laddas per bok,
  och spelet räknar inget av det själv.

## Scener och vad som ska laddas

- **Scen** = verser i följd med samma plats, samma personer och obruten tid. Gränsen sätts när platsen byts,
  vid tidsord ("nästa dag", "på kvällen") eller när nya personer kommer in. Scenen är enheten för att ladda.
- **Manifest per scen:** listan över tillgångar (bakgrund, föremål, figurer) som scenen behöver, med vikten.
  Sidan kan ladda nästa scens tillgångar i förväg, i små bitar, enligt samma tanke som den stora nivån i
  rutor (`IDEER-KARTA.md`).
- **Samma plats ser alltid likadan ut:** bakgrundens frö kommer från geo-platsen (Jafo, Jerusalem), inte från
  versen. Det är grunden för att kunna känna igen en stad.

## Stegen (8)

| # | Steg | Klart när | Ungefär |
|---|---|---|---|
| 1 | **Inventera besluten:** lista allt spelet bestämmer per vers och var i koden det görs i dag. Det blir kolumnerna, som ett frö i `design/register.rs` | En tabell med kolumner, var de räknas i dag och vilka källor som finns | liten |
| 2 | **Registret utan ändrat beteende:** verktyget bygger raderna med kvitton ur exakt de regler spelet har i dag | Registret ger samma plats, tid och figurer som spelet för 100 % av verserna (bevisas mot `verk takt`) | mellan |
| 3 | **Reglerna och skydden:** regeltabellen, ögonblicksbilderna, spärrhaken och facit | `rx verify` kör dem; en rapport per bok med flaggorna först | mellan |
| 4 | **Ordningen mellan källorna:** byt till ordningen F → T → D → P → A → R och se diffen | Diffen per bok granskad i stickprov; flaggorna går ner | mellan |
| 5 | **Spelet läser registret:** dubbla beslut i `regi.rs` och `plats.rs` tas bort | En väg; hela Bibeln fortfarande panik 0, fysik som förut, 144 bilder/s | mellan |
| 6 | **Scener och manifest:** scenindelning, tillgångar per scen, budgetkontroll | Varje scen har ett manifest; inget id saknas utan att det står i ritkön | mellan |
| 7 | **Granskning:** en sida per bok (som kontaktarket) med flaggade verser överst, kvittona synliga och en knapp som skriver facit | Du kan granska en bok på några minuter | liten |
| 8 | **Ritkön ur registret:** det som saknas, sorterat efter hur många verser som behöver det (`gen/ritko.rs` finns) | De vanligaste platserna och sakerna ritas först | liten |

Steg 2 är det viktigaste skyddet: registret bevisar att det ger samma beslut som spelet *innan* något ändras.
Därefter syns varje förbättring som en diff.

## Sedan blir mycket annat bara frågor mot registret

- **Klicka på en stad på kartan:** alla verser och kapitel där den är platsen (inte bara nämnd), med kvitto.
  Jerusalem får en lång lista, sorterad per bok.
- **GT/NT på kartan:** ett filter på samma register.
- **Resor mellan städer** (`IDEER-KARTA.md`): platsbyten med rörelseverb, ur registret.
- **Film, spel eller text per kapitel** (prompt 4): en kolumn till.

## Risker

| Risk | Skydd |
|---|---|
| En fel regel blir fel överallt på en gång | Ögonblicksbilder, diff per bok, facit; `git revert` på en sammanslagning |
| Långsamt | Mät i steg 2; budget 2 s; hash per bok |
| För stort bygge | Bara kolumner som spelet faktiskt använder; nya kolumner först när något behöver dem |
| Två sanningar (spelet räknar själv vid sidan om) | Steg 5 tar bort de dubbla besluten; en kontroll som fäller kedjan om spelet och registret är oense |
| Data vi inte får använda | BibleData (CC BY 4.0) väntar på ditt ja; den vore en tredje källa för personer per vers |

## Frågor till dig innan steg 1

1. Är det här tillfället för **BibleData** (du sa "fråga när vi kommer dit")? Den ger en tredje röst om personer
   per vers, namn på samma person och släktskap.
2. **Facit:** vill du granska stickprov själv (en sida per bok), eller ska bara reglerna och diffen avgöra till att börja med?
