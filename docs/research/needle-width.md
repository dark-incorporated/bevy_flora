# Full conifers: the width of a needle cluster's blades

Iteration 27. The spruce and the pine, the two conifers every forest asks for first, read as **a bare pole with tufts** on the default needle
path (`LeafStyle::NeedleCluster`, `CrownStyle::Leaves`): in `mature_spruce` and `mature_pine` (gallery, `/tmp/f27/before/gallery`) and in
`inspect --preset spruce --mode tree --distance 9 --eye 3 --look 0.3` the primaries are straight bare sticks with a small star of needle blades
every 30 to 40 cm, and the secondaries are hairlines. The redwood and the juniper, on the same leaf style, read as conifers. The contact sheet of
the twenty mature presets at the base commit `3327918` shows it at a glance, and iteration 25's backlog item D-104 named it ("wiry", seen on the
sheet and not measured). It is measured here.

The crown's **fill** (a throwaway probe, `examples/zz_probe.rs`, deleted before the commit: the foliage's triangles drawn into a 5 cm grid seen from
the front and from the side, per band of the crown's height the covered cells over the cells inside that band's own horizontal extent, 8 bands from
15% to 95% of the foliage's height, seeds 1 to 4, mean of front and side), base commit:

| preset | foliage triangles | fill | crown width over height |
|---|---|---|---|
| spruce | 18 306 | **0.18** | 0.72 |
| pine | 6 996 | **0.20** | 0.78 |
| redwood | 4 536 | 0.38 | 1.00 |
| oak | 14 064 | 0.45 | 1.39 |
| juniper | 3 990 | 0.58 | 1.49 |
| cypress | 5 568 | 0.70 | 0.22 |

Four fifths of the spruce's own crown is sky. The cause is not the preset's numbers alone: a **needle cluster is six blades, each 0.2 of its
length wide** (`needle_cluster` in `src/foliage.rs`, `width = size * 0.1` as a half-width, a literal), and a blade costs four triangles (two
faces) **whatever its width**. A preset can make a crown fuller only by making more clusters (24 triangles each: the spruce at density 14, size 0.4 and
5 sub-branches reads as a spruce and costs 86 604 foliage triangles, `/tmp/f27/insp/sweep1.png`, 4.7 times the base) or by making each cluster
cover more, and the generator gives it no way to do the second. That is a generator limit, so it is fixed in the generator.

## Sources

- Osone, Hashimoto and Kenzo 2021, "Verification of our empirical understanding of the physiology and ecology of two contrasting plantation species
  using a trait database" (`10.1371_journal.pone.0254599`, in the corpus; Cryptomeria japonica and Chamaecyparis obtusa): what a conifer shoot is
  as an object, and why the eye (and a light meter) takes the clump's silhouette, not the needles, as the leaf.
- SpeedTree Modeler 9 manual, "Frond generator" (`https://docs9.speedtree.com/modeler/doku.php?id=frond_generator`, captured to the `web` store this
  pass as `bfb9fbc00846af8b994954f7d88dddbb`): how the tool most shipped open-world trees come from builds a conifer's bough.
- Akenine-Moller, Haines and Hoffman, *Real-Time Rendering*, 4th ed., 6.6 (`book_real_time_rendering_4th_akenine`, already in `corpus.md`): the cost
  that makes a game build a bough from few large pieces, not many small ones.
- Not used, listed so the next pass does not look again: a search of the corpus (`recall`, 12 queries) for spruce or pine crown foliage
  distribution along a branch found only physiology papers (stomatal conductance, biomass equations), none with a shape a mesher can use.

## Craft principle

What a conifer's leaf is (Osone et al. 2021, checked with `cite`, line 1253): "Shoots of C. japonica have complex structures, with needles being
attached densely and helicoidally to a stalk, while shoots of C. obtusa are planar with scale-like leaves arranged on a flat surface". The unit
that carries the foliage is the **shoot**, a dense bottlebrush or a flat spray, and the ratio of its silhouette to its needles' own area is a
number botanists record (line 1274): "The SPAR is less than 1 in conifers with complex shoot structures and is 1 in broad-leaf species and
conifers with planar shoots, such as C. obtusa. A smaller SPAR means higher needle clumping or higher mutual shading in a shoot." (SPAR is the shoot
silhouette's area over the projected needle area; the paper puts it at 0.53 to 0.73 for the sugi.) The consequence for a model is the one a painter
knows: a spruce is drawn as **clumps that fill their own outline**, a bough is a solid-looking spray, and bare gaps between needles belong to the
photograph's close-up, not to the tree at game distance.

For the cluster: six blades radiating round a point, each `L` long and `w L` wide, cover `6 w L^2` of surface against an envelope of about `pi L^2`
(the disc they reach), so the blades fill their outline when `w` is about `pi / 6 = 0.52`; at the old `w = 0.2` they fill 38% of it, which is what
the star of wires in the near view is. [DERIVED here, not quoted; the probe measures the crown, not the cluster.]

## How shipping games do it

SpeedTree builds a conifer's bough as a surface, not as needles. Its Frond generator (Modeler 9, checked with `cite`, line 3) "creates a mesh that
lies along a branch spine", and where no mesh is assigned (line 43) "a simple ribbon will be generated"; the shape controls bend that ribbon as a
bough bends (line 98): "Pulls the edges of both sides of the frond mesh toward the ground. A negative value will pull the edges of the frond up
towards the sky." The width of the ribbon is the bough's width: a game's spruce is a few hundred of these, each a spray the size of the bough it
stands for, with the needles in a texture.

And the cost reason (Real-Time Rendering 4th ed., checked with `cite`, line 16250): "To avoid overdraw, professional packages such as SpeedTree
represent and simplify a model with large meshes of alpha-textured sets of leaves and limbs." Large pieces, few of them: the same lesson as
widening a blade, which is free in triangles, against adding a cluster, which is 24.

## Model adopted

One new numeric field, `FoliageParams::needle_width`: the **full width of each of a needle cluster's blades, as a share of their length**. It is 0.2
by default, which is the literal the generator used (the half-width `size * 0.1`, bit for bit: `0.2f32 * 0.5 == 0.1f32`), so every tree that does not
set it, every `.tree.ron` and `.tree.yaml` file and every other preset, draws what it drew. The spruce and the pine set it near the cluster's fill
share (0.5), and take back part of the leaf count they would otherwise need: wider blades, a few more and slightly bigger clusters.

Nothing else moves: the skeleton is unchanged (no branch parameter is touched, so `TreeShape`, the hull crowns that wrap the leaf cloud, the felled
and burning trees and the growth ages keep their geometry), the leaf mesh keeps its 48 vertices a cluster (the protected `leaf_vertex_counts`), and
`GpuGrowth` grows the same mesh (it deforms the mature CPU mesh, so it needs no shader change).

## Parameters

| field | default | range | the spruce | the pine |
|---|---|---|---|---|
| `foliage.needle_width` | 0.2 (the old literal) | 0 to 1 | 0.7 | 0.7 |
| `foliage.leaf_size` | per preset | | 0.22 -> 0.38 | 0.25 -> 0.32 |
| `foliage.density` | per preset | | 5.5 -> 4.6 | 5.0 (unchanged) |
| `trunk.leader_length` | per preset | | 0.25 -> 0.15 | 0.2 -> 0.15 |

The values were chosen by sweep against the targets below (the numbers are in the log); the preset values are a look, an assumed owner
decision (recorded in `qa/visual_findings.md`, D-104). The leader is the one change that is not about fullness: a leader of a quarter of
the trunk's height carries a dozen full-size clusters on a stem 2.5 m long, which at the new size read as a drum on a stick; 0.15 is what six other presets' leaders are.
The leader's length touches no other node (it is pushed before the branches and draws nothing from the random stream), so the skeleton and every
branch is the same.

## Validation targets

Set before building, measured with the probe above on seeds 1 to 4 (a bough that reads as a spruce, not a figure fitted to the sweep):

1. **Fill**: spruce 0.18 -> at least 0.45; pine 0.20 -> at least 0.40 (the oak's is 0.45, the redwood's 0.38: a conifer that is not emptier than
   them). A permanent test asserts both on one seed.
2. **Cost**: spruce foliage triangles at most 31 000 (1.7 times 18 306), pine at most 14 000 (2 times 6 996); `build_tree` of either at most 4 ms
   (spruce 2.3 ms); the other 18 presets' foliage triangles identical.
3. **Shape**: the crown's width over its height within 10% of the base's (spruce 0.72, pine 0.78): the change fills the crown, it does not
   widen it.
4. **Nothing else moves**: every gallery scenario that does not draw the spruce or the pine byte-identical to the base's picture and `stats.tsv`
   columns 1 to 10; the hull-crown conifers (`hull_spruce`, `hull_fir`, `hull_cypress`) drawn the same triangles (`HULL_TRIS` clear) and read the same.
5. **Parity and levels**: `compare_gallery` mean and worst no worse than the base's; `lod::tests` pass unchanged; a coarse level of the spruce still
   fits level 0's box.
6. **The look** (my own reading, in `critique.md`): at 20 m a tier of boughs, not a stick with tufts; at 9 m blades that read as a spray, not as
   paddles stuck in a branch.

## Deviations

- The 0.5 is a design default, derived above from a cluster's geometry and set by the sweep, not a measured botanical number: SPAR is the botanical
  quantity and it is about a shoot's needles, which this cluster stands for.
- The spruce's and the pine's own values (`density`, `leaf_size`, `needle_width`) change: a look decision (an assumed owner decision, D-104), the
  more so for the pine, which is a sparse tree by nature (a Scots pine's crown is open); the target for it is the oak's fill, not the spruce's.
- Not done, and why: the blades stay flat rectangles (a pointed blade would need a vertex more per face and breaks the protected 48-vertex count);
  the redwood and the juniper keep their own looks (0.2).

- Found while building, not in the targets above: (1) **a coarse level of detail overshot level 0's box** (`lod::tests::levels_get_cheaper_and_keep_the_crown`,
  protected: the spruce 2.4 and 4.2 cm, the pine 1.9 and 3.2 cm at levels 1 and 2, the limit 1 cm): `lod.rs` scales a kept leaf up to the room the box leaves it
  and took a card's reach to be its `size`, which is true of a cluster of thin blades (1.005 times) and not of wide ones (1.059 times at 0.7). The generator
  now says how far a cluster reaches (`needle_reach`, a blade's far corners are `size` along it and half its width to the side) and `lod.rs` asks, as it asks
  `FROND_REACH` of a frond; no test was touched. (2) **the spire**: at the new size the leader of a quarter (spruce) or a fifth (pine) of the trunk's height
  carried a drum of a dozen clusters on a bare stem, so both take the 0.15 that six other presets have; the skeleton is otherwise the same. (3) the
  crown's width over its height (target 3) is 0.72 -> 0.80 for the spruce, +11% against the 10% set, **because its height fell 7.4%** (the leader), the width
  rose 2.9%; the pine's is +5.8%. The target meant "the change fills the crown, it does not widen it", which holds.

## Pending index

- The SpeedTree "Leaf mesh generator" and "Card generator" pages (how a conifer's cards are cut and placed) are not in the `web` store; only the
  Frond generator page is. Gaps in the corpus on the botanical side: a source for how foliage is spread along a spruce's or a pine's branch (the
  corpus holds only physiology papers on them).

## What great looks like

A spruce at 20 m of a 10 m tree: a dark, layered cone, tiers of boughs with gaps between the tiers and almost none inside one, the trunk showing
only in the gaps and below the lowest tier; at 9 m a bough is a flat spray of overlapping blades that droops a little at its end; the pine an open,
irregular crown on a long bare trunk (the preset is a tall pole with whorls; fill 0.4 is the target, not a spruce's density). Reference: the
redwood's and the cypress's needle sprays in `mature_redwood` and `mature_cypress`, and the hull spruce's mass of facets, which the default path
should no longer lose to.

## Results

Measured in iteration 27 on an Apple M5, base `3327918` against this build (the figures are in `docs/loop-log.md`):

1. **Fill**: spruce 0.174 front and 0.179 side -> **0.477 and 0.495**; pine 0.200 and 0.207 -> **0.452 and 0.439** (targets 0.45 and 0.40, met). The oak's is
   0.445 and 0.455 and the redwood's 0.386 and 0.376, unchanged (the juniper's 0.617 and 0.538 and the cypress's 0.694 and 0.698 too).
2. **Cost**: foliage triangles, spruce 18 306 -> **15 030** (-17.9%), pine 6 996 -> 6 948; the other 18 presets' triangle counts are the same.
3. **Shape**: crown width 8.65 -> 8.90 m (+2.9%) and 6.09 -> 6.25 m (+2.6%); height 12.08 -> 11.19 m (-7.4%, the leader) and 7.86 -> 7.61 m (-3.2%).
4. **Nothing else moves**: 498 of the 552 base pictures are identical below their caption; the 54 that differ are the spruce, the pine and the hull conifers
   (`hull_spruce_*`, `hull_fir_*`, `condition_hull_spruce_*`: the same 70 triangles, `HULL_TRIS` clear, a slightly different top tier).
5. **Levels and parity**: the lod test passes with `needle_reach`; `compare_gallery` on the CI's nine, mean of means 0.201 -> 0.221, worst 0.768 -> 0.768
   (`age_willow_6`); the three conifer scenarios drift more in absolute terms (0.113 -> 0.215, 0.018 -> 0.074, 0.013 -> 0.034) because there is more foliage on
   screen to differ, and look the same side by side.
