# Plan: Nya testamentet som spel och serie

Mål: hela Nya testamentet (7 958 verser) blir takter som spelas upp som film i webbläsaren och fotograferas till serie.
Allt ska vara automatiskt. Rättelser är små rader ovanpå och aldrig handarbete per scen. Allt ska vara snabbt och
kontrollerat, så att varje steg kan litas på. Gamla testamentet och KLAD kommer efteråt.

## Grundregler (gäller hela vägen)
1. **Texten:** ordalydelsen ändras aldrig. Varje generator kontrollerar att delarna tillsammans är exakt versen.
2. **Talare:** talaren är det viktigaste. Talardatan (Glyssen, Clear) avgör vem som talar, och delningen avgör var repliken börjar och slutar.
3. **Gud syns aldrig:** Guds röst är en bubbla från ljus eller himmel, aldrig en figur. Jesus visas men kan aldrig styras av spelaren.
4. **Inga specialfall:** allt kommer ur tabeller, alltså frön i `design/` eller `src/` (regler, platser, roller, mått). En ny vers får aldrig kräva ny kod, bara fler rader i en tabell.
5. **Riktiga mått:** allt är i meter (person 1,7, båt 8,2, svin 0,9, bord 0,75 …), och kameran är en nålhålskamera. Då blir perspektivet rätt av sig självt. Fel storlek ska fångas av kontroller, inte av ögat.
6. **Snabbt och litet:**
   - Ingen bild sparas. Spelet ritar i webbläsaren ur manus och frön.
   - Wasm-filen är gzippad (1,4 MB).
   - En bild tar under 2 ms.
   - Serien delar bokstäver och former per sida.
7. **Kontroller före ögon:** varje runda körs `cargo run --release --bin kor` (hela avsnittet utan webbläsare). Den kontrollerar:
   - att ingen svävar;
   - att ingen går ut i vattnet;
   - att talaren syns;
   - att ingen åskådare är mer än dubbelt så stor som talaren;
   - att alla repliker visas helt;
   - att alla takter blir klara.

   Fler kontroller läggs till när fler fel hittas.

## Läget nu (förarbetet, `ut/nt_rapport.md`)

| | |
|---|---|
| Verser i NT | 7 958 |
| Repliker som delningen hittar | 3 640 |
| Förlorade repliker (talardata finns men ingen replik) | 105 (≈3 %), mest där Glyssen har talaren i grannversen |
| Ändrad text | 0 |
| Verser vars berättelse ger en handling idag | 358 (4 %) |

Arbetslistan finns i rapporten:
- Vanligaste verben utan regel: svarade 216, talade 106, hörde 92, började 75, frågade 73, kallade 70 …
- Vanligaste talare: Jesus 2 097, Paulus 165, Petrus 153, Folket 85, Lärjungarna 81, Ängeln 59 …

## Faser

### Fas 1 – Grunden håller (pågår)
- [x] Delning av tal och berättelse för hela NT: fortsatta repliker över flera verser, tilltal med kolon och liknelser i dåtid.
- [x] Spelmotorn:
  - Rapier, skelett, munnar, Gerstnervågor och partiklar.
  - Regi ur texten och kamera med perspektivregel.
  - Bubblor som följer talaren.
- [x] Spelaren:
  - gzippad wasm, zoom och val av figur (aldrig Jesus);
  - man kliver aldrig ut i sjön;
  - serie med delade bokstäver.
- [ ] Engelska restetiketter i talardatan översätts via en tabell ("voice (eng)" → rösten från himlen, "rooster" → ingen talare).
- [ ] Förlorade repliker: lös dem där talaren står i grannversen (titta en vers framåt och bakåt).

### Fas 2 – Tabellerna växer (det stora arbetet, mest data)
1. **Roller:** `design/bibel/personer.rs` finns redan med utseenden.
   - Alla talare i rapporten får roll och utseende.
   - Grupper (Folket, Fariséerna, Översteprästerna) blir flockar med 3–12 figurer.
   - Röst utan kropp: Gud och rösten från himlen.
2. **Platser** (`design/platser.rs`): en tabell över platstyper (sjöstrand, båt på sjön, by, hus, synagoga, tempelgård, Jerusalems gator, Getsemane, Golgata, graven, berg, öken, väg, skepp, fängelse, rådsal, övre salen).
   - Varje typ har mark (kolliderare), bakgrund (frö), möbler med ytor och ljus.
   - Ortnamn (Kapernaum, Betania …) väljer typ och frö, så samma ort ser likadan ut varje gång.
   - Orterna i `regi.rs` (ORTER) återanvänds.
3. **Regler** (verb → handling): byggs från arbetslistan i rapporten, de vanligaste först.
   - Varje verb får ett mönster, ett subjekt, ett objekt och en handling ur en fast uppsättning: gå till, komma, gå bort, sitta, ligga, knäböja, be, peka, röra vid, bota, äta, bryta bröd, ge, ta, kasta, slå, gripa, binda, föra bort, bära, korsfästa, begrava, resa sig, fly, följa, samlas, döpa, kliva i/ur och segla.
   - Talverb ("svarade", "frågade", "sa till") ger bara vem som vänder sig mot vem.
   - Mål: 60 % av berättande verser får en handling efter de 150 vanligaste verben.
4. **Kontroller per tabell:**
   - varje roll har ett utseende;
   - varje plats har mark och ljus;
   - varje regels handling finns i motorn;
   - varje talare i NT har en roll eller en kroppslös röst.

### Fas 3 – Hela böcker
- Markus först (kortast evangelium, mest handling), sedan Matteus, Lukas, Johannes och Apostlagärningarna.
- Breven och Uppenbarelseboken sist, med egna sätt att visa dem:
  - Breven: en brevskrivare och mottagare i en lugn miljö.
  - Uppenbarelseboken: syner med ljus och symboler utan att Gud visas.
- Varje bok:
  1. `gen/manus.rs BOK` ger takterna.
  2. `kor` kör hela boken utan webbläsare med 0 fel.
  3. Serien och filmen granskas med stickprov på 10 sidor per bok.
  4. Commit och tagg.
- Spelaren laddar en bok i taget: manus som data (gzip), inte inbyggt i wasm.

### Fas 4 – Finare
- Fler rörelser (bära, kasta, slå, falla, rida, ro), händer som griper saker (IK till föremålet) och ansiktsuttryck.
- Effekter: eld, rök, ljus (dop, förklaring, uppståndelse), mörker vid korsfästelsen, jordbävning och skepp i storm (Apg 27).
- Seriesidor med varierad rutstorlek efter handlingens tyngd, som den gamla serien gör (`textlast`).
- Tryck: serien som SVG eller PDF per bok, optimerad med oxvg (en Rust-motsvarighet till SVGO).

### Fas 5 – KLAD (bara när du säger till)
- Stillbilderna ur serien kan målas om i KLAD-stil. Det görs sist och bara på din begäran.

## Bibliotek (sökta via JS-namn, valda i Rust)
| Behov | JS-förebild | Rust | Beslut |
|---|---|---|---|
| Fysik | matter.js, planck | **rapier3d** | används |
| SVG-optimering | SVGO | **oxvg** (port av SVGO) | för exporterad serie, inte i spelet |
| Kurvor, förenkling, offset | paper.js, bezier.js | **kurbo** (simplify, offset) | när figurernas konturer förfinas |
| Brus för terräng och moln | simplex-noise | **noise** (Perlin, Simplex, Fbm) | **infört** för bergen (v2.25); platstabellen i session 2 |
| Easing och tidslinjer | GSAP, anime.js | **keyframe** | om rörelserna behöver fler kurvor än egna `jamn` |
| Skelett från redigerare | spine-ts | spine2d, rusty_spine | inte nu: våra figurer är genererade, inte ritade i Spine |
| Komprimering | pako, brotli-wasm | **flate2** (gzip) | används; webbläsaren packar upp gzip själv |

## Rättelser (dina flyttar)
- I spelaren väljer Tab en figur (aldrig Jesus). WASD flyttar den och flytten blir en rad i listan.
- Raderna sparas i `design/rattelser.rs` och läggs på manuset när det byggs.
- När samma rättelse återkommer blir den en regel.
