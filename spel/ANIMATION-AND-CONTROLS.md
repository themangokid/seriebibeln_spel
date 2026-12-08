# Figure and controls: what the sources say, and how we do it now

As of 2026-12-08. A study, not a decision: nothing here is built yet. Each section gives the facts from the sources, how the game does it today (with our real numbers), and what to change. Sources at the end.

## 1. The figure: skeleton, walk, run

### What the sources say

- **Joint ranges in normal walking (side view):**

  | Joint | Range | Notes |
  |---|---|---|
  | Hip | about 30° forward, 10° back | |
  | Knee | about 20° bent after heel contact, 60° bent in swing | almost straight at heel contact |
  | Ankle | about 20° | |

  Total hip movement is about 39°, knee 53°, ankle 24° in a large normative study. Stance is about 60 % of the cycle, swing about 40 %.
- **Four key poses per step:** contact (both feet down, longest stride, heel first), down (lowest point, knee bends, weight lands), passing (one leg swings past the other), up (highest point). Then the other leg. The bob is small: animators warn against too much up and down.
- **Timing:** 12 frames per step at 24 fps is two steps a second, a natural pace. A brisker walk uses fewer frames per step.
- **Cadence (steps per minute):** about 100 is a moderate walk and 130 a vigorous one. Runners are usually between 150 and 190. Faster walking mainly comes from more steps per minute, up to a person's preferred speed.
- **Cut-out rigs (Toon Boom, Godot, Moho):**
  - The hip is the root of the skeleton, with a hierarchy down each arm and leg (thigh → shin → foot).
  - One master control moves the whole figure.
  - Joints are best designed as circles (round knees and elbows), so a bend doesn't show a seam.
  - A bent limb looks shorter and may need a small length correction.
  - Hands, feet and faces can swap to hand-drawn shapes where a rig looks stiff.
- **No sliding feet:** a foot on the ground must not move while the body passes over it. Games fix sliding by matching the animation's stride to the real speed, and by locking the foot in place with IK while it is down ("speed planting", foot locking).
- **Free motion capture:** the CMU Graphics Lab database (about 2,600 recordings: walk, run, jump, climb, gestures and more) may be copied, changed and used in products that are sold. It is available as BVH files, a common format, converted by Bruce Hahne with no added restrictions.

### How the game does it now

| Thing | Now | Sources | Verdict |
|---|---|---|---|
| Walk hip swing | about −22° … +26° (`GA_NYCKLAR`) | +30° / −10° | close; we swing too far back |
| Walk knee | 2° … 55° | 0° at contact, 20° after, 60° in swing | close |
| Foot | −12° … +20°, plus a foot roll only in style D/E | about 20° | the foot roll should be in the base walk |
| Thigh | drawn since today, in the tunic colour | hierarchy thigh → shin → foot | done |
| Joint shapes | round line caps on each segment | circles at knees and elbows | missing: a round knee or elbow cap the width of the limb |
| Walk speed (player) | 2.0 m/s, one cycle per 1.5 m → 160 steps/min | 100–130 steps/min | **too many steps**: at 2.0 m/s a stride of about 1.8 m (0.9 m per step) gives 133 steps/min |
| Walk speed (story) | 1.35 m/s → 108 steps/min | 100–130 | right |
| Run (player) | 5.2 m/s, one cycle per 2.8 m → 223 steps/min | 150–190 | **far too many steps**: a cycle of about 3.6 m gives 173 steps/min |
| Bob | `h` from the key poses, ×1.5 when running | small | fine; check it with the style sheet |
| Foot sliding | phase follows distance, but the drawn stride is not measured and children (smaller scale) use the same cycle length | stride must match speed | **slides**, most for children and small figures |
| Turning | the figure narrows and widens over 0.16 s | (no source checked) | fine for now |

### What to change (in order)

1. **Cycle length from the drawn leg.** Measure how far the foot on the ground moves during one cycle in the rig, and multiply by the figure's scale. Then use that as the cycle length (`steg`), instead of 1.5 m and 2.8 m for everyone. This removes most foot sliding, for children too, and brings cadence to about 133 (walk) and 173 (run).
2. **Foot lock:** while a foot is on the ground, keep it at the same world point and bend the knee (two-bone IK) instead of letting it slide. This is the step the sources say finishes the job.
3. **Hip swing back to −10° … +30°** and a foot roll in the base walk: heel at contact, toe-off at the end of stance.
4. **Round joint caps:** a circle the width of the limb at knees and elbows, in the limb's colour, so bends never show a seam or a gap.
5. **Real data instead of guesses:** convert a few CMU recordings (walk, run, crouch, jump, kneel, sit) to our side-view angles. Read hip, knee, ankle, shoulder, elbow, spine and neck from the BVH, keep only the forward/back rotation, and resample to four or eight key poses per cycle. Use them as style F in the suggestion sheet, so you can compare real motion with ours.

## 2. Controls and jumping

### What the sources say

- **Jump from height and time.** Choose the jump height h and the time to the top t. Then gravity g = 2h / t² and the jump speed v = 2h / t. This makes the jump easy to tune and is used in many games and talks ("Building a Better Jump", GDC 2016).
- **Heavier on the way down:** Super Mario Bros. triples gravity after the top of the jump (quoted from *Game Feel*, Swink 2008), which gives a sense of weight. Celeste does the opposite near the very top: it halves gravity at the peak to give a moment more control.
- **Variable height:** letting go of the jump key early cuts the jump short (cut the upward speed, or use stronger gravity), so short taps give short hops.
- **Coyote time:** you can still jump a short moment after stepping off an edge. Celeste allows 5 frames, about 0.08 s at 60 fps.
- **Jump buffering:** a jump pressed shortly before landing happens on the exact frame you land.
- **Corner forgiveness:** a jump that clips a corner is nudged past it instead of stopping.
- **Values players choose** in a public tuning toolkit (GMTK Platformer Toolkit): coyote time and jump buffer around 0.1–0.2 s.

### How the game does it now

| Thing | Now | Sources | Verdict |
|---|---|---|---|
| Jump set by | speed 6.0 m/s, gravity 18 m/s² | height and time | change to height and time |
| Jump height / time to top | 1.0 m / 0.33 s (crouch jump 1.44 m / 0.40 s) | — | numbers are fine; the set-up is not |
| Gravity down vs up | the same | heavier down (Mario ×3), lighter at the peak (Celeste) | **missing** |
| Short and long jumps | always full height | let go early = shorter | **missing** |
| Coyote time | none: off the edge = no jump | about 0.08 s | **missing** (the climbing level is harder than it should be) |
| Jump buffer | none: pressed a moment early = lost | about 0.1 s | **missing** |
| Corner nudge | none | yes | missing (stops on the crate edge) |
| Start and stop | full speed in 0.06 s, stops at 25 % at once | quick, tunable | fine |
| Stuck keys | released on blur, tab change and right-click | — | fixed; better still: keep the set of held keys and rebuild the state every frame |

### What to change (in order)

1. **Jump by height and time** (normal 1.0 m / 0.33 s, crouch 1.4 m / 0.40 s). Fall gravity about 2× rise gravity, and half gravity in a small band around the top.
2. **Coyote time 0.1 s and jump buffer 0.12 s.** They are cheap and make the climbing level fair.
3. **Short taps give short jumps:** releasing the key while rising halves the upward speed once.
4. **Corner nudge:** if the head or feet catch an edge by less than about 15 cm, move the figure sideways past it.
5. **Hold-to-run stays,** but running starts after about 0.15 s of acceleration, so a quick tap still walks.

## How to check it (tests, so it stays right)

- **Foot sliding test:** in `verk`, walk and run each figure size and measure how far a planted foot moves while it is down. Target: under 2 cm per step.
- **Cadence test:** steps per minute at the player's walk and run speed must lie in 100–135 and 150–190.
- **Jump tests:**
  - the measured top height and time match the settings;
  - a jump pressed 0.1 s before landing happens;
  - a jump 0.08 s after leaving an edge happens;
  - the bot still completes every level.
- **Suggestion sheet:** add style F (from CMU data) next to A–E, so the choice is made by looking.

## Sources

- [Normal joint angles in stance and swing (table, PMC555760)](https://pmc.ncbi.nlm.nih.gov/articles/PMC555760/table/T3)
- [Lower-limb walking pattern](https://www.wikipedia.com/wiki/Lower-limb_walking_pattern)
- [Gait ranges of motion (PMC2725196)](https://pmc.ncbi.nlm.nih.gov/articles/PMC2725196/table/T3)
- [The gait cycle (University of Geneva chapter)](https://access.archive-ouverte.unige.ch/access/metadata/33e83496-5901-4759-a16c-602edc899d3c/download)
- [Walk cycle: contact, down, passing, up, timing (Autodesk)](https://download.autodesk.com/us/3dsmax/2011/help/files/WS1a9193826455f5ff-e569a012180ce589112eb.htm)
- [12 steps to a walk cycle (Pluralsight)](https://www.pluralsight.com/blog/tutorials/12-steps-walk-cycle-animation)
- [Walk cycle assignment: no sliding feet, arcs (University of Washington)](https://courses.cs.washington.edu/courses/cse459/19au/assignments/assignment_5)
- [Cadence 100 and 130 steps/min (CADENCE-Adults)](https://pmc.ncbi.nlm.nih.gov/articles/PMC6337834)
- [Cadence and speed (Springer)](https://link.springer.com/article/10.1186/s12966-019-0769-6)
- [Running cadence 150–190 (Nike)](https://www.nike.com/vn/a/what-is-cadence-running)
- [How to rig a cut-out character (Toon Boom Harmony)](https://docs.toonboom.com/help/harmony-24/advanced/getting-started/character-building.html)
- [Cut-out animation (Godot)](https://docs.godotengine.org/en/3.5/tutorials/animation/cutout_animation.html)
- [Joints in digital cut-out animation (Adobe community)](https://community.adobe.com/questions-540/types-of-joints-used-in-digital-cutout-animation-106544)
- [Mixing frame-by-frame and rigged animation, circular joints (Motionographer)](https://motionographer.com/2023/03/21/7-ways-to-mix-frame-by-frame-and-rigged-animation)
- [Fix foot sliding with speed planting (Unreal Engine)](https://dev.epicgames.com/documentation/unreal-engine/fix-foot-sliding-with-ik-retargeter-in-unreal-engine)
- [The right foot in the wrong place (SIGGRAPH 2021)](https://history.siggraph.org/wp-content/uploads/2022/06/2021-Talks-Heuvel_The-Right-Foot-in-the-Wrong-Place.pdf)
- [CMU Graphics Lab Motion Capture Database](https://mocap.cs.cmu.edu/resources.php)
- [CMU mocap as BVH, usage rights (cmubvh)](https://github.com/Shriinivas/cmubvh)
- [CMU data: copy, modify, use in sold products (FAQ quoted)](https://rancidmilk.itch.io/free-character-animations)
- [Celeste & forgiveness (Maddy Thorson)](https://maddymakesgames.com/articles/celeste_and_forgiveness/)
- [Celeste coyote time: 5 frames (Celeste wiki)](https://celestegame.fandom.com/wiki/File:Wave_hyper.gif)
- [Kinematic jump formulas (GDQuest)](https://www.gdquest.com/library/kinematic_jump_formulas)
- [Designing platformer controls, Building a Better Jump, Mario's apex gravity](https://traversingvirtual.blogspot.com/2024/07/designing-platformer-player-controls.html)
- [Behind the code: designing Raz's jump (Double Fine)](https://www.doublefine.com/news/devin-article-raz-jump)
- [GMTK Platformer Toolkit, players' settings](https://gmtk.itch.io/platformer-toolkit/comments?after=201)
