# Palm fronds: a trunk with no branches under a rosette of arching pinnate fronds (D-083)

The system: the `Palm` preset (`src/presets.rs`) and how a leaf is drawn (`LeafStyle`, `build_foliage` in
`src/foliage.rs`). Iteration 19's look at the twenty mature presets (`docs/loop-log.md`) found that the palm is the one
that does not read as its species at all: seven skeleton nodes, six hair-thin sticks of wood about 3.6 m long, each
with a single oval card at its end (`mature_palm`: 108 foliage vertices, 96 triangles). Beside it the redwood, the
birch, the Japanese maple and the bonsai are thin, but they are recognisably those trees; the palm is not a palm.
The cause is the leaf, not the wood: a palm's leaf is a frond, a metre-wide feather of two hundred leaflets, and no
oval card is one.

## Sources

- Botanical (architecture): de Reffye, Edelin, Francon, Jaeger and Puech 1988, "Plant Models Faithful to Botanical
  Structure and Development", SIGGRAPH 88 (`10.1145_378456.378505`, in the corpus, read this pass), on Halle, Oldeman
  and Tomlinson's architectural models.
- Botanical (species): Missouri Botanical Garden, Plant Finder, *Cocos nucifera*
  (<https://plantfinder.mobot.org/PlantFinderDetails.aspx?taxonid=276638>, read this pass).
- Shipping games (middleware): the SpeedTree Modeler manual, "Frond generator" and "Frond generator properties"
  (<https://docs.unity.com/en-us/speedtree-modeler/10/frond-generator.md>, read this pass), and Akenine-Moller et al.,
  *Real-Time Rendering*, 4th ed. (`book_real_time_rendering_4th_akenine`, in the corpus), on how SpeedTree draws
  leaves.
- Technical: the same book, 6.6 (alpha-tested cutouts and alpha to coverage "for overlapping grassy fronds"); this
  crate's own `foliage.rs` (a leaf card is cut into the geometry, there is no alpha mask) and `lod.rs`.

## Craft principle

A palm is a monopod: one trunk, no ramification, and everything that carries leaves is the crown at the top of it.

> "in Corner's model (see Figure 6), there is one order 1 axis and no ramification at all. These plants are
> monopods; examples include coconut trees (see Photo 8) and date palm trees (see Figure 16)."

(de Reffye et al. 1988, citing Halle, Oldeman and Tomlinson's "only 23 different architectural types".) What the
crown is made of, the Missouri Botanical Garden says in one sentence:

> "This is a single-trunked palm with a branchless, often-curved, light gray trunk which is swollen at the base and
> topped by a crown of pinnate, downward-arching, green fronds (to 15-20' long)."

and gives the size: 50 to 100 feet tall, 20 to 40 feet across. Four things follow for a model:

1. **The trunk is bare** to its top: no branch, no leaf, a flared base, a slight curve.
2. **The crown is a rosette** of twenty or so fronds that leave the top of the trunk all round, the youngest standing
   up in the middle, the oldest hanging.
3. **A frond is one leaf**, pinnate: a midrib that **arches down** under its own weight, with a row of narrow
   leaflets down each side. The silhouette of a palm is its fronds' feathers; a card of any outline is not it.
4. **The crown is narrower than the tree is tall**: 20 to 40 feet across on 50 to 100 feet, about 0.4.

This crate's palm (0.48.0) had the first point only. Its six sticks were `branches` 8 per metre over 13 percent of a
6 m trunk, and the second to fourth points failed: a handful of sticks, not a rosette; an oval card on each, not a
frond; the card stood out from its stick the way a flag does, nothing arched.

## How shipping games do it

SpeedTree, the middleware most shipping games take their vegetation from, has a **Frond generator** for exactly this:

> "The Frond generator creates a mesh that lies along a branch spine. ... Fronds are commonly used to create palm
> leaves, ferns, and other foliage that needs to follow a curved spine."

A frond is not a leaf scattered on a branch: it is a mesh that follows the branch's spine, so a palm is a branch
(the petiole and midrib) that curves under **Forces** (gravity), and the frond is laid along the curve. The
generator's shape controls are the ones a palm needs: **Gravity** ("pulls the edges of both sides of the frond mesh
toward the ground"), **Fold** ("folds each side of the frond toward each other"), **Curl**, **Roll** ("rotates the mesh
around the parent spine") and a **Boundary** with a **Start** and an **End** on the spine (the leaflets need not
start at its base). Without a mesh it makes "a simple ribbon", and the frond's cost is set by how many segments the
spine has: "Length segments are controlled by the parent spine."

Why one mesh and not many cards: the book says what SpeedTree does with a crown that is many leaves,

> "To avoid overdraw, professional packages such as SpeedTree represent and simplify a model with large meshes of
> alpha-textured sets of leaves and limbs. While geometry processing then takes more time, this is more than offset
> by lower overdraw costs."

(Akenine-Moller et al., 6.6; the alpha-tested cutout and alpha to coverage it recommends "for overlapping grassy
fronds" are what a texture does for the shape that this crate cuts into the geometry instead.) A frond of two
hundred leaflets is the extreme case: drawn as one card per leaflet it is two hundred cards, or a transparent texture
and its overdraw; drawn as a frond it is a ribbon and two rows of narrow blades.

## Model adopted

A **new leaf style, `LeafStyle::Frond`**, and the palm preset built on it; no new numeric parameter.

- **The frond is one leaf.** `FoliagePlacement::TerminalBranches` with `LeafOrientation::FollowBranch` already puts one
  leaf on the end of each branch, so a palm is a trunk with a rosette of short branches (the petioles, about a metre of
  wood: `branches.length` 0.1 of the trunk) and a frond at the end of each: Corner's model, with the frond as the leaf.
- **Geometry.** The leaf's `size` is the frond's length and its `direction` the way it points (the other styles'
  `direction` is the way a card faces). A midrib of 14 segments (7 in the coarse levels of detail) bows down the way
  wood does here (`Node::axis`: the direction at fraction `t` loses `t^2 * bend * lever` of its vertical part, `lever`
  being its horizontal length): a frond that points straight up stays straight, which is the youngest one in the
  middle, and a flat one bows far, which is the oldest. A leaflet pair at each sample from the 12th percent of the
  length on, each a four-point lance (the shape a willow strand's leaf already is, `Lance`), longest near the middle
  (0.32 of the frond) and shortest at the ends, sweeping 55 degrees toward the tip and hanging 40 degrees under the
  frond's plane (Fold and Gravity in the manual's terms). The midrib is a ribbon of its own, tapering to the tip. Both
  sides are drawn, as every card is. About 160 triangles a frond in full detail, 84 in the coarse levels.
- **Placement and growth are the existing ones**: the leaf is born with its petiole and grows with it
  (`leaf_threshold`), so the crown opens in the years after the trunk tops out; the leaf's `rotation` (the roll about
  the frond) is the existing `rotation_variation`, near 0 so a frond's upper side faces up. Wind, flutter, seasons,
  snow, falling leaves, fire, the pool, the impostor and `GpuGrowth` all take a leaf mesh and need nothing new.
- **No scan, no veins**: the style is not leaf-shaped (`uses_scan`, `FloraUniform::new`), as `NeedleCluster` is not.

## Parameters

Design defaults: the sources give a size and a form, never an angle (a palm's leaflets sweep and hang by species and
age). Found by looking at renders from three bearings and from the ground, then at the ground-level crown from below
and above, with the sources' size and shape as the check; the constants of the frond are in `foliage.rs`
(`FROND_*`), the preset's are in `presets.rs`.

| Field | 0.48.0 | Now |
|---|---|---|
| `trunk.height` | 6.0 | 12.0 |
| `trunk.radius` | 0.35 | 0.28 |
| `trunk.taper` | 0.35 | 0.2 |
| `trunk.randomness` | 0.0 | 0.15 |
| `trunk.twist` | 0 | 20 |
| `branches.start` / `end` | 0.85 / 0.98 | 0.96 / 1.0 |
| `branches.density` | 8 | 44 |
| `branches.length` | 0.6 | 0.1 |
| `branches.angle` | 60 | 62 |
| `branches.radius_ratio` | 0.28 | 0.3 |
| `branches.up_attraction` | -0.2 | 0.3 |
| `branches.crown_angle_variation` | 0 | -3 |
| `branches.stiffness` | 0.5 | 1.0 |
| `foliage.style` | `SingleQuad` | `Frond` |
| `foliage.density` | 1.5 | 1.0 |
| `foliage.leaf_size` | 1.05 | 4.5 |
| `foliage.droop` | 0.4 | 0.5 |
| `foliage.rotation_variation` | 0.2 | 0.05 |
| `growth.branch_fraction` | 0.35 | 0.25 |
| `growth.leaf_threshold` | 0.5 | 0.1 |

## Validation targets

1. **Reads as a palm**: from 14 to 25 m, from three bearings and from the ground, a bare slightly curved trunk, a
   rosette of about twenty arching feathered fronds, the oldest hanging past the trunk's top; at the impostor's
   distance the same silhouette.
2. **Measured shape** (seeds 42, 1, 2, 3, 4): 12 to 30 fronds, at least 100 foliage triangles a frond (0.48.0: 16),
   the crown 0.4 to 1.0 of the tree's height across, no leaf below half the trunk's height, some frond hanging
   below the trunk's top.
3. **The frond itself**: a valid double-sided mesh with outward faces in both levels of detail; under 300 triangles;
   bows down the flatter it points and a vertical one stays straight; symmetric about its midrib.
4. **Cost**: the palm's level-0 triangles (0.48.0: 796 wood, 96 foliage) at most 3 000 wood and 4 000 foliage, so a
   palm costs about what the oak does and a tenth of what a card per leaflet did (27 000 foliage triangles in the
   prototype of that); the build probe under 1 ms; every other preset's meshes and the forest benchmarks within 5
   percent of the base's, the other presets' gallery pictures byte-identical.
5. **GPU growth** parity on the palm's scenarios; `grown_leaves_and_flowers_match_the_cpu_meshers` passes.
6. Same seed, same tree; the protected `palm_values` and `foliage_preset_palm` unchanged and passing.

## What great looks like

A coconut or date palm in a game: a tall, slightly leaning trunk, ringed and swollen at its foot, bare to the top;
at the top a crown of twenty fronds, the young ones stiff and upright in the middle, the older ones arching out and
over and the oldest hanging, each a feather with a visible midrib and leaflets that hang from it; from below the
crown a star of feathers against the sky, from above a rosette; moving in wind from the tips. It costs what an oak
costs.

## Deviations

- **A new leaf style is an addition to a public enum** (`LeafStyle::Frond`): semver-breaking for a caller that
  matches `LeafStyle` exhaustively (the crate is 0.x; the release is 0.49.0). The alternative that needs no code
  was prototyped first: leaflets as `AllBranches` cards on frond-shaped branches, which looked right and cost
  27 000 foliage triangles a palm (oak: 13 000), and which the protected `foliage_preset_palm` (palm placement is
  `TerminalBranches`, `leaf_size` over 0.5, `density` under 2) rules out in any case.
- The leaflets are flat blades with no fold along their own midrib (the manual's Fold acts on the frond's two
  sides, which the hang does); a coconut leaflet is folded into a V. One flat lance reads the same at the distances
  a game looks from.
- **The tree is 12 m, not 15 to 30**: the species' size is not the crate's scale (the oak is 8 m); a taller trunk costs
  nothing in triangles. The crown is about 0.8 of the tree's height across, where the species' is 0.4; its fronds are
  bowed at 1.8 and hang no further. Both are recorded as the owner's to change.
- **A sapling is still a pole until year four.** The growth model births a branch when the trunk reaches where it
  attaches (`growth.rs`), and a palm's crown attaches at the top; Corner's model has the crown terminal from the first
  year. Only the leaf's threshold could be moved by a preset (bare petioles for a year and a half before, half a year
  now). Terminal-crown growth is a change to the growth model and is the backlog's next item.

## Pending index

Hallé, Oldeman and Tomlinson 1978, *Tropical Trees and Forests* (the 23 architectural models) and Corner 1966,
*The Natural History of Palms*, are cited through de Reffye et al.; the Missouri Botanical Garden page and the
SpeedTree manual are web sources, not in the corpus. The corpus holds one palm-leaf paper (`10.1371_journal.pone.0140384`,
a physiology study), not used.

## Measured

Iteration 19, Apple M5 (Metal), shared with other sessions' builds (load 15 to 280), release binaries of the base (`0e51f9b`) and of this change, built into one target directory.

- **Shape.** Seeds 42, 1, 2, 3, 4: 12 to 30 fronds, every frond at least 100 foliage triangles, the crown 0.4 to 1.0 of the tree's height across, no leaf below half the trunk's height (the preset's tests). Seed 42: 22 nodes (one trunk node and 21 fronds), **2 164 wood vertices / 2 398 triangles** (677 / 796 before), **5 628 foliage vertices / 3 360 triangles** (108 / 96 before); level 1 540 wood and 672 foliage triangles (eight fronds), level 2 140 and 588 (seven). A frond is 160 triangles in full detail (14 midrib segments, 13 leaflet pairs, 56 + 104) and 84 in the coarse levels (7 segments).
- **Cost.** Build probe, best of 80 builds, base against this change: palm 0.031 ms -> 0.214 ms (the point of the change: 3 360 foliage triangles for 96); every other preset's median over six alternating runs within +3.1% of the base's (oak +3.1%, spruce +3.1%, maple +0.3%, willow +1.6%; a first single-run pass over all 20 presets ranged -13% to +13% by load alone). Forest benchmark, 3 runs each, medians of the per-run medians: `pool` 10 000 oaks 7.15 -> 5.29 ms/frame, `naive` 1 000 oaks 38.9 -> 39.7 ms (+2.0%), `gpu-live` 300 oaks 176.3 -> 173.2 ms (-1.7%): no regression over 5%. 10 000 pooled palms: 7.07 -> 5.87 ms; 300 `gpu-live` palms 170.9 -> 178.5 ms (+4.5%, one run each).
- **Gallery.** 536 scenarios (532 + `leaf_Frond` and `leafplace_Frond_*`), flags `-` in all 536, no `ERROR` or `panicked`. Below the caption (which carries the scenario count, 1/532 -> 1/536, so every file differs byte for byte), 509 of the 513 pictures outside the palm are identical to the base's, `stats.tsv` columns 1-9 are identical for all 513, and the 19 palm scenarios changed. The other four (`painterly_oak`, `painterly_maple`, `toon_oak`, `toon_maple`) differ between the two full runs and are the harness flake D-075 recorded on these scenarios before: rendered in one run by the base binary and by this one they are identical to each other and to this change's full run. Two runs of the palm scenarios are identical to each other and to the full run.
- **GPU growth.** The seven CI scenarios and the 19 palm ones, CPU against `--gpu` (`compare_gallery`): the CI seven are iteration 17's figures to the digit (mean of means 0.098, worst 0.201 of 255, `grow_oak_6`); the palm's worst is `pipeyoung_palm_5`, 0.252 of 255 (98.78% of pixels close), the rest at most 0.046. `grown_leaves_and_flowers_match_the_cpu_meshers` and `grown_wood_matches_at_every_age` (which sweeps the palm) pass.
- **Looks.** Seen at three bearings, from below and above, close (9 m), at levels 1 and 2, in the pool out to the impostor, in a 400-palm plantation, painterly and toon, dying, felled, with the crown opening from age 4.2 to 6.2: `docs/media/palm.jpg` is the base and this change side by side.
- **Levels of detail.** The full gate's `cargo nextest run` found what the targeted runs had not: `lod::tests::levels_get_cheaper_and_keep_the_crown` failed for the palm (level 1 reached 0.122 m past level 0's box, level 2 was 0.776 of its width along x, the test asks 0.9 to 1.1 and a centimetre). Two causes, both the frond's. The coarse midrib was an Euler walk of 7 steps instead of 14, and a walk along a curve that bows down ends higher the longer its steps (0.12 of the frond's length at 7 steps, 0.06 at 14): the coarse frond now takes every second sample of the full midrib, so it ends where the full one does. And a coarse level picks the leaves that reach furthest by their position, which for a frond is its base: the crown's extent is the fronds' tips, so `leaf_end` gives the tip and `Source::fit` scales a frond by `FROND_REACH` (1.1, the farthest any leaflet lies from the base as a share of the length, a test), not by its length. What remained, 0.049 m, was the widened leaflet pair at the tip, which has no stretch of midrib beyond it to stand for: it keeps the full leaflet's width. The test passes untouched; three more pin the pieces (the coarse frond inside the full one's box to a centimetre over five directions, the reach, the tip). Level 1 is now 540 wood and 672 foliage triangles (840 before), level 2 unchanged.
