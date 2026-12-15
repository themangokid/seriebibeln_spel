# Faser – läge 2026-12-15

Uppmätta staplar: `FRAMSTEG.md` (genereras). Vad användaren bett om: `../LOGG.md`. Stående anvisningar: `../CLAUDE.md`.

## Läget per område
| Område | Gjort och verifierat | Kvar |
|---|---|---|
| Första GT-nivån (2 Mos 2, Nilen) och eget SVG-bibliotek | 17 motiv ur Fluent Emoji Flat målade av penseln i spelets stil (`gen/svgbibliotek.rs`); Egyptens arkitektur som generatorer; platstypen nilstrand, regionen byter "floden" till Nilen; staden till vänster, Nilen åt höger. På grenen `funktion/niva-egypten` tills användaren säger ja. | Talarfel i 2 Mos 2:10 (hela versen i bubblan); arken placeras inte; planens grova scen i 2:3; fåglar och insekter rör sig inte; KLAD inte använt. |
| Text och talare (viktigast) | NT ordalydelse 100 % orörd; talardatans repliker visas 99 %; regissörens talare = datans 98–99 %; Jesus i GT 0. | Pronomen utan talardata 62 % (1 Mos 31: Isak i stället för Jakob). GT-talare aldrig mätta mot facit som NT. Talaretiketten "Och". |
| Regissör | Seriens plan för hela Bibeln (bibel/manus/bocker) styr plats, tid och vilka som är i bild där texten tiger; valfri bok vid körning; 66 böcker, 31 170 takter på 3,3 s, 0 panik; huvudperson ur texten; reservplats per bok; bakgrundstempus; röster utan kropp. | Pronomen; platsfraser, sittande grupper, folkmassor (Mark 6-testet). |
| Fysikprov | Hela böcker i rotation (`dev/fysik.rs`, tabell `ut/fysik_bocker.tsv`): 55 av 66 böcker utan fel efter piloten (förut 53); Markus, 1 Mos 0 fel. | Psaltaren 38 (David under marken i bild 1 efter scenbyte – fanns förut i 4 bilder, syns oftare när texten sätter David i bild; poesin väntar). Enstaka talare utanför bild (2 Mos 4:10, Apg 13:10 …). |
| WebGL (grenen `funktion/webgl`) | Lyon-tessellering, delar sparade i grafikkortet i två stora buffertar, ett ritanrop per bild (multi_draw); figurerna som skelett (poster utan text), blockens ytor och marken flyttas affint. Stressbanan nativt med 50 personer: 1,9–2,3 ms. 2026-12-14: grundfelet bakom hacken när man går hittat och rättat (husen hade skärmens läge i texten och byggdes om; nu skugga och sak som egna delar med transform, KLAD förvärms när banan laddas): IMPROV 20 s gång, median 0,79 ms, 99 % 1,9 ms, inga toppar efter starten. 2026-12-15 (gren `funktion/detaljniva`): detaljnivå efter skärmstorleken – renderaren förenklar varje form till ½ bildpunkt, målade motiv får bevisade lätta versioner per oktav (`gen/lod.rs`), budget per bana i kedjan (`dev/trianglar.rs`): IMPROV 258 600 → 79 800 trianglar. | Stabila 144 i användarens webbläsare; block som ritas om när kameran rör sig; tunikans form per pose. |
| Figurer | Leder som en form, tunika, mantel, hår, skägg; röster utan kropp; Gud bara ljus. | Adam och Eva i tunika; ingen orm; häl/fotskarvar (från 2026-12-04, ej omkontrollerat). |
| Miljöer / pensel | 26 motiv, tre detaljnivåer, förankrat i världen, mängdtabell, tonklasser för himmel/berg/väggar. | Symbolerna 445 kB växer; delbibliotek, variationsverkstad, användarens dragfil, målning vid första användning. |
| Spelet | Alla 66 böcker i webbläsaren: menyn har GT och NT, boken laddas när den väljs (`ut/manus/BOK.js`, 1,8 MB för alla, sidan oförändrad 1,9 MB), `?bok=GEN` går direkt; kontrollerat i Chrome (`dev/sida.rs`: GEN, PSA, MRK, REV laddar på ~4 s). WASD, Tab, zoom, kapitel. Telefon (2026-12-15): joystick (åtta riktningar, kanten = spring), knappar ur handlingstabellen, tryck i bilden = använd, nyp = zoom, två fingrar = kamera, kartan med fingrarna, helskärm och liggande, raden överst i liggande; provat i Chrome som telefon (`dev/mobil.rs`, 21 kontroller). | "rymd" (1 Mos 1) ritas som skymning med sol och en kruka – behöver stjärnor och ingen mark. Seriens handlingar ("handling: Eva ger Adam") används inte än. Autospel, övergångar, fri rörelse. |
| Serie / animation | `ut/bibeln` 344 MB (ignorerad), granskning per ruta (se `../NASTA-RUNDA.md`). | Ej kontrollerat sedan 2026-12-04. |
| Verktyg och kedja | `dev/make.rs` med hash och läget snabb; `verk` (scen, led, takt, spara, tid, lager, bana, nivaprov, flimmer, forslag, redigera, mala, ark, nivaer, mangd); `kor`; `dev/scen.rs BOK K:V` på 6 s; spärrhake mot Markus-kod; dokumentkontroll. | Fysik i rotation; säkert patchverktyg. |
| Bibeldata (prompt 3, 2026-12-07; i regin 2026-12-08) | `gen/bibeldata.rs` på 9 s: Theographic, STEPBible TIPNR, OpenBible geokodning och MACULA i `lib/bibeldata.sqlite` (6 MB); 31 170 verser, 3 068 personer, 1 296 platser, talare i 3 456 verser (MACULA för NT, STEPBible TAHOT för GT: "och han sa X"); svenska namn kopplade; oenigheter mot seriens plan listade (fel ort 1 221, samma person två gånger 288, plats som figur 234, talare 101 – flera riktiga fel, t.ex. 2 Mos 3:7 och 4:11 där Herren talar men planen säger Mose –, olika individ 58); uppslag `tools/vers.rs` på 4 ms; rollistan: platser blir röster eller grupper. Regin läser rättelserna (`lib/bibeldata_rattelser.tsv` via `src/las.rs`): 72 närvarande personer som planen saknade (Rode i Apg 12:13), 233 dubbletter (Abram + Abraham), 13 platser (Olivberget, Jordan); 753 rätta orter sparade för senare. | Orten i spelet (planen bär ingen ort än); talarna rättas inte automatiskt (talardatan är bättre än källorna där de skiljer: oftast citat); GT-talare när subjektet inte står direkt efter verbet ("han sa"); BibleData när massproduktionen börjar (fråga först); versindelning mot TVTMS där den skiljer. |
| Storlek | Totalbudget 1,8/3 GB; kedjan städar själv (`dev/stada.rs auto`): 2,1 → 1,75 GB. | std för wasm byggs två gånger (~300 MB). |

## Pilot: Apostlagärningarna 1 (protokollet, 2026-12-05)
A klart för alla böcker (`verk bok`). Kapitel 1 genom B–E: himmelsfärden (stiger, moln), två män i vita kläder, Olivberget → Jerusalem → salen på övervåningen, apostlarna, Maria, kvinnorna och omkring 120 med namn över de kända. Fysik 0 fel, 15/15 repliker. Kvar efter granskning: Mattias saknar egen figur, lottkastningen syns inte, bönepose ser ut som pekande, bubblan täcker ibland talarens namn, lösa föremål (krukor, bröd) på golvet.

## Ordning framåt (beslut 2026-12-05)
1. Dokumenten i takt (`CLAUDE.md`, `LOGG.md`, denna fil, `FRAMSTEG.md`, `dev/checks/dokument.rs`).
2. Disk: städning som steg i kedjan med budget.
3. Fysik för hela böcker i rotation i kedjan; rätta felen den hittar (först Jes 25:9).
4. Spelet i webbläsaren för alla böcker: manus per bok som data, inte inkompilerat.
5. Pronomen över 62 %, mätt av proben.

## Faserna (användaren väljer ordning)
- **Fas 1 – grund:** leder och fötter, ~~pil över Jesus~~ (klar), autospel med lästid och paus vid dramatiska verser.
- **Fas 2 – spelet:** startmeny och bokmeny, fri rörelse (hopp, plocka, förgrund/bakgrund). Man kan aldrig dö; strid bara där texten är krig. Allt i Rust → wasm.
- **Fas 3 – miljöer:** ~~SVG-tekniker för berg, träd och hus~~ (pensel och recept klara); fortsätt med delbibliotek och variation.
- **Fas 4 – övergångar och dramaturgi:** bildbyten, kameraregi per stämning.
- **Fas 5 – fler böcker:** regi och verktyg klara för alla 66 böcker; kvar: fysik per bok och spelet i webbläsaren.
