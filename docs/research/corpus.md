# Research corpus

The reading list per domain, by home-still stem (`distill_search` / `markdown_read`), or by URL for
a web source the corpus does not hold. Each system's own note (`docs/research/<system>.md`) quotes
what it rests on; this file only says what exists. Newest additions last in each section.

## Tree architecture and biomechanics

- `10.1371_journal.pone.0093535`: Minamino and Tateno 2014, "Tree branching: Leonardo da Vinci's
  rule versus biomechanical models" (the uniform stress and elastic similarity hypotheses).
- `10.1038_s41467-017-00995-6`: Eloy, Fournier, Lacointe and Moulia 2017, "Wind loads and
  competition for light sculpt trees into self-similar structures" (MECHATREE; wind-induced
  bending stress per branch).
- `10.3389_fpls.2022.971690`: "Stronger wind, smaller tree: testing tree growth plasticity through a
  modeling approach" (2022).
- `10.3389_fpls.2016.01095`: "Why be a shrub? A basic model and hypotheses for the adaptive values of
  a common growth form" (2016).
- `10.48044_jauf.2024.020`: "Tree trimming effects on 3-dimensional crown structure and tree
  biomechanics" (2024; measured sway frequency and displacement).
- `10.1038_s41467-025-60262-x`: "The global spectrum of tree crown architecture" (2025).
- `10.1038_s41467-023-44004-5`: "Edge effects on tree architecture exacerbate biomass loss of
  fragmented Amazonian forests" (2023).
- `10.1111_cgf.12282`: "Inverse procedural modelling of trees".
- `10.1145_3502220`: "Procedural urban forestry".
- `10.1111_cgf.13106`: "Interactive modeling and authoring of climbing plants" (2017; wind
  bending and breaking of branches).
- `10.48550_arxiv.2204.03237`: Yang, Wang and Huo 2022, "Rule-based Procedural Tree Modeling
  Approach" (survey of rule-based tree models; branch surfaces as generalized cylinders swept along
  the skeleton).
- `sig2024_Interactive_Invigoration_Volumetric_Modeling_of_Trees_with_Strands`: "Interactive
  Invigoration: Volumetric Modeling of Trees with Strands" (SIGGRAPH 2024; strand-based branch
  meshes against generalized cylinders, mesh generation times).
- `10.48550_arxiv.2306.09310`: Raistrick et al. 2023, "Infinite Photorealistic Worlds using
  Procedural Generation" (Infinigen: procedural trees and plants in a whole-scene generator).

## Plant growth and branching

- `10.1038_s41580-025-00851-2`: "Mechanisms of auxin action in plant growth and development".
- `10.1038_s41467-020-15893-7`: "Arabidopsis FHY3 and FAR1 integrate light and strigolactone
  signaling to regulate branching".
- `10.1038_s41598-017-14831-w`: "Climate change accelerates growth of urban trees in metropolises
  worldwide".
- `10.1111_cgf.13263`: "Tree Growth Modelling Constrained by Growth Equations" (2017; added 2026-10-30).
- `10.14214_sf.a8529`: "A functional model of tree growth and tree architecture" (1997; added 2026-10-30).
- `The Computational Beauty of Nature -- Anna's Archive`: Flake, "The Computational Beauty of Nature"
  (a general text on fractals and growth models; found in `catalog_recent` 2026-10-31, not read).
- `10.1145_378456.378505`: de Reffye, Edelin, Francon, Jaeger and Puech 1988, "Plant Models Faithful to
  Botanical Structure and Development" (SIGGRAPH '88; the architectural models of Halle, Oldeman and
  Tomlinson as a quantitative simulation of meristems: growth, ramification and mortality over a
  per-plant time unit; was in the catalog, listed 2026-10-31).
- `10.1145_3306346.3323039`: Makowski et al. 2019, "Synthetic silviculture" (SIGGRAPH 2019;
  ecosystems of up to 500K plants, a per-type maturity age; was in the catalog, listed 2026-10-31).
- Web, not indexed: Epic Games, "Procedural Vegetation Editor in Unreal Engine" (UE 5.8, the Grower's
  Cycles ("not equivalent to years") and Save Grower Preset),
  <https://dev.epicgames.com/documentation/unreal-engine/procedural-vegetation-editor-in-unreal-engine>.

## Phenology (leaf colour, leaf fall, blossom)

- `10.1038_s41586-022-05092-3`: "Warm springs alter timing but not total growth of temperate
  deciduous trees".
- `10.1038_s41559-022-01668-4`: "An earlier start of the thermal growing season enhances tree growth
  in cold humid areas but not in dry areas".
- `10.1038_s41467-022-28490-7`: "Forest fragmentation impacts the seasonality of Amazonian evergreen
  canopies".
- `10.1038_s41467-026-68989-x`: "Pantropical moist forests are converging towards a middle leaf
  longevity".
- `10.5194_bg-2015-619`: "Climate seasonality limits leaf carbon assimilation and wood productivity
  in tropical forests" (added 2026-10-31).
- `s2025-advances-materials-3`: SIGGRAPH 2025 "Advances in Real-Time Rendering in Games", a materials
  talk: a shipped renderer's vegetation materials take a season colour LUT and an alpha texture with two
  channels, one with and one without leaves, chosen by the season (8 season values; found in
  `catalog_recent` 2026-10-31). The 2015 to 2025 "Advances" notes (`s20NN-advances-*`) were indexed the
  same day; `distill_search` finds no other vegetation talk in them.

- `10.1093_treephys_tpaa058`: Dox et al. 2020, "Timeline of autumn phenology in temperate deciduous trees" (onset of foliar
  senescence of beech "in mid-late October" and of birch "in late September to mid-October" at 51 degrees N; listed
  2026-11-25 when `FloraSeason::of_date` was weighed and dropped, `docs/research/point-grid.md`).

## Tree condition and mortality (issue #87)

- `10.1038_s41467-020-18996-3`: "Tree mode of death and mortality risk factors across Amazon
  forests".
- `10.1038_s41559-017-0248-x`: "A multi-species synthesis of physiological mechanisms in
  drought-induced tree mortality".
- `10.1038_s41467-022-29289-2`: "Global field observations of tree die-off reveal hotter-drought
  fingerprint for Earth's forests".
- `10.1038_s41467-020-20455-y`: "Cross-scale interaction of host tree size and climatic water
  deficit governs bark beetle-induced tree mortality".
- `10.1038_s41467-019-12380-6`: "Tree height explains mortality risk during an intense drought".
- `10.3390_f8040137`: "Traditional and Novel Indicators of Climate Change Impacts on European Forest
  Trees" (Forests 2017; crown defoliation as the visual vitality indicator; added 2026-10-31).
- `10.1007_s10342-005-0085-3`: "Tree growth as indicator of tree vitality and of tree reaction to
  environmental stress: a review" (transparency and defoliation classes; mortality against
  transparency; added 2026-10-31).
- `10.3389_fpls.2026.1809811`: "Divergent climate-growth responses in radial growth of Chinese pine
  forests" (stands graded by crown dieback, about 10, 30, 50 and 80 per cent; added 2026-10-31).
- `10.1038_s41598-022-24833-y`: "Canopy dieback and recovery in Australian native forests following
  extreme drought" (a canopy health score per tree; added 2026-10-31).
- `10.3832_ifor0538-003`: Johnson and Jacob, "Monitoring the effects of air pollution on forest
  condition in Europe: is crown defoliation an adequate indicator?" (iForest 2010; in the catalog,
  not yet converted when added 2026-10-31).
- `10.1016_j.scitotenv.2020.141792`: "From the comfort zone to crown dieback: Sequence of physiological
  stress thresholds in mature European beech trees" (the sequence under progressive drought: early
  defoliation, embolism, crown dieback exceeding 20% in the year after; added 2026-10-31).
- `10.1111_plb.13467`: Frei et al., "European beech dieback after premature leaf senescence during the
  2018 drought in northern Switzerland" (mortality rising monotonously over time; added 2026-10-31).
- `10.1051_forest:2006042`: Bréda, Huc, Granier and Dreyer, "Temperate forest trees and stands under severe
  drought: a review of ecophysiological responses, adaptation processes and long-term consequences"
  (Annals of Forest Science 2006; the 2003 drought's premature leaf shedding in beech, canopy leaf area
  index falling in August with the fallen leaves still green; added 2026-10-31).

## Game objects and entity state (`TreeCondition`, `FloraIndex`)

- `Game Engine Architecture, Third Edition` (Gregory; home-still doc id begins with that title): chapter
  16, the game object as attributes (state) and behaviours; component-based object models.
- `10.1145_3748522.3779910`: Tasnim and Zhao, "The Essence of Entity Component System" (components
  added to and removed from entities; archetype ECS semantics; added 2026-10-31).
- `10.1145_3763050`: Redmond et al., "Exploring the Theory and Practice of Concurrency in the
  Entity-Component-System Pattern" (added 2026-10-31).
- Web, not indexed: Timberborn's plant states (alive, dying, dead), as one mod's notes on the decompiled
  game record them, <https://github.com/timbermods/dam-good-maps/pull/742>.

## Wildfire

- `10.1038_s41598-019-55036-7`: "Short-interval wildfire and drought overwhelm boreal forest
  resilience".
- `10.1038_s41598-017-06747-2`: "Small fire refugia in the grassy matrix and the persistence of
  Afrotemperate forest in the Drakensberg mountains".
- `sig2024_Scintilla_Simulating_Combustible_Vegetation_for_Wildfires`: "Scintilla: Simulating
  Combustible Vegetation for Wildfires" (SIGGRAPH 2024; per-plant fuel and ignition; added 2026-10-30).

## Wind animation (shipping games and technique)

- `GPU Gems- Programming Techniques, Tips and Tricks for -- Randima Fernando; ...` (home-still doc
  id begins with this): GPU Gems 1, chapter 7, Pelzer, "Rendering Countless Blades of Waving Grass"
  (the Codecreatures Benchmark: per-cluster, per-vertex and per-object wind in the vertex shader).
- Web, not indexed: GPU Gems 3, chapter 16, Sousa, "Vegetation Procedural Animation and Shading in
  Crysis",
  <https://developer.nvidia.com/gpugems/gpugems3/part-iii-rendering/chapter-16-vegetation-procedural-animation-and-shading-crysis>.
- Web, not indexed: GPU Gems 3, chapter 6, Zioma, "GPU-Generated Procedural Wind Animations for
  Trees" (Battlefield-era DICE),
  <https://developer.nvidia.com/gpugems/gpugems3/part-i-geometry/chapter-6-gpu-generated-procedural-wind-animations-trees>.

## Rendering, level of detail, impostors

- `book_real_time_rendering_4th_akenine`: Real-Time Rendering, 4th edition (vegetation instancing,
  chapter 18).
- `book_level_of_detail_3d_graphics_luebke`: Luebke et al., "Level of Detail for 3D Graphics".
- `s2008-advances-full-course-notes-5`: SIGGRAPH 2008 "Advances in Real-Time Rendering" course notes
  (CryEngine terrain and vegetation).
- Web, not indexed: SpeedTree Modeler manual (Unity), "Branch generator properties", Segments:
  Radial (Absolute, + Relative from the branch radius) and Dynamic LOD,
  <https://docs.unity3d.com/speedtree-modeler/manual/branch-generator-properties.html>.

## Spatial queries (`FloraIndex`)

- `book_real_time_collision_detection_ericson`: Ericson, "Real-Time Collision Detection", chapter 7
  (uniform grids: dense, sparse and hashed storage; a hashed grid holds only the occupied cells).
- `10.1145_1730804.1730814`: Laine and Karras 2010, "Efficient Sparse Voxel Octrees" (quotes the
  Amanatides and Woo regular-grid traversal: the next-plane `t` values per axis, step along the
  smallest).
- `eth-cgl-sim_anim-Sol14a`: "SPH Fluids in Computer Graphics" (the hashed grid's occupancy:
  "generally sparsely filled").
- `10.1111_j.1467-8659.2005.00829.x`: Teschner et al. 2005, "Collision Detection for Deformable
  Objects" (spatial subdivision and hashing for neighbourhood queries).
- Web, not indexed: Clark and Evans 1954, "Distance to Nearest Neighbor as a Measure of Spatial
  Relationships in Populations", doi `10.2307/1931034` (paywalled); the 1979 generalisation to k
  dimensions, doi `10.2307/1937660`.

## Parameter limits and hostile inputs (`TreeParams::sanitized`)

- `10.1111_cgf.12744`: Computer Graphics Forum, related work on Weber and Penn 1995 ("up to 80 parameters"; answers
  `distill_search`, no catalog entry).
- `10.1093_treephys_tpac065`: Aye, Brännström and Carlsson 2022, "Prediction of tree sapwood and heartwood profiles
  using pipe model and branch thinning theory" (the number of tips limited by light and space, `1 <= d <= 3`).
- `10.1111_cgf.13263`: Guo, Zhang, Li, Deussen and Yi 2017, "Tree Growth Modelling Constrained by Growth Equations"
  (the loop count `LoS` after which a tree stops growing).
- Web, not indexed: Rust standard library, `f32::clamp` ("returns NaN if the initial value was NaN"; panics if `min >
  max`), <https://doc.rust-lang.org/std/primitive.f32.html#method.clamp>. SpeedTree Modeler's branch Clamp group, in
  the manual page listed above.

## Tree files (`.tree.ron`, `.tree.yaml`)

- `10.1109_38.736469`: Lintermann and Deussen 1999, "Interactive Modeling of Plants" (a plant type is a parameter set a
  tool edits and a program turns into geometry; "models can easily be reused and changed in order to get new tree
  models").
- Web, not indexed: Unity, "Format of text serialized files" (Unity's assets are a subset of YAML; floats are written
  losslessly), <https://docs.unity3d.com/Manual/FormatDescription.html>. `serde_yaml_ng` 0.10.0, crate documentation
  (enums as `!Tag`, "This version only support the YAML Specification 1.1") and source (`src/de.rs`
  `RepetitionLimitExceeded`, `recursion_check`; `src/ser.rs` `serialize_f32`), <https://docs.rs/serde_yaml_ng/0.10.0/serde_yaml_ng/>.
- The last 200 `catalog_recent` events (2026-11-17 to 2026-11-20) hold no tree, plant, foliage, L-system, phenology,
  fire-spread, impostor, wind or felling document that this file lacks.

## Parameter panels (`TreeParams::fields`)

- `10.1111_cgf.12744`: the related-work passage on Weber and Penn 1995 (no catalog entry; "requiring adjustment of up to
  80 parameters"; already listed above for the limits).
- Web, not indexed: Epic Games, "Metadata Specifiers in Unreal Engine" (`ClampMin`, `ClampMax`; "Metadata only exists in
  the editor"), <https://dev.epicgames.com/documentation/en-us/unreal-engine/metadata-specifiers-in-unreal-engine>.
  Unity, SpeedTree Modeler, "Branch generator properties" (a `Clamp` group of Min and Max per property),
  <https://docs.unity3d.com/speedtree-modeler/manual/branch-generator-properties.html>. `bevy_reflect` 0.20.0
  `src/attributes.rs` (a range declared on a field with `#[reflect(@RangeInclusive::<f32>::new(0.0, 1.0))]`, read from
  `TypeInfo`).
- The last 200 `catalog_recent` events were re-read on 2026-11-25 (the same 2026-11-17 to 2026-11-20 window as
  iteration 13: no new tree, plant, foliage, phenology, fire, impostor, wind or felling document).

## Placement rules and keeping clear (`PointGrid`)

- `10.1145_3502220`: Benes et al. 2022, "Procedural Urban Forestry" (planting rules are distances: "Poisson-disc distribution
  (minimal distance requirement) among plants and from the building envelope"; already listed above).
- `10.1890_1051-0761(2006)016[0540:naoctc]2.0.co;2`: Canham et al. 2006, "Neighborhood analyses of canopy tree competition
  along environmental gradients in New England forests" (a neighbourhood is a radius, 3.2 to 19.8 m for adult trees, and the
  radius belongs to the target species).
- `10.1111_cgf.12276`: a survey of procedural modelling for virtual worlds (the layers of a world interact: "the execution of
  each pm method might have to take into account the location, type and properties of other features"; the catalog title is
  empty).
- `book_real_time_collision_detection_ericson`: Ericson (hashed grids; listed above).
- Web, not indexed: Bridson 2007, "Fast Poisson Disk Sampling in Arbitrary Dimensions" (the background grid `scatter.rs` uses).

## Mesh seams and vertex welding (test helpers, collision meshes, tools)

- `book_real_time_collision_detection_ericson`: Ericson, *Real-Time Collision Detection*, 12.5 "Vertex welding" (a hashed grid
  whose cell is at least twice the welding distance, the neighbouring cells looked at, simultaneous against sequential welding)
  and chapter 11 (absolute and relative tolerances; listed above for hashed grids).
- `s2007-advances-pdf-slides-2-8-mb-2`: Oat (AMD), "Real-Time Wrinkles", SIGGRAPH 2007 (a UV seam's vertices "may have the same
  object-space positions" yet are two vertices in the buffer; a spatial hash of the position as the vertex's identity).
- `10.48550_arxiv.2204.03237`: Yang, Wang and Huo 2022 (listed above; the generalized cylinder's swept disk is a ring whose seam
  the texture cuts).
- The last 200 `catalog_recent` events were re-read on 2026-11-25 (2026-11-17 to 2026-11-20 again: nothing on trees, plants,
  foliage, phenology, fire, impostors, wind or felling).

## Palms, fronds and monopodial architecture (`LeafStyle::Frond`, the palm preset)

- `10.1145_378456.378505`: de Reffye, Edelin, Francon, Jaeger and Puech 1988, "Plant Models Faithful to Botanical Structure and
  Development", SIGGRAPH 88 (Corner's model: "one order 1 axis and no ramification at all. These plants are monopods; examples
  include coconut trees and date palm trees", citing Halle, Oldeman and Tomlinson's architectural models; quoted with `cite`).
- `book_real_time_rendering_4th_akenine`: Akenine-Moller et al., *Real-Time Rendering*, 4th ed., 6.6 (SpeedTree "represent[s] and
  simplif[ies] a model with large meshes of alpha-textured sets of leaves and limbs", alpha to coverage "for overlapping grassy
  fronds"; quoted with `cite`).
- `10.1371_journal.pone.0140384`: a palm-leaf physiology paper, read and not used (nothing on the leaf's shape).
- Not in the corpus, read as web pages: the Missouri Botanical Garden *Cocos nucifera* page and SpeedTree's "Frond generator"
  manual page (both cited in `palm-fronds.md`). The last `catalog_recent` re-scan (2026-12-19) found no palm, frond or
  monopodial-architecture paper; Halle, Oldeman and Tomlinson 1978 and Corner 1966 are pending.

## Leaves on a young shoot (`GrowthParams::leaf_threshold`)

- `10.1051_forest:2005048`: Roggy et al. 2005 (listed above; stage 1, "seedlings with unbranched main stem (order 1 axis, A1)
  and simple leaves on the last nodes", checked with `cite`).
- `10.1093_treephys_tpy041`: Fernandez-de-Una et al. 2018, Tree Physiology (leaf development "recorded as completed when most
  leaves and needles were mature, i.e., fully unfolded and dark-green coloured"; the sentence before it is lost by the
  converter).
- `10.1371_journal.pone.0089724`: "A phenological timetable of oak growth under experimental drought and air warming" (the
  number of flushes per oak falls with age, 2.4 to 1.5 over three years; checked with `cite`).
- `transvoxel_dissertation_lengyel2010`: Lengyel 2010, *Voxel-Based Terrain for Real-Time Virtual Simulations* (the cost of very
  small triangles: "a large portion of the fragments processed correspond to dead pixels belonging to quads"; checked with
  `cite`; its catalog title is empty).
- Web, not indexed: the SpeedTree Modeler manual, "Leaf mesh generator properties", Growth, Timing ("Parent", "Parent's start and
  end", "In place").
- The `documents` list (`added_after` 2026-12-19, the current corpus tool; `catalog_recent` no longer exists) shows three
  additions on 2026-12-19 (S-MARC, a quantum spin-systems paper, InstantID): nothing on trees, plants, foliage, phenology,
  fire, impostors, wind or felling. `discover providers` for leaf expansion against shoot extension returned orchard-crop
  gas-exchange papers only, and Semantic Scholar rate-limited the call.

## Twigs born on a growing branch (`GrowthParams::twig_lead`)

Searches (`recall`, `documents`, in the `academic` store) for sylleptic and proleptic shoots, a shoot's leaves "on the last nodes",
and a young tree's branching order found what the note quotes:

- `10.1093_aob_mcy232`: Prats-Llinas et al. 2019, Ann. Bot. (peach: "three types of shoots can be distinguished depending on the
  time of their appearance: sylleptic, proleptic and epicormic"; checked with `cite`).
- `10.1371_journal.pone.0127539`: Ben Sadok et al. 2015, PLoS ONE (olive, the juvenile phase: sylleptic shoots are "shoots
  developed immediately without bud resting period"; checked with `cite`).
- `10.1051_forest:2005048`: Roggy et al. 2005 (already quoted in `crown-lead.md`: stage 1 "seedlings with unbranched main stem
  (order 1 axis, A1) and simple leaves on the last nodes"; checked again with `cite`).
- Web, not indexed: the SpeedTree Modeler 10 manual, "Branch generator properties", Growth, Timing ("Parent", "In place",
  "Parent's start and end").
- The `documents` list (`added_after` 2026-12-19T12:00:00Z) showed no new document since the last pass: nothing to re-scan.
  None of the corpus papers is about a redwood's or a cypress's twig order; the preset values of those two are looks (a leaf
  card is a spray of needles), not sourced numbers.

## Standing dead trees (`TreePreset::DeadTree`)

Searches (`recall`, `discover`) for snag decay classes and what a standing dead tree keeps of its crown found what
`docs/research/dead-tree.md` quotes:

- `10.1186_1750-0680-6-14`: Domke, Woodall and Smith 2011, Carbon Balance and Management (the Forest Service inventory's five decay classes
  of a standing dead tree: limbs, top, bark; acquired 2026-12-20; the passages checked with `cite`).
- `10.1186_s42408-023-00175-6`: Reed et al. 2023, Fire Ecology (needle loss within two years of death and broken tops by year five;
  already in the corpus, checked with `cite`).
- `10.1371_journal.pone.0196712`: "When a tree falls: Controls on wood decay predict standing dead tree fall" (2018; in the corpus, not used).
- Not acquired (no open-access copy, `acquire` answered so): `10.1016/j.foreco.2007.09.008` (decay-class dynamics of standing dead trees,
  Quebec boreal forest) and `10.2737/nrs-gtr-97` (*Wood decay in living and dead trees: a pictorial overview*).
- Web, not indexed: the SpeedTree Modeler 10 manual, "Branch generator properties", Break (Chance, Spot).

## Root ridges and the base of a flared trunk (`trunk.root_flare_*`)

`documents` (`added_after` 2026-12-20) showed nothing new since the last pass (the three documents listed above). Searches (`recall`, `distill`)
for buttress roots, root flare and a baobab's trunk found what `docs/research/root-ridges.md` quotes:

- `10.48044_jauf.2010.020`: Day, Wiseman, Dickinson and Harris 2010, *Arboriculture & Urban Forestry* ("buttress roots", "the zone of rapid
  taper"; in the corpus, passages checked with `cite`). Its reference list names Clair et al. 2003 (*Am. J. Bot.* 90:1349, "Biomechanics of
  buttressed trees") and Crook, Ennos and Banks 1997 (*J. Exp. Bot.* 48:1703); neither is in the corpus.
- `PBR3_07_Sampling_and_Reconstruction`: Pharr, Jakob and Humphreys, *Physically Based Rendering*, 3rd ed., chapter 7 (the sampling theorem; in the corpus).
- `10.1007_s00468-014-0987-0`: "Massive aerial roots affect growth and form of *Dracaena draco*" (already listed, not used here).
- Web, captured this pass to the `web` store (`822d385d4b52022dd4ec852dae47bac0`): the SpeedTree Modeler 9 manual, "Branch generator"
  (<https://docs9.speedtree.com/modeler/doku.php?id=branch_generator>), Displacement, Flares and Segments.

## Conifer foliage and the needle cluster (`foliage.needle_width`)

`documents` (`added_after` 2026-12-20T08:30) showed nothing new since the last pass. Searches (`recall`, 12 queries) for spruce and pine crown
foliage, needle clumping and conifer boughs in games found what `docs/research/needle-width.md` quotes, and little else (physiology papers
that measure stomatal conductance, biomass and leaf area, none with a shape a mesher can use):

- `10.1371_journal.pone.0254599`: Osone, Hashimoto and Kenzo 2021, *PLOS ONE* (Cryptomeria japonica and Chamaecyparis obtusa; the conifer shoot
  as a clump, and SPAR, the shoot silhouette's area over the needles' projected area: "A smaller SPAR means higher needle clumping"); in the
  corpus since 2026-10-12, quoted for the first time here and checked with `cite`.
- `bfb9fbc00846af8b994954f7d88dddbb` (`web`): the SpeedTree Modeler 9 manual, "Frond generator" (a mesh that lies along a branch spine, a ribbon,
  Gravity, Fold and Curl), captured 2026-12-20 from `https://docs9.speedtree.com/modeler/doku.php?id=frond_generator`.
- `book_real_time_rendering_4th_akenine`: 6.6 once more (SpeedTree "represent[s] and simplif[ies] a model with large meshes of alpha-textured sets
  of leaves and limbs"; listed above).

## Broadleaf crowns (birch, poplar; `presets.rs`)

`documents` (`added_after` 2026-12-20T14:30) showed nothing new from the corpus's own growth since iteration 27. Added this pass for
`docs/research/birch-poplar-crowns.md` (passages checked with `cite`):

- `10.20659_jfp.7.2_79`: Mizoue 2001, "Fractal Analysis of Tree Crown Images in Relation to Crown Transparency" (*J. For. Plann.* 7; crown
  transparency as the share of sky inside the crown's polygon, read from the Swiss and British reference photographs; in the corpus since 2026-10-12,
  first used here).
- `10.32473_edis-st501-1993`: Gilman and Watson, *Populus nigra* 'Italica': Lombardy Poplar (UF/IFAS EDIS ENH-660; "a slender column of many short,
  upward-pointing branches", 40 to 60 feet by 10 to 12 feet; acquired 2026-12-20).
- `10.1093_aob_mcg052`: Kull, Tulva and Vapaavuori 2003, "Influence of elevated CO2 and O3 on *Betula pendula* Roth crown structure" (*Annals of
  Botany* 91; shoot ramification and dimorphism, lowest living branches of 5 to 8 m field birches 0.5 m from the ground; acquired 2026-12-20).
- `0cd3ba8d96c9e5ea0a81d91d6fc325e7` (`web`): the SpeedTree Modeler 9 manual, "Level of detail"
  (<https://docs9.speedtree.com/modeler/doku.php?id=kcgameslod>; "key to maintaining the silhouette and keeping the" fullness of the tree), captured 2026-12-20,
  converted and cited the same pass.
- `10.32473_edis-st097-1993`: Gilman and Watson, *Betula pendula*: European Birch (UF/IFAS EDIS ST-097; crown shape "oval, pyramidal, weeping", crown
  density "open", spread 15 to 25 feet over a height of 40 to 50 feet, "branches droop"; acquired 2026-12-20, converted and cited the same pass).
