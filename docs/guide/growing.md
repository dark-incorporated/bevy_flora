# Growing a tree over time

How a tree changes with age, from the CPU rebuild to the vertex shader, and how to keep those rebuilds off the frame.

## Trees from files: `ProceduralTreeAsset` and `.tree.ron`

`TreeParams` is an asset. Spawn `ProceduralTreeAsset(handle)` in place of `ProceduralTree(params)` and the plugin gives the entity its `ProceduralTree` once the asset has loaded, and replaces it whenever the asset changes, so every tree that shares the handle follows an edit, made in code (`Assets<TreeParams>::get_mut`), in an inspector (the asset is registered for reflection) or in a file. With the `ron` feature the plugin loads `.tree.ron` files, with the `yaml` feature `.tree.yaml` files (the two features are independent), and with Bevy's `file_watcher` (this crate's `file_watcher` feature turns it on) saving one rebuilds its trees while the game runs, a few tenths of a second after the save: tune a tree without recompiling. `TreeParams::to_ron` and `to_yaml` write any tree as a file to start from (`cargo run --example tree_file --features ron -- --export oak`, with `--features ron,yaml` and `--yaml` for the YAML). A file may leave fields out, which keep their defaults; a misspelt field is an error that gives the line and the fields that exist; and a file that fails to load keeps the last good tree.

```rust,no_run
use bevy::prelude::*;
use bevy_flora::prelude::*;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, FloraPlugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    // assets/trees/maple.tree.ron, written with `TreePreset::Maple.params().to_ron()` and edited.
    let maple: Handle<TreeParams> = assets.load("trees/maple.tree.ron");
    for x in [-8.0, 0.0, 8.0] {
        commands.spawn((ProceduralTreeAsset(maple.clone()), Transform::from_xyz(x, 0.0, 0.0)));
    }
}
```

![The maple preset as exported to a tree file, and the same file with three values changed: a fuller, lighter crown](../media/tree_file.jpg)

*`cargo run --release --example tree_file --features ron` (add `file_watcher` to rebuild on save): left, `examples/assets/trees/maple.tree.ron` as exported; right, the same file with the branch density raised from 3 to 7, the leaf density from 4.5 to 7 and the leaf colour lightened.*

Pools are built from a value (`build_pool(assets.get(&handle).unwrap(), ..)`), so a pool does not follow later edits to the asset.

### `.tree.yaml`: the file the Cauldron saves

[The Cauldron](https://github.com/bevy-coven/bevy_grimoire) saves a species as `trees/<name>.tree.yaml`, and the `yaml` feature (`serde_yaml_ng` 0.10, the editor's own version, and no `ron`) loads it in the game: `assets.load("trees/old_oak.tree.yaml")` is a `Handle<TreeParams>` for `ProceduralTreeAsset` exactly as the `.tree.ron` one above, and `TreeParams::from_yaml(text)` / `to_yaml()` read and write the same text for code that holds it. The text is `serde_yaml_ng`'s for the type, so what either side wrote reads on the other:

```yaml
seed: 42
trunk:
  height: 8.0
  termination: LeaderBranch
style: Natural
crown: !Hull {tiers: 5, sides: 7, lift: 0.1, jitter: 0.5, trunk_only: false}
```

Fields left out take their defaults and a misspelt one is an error with its line, ``trunk: unknown field `hieght`, expected one of `height`, `radius`, ... at line 3 column 3``. A style that carries fields is a YAML tag (`!Hull`, `!Prism`), one that carries none is its name; only `true` and `false` are booleans (`yes` is an error). The forms `serde_yaml_ng` does not read for an enum, such as `crown: {Hull: {...}}`, are refused. A file with nothing in it is an error, not a tree of all defaults (`{}` is that), so a file watcher that reads a file between an editor's truncate and its write keeps the tree as it was. That guard catches an empty file only: YAML written in blocks stays valid when it is cut at a line, so a tool that saves a tree file should write a temporary file and rename it over the old one, as the Cauldron does. A save that does not read, or one with nothing in it, leaves every tree of the handle as it was, and the next good save is followed again.

### A file can say anything: `TreeParams::sanitized`

A `.tree.ron` is typed by a person, and an editor's number field passes through every value on the way to the one meant: `-`, `1e`, `1e6`, `NaN`. Every numeric field of `TreeParams` has a range, and the tree is built from the parameters held inside it: `TreeParams::sanitized()` reads a `NaN` as the field's default and any other value outside its range as the nearest end (a trunk `height` of `1e9` is 500 m, `branches.start` of `-1` is 0, `radial_segments` of `u32::MAX` is 64). The ranges are wide, at least ten times what the presets and the gallery's extreme scenarios use, so a preset is never touched and `sanitized()` borrows it as it is. `build_tree`, `build_lods`, `generate_skeleton` and `skeleton_mesh` do it for you, and `FloraPlugin` writes the result back into a `ProceduralTree` that is added or changed (and reads a `TreeAge` of `NaN` as 0), so the component shows the tree that is drawn; an editor that wants the value in force asks `params.sanitized()`.

What the ranges allow can still multiply to more wood or leaves than any tree has, so a tree has at most `MAX_NODES` (5 000) branches and `MAX_LEAVES` (60 000) leaves: generation stops adding wood at the first and drops the last nodes (the top of the crown) to fit the second. The 20 presets have at most 588 nodes and 4 630 leaves, the gallery's 40 m giant oak 893 nodes and about 21 000. The worst tree the ranges allow, a 500 m trunk with 5 000 branches or one with 20 000 leaves, builds in about a second and about 300 MB on an Apple M5, where unbounded parameters hung the build or ran the machine out of memory.

### A panel for it: `TreeParams::fields` and `set_field`

A tool that edits a species needs to know, for every number, what it is, what it is measured in and what range it may take, and `sanitized()` only clamps what arrives. `TreeParams::fields()` lists every number of a tree (96 of them: trunk, branches, strands, splits, mesh, foliage, wind, bark, growth, and the numbers of a fruit, a hull crown and a prism trunk when the tree has them) as a `ParamField`: its dotted `path` (the serde form's, `trunk.height`, `branches.strands.density`, `crown.Hull.tiers`), a `kind` (`Float` or `Count`), a `unit` (`Metres`, `Degrees`, `PerMetre`, `Age`, or `None` for a share, ratio or exponent: `unit.suffix()` is how a panel writes it), the `min` and `max` the generator holds it in and its `default`. The range is the one `sanitized()` applies, from one table, so a panel and the generator cannot disagree. It is the hard limit, wide on purpose, not a sensible slider range: a panel that wants one takes it from the presets it ships.

```rust
use bevy_flora::{ParamError, TreeParams, TreePreset};

let mut oak = TreePreset::Oak.params();
for field in TreeParams::fields().iter().take(3) {
    // A field per number: where it is now, and what it may be.
    let now = field.value(&oak).expect("the first numbers are a trunk's");
    println!("{}: {now}{} in {}..={}", field.path, field.unit.suffix(), field.min, field.max);
}
// An edit outside the range is refused before anything changes, with a sentence to show.
let refused = oak.set_field("trunk.height", 1e9).expect_err("1e9 m is not a tree");
assert!(matches!(refused, ParamError::OutOfRange { .. }));
println!("{refused}"); // `trunk.height` is held between 0 m and 500 m; 1000000000 is out of range
oak.set_field("trunk.height", 12.0).expect("12 m is a tree");
assert_eq!(oak.field("trunk.height"), Some(12.0));
```

`set_field(path, value)` refuses with a `ParamError`: an unknown path (naming the paths it is near, so `trunk.hieght` answers `trunk.height`), a part the tree does not have (the radius of a fruit on a tree that bears none: set `foliage.fruit` first), a `NaN` or infinite value, a count with a fraction, a value outside the range. A refusal changes nothing, and a value it takes is one `sanitized()` leaves as it is. A count travels as an `f32` (the largest is 256). Colours, enums, flags, the scans and the seed are not numbers in a range and stay with serde and reflection.

## A young tree's crown: `crown_lead`

A tree grows its trunk first and its branches as the trunk reaches them: a branch the trunk carries stands at a fraction `u` of the full trunk and is born when the trunk has grown to `u`. Left at that, a young tree is a bare pole until its trunk is as tall as its crown's foot, a third to a half of its life, and a sapling has no crown. `GrowthParams::crown_lead` (0 to 1) gives the crown a head start: a branch is born when the trunk has grown to `u * (1 - crown_lead)`, rides the trunk's tip, on the trunk's own axis and at the trunk's radius there, while the trunk is shorter than `u`, and stays at `u` once the tip has passed it. The crown forms at the top of the stem and the stem clears under it as the tip rises, which is the order a seedling grows in (Roggy et al. 2005: a seedling is an "unbranched main stem" with "simple leaves on the last nodes", and the stem branches later; Sumida et al. 2013: the crown base rises as the tree grows); a grown tree is the same at every value.

```rust
use bevy_flora::{NodeKind, TreeParams, TreePreset, generate_skeleton};

let oak = TreePreset::Oak.params(); // crown_lead 0.6
let mut waiting = oak.clone();
waiting.growth.crown_lead = 0.0; // the crown waits for the trunk: a bare pole at this age
let primaries_at_age_1_5 = |params: &TreeParams| {
    let aged = generate_skeleton(params).aged(1.5, &params.growth);
    aged.nodes.iter().filter(|n| n.kind == NodeKind::Primary).count()
};
assert_eq!(primaries_at_age_1_5(&waiting), 0); // the base's model: no branch yet
assert!(primaries_at_age_1_5(&oak) > 0); // eight, at the top of the stem
```

The presets take 0.6, the conifers (spruce, pine, cypress) 0.25 and the palm 0 (its crown opens when the trunk tops out). The lead has a price and a limit. A tree matures sooner, because births move earlier and durations do not: `Skeleton::mature_at` falls (an oak 14.1 to 13.1 in a ten-year growth), so a tree built at a fraction of `mature_at` is a little shorter than it was at that fraction; a game that wants the old timing sets 0. Above a lead of about 0.7 the young crown is a fan of bare spikes at the tip of the stem. `inspect --mode tree --age 2 --set growth.crown_lead=0.4` shows any value.

The [gallery](../gallery.md) shows a maple at ages 2, 3, 4 and 6 with and without the lead.

A young crown has leaves on it as soon as it has branches. `GrowthParams::leaf_threshold` is the share of a branch's growth at which its leaves start; the default is 0, a leaf is born with its branch and grows with it, and a branch that is a tenth grown carries leaves a tenth of the size of a grown one's (every leaf eases in from nothing, at its own turn along the branch). It used to be 0.5, a leaf waiting until its branch was half grown, and a ten-year oak had no leaf before year 2.4 (now 0.6, the maple 0.6, the apple 1.1, the birch 1.6); a grown tree is the same at every value. The palm sets 0.1 for its fronds and a species or a `.tree.ron` can set any value up to 1, a leaf only when its branch is grown.

```rust
use bevy_flora::{TreeParams, TreePreset, build_tree};

let oak = TreePreset::Oak.params(); // leaf_threshold 0: a leaf is born with its branch
let mut waiting = oak.clone();
waiting.growth.leaf_threshold = 0.5; // the old timing: a branch leafs when it is half grown
let leaf_vertices_at_age_1_5 = |params: &TreeParams| build_tree(params, 1.5).foliage.positions.len();
assert!(leaf_vertices_at_age_1_5(&oak) > 0); // a tuft at the top of the stem
assert_eq!(leaf_vertices_at_age_1_5(&waiting), 0); // bare spikes
```

## A young branch's twigs: `twig_lead`

A tree that leafs only its twigs (`FoliagePlacement::TerminalBranches` and `TipClusters`: the birch, poplar, redwood, cypress, bonsai, baobab and dragon tree) has a leaf only where a twig is, and a twig stands at a fraction `u` of its branch, near the end, and was born when the branch had grown to `u`: no branch leafed until it was nearly grown, and a young tree was a pole with a few specks (the first leaf of a ten-year birch at year 1.6, a dragon tree's at 6.4). `GrowthParams::twig_lead` (0 to 1) is the lead the trunk's branches have on the trunk (`crown_lead`, above), one level down: a twig is born when its branch has grown to `u * (1 - twig_lead)`, sits at the branch's tip while the branch is shorter than `u` and stays at `u` once the tip has passed it, so every young limb ends in a leafy tuft, which is how a shoot grows (Roggy et al. 2005, stage 1: "simple leaves on the last nodes"; sylleptic shoots, "developed immediately without bud resting period"). A grown tree is the same at every value, and so is its mesh, and 0 is the old model, the default.

```rust
use bevy_flora::{TreeParams, TreePreset, build_tree};

let birch = TreePreset::Birch.params(); // twig_lead 0.6
let mut waiting = birch.clone();
waiting.growth.twig_lead = 0.0; // a twig waits until its branch reaches the place it stands at
let leaf_vertices_at_age_1_5 = |params: &TreeParams| build_tree(params, 1.5).foliage.positions.len();
assert!(leaf_vertices_at_age_1_5(&birch) > 0); // a tuft on a limb
assert_eq!(leaf_vertices_at_age_1_5(&waiting), 0); // a pole
```

The lead also bears the two halves of a **fork** (`SplitParams`: a limb that ends in a Y whose halves go on). A fork's halves were born when the limb they continue was grown, so the baobab and the dragon tree, whose every limb forks and whose leaves hang on the twigs of the halves, were a bare bottle with stubs, or a bare pole, for half their growth (the baobab's first leaf at 6.0 of 12, the dragon tree's at 3.6 of 12). A dichotomous shoot's apex divides while it grows (Gola 2014), so with a lead the fork is born when its limb has grown to `1 - twig_lead` of its length and the limb carries it out on its tip as it lengthens: `twig_lead` is one number for everything a branch carries, twigs and forks. Five presets that leaf only their twigs set 0.6 (`TERMINAL_TWIG_LEAD`; at 1 the tree is nearly its grown self by year 4 of 10, at 0.35 it hardly differs from none), and the baobab and the dragon tree, three levels of wood from trunk to leaf, set 0.8 (`FORKING_TWIG_LEAD`: stubs with tufts at year 3 of 10, a young crown at 4, a full one at 5 to 6); every other preset takes 0, because their leaves are on every branch and `crown_lead` already brings them. A twig or a fork born earlier makes a tree mature sooner (`Skeleton::mature_at` falls) as the crown lead does. `inspect --mode tree --age 3 --set growth.twig_lead=0.4` shows any value, and the [gallery](../gallery.md)'s `twigold_*` scenarios show the old model beside `age_*`.

## Growing many trees: `GpuGrowth`

A growing tree normally rebuilds both meshes every frame, 0.1 to 0.4 ms of CPU per tree. Add `GpuGrowth` and the tree is built once, at maturity, and grown in the vertex shader: each frame the plugin ages the skeleton and writes a few kilobytes of per-node state, and nothing else is uploaded.

```rust,no_run
use bevy::prelude::*;
use bevy_flora::{FloraPlugin, GpuGrowth, Growing, ProceduralTree, TreeAge, TreePreset};

fn forest(mut commands: Commands) {
    for i in 0..200 {
        commands.spawn((
            ProceduralTree(TreePreset::Oak.params()),
            TreeAge(0.0),
            Growing::default(),
            GpuGrowth,
            Transform::from_xyz((i % 20) as f32 * 8.0, 0.0, (i / 20) as f32 * 8.0),
        ));
    }
}
```

Main-world cost per frame with every tree growing (a headless `App`, release build, Apple M-series, median of three runs):

| 200 growing trees | CPU rebuild | `GpuGrowth` |
|---|---|---|
| oak | 17.6 ms | 0.81 ms |
| willow | 25.4 ms | 0.90 ms |
| oak, 2 smoothing passes | 69.8 ms | 0.70 ms |

Shadows follow the growth (the prepass shares the vertex shader), and the grown frames match the CPU path: over 526 gallery scenarios the mean difference between the two renders is 0.03 of 255 (83 PNGs are byte-identical, the worst is a young willow at 1.16), and every leaf of an `AllBranches` tree is where the CPU tree puts it, at the size the CPU tree gives it. What differs, and why, is listed on `GpuGrowth` in the docs: smoothing is computed once on the mature mesh and deformed, side counts stay at the mature count, and the `Mesh` assets (picking, physics, culling) are the mature tree. It needs storage buffers in the vertex stage, so not WebGL2; there the trees grow on the CPU.

## Planting without a hitch: `BuildInBackground`

A tree is built in the frame it is spawned (or its `ProceduralTree` changes), on all cores, and that frame waits for it: a game that plants a chunk of trees as the player walks feels it. Add `BuildInBackground` and the tree is built on Bevy's async compute pool instead; the frame goes on, and the tree appears the frame its build is done, usually a few later (`TreeGenerated` is sent then; until its first build a tree has no `TreeRender` and draws nothing). The meshes are the same: a screenshot of a forest built either way is the same image, byte for byte.

```rust,no_run
use bevy::prelude::*;
use bevy_flora::prelude::*;

// A streamed chunk of the world comes in: plant its trees without stalling the frame.
fn plant_chunk(commands: &mut Commands, spots: &[Vec3]) {
    for (i, &at) in spots.iter().enumerate() {
        let mut oak = TreePreset::Oak.params();
        oak.seed = i as i32;
        commands.spawn((ProceduralTree(oak), BuildInBackground, Transform::from_translation(at)));
    }
}
```

The frame the trees are spawned in, measured in a headless `App` that does 8 ms of other work a frame (release build, Apple M4 Pro); the GPU uploads of their meshes come on top, in the frames their builds land:

| spawned in one frame | built in the frame | `BuildInBackground`: worst frame | all drawn after |
|---|---|---|---|
| 10 oaks | 4.0 ms | 0.3 ms | 2 frames |
| 50 oaks | 8.2 ms | 0.4 ms | 2 frames |
| 200 oaks | 22.8 ms | 0.5 ms | 3 frames |
| 200 cherries | 37.7 ms | 0.5 ms | 5 frames |

A change of parameters while a build runs starts a new one in its place (the tree keeps its old meshes until the new ones are in), and a change of age waits for it and is caught up after. A `Growing` tree is rebuilt in the background at every age too, so it shows each age a frame or two late; `GpuGrowth` trees build their mature meshes in the background and age in the frame, as they do without it. `forest --background` builds its trees this way.

## Distant trees for less: `TreeLod`

A `ProceduralTree` is drawn in full at every distance: an oak 150 m away costs as many vertices as the one beside the camera. Add `TreeLod` and it is drawn the way a pool draws its trees, from the same levels (`build_lods`): in full up close; from 30 m (`LodDistances::lod1`) without the branches thinner than 1.5 cm and with a third of the leaves, made larger to cover the same crown; from 80 m (`lod2`) with the limbs thicker than 5 cm and an eighth of the leaves; cross-fading over 2 m at each switch. There is no impostor: level 2 is drawn at every distance beyond `lod2`. The trees stay individual trees, which grow, change their parameters, keep their own looks and fall.

```rust,no_run
use bevy::prelude::*;
use bevy_flora::prelude::*;

fn plant(mut commands: Commands) {
    for i in 0..1000u32 {
        let at = Vec3::new((i % 40) as f32 * 8.0, 0.0, (i / 40) as f32 * 8.0);
        commands.spawn((ProceduralTree(TreePreset::Oak.params()), TreeLod::default(), Transform::from_translation(at)));
    }
}
```

![One oak at its three levels of detail, zoomed to the same size: the full tree, then fewer and larger leaves on the limbs and branches, then the limbs alone with a few large leaves](../media/tree_lod.jpg)

*The same oak at level 0 (25 m), level 1 (33 m) and level 2 (91 m), each zoomed to the same size.*

Measured with `forest --mode naive --offscreen --deterministic` (1920x1080, Apple M4 Pro, interleaved runs of 0.23.0):

| | without `TreeLod` | with `TreeLod` |
|---|---|---|
| 1 000 oaks, fully grown | 24.4 ms | 6.5 ms |
| 200 oaks growing on the CPU (`--mode cpu-live`) | 10.1 ms | 14.1 ms |

Every rebuild builds the coarse levels too, from the same skeleton, so a tree growing on the CPU pays for them with every new age; a `GpuGrowth` tree ignores `TreeLod`. Each coarse level adds two children to the tree, a wood and a leaf child (marked `plugin::TreeLodMesh`), drawn with the tree's own materials; a flowering tree's flowers ride in their leaves, as on a pool's. A felled tree drops them at the cut and falls in full. `forest --tree-lod` draws its trees this way, and `inspect --mode tree --lod a,b,c` photographs one through the switches.
