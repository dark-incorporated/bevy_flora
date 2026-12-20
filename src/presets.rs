//! Built-in tree presets.
use crate::params::*;
use bevy::color::Color;
use bevy::reflect::Reflect;

use crate::crown::CrownShape;

/// A named, ready-made [`TreeParams`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Reflect)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TreePreset {
    /// Broad, round-crowned deciduous tree.
    Oak,
    /// Conical conifer with a straight leader and needles.
    Pine,
    /// Drooping branches with long trailing foliage.
    Willow,
    /// Slender tree with pale bark and a light crown.
    Birch,
    /// Bare trunk with a tuft of fronds at the top.
    Palm,
    /// Tall, narrow, columnar conifer.
    Cypress,
    /// Small, compact potted-style tree.
    Bonsai,
    /// Rounded deciduous tree with lobed foliage.
    Maple,
    /// Dense, narrow conical conifer.
    Spruce,
    /// Tall, narrow deciduous tree with upswept branches.
    Poplar,
    /// Very thick, short trunk with a sparse crown.
    Baobab,
    /// Thick trunk with an umbrella-like crown.
    DragonTree,
    /// Small tree with a delicate, spreading crown.
    JapaneseMaple,
    /// Leafless, broken-branched tree.
    DeadTree,
    /// Very tall, thick-trunked conifer.
    Redwood,
    /// A low, dense, rounded bush: many thin stems from the ground under small leaves, for
    /// undergrowth, hedges and the edges of a wood.
    Shrub,
    /// A small spreading cherry with smooth reddish bark: pale pink blossom on bare branches in
    /// early spring ([`FoliageParams::blossom`]), then green leaves that turn orange-red.
    Cherry,
    /// A small, round-headed apple tree on a short trunk with grey, flaking bark: white blossom
    /// flushed pink in spring, red apples through summer ([`FoliageParams::fruit`]), dropping as
    /// the leaves turn yellow-brown.
    Apple,
    /// A low, evergreen bush of needle clusters (a juniper or yew), 1 m or so across, for the
    /// undergrowth of a winter forest: it keeps its needles under any [`FloraSeason`](crate::FloraSeason)
    /// and takes snow on its up-facing parts.
    Juniper,
    /// A clump of green arching fronds, under a metre across, for the same: no autumn colour,
    /// snow on its fronds.
    Fern,
}

impl TreePreset {
    /// Every preset, in display order.
    pub const ALL: [TreePreset; 20] = [
        TreePreset::Oak,
        TreePreset::Pine,
        TreePreset::Willow,
        TreePreset::Birch,
        TreePreset::Palm,
        TreePreset::Cypress,
        TreePreset::Bonsai,
        TreePreset::Maple,
        TreePreset::Spruce,
        TreePreset::Poplar,
        TreePreset::Baobab,
        TreePreset::DragonTree,
        TreePreset::JapaneseMaple,
        TreePreset::DeadTree,
        TreePreset::Redwood,
        TreePreset::Shrub,
        TreePreset::Cherry,
        TreePreset::Apple,
        TreePreset::Juniper,
        TreePreset::Fern,
    ];

    /// snake_case name of the preset: `oak`, `dragon_tree`. [`TreePreset::from_name`] and
    /// [`FromStr`](std::str::FromStr) are its inverse, and [`Display`](std::fmt::Display) prints it.
    ///
    /// The `serde` form of a preset (`DragonTree`) is a different spelling and stays as saved files
    /// have it.
    pub fn name(self) -> &'static str {
        match self {
            TreePreset::Oak => "oak",
            TreePreset::Pine => "pine",
            TreePreset::Willow => "willow",
            TreePreset::Birch => "birch",
            TreePreset::Palm => "palm",
            TreePreset::Cypress => "cypress",
            TreePreset::Bonsai => "bonsai",
            TreePreset::Maple => "maple",
            TreePreset::Spruce => "spruce",
            TreePreset::Poplar => "poplar",
            TreePreset::Baobab => "baobab",
            TreePreset::DragonTree => "dragon_tree",
            TreePreset::JapaneseMaple => "japanese_maple",
            TreePreset::DeadTree => "dead_tree",
            TreePreset::Redwood => "redwood",
            TreePreset::Shrub => "shrub",
            TreePreset::Cherry => "cherry",
            TreePreset::Apple => "apple",
            TreePreset::Juniper => "juniper",
            TreePreset::Fern => "fern",
        }
    }

    /// The preset whose [`name`](TreePreset::name) is `name`, or `None`: the exact, snake_case
    /// string (`"oak"`, `"dragon_tree"`), the one an editor, a command line or a data file keeps.
    /// The match is exact: `"Oak"`, `"oak "` and the `serde` spelling `"DragonTree"` are not
    /// presets.
    ///
    /// ```
    /// use bevy_flora::TreePreset;
    ///
    /// assert_eq!(TreePreset::from_name("dragon_tree"), Some(TreePreset::DragonTree));
    /// assert_eq!(TreePreset::from_name("sequoia"), None);
    /// // `parse` says what the presets are when the name is not one.
    /// let error = "sequoia".parse::<TreePreset>().unwrap_err();
    /// assert!(error.to_string().contains("oak, pine, willow"));
    /// ```
    pub fn from_name(name: &str) -> Option<TreePreset> {
        TreePreset::ALL.into_iter().find(|preset| preset.name() == name)
    }

    /// The parameters for this preset.
    pub fn params(self) -> TreeParams {
        match self {
            TreePreset::Oak => oak(),
            TreePreset::Pine => pine(),
            TreePreset::Willow => willow(),
            TreePreset::Birch => birch(),
            TreePreset::Palm => palm(),
            TreePreset::Cypress => cypress(),
            TreePreset::Bonsai => bonsai(),
            TreePreset::Maple => maple(),
            TreePreset::Spruce => spruce(),
            TreePreset::Poplar => poplar(),
            TreePreset::Baobab => baobab(),
            TreePreset::DragonTree => dragon_tree(),
            TreePreset::JapaneseMaple => japanese_maple(),
            TreePreset::DeadTree => dead_tree(),
            TreePreset::Redwood => redwood(),
            TreePreset::Shrub => shrub(),
            TreePreset::Cherry => cherry(),
            TreePreset::Apple => apple(),
            TreePreset::Juniper => juniper(),
            TreePreset::Fern => fern(),
        }
    }
}

impl std::fmt::Display for TreePreset {
    /// The preset's [`name`](TreePreset::name).
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self.name())
    }
}

impl std::str::FromStr for TreePreset {
    type Err = UnknownPreset;

    /// The preset [`TreePreset::from_name`] finds, or [`UnknownPreset`] naming what was asked and
    /// what the presets are.
    fn from_str(name: &str) -> Result<Self, UnknownPreset> {
        TreePreset::from_name(name).ok_or_else(|| UnknownPreset { input: name.to_owned() })
    }
}

/// A string that is not the [`name`](TreePreset::name) of a preset: what `"..".parse::<TreePreset>()`
/// returns for it.
///
/// Its `Display` is a sentence an editor can show as it is: the name that was asked for and every
/// preset the crate has, in [`TreePreset::ALL`] order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownPreset {
    input: String,
}

impl UnknownPreset {
    /// The string that was asked for.
    pub fn input(&self) -> &str {
        &self.input
    }
}

impl std::fmt::Display for UnknownPreset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "`{}` is not a preset; the presets are ", self.input)?;
        for (i, preset) in TreePreset::ALL.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            f.write_str(preset.name())?;
        }
        Ok(())
    }
}

impl std::error::Error for UnknownPreset {}

/// The `crown_lead` of the conifers (spruce, pine, cypress): a margin under the 0.3 at which a two-year spruce's lowest
/// whorl reaches 35% of its height (`docs/research/crown-lead.md`). Every other preset takes the default.
const CONIFER_CROWN_LEAD: f32 = 0.25;

/// The `twig_lead` of the presets that leaf only the twigs at the ends of their branches (`TerminalBranches` and
/// `TipClusters`: birch, poplar, redwood, cypress and bonsai; the baobab and the dragon tree, which fork, take
/// `FORKING_TWIG_LEAD`): their twigs are the only wood that bears a leaf, so a young branch is bare until its twigs
/// are born, and a twig born at its parent's tip is what puts a leafy tuft at the end of every young branch
/// (`docs/research/twig-lead.md`). Every other preset takes the default.
const TERMINAL_TWIG_LEAD: f32 = 0.6;

/// The `twig_lead` of the presets whose every limb forks (`SplitParams::probability` 1: the baobab and the dragon
/// tree), which also leaf only their twigs. Three levels of wood stand between their trunk and a leaf (the primary,
/// the fork, the twig on a half), each born with the lead of the one before, so the lead that gives a two-level crown
/// its first leaf at a sixth of its growth (`TERMINAL_TWIG_LEAD`) gave these a bare bottle for a third; at 0.8 they
/// are in leaf at the family's pace, a crown at half their growth (`docs/research/fork-lead.md`). The lead now bears a
/// fork's halves too (`GrowthParams::twig_lead`).
const FORKING_TWIG_LEAD: f32 = 0.8;

fn oak() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 6.0,
            radius: 0.6,
            radial_segments: 8,
            height_segments: 8,
            taper: 0.3,
            taper_curve: 0.5,
            flare: 1.2,
            randomness: 0.05,
            root_flare_count: 5,
            root_flare_spread: 0.6,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.1,
            leader_taper: 0.15,
            leader_has_branches: true,
            twist: 15.0,
        },
        branches: BranchParams {
            start: 0.35,
            end: 0.85,
            density: 3.0,
            length: 0.65,
            angle: 55.0,
            radius_ratio: 0.35,
            taper: 0.7,
            phyllotaxis_angle: 137.5,
            randomness: 0.25,
            up_attraction: 0.15,
            recursion: 2,
            sub_branch_count: 3,
            sub_branch_scale: 0.55,
            length_variation: 0.2,
            sub_branch_position_bias: 0.2,
            apical_dominance: 0.3,
            flatness: 0.3,
            angle_curve: 0.0,
            crown_angle_variation: -0.2,
            twist: 10.0,
            gravity_strength: 0.3,
            stiffness: 0.6,
            break_chance: 0.05,
            crown_shape: CrownShape::Spherical,
            crown_influence: 0.9,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: true,
            probability: 0.3,
            angle: 30.0,
            position: 0.5,
            radius_threshold: 0.1,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::CrossedPlanes,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::RadialOutward,
            density: 6.0,
            cluster_size: 5,
            leaf_size: 0.33,
            leaf_size_variation: 0.2,
            radius_threshold: 0.2,
            height_falloff: 0.25,
            droop: 0.15,
            rotation_variation: 0.6,
            use_crown_density: true,
            color: Color::srgb(0.176, 0.314, 0.086),
            autumn: Some(Color::srgb(0.50, 0.24, 0.04)),
            scan: Some(LeafScan::Oak),
            ..Default::default()
        },
        growth: GrowthParams::default(),
        trunk_color: Color::srgb(0.365, 0.227, 0.102),
        bark: BarkParams { scan: Some(BarkScan::Oak), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 1.0, sway_frequency: 1.0, flutter_frequency: 1.0 },
    }
}

fn pine() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 8.0,
            radius: 0.4,
            radial_segments: 8,
            height_segments: 5,
            taper: 0.1,
            taper_curve: 0.7,
            flare: 1.1,
            randomness: 0.0,
            root_flare_count: 0,
            root_flare_spread: 0.0,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.15,
            leader_taper: 0.05,
            leader_has_branches: false,
            twist: 0.0,
        },
        branches: BranchParams {
            start: 0.25,
            end: 0.95,
            density: 3.6,
            length: 0.45,
            angle: 70.0,
            radius_ratio: 0.25,
            taper: 0.8,
            phyllotaxis_angle: 72.0,
            randomness: 0.15,
            up_attraction: -0.1,
            recursion: 1,
            sub_branch_count: 3,
            sub_branch_scale: 0.4,
            length_variation: 0.1,
            sub_branch_position_bias: 0.0,
            apical_dominance: 0.8,
            flatness: 0.0,
            angle_curve: 0.3,
            crown_angle_variation: -0.3,
            twist: 5.0,
            gravity_strength: 0.05,
            stiffness: 0.8,
            break_chance: 0.0,
            crown_shape: CrownShape::Conical,
            crown_influence: 1.0,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: false,
            probability: 0.0,
            angle: 30.0,
            position: 0.5,
            radius_threshold: 0.08,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::NeedleCluster,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::FollowBranch,
            density: 5.0,
            cluster_size: 6,
            leaf_size: 0.32,
            leaf_size_variation: 0.1,
            needle_width: 0.7,
            radius_threshold: 0.25,
            height_falloff: 0.2,
            droop: 0.05,
            rotation_variation: 0.3,
            use_crown_density: true,
            color: Color::srgb(0.106, 0.302, 0.243),
            ..Default::default()
        },
        // Long, thin lower limbs like the spruce's: the same lead (see `spruce`).
        growth: GrowthParams { crown_lead: CONIFER_CROWN_LEAD, ..Default::default() },
        trunk_color: Color::srgb(0.420, 0.267, 0.137),
        bark: BarkParams { scan: Some(BarkScan::Pine), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 0.5, sway_frequency: 0.8, flutter_frequency: 1.4 },
    }
}

fn willow() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 4.6,
            radius: 0.5,
            radial_segments: 8,
            height_segments: 8,
            taper: 0.22,
            taper_curve: 0.4,
            flare: 1.0,
            randomness: 0.1,
            root_flare_count: 4,
            root_flare_spread: 0.4,
            root_flare_height: 0.15,
            termination: TrunkTermination::FlatCap,
            leader_length: 0.15,
            leader_taper: 0.1,
            leader_has_branches: false,
            twist: 10.0,
        },
        // The habit (D-052, `docs/research/willow-habit.md`): limbs rise from the upper trunk at about 50 degrees
        // above level and weep over at their ends, shorter and flatter toward the top, so the crown is a dome
        // about as tall as it is wide with no trunk standing out of it; the strands hang from its arches.
        branches: BranchParams {
            start: 0.345,
            end: 1.0,
            density: 4.0,
            length: 0.85,
            angle: 26.0,
            radius_ratio: 0.2,
            taper: 0.85,
            phyllotaxis_angle: 137.5,
            randomness: 0.3,
            up_attraction: -0.4,
            recursion: 3,
            sub_branch_count: 2,
            sub_branch_scale: 0.9,
            length_variation: 0.25,
            sub_branch_position_bias: 0.3,
            apical_dominance: 0.55,
            flatness: 0.1,
            angle_curve: -0.1,
            crown_angle_variation: 0.3,
            twist: 15.0,
            gravity_strength: 2.5,
            stiffness: 0.1,
            break_chance: 0.0,
            crown_shape: CrownShape::Hemispherical,
            crown_influence: 0.8,
            floor_avoidance: true,
            floor_level: 0.0,
            min_twig_radius: 0.003,
            strands: StrandParams { density: 1.6, start: 0.1, length: 0.7, spread: 10.0, clearance: 0.2 },
        },
        split: SplitParams {
            enabled: false,
            probability: 0.0,
            angle: 30.0,
            position: 0.5,
            radius_threshold: 0.05,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::SingleQuad,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::FollowBranch,
            density: 6.5,
            cluster_size: 4,
            leaf_size: 0.34,
            leaf_size_variation: 0.25,
            strand_density: 1.4,
            strand_size: 0.9,
            strand_angle: 45.0,
            radius_threshold: 0.15,
            height_falloff: 0.4,
            droop: 0.6,
            rotation_variation: 0.8,
            use_crown_density: true,
            color: Color::srgb(0.565, 0.690, 0.376),
            autumn: Some(Color::srgb(0.74, 0.62, 0.10)),
            scan: Some(LeafScan::Willow),
            ..Default::default()
        },
        growth: GrowthParams::default(),
        trunk_color: Color::srgb(0.478, 0.361, 0.239),
        bark: BarkParams { scan: Some(BarkScan::Willow), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 1.6, flutter: 1.6, sway_frequency: 0.7, flutter_frequency: 0.8 },
    }
}

fn birch() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 7.0,
            radius: 0.3,
            radial_segments: 6,
            height_segments: 5,
            taper: 0.2,
            taper_curve: 0.5,
            flare: 1.0,
            randomness: 0.15,
            root_flare_count: 0,
            root_flare_spread: 0.0,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.15,
            leader_taper: 0.1,
            leader_has_branches: false,
            twist: 5.0,
        },
        branches: BranchParams {
            start: 0.22,
            end: 0.95,
            density: 6.0,
            length: 0.45,
            angle: 40.0,
            radius_ratio: 0.3,
            taper: 0.75,
            phyllotaxis_angle: 137.5,
            randomness: 0.2,
            up_attraction: 0.3,
            recursion: 1,
            sub_branch_count: 5,
            sub_branch_scale: 0.5,
            length_variation: 0.15,
            sub_branch_position_bias: 0.1,
            apical_dominance: 0.55,
            flatness: 0.1,
            angle_curve: 0.2,
            crown_angle_variation: 0.1,
            twist: 8.0,
            gravity_strength: 0.3,
            stiffness: 0.5,
            break_chance: 0.1,
            crown_shape: CrownShape::TaperedCylindrical,
            crown_influence: 0.7,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: true,
            probability: 0.2,
            angle: 25.0,
            position: 0.5,
            radius_threshold: 0.05,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::CrossedPlanes,
            placement: FoliagePlacement::TerminalBranches,
            orientation: LeafOrientation::RandomUpward,
            density: 3.0,
            cluster_size: 4,
            leaf_size: 0.42,
            leaf_size_variation: 0.15,
            radius_threshold: 0.12,
            height_falloff: 0.35,
            droop: 0.1,
            rotation_variation: 0.5,
            use_crown_density: true,
            color: Color::srgb(0.486, 0.804, 0.486),
            autumn: Some(Color::srgb(0.95, 0.70, 0.08)),
            scan: Some(LeafScan::Birch),
            ..Default::default()
        },
        growth: GrowthParams { twig_lead: TERMINAL_TWIG_LEAD, ..Default::default() },
        trunk_color: Color::srgb(0.961, 0.961, 0.863),
        bark: BarkParams { scan: Some(BarkScan::Birch), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 1.1, flutter: 1.3, sway_frequency: 1.1, flutter_frequency: 1.3 },
    }
}

fn palm() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 12.0,
            radius: 0.28,
            radial_segments: 8,
            height_segments: 6,
            taper: 0.2,
            taper_curve: 0.3,
            flare: 1.3,
            randomness: 0.15,
            root_flare_count: 0,
            root_flare_spread: 0.0,
            root_flare_height: 0.15,
            termination: TrunkTermination::FlatCap,
            leader_length: 0.15,
            leader_taper: 0.1,
            leader_has_branches: false,
            twist: 20.0,
        },
        // Corner's model (de Reffye et al. 1988, doi 10.1145/378456.378505): one trunk, no
        // ramification, a rosette of fronds at its top. A branch is a frond's petiole, a metre or
        // so of wood; the frond itself is the leaf at its tip (`LeafStyle::Frond`).
        branches: BranchParams {
            start: 0.96,
            end: 1.0,
            density: 44.0,
            length: 0.1,
            angle: 62.0,
            radius_ratio: 0.3,
            taper: 0.9,
            phyllotaxis_angle: 45.0,
            randomness: 0.1,
            up_attraction: 0.3,
            recursion: 0,
            sub_branch_count: 0,
            sub_branch_scale: 0.5,
            length_variation: 0.1,
            sub_branch_position_bias: 0.0,
            apical_dominance: 0.9,
            flatness: 0.0,
            angle_curve: 0.0,
            crown_angle_variation: -3.0,
            twist: 0.0,
            gravity_strength: 0.15,
            stiffness: 1.0,
            break_chance: 0.0,
            crown_shape: CrownShape::Cylindrical,
            crown_influence: 0.5,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: false,
            probability: 0.0,
            angle: 30.0,
            position: 0.5,
            radius_threshold: 0.1,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::Frond,
            placement: FoliagePlacement::TerminalBranches,
            orientation: LeafOrientation::FollowBranch,
            density: 1.0,
            cluster_size: 2,
            leaf_size: 4.5,
            leaf_size_variation: 0.2,
            radius_threshold: 0.3,
            height_falloff: 0.1,
            droop: 0.5,
            rotation_variation: 0.05,
            use_crown_density: false,
            color: Color::srgb(0.133, 0.545, 0.133),
            ..Default::default()
        },
        // The crown opens in the two and a half years after the trunk tops out, and a frond
        // leafs as soon as it has begun to grow.
        // A palm's crown is born when its trunk tops out and the trunk is a bare pole before (D-083; the test
        // `the_palm_opens_its_crown_in_the_years_after_the_trunk_tops_out` pins it): no lead.
        growth: GrowthParams { branch_fraction: 0.25, leaf_threshold: 0.1, crown_lead: 0.0, ..Default::default() },
        trunk_color: Color::srgb(0.545, 0.451, 0.333),
        bark: BarkParams { scan: Some(BarkScan::Palm), smooth_below: 0.0, fissured_above: 0.05 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 1.4, flutter: 1.2, sway_frequency: 0.6, flutter_frequency: 0.9 },
    }
}

fn cypress() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 10.0,
            radius: 0.4,
            radial_segments: 8,
            height_segments: 6,
            taper: 0.15,
            taper_curve: 0.6,
            flare: 1.0,
            randomness: 0.0,
            root_flare_count: 0,
            root_flare_spread: 0.0,
            root_flare_height: 0.15,
            termination: TrunkTermination::PointedTip,
            leader_length: 0.15,
            leader_taper: 0.1,
            leader_has_branches: false,
            twist: 5.0,
        },
        branches: BranchParams {
            start: 0.1,
            end: 0.95,
            density: 6.0,
            length: 0.25,
            angle: 18.0,
            radius_ratio: 0.28,
            taper: 0.7,
            phyllotaxis_angle: 137.5,
            randomness: 0.1,
            up_attraction: 0.85,
            recursion: 1,
            sub_branch_count: 2,
            sub_branch_scale: 0.4,
            length_variation: 0.05,
            sub_branch_position_bias: -0.2,
            apical_dominance: 0.9,
            flatness: 0.0,
            angle_curve: 0.5,
            crown_angle_variation: 0.4,
            twist: 3.0,
            gravity_strength: 0.0,
            stiffness: 0.9,
            break_chance: 0.0,
            crown_shape: CrownShape::Flame,
            crown_influence: 1.0,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: false,
            probability: 0.0,
            angle: 30.0,
            position: 0.5,
            radius_threshold: 0.1,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::ClusterSphere,
            placement: FoliagePlacement::TipClusters,
            orientation: LeafOrientation::RadialOutward,
            density: 4.0,
            cluster_size: 8,
            leaf_size: 0.4,
            leaf_size_variation: 0.1,
            radius_threshold: 0.18,
            height_falloff: 0.15,
            droop: 0.05,
            rotation_variation: 0.4,
            use_crown_density: true,
            color: Color::srgb(0.208, 0.369, 0.231),
            ..Default::default()
        },
        // A narrow cone like the spruce's: the same lead (see `spruce`).
        growth: GrowthParams { crown_lead: CONIFER_CROWN_LEAD, twig_lead: TERMINAL_TWIG_LEAD, ..Default::default() },
        trunk_color: Color::srgb(0.290, 0.235, 0.165),
        bark: BarkParams { scan: Some(BarkScan::Cedar), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 0.6, sway_frequency: 1.0, flutter_frequency: 1.2 },
    }
}

fn bonsai() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 1.7,
            radius: 0.22,
            radial_segments: 8,
            height_segments: 8,
            taper: 0.55,
            taper_curve: 0.4,
            flare: 1.4,
            randomness: 0.5,
            root_flare_count: 3,
            root_flare_spread: 0.8,
            root_flare_height: 0.15,
            termination: TrunkTermination::FlatCap,
            leader_length: 0.15,
            leader_taper: 0.1,
            leader_has_branches: false,
            twist: 60.0,
        },
        branches: BranchParams {
            start: 0.3,
            end: 0.97,
            density: 6.0,
            length: 0.7,
            angle: 78.0,
            radius_ratio: 0.3,
            taper: 0.6,
            phyllotaxis_angle: 90.0,
            randomness: 0.5,
            up_attraction: 0.0,
            recursion: 2,
            sub_branch_count: 3,
            sub_branch_scale: 0.6,
            length_variation: 0.3,
            sub_branch_position_bias: 0.4,
            apical_dominance: 0.4,
            flatness: 0.6,
            angle_curve: -0.2,
            crown_angle_variation: -0.1,
            twist: 20.0,
            gravity_strength: 0.3,
            stiffness: 0.4,
            break_chance: 0.1,
            crown_shape: CrownShape::Spherical,
            crown_influence: 0.6,
            floor_avoidance: true,
            floor_level: 0.0,
            min_twig_radius: 0.0025,
            strands: StrandParams::default(),
        },
        split: SplitParams {
            enabled: true,
            probability: 0.4,
            angle: 35.0,
            position: 0.5,
            radius_threshold: 0.06,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::StarBurst,
            placement: FoliagePlacement::TipClusters,
            orientation: LeafOrientation::HorizontalSpread,
            density: 4.0,
            cluster_size: 20,
            leaf_size: 0.26,
            leaf_size_variation: 0.2,
            radius_threshold: 0.2,
            height_falloff: 0.2,
            droop: 0.15,
            rotation_variation: 0.7,
            use_crown_density: true,
            color: Color::srgb(0.208, 0.369, 0.231),
            autumn: Some(Color::srgb(0.70, 0.22, 0.03)),
            scan: Some(LeafScan::Bonsai),
            ..Default::default()
        },
        growth: GrowthParams { twig_lead: TERMINAL_TWIG_LEAD, ..Default::default() },
        trunk_color: Color::srgb(0.361, 0.251, 0.200),
        bark: BarkParams { scan: Some(BarkScan::Zelkova), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 0.6, sway_frequency: 1.5, flutter_frequency: 1.2 },
    }
}

fn maple() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 8.0,
            radius: 0.5,
            radial_segments: 8,
            height_segments: 8,
            taper: 0.35,
            taper_curve: 0.5,
            flare: 1.15,
            randomness: 0.05,
            root_flare_count: 4,
            root_flare_spread: 0.5,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.1,
            leader_taper: 0.12,
            leader_has_branches: true,
            twist: 10.0,
        },
        branches: BranchParams {
            start: 0.35,
            end: 0.9,
            density: 3.0,
            length: 0.55,
            angle: 52.0,
            radius_ratio: 0.32,
            taper: 0.7,
            phyllotaxis_angle: 137.5,
            randomness: 0.2,
            up_attraction: 0.1,
            recursion: 2,
            sub_branch_count: 3,
            sub_branch_scale: 0.55,
            length_variation: 0.2,
            sub_branch_position_bias: 0.15,
            apical_dominance: 0.45,
            flatness: 0.25,
            angle_curve: 0.0,
            crown_angle_variation: -0.15,
            twist: 8.0,
            gravity_strength: 0.25,
            stiffness: 0.55,
            break_chance: 0.05,
            crown_shape: CrownShape::Spherical,
            crown_influence: 0.85,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: true,
            probability: 0.25,
            angle: 28.0,
            position: 0.5,
            radius_threshold: 0.1,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::CrossedPlanes,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::RadialOutward,
            density: 4.5,
            cluster_size: 5,
            leaf_size: 0.39,
            leaf_size_variation: 0.2,
            radius_threshold: 0.18,
            height_falloff: 0.25,
            droop: 0.12,
            rotation_variation: 0.6,
            use_crown_density: true,
            color: Color::srgb(0.133, 0.322, 0.133),
            autumn: Some(Color::srgb(0.88, 0.25, 0.02)),
            scan: Some(LeafScan::Maple),
            ..Default::default()
        },
        growth: GrowthParams::default(),
        trunk_color: Color::srgb(0.32, 0.21, 0.12),
        bark: BarkParams { scan: Some(BarkScan::Maple), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 1.0, flutter: 1.0, sway_frequency: 1.0, flutter_frequency: 1.0 },
    }
}

fn spruce() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 10.0,
            radius: 0.35,
            radial_segments: 8,
            height_segments: 6,
            taper: 0.12,
            taper_curve: 0.8,
            flare: 1.05,
            randomness: 0.0,
            root_flare_count: 0,
            root_flare_spread: 0.0,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.15,
            leader_taper: 0.03,
            leader_has_branches: false,
            twist: 0.0,
        },
        branches: BranchParams {
            start: 0.12,
            end: 0.95,
            density: 4.4,
            length: 0.5,
            angle: 78.0,
            radius_ratio: 0.22,
            taper: 0.82,
            phyllotaxis_angle: 72.0,
            randomness: 0.1,
            up_attraction: -0.15,
            recursion: 1,
            sub_branch_count: 3,
            sub_branch_scale: 0.35,
            length_variation: 0.08,
            sub_branch_position_bias: 0.0,
            apical_dominance: 0.88,
            flatness: 0.0,
            angle_curve: 0.35,
            crown_angle_variation: -0.3,
            twist: 3.0,
            gravity_strength: 0.08,
            stiffness: 0.75,
            break_chance: 0.0,
            crown_shape: CrownShape::Conical,
            crown_influence: 1.0,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: false,
            probability: 0.0,
            angle: 30.0,
            position: 0.5,
            radius_threshold: 0.08,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::NeedleCluster,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::FollowBranch,
            density: 4.6,
            cluster_size: 7,
            leaf_size: 0.38,
            leaf_size_variation: 0.08,
            needle_width: 0.7,
            radius_threshold: 0.22,
            height_falloff: 0.18,
            droop: 0.08,
            rotation_variation: 0.25,
            use_crown_density: true,
            color: Color::srgb(0.086, 0.278, 0.212),
            ..Default::default()
        },
        growth: GrowthParams {
            trunk_fraction: 0.6,
            branch_fraction: 0.6,
            thickening_lag: 1.2,
            // The lowest whorls are the oldest and the longest, and a lead of 0.3 and over puts them past
            // 35% of a two-year sapling's height, which `young_spruce_is_a_sapling_not_a_pole_of_wires` (D-031) refuses.
            crown_lead: CONIFER_CROWN_LEAD,
            ..Default::default()
        },
        trunk_color: Color::srgb(0.380, 0.243, 0.141),
        bark: BarkParams { scan: Some(BarkScan::KnottedPine), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 0.5, sway_frequency: 0.8, flutter_frequency: 1.4 },
    }
}

fn poplar() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 12.0,
            radius: 0.35,
            radial_segments: 8,
            height_segments: 7,
            taper: 0.12,
            taper_curve: 0.7,
            flare: 1.0,
            randomness: 0.0,
            root_flare_count: 0,
            root_flare_spread: 0.0,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.05,
            leader_taper: 0.05,
            leader_has_branches: true,
            twist: 0.0,
        },
        branches: BranchParams {
            start: 0.12,
            end: 0.97,
            density: 2.5,
            length: 0.35,
            angle: 25.0,
            radius_ratio: 0.2,
            taper: 0.75,
            phyllotaxis_angle: 137.5,
            randomness: 0.05,
            up_attraction: 0.6,
            recursion: 1,
            sub_branch_count: 4,
            sub_branch_scale: 0.4,
            length_variation: 0.1,
            sub_branch_position_bias: -0.1,
            apical_dominance: 0.92,
            flatness: 0.0,
            angle_curve: 0.4,
            crown_angle_variation: 0.3,
            twist: 2.0,
            gravity_strength: 0.0,
            stiffness: 0.9,
            break_chance: 0.0,
            crown_shape: CrownShape::Flame,
            crown_influence: 1.0,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: false,
            probability: 0.0,
            angle: 20.0,
            position: 0.5,
            radius_threshold: 0.1,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::CrossedPlanes,
            placement: FoliagePlacement::TerminalBranches,
            orientation: LeafOrientation::RandomUpward,
            density: 7.0,
            cluster_size: 4,
            leaf_size: 0.42,
            leaf_size_variation: 0.12,
            radius_threshold: 0.15,
            height_falloff: 0.3,
            droop: 0.05,
            rotation_variation: 0.45,
            use_crown_density: true,
            color: Color::srgb(0.404, 0.545, 0.306),
            autumn: Some(Color::srgb(0.92, 0.72, 0.05)),
            scan: Some(LeafScan::Poplar),
            ..Default::default()
        },
        growth: GrowthParams { twig_lead: TERMINAL_TWIG_LEAD, ..Default::default() },
        trunk_color: Color::srgb(0.553, 0.514, 0.435),
        bark: BarkParams { scan: Some(BarkScan::Sakura), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 1.1, flutter: 1.8, sway_frequency: 1.1, flutter_frequency: 1.8 },
    }
}

fn baobab() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 6.0,
            radius: 1.5,
            radial_segments: 12,
            height_segments: 6,
            taper: 0.5,
            taper_curve: 0.3,
            flare: 1.6,
            randomness: 0.08,
            root_flare_count: 6,
            root_flare_spread: 0.7,
            root_flare_height: 0.2,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.05,
            leader_taper: 0.2,
            leader_has_branches: false,
            twist: 5.0,
        },
        branches: BranchParams {
            start: 0.72,
            end: 0.96,
            density: 7.0,
            length: 0.8,
            angle: 50.0,
            radius_ratio: 0.45,
            taper: 0.6,
            phyllotaxis_angle: 137.5,
            randomness: 0.35,
            up_attraction: 0.35,
            recursion: 2,
            sub_branch_count: 4,
            sub_branch_scale: 0.5,
            length_variation: 0.25,
            sub_branch_position_bias: 0.3,
            apical_dominance: 0.25,
            flatness: 0.5,
            angle_curve: -0.2,
            crown_angle_variation: -0.2,
            twist: 12.0,
            gravity_strength: 0.15,
            stiffness: 0.3,
            break_chance: 0.1,
            crown_shape: CrownShape::Hemispherical,
            crown_influence: 0.7,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: true,
            probability: 1.0,
            angle: 35.0,
            position: 0.35,
            radius_threshold: 0.15,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.8,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::ClusterSphere,
            placement: FoliagePlacement::TipClusters,
            orientation: LeafOrientation::RadialOutward,
            density: 4.0,
            cluster_size: 9,
            leaf_size: 0.4,
            leaf_size_variation: 0.25,
            radius_threshold: 0.25,
            height_falloff: 0.15,
            droop: 0.2,
            rotation_variation: 0.5,
            use_crown_density: false,
            color: Color::srgb(0.306, 0.463, 0.235),
            autumn: Some(Color::srgb(0.62, 0.48, 0.08)),
            ..Default::default()
        },
        growth: GrowthParams { twig_lead: FORKING_TWIG_LEAD, ..Default::default() },
        trunk_color: Color::srgb(0.506, 0.424, 0.369),
        bark: BarkParams { scan: Some(BarkScan::PalmTree), smooth_below: 0.20, fissured_above: 0.80 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 0.8, sway_frequency: 0.8, flutter_frequency: 1.0 },
    }
}

fn dragon_tree() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 5.2,
            radius: 0.5,
            radial_segments: 8,
            height_segments: 8,
            taper: 0.3,
            taper_curve: 0.5,
            flare: 1.1,
            randomness: 0.05,
            root_flare_count: 3,
            root_flare_spread: 0.4,
            root_flare_height: 0.15,
            termination: TrunkTermination::FlatCap,
            leader_length: 0.05,
            leader_taper: 0.15,
            leader_has_branches: false,
            twist: 8.0,
        },
        branches: BranchParams {
            start: 0.55,
            end: 1.0,
            density: 3.5,
            length: 0.8,
            angle: 60.0,
            radius_ratio: 0.45,
            taper: 0.5,
            phyllotaxis_angle: 137.5,
            randomness: 0.15,
            up_attraction: 0.15,
            recursion: 3,
            sub_branch_count: 2,
            sub_branch_scale: 0.7,
            length_variation: 0.15,
            sub_branch_position_bias: 0.5,
            apical_dominance: 0.35,
            flatness: 0.3,
            angle_curve: 0.1,
            crown_angle_variation: 0.0,
            twist: 5.0,
            gravity_strength: 0.1,
            stiffness: 0.65,
            break_chance: 0.0,
            crown_shape: CrownShape::Hemispherical,
            crown_influence: 0.6,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: true,
            probability: 1.0,
            angle: 40.0,
            position: 0.5,
            radius_threshold: 0.08,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.6,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::StarBurst,
            placement: FoliagePlacement::TipClusters,
            orientation: LeafOrientation::RadialOutward,
            density: 3.0,
            cluster_size: 6,
            leaf_size: 0.56,
            leaf_size_variation: 0.15,
            radius_threshold: 0.2,
            height_falloff: 0.1,
            droop: 0.1,
            rotation_variation: 0.4,
            use_crown_density: false,
            color: Color::srgb(0.286, 0.443, 0.255),
            ..Default::default()
        },
        growth: GrowthParams { twig_lead: FORKING_TWIG_LEAD, ..Default::default() },
        trunk_color: Color::srgb(0.463, 0.396, 0.322),
        bark: BarkParams { scan: Some(BarkScan::Hackberry), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 0.7, sway_frequency: 0.9, flutter_frequency: 0.9 },
    }
}

fn japanese_maple() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 2.5,
            radius: 0.13,
            radial_segments: 6,
            height_segments: 12,
            taper: 0.25,
            taper_curve: 0.4,
            flare: 1.1,
            randomness: 0.15,
            root_flare_count: 3,
            root_flare_spread: 0.5,
            root_flare_height: 0.1,
            termination: TrunkTermination::FlatCap,
            leader_length: 0.08,
            leader_taper: 0.1,
            leader_has_branches: false,
            twist: 15.0,
        },
        branches: BranchParams {
            start: 0.1,
            end: 1.0,
            density: 7.0,
            length: 0.8,
            angle: 62.0,
            radius_ratio: 0.45,
            taper: 0.7,
            phyllotaxis_angle: 180.0,
            randomness: 0.25,
            up_attraction: 0.25,
            recursion: 2,
            sub_branch_count: 4,
            sub_branch_scale: 0.7,
            length_variation: 0.2,
            sub_branch_position_bias: 0.0,
            apical_dominance: 0.35,
            flatness: 0.65,
            angle_curve: -0.3,
            crown_angle_variation: -0.25,
            twist: 12.0,
            gravity_strength: 0.5,
            stiffness: 0.45,
            break_chance: 0.05,
            crown_shape: CrownShape::Spreading,
            crown_influence: 0.4,
            floor_avoidance: true,
            floor_level: 0.0,
            min_twig_radius: 0.0025,
            strands: StrandParams::default(),
        },
        split: SplitParams {
            enabled: true,
            probability: 0.2,
            angle: 30.0,
            position: 0.4,
            radius_threshold: 0.05,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.4,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::CrossedPlanes,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::HorizontalSpread,
            density: 5.0,
            cluster_size: 6,
            leaf_size: 0.25,
            leaf_size_variation: 0.15,
            radius_threshold: 0.12,
            height_falloff: 0.0,
            droop: 0.18,
            rotation_variation: 0.65,
            use_crown_density: true,
            color: Color::srgb(0.698, 0.133, 0.133),
            autumn: Some(Color::srgb(0.45, 0.02, 0.04)),
            scan: Some(LeafScan::JapaneseMaple),
            ..Default::default()
        },
        growth: GrowthParams::default(),
        trunk_color: Color::srgb(0.376, 0.282, 0.212),
        bark: BarkParams { scan: Some(BarkScan::Maple), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 1.0, flutter: 1.2, sway_frequency: 1.1, flutter_frequency: 1.1 },
    }
}

fn cherry() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 2.0,
            radius: 0.22,
            radial_segments: 8,
            height_segments: 10,
            taper: 0.3,
            taper_curve: 0.5,
            flare: 1.15,
            randomness: 0.12,
            root_flare_count: 4,
            root_flare_spread: 0.4,
            root_flare_height: 0.08,
            termination: TrunkTermination::FlatCap,
            leader_length: 0.1,
            leader_taper: 0.1,
            leader_has_branches: false,
            twist: 10.0,
        },
        branches: BranchParams {
            start: 0.5,
            end: 1.0,
            density: 5.0,
            length: 1.4,
            angle: 40.0,
            radius_ratio: 0.35,
            taper: 0.7,
            phyllotaxis_angle: 137.5,
            randomness: 0.25,
            up_attraction: 0.25,
            recursion: 2,
            sub_branch_count: 5,
            sub_branch_scale: 0.55,
            length_variation: 0.25,
            sub_branch_position_bias: 0.3,
            apical_dominance: 0.3,
            flatness: 0.3,
            angle_curve: -0.2,
            crown_angle_variation: 0.0,
            twist: 8.0,
            gravity_strength: 0.15,
            stiffness: 0.5,
            break_chance: 0.03,
            crown_shape: CrownShape::Spreading,
            crown_influence: 0.7,
            floor_avoidance: true,
            floor_level: 0.0,
            min_twig_radius: 0.003,
            strands: StrandParams::default(),
        },
        split: SplitParams { enabled: true, probability: 0.5, angle: 28.0, position: 0.45, radius_threshold: 0.06 },
        mesh: MeshParams { collar_enabled: true, collar_length: 1.4, ..Default::default() },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::CrossedPlanes,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::RadialOutward,
            density: 7.0,
            cluster_size: 4,
            leaf_size: 0.2,
            leaf_size_variation: 0.15,
            radius_threshold: 0.12,
            height_falloff: 0.3,
            droop: 0.15,
            rotation_variation: 0.6,
            use_crown_density: true,
            color: Color::srgb(0.20, 0.40, 0.12),
            autumn: Some(Color::srgb(0.86, 0.36, 0.10)),
            blossom: Some(Color::srgb(0.98, 0.72, 0.82)),
            scan: Some(LeafScan::Birch),
            ..Default::default()
        },
        growth: GrowthParams::default(),
        trunk_color: Color::srgb(0.33, 0.20, 0.16),
        bark: BarkParams { scan: Some(BarkScan::Sakura), smooth_below: 0.02, fissured_above: 0.12 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 1.0, flutter: 1.1, sway_frequency: 1.0, flutter_frequency: 1.0 },
    }
}

fn apple() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 1.6,
            radius: 0.25,
            radial_segments: 8,
            height_segments: 10,
            taper: 0.3,
            taper_curve: 0.5,
            flare: 1.15,
            randomness: 0.15,
            root_flare_count: 4,
            root_flare_spread: 0.4,
            root_flare_height: 0.08,
            termination: TrunkTermination::FlatCap,
            leader_length: 0.1,
            leader_taper: 0.1,
            leader_has_branches: false,
            twist: 12.0,
        },
        branches: BranchParams {
            start: 0.6,
            end: 1.0,
            density: 8.0,
            length: 1.8,
            angle: 55.0,
            radius_ratio: 0.5,
            taper: 0.7,
            phyllotaxis_angle: 137.5,
            randomness: 0.3,
            up_attraction: 0.35,
            recursion: 2,
            sub_branch_count: 6,
            sub_branch_scale: 0.6,
            length_variation: 0.25,
            sub_branch_position_bias: 0.3,
            apical_dominance: 0.25,
            flatness: 0.2,
            angle_curve: -0.2,
            crown_angle_variation: 0.0,
            twist: 10.0,
            gravity_strength: 0.2,
            stiffness: 0.5,
            break_chance: 0.03,
            crown_shape: CrownShape::Spherical,
            crown_influence: 0.7,
            floor_avoidance: true,
            floor_level: 0.0,
            min_twig_radius: 0.003,
            strands: StrandParams::default(),
        },
        split: SplitParams { enabled: false, probability: 0.0, angle: 30.0, position: 0.45, radius_threshold: 0.06 },
        mesh: MeshParams { collar_enabled: true, collar_length: 1.4, ..Default::default() },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::CrossedPlanes,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::RadialOutward,
            density: 7.0,
            cluster_size: 4,
            leaf_size: 0.22,
            leaf_size_variation: 0.15,
            radius_threshold: 0.12,
            height_falloff: 0.3,
            droop: 0.2,
            rotation_variation: 0.6,
            use_crown_density: true,
            color: Color::srgb(0.22, 0.42, 0.14),
            autumn: Some(Color::srgb(0.72, 0.58, 0.18)),
            blossom: Some(Color::srgb(0.98, 0.88, 0.90)),
            fruit: Some(FruitParams::default()),
            scan: Some(LeafScan::Birch),
            ..Default::default()
        },
        growth: GrowthParams::default(),
        trunk_color: Color::srgb(0.36, 0.32, 0.28),
        bark: BarkParams { scan: Some(BarkScan::Zelkova), smooth_below: 0.02, fissured_above: 0.12 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 1.0, flutter: 1.0, sway_frequency: 1.0, flutter_frequency: 1.0 },
    }
}

// A standing dead tree of decay class 2 (`docs/research/dead-tree.md`): a leafless broad-leaved crown, stout limbs, fine
// wood thin and a third of it missing, a trunk that keeps its girth. Domke et al. 2011, doi 10.1186/1750-0680-6-14.
fn dead_tree() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 7.0,
            radius: 0.5,
            radial_segments: 8,
            height_segments: 8,
            taper: 0.2,
            taper_curve: 0.5,
            flare: 1.2,
            randomness: 0.2,
            root_flare_count: 4,
            root_flare_spread: 0.6,
            root_flare_height: 0.15,
            termination: TrunkTermination::FlatCap,
            leader_length: 0.05,
            leader_taper: 0.2,
            leader_has_branches: false,
            twist: 40.0,
        },
        branches: BranchParams {
            start: 0.22,
            end: 0.95,
            density: 3.8,
            length: 0.6,
            angle: 50.0,
            radius_ratio: 0.5,
            taper: 0.6,
            phyllotaxis_angle: 137.5,
            randomness: 0.45,
            up_attraction: 0.3,
            recursion: 2,
            sub_branch_count: 3,
            sub_branch_scale: 0.5,
            length_variation: 0.5,
            sub_branch_position_bias: 0.3,
            apical_dominance: 0.3,
            flatness: 0.2,
            angle_curve: 0.0,
            crown_angle_variation: 0.0,
            twist: 25.0,
            gravity_strength: 0.7,
            stiffness: 0.35,
            break_chance: 0.35,
            crown_shape: CrownShape::Spherical,
            crown_influence: 0.4,
            floor_avoidance: false,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: true,
            probability: 0.25,
            angle: 40.0,
            position: 0.4,
            radius_threshold: 0.1,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.6,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: false,
            ..Default::default()
        },
        growth: GrowthParams::default(),
        trunk_color: Color::srgb(0.388, 0.361, 0.325),
        bark: BarkParams { scan: Some(BarkScan::Brown), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 0.0, sway_frequency: 1.2, flutter_frequency: 1.0 },
    }
}

fn redwood() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 20.0,
            radius: 1.0,
            radial_segments: 12,
            height_segments: 10,
            taper: 0.05,
            taper_curve: 0.8,
            flare: 1.3,
            randomness: 0.02,
            root_flare_count: 6,
            root_flare_spread: 0.5,
            root_flare_height: 0.2,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.15,
            leader_taper: 0.05,
            leader_has_branches: false,
            twist: 0.0,
        },
        branches: BranchParams {
            start: 0.5,
            end: 0.95,
            density: 3.6,
            length: 0.35,
            angle: 75.0,
            radius_ratio: 0.25,
            taper: 0.8,
            phyllotaxis_angle: 137.5,
            randomness: 0.1,
            up_attraction: -0.1,
            recursion: 1,
            sub_branch_count: 3,
            sub_branch_scale: 0.4,
            length_variation: 0.1,
            sub_branch_position_bias: 0.0,
            apical_dominance: 0.85,
            flatness: 0.0,
            angle_curve: 0.25,
            crown_angle_variation: 0.2,
            twist: 3.0,
            gravity_strength: 0.15,
            stiffness: 0.85,
            break_chance: 0.02,
            crown_shape: CrownShape::Conical,
            crown_influence: 0.9,
            floor_avoidance: true,
            floor_level: 0.0,
            ..Default::default()
        },
        split: SplitParams {
            enabled: false,
            probability: 0.0,
            angle: 30.0,
            position: 0.5,
            radius_threshold: 0.1,
        },
        mesh: MeshParams {
            collar_enabled: true,
            collar_length: 1.5,
            ..Default::default()
        },
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::NeedleCluster,
            placement: FoliagePlacement::TerminalBranches,
            orientation: LeafOrientation::FollowBranch,
            density: 3.0,
            cluster_size: 5,
            leaf_size: 0.9,
            leaf_size_variation: 0.1,
            radius_threshold: 0.15,
            height_falloff: 0.25,
            droop: 0.1,
            rotation_variation: 0.3,
            use_crown_density: true,
            color: Color::srgb(0.12, 0.32, 0.21),
            ..Default::default()
        },
        growth: GrowthParams { twig_lead: TERMINAL_TWIG_LEAD, ..Default::default() },
        trunk_color: Color::srgb(0.463, 0.263, 0.161),
        bark: BarkParams { scan: Some(BarkScan::Metasequoia), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: false,
        wind: WindResponse { sway: 0.9, flutter: 0.6, sway_frequency: 0.6, flutter_frequency: 1.0 },
    }
}

/// A dozen stems from a stub of a trunk 0.5 m tall (the leader is one more), leaning out and
/// arching down under gravity, the longest at 40% of the height (`Spreading`), each with a few
/// side shoots and every one in leaves: a mound about 1.4 m high and 1.9 m across.
fn shrub() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 0.5,
            radius: 0.07,
            radial_segments: 8,
            height_segments: 4,
            taper: 0.6,
            taper_curve: 0.5,
            flare: 1.15,
            randomness: 0.15,
            root_flare_count: 0,
            root_flare_spread: 0.5,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 1.6,
            leader_taper: 0.15,
            leader_has_branches: true,
            twist: 0.0,
        },
        branches: BranchParams {
            // Low enough for leaves near the ground, high enough that the lowest stems' roots,
            // buried in the trunk, stay above it.
            start: 0.22,
            end: 1.0,
            density: 30.0,
            length: 2.2,
            angle: 55.0,
            radius_ratio: 0.4,
            taper: 0.75,
            phyllotaxis_angle: 137.5,
            randomness: 0.4,
            up_attraction: 0.1,
            recursion: 1,
            sub_branch_count: 4,
            sub_branch_scale: 0.55,
            length_variation: 0.3,
            sub_branch_position_bias: 0.2,
            apical_dominance: 0.0,
            flatness: 0.0,
            angle_curve: 0.0,
            crown_angle_variation: 0.0,
            twist: 0.0,
            gravity_strength: 0.5,
            stiffness: 0.4,
            break_chance: 0.0,
            crown_shape: CrownShape::Spreading,
            crown_influence: 0.5,
            floor_avoidance: true,
            floor_level: 0.0,
            min_twig_radius: 0.003,
            strands: StrandParams::default(),
        },
        split: SplitParams::default(),
        mesh: MeshParams::default(),
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::CrossedPlanes,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::RadialOutward,
            density: 18.0,
            cluster_size: 4,
            leaf_size: 0.15,
            leaf_size_variation: 0.25,
            radius_threshold: 0.06,
            height_falloff: 0.0,
            droop: 0.2,
            rotation_variation: 0.5,
            use_crown_density: true,
            color: Color::srgb(0.16, 0.33, 0.12),
            autumn: Some(Color::srgb(0.70, 0.25, 0.05)),
            scan: Some(LeafScan::Poplar),
            ..Default::default()
        },
        growth: GrowthParams { maturity_age: 6.0, ..Default::default() },
        trunk_color: Color::srgb(0.30, 0.24, 0.18),
        bark: BarkParams { scan: Some(BarkScan::Brown), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: true,
        wind: WindResponse { sway: 1.0, flutter: 1.2, sway_frequency: 1.0, flutter_frequency: 1.0 },
    }
}

/// A low evergreen bush of needle clusters, 1 m or so across and a little less high: a stub of a
/// trunk 0.4 m tall (the leader is one more) with many leaning, arching stems, each with side
/// shoots, every one in spruce-style needles that never turn (`autumn: None`), for the
/// undergrowth of a winter forest.
fn juniper() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 0.4,
            radius: 0.05,
            radial_segments: 8,
            height_segments: 4,
            taper: 0.6,
            taper_curve: 0.5,
            flare: 1.15,
            randomness: 0.15,
            root_flare_count: 0,
            root_flare_spread: 0.5,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 1.2,
            leader_taper: 0.15,
            leader_has_branches: true,
            twist: 0.0,
        },
        branches: BranchParams {
            start: 0.22,
            end: 1.0,
            density: 24.0,
            length: 2.6,
            angle: 38.0,
            radius_ratio: 0.4,
            taper: 0.75,
            phyllotaxis_angle: 137.5,
            randomness: 0.4,
            up_attraction: 0.1,
            recursion: 1,
            sub_branch_count: 4,
            sub_branch_scale: 0.55,
            length_variation: 0.3,
            sub_branch_position_bias: 0.2,
            apical_dominance: 0.0,
            flatness: 0.0,
            angle_curve: 0.0,
            crown_angle_variation: 0.0,
            twist: 0.0,
            gravity_strength: 0.4,
            stiffness: 0.5,
            break_chance: 0.0,
            crown_shape: CrownShape::Spreading,
            crown_influence: 0.5,
            floor_avoidance: true,
            floor_level: 0.0,
            min_twig_radius: 0.003,
            strands: StrandParams::default(),
        },
        split: SplitParams::default(),
        mesh: MeshParams::default(),
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::NeedleCluster,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::FollowBranch,
            density: 10.0,
            cluster_size: 6,
            leaf_size: 0.14,
            leaf_size_variation: 0.15,
            radius_threshold: 0.06,
            height_falloff: 0.0,
            droop: 0.1,
            rotation_variation: 0.4,
            use_crown_density: true,
            color: Color::srgb(0.14, 0.30, 0.26),
            autumn: None,
            ..Default::default()
        },
        growth: GrowthParams { maturity_age: 6.0, ..Default::default() },
        trunk_color: Color::srgb(0.36, 0.24, 0.16),
        bark: BarkParams { scan: Some(BarkScan::Cedar), smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: true,
        wind: WindResponse { sway: 0.9, flutter: 0.8, sway_frequency: 1.1, flutter_frequency: 1.1 },
    }
}

/// A clump of arching fronds, 0.4 to 1 m across, that stay green: a trunk of 6 cm, and its stems
/// from it (branch density 300) fanning out and drooping under gravity, each a stalk of single leaf cards along it.
fn fern() -> TreeParams {
    TreeParams {
        seed: 42,
        trunk: TrunkParams {
            height: 0.06,
            radius: 0.015,
            radial_segments: 6,
            height_segments: 2,
            taper: 0.3,
            taper_curve: 0.5,
            flare: 1.0,
            randomness: 0.0,
            root_flare_count: 0,
            root_flare_spread: 0.5,
            root_flare_height: 0.15,
            termination: TrunkTermination::LeaderBranch,
            leader_length: 0.0,
            leader_taper: 0.15,
            leader_has_branches: false,
            twist: 0.0,
        },
        branches: BranchParams {
            // Inside the trunk's 6 cm, so no stalk's root is buried above or below it.
            start: 0.25,
            end: 0.85,
            density: 300.0,
            length: 7.0,
            angle: 62.0,
            radius_ratio: 0.5,
            taper: 0.6,
            phyllotaxis_angle: 137.5,
            randomness: 0.25,
            up_attraction: 0.2,
            recursion: 0,
            sub_branch_count: 0,
            sub_branch_scale: 0.4,
            length_variation: 0.3,
            sub_branch_position_bias: 0.0,
            apical_dominance: 0.0,
            flatness: 0.0,
            angle_curve: 0.0,
            crown_angle_variation: 0.0,
            twist: 0.0,
            gravity_strength: 0.4,
            stiffness: 0.3,
            break_chance: 0.0,
            crown_shape: CrownShape::Cylindrical,
            crown_influence: 0.0,
            floor_avoidance: true,
            floor_level: 0.0,
            min_twig_radius: 0.002,
            strands: StrandParams::default(),
        },
        split: SplitParams::default(),
        mesh: MeshParams::default(),
        foliage: FoliageParams {
            enabled: true,
            style: LeafStyle::SingleQuad,
            placement: FoliagePlacement::AllBranches,
            orientation: LeafOrientation::FollowBranch,
            density: 36.0,
            cluster_size: 1,
            leaf_size: 0.08,
            leaf_size_variation: 0.2,
            radius_threshold: 1.0,
            height_falloff: 0.0,
            droop: 0.3,
            rotation_variation: 0.3,
            use_crown_density: false,
            color: Color::srgb(0.18, 0.36, 0.12),
            autumn: None,
            ..Default::default()
        },
        growth: GrowthParams { maturity_age: 4.0, ..Default::default() },
        trunk_color: Color::srgb(0.28, 0.22, 0.14),
        bark: BarkParams { scan: None, smooth_below: 0.03, fissured_above: 0.15 },
        style: RenderStyle::Natural,
        crown: CrownStyle::Leaves,
        trunk_style: TrunkStyle::Round,
        undergrowth: true,
        wind: WindResponse { sway: 1.0, flutter: 1.3, sway_frequency: 1.2, flutter_frequency: 1.2 },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oak_values() {
        let oak = TreePreset::Oak.params();
        assert_eq!(oak.branches.crown_shape, CrownShape::Spherical);
        assert!(oak.branches.angle > 45.0);
    }

    #[test]
    fn pine_values() {
        let pine = TreePreset::Pine.params();
        assert_eq!(pine.branches.crown_shape, CrownShape::Conical);
        assert!(pine.branches.up_attraction < 0.0);
    }

    #[test]
    fn willow_values() {
        let willow = TreePreset::Willow.params();
        assert_eq!(willow.branches.crown_shape, CrownShape::Hemispherical);
        assert!(willow.branches.up_attraction < -0.3);
    }

    #[test]
    fn willow_branches_hang_at_their_tips() {
        // D-030: the willow spread sideways and barely weeped; only 46 of its
        // 200 branches ended within 45° of straight down.
        let s = crate::skeleton::generate_skeleton(&TreePreset::Willow.params());
        let tips: Vec<f32> = s
            .nodes
            .iter()
            .skip(1)
            .filter(|n| n.kind != crate::skeleton::NodeKind::Leader)
            .map(|n| n.axis(n.axis_points()).last().unwrap().1.y)
            .collect();
        let hanging = tips.iter().filter(|&&y| y < -0.7).count();
        assert!(hanging * 10 >= tips.len() * 7, "{hanging} of {} branch tips hang", tips.len());
    }

    #[test]
    fn willow_crown_reaches_the_top_of_the_trunk() {
        // D-049: the limbs stopped at 90% of the trunk, so the crown sat low
        // under a bare top.
        let params = TreePreset::Willow.params();
        let s = crate::skeleton::generate_skeleton(&params);
        let top = params.trunk.height;
        let highest = s
            .nodes
            .iter()
            .filter(|n| n.kind == crate::skeleton::NodeKind::Primary)
            .map(|n| n.start.y)
            .fold(f32::MIN, f32::max);
        assert!(highest >= 0.93 * top, "highest limb leaves the trunk at {highest} m of {top} m");
    }

    #[test]
    fn willow_leaves_hang_along_their_twigs() {
        // D-050: leaves pointed randomly upward on a thick tangle of 400
        // branches, so the crown was a leafy mound; they now follow thin,
        // long twigs that hang, so they are strung in strands.
        let params = TreePreset::Willow.params();
        let tree = crate::pipeline::build_tree(&params, f32::INFINITY);
        let leaves = crate::foliage::collect_leaf_points(
            &tree.skeleton,
            &params.foliage,
            &params.growth,
            &params.trunk,
            params.seed,
        );
        let hanging = leaves.iter().filter(|l| l.direction.y < -0.5).count();
        assert!(hanging * 10 >= leaves.len() * 6, "{hanging} of {} leaves hang", leaves.len());
    }

    #[test]
    fn willow_curtains_hang_to_the_ground() {
        // D-052: the crown was a low mound on a bare post. Its strands now hang down to a hand's
        // breadth above the grass: the lowest leaf vertex is under 30% of the tree's height, and the
        // crown still reaches 90% as far out in its bottom third as in its middle (strands hang
        // plumb, so a curtain is as wide at the ground as at its widest; a mound narrows to it).
        let params = TreePreset::Willow.params();
        for seed in [42, 1, 2] {
            let params = TreeParams { seed, ..params.clone() };
            let tree = crate::pipeline::build_tree(&params, f32::INFINITY);
            let height = params.trunk.height;
            let leaves = &tree.foliage.positions;
            let lowest = leaves.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!(lowest < 0.3 * height, "seed {seed}: the lowest leaf is at {lowest} m of {height} m");
            let reach = |lo: f32, hi: f32| {
                leaves
                    .iter()
                    .filter(|p| (lo * height..hi * height).contains(&p.y))
                    .map(|p| p.x.hypot(p.z))
                    .fold(0.0, f32::max)
            };
            let (bottom, middle) = (reach(0.0, 1.0 / 3.0), reach(1.0 / 3.0, 2.0 / 3.0));
            assert!(bottom >= 0.9 * middle, "seed {seed}: the crown reaches {bottom} m in its bottom third and {middle} m in its middle");
        }
    }

    #[test]
    fn willow_is_a_dome_about_as_tall_as_it_is_wide_and_no_pole_stands_out_of_it() {
        // D-052 (`docs/research/willow-habit.md`): the crown was a flat mound round a bare pole, 0.46 to 0.61 as
        // tall as it was wide (the species' is about 1: "a stout trunk topped by a graceful broad-rounded
        // crown") and the trunk's top was the tree's top (the highest vertex 1.00 to 1.14 times the trunk).
        let params = TreePreset::Willow.params();
        for seed in [42, 1, 2, 3, 4] {
            let params = TreeParams { seed, ..params.clone() };
            let tree = crate::pipeline::build_tree(&params, f32::INFINITY);
            let all = || tree.trunk.positions.iter().chain(&tree.foliage.positions);
            let top = all().map(|p| p.y).fold(f32::MIN, f32::max);
            let extent = |axis: fn(&bevy::math::Vec3) -> f32| {
                all().map(axis).fold(f32::MIN, f32::max) - all().map(axis).fold(f32::MAX, f32::min)
            };
            let width = extent(|p| p.x).max(extent(|p| p.z));
            assert!(top >= 0.6 * width, "seed {seed}: the crown is {top} m tall and {width} m wide");
            assert!(
                top >= 1.2 * params.trunk.height,
                "seed {seed}: the highest point, {top} m, is not above the {} m trunk's top",
                params.trunk.height
            );
        }
    }

    #[test]
    fn the_palm_is_one_bare_trunk_under_a_rosette_of_arching_pinnate_fronds() {
        // D-083 (`docs/research/palm-fronds.md`): the palm was six hair-thin sticks, each with one oval card (96
        // foliage triangles). Corner's model (de Reffye et al. 1988): "one order 1 axis and no ramification at all",
        // the crown a rosette at its top; the coconut's fronds are "pinnate, downward-arching" (Missouri Botanical
        // Garden), 15 to 20 feet long, on a crown 20 to 40 feet across and a tree 50 to 100 feet tall.
        let params = TreePreset::Palm.params();
        for seed in [42, 1, 2, 3, 4] {
            let params = TreeParams { seed, ..params.clone() };
            let tree = crate::pipeline::build_tree(&params, f32::INFINITY);
            let height = params.trunk.height;
            let fronds = tree.skeleton.nodes.iter().filter(|n| n.kind == crate::skeleton::NodeKind::Primary).count();
            assert!((12..=30).contains(&fronds), "seed {seed}: {fronds} fronds");
            let triangles = tree.foliage.indices.len() / 3;
            assert!(triangles >= 100 * fronds, "seed {seed}: {triangles} foliage triangles on {fronds} fronds: not pinnate");
            let all = || tree.trunk.positions.iter().chain(&tree.foliage.positions);
            let top = all().map(|p| p.y).fold(f32::MIN, f32::max);
            let extent = |axis: fn(&bevy::math::Vec3) -> f32| {
                all().map(axis).fold(f32::MIN, f32::max) - all().map(axis).fold(f32::MAX, f32::min)
            };
            let width = extent(|p| p.x).max(extent(|p| p.z));
            // A tall bare trunk and a crown that spreads at its top, not a bush.
            assert!(top <= 1.5 * height, "seed {seed}: the crown rises {top} m over a {height} m trunk");
            assert!((0.4 * top..=top).contains(&width), "seed {seed}: the crown is {width} m across and the tree {top} m tall");
            // No leaf below the crown, and the old fronds arch over the trunk's top and hang past it.
            let lowest = tree.foliage.positions.iter().map(|p| p.y).fold(f32::MAX, f32::min);
            assert!(lowest > 0.5 * height, "seed {seed}: a leaf hangs {lowest} m up a {height} m trunk");
            assert!(lowest < 0.95 * height, "seed {seed}: no frond hangs below the trunk's top ({lowest} m)");
        }
    }

    #[test]
    fn the_palm_opens_its_crown_in_the_years_after_the_trunk_tops_out() {
        // The crown is born when the trunk reaches its top (growth.rs: a branch is born where it attaches), at year four, and
        // a frond leafs as soon as it has begun to grow (`leaf_threshold`): a bare pole before, a crown in leaf half a year
        // after, with no season of bare petioles between (they stood for a year and a half with the default threshold).
        let params = TreePreset::Palm.params();
        let leafless = |age| crate::pipeline::build_tree(&params, age).foliage.is_empty();
        assert!(leafless(3.0));
        assert!(!leafless(params.growth.maturity_age * params.growth.trunk_fraction + 0.5));
    }

    #[test]
    fn young_spruce_is_a_sapling_not_a_pole_of_wires() {
        // D-031: at age 2 the spruce was 5 m tall with bare, hair-thin primaries
        // up to 41% of its height (length / base radius up to 144).
        let params = TreePreset::Spruce.params();
        let tree = crate::pipeline::build_tree(&params, 2.0);
        let height = tree.skeleton.nodes[0].length;
        let primaries: Vec<_> = tree
            .skeleton
            .nodes
            .iter()
            .filter(|n| n.kind == crate::skeleton::NodeKind::Primary)
            .collect();
        assert!(primaries.len() >= 5, "only {} primaries at age 2", primaries.len());
        for n in &primaries {
            assert!(n.length < 0.35 * height, "primary {} is {} m on a {height} m sapling", n.id, n.length);
            assert!(n.length < 110.0 * n.base_radius, "primary {} is {} m long and {} m thick", n.id, n.length, n.base_radius);
        }
    }

    #[test]
    fn palm_values() {
        let palm = TreePreset::Palm.params();
        assert!(palm.branches.start > 0.8);
        assert_eq!(palm.branches.recursion, 0);
    }

    #[test]
    fn cypress_values() {
        let cypress = TreePreset::Cypress.params();
        assert_eq!(cypress.branches.crown_shape, CrownShape::Flame);
        assert!(cypress.branches.up_attraction > 0.5);
        assert!(cypress.branches.angle < 30.0);
    }

    #[test]
    fn spruce_whorled_branching() {
        let spruce = TreePreset::Spruce.params();
        assert_eq!(spruce.branches.phyllotaxis_angle, 72.0);
        assert!(spruce.branches.angle > 70.0);
        assert!(spruce.branches.apical_dominance > 0.85);
    }

    #[test]
    fn poplar_is_a_leafy_column() {
        // D-048: short branches hugging the trunk left a 14 m pole with 71 leaves, and a
        // 2.4 m bare leader stuck out above the crown like an antenna.
        let params = TreePreset::Poplar.params();
        let tree = crate::pipeline::build_tree(&params, f32::INFINITY);
        let points = crate::foliage::collect_leaf_points(
            &tree.skeleton,
            &params.foliage,
            &params.growth,
            &params.trunk,
            params.seed,
        );
        assert!(points.len() >= 400, "{} leaves", points.len());
        let tip = tree.trunk.positions.iter().fold(f32::MIN, |hi, p| hi.max(p.y));
        let crowned = points.iter().filter(|p| p.position.y > 0.85 * tip).count();
        assert!(crowned >= 25, "only {crowned} leaves in the top 15% of the tree");
        let (min, max) = tree
            .foliage
            .positions
            .iter()
            .fold((bevy::math::Vec3::MAX, bevy::math::Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        let width = (max.x - min.x).max(max.z - min.z);
        assert!(width < 0.3 * tip, "crown {width} m wide on a {tip} m tree");
    }

    #[test]
    fn baobab_bottle_trunk() {
        let baobab = TreePreset::Baobab.params();
        assert!(baobab.trunk.radius > 1.0);
        assert!(baobab.branches.start > 0.7);
    }

    #[test]
    fn dragon_tree_forking() {
        let dragon = TreePreset::DragonTree.params();
        assert_eq!(dragon.split.probability, 1.0);
        assert_eq!(dragon.branches.sub_branch_count, 2);
    }

    #[test]
    fn japanese_maple_ornamental() {
        let jmaple = TreePreset::JapaneseMaple.params();
        assert!(jmaple.branches.flatness > 0.5);
        assert_eq!(jmaple.branches.phyllotaxis_angle, 180.0);
        assert_eq!(jmaple.branches.crown_shape, CrownShape::Spreading);
    }

    /// How much of a crown, seen from `axis`, its foliage covers: the foliage's triangles drawn into a 5 cm grid, and per band of
    /// the crown's height (eight bands from 15% to 95% of the foliage's span) the covered cells over the cells inside that band's
    /// own horizontal extent, averaged over the bands. Sky between the boughs of a tier counts, the gap above the crown and the
    /// width of the crown do not.
    fn crown_fill(foliage: &crate::mesh::MeshData, side_on: bool) -> f32 {
        use bevy::math::Vec2;
        const CELL_M: f32 = 0.05;
        const BANDS: usize = 8;
        let seen: Vec<Vec2> = foliage.positions.iter().map(|p| if side_on { Vec2::new(p.z, p.y) } else { Vec2::new(p.x, p.y) }).collect();
        let (lo, hi) = seen.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), &p| (lo.min(p), hi.max(p)));
        let (w, h) = (((hi.x - lo.x) / CELL_M) as usize + 2, ((hi.y - lo.y) / CELL_M) as usize + 2);
        let mut covered = vec![false; w * h];
        for tri in foliage.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| seen[i as usize]);
            let (min, max) = (a.min(b).min(c), a.max(b).max(c));
            let det = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
            for iy in (((min.y - lo.y) / CELL_M) as usize)..=((((max.y - lo.y) / CELL_M) as usize) + 1).min(h - 1) {
                for ix in (((min.x - lo.x) / CELL_M) as usize)..=((((max.x - lo.x) / CELL_M) as usize) + 1).min(w - 1) {
                    let at = lo + Vec2::new(ix as f32 + 0.5, iy as f32 + 0.5) * CELL_M;
                    let l1 = ((b.y - c.y) * (at.x - c.x) + (c.x - b.x) * (at.y - c.y)) / det;
                    let l2 = ((c.y - a.y) * (at.x - c.x) + (a.x - c.x) * (at.y - c.y)) / det;
                    // A cell centre inside the triangle or within 2% of its edge.
                    if det.abs() > 1e-12 && l1 >= -0.02 && l2 >= -0.02 && 1.0 - l1 - l2 >= -0.02 {
                        covered[iy * w + ix] = true;
                    }
                }
            }
        }
        let span = hi.y - lo.y;
        let row_at = |share: f32| ((span * (0.15 + 0.80 * share / BANDS as f32)) / CELL_M) as usize;
        let (mut total, mut bands) = (0.0, 0.0);
        for band in 0..BANDS {
            let rows = row_at(band as f32)..=row_at(band as f32 + 1.0).min(h - 1);
            let (mut left, mut right) = (w, 0);
            for iy in rows.clone() {
                for ix in (0..w).filter(|&ix| covered[iy * w + ix]) {
                    (left, right) = (left.min(ix), right.max(ix));
                }
            }
            if left >= right {
                continue;
            }
            let (mut hits, mut cells) = (0, 0);
            for iy in rows {
                for ix in left..=right {
                    cells += 1;
                    hits += usize::from(covered[iy * w + ix]);
                }
            }
            total += hits as f32 / cells as f32;
            bands += 1.0;
        }
        total / bands
    }

    /// The spruce and the pine were a pole with tufts on the default needle path: their crowns covered 0.18 and 0.20 of themselves
    /// (D-104; the oak's 0.45, the redwood's 0.38), because a cluster's blades were a fifth as wide as long and a blade costs four
    /// triangles at any width. They are the oak's now, at the triangles they had (18 306 and 6 996, with a ceiling for what a
    /// forest of them can afford).
    #[test]
    fn a_spruce_and_a_pine_fill_their_crowns_at_the_triangles_they_had() {
        for (preset, fill, triangles) in [(TreePreset::Spruce, 0.45, 31_000), (TreePreset::Pine, 0.40, 14_000)] {
            let tree = crate::pipeline::build_tree(&preset.params(), f32::INFINITY);
            let (front, side) = (crown_fill(&tree.foliage, false), crown_fill(&tree.foliage, true));
            assert!(front >= fill && side >= fill, "{preset:?}: crown fill {front:.2} from the front and {side:.2} from the side, want {fill}");
            let drawn = tree.foliage.indices.len() / 3;
            assert!(drawn <= triangles, "{preset:?}: {drawn} foliage triangles, ceiling {triangles}");
        }
    }

    /// The birch's crown began at 47% of its height and was a tuft of leaves on wires; the poplar's was a column of separate clumps with a
    /// bare stem under a detached top tuft (D-103). Per seed, so a forest of them reads the same: the crown fills (the front and side
    /// fill the probe measures, 0.42 and 0.43 before), the birch's lowest leaf is in the lower 40% of the tree (44% to 50% before) and the
    /// poplar has no gap in its leaves wider than 2% of its height (6% before), at fewer triangles than the poplar had.
    #[test]
    fn a_birch_and_a_poplar_have_a_crown_to_the_species_at_every_seed() {
        use bevy::math::Vec3;
        for (preset, fill) in [(TreePreset::Birch, 0.45), (TreePreset::Poplar, 0.52)] {
            for seed in [1, 2, 3, 4, preset.params().seed] {
                let mut params = preset.params();
                params.seed = seed;
                let tree = crate::pipeline::build_tree(&params, f32::INFINITY);
                let (front, side) = (crown_fill(&tree.foliage, false), crown_fill(&tree.foliage, true));
                assert!(front >= fill && side >= fill, "{preset:?} seed {seed}: crown fill {front:.2} from the front and {side:.2} from the side, want {fill}");
                let (lo, hi) = tree.trunk.positions.iter().chain(&tree.foliage.positions).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
                let height = hi.y - lo.y;
                let mut leaf_heights: Vec<f32> = tree.foliage.positions.iter().map(|p| p.y).collect();
                leaf_heights.sort_by(f32::total_cmp);
                let lowest = (leaf_heights[0] - lo.y) / height;
                let widest_gap = leaf_heights.windows(2).map(|pair| pair[1] - pair[0]).fold(0.0, f32::max) / height;
                match preset {
                    TreePreset::Birch => assert!(lowest <= 0.40, "birch seed {seed}: its lowest leaf is at {:.0}% of its height", lowest * 100.0),
                    _ => {
                        assert!(widest_gap <= 0.02, "poplar seed {seed}: a gap of {:.1}% of its height in its leaves", widest_gap * 100.0);
                        assert!(tree.foliage.indices.len() / 3 <= 22_000, "poplar seed {seed}: {} foliage triangles (25 700 before)", tree.foliage.indices.len() / 3);
                    }
                }
            }
        }
    }

    #[test]
    fn dead_tree_no_foliage() {
        let dead = TreePreset::DeadTree.params();
        assert!(!dead.foliage.enabled);
        assert!(dead.branches.break_chance > 0.3);
        assert!(dead.trunk.twist > 30.0);
    }

    /// The dead tree was a post: over eight seeds 2 to 12 nodes, one or two primaries, width a third to a half of its height
    /// (seed 7: two nodes). It is a bare crown now at every seed (D-101): a tree can be drawn from any seed of a forest.
    #[test]
    fn a_dead_tree_of_any_seed_has_a_bare_crown_not_a_post() {
        use crate::skeleton::NodeKind;
        for seed in 1..=8 {
            let mut params = TreePreset::DeadTree.params();
            params.seed = seed;
            let tree = crate::pipeline::build_tree(&params, f32::INFINITY);
            assert!(tree.foliage.indices.is_empty(), "seed {seed}: a dead tree has no leaves");
            let primaries = tree.skeleton.nodes.iter().filter(|n| n.kind == NodeKind::Primary).count();
            assert!(primaries >= 6, "seed {seed}: {primaries} primaries");
            assert!(tree.skeleton.nodes.len() >= 30, "seed {seed}: {} nodes", tree.skeleton.nodes.len());
            let (mut lo, mut hi) = (bevy::math::Vec3::splat(f32::MAX), bevy::math::Vec3::splat(f32::MIN));
            for &p in &tree.trunk.positions {
                lo = lo.min(p);
                hi = hi.max(p);
            }
            let spread = (hi.x - lo.x).max(hi.z - lo.z) / (hi.y - lo.y);
            assert!(spread >= 0.6, "seed {seed}: the wood is {spread:.2} as wide as it is tall");
        }
    }

    #[test]
    fn redwood_massive() {
        let redwood = TreePreset::Redwood.params();
        assert!(redwood.trunk.height >= 20.0);
        assert!(redwood.trunk.radius >= 1.0);
        assert!(redwood.trunk.taper < 0.15);
    }

    #[test]
    fn foliage_preset_oak() {
        let oak = TreePreset::Oak.params().foliage;
        assert_eq!(oak.style, LeafStyle::CrossedPlanes);
        assert_eq!(oak.placement, FoliagePlacement::AllBranches);
        assert!(oak.density > 3.0);
    }

    #[test]
    fn foliage_preset_pine() {
        let pine = TreePreset::Pine.params().foliage;
        assert_eq!(pine.style, LeafStyle::NeedleCluster);
        assert_eq!(pine.orientation, LeafOrientation::FollowBranch);
    }

    #[test]
    fn foliage_preset_palm() {
        let palm = TreePreset::Palm.params().foliage;
        assert_eq!(palm.placement, FoliagePlacement::TerminalBranches);
        assert!(palm.leaf_size > 0.5);
        assert!(palm.density < 2.0);
    }

    #[test]
    fn juniper_and_fern_are_evergreen_low_and_deterministic() {
        assert_eq!(TreePreset::ALL.len(), 20);
        for (preset, name) in [(TreePreset::Juniper, "juniper"), (TreePreset::Fern, "fern")] {
            assert_eq!(preset.name(), name);
            let params = preset.params();
            assert!(params.foliage.autumn.is_none(), "{name} keeps its leaves in autumn");
            assert_eq!((params.crown, params.trunk_style), (CrownStyle::Leaves, TrunkStyle::Round));
            let a = crate::build_tree(&params, f32::INFINITY);
            let b = crate::build_tree(&params, f32::INFINITY);
            assert_eq!((&a.trunk, &a.foliage), (&b.trunk, &b.foliage), "{name} is not deterministic");
            assert!(!a.foliage.is_empty(), "{name} has no leaves");
            let top = a.trunk.positions.iter().chain(&a.foliage.positions).fold(0.0_f32, |h, p| h.max(p.y));
            let width = a.foliage.positions.iter().fold(0.0_f32, |w, p| w.max(p.x.hypot(p.z)));
            assert!(top < 2.0 && top > 0.2, "{name} is {top} m high");
            assert!(width < 1.5 && width > 0.2, "{name} reaches {width} m from its stem");
        }
    }

    #[test]
    fn all_presets_have_distinct_names() {
        let mut names: Vec<_> = TreePreset::ALL.iter().map(|p| p.name()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), TreePreset::ALL.len());
    }

    #[test]
    fn a_preset_is_found_by_its_name_and_by_nothing_else() {
        for preset in TreePreset::ALL {
            assert_eq!(TreePreset::from_name(preset.name()), Some(preset));
            assert_eq!(preset.name().parse::<TreePreset>(), Ok(preset));
            assert_eq!(preset.to_string().parse::<TreePreset>(), Ok(preset), "Display and FromStr round-trip");
        }
        // The match is exact: a near miss is not a different preset.
        for not_a_name in ["", "o", "oa", "oak ", " oak", "Oak", "OAK", "oak\n", "DragonTree", "dragon-tree", "dragon tree"] {
            assert_eq!(TreePreset::from_name(not_a_name), None, "{not_a_name:?}");
            assert_eq!(not_a_name.parse::<TreePreset>().unwrap_err().input(), not_a_name);
        }
    }

    #[test]
    fn the_error_says_what_was_asked_for_and_what_there_is() {
        let error = "sequoia".parse::<TreePreset>().unwrap_err();
        let text = error.to_string();
        assert!(text.contains("`sequoia`"), "{text}");
        for preset in TreePreset::ALL {
            assert!(text.contains(preset.name()), "{text} does not list {}", preset.name());
        }
        // A caller can hand it on as a `dyn Error`.
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert_eq!(boxed.to_string(), text);
    }

    /// The area of the convex hull of `points` (Andrew's monotone chain), in the units of the points squared.
    fn hull_area(mut points: Vec<bevy::math::Vec2>) -> f32 {
        points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
        points.dedup();
        let turn = |o: bevy::math::Vec2, a: bevy::math::Vec2, b: bevy::math::Vec2| (a - o).perp_dot(b - o);
        let chain = |points: &mut dyn Iterator<Item = bevy::math::Vec2>| {
            let mut chain: Vec<bevy::math::Vec2> = Vec::new();
            for p in points {
                while chain.len() >= 2 && turn(chain[chain.len() - 2], chain[chain.len() - 1], p) <= 0.0 {
                    chain.pop();
                }
                chain.push(p);
            }
            chain.pop();
            chain
        };
        let mut hull = chain(&mut points.iter().copied());
        hull.extend(chain(&mut points.iter().rev().copied()));
        (0..hull.len()).map(|i| hull[i].perp_dot(hull[(i + 1) % hull.len()])).sum::<f32>().abs() * 0.5
    }

    /// The least share of its leaf hull that the projected leaves of a grown tree cover: the redwood's was 0.036
    /// (D-088: 1 944 leaf triangles of 0.18 m on a 23 m tree, a spar with specks), the birch's 0.42; the sparsest
    /// of the other presets is the spruce's 0.73.
    const CROWN_COVER_FLOOR: f32 = 0.6;

    #[test]
    fn a_grown_tree_of_every_preset_has_a_crown_not_a_scatter_of_leaves() {
        use bevy::math::{Vec2, Vec3};
        let mut checked = 0;
        for preset in TreePreset::ALL {
            let params = preset.params();
            let tree = crate::pipeline::build_tree(&params, f32::INFINITY);
            let leaves = &tree.foliage;
            if leaves.indices.is_empty() {
                continue;
            }
            // From the front and from the side: the area the leaf triangles cover on the picture plane, over the
            // area of the convex hull of the leaves, which overlaps count more than once in.
            let covers = |view: fn(Vec3) -> Vec2| {
                let points: Vec<Vec2> = leaves.positions.iter().map(|&p| view(p)).collect();
                let covered: f32 = leaves
                    .indices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|&t| {
                        let [a, b, c] = t.map(|i| points[i as usize]);
                        (b - a).perp_dot(c - a).abs() * 0.5
                    })
                    .sum();
                covered / hull_area(points).max(f32::EPSILON)
            };
            let cover = 0.5 * (covers(|p| Vec2::new(p.x, p.y)) + covers(|p| Vec2::new(p.z, p.y)));
            assert!(cover >= CROWN_COVER_FLOOR, "{}: its leaves cover {cover:.3} of their hull, under {CROWN_COVER_FLOOR}", preset.name());
            checked += 1;
        }
        assert!(checked >= 15, "only {checked} presets were checked");
    }
}
