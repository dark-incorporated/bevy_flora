# A dead tree that reads as a dead tree

Iteration 25. In the gallery's contact sheet of the twenty mature presets (the `mature_*` front views at the base commit `61dc185`) the
dead tree is the one that reads as nothing: a leaning 5 m pole with one short stub, five nodes and 399 trunk vertices (`mature_dead_tree`).
Over eight seeds it has 2 to 12 nodes (seed 7 is **two nodes, a bare post**), one or two primaries, and no seed has a crown (`/tmp/f25/probe_dead_base.txt`,
the probe in the log). A game that wants a graveyard, a blighted wood, a burnt stand or a winter hedge row of "snags" gets a utility pole.
This is category 5 of the pick (a preset that does not read as the species it is named for), and a cheap one: the trunk's look (grey
weathered bark, twist 40, wobble 0.2) is right; what is missing is the **limbs**, as in `species-crowns.md`.

## Sources

- Domke, Woodall and Smith 2011, *Accounting for density reduction and structural loss in standing dead trees: Implications for forest biomass
  and carbon stock estimates in the United States*, Carbon Balance and Management 6:14 (`10.1186/1750-0680-6-14`, `academic`, acquired this
  pass and indexed): the US Forest Service inventory's **decay classes** of a standing dead tree, by what is left of limbs, top and bark.
- Reed et al. 2023, *Fuels change quickly after California drought and bark beetle outbreaks with implications for potential fire behavior and
  emissions*, Fire Ecology 19 (`10.1186/s42408-023-00175-6`, in the corpus): how fast a dead crown loses its needles and its top.
- Unity, *SpeedTree Modeler 10: Branch generator properties* (`web` store, `470997d841c814124f5d8370c1586f6d`, captured 2026-12-19): the
  tool shipped games author their trees in, and its **Break** group.
- Akenine-Moller et al., *Real-Time Rendering*, 4th ed. (`book_real_time_rendering_4th_akenine`, 6.6): how SpeedTree draws limbs.
- de Reffye et al. 1988, *Plant Models Faithful to Botanical Structure and Development* (`10.1145_378456.378505`, in the corpus): growth,
  ramification and mortality as the three processes of a plant's architecture, so a tree that died keeps its architecture until its limbs fail.
- This crate's own notes: `species-crowns.md` (the limb numbers and how they were found), `corpus.md`.

## Craft principle

A standing dead tree is not a different shape from a living one; it is the living tree **minus what dies first**, in a known order. The
inventory's five decay classes (the table of Domke et al. 2011) say what is left at each step:

> "all present, top pointed, all bark remaining, sapwood intact" (class 1: a leafless tree, the whole crown still on it)

> "limbs and no fine branches present, top may be broken, bark variable, sapwood sloughing" (class 2: "few limbs and no fine branches", the
> table's own words in the PDF's text layer are cut at the line break)

> "absent with only limb stubs, top broken, bark variable, sapwood sloughing" (class 3: the fine wood is gone, only stubs of the limbs
> are left, and the top has broken)

The rate is quick at the start: "All species quickly lost their red needles, with less than 50% remaining two years after death", and
the break comes later: "25% and 16% had broken tops, respectively, by the time snags were at least 5 years old" (Reed et al. 2023). So the
standing dead tree a player meets, and an artist draws, is **class 2**: a leafless crown with the **thick limbs** still on it, the **fine
twigs** thin or gone and some limbs missing, a trunk still tall. Class 1 is a living tree without leaves (any deciduous preset in
winter); class 3 and after are stubs and a broken pole, which is what this preset is **now** and what it should not be.

A tree is its architecture, and mortality is one of the three processes of its meristems (de Reffye et al. 1988: "three important
phenomena characterize the functioning of meristems", "growth, ramification and mortality"; checked with `cite`), so the limbs of the dead
tree are the limbs of a live one of the same kind of tree: the same few thick
primaries, each branching a little, leaving the trunk over the upper two thirds. That is what `BranchParams` already draws for the oak
and the maple; the dead tree needs the same kind of numbers, with its own gnarl.

## How shipping games do it

SpeedTree Modeler describes a break as a property of a branch generator:

> "Sets the likelihood that any node will break, resulting in an open branch at the break spot." (Break, Chance)

and the break's place as "the percentage of the way along any spine where the branch will break". A game's dead tree is therefore a normal
branching crown with a **chance of a break** on every node, not a separate model: many limbs, some of them cut short. SpeedTree draws the
limbs and leaves of a tree as "large meshes of alpha-textured sets of leaves and limbs" (Real-Time Rendering, 6.6); this crate draws limbs
as tubes, so a bare crown costs wood triangles, not cards.

This crate's `BranchParams::break_chance` is the **missing** half of that: "Chance that a branch is missing ('broke off')", a branch the
generator skips (no stub). The dead tree is the only preset that sets it high (0.35), and it was the only thing the preset had to give a
broken look; at a density of 0.8 it removed a third of three branches.

## Model adopted

**No generator change; preset values only** (the way `species-crowns.md` gave four species a crown). The dead tree becomes a class-2 snag
of a broad-leaved tree: a tall trunk with 8 to 14 thick, gnarled primaries over the upper three quarters, each with a few thin sub-branches,
a third of them missing (`break_chance` 0.35, which `presets::tests::dead_tree_no_foliage` holds above 0.3), the limbs drooping
(`gravity_strength` 0.7) and twisting, a thin flat-topped trunk (taper 0.2). Foliage stays off and the grey bark stays.

A **stub** (a limb that snapped part-way and kept its base, class 3 and SpeedTree's "open branch") is a different thing from a missing limb,
and it would need a generator feature: it is recorded as the next item (D-102), not built here.

## Parameters

Found with `inspect --set` on the base binary, three to four variants per round, four seeds each (`/tmp/f25/dead`: the base, a first round
at density 2.4 and `break_chance` 0.15, a second with a thicker trunk, a third at the protected `break_chance` of 0.4 and 0.35), judged
side by side. `branches.break_chance` is the one the test holds (> 0.3), so the other numbers made up for it.

| field | old | new | why |
|---|---|---|---|
| `trunk.height` | 5.0 | 7.0 | a limb needs room above the first one; the oak is 6.9 m |
| `trunk.radius` | 0.4 | 0.5 | thick limbs need a trunk to match (`radius_ratio` 0.5 of it) |
| `trunk.taper` | 0.35 | 0.2 | a snag's trunk keeps its girth to the top |
| `branches.start` | 0.2 | 0.22 | |
| `branches.end` | 0.7 | 0.95 | limbs over the upper three quarters, not a band in the middle |
| `branches.density` | 0.8 | 3.8 | `floor(0.73 * 7 m * 3.8)` = 19 primaries, a third missing; 3.4 left one seed at 28 nodes under the target |
| `branches.length` | 0.4 | 0.6 | |
| `branches.angle` | 50 | 50 | unchanged (60 with `up_attraction` 0.15 gave tiers of horizontal limbs, a bare fir; 50 with 0.3 an ovate crown) |
| `branches.radius_ratio` | 0.35 | 0.5 | the thick limbs of class 2 (0.5 is the most `limits.rs` allows) |
| `branches.up_attraction` | 0.0 | 0.3 | the limbs sweep up and out before they droop at the tips: a broad-leaved crown, not a fir's tiers |
| `branches.sub_branch_count` | 2 | 3 | some fine wood on the limbs, a third of it missing too |
| `branches.length_variation` | 0.35 | 0.5 | no two limbs alike, some short |
| `branches.gravity_strength` | 0.4 | 0.7 | limbs without leaves droop at their ends |

Every other value of the preset is unchanged (`twist`, `randomness`, `stiffness`, `recursion`, the bark, the foliage).

## Validation targets

Set before building, measured by the probe in the log (`build_tree`, eight seeds, `dead_tree` mature and at age 4):

1. **A crown at every seed.** At least 6 primaries and 30 nodes on every one of seeds 1 to 8 at maturity (the base: 1 to 2 primaries, 2 to 12
   nodes; seed 7 two nodes in all).
2. **A crown as wide as a tree.** Width over height of the wood at least 0.6 on every seed (the base 0.35 to 0.58).
3. **Closed wood, no flags.** No `EMPTY_TRUNK`, `NONFINITE`, `BELOW_FLOOR`, `INSIDE_OUT` flag in any of the dead tree's 17 gallery scenarios;
   every existing test that walks all presets passes unchanged.
4. **Cost.** `build_tree` of the mature tree under 3 ms at every seed (the base 0.01 to 0.1 ms; the oak 0.7 ms); no other preset's
   build moves (nothing else is touched).
5. **Reads as a dead tree.** In the four-view gallery picture a technical artist reads a leafless tree with a bare, branching crown, not a pole.

## Deviations

Every change is a design default (no source gives a limb length; the classes say *which wood remains*). The break chance stays 0.35 because a
protected test holds it above 0.3 and a missing limb is the only break the generator draws. The trunk is taller (5 m to 7 m): a game that
placed the old dead tree by its 5 m height finds it 40% taller, like every re-tuned species of iteration 23. Sanctuary's snags are the spruce
preset's skeleton with its own numbers and are not touched.

## Pending index

Domke et al. 2011 is indexed (checked with `cite`). Not in the corpus: the Forest Service's field guide for the inventory's decay classes
(the table above is its summary in Domke et al.), and any measurement of how many limbs a standing dead broad-leaved tree keeps by decay
class (the classes say "few", "no fine branches", "only stubs" and give no counts), so the limb count is a look.

## What great looks like

A dead oak in a winter field, seen from the side at 15 m: a thick trunk that keeps its girth to the top, a bare crown of eight to a dozen
stout limbs that leave at different heights and angles, twist and droop at their ends, a few thin twigs on some of them, a gap where a limb
broke off, the grey wood in raking light. Never a post, never a candelabra of equal limbs, never a hedge of twigs.

## Results (iteration 25, 2026-12-20, an Apple M5)

The values in the table above are the ones shipped, after two changes to the first set tried: `branches.density` 3.4 -> 3.8 (3.4 left seed 8
at 28 nodes, under target 1) and `branches.up_attraction` 0.15 -> 0.3 with `branches.length` 0.55 -> 0.6 (at 60 degrees with 0.15 the
limbs left in horizontal tiers and the default seed read as a bare fir, not a broad-leaved tree; the second row of the iteration's sweep
and the ovate crowns of the shipped values at seeds 42, 1, 2 and 3 are `docs/media/dead-tree.jpg`).

| Target | Before | After | Met |
|---|---|---|---|
| 1. at least 6 primaries and 30 nodes on seeds 1 to 8, grown | primaries 1 to 2, nodes 2 to 12 | primaries 8 to 16, nodes 33 to 135 (mean 90) | yes |
| 2. wood width over height at least 0.6 on seeds 1 to 8 | 0.35 to 0.58 | 0.69 to 0.96 | yes |
| 3. no flag in the 17 dead tree scenarios; every test that walks the presets passes | | flags `-` in all 552 scenarios; `cargo nextest run --all-features` green (see the log) | yes |
| 4. `build_tree` of the grown tree under 3 ms | 0.01 to 0.10 ms | 0.33 to 0.94 ms; no other preset's `stats.tsv` row or picture moved | yes |
| 5. reads as a dead tree in the four-view picture | a post with a stub | a bare crown of stout limbs, thin twigs, the grey wood; the junctions closed | yes |

Of the 552 gallery scenarios the 17 of the dead tree changed (`mature_`, `age_` 2, 4, 6, 8 and 12, `seed_` 1 to 3, `split_`, `smooth_`,
`smoothyoung_` 4, `pipe_`, `pipeyoung_` 5, `wobble_`, `painterly_` and `toon_`) and the other 535 are byte-identical, in the picture and in
`stats.tsv` columns 1 to 10. A second run of the 17 is byte-identical to the first. A gallery run is a poor way to see the dead tree's thin
wood, which the four views draw at a pixel or two; the side-by-side `docs/media/dead-tree.jpg` is the picture to read.

What is left: a snag's limbs end in a point or in the flat cap the mesher closes a tube with, never in a snapped, splintered stub (a
`break_chance` limb is not drawn at all, where SpeedTree's Break leaves "an open branch at the break spot"); no broken top (Domke class 2's
"top may be broken": the leader runs to the full height of the trunk); and the crown keeps the species' phyllotaxis. A generator feature,
`BranchParams`-level stubs, is the next step (D-102).
