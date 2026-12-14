# Strategi: lagom snabbt, lagom litet, aldrig segt

Tre saker får inte hända, för då blir projektet aldrig klart:
1. **Enorma data** (gigabyte i repo, ut-mappar eller i spelet)
2. **Lång tid** att bygga, rendera eller pröva (iterationen dör)
3. **Ett segt spel** (hackar, laddar länge)

Lika farligt åt andra hållet: att optimera det som inte är ett problem. Regeln är därför
**mät först, budget alltid, optimera bara det som går över budgeten eller tydligt kommer att göra det.**

## 1. Grundprinciper (med källor)

- **Mät innan du optimerar.** Knuth: glöm småeffektivitet 97 % av tiden, men missa inte den kritiska 3 %, och leta upp den först (profilering). Vår intuition om flaskhalsar är oftast fel. Exempel här: vi trodde att bilden var dyr; mätningen visade fysiken (0,8 ms/bild mot 0,55 ms för bilden, och fysiken körs varje bild).
- **Budget = en gräns som stoppar försämring**, med två nivåer: varning och fel (MDN). Den gäller en fil, en filtyp, en mätning eller en tid. Den måste **sitta i bygget**, annars glider den (web.dev).
- **Designa för prestanda medan du bygger**, mot en *baslinjeenhet* (Roblox): billigare än att laga i efterhand. Allt på skärmen delar samma budget per bild (Meta Quest: trianglar per bild, inte per figur).
- **Detaljnivåer och strömning:** nära = hög detalj, långt bort = låg; ladda bara det som behövs nu (Meta: asset streaming, LOD).
- **Gör den långsammaste delen snabbare** (Amdahl). Att snabba upp ett steg som tar 1 % av tiden ger ingenting.
- **Lönar det sig?** Tre veckors optimering av något som körs två timmar i månaden lönar sig inte.

## 2. Budgetar (varning / fel) och var de mäts

| område | mått | varning | fel | mäts av |
|---|---|---|---|---|
| prova en ändring i spelet | `rx dev/make.rs snabb` | 20 s | 60 s | kedjan (rad "klart på") |
| bygga om spelet efter en ändring | profil snabb | 3 s | 10 s | kedjan, steg "bygg verktygen" |
| ett motiv | element / kB / ritms | 30 / 16 kB / 1 ms | 40 / 24 kB / 1,5 ms | gen/mala.rs |
| en bild (miljön) | saker / element | 60 / 1100 | 70 / 1400 | verk mangd |
| en bild (spelet) | fysik + rita, ms | 8 ms | 16 ms (60 bilder/s) | verk tid |
| spelsidan | kB (packad wasm + sida) | 2,5 MB | 4 MB | gen/spelare.rs |
| repo (.git) | MB | 200 MB | 1 GB | du -sh .git |
| ut/ (genererat) | MB | 500 MB | 2 GB | du -sh ut |
| byggkataloger | GB | 3 GB | 6 GB | du -sh target spel/target ~/.rx |
| allt tillsammans | MB | 1,8 GB | 3 GB | dev/stada.rs (städar själv i kedjan över varningen) |

Baslinjeenhet för spelet: en vanlig bärbar dator i Chrome, en kärna. Mätningarna här görs på 2 kärnor.

## 3. Om det här, gör det här

**Byggtid**
- *Om ett steg är oförändrat* → kör det inte (kedjan jämför indatas innehållshash; ingen ändring = 0 s).
- *Om bara ett tal, en färg, ett frö eller en mängd ändras* → kompilera inte. Värdet ska vara en **parameter till ett färdigbyggt verktyg** (`verk …`, `serieverk …`), och rx-skript kedjar anropen. Kompilera bara när beteendet ändras (se 4).
- *Om man kompilerar för att pröva* → profil `snabb` (ingen länktidsoptimering): 1 s i stället för 13 s, samma körfart. `release`/`wasm` bara för leverans.
- *Om ett prov kör spelets fysik* → läsfart ×2, kapitlen delade på kärnorna, ingen bild byggd. Hela Markus: 12,5 s.
- *Om hela Bibeln ska provas* → textnivån (regi, talare, platser, mängder, motiv) körs alltid, för allt; fysiken körs bara för ändrade kapitel plus ett roterande urval, och hela boken på natten eller före en tagg.
- *Om ett steg växer över sin budget två körningar i rad* → mät det (`verk tid`, tid per steg i kedjan) innan något ändras.

**Datamängd**
- *Om något upprepas* → `<symbol>` en gång + `<use>` (som Photoshops smarta objekt).
- *Om något kan räknas fram* → spara receptet (frö + parametrar), inte resultatet (37 motiv: 151 kB SVG ur några hundra byte recept).
- *Om ut/ eller target/ går över varningen* → rensa: gamla renderingar, oanvända profiler (`spel/target/debug` 443 MB används inte av kedjan).
- *Städa:* `rx dev/stada.rs` (sista steget i kedjan) rapporterar storlekarna; `rx dev/stada.rs rensa` tar bort debug-byggen, spelets release-bygge och rx-cachen över 1 GB. Spelets prov och tester körs med `--profile snabb`, aldrig `cargo test` utan profil (det skapar ett debug-bygge på ~450 MB). 5 dec: 3,8 GB → 1,2 GB.
- *Om totalen går över 1,8 GB* → kedjans sista steg (`rx dev/stada.rs auto`) städar själv: debug-byggen, gamla dubbletter i deps/, och ut/bibeln/ när ut/Bibeln-serie.zip är nyare (samma serie två gånger: 344 MB + 52 MB). 5 dec: 2,1 → 1,75 GB. Resten (~1,6 GB) är cachar kedjan använder; största undvikbara posten är std för wasm byggd två gånger (kärnan opt-level z, spelet s: ~300 MB).
- *Om en genererad fil är stor och kan återskapas* → in i .gitignore, inte i repot.
- *Om hela Bibeln renderas* → per kapitel, på begäran, inte allt på en gång; det som lämnas är zip:en.

**Ett segt spel**
- *Om en bild går över budgeten* → först färre saker långt bort (detaljnivå), sedan enklare motiv, sist färre saker nära.
- *Om något ritas många gånger* → slå ihop samma färg till ett element; undvik stora halvgenomskinliga lager (40 stora lager: 111 ms, 40 små: 1,5 ms).
- *Om något i bakgrunden rör sig* → förankra det i världen, låt projektionen ge farten (aldrig en egen parallaxfaktor).
- *Om sidan blir stor* → ladda bok/kapitel för sig (strömning), inte hela Bibeln i en sida.

**När man ska titta efter (förutseende utan att överdriva)**
- Efter varje fas: kedjans tider per steg, storlekarna i tabellen ovan. En rad i FRAMSTEG.md.
- Innan något skalas upp ×10 (en bok → hela NT, ett motiv → tusen): räkna på det först (t.ex. Markus = 678 av 31 102 verser: allt som tar 12 s för Markus tar 9 min för Bibeln).
- Annars inte. Ingen optimering utan en mätning som visar ett problem.

### WebGL-regeln (2026-12-14, grundorsaken till hacken när man går)
- Spelet skriver bilden som SVG-text och WebGL känner igen en del på texten **utan transform** (+ skalans steg). En del som har skärmens läge i själva formen (`cx="965"`, `d="M965 …"`) eller är två element utan egen transform byggs därför om – läses, styckas, laddas upp – varje gång den skrivs på ett nytt ställe. Husen skrevs så (skugga + hus i en del): 80 % av allt som laddades upp när man gick, 575 kB per hus.
- Regel: allt som står still i världen och ritas i WebGL-läget skrivs **ett element per del** (`DEL` emellan), ritat kring (0, 0), med läget i `transform` (`translate(…) scale(…)`). Mät med `NYALOGG=1 KULL=N ./target/snabb/webgl_prov 2>nya.txt`: varje ny del en rad; samma form många gånger = fel.
- Tunga motiv (KLAD) förvärms när banan laddas (`bild::forvarm`, `<!--v-->`) och ligger kvar hela banan.
- **Ingen indexbuffert** (2026-12-14, användarens L-logg på Mac): varje bild med en uppladdning – hur liten den än var, 1 del eller 4 kB – tog en hel skärmuppdatering extra (13,8 ms i stället för 6,9), bilder utan uppladdning gick i 144. Orsaken (ANGLE-utvecklarna om Metal: täta uppdateringar av indexbuffertar läses tillbaka för indexkontrollen): vi kopierade nya delar in i en gemensam indexbuffert. Nu är delarna triangellistor och ritas med `multiDrawArraysWEBGL` – ingen indexbuffert att kontrollera. Skriv aldrig till en `ELEMENT_ARRAY_BUFFER` medan spelet går.
- **Men** (2026-12-15, hans nästa logg): utan index gick uppladdningarna igenom utan att kosta en bild, men varje triangelhörn räknas då för sig (~3× hörn per bild), och scenen i den loggen var tyngre (2 000–3 400 ritanrop, zoomat?) – går inte att skilja åt. Därför tre ritlägen i sidan, tangenten **I**: 0 index kopierat (som förut), 1 utan index, 2 index skrivet direkt från processorn. L-loggen har ritläget per bild och median per läge. Avgörs med hans mätning på samma plats och zoom; det bästa läget blir standard, de andra tas bort.

## 4. Arbetsflödet: färdiga verktyg + rx-kedjor

Tanken: Rust-program som byggs **en gång** och är tillräckligt dynamiska för att styras med argument; rx-skript kedjar dem som skalkommandon (men i Rust, med kontroller och ångra).

- **Verktygen:** `verk` (spelet: scen, led, takt, spara, tid, mangd, mala …) och `serieverk` (serien). Nya behov blir nya underkommandon eller nya parametrar, inte nya engångsprogram.
- **Parametrar i stället för konstanter** när något ska provas: färger, frön, budgetar, täthet, lövstorlek, läsfart. Standardvärdet ligger i design/*.rs (fröet); argumentet skriver över det för en körning.
- **Kedjor:** ett rx-skript anropar verktygen många gånger (t.ex. 40 frön per motiv), samlar resultaten och väljer. Ingenting kompileras mellan anropen.
- **När kompilera:** ny logik, nytt beteende, ny sorts motiv. Då med `snabb`, och provet direkt efter.
- **Första exemplet (gjort):** penselns reglage (lövstorlek, budget, gräs, ojämnhet) är parametrar: `verk mala oliv fro=0..6 lov=1.3 budget=0.7` → kontaktark på 4,5 ms. Kedjan `rx spel/dev/svep.rs alla lov=1.2` kör verktyget för alla 8 sorter × 12 frön: 96 motiv på 34 ms, inget kompileras. Kedjan i stort: `rx dev/make.rs snabb` efter en ändring i spelet = 18 s (förut ~6 min), oförändrat = 0 s.
- **Om ett verktyg inte är dynamiskt nog** för det som provas → lägg till parametern (en gång), inte en kopia av koden.

- *Om ett steg bara gäller en bok eller den gamla serien* → det hör inte hemma i den snabba kedjan: referenser för alla böcker (`spel/dev/referenser.rs`, under 1 s), fysik för hela böcker i rotationen (hela kedjan), seriens verktyg och storleksmätningen bara i hela kedjan. 5 dec: snabba kedjan efter en kodändring 48 → 9 s, utan ändring 13 → 0 s.

## 5. Läget nu (5 december 2026) – kända problem, inte lösta

| problem | storlek | åtgärd när den behövs |
|---|---|---|
| fysiken 0,8 ms/bild (rapier) | dominerar alla prov | bra nog för spelet (16 ms budget); för prov: urval + kärnor |
| hela Bibeln som fysikprov | ~9 min (45 × Markus) | textnivån alltid, fysik i urval (se 3) |
| kärnans `cargo test --release` 22 s, CLI 20 s (LTO "thin", 4 codegen-enheter) | körs bara när kärnan ändras | profil snabb även för kärnan om den börjar ändras ofta |
| `gen bibelscen` 11,8 s | körs när kärnan/bibeln ändras | mät om den börjar köras ofta |
| spelsidan: wasm 4,4 MB (1,45 MB packat), sida 1,9 MB | under felgränsen, nära varningen | strömning per bok innan fler böcker |
| allt 1,75 GB (byggen 1,3 + rx 0,33 + ut 0,12) | under varningen sedan städningen i kedjan | std för wasm byggs två gånger (~300 MB): samma opt-level eller gemensam target-katalog om det behövs |
| ~~varje motiv i full detalj långt bort~~ | löst: tre nivåer (nära/mellan/fjärran), synavstånd per sort, inget under 8 px | – |
| penselns symboler i sidan: 445 kB (61 motiv × 3 nivåer) | under ritbudgeten, men växer med varje ny sort | måla en nivå först när den behövs (vid första användning), eller färre varianter per nivå |

## Källor
- Knuth, *Structured Programming with go to Statements* (1974); Facebook, *The Mature Optimization Handbook*
- MDN, *Performance budgets*; web.dev, *Performance budgets 101*, *Your first performance budget*, *How to stay fast*
- Roblox, *Design for performance*; Unreal Engine, *Guidelines for optimizing rendering for real-time*; Meta, *Art and performance*, *Asset streaming in open world games*
- Egna mätningar: gen/ritkostnad.rs, gen/mala.rs, verk tid, verk mangd, dev/make.rs
