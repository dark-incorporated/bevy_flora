# Media

Every image, clip and video in this repository, with the command that regenerates it, the date it was
captured and the crate version it shows. Nothing here is in Git LFS. The README, the guide pages and
[the gallery](../gallery.md) reference these by a relative path, so crates.io serves them from
`https://github.com/bevy-coven/bevy_flora/raw/HEAD/docs/media/<file>` too.

Frames come from the crate's own capture paths: `capture_growth` (one tree, a grove, a year, a shake, a
fell, a fire, a push, a chop or a harvest), `playground --demo`, `isometric --demo`, or `inspect` for a
single staged photograph. A clip is encoded from numbered PNG frames; a still is one of those frames, or
one `inspect` render.

The clips are deterministic (the clock steps a fixed 1/24 s a frame), so a re-record of unchanged code
comes out frame-identical on one machine; another GPU may differ by a level here and there. `AGENTS.md`
has the full release recipe, including the palette each clip is quantised to.

## Budgets

House style: a clip is one idea, 3 to 8 seconds, looping, at most 960 px wide, 15 fps and 4 MB; a still
is a PNG or JPEG at most 1280 px on its long side. Two clips here are over the 4 MB budget because the
palette they need is larger — see the table. A video over 8 seconds belongs in the book, not here.

## Clips

| File | Shows | Capture | Date | Version |
|---|---|---|---|---|
| `growth.gif` | The maple preset growing from a bare trunk to a full crown; 480x360, 24 fps, 8 s, 5.2 MB | `cargo run --release --example capture_growth -- --preset maple --out target/capture/growth` | 2026-12-20 | 0.51.0 |
| `grove.gif` | Eight species growing in turn, a gust front crossing them; 560x315, 20 fps, 8 s, 7.2 MB | `cargo run --release --example capture_growth -- --grove --out target/capture/grove` | 2026-12-20 | 0.51.0 |
| `seasons.gif` | The grove through autumn, leaf fall, snow and spring blossom; 560x315, 20 fps, 8 s, 6.6 MB | `cargo run --release --example capture_growth -- --seasons --out target/capture/seasons` | 2026-12-20 | 0.51.0 |
| `shake.gif` | Two axe hits swing one tree each, then a blast swings the grove; 560x315, 20 fps, 8 s, 5.7 MB | `cargo run --release --example capture_growth -- --shake --out target/capture/shake` | 2026-12-20 | 0.51.0 |
| `fell.gif` | An oak notched by four blows, cut, and falling to its limbs; 560x315, 20 fps, 8 s, 3.9 MB | `cargo run --release --example capture_growth -- --fell --out target/capture/fell` | 2026-12-20 | 0.51.0 |
| `fire.gif` | The grove at dusk with a fire running through it on the wind; 560x315, 20 fps, 8 s, 4.4 MB | `cargo run --release --example capture_growth -- --fire --out target/capture/fire` | 2026-12-20 | 0.51.0 |
| `push.gif` | A body walking through shrubs, the stems bending aside and closing; 560x315, 20 fps, 8 s, 4.5 MB | `cargo run --release --example capture_growth -- --push --out target/capture/push` | 2026-12-20 | 0.51.0 |
| `chop.gif` | A woodcutter felling a row of four trees, each found by `FloraIndex`; 560x315, 20 fps, 8 s, 5.4 MB | `cargo run --release --example capture_growth -- --chop --out target/capture/chop` | 2026-12-20 | 0.51.0 |
| `harvest.gif` | An apple tree shaken, another picked into a basket; 560x315, 20 fps, 8 s, 2.9 MB | `cargo run --release --example capture_growth -- --harvest --out target/capture/harvest` | 2026-12-20 | 0.51.0 |
| `playground.gif` | First person: shake, pick, notch, fell, buck, rain; 560x315, 16 fps, 8 s, 7.1 MB | `cargo run --release --example playground -- --demo --out target/capture/playground` | 2026-12-20 | 0.51.0 |
| `isometric.gif` | An orthographic camera zooming over a pooled forest, the walker seen through the trees; 560x315, 16 fps, 8 s, 7.1 MB | `cargo run --release --example isometric -- --demo --out target/capture/isometric` | 2026-12-20 | 0.51.0 |

`playground.gif` and `isometric.gif` are 7.1 MB, over the 4 MB budget: a first-person scene with a HUD
and a dither fade does not survive a 96-colour palette, so they are quantised to 64 colours at 16 fps.
They are the two clips a future release should shrink (a 12-second scene cut to 8, or a 480 px width)
rather than re-palette.

Encode a clip from its frames, once they are in `target/capture/<name>/`:

```sh
ffmpeg -y -framerate 24 -i target/capture/growth/frame_%04d.png \
  -vf "fps=24,scale=480:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=bayer:bayer_scale=3:diff_mode=rectangle" \
  docs/media/growth.gif
```

`AGENTS.md` has the exact ffmpeg line for each clip, and the sizes to check it against.

## Stills

| File | Shows | Command | Date | Version |
|---|---|---|---|---|
| `still.png` | The mature maple preset from the front: trunk, limbs, scanned bark, leaf cards | `cargo run --release --example inspect -- --out target/still --preset maple --mode tree --distance 15 --yaw 20 --eye 4 --look 0.5 --size 1280x900` | 2026-10-31 | 0.47.0 |
| `scatter.jpg` | A scattered autumn forest with groves and a clearing, from above one edge | `cargo run --release --example forest -- --trees 3000 --spacing 7 --scatter oak:3,birch:2,maple:2,pine:1 --grove 60 --clearing 25 --season 1,0 --eye 0,45,-200 --at 0,0,-20 --wind 0 --deterministic --screenshot scatter.png` | 2026-10-12 | 0.12.0 |
| `stand.jpg` | A pine forest with a stand of scarlet maples whose edge bends with the groves | `forest --trees 3000 --scatter pine:1,maple:1 --grove 30 --stand 0,0,45 --season 0.8,0 --eye 0,60,-150 --wind 0 --deterministic --screenshot stand.png` | 2026-10-13 | 0.35.0 |
| `undergrowth.jpg` | Eye level in a birch grove, shrubs in thickets between the trunks | `forest --trees 1500 --spacing 7 --scatter oak:3,birch:2,maple:2 --grove 30 --clearing 14 --undergrowth shrub:2.5 --eye -14,1.8,-30 --at 6,1,0 --fov 55 --sun 20,25,-30 --wind 0 --deterministic --screenshot undergrowth.png` | 2026-10-12 | 0.16.0 |
| `footing.jpg` | Two oak trunks on a 25° slope: stood under its centre, and at its footing | `inspect --preset oak --mode tree --slope 25 --distance 4 --eye 0.6 --look 0.04` (and `--on-centre`) | 2026-10-12 | 0.18.0 |
| `terrain.jpg` | A wooded valley of rolling hills, every tree planted at its footing | `forest --trees 3000 --spacing 7 --scatter oak:3,birch:2,pine:2,maple:1 --grove 50 --clearing 30 --terrain 14 --undergrowth shrub:3 --eye 0,2,0 --at -80,8,0 --fov 50 --wind 0.3 --deterministic --screenshot terrain.png` | 2026-10-12 | 0.18.0 |
| `tree_lod.jpg` | One oak at level 0, 1 and 2, each zoomed to the same size | `inspect --mode pool --lod ... --constant-size` | 2026-10-12 | 0.23.0 |
| `tree_file.jpg` | A tree file as exported, and the same file with three values changed | `cargo run --release --example tree_file --features ron` | 2026-10-12 | 0.15.0 |
| `willow.jpg` | The willow preset at 14 m, left as 0.47.1 drew it (a fence of wires with a leaf now and then), right with strand leaves (a leafy curtain to the grass); 1280x540, two crops of one view | `inspect --preset willow --mode pool --distance 14 --eye 2.5 --fov 40 --yaw 20` with the 0.47.1 binary (left) and the build of iteration 16 with strand leaves (right; the willow's crown changed after it, so today's binary draws `willow-habit.jpg`), each cropped to 640x540 from x 160 | 2026-11-25 | 0.47.1 (left), iteration 16, before 0.48.0 (right) |
| `leaf-on-a-young-shoot.jpg` | The maple preset at ages 1.5, 2, 3 and 4 of a ten-year growth, eight 400x400 renders: top row with `growth.leaf_threshold` 0.5 (the 0.49.0 timing: a leaf waits until its branch is half grown, bare spikes until year 3), bottom row with the preset's 0 (a leaf is born with its branch: a leafy tuft from year 1.5); 1624x812, 87 KB | `inspect --preset maple --mode tree --age <1.5\|2\|3\|4> --constant-size 0.85 --size 480x480 --yaw 30 [--set growth.leaf_threshold=0.5]`, tiled with `montage -tile 4x2 -geometry 400x400+3+3` | 2026-12-19 | unreleased, 0.50.0 |
| `crown-lead.jpg` | The maple preset at ages 2, 3, 4 and 6 of a ten-year growth, eight 400x400 renders: top row with `growth.crown_lead` 0 (the 0.49.0 model: a bare pole until the trunk reaches the crown's foot), bottom row with the preset's 0.6 (a crown at the top of the stem from year 2); 1624x812, 101 KB | `inspect --preset maple --mode tree --age <2\|3\|4\|6> --constant-size 0.85 --size 480x480 --yaw 30 [--set growth.crown_lead=0]`, tiled with `montage -tile 4x2 -geometry 400x400+3+3` | 2026-12-19 | unreleased, 0.50.0 |
| `twig-lead.jpg` | The birch at ages 2 and 4, the redwood at 3 and grown and the cypress at 2 and grown, twelve 400x400 renders: top row with `growth.twig_lead` 0 and 0.50.0's `foliage.leaf_size`, `foliage.density`, `branches.density` and `branches.sub_branch_count` (a pole, or a spar of bare spikes with a few specks), bottom row as the presets draw them (a leafy tuft on every limb, a conical redwood, a dense dark cypress); 2436x812, 104 KB | `inspect --preset <birch\|redwood\|cypress> --mode tree --age <2\|4\|3\|100> --constant-size 0.85 --size 480x480 --yaw 30 [--set growth.twig_lead=0 ...]`, tiled with `montage -tile 6x2 -geometry 400x400+3+3` | 2026-12-20 | unreleased, 0.51.0 |
| `fork-lead.jpg` | The baobab and the dragon tree at ages 2, 3, 4 and 6 of a ten-year growth, sixteen 400x400 renders: first and third rows as they were drawn before this change (`twig_lead` 0.6, a fork born when its branch is grown: a bare bottle trunk with stubs, a pole with a few bare limbs and specks), second and fourth rows as the presets draw them (a fork born with its branch, `twig_lead` 0.8: a ring of forked limbs in leaf at year 3, a young crown at 4, a full one at 6; the dragon tree in tufts at 3 and an umbrella at 4); 1616x1616, 163 KB | `inspect --preset <baobab\|dragon_tree> --mode tree --age <2\|3\|4\|6> --distance 22 --constant-size 0.7 --size 400x400 --yaw 30` with the binary of the commit before this change (rows 1 and 3, `a1a4ec6`) and with this one (rows 2 and 4), each row tiled with `montage -tile 4x1 -geometry +2+2`, the rows joined with `magick ... -append` | 2026-12-20 | unreleased, 0.51.0 |
| `species-crowns.jpg` | The baobab, dragon tree, Japanese maple and bonsai grown, eight 400x400 renders: top row as 0.50.0 drew them (a bottle trunk with two stubs of limb, a pole with two limbs, a pole with five thin spokes, a pole with two tufts), bottom row as the presets draw them (a bole under massive forked limbs, an umbrella of forked limbs, a mound of arching limbs in leaf, a twisted trunk with leaf pads); 1624x812, 113 KB | `inspect --preset <baobab\|dragon_tree\|japanese_maple\|bonsai> --mode tree --constant-size 0.55 --size 480x480 --yaw 30`, the top row with the 0.50.0 binary, tiled with `montage -tile 4x2 -geometry 400x400+3+3` | 2026-12-20 | unreleased, 0.51.0 |
| `dead-tree.jpg` | The dead tree preset at seeds 42, 1, 2 and 3, eight 400x400 renders: top row as 0.50.0 drew them (a leaning post of grey wood with one or two stubs of limb), bottom row as the preset draws it (a trunk that keeps its girth under a bare crown of stout limbs, a few thin twigs, the grey wood); 1624x812, 82 KB | `inspect --preset dead_tree --mode tree --seed <42\|1\|2\|3> --constant-size 0.55 --size 480x480 --yaw 30`, the top row with the 0.50.0 binary (`61dc185`), tiled with `montage -tile 4x2 -geometry 400x400+3+3` | 2026-12-20 | unreleased, 0.51.0 |
| `needle-width.jpg` | The spruce and the pine at 20 m, four 520x640 renders, left to right: the spruce as 0.51.0 drew it (a pole with thin horizontal sprigs on bare wire limbs), the spruce of this build (layered tiers of boughs, a small tuft on the spire), the pine as 0.51.0 drew it and the pine of this build (an open crown of flat sprays); 1400x426, 50 KB | `inspect --preset spruce --mode tree --distance 20 --eye 4 --look 0.45 --fov 45 --size 520x640` and `--preset pine --look 0.5`, the 0.51.0 pictures from the same build with `--set foliage.needle_width=0.2 --set foliage.leaf_size=0.22 --set trunk.leader_length=0.25` (the pine `0.2`, `0.25`, `0.2`), tiled with `montage -tile 4x1 -geometry +3+0` | 2026-12-20 | unreleased, after 0.51.0 |
| `birch-poplar.jpg` | The birch and the poplar at 20 m, four 520x640 renders, left to right: the birch as 0.51.0 drew it (a bare pole for its lower half under a tuft of leaves on wires), the birch of this build (a rounded crown of twigs from a third of its height), the poplar as 0.51.0 drew it (separate clumps on a bare stem under a detached tuft) and the poplar of this build (a column of leaves to its tip); 1400x431, 58 KB | `inspect --preset birch --mode tree --distance 20 --constant-size 0.85 --eye 1.7 --look 0.5 --fov 40 --size 520x640 --yaw 30` and `--preset poplar`, the 0.51.0 pictures from that binary (`51f71a3`), tiled with `magick … +append` | 2026-12-20 | unreleased, after 0.51.0 |
| `root-ridges.jpg` | The baobab at 22 m, its foot close up and from above, the oak's foot and the redwood's, ten 400x400 renders: top row as 0.51.0 drew them (a six-pointed star of flat plates round the baobab's foot, a flat disc on its trunk top, a 12-sided redwood), bottom row as this build draws them (ridges that sweep up into the trunk and run out low into the ground, a tapered stub over the limbs, a round redwood on a soft flare); 2030x812, 139 KB | `inspect --preset baobab --mode tree --age 12 --distance 22 --eye 14 --look 0.3 --fov 45`, `--distance 10 --eye 4 --look 0.1 --fov 55 --yaw 25`, `--distance 12 --eye 30 --look 0 --fov 45 --yaw 20`, and `--preset oak` / `--preset redwood` with `--distance 7 --eye 2.2 --look 0.03 --fov 50`, each `--size 480x480`, the top row with the 0.51.0 binary (`15a0af2`), tiled with `montage -tile 5x2 -geometry 400x400+3+3` | 2026-12-20 | unreleased, after 0.51.0 |
| `palm.jpg` | The palm preset at 24 m, left as 0.48.0 drew it (a bare trunk, six thin sticks, an oval card on the end of each), right as 0.49.0 draws it (a tall slightly curved bare trunk under a rosette of about twenty arching feathered fronds, `LeafStyle::Frond`); 1280x540, two 640x540 renders of one camera | `inspect --preset palm --mode tree --distance 24 --eye 3 --look 1.0 --yaw 20 --size 640x540` with the 0.48.0 binary (left; `--look` is a share of the tree's own height, so the old, shorter tree takes 1.0 where the new one takes 0.5) and `--look 0.5` with this one (right) | 2026-12-19 | 0.48.0 (left), 0.49.0 (right) |
| `willow-habit.jpg` | The willow preset at 14 m, left as 0.47.1 drew it (a flat mound of leaves round a bare pole), right as 0.48.0 draws it (a rounded dome, as tall as it is wide, closed over the trunk's top, the curtain hanging from its arches); 1280x540, two crops of one view, the camera looking at half the tree's height | `inspect --preset willow --mode pool --distance 14 --eye 2.5 --fov 40 --yaw 20` with the 0.47.1 binary (left) and with this one (right), each cropped to 640x540 from x 160, y 90 | 2026-11-25 | 0.47.1 (left), 0.48.0 (right) |
| `blossom.jpg` | A grove of cherry trees in full blossom on bare branches | `forest --trees 700 --spacing 5 --scatter cherry:1 --clearing 7 --season 0,1,0,1 --wind 0.3 --sun -20,25,20 --eye 2,4.5,2 --at -25,1.5,-18 --fov 50 --deterministic --screenshot blossom.png` | 2026-10-12 | 0.20.0 |
| `fruit.jpg` | An orchard of apple trees, and one apple tree's crown up close | `forest --mode pool --trees 400 --spacing 6.5 --scatter apple:1 --clearing 6 --wind 0.3 --sun -20,25,20 --eye 2,2.6,2 --at -20,1.8,-15 --fov 50 --deterministic --screenshot orchard.png` and `inspect --preset apple --mode tree --distance 3.2 --yaw 300 --eye 1.6 --look 0.55 --fov 50` | 2026-10-13 | 0.31.0 |
| `snow.jpg` | A winter forest: snow on the evergreens' tiers, bare oaks and birches | `forest --trees 3000 --spacing 7 --scatter spruce:3,pine:2,birch:2,oak:1 --grove 50 --clearing 25 --season 1,1,1 --eye 25,9,-75 --at 0,6,-20 --fov 50 --wind 0 --deterministic --screenshot snow.png` | 2026-10-12 | 0.13.0 |
| `wet.jpg` | An oak's foot and lower crown dry, and soaked by `FloraWetness` | `inspect --preset oak --mode tree --wet 1 --distance 6.5 --yaw 35 --eye 1.7 --look 0.3 --fov 55 --size 1200x1200` (and `--wet 0`) | 2026-10-13 | 0.30.0 |
| `falling_leaves.jpg` | An autumn maple dropping red leaves around its trunk | `inspect --mode tree --preset maple --season 1,0.3 --drop 40,2.6` | 2026-10-13 | 0.24.0 |
| `autumn_fall.jpg` | A maple's autumn in three moments, from a red crown to a bare tree | `inspect --mode tree --preset maple --season 1,0 --autumn 6,0.5,0.75 --frames 14`, frames 3, 9 and 13 | 2026-10-13 | 0.25.0 |
| `notch.jpg` | An axe's notch in an oak's side, and a pine felled at its notch | `inspect --preset oak --mode tree --notch 90,0.3 --distance 3.1 --yaw 60 --eye 1.5 --look 0.042 --fov 50 --sun 20,25,30 --size 1200x1200` and `--preset pine --notch 0,0.3,0.6 --fell 0 --yaw 300 --look 0.03` | 2026-10-13 | 0.28.0 |
| `logs.jpg` | An oak bucked into three logs lying in a row from its stump | `inspect --preset oak --mode tree --fell 0 --buck 1.5 --distance 11 --eye 3.2 --look 0 --yaw 25 --fov 40 --sun 25,22,-15 --size 1600x900` | 2026-10-12 | 0.19.0 |
| `fire_burn.jpg` | An oak burning, three moments from green crown to bare black tree | `inspect --mode tree --preset oak --burn 1,2 --frames 12 --distance 9 --size 1280x960`, frames 1, 3 and 6 | 2026-10-13 | 0.26.0 |
| `see_through.jpg` | An oak hiding a player, and the same oak dithered out by `SeeThroughTrees` | `forest --mode naive --trees 1500 --spacing 6 --scatter oak:2,birch:1,maple:1 --grove 30 --eye 0,7,-15 --at 0,1.5,0 --fov 50 --sun 20,30,-10 --wind 0 --deterministic --see-through 0,1,0,1.8 --screenshot see_through.png` (and without `--see-through`) | 2026-10-12 | 0.22.0 |
| `shape.jpg` | An oak with its `TreeShape` capsules and crown box drawn over it | `inspect --preset oak --mode tree --colliders --distance 13 --eye 2 --look 0.45 --yaw 30` | 2026-10-12 | 0.10.0 |

A still that shows a feature which has changed since its version was captured is re-recorded in that
release's pull request, by the same rule as a clip (`AGENTS.md`, step 2). None is a placeholder.

## Videos

None. A clip longer than 8 seconds belongs on [the book page](https://bevy-coven.github.io/crates/bevy_flora.html),
as an MP4 with a poster.

## Copies at the old paths

Until 2026-10-31 these files lived directly under `docs/` (and some under other `docs/` folders). Every release published before then has a README on crates.io and docs.rs whose image URLs name those old paths, and a published README never changes. So each moved file also stays at its old path, as an identical copy: git stores the same content once, so a copy costs nothing in the repository's size. **Do not delete them as duplicates**; when one of the files here is re-recorded, the old-path copy is updated with it (`docs/media/` is the one new references use). The org's rule is in [DOCUMENTATION.md](https://github.com/bevy-coven/.github/blob/main/DOCUMENTATION.md#image-and-link-urls-in-a-readme).
