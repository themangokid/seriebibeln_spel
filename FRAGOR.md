# Arbete utan AI: vad du kan göra, och 350 frågor

Skrivet 2026-12-05. När tokens är slut kan du göra allt här utan AI. Nästa session läser jag den här filen
först och bygger vidare på dina svar.

**Hur du svarar:** skriv efter `Svar:` på samma rad. Korta svar räcker:
- **J** = ja
- **N** = nej
- **?** = vet inte
- **DV** = du väljer, jag litar på dig
- **S** = hoppa över, inte viktigt
- en siffra eller ett ord, eller en mening när du vill förklara

Du kan svara i vilken ordning du vill, och obesvarade frågor är helt okej.
Redigera direkt på GitHub (pennan på filen) eller i valfri textredigerare. Skriv aldrig om Bibelns text här; hänvisa med bok och vers.

---

## Del 1 · Vad du kan göra utan AI (bäst först)

1. **Svara på frågorna nedan.** Det är det som sparar mest tid för mig. Varje svar tar bort en gissning, och en
   gissning kostar ofta en hel omgång att göra om. Börja med Del 3A och 3D (prioriteringar och Apostlagärningarna).
2. **Granska bilder och skriv fel i en lista** (`GRANSKNING.md`, egen fil). Ett fel per rad:
   `ACT 12:7 | fel person i bild | Herodes ska inte vara där`. Använd de här kategorierna:
   fel person i bild · fel talare · fel plats · fel tid på dygnet · fel pose · fel föremål · ful bild · bra bild (spara).
   Bilderna ligger i `spel/ut/scen/` och `spel/ut/ritbord.png` på GitHub.
3. **Samla förebilder** (inspiration, inte kopior) i mappen `forlagor/` på GitHub, en undermapp per sak:
   `forlagor/kruka/`, `forlagor/fangelse/`. Ta bilder från museer, arkeologi, egna foton och egna skisser.
   Skriv källan i filnamnet (`kruka_israelmuseum.jpg`). Nyttigast är foton av riktiga antika föremål och
   rekonstruktioner av hus, gator, skepp och tempel.
4. **Skissa på papper och fotografera.** En snabb blyertsskiss av hur en scen ska se ut, alltså vem som står var och
   vad som syns, är guld värd för nyckelscenerna: himmelsfärden, pingsten, Damaskusvägen och skeppsbrottet.
   Lägg dem i `forlagor/scener/`.
5. **Spela inte in röstmeddelanden** som jag ska tolka sen. Skriv hellre korta svar här; det går snabbare för oss båda.
6. **Prioritera ritkön.** Öppna `spel/ut/ritko/ACT.md` och sätt en etta framför de tio saker du vill se först.
7. **Läs en bok med "regissörsögon"**, till exempel 1 Mosebok. Skriv per kapitel: plats, tid på dygnet, vilka som är där,
   och den viktigaste bilden. Det blir ett facit för regin. Mall:
   `GEN 22 | berg i Moria | morgon→dag | Abraham, Isak, två tjänare, åsna | Isak på altaret, kniven, väduren i snåret`.
8. **Skriv hur människor beskriver scener.** Du bad om att texten ska bli mer mänsklig. Skriv tio korta
   scenbeskrivningar som du själv skulle säga dem ("Petrus sover tungt mellan två vakter, kedjorna rasslar"). Det blir
   tonen jag lär mig av.
9. **Testa spelet på telefon och dator** om du kan öppna `spel/ut/spelet.html`. Skriv vad som är segt, oklart eller fint.
10. **Bestäm det som bara du kan bestämma:** stilen, målgruppen, vad som får visas och vad som är viktigast. Det är de flesta frågorna nedan.

**Kräver dator med Rust, frivilligt:**
- Klona repot. I mappen `spel/`: `cargo build --profile snabb --bins` och sedan
  `target/snabb/verk scen ACT 12:4-12:9 300`. Bilderna hamnar som SVG i `/tmp/scen-*.svg`.
- Det kräver också bibelmappen (`../bibel`) bredvid repot. Har du den inte, hoppa över detta.

---

## Del 2 · Så använder jag svaren

Nästa session läser jag den här filen först och skriver beslut som gäller länge in i `CLAUDE.md`. Frågor som rör
en bok eller ett kapitel blir rättelser i regin och ritkön. Allt du svarat på frågar jag aldrig igen.

---

## Del 3 · Frågorna

### 3A · Mål och prioriteringar (F001–F025)

- **F001** Vem är huvudpubliken: barn, tonåringar, vuxna eller alla? Svar:
- **F002** Om barn: från vilken ålder? Svar:
- **F003** Ska spelet fungera på mobil först, dator först eller båda lika? Svar:
- **F004** Vad är viktigast just nu: (a) en bok helt klar och fin, (b) alla böcker grovt, (c) något däremellan? Svar:
- **F005** Om (a): vilken bok ska bli helt klar först? Apostlagärningarna, 1 Mosebok eller Markus? Svar:
- **F006** Vad betyder "klar" för en bok för dig? Rätt talare, rätt plats, fina bilder, spelbar, film? Ranka. Svar:
- **F007** Hur viktigt är det att man kan *spela* jämfört med att *titta* (film) (1–10)? Svar:
- **F008** Ska serien (skärmbilder) ges ut som bok eller PDF, eller bara finnas i spelet? Svar:
- **F009** Finns ett datum eller en händelse som något ska vara klart till? Svar:
- **F010** Är det okej att en bok är "bara text" (poesi, brev) en lång tid framåt? Svar:
- **F011** Ska breven (Romarbrevet m.fl.) visas som Paulus som skriver eller läser upp, eller bara som text? Svar:
- **F012** Ska Psaltaren få bilder per psalm, en stämning (natur, ljus) eller bara text? Svar:
- **F013** Ska profeterna (Jesaja m.fl.) ha bilder av synerna eller bara profeten som talar? Svar:
- **F014** Uppenbarelseboken: synerna som bilder (utan Gud i bild) eller mest text? Svar:
- **F015** Vilken bibelöversättning är det, och har du rätt att använda den i ett publicerat spel? Svar:
- **F016** Ska spelet vara gratis, betalt eller för en församling, skola eller familj? Svar:
- **F017** Ska det finnas ljud (röster, musik, ljudeffekter)? Svar:
- **F018** Om röster: syntetiska röster okej, eller bara riktiga inläsare? Svar:
- **F019** Ska spelet finnas på andra språk än svenska senare? Svar:
- **F020** Hur mycket tid per vecka kan du lägga på granskning? Svar:
- **F021** Vill du granska varje kapitel, eller räcker stickprov (ett av fem)? Svar:
- **F022** Vem mer får se och tycka till (familj, församling, testare)? Svar:
- **F023** Vad stör dig mest i nuvarande bilder? Välj en sak. Svar:
- **F024** Vad gillar du mest i nuvarande bilder? Välj en sak. Svar:
- **F025** Ska jag hellre göra färre saker riktigt fint, eller fler saker okej (1 = färre fint, 10 = fler okej)? Svar:

### 3B · Spelet: spelbarhet och kontroller (F026–F055)

- **F026** Vad ska spelaren göra i en scen förutom att gå (prata, plocka upp, följa med, välja)? Svar:
- **F027** Ska det finnas uppdrag ("hämta vatten åt Rebecka")? Svar:
- **F028** Får uppdrag hittas på om de inte står i texten, eller bara sådant texten säger? Svar:
- **F029** Ska spelaren kunna välja vilken person hen spelar i varje scen (utom Jesus)? Svar:
- **F030** Ska spelaren kunna spela som en anonym person i folkmassan? Svar:
- **F031** Ska spelaren kunna spela som "onda" personer (Herodes, Saulus före omvändelsen)? Svar:
- **F032** Ska spelaren kunna spela som en ängel? Svar:
- **F033** Ska spelaren kunna spela som ett djur (åsnan, Bileams åsna)? Svar:
- **F034** Tangentbord: piltangenter eller WASD? Svar:
- **F035** Mobil: virtuell joystick eller tryck där man vill gå? Svar:
- **F036** Ska texten rulla fram av sig själv eller med ett tryck? Svar:
- **F037** Lästempo: hur många sekunder per pratbubbla som standard? Svar:
- **F038** Ska man kunna hoppa till valfri vers direkt? Svar:
- **F039** Ska det finnas en karta över platserna i boken? Svar:
- **F040** Ska det finnas en lista över personer ("vem är vem")? Svar:
- **F041** Ska man kunna spara var man är? Svar:
- **F042** Ska det finnas poäng, samlade föremål eller märken? Svar:
- **F043** Om ja på F042: vad samlar man (verser, föremål, platser)? Svar:
- **F044** Ska spelet fråga om texten efter ett kapitel (frågesport)? Svar:
- **F045** Fysiken (saker som faller och rullar): rolig och viktig, eller bara störande (1–10)? Svar:
- **F046** Ska figurerna kunna knuffa saker? Svar:
- **F047** Ska kameran följa spelaren eller den som talar? Svar:
- **F048** Ska man kunna zooma? Svar:
- **F049** Ska namnpilar alltid synas eller bara när man håller över personen? Svar:
- **F050** Ska namnpilarna ha färg efter person, eller samma färg för alla? Svar:
- **F051** Hur stor ska texten vara på mobil, liten, mellan eller stor? Svar:
- **F052** Ska det finnas ett "lugnt läge" för små barn (ingen våldsvariant alls, inga hotfulla miljöer)? Svar:
- **F053** Ska mildare variant av våld vara förvald, eller den som texten säger? Svar:
- **F054** Ska spelet fungera utan internet? Svar:
- **F055** Får spelet vara en stor fil (>20 MB) om det blir finare? Svar:

### 3C · Regi och text (F056–F085)

- **F056** När texten säger "de" och det är oklart vilka: hellre fler i bild eller färre? Svar:
- **F057** Ska personer som bara *nämns* (Herodes som "tänkte") ses i en liten "tankebubbla"-ruta, eller inte alls? Svar:
- **F058** Ska den som talar alltid vändas mot den hen talar till? Svar:
- **F059** Ska folkmassor vara stora (många figurer) eller små och tydliga? Svar:
- **F060** Max antal figurer i en bild (ungefär)? Svar:
- **F061** Ska det finnas statister (folk som går förbi) i städer? Svar:
- **F062** Får statister göra saker (bära korgar, laga mat)? Svar:
- **F063** När någon ber: knäböja, stå med upplyfta händer eller böja huvudet? Svar:
- **F064** När någon dör i texten: falla ner, ligga stilla eller tona bort (mild variant)? Svar:
- **F065** Om plats är oklar: svart bild med berättartext (som nu) eller senaste plats? Svar:
- **F066** Ska tid på dygnet alltid visas (ljus, himmel) även när texten inte säger det? Svar:
- **F067** När texten säger "på natten": helt mörkt med facklor, eller blå natt där man ser bra? Svar:
- **F068** Ska väder visas när texten nämner det (storm, regn)? Svar:
- **F069** Talar Paulus i långa tal (Apg 13, 17, 22, 26): ska bilden växla mellan lyssnarna, eller ligga still? Svar:
- **F070** Ska långa tal delas i fler bilder, eller en bild med rullande text? Svar:
- **F071** När texten citerar Gamla testamentet i ett tal: visa en liten bild av den gamla händelsen? Svar:
- **F072** Ska återblickar (Stefanus tal i Apg 7 om Abraham och Mose) visas som bilder? Svar:
- **F073** Om ja på F072: i annan färgton (sepia) så man förstår att det är en återblick? Svar:
- **F074** Ska "vi"-avsnitten i Apostlagärningarna (Lukas är med) visa Lukas som figur? Svar:
- **F075** Hur ska Lukas se ut? Svar:
- **F076** Ska drömmar och syner visas i en molnram, i hela bilden eller bara som text? Svar:
- **F077** När en ängel talar: syns ängeln, eller bara ljus och röst? Svar:
- **F078** "Herrens ängel" i GT (som ibland tolkas som Gud): ljus utan gestalt, eller ängel? Svar:
- **F079** Djävulen/Satan: gestalt, skugga eller bara röst? Svar:
- **F080** Onda andar (besatta): visas något, eller bara personens beteende? Svar:
- **F081** Ska Jesus synas i Apostlagärningarna (himmelsfärden, Stefanus syn, Damaskus)? Hur? Svar:
- **F082** Damaskusvägen: syns Jesus, eller bara ljuset och rösten? Svar:
- **F083** Stefanus ser Jesus stå vid Guds högra sida: hur visas det utan att Gud syns? Svar:
- **F084** Pratbubblor eller textruta längst upp för berättartext (som nu)? Svar:
- **F085** Ska versnumren synas i texten? Svar:

### 3D · Apostlagärningarna, kapitel för kapitel (F086–F175)

Svara med det som är viktigast att få rätt i bilden. "DV" om du litar på texten.

- **F086** Kap 1: var står lärjungarna vid himmelsfärden, på Olivbergets topp eller sluttning med Jerusalem i bakgrunden? Svar:
- **F087** Kap 1: hur ska molnet som tar Jesus se ut (vitt moln, ljus, båda)? Svar:
- **F088** Kap 1: de två männen i vita kläder: änglar med vingar eller utan? Svar:
- **F089** Kap 1: lottkastningen (Mattias): vad för slags lotter (stenar, stickor)? Svar:
- **F090** Kap 2: pingsten, inne i ett hus eller ute? Hur stort rum? Svar:
- **F091** Kap 2: tungor av eld: små lågor över varje huvud, eller ett eldsken? Svar:
- **F092** Kap 2: vinddraget: synligt (virvlar, tyg som fladdrar) eller bara ljud/text? Svar:
- **F093** Kap 2: Petrus tal: på en trappa, ett tak, en gata eller vid templet? Svar:
- **F094** Kap 2: de 3000 som döps: visas dopet (vatten), eller bara folkmassan? Svar:
- **F095** Kap 3: Sköna porten. Har du en förebild i tankarna (bronsport, stor tempelport)? Svar:
- **F096** Kap 3: den lame mannen: sittande på en matta vid porten? Svar:
- **F097** Kap 3: när han hoppar upp, ett glatt hopp (animation)? Svar:
- **F098** Kap 4: rådet (Stora rådet), sittande i halvcirkel? Svar:
- **F099** Kap 4: hur ska översteprästen se ut (Hannas, Kaifas)? Svar:
- **F100** Kap 4: huset som skakar när de ber. Visa skakning? Svar:
- **F101** Kap 5: Ananias och Safira dör. Mild variant: hur (de sjunker ihop, bärs ut utan detaljer)? Svar:
- **F102** Kap 5: ängeln öppnar fängelset om natten. Samma fängelse som kap 12 eller ett annat? Svar:
- **F103** Kap 5: Gamaliel, ung eller gammal, hur ser han ut? Svar:
- **F104** Kap 5: apostlarna piskas. Visas det, eller bara efteråt? Svar:
- **F105** Kap 6: de sju diakonerna, olika utseenden (grekiskt judiska)? Svar:
- **F106** Kap 6: Stefanus ansikte "som en ängels". Visa ett ljus på ansiktet? Svar:
- **F107** Kap 7: Stefanus långa tal. Återblicksbilder (Abraham, Josef, Mose), eller bara Stefanus och rådet? Svar:
- **F108** Kap 7: stening av Stefanus. Mild variant: hur? Svar:
- **F109** Kap 7: Saulus vaktar kläderna. Ska Saulus redan vara tydligt utmärkt med namnpil här? Svar:
- **F110** Kap 8: Filippus i Samaria. Hur ska Samaria skilja sig från Jerusalem? Svar:
- **F111** Kap 8: Simon trollkarlen: utklädd, med föremål? Svar:
- **F112** Kap 8: etiopiern i vagnen. Vilken sorts vagn (täckt, öppen, hästar eller oxar)? Svar:
- **F113** Kap 8: etiopiern, mörk hud, rik klädsel, med skriftrulle. Något mer? Svar:
- **F114** Kap 8: dopet i vatten vid vägen. Liten bäck eller damm? Svar:
- **F115** Kap 8: Filippus "rycks bort". Försvinner i ljus eller bara borta i nästa bild? Svar:
- **F116** Kap 9: Damaskusvägen. Saulus till fots eller på häst (texten säger inte häst)? Svar:
- **F117** Kap 9: ljuset från himlen: en stråle, eller hela bilden vit? Svar:
- **F118** Kap 9: Saulus blind i tre dagar. Visa med slutna ögon, bindel eller mörk bild? Svar:
- **F119** Kap 9: Ananias i Damaskus. Hur ser han ut? Svar:
- **F120** Kap 9: Saulus firas ner i en korg över muren. Natt? Hur hög mur? Svar:
- **F121** Kap 9: Tabita uppväcks. Övre rum, änkor som visar kläder. Viktigt med kläderna? Svar:
- **F122** Kap 10: Kornelius, romersk officer. Hjälm eller barhuvad hemma? Svar:
- **F123** Kap 10: Petrus syn på taket med duken och djuren. Vilka djur ska synas? Svar:
- **F124** Kap 10: taket i Joppe, platt tak med räcke och utsikt mot havet? Svar:
- **F125** Kap 10: den helige Ande faller över hedningarna. Visa något (ljus, eld) eller bara deras glädje? Svar:
- **F126** Kap 11: Antiokia. Grekisk-romersk stad med marmor, eller som Jerusalem? Svar:
- **F127** Kap 11: Agabus profeterar om hungersnöd. Något särskilt? Svar:
- **F128** Kap 12: Jakob dödas med svärd. Mild variant (bara att han förs bort)? Svar:
- **F129** Kap 12: Petrus i fängelset sover mellan två soldater med kedjor. Liggande på golv eller bänk? Svar:
- **F130** Kap 12: ljusskenet i fängelset, kring ängeln eller hela rummet? Svar:
- **F131** Kap 12: järnporten som öppnar sig själv, en riktig animation? Svar:
- **F132** Kap 12: Rhode vid porten. Ung tjänsteflicka, glad. Rätt? Svar:
- **F133** Kap 12: Herodes död (maskar). Mild variant: hur? Svar:
- **F134** Kap 13: Barnabas och Saulus sänds ut. Handpåläggning i Antiokia, viktig bild? Svar:
- **F135** Kap 13: Cypern, Salamis och Pafos. Strand, hamn, ståthållarens palats? Svar:
- **F136** Kap 13: Elymas blir blind. Hur visas det? Svar:
- **F137** Kap 13: Paulus tal i synagogan i Antiokia i Pisidien. Hur ska synagogan se ut? Svar:
- **F138** Kap 14: Lystra. Folket kallar dem Zeus och Hermes. Visa ett tempel och en präst med oxar och kransar? Svar:
- **F139** Kap 14: Paulus stenas och släpas ut. Mild variant? Svar:
- **F140** Kap 15: mötet i Jerusalem. Som ett råd, eller i ett hus? Svar:
- **F141** Kap 15: brevet som skickas. Ska brevet synas som föremål i flera bilder? Svar:
- **F142** Kap 16: Paulus syn av mannen från Makedonien. Som dröm i molnram? Svar:
- **F143** Kap 16: Lydia vid floden i Filippi med purpurtyg. Viktigt att purpurn syns? Svar:
- **F144** Kap 16: slavflickan med spådomsande. Hur visas hon? Svar:
- **F145** Kap 16: Paulus och Silas slås med spö. Mild variant? Svar:
- **F146** Kap 16: fängelset i Filippi med stocken och jordbävningen vid midnatt. Ska väggarna rämna? Svar:
- **F147** Kap 16: fångvaktaren med svärdet. Mild variant? Svar:
- **F148** Kap 17: Tessalonike, Jasons hus. Något särskilt? Svar:
- **F149** Kap 17: Berea. Folk som forskar i skrifterna, med rullar? Svar:
- **F150** Kap 17: Aten. Akropolis i bakgrunden? Avgudabilder överallt? Svar:
- **F151** Kap 17: Areopagen. En klippa, eller ett rådsrum? Svar:
- **F152** Kap 17: altaret "åt en okänd gud". Ska inskriften vara läsbar (svenska eller grekiska)? Svar:
- **F153** Kap 18: Korint. Paulus syr tält hos Akvila och Priskilla. Visa verkstaden? Svar:
- **F154** Kap 18: Gallio vid domarsätet. Romersk ämbetsstol (den jag ritat)? Svar:
- **F155** Kap 19: Efesos. Dianatemplet, enormt? Teatern? Svar:
- **F156** Kap 19: trolldomsböckerna bränns. Stor brasa med rullar? Svar:
- **F157** Kap 19: Demetrius silversmed och upploppet på teatern. Hur många människor? Svar:
- **F158** Kap 19: Skevas söner som flyr nakna och sårade. Mild variant? Svar:
- **F159** Kap 20: Eutychus somnar i fönstret och faller. Övre sal, många lampor. Mild variant för fallet? Svar:
- **F160** Kap 20: avskedet i Miletos, de gråter och kysser Paulus. Strand, skepp i bakgrunden? Svar:
- **F161** Kap 21: Agabus binder sig med Paulus bälte. Viktig bild? Svar:
- **F162** Kap 21: upploppet i templet. Paulus bärs av soldater uppför trappan till borgen. Antonia-borgen? Svar:
- **F163** Kap 22: Paulus talar från trappan på hebreiska. Hur visas att det är hebreiska? Svar:
- **F164** Kap 23: komplotten med 40 män. Visa dem, eller bara att det berättas? Svar:
- **F165** Kap 23: nattmarschen till Cesarea med 470 soldater och hästar. Stor bild eller några få? Svar:
- **F166** Kap 24: Felix och Drusilla. Hur ser de ut? Svar:
- **F167** Kap 25: Festus. Hur ser han ut? Svar:
- **F168** Kap 26: Agrippa och Bernike med pompa. Hur mycket prakt? Svar:
- **F169** Kap 27: skeppet till Rom. Ska det vara ett stort spannmålsskepp (276 personer)? Svar:
- **F170** Kap 27: stormen i 14 dagar. Hur mörk och hotfull får den vara (barnpublik)? Svar:
- **F171** Kap 27: de kastar last och redskap överbord. Visa? Svar:
- **F172** Kap 27: skeppsbrottet vid Malta. Folk som simmar och håller sig i plankor. Mild nog? Svar:
- **F173** Kap 28: ormen på Malta som hugger Paulus och han skakar av den i elden. Viktig bild? Svar:
- **F174** Kap 28: Rom. Paulus i ett hyrt hus med en soldat som vaktar honom. Kedja? Svar:
- **F175** Kap 28: ska Rom visas med Colosseum (som inte fanns än), eller bara det som fanns då? Svar:

### 3E · Moseböckerna, förberedelse (F176–F210)

- **F176** Skapelsen: rymdbilder (som nu), eller symboliska bilder per dag? Svar:
- **F177** Adam och Eva: hur klädda före fallet (löv, ljus, bakom buskar)? Svar:
- **F178** Ormen i Eden: vanlig orm, eller med ben (före förbannelsen)? Svar:
- **F179** Kerubens flammande svärd vid Edens port: hur? Svar:
- **F180** Kain och Abel: mild variant av mordet? Svar:
- **F181** Noas ark: hur stor i bild, och realistisk låda eller båtform? Svar:
- **F182** Djuren i arken: hur många arter syns? Svar:
- **F183** Floden: hur hotfull? Ska människor som drunknar synas (mild variant)? Svar:
- **F184** Babels torn: zikkurat (trappstegstorn) eller runt torn? Svar:
- **F185** Abraham: hur gammal ser han ut när han kallas (75 år)? Svar:
- **F186** Sara: utseende? Svar:
- **F187** Abrahams tält och läger: stort med tjänare och boskap? Svar:
- **F188** De tre besökarna vid Mamre (kap 18): änglar, män, eller ljus? Svar:
- **F189** Sodom: förstörelsen och Lots hustru som saltstod. Hur? Svar:
- **F190** Isaks offer (kap 22): hur nära ska kniven visas? Mild variant? Svar:
- **F191** Jakobs stege: trappa eller stege? Änglar med eller utan vingar? Svar:
- **F192** Jakob brottas med Gud/en man vid Jabbok: hur, eftersom Gud inte får synas? Svar:
- **F193** Josefs dräkt: mångfärgad eller långärmad (olika översättningar)? Svar:
- **F194** Egypten: pyramider i bakgrunden? Svar:
- **F195** Farao: egyptisk huvudbonad, smink? Svar:
- **F196** Josef i Egypten: egyptisk klädsel efter upphöjelsen? Svar:
- **F197** Brinnande busken: hur stor, vilken buske? Svar:
- **F198** Plågorna: alla tio som egna bilder? Svar:
- **F199** Förstföddas död: bara att det blir natt och klagan (mild)? Svar:
- **F200** Röda havet: väggar av vatten, hur höga? Svar:
- **F201** Molnstoden och eldstoden: hur? Svar:
- **F202** Sinai: åska, rök, berget som skälver. Hur mycket? Svar:
- **F203** Lagtavlorna: rundade överkanter (konstnärstradition) eller rektanglar? Svar:
- **F204** Guldkalven: liten statyett eller stor? Svar:
- **F205** Tabernaklet: detaljerat enligt texten (Exodus 25–40)? Det är stort arbete. Prioritet (1–10)? Svar:
- **F206** Förbundsarken med keruber: hur ska keruberna se ut? Svar:
- **F207** Översteprästens dräkt (Aron): detaljerat? Svar:
- **F208** 3 Mosebok (mest lagar): bilder eller text? Svar:
- **F209** 4 Mosebok: kopparormen, Bileams åsna. Andra viktiga bilder? Svar:
- **F210** 5 Mosebok (mest tal): Mose som talar, eller återblicksbilder? Svar:

### 3F · Föremål och ritstil (F211–F255)

- **F211** Stilen just nu (platta färger, svart kontur, enkel skugga): behåll, eller mer målerisk? Svar:
- **F212** Tjocklek på konturerna: tunnare, samma eller tjockare? Svar:
- **F213** Färgerna: jordiga och dämpade (som nu) eller klarare? Svar:
- **F214** Ska skuggor vara mjuka (övergångar) eller hårda (två toner)? Svar:
- **F215** Ska föremål ha slitage (repor, fläckar), eller vara rena? Svar:
- **F216** Vilka 10 föremål är viktigast i hela Bibeln enligt dig? Svar:
- **F217** Krukor: hur många olika behövs (5, 20, 50)? Svar:
- **F218** Krukor: ska de vara dekorerade (mönster) eller enkla? Svar:
- **F219** Träd: vilka sorter är viktigast (oliv, fikon, palm, ceder, akacia, ek, terebint)? Ranka. Svar:
- **F220** Hus: hur många husvarianter behövs per stad? Svar:
- **F221** Hus: platta tak med räcke? Trappa upp till taket utanpå? Svar:
- **F222** Städer: stadsmur runt alla städer, eller bara de stora? Svar:
- **F223** Marknadsstånd: vilka varor (frukt, tyg, krukor, fisk, kryddor, djur)? Svar:
- **F224** Brunnen: rund stenkant med hink och rep, eller trappor ner till en källa? Svar:
- **F225** Oljelampor: tända alltid inne, eller bara på natten? Svar:
- **F226** Skriftrullor: stora (synagogan) och små (brev). Behövs mer? Svar:
- **F227** Mynt: ska man kunna se skillnad på denar, drakma och skärv? Svar:
- **F228** Vapen: romerska svärd, spjut, sköldar. Hur detaljerat? Svar:
- **F229** Romerska soldater: röd tunika och hjälm med kam (som nu)? Svar:
- **F230** Romerska officerare (centurion): kappa och plym? Svar:
- **F231** Tempelvakter: annan klädsel än romerska soldater? Svar:
- **F232** Skepp: hur många sorters (fiskebåt, handelsskepp, krigsskepp)? Svar:
- **F233** Djur: vilka 10 djur är viktigast? Svar:
- **F234** Åsnan: grå (som nu) eller brun? Svar:
- **F235** Kameler: en puckel (dromedar, Mellanöstern) eller två? Svar:
- **F236** Får och getter: ska man se skillnad tydligt (Matt 25)? Svar:
- **F237** Duvor: vita eller grå? Svar:
- **F238** Fiskar: vilken sort i Galileiska sjön (tilapia/"Petrusfisk")? Svar:
- **F239** Mat: bröd platt eller runt? Svar:
- **F240** Vin: i skinnsäckar, krukor eller bägare? Svar:
- **F241** Kläder: ska fattiga ha lappade kläder? Svar:
- **F242** Kläder: ska rika ha smycken och färgade tyger? Svar:
- **F243** Sandaler på alla, eller barfota för fattiga? Svar:
- **F244** Huvudbonader: ska alla män ha huvudduk ute? Svar:
- **F245** Kvinnor: slöja på alla, eller bara vissa? Svar:
- **F246** Barn: ska det finnas barn i folkmassor? Svar:
- **F247** Äldre: ska det finnas gamla med stav i folkmassor? Svar:
- **F248** Hudfärger: varierade i folkmassor (Medelhavet, Afrika, Persien)? Svar:
- **F249** Ska föremål kunna plockas upp och bäras av spelaren? Svar:
- **F250** Vilka föremål ska man kunna använda (lampa lyser, vatten hälls)? Svar:
- **F251** Ikonbasen (emojier i spelets stil): okej som tillfällig lösning, eller hellre tomt tills det är ritat? Svar:
- **F252** Är det okej att föremål från ikonbasen ibland är fel (snögubbe för "snö")? Svar:
- **F253** Vill du se ett ark med nya ritningar efter varje omgång, eller bara när en bok är klar? Svar:
- **F254** Hur många varianter är rimligt för en sak som syns ofta: 3, 5 eller 10? Svar:
- **F255** Får jag rita hela nyckelscener för hand även i andra böcker utan att fråga, eller fråga varje gång? Svar:

### 3G · Miljöer och städer (F256–F285)

- **F256** Jerusalem: ska templet alltid synas i bakgrunden? Svar:
- **F257** Jerusalem: Antoniaborgen, Herodes palats, Siloadammen. Vilka är viktigast? Svar:
- **F258** Templet: Herodes tempel som det såg ut (vit marmor, guld)? Svar:
- **F259** Tempelplatsen: förgårdar med skrank mot hedningarna (varningsskylten)? Svar:
- **F260** Salomos pelarhall: lång pelargång med tak? Svar:
- **F261** Galileiska sjön: fiskebyar, båtar, berg runtom. Något mer? Svar:
- **F262** Nasaret: liten by på en sluttning? Svar:
- **F263** Betlehem: by med grotta för födelsen, eller stall? Svar:
- **F264** Öknen: sand och dyner, eller sten och kala berg (Judeens öken är mest sten)? Svar:
- **F265** Jordanfloden: smal och grön, eller bred? Svar:
- **F266** Egypten: Nilen med papyrus och palmer? Svar:
- **F267** Babylon: Ishtarporten (blå)? Svar:
- **F268** Rom: forum, tempel, insulor (hyreshus)? Svar:
- **F269** Aten: Akropolis och Parthenon? Svar:
- **F270** Efesos: Dianatemplet och den stora teatern? Svar:
- **F271** Korint: Akrokorinth (berget) och hamnen? Svar:
- **F272** Cesarea: hamnen och teatern vid havet? Svar:
- **F273** Antiokia: stor stad med pelargator? Svar:
- **F274** Malta: klippkust och vik? Svar:
- **F275** Inomhus: hur mörkt får det vara (fängelse)? Svar:
- **F276** Övre salen (pingsten, nattvarden): stor och ljus, eller trång? Svar:
- **F277** Synagogan: bänkar längs väggarna och en läspulpet i mitten? Svar:
- **F278** Palats: färgglada väggmålningar (romerska fresker)? Svar:
- **F279** Himmel: alltid moln, eller ibland helt klart? Svar:
- **F280** Solnedgång och soluppgång: får de vara dramatiska? Svar:
- **F281** Ska varje stad ha en egen färgton (Jerusalem gul kalksten, Rom vit marmor)? Svar:
- **F282** Ska det finnas en "kartvy" när man reser mellan städer (Paulus resor)? Svar:
- **F283** Paulus resor: visa skeppet på havet mellan varje hamn? Svar:
- **F284** Vägar: romerska stenlagda vägar, eller grusvägar? Svar:
- **F285** Gravar: klippgravar med rullsten? Svar:

### 3H · Personer och utseende (F286–F310)

- **F286** Jesus: långt brunt hår, skägg, vit tunika, blå mantel (som nu). Behåll? Svar:
- **F287** Jesus namnpil: större och i guld? Svar:
- **F288** Petrus: gammal med grått skägg (tradition) och vit huvudduk. Behåll? Svar:
- **F289** Paulus: skallig, mörkt skägg (äldsta traditionen)? Svar:
- **F290** Johannes: ung och skägglös (tradition)? Svar:
- **F291** Jakob, Johannes bror: hur? Svar:
- **F292** Barnabas: hur? Svar:
- **F293** Silas: hur? Svar:
- **F294** Timoteus: ung, halvgrekisk? Svar:
- **F295** Maria, Jesu mor: blå slöja (tradition)? Svar:
- **F296** Maria från Magdala: hur? Svar:
- **F297** Herodes Agrippa: krona, lila (som nu)? Svar:
- **F298** Romerska ståthållare: toga? Svar:
- **F299** Fariséer: hur känner man igen dem (böneremmar, fransar)? Svar:
- **F300** Sadducéer och präster: vitt linne, huvudbonad? Svar:
- **F301** Översteprästen: full dräkt med bröstsköld, eller vardagsdräkt? Svar:
- **F302** Ska alla 12 apostlar vara olika och igenkännbara? Svar:
- **F303** Ska personer åldras genom berättelsen (Abraham, Mose, Paulus)? Svar:
- **F304** Kungar i GT (David, Salomo): krona alltid? Svar:
- **F305** David: rött hår (texten säger "rödlätt")? Svar:
- **F306** Goliat: hur stor jämfört med David? Svar:
- **F307** Simson: långt hår i flätor? Svar:
- **F308** Änglar: vingar alltid, ibland eller aldrig? Svar:
- **F309** Änglar: vit dräkt, ljus kring sig, kön? Svar:
- **F310** Keruber och serafer: enligt textens beskrivning (fyra ansikten, sex vingar), eller förenklat? Svar:

### 3I · Gud, tecken och våld (F311–F325)

- **F311** Guds röst: hur visas den (text i guld, ljus uppifrån, båda)? Svar:
- **F312** Den helige Ande som duva vid Jesu dop: okej (texten säger "som en duva")? Svar:
- **F313** Ljus från himlen: färg (vitt, guld)? Svar:
- **F314** Härligheten i templet (moln som fyller huset): hur? Svar:
- **F315** Under och tecken (sjuka som botas): ska man se en förändring (glöd, ljus)? Svar:
- **F316** Uppståndelse från döden (Tabita, Eutychus): hur visas ögonblicket? Svar:
- **F317** Blod: aldrig, bara antytt eller som texten? Svar:
- **F318** Korsfästelsen: hur detaljerad (huvudvariant och mild variant)? Svar:
- **F319** Krig i GT (Josua, Domarboken): visa strider, eller bara före och efter? Svar:
- **F320** Djuroffer: visa djuret på altaret, eller bara röken? Svar:
- **F321** Nakenhet (Adam och Eva, Noa, Skevas söner): hur hanteras det? Svar:
- **F322** Sexuella berättelser (Lot, Tamar, David och Batseba): bara text, eller antydda bilder? Svar:
- **F323** Ska spelet ha en varning före svåra kapitel? Svar:
- **F324** Ska föräldrar kunna låsa inställningen för mild variant? Svar:
- **F325** Är det något du absolut inte vill ska synas, även om texten säger det? Svar:

### 3J · Film och mänsklig text (F326–F340)

- **F326** Filmläget: ska det vara spelet som spelar sig självt, eller egna kameraåkningar? Svar:
- **F327** Ska filmen ha berättarröst? Svar:
- **F328** "Jorden" i texten → jordglob, "hösten" → höstträd: fler sådana idéer du har? Svar:
- **F329** Ska berättartexten kortas (sammanfattning) i spelet, eller alltid hela texten? Svar:
- **F330** Om kortad: får jag skriva sammanfattningar, eller bara visa hela texten? Svar:
- **F331** "Mer mänsklig text": menar du (a) pratbubblor som låter naturliga, (b) beskrivningar av scenen, (c) båda? Svar:
- **F332** Får figurerna säga saker som inte står i texten (hälsningar, "titta!")? Svar:
- **F333** Om ja: bara statister, eller även huvudpersoner? Svar:
- **F334** Ska det finnas en kort inledning per kapitel ("Paulus är i Efesos")? Svar:
- **F335** Ska det finnas bakgrundsfakta ("Visste du att…") i spelet? Svar:
- **F336** Ska kapitelbyten visa en titelbild? Svar:
- **F337** Vilken känsla ska filmen ha: lugn och läsvänlig, eller dramatisk? Svar:
- **F338** Musik: stillsam, tidstypisk (lyra, flöjt) eller ingen? Svar:
- **F339** Ska filmen kunna exporteras som video (MP4)? Svar:
- **F340** Hur lång får en film för en bok vara? Svar:

### 3K · Teknik, leverans och ikonverkstan (F341–F350)

- **F341** Var ska spelet publiceras (egen webbsida, itch.io, appbutik)? Svar:
- **F342** Har du ett domännamn? Svar:
- **F343** Ska GitHub-repot vara öppet eller privat? Svar:
- **F344** Vill du att jag gör en enkel sida där man väljer bok och kapitel? Svar:
- **F345** Ska jag fortsätta använda emojisamlingarna, eller hellre bara egna ritningar på sikt? Svar:
- **F346** game-icons (svart-vita ikoner, 3800 bibliska) i spelets stil: värt att göra? Svar:
- **F347** Är det okej att ikonerna har licenser som kräver att källan nämns (CC BY)? Svar:
- **F348** Var i spelet ska källorna (licenser, översättning) stå? Svar:
- **F349** Vill du få en kort rapport efter varje arbetspass (vad som gjordes, vad som är kvar)? Svar:
- **F350** Något du vill att jag alltid ska göra eller aldrig ska göra som inte står i CLAUDE.md? Svar:
