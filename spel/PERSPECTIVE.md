# Perspective and draw order: rulebook for the game

As of 2026-12-08. Written from a research report on draw order without a depth buffer (sources at the end).

## Summary

Never sort the world by one depth number. For each pair of objects that overlap on screen, find a plane that separates their 3D boxes; the object on the camera's side of that plane is drawn later. Put these "draws before" pairs in a graph and sort it topologically every frame. This is exact for boxes that don't intersect and for figures that face the camera, and it fixes the three bugs we hit:

1. The crate beside the house was drawn on top from every side, because its front face was a few cm nearer (one depth key).
2. The goal flag was drawn as a HUD overlay, so it showed through the house wall when the camera was below the roof.
3. Figures standing on a box were hidden behind the box's front face.

Our quick fixes (nearest-point distance for blocks, the flag moved into the world) are heuristics. They work for the current climbing level, but can fail for other box sizes and placements. The exact method below replaces them.

## Perspective basics

- **The horizon is at camera height.** The camera looks straight ahead, so the horizon is the horizontal line through the screen centre, and the single vanishing point sits on it.
- **Above eye level you see the bottom of a thing, below eye level its top.** A roof is visible only when the camera is higher than the roof. A box that crosses the horizon shows only its front (and one side).
- **Front and back faces stay rectangles.** All depth edges run toward the vanishing point. Boxes to the right of the vanishing point show their left side, and boxes to the left show their right side.
- **Top faces shrink fast.** A top face's height on screen falls toward zero as the roof nears eye level, and with the square of the distance. The renderer computes it; art must never paint a fixed top or a "3/4 view" into a box.
- **Visible faces of a box.** The camera C sees a face exactly when it is on that face's outer side: front if C.z is in front of the box, top if C.y > top, bottom if C.y < bottom, left if C.x < left side, right if C.x > right side. Faces of one box never overlap each other on screen, so their order inside the box does not matter.
- **Figures are flat cut-outs facing the camera.** They are placed and sorted by the ground-contact point at the bottom centre (the feet).

## Draw order algorithm

**The pairwise test (two boxes A and B that don't intersect).** For each axis x, y, z:

- If A lies entirely on the low side and B on the high side of the axis, look at the camera's coordinate on that axis:
  - camera on B's side → B can hide A, never the reverse → **draw A first**
  - camera on A's side → **draw B first**
  - camera inside the gap between them → neither can hide the other → **no constraint**
- If no axis separates them, they intersect. Use a fallback: compare footprint centre depth or nearest-point distance, and log it in debug builds.

Two figures (both facing the camera) are always separated by a plane of constant depth, so sorting figures among themselves by feet depth is exact. A figure against a box is a box with almost no depth, so the same test applies. Use the figure's physical footprint and height for its box, not the padding of the art.

**The scene sort.**

1. Collect everything that has a world position: boxes, figures, flags, items, trees.
2. Broad phase: only pairs whose screen rectangles overlap get tested (a screen grid, or sweep-and-prune). Non-overlapping pairs need no constraint, and adding one can create false cycles.
3. Build the graph: one edge per pair that the test orders.
4. Sort it with Kahn's algorithm, taking the farthest ready object first, so equal cases are stable and deterministic.
5. Emit the objects in that order; in SVG, later in the document means on top.
6. Append screen-space UI last.

**Why not an ordinary sort.** "Is behind" is not transitive between boxes of different sizes, so a comparison sort can give wrong results. A topological sort only respects the pairs that actually matter.

**Cycles.** Three boxes can hide each other in a ring even without intersecting. Example: two stacked tables offset from each other, with a figure between them.

- Detect them: Kahn's queue empties early, or Tarjan's algorithm finds strongly connected components.
- Break them deterministically: draw the farthest remaining object first, and log the scene.
- Prevent them by design: split long or L-shaped objects (long walls, houses with porches) into smaller boxes, no longer than about twice the typical neighbour.

They are rare with blocky objects that don't rotate and collision that stops things overlapping.

**Cost.** With a broad phase, the number of tested pairs grows with real overlaps, not with all pairs, so a few dozen boxes and hundreds of figures are cheap. Building the SVG string is likely to cost more than the sort.

## Objects standing on objects, and what goes on top

- **No special case for things on top.** A figure, flag or crate standing on a box gets its own box whose bottom is exactly at the parent's top. The test then gives the right answer every frame:
  - camera above the roof → the child is drawn after the box
  - camera below the roof → the box is drawn after the child, and its wall hides the child's base
- **Never add a fixed "child always on top" rule.** It is only true when the camera is above the parent, and forcing it creates cycles.
- **An object made of several parts is one node in the sort,** with a fixed order inside it: body → held item → hand, or pole → flag cloth.
- **Fixed layers:** sky → ground → sorted world → screen UI. Nothing with a world position may go in the UI layer. A goal marker that must be seen through walls is a separate screen-edge indicator, never the world flag drawn on top.

## Checklist for every new object type

1. **Sorted or UI.** Anything with a world position goes through the depth sort; only screen-space UI (text, crosshair, menus) is drawn after it.
2. **A physical box.** Every world type returns a box for the volume it occupies (footprint × height), not the art's bounding rectangle. A figure is a thin box at its feet depth, from feet to head; an item on the ground is a thin box resting on what it lies on.
3. **Resting objects sit exactly on their support.** The child's bottom equals the parent's top; there is no fixed parent/child order.
4. **No single depth number for boxes.** A number is only allowed as a tie-break inside the topological sort, or between two figures.
5. **Sort boxes don't intersect.** Collision uses the same volumes. Long or L-shaped things are split.
6. **One node per multi-part object,** with a fixed order inside.
7. **Only the visible faces of a box are drawn,** chosen by the camera-side test, and clipped at the near plane before projecting.
8. **Cycles are logged, not crashes.** They are broken deterministically, and the scene goes into the regression tests.
9. **The order depends only on the scene and the camera.** Not on spawn order, hash-map order or the previous frame.

## Automated tests to catch draw-order bugs

1. **Reference test (the most valuable).** Generate random scenes of non-intersecting boxes and figures and random cameras: below, at and above box tops, and on both sides of each gap.
   - At a grid of screen points, find the topmost object in our draw order.
   - Compare it with a ray cast from the camera through the same point to the nearest box hit; that is what a depth buffer would show.
   - Expect zero mismatches, except in scenes flagged as cycles. This runs headless with `cargo test`.
2. **Pair rules.** A test never says both "A before B" and "B before A". The output order respects every edge, and it is unchanged when the input is shuffled.
3. **One regression scene per past bug, swept over cameras.**
   - Crate beside house, with the camera on both sides of the gap.
   - Flag on a roof, with the camera below, at and above roof height.
   - Figure on a box, with the camera above it.
4. **SVG structure test.** Check element order in the output. For example, the flag comes after the house exactly when the camera is above the roof and they overlap on screen, and the UI group contains nothing with a world position.
5. **Flicker test.** Move the camera in small steps. The order may only change when the camera crosses a separating plane of an overlapping pair.

## Recommendation and plan for our game

1. **Replace the single depth key in `bild::rita`** with the pairwise box test, a screen-rectangle broad phase and Kahn's topological sort. Every drawn thing gets a physical box: blocks, figures, things, items, the flag. This is exact for our objects and fixes bugs 1–3 by construction.
2. **Add the reference test and the three regression scenes to the build chain,** next to the flicker test.
3. **Split long geometry when it is placed,** such as houses with porches and long walls. It is cheaper and more predictable than handling cycles at run time.
4. **Fallbacks, only inside the sort:** figure against figure by depth, intersecting pairs by nearest-point distance, cycles broken farthest-first and logged.
5. **If the world gets much more complex** (rotating camera, sloped roofs, many intersecting props), draw the world with a depth buffer (Canvas2D or WebGL) and keep SVG for the UI.

**Limits.** The method is exact only for convex volumes that don't intersect and for flat figures facing the camera. Sloped roofs, rotated props, or art wider than its sort box can still show errors.

## Sources

- [Newell, Newell & Sancha 1972, "A Solution to the Hidden Surface Problem"](https://dl.acm.org/doi/10.1145/800193.569954)
- [Newell's algorithm (overview)](https://en.wikipedia.org/wiki/Newell%27s_algorithm)
- [Visible surface course notes (UIC)](https://www.cs.uic.edu/~jbell/CourseNotes/ComputerGraphics/VisibleSurfaces.html)
- [Shaun LeBron, "Drawing isometric boxes in the correct order"](https://shaunlebron.github.io/IsometricBlocks/)
- [Bannalia, "Filmation math" (2008)](http://bannalia.blogspot.com/2008/02/filmation-math.html)
- [Andrew Russell, "How 2.5D sorting works in River City Ransom: Underground" (2016)](https://andrewrussell.net/2016/06/how-2-5d-sorting-works-in-river-city-ransom-underground/)
- [Philip Rideout, "Split-free occlusion sorting" (2019)](https://prideout.net/blog/occlusion_sorting/)
- [Handmade Hero, day 311](https://guide.handmadehero.org/code/day311/) and [day 312](https://guide.handmadehero.org/code/day312/)
- [Topological sorting](https://en.wikipedia.org/wiki/Topological_sorting)
- [Unity Sorting Group](https://docs.unity3d.com/6000.0/Documentation/Manual/sprite/sorting-group/use-sorting-groups.html)
- [SVG 2 rendering model (painter's model, document order)](https://w3c.github.io/svgwg/svg2-draft/render.html)
- [Horizon line and eye level](https://perspectivegrid.io/tutorials/horizon-line-eye-level/)
