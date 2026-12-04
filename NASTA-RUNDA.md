# Nästa runda – buggar och principer (från granskning 2026-12-04)

Principer (gäller alltid):
- Allt genereras (inga specialfall per bild); vektor (SVG) sparas, aldrig PNG; få punkter per form.
- Inget snett perspektiv som standard (bara i särskilda fall, t.ex. kaos/våld, och då lite).
- Fysik: människor står PÅ marken bakom en förgrundslinje, sitter PÅ något, svävar aldrig.
- Läsordning: berättartext → talbubbla; huvuden får aldrig kapas; rutor får göras större (sidantalet är fritt).
- Sök hur serietecknare gör (som inspiration, inte facit) innan en ny lösning byggs.

Buggar att fixa (med exempel från granskningen):
1. Stående pose bakifrån/framifrån ser onaturlig ut (armar stela, hela figuren som en kloss). Studera kontrapost/viktfördelning online.
2. Gång: benen spretar i ett stort A, ser ut som ett kliv. Gör en riktig gångcykel (kortare steg, knä böjt, höften följer) – använd `serieverk animera` och välj bästa bilden automatiskt.
3. Händer (öppen hand) ser läskiga ut: fingrarna som separata korvar. Gör hand efter serieguider: vante + 1–2 fingrar avskilda, tumme som kil, färre linjer.
4. Talbubblornas svans blir för lång när talaren står långt bort (och går ibland över andra personer) → flytta bubblan till talaren eller byt utsnitt; svans max ~0,3 × rutans höjd, aldrig över ett annat huvud.
5. Text och bubbla konkurrerar; bubbla utanför rutan; huvuden kapas av textrutor → mät och gör rutan större/ändra utsnitt.
6. Snett perspektiv (lutning, "sned") används för ofta, t.ex. liknelsen om vinsäckar → bara vid våld/kaos.
7. Liknelser: föremål klistras in utan perspektiv (bägare på stranden, ett stort äpple, en sol med strålar). Bygg en "liknelsescen": berättaren/Jesus talar, och liknelsen visas som en egen bild (tanke-/berättarruta) med föremålen i rätt skala och miljö.
8. Sittande: folk sitter i luften → måste sitta på stenbänk/pall/marken (lägg till sittyta automatiskt).
9. Förgrundsregeln: en linje (markplan) som personer inte får korsa; ingen står "i" vattnet eller över floden (Jordan-bilden) om inte texten säger det.
10. Jerusalem (stadsvy): murens torn har fel tjocklek/sidor; husen behöver mer variation, gator, folk.
11. Vass: svarta tjocka streck (extra kontur) – ta bort konturfiltret på tunna former.
12. Saker blir onödigt stora (fisk och bröd större än personerna) → verklig storlek per föremål även när det är "insert".
13. Gruppbilder: tre identiska personer i rad, stora tomma golv → tätare komposition, variation, närmare kamera.
14. Bakifrån: huvudet är en platt oval; ge hår/nacke och öron.

Redan klart (v2.12): handlingssystem (bibel/data/handlingar.tsv), besatt-skugga, synagoga, 31 personer, ljusregel, perspektivregel, etableringsbilder, Markus som HTML.

## Mätbart sedan v2.13 (seriegranskaren + fasta testsidor)
- `serieverk rita` skriver granskning.tsv och granskning.html (de 100 värsta rutorna) bredvid sidorna.
- `rx dev/testsidor.rs ETIKETT` ritar samma 10 kapitel och gör ut/testsidor/jamfor.html (före | efter).
- Baslinje hela Bibeln (v2.13): 13 559 av 29 462 rutor har minst ett regelbrott:
  tom_ruta 7 848, lösa_föremål_utan_personer 2 925, textruta_över_huvud 1 311, snett_perspektiv 844,
  lång_svans 554, svans_över_huvud 348, huvud_kapat_av_kanten 323, sitter_i_luften 109, föremål_större_än_person 27.
- Ordning framåt: (1) tomma rutor + liknelser (egen bildvärld) – störst siffra, (2) textrutor/svansar,
  (3) rörelser från CMU motion capture (BVH från GitHub, fri användning men datan får inte säljas vidare),
  (4) handbibliotek (öppen hand gjord om i v2.13 som första steg).

## v2.15 (körd utan granskning, att dubbelkolla)
Hela Bibeln: rutor med regelbrott 13 559 → 3 937.
- tomma rutor 7 848 → 1 568: liknelser blir en egen bildvärld (varm ton, streckad rundad ram, liknelsens person i
  passande miljö: åker/vingård/äng/hus/sjö), poesi/vishet/profeter/brev visar bokens talare (Salomo undervisar
  "min son", Paulus skriver till "bröder"), berättelser som nämner folk visar folket.
- poesi och brev: bildspråk byter inte plats (Ordspråksboken i ett rum, inte i en grav); inga landmärken i rummet.
- textruta över huvud 1 785 → 161: plats ovanför huvudena mäts efter berättarrutorna, zoom sänker siktpunkten.
- snett perspektiv 844 → 396: högst en gång per kapitel. Sittande utan stol får en sittsten (0 i luften).
- solen som föremål och äpplen i sädesåkern tas bort.
Kvar: lösa föremål 869, lång svans 576, svans över huvud 367, huvud kapat av kanten 320, tomma 1 568.

## v2.16 (körd utan granskning, att dubbelkolla)
Hela Bibeln: rutor med regelbrott 3 937 → 2 442 (Markus: 61 → 41 av 666). Sidor 5 938 → ~6 900 (mer plats åt text).
- Pratbubblor: prövar lägen bredvid huvudet, svansens verkliga längd kostar, svans över annans ansikte kostar;
  reservregel ställer bubblan direkt bredvid talaren. Lång svans 576 → 0, svans över huvud 367 → 84.
  Talare utanför bild: kort svans mot kanten. Nya regler: bubbla_över_ansikte (298), bubbla_över_text.
- Rutor med mycket text blir högre (textlast) och tar mer plats på sidan.
- Lagtexterna (2–4 Mos): Mose eller prästen i bild; 3 Mos vid tabernaklet; 5 Mos: Mose talar.
- Skapelsen (bara Gud handlar) och inserts (detalj) räknas inte som lösa föremål.
Kvar: tomma 991, snett 396, huvud kapat av kanten 321, bubbla över ansikte 298, lösa föremål 229.

## v2.17
- Inga sneda bilder alls (snett perspektiv 396 → 0); även "sned" i manus ritas rakt.
- Ortens identitet: scenplanen skriver `ort:` (namn efter i/till/in/mot/vid/nära/utanför; Jesu "hemstad" = Nasaret;
  annars en anonym scen per bok/kapitel). Bakgrunden sås med miljö + ort: samma ort ser likadan ut genom scenen
  (samma ljus, samma hus), olika orter ser olika ut.
- Synagogan varierar per ort: väggfärger, 2–3 bänksteg, 3–6 pelare, 2–4 lampor, bordets läge, galleri, golvmosaik.
- Antikt rum varierar per ort: fönstrets läge/storlek, antal bjälkar, en egen sak (hylla med krukor, förhänge, korg och örter).
- Att göra: samma variation för fler miljöer (by, gård, tält, palats, fängelse), och unika landmärken per ort
  (t.ex. Kapernaums sjö och båtar, Jerikos palmer, Betanias olivlundar).

## v2.18 – orterna i Markus (efter bilder och arkeologi, som inspiration)
- Kapernaum, Betsaida, Korasin, Magdala: hus av svart basalt (ljus puts i fläckar), fiskebåtar på sjön.
- Caesarea Filippi: kalkstensklippa med Pans grotta, nischer för statyer och källan vid foten (Jordans källflöde).
- Gerasenernas land (Kursi): brant sluttning ner mot sjön med gravgrottor i berget.
- Jeriko: palmoas. Betania/Betfage/Getsemane/Olivberget: lundar av gamla olivträd med knotiga stammar.
- Tyrus/Sidon: hamn med segelskepp. Nasaret: kulle med terrasser och byns hus. Jerusalem på avstånd: mur och tempel.
- Nya orter: Getsemane, Olivberget, Betfage, Golgata, Dalmanuta, Genesaret, Idumeen, Dekapolis; "heter/kallas/på" räknas.
- Ny regel: står_i_vattnet (233 → 1): människor flyttas upp på stranden om de inte är i en båt.
- Att göra: Golgata (klippkulle utanför muren), klippgraven med rullsten (finns som föremål), översteprästens gård
  med eld, Pilatus pretorium, övre salen; basalt även i synagogan i Kapernaum (den första var av basalt).

## v2.19 – första steget mot 3D (src/scen3d.rs)
- Huvudraden står i ett rum i meter och fotograferas av en hålkamera (kalibrerad mot rutans markrad och horisont).
  Blir raden för bred flyttas den bakåt i stället för att krympas på markraden → perspektivrättningar 2 437 → 575.
- Avstånd i meter: två som talar med varandra ~0,9 m isär, andra 0,45 m.
- 180-gradersregeln: utan uttrycklig ordning står varje person på samma sida i alla rutor på samma ort.
- Linjetjocklek: inre linjer i figurer skalas mot zoomen (konstant på skärmen); ytterkonturen var redan konstant.
- Tid: hela Bibeln 10,3 s (2 kärnor), 975 MB SVG.
Nästa 3D-steg: (1) djup-raderna (bak/fram, byggnader, djur) i samma rum, (2) kameran per bildtyp (total/hel/halv/
när/axel) som riktig kamera i stället för zoom, (3) vyval (fram/tre/profil/bak) från vinkeln mot kameran,
(4) skala linjer även i föremål/djur, (5) visa namnlösa personer som texten pekar på (den lame, de skriftlärda).

## v2.20
- Bakgrunden anmäler möbler och väggar som står på golvet (`hinder`: läsbordet och bänkstegen i synagogan,
  väggen i det antika rummet). Ingen får stå ovanpå dem: fötterna flyttas fram på golvet framför och figuren
  blir större i samma perspektiv. Regeln körs efter zoomen. Läsbordet står längre bak vid bänkarna.
- Att göra: fler miljöer ska anmäla sina hinder (brunn, altare, tron, båtar, murar, tält), och i 3D-steget ska
  personerna placeras runt hindren från början i stället för att flyttas efteråt.

## v2.21 – 2.5D-ramverk: baslinje, grupper, kontroll (dev/checks/djup.rs)
Byggt efter hur 2.5D-spel gör (Y-sortering/målarens algoritm med pivot vid fötterna; barn i en förälder-nod sorteras med förälderns origo):
- **Baslinje**: ritordningen är bara fötternas y efter alla flyttar (ingen blandning med djupnivåer). Himmel/flygande först, gudsljus sist.
- **Grupper**: allt som står PÅ/I/håller/rider hör till en förälder. Läget sparas relativt föräldern och läggs tillbaka efter perspektiv, möbler och zoom, så barnet följer med. Barnet får förälderns sorteringsnyckel ± ett halvt steg, och samma lager (bakre/främre), så inget annat kan hamna emellan.
- **Ytor (socklar)**: `design/ytor.rs` säger var på en sak barn står/ligger (bordsskiva, båtens botten, bänkens sits, krubbans kant) och om sakens framkant döljer barnets nedre del (båt, krubba, korg). Barnen fördelas över ytan; två båtar → barnen delas på båtarna.
- Person på bänk/pall/stol/tron sitter; på säng/bår ligger.
- **Marken bär**: efter zoomen står ingen ovanför horisonten (gruppen flyttas ner). Båtar ligger mellan horisont och strandkant.
- Byggnader i bakre lagret flyttas bakåt (perspektiviskt) om någon som står bakom dem skulle ritas framför.
- Scenplanen gör grupper ur texten ("steg i båten", "red på åsnan", "satte sig på tronen") – bara när subjektet och lägesverbet står i samma sats, och "han/hon" bara om exakt en synlig person passar.
- **Kontroll** `rx dev/checks/djup.rs [katalog]`: läser scendumpen (`data-o`, `data-h`, `data-mark`) och räknar djupordning, grupp_delad, utanför, i_möbel, framför_byggnad, svävar, trängsel. Övningsscener som inte finns i Bibeln: `dev/ovning/ovning.txt` (båtar, bord, ryttare, bänk, behållare). Hela Bibeln: 289 → 1 fel. Kontrollen är testad med planterade fel.
Kvar: personer som inte nämns vid namn i rutan (Mark 4:1 "han" = Jesus saknas i bild), fler lägesuttryck ("hade med sig i båten"), saker i händerna/på marken som är för stora, trängsel nära kanten.

## v2.22 – BIBELTEXTEN GÅR ALDRIG UTANFÖR RUTAN (allvarligast)
Orsak till att text gick utanför: sidorna angav typsnittet Comic Neue men bäddade inte in det. Saknar läsaren det används ett bredare reservtypsnitt, och raderna (uppmätta för Comic Neue) blev bredare än rutan.
- **Bokstäverna ritas som former** (`gen/glyfer.rs` → `src/gen/glyfer.rs`, konturer ur Comic Neue Bold; sidan definierar varje använd bokstav en gång). Texten ser då exakt likadan ut i alla visare. Den riktiga texten ligger kvar osynlig ovanpå, så den kan sökas och kopieras.
- Varje rad har dessutom `textLength` (låst bredd) som extra skydd.
- **Allt ryms**: berättarrutornas text krymps tills alla rader ryms på bredden (även långa ord) och alla rutor på höjden. Pratbubblor blir först bredare och sedan mindre tills de ryms. Bubblor flyttas alltid helt in i rutan.
- **Ordalydelsen**: radbrytningen kontrolleras ord för ord mot texten (TEXT_ÄNDRAD), och varje replik måste ritas (REPLIK_SAKNAS). Båda ligger på 0.
- Kontroller: `rx dev/checks/text.rs [katalog]` (alla 91 204 rader i hela Bibeln: ruta_utanför, rad_för_bred, rad_utanför, rad_olåst, rad_utan_kontur = 0). `rx dev/checks/text_webblasare.rs [katalog] [antal]` mäter raderna i headless Chrome, med rätt typsnitt och med ett bredare reservtypsnitt: 0 utanför. Utan låsningen hittar den 133 fel på 11 sidor, så kontrollen fungerar.
- Kostnad: 984 → 1 209 MB SVG, ritning 6,3 → 7,3 s.

## v2.23 – spelet (spel/): spelmotor för serien, filmen och redigeraren
Research och beslut: spel/FORSKNING.md (med källor).
- **Värld:** 3D i meter med en nålhålskamera. Rapier 3D används för mark, klippor, karaktärskontroller (snäpp till marken, hopp) och kedjelänkar som går sönder.
- **Figurer:** skelett med gång i fyra nyckelposer, tvåbens-IK och åtta munformer.
- **Rörelser och vatten:** styrbeteenden (söka, fly, separation), Gerstnervågor och partiklar (regn, skum, mörker, stänk).
- **Regi:** takter ur texten och en regeltabell verb → handling, med subjekt per sats (fokus, "den andra", grupp och ärvt subjekt).
- **Bild:** kamera med död zon, iscensättning (ingen skymmer samtalet) och bubblor som följer talaren. Text som bokstavskonturer.
- **Tal och berättelse delas rätt:** gen/manus.rs. Mark 4:39 "Tig! Var stilla!" | "Då lade sig vinden …". Huvudmanuset har fortfarande felet.
- **Kör:** `cargo run --release --bin kor` (hela avsnittet utan webbläsare: 27 takter, repliker 11/11, 0 fel, 1,7 ms/bild). `rx gen/spelare.rs` ger ut/spelet.html.
- **Kvar:**
  - Himlen blir kvällslila i Gerasa.
  - Mannen knäböjer ibland framför en lärjunge i stället för framför Jesus (målpunkt).
  - Några svin fastnar vid kanten.
  - Överför delningen av tal och berättelse till gen/scenplan.rs.
  - Fler verb i regeltabellen.
  - wasm-opt (4 MB).

## v2.27 – session 3: generiska scener, hela Markus
- Hela Markus som takter (`gen/manus.rs MRK 1:1-16:20`). Platsbyte per takt: rörelse-/lägesverb + plats, sista platsen i takten vinner, bakgrundssatser ("som hade gått") flyttar inte scenen. 39 byten i Markus.
- `Plats::Typ(i)`: vilken plats som helst ur platstabellen – mark, vatten längst bak, inomhusväggar, saker (hus, mur, pelare, träd, sten, bord, eld, trappa, grav). Inga kors, ingen tron (Gud ritas aldrig).
- Scenens roller ställs ut ur rollistan (`scenens_roller`): talare, de som handlar och de som nämns. Den man bara går till eller vänder sig mot dras inte in (inga lärjungar vid dopet).
- Egen byggare för "ute på sjön"; Jesus sitter i båten bara när scenen seglar (`scenen_seglar`).
- Nya rörelser: Ge, Ta, Bara, Ata, Rora (+ glad min). Verbtabellen använder dem.
- `delning::talare_per_vers`: en läsare av talardatan för alla generatorer; Glyssens 'Rare' räknas aldrig, 'Potential' bara när talet fortsätter. 202 NT-verser med berättelse som annars blev repliker (t.ex. Mark 5:14).
- Kameran: klipper till en talare utanför bild; perspektivregeln gäller den verkliga kameran inom 20 m från fokus. Två som går mot varandra jagar inte varandra över kartan.
- `kor … alla`: hela Markus, 678 takter, 416/416 repliker, 0 fel. Spelaren: kapitellista, PgUp/PgDn, serien per kapitel, hopp utan att spola från början.
- **Kända gränser:** korsfästelsen visas utan kors (Jesus står); "Johannes" i Mark 1 blir aposteln, inte döparen; subjektsupplösningen ensam 65 %.
- **Nästa:** fler böcker (Matteus, Lukas, Johannes, Apg) i samma kedja; hängande/korsfäst pose med respekt; namn per kapitel (Johannes döparen före 6:29); bättre "han" (65 %).

## v2.26 – session 2: roller, utseende, röster, brev, platser
- **Talardatan rättad** (gen/talare_ext.rs): rollord matchas bara i huvudfrasen och före stavningslikheten. Förr blev "Jews, the" → "Jesus" (50+ repliker), tjänsteflickan → "Översteprästen", Herodias dotter → "Herodias". 1 066 rader bytte namn (467 i NT). Johannes döparen, Judas Iskariot och de olika Maria har egna namn.
- `gen/rollista.rs` → `src/gen/rollista.rs`: 228 roller i NT (person, grupp, röst, ande, djur, sak). `Roll` är nu ett index i listan; de sex gamla är konstanter.
- `src/utseende.rs` + `design/roller.rs`: utseende ur beskrivning + frö. Riggen har huvudduk, slöja, krona, hjälm, kvinnors långa dräkt och glad min. `examples/galleri.rs` → `ut/rollgalleri.svg`.
- Röster utan kropp: ingen mun, ingen svans; Guds röst som ljus ovanifrån. En talare som saknas i scenen får aldrig någon annans mun (förr föll den tillbaka på Jesus).
- Breven: författarens röst (`regi::brev`, KJV: Hebreerbrevet = Paulus) – 0 kroppsliga handlingar ur brevtext.
- `design/platser.rs` + `src/plats.rs`: 18 platstyper med lägesprepositioner; bergen ur platsens brusfrö. `examples/platser.rs` → 67 % av berättande verser får en plats.
- Huvudserien använder delning.rs regel för var en replik slutar: 4:39 rättad, 81 repliker i hela Bibeln fick berättelse utbruten. Facit 4/4 (ny: 1 Mos 47:1).
- Ny ärlig mätning: subjektsupplösningen utan talardata 64 %.
- **Nästa (session 3):** generisk scen ur platstabellen, nya handlingar (bära, äta, ge, ta, glad), hela Markus huvudlöst med 0 fel, spelaren laddar en bok.

## v2.25 – session 1: ord, verb, regissör, täckning
- `spel/src/verb.rs`: 74 verb, 464 former → handling (Gor). Sammanhang: nekad sats, sak som subjekt, att-sats ärver subjekt.
- `regi::takter_ur`: regissören för vilken text som helst; platsen ur texten (inget specialfall för 4:35).
- Talardatan är facit för meningen som leder in en replik: talare rätt 72 % → 98 % över NT.
- `examples/tackning.rs` → `ut/tackning.md`: berättande böcker 88 % verser med handling, 52 % kroppslig; brev 35 % (fel – ska bli författarens röst).
- `noise`: bergen är Fbm(världens x); förut gled de när kameran panorerade. Ren kompilering 2,1 s, wasm +32 kB.
- `gen/framsteg.rs` → `spel/FRAMSTEG.md` med staplar ur proberna.
- **Nästa (session 2):** rollista av riktiga personer i stället för Mark 5:s sex roller (Petrus, Herodes, Satan blir i dag "folket"),
  utseende per person, kroppslösa röster (Gud), breven som författarens röst, platstabell, huvudseriens 4:39.

## v2.24 – förarbete för Nya testamentet
- **gen/delning.rs:** samma delning av tal och berättelse för hela NT.
  - Repliker kan fortsätta över flera verser (Bergspredikan, liknelser i dåtid), om det är samma talare i föregående, aktuell och nästa vers.
  - Tilltal med kolon räknas som replik.
  - Facit-verser kontrolleras (Mark 4:38, 4:39, 5:9).
- **gen/nt_rapport.rs → ut/nt_rapport.md:**
  - 7 958 verser, 3 637 repliker, 108 förlorade (≈3 %), 0 ändrad text.
  - Regeltabellen täcker 4 % av berättande verser.
  - Rapporten innehåller arbetslistan med verb och talare.
- **Spelaren:**
  - Jesus kan aldrig väljas eller styras.
  - Den som sitter i båten kliver bara ur vid land.
  - Zoom med +/−, hjulet eller knapparna.
  - wasm gzippad: sidan 5,5 → 1,8 MB.
- **Perspektivregel:** ingen åskådare får vara mer än 1,8 gånger så stor som de i fokus. Kameran backar tills regeln håller (upprepas till fixpunkt).
  - `kor` kontrollerar regeln och att talaren syns: 0 fel.
- **Storlek:**
  - vattnet ritas med färre punkter i hela pixlar: 1,7 → 1,4 ms/bild;
  - serien delar bokstäver per sida: 3,5 → 1,6 MB.
- **spel/PLAN.md:** faser för hela NT, grundregler och bibliotek (oxvg, kurbo, noise, keyframe).
- **Kvar:**
  - Regeltabellen ska växa: fas 2 (verb, platser, roller).
  - Engelska restetiketter i talardatan ska översättas.
  - Samma delning ska föras in i huvudserien (gen/scenplan.rs).
