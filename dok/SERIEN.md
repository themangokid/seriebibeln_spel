# serieverk 2 – Rust

Serier och kollage av ren vektorgrafik (SVG), skrivna som svensk text.
Allt är Rust: kärnan, CLI:t, generatorerna och redigeraren (Rust → WebAssembly).
Ingen Node och ingen hand-skriven JS/HTML/CSS/JSON: laddaren genereras med genco, sidan med maud, CSS med grass.

```
rx dev/make.rs                                  # hela kedjan (~2 min första gången)
target/release/serieverk rita exempel/demo.txt --png
target/release/serieverk sok orm                 # vilken ikon blir det?
target/release/serieverk katalog träd            # 24 träffar i husstilen
target/release/serieverk importera min.svg buske,häck [--mono]
open ut/redigerare.html                          # live-redigerare, fungerar offline
```

Kräver: Rust (stable), rx för skripten, `curl`, `tar`. WebAssembly byggs med
`-Zbuild-std` mot källkoden för `library/` (se `rx`-dokumentationen om target-nedladdning är blockerad).

## Mätt (samma manus som JS-versionen)

| | JS v1 | Rust v2 |
|---|---|---|
| Läsa in biblioteket | 831 ms (27 MB JSON) | 6–10 ms (binärpaket, inbyggt i programmet) |
| 20 sidor / 80 rutor | ~250 ms | 9,5 ms (parallellt) |
| Bygga biblioteket | 5 s | 1,6 s (parallellt) |
| Grafikdata | 24,3 MB | 21,3 MB |
| PNG | systemtypsnitt | riktiga Comic Neue (exakt som HTML) |
| I webbläsaren | – | live, ~20 ms per omritning |

## Det som blev bättre i Rust

- **Riktig SVG-tolkning** (usvg) i stället för regex: transformer, `<use>` och gradienter löses
  upp korrekt. Allt plattas till banor i ett heltalsrutnät (512), skrivs med relativa
  heltalskoordinater, och intilliggande banor med samma fyllning slås ihop.
- **Exakta textbredder**: `gen/typsnitt.rs` läser typsnittet och genererar en breddtabell,
  så bubblorna får rätt storlek och balanserade rader.
- **Bubblor placeras genom optimering**: varje replik provar ett rutnät av lägen och väljer
  det som inte krockar med andra bubblor, inte täcker ansikten och ligger nära talaren.
- **Varningar med radnummer**: okända ord och effekter rapporteras med rad.
- **Förlänkade ord**: varje ord i ordlistan får sin ikon vid byggtid (`src/gen/uppslag.rs`),
  och bygget stoppar om något ord saknar bild.
- **Egna bilder vinner**: importerade SVG:er normaliseras till husstilen och används före allt annat.
- **Inget JSON**: paketformatet är binärt (`src/pack.rs`), och alla beslut ligger i `design/*.rs`.

## Platser, väder och årstider

Varje miljö är en lagerlista i `design/miljoer.rs` (himmel → berg → dis → kullar/skog/stad → mark → rekvisita).
En ny plats är en ny rad. `rx gen/miljoer.rs` ritar alla som galleri i `ut/galleri/`.

- **Ute:** äng, park, skog, skogsstig, stad, gata, by, hamn, bondgård, åker, sjö, strand, hav, undervatten,
  grotta, slott, djungel, träsk, berg, fjälltopp, öken, oas, kyrkogård, nöjespark, snö, rymd, månen, vit.
- **Inne:** rum, sovrum, kök, klassrum, butik, kafé, bibliotek, kontor, vind, tåg, rymdskepp, hall.
- **Tid:** dag, morgon, kväll, natt.
- **Väder:** klart, molnigt, regn, snöfall, dimma, åska, blåst.
- **Årstid:** vår, sommar, höst, vinter. Årstiden färgar om mark, trädrader och trädobjekt (höstlöv, kala vinterträd).

```
årstid: höst                 # standard för hela serien (före första rutan)
ruta: sjö, kväll, regn       # plats + tid + väder per ruta
ruta: stad, natt, snöfall, vinter
```

Båtar flyter på vattnet och fiskar simmar i det, även när de står i en `från vänster`-rad.

## Licensval

OpenMoji (CC BY-SA 4.0) ingår med låg prioritet för att täcka luckor. Du får publicera, även kommersiellt,
med attribuering. Share-alike betyder dock att verk som bygger på grafiken ska delas under CC BY-SA 4.0.
HTML-sidan listar de set som faktiskt används. Raden `licens: utan sa` i manuset väljer bort alla share-alike-set,
och kontrollen `exempel` verifierar det.

## Struktur (Seed → Expand → Check)

```
design/   palett.rs ordlista.rs sprak.rs miljoer.rs set.rs   ← handskrivna beslut (Rust-värden)
gen/      typsnitt.rs bibliotek.rs uppslag.rs lite.rs redigerare.rs
src/      manus (tolk) · ruta (layout, bubblor, pilar, effekter) · sida · former · bakgrund
          pack (binärformat) · sok · begrepp · text · normalisera · wasm · main (CLI)
dev/      hamta.rs (npm-registret → kalla/) · make.rs (kedjan) · checks/
```

```mermaid
flowchart LR
  H[dev/hamta.rs<br/>npm → kalla/] --> T[gen/typsnitt<br/>table]
  H --> B[gen/bibliotek<br/>pack]
  B --> U[gen/uppslag<br/>table]
  T --> K[kärnan + CLI]
  U --> K
  B --> K
  K --> L[gen/lite<br/>pack]
  L --> W[wasm]
  W --> R[gen/redigerare<br/>pack + bridge]
  K --> C[dev/checks<br/>exempel · layout · hastighet]
```

## Generatorrapport

| Generator | Typ | Gör | Utdata (verklig) |
|---|---|---|---|
| gen/bibliotek.rs | pack | data | 22 867 ikoner (10 set inkl. OpenMoji), 25,7 MB, 1,4 s; 158 avvisade (clip/mask) |
| gen/typsnitt.rs | table | kod | 113 tecken, snitt 0,501 em, ttf 26 KB |
| gen/uppslag.rs | table | kod | 132 ord, 11 egna former, ikoner: tw 118, gi 3 |
| gen/lite.rs | pack | data | 1 589 ikoner, 2,20 MB |
| gen/redigerare.rs | pack + bridge | kod | ut/redigerare.html 3,4 MB (wasm 2,51 MB), självtest PASS |
| gen/miljoer.rs | probe | data | 40 miljöer + 12 varianter, 6 sidor, 0 varningar |

Kandidater för allmänna generatorer: **redigerare** (wasm + genererad laddare + maud-sida + självtest
i en fil) passar alla "Rust-kärna i webbläsaren"-projekt. **typsnitt** (WOFF → TTF + breddtabell)
behövs i alla projekt som ritar text i SVG. **bibliotek** och **lite** är samma mönster: ett stort paket
och ett urval för webben.

Kontroller (`rx verify`): `exempel` (alla manus ritas utan saknade bilder och ger giltig SVG),
`layout` (facit för demoserien), `hastighet` (20 sidor under 100 ms).

## Licenser

Ikoner: twemoji (CC-BY 4.0), Fluent Emoji (MIT), Streamline (CC-BY 4.0), game-icons (CC-BY 3.0),
Noto (Apache 2.0), Font Awesome (CC-BY 4.0), MDI (Apache 2.0), Phosphor (MIT), Healthicons (MIT),
OpenMoji (CC BY-SA 4.0, kan väljas bort).
HTML-sidorna listar de set som faktiskt används. Typsnitt: Comic Neue (OFL).

Manusspråket är detsamma som i v1; se exempel/*.txt.
