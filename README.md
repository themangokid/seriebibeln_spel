# Seriebibelspelet

Hela Bibeln som tecknad film och spel: varje vers är en scen med figurer, pratbubblor, ljus och effekter, och man kan gå in i den som någon av dem.
Skrivet i Rust (→ WebAssembly), ritat som vektorer i WebGL2, levererat som en enda HTML-fil.

## Var saker ligger

| Mapp | Innehåll |
|---|---|
| `spel/` | **spelet**: motorn (`src/`), besluten (`design/`), generatorerna (`gen/`), proven (`examples/`, `dev/`) |
| `spel/design/hand/` | scenerna som är lästa och regisserade för hand, en fil per bok |
| `spel/register/` | vad regissören beslutat, vers för vers |
| `src/`, `gen/`, `design/` | seriekärnan som spelet bygger på (egen beskrivning: [dok/SERIEN.md](dok/SERIEN.md)) |
| `effekter/` | effektgalleriet, en egen provsida, och besluten om effekterna (`BESLUT.md`) |
| `dev/` | kedjan (`make.rs`), kontrollerna och städningen |
| `dok/` | dokumenten; `dok/arkiv/` är äldre och gäller inte längre som plan |
| `prompter/` | beställningarna, ordagrant och daterade |

`ut/`, `target/` och `kalla/` skapas på plats och ligger inte i git.

## Bygga och spela

```
cd spel
rx gen/spelare.rs && rx gen/spelare_webgl.rs     # → ut/spelet.html
```

Bibeltexten ligger inte i det här repot, eftersom den är upphovsrättsskyddad. Den läses från mappen `../bibel` bredvid; se [dok/SATT-UPP.md](dok/SATT-UPP.md).

Länka till en vers: `spelet.html#joh-3-16`. Till ett ögonblick i den: `spelet.html#joh-3-16@4.5`.

## Läs vidare

- [CLAUDE.md](CLAUDE.md): reglerna för arbetet · [LOGG.md](LOGG.md): vad som gjorts och varför, dag för dag
- [dok/OVERLAMNING.md](dok/OVERLAMNING.md): varför saker är som de är · [dok/LOSTA-PROBLEM.md](dok/LOSTA-PROBLEM.md): läs innan du rör renderingen
- [dok/STRATEGI.md](dok/STRATEGI.md): budgetar · [dok/UI-LISTA.md](dok/UI-LISTA.md): önskelistan för gränssnittet
- [spel/PROTOKOLL.md](spel/PROTOKOLL.md): alla verktyg · [spel/FASER.md](spel/FASER.md): läget
- [dok/forskning/](dok/forskning/): studier · [dok/GRENAR.md](dok/GRENAR.md): grenarna

Ikonernas och figurernas licenser: [dok/SERIEN.md](dok/SERIEN.md#licenser), [spel/lib/svg/KREDIT.md](spel/lib/svg/KREDIT.md) och reglerna för KLAD i [CLAUDE.md](CLAUDE.md).
