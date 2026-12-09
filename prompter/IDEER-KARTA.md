# Idéer efter kartan (användaren 2026-12-09) – sparade, inte byggda

Det här är idéerna som kom med kartan. Kartan (M) är byggd; resten väntar tills du väljer. För varje idé står vad
som kan gå fel och hur vi undviker det.

## 1. Resa mellan städerna (nivåer mellan platserna)

*"Ta sig mellan städerna … två dagars resor … nivåer mellan de här sakerna … får inte störa bibelläsningen."*

Idén: när texten flyttar berättelsen (Jerusalem → Jeriko), kan man välja att gå sträckan som en egen nivå.
Kartan visar vägen och hur lång den är (km, dagsresor à cirka 30 km).

**Vad som kan gå fel – och skyddet**

| Risk | Varför | Skydd |
|---|---|---|
| Resan påstår något texten inte säger | Texten säger ofta bara "de gick till X"; vägen, vädret och mötena är påhittade | Resan ligger *mellan* verserna, aldrig i dem. Ingen replik, ingen bibelperson säger något under resan. Rubriken säger "Resa (inte i texten)" |
| Fel plats | Seriens plan har grova orter (hela Jona står som "Jafo"), och samma namn kan vara flera platser (två Afek, två Rama) | Kartan använder bara platser som *versen nämner* (Theographic/OpenBible), aldrig planens ort. Resor bara mellan två platser som texten själv nämner i följd, och inte om de ligger orimligt långt isär |
| Läsningen bryts | En nivå på 10 minuter mitt i ett kapitel | Resan är alltid frivillig: "Nästa" hoppar över den. Standard = av; slås på i menyn |
| Fel ordning eller tid | Texten hoppar i tid (återblickar, sammanfattningar) | Bara när två på varandra följande platsverser har samma huvudperson och texten har ett rörelseverb (gick, for, drog) – annars ingen resa |
| Dyrt att bygga per resa | Hundratals sträckor i Bibeln | Resan byggs av en generator: terrängen längs sträckan ur kartan (kust, flod, berg, öken ur platstyperna), samma bygge som platstyperna i `design/platser.rs`. Ingen handgjord nivå per sträcka |
| Påhittad geografi blandas med verklig | Du vill kunna lägga till saker som inte finns | Kartan är förlagan för *var* saker ligger; nivån får hitta på *hur* det ser ut. Kartan visar aldrig påhittade platser |

**Första steget när du vill:** en tabell (generator) över alla resor som texten beskriver: från, till, avstånd,
vers, vem. Den går att granska innan något spelbart byggs.

## 2. Stor nivå (djungel eller annan) som laddas i bitar

*"Inte ladda in hela leveln på en gång … då började det laggas."*

Konceptet: **rutor (chunks) längs vägen.** Världen delas i rutor på till exempel 40 × 40 m. Bara rutorna runt
kameran finns i världen och i grafikkortet; en ruta som kommer inom räckhåll byggs i förväg, högst en ny ruta per
bildruta (samma budget som `OMRITA_PER_BILD`), och en ruta som hamnar långt bakom tas bort. Rutorna genereras ur ett
frö, så samma plats ser alltid likadan ut, och ingenting behöver sparas.

Risker: hack när en ruta byggs (skydd: bygg i förväg och sprid över flera bilder; mät i Mätprov med ett nytt steg
"spring rakt fram i 60 s"), fysiken på rutans kant (skydd: rutorna överlappar en meter), och minnet i grafikkortet
(skydd: arenan återanvänder platsen för borttagna rutor).

## 3. Färdiga 3D-modeller som ritad grafik

Ladda in öppna 3D-modeller (glTF) av till exempel hus och tempel och rita dem som serieteckning: konturer
(siluett och veck) som vektorlinjer, platta färgfält, ingen textur. Det passar perspektivet vi redan har
(`spel/PERSPECTIVE.md`). Risk: licenserna (bara CC0/CC BY) och att det ser "3D" ut i stället för tecknat; prova
på en byggnad först.

## 4. Effekter: sandstorm, blixt, eld

Två vägar: (a) tecknade, som vektorer som allt annat; (b) riktiga effekter i grafikkortet (partiklar, shader).
**(b) krockar med regeln "ALDRIG rita i pixlar" i CLAUDE.md**, så den kräver ditt beslut först. En mellanväg:
effekten räknas ut i grafikkortet men består av vektorformer (droppar, streck, gnistor), som regnet redan gör.

## 5. Mer marginal i bildtakten (600 bilder/s som mål, 200 som golv)

Musik, effekter och stora nivåer kostar. Mål att mäta mot: arbetet per bild under 1,5 ms i stressbanan (då finns
plats för 600), och aldrig över 5 ms (200). Kvar sedan förut: 10–20 sena bilder per sekund på webbläsarens sida,
ej utrett.

## 6. Kartan, nästa steg

- Svenska namn: en del platser har bara engelska namn ("Great Sea", "Valley of Sorek") eller fel böjning
  ("Kanaans"). Rättas i bibeldatan (prompt 3), inte i kartan.
- Detaljerade sjöar (Galileiska sjön, Döda havet) ur OpenStreetMap (ODbL, kräver namn på källan) om 1:50m är för grovt.
- Vägar (romerska vägar, Kungsvägen) som underlag för resorna i punkt 1.
- En äldre karta som förlaga för stilen (gamla kartor är fria att använda om de är tillräckligt gamla).
