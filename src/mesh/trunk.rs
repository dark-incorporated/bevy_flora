//! Trunk mesher: tapered, wobbling, twisted cylinder with root flares and caps.

use bevy::math::{Vec2, Vec3};

use super::MeshData;
use super::rings::{RingBasis, RingUv, connect_rings, emit_cap, emit_ring, mature_size, u_tiles_around};
use crate::params::{TrunkParams, TrunkTermination};
use crate::skeleton::{Node, trunk_radius_at, trunk_wobble};

/// Basis for horizontal rings around the Y axis: `(X, -Z, Y)` is right-handed.
const TRUNK_BASIS: RingBasis = RingBasis {
    right: Vec3::X,
    forward: Vec3::NEG_Z,
};

/// Height of a pointed trunk's tip cone relative to the trunk's top radius.
const POINTED_TIP_ASPECT: f32 = 4.0;

/// Vertices round the trunk per root ridge, at least. A ridge is the lobe `0.375 + 0.5 cos(a) + 0.125 cos(2a)`
/// ([`root_bulge_unit`]): two cycles per ridge at most, so four samples per ridge is the sampling theorem's
/// limit (Pharr, Jakob and Humphreys, *Physically Based Rendering* 3rd ed., chapter 7), and straight edges
/// between samples miss the lobe by at most `(2 pi / samples)^2 / 8` of its height: 31% at 4, 7.7% at 8.
const ROOT_LOBE_SAMPLES: u32 = 8;

/// Rings above the ground that a trunk's root flare gets at most, and at least: as many as the trunk has
/// `height_segments`, between the two (SpeedTree scales a branch's segments down with its level of detail).
const ROOT_RINGS_MAX: u32 = 4;
const ROOT_RINGS_MIN: u32 = 2;

/// Ring `j` of `n` in the flare sits at `(j / n) ^ ROOT_RING_SPACING` of the flare's height: the rings are
/// closest at the ground, where the ridge's profile bends most.
const ROOT_RING_SPACING: f32 = 1.6;

/// A ridge's height falls with height `y` above the ground as `(1 - y / h) ^ ROOT_PROFILE_EXPONENT`: steep
/// near the trunk and low and long at the tip, Day et al. 2010's "zone of rapid taper"
/// (doi:10.48044/jauf.2010.020), not the straight wedge of a linear fall.
const ROOT_PROFILE_EXPONENT: i32 = 2;

/// The first of the trunk's evenly spaced rings above the flare is at least this share of one of their
/// spacings above the flare's top ring (two rings a hair apart make a sliver of triangles).
const FLARE_RING_GAP: f32 = 0.25;

/// The optional pieces of a trunk mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TrunkPieces {
    /// A mature pointed trunk's tip cone above its top ring.
    pub cone: bool,
    /// A cap closing the top ring: flat-capped trunks always, the others
    /// only while still growing (once mature, the pointed tip or the leader
    /// branch closes the top).
    pub top_cap: bool,
}

/// The pieces the (aged) trunk `node` has.
pub(crate) fn trunk_pieces(trunk: &TrunkParams, node: &Node) -> TrunkPieces {
    TrunkPieces {
        cone: trunk.termination == TrunkTermination::PointedTip && node.progress >= 1.0,
        top_cap: match trunk.termination {
            TrunkTermination::FlatCap => true,
            TrunkTermination::PointedTip | TrunkTermination::LeaderBranch => node.progress < 1.0,
        },
    }
}

/// Mesh for the (aged) trunk `node`.
///
/// Ring `k` evaluates the full-height profile at `t = k / (rings - 1) *
/// node.progress`, so radius, wobble and twist match the branch origins
/// computed on the full trunk; radii are scaled by `node.radius_progress`.
/// Returns an empty mesh when `node.progress <= 0`.
///
/// `tile` is the bark scan's size in metres ([`BarkScan::tile_size`](crate::params::BarkScan::tile_size), `Vec2::ONE` without a
/// scan). The texture coordinates are anchored to the *mature* trunk: ring `k` is at
/// `v = k / (rings - 1) * trunk.height / tile.y` whatever the age, and `u` runs
/// `round(2π · base radius / tile.x)` tiles around, so the bark of a growing trunk never slides
/// and the CPU's aged mesh agrees with the mature mesh GPU growth shrinks.
pub fn trunk_mesh(trunk: &TrunkParams, node: &Node, seed: i32, tile: Vec2) -> MeshData {
    trunk_mesh_with(trunk, node, seed, trunk_pieces(trunk, node), tile)
}

/// [`trunk_mesh`] with the optional `pieces` given. Vertex order: the rings
/// (`segments + 1` vertices each, bottom to top), the tip cone's apex ring if
/// any, the bottom cap (centre, then `segments + 1` rim vertices), the top cap
/// likewise if any.
pub(crate) fn trunk_mesh_with(
    trunk: &TrunkParams,
    node: &Node,
    seed: i32,
    pieces: TrunkPieces,
    tile: Vec2,
) -> MeshData {
    let mut mesh = MeshData::default();
    if node.progress <= 0.0 {
        return mesh;
    }

    let segments = trunk_sides(trunk);
    let plan = RingPlan::new(trunk);
    let rings = plan.count();
    let profile = Profile::new(trunk, seed);
    let rp = node.radius_progress;
    let u_tiles = u_tiles_around(trunk_radius_at(trunk, 0.0), tile.x);
    // A cap lays its disc out at the bark's real size: its mature radius in tiles.
    let cap_uv = |mature_radius: f32| Vec2::new(mature_radius / tile.x, mature_radius / tile.y);

    let mut prev_ring = None;
    for k in 0..rings {
        // The ring's place in the mature trunk, which fixes its texture coordinate.
        let along = plan.fraction(k);
        let t = along * node.progress;
        let radius = trunk_radius_at(trunk, t);
        let root_blend = profile.root_blend_at(t * trunk.height);
        let twist = (t * trunk.twist).to_radians();
        let uv = RingUv { v: along * trunk.height / tile.y, u_tiles };
        let ring = emit_ring(&mut mesh, profile.center_at(t), TRUNK_BASIS, segments, twist, uv, |_, angle| {
            (radius + profile.bulge(angle - twist, root_blend)) * rp
        });
        if let Some(prev) = prev_ring {
            connect_rings(&mut mesh, prev, ring, segments);
        }
        prev_ring = Some(ring);
    }

    // A mature pointed trunk closes in a cone above its top ring.
    if pieces.cone
        && let Some(top_ring) = prev_ring
    {
        let lift = trunk_cone_lift(trunk, node);
        let apex = profile.center_at(1.0) + Vec3::Y * lift;
        let twist = trunk.twist.to_radians();
        let uv = RingUv { v: (trunk.height + mature_size(lift, rp)) / tile.y, u_tiles };
        let tip = emit_ring(&mut mesh, apex, TRUNK_BASIS, segments, twist, uv, |_, _| 0.0);
        connect_rings(&mut mesh, top_ring, tip, segments);
    }

    // Bottom cap matches ring 0 (full root bulge).
    let bottom_blend = profile.root_blend_at(0.0);
    emit_cap(&mut mesh, Vec3::ZERO, TRUNK_BASIS, segments, 0.0, Vec3::NEG_Y, cap_uv(profile.base_radius), |_, angle| {
        (profile.base_radius + profile.bulge(angle, bottom_blend)) * rp
    });

    // Top cap: flat-capped trunks always; the others only while still growing
    // (once mature, the pointed tip or the leader branch closes the top).
    if pieces.top_cap {
        let t_top = node.progress;
        let radius = trunk_radius_at(trunk, t_top);
        let root_blend = profile.root_blend_at(t_top * trunk.height);
        let twist = (t_top * trunk.twist).to_radians();
        emit_cap(&mut mesh, profile.center_at(t_top), TRUNK_BASIS, segments, twist, Vec3::Y, cap_uv(radius), |_, angle| {
            (radius + profile.bulge(angle - twist, root_blend)) * rp
        });
    }

    mesh
}

/// Vertices round each ring of the trunk mesh (the seam vertex apart): `radial_segments`, at least 3, and for
/// a trunk with root ridges a whole number of [`ROOT_LOBE_SAMPLES`] or more per ridge, so that every ridge is
/// the same shape and is drawn rather than aliased.
pub(crate) fn trunk_sides(trunk: &TrunkParams) -> u32 {
    let sides = trunk.radial_segments.max(3);
    if !trunk.has_root_flares() {
        return sides;
    }
    let count = trunk.root_flare_count;
    count.saturating_mul(sides.div_ceil(count).max(ROOT_LOBE_SAMPLES))
}

/// Rings in the trunk mesh, bottom to top.
pub(crate) fn trunk_ring_count(trunk: &TrunkParams) -> u32 {
    RingPlan::new(trunk).count()
}

/// Where a trunk's rings are along its mature height, which does not depend on the tree's age: ring `k` of
/// an aged trunk is at `fraction(k)` of the height it has grown to. `height_segments` evenly spaced
/// segments make `height_segments + 1` rings; a trunk with root ridges spends `ROOT_RINGS_MIN` to
/// `ROOT_RINGS_MAX` segments on the flare, packed toward the ground, and keeps the evenly spaced rings above it.
#[derive(Clone, Copy, Debug)]
struct RingPlan {
    /// The evenly spaced segments of the whole trunk.
    segments: u32,
    /// Segments of the flare (0: the trunk has no root ridges).
    flare_segments: u32,
    /// The flare's top, as a fraction of the trunk's height.
    flare_top: f32,
    /// Index of the first evenly spaced ring above the flare.
    first_even: u32,
}

impl RingPlan {
    fn new(trunk: &TrunkParams) -> Self {
        let segments = trunk.height_segments.max(1);
        if !trunk.has_root_flares() {
            return Self { segments, flare_segments: 0, flare_top: 0.0, first_even: 0 };
        }
        let flare_segments = segments.clamp(ROOT_RINGS_MIN, ROOT_RINGS_MAX);
        let flare_top = trunk.root_flare_height.min(1.0);
        let first_even = (flare_top * segments as f32 + FLARE_RING_GAP).ceil() as u32;
        // A flare that reaches the top ring takes the whole trunk, whatever the spacing.
        let flare_top = if first_even > segments { 1.0 } else { flare_top };
        Self { segments, flare_segments, flare_top, first_even }
    }

    /// Rings in all.
    fn count(self) -> u32 {
        if self.flare_segments == 0 {
            return self.segments + 1;
        }
        let even = (self.segments + 1).saturating_sub(self.first_even);
        self.flare_segments + 1 + even
    }

    /// Ring `k`'s height as a fraction of the mature trunk's, 0 at the ground and 1 at the top ring exactly.
    fn fraction(self, k: u32) -> f32 {
        if self.flare_segments == 0 {
            return k as f32 / self.segments as f32;
        }
        if k <= self.flare_segments {
            let j = k as f32 / self.flare_segments as f32;
            return self.flare_top * j.powf(ROOT_RING_SPACING);
        }
        (self.first_even + k - self.flare_segments - 1) as f32 / self.segments as f32
    }
}

/// Height of a mature pointed trunk's tip cone above its top ring.
pub(crate) fn trunk_cone_lift(trunk: &TrunkParams, node: &Node) -> f32 {
    trunk_radius_at(trunk, 1.0) * node.radius_progress * POINTED_TIP_ASPECT
}

/// The root-ridge bulge of the trunk around the ring at `angle`, 0 to 1,
/// before it is scaled by the ring's blend, the spread and the radius.
pub(crate) fn root_bulge_unit(trunk: &TrunkParams, angle: f32) -> f32 {
    ((angle * trunk.root_flare_count as f32).cos() * 0.5 + 0.5).powi(2)
}

/// One ring of the (aged) trunk, as the shader needs it: the vertex at base
/// angle `a` sits at `center + radial * (radius + root_bulge_unit(a) * bulge)`,
/// where `radial` is the direction at angle `a + twist` around the trunk axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TrunkRing {
    /// Centre of the ring.
    pub center: Vec3,
    /// Taper radius, scaled by the trunk's `radius_progress`.
    pub radius: f32,
    /// Peak root-ridge bulge, scaled by the trunk's `radius_progress`.
    pub bulge: f32,
    /// Rotation of the ring's vertices about the trunk axis, in radians:
    /// `trunk.twist * t` for the ring at height fraction `t`, so it changes
    /// with the trunk's growth.
    pub twist: f32,
}

/// Fill `out` with the rings of the (aged) trunk `node`, bottom to top: the
/// same centres and radii [`trunk_mesh`] puts its rings at.
pub(crate) fn trunk_rings(trunk: &TrunkParams, node: &Node, seed: i32, out: &mut Vec<TrunkRing>) {
    out.clear();
    let plan = RingPlan::new(trunk);
    let profile = Profile::new(trunk, seed);
    let rp = node.radius_progress;
    for k in 0..plan.count() {
        let t = plan.fraction(k) * node.progress;
        let root_blend = profile.root_blend_at(t * trunk.height);
        out.push(TrunkRing {
            center: profile.center_at(t),
            radius: trunk_radius_at(trunk, t) * rp,
            bulge: profile.bulge_peak(root_blend) * rp,
            twist: (t * trunk.twist).to_radians(),
        });
    }
}

/// The closed-form pieces of the trunk's profile.
struct Profile<'a> {
    trunk: &'a TrunkParams,
    seed: i32,
    base_radius: f32,
    root_height: f32,
}

impl<'a> Profile<'a> {
    fn new(trunk: &'a TrunkParams, seed: i32) -> Self {
        Self {
            trunk,
            seed,
            base_radius: trunk.radius * trunk.flare,
            root_height: trunk.root_flare_height * trunk.height,
        }
    }

    /// Peak bulge at blend strength `root_blend`.
    fn bulge_peak(&self, root_blend: f32) -> f32 {
        if root_blend <= 0.0 {
            return 0.0;
        }
        self.trunk.root_flare_spread * self.base_radius * root_blend
    }

    /// Radial bulge from root ridges at `angle`, at blend strength `root_blend`.
    fn bulge(&self, angle: f32, root_blend: f32) -> f32 {
        if root_blend <= 0.0 {
            return 0.0;
        }
        root_bulge_unit(self.trunk, angle) * self.trunk.root_flare_spread * self.base_radius * root_blend
    }

    fn root_blend_at(&self, y: f32) -> f32 {
        if self.trunk.has_root_flares() && y < self.root_height {
            (1.0 - y / self.root_height).powi(ROOT_PROFILE_EXPONENT)
        } else {
            0.0
        }
    }

    fn center_at(&self, t: f32) -> Vec3 {
        let (wx, wz) = trunk_wobble(self.trunk, self.seed, t);
        Vec3::new(wx, t * self.trunk.height, wz)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::rings::tests::{assert_faces_outward, assert_indices_valid};
    use crate::params::TreeParams;
    use crate::presets::TreePreset;
    use crate::skeleton::generate_skeleton;

    #[test]
    fn all_triangles_face_outward() {
        for preset in TreePreset::ALL {
            let params = preset.params();
            let skeleton = generate_skeleton(&params);
            let mesh = trunk_mesh(&params.trunk, &skeleton.nodes[0], params.seed, Vec2::ONE);
            assert!(!mesh.is_empty());
            assert_indices_valid(&mesh, preset.name());
            assert_faces_outward(&mesh, preset.name());
        }
    }

    #[test]
    fn growing_trunk_is_capped_and_outward() {
        let params = TreePreset::Pine.params(); // PointedTip
        let skeleton = generate_skeleton(&params);
        let aged = skeleton.aged(1.0, &params.growth);
        let node = &aged.nodes[0];
        assert!(node.progress > 0.0 && node.progress < 1.0);
        let mesh = trunk_mesh(&params.trunk, node, params.seed, Vec2::ONE);
        assert_indices_valid(&mesh, "growing pine");
        assert_faces_outward(&mesh, "growing pine");
        let top = mesh.positions.iter().map(|p| p.y).fold(0.0, f32::max);
        assert!((top - params.trunk.height * node.progress).abs() < 1e-4);
    }

    #[test]
    fn trunk_progress_zero_is_empty() {
        let params = TreePreset::Oak.params();
        let skeleton = generate_skeleton(&params);
        let aged = skeleton.aged(0.0, &params.growth);
        let mesh = trunk_mesh(&params.trunk, &aged.nodes[0], params.seed, Vec2::ONE);
        assert!(mesh.is_empty());
        assert!(mesh.positions.is_empty());
    }

    #[test]
    fn indices_in_range() {
        let params = TreePreset::Baobab.params(); // root flares
        let skeleton = generate_skeleton(&params);
        let mesh = trunk_mesh(&params.trunk, &skeleton.nodes[0], params.seed, Vec2::ONE);
        assert_indices_valid(&mesh, "baobab");
        let max = *mesh.indices.iter().max().unwrap() as usize;
        assert!(max < mesh.positions.len());
    }

    /// The presets that have root ridges to draw.
    fn flared_presets() -> Vec<TreePreset> {
        TreePreset::ALL.into_iter().filter(|p| p.params().trunk.has_root_flares()).collect()
    }

    #[test]
    fn a_flared_trunk_has_whole_ridges_of_at_least_eight_sides() {
        let presets = flared_presets();
        assert!(presets.len() >= 10, "the presets with ridges: {}", presets.len());
        for preset in presets {
            let params = preset.params();
            let trunk = &params.trunk;
            let sides = trunk_sides(trunk);
            assert_eq!(sides % trunk.root_flare_count, 0, "{}: {sides} sides for {} ridges", preset.name(), trunk.root_flare_count);
            assert!(sides / trunk.root_flare_count >= 8, "{}: {sides} sides for {} ridges", preset.name(), trunk.root_flare_count);
            assert!(sides >= trunk.radial_segments, "{}: the author's sides are the floor", preset.name());
            let skeleton = generate_skeleton(&params);
            let mesh = trunk_mesh(trunk, &skeleton.nodes[0], params.seed, Vec2::ONE);
            let pieces = trunk_pieces(trunk, &skeleton.nodes[0]);
            let ring = sides as usize + 1;
            let expected = trunk_ring_count(trunk) as usize * ring + (1 + ring) + if pieces.top_cap { 1 + ring } else { 0 } + if pieces.cone { ring } else { 0 };
            assert_eq!(mesh.positions.len(), expected, "{}: rings of sides + 1 vertices, then the caps", preset.name());
        }
    }

    #[test]
    fn a_trunk_without_ridges_keeps_the_sides_and_rings_it_was_given() {
        let mut params = TreePreset::Baobab.params();
        params.trunk.root_flare_count = 0;
        params.trunk.radial_segments = 7;
        params.trunk.height_segments = 5;
        assert_eq!(trunk_sides(&params.trunk), 7);
        assert_eq!(trunk_ring_count(&params.trunk), 6);
        let plan = RingPlan::new(&params.trunk);
        for k in 0..6 {
            assert_eq!(plan.fraction(k), k as f32 / 5.0);
        }
    }

    /// The outline of ring 0 of the baobab's trunk, between its vertices, against the ridge's profile
    /// evaluated at points the mesh did not sample: the straight edges stay within 8% of a ridge's height.
    #[test]
    fn the_outline_of_a_ridge_follows_the_profile_between_the_vertices() {
        let params = TreePreset::Baobab.params();
        let trunk = &params.trunk;
        let skeleton = generate_skeleton(&params);
        let mesh = trunk_mesh(trunk, &skeleton.nodes[0], params.seed, Vec2::ONE);
        let sides = trunk_sides(trunk) as usize;
        let base = trunk.radius * trunk.flare;
        let peak = trunk.root_flare_spread * base;
        // Plan view: x to the right, the trunk's forward is -z.
        let at = |i: usize| Vec2::new(mesh.positions[i].x, -mesh.positions[i].z);
        let analytic = |angle: f32| base + peak * ((angle * trunk.root_flare_count as f32).cos() * 0.5 + 0.5).powi(2);
        let mut worst = 0.0_f32;
        for i in 0..sides {
            let (a0, a1) = (i as f32 / sides as f32 * std::f32::consts::TAU, (i + 1) as f32 / sides as f32 * std::f32::consts::TAU);
            let (p0, p1) = (at(i), at(i + 1));
            for step in 1..16 {
                let angle = a0 + (a1 - a0) * step as f32 / 16.0;
                // The edge's point on the ray at `angle`: solve p0 + s (p1 - p0) = r (cos, sin).
                let ray = Vec2::new(angle.cos(), angle.sin());
                let edge = p1 - p0;
                let s = (-p0.perp_dot(ray)) / edge.perp_dot(ray);
                let r = (p0 + edge * s).dot(ray);
                worst = worst.max((r - analytic(angle)).abs() / peak);
            }
        }
        assert!(worst <= 0.08, "the outline misses the ridge by {:.1}% of its height", worst * 100.0);
    }

    /// The crest of one of the baobab's ridges, ground to the top of the flare: how far it stands out of the
    /// trunk at each ring, and the ring's height.
    #[test]
    fn a_ridge_runs_out_low_and_long() {
        let mut params = TreePreset::Baobab.params();
        params.trunk.randomness = 0.0; // the rings' centres are on the axis
        let trunk = &params.trunk;
        let skeleton = generate_skeleton(&params);
        let mesh = trunk_mesh(trunk, &skeleton.nodes[0], params.seed, Vec2::ONE);
        let ring_len = trunk_sides(trunk) as usize + 1;
        let flare_height = trunk.root_flare_height * trunk.height;
        let mut crest = Vec::new();
        for k in 0..trunk_ring_count(trunk) as usize {
            let ring = &mesh.positions[k * ring_len..(k + 1) * ring_len];
            if ring[0].y > flare_height + 1.0e-4 {
                break;
            }
            // Vertex 0 is on a ridge's crest; the trunk's own surface is the ring's nearest vertex to the axis.
            let radius = |p: &Vec3| Vec2::new(p.x, p.z).length();
            let surface = ring.iter().map(radius).fold(f32::MAX, f32::min);
            crest.push((ring[0].y, radius(&ring[0]) - surface));
        }
        assert!(crest.len() >= 5, "the flare has {} rings", crest.len());
        let peak = trunk.root_flare_spread * trunk.radius * trunk.flare;
        assert!((crest[0].1 - peak).abs() < 1.0e-3, "the crest stands {} out at the ground, not {peak}", crest[0].1);
        assert!(crest.last().unwrap().1 < 1.0e-3, "and runs out into the trunk at the top of the flare");
        let slopes: Vec<f32> = crest.windows(2).map(|w| (w[1].0 - w[0].0) / (w[0].1 - w[1].1)).collect();
        assert!(slopes[0] <= 25.0_f32.to_radians().tan(), "the ridge leaves the ground at {:.1} degrees", slopes[0].atan().to_degrees());
        assert!(slopes.windows(2).all(|s| s[1] > s[0]), "a ridge steepens toward the trunk: {slopes:?}");
    }

    /// The rings are in order whatever the numbers a caller gives: ground first, top last, none twice, and
    /// the table of the aged trunk has as many as the mesh.
    #[test]
    fn the_rings_of_any_flare_run_from_the_ground_to_the_top_in_order() {
        for height_segments in [1, 2, 3, 4, 6, 12, 64] {
            for flare_height in [0.001, 0.02, 0.15, 0.2, 0.5, 0.9, 0.99, 1.0] {
                let mut trunk = TreePreset::Oak.params().trunk;
                trunk.height_segments = height_segments;
                trunk.root_flare_height = flare_height;
                let plan = RingPlan::new(&trunk);
                let rings = trunk_ring_count(&trunk);
                assert_eq!(plan.fraction(0), 0.0);
                assert_eq!(plan.fraction(rings - 1), 1.0, "{height_segments} segments, flare {flare_height}");
                for k in 1..rings {
                    let (below, above) = (plan.fraction(k - 1), plan.fraction(k));
                    assert!(above > below, "{height_segments} segments, flare {flare_height}: ring {k} at {above} is not above {below}");
                }
                let params = TreeParams { trunk: trunk.clone(), ..TreePreset::Oak.params() };
                let node = &generate_skeleton(&params).nodes[0];
                let mut table = Vec::new();
                trunk_rings(&trunk, node, params.seed, &mut table);
                assert_eq!(table.len(), rings as usize);
            }
        }
    }

    #[test]
    fn flat_and_pointed_trunks_are_closed() {
        // Without a leader on top, nothing else covers the trunk: its mesh
        // must have no open edge (seen from above it would be a hole).
        for termination in [TrunkTermination::FlatCap, TrunkTermination::PointedTip] {
            for taper in [0.3, 0.05] {
                let mut params = TreePreset::Oak.params();
                params.trunk.termination = termination;
                params.trunk.taper = taper;
                let skeleton = generate_skeleton(&params);
                let mesh = trunk_mesh(&params.trunk, &skeleton.nodes[0], params.seed, Vec2::ONE);
                let key = |i: u32| (mesh.positions[i as usize] * 1.0e4).round().as_ivec3().to_array();
                let mut uses = std::collections::HashMap::new();
                for &[a, b, c] in mesh.indices.as_chunks::<3>().0 {
                    for (u, v) in [(a, b), (b, c), (c, a)] {
                        let (ku, kv) = (key(u), key(v));
                        if ku != kv {
                            *uses.entry((ku.min(kv), ku.max(kv))).or_insert(0) += 1;
                        }
                    }
                }
                let open = uses.values().filter(|&&n| n == 1).count();
                assert_eq!(open, 0, "{termination:?} taper {taper}: {open} open edges");
                assert_faces_outward(&mesh, "closed trunk");
            }
        }
    }
}
