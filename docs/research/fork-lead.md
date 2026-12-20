# Fork lead: the young baobab and the young dragon tree (iteration 24, D-098)

The problem: a tree whose crown is **forks** (`SplitParams`: a primary ends in a Y whose two halves go on) and whose leaves sit only
on its twigs (`FoliagePlacement::TerminalBranches` and `TipClusters`) is bare for half its growth. The baobab and the dragon tree
are the two presets (probability 1.0: every limb forks). `assign_birth_times` bears a fork's halves (`NodeKind::Split`) at
`parent.birth + parent.duration`: **when the branch they continue has finished growing**. Their twigs are born on the halves, so
no leaf can exist before that moment, and `twig_lead` (iteration 22), which brought a twig forward on its parent, did not reach a
fork: the lead was applied to the twigs of a limb that did not yet end in the fork they hang on.

Measured at the start of this pass (`zz_probe`, throwaway; base `a1a4ec6`, the gallery's presets, Apple M5):

| | baobab | dragon tree |
|---|---|---|
| `mature_at` | 12.0 | 11.9 |
| first leaf (age, share of `mature_at`) | 6.00 (50%) | 3.56 (30%) |
| leaf area at a third of `mature_at` / a half | 0.00 / 0.00 | 0.00 / 0.14 |
| nodes at 0.4 / 0.55 of `mature_at` | 16 / 275 | 45 / 116 |
| births of `Split` nodes | 4.67 to 5.00 | 4.42 to 4.86 |

A baobab of year 2 to 6 is a bottle with stubs of limb (`docs/media`, `inspect --mode tree --age 2..6 --preset baobab`: ten nodes,
no leaf, the limbs' first leaf at year 6); a dragon tree of year 2 to 3 a pole with spokes, and at 5 to 6 a crown on one side. Every
other preset is in leaf from a fifth of its growth: leaf area at half of `mature_at` is 0.76 for the oak, 0.71 for the pine, 0.73 for
the birch, 0.75 for the cypress, 0.74 for the redwood; the baobab has 0.00.

## Sources

- Botanical (architecture of a fork): Gola 2014, "Dichotomous branching: the plant form and integrity upon the apical meristem
  bifurcation", Front. Plant Sci. 5:263 (`10.3389_fpls.2014.00263`, in the corpus, quoted and checked with `cite`): a fork is made
  by the growing apex. Krawczyszyn and Krawczyszyn 2014, "Massive aerial roots affect growth and form of *Dracaena draco*", Trees
  (`10.1007_s00468-014-0987-0`, in the corpus since iteration 23, quoted and checked): the dragon tree's crown is its branching
  points. Roggy et al. 2005, Prats-Llinas et al. 2019 and Ben Sadok et al. 2015 (`twig-lead.md`): a young tree's shoots carry leaves
  on the last nodes, and a sylleptic shoot is "developed immediately without bud resting period".
- Shipping games (middleware): Unity (SpeedTree), "SpeedTree Modeler 10: Branch generator properties", Growth > Timing
  (<https://docs.unity.com/en-us/speedtree-modeler/10/branch-generator-properties>, read in iteration 22; web store, not indexed):
  the manual's rule for every generator, and the three timing modes (`twig-lead.md` quotes them).
- Technical: this crate's `Skeleton::aged` (`src/growth.rs`) and `GpuGrowth` (`src/gpu/mod.rs`, which draws what `aged` says), as in
  `twig-lead.md`: a node born before the place it stands at rides its parent's tip, `point_at` stops at the tip, so a birth moved
  earlier needs no change of the aged geometry and none of the shader. Akenine-Moller et al., *Real-Time Rendering* 4th ed., 6.6
  (`book_real_time_rendering_4th_akenine`): a leaf card is two triangles at any size, so a young crown costs what its leaves count.

## Craft principle

A fork is not something a branch does when it is finished. A dichotomous branch is made by the shoot's apex: Gola's definition is

> "There are two major types of shoot branching: lateral (axillary), which involves the formation of a primordial bud in the
> organogenic zone of the apex, and terminal (dichotomous), which is an outcome of the meristem bifurcation."

and her second sentence on it is what a fork's two halves are:

> "Dichotomy means division into two parts and mostly refers to the bifurcation of thalli and axial organs (shoots, roots), giving
> rise to two morphologically similar yet autonomous parts."

The halves are made **at the growing end** of the axis they continue, and they grow with it: the fork stands at the tip of a young
shoot, and the stub under it lengthens as the shoot goes on. The model this crate had (a fork is born when its branch is complete)
is the extreme where a branch is grown to its full length and only then divides; the other extreme is a fork at the shoot's first
moment. `twig_lead` is already the knob for exactly this choice one level down: a twig is born on a growing branch with a head start.

The dragon tree's crown is the forks: Krawczyszyn and Krawczyszyn count them,

> "It has four branching points suggesting its age as about 40-45 years."

and describe a tree whose

> "crown looks like three massive plantlets attached to the common trunk"

(each fork an autonomous shoot with its own leaves), not a crown of bare spokes waiting for forks. A young tree of these species is
therefore a thin stem with a few shoots, each ending in a fork with its leaves, and not a bottle with stubs.

## How shipping games do it

SpeedTree Modeler's **Timing** for a generator is per generator, one of: **Parent** ("The growth of this branch will be based on the
growth of the parent. A **Start %** of 0.0 means start when the parent starts, 1.0 means start when the parent ends."), **In place**
("The branch will start growing exactly when the parent is long enough to reach its starting point in the fully grown model") and
**Parent's start and end** ("start and stop in synchronization with its parent"); its own rule for all of them is "In general, you
create the model in the fully grown state and use these properties to control how it gets there." A fork is a generator like any
other: an artist who wants a young tree to have its crown picks "Parent" with a Start % near 0 for the forks and the twigs on them.
Start % is `1 - lead`, which is the form `twig_lead` already has for a twig. (Quoted from iteration 22's reading of the page; the
page is in the web store as a read, and the quotes are in `twig-lead.md`.)

## Model adopted

No new number. **`GrowthParams::twig_lead` now also bears the two halves of a fork** (`NodeKind::Split`): a half is born when the
branch it continues has grown to `1 - twig_lead` of its duration, instead of at its end, and from then it sits at the stub's tip
(a half's `attach_t` is 1, `Skeleton::aged` places it at `point_at(1 / progress)` and `point_at` stops at the tip), so the stub
carries the fork out as it lengthens. One rule for everything a branch carries: **twigs and forks form with the branch by the
same fraction**.

- `twig_lead` 0 is today's model, to the bit (`parent.birth + parent.duration * (1 - 0)`): every preset that does not set the lead,
  and every `.tree.ron` or `.tree.yaml` of a game, draws as before.
- at maturity every fork stands where it stood (`start`, `anchor`, `direction`, `length`), so the grown tree is unchanged, node for
  node, for every lead;
- a fork half is never beyond the stub's tip, and a stub at progress 0 carries it at the stub's start;
- `GpuGrowth` reads `Skeleton::aged` and needs no change of its own; `compare_gallery` proves it;
- a half is born no earlier than its stub (lead 1: the same moment), so a node never exists without its parent.

**Compounding.** A crown that forks has three levels of wood between the trunk and a leaf: the primary (born with `crown_lead`),
the fork (`twig_lead`) and the twig on it (`twig_lead`); each level waits for the previous, so a lead that gives a two-level crown
(birch, poplar, redwood, cypress: `TERMINAL_TWIG_LEAD` 0.6) its first leaf at a sixth of its growth gives a three-level crown one at
a third. The presets with forks take a higher lead (`FORKING_TWIG_LEAD`, below) so that **their pace is the family's** and not
slower by one level.

## Parameters

`GrowthParams::twig_lead` (unchanged field and range, 0 to 1, default 0). Presets:

- baobab and dragon tree: `twig_lead` 0.6 (`TERMINAL_TWIG_LEAD`) -> **0.8** (new constant `FORKING_TWIG_LEAD`). Chosen by looking at
  ages 1 to 6 of a ten-year growth at 0.6, 0.8 and 1.0 (`inspect --mode tree --set growth.twig_lead=...`) and by the leaf-area
  probe (leaf area at half of `mature_at`): 0.6 is a bare bottle until year 4 and a crown at 5 (a baobab at year 3 still no leaf), 1.0
  has a full-width crown at year 2 (the grown tree's crown at year 4: too fast, as in iteration 22's reading of lead 1), 0.8 has
  stubs with tufts at year 3, a young crown at 4, a full one at 5 to 6, the family's pace.
- birch (fork probability 0.2) and bonsai (0.4) keep `TERMINAL_TWIG_LEAD`: they fork too and now get their forks with the lead. A
  probe of the leaf area by age showed no change in their rows at the first decimal, and the gallery confirms it: no scenario of
  either changes (Results).

## Validation targets

1. `twig_lead` 0 leaves every node's `birth`, `start`, `length` and radii bit-identical, every preset, ages 0 to 20: the gallery's
   presets that do not set the lead are byte-identical to the base.
2. The grown tree (`age = f32::INFINITY`) keeps every node's `start`, `anchor`, `direction` and `length` for every lead.
3. A fork half stands on its stub's tip while the stub grows to the place it stands at, and is never beyond the tip; its place on the
   stub never moves back as the tree ages; it exists only with its parent.
4. The baobab's and dragon tree's first leaf falls from 50% and 30% of `mature_at` to a quarter or less, and at half of `mature_at`
   their leaf area is at least 0.45 of the grown (the family: 0.48 to 0.85, willow, cherry and apple excepted).
5. No new mesh flag in the gallery; changed scenarios are exactly the baobab, dragon tree, and (if any) birch and bonsai rows.
6. `compare_gallery` CPU against `--gpu` no worse than the base's (CI seven: mean of means 0.222, worst 0.768 of 255).
7. The forest bench does not regress by more than 5 percent where the host is quiet enough to read it; a grown tree is unchanged, so a
   pooled forest of grown trees costs the same, and a young tree draws more leaf triangles because it has its leaves.

## What great looks like

A baobab of year 3 is a fat bottle with a few short limbs ending in tufts, of year 4 a young baobab with a small crown, of year 5 or 6
the grown one: nothing is a bare bottle with stubs, and nothing jumps. A dragon tree of year 3 is a thin pole with a few forks and
their tufts, of year 4 to 5 an umbrella forming, the leaves going from tufts to the crown. Scrubbing the age, the fork rides outward on
the lengthening limb and the leaves grow in with it; the grown tree is the one the preset always was.

## Deviations

- **No `fork_lead` field.** A separate number would make every consumer of `twig_lead` ask twice for one idea (a branch's children
  form with it); the only presets the change moves are the two with every limb forked, and the two that fork sometimes (below). A
  game that wants a fork's lead apart from a twig's has no use for the difference yet.
- **Real forks are not at the shoot's very first moment.** In a dichotomous shoot the apex divides after a stretch of growth; the
  model carries the fork's halves up with the stub's tip from `1 - lead` of its growth, the same approximation `crown_lead` and
  `twig_lead` make for a branch and a twig (`crown-lead.md`, `twig-lead.md`): the pictures are right, the mature tree is untouched.
- **Rejected: a young tree of these species with juvenile leaves on the stub and on the primaries.** The grown `GpuGrowth` mesh has no
  leaf on a non-terminal node (rejected in `twig-lead.md` for the same reason); the lead puts the leaves at the tips, as for the other
  terminal-twig presets.
- **Preset values** (`twig_lead` 0.8 for the baobab and dragon tree) are design values, recorded as an assumed owner decision in
  `qa/visual_findings.md` (`## Proposed`, `file: field old -> new`).
- The baobab's and dragon tree's `mature_at` falls (12.0 to about 9.2 and 11.9 to about 9.1): the last fork and the last twig are born
  earlier. A game that scales a tree's age by `mature_at` (Sanctuary does: `fraction * mature_at`) sees a tree reach its grown shape
  sooner, as it did for every preset that took a lead; the grown tree is the same.

## Results (iteration 24, Apple M5)

Targets above, against the measurements (the base is main at `a1a4ec6`, the new tree this commit; `inspect`, the gallery, `compare_gallery`
and a throwaway probe of `build_tree`, all `--release --all-features`):

1. **`twig_lead` 0 is the old model.** `a_twig_lead_brings_the_halves_of_a_fork_forward_and_nothing_else_of_the_full_tree` asserts
   a fork's birth is `parent.birth + parent.duration` at lead 0 for the baobab and the dragon tree, and that `start`, `anchor`,
   `length`, `direction` and `duration` of every node are the same at lead 0 and 0.8. It fails with the old line (shown by reverting it).
2. **The grown tree is unchanged.** The 362 scenarios of the gallery at age `inf` (`mature_*`, `seed_*`, `split_*`, `smooth_*`, ...) are
   identical in `stats.tsv` columns 1 to 10 to the base's, the baobabs' and dragon trees' among them. Of 552 scenarios 16 rows change, all of them a young
   baobab or dragon tree (`age_baobab_2, 4, 6, 8`; `age_dragon_tree_2, 4, 6, 8`; `grow_dragon_tree_3, 5, 7, 9`;
   `smoothyoung_` and `pipeyoung_` of both): the birch, bonsai and every other preset change nowhere.
3. **A fork half stands on its stub's tip.** `a_fork_born_before_its_branch_is_grown_stands_at_its_branchs_tip` walks ages 0.25 to 12 in
   steps of 0.25 at leads 0, 0.5 and 1: every half is within 1 mm of its stub's tip, none is born early at lead 0 and some are at
   every lead above 0 (it fails with the old line).
4. **First leaf and the leaf area at half of `mature_at`** (the probe, `build_tree` every 0.05 year):

   | | before | 0.8 (this pass) | 0.85 | 0.9 |
   |---|---|---|---|---|
   | baobab `mature_at` | 12.0 | 9.20 | 9.03 | 8.85 |
   | baobab first leaf (share of `mature_at`) | 6.00 (50%) | 2.55 (28%) | 2.20 (24%) | 1.85 (21%) |
   | baobab leaf area at a third / half / two thirds | 0.00 / 0.00 / not measured | 0.02 / 0.64 / 1.00 | 0.07 / 0.85 / 1.00 | 0.15 / 0.99 / 1.00 |
   | dragon tree `mature_at` | 11.9 | 9.06 | 8.89 | 8.71 |
   | dragon tree first leaf | 3.56 (30%) | 2.45 (27%) | 2.20 (25%) | 1.80 (21%) |
   | dragon tree leaf area at a third / half / two thirds | 0.00 / 0.14 / not measured | 0.01 / 0.80 / 1.00 | 0.08 / 0.98 / 1.00 | 0.24 / 1.00 / 1.00 |

   The target 4 asked for a first leaf at a quarter of `mature_at` or less and a leaf area of at least 0.45 at half: **the half is met
   (0.64 and 0.80, the family 0.48 to 0.85), the quarter is missed by two to three points** (28% and 27%). 0.85 meets both but its
   dragon tree has 0.98 of its leaf area at half growth and its baobab 0.85, the top of the family and beyond it, and on the pictures
   0.9 (and 0.85 by the numbers) compresses the crown into the years 2.5 to 4 so that the picture hardly differs from year 4 to 6
   (`inspect` sheet, ages 2, 3, 4, 6 at 0.8 and 0.9), where at 0.8 a ring of forked limbs at year 3, a young crown at 4 and a full one
   at 6 can be watched. 0.8 is kept; the year-2 tree stays bare (D-099).
5. **The gallery.** 552 scenarios, 552 PNGs, flags `-` in all, no `ERROR` or `panicked`, the three benign `WARN` lines (asset watcher
   twice, a winit `Destroyed`); a second run of the new binary is byte-identical in every PNG and in `stats.tsv`. Against the base 21
   pictures differ: the 16 changed rows and five that did not change their numbers (`age_baobab_12`, a hair of 0.095 in 65 535
   [INFERENCE]: the base's `mature_at` is a hair above 12.0, so its age 12 is not quite grown, and the new tree has been mature since
   9.2; and `painterly_oak`,
   `painterly_maple`, `toon_oak`, `toon_maple`, at 0.0006 to 0.0036 in 65 535). A second full run of the base binary is byte-identical to
   the first in all 552, so those four are not run-to-run noise; rendered alone (`--filter`) the base and the new binary draw them
   byte-identical, so it is the run's context, not those trees' code ([INFERENCE]: the young baobab and dragon tree now create their leaf
   meshes and materials earlier in the run, which moves the draw order of overlapping leaf cards in the next scan-leaf style pictures).
6. **GPU against CPU.** `compare_gallery` over the CI seven and eight young scenarios of these two presets and the birch and bonsai
   (15 each, CPU and `--gpu`): mean of means 0.124 against the base's 0.128, worst 0.768 (`age_willow_6`) in both; of the new baobab and
   dragon tree rows the twelve worst listed include `age_baobab_4` and `age_baobab_6` at 0.052 and `age_dragon_tree_4` and
   `grow_dragon_tree_3` at 0.037 and 0.031 of 255 (the base's `age_dragon_tree_6` and `grow_dragon_tree_5` were 0.141 and 0.089).
7. **The forest bench** (alternating base and new binaries, `--offscreen --deterministic`, 300 frames, load 2.7 to 6.9): a pool of
   10 000 grown oaks 8.99 -> 9.03 ms median of medians (+0.4%), cpu 27.8 -> 28.5 ms; 300 separate grown baobabs (`--mode naive`)
   34.01 -> 34.02 ms; `--mode gpu-live` dragon tree 300 trees 180.3 -> 168.4 ms (inside the runs' spread, base 168 to 183); a pool of
   baobabs or dragon trees at three ages (`--ages 3`: 4, 8 and the mature tree; at year 4 the tree now has its leaves) cpu **26.1 ->
   28.2 ms (+7.9%) and 25.5 -> 27.7 ms (+8.4%)**, the frame median +0.7% and +7.1% over five alternating rounds with a spread of
   +-10% in the runs themselves. That is the one mode where the picture got more geometry on purpose: a year-4 baobab draws 37 044
   triangles (it drew 1 194) and a year-4 dragon tree 47 040 (7 512); a game that pools young trees of these two pays what the grown
   tree costs from year 3.
8. **Build time** (`build_tree`, min of 15): baobab year 2 0.46 ms (1 590 triangles), year 3 2.25 (33 732), year 4 2.58 (37 044), year 6 2.45,
   grown 2.35; dragon tree year 2 0.48 (1 980), 3 1.96 (33 942), 4 2.13 (47 040), 6 1.97, grown 2.37.

## Pending index

- Baum 1995 and Wickens 2008 on baobab seedlings (not in the corpus; the species-crowns note records the same gap): the pace of a real
  baobab's first years is not sourced here, the target is the family's pace, a design default.
- Halle, Oldeman and Tomlinson 1978, *Tropical Trees and Forests*, on dichotomous branching in dragon trees and palms (not in the corpus).
- Tomlinson on the dragon tree's juvenile single stem with a rosette (not in the corpus; the preset's young phase is judged by eye).
