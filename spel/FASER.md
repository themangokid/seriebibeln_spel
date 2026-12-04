# Faser – läge 2026-12-04 (efter v2.29-ärm)

## Metaanalys: gjort / kvar / skillnad
| Område | Gjort och verifierat | Kvar |
|---|---|---|
| Text och talare (viktigast) | Ordalydelsen är oförändrad i hela NT. Talardatan är rättad ("Jews" blev inte längre "Jesus"). 99 % rätt talare. Facit 4/4. | Subjekt utan talardata (65 %). "Johannes" i Mark 1. |
| Regissör | Verbtabell, platsbyten, rollista med 228 roller, tabell över vad som var normalt. | Fler böcker än Markus. |
| Figurer | Leder som en form, lagerlista med test, ärm som rör, huvudet utan vickning. | Häl- och fotskarvar, glipa vid tunikans kant, vassa hörn (bilder 2026-12-04). |
| Miljöer | Platstabell, generisk mark, enkla saker. | Snygga SVG-miljöer (berg, träd, hus) med få punkter; inspiration från bilder. |
| Spelet | WASD, Tab, zoom, kapitel, kontroll av hela Markus med 0 fel. | Meny, bokval, autospel med tidtagning, pil över Jesus, hopp/plocka, fri rörelse, förgrund/bakgrund, övergångar. |

## Arbetssätt (beslut 2026-12-04): verktyg först
Bygg interna verktyg med rx och rsk innan funktionerna, så att arbetet inte görs som engångsskript. Varje verktyg gör en sak och gör den väl. Kompileringstiden är värd det. Kandidater:
- `tools/scen` – rendera valfri takt eller vers till SVG/PNG (ersätter examples/scen, narbild, berg).
- `tools/led` – närbilder av lederna i alla poser, med kontroller för skarvar, glipor och lagerordning (ersätter galleri och lagertest).
- `tools/kor` – huvudlös körning per bok och avsnitt, med en rad sammanfattning (finns i bin/kor).
- `tools/patch` – säkra kodändringar från snuttfiler (ersätter /tmp/fix.rs och heredocs med råsträngar som krockar).
- `tools/takt` – visa regissörens handlingar för ett avsnitt och diffa mot en sparad referens.
- `gen/miljo` – SVG-miljöer (berg, träd, hus) ur en frötabell som `<symbol>` för små filer.
Avsluta varje fas med en generatorrapport.

## Faser (användaren väljer ordning)
- **Fas 1 – grund:** leder och fötter (punkterna ovan), pil/markör över Jesus, autospel med lästid per del (ord/min) och längre paus vid dramatiska verser.
- **Fas 2 – spelet:** startmeny och bokmeny. Fri rörelse: hopp, plocka upp, springa i förgrund och bakgrund, större scen. Man kan aldrig dö. Strid bara där texten är krig. Allt i Rust → wasm; JS bara genererad.
- **Fas 3 – miljöer:** forska efter SVG-tekniker för berg, träd och hus (få punkter, `<symbol>`/`<use>`, brus); använd referensbilder från användaren.
- **Fas 4 – övergångar och dramaturgi:** bildbyten, kameraregi per stämning.
- **Fas 5 – fler böcker:** Matteus, Lukas, Johannes och Apostlagärningarna i samma kedja.

Obs: användaren föreslog "spelet i JavaScript". Det krockar med rx-regeln (ingen handskriven JS). Förslag: behåll Rust/wasm, där menyn och spelets kod ändå är snabba att bygga.
