# Arbetsblad: the first Old Testament level – "Moses at the Nile" (Exodus 2:1–10)

**Status:** plan only. Nothing below has been built yet. Written 2026-12-10.
**Rule for this level:** get as much as possible from open SVGs and Rust generators. KLAD is used for a few
"teacher" pieces and is deliberately **not finished**. Every step is a program, so the same chain can later run for
any chapter.

---

## 0. Why this chapter

| Requirement | Exodus 2:1–10 |
|---|---|
| The text says where | "in the reeds by the bank of the river" (2:3), "came down to bathe at the river" (2:5), "to Pharaoh's daughter" (2:10) |
| Old Testament, Egypt | yes: the royal city in the Nile Delta (Ex 1:11 names the store cities Pithom and Raamses) |
| Lots of life without inventing events | river, reeds, birds, fish, washerwomen, brick makers from Ex 1:11–14, boats |
| Playable without breaking the text | the player is **Miriam** (she "stood at a distance", 2:4), never Jesus, never God |
| Matches your images | sand-coloured city, white limestone, red/gold obelisks, turquoise water, palms – but **side view 2.5D** like our game, not isometric |

**What the text says, verse by verse** (`tools/vittnen.rs EXO 2:1-10`; place receipts in **bold**):

| Vers | Where | Receipt | Who is in the picture |
|---|---|---|---|
| 2:1–2 | a Levite's house in the Hebrew quarter | **T** ("a man from the house of Levi") + rule | Amram, Jochebed, the baby |
| 2:3 | reeds by the river bank | **T** ("in the reeds by the bank of the river") | Jochebed, basket |
| 2:4 | the same, at a distance | **T** | Miriam |
| 2:5–6 | the river, the bathing place | **T** ("came down to bathe at the river") | Pharaoh's daughter, maids, a servant girl |
| 2:7–9 | the same | **A** (inherited) | + Miriam, Jochebed |
| 2:10 | the palace | **T** ("brought him to Pharaoh's daughter") | Moses (older), Pharaoh's daughter |

**Not stated in the text → the 🟡 note is shown:** *"The text does not name the city – we show a royal city in the Nile Delta."*
**Historical choices (written down so they can be changed):** New Kingdom Delta (Ex 1:11 Raamses); **no pyramids**
(Giza is ~100 km south of the Delta); mud brick with straw for the Hebrew houses (Ex 1:14), limestone and painted
reliefs for the royal buildings; the basket is papyrus coated with bitumen and pitch (2:3).

---

## 1. The pipeline at a glance

```mermaid
flowchart LR
  T["📖 Exodus 2:1–10<br/>(locked text)"] --> V["1 Witnesses + receipts<br/>tools/vittnen.rs"]
  V --> M["2 Scene manifest<br/>gen/behov.rs → what and how many"]
  M --> L["3 SVG library<br/>gen/svgbibliotek.rs<br/>Fluent · Noto · QGIS · Openclipart"]
  M --> G["4 Generators<br/>pylon · obelisk · houses · reeds · palms · water · boats"]
  L --> S["5 Unified style<br/>ikonstil.rs: palette + outline + side view + scale"]
  G --> S
  S --> K["6 KLAD teacher pass<br/>3 pieces, not finished"]
  S --> N["7 Level layout<br/>depth bands + 40 m chunks"]
  K --> N
  N --> LIV["8 Life<br/>birds · insects · fish · everyday people"]
  LIV --> P["9 Measure<br/>Mätprov stage, ≤ 4 ms"]
  P --> R["10 Report<br/>library % · generator % · hand %"]
```

---

## 2. Step by step (everything I will do)

### Step 1 – Witnesses and receipts (≈ 10 min)
- Run `rsk gen/vittnen.rs` and `rsk tools/vittnen.rs EXO 2:1-10`.
- Teach the journey reader the Exodus words: "came down to" (*gick ner till*), "by the bank of" (*vid … strand*),
  "in the reeds" (*i vassen*), "at a distance" (*på avstånd*). The `design/platser.rs` words decide the place kind
  (`flod`, `hus`, `palats`).
- Fix the scene split for chapter 2: the old comic plan says "road, shepherds" for all of 2:1–25. That is wrong for
  2:1–10, so the text receipts **T** win and the old plan is logged as a conflict.
- **Out:** `ut/vittnen/EXO-2.md` with a place, receipt and note for every verse.

### Step 2 – Scene manifest: what, and how many (≈ 10 min)
- Run `gen/behov.rs` and add one manifest row per sub-scene (`ut/behov/EXO-2-manifest.md`):

| Sort | Count (start values, changed in `design/behov.rs`) | Source of the number |
|---|---|---|
| Named people | 6 (Amram, Jochebed, Miriam, Moses, Pharaoh's daughter, servant girl) | text + data |
| Maids | 3 ("her maids walked along the river") | text (plural, no number → 3) |
| Everyday people | 14 (6 brick makers, 4 washerwomen, 2 water carriers, 2 boatmen) | rule, Ex 1:11–14 |
| Birds | 24 (8 ibis/heron in the reeds, 10 ducks on the water, 6 kites high up) | rule "flod" × Delta |
| Insects | 40 (flies, dragonflies) | rule |
| Fish | 6 (one jumps now and then) | rule |
| Animals | 4 (2 donkeys with bricks, 2 cattle on the far bank) | rule |
| Reeds and papyrus | ~300 stems (instanced) | generator |
| Palms | 18 | generator |
| Buildings | 2 pylons, 2 obelisks, palace wall, quay steps, 10 mud-brick houses | generator |
| Boats | 3 (papyrus skiffs, one sail boat far away) | generator |
| Objects | basket (hero), water jars, brick moulds, brick stacks, washing baskets | library + generator |

- **Out:** the numbers plus an estimated cost in ms per frame. If the estimate goes over 4 ms, the numbers are cut
  *before* anything is built.

### Step 3 – Our own SVG library (≈ 40 min) – `gen/svgbibliotek.rs` + `design/svgbibliotek.rs`
- **Sources, all fetched from npm or GitHub (the only places the build machine can reach):**

| Source | Licence | Used for |
|---|---|---|
| Fluent Emoji **Flat** (`@iconify-json/fluent-emoji-flat`, already in `kalla/`) | MIT | style anchor: ibis-like bird, duck, fish, donkey, ox, palm, amphora, basket, bread, sun |
| Noto Emoji (`@iconify-json/noto`, already in `kalla/`) | Apache-2.0 | gaps in the same style |
| QGISsvgAnimals (GitHub `kazuhito84455/QGISsvgAnimals`) | Unlicense | **side-view silhouettes**: birds in flight, distant herds, insects |
| Openclipart mirror (GitHub `cyanidecupcake/openclipart-svg`) | CC0 | Egyptian props, people for reference (files containing `<image` are rejected) |
| game-icons (`@iconify-json/game-icons`, already in `kalla/`) | CC BY 3.0 | outline stencils only (amphora, papyrus, khopesh), refilled in our palette |

- **The seed table** (`design/svgbibliotek.rs`) has one row per library item: our name, candidate sources in order,
  real size in metres (ibis 0.65, duck 0.4, donkey 1.25, ox 1.5, palm 10–14, person 1.65), side or front view,
  anchor point (feet or base), and allowed licences.
- **The generator** for each row picks the first candidate that passes the checks below, then writes
  `lib/svg/<name>.svg`:
  - viewBox normalised, feet at y = 0, facing right, real scale;
  - gradients flattened to 2–3 flat tones;
  - no `<image>`, no text, no scripts;
  - fewer than 400 path points, so it stays cheap on the GPU.
- **Licence register:** `lib/svg/KREDIT.md` is generated from the table, and a check, `dev/checks/licens.rs`, stops the
  build chain on:
  - NC, ND, GPL, or the SVG Repo default licence;
  - an unknown licence;
  - any `<image`.
- **What I won't use:** SVG Repo, unless you hand-pick items, since the build machine can't reach it and its default
  licence forbids a public copy. CC BY-SA too, until you say yes (see the questions).
- **Out:** about 40–60 library items for this level, every one with its source and licence, plus a contact sheet
  (`ut/svg/kontakt.svg`) to look at.

### Step 4 – Generators instead of drawings (≈ 60 min) – `gen/arkitektur.rs` + `design/arkitektur.rs`
Egyptian architecture is geometry, so it is **generated, not drawn**. The seed is one table row per culture
(Egypt now; Canaan, Babylon and Rome later get their own rows):

| Piece | Parameters (Egypt row) | Notes |
|---|---|---|
| Pylon | width 24 m, height 18 m, wall slope ~1:10, cavetto cornice, torus edge, 2 flag-pole niches, relief bands (procedural figure rows in red ochre and blue) | the gateway in both of your images |
| Obelisk | 20 m, taper 0.6, gilded pyramidion, hieroglyph columns as dash patterns | red granite, gold tip |
| Column | papyrus-bundle shaft, open or closed capital, painted bands | for the palace portico |
| Palace wall | niched brick wall, white plaster, coloured frieze | to the right of the bathing place |
| Quay and bathing steps | stone steps into the water, mooring posts | the place in 2:5 |
| Mud-brick house | 1–2 floors, flat roof, roof stairs, small windows, straw-coloured | the Hebrew quarter (2:1) |
| Reeds and papyrus | stems + umbels, wind sway, **instanced** (one shape, many matrices) | the "posts" in WebGL make 300 stems cheap |
| Date palm | trunk rings, 12–18 fronds, dates | the existing `palm` recipe is extended |
| Nile water | bands with ripple lines (like the map's water lines), reflections, lotus pads | existing water code |
| Papyrus skiff | curved bundle hull, pole, small sail | generator with three sizes |
| Brick stacks and moulds | rows of bricks, straw piles, mud pit | Ex 1:14 as background life |

- **Everything into the same pipeline as now:** SVG text, then `cachad_plan` and the WebGL arena. Buildings are flat
  planes, so they cost almost nothing once they are cached.

### Step 5 – One style (≈ 20 min) – `gen/ikonstil.rs` extended
- **Palette per region (Egypt):**

| Name | Colour |
|---|---|
| sand | #e6cf9c |
| limestone | #efe6d2 |
| mud brick | #b98a5a |
| ochre red | #b5482f |
| Egyptian blue | #2f6ea3 |
| gold | #d4a63a |
| Nile turquoise | #49b3b0 |
| palm green | #4f8a3b |
| ink | #3b2a14 |

- **Library items:** each is re-tinted to the nearest palette colour, gets the same ink outline (width relative to
  size) and a soft shadow shape, and is mirrored to face right.
- **Result:** a duck from Fluent and a pylon from our generator look like they belong to the same game.

### Step 6 – KLAD, teacher pass only (≈ 30 min, **not finished**)
Three pieces, two rounds each (the rule says three rounds per motif; the third is saved for later on purpose):
1. **The basket** (papyrus, pitch-black bottom): the most important object in the chapter.
2. **Pharaoh's daughter's costume:** pleated white linen, broad collar, black wig. It becomes a skin for the rig,
   and the maids reuse it.
3. **A pylon relief band**, painted over the generator's output. It teaches `pensel.rs` the "painted relief" look so
   the generator can repeat it.

The results go into the recipe tables (`design/recept.rs`) as teachers. Everything else stays generator or library.

### Step 7 – Level layout (≈ 40 min) – `design/nivaer.rs` new template `flodstad`
- **Depth bands, back to front:**

| Depth (z) | What is there |
|---|---|
| −120 m | sky, kites |
| −80 m | city silhouette (pylons, obelisks, palace) |
| −40 m | the far bank with cattle, the sail boat |
| −20 m | the Nile with ducks and skiffs |
| −6 m | the reed bank: **the play band** |
| 0 m | path |
| +3 m | foreground reeds and palms, darker |

- **Length:** 240 m from left to right. The Hebrew quarter and brick field are on the left, the reed bank in the
  middle, the bathing steps and palace on the right.
- **Chunks of 40 m (the loading concept from `IDEER-KARTA.md`, tried here for the first time):**
  - only the chunks around the camera exist;
  - at most one new chunk is built per frame;
  - each chunk is generated from a seed, so the same place always looks the same and nothing needs storing.
- **The verses move the camera and the people.** 2:1–2 is the house (an interior, or a black panel with narrator
  text if there is no interior yet), 2:3–9 is the river, and 2:10 is a cut to the palace. As always, the text decides.

### Step 8 – Life (≈ 40 min) – `src/liv.rs` + `design/behov.rs` rows
- **Birds:**
  - a flock follows a slow curve;
  - the wings switch between 3 shapes (from the QGIS silhouettes), quantised like our NPC poses;
  - ibis and heron stand in the reeds and peck now and then;
  - drawn as instanced posts.
- **Insects:** short lines circling a point near the water; almost free.
- **Fish:** one jumps every few seconds and leaves ripple rings.
- **Everyday people:** from the existing rig animations.
  - brick makers bend and carry;
  - washerwomen kneel and wring cloth;
  - water carriers walk with a jar on the head;
  - they never speak, and the director never addresses them.
- **Ambient sounds:** written as sound words later (prompt 7), not now.

### Step 9 – Measure (≈ 15 min)
- **A new Mätprov stage "Nilen (Exodus 2)":** walk the whole 240 m, then in and out in depth with W and S.
- **Target:** ≤ 4 ms of work per frame and 144 fps stable. Note how far we are from 1.5 ms (the 600 fps idea).
- If it goes over, cut the numbers in `design/behov.rs` first, then use more instancing, and only then optimise code.

### Step 10 – Checks and report (≈ 20 min)
- **Checks:**
  - the build chain is green;
  - `dev/niva_sida.rs` opens the level in Chrome with no JS errors and takes three screenshots (house, reeds, palace);
  - the licence check passes;
  - `markusfritt` does not go up.
- **Report** (`ut/niva/EXO-2-rapport.md`): how much of the scene came from each route, counted in items and in
  occurrences on screen:
  - **library** (A)
  - **generator** (A)
  - **KLAD** (B)
  - **shown another way** (C)

  Plus the time spent per step, and the extrapolation: "this is what one OT river or city chapter costs; this many
  chapters are like it."

---

## 3. Branches and commits
- Everything goes on `funktion/niva-egypten`, with at least one commit per step.
- It is merged with `--no-ff` only when the checks are green **and you have looked at the screenshots**. As with
  WebGL, the branch waits for your yes.

## 4. Risks and what I'll do about them

| Risk | What I'll do |
|---|---|
| Emoji art is front-facing and modern | QGIS silhouettes for side views; game-icons only as stencils; one palette and outline over everything |
| Library items look like a mix of styles | Step 5 is mandatory; anything that still sticks out gets marked "C – shown another way" in the report |
| Historical mistakes | the choices are written in this sheet (no pyramids, Delta city, mud brick, papyrus basket) and in the 🟡 note on screen |
| Too slow | numbers are cut before building (step 2); chunks; instancing |
| Too many tokens | KLAD capped at 3 pieces × 2 rounds; generators are small tables; no hand-placed objects |
| Licences | generated credits file, and a check that stops the build chain |

## 5. Questions before I start (defaults in brackets)
1. **Scene:** Exodus 2:1–10, Moses at the Nile? *(default: yes)*
2. **CC BY-SA** (OpenMoji, traced Sweet Publishing art, some Commons files): allowed? Changed files would have to stay
   CC BY-SA. *(default: no for now)*
3. **Player:** Miriam? *(default: yes; the other named people can be chosen too, as in Mark)*
