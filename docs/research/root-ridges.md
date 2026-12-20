# Root ridges that read as roots: the base of a flared trunk

Iteration 26. The baobab's trunk stands on a **flat, six-pointed star**: in all four views of `mature_baobab` (front, side, top, junction close-up)
a pale triangular plate runs out of the foot of the trunk at every ridge, 1.7 m beyond a 2.4 m base, the lowest metre of the trunk a wedge
rather than a swelling. The redwood's foot has the same fin, smaller, and a lathe-turned 12-gon of a trunk above it. Measured at the base commit
`15a0af2` (`inspect --mode tree --distance 7 --eye 2.2 --look 0.03` for each of the eleven presets with root ridges, `/tmp/f26/look/sheet_base.png`;
`mature_baobab.png` in the gallery) the cause is in the generator, not in the baobab's values:

- **The ridges are undersampled around the trunk.** `root_bulge_unit` is `(cos(count * angle) * 0.5 + 0.5)^2`, a lobe, and the trunk ring has
  `radial_segments` vertices: the baobab 12 for 6 ridges (two vertices per ridge: the peak and the valley, a triangle wave, so a star), the
  oak 8 for 5 ridges (the two numbers share no factor: the lobes are cut at different phases and come out uneven), the dead tree 8 for 4, the
  Japanese maple 6 for 3.
- **The ridges are undersampled along the trunk.** The profile is `1 - y / root_height`, a straight line, and the trunk has `height_segments`
  rings spread evenly over the whole height: the baobab's six rings are a metre apart and its flare is 1.2 m high, so the ridge is **one
  sloping face between ring 0 and ring 1** (a fin at 35 degrees), nothing near the ground where a real ridge curves.

A game sees the foot of every tree at eye level, and the baobab is the species a reader judges by its trunk. This is category 5 of the pick (a
preset that does not read as its species) caused by a generator limit (category 1: a ridge floating as a flat plate), so it is fixed in the
generator, and the presets' own numbers are left alone until the generator is right.

## Sources

- Day, Wiseman, Dickinson and Harris 2010, "Contemporary Concepts of Root System Architecture of Urban Trees", *Arboriculture & Urban Forestry*
  (`10.48044_jauf.2010.020`, in the corpus): what a buttress root is, and why it is short.
- SpeedTree Modeler 9 manual, "Branch generator" (`https://docs9.speedtree.com/modeler/doku.php?id=branch_generator`, captured to the `web` store
  as `822d385d4b52022dd4ec852dae47bac0` this pass): Displacement, Flares (Radius, Height, Pinch), Segments (radial and length) and Dynamic LOD.
- Pharr, Jakob and Humphreys, *Physically Based Rendering*, 3rd ed., chapter 7 "Sampling and Reconstruction" (`PBR3_07_Sampling_and_Reconstruction`):
  the sampling theorem, what a rate below it does.
- *Adansonia digitata*, Wikipedia plain-text extract (`web` store, `fe247e5bcdd92e1fc917f26503cf041d`, captured 2026-12-19, already the species
  note's source): the baobab's own base.
- Minor, not quoted: Day et al.'s reference list names Clair et al. 2003 ("Biomechanics of buttressed trees: bending strains and stresses",
  *American Journal of Botany* 90:1349) and Crook, Ennos and Banks 1997 (*J. Exp. Bot.* 48:1703) as the studies of a buttress's function; neither
  is in the corpus and neither is needed for a shape.

## Craft principle

What a buttress is (Day et al. 2010, checked with `cite`, page 2): "Near the trunk juncture, structural roots on large trees may become
thickened eccentrically in the vertical plane and are thus termed buttress roots, reflecting their shape and stabilization function". A ridge is
a **vertical plate**: thick in the vertical plane, thin around the trunk, running out into a root. And where it lives: "The area within 1–2 m of the
trunk on larger trees is frequently referred to as the zone of rapid taper because structural roots found there often exhibit considerable
secondary thickening not present on roots farther from the trunk". The same page says buttresses "are more modest on temperate tree species",
which is why the oak's, maple's and cherry's ridges are small numbers in the presets and the baobab's (a tropical bottle trunk with "a
buttressed, spreading base", Wikipedia, *Adansonia digitata*, checked with `cite`) is not.

The words are about a shape: rapid taper means the ridge **falls away steeply near the trunk and runs out low and long**, the concave
trumpet of a root flare, not the straight wedge a linear fall-off gives. And a ridge is a *lobe* of the plan outline, so it takes samples to draw
one. The sampling theorem (PBR3 §7.1, checked with `cite`, lines 4341-4349): "the sampling theorem tells us exactly what rate is required" and,
above twice the highest frequency in the signal, "it is possible to reconstruct the original signal perfectly from the samples". The ridge
profile `(0.5 + 0.5 cos(n a))^2` expands to `0.375 + 0.5 cos(n a) + 0.125 cos(2 n a)`: its highest frequency is two cycles per ridge, so
**four samples per ridge is exactly the limit** (the baobab has two, the oak 1.6), and a mesh does not reconstruct with a sinc but with straight
edges, whose error between samples is at most `(h^2 / 8) * max|f''|` with `h = 2 pi / samples` and `max|f''| = 1` for this profile: 31% of the
ridge's height at 4 samples per ridge, 13.7% at 6, 7.7% at **8**, 3.4% at 12. [DERIVED here, not quoted from a source; the probe measures it on
the real mesh.]

## How shipping games do it

SpeedTree, the tool most shipped open-world trees come from, has the ridge as a displacement of the trunk's spine and four numbers
(Modeler 9, "Branch generator", Displacement, checked with `cite`): "Flares are a special type of displacement designed to simulate the bottom
of a trunk as it expands into the underground root system." **Radius** "sets the maximum amount of any flare displacement (expressed as a multiple
of the branch radius)", **Height** "sets the distance the flare extends up the spine of each branch", **Number** the ridges, and **Pinch**
"sets the amount the flares should be pulled in towards the center spine" (the lobe's narrowness: this crate's `(.. )^2` and `root_flare_spread`).
The manual is also honest about the cost of a sampled displacement: "Because displacement is continuous and only sampled at length segments, some
artifacts may occur", and it does not leave the segment count to the author of a trunk: the **radial segments** are "computed based on the
branch radius" and "Dynamic LOD ... Radial segments: Scales back the number of radial segments for each successive LOD". A shipped tree's
trunk has the sides and rings its flare needs, and the levels of detail give them up one by one.

This crate's `root_flare_count`, `root_flare_spread` and `root_flare_height` are those three numbers (Number, Radius, Height; the lobe's
squared cosine is the Pinch), so the parameters stay; what was missing is the tessellation the numbers need, which a SpeedTree trunk gets from
its radial and length segments.

## Model adopted

The same ridge, sampled enough to draw it:

1. **Sides.** A trunk with root ridges has a whole number of sides per ridge, at least `ROOT_LOBE_SAMPLES` (8): `sides = count * max(ceil(radial_segments /
   count), ROOT_LOBE_SAMPLES)`. The author's `radial_segments` is still the floor (a smooth 64-sided trunk with 5 ridges has 65 sides: 13 a ridge),
   and the lobes are now periodic over the ring, so every ridge is the same shape. The oak goes from 8 sides to 40, the baobab from 12 to 48.
2. **Rings.** The flare's own height gets `ROOT_RINGS` rings (the author's `height_segments` below 4 gives fewer; never fewer than 2 levels), spaced
   closer near the ground (`(j / n) ^ ROOT_RING_SPACING` of the flare's height) where the profile bends, and the trunk's evenly spaced rings take
   over above the flare. Ring 0 is the ground and the last ring is the top of the trunk, as before.
3. **Profile.** `blend(y) = (1 - y / root_height) ^ ROOT_PROFILE_EXPONENT` (concave) instead of linear: the zone of rapid taper.
4. **One path.** CPU mesh, the GPU growth tags (`gpu/mesh.rs`) and the ring table (`trunk_rings`) read one `RingPlan` and one `trunk_sides`; levels
   of detail reduce the flare's rings with `height_segments` (the way SpeedTree scales its segments) and keep its sides.
5. A prism trunk (`TrunkStyle::Prism`) has exactly the faces it is given: it draws no root ridges (its pipeline test already sets the count to 0).

## Parameters

New named constants in `src/mesh/trunk.rs` (no new `TreeParams` field: the three flare fields already say what the ridge is, and
`TreeParams::fields()` stays at 97):

| constant | value | what it is |
|---|---|---|
| `ROOT_LOBE_SAMPLES` | 8 | vertices round the trunk per ridge, at least (the straight-edge error is 7.7% of the ridge's height at worst) |
| `ROOT_RINGS_MAX` / `ROOT_RINGS_MIN` | 4 / 2 | rings above the ground in the flare, between the trunk's `height_segments` and these |
| `ROOT_RING_SPACING` | 1.6 | ring `j` of `n` sits at `(j / n)^1.6` of the flare's height |
| `ROOT_PROFILE_EXPONENT` | 2 | the ridge's height falls as `(1 - y / h)^2` |
| `MIN_FLARE_HEIGHT_SHARE` | 0.001 | a flare shorter than this share of the trunk is not drawn (it was a flange one ring thick) |

The values are design defaults, set from the pictures (`## Deviations`).

## Validation targets

Set before building, measured by a probe over the real mesh (`trunk_mesh`, `build_tree` on every preset) and the gallery:

1. **Ridges resolved.** For every preset with root ridges the trunk has a whole number of sides per ridge and at least 8, and the plan outline
   of ring 0, measured against the analytic profile between the vertices (an independent evaluation at 16 points per ridge), is within 8% of the
   ridge's height. Base: baobab 2 per ridge, the error 100% of the amplitude at the valley-to-peak midpoint.
2. **A concave ridge.** The baobab's ridge crest (the vertices at the peak angle, ground to top of the flare) falls monotonically and its slope against
   the ground, `dy / d(offset)`, does not decrease on the way up (steep at the trunk, low at the tip): at least 4 rings in the flare, the first
   segment no steeper than 25 degrees (base: one segment at 35 degrees).
3. **Closed wood, no flags.** No `EMPTY_TRUNK`, `NONFINITE`, `BELOW_FLOOR` or `INSIDE_OUT` in the gallery; `all_triangles_face_outward`,
   `flat_and_pointed_trunks_are_closed` and every test that walks the presets pass unchanged (an added case is allowed, a changed one is not).
4. **Growth is consistent.** CPU against GPU: the mean difference of `compare_gallery` on the CI seven (oak, spruce, willow among them) is no worse
   than the base's 0.222 of 255 and the worst no worse than 0.768; a trunk at age 4 of the oak and the baobab has the same rings on the CPU and GPU
   (the GPU tests).
5. **Cost.** `build_tree` of every preset moves under 5% except the flared ones, which add vertices (report each); the pooled forest bench's
   median and cpu ms per frame move under 5% on every mode (the oak pool is the control that has ridges); the coarse levels of detail stay cheaper
   than the finer (`lod::tests`).
6. **Reads as a root flare.** In the four-view gallery picture of `mature_baobab` and in `inspect` at the foot of the baobab, oak, willow, redwood
   and dead tree a technical artist reads ridges that run out low and long into the ground, not a star of flat plates.

## Deviations

- `radial_segments` is no longer the exact number of vertices round a trunk that has root ridges (the doc comment says so): the ridges need whole
  lobes. A flared tree's trunk has more sides than it asked for (a design default, SpeedTree sizes a trunk's radial segments from its flare and
  radius too). A caller that sets root ridges and wants a low-poly trunk sets `root_flare_count` to 0.
- `height_segments` is no longer the exact number of rings of a flared trunk, for the same reason.
- The linear fall-off becomes a squared one; a design default that follows "the zone of rapid taper", set from the pictures.

## Pending index

- Clair et al. 2003 and Crook, Ennos and Banks 1997 on buttress biomechanics: not in the corpus, not needed for a shape; `acquire` can be tried by
  a later pass that wants the ridge's height-to-length ratio as a measured number.
- No measured ridge profile (height against distance from the trunk) of a baobab or an oak is in the corpus; the profile here is the qualitative
  "rapid taper", and its constants are looks.

## What great looks like

At eye level a flared trunk meets the ground in **ridges that run out into the ground** and are lower and longer the farther they go: a trunk
that swells into its roots, six low fins on a baobab's bole, four soft ones on an oak, no plate that ends in a point at the grass and no star
in the top view. The plan outline of the foot is a smooth lobed shape. The trunk above the ridges is round, not a 12-gon. The foot is a
shape a game can plant on a slope (`TreeParams::base_radius()` is unchanged: it was always the ridge's reach).
