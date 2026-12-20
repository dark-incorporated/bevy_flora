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
  probe of the leaf area by age showed no change in their rows at the first decimal; the gallery decides whether a picture moves
  (Validation target 5).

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

## Pending index

- Baum 1995 and Wickens 2008 on baobab seedlings (not in the corpus; the species-crowns note records the same gap): the pace of a real
  baobab's first years is not sourced here, the target is the family's pace, a design default.
- Halle, Oldeman and Tomlinson 1978, *Tropical Trees and Forests*, on dichotomous branching in dragon trees and palms (not in the corpus).
- Tomlinson on the dragon tree's juvenile single stem with a rosette (not in the corpus; the preset's young phase is judged by eye).
