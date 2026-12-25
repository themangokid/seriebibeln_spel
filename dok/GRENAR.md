# Grenarna (2026-12-23)

## Behålls

| Gren | Varför |
|---|---|
| `main` | det som är godkänt |
| `feat/judas` | Judas brev (inte i `main` än) |
| `feat/johannes23` | Andra och Tredje Johannesbrevet (ingår i `main` sedan 2026-12-25) |
| `feat/johannes1` | Första Johannesbrevet (ingår i `main` sedan 2026-12-25) |
| `feat/petrus2` | Andra Petrusbrevet, Noas ark (ingår i `main` sedan 2026-12-25) |
| `feat/petrus1` | Första Petrusbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/jakob` | Jakobs brev (ingår i `main` sedan 2026-12-24) |
| `feat/hebreer` | Hebreerbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/titus` | Titusbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/timoteus2` | Andra Timoteusbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/timoteus1` | Första Timoteusbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/thessaloniker2` | Andra Thessalonikerbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/thessaloniker1` | Första Thessalonikerbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/filemon` | Filemonbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/kolosser` | Kolosserbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/filipper` | Filipperbrevet (ingår i `main` sedan 2026-12-24) |
| `feat/efesier` | Efesierbrevet, bygger på `feat/galater` (ingår i `main` sedan 2026-12-24) |
| `feat/galater` | Galaterbrevet (ingår i `main` sedan 2026-12-24) |
| `gt/rullscener` | GT-scenerna som breven visar i rullarna (ingår i `main` sedan 2026-12-24) |
| `feat/verslank` | det senaste i spelet (ingår i `main` sedan 2026-12-23) |
| `stad/repot` | städningen |
| `prov/effekter` | effektgalleriet, egen arbetsmapp (ingår i `main` sedan 2026-12-23) |
| `experiment/snabb-kedja` | ofärdigt försök |
| `kandidat-till-main` | nämns i CLAUDE.md |
| `version/144` | versionen med stabila 144 bilder/s |

## Klara (115)

Varje incheckning här ingår redan i `feat/verslank`, så inget går förlorat när grenen tas bort. En gren hämtas tillbaka med `git branch NAMN KOD`.

| Gren | Kod | Datum | Senaste |
|---|---|---|---|
| `dok/forskning-gubbe-kontroll` | `032bbf1983` | 2026-12-08 | Dok: ANIMATION-AND-CONTROLS.md – källor om gång, löpning, rigg och hopp jämförda med spele |
| `dok/forskning-redigerare-hus-berattelse` | `6334bd6030` | 2026-12-08 | Dok: EDITOR-HOUSES-STORY.md – nivåredigerare, hus och kläder i Galileen, hur stora berätte |
| `dok/git-regel` | `37ac2b0dee` | 2026-12-08 | Dok: git-regeln (en gren per funktion, sammanslagning med --no-ff) |
| `dok/webgl-regel` | `c92c4ecc39` | 2026-12-08 | Regel: WebGL-grenen hålls utanför main tills den är klar |
| `fix/exakt-ordning-allt` | `3a2a5f5b49` | 2026-12-08 | Exakt ritordning för figurer, föremål och flaggan mot husen |
| `fix/flimmer` | `bb6a213737` | 2026-12-08 | Fix flimmer: föremålens variant efter identitet (inte läget i bilden), detaljnivå med 20 % |
| `fix/fps-matare` | `5c8fe328e5` | 2026-12-08 | Fps-mätaren: senaste sekunden och sämsta bildrutan i stället för medel sedan start |
| `fix/fps-sena` | `1414b3416c` | 2026-12-08 | Fps-mätaren: sena bildrutor mot skärmens egen takt |
| `fix/himmel-delar` | `356daf008d` | 2026-12-08 | Himlens lager i delar; bergen flyttas med kameran i stället för att ritas om |
| `fix/kamera-hoger-socd` | `6674f964bd` | 2026-12-08 | Kameran följer upp på taken, höger musknapp flyttar kameran, sist tryckta riktningen gälle |
| `fix/logg-union` | `db3b5061d5` | 2026-12-08 | LOGG.md slås ihop rad för rad (inga krockar när grenar hämtar in main) |
| `fix/mindre-spel` | `84c1dce6d9` | 2026-12-08 | Mindre spel: redigerarens ikonpaket ur spelets wasm (egenskapen redigerare), strip; spelet |
| `funktion/folk-stress` | `d08a3662f3` | 2026-12-08 | 50 personer i stressbanan (FOLK-rader), stilla figurer i olika faser, figurer ritas om bar |
| `funktion/fotter-som-star` | `be7ec539a7` | 2026-12-08 | Fötter som står still: gångfasen drivs av sträckan, längre kliv |
| `funktion/korta-hopp` | `8a8f36a5ad` | 2026-12-08 | Korta hopp: släppt hopptangent på väg upp halverar farten |
| `funktion/markus2-badden` | `c09d291a59` | 2026-12-08 | Mark 2:4 som det står: trappa, folket för dörren, bädden upp på taket |
| `funktion/omdome-foresla` | `5b573610ba` | 2026-12-08 | Botens omdöme och Föreslå A–E i redigeraren |
| `funktion/regn-stress` | `ce5483951c` | 2026-12-08 | Regn i världen; stressbanan tät (rutnät bakåt) och i regn |
| `funktion/stressbana` | `e399352f1d` | 2026-12-08 | Stressbanan (den stora banan ×10) och fps-mätaren visar sena bildrutor och tyngsta arbete |
| `test-tak` | `4f4a5b0211` | 2026-12-08 | Mindre spel: redigerarens ikonpaket ur spelets wasm (egenskapen redigerare), strip; spelet |
| `fix/hack` | `680c2f6a41` | 2026-12-09 | Hacken: W/S gjorde att allt ritades om när kameran gled i djupled – planen flyttas nu ocks |
| `funktion/karta` | `b469183f5a` | 2026-12-09 | funktion: kartan i spelet (M) – Bibelns länder i gammal stil, platserna versen nämner |
| `funktion/webgl` | `72eaf19eb6` | 2026-12-09 | WebGL: högst 4 omritningar per bild (de andra väntar en bild med den gamla bilden flyttad) |
| `fix/inget-forsvinner` | `8cf0f124bd` | 2026-12-10 | fix: inget försvinner – kulisser sållas efter verklig bredd och djup; prov dev/kullning.rs |
| `fix/strommad-rendering` | `48a588768f` | 2026-12-10 | Strömmad rendering: full KLAD-detalj tillbaka, kullning utanför bilden, 3 s residens, sova |
| `funktion/niva-egypten` | `34f1678dbf` | 2026-12-10 | IMPROV-Test: folk utspritt i hela staden (162 personer) |
| `funktion/snabbygge` | `5d76ac3d78` | 2026-12-10 | funktion: snabbt till spelbart – rx dev/spela.rs (wasm utan LTO, manus bara vid behov) |
| `analys/niva-fps` | `69244e67ad` | 2026-12-14 | analys: bildtakten är en banfråga (KLAD-husen 94 % av trianglarna i IMPROV); metaanalys av |
| `fix/grundorsak` | `5fb8654248` | 2026-12-14 | fix: grundorsaken till hacken – husen hade skärmens läge i texten och byggdes om i WebGL;  |
| `fix/prov-utanfor-wasm` | `089e92ea07` | 2026-12-14 | prov: provfunktionerna bara i det nativa bygget, så att spelet.html är byte för byte samma |
| `fix/ratt-version` | `0a346ff917` | 2026-12-14 | fix: main kör versionen som inte laggade (fix/utan-index, samma spelet.html som spelet_9.z |
| `fix/ritlage-prov` | `4577656be2` | 2026-12-14 | prov: tre ritlägen i sidan (tangenten I: index kopierat, utan index, index direkt), ritläg |
| `fix/snabbare-prov` | `919f50b959` | 2026-12-14 | prov: synprovet 10–20 min → 1,7 min (WebGL-bilden rastreras i Rust i stället för rsvg på 4 |
| `fix/utan-index` | `c66c182011` | 2026-12-14 | fix: ingen indexbuffert – delarna som triangellistor, ritade med multiDrawArrays (varje up |
| `dok/spelets-granssnitt` | `617c73bad1` | 2026-12-15 | dok: önskelistan för gränssnittet, ordagrant och som UI-LISTA.md |
| `fix/mobil-layout` | `77498166c4` | 2026-12-15 | fix: telefonens layout – statusraden nere till vänster (låg över versrutan), raden överst  |
| `fix/mobil-robust` | `c72fc7bd3c` | 2026-12-15 | fix: pekläget avgörs först i sidan, oberoende av spelet (fler tecken på telefon/platta, et |
| `fix/namn-och-data` | `ca919a8b33` | 2026-12-15 | En figur per person också för namn som regissören läser ur texten; granskning av figurerna |
| `fix/platsen-texten` | `bafd4aee8a` | 2026-12-15 | rätta: gå i land flyttar scenen till stranden (Mark 6:34–44 stod på sjön) |
| `fix/slaktled-texten` | `b307dae91b` | 2026-12-15 | Merge funktion/granssnitt-2: bilden fyller fönstret, släktled |
| `funktion/biblisk-stil` | `f87af4fc28` | 2026-12-15 | Biblisk stil: EB Garamond överallt, pergament och guld, bokmenyn som innehållsförteckning, |
| `funktion/detaljniva` | `ad572f4f68` | 2026-12-15 | funktion: detaljnivå efter skärmstorleken – renderaren förenklar varje form till ½ bildpun |
| `funktion/foremal` | `28b1597055` | 2026-12-15 | föremålsregistret: generator över hela Bibeln, beslutstabell, uppslag, kedjesteg |
| `funktion/foremal-15` | `a89d5ffeb2` | 2026-12-15 | femton vardagsföremål ritade; bröder är inte bröd |
| `funktion/foremal-15b` | `ebb20deac6` | 2026-12-15 | andra omgången: säd, avgud, tamburin, gräshoppa; Rita-rader och rätt räkning |
| `funktion/granssnitt-1` | `76d9c6eb2a` | 2026-12-15 | gränssnittet, första omgången: tangenter, mus, namn, zoom, karta, skärpa, pekläge |
| `funktion/granssnitt-2` | `03ecb2203c` | 2026-12-15 | det synliga: bilden fyller fönstret, släktled med namnband |
| `funktion/granssnitt-3` | `f650a5b47f` | 2026-12-15 | Alltid en figur vald (Esc släpper, Tab väljer) och textstorlek (T): UI-LISTA B4, C4; texts |
| `funktion/landskap` | `4e93f7ab71` | 2026-12-15 | landskapen: äng, åker, dal, bergsbygd, offerhöjd som egna platser |
| `funktion/latta-saker` | `0f9ab2699d` | 2026-12-15 | föremålen ur texten står i scenen: bron textsaker, planens femte fält, satt_saker |
| `funktion/mobil` | `25589dacd1` | 2026-12-15 | funktion: spelet på telefon – joystick (åtta riktningar, kanten = spring), knappar ur hand |
| `funktion/namnbyten` | `8febb9bc5b` | 2026-12-15 | fix: kedjan döljer inga fel – pipefail, KANDA_FEL (övning 2 klättra, sedan 3ec76bb), nivåp |
| `funktion/personer` | `58731af72e` | 2026-12-15 | funktion: en figur per person – gen/personer.rs kopplar planens och talarnas namn vers för |
| `funktion/tackning` | `43b1cb1464` | 2026-12-15 | täckningen: hur mycket av Bibeln spelet kan visa och arbetslistan |
| `funktion/vardag-3` | `0b3e8100d9` | 2026-12-15 | tredje omgången: vardagens ikoner blir motiv, ny arbetslista för ikoner |
| `funktion/vardag-4` | `cdb0a313b9` | 2026-12-15 | fjärde omgången: fyrfotagenerator och elva vardagssaker; ett beslut per ord |
| `funktion/vardag-5` | `8c7d29113c` | 2026-12-15 | femte omgången: gren, blomma, stentavlor och den långa svansen |
| `dok/projektkarta` | `63129eee82` | 2026-12-16 | Projektkartan: whiteboard för planeringsrundan, genererad ur design/projektkarta.rs, LOGG. |
| `dok/verben-kameran` | `9aa08ec60d` | 2026-12-16 | Användarens önskemål: vem gjorde vad, kameran, Kärnbibeln, AAA senare |
| `fix/klattring` | `2569fb4926` | 2026-12-16 | Klätterprovet: provets etapp inom 0,45 m – fysiken var aldrig fel; KÄNT FEL borta |
| `fix/versrutan` | `6dabcda269` | 2026-12-16 | Versrutan som förut (Comic Neue, ljus ruta, mörk kontur); sidan runt behåller Garamond; ve |
| `funktion/grundsanning` | `71a9af3ac2` | 2026-12-16 | Grundsanningen (rad 1) klar: BibleData som tredje vittne, talarnas och planens rättelser,  |
| `funktion/kallor-matta` | `225b2515fc` | 2026-12-16 | Källorna mätta: talarna i GT mot TAHOT (91 %), NT mot MACULA (88 %), täckning per vers; ra |
| `funktion/lage-battre` | `3026c6443d` | 2026-12-16 | Läget över tiden: granskat och omgjort – regler och facit i design/lage.rs, entydiga prono |
| `funktion/lage-platser` | `9816f09a16` | 2026-12-16 | Läget över tiden: resorna – vem gick vart, förslag om orten och om var folk står (bara för |
| `funktion/lagesforslag` | `c520072b16` | 2026-12-16 | Läget över tiden – bara förslag: examples/lage.rs följer varje person genom berättande böc |
| `funktion/oversikt` | `6ad9b45a0a` | 2026-12-16 | Översikten: hela projektet på en sida ur projektets egna data (ersätter tavlan och de lång |
| `funktion/pronomen` | `bbea2b3c93` | 2026-12-16 | Regissören: han/hon/de där bara en kan avses; egennamn ur bibeldatan; talardatan före namn |
| `funktion/pronomen-scen` | `849d36e10d` | 2026-12-16 | Regissören: "han"/"hon" är scenens ende man/kvinna när meningen före inte avgör (Gud nämnd |
| `funktion/rad2-klar` | `761b5f225f` | 2026-12-16 | Rad 1–2: bokstav för bokstav i alla verser, orten byter bara med stöd i texten, resor spel |
| `funktion/regissoren` | `771b39d114` | 2026-12-16 | Regissören: texten säger vem som gör vad; tiden ur texten; Versregistret steg 4 |
| `funktion/ropbubblor` | `956ebbff6f` | 2026-12-16 | Ropbubblor: taggig bubbla där texten säger att någon ropar eller skriker |
| `funktion/verb-2` | `5ac0d2a14d` | 2026-12-16 | Verben omgång 2: 74 former till, vem handlingen riktas mot ur ordföljden |
| `funktion/verb-3` | `684434d8f8` | 2026-12-16 | Verben omgång 3: grupper som subjekt och mål, "mot" ger målet |
| `funktion/verb-kamera` | `be34629ccc` | 2026-12-16 | Verben (strid, förföljelse, möten, bygge), kameran still i filmen, omgången på översikten |
| `funktion/versregistret` | `49173ddef0` | 2026-12-16 | Versregistret steg 1–3: ett beslut per vers med kvitto, bevisat lika med spelet |
| `fix/bisats-och-fall` | `6aa4519a50` | 2026-12-17 | Bisatser ur bild, 'han föll' efter en träff |
| `fix/dubbel-och-utseende` | `ba9c427084` | 2026-12-17 | Utseende per avsnitt (Isak, Goljat), den man talar om är inte med (Matt 17) |
| `fix/frasregler` | `56aea7f0b4` | 2026-12-17 | Frasreglerna och vem som gör vad: 1 Sam 4:10, inget gissat offer, fasta uttryck |
| `fix/gissningar` | `d3c9d4f3e1` | 2026-12-17 | Regissörens gissningar: subjektet ärvs i satsen, verb efter 'som', 'åt' som preposition |
| `fix/han-huvudperson` | `20c7403e17` | 2026-12-17 | Punkt 4 prövad och förkastad: huvudpersonsregeln sänkte måttet |
| `funktion/folkgrupper` | `04fc8305c0` | 2026-12-17 | Folken som grupper: ammoniterna, amalekiterna m.fl. ur texten |
| `funktion/github-actions` | `341623615e` | 2026-12-17 | GitHub Actions: hela kedjan i molnet, privat repo för bibeltexten och verktygen |
| `funktion/gt-vittne` | `72ff778d82` | 2026-12-17 | GT: macula-hebrew som vittne för vem som gör vad |
| `funktion/macula-vittne` | `126f01844c` | 2026-12-17 | MACULA som vittne och mätsticka för vem som gör vad i NT |
| `funktion/nt-precision` | `8810d79d7b` | 2026-12-17 | NT: precisare mätprov och vittne, regler ur avvikelserna |
| `funktion/titel-och-installningar` | `4d15710d18` | 2026-12-17 | Titelskärm, inställningar och hur man spelar runt spelet |
| `funktion/undantag` | `8c535705e2` | 2026-12-17 | Bokförda undantag: ord som syftar på en person, stavningar |
| `dok/genomgang-1221` | `617adbf4be` | 2026-12-21 | Genomgång: överlämningen rättad, funna fel bokförda |
| `dok/overlamning` | `3b55a4396f` | 2026-12-21 | Överlämning till Opus 5.6 (OVERLAMNING.md) |
| `fix/en-fil-och-menyer` | `5870465348` | 2026-12-21 | Alla 66 böcker i spelet.html, inställningarna gäller, tangenterna stannar i menyerna; prov |
| `feat/effekter` | `6ca760f398` | 2026-12-22 | Kedjan genom: kvitto för platsen efter en läst del, protokollet, registret |
| `feat/sena-bilderna` | `70d29db3cc` | 2026-12-22 | Bilderna till hans fil: änglarna i ljus, Elia ensam vid grottan, svagare strålar, två olik |
| `fix/bildtakten` | `ec0fa0ae16` | 2026-12-22 | Bildtakten: titelskärmen låg kvar osynlig över spelet, och upplösningsregleraren fastnade  |
| `fix/folket-i-scenerna` | `0603a43f46` | 2026-12-22 | Folket tillbaka i scenerna: de som texten menar med de/honom är med; Markus 5-regler gälle |
| `fix/kedjan-efter-handlast` | `e663f498ec` | 2026-12-22 | Taknivån i Markus 2 går att klara igen; proven för den automatiska regin körs utan handläs |
| `fix/mjukt-scenbyte` | `7bf52cf303` | 2026-12-22 | Mjukt scenbyte: den nya platsens former läggs in några i taget i svart |
| `funktion/apostlagarningarna-for-hand` | `0ea034fd1f` | 2026-12-22 | Apostlagärningarna läst för hand: 204 scener, rätt talare, pingsten, Damaskus och skeppsbr |
| `funktion/dopet` | `2115da4920` | 2026-12-22 | Dopet: 16 dop ur en tabell, en i taget ute i vattnet |
| `funktion/johannes-for-hand` | `eb294e7ef1` | 2026-12-22 | Johannes läst för hand: 108 scener, rätt talare, törnekronan, såret i sidan, stenen för gr |
| `funktion/klad-dockor` | `252d581a06` | 2026-12-22 | markusfritt grön: Jesu synlighet på ett ställe |
| `funktion/lukas-for-hand` | `4737961858` | 2026-12-22 | Lukas läst för hand: 178 scener, rätt talare, krubban, tolvåringen, Sackeus i trädet, Simo |
| `funktion/markus-for-hand` | `fc48c90d28` | 2026-12-22 | Markus för hand: bilderna rättade, dev/andra.rs och hand_forslag |
| `funktion/matteus-for-hand` | `87b77c1236` | 2026-12-22 | Matteus för hand: liknelserna i bild, korset, prov och logg |
| `funktion/ratt-personer` | `a37e8a1a0b` | 2026-12-22 | Rätt talare i textens ordning, folket, ankomster, platser och kamera i hela Bibeln |
| `funktion/snabb-regissor` | `7c401f50d4` | 2026-12-22 | Regissören 40 → 4,6 s för hela Bibeln, samma beslut i alla 66 böcker (bevisat) |
| `feat/andra-korintierbrevet` | `9866d4ea8a` | 2026-12-23 | Varje rulle har sitt eget ljus; prov för svarta moln i alla böcker |
| `feat/generellt` | `cb922aed41` | 2026-12-23 | Färre omgjorda former när himlen skiftar, framstupa ställning, logg |
| `feat/korintierbreven` | `a8de91e966` | 2026-12-23 | Rullen för alla referenser, Första Korintierbrevet läst för hand |
| `feat/referens` | `8bcd2f7950` | 2026-12-23 | Referens: drömbubblan med personen ur Skriften, 18 drömmar i 56 verser i Romarbrevet |
| `feat/referens-riktiga-scener` | `9f1eb286b3` | 2026-12-23 | Skriftrullen spelar den riktiga scenen ur spelet, med bok och vers som rubrik |
| `feat/referens-rutor` | `342fbbe7d7` | 2026-12-23 | Romarbrevet dubbelkollat vers för vers, tre fyrkantiga former för referensen |
| `feat/romarbrevet` | `ebc6d3d6fa` | 2026-12-23 | Logg: rätt antal roller |
| `feat/skarp-bild` | `5533247da6` | 2026-12-23 | Högsta skärpan som standard, prov som räknar grafikkortets arbete |
| `feat/upplasning` | `5079148cfd` | 2026-12-23 | Uppläsning av Lukas 1–3 via YouTubes spelare, texten följer rösten |
