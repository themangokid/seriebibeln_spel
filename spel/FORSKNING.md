# Spelet – research och beslut (2026-12-04)

Spelet är motorn. Serien (stillbilder), filmen (uppspelning) och redigeraren (WASD) är tre sätt att visa samma värld.
Här står vad jag läste, varifrån, och vad jag valde. Inget är uppfunnet. Där jag förenklar står det.

## 1. Värld och djup (2.5D)
- Beat 'em up-spel (Streets of Rage, Golden Axe) tecknas i 2D men har en 3D-värld: varje sak har X, Y och Z, och skuggan visar var på marken den står (Unity-forum, Construct-forum).
- Hopp sker på höjdaxeln ovanför skuggan. Ritordningen är `depth = -y` på markplanet (GameMaker-tutorial "Z-Axis Movement").
- **Beslut:** världen är riktig 3D i meter: X åt höger, Y uppåt, Z mot kameran. Figurerna är platta utskurna figurer som står i den (billboards).
  - Kameran är en nålhålskamera, som `src/scen3d.rs` redan använder.
  - Ritordningen är avståndet till kameran (målarens algoritm).
  - Ett barn (ryttare, person i båt) ritas med sin förälder.

## 2. Fysik
- Rapier har en färdig kinematisk karaktärskontroller. Den stannar vid hinder, glider på lagom branta sluttningar, kliver upp för trappor och över små hinder och kan "snäppa" ner till marken (rapier.rs, Character controller och Snap-to-ground).
- Godot visar att snäppningen ska stängas av under ett hopp.
- **Beslut:** `rapier3d` används för mark, klippor, stenar, båtar, kedjor och skärvor.
  - Personer och djur är kinematiska kapslar som styrs av kontrollern. Hopp har egen gravitation, och snäppningen är avstängd i luften.
  - Lösa saker är dynamiska kroppar.

## 3. Saker som går sönder
- Spel brukar förfraktura (Battlefield och många studier): den hela saken byts mot färdiga bitar vid en kraftig stöt, och bitarna blir fysikkroppar (Springer 2022, NVIDIA/SIGGRAPH 2013).
- 2D-Voronoi används för att skära bitarna (Kotsinas och Tholén 2021).
- **Beslut:** en sak som kan gå sönder (kedja, kruka, sten) har en uppsättning bitar. Ett frö bestämmer hur den skärs.
  - Vid brott byts den hela saken mot dynamiska bitar som får en impuls.
  - En kedja är länkar sammanfogade med leder. Brottet tar bort lederna.

## 4. Skelett, gång och IK
- Spine-modellen har ben i ett träd med föräldern först, platser (slots) med bilagor (attachments) och en ritordning över platserna (Esoteric Software, "Runtime terminology").
- En gång byggs av fyra nyckelposer per steg, kontakt, ner, passage och upp, och sedan spegelvänt med det andra benet (Wikipedia "Walk cycle", Autodesk, BMCC).
  - Kroppen är lägst i "ner" och högst i "upp".
  - Ett vanligt antal är 8 bilder per cykel (Adobe).
- Tvåbens-IK löses analytiskt i 2D med cosinussatsen. Man väljer åt vilket håll leden böjs (Ryan Juckett, Godot TwoBoneIK, Simon Yeung).
  - Det används för att sätta fötterna på marken och händerna på saker.
- Disneys 12 principer (Thomas och Johnston 1981): förberedelse, följdrörelse och överlappande rörelse, långsam start och stopp, bågar och squash/stretch.
- **Beslut:** varje figur har ett skelett (höft, rygg, nacke, huvud, två armar och två ben med tre ben var, plus mantel). Rörelser är tidslinjer per ben.
  - Gången har de fyra poserna gånger två.
  - Fötterna låses i marken med tvåbens-IK.
  - Rörelser blandas mjukt (crossfade).

## 5. Munnar
- Standarden har åtta munformer: A (m, b, p), B (s, d, k, t, i), C (e, a), D (ä/A, E), E (o), F (u, oo), G (f, v) och X (tyst) (Toon Boom Harmony). Rhubarb Lip Sync använder samma uppsättning.
- **Beslut:** munnen följer bokstäverna i repliken medan bubblan "sägs". Det är anpassat till svenska: å och o blir E, u, y och ö blir F, och ä blir D.
  - Munrörelsen finns alltid med, men står still när ingen talar.

## 6. Pratbubblor
- Bubblan läggs nära talaren och svansen pekar mot munnen (Chun m.fl. 2006, arXiv 2101.11111).
- Läsordningen hålls med en etikettplaceringsalgoritm från kartografin.
- Bubblor ska inte omsluta andras svansar (patentet "generating comic panels").
- **Beslut:** varje bild prövas flera lägen runt huvudet: ovanför, ovanför till vänster eller höger, bredvid.
  - Ett läge kostar mer om det täcker ansikten, andra bubblor eller hamnar utanför bild, och om svansen blir lång.
  - Läget fjäderdämpas så att bubblan följer talaren mjukt utan att hoppa.
  - Texten är bokstavskonturer (samma som serien), så den ryms alltid.

## 7. Kamera
- En död zon låter figuren röra sig fritt i ett fönster innan kameran följer (Itay Keren, GDC 2015, "Scroll Back"; GMTK).
- Kameran utjämnas och ser framåt i rörelseriktningen. Skakning används för stötar.
- **Beslut:** kameran ramar in den som talar och den som lyssnar, med död zon och utjämning. Skakning används för storm och smällar.
  - Bildutsnitten total, helbild, halvbild och närbild är brännvidder.
  - Seriebilden är ett ögonblick ur filmen.

## 8. Effekter
- Partiklar föds i en takt, lever en bestämd tid och har hastighet, gravitation, spridning och slump (Godot Particle systems 2D, Unity).
- Vågor görs som en summa av Gerstnervågor. De flyttar också vattnet i sidled och ger skarpare toppar, och båtar kan gunga på dem (NVIDIA GPU Gems kapitel 1; Unreal använder dem fortfarande).
- **Beslut:**
  - Sjön har 3–4 Gerstnervågor som stormen förstärker. Båten följer vattnets höjd och lutning.
  - Regn, skum, damm och mörker (besatthet, som rök) är partiklar.
  - Allt styrs av ett frö, så att inget brus sparas.

## 9. Flockar och flykt
- Reynolds styrbeteenden: söka, fly, förfölja, undvika, ankomst och vandra. En flock får man av separation, riktning och sammanhållning (Reynolds 1987 och 1999, Princeton).
- **Beslut:** de som flyr, jagar, flockas eller följer någon (svinhjorden, folket, lärjungarna) styrs med dessa beteenden och går via karaktärskontrollern.

## 10. Regi (automatiskt för hela Bibeln)
- Scener i spel är köer av handlingar som väntar på att något blir klart (framme vid målet, repliken slut), inte bara på tid (Unity "Cutscenes", Godot-design och edw.is).
- **Beslut:**
  - Texten blir takter, en per vers eller replik.
  - Varje takt får handlingar ur en regeltabell (verb → handling, till exempel "steg i båten" → gå till och kliv i, "sov" → ligga och sova, "föll ner för" → knäböja framför).
  - Takten är klar när handlingarna är klara och repliken är läst.
  - Knappen Nästa stegar fram en takt. Spela-läget går vidare själv.
  - Dina rättelser sparas som små rader och läggs på ovanpå.

## 11. Konturer och SVG-storlek
- `vector-effect: non-scaling-stroke` håller linjen lika tjock vid zoom (MDN).
  - Det fungerar inte på saker som visas via `<use>` i Firefox (Bugzilla 1420851).
- SVGO tar oftast bort 25–55 %, och gzip eller brotli tar ytterligare 60–75 % (LogRocket, dev.to, W3C SVG 1.1 bilaga J).
- Att flytta många SVG-element med `setAttribute("transform")` klarar 60 bilder/s (WebKit-bugg 146345, tester av Tobi Reif). Canvas är snabbare vid tusentals objekt.
- **Beslut:**
  - Figurdelarna är egna element, inte `<use>`.
  - Linjetjockleken sätts per figur (roten av skalan) med non-scaling-stroke.
  - Partiklar är en sökväg per system.
  - Spelet sparar inte bilder. Det sparar manus, frön och motorn (WebAssembly) och ritar i webbläsaren, så storleken är några MB.
  - Serien som filer: SVGO-liknande avrundning plus brotli. Det mäts innan det väljs.

## Källor
- rapier.rs: Character controller, Snap-to-ground
- Esoteric Software: Spine Runtime Skeletons och Runtime terminology
- Ryan Juckett: Analytic Two-Bone IK in 2D
- Wikipedia: Walk cycle; Autodesk 3ds Max: Animating a Freeform Walk Cycle
- Toon Boom Harmony: Lip-sync (munformer A–G och X); Rhubarb Lip Sync
- Chun m.fl. 2006: An Automated Procedure for Word Balloon Placement in Cinema Comics
- Itay Keren, GDC 2015: Scroll Back – The Theory and Practice of Cameras in Side-Scrollers
- Godot docs: Particle systems (2D)
- NVIDIA GPU Gems kapitel 1: Effective Water Simulation from Physical Models
- Reynolds 1999: Steering Behaviors for Autonomous Characters
- MDN: vector-effect; Mozilla Bugzilla 1420851
- LogRocket: SVGO cost-benefit; W3C SVG 1.1 bilaga J

## 12. Färdiga Rust-bibliotek (sökta via JavaScript-namnen, december 2026)
- **oxvg:** en Rust-motsvarighet till SVGO. Den kan köras som CLI, bibliotek eller wasm och är flera gånger snabbare på vissa uppgifter. Används för exporterad serie.
- **kurbo:** förenklar och förskjuter Bézierkurvor (Raph Levien). Används när konturerna ska förenklas.
- **noise:** Perlin, OpenSimplex och Fbm (`noise = "0.9"`). Används för berg, moln och terräng per plats.
  Mätt 2026-12-04: ren kompilering 2,1 s (beroenden num-traits, rand, rand_xorshift), wasm +32 kB (4,20 → 4,24 MB före gzip).
  Infört för bergen: höjd = Fbm(världens x). Det rättar ett fel: slumpvandringen började om vid bildkanten i varje
  bild, så bergen gled när kameran panorerade.
- **keyframe:** easing (även egna Bézierkurvor) och tidslinjer som CSS @keyframes.
- **spine2d:** Spine-runtime i ren Rust som fungerar i wasm. Den är bara användbar med figurer exporterade från Spine, så den används inte här eftersom figurerna genereras.
- **brotli:** komprimerar bättre, men webbläsaren saknar uppackare för den i DecompressionStream. Därför används gzip via flate2.

## 13. Leder, lager och vad som var normalt (2026-12-04)

**Leder.** Toon Boom Harmony ritar konturen i ett eget lager (Line Art) och färgen i ett annat (Colour Art), och täcker lederna med en färglapp (Patch/Auto Patch) så att skarven inte syns. Vi gör samma sak: `rigg::lem` ritar först konturen för hela armen eller benet som en path, sedan färgen ovanpå. Handen är en riktig cirkel. Källor: docs.toonboom.com (Art Layers, Patch Articulation, Auto-Patch).

**Lager.** Toon Boom (översta lagret syns framför), Spine (ritordningen är en uttrycklig lista; mantelns bakre del först; kläder över en del behöver en egen plats i listan) och Godot (den bortre armen bakom höften och bålen) säger samma sak. Ordningen står i `design/lager.rs`; `rigg::rita_person` ritar i den ordningen. Benen ligger under tunikan och syns bara nedanför fållen. Testet `lagertest` kontrollerar det för stå, gå, sitta, knäböja, falla ner och ligga till bords.

**Normalt.** `design/normalt.rs` säger hur man åt, bad och bar, med källa för varje rad:
- Man låg till bords vid måltider (WOL, biblicaltraining "Triclinium").
- Påsken åts stående, i hast (2 Mos 12:11).
- Man åt också gående (Mark 2:23).
- Man stod ofta och bad, med lyfta händer (Mark 11:25, 1 Tim 2:8), knäföll (Luk 22:41) eller föll på sitt ansikte (Matt 26:39).
- Man bar på axeln (1 Mos 24:15), och kvinnor bar på huvudet.

Regissören väljer ställning ur tabellen (`regi::sed`). "bad honom" (vädjade) skiljs från bön till Gud. "åt" + pronomen är en preposition, inte att äta.

**Ärm och axel (rättat 2026-12-04).** Ärmens runda ände gav en kontur över axeln (en söm genom tunikan) och ett "hål" vid armbågen. Nu enligt Toon Booms classical articulation (konturen tas bort där delen överlappar, färgen täcker): ärmen är ett rör i tunikans färg utan kontur närmast axeln, med rak manschett strax nedanför armbågen. Underarm och hand är en form som kommer ut ur ärmen.

**Huvudet som vickade (rättat).** Huvudet ritas i egna koordinater med `scale(k)`, och k avrundades till en decimal. 0,43 blev 0,4, så huvudet bytte storlek i hopp när kameran zoomade eller figuren gick närmare. Skalan skrivs nu med fyra decimaler (testet `huvudet_foljer_zoomen_mjukt`).

## 14. Miljöer, texturer och tider (2026-12-04)

- **Former:** `gen/miljo.rs` genererar 36 symboler: buskar, träd, olivträd, moln, stenar och hus, med markmönster för sand, gräs och sten. De ligger en gång i `<defs>` (~69 kB) och ritas med `<use>`.
  - Buskar och trädkronor är flera klumpar med polärt brus. Konturerna ritas först och färgen ovanpå, samma teknik som för lederna. Ljusa klumpar sitter uppe till vänster och klipps till formen.
  - Moln är överlappande cirklar med mörkare bas (lexaloffle cloud generator; Erkaman/cloud_gen gör vektormoln som SVG).
- **Textur:** feTurbulence är litet men kostar beräkning för varje oktav (css-tricks). Vi ritar om varje bildruta, så vi använder ett mönster, som kan återanvändas i alla storlekar utan att filen växer (sitepoint).
- **Blinkningar:** ögat stängt 120 ms. En blinkning varar i snitt 100–150 ms enligt UCL och 100–400 ms enligt Harvard Database of Useful Biological Numbers (Wikipedia/Blink). Tiden mellan blinkningar är log-normal med medel 5,2 s och sd 3,1 s, kraftigt högerskev (PubMed 21345986).
- **Rörelse:** buskar och träd svajar ±1,2° med ungefär 3,5 s per sväng. Molnen driver med olika fart efter avstånd. Dyningen går 40 % långsammare utan storm.

**Övergångar (2026-12-04).**
- **Kontaktskugga:** en radiell gradient `#kontakt`, mörkast närmast marken, under figurer och saker. En förankrande skugga ska bli allt mörkare ju närmare marken (O'Reilly, Grounding Objects with Shadows). Drop- och kontaktskuggor är olika saker (strawberry.squarespace).
- **Dis vid horisonten:** luftperspektiv, med lägre kontrast, kallare toner och mindre detaljer på avstånd (LibreTexts). Horisontens hårda linje mjukas upp av dis (naturephotographers.network).
- **Vägg mot golv:** mörk gradient `#ao`.
- **Land mot vatten:** våt sand `#vat` och en skumkant.
- **Foten av buskar och träd:** grästuvor.

## 15. Parallax och mängder (2026-12-05)

**Parallax: allt förankras i världen.** Ett mönster eller drag som sitter fast i bildplanet ger *duschdörrseffekten* (shower door effect): man tycks se scenen genom ett mönstrat glas, och figurerna glider fel mot marken. Botemedlet i litteraturen: dragen skapas i 3D, fästa vid ytan, och ritas som 2D-drag efter projektionen (Meier 1996, *Painterly Rendering for Animation*). Därför (src/forankrat.rs, prov för varje del):
- markens drag ligger i fasta världsceller (djupband i världens z, större celler längre bort) och projiceras ett och ett;
- molnen ligger i världen och driver med vinden; upprepningen sker utanför bild;
- bergens och vattnets punkter ligger i fasta rutnät; vattenbandens färg efter radnummer, inte efter vågen vid kameran;
- ingen egen "parallaxfaktor" någonstans: projektionen ger rätt fart för varje avstånd.
- Alternativ som valdes bort: perspektivband som i gamla arkadspel (Street Fighter II, OutRun, *Lou's Pseudo 3d Page*) – SVG saknar perspektivtransform, och fasta världsdrag löser också "världen tar slut".

**Mängder (design/mangd.rs, `verk mangd`).** Täthet per hektar, ett antal ur texten, eller en rad. Rimligt spann med källa, typvärdet ritas; en bild har en budget (saker och SVG-element). Källor:
- Olivlundar: traditionella, obevattnade lundar har glest planterade träd, 80–120 per hektar (Olive Oil Times om IUCN-studien); gamla medelhavssystem från 12 till 75 träd per acre (Vossen, UC); traditionell lund under 100 träd/ha (Olivaterm, Universidad de Jaén).
- Dadelpalmer: traditionella oaser över 150 palmer/ha (Sustainability 12:4054, 2020); modern plantering 10 × 8 m = 125/ha (FAO, Zaid & Botes).
- Batha i Galiléen: dvärgbuskar (Sarcopoterium spinosum), buskarna täcker i snitt 41,9–49,1 % utan bekämpning (Henkin m.fl., Journal of Range Management).
- Judeens öken: växtligheten samlas i wadier, sluttningarna nästan kala (Danin, Orshan & Zohary 1975; Danin, *Desert vegetation of Israel and Sinai*).
- Antal ur texten: tre kors (Mark 15:27), en eld (Mark 14:54), två kedjor (Apg 12:6), en skriftrulle (Luk 4:17), ett skepp (Apg 27), en tron (Upp 4:2).
- Övriga rader är bedömningar och står så i tabellen.
