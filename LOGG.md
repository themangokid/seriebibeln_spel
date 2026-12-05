# Logg – vad användaren bad om och vad som gjordes

En rad (eller några) per tur, nyast sist. Användarens ord i citat när de är viktiga. Stående anvisningar flyttas till `CLAUDE.md`.
Äldre arbete (före 2026-12-04 kväll) finns bara i `git log`.

## 2026-12-04
- KLAD: "använd klad för allt … skicka bara datan och låt wasm rita" → `gen/klad_bak.rs` (KLAD som referens), egen pensel `src/pensel.rs` som målar ur recept i wasm; `MALA.md` (koncept: recept i stället för drag).
- Lång anvisning: GPU senare, lära sig måla, färre drag, måla om hela Bibeln på ~20 s, parallellt, rx/rsk-program i stället för fritt arbete → recept + budgetar.
- "Kopiera allt du behöver. Överarbeta inte en bild, iterera över tid."

## 2026-12-05
- Bilaga: parallaxen trasig, för få föremål (kolla verkliga antal), frö/slump, förfina alla tillgångar, återanvänd Photoshop-sättet, unik vs återanvändbar; "måla inget nu, resonera" → resonemang.
- "Ja, kör." → parallax löst (`src/forankrat.rs`), mängdtabell med källor (`design/mangd.rs`, `verk mangd`).
- "Fråga dig först: vad tar så lång tid? … iterera Bibeln på ~10 s" + mitt i: inget ooptimerat arbetsflöde, kolla processer, tre oacceptabla saker (GB, extrem tid, segt spel), strategidokument med om-så-regler, kompilerat program kedjat med rx → kedjan hoppar över oförändrade steg, profil snabb (13 s → 1 s), Markusprov 129 s → 12,5 s; `STRATEGI.md`; `verk mala` + `dev/svep.rs`.
- "3,8 GB är för mycket … ta bort debug … detaljnivåer … skriv ner strategierna … måla mycket, minst tre omgångar per sak" → 3,8 → 1,2 GB (`dev/stada.rs`), tre detaljnivåer, 13 nya motiv.
- "Fortsätt med himmel m.m." / "Gör alla personer och föremål också." → himmel, berg, väggar, tunika, mantel, hår, kruka, korg, bröd, båt.
- "Måla vilken scen som helst ur Bibeln från noll … använd programmen" / "1 Mos med Adam och Eva" / "Fortfarande fel" / "bara en ögonblicksbild, se vad bygget saknar, avbryt om det tar för lång tid" → `dev/scen.rs`, 1 Mos 3:8–13.
- "Det ska bara vara 2 personer" + "Gå igenom alla kombinationer … gör det robust så vi kan arbeta med hela Bibeln" → provet över 66 böcker i kedjan, huvudpersonen ur texten, 1 Mos 3:12 bara Adam och Eva.
- Kritik: "du insåg inte att du behövde generaliserade rx-program för hela Bibeln, fast det sades uttryckligen och underförstått" → fyra steg föreslogs; "YES." → (1) `verk/kor/dev/scen.rs BOK` utan omkompilering (`src/las.rs`), (2) varje kontroll tar boken, (3) regler som tabeller (`design/bokplats.rs`: reservplats per bok, Jesus i GT = röst), (4) spärrhaken `dev/checks/markusfritt.rs`. Hela 1 Mos fysik 0 fel; Jes 25:9 1 fel.
- "Fortsätt metaanalysen genom att läsa gamla prompter … resonera bara" → jag letade felaktigt i andra chattar och på disken. Användaren: "NEJ, I DEN HÄR CHATTEN" → regeln står nu i `CLAUDE.md`.
- "Berätta läget i alla dimensioner" → tabell per område; största luckor: spelet i webbläsaren bara Markus, fysik saknas för 63 böcker, pronomen 62 %, disk 1,9 GB, dokumenten efter.
- "Dokumenten släpar. FIXA. Logga ordentligt så jag slipper upprepa mig. Gör sedan de andra målen." → `CLAUDE.md` (stående anvisningar), denna logg, FRAMSTEG/FASER uppdaterade, `dev/checks/dokument.rs`; sedan disk, fysik per bok, spelet för alla böcker, pronomen.
  - Gjort: CLAUDE.md + LOGG.md + dokumentkontroll; disk 2,1 → 1,75 GB med självstädning i kedjan; `dev/fysik.rs` (fysik per bok i rotation, krasch-säker – rx lade tillbaka tabellen när skriptet föll, nu blir en krasch en rad) och kapiteldelningen i `kor` rättad (HAG kraschade); spelet i webbläsaren för alla 66 böcker (`src/manus.rs`, `verk manus`, ut/manus/BOK.js, `?bok=`), kontrollerat i Chrome med ett eget DevTools-verktyg (`dev/webblasare.rs`: rx:s rendered_dom väntar inte på wasm). Mitt misstag igen: en kvarglömd `cat > /dev/null` hängde ett kommando i 10 min.
- "Du har ju redan genererat hela bibeln, varför använder du inte det eller iaf tar hänsyn, det fortfarande blandning mellan Markus och 1 Mos" → spelet läser seriens plan per vers (plats, tid, vilka som är i bild): `src/manus.rs` (las_serie, Plan), `spel::las::plan`, `design/serieplats.rs`, `regi::takter_ur_plan`; ny plats "rymd". 1 Mos 1 har inga människor längre (var tre män på en savann), 1 Mos 3:12 bara Adam och Eva; textens egen platsflytt går före seriens rutbyten (Markus-referensen 0 skillnader); talare med kropp är alltid med. Pronomenregeln (objekt efter preposition) gav 0 (805/1297 före och efter) – kvar men utan effekt.
  - Fysik för alla 66 böcker med dagens kod (seriens plan): 53 utan fel, 8 fel kvar (talare utanför bild, en talare i fel skala, djur som talar utan kropp: åsnan, örnen). Före planen: 31 utan fel, 227 fel.
- "Markus var ett test … ta itu med diskrepansen mellan Markus-spelet och resten av Bibeln. Alla delar ska vara som Markus. Om redan gjort, gör inte igen. Annars gör inget och förklara vad du behöver ledning med." → inget nytt arbete; svar med diskrepanserna och frågorna (se svaret i chatten); regeln står i CLAUDE.md.
