# Twig lead: the young and the thin terminal-twig trees (iteration 22)

The problem: a tree whose leaves sit only on its **twigs** (`FoliagePlacement::TerminalBranches` and `TipClusters`: birch, poplar,
redwood, cypress, baobab, dragon tree, bonsai) has no leaf until a twig is born, and a twig is born when its branch has grown to the
place the twig stands at (`assign_birth_times`). The branch is long and the twig is near its end, so the young tree is a
pole or a bare skeleton for years (D-088), while `crown_lead` (iteration 20) gave every other preset a leafy tip. Measured at the
start of this pass, for a ten-year growth (`zz_time`, a throwaway probe, base `1e24389`): the first leaf of a birch is at 1.625, of
a redwood 1.625, of a cypress 1.75, of a bonsai 4.375, of a baobab 7.875, of a dragon tree 6.375; a dragon tree has no leaf at all at
age 6.

A second fault, the same species: **grown**, three of them read as skeletons. A probe (the area of the leaves projected on the
front and the side, over the area of the convex hull of those leaves, `zz_probe`, throwaway) gives, for a grown tree: oak 2.15,
maple 3.3, poplar 3.2, pine 0.75, spruce 0.73, birch 0.42, cypress 0.54 and **redwood 0.036**: 1 944 leaf triangles of 0.18 m
on a 23 m tree, a spar with specks on it.

## Sources

- Botanical (architecture): Roggy, Nicolini, Imbert, Caraglio, Bosc and Heuret 2005, "Links between tree structure and functional
  leaf traits in the tropical forest tree *Dicorynia guianensis* Amshoff (Caesalpiniaceae)", Ann. For. Sci.
  (`10.1051_forest:2005048`, in the corpus, quoted in `crown-lead.md` and verified again this pass): the stages of a young tree.
  Prats-Llinas, Lopez, Fyhrie, Pallas, Guedon, Costes and DeJong 2019, "Long proleptic and sylleptic shoots in peach (*Prunus persica*
  L. Batsch) trees have similar, pre-determined, maximum numbers of nodes and bud fate patterns", Ann. Bot. 123(6)
  (`10.1093_aob_mcy232`, in the corpus): sylleptic shoots. Ben Sadok, Martinez, Moutier, Garcia, Leon, Belaj, De La Rosa, Khadari and
  Costes 2015, "Plasticity in Vegetative Growth over Contrasted Growing Sites of an F1 Olive Tree Progeny during Its Juvenile
  Phase", PLoS ONE (`10.1371_journal.pone.0127539`, in the corpus): the definition of a sylleptic shoot, in a juvenile tree.
- Shipping games (middleware): Unity (SpeedTree), "SpeedTree Modeler 10: Branch generator properties", Growth > Timing
  (<https://docs.unity.com/en-us/speedtree-modeler/10/branch-generator-properties>, read this pass). SpeedTree is the middleware
  of most shipped tree meshes (Real-Time Rendering, 4th ed., 6.6: alpha-textured leaf meshes); its Modeler has a growth timeline
  for exactly this, and its Leaf mesh generator (read in iteration 21) is where the leaf size of each species is set.
- Technical: Akenine-Moller et al., *Real-Time Rendering*, 4th ed., 6.6 on trees as alpha-textured leaf meshes
  (`book_real_time_rendering_4th_akenine`, in the corpus): a leaf card costs two triangles whatever its size, so a larger leaf is free
  in triangles; this crate's own `src/gpu/` (`GpuGrowth` computes nothing about age: it draws what `Skeleton::aged` says, per node,
  so a change to `aged` is seen by the CPU and the GPU path alike, as in `crown-lead.md`) and `src/foliage.rs` `node_leaf_scale`.

## Craft principle

A young tree is not a mature tree with its parts left out; each branch of it is a young shoot with a leafy end. Botanically the
timing is a property of the shoot. Prats-Llinas et al. separate shoots by it,

> "three types of shoots can be distinguished depending on the time of their appearance: sylleptic, proleptic and epicormic."

and Ben Sadok et al. define the first as

> "shoots developed immediately without bud resting period"

that is, a **sylleptic** shoot (a twig) is born on its parent while the parent is still extending, at its tip, and not after the parent
has grown past the place where it will stand. A proleptic one waits a season. The model that this crate had (a twig is born when its
branch reaches `attach_t`) is the proleptic extreme; the sylleptic one is the other end. The stages of a young tree in Roggy et al.
begin with leaves at the end of the stem,

> "ASD Stage 1: seedlings with unbranched main stem (order 1 axis, A1) and simple leaves on the last nodes."

and, as in `crown-lead.md`, no stage is a leafless stem. A branch of a young birch is that stem in small: a shoot with its leaves
on the last nodes.

## How shipping games do it

SpeedTree Modeler grows a branch generator's output from a timeline, and its **Timing** is, per generator, one of a short list:

> "**Parent**: The growth of this branch will be based on the growth of the parent. A **Start %** of 0.0 means start when the parent
> starts, 1.0 means start when the parent ends."

> "**In place**: The branch will start growing exactly when the parent is long enough to reach its starting point in the fully
> grown model."

> "**Parent's start and end**: ... start and stop in synchronization with its parent."

and the manual's own rule for all of it is: "In general, you create the model in the fully grown state and use these properties to
control how it gets there." The first mode is a start on a fraction of the parent's growth, which is `twig_lead` read the other way
(Start % = `attach_t * (1 - lead)`), and the second is this crate's old model for twigs, `twig_lead` 0. A shipped tree therefore
chooses per generator, and the grown tree is the same in each. The twig leaf (a card, a few hundred of them per generator) is sized
per species; a coniferous generator uses a leaf card that is a spray of needles, not a needle, so a leaf here is a **spray**.

## Model adopted

One new number, **`GrowthParams::twig_lead`**, 0 to 1 (0 by default, which is today's model, to the bit; a preset opts in).

A twig (`NodeKind::Sub`) stands at a fraction `u = attach_t` of its parent. Today it is born when the parent has grown to `u` and
stays there. With a lead it is **born when the parent has grown to `u * (1 - twig_lead)`**, and from then it **sits at the parent's
tip, at `min(parent progress, u)` of the full parent**: the growing branch carries it until it passes the place it will stand at.
The same model as `crown_lead`, one level down. In `Skeleton::aged` it costs nothing: a twig stands at `point_at(attach_t / progress)`
on its aged parent and `point_at` stops at the tip (fraction 1), so only `assign_birth_times` changes, by one factor.

- `twig_lead` 0 is today's model, to the bit (`min(p, u) = u` from the moment `p >= u`);
- at any age a twig is on its parent's axis, never beyond the tip, and its place on the parent is continuous in age;
- at maturity every twig stands at `u`: **the mature tree is unchanged**, node for node (and the leaf mesh, since terminal leaves are
  chosen by the full tree's `child_count`);
- the lead applies to twigs only. A strand (the willow's hanging ropes) keeps its own timing, so the willow is untouched, and a trunk's
  branches keep `crown_lead`;
- the leaves of a terminal tree are on the twigs, so a twig born at the tip is a leafy tuft at the end of a young branch: Roggy et
  al.'s "leaves on the last nodes", at every limb;
- `GpuGrowth` reads `Skeleton::aged` and needs no change of its own; `compare_gallery` proves it.

A twig born earlier makes `Skeleton::mature_at` (the latest `birth + duration * thickening_lag`) fall for these presets, as with
`crown_lead`.

**The second fault is a values fault, not a model fault.** A leaf scale that cannot cover a 23 m tree is a preset value
(`foliage.leaf_size`), and the leaf card costs the same triangles at any size. Three presets are retuned, the values
chosen by looking (`inspect --mode tree` at ages 3, 5, 7 and mature, front and side, against the probe's ratio) and recorded as
design decisions, each `file: field old -> new`, in `qa/visual_findings.md`.

## Parameters

`GrowthParams::twig_lead` (new; `limits.rs` row, 0 to 1, unit-less; default 0).

- `TERMINAL_TWIG_LEAD = 0.6`, set for birch, poplar, redwood, cypress, bonsai, baobab and dragon tree: seen at leads 0, 0.6 and 1,
  ages 2 to 7. At 0.6 a young birch, poplar, redwood and cypress have a leafy tuft on every limb at age 2 to 4, a dragon tree and
  a bonsai are in leaf two to three years sooner; at 1 the tree is nearly its mature self at age 4 (too fast), and at 0.35 the
  difference was hard to see.
- `src/presets.rs`, redwood: `foliage.leaf_size` 0.18 -> 0.9, `branches.density` 2.4 -> 3.6, `branches.sub_branch_count` 2 -> 3
  (a full cone, ratio 0.036 -> 1.37, 1 944 -> 4 392 leaf triangles).
- cypress: `foliage.leaf_size` 0.15 -> 0.4, `branches.density` 3.0 -> 6.0 (a dense dark flame, ~5 600 triangles from 2 720).
- birch: `foliage.leaf_size` 0.26 -> 0.3, `foliage.density` 3.5 -> 4.0, `branches.density` 3.0 -> 6.0, `branches.sub_branch_count` 3 -> 4
  (ratio 0.42 -> 1.46, 5 888 triangles from 2 016). A bigger leaf and a denser tuft alone (0.4 and 5.0) left eight tufts on a pole
  and made level 2 of the level-of-detail chain 0.859 of level 0 along z (`levels_get_cheaper_and_keep_the_crown`, protected, 0.9 at
  least): more twigs read as a birch.
- Not changed: oak, maple, willow, spruce, pine, palm, the fruit trees, the shrubs (every other preset keeps 0). The poplar (3.2),
  Japanese maple, baobab, dragon tree and bonsai read as their species grown, by the ratio and by eye; they take the lead only.

## Validation targets

1. `twig_lead` 0 leaves every node's `birth`, `start`, `length` and radii bit-identical, all presets, ages 0 to 20 (the gallery's
   presets not listed above are byte-identical to the base).
2. Mature trees (`age = f32::INFINITY`) keep every node's `start`, `length`, `anchor` and `direction` for every `twig_lead`.
3. A twig is never beyond its parent's tip and never off its axis, at every age and lead; its place on the parent never moves back.
4. The age of the first leaf falls for every preset that sets the lead (before and after, measured per preset), and at a fifth of the
   maturity age a birch, poplar, redwood and cypress carries a quarter of its grown leaves.
5. A grown tree of every preset has a crown: the leaf-area ratio of the probe is 0.6 or more (the redwood's was 0.036).
6. No new mesh flag in the gallery; the gallery's captions of the changed scenarios agree with their pictures.
7. `compare_gallery` CPU against `--gpu` no worse than the base's (CI seven: mean of means 0.222, worst 0.768 of 255).
8. The forest bench does not regress by more than 5 percent where the host is quiet enough to read it; the changed presets draw 1.5
   to 2.2 times the leaf triangles when grown (measured `build_tree`), so this is the number to watch.

## What great looks like

A young birch, poplar, redwood or cypress is a thin trunk with a leafy tuft at the end of every limb, from the second or third year,
and the tufts grow into the crown; no pole, no skeleton with a leaf here and there. A grown redwood is a deep cone of foliage on a
massive trunk, a cypress a dark column, a birch a light airy crown with its white trunk showing in it. Scrubbing the age, nothing
jumps and no twig slides along its branch faster than the branch grows; the grown tree is the one the preset always was, made fuller.

## Deviations

- **Default 0, opt-in per preset.** The same lead on every tree would change every young `AllBranches` tree too (oak, maple, spruce
  at age 2 to 6) in a pass whose gain is the terminal presets, and `young_spruce_is_a_sapling_not_a_pole_of_wires` (D-031, protected) is
  sensitive to births of limbs. A custom `.tree.ron` gets the old model until it asks.
- **One lead for twigs, one for the trunk's branches.** A model with a lead per recursion level would need more numbers than any
  species has a reason for.
- **Real sylleptic twigs are not at the tip.** A sylleptic shoot is born as the parent extends but at a node behind the tip; the model
  carries the twig up with the tip, as `crown_lead` does a branch (see the Deviations of `crown-lead.md`): the same pictures, one number,
  the mature tree untouched.
- **Rejected: juvenile leaves on non-terminal nodes, shed later.** A young shoot of a real birch leafs along its whole length; a
  grown `GpuGrowth` mesh has no leaf on non-terminal nodes, so the GPU path could not draw it without new mesh and shader work.
- **Preset values of `leaf_size`, `density` and `sub_branch_count` are design values** (D-089 and D-090, assumed owner decisions) and
  change the grown mesh of three presets: a redwood is a larger mesh, which is the point.
- A pooled forest of these presets draws more leaf triangles per instance; the LOD chain (`lod.rs`) and the impostor are unchanged.

## Pending index

- Halle, Oldeman and Tomlinson 1978, *Tropical Trees and Forests*, and Corner 1966 (cited by de Reffye, not in the corpus).
- Hallé's and Barthélémy's work on sylleptic branching in temperate trees (not in the corpus; the two quoted papers are fruit-tree and
  juvenile-phase studies, not a conifer's; none of the quoted sources is about a redwood or a cypress, whose twig order is set by
  the preset's look, not by a source).
- SpeedTree Modeler 10's Branch generator page (web, read, not indexed).

## Results (iteration 22, measured)

Base `1e24389`, Apple M5 (Metal), the gallery of 540 scenarios before and 552 after (+12 `twigold_*`).

1. Met: `twig_lead` 0 is the old model, to the bit. `Skeleton::aged` is unchanged (`point_at` clamps to the tip), and
   `assign_birth_times` multiplies by `1.0 - 0.0`. The six `twigold_*` scenarios of the poplar, bonsai and dragon tree (the presets
   whose only change is the lead) have `stats.tsv` columns 3-10 identical to the base's `age_*` rows; and of the 540 base scenarios
   453 pictures are byte-identical below the caption (every preset but the seven).
2. Met: the grown tree is the same at every lead (`a_twig_lead_brings_twig_births_forward_and_nothing_else_of_the_full_tree`: the
   full tree's `start`, `anchor`, `length`, `direction` and `duration` at lead 0 and 0.6 for birch, redwood, oak and willow, and the
   aged-to-infinity tree's `start` and `length`). The oak and the willow are unchanged in every column of every gallery row.
3. Met: a twig born before its place stands on its parent's tip and never beyond it, otherwise on its place, and its place on its parent
   never goes back (`a_twig_born_before_its_place_stands_at_its_parents_tip_and_never_beyond_it`, `a_twig_never_sinks_along_its_parent_as_the_tree_ages`).
4. Met: the first leaf of a ten-year growth falls for every preset that sets the lead (`zz_time`, throwaway): birch 1.625 to 1.375,
   poplar 1.5 to 0.75, redwood 1.625 to 1.375, cypress 1.75 to 0.875, bonsai 4.375 to 2.125, dragon tree 6.375 to 3.125, baobab 7.875
   to 6.125. The leaves a tree has at year 2 of 10, as a share of its grown ones: birch 5% to 62%, poplar 14% to 82%, redwood 6% to
   65%, cypress 4% to 38% (`a_young_tree_that_leafs_only_its_twigs_is_in_leaf_at_a_fifth_of_its_growth` asks a quarter).
5. Met: every preset's grown tree covers 0.73 or more of its leaf hull (spruce 0.73, pine 0.75, birch 1.46, redwood 1.37, cypress 4.96);
   the test's floor is 0.6.
6. Met: no mesh flag in 552 scenarios (CPU, the repeat and the `--gpu` runs), no `ERROR` or `panicked`, three benign `WARN`s;
   `stats.tsv` columns 1-10 agree between the two runs. 83 scenarios changed counts, all of the seven presets (birch 24, cypress 21,
   redwood 17, dragon tree 9, bonsai 5, poplar 5, baobab 2); 4 more changed their picture only (`age_baobab_12`, `age_bonsai_8`,
   `age_poplar_8`, `grow_dragon_tree_9`: leaves still easing in at the old `mature_at`).
7. Within the limits: CPU against `--gpu` on the base's CI seven 0.222 mean of means, worst 0.768 (`age_willow_6`), identical to the
   base; on the changed presets (`age_birch_2`, `age_birch_4`, `age_redwood_4`, `age_cypress_2`, `age_cypress_4`, `age_poplar_2`,
   `age_dragon_tree_6`, `age_bonsai_4`) 0.205 mean, worst 0.767 (`age_cypress_2`: 14.6% of the cypress's leaf vertices are mirrored
   against the mature side, D-092).
8. Met, within the noise of a shared host: `forest --offscreen --deterministic --mode pool --trees 3000 --frames 300`, medians of three
   alternating runs at load 3 to 5, base against change: oak 8.52 to 7.98 ms (-6.3%, the control: the same pool of unchanged trees, so
   that much is noise), redwood 8.52 to 8.39 (-1.5%), cypress 9.48 to 8.70 (-8.2%), birch 9.58 to 9.43 (-1.6%). A grown tree of the
   three is 2.1 to 2.9 times the leaf triangles and `build_tree` takes 0.9 to 1.3 ms longer (birch 0.62 to 1.54, redwood 0.92 to
   1.93, cypress 1.23 to 2.50 ms); a grown poplar, bonsai, baobab and dragon tree build as before, and a young tree builds slower
   because it has its leaves (the poplar at age 2 0.9 to 3.0 ms, 3 584 to 20 992 leaf triangles, and at age 3 2.6 to 3.5 ms; at age 4 3.4 to 3.5).
