# Level editor, first-century houses, and how big story games are made

As of 2026-12-08. A study, not a decision: nothing here is built yet. Each part gives what the sources say, how the project does it now, and what to change. Sources at the end.

## 1. Level editor for a small team

### What the sources say

- **Celeste's makers built their own simple editor.** Celeste's levels were made in an editor the team wrote themselves in HTML5 and Electron. The same team made Ogmo Editor, free and open source under the MIT licence. Noel Berry prefers small custom tools over large engines, including bespoke level editors.
- **LDtk (from the director of Dead Cells)** is built around user-friendliness:
  - layers for collision, tiles and entities (the things you place)
  - "auto-layers": you paint the collision map, and the editor draws grass, textures and small details automatically from rules
  - rules can be grouped into "biomes" that apply only to some levels
  - one file per level, which keeps files small and quick to read
  - a plain export (a picture per layer plus a small data file per level) for those who don't want the full format
- **Mixed-initiative design (human and computer make levels together):**
  - Sentient Sketchbook: the designer sketches, and the tool tests the map for playability and shows suggestions it generated from the designer's own sketch, live while they edit. Designers picked suggestions when they wanted a quick shortcut to a playable level, and when fine-tuning an almost finished one.
  - Tanagra: the computer can make a whole platformer level, or fill the gaps the human leaves.
  - A blind user study found that suggestions built from the designer's own work raised engagement and gave new ideas, compared with random suggestions.

### How the project does it now

| Thing | Now | Sources | Verdict |
|---|---|---|---|
| Levels | 624 made by templates from words in the text; one placed by hand (Mark 2:4) | editor + generated content + human curation | right direction; no editor yet |
| Details drawn automatically | the brush paints houses, plants, stones from tables | LDtk auto-layers | same idea; keep it |
| Suggestions to pick from | style sheet A–E for movements | suggestions generated from the designer's own work | extend to levels: "variant A–E of this level" |
| Playability check | a bot completes one level per template, and the climbing level | live playability check | good; run it on every level the owner edits |
| File format | levels are Rust code (`bygg_niva`) | one small file per level, plain export | need a short text format the owner can paste |
| Feedback | screenshots and messages in chat | — | name everything visible so a message can point at it |

### What to build (smallest useful editor)

1. **Edit mode on one key (F2)** in the practice level and in any level scene. Click selects; drag moves on the ground plane; the mouse wheel raises or lowers blocks. Every object shows its short name ("STEN-2", "LADA-1", "FLAGGA").
2. **One list with a search box** of everything that can be placed: blocks, items, figures, the flag, guards. Click to place at the crosshair. Defaults come from the same tables as the generated levels, so a placed thing looks right with no settings.
3. **Undo (Ctrl+Z)** and **Play (P)** from where you stand, with the bot's verdict shown ("the bot completed it in 7 s", or "stuck at LADA-1").
4. **Variants:** a "Suggest" button makes 3–5 changes of the current level (heights, gaps, positions) that the bot can still complete. The owner picks A–E, as with the style sheet.
5. **Send:** one line per object, plain text, easy to paste into chat and easy to compare in git, for example `LADA 6.25 0.70 -3.40`. I turn it into a real level file.
6. **Skip for now:** tile painting, layers, a separate app. It is one level of 2–20 objects, not a map editor.

## 2. Houses and daily life in first-century Galilee

### What the sources say

- **Capernaum houses:**
  - walls of rough basalt blocks held with stone and mud; the stones were not dressed and no mortar was used, except at thresholds
  - houses were grouped in blocks ("insulae") with streets between them, each house around a large courtyard with one entrance
  - walls were covered with light plaster
  - the thin walls could not carry a second floor or a stone roof
- **Roofs:** a crisscross of branches over beams, with earth and straw on some rooms; wood covered with grass or straw and earth.
- **The roof in Mark 2:4:** a flat layer of beams and branches with packed earth or clay, which could be broken open and repaired. That is why Mark says they dug through it. Luke 5:19 says "tiles". Either he used words familiar to Greek readers, or the house really had fired roof tiles, which were known then.
- **Getting up there:** excavated houses at Capernaum have stairways that led to the roof. After the winter rains roofs were rolled flat with a stone roller, and weeds grew on them.
- **Clothes:** mostly tunics and mantles of wool or linen, never mixed, as Jewish law required. Some wool was dyed in vivid colours, and women's clothing was more colourful than men's. Most Jews dressed like others in the Roman world, so ordinary clothes were not distinctive. Jewish men wore tassels (tzitzit) on the corners of their mantles. Sandals had leather straps and were taken off indoors.
- **Images to reuse:**
  - Some Wikimedia photos of Capernaum are public domain; others are CC BY-SA, which requires credit and the same licence for anything made from them.
  - BiblePlaces photos are copyrighted and sold.
  - Old public-domain images exist, for example at the Pitts Theology Library.
  - Reconstruction drawings (Leen Ritmeyer, the Studium Biblicum Franciscanum model) are good to learn from, but not to copy.

### How the project draws it now

| Thing | Now | Sources | Change |
|---|---|---|---|
| House walls | smooth plaster colour, block shape | rough basalt, light plaster on top, patches where it has fallen off | dark basalt showing at the base and where plaster is broken |
| Roof | flat top, beam ends along the edge, low parapet | beams + branches + earth/straw; weeds; a stone roller | branch and earth layer visible at the edge, weeds, a roller on the roof |
| Way up | stones and a crate (gameplay) | an outside stairway | add a stone stair along one wall; keep blocks for the game |
| Layout | one house alone | houses around a courtyard in blocks, one entrance | a courtyard house: rooms on 2–3 sides, a wall with the door |
| Roof in Mark 2:4 | not broken | dug through (earth), "tiles" in Luke | a hole in the roof as the goal in the level, with earth and branches around it |
| Clothes | tunic + mantle in many colours | wool or linen, mostly plain, some vivid; women more colourful; tassels on mantle corners | add tassels on men's mantles; earthier base colours for men |

### What to draw first (ordered by how often it appears)

1. Courtyard house of basalt, light plaster, flat roof
2. Outside stairway to the roof
3. Roof surface: branches, earth, weeds, roof roller
4. Parapet (Deuteronomy 22:8) along the roof edge
5. Doorway with a dressed stone threshold
6. Courtyard with an oven (tabun) and storage jars
7. Grinding stones and an olive press (basalt; Capernaum made them)
8. Oil lamp, the small clay kind
9. Fishing boat of the Sea of Galilee, with nets
10. Synagogue of basalt
11. Street between house blocks
12. Roman milestone on the Via Maris (one stands at Capernaum)
13. Tunic and mantle, with tassels for men
14. Sandals
15. A Roman soldier's kit
16. A scroll
17. Coins
18. A cistern
19. City gate
20. Fields and threshing floor

## 3. How big story games are made, and tips

### What the sources say

- **Vertical slice:** a short part of the game, made to the standard of the final product. Some small studios call it the most important milestone, because it shows how long a character, an item or a level takes to make.
- **The trap:** a polished single level can hide how much content the whole game needs. A studio that shut down said their vertical slice "lied" for exactly that reason.
- **Horizontal slice:** the bare minimum to play the game from start to end, with rough objects in place, made alongside the vertical slice.
- **Scope is the main danger.** In one survey of indie developers, over 70 % named a scope that was too large as a major reason a game missed deadlines or was abandoned.
- **Narrative first can work for a tiny team.** A two-person team reached a narrative demo in six months by building gameplay to serve the story's pacing.
- **Bible games specifically:**
  - Some audiences object to the very idea of turning sacred events into tasks and rewards.
  - "I Am Jesus Christ" lets the player be Jesus, which is exactly what this project forbids.
  - Many Christian games are criticised for low quality: "The Bible Game" scored 35–60 on Metacritic.
  - A recent Old Testament game that mixes reading, watching and playing has mixed reviews on Steam.

### How the project does it now

| Thing | Now | Verdict |
|---|---|---|
| Horizontal slice | all 66 books run from start to end, with text and the right speakers | done; this is our biggest strength |
| Vertical slice | none: no chapter is finished to final quality | **missing**: choose one chapter and finish it fully |
| Scope | everything at once (figures, levels, editor, houses, camera) | risky: too many open threads |
| Playable moments | 624 found automatically; one hand-made | good; quality must be checked by playing |
| Respect | God never shown, Jesus never playable, the text never changed | matches the criticism others got; keep it |
| Consistency | automated checks on every build | good; add style checks for drawings |

### Tips for this project

1. **One vertical slice now:** Mark 2 (the house, the crowd, the roof, the healing), finished to final quality in text, figures, house, level, camera and sound. Then measure how long each part took, and multiply for the rest.
2. **The horizontal slice stays green.** All 66 books must always run, as now.
3. **One open thread at a time,** in this order: figure → controls → camera → editor → houses. Each is finished, merged and then left alone.
4. **Gameplay serves the text:**
   - a level never changes what happens, and the text always comes first, as now
   - play only where the text has bodies doing something: walking, carrying, building, climbing
   - God's words, miracles and the crucifixion stay as film
5. **Quality before quantity:** 20 good playable moments are better than 624 thin ones. Turn the rest into simple walking or watching until each is played and approved.

## Sources

- [Road to the IGF: Celeste – tools used (Game Developer)](https://www.gamedeveloper.com/game-platforms/road-to-the-igf-matt-makes-games-i-celeste-i-)
- [Ogmo Editor (itch.io)](https://ogmoeditor.itch.io/editor)
- [Noel Berry on custom tools (Hanselminutes)](https://pod.wave.co/podcast/hanselminutes-with-scott-hanselman/making-video-games-in-2025-with-celestes-noel-berry)
- [LDtk](https://ldtk.io)
- [LDtk devlog 0.9.0: biomes and tags](https://deepnight.itch.io/ldtk/devlog/243249/090-biomes-tags)
- [LDtk releases: separate level files, PNG export](https://github.com/deepnight/ldtk/releases?page=4)
- [Sentient Sketchbook (Liapis, Yannakakis, Togelius 2013)](https://um.edu.mt/library/oar/bitstream/123456789/29607/1/Sentient_sketchbook_computer-assisted_game_level_authoring_2013.pdf)
- [Designer modeling for Sentient Sketchbook](https://mail.antoniosliapis.com/papers/designer_modeling_for_sentient_sketchbook.pdf)
- [RL Brush, with Tanagra and Ropossum](https://par.nsf.gov/servlets/purl/10231866)
- [Mixed-initiative level design patterns, user study (arXiv 2005.07478)](https://arxiv.org/abs/2005.07478v1)
- [Capernaum (Wikipedia)](https://Www.wikipedia.org/wiki/Capernaum)
- [Capernaum (Israel Ministry of Foreign Affairs)](https://embassies.gov.il/MFA/IsraelExperience/history/Pages/Capernaum%20-%20City%20of%20Jesus%20and%20its%20Jewish%20Synagogue.aspx)
- [Reconstruction of a first-century Capernaum house (BAS)](https://library.biblicalarchaeology.org/?p=103694)
- [Capernaum roofs (BAS image details)](https://library.biblicalarchaeology.org/images/bsba190506003ljpg/)
- [Capernaum insulae (HolyLandPhotos)](https://holylandphotos.org/photos/INSGCP35)
- [Israel research trip: stairway to the roof (Barrick)](https://drbarrick.org/?p=4577)
- [Tiling: Mark 2:4 and Luke 5:19 (BiblicalTraining)](https://www.biblicaltraining.org/library/tiling)
- [They removed the roof: Nazareth Village, roof rollers (Ferrell Jenkins)](https://ferrelljenkins.blog/2015/04/19/)
- [Early Jewish dress and adornment (Posen Library)](https://www.posenlibrary.com/node/11902)
- [Clothing and textiles in the New Testament (BYU)](https://rsc.byu.edu/new-testament-history-culture-society/clothing-textiles-new-testament)
- [Clothing in Jesus' day (Archdiocese of Washington blog)](https://blog.adw.org/?p=37852)
- [Capernaum photos and licences (Mapcarta)](https://mapcarta.com/12934722)
- [Wikimedia Capernaum photo, CC BY-SA](https://wikipedia.com/wiki/File:20110222_Israel_0133_Capernaum_(5540431942).jpg)
- [Public-domain Capernaum image (Pitts Theology Library)](https://digital.pitts.emory.edu/s/digital-collections/item/742)
- [Fragments of Him: horizontal and vertical slice (Game Developer)](https://www.gamedeveloper.com/production/company-growth-and-the-development-approach-of-fragments-of-him)
- [Pixelsplit Games: vertical slice as the key milestone (Codecks)](https://www.codecks.io/blog/2025/how-pixelsplit-games-manages-production-deadly-day-roadtrip)
- [Vertical slice failure (Wayline)](https://www.wayline.io/blog/vertical-slices-kill-indie-games-2024)
- [Scope creep in indie games (Wayline)](https://www.wayline.io/blog/scope-creep-indie-games-avoiding-development-hell)
- [Aelwater: narrative-first, two people, six months (GDC)](https://schedule.gdconf.com/session/six-months-to-a-playable-demo-building-aelwater-as-indie-devs-presented-by-yeariver/917020)
- [Religion in video games (Mezha)](https://mezha.ua/en/articles/religiya-u-videoigrah-310433/)
- [I Am Jesus Christ (Christianity Today)](https://www.christianitytoday.com/2023/04/i-am-jesus-christ-video-game-criticism-playing-god)
- [Christian video games (Wikiwand)](https://www.wikiwand.com/en/Christian_video_games)
- [The Bible Game reception (Wikipedia)](https://en.wikipedia.com/wiki/The_Bible_Game)
- [Adventures of the Old Testament (Steam)](https://store.steampowered.com/app/1941510)
