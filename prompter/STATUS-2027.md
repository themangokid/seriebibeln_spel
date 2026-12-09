# Bibelspelet 2027 – turlista (läget 2026-12-09)

Avstämd mot `PLAN-2027.md`, `LOGG.md`, grenarna och koden på `main` (aad01e9), inte mot minnet.
✅ klart · 🟡 delvis · ⬜ inte gjort · ➖ överspelad / behövs inte

| # | Prompt | Läge | Vad som finns | Kvar (om vi vill) |
|---|---|---|---|---|
| 1 | Buggar som stör läsningen | 🟡 | Rutan hoppar inte (scen och takt under filmen, fast höjd); kameran ramar in talarna med dödzon; tangenter fastnar inte; menyn har "Tillbaka"; sista takten säger "slut på boken" | Fräschare knappar i stället för rullistor; kontrollera Jona 4:11 i spelet |
| 2 | Prestanda 120–240 fps | ✅ | WebGL på `main`, stabila 144 i mätprovet, inga perioddippar, inget flimmer vid zoom, fps-mätare (F), instanser (poster), regn som skärmlager | ~10–20 sena bilder/s på webbläsarsidan (ej utrett) |
| 3 | Bibeldata offline | ✅ | `lib/bibeldata.sqlite`, `tools/vers.rs`, konfliktrapport; 1 296 platser, 1 246 med koordinater | BibleData (fråga först) |
| 4 | Film / spel / text, 1 189 kapitel | ⬜ | Sju spelmallar för hela Bibeln (`design/nivaer.rs`) – en grund | Själva tabellen |
| 5 | Ritprompter | ⬜ | Ritprotokollet och Ikonverkstan finns | `ritprompter/`, övningar, förlagelista i VERSALER |
| 6 | Miljöerna snyggare | 🟡 | Slumpade krukor och bröd borta; himlen och molnen i egna delar | Träd med löv, nya moln, tegel, golv och stenar, regn bara när texten säger det |
| 7 | Figurerna | 🟡 | 13 nya rörelser (ligga, sova, huka …); ingen is-glidning; skrik i regin; Jesu pil och namnpilar | Jona på rygg med lägre bubbla, titta åt håll, skor och kläder, ropbubblor, ljudord, Jesu markör som inte ser spelbar ut |
| 8 | Kontroller och kamera | ✅ | WASD, springa, hoppa (korta och långa), huka, ligga, E ta upp och släpp; höger musknapp drar kameran, vänster+höger | Vänster drag = långsam/snabb som i planen (finjustering) |
| 9 | Speldesigndokument | 🟡 | Två forskningsdokument på ej sammanslagna grenar (`dok/forskning-gubbe-kontroll`, `dok/forskning-redigerare-hus-berattelse`) | Samla till ett dokument |
| 10 | Testarena | 🟡 | Menyn Öva (gå/hoppa, klättra), stora banan, stressbanan, Mätprov, nivåredigeraren (F2) | Effektscener under GT/NT: sand, vind, partiklar |
| 11 | GitHub Actions | ⬜ | Planen finns i CLAUDE.md | Kontroll vid push |
| 12 | App med grafikkort | ➖ | WebGL i webbläsaren gav det appen skulle ge | En kort anteckning räcker |

## Turlista framåt (förslag, du väljer)

1. **Karta** (ny, din önskan 2026-12-09) – grunden för att automatiskt lägga in bibliska platser och bilder.
2. Prompt 4: tabellen film/spel/text – billig, styr allt annat.
3. Prompt 7: Jona på rygg, ropbubblor, Jesu markör.
4. Prompt 6: regn bara enligt texten, träd och moln.
5. Prompt 11: Actions-kontroll vid push.
6. Prompt 1-resten, 9, 10, 5 när det passar.
