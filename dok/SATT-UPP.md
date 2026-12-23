# Sätta upp Seriebibelspelet

Två repon:

| repo | synligt | innehåll |
|---|---|---|
| `themangokid/seriebibeln_spel` | publikt | spelet, generatorerna, proven, registret (det här repot) |
| `themangokid/seriebibeln_data` | **privat** | bibeltexten och allt härlett ur den, talardatan, seriens plan, verktygen rx och rsk |

Bibeltexten är upphovsrättsskyddad (tillstånd att använda, inte att sprida), därför det privata repot. De öppna källorna
(MACULA, STEPBible, Theographic, BibleData, OpenBible) hämtas från sina egna repon, ikonsamlingarna från npm.

## En gång: det privata repot och nyckeln (GitHub)

1. Skapa ett **privat** repo `seriebibeln_data` på GitHub (tomt, utan README).
2. Packa upp `seriebibeln_data.zip` (byggs av `rx dev/data_repo.rs`), gå in i mappen och pusha:
   `git remote add origin git@github.com:themangokid/seriebibeln_data.git` och `git push -u origin main`.
3. Skapa en nyckel som bara kan läsa det repot: GitHub → Settings → Developer settings → Fine-grained tokens →
   Repository access: *Only select repositories* → `seriebibeln_data`; Permissions → Contents: *Read-only*.
4. Lägg nyckeln i spelets repo: `seriebibeln_spel` → Settings → Secrets and variables → Actions → New repository secret,
   namn `BIBEL_TOKEN`.

Sedan kör **Kontroll** (`.github/workflows/kontroll.yml`, genererad av `dev/actions.rs`) vid varje push till `main`, och för
hand under Actions → Kontroll → Run workflow. Första körningen bygger allt (räkna med 30–60 minuter), sedan finns det mesta i
cachen. Spelet (`spelet.html`), översikten och rapporterna laddas ner under körningens *Artifacts*.

## På en egen dator (Linux eller Mac)

Mapparna ligger bredvid varandra:

```
arbete/
  serieverk/   ← git clone https://github.com/themangokid/seriebibeln_spel serieverk
  bibel/       ← git clone git@github.com:themangokid/seriebibeln_data bibel
```

1. Rust: https://rustup.rs, sedan `rustup target add wasm32-unknown-unknown` och `rustup component add rust-src`.
2. Verktygen: `bash bibel/verktyg/rx/scripts/install.sh` och `bash bibel/verktyg/rsk/scripts/install.sh`
   (lägger `rx` och `rsk` i `~/.local/bin`).
3. Programmen: `rsvg-convert` (librsvg) och Chrome; `pdftotext` bara för PDF-kontrollen.
4. I `serieverk/`: `rx dev/hamta_kallor.rs` (öppna källor), `rx dev/hamta.rs` (ikonsamlingar), sedan `rx dev/make.rs`
   (hela kedjan). Snabbt till spelbart efter en ändring: `rx dev/spela.rs`.

KLAD (målarverktyget) behövs inte för kedjan; det byggs bara för hand (licensen: aldrig som körresultat eller release).
