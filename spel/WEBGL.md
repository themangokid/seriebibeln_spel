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
   färdiga sidan → `ut/spelet.html` (sedan 2026-12-09; förut `ut/spelet_webgl.html`); G växlar WebGL/SVG, F visar fps. `dev/webgl_sida.rs` provar sidan i Chrome.
   Rättat 2026-12-08: former som bara syns en bildruta (figurer i rörelse) sparas inte längre (förut 90 000 sparade
   former och allt långsammare med tiden; nu runt 10 000 och jämnt). `TID=1 webgl_prov` mäter 1500 bildrutor:
   2,8 ms per bild (läsa SVG-texten 1,1 ms, nya trianglar 0,7 ms för ~130 former, resten flytt och färg).
   Delarna (2026-12-08): bilden läses del för del; en del vars text inte ändrats återanvänds med sina färdiga
   trianglar, bara förskjuten. Konvexa former (husens sidor, ellipser) blir en solfjäder direkt. Mätt utanför
   webbläsaren (`TID=0`/`TID=2 webgl_prov`): stora banan 1,9 ms per bild (förut 2,8), stressbanan ×10 3,6 ms (förut 5,5).
   Grafikkortet (2026-12-08): varje del ligger kvar i grafikkortet (en buffert per del, ritad med en förskjutning);
   bara nya delar laddas upp och delar som inte syns tas bort. Ett ensamt motiv (moln) på ny plats är samma del,
   förskjuten. Hörnen packade till 20 byte (förut 36). Himlens lager delat i delar på main. Stressbanan (tät, regn):
   uppladdning 1,3 MB → ~0,45 MB per bild, 2,3 ms per bild utanför webbläsaren. Sidan visar varför WebGL inte startar.
   Kvar: det som ändras på riktigt varje bild – husens sidor nära kameran (perspektivet), regnet, figurerna (inför
   100 figurer: figurernas delar ritade i grafikkortet ur skelettet i stället för som nya trianglar varje bild).
   Gruppers genomskinlighet läggs på varje ritning för sig.
   Figurerna (2026-12-08, en gren och en fil): lemmarna (armar, ben, händer, fötter) ritas i egna koordinater med en
   transform, så formerna återanvänds och bara vridningen ändras; enfärgade former packas utan färg per hörn; lästa
   banor sparas efter d-texten; attributen läses utan nya strängar; stroke-/fill-opacity läses (regnet); wasm byggs
   för fart (opt-level 3, wasm 1,7 → 2,0 MB). Stressbanan med 50 personer, utanför webbläsaren: stående 5,3 → 2,9 ms,
   gående 10,8 → 5,6 ms. Kvar: bålen, tunikan, manteln och huvudet i egna koordinater; till sist figurerna direkt som
   skelett till grafikkortet (utan SVG-text), som krävs för 100 personer i 144.
5. Text: som nu (SVG ovanpå) eller som tecken i triangelnät.
6. Prov i kedjan: samma bild med båda vägarna, jämförd.
7. Val: WebGL2 när det finns, annars SVG.

## Prov

```
cargo build --profile snabb --bin webgl_prov && ./target/snabb/webgl_prov && rsk --features=image dev/webgl_jamfor.rs
```

## 2026-12-08: figurer som kroppsdelar
- Varje lem och huvudet är en egen del; en del med en enda transform cachas utan transformen och ritas med matris (uniform `m`, `o`).
- Lemmar ritas i lokala koordinater med längd avrundad till 0,25 px, så samma form återanvänds över poser.
- Kvar som nya former per bild: skuggellipser, tunikans polygon, ärmar, mantel, nära block när kameran rör sig.

## 2026-12-09: ett ritanrop per bild
- Delarna i två stora buffertar (`Arena` i src/webgl.rs: fria luckor, fördubbling; sidan kopierar över med copyBufferSubData). Index förskjutna till delens hörn.
- Ritlistan: offset och antal per del, `multiDrawElementsWEBGL`; matrisen ur en RGBA32F-textur (1024 delar per rad) med `gl_DrawID`. Utan tillägget: en uniform och ett anrop per del.
- WebGL-läget hämtar inte bildens text som JS-sträng; färgtabellen har en version.
- Figurer ritas kring (0, 0) och flyttas (`bild::flytta_delar`): flytten läggs först i delens egen transform, annars i en `<g>`.

## 2026-12-09: mätprovet
- Menyn: Mätprov. Stegen i `design/matprov.rs`; rapporten per ritväg och steg (bilder/s, median, 95/99 %, sämsta, sena, spelet, ritning) och rådata per bildruta.
- Hack var ~300:e bild: `scen::las_del` cachade banor upp till 40 000 och tömde; borttaget.
- Uppladdning "kopia" (standard): en STREAM-buffert per bild + copyBufferSubData; "direkt": bufferSubData per del. Provet jämför dem.

## 2026-12-09: användarens mätprov
- Mac, Intel Iris Plus 655 (Metal), 145 Hz. Kopia: 144 upp till 10 personer, 101 med 50, 69–83 med kamera; arbete 9,5–14 ms per bild. Direkt: 3–4 bilder/s. SVG: 20 med 50 personer.
- Därefter −23 % instruktioner i steget med 50 personer (callgrind): `minne` (text → nyckel, matris), `las_transform`, `dela`, `rigg::KAPSLAR`, `slap_steg`, figurens läge på 3 mm.
- Nästa: figurerna utan text i WebGL-läget (skelettet direkt till grafikkortet), och block som ritas om när kameran rör sig.

## 2026-12-09: figurerna som skelett, planen affint
- `bild::rita_aktor_gl` (WebGL-läget, `gl_lage` från sidan): skugga + figurens delar som `Post` (nyckel, matris, text vid behov) bakom markören `<!--p a-b-->`; kapslar via `rigg::LEMMAR`/`lem_text`, ärmar lokalt, delar med egen transform delas (`webgl::dela_transform`). Figurer sparas per pose, utseende och avrundad skala.
- `bild::cachad_plan`: en del i ett plan flyttas med matrisen ur tre punkter (`affin`), markör `<!--m a b c d e f-->`; block i ytor (`rita_block_plan`), markens band (skev ≤ 3 %).
- `konvex_solfjader` tar flera konvexa delbanor när fyllningen täcker; `scen::bana_snabb` läser d (utom bågar).
- Kontroll: `GLBILD=1 PROV=1 STEG=8 webgl_prov` → /tmp/glbild-{a,b}.svg.
- Nativt, 50 personer: still 1,9 ms, med kamera 2,0–2,3 ms (förut 3,3–3,8).

## 2026-12-09: topparna
- `FIGURER` per figur (högst 48 poser, FIFO) i stället för en karta som rensades var 120:e bild (5 ms).
- Varld::flytta_aktorer: folk på marken som inte styrs går i kontrollern varannan bild (`vantat`, `ruta`).
- `bild::ordna` med BinaryHeap; `bild::hash` med Fx.
- Nativt, 50 personer: 1,8–2,2 ms, sämsta 3,5–4 ms.

## 2026-12-09: färre nya former
- `Varld::pose`: folk som inte styrs – gångcykeln i 40 steg, tiden i 48 per sekund, lederna i halva grader. `FIG_POSER` 64.
- Regnet: `Post::streck` → `Gl::skapa_streck` (fyrhörningar direkt).
- callgrind, 50 personer: still 10,7 → 6,5 G instruktioner, med kamera 13,0 → 8,8 G.

## 2026-12-09: fysiken
- `Varld::flytta_aktorer`: `hinder` (lådorna i GROUP_1); jämn mark och fritt (andra kapslar som cirklar) → rak flytt utan `move_shape`.
- Nativt, 50 personer: still 1,3 ms, kameran följer 1,4 ms, kameran dras 1,8 ms.

## 2026-12-09: topparna när kameran går
- `OMRITA_PER_BILD` (4) i bild.rs: `cachad` och `cachad_plan` får visa en del som redan finns en bild till (felet ≤ 3 × tillåtet) när budgeten är slut; tvingas annars.
- webgl_prov PROV: per steg median och 99 % av bildtiden, nya delar och omritningar per bild.

## 2026-12-09: hack med jämna mellanrum (fix/hack)
- Rust-sidan utan återkommande toppar på stora banan (`HACK=0 SEK=60 HAND=1 webgl_prov`: bildernas tid och lagrens händelser med sekunder).
- Sidan: `glMts`/`glUpp` – tre omgångar matristextur (texStorage2D) och uppladdningsbuffertar, roterade; inga nya grafikresurser per bild.
- L i spelet: logg per bild (`glLoggBild`, `glLoggRapport`), samma rapportruta som mätprovet (`visaRapport`).

## 2026-12-09: W/S (djupled)
- `cachad_plan`: ingen kravs på samma kamera-z/zoom; felet i fjärde hörnet ≤ 0,4 px; `framfor` flyttar punkterna framför kameran; samma kamera eller plan bakom kameran → delen som den är; skevning mätt mot likformig skala.
- Saker och föremål i WebGL-läget via `cachad_plan` med ett lodrätt plan i sitt djup.
- Figurernas och skuggans skala i 6 %-steg (`sc_q`).
- Mätprovet: steget "in och ut i djupled (W/S)". `webgl_prov HACK=N DJUP=1 PERSEK=1` för stora banan.
