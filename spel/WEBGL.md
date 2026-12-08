# WebGL-grenen (`funktion/webgl`)

Beslut 2026-12-08: spelet ska ritas med lyon (vektorbanor → trianglar) och WebGL2, som Ruffle gör med Flash-grafik.
Grenen slås **inte** ihop med `main` förrän den är klar och användaren sagt ja (CLAUDE.md). `main` fungerar helt utan den.

## Hur grenen hålls ihop med main

Grenen rör inte koden som ritar (`bild.rs`, `pensel.rs`, `rigg.rs` …). Den läser den SVG som spelet redan skriver och
gör om den till en scenlista. Allt nytt som läggs till på `main` (saker, bakgrunder, personer, djur) följer därför med
av sig självt, så länge det ritas med samma sorters SVG-element. Grenen lägger nästan bara till nya filer:

- `src/scen.rs`: SVG-text → ritningar (bana, fyllning/gradient, kontur, genomskinlighet, matris), i målarordning
- `src/bin/webgl_prov.rs`: läser bilder ur övningsbanorna och böckerna, skriver tillbaka dem som SVG
- `dev/webgl_jamfor.rs`: jämför originalet och scenlistans bild bildpunkt för bildpunkt (gräns 0,5 %)
- ändringar i delade filer: en rad i `src/lib.rs` (`pub mod scen;`) och tre beroenden i `Cargo.toml`

Hämta in main ofta: `git checkout funktion/webgl && git merge main`, kör proven nedan.

## Det SVG:n innehåller (inventerat 2026-12-08)

path, ellipse, circle, rect, g, use/symbol, defs (element med id, som textens tecken #q…), linearGradient och
radialGradient med stop, `<style>` med `.klass{fill:…}` (färger som byts med tid på dygnet), transform (translate,
scale, rotate, skewX), fill, stroke, stroke-width, stroke-linejoin/-linecap, opacity, och delarnas `<!--t dx dy-->`.
Ritar main något nytt slag av element eller attribut måste `scen.rs` lära sig det; jämförelsen visar det direkt.

## Steg

1. **Scenlistan** – klar 2026-12-08. 11 bilder (övningsbanorna, sjön i storm, Gerasa, kväll, skeppsbrottet, en stad,
   skapelsen, Getsemane): högst 0,008 % av bildpunkterna skiljer (kantutjämning). En bild läses på 0,7–2 ms.
2–4. **Provversionen** – 2026-12-08: `src/webgl.rs` gör scenlistan till trianglar med lyon; varje forms trianglar
   sparas (nyckel: banans text och skala) så att bara flyttningen räknas varje bildruta (6–12 ms → 1–4 ms). Gradienter
   exakt i grafikkortet (färgtabell, en rad per gradient). `gen/spelare_webgl.rs` lägger WebGL2-ritningen på den
   färdiga sidan → `ut/spelet_webgl.html`; G växlar WebGL/SVG, F visar fps. `dev/webgl_sida.rs` provar sidan i Chrome.
   Rättat 2026-12-08: former som bara syns en bildruta (figurer i rörelse) sparas inte längre (förut 90 000 sparade
   former och allt långsammare med tiden; nu runt 10 000 och jämnt). `TID=1 webgl_prov` mäter 1500 bildrutor:
   2,8 ms per bild (läsa SVG-texten 1,1 ms, nya trianglar 0,7 ms för ~130 former, resten flytt och färg).
   Kvar: läsningen av SVG-texten kan hoppa över delar som inte ändrats; gruppers genomskinlighet läggs på varje
   ritning för sig.
5. Text: som nu (SVG ovanpå) eller som tecken i triangelnät.
6. Prov i kedjan: samma bild med båda vägarna, jämförd.
7. Val: WebGL2 när det finns, annars SVG.

## Prov

```
cargo build --profile snabb --bin webgl_prov && ./target/snabb/webgl_prov && rsk --features=image dev/webgl_jamfor.rs
```
