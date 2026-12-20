# A leaf grows with its branch: leaves on a young shoot (`GrowthParams::leaf_threshold`)

The system: `node_leaf_scale` in `src/foliage.rs`, the one function that says how grown a node's leaves are at an
age (0 until the node's length `progress` passes `GrowthParams::leaf_threshold`, 1 once the node is grown). It feeds
`leaf_points_for_node` (the CPU mesh), `GpuGrowth` (`src/gpu/state.rs`, `leaf_scale` per node) and `TreeShape`
(`src/shape.rs`, the crown box a game reads), so the three agree by construction. Iteration 20 (`crown-lead.md`)
put a young tree's crown at the top of its stem and logged what that could not fix as D-086: a branch leafs only
when it is **half grown** (`leaf_threshold` 0.5), so the first two years of a ten-year tree are a fan of bare thin
spikes at the tip of a pole. The crown is there at year 0.6; the first leaf is not, in any preset that takes the
default, until year 1.9 at the earliest.

Measured on `main` (`3152699`, `build_tree` at each age, a throwaway probe `examples/zz_probe.rs`, deleted; the age
of the first leaf in steps of an eighth of a year, and the foliage triangles of the tree at ages 3 and 4):

| preset (leaf_threshold) | first leaf at 0.5 | at 0.15 | at 0.0 | leaf triangles at age 3, 0.5 -> 0.0 | at age 4 |
|---|---|---|---|---|---|
| oak | 2.375 | 1.250 | 0.625 | 1 696 -> 2 208 | 2 976 -> 4 704 |
| maple | 2.375 | 1.125 | 0.625 | 2 176 -> 3 360 | 4 672 -> 6 912 |
| willow | 2.375 | 1.125 | 0.625 | 860 -> 1 724 | 2 736 -> 3 884 |
| apple | 2.875 | 1.625 | 1.125 | 400 -> 1 392 | 2 048 -> 4 112 |
| cherry | 2.625 | 1.500 | 0.875 | 640 -> 1 184 | 1 504 -> 2 784 |
| pine | 2.625 | 1.375 | 0.875 | 936 -> 2 256 | 3 216 -> 4 536 |
| birch | 3.375 | 2.125 | 1.625 | 0 -> 704 | 544 -> 2 016 |
| poplar | 2.875 | 1.875 | 1.500 | 448 -> 17 184 | 9 440 -> 25 408 |
| redwood | 3.375 | 2.125 | 1.625 | 0 -> 984 | 696 -> 1 896 |
| cypress | 3.125 | 2.125 | 1.750 | 0 -> 816 | 504 -> 2 104 |
| bonsai | 5.500 | 4.750 | 4.375 | 0 -> 0 | 0 -> 0 |
| baobab, dragon tree | 9.0, 7.25 | 8.25, 6.6 | 7.9, 6.4 | 0 | 0 |

(spruce 0.15 by preset: first leaf 1.5; palm 0.1: 4.125, pinned by a protected test; every mature tree has the same
triangles at every threshold.) A sapling of the nine broadleaf and conifer presets at the top of the table has no
leaf for a quarter of its life, whatever its crown does.

## Sources

- Botanical (architecture and phenology): Roggy, Nicolini, Imbert, Caraglio, Bosc and Heuret 2005,
  `10.1051_forest:2005048` (the stages of a young tree, read for `crown-lead.md`, whose first stage is the one this
  change draws); Fernandez-de-Una, Aranda, Rossi, Fonti, Canellas and Gea-Izquierdo 2018, Tree Physiology,
  `10.1093_treephys_tpy041` (when leaf development ends); "A phenological timetable of oak growth under
  experimental drought and air warming", PLoS ONE, `10.1371_journal.pone.0089724` (a young oak forms several
  flushes a season, more than an older one).
- Shipping games (middleware): the SpeedTree Modeler manual, "Leaf mesh generator properties", Growth, Timing
  (<https://docs.unity.com/en-us/speedtree-modeler/10/leaf-mesh-generator-properties>, read in full on 2026-12-19; the
  page is not in the corpus). Epic Games' Procedural Vegetation Editor (Grower, Foliage; read for `crown-lead.md`).
- Technical: Lengyel, *Voxel-Based Terrain for Real-Time Virtual Simulations* (2010), `transvoxel_dissertation_lengyel2010`
  (the price of very small triangles); this crate's own `src/gpu/state.rs`, `src/shape.rs` and
  `src/foliage.rs::node_leaf_scale`, the single source of a node's leaf scale for the CPU, the GPU and the gameplay
  boxes.

## Craft principle

A young plant carries leaves on the shoot it is growing, from the first. Roggy et al. list the first stage of a canopy
tree's development:

> "Stage 1: seedlings with unbranched main stem (order 1 axis, A1) and simple leaves on the last nodes."

The leaves are on the **last nodes**, the growing end of the shoot; there is no stage in which the end of a growing
shoot is bare while the shoot is half made. And they are not at full size: a leaf's development has a start and an
end, and the end is "recorded as completed when most leaves and needles were mature, i.e., fully unfolded and
dark-green coloured" (Fernandez-de-Una et al., Tree Physiology). Between the two a leaf is growing, with its shoot.
A young oak is also the most leaf-forming oak: "the mean number of flushes per tree decreased from 2.4 in 2007 ...
to 2.1 in 2008 and to 1.5 in 2009 ... indicating an age effect on the capacity of oaks to form several flushes
within a growing season" (PLoS ONE `10.1371_journal.pone.0089724`): a young tree is always flushing, not waiting
for its shoots to be half made. A leaf that waits until its branch is half grown is the model's artefact, and it is
the whole of what the crown lead could not fix.

## How shipping games do it

SpeedTree's modeler, which most open-world titles ship their trees with, gives every leaf a **start** relative to
its parent in its growth animation, and names the synchronised start as a style of its own:

> "Parent: The growth of this leaf will be based on the growth of the parent. A Start % of 0.0 means start when the
> parent starts, 1.0 means start when the parent ends."

> "Parent's start and end: The growth of this leaf will start and stop in perfect synchronization with its parent."
> (Leaf mesh generator, Growth, Timing, Style)

and its other style, "In place: The leaf will start growing exactly when the parent is long enough to reach its
starting point in the fully grown model", is the pre-lead model of this crate's branches (the leaf waits for the
wood). This crate's `leaf_threshold` is SpeedTree's Start % of the **Parent** style: the share of the parent's
growth at which the leaf starts. 0.5, the default until now, is the middle of that range; **0.0 is "Parent's start
and end"**, a leaf that is born with its branch and is full when the branch is, the one a growth animation of a
young tree wants. SpeedTree also gives a leaf its own size curve over its growth time ("Size: This curve controls
how the size increases over the course of the leaf's growth time", Transitions) and, for the variety a crown
needs, an Offset: "the earliest any leaf will start is when it was supposed to, but some will be delayed". This
crate already has the variety (each leaf of a branch is born at its own length, `leaf-ease-in.md`) and the easing
(smoothstep per leaf).

## Model adopted

No new field and no new code path: **`GrowthParams::leaf_threshold` defaults to 0.0** instead of 0.5. A node's
leaves are then there as soon as the node is, at the node's share of growth (`node_leaf_scale` = `progress`), and
full when the node is grown. The leaf's size is continuous in age from nothing (a node is dropped at `age <= birth`
and its first leaf is at `progress` of a leaf's size), the number of leaves is still the length-driven count of
`add_distributed_leaves` with each leaf easing in at its own turn, and the mature tree is the same node for node
and leaf for leaf (progress is 1 and the threshold drops out).

- `leaf_threshold` stays a parameter, so a species or a file can still delay its leaves (a `.tree.ron` with
  `leaf_threshold: 0.5` is the old look to the leaf; one without the field reads the new 0.0). 1.0 still means "only
  when grown" (`extreme_lateleaves_6`).
- The palm keeps its 0.1: a frond leafs as soon as it has begun to grow, and the palm is a bare pole until the trunk
  tops out at year four whatever the leaves do (`the_palm_opens_its_crown_in_the_years_after_the_trunk_tops_out`,
  protected, passes at 3.875 for the first frond). The spruce's 0.15 is the value its preset set for exactly this
  look when the default was 0.5; the default no longer needs it, so the spruce takes the default.
- Terminal-branch and tip-cluster presets (birch, poplar, redwood, cypress, baobab, dragon tree, bonsai) leaf only on
  the twigs that stay terminal at maturity, and those twigs are born late; they gain by the same change (the birch's
  first leaf 3.375 -> 1.625, the redwood's 3.375 -> 1.625) and are still sparse young: that is their architecture
  and the next item, not this one.
- `GpuGrowth` needs no change of its own: it reads `node_leaf_scale` for each node (`gpu/state.rs`) and the
  per-leaf flush in its vertex stage, so the GPU draws what the CPU builds; `TreeShape`'s crown box reads the same
  function, so a game's idea of a young tree's crown is the one drawn.

## Parameters

`GrowthParams::leaf_threshold` (existing, `limits.rs` row 0 to 1): default 0.5 -> 0.0 (a design default, recorded as
D-086's applied decision), the spruce's explicit 0.15 removed, the palm's 0.1 kept. Nothing else moves.

## Validation targets

1. A mature tree is bit for bit what it was: `stats.tsv` columns 1-10 of every `mature_*` and `seed_*` scenario, and
   their pictures below the caption, are identical; the wood of every scenario (columns 4-6) is identical, only the
   foliage of a tree younger than its maturity changes.
2. The first leaf of a ten-year tree: every preset that takes the default has it within a branch's own birth plus
   an eighth of a year (the oak at 0.625, not 2.375), and the oak, maple, willow, apple, cherry, pine and spruce
   are in leaf by year 1.25 of 10.
3. No leaf pops and none disappears: `a_leaf_that_appears_grows_from_nothing` (a leaf is under a tenth of its size at
   first sight and moves under 0.3 between two steps of 0.01 year) and `leaves_never_disappear_as_a_tree_ages` pass
   unchanged.
4. No new mesh flag in 539 scenarios; no `BELOW_FLOOR`, no `INSIDE_OUT`.
5. `compare_gallery` CPU against `--gpu` on the CI seven no worse than iteration 20's after-values (mean of means 0.169,
   worst 0.567); the full gallery within the CI limits.
6. The build probe: `build_tree` at age 4 no more than 5% slower per preset beyond noise (more leaves exist younger);
   the forest bench does not move (every pool and forest tree is mature).
7. A young tree's `TreeShape` crown box contains its leaves (it reads `node_leaf_scale`): a test that fails if the
   box and the drawn leaves ever disagree about a young tree's leaves.

## What great looks like

A planted sapling is a stem with a small leafy tuft at its tip by its first year, a tuft that grows into a crown as
the tip rises: no season of bare spikes, no leaf that waits for its twig to be half made, and no jump when the
leaves come (every leaf is born at nothing). A growth clip of a maple starts with leaves in the first second, not in
the fourth. The mature tree is the same.

## Deviations

- **Design default.** The leaf grows linearly with its branch from the branch's first moment (SpeedTree's "Parent's
  start and end"). Real leaves expand faster than their shoots lengthen and a shoot's youngest leaves are the
  smallest; the linear ramp over the whole of the branch's growth is simpler and keeps the crate's one-parameter
  rule. A species that wants its leaves later sets `leaf_threshold`.
- The default changes the look of every preset that takes it at every age under maturity; an old `.tree.ron` or
  `.tree.yaml` that omits the field takes 0.0, one that lists it keeps its value. Recorded as an assumed owner
  decision (D-086), with the old look one number away.
- The spruce loses its explicit 0.15 (a preset literal), a design change recorded with the default.
- **GPU parity moves the wrong way (validation target 5 not met).** The CI seven, CPU against `--gpu`: mean of means
  0.169 -> 0.222, worst 0.567 -> 0.768 (`age_willow_6`), still inside `compare_gallery`'s limits (mean 2.5, close 92%:
  worst 96.7%). The wood is identical and the amplified difference image is scattered leaf specks, thin ones (the
  willow's strands). The leaves are in the same places: `grown_leaves_and_flowers_match_the_cpu_meshers`, which holds
  every leaf and flower vertex of every preset at seven ages to the CPU mesher's, passes at the new default, so the
  cause is not a position. More leaves are drawn at young ages and the difference grows with their number (the
  triangles at `age_willow_6` rose 28%, the difference 35%), which is what a fixed per-leaf drift would do; what the
  drift is, is not found (iteration 20's backlog item 5, "GPU against CPU for a young willow", stays open [INFERENCE:
  a sub-millimetre shift of a sliver-thin lance moves many pixels]).
- **A young tree costs more to build (validation target 6 not met as written).** `build_tree` at ages 2 to 4 takes 10
  to 70% longer for the presets that gain leaves (poplar at age 3: 0.73 -> 2.52 ms, 448 -> 17 184 leaf triangles),
  because it has leaves to build that it did not have (about 0.1 to 0.14 microseconds per added foliage triangle in
  the oak and the poplar); a grown tree costs what it did. A pool, a forest and a clip's last second are mature
  trees and do not move.
- **The crown box.** Validation target 7 failed first: `TreeShape` spanned only the tip of a terminal branch, while
  its leaves sit on its last fifth (`TERMINAL_LEAF_SPAN`). The box now spans that stretch (D-087, a bug that was
  latent at the old default: a birch at age 2.5 with `leaf_threshold` 0.25 already missed its leaves).

## Pending index

- A paper on leaf expansion kinetics against shoot extension in saplings (leaf area per shoot length over a flush)
  that the corpus lacks: `discover providers` answered with orchard-crop and gas-exchange papers only (Semantic
  Scholar rate-limited the call), so nothing was acquired this pass. Halle, Oldeman and Tomlinson 1978 (listed as
  pending in `palm-fronds.md`) and Corner 1966 remain pending.
- `10.1093_treephys_tpy041`: the sentence before the quoted one ("Leaf development was considered to start with
  budburst") is lost by the converter (a figure caption runs into it), so `leaf-ease-in.md`'s longer quote cannot be
  re-verified with `cite`; only the half quoted here is.
