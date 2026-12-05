# Faser – läge 2026-12-05

Uppmätta staplar: `FRAMSTEG.md` (genereras). Vad användaren bett om: `../LOGG.md`. Stående anvisningar: `../CLAUDE.md`.

## Läget per område
| Område | Gjort och verifierat | Kvar |
|---|---|---|
| Text och talare (viktigast) | NT ordalydelse 100 % orörd; talardatans repliker visas 99 %; regissörens talare = datans 98–99 %; Jesus i GT 0. | Pronomen utan talardata 62 % (1 Mos 31: Isak i stället för Jakob). GT-talare aldrig mätta mot facit som NT. Talaretiketten "Och". |
| Regissör | Valfri bok vid körning; 66 böcker, 31 170 takter på 3,3 s, 0 panik; huvudperson ur texten; reservplats per bok; bakgrundstempus; röster utan kropp. | Pronomen; platsfraser, sittande grupper, folkmassor (Mark 6-testet). |
| Fysikprov | Markus 0 fel (22 s), 1 Mos 0 fel (54 s). | Jes 25:9 (talande folket utanför bild). 63 böcker aldrig provade i sin helhet; inte i kedjan. |
| Figurer | Leder som en form, tunika, mantel, hår, skägg; röster utan kropp; Gud bara ljus. | Adam och Eva i tunika; ingen orm; häl/fotskarvar (från 2026-12-04, ej omkontrollerat). |
| Miljöer / pensel | 26 motiv, tre detaljnivåer, förankrat i världen, mängdtabell, tonklasser för himmel/berg/väggar. | Symbolerna 445 kB växer; delbibliotek, variationsverkstad, användarens dragfil, målning vid första användning. |
| Spelet | Markus spelbart: WASD, Tab, zoom, kapitel, pil över Jesus. | **Bara Markus i webbläsaren** (läsaren `src/las.rs` är bara native). wasm 4,4 MB nära varningen → manus per bok strömmas. Meny, bokval, autospel, övergångar, fri rörelse. |
| Serie / animation | `ut/bibeln` 344 MB (ignorerad), granskning per ruta (se `../NASTA-RUNDA.md`). | Ej kontrollerat sedan 2026-12-04. |
| Verktyg och kedja | `dev/make.rs` med hash och läget snabb; `verk` (scen, led, takt, spara, tid, mala, ark, mangd); `kor`; `dev/scen.rs BOK K:V` på 6 s; spärrhake mot Markus-kod; dokumentkontroll. | Fysik i rotation; säkert patchverktyg. |
| Storlek | Städning 3,8 → 1,2 GB en gång. | Uppe i 1,9 GB igen → städning i kedjan. |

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
