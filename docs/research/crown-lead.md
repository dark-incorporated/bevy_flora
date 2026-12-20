# A young tree has its crown at the top of its stem: `GrowthParams::crown_lead`

The system: how a tree ages (`src/growth.rs`: `assign_birth_times` and `Skeleton::aged`; `GpuGrowth` draws the same
aged skeleton). Iteration 20 looked at every preset at ages 2, 4 and 6 (`age_*` gallery scenarios, base `4d3fc7b`) and found
that **a growing tree of nearly every species is a leafless pole for a third to a half of its life**: `age_apple_2` and
`_4`, `age_birch_2` and `_4`, `age_cherry_2`, `age_japanese_maple_2`, `age_maple_2`, `age_poplar_2` and `_4`,
`age_redwood_2` and `_4`, `age_willow_2` and `age_palm_2` and `_4` have no foliage at all (`stats.tsv`: `foliage 0v/0t`),
and a palm is a bare pole until age 4.2 (backlog item 1 of iteration 19). The crate's headline feature is that a tree grows
over time; a seedling that is a stick for the first third of the timeline is the first thing a game sees when it plants
one, and the first thing an editor's age slider shows.

The cause is the age model, not the leaf. `assign_birth_times` births a trunk-attached branch when the trunk reaches the
height the branch will stand at (`birth = trunk.duration * attach_t`) and `Skeleton::aged` keeps it at that height. The oak's
lowest branch stands at 0.4 of the full height, so nothing exists above a bare stem until the stem is 40 percent of the
mature tree, and the branches then need most of `branch_fraction` to get leaves. The trunk is full height at
`trunk_fraction` (0.4) of the maturity age while the crown is not grown until long after: a pole, then a crown.

## Sources

- Botanical (architecture): Roggy, Nicolini, Imbert, Caraglio, Bosc and Heuret 2005, "Links between tree structure and
  functional leaf traits in the tropical forest tree *Dicorynia guianensis* Amshoff (Caesalpiniaceae)", Ann. For. Sci.
  (`10.1051_forest:2005048`, in the corpus, read this pass): five architectural stages of development, quoted below.
  Sumida, Miyaura and Torii 2013, "Relationships of tree height and diameter at breast height revisited: analyses of stem
  growth using 20-year data of an even-aged *Chamaecyparis obtusa* stand", Tree Physiology (`10.1093_treephys_tps127`, in the
  corpus): the crown base rises. de Reffye, Edelin, Francon, Jaeger and Puech 1988, "Plant Models Faithful to Botanical
  Structure and Development", SIGGRAPH 88 (`10.1145_378456.378505`, in the corpus): Corner's model, a monopod, for the palm.
- Shipping games (middleware): Epic Games, "Procedural Vegetation Editor (PVE)", Unreal Engine documentation, the Grower node
  (<https://dev.epicgames.com/documentation/unreal-engine/procedural-vegetation-editor-in-unreal-engine>, read this pass).
- Technical: Akenine-Moller et al., *Real-Time Rendering*, 4th ed., 4.4 on morph targets
  (`book_real_time_rendering_4th_akenine`, in the corpus); this crate's own `src/gpu/` (`GpuGrowth` computes nothing about
  age: it draws what `Skeleton::aged` says, per node, so a change to the model is a change to `aged` and is seen by both
  paths).

## Craft principle

A seedling is a stem with its leaves at the top, and the crown forms there and is left behind as the stem grows. Roggy et al.
list the stages of a canopy tree's development, a sequence defined earlier (Drenou, Nicolini et al.) on 1 650 trees:

> "ASD Stage 1: seedlings with unbranched main stem (order 1 axis, A1) and simple leaves on the last nodes."
>
> "Stage 2: saplings with unbranched first order axes bearing compound leaves with 7 leaflets on the last nodes."
>
> "Stage 4: immature tall trees with an abundantly and regularly branched A1 axis."

The leaves of the young plant are at the **last nodes**, the top of the stem; no stage has a bare stem under nothing. The same
paper puts the first branching (stage 3, "small vegetative trees with sparsely branched A1") before the tree is tall. And the
crown does not stay where it began: Sumida et al. measure a rising crown base,

> "prior to the actual death of the dying trees, their crown lengths declined due to rapid crown-base rise"

so the lower part of the stem becomes bare **as the tree ages**, not before it has a crown. A palm is the limit of this: Corner's
model, "there is one order 1 axis and no ramification at all. These plants are monopods; examples include coconut trees"
(de Reffye et al. 1988), the crown is terminal from the seedling on and the stem lengthens under it.

## How shipping games do it

Unreal's Procedural Vegetation Editor grows a plant in stages and gives its foliage a life of its own. Its Grower takes

> "The output of another Grower, to resume growth — useful for separating growth into stages with different properties, or for
> redirecting growth."

and its foliage settings control

> "how quickly foliage is shed and how its scale develops over its lifespan."

A shipped grower's foliage is therefore on the young plant from the start and is shed later, not absent until the frame is
tall. For the apical logic, its Auxin setting is how far "from a tip a lateral/axillary branch must wait before it is allowed to
spawn": branching is measured from the tip, which [INFERENCE] puts a young plant's branches at its tip. (A shipped tree is mostly
one mesh, not a clock; this crate's age is a clock, "not equivalent to years" in Epic's own words about its Cycles, and its
saplings are what a game scrubs through.)

## Model adopted

One new number, **`GrowthParams::crown_lead`**, 0 to 1 (0.6 by default after the design pass below; 0 is the old model).

A branch attached to the trunk (a primary or the leader) stands at a fraction `u = attach_t` of the full trunk. Today it is
born when the trunk has grown to `u` and stays at `u`. With a lead it is **born when the trunk has grown to `u * (1 - crown_lead)`**,
and from then it **sits at the trunk's tip, at `min(trunk progress, u)` of the full trunk**: it is carried up by the growing
stem until the stem passes the height it will stand at, and stays there. So

- `crown_lead` 0 is today's model, to the bit (`min(p, u) = u` from the moment `p >= u`);
- at any age the branches are on the trunk, never above its tip, and a branch's position is continuous in age (it moves at most
  as fast as the tip);
- at maturity (`p = 1`) every branch stands at `u`: **the mature tree is unchanged**, node for node;
- the crown forms at the tip and the stem clears under it as the tip rises: Roggy et al.'s stage 1 to 4 in the order they list;
- 1 is Corner's model: a crown from the first moment, at the tip (a palm's fronds, `u >= 0.96`, are born at age 0 and ride the tip
  up until it passes them). **The palm keeps 0**: `the_palm_opens_its_crown_in_the_years_after_the_trunk_tops_out` pins a bare
  pole before year four, and a protected test is not loosened by a loop pass (recorded as blocked).

Branches below them (sub-branches, splits, strands, leaves) hang from their parent and follow it. Only two places change:
`assign_birth_times` (one factor) and the anchor of a trunk-attached node in `Skeleton::aged`. The carried anchor is the trunk's
own axis at the tip, `(wobble_x(p), p * H, wobble_z(p))`, and not a scaled copy of the full anchor, because the trunk wobbles
(`trunk_wobble`) and the rings of an aged trunk are cut from the same function at the same absolute height; the branch's foot is
pushed out to the trunk's radius at the tip (`trunk_radius_at(p)`), not at `u`. `aged` therefore needs the trunk's shape and the
seed, which the `Skeleton` now carries (`pub(crate)` fields filled by `grow_skeleton`, copied by `aged` and `lod::prune`).
`GpuGrowth` reads `aged` and needs no change of its own; `compare_gallery` proves it.

## Parameters

`GrowthParams::crown_lead` (new; `limits.rs` row, 0 to 1, unit-less). Preset values are design values, chosen by looking at
ages 1 to 6 (`inspect --mode tree --age <a> --set growth.crown_lead=<l>`, oak, maple, birch, apple, willow, spruce, pine,
redwood, cypress, juniper, shrub, fern, palm at leads 0, 0.25, 0.35, 0.5, 0.6, 0.7 and 1) and recorded in `qa/visual_findings.md`
as D-084 (an assumed owner decision):

- **default 0.6**: a leafy tuft at the tip from the second or third year for oak, maple, birch, apple, cherry, willow;
  at 0.35 the oak hardly changed, at 0.7 and over the young crown is a fan of bare spikes before it leafs;
- **spruce and pine 0.25** (`CONIFER_CROWN_LEAD`): their long, thin lower limbs are the oldest, and a lead pulls their births
  earlier, so a two-year spruce's longest primary is 0.293 of its height at lead 0, 0.312 at 0.1, 0.331 at 0.2, 0.350 at 0.3 and
  0.406 at 0.6 (measured); `young_spruce_is_a_sapling_not_a_pole_of_wires` (D-031) refuses 0.35, and a two-year pine at 0.6 is a
  pole of wires by eye;
- **palm 0** (above).

## Validation targets

1. `crown_lead` 0 leaves every node's `birth`, `start`, `length` and radii bit-identical, all presets, ages 0 to 20.
2. Mature trees (`age = f32::INFINITY`) are bit-identical for every `crown_lead`.
3. A trunk-attached branch is never above the trunk's tip and never off its axis, at every age and lead; between two ages its
   anchor moves no further than the tip does.
4. A young tree has foliage early: with the lead, the age of a preset's first leaf falls (measured per preset, before and after),
   and at a quarter of the maturity age every broadleaf preset has leaves.
5. No new mesh flag in 536 scenarios (a lowered branch of a drooping tree is the risk: `BELOW_FLOOR`).
6. `compare_gallery` CPU against `--gpu` no worse than iteration 19 (mean 0.098, worst 0.252 of 255).
7. The forest bench does not move: no mode regresses by more than 5 percent (mature trees do not change; a pool builds at one age).

## What great looks like

A tree planted at age 0 is a small plant: a thin stem with a leafy tuft at its tip, a crown at a third of its height at a
third of its age, the stem showing under it. Scrubbing the age, the crown opens and the tip rises out of it and the oak is the oak
of the mature tree at the end; no jump, no sliding of a branch against the trunk faster than the trunk grows. A palm
seedling is a rosette at the ground that lifts on a stem. Not a ball of spikes at the tip, and not a pole.

## Results (iteration 20, measured)

1. Met: lead 0 is the old model: the palm keeps 0, and all 19 palm scenarios of the gallery (`age_palm_*`, `grow_palm_*`, `pipeyoung_palm_5`, `mature_palm`, ...) have `stats.tsv` columns 1-10 identical to the base's and pictures byte-identical below the caption.
2. Met: the mature tree is identical at every lead (`a_crown_lead_brings_births_forward_and_nothing_else_of_the_full_tree`: the full tree's `start`, `anchor`, `length` and `direction` at lead 0 and 0.6 for oak, spruce, palm and willow, and the aged-to-infinity tree's `start` and `length`; every `mature_*` and `seed_*` gallery picture is byte-identical below the caption).
3. Met: trunk-attached branches never sit above the tip or off its axis, and between two ages an anchor moves no further than the tip (`a_carried_branch_rides_the_trunk_axis_below_the_tip_and_sits_on_the_trunk`, `a_carried_branch_climbs_no_faster_than_the_tip_and_never_drops`).
4. Partly met: the first leaf of a ten-year growth falls by 0.25 to 1.5 years (oak 3.375 to 2.375, maple 3.25 to 2.375, willow 3.25 to 2.375, apple 4.375 to 2.875, cherry 4.0 to 2.625, birch 4.75 to 3.375, redwood 4.625 to 3.375, poplar 3.25 to 2.875, pine 2.875 to 2.625, spruce 1.75 to 1.5); a quarter of the maturity age is 2.5, so the oak, maple, willow and spruce have leaves by then and the pine, cherry, apple, poplar, birch and redwood do not (the palm is unchanged at 4.125). The floor is about 1.9 of 10 at any lead: a branch leafs when half grown (`leaf_threshold`), D-086.
5. Met: no mesh flag in 539 scenarios; no `BELOW_FLOOR`.
6. Missed, within the limits: CPU against `--gpu` the CI seven 0.098 to 0.169 mean of means and worst 0.201 to 0.567 (`age_willow_6`; the amplified difference image is scattered leaves, the wood is identical), the full gallery 0.027 mean, worst 0.764 (`grow_willow_7`), inside the CI limits (mean 2.5, close 92%).
7. Met: forest bench medians of three alternating runs, `pool` 1 000 oaks 7.60 to 7.62 ms (+0.3%), `naive` 1 000 oaks 37.04 to 37.61 (+1.5%), `gpu-live` 300 oaks 156.4 to 153.0 (-2.2%).

## Deviations

- **Design default.** A real branch does not ride up a stem: it stays at the node it was born at, and the lower crown dies
  back (Sumida et al.'s crown-base rise). The model's branch is carried up by the tip until it reaches the height it will have
  at maturity, so a young crown stays at the tip and an old tree has a bare lower stem; it gives the same pictures as the botanical
  order (crown at the top first, bare stem below later) with one number and the mature tree untouched. A stand that needs the
  natural order has `crown_lead` 0.
- Preset values of `crown_lead`: design values, see `qa/visual_findings.md` D-084.
- **A tree matures sooner.** Births move earlier and durations do not, so `Skeleton::mature_at` (the latest `birth + duration *
  thickening_lag`) falls with the lead, and a game that plays a tree from 0 to `mature_at` sees the same tree in a shorter time;
  `maturity_age` itself is not changed. Measured per preset in the log of iteration 20.

## Pending index

- Halle, Oldeman and Tomlinson 1978, *Tropical Trees and Forests*, and Corner 1966 (cited by de Reffye, not in the corpus).
- Epic's Procedural Vegetation Editor page (web, read, not indexed).
