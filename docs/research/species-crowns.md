# Species that read as a pole or a stump: the baobab, bonsai, dragon tree and Japanese maple

Iteration 23. The twenty mature presets, looked at together (a contact sheet of the gallery's `mature_*` front views at the base
commit `17c5676`), have four that do not read as the species they are named for: the baobab is a bare bottle trunk with two stubs
of limb (43 nodes, 3 primaries, the limbs 1 to 1.5 m long on a 6 m trunk), the bonsai a 2 m pole with two leaf tufts low on it
(7 nodes), the dragon tree a pole with two limbs (31 nodes) and the Japanese maple a pole with five thin spokes (50 nodes). The
trunks and leaf looks are right; what is missing is the **crown**: how many limbs, how long, how thick and at what angle. That is
a set of `BranchParams` numbers per species, not a new generator feature, so the work is to find numbers a source supports.

## Sources

- Krawczyszyn and Krawczyszyn 2014, *Massive aerial roots affect growth and form of Dracaena draco*, Trees (`10.1007/s00468-014-0987-0`,
  `academic`, acquired this pass): the dragon tree's habit and a measured specimen.
- Gilman and Watson 2006, *Acer palmatum: Japanese Maple*, UF/IFAS EDIS ENH-182 (`10.32473/edis-st023-1993`, `academic`, acquired this pass):
  the Japanese maple's size, crown shape and habit.
- *Adansonia digitata*, Wikipedia plain-text extract (`web` store, `fe247e5bcdd92e1fc917f26503cf041d`, captured 2026-12-19; the page
  cites Baum 1995 and Wickens 2008, neither in the corpus): the baobab's trunk and limbs.
- Chomicki, Coiro and Renner 2017, *Evolution and ecology of plant architecture* (`10.1093/aob/mcx113`, in the corpus): the
  architectural models (Corner, Leeuwenberg) a tree-like monocot such as *Dracaena* is read in.
- SpeedTree Modeler 10, *Branch generator properties* (`web` store, `470997d841c814124f5d8370c1586f6d`, captured 2026-12-19).
- This crate's own notes: `crown-lead.md` and `twig-lead.md` (young trees), `corpus.md`.

## Craft principle

A tree's crown is a few numbers read off the species: how high the first limb is, how many limbs, how long and thick they are against
the trunk, and how steeply they leave it. The three species with a source in hand say it plainly.

The dragon tree is the clearest, and the paper measures one:

> "The growth pattern gives an umbrella-like appearance to the mature tree, leading to a highly organized canopy consisting of
> several orders of branches" (Krawczyszyn and Krawczyszyn 2014)

> "Its columnar trunk (2.1 m perimeter at breast, radius 0.34 m up to its first branching point, 2.6 m high) has many scars covered
> with resin" (the same, a tree "about 6 m tall and has three generations (orders) of branches", with "five of the eight branches"
> carrying aerial roots)

so a dragon tree is a trunk about 2.6 m high under **about eight primary limbs**, three orders of them, on a tree 6 m tall: the
first limb stands at 43% of the height and the trunk is 0.34 m in radius there.

The Japanese maple, from the extension fact sheet:

> "Japanese maple has a height and spread of about 20 feet" ("Crown shape: vase, round")

> "Growth habit varies widely depending on cultivar from globose, branching to the ground to upright, vase-shaped. The globose
> selections look best when they are allowed to branch to the ground."

so a spread about the height, branching from near the ground, a rounded mound.

The baobab, from the page that cites the monographs:

> "The trunk is typically very broad and fluted or cylindrical, often with a buttressed, spreading base." "The main branches can be
> massive." Its other name is the "upside-down tree (the sparse branches resemble roots)".

so a short, very thick bole under a crown of **few, massive, spreading limbs**, the limbs thick against the bole, leafless for most
of the year.

Chomicki et al. 2017 puts the dragon tree's relatives (*Aloe* and its relatives) in "three architectural models: Tomlinson, Corner and
Leeuwenberg": a tree-like monocot is a thick trunk that forks, each fork a module, which is what a Y-split of every primary
(`split.probability` 1.0, the preset's) draws.

## How shipping games do it

SpeedTree Modeler is the tool the shipped games' trees are authored in, and it describes a limb by its **size against its parent**,
which is what `BranchParams::length` and `radius_ratio` are here:

> "Radial size is determined based on a percentage of the parent's radial size at the point where the branch is attached."

> "Positive values pull branches down, negative values push branches up (in world space)." (Gravity)

and a crown's outline is a *shape control* over limb lengths: "Distribution lets you push and pull the relative lengths from one end
of the sphere to the other." This crate's `CrownShape` and `crown_influence` do the same job. A game artist tunes a species by its limb
count, length, thickness, angle and gravity against its trunk: the numbers below.

## Model adopted

No new generator feature. `generate_primaries` already places `floor(zone_length * density)` primaries on the trunk between
`branches.start` and `branches.end` of its height, `length * trunk.height` long (times the crown shape), `radius_ratio` of the
trunk's radius there, at `angle` degrees from the vertical. The four presets are re-tuned so those numbers say what the sources say:

- **Dragon tree.** `trunk.height` 5.2 m, `radius` 0.5 m: first limb at `start` 0.55 (2.9 m), `end` 1.0, `density` 3.5, which is
  `floor(2.34 m * 3.5)` = **8 primaries** (the paper's eight; measured: 8), each a Y-split (`probability` 1.0 and `sub_branch_count` 2 are
  protected by `presets::tests::dragon_tree_forking`) with `recursion` 3 (the paper's three orders). The limbs are as long as 0.8 of the
  trunk, leave at 60 degrees, with `radius_ratio` 0.45 (thick; 0.5 is the most `limits.rs` allows, and each step of it makes more
  splits, so more nodes) and `up_attraction` 0.15; `phyllotaxis_angle` 137.5 (the golden angle) spirals the eight limbs round the
  trunk where 180 put them in one plane, a candelabra from the front. The tufts are 6 leaves of 0.56 m (8 of 0.46 m before).
- **Japanese maple.** `start` 0.1 (it branches to the ground), `end` 1.0, `density` 7, limbs 0.8 of the trunk's height, `gravity_strength`
  0.5 so the tips arch down in layers, `radius_ratio` 0.45, `up_attraction` 0.25, a twig count of 4 spread evenly along each limb
  (`sub_branch_position_bias` 0.0, was 0.2, which left the inner limb bare), leaves on every height (`height_falloff` 0.0). `flatness`
  0.65, `phyllotaxis_angle` 180 and `CrownShape::Spreading` are untouched (protected by `japanese_maple_ornamental`).
- **Baobab.** `start` 0.72 (a limb only above the bole, `baobab_bottle_trunk` wants more than 0.7), `end` 0.96 (a limb that leaves the
  very top of the trunk would end its root above the trunk, which `primary_bases_are_buried_in_the_trunk` refuses), `density` 7, limbs 0.8
  of the trunk's height at 50 degrees rising (`up_attraction` 0.35, `stiffness` 0.3: the "U-shaped" limbs), `radius_ratio` 0.45
  (massive), every primary forks (`split.probability` 1.0 at 0.35 of its length, was 0.3 at 0.6), 4 twigs, tufts of 9 leaves.
- **Bonsai** (no source in the corpus, a design default: a garden tree with the cloud-pruned look): a short, thick, strongly tapered and
  twisting trunk (1.7 m, taper 0.55, twist 60), five limbs reaching out almost level (`angle` 78, `flatness` 0.6, `gravity_strength` 0.3),
  each ending in a pad of 20 leaves. More limbs (`density` 9, 57 000 triangles) hid the trunk and were rejected.

## Parameters

Every number below was found with `inspect --set` on the base binary, three to six variants per species, judged on side-by-side
sheets of four seeds and ages, and then on the gallery's four views (the front view of the maple and of the dragon tree had read as a
ladder and as a candelabra before `sub_branch_position_bias` and `phyllotaxis_angle` were changed). The old and new values
(`src/presets.rs`, from `git diff`):

| Preset | field | old | new |
|---|---|---|---|
| dragon_tree | trunk.height / radius | 5.0 / 0.4 | 5.2 / 0.5 |
| | branches.start / end / density | 0.5 / 0.9 / 1.0 | 0.55 / 1.0 / 3.5 |
| | branches.length / angle / radius_ratio | 0.4 / 45 / 0.3 | 0.8 / 60 / 0.45 |
| | branches.phyllotaxis_angle / up_attraction / flatness | 180 / 0.25 / 0.15 | 137.5 / 0.15 / 0.3 |
| | foliage.cluster_size / leaf_size | 8 / 0.46 | 6 / 0.56 |
| japanese_maple | trunk.height / radius | 3.5 / 0.15 | 2.5 / 0.13 |
| | branches.start / end / density / length | 0.25 / 0.85 / 2.5 / 0.45 | 0.1 / 1.0 / 7.0 / 0.8 |
| | branches.angle / radius_ratio / up_attraction | 65 / 0.25 / -0.15 | 62 / 0.45 / 0.25 |
| | branches.sub_branch_count / scale / position_bias | 3 / 0.55 / 0.2 | 4 / 0.7 / 0.0 |
| | branches.gravity_strength / crown_influence | 0.2 / 0.8 | 0.5 / 0.4 |
| | foliage.density / cluster_size / leaf_size / height_falloff | 4.0 / 4 / 0.23 / 0.35 | 5.0 / 6 / 0.25 / 0.0 |
| baobab | branches.start / end / density / length | 0.75 / 0.95 / 3.0 / 0.45 | 0.72 / 0.96 / 7.0 / 0.8 |
| | branches.angle / radius_ratio / up_attraction | 55 / 0.35 / 0.2 | 50 / 0.45 / 0.35 |
| | branches.sub_branch_count / flatness / stiffness | 3 / 0.3 / 0.5 | 4 / 0.5 / 0.3 |
| | split.probability / position | 0.3 / 0.6 | 1.0 / 0.35 |
| | foliage.density / cluster_size | 2.0 / 5 | 4.0 / 9 |
| bonsai | trunk.height / radius / taper / randomness / twist | 2.0 / 0.25 / 0.25 / 0.25 / 30 | 1.7 / 0.22 / 0.55 / 0.5 / 60 |
| | branches.end / density / length / angle | 0.8 / 2.5 / 0.5 / 60 | 0.97 / 6.0 / 0.7 / 78 |
| | branches.sub_branch_count / flatness / gravity_strength | 2 / 0.4 / 0.15 | 3 / 0.6 / 0.3 |
| | foliage.density / cluster_size / leaf_size | 2.5 / 6 / 0.33 | 4.0 / 20 / 0.26 |

The protected `levels_get_cheaper_and_keep_the_crown` then failed twice, for the bonsai (level 2 at 0.897 of level 0 along z, floor 0.9)
and for a first Japanese maple, and the protected `primary_bases_are_buried_in_the_trunk` once, for the baobab (`end` 1.0). The first is
a defect in `lod.rs` (`REACH_TOLERANCE`, D-091), fixed there (below, and `qa/visual_findings.md`), the second the baobab's `end`.

## Validation targets

Measured on the final presets (`build_tree` at maturity, `/tmp` probe example, removed):

| | target | measured |
|---|---|---|
| dragon tree primaries | 8 (the paper's tree) | 8, a crown 8.5 x 9.1 m on a 5.2 m trunk, width / total height 1.13 |
| baobab | crown width / trunk height at least 1 | 1.73 (10.4 m on a 6 m trunk, 9.3 m tall), 9 primaries, the thickest limb 0.40 m in radius |
| Japanese maple | spread about the height | 5.35 m wide, 3.18 m tall (1.68; see Deviations), 13 primaries, leaves from the lowest limb |
| bonsai | crown wider than the trunk is tall | 2.87 m on a 1.7 m trunk (1.69), 5 primaries |
| all four | every protected test passes unchanged | `cargo nextest run --all-features`: 421 of 421 |
| all four | no new mesh flag, no `HULL_TRIS` / `INSIDE_OUT` | 0 flags in 552 scenarios |
| all four | the coarse levels stay within 10% of level 0's box (and, for the maple, overshoot it by under 1 cm) | narrowest 0.951 (baobab level 1, along z), bonsai 0.969, maple 0.984, dragon tree 0.987; the maple's level 2 overshoots by 5.8 mm |
| other 16 presets | unchanged | 474 of 552 gallery pictures byte for byte the base's, the 78 that changed are the four presets' |
| cost | said, not hidden | triangles 4 076 -> 37 044 (baobab), 1 308 -> 20 262 (bonsai), 8 364 -> 47 040 (dragon tree), 5 486 -> 51 546 (maple); the oak is 21 848 |

## Deviations

- **Dragon tree first limb at 55% of the trunk, not 43%.** The measured specimen is 6 m tall with its first branching at 2.6 m; the
  preset's trunk is 5.2 m, and `branches.start` 0.55 puts the first limb at 2.9 m, which keeps the thick bole readable under the
  umbrella. A design default; 0.45 matches the specimen and is a one-number change for a game that wants it. The crown is also an
  open candelabra of forked limbs with tufts at their ends; the real tree's tufts are denser rosettes.
- **The Japanese maple is wider than it is tall (1.68, the fact sheet's spread equals its height) and has one leader.** The species is
  "multiple trunks" (the fact sheet), and a `TreeParams` has one trunk. At `length` 0.6 the spread is 1.27 of the height but the crown
  reads as a column; the wide mound was kept. Because the protected `japanese_maple_ornamental` fixes `phyllotaxis_angle` at 180, the
  limbs leave the trunk in one plane: seen face-on the maple is two lobes either side of a pole with short bare spokes; seen along
  the plane (two of the gallery's four views) it is the rounded mound. Not fixable without the owner's say (D-094).
- **Baobab limbs are the generator's tapered tubes**, not the fused, buttressed forms of a very old tree, and the leaf is a card
  cluster, not a palmate compound leaf; the trunk's flat cap shows between the limbs in the close-up.
- **The bonsai is a design default**: no document in the corpus describes bonsai form (a search of the `academic` store for bonsai
  and cloud-pruned pads returned only forestry papers).
- The scale of every preset is a design default; the Japanese maple's trunk is 2.5 m (was 3.5 m), the fact sheet's 20 feet (6 m) being
  a mature specimen.

## Pending index

- Baum 1995, *A systematic revision of Adansonia*, and Wickens 2008, *The Baobabs: Pachycauls of Africa, Madagascar and Australia*:
  the monographs the baobab page cites; neither is in the corpus (`discover` found only fruit, climate and radiocarbon papers for
  *Adansonia*; `acquire` of `10.1111/nph.17148`, *On tree longevity*, failed: no open PDF).
- `10.5962/p.324713`, *The Growth of Dracaena draco -- Dragon's Blood Tree* (Biodiversity Heritage Library): `acquire` found no PDF.
- A source for bonsai form (informal upright, cloud pads) and for the Japanese maple's multi-stem habit.

## What great looks like

A baobab you know from 100 m: a thick bole, a spreading crown of a few massive forked limbs with tufts at their ends, nothing like a
stump. A dragon tree: a thick bole forking into an umbrella of tufts, limbs visible between them, from every side. A Japanese maple:
a low rounded mound of layered, arching limbs in leaf from the ground up. A bonsai: a short, thick, leaning trunk with level limbs
each carrying a pad of leaves. In the gallery each reads as its species in the front view at the default framing, the four-view
close-up shows limbs leaving the trunk with a collar and no gap, and the forest bench of the unchanged presets does not move.
