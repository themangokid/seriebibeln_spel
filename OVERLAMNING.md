# Överlämning till Opus 5.6 – Seriebibelspelet (serieverk)

Skriven 2026-12-21 av Opus 5.5, som har arbetat med projektet sedan början av december 2026. Läs den här filen först och sedan `CLAUDE.md`. Den här filen förklarar *varför* saker är som de är, vad som har prövats, hur man arbetar effektivt och vad som är nästa steg. `CLAUDE.md` är regelboken, med användarens anvisningar ordagrant och med datum. Om filerna säger olika saker gäller `CLAUDE.md`, eftersom användaren har skrivit in sina beslut där.

---

## 1. Vem användaren är och hur han vill bli bemött

- **Språk:** han skriver oftast svenska, ibland engelska. **Svara alltid på svenska.** Han skriver snabbt och med stavfel ("filmen" betyder filen, "icg dylikt" betyder och dylikt). Läs avsikten, inte bokstäverna.
- **Svaren ska vara korta:** en mening per ändring, gärna en bild eller ett diagram när datan passar för det. Han vill inte läsa en uppsats varje gång. Efter varje omgång körs översikten om och artifacten uppdateras (se avsnitt 6).
- **Han litar på dig och vill att du kör:** "KÖR PÅ DITT FÖRSLAG", "Fortsätt", "Kör vidare". När du föreslår något och han säger ja, gör det utan fler frågor. Fråga bara när ett beslut inte går att ångra eller verkligen är hans (utseende, vad Gud/Jesus får vara, vad som publiceras).
- **Han blir irriterad när:**
  - något tas bort ("Du tog bort massor och det får du inte göra");
  - ett problem han trodde var löst finns kvar ("Fixade du inte problemet med namnen?");
  - något tar för lång tid utan att han får veta varför ("What is taking so long?");
  - du fastnar i detaljer ("don't get stuck on details … you can just chill and see if it works").
- **Han vill att det går att gå tillbaka:** git med en gren per funktion. Allt han ber om ska kunna ångras med `git revert` på sammanslagningen.
- **Han granskar med skärmbilder.** Skicka skärmbilder (PNG bara för att titta) när något syns. Han svarar ibland med egna skärmbilder.
- **Titta inte i andra chattar eller filer på disken** utan att han ber om det. "Gamla prompter" betyder det han skrivit i den här chatten. Många av hans prompter finns ordagrant i `prompter/`.

---

## 2. Vad projektet är

**Seriebibelspelet:** hela Bibeln (Svenska Reformationsbibeln, SRB), ord för ord och med rätt talare, som ett spel som också kan ses som film. Varje vers står ordagrant i en versruta överst i bilden, figurerna gör det texten säger och man kan ta en figur och gå omkring. "Serien" är skärmbilder ur spelet.

- **Teknik:** Rust kompilerat till wasm, ritat som vektorer (SVG-data tessellerad med lyon och visad med WebGL2, med SVG som reserv i samma sida) och fysik med Rapier. Allt levereras som **en fil**: `spel/ut/spelet.html` (~2–2,7 MB, wasm inbäddad).
- **Repo:** `/home/claude/serieverk`, origin `github.com/themangokid/seriebibeln_spel`, gren `main`. Repot är **publikt tills vidare** (användaren stänger det senare).
- **Bibeldatan** ligger utanför repot i `../bibel/` (`/home/claude/bibel`): bibeltexten (USX och TeX), talardata, seriens plan per bok (`manus/bocker/NN-BOK.txt`) och öppna källor i `kalla/oppna/` (zip-filer från Theographic, STEPBible, OpenBible, MACULA grekiska och hebreiska, BibleData). Den är upphovsrättsskyddad (SRB), och användaren har tillstånd sedan 2026-12-06. **Publicera aldrig bibeltext som artifact.** Filer lämnas med SendUserFile.
- **Mål:** spelet för varje bok. Markus var piloten och alla 66 böcker går redan att öppna. Projektet ska vara generellt: "går det här att köra för alla 66 böcker utan att jag rör det igen?"

---

## 3. Regler som aldrig får brytas (sammanfattning – ordagrant i CLAUDE.md)

1. **Ändra aldrig källan:** `srb_bibeln/usx/*/chNNN.txt`, `kallor/USX_1/*.usx`, `books.tex`, inte ens tillfälligt. När regissören behöver byta ett ord (t.ex. "filistén" → Goljat) görs det i *regissörens kopia* av texten, aldrig i det som visas.
2. **Återge aldrig anfangsord som versaler.**
3. **Rätt talare är det viktigaste av allt.** Hellre berättare än fel talare.
4. **Gud syns aldrig i bild** (bara röst eller ljus, och bara tecken som texten beskriver: molnsky, eld, ljus).
5. **Jesus kan aldrig väljas som spelfigur.** I GT finns Jesus inte i bild.
6. **Bara vektorer, inga pixlar sparade.** PNG används bara för att titta.
7. **Allt genereras, inga specialfall per bild eller bok.** Undantag tillåts om de **bokförs** (`spel/design/syftar.rs`, med skäl och vers, se 5.6).
8. **Bara Rust:** rx/rsk, generatorer, ingen handskriven JS/CSS/HTML/JSON/bash. JS som redan finns i `gen/spelare.rs` ligger inbäddad i Rust-generatorn. Det är så sidan byggs, och nya delar läggs till där på samma sätt.
9. **Ta aldrig bort något för prestandans skull.** Det som inte syns får låta bli att ritas, men bara när det med säkerhet ligger utanför bilden, och det ska bevisas med `rsk dev/kullning.rs N`.
10. **Licenser:**
    - KLAD (ritprogrammet) får bara användas icke-kommersiellt, och binären läggs aldrig ut.
    - Kärnbibeln är CC BY-NC-ND, så ingen skrapning.
    - Ur MACULA hebreiska läses bara de öppna fälten (id, ref, class, english, morph, person, subjref, participantref), aldrig `gloss` (SIL) eller `sdbh`/`lexdomain` (UBS).
    - BHSA är NC och används inte.
    - MACULA-koder och verstexter hamnar aldrig i rapporter som checkas in.
11. **Kameran "stäng av i stället för att ta bort": GÖRS INTE NU** (2026-12-17). Rör den inte förrän han tar upp den.

---

## 4. Hur arbetet går till

### 4.1 Verktyg
- `export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"` i varje Bash-anrop.
- **rx** (`rx - <<'EOF' … EOF` eller `rx fil.rs`) gör alla steg med logik. `replace_in(fil, gammalt, nytt)` kräver exakt en träff, annars ångras allt. Fallgrop: en rå sträng `r#"…"#` som innehåller `"#` (t.ex. CSS-selektorn `"#titel"`) avslutas för tidigt. Använd då `r##"…"##`.
- **rsk** används för små skript och för vissa prov (`rsk dev/kullning.rs`, `rsk tools/vers.rs BOK K:V`).
- **Läs aldrig hela bibeltexten själv.** Arbeta med program, diffar och mätningar.

### 4.2 Kedjan
- `rx dev/make.rs` från repots rot kör alla generatorer, LTO-bygget och alla prov. Den tar **6–10 minuter**. Kör den i förgrunden med timeout 600000 och skriv utdata till `/tmp/kedja.txt` (`(rx dev/make.rs > /tmp/kedja.txt 2>&1; echo EXIT $? >> /tmp/kedja.txt)`). `EXIT 0` betyder grönt.
- Kedjan döljer inga fel (`set -o pipefail`). Ett känt fel som väntar på en egen gren står i `KANDA_FEL` och syns varje körning.
- Ett **snabbt bygge** för att titta görs med `rx dev/spela.rs` från `spel/` (~40–70 s). Det ger `spel/ut/spelet.html` som *snabbygge*, så mät aldrig bildtakten på det bygget. Hela kedjan ger det riktiga bygget.
- **Före varje incheckning:** `git checkout -q spel/ut/fysik_bocker.tsv` (filen ändras av fysikprovet och ska inte med).

### 4.3 Git
- **En gren per sak** (`funktion/…`, `fix/…`, `dok/…`) från `main` innan något ändras. Sammanslagning till `main` med `--no-ff` när kedjan är grön, och push efter varje incheckning.
- Trailers på varje incheckning:
  ```
  Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>   (byt till din egen modell)
  Claude-Session: https://claude.ai/code/session_016mMYTdDMfTDDUGu4qbJNA8
  ```
- **Lärdom 2026-12-17:** `git checkout -q fil1 fil2 2>/dev/null` misslyckas *helt* om en av filerna inte är spårad, och felet syns inte. Då följde en förkastad regel med in i `main` och måste ångras i en ny incheckning. Återställ en fil i taget och kontrollera med `git status --short` eller ett mått innan du checkar in.

### 4.4 Dokumenten
- **`LOGG.md`:** en rad varje tur, med användarens ord citerade och vad som gjordes.
- **`CLAUDE.md`:** varje ny anvisning från användaren skrivs in samma tur, med datum och hans ord.
- **`design/projektkarta.rs`:**
  - `OMGANGEN` (före/efter i siffror) och `OMGANGEN_GJORT` (en mening per ändring) uppdateras varje omgång;
  - `NASTA_NU` innehåller nästa steg.
  - Översikten läser dem.
- `dev/checks/dokument.rs` stoppar kedjan när dokumenten släpar.
- Övriga dokument: `spel/FASER.md`, `spel/FRAMSTEG.md` (genereras med `rx gen/framsteg.rs` i `spel/`), `STRATEGI.md` (budgetar), `LOSTA-PROBLEM.md` (läs den innan du rör renderingen), `UI-LISTA.md`, `FRAGOR.md` (350 frågor med **Nu:**-svar som gäller tills han svarar), `spel/PROTOKOLL.md`.

---

## 5. Arkitekturen och det viktigaste som byggts

### 5.1 Från vers till scen
1. `../bibel/manus/bocker/NN-BOK.txt` är **seriens plan**, genererad tidigare för hela Bibeln. Den innehåller plats, tid, vilka som är i bild och handlingar per vers. Spelet läser den (`spel::las::plan`). Planraden har fält för: föremål (5:e), namnlista ur persontabellen (6:e) och ort (7:e). Namnet personen bär just då räknas när manus görs (4:e).
2. **Regissören `spel/src/regi.rs`** (stor fil, hjärtat) gör om verserna till **takter**, med `takter_ur_plan(bok, …)`. Den bestämmer vem som talar, vem som gör vad (verb → handling `H::…`), mot vem, tiden på dygnet, platsbyten, resor (`H::Anlander`), fall, döda/slå och föremål.
3. Takterna blir **scener** (`bygg_scen`, `bygg_plats`), och figurerna klär sig efter `besk` (`utseende.rs`, `region::drakt`).
4. **Kvitton:** varje beslut har en bokstav som säger var det kom ifrån. Registrets kolumn `gor`:
   - T = namn i texten, P = pronomen, D = talardata, A = ärvt subjekt;
   - M = MACULA-vittnet, R = frasregel, G = gissning.
   - Kolumnerna `objekt` och `undantag` finns också. Platsen har sina kvitton för sig (`Takt::plats_kvitto`, `tid_kvitto`).

### 5.2 Versregistret
- `spel/examples/register.rs` bygger en rad per vers ur samma takter som spelet: `spel/register/BOK.tsv` (incheckat, så diffen visar vad en ändring gör).
- Registret bevisar varje körning att:
  - texten i spelet är bibeltexten bokstav för bokstav i alla 31 170 verser;
  - ingen vers saknas eller står dubbelt;
  - spelets väg ger samma plats och personer (`spelet_annat` = 0).
- Facit `spel/lib/register_facit.tsv` är tom tills användaren granskar.
- Steg 1–4 av 8 i `prompter/PLAN-VERSREGISTER.md` är gjorda (rättat 2026-12-21, här stod 1–5). Steg 5–8 återstår: spelet läser registret i stället för att räkna själv, vad varje scen ska ladda, en granskningssida för facit och ritkön ur registret.
- Senaste siffrorna (`gor`): D 5683, G 10210, R 1431, M 1199, T 1129, P 375, A 287. Objekt ur texten: 801. Granskningen (`granska_figurer`): dubbletter 0 (tak 0), utan stöd 293, saknas 196, Jesus i GT 0.

### 5.3 Vem gör vad (verben) – det användaren kallar viktigast nu
- `strikt_subjekt`, `strikt_objekt`: namnet vid verbet ur texten går före gissningen.
- `pronomen_subjekt`: "han/hon/de" bara när det är säkert (en person av rätt kön i meningen före, inget okänt namn). Lägg till "scenens ende": om bara en man har nämnts i scenen, är "han" den mannen.
- `grupper_i_sats`: grupper och folk är både subjekt och mål. `gen/rollista.rs` gör en grupp av varje folk som nämns minst tio gånger.
- `dela_vid_nytt_subjekt`: en sats med två subjekt delas.
- `bryter_arv`: ett säkert subjekt ärvs tills en ny möjlig handlande dyker upp.
- `bisats_med_subjekt`: den som bara nämns i en bisats kommer inte i bild.
- `traffad` / `traffad_okand`: "och han föll" efter en träff är den träffade.
- `uttryck`: fasta uttryck som "slog läger" (sitta, inte slå).
- `tyst_folk`: folk utan repliker kommer bara i bild genom en handling.
- Namn efter "om" i de två föregående orden ("talade … om Johannes döparen") räknas inte. Det gäller i rollistan för scenen, i målregeln och i `subjekt()`.
- Ett plural-"de" ersätts aldrig av en ensam person ur MACULA.
- Verbluckor: `examples/verbluckor.rs` skriver `spel/ut/verb/LUCKOR.md`. Satser med ett verb som spelet visar är ~55,7 %, och arbetslistan över synliga verb är nästan tom.
- Spårning: `REGI_SPAR=1`, `SPAR_GISSNING=1` och `SPAR_OBJEKT=1` skriver ut varje beslut. Visa handlingarna per vers med `./target/snabb/verk takt BOK K:V-K:V` (från `spel/`).

### 5.4 MACULA som vittne och mätsticka
- `gen/macula_subjekt.rs` läser grekiska (subjref/referent) och hebreiska (`participantref`, TSV från media.githubusercontent.com vid incheckning 47db250). Den skriver `spel/src/gen/macula_subjekt.rs` med `subjekt_i(bok,kap,vers)` (namn på svenska, inga koder).
- `regi::macula_roll` ersätter en gissning bara när vittnet pekar ut en enda person med kropp.
- **Mätstickan:** `./target/snabb/examples/macula_prov` (från `spel/`) mäter hur ofta MACULA håller med regissörens namngivna handlande. Med vittnet: NT 92,2 %, GT 88,2 %. **Utan vittnet (`UTAN_MACULA=1`): NT 83,0 %, GT 76,2 %.** Siffran utan vittnet är reglernas eget mått. **Varje ny regel prövas mot det måttet, inte med stickprov.**
- **Prövat och förkastat 2026-12-17:** att låta "han" bli huvudpersonen i stället för den senast nämnde (Herodes, Kaifas). Två varianter sänkte måttet (NT → 82,1/82,8 %, GT → 74,2/75,2 %), eftersom "han" i GT oftast verkligen är den nyss nämnde (kungalängderna). MACULA rättar redan de flesta av de fallen. **Försök inte igen med ordregler.** ACAI (BibleAquifer, CC BY-SA) kan ge personer per ord om namnen inte räcker.

### 5.5 Personer, namn och läget över tiden
- `gen/personer.rs` kopplar varje namn till en person via Theographic, så att Johannes och Johannes döparen blir **en** roll.
- `design/namnbyten.rs` innehåller granskade namnbyten (Abram → Abraham, Saulus → Paulus) med animation (det gamla namnet glider upp, ljusring, aldrig överstrykning).
- `regi::genom_namn` och `eget_alias` ser till att alla roller regissören hittar går genom persontabellen.
- `spel/examples/lage.rs` håller koll på läget över tiden: fängelse, död och resor. **Den ger bara förslag** (`ut/lage/FORSLAG.md`, `resor.tsv`), och spelet ändras aldrig av verktyget. Reglerna och facit finns i `spel/design/lage.rs`.

### 5.6 Bokförda undantag (`spel/design/syftar.rs`)
- `SYFTAR`: ord som i ett avsnitt syftar på en bestämd person ("filistén" = Goljat i 1 Sam 17:1–18:6 och 21:9–22:10) och stavningar som skiljer vår text från talardatan (Goliat/Goljat, Abigail/Abigajil men inte i 1 Krön 2:16, Bat-Seba/Batseba, Rab-Sake/Rabsake). Ordet byts i regissörens kopia via `regi::syftar_i`.
- `UTSEENDE`: utseende per avsnitt via `regi::besk_i`, med vers satt i `bygg_scen` (thread_local `SCEN_VERS`, `BOK_NU`). Isak är en pojke ("man, ung …", nya ordet "ung" i `utseende.rs`) i 1 Mos 21–22, och Goljat har hjälm och kopparfärg i 1 Sam 17.
- Allt listas i `spel/ut/undantag/UNDANTAG.md`. **En rad som aldrig används, eller som pekar på en roll som inte finns, stoppar kedjan.** Användaren har sagt att du får lägga till fler undantag så länge de bokförs.

### 5.7 Platser, landskap, föremål
- Orten byter bara med stöd i texten (`Plan::ort_regel`). Bibeldatans säkra ort går först. "Går i land" flyttar scenen till stranden.
- Landskapen äng, åker, dal, bergsbygd och offerhöjd finns i `design/platser.rs` och `design/mangd.rs`, med en budget på 220 saker per bild.
- **Föremålsregistret:**
  - `spel/gen/foremal.rs` läser hela texten och klassar orden, så att föremål ur berättarens text står i scenen med antal;
  - `design/foremal.rs` är det manuella lagret, med beslut och `Rita`-rader;
  - täckningen ligger på ~96 % (`spel/ut/tackning/TACKNING.md`).
- Ritningen sker med penseln i Rust (`spel/src/pensel.rs`), handritat i `spel/src/saker.rs` (fyrfotagenerator, vagnar, brunnar, lyror …) och med SVG-biblioteket ur öppna källor (Fluent med flera). **Vardagssaker går före tabernaklets unika föremål.**

### 5.8 Rendering och prestanda (läs `LOSTA-PROBLEM.md`)
- `main` kör den version som inte laggade (144 bilder/s hos användaren).
- Varje del är ett element med läget i `transform`. Skriv aldrig till en indexbuffert medan spelet går, eftersom Mac/Metal då tappar bilder.
- Triangelbudget per bild: 14 000–30 000, högst ~50 000 (`dev/trianglar.rs`).
- Detaljnivå efter skärmstorleken (`webgl.rs: lod_bana`, `gen/lod.rs`).
- Matt 1 (alla förfäder i bild) är den tyngsta scenen: 48 bilder/s vid 2 800 delar.

### 5.9 Sidan runt spelet (`spel/gen/spelare.rs`)
- Sidan har EB Garamond, läder och guld. Texten i bilden är Comic Neue kursiv (versrutan "som förut").
- **Nytt 2026-12-17:** en titelskärm med soluppgång över bergen (CSS) och valen Börja med Markus, Välj bok, Inställningar, Hur man spelar och Om spelet.
  - Panelen `#panel` har flikarna install/hjalp/om.
  - Inställningarna är textstorlek, spela av sig själv, pekläge, bildtakt och helskärm. De sparas i localStorage.
  - `?bok=` hoppar över titeln.
  - Bokmenyn har knappar till titelskärmen, inställningarna och hjälpen. ⋯-listan har Inställningar.
- Mobilen: `design/kontroller.rs` genererar pekknappar. Pekläget avgörs först i sidan. Provet `rx dev/mobil.rs` ingår i kedjan.
- Skärmbilder av sidan: `rx dev/sidbild.rs [BOK]` ger `/tmp/sida-meny.png` (nu titelskärmen), `sida-spel.png` och `sida-mer.png`.
- Kortkommandon:
  - Enter: nästa vers; mellanslag: hoppa; P: paus;
  - Tab/Esc: välj/släpp figur; T: textstorlek; M: karta; F: bildtakt;
  - G: växla WebGL/SVG; F2: nivåredigeraren i en övning; F9: utvecklarraden.

### 5.10 Skärmbilder av scener
- Kör `rx dev/scen.rs BOK K:V-K:V 300` från `spel/`. Det skriver `spel/ut/scen/BOK-NN-K_V.png`.
- **Håll intervallet kort.** Ett helt kapitel tog över 7 minuter och användaren undrade vad som tog tid. 10 verser tar ~30 s.

### 5.11 GitHub Actions och uppsättning
- `dev/actions.rs` genererar `.github/workflows/kontroll.yml`.
- Det privata repot `themangokid/seriebibeln_data` (bibeldatan) byggs av `dev/data_repo.rs` och nås med nyckeln `BIBEL_TOKEN`.
- `dev/hamta_kallor.rs` hämtar de öppna källorna och `dev/hamta.rs` ikonsamlingarna.
- Anvisningen finns i `SATT-UPP.md`. **Användaren har ännu inte skapat det privata repot och nyckeln.** Han gör det själv, eftersom vi inte når hans konto.

---

## 6. Översikten (artifacten) – uppdatera efter varje omgång

- `rx gen/oversikt.rs` (rx, maud) läser projektets data och skriver `ut/oversikt/index.html`.
- Artifact: https://claude.ai/artifact/3enC4Eu3LxBhJ4DGArvoTP, slug `1578a582-3357-4d3d-bd12-188b0fcc682a`. **Senaste version: `1797522520-0527`.** Kontrollera med `get_artifact` innan du skickar en ny version, eftersom versionen kan ha ändrats.
- Uppdatera med `publish_files`: `as: index.html`, `path: /home/claude/serieverk/ut/oversikt/index.html`, `base_version` = senaste version.
- **Säg "uppdaterade", aldrig "publicerade"**, eftersom han läser det som delat.
- Den gamla whiteboarden (slug `091adb27-…`) uppdateras inte längre.

---

## 7. Vad som återstår (i ungefärlig ordning)

**Fel hittade vid genomgången 2026-12-21 (provat i Chrome, inte rättade än – användaren väljer):**
- `spelet.html` ensam innehåller bara Markus. De andra 65 böckerna läses ur mappen `manus/` bredvid (finns i `ut/spelet.zip`). Utan mappen stängs menyn och Markus står kvar; felmeddelandet i statusraden skrivs över direkt. Lämna zippen tills böckerna ligger i själva filen.
- Inställningen "Spela av sig själv: av" fungerar inte: pausen kommer 50 ms efter klicket, innan boken har laddats, och då startar spelet ändå.
- Tangenterna når spelet bakom titelskärmen (Enter byter vers).
- Inget prov i kedjan klickar på titelskärmen eller i inställningarna.
- GitHub-kontrollen faller vid varje push tills `BIBEL_TOKEN` finns.

1. **Regissören:** ~10 200 verb gissas fortfarande (G).
   - Kandidater: "de" över versgränser, rörelsemål som pekar på en gammal huvudperson ("kaldeerna … Josia", 2 Kung 25:13) och resor med "de".
   - Mät varje regel med `UTAN_MACULA=1 macula_prov` och behåll den bara om måttet går upp.
   - Granskningens "utan stöd" (293) och "saknas" (196) är arbetslistor.
2. **Tid och rörelse:** att gå därifrån utan att scenen byts.
3. **Versregistret steg 5–8.**
4. **Figurerna:** titta åt rätt håll, skor och kungakläder. Fler föremål ur arbetslistan och fler riktiga banor.
5. **Senare** (bara när han säger till):
   - motorn: level editor och granskning utan AI (`prompter/2026-12-16-motorn.md`);
   - AAA-listan: intro, fler animationer, illustrativa scener som Rahab och Jeriko;
   - kamerans avstängning (GÖRS INTE NU);
   - BibleData-frågan när massproduktionen av material börjar.
6. **Väntar på användaren:**
   - det privata repot och `BIBEL_TOKEN`;
   - mejlet till Kärnbibeln (utkastet är givet);
   - det stora paketet (~550 MB, med färdiga verktyg bara om han kör Linux). Fråga om han har Mac eller Linux när det kommer upp.

---

## 8. Lärdomar – sådant som kostade tid

- **Mät först, och mät med programmen.** Stickprov lurar. MACULA-provet, granskningen, registret och kamera-/verbproven är mätstickorna. Skriv före/efter i `OMGANGEN`.
- **Ord-regler har ett tak.** Svenska pronomen över flera verser går inte att lösa med fler ordregler, och försöken gjorde måttet sämre. Vittnen (MACULA, persontabellen) och bokförda undantag fungerar.
- **"Generellt" är inte heligt när undantaget bokförs.** Användaren godkände bokförda undantag. Lägg dem i tabellen med skäl och vers, inte i koden.
- **Granskningsverktygen ska läsa samma kopia som regissören** (t.ex. `syftar_i` i `granska_figurer`), annars mäter de fel sak.
- **Spårvariabler före tankearbete:** `verk takt` med `SPAR_GISSNING=1` visar på sekunder varför ett beslut blev fel.
- **Rendering av hela kapitel tar lång tid.** Ta korta intervall, och säg till användaren om något tar mer än någon minut.
- **Bakgrundsprocesser:** en kvarglömd `python3 -` som väntade på stdin hängde en gång en körning. Kolla processer då och då och stoppa bara dina egna.
- **Bygg det snabba först** (`dev/spela.rs`) och kör hela kedjan före sammanslagning.

---

## 9. Snabbstart för första turen

```bash
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd /home/claude/serieverk && git status --short && git log --oneline -5   # main, rent?
sed -n 1,400p CLAUDE.md                                                  # regelboken
tail -20 LOGG.md                                                         # senaste turerna
cd spel && ./target/snabb/examples/macula_prov | tail -2                 # mätstickan
UTAN_MACULA=1 ./target/snabb/examples/macula_prov | tail -2              # reglernas eget mått (83,0 / 76,2)
```

Fortsätt sedan med det användaren ber om. Gör en gren, ändra, mät, kör kedjan och slå ihop. Uppdatera LOGG, CLAUDE.md, OMGANGEN och översikten. Svara kort på svenska.

Lycka till – det är ett vackert projekt.
