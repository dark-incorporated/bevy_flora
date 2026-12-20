//! Continuous age model.
//!
//! Every skeleton node gets a `birth` age and a growth `duration` derived from
//! topology ([`assign_birth_times`]); [`Skeleton::aged`] then produces the
//! skeleton as it looks at any age. Progress is linear on purpose: a child's
//! birth coincides exactly with its parent reaching `attach_t`, and a primary
//! at height `y` is born exactly when the trunk reaches `y`, unless the tree's
//! [`GrowthParams::crown_lead`] gives the crown a head start on the trunk, or
//! its [`GrowthParams::twig_lead`] gives a branch's twigs and the halves of its fork one on the branch.

use bevy::math::Vec3;
use bevy::reflect::Reflect;

use crate::skeleton::{Node, NodeKind, Skeleton, trunk_radius_at, trunk_wobble};

/// The head start the crown has on a growing trunk unless a species says otherwise (`docs/research/crown-lead.md`): a
/// sapling of any species has its first branches at the top of its stem, from about the second or third year's
/// trunk, and not a bare pole until the stem has reached the height the crown stands at.
pub const DEFAULT_CROWN_LEAD: f32 = 0.6;

/// The head start a branch's twigs have on the growing branch unless a species says otherwise: none, a twig is
/// born when its parent has grown to the place it stands at (`docs/research/twig-lead.md`).
pub const DEFAULT_TWIG_LEAD: f32 = 0.0;

/// The share of a branch's growth after which its leaves appear unless a species says otherwise: none. A leaf is born
/// with its branch and grows with it, as on a young shoot (`docs/research/leaf-on-a-young-shoot.md`; SpeedTree's
/// "Parent's start and end" leaf timing).
pub const DEFAULT_LEAF_THRESHOLD: f32 = 0.0;

/// Timing of growth, in age units ("years").
#[derive(Clone, Debug, PartialEq, Reflect)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(default, deny_unknown_fields))]
pub struct GrowthParams {
    /// Age at which trunk-attached growth reaches the parametric target. It is not the age a
    /// tree stops changing (the last wood to thicken lags it): that is
    /// [`TreeParams::mature_at`](crate::TreeParams::mature_at).
    pub maturity_age: f32,
    /// Trunk reaches full height at `maturity_age * trunk_fraction`.
    pub trunk_fraction: f32,
    /// Primary, leader and split nodes grow for `maturity_age * branch_fraction`.
    pub branch_fraction: f32,
    /// Sub-branch duration = parent duration × this.
    pub child_duration_scale: f32,
    /// Radii reach full size after `duration * thickening_lag`.
    pub thickening_lag: f32,
    /// Leaves appear once a node's length progress reaches this; leaf size
    /// scales from nothing at this progress to full at progress 1. At the default, 0
    /// ([`DEFAULT_LEAF_THRESHOLD`]), a branch carries leaves from the moment it is born and they grow
    /// with it, so a young tree is in leaf as soon as it has a crown; 0.5 makes a branch wait until
    /// it is half grown, 1 until it is grown (`docs/research/leaf-on-a-young-shoot.md`).
    pub leaf_threshold: f32,
    /// How early the crown forms on a growing trunk, 0 to 1 ([`DEFAULT_CROWN_LEAD`] unless set). A
    /// branch the trunk carries stands at a fraction `u` of the full trunk ([`Node::attach_t`]). At 0
    /// it is born when the trunk has grown to `u` and stays there: a bare stem until the stem is as
    /// tall as the crown's foot. At `lead` it is born when the trunk has grown to `u * (1 - lead)`,
    /// sits at the trunk's tip while the trunk grows, and stays at `u` once the tip has passed it: a
    /// young tree has its crown at the top of its stem, and the stem clears under it as it grows. At
    /// 1 a crown is there from the first moment. A mature tree is the same at every value, and a tree
    /// matures sooner the more lead it has ([`Skeleton::mature_at`]).
    pub crown_lead: f32,
    /// How early a branch's twigs and forks form on the growing branch, 0 to 1 ([`DEFAULT_TWIG_LEAD`] unless
    /// set): the [`crown_lead`](Self::crown_lead) of a branch, for the sub-branches ([`NodeKind::Sub`]) it
    /// carries and for the two halves it divides into when it forks ([`NodeKind::Split`], `SplitParams`).
    /// A twig stands at a fraction `u` of its parent ([`Node::attach_t`]). At 0 it is born when the parent has
    /// grown to `u` and stays there: a young branch is bare wood until it is as long as the twig's foot. At
    /// `lead` it is born when the parent has grown to `u * (1 - lead)`, sits at the parent's tip while the
    /// parent grows, and stays at `u` once the tip has passed it: a young branch has its twigs, and with them
    /// the leaves of a species that leafs only its twigs (`FoliagePlacement::TerminalBranches`), at its tip.
    /// The halves of a fork stand at the end of the branch they continue (`u` is 1): at 0 they are born when
    /// that branch is grown, at `lead` when it has grown to `1 - lead` of its length, and the branch carries
    /// them out on its tip as it lengthens, as a dichotomous shoot's apex divides while it grows
    /// (`docs/research/fork-lead.md`), so a young tree whose limbs all fork has its crown, and its leaves, at
    /// the ends of its limbs. A mature tree is the same at every value.
    pub twig_lead: f32,
}

impl Default for GrowthParams {
    fn default() -> Self {
        Self {
            maturity_age: 10.0,
            trunk_fraction: 0.4,
            branch_fraction: 0.35,
            child_duration_scale: 0.8,
            thickening_lag: 2.0,
            leaf_threshold: DEFAULT_LEAF_THRESHOLD,
            crown_lead: DEFAULT_CROWN_LEAD,
            twig_lead: DEFAULT_TWIG_LEAD,
        }
    }
}

/// Fill `birth`/`duration` for every node (parents first).
pub fn assign_birth_times(skeleton: &mut Skeleton, growth: &GrowthParams) {
    let branch_duration = growth.maturity_age * growth.branch_fraction;
    for i in 0..skeleton.nodes.len() {
        let Some(parent_idx) = skeleton.nodes[i].parent else {
            let trunk = &mut skeleton.nodes[i];
            trunk.birth = 0.0;
            trunk.duration = growth.maturity_age * growth.trunk_fraction;
            continue;
        };
        let parent = &skeleton.nodes[parent_idx as usize];
        let (birth, duration) = match skeleton.nodes[i].kind {
            NodeKind::Trunk => unreachable!("trunk has no parent"),
            NodeKind::Primary | NodeKind::Leader => (
                parent.duration * skeleton.nodes[i].attach_t * (1.0 - growth.crown_lead),
                branch_duration,
            ),
            // A fork stands at the end of its branch (`attach_t` 1), so the same lead as a twig's gives it the tip.
            NodeKind::Split => (parent.birth + parent.duration * (1.0 - growth.twig_lead), branch_duration),
            NodeKind::Sub => (
                parent.birth + parent.duration * skeleton.nodes[i].attach_t * (1.0 - growth.twig_lead),
                parent.duration * growth.child_duration_scale,
            ),
            NodeKind::Strand => (
                parent.birth + parent.duration * skeleton.nodes[i].attach_t,
                parent.duration * growth.child_duration_scale,
            ),
        };
        let node = &mut skeleton.nodes[i];
        node.birth = birth;
        node.duration = duration;
    }
}

/// How far a node born at `birth` and growing for `duration` has grown at `age`, 0 to 1.
pub(crate) fn fraction(age: f32, birth: f32, duration: f32) -> f32 {
    if duration <= 0.0 {
        if age >= birth { 1.0 } else { 0.0 }
    } else {
        ((age - birth) / duration).clamp(0.0, 1.0)
    }
}

impl Skeleton {
    /// The skeleton at `age`.
    ///
    /// Nodes not yet born (`age <= birth`) are dropped with their descendants.
    /// Surviving nodes get `progress = clamp((age - birth) / duration)`,
    /// `length *= progress`, `radius_progress = clamp((age - birth) /
    /// (duration * thickening_lag))`, radii scaled by `radius_progress`, and
    /// trunk-attached starts pulled toward the trunk axis by the trunk's
    /// `radius_progress`. Nodes on a branch sit on the aged parent's (bent)
    /// axis at their attachment distance, or at its tip while the branch is shorter than that and
    /// the tree has a [`GrowthParams::twig_lead`]. A branch the trunk carries stands on the trunk's axis at
    /// `attach_t` of the full trunk, or, while the trunk is shorter than that and the tree has a
    /// [`GrowthParams::crown_lead`], at the trunk's tip. Indices are remapped; `child_count`
    /// keeps the full-grown count, so terminal-branch leaves never move.
    /// The trunk is always kept (with `progress = 0` at `age <= 0`);
    /// `age = f32::INFINITY` returns a copy with every progress at 1; an age of `NaN` is 0.
    pub fn aged(&self, age: f32, growth: &GrowthParams) -> Skeleton {
        let age = if age.is_nan() { 0.0 } else { age };
        let mut nodes: Vec<Node> = Vec::with_capacity(self.nodes.len());
        // Old index -> new index for kept nodes.
        let mut remap: Vec<Option<u32>> = vec![None; self.nodes.len()];
        // Start displacement of each kept node, by new index.
        let mut shift: Vec<bevy::math::Vec3> = Vec::with_capacity(self.nodes.len());

        for (i, node) in self.nodes.iter().enumerate() {
            let parent_new = match node.parent {
                None => None,
                Some(p) => match remap[p as usize] {
                    Some(new_p) if age > node.birth => Some(new_p),
                    _ => continue,
                },
            };

            let progress = fraction(age, node.birth, node.duration);
            let radius_progress = fraction(age, node.birth, node.duration * growth.thickening_lag);

            // `anchor` stays on the parent's axis: for trunk-attached nodes the
            // trunk axis point (only `start` moves in as the trunk is thinner),
            // for nodes on a branch the attachment point itself.
            let (start, anchor) = match parent_new {
                None => (node.start, node.anchor),
                Some(p) => {
                    let parent = &nodes[p as usize];
                    if parent.kind == NodeKind::Trunk && growth.crown_lead > 0.0 && parent.progress < node.attach_t {
                        // Born before the trunk has reached its place: at the tip, on the axis, with
                        // the tip's trunk radius under it (the same wobble and taper as the rings).
                        let t = parent.progress;
                        let (wobble_x, wobble_z) = trunk_wobble(&self.trunk, self.seed, t);
                        let anchor = Vec3::new(wobble_x, t * self.trunk.height, wobble_z);
                        let grown_radius = trunk_radius_at(&self.trunk, node.attach_t);
                        let here = if grown_radius > 0.0 { trunk_radius_at(&self.trunk, t) / grown_radius } else { 1.0 };
                        let radial = (node.start - node.anchor) * here * parent.radius_progress;
                        (anchor + radial, anchor)
                    } else if parent.kind == NodeKind::Trunk {
                        let anchor = node.anchor + shift[p as usize];
                        let radial = (node.start - node.anchor) * parent.radius_progress;
                        (anchor + radial, anchor)
                    } else {
                        // Same distance along the parent as in the full skeleton. `point_at` stops at the
                        // parent's tip, which is where a twig with a head start sits until the parent has
                        // grown to the place it stands at.
                        let along = if parent.progress > 0.0 {
                            node.attach_t / parent.progress
                        } else {
                            0.0
                        };
                        let start = parent.point_at(along);
                        (start, start)
                    }
                }
            };

            remap[i] = Some(nodes.len() as u32);
            shift.push(start - node.start);
            nodes.push(Node {
                parent: parent_new,
                anchor,
                start,
                length: node.length * progress,
                base_radius: node.base_radius * radius_progress,
                tip_radius: node.tip_radius * radius_progress,
                progress,
                radius_progress,
                ..node.clone()
            });
        }

        Skeleton { nodes, trunk: self.trunk.clone(), seed: self.seed }
    }

    /// Age after which [`Skeleton::aged`] no longer changes anything.
    pub fn mature_at(&self, growth: &GrowthParams) -> f32 {
        self.nodes
            .iter()
            .map(|n| n.birth + n.duration * growth.thickening_lag.max(1.0))
            .fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::TreePreset;
    use crate::skeleton::generate_skeleton;

    #[test]
    fn age_zero_has_only_trunk() {
        let params = TreePreset::Oak.params();
        let full = generate_skeleton(&params);
        let aged = full.aged(0.0, &params.growth);
        assert_eq!(aged.nodes.len(), 1);
        assert_eq!(aged.nodes[0].kind, NodeKind::Trunk);
        assert_eq!(aged.nodes[0].progress, 0.0);
        assert_eq!(aged.nodes[0].length, 0.0);
    }

    #[test]
    fn mature_equals_unaged() {
        let params = TreePreset::Oak.params();
        let full = generate_skeleton(&params);
        let aged = full.aged(f32::INFINITY, &params.growth);
        assert_eq!(aged.nodes.len(), full.nodes.len());
        for (a, b) in aged.nodes.iter().zip(&full.nodes) {
            assert_eq!(a.length, b.length);
            assert_eq!(a.start, b.start);
            assert_eq!(a.base_radius, b.base_radius);
            assert_eq!(a.progress, 1.0);
            assert_eq!(a.child_count, b.child_count);
        }
    }

    #[test]
    fn child_born_when_parent_reaches_attach() {
        let params = TreePreset::Oak.params();
        let full = generate_skeleton(&params);
        let (child_idx, child) = full
            .nodes
            .iter()
            .enumerate()
            .find(|(_, n)| n.kind == NodeKind::Sub)
            .expect("oak has sub-branches");
        let parent_idx = child.parent.unwrap() as usize;
        let parent_full_length = full.nodes[parent_idx].length;

        let age = child.birth + 1e-3;
        let aged = full.aged(age, &params.growth);
        // The child exists, and its parent's length is at attach_t of its full length.
        let aged_child = aged
            .nodes
            .iter()
            .find(|n| n.kind == NodeKind::Sub && n.birth == child.birth && n.attach_t == child.attach_t)
            .unwrap_or_else(|| panic!("child {child_idx} should exist at age {age}"));
        let aged_parent = &aged.nodes[aged_child.parent.unwrap() as usize];
        let expected = parent_full_length * child.attach_t;
        assert!(
            (aged_parent.length - expected).abs() < 1e-3,
            "parent length {} vs expected {expected}",
            aged_parent.length
        );
        // The child starts where the parent currently ends.
        let parent_end = aged_parent.start + aged_parent.direction * aged_parent.length;
        assert!(aged_child.start.distance(parent_end) < 1e-3);
    }

    #[test]
    fn monotone_node_count() {
        let params = TreePreset::Oak.params();
        let full = generate_skeleton(&params);
        let mut last = 0;
        let mut age = 0.0;
        while age <= params.growth.maturity_age {
            let n = full.aged(age, &params.growth).nodes.len();
            assert!(n >= last, "node count dropped from {last} to {n} at age {age}");
            last = n;
            age += 1.0;
        }
    }

    #[test]
    fn primaries_sit_on_thin_trunk() {
        let mut params = TreePreset::Oak.params();
        params.trunk.randomness = 0.0;
        let full = generate_skeleton(&params);
        let g = &params.growth;
        let trunk_duration = g.maturity_age * g.trunk_fraction;
        let aged = full.aged(trunk_duration, g);
        let trunk = &aged.nodes[0];
        assert!(trunk.radius_progress < 1.0);
        for n in aged.nodes.iter().filter(|n| n.kind == NodeKind::Primary) {
            let t = n.start.y / params.trunk.height;
            let r = crate::skeleton::trunk_radius_at(&params.trunk, t) * trunk.radius_progress;
            let horizontal = (n.start.x * n.start.x + n.start.z * n.start.z).sqrt();
            assert!((horizontal - r).abs() < 1e-4, "{horizontal} vs {r}");
        }
    }

    #[test]
    fn trunk_attached_anchors_stay_on_the_trunk_axis() {
        let params = TreePreset::Oak.params(); // wobbling trunk
        let full = generate_skeleton(&params);
        for age in [2.0, 4.0, 6.0, f32::INFINITY] {
            let aged = full.aged(age, &params.growth);
            for n in aged.nodes.iter().filter(|n| n.kind == NodeKind::Primary) {
                let t = n.anchor.y / params.trunk.height;
                let (wx, wz) = crate::skeleton::trunk_wobble(&params.trunk, params.seed, t);
                let off_axis = (n.anchor.x - wx).hypot(n.anchor.z - wz);
                assert!(off_axis < 1e-4, "age {age}: primary {} anchor {off_axis} m off the trunk axis", n.id);
            }
        }
    }

    #[test]
    fn a_strand_is_born_when_its_branch_reaches_the_point_it_hangs_from() {
        let params = TreePreset::Willow.params();
        let full = generate_skeleton(&params);
        let strands = |s: &Skeleton| s.nodes.iter().filter(|n| n.kind == NodeKind::Strand).count();
        let mut last = 0;
        for age in [1.0, 2.0, 3.0, 4.0, 6.0, f32::INFINITY] {
            let aged = full.aged(age, &params.growth);
            for n in aged.nodes.iter().filter(|n| n.kind == NodeKind::Strand) {
                let parent = &aged.nodes[n.parent.unwrap() as usize];
                assert!(parent.progress + 1e-4 >= n.attach_t, "age {age}: a strand hangs from {} of a branch grown to {}", n.attach_t, parent.progress);
                let along = if parent.progress > 0.0 { n.attach_t / parent.progress } else { 0.0 };
                assert!(n.start.distance(parent.point_at(along)) < 1e-3, "age {age}: a strand starts off its branch");
            }
            let now = strands(&aged);
            assert!(now >= last, "age {age}: strands dropped from {last} to {now}");
            last = now;
        }
        assert_eq!(last, strands(&full));
        assert!(strands(&full.aged(2.0, &params.growth)) < last, "every strand is there at age 2");
    }

    /// The preset `preset` with `lead` for its `crown_lead`.
    fn led(preset: TreePreset, lead: f32) -> crate::params::TreeParams {
        let mut params = preset.params();
        params.growth.crown_lead = lead;
        params
    }

    /// The nodes the trunk carries: its primaries and its leader.
    fn carried(skeleton: &Skeleton) -> impl Iterator<Item = &Node> {
        skeleton.nodes.iter().filter(|n| matches!(n.kind, NodeKind::Primary | NodeKind::Leader))
    }

    #[test]
    fn a_crown_lead_brings_births_forward_and_nothing_else_of_the_full_tree() {
        for preset in [TreePreset::Oak, TreePreset::Spruce, TreePreset::Palm, TreePreset::Willow] {
            let plain = generate_skeleton(&led(preset, 0.0));
            let leading = generate_skeleton(&led(preset, 0.6));
            assert_eq!(plain.nodes.len(), leading.nodes.len());
            for (a, b) in plain.nodes.iter().zip(&leading.nodes) {
                assert_eq!((a.start, a.anchor, a.length, a.direction), (b.start, b.anchor, b.length, b.direction), "{preset:?}: the grown tree moved");
                let on_trunk = matches!(a.kind, NodeKind::Primary | NodeKind::Leader);
                if on_trunk {
                    assert!((b.birth - a.birth * 0.4).abs() < 1e-4, "{preset:?}: born at {} not {}", b.birth, a.birth * 0.4);
                } else if a.parent.is_some_and(|p| matches!(plain.nodes[p as usize].kind, NodeKind::Primary | NodeKind::Leader)) {
                    assert!(b.birth <= a.birth, "{preset:?}: a child is born later");
                }
            }
            // A grown tree is the same at every lead.
            let a = plain.aged(f32::INFINITY, &led(preset, 0.0).growth);
            let b = leading.aged(f32::INFINITY, &led(preset, 0.6).growth);
            for (a, b) in a.nodes.iter().zip(&b.nodes) {
                assert_eq!((a.start, a.length), (b.start, b.length), "{preset:?}: the mature tree depends on the lead");
            }
        }
    }

    #[test]
    fn a_carried_branch_rides_the_trunk_axis_below_the_tip_and_sits_on_the_trunk() {
        for preset in [TreePreset::Oak, TreePreset::Spruce, TreePreset::Palm, TreePreset::Willow] {
            for lead in [0.3, 0.7, 1.0] {
                let params = led(preset, lead);
                let full = generate_skeleton(&params);
                let height = params.trunk.height;
                for step in 1..=24 {
                    let age = step as f32 * 0.25;
                    let aged = full.aged(age, &params.growth);
                    let trunk = &aged.nodes[0];
                    let tip = trunk.progress;
                    for n in carried(&aged) {
                        let t = n.anchor.y / height;
                        let (wx, wz) = crate::skeleton::trunk_wobble(&params.trunk, params.seed, t);
                        let off_axis = (n.anchor.x - wx).hypot(n.anchor.z - wz);
                        assert!(off_axis < 1e-4, "{preset:?} lead {lead} age {age}: anchor {off_axis} m off the axis");
                        assert!(t <= tip + 1e-5, "{preset:?} lead {lead} age {age}: a branch at {t} above the tip {tip}");
                        assert!(t <= n.attach_t + 1e-5, "{preset:?} lead {lead} age {age}: a branch above its own height");
                        if tip < n.attach_t {
                            assert!((t - tip).abs() < 1e-5, "{preset:?} lead {lead} age {age}: a branch at {t} is not at the tip {tip}");
                        }
                        // A primary starts on the trunk's surface under it; the leader is its continuation.
                        let radius = if n.kind == NodeKind::Primary { crate::skeleton::trunk_radius_at(&params.trunk, t) * trunk.radius_progress } else { 0.0 };
                        let horizontal = (n.start.x - n.anchor.x).hypot(n.start.z - n.anchor.z);
                        assert!((horizontal - radius).abs() < 1e-4, "{preset:?} lead {lead} age {age}: {horizontal} from the axis, trunk {radius}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_carried_branch_climbs_no_faster_than_the_tip_and_never_drops() {
        let params = led(TreePreset::Oak, 0.8);
        let full = generate_skeleton(&params);
        let rise = |s: &Skeleton| s.nodes[0].progress * params.trunk.height;
        let step = 0.05;
        let mut age = 0.0;
        while age < params.growth.maturity_age {
            let (a, b) = (full.aged(age, &params.growth), full.aged(age + step, &params.growth));
            let tip_climb = rise(&b) - rise(&a);
            for n in carried(&a) {
                let later = b.nodes.iter().find(|m| m.kind == n.kind && m.birth == n.birth && m.attach_t == n.attach_t && m.direction == n.direction).expect("a branch does not vanish");
                let climb = later.anchor.y - n.anchor.y;
                assert!(climb >= -1e-5, "age {age}: a branch sank {climb} m");
                assert!(climb <= tip_climb + 1e-4, "age {age}: a branch climbed {climb} m while the tip climbed {tip_climb}");
            }
            age += step;
        }
    }

    #[test]
    fn a_full_lead_has_the_crown_from_the_first_moment() {
        let params = led(TreePreset::Palm, 1.0);
        let full = generate_skeleton(&params);
        let aged = full.aged(1e-3, &params.growth);
        assert!(carried(&aged).count() > 0, "a palm of lead 1 has no fronds at once");
        let none = led(TreePreset::Palm, 0.0);
        let bare = generate_skeleton(&none).aged(1e-3, &none.growth);
        assert_eq!(carried(&bare).count(), 0, "lead 0 should still have a bare stem");
    }

    /// The preset `preset` with `lead` for its `twig_lead`.
    fn twigged(preset: TreePreset, lead: f32) -> crate::params::TreeParams {
        let mut params = preset.params();
        params.growth.twig_lead = lead;
        params
    }

    #[test]
    fn a_twig_lead_brings_twig_births_forward_and_nothing_else_of_the_full_tree() {
        for preset in [TreePreset::Birch, TreePreset::Redwood, TreePreset::Oak, TreePreset::Willow] {
            let plain = generate_skeleton(&twigged(preset, 0.0));
            let leading = generate_skeleton(&twigged(preset, 0.6));
            assert_eq!(plain.nodes.len(), leading.nodes.len());
            let mut twigs = 0;
            for (a, b) in plain.nodes.iter().zip(&leading.nodes) {
                assert_eq!((a.start, a.anchor, a.length, a.direction, a.duration), (b.start, b.anchor, b.length, b.direction, b.duration), "{preset:?}: the grown tree moved");
                match a.kind {
                    NodeKind::Sub => {
                        twigs += 1;
                        let parent = &leading.nodes[b.parent.expect("a twig has a parent") as usize];
                        let expected = parent.birth + parent.duration * a.attach_t * 0.4;
                        assert!((b.birth - expected).abs() < 1e-4, "{preset:?}: a twig is born at {} not {expected}", b.birth);
                    }
                    NodeKind::Trunk | NodeKind::Primary | NodeKind::Leader => {
                        assert_eq!(a.birth, b.birth, "{preset:?}: a branch of the trunk is born at another age");
                    }
                    _ => {}
                }
            }
            assert!(twigs > 0, "{preset:?} has no twigs to lead");
            // A grown tree is the same at every lead.
            let a = plain.aged(f32::INFINITY, &twigged(preset, 0.0).growth);
            let b = leading.aged(f32::INFINITY, &twigged(preset, 0.6).growth);
            for (a, b) in a.nodes.iter().zip(&b.nodes) {
                assert_eq!((a.start, a.length), (b.start, b.length), "{preset:?}: the mature tree depends on the lead");
            }
        }
    }

    #[test]
    fn a_twig_born_before_its_place_stands_at_its_parents_tip_and_never_beyond_it() {
        for preset in [TreePreset::Birch, TreePreset::Redwood, TreePreset::Cypress, TreePreset::Oak] {
            for lead in [0.0, 0.5, 1.0] {
                let params = twigged(preset, lead);
                let full = generate_skeleton(&params);
                let mut early = 0;
                for step in 1..=48 {
                    let age = step as f32 * 0.25;
                    let aged = full.aged(age, &params.growth);
                    for n in aged.nodes.iter().filter(|n| n.kind == NodeKind::Sub) {
                        let parent = &aged.nodes[n.parent.expect("a twig has a parent") as usize];
                        if parent.progress < n.attach_t - 1e-5 {
                            early += 1;
                            assert!(lead > 0.0, "{preset:?} age {age}: a twig is born before its place with no lead");
                            assert!(n.start.distance(parent.point_at(1.0)) < 1e-3, "{preset:?} lead {lead} age {age}: an early twig is off its parent's tip");
                        } else {
                            assert!(n.start.distance(parent.point_at(n.attach_t / parent.progress)) < 1e-3, "{preset:?} lead {lead} age {age}: a twig is off its place on its parent");
                        }
                    }
                }
                assert_eq!(early > 0, lead > 0.0, "{preset:?} lead {lead}: {early} twigs were born early");
            }
        }
    }

    #[test]
    fn a_twig_lead_brings_the_halves_of_a_fork_forward_and_nothing_else_of_the_full_tree() {
        // D-098 (docs/research/fork-lead.md): a fork's halves were born when the branch they continue was grown, so
        // the twigs on them, the only wood of the baobab and the dragon tree that bears a leaf, were born after it.
        for preset in [TreePreset::Baobab, TreePreset::DragonTree] {
            let plain = generate_skeleton(&twigged(preset, 0.0));
            let leading = generate_skeleton(&twigged(preset, 0.8));
            assert_eq!(plain.nodes.len(), leading.nodes.len());
            let mut forks = 0;
            for (a, b) in plain.nodes.iter().zip(&leading.nodes) {
                assert_eq!((a.start, a.anchor, a.length, a.direction, a.duration), (b.start, b.anchor, b.length, b.direction, b.duration), "{preset:?}: the grown tree moved");
                if a.kind != NodeKind::Split {
                    continue;
                }
                forks += 1;
                let (old, new) = (&plain.nodes[a.parent.expect("a fork has a branch") as usize], &leading.nodes[b.parent.expect("a fork has a branch") as usize]);
                assert_eq!(a.birth, old.birth + old.duration, "{preset:?}: lead 0 is not the old model, a fork born at the end of its branch");
                let expected = new.birth + new.duration * 0.2;
                assert!((b.birth - expected).abs() < 1e-4, "{preset:?}: a fork is born at {} not {expected}", b.birth);
                assert!(b.birth >= new.birth, "{preset:?}: a fork is born before the branch it continues");
            }
            assert!(forks > 0, "{preset:?} has no forks to lead");
        }
    }

    #[test]
    fn a_fork_born_before_its_branch_is_grown_stands_at_its_branchs_tip() {
        for preset in [TreePreset::Baobab, TreePreset::DragonTree] {
            for lead in [0.0, 0.5, 1.0] {
                let params = twigged(preset, lead);
                let full = generate_skeleton(&params);
                let mut early = 0;
                for step in 1..=48 {
                    let age = step as f32 * 0.25;
                    let aged = full.aged(age, &params.growth);
                    for n in aged.nodes.iter().filter(|n| n.kind == NodeKind::Split) {
                        let parent = &aged.nodes[n.parent.expect("a fork has a branch") as usize];
                        if parent.progress < 1.0 - 1e-5 {
                            early += 1;
                            assert!(lead > 0.0, "{preset:?} age {age}: a fork is born before its branch is grown with no lead");
                        }
                        assert!(n.start.distance(parent.point_at(1.0)) < 1e-3, "{preset:?} lead {lead} age {age}: a fork is off its branch's tip");
                    }
                }
                assert_eq!(early > 0, lead > 0.0, "{preset:?} lead {lead}: {early} forks were born early");
            }
        }
    }

    #[test]
    fn a_twig_never_sinks_along_its_parent_as_the_tree_ages() {
        // A twig's place on its parent, in metres from the parent's foot: min(attach_t, progress) * length.
        let params = twigged(TreePreset::Redwood, 0.8);
        let full = generate_skeleton(&params);
        let place = |s: &Skeleton, id: u32| {
            let n = s.nodes.iter().find(|n| n.id == id)?;
            let parent = &s.nodes[n.parent? as usize];
            Some(n.attach_t.min(parent.progress) * full.nodes[parent.id as usize].length)
        };
        let mut age = 0.0;
        while age < params.growth.maturity_age {
            let (a, b) = (full.aged(age, &params.growth), full.aged(age + 0.05, &params.growth));
            for n in a.nodes.iter().filter(|n| n.kind == NodeKind::Sub) {
                let (before, after) = (place(&a, n.id).expect("it is there"), place(&b, n.id).expect("a twig does not vanish"));
                assert!(after >= before - 1e-4, "age {age}: a twig slid back from {before} m to {after} m on its parent");
            }
            age += 0.05;
        }
    }
}
