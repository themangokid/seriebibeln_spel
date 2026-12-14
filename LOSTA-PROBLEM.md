# Lösta problem – läs innan du rör renderingen

Det här är problem som har kostat dagar och som är lösta. Gör dem inte igen. Kort version i CLAUDE.md ("Bildtakten är löst").

## Bildtakten i WebGL (2026-12-10 – 2026-12-15) – LÖST

### Versionen som gäller
- `main` = bygget från `fix/utan-index` (commit `c66c182`). `ut/spelet.html` från `main` är **byte för byte identisk** med `spelet_9.zip` (byggd 2026-12-14 22:42), den som gav användarens bra logg: 6,9 ms per bild (144 bilder/s), 0 % sena bilder, fast ~190 kB laddades upp per bild.
- Provet med tre ritlägen (`fix/ritlage-prov`, tangenten I) är ångrat i `main` (2026-12-15, `fix/ratt-version`). Grenen finns kvar om det behövs igen.

### Fyra orsaker, i den ordning de hittades
1. **Saker togs bort för prestandans skull** (12-10). Fel: användaren vill aldrig att något försvinner. Rättat: bara det som säkert ligger utanför bilden ritas inte (`bild::sak_i_bild`), bevisat med `dev/kullning.rs`.
2. **Skärmens läge stod i formens text** (12-14, `fix/grundorsak`). WebGL känner igen en del på texten utan transform. Husen skrevs som skugga + hus i en del med skärmkoordinater, så varje omritning när kameran gick byggde om hela huset (575 kB, 80 % av all uppladdning). Rättat: ett element per del, ritat kring (0, 0), läget i `transform`. KLAD-motiven förvärms när banan laddas.
3. **Skrivningar till indexbufferten kostade en hel bild på Mac** (12-14, `fix/utan-index`). Chrome på Mac ritar WebGL via Metal; ANGLE läser tillbaka indexbuffertar som ändras för att kontrollera indexen. Vi kopierade varje ny del in i en gemensam indexbuffert. Rättat: delarna är triangellistor, ritas med `multiDrawArraysWEBGL`, ingen indexbuffert skrivs medan spelet går.
4. **Banan är för tung** (12-15, utredning utan ombyggnad, `prompter/LAGE-FPS.md`). Inte ett fel i renderaren. Trianglar per bild, samma 10 s gång: takbanorna ~14 000, stressbanan 31 000, **IMPROV 257 000**. 94 % i IMPROV är de KLAD-målade husen (~8 700 trianglar per variant mot ~370 för ett lerhus). **Öppen punkt: husen görs lättare senare** (se planen nedan).

### Reglerna
- Ta aldrig bort, byt ut eller förenkla bort något synligt för prestandans skull. Det som inte syns får låta bli att ritas.
- Allt som står still i världen: **ett element per del**, ritat kring (0, 0), läget i `transform`. Aldrig skärmkoordinater i formen.
- **Skriv aldrig till en `ELEMENT_ARRAY_BUFFER` medan spelet går.** Rita med `multiDrawArraysWEBGL`.
- **Triangelbudget per bild: sikta på 14 000–30 000, högst ~50 000.** Mät innan en bana eller ett motiv lämnas ut.
- Ändras kullning eller rendering: bevisa med `rsk dev/kullning.rs N` (samma bild med och utan kullning, och WebGL saknar inget).

### Hur man mäter (utan att bygga om något)
- Trianglar och delar per bild: `PERSEK=1 HACK=N SEK=10 ./target/snabb/webgl_prov` i `spel/` (N = bana: 0 och 1 takbanorna, 2 stress, 3 IMPROV).
- Vad som byggs om när man går: `NYALOGG=1 KULL=N SEK=20 ./target/snabb/webgl_prov 2>nya.txt` – varje ny del en rad; samma form många gånger = fel.
- I webbläsaren: tangenten L (logg). Jämför sena bilder mot ritanrop och uppladdat kB. Två loggar från olika scener kan inte jämföras.

## Plan: rita med få trianglar (inte gjort än)
Målet är en generell lösning i rx, så att samma fel inte kommer tillbaka för varje nytt motiv.
1. **Budget per motiv i recepten.** Varje motiv i `design/recept.rs` (och KLAD-motiven) får ett tak för trianglar i sin vanliga storlek på skärmen (t.ex. ett hus ≤ 600, en figur ≤ 150, ett träd ≤ 300).
2. **Ett prov i kedjan.** En generator styckar varje motiv i referensstorleken och skriver en tabell (motiv → trianglar). Kedjan fäller när ett motiv går över sin budget. Då hittas ett för tungt motiv när det görs, inte när det laggar hos användaren.
3. **Färdiga SVG:er gjorda av människor**, med få former, som grund (vårt SVG-bibliotek, `design/svgbibliotek.rs`) och dekorerade i spelets stil. Färre, större former och inga hundratals små penseldrag.
4. **KLAD-husen** görs om lättare (färre drag, större ytor), eller förenklas efter storleken på skärmen så att inget syns skilja (bevisat bildpunkt för bildpunkt). Inget hus tas bort eller byts ut.

## Hur lång tid proven tar, och varför (metatest 2026-12-15)

| Körning | Före | Nu | Vad den gör |
|---|---|---|---|
| `rsk dev/kullning.rs 3` (synprovet) | 10–20 min | 1 min 42 s | spelar banan 40 s och jämför 40 bilder tre sätt. Tiden gick till att rsvg tolkade WebGL-bilden som 42 MB SVG (en `<path>` per triangel, 257 000 st): 29 s per bild. Nu rastreras den direkt i Rust (`Gl::som_bild`, samma regler; jämfört med rsvg: högst 8 av 36 punkter i en ruta skiljer, provet fäller vid 29). Kvar: själva spelningen (~75 s). |
| `rx dev/make.rs`, inget ändrat | 21 s | 0 s | fysikrotationen (4 hela böcker) kördes varje gång; nu bara när spelets kod eller `dev/fysik.rs` ändrats. Alla böcker: `rx dev/fysik.rs 66` i `spel/`. |
| `rx dev/make.rs`, kod ändrad | ~100 s | ~100 s | fysikrotationen 28 s, wasm med länktidsoptimering ("spelaren") 25 s, prov i Chrome ~20 s. Behövs före sammanslagning. |
| `rx dev/spela.rs bana N` | ~5–7 s | – | bara sidan, för att prova (mät aldrig bildtakten på det bygget). |

Om en körning tar mer än några minuter: mät först vilken del (`time` på varje del), gissa inte.
