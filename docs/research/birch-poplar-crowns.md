# Birch and poplar: crowns that read as the species

Iteration 28. D-103 (iteration 25, "[INFERENCE, not probed]: a pole with a scatter of leaf cards") is probed here. On the contact sheet of
the twenty mature presets at 20 m (every tree zoomed to the same share of the frame, `inspect --mode tree --constant-size 0.7 --distance 20`,
base commit `51f71a3`) the birch and the poplar are the two broadleaves that do not read as themselves: the **birch is a bare pole for its lower
half with a small tuft of leaves on wires at the top**, and the **poplar is a column of separate leaf clumps on a grey trunk with a bare stem and a
detached tuft at its top**. The maple, the willow, the apple and the cherry read; the oak is sparse and reads.

Measured with the iteration 27 probe (a throwaway `examples/zz_probe.rs`, deleted before the commit: the foliage drawn into a 5 cm grid from
the front and the side, per band of the crown's height the covered cells over the cells inside that band's own horizontal extent, eight bands from
15% to 95% of the foliage's span, seeds 1 to 4; and three new numbers: the lowest leaf vertex as a share of the tree's height, the crown's width
over its height, and the **largest vertical gap between consecutive leaf vertices** as a share of the height):

| preset | foliage triangles | fill (front, side) | width / height | lowest leaf | largest gap in the leaves |
|---|---|---|---|---|---|
| birch | 6 648 | 0.422, 0.415 | 0.42 | **47% of the height** | 2.6% |
| poplar | 25 664 | 0.428, 0.420 | 0.19 | 15% | **6.2%** (0.85 m: the stem under the top tuft) |
| oak | 14 064 | 0.445, 0.455 | 1.01 | | |
| maple | 16 560 | 0.540, 0.545 | 0.84 | | |

The fill alone does not separate them (the birch's 0.42 is the oak's 0.445): the oak is a stocky tree whose sparse clumps are what an oak's
crown is made of at this size. What the birch lacks is a crown that starts where a birch's does and a twig mass that fills it; what the poplar
lacks is a mass to its columns and a top that joins them. The poplar is also the most expensive of the sparse trees on the sheet: 25.7k triangles,
1.8 times the oak's, for the weakest read.

## Sources

Three kinds, each checked with `cite` against the corpus (the passages are quoted below):

- **Botanical / model.**
  - Mizoue 2001, "Fractal Analysis of Tree Crown Images in Relation to Crown Transparency", *J. For. Plann.* 7, doi 10.20659/jfp.7.2_79 (in the
    corpus since 2026-10-12, first used here): the survey measure of how full a crown looks.
  - Gilman and Watson, *Populus nigra* 'Italica': Lombardy Poplar, UF/IFAS EDIS ENH-660, doi 10.32473/edis-st501-1993 (added to the corpus this pass):
    the species' size and crown.
  - Kull, Tulva and Vapaavuori 2003, "Influence of elevated CO2 and O3 on *Betula pendula* Roth crown structure", *Annals of Botany* 91,
    doi 10.1093/aob/mcg052 (added this pass): where a field birch's living crown starts, and that its shoots are dimorphic (long and short).
- **Shipping game.** The SpeedTree Modeler 9 manual's "Level of detail" page (captured to the `web` store this pass; see `## Pending index`):
  SpeedTree's dynamic LOD removes a crown's interior leaves, "other leaves also grow to maintain the tree's silhouette", and "Grow Scale" and
  "Jumble" are what keep "the 'fullness' of the tree". Fullness is an art target a game's trees are held to at every distance, and the lever a
  shipped tree pulls for it is the leaf's size, not only their number.
- **Technical.** Real-Time Rendering 4th ed. 6.6, as in iteration 27 (SpeedTree "represent[s] and simplif[ies] a model with large meshes of
  alpha-textured sets of leaves and limbs"): fewer, larger cards are the cheap way to a full crown; and this crate's own result of iteration 27: a
  leaf card costs the same triangles at any size, so a larger leaf adds fill and no triangles.

## Craft principle

What a crown looks like to an assessor is how much light passes through it. Mizoue 2001: "Crown transparency is defined as the relative amount
of light passing through the crown in comparison with fully foliated trees and is estimated in 5% classes between 0 and 100%", read from
photographs by "the percentage of pixel counts of the background white area against the total area" inside a polygon round the crown. That is
the fill this crate's probe measures, as one minus the transparency, within each band's own extent.

The poplar's size and shape, Gilman and Watson 2014: "Lombardy Poplar forms a slender column of many short, upward-pointing branches and can reach
40 to 60 feet in height with a spread of only 10 to 12 feet", with "Crown shape: columnar", "Crown density: moderate", "Texture: fine" and
"branches don't droop". Spread over height is 10/60 to 12/40: **0.17 to 0.30**; the protected `poplar_is_a_leafy_column` asks for under 0.3, and
the preset's 0.19 stays in it. The leaf is 2 to 4 inches long: the crown is a fine-textured column of many small leaves, which a card the size of
several of them stands for.

The birch's crown starts low. Kull, Tulva and Vapaavuori sampled field-grown silver birches, "5-8 m tall when the measurements were made", at
four positions in the crown, "one at the height of 1.5-2.5 m and the other amongst the lowest living branches (approx. 0.5 m from ground)": the
lowest living branches of that field birch are a tenth of the tree's height up the stem, where the preset's lowest leaf is at 47% of its height
(its branches start at 0.4 of the trunk and tip up). The same paper's subject, "shoot ramification (number of long and short daughter shoots)"
and "shoot dimorphism", is why a birch's crown is a mass of twigs and not a few wires: "Light-dependent changes in shoot growth and ramification
affect the vertical distribution of foliage and also the total leaf area index (LAI) in a canopy."

## How shipping games do it

SpeedTree's Games export holds a tree to its fullness through every level of detail: "During an LOD transition, parts of the tree will be removed
intelligently to reduce complexity but keep the transition seamless", "leaves not only shrink away but the leaves that stay will grow", and
"Using 'Grow Scale' and 'Jumble' are key to maintaining the silhouette and keeping the 'fullness' of the tree" (`web` store; see `## Pending index`
for the `cite` check). A shipped tree is a few hundred large leaf meshes, not thousands of small ones: the lever for fullness is the size of the
leaf and where it sits, and the count is what the frame pays for. This crate's `lod.rs` already does the same (a coarse level keeps the leaves that
reach furthest and scales them up to the crown's box).

## Model adopted

**No generator change; preset values only**, for the two presets (a look decision, an assumed owner decision recorded in
`qa/visual_findings.md` D-103). Every field is an existing `TreeParams` number.

- **Birch**: more primaries and more twigs on them, starting lower, with a leaf a little larger and a droop to the twig tips (a birch's
  branchlets hang): `branches.start`, `density`, `length`, `sub_branch_count`, `radius_ratio`, `gravity_strength`, `stiffness`, and
  `foliage.leaf_size` and `density`.
- **Poplar**: a larger leaf at a lower count (the same crown mass at fewer triangles), and a shorter leader whose top whorl reaches it, so the
  top tuft joins the crown (`trunk.leader_length`, `branches.end`).

## Parameters

| field | base birch | birch | base poplar | poplar |
|---|---|---|---|---|
| `branches.start` | 0.4 | 0.22 | | |
| `branches.length` | 0.35 | 0.45 | | |
| `branches.sub_branch_count` | 4 | 5 | | |
| `branches.radius_ratio` | 0.2 | 0.3 | | |
| `branches.gravity_strength` | 0.1 | 0.3 | | |
| `branches.stiffness` | 0.7 | 0.5 | | |
| `foliage.leaf_size` | 0.3 | 0.42 | 0.29 | 0.46 |
| `foliage.density` | 4 | 3 | 10 | 7 |
| `trunk.leader_length` | | | 0.12 | 0.05 |
| `branches.end` | | | 0.95 | 0.97 |

The values were chosen by sweeps of the probe against the targets below and looked at in renders (`inspect` at 20 m, 12 m and 7 m) before they were
set. Leaf size is the lever that costs nothing (a crossed-plane leaf is the same triangles at any size), so the birch's and the poplar's fill is
bought with size first and with count second; the poplar's count falls. The birch's first set had `branches.density` 8 (fill 0.56, but 196 nodes
and 17 300 wood triangles, twice the base's): density 6 with five twigs a primary and a bigger leaf gives 0.53 at 145 nodes. The poplar was
tried at leaf sizes 0.42, 0.46 and 0.50 at the same count: 0.42 left bare stem between clumps at 9 m, 0.50 read as ivy at 9 m (against the
EDIS sheet's "Texture: fine"), 0.46 is the middle. `branches.density` for the birch and the poplar's `branches.start` are not touched.

## Validation targets

Set before the preset values were written, on seeds 1 to 4 (a crown that reads as the species, not a figure fitted to the sweep):

1. **Birch fill** at least 0.50 from the front and the side (0.42 now; the maple 0.54, the oak 0.445: a light crown, not an empty one); the
   lowest leaf at most 38% of the tree's height (47% now); width over height 0.45 to 0.65 (0.42 now; the fact sheet's spread of 15 to 25 ft
   over a height of 40 to 50 ft is 0.30 to 0.63, "Crown density: open").
2. **Poplar fill** at least 0.55 from the front and the side (0.43 now); width over height 0.17 to 0.25 (0.19 now; the protected test's 0.3 is
   the ceiling); the largest gap between leaf vertices at most 2% of the height (6.2% now: the top tuft joins the crown).
3. **Cost**: birch foliage triangles at most 13 000 (the oak's is 14 064; 6 648 now); poplar at most the base's 25 664 (it falls: the leaf is
   bigger, the count lower); `build_tree` of the birch at most 2 ms (1.2 ms now) and of the poplar no slower than now.
4. **Nothing else moves**: every gallery scenario that does not draw a birch or a poplar identical in `stats.tsv` columns 1 to 10 and in its
   picture below the caption.
5. **The protected tests pass unchanged**: `poplar_is_a_leafy_column` (at least 400 leaves, 25 in the top 15%, width under 0.3 of the height),
   `lod::tests::levels_get_cheaper_and_keep_the_crown` (a coarse level fits level 0's box to 1 cm), `foliage::tests` on the terminal-twig presets,
   `growth::tests`, the CPU/GPU parity tests (D-092's margin on the cypress is not touched).
6. **The look** (my own reading, in the critique): the birch an ovate crown of twigs, white trunk clear for its lower third, tips drooping; the
   poplar a fine-textured column to its tip.

## Deviations

- The target fills (0.50 and 0.55), the birch's lowest-leaf share (38%) and its width over height (0.45 to 0.65) are design defaults set from the
  probe and the contact sheet, not measured botanical numbers: the corpus gives the poplar's spread over height (0.17 to 0.30), the garden birch's
  (0.30 to 0.63, EDIS ST-097) and the birch's field crown base (0.5 m on a 5 to 8 m tree, a young open-grown stand), and no source gives a crown
  transparency to hold a card-leaf tree to. The base birch's width over height (0.42) was already inside the fact sheet's range; what the pass
  changed is the crown's mass and base, not its width, and the shipped 0.59 is near the range's top. The
  probe's fill counts the sky between cards, as a photograph's silhouette does, but a card stands for several real leaves: the fill is a look, not
  a physical measurement.
- The preset values of the birch and the poplar change (the look decision above). The birch's skeleton changes with them (more primaries, more
  twigs, lower); the poplar's changes only in its leader and its topmost whorl.
- A leaf of 0.42 to 0.46 m is a stylised leaf (a real birch's is 4 to 7 cm and the poplar's 5 to 10 cm): the same scale-up the oak's 0.33 m is,
  chosen because size is the one thing that costs no triangle; the EDIS "Texture: fine" is not met at 7 m, where single cards read.
- Not done: a pendulous birch twig (a branchlet that hangs from its first node) needs a droop that is a branch parameter of its own and a
  generator change; the existing `gravity_strength` and `stiffness` bend the tips as far as the generator allows. Not done either: the oak's
  crown (sparse; the sheet's reading is that it is an oak), the cherry's and the apple's.

## Results (iteration 28)

Seeds 1 to 4, the probe, base `51f71a3` against the preset values above (the gallery's seed 42 in brackets where it is a count):

| | base birch | birch | base poplar | poplar |
|---|---|---|---|---|
| crown fill, front and side | 0.422, 0.415 | **0.534, 0.518** | 0.428, 0.420 | **0.656, 0.646** |
| lowest leaf, share of the height | 47% | **34.8%** | 15% | 15.4% |
| width over height | 0.42 | 0.59 | 0.19 | 0.22 |
| largest gap between leaf vertices | 2.6% | 0.9% | 6.2% | **0.4%** |
| foliage triangles | 6 648 (5 888) | 7 840 (6 752) | 25 664 (25 728) | **18 144 (18 176)** |
| wood triangles (seed 42) | 8 520 | 12 384 | 13 842 | 14 400 |
| `build_tree`, min of 8 rounds | 0.56 ms | 0.78 ms | 1.15 ms | 0.88 ms |

Every target above holds: the birch's fill and lowest leaf, its width over height (inside the fact sheet's 0.30 to 0.63), the poplar's fill, gap,
width over height and triangle count; the build of the birch is 0.78 ms (the target 2 ms) and the poplar's is 23% quicker; an oak beside them in
the same timing loop moved 2.4% and the redwood 1.2% (the noise). Nothing else moved: 45 of 558 gallery pictures changed (26 birch and 19 poplar
scenarios), 513 identical below the caption. The protected tests pass unchanged (435 of 435), and a test of the new look at seeds 1 to 4 and the
preset's own seed is in `presets.rs`.

The trade that the fill cost: the birch's wood is 45% more triangles (its twigs, 132 nodes against 88 at seed 42) and the whole tree 33%
(19 136 against 14 408; the oak's 22 632), so 300 separate birches draw 36% slower (`forest --mode naive`: 13.3 -> 18.1 ms, median of six
medians) while a pool of 10 000 stays within the host's spread; the poplar draws 21% quicker (300 separate: 32.7 -> 25.7 ms).

## Pending index

- The SpeedTree Modeler 9 "Level of detail" page (`web` store, `0cd3ba8d96c9e5ea0a81d91d6fc325e7`) is converted and `cite` finds its sentence
  "key to maintaining the silhouette and keeping the" "fullness" of the tree exactly (line 40).
- *Betula pendula*: European Birch, UF/IFAS EDIS ST-097 (Gilman and Watson, doi 10.32473/edis-st097-1993) was converted after the note's first
  draft and is cited: "Crown shape: oval, pyramidal, weeping", "Crown density: open", "Texture: fine", "Spread: 15 to 25 feet", "Height: 40 to 50
  feet", "Trunk/bark/branches: branches droop; very showy" (each located by `cite`). The Hynynen et al. 2010 review, "Silviculture of birch ... in
  northern Europe" (doi 10.1093/forestry/cpp035), is not open access and could not be fetched.
- No source in the corpus gives leaf area index or crown transparency by species for a card-leaf tree to be held to (see Deviations).

## What great looks like

A birch at 20 m of an 8 m tree: a white trunk clear for its lower third, then a rounded-ovate crown of fine twigs and light-green leaves that
hang a little at the tips, with sky showing through it but a mass from the outside; a grove of them would read as birches by the trunks and
by this crown. A Lombardy poplar at 20 m of a 13 m tree: a slender spire, dense to its pointed tip, its leaves small and fine-textured, the trunk
hidden except at the very bottom, its width a fifth of its height. Reference for the bar: `mature_maple` for fullness (fill 0.54), `mature_cypress`
for a columnar crown (fill 0.70, 0.22 wide) and the sheet of the twenty mature presets at the base commit.
