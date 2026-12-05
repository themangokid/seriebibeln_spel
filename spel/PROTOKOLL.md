# Protokoll: en bok i Bibeln från text till serie, film och spel

Användarens anvisning 2026-12-05. Markus var ett **test av arbetssättet**; allt som gjordes för Markus görs för
varje bok, genom samma program och samma väg (boken är alltid en parameter). Pilot: **Apostlagärningarna kapitel 1**
→ användaren granskar → protokollet förfinas → resten av Apostlagärningarna → Moseböckerna → övriga berättande böcker.
Poesi, vishet, profetior och brev: markeras nu (bara text eller en talare räcker), görs senare.

Diagrammet (`protokoll.mmd` genereras ur blocket nedan, ritas till `ut/protokoll.html` av `rsk dev/protokoll.rs`):

```mermaid
flowchart TD
  G0["En gång för hela Bibeln<br/>inventera föremål, djur, platser i alla 66 böcker<br/>→ vad är återanvändbart (generator) och vad är unikt (recept)"]
  G0 --> A1

  subgraph A["A · Läsa och förstå boken"]
    A1["A1 Läs boken från början till slut<br/>text + talardata + seriens plan<br/>→ bokprotokoll (genereras)"]
    A2["A2 Dela kapitlen<br/>berättelse · tal · bara text"]
    A3["A3 Lista vad boken behöver<br/>roller · platser/orter · föremål · djur<br/>rörelser · effekter · svåra ställen"]
    A4["A4 Sök på nätet och verifiera<br/>orter, arkeologi, kläder, fartyg …<br/>→ FORSKNING.md med källor"]
    A1 --> A2 --> A3 --> A4
  end

  subgraph B["B · Tillgångar (i beroendeordning)"]
    B1["B1 Roller<br/>varje talare och den som handlar: roll + utseende<br/>grupper · röster · djur<br/>Gud syns aldrig · Jesus aldrig spelbar"]
    B2["B2 Platser och orter<br/>platstyp, mark, vatten, inomhus, landmärken<br/>ytor och hinder (sitta, stå på)"]
    B3["B3 Föremål och djur<br/>återanvändbart → generator med parametrar<br/>unikt → eget recept · verkliga mått<br/>målas med penseln (KLAD som lärare), SVG, tre detaljnivåer"]
    B4["B4 Fysik för tillgångarna<br/>kolliderare · ytor · det som går sönder<br/>vatten, storm, eld, ljus"]
    B1 --> B2 --> B3 --> B4
  end

  subgraph C["C · Handling, tal och regi"]
    C1["C1 Verb → handlingar<br/>nya rörelser i riggen när de saknas"]
    C2["C2 Tal<br/>tal och berättelse delas · rätt talare · bubblor · röster"]
    C3["C3 Regi<br/>texten bestämmer · seriens plan fyller i<br/>otydligt byte → svart bild med berättartext<br/>kamera, scenbyten, syner och liknelser"]
    C1 --> C2 --> C3
  end

  subgraph D["D · Prov utan ögon"]
    D1["D1 Fysik för hela boken: 0 fel<br/>ingen svävar, ingen i vattnet, talaren syns<br/>alla repliker visas, rätt storlek"]
    D2["D2 Texten oförändrad · talare mot facit<br/>inga Markus-antaganden · budgetar"]
    D1 --> D2
  end

  subgraph E["E · Granskning som Markus"]
    E1["E1 Bild per scen, kapitel för kapitel<br/>rätt personer · rätt plats · föremålen syns<br/>storlek, hållning, händer, bubblor"]
    E2["E2 Rätta i tabeller, aldrig per bild"]
    E3["E3 Referens för bokens viktiga scener"]
    E1 --> E2 --> E3
  end

  A4 --> B1
  B4 --> C1
  C3 --> D1
  D2 -- fel --> B1
  D2 --> E1
  E2 -- saknas en tillgång --> B1
  E2 -- fel regi --> C1
  E3 --> F["F · Leverans<br/>spelet (manus per bok), serien<br/>logg, FRAMSTEG, incheckning"]
  F --> U{"Användaren granskar<br/>(pilot: Apg 1)"}
  U -- ändringar --> P["Protokollet förfinas"] --> A1
  U -- godkänt --> N["Nästa kapitel / nästa bok"]
```

## Steg i detalj (vad, med vilket program, när det är klart)

### En gång för hela Bibeln
| Steg | Program | Klart när |
|---|---|---|
| Inventering av föremål, djur och platser i alla böcker, med antal och böcker | **byggs**: `gen/inventering.rs` → `ut/inventering.md` | varje sak har "återanvändbar" (≥ 3 böcker eller ≥ 10 ställen) eller "unik" |

### A · Läsa och förstå
| Steg | Program | Klart när |
|---|---|---|
| A1 Bokprotokoll: kapitel, scener (platsbyten), talare, roller, verb utan regel, nämnda saker, svåra ställen (syner, under, Gud talar) | **byggs**: `verk bok BOK` → `protokoll/BOK.md` | genererat, inget skrivet för hand |
| A2 Kapitlens sort: berättelse / tal / bara text | samma | varje kapitel har en sort |
| A3 Behovslista: roller, platser och orter, föremål, djur, rörelser, effekter | samma + `ut/inventering.md` | varje behov har en rad: finns / saknas |
| A4 Sök och verifiera hur det såg ut | WebSearch → `FORSKNING.md` | varje ny tillgång har minst en källa |

### B · Tillgångar
| Steg | Program och frö | Klart när |
|---|---|---|
| B1 Roller och utseende | `gen/rollista.rs`, `design/roller.rs`, `src/utseende.rs`, `examples/galleri.rs` | alla talare har roll; röster utan kropp; Gud aldrig figur |
| B2 Platser och orter | `design/platser.rs`, `design/serieplats.rs`, `design/bokplats.rs`, `src/plats.rs`; orter ur seriens plan (`ort:`) | varje scen har en plats; samma ort ser likadan ut |
| B3 Föremål och djur | `design/recept.rs`, `src/pensel.rs`, `verk mala`, `verk ark`, `design/mangd.rs`, `design/normalt.rs` (mått); KLAD som facit (`gen/klad_bak.rs`) | minst tre målningsomgångar; inom budget (`verk mala`); verklig storlek |
| B4 Fysik för tillgångarna | `src/varld.rs` (Rapier), ytor och hinder | står på marken, sitter på något, går sönder där texten säger |

### C · Handling, tal och regi
| Steg | Program och frö | Klart när |
|---|---|---|
| C1 Verb → handlingar, nya rörelser | `src/verb.rs`, `src/rigg.rs`, `verk led` | bokens vanligaste verb har handling |
| C2 Tal | `gen/delning.rs`, talardatan (`talare_ext.tsv`), bubblor | alla repliker visas, talaren rätt |
| C3 Regi | `src/regi.rs` (`takter_ur_plan`), `verk takt BOK K:V-K:V` | texten bestämmer, seriens plan fyller i, otydligt → svart bild med text |

### D · Prov utan ögon
| Steg | Program | Klart när |
|---|---|---|
| D1 Fysik för hela boken | `rx dev/fysik.rs 0 BOK` (`kor … BOK alla`) | 0 fel |
| D2 Text, talare, budgetar | `dev/checks/*` (`rx verify`), `examples/bibel.rs`, `examples/tackning.rs`, `dev/checks/markusfritt.rs`, `dev/stada.rs` | allt grönt |

### E · Granskning som Markus
| Steg | Program | Klart när |
|---|---|---|
| E1 Bild per scen | `rx dev/scen.rs BOK K:V-K:V` → `ut/scen/*.png`; spelet: `rx dev/sida.rs BOK` | varje scen tittad på: personer, plats, föremål, storlek, hållning, händer, bubblor (checklistan i `NASTA-RUNDA.md`) |
| E2 Rätta | tabellerna i `design/` | rättelsen är en regel, inte en bild |
| E3 Referens | `verk takt BOK K:V-K:V ut/takt_ref_BOK.txt` | nyckelscenerna låsta |

### F · Leverans
`rx gen/spelare.rs` (spelet + `ut/manus/`), serien, `LOGG.md`, `FRAMSTEG.md` (`rx gen/framsteg.rs`), incheckning.

## Regler som gäller i varje steg
- Ordalydelsen ändras aldrig; texten på skärmen är det man kan lita på.
- Gud syns aldrig (röst, ljus). Jesus kan aldrig spelas. I GT finns Jesus inte i bild.
- Allt genereras ur tabeller i Rust; inga specialfall per bild eller per bok; bara SVG.
- Mät först; budgetar och om-så-regler i `STRATEGI.md`; avbryt det som tar för lång tid.
