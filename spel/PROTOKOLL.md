# Protokoll per bok (användarens anvisning 2026-12-05)

Målet: allt i Bibeln visat som serie, animation och spel. Markus var ett **test av arbetssättet**, inte ett mål:
allt som gjordes för Markus (fysikprov, referenser, granskning bild för bild, målade platser och föremål) görs för
varje kapitel som går att visa. Inga Markus-specialfall – samma väg för alla böcker.

## Ordning
1. Moseböckerna först: 1 Mos → 5 Mos (berättelse, går att animera).
2. Sedan de andra berättande böckerna (Josua → Ester, evangelierna, Apostlagärningarna, Jona, Daniel …).
3. Poesi, vishet, profetior och brev **markeras nu, görs senare**: där det bara är text visas texten; en talare
   visas som talare. (Senare: en scen eller ett dilemma som visar texten.)

## Steg för varje bok
1. **Läs boken från början till slut** (verser.tsv + seriens plan `../bibel/manus/bocker/NN-BOK.txt`).
2. **Dela kapitlen i tre sorter** och skriv ner dem i bokens protokoll (`protokoll/BOK.md`, genereras):
   - *berättelse* – händelser, rörelse, platser → animeras och spelas (som Markus);
   - *tal* – någon säger något (en parallell eller ett långt tal) → talaren i en miljö, ingen extra regi;
   - *bara text* – poesi, listor, släkttavlor → texten, berättarstil.
3. **Inventera allt som behövs**: platser, personer, djur, föremål, väder, vatten, eld (t.ex. Jona: fartyget, havet,
   stormen, den stora fisken, inuti fisken, Nineve). Ur texten och seriens plan, med versen där det första gången behövs.
4. **Sök på nätet och verifiera** hur det såg ut (källor in i `FORSKNING.md`): fartyg i Järnåldern, tältet, arken, kläder …
5. **Återanvändbart eller unikt?** Står det på många ställen i Bibeln (fartyg, vatten, får, eld, tält, stad, mur) →
   en **generator** med parametrar (storlek, sort, skada) som alla böcker använder. Bara på ett ställe (fisken i Jona,
   arken, brinnande busken) → ett eget recept, men också det i Rust-tabeller, aldrig ritat för hand.
   Inventeringen över hela Bibeln avgör vilket (`ut/foremal_bibeln.md`, genereras).
6. **Bygg** platserna och föremålen (pensel/recept, tre detaljnivåer, budgetar i `STRATEGI.md`).
7. **Regi**: texten först, sedan seriens plan. Byter texten plats utan att säga vad som är emellan → så får det vara;
   är det mycket otydligt → svart bild med texten i berättarstil.
8. **Fysikprov** för hela boken (`rx dev/fysik.rs 0 BOK`): 0 fel, alla repliker visade.
9. **Granskning som för Markus**: jag tittar på bilderna kapitel för kapitel (`rx dev/scen.rs BOK K:V-K:V`) och rättar
   – samma nivå som Markus fick. Människan granskar allt i slutet, så fysiken och rätt personer i bild kommer först.
10. **Referens** för bokens viktigaste scener (som `ut/takt_ref_mark4.txt`), så att senare ändringar inte förstör dem.
11. **Logga** i `../LOGG.md`, staplar i `FRAMSTEG.md`.

## Program (generella, boken är en parameter)
- `verk manus|takt|scen BOK …`, `kor … BOK alla`, `rx dev/fysik.rs`, `rx dev/scen.rs`, `rx dev/sida.rs` (finns).
- Att bygga: ett program som läser en bok och skriver dess protokoll (kapitelsorter, inventering, första vers per sak),
  och ett som inventerar föremål över hela Bibeln (hur ofta, i vilka böcker) → återanvändbart eller unikt.
