# Läget: bildtakten (sparat 2026-12-15)

## Vad som är gjort (alla sammanslagna i main)
- fix/grundorsak: husen hade skärmens läge i texten och byggdes om i WebGL när kameran gick (80 % av uppladdningen). Rättat; KLAD-husen förvärms när banan laddas.
- fix/utan-index: delarna som triangellistor (ingen indexbuffert). Uppladdningar kostar inte längre en hel bild på Mac.
- fix/ritlage-prov: tre ritlägen, tangenten I (0 index/kopia, 1 utan index, 2 index direkt). Användaren mäter.

## Utredning utan ombyggnad (tre L-loggar + provet nativt)
| logg | bana | ritanrop | uppladdat/bild | takt | sena (>10,5 ms) |
|---|---|---|---|---|---|
| A 12-14 22:38 (index) | IMPROV | 814 | 192 kB | 13,8 ms | 79 % (93 % av bilder med uppladdning) |
| B 12-14 23:00 (utan index) | tung (IMPROV, zoomad?) | 2 889 | 141 kB | 13,9 ms | 85 % |
| C 12-14 23:03 (utan index) | takbanan i regn | 1 670 | 189 kB | 6,9 ms | 0 % |

- Uppladdning är inte längre problemet: C laddar upp lika mycket som A men är aldrig sen.
- I B följer sena bilder antalet ritade delar: under 2 100 → 52 %, 2 500–2 900 → 98 %, över 2 900 → 100 % (fast mindre laddas upp).
- Nativt, samma 10 s gång (`PERSEK=1 HACK=N`): bana 0: 14 204 trianglar, bana 1: 13 611, bana 2 (stress ×10): 31 137, **bana 3 IMPROV: 257 424**.
- Första bilden i IMPROV: **94 % av trianglarna är KLAD-husen** (`kegyhus`, ~8 700 trianglar per variant mot ~370 för ett lerhus).

**Slutsats: en banfråga, inte ett fel i renderaren.** KLAD-husen är för tunga för att ritas 30 gånger per bild (penseldragen helt utan förenkling sedan 12-10).

## Nästa steg (förslag, inget gjort)
1. Detaljnivå efter storleken på skärmen för KLAD-motiven: drag och punkter som är mindre än en bildpunkt i den storlek huset ritas tas bort *i den storleken* – samma utseende, bevisat med `dev/kullning.rs` (bildpunkt för bildpunkt mot full detalj). Inget hus byts ut eller tas bort (regeln i CLAUDE.md).
2. Ritläge 0 eller 2 (index) gör hörnen färre för just tunga motiv – hans mätning med I visar om det räcker.

## Metaanalys: varför körningarna tar lång tid
- `rx dev/make.rs`: 80–110 s efter en kodändring. Även utan ändringar 21 s, varav **20,6 s är "fysik per bok (rotation)"**, som provar Bibelns böcker vid varje körning. Hela Bibeln genereras inte varje gång.
- `rx dev/spela.rs`: ~5–7 s, den snabba vägen till en spelbar fil.
- **Största tidstjuven var mitt eget bildprov `dev/kullning.rs`: 10–20 min per körning** (40 s spel = 5 760 bilder byggda nativt, plus 120 stora SVG:er med alla KLAD-definitioner som rastreras på två kärnor). Kört 6 gånger.
- Chrome-provet `dev/webgl_sida.rs`: 1–2 min per körning (WebGL i mjukvara).
- Åtgärder: kullning med `SEK=10` under arbetet och 40 s bara före sammanslagning; rastrera utan oanvända definitioner; fysikrotationen bara när fysiken ändrats (eller på natten).
