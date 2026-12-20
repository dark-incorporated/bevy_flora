//! Throwaway probe (never committed): a preset's tree over seeds, nodes, primaries, spread, triangles, build time.
use bevy_flora::{build_tree, NodeKind, TreePreset};
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let preset: TreePreset = args[0].parse().expect("preset");
    let sets: Vec<(String, f32)> = args[1..]
        .iter()
        .filter_map(|a| a.split_once('=').map(|(k, v)| (k.to_string(), v.parse().expect("number"))))
        .collect();
    println!("seed age nodes primaries subs  width/height  tris  trunk_verts  build_ms");
    for age in [f32::INFINITY, 4.0] {
        for seed in 1..=8 {
            let mut p = preset.params();
            for (k, v) in &sets {
                p.set_field(k, *v).expect("field");
            }
            p.seed = seed;
            let mut best = f64::MAX;
            let mut meshes = None;
            for _ in 0..15 {
                let t = Instant::now();
                let m = build_tree(&p, age);
                best = best.min(t.elapsed().as_secs_f64() * 1000.0);
                meshes = Some(m);
            }
            let m = meshes.expect("built");
            let nodes = m.skeleton.nodes.len();
            let primaries = m.skeleton.nodes.iter().filter(|n| n.kind == NodeKind::Primary).count();
            let subs = m.skeleton.nodes.iter().filter(|n| n.kind == NodeKind::Sub).count();
            let (mut lo, mut hi) = (bevy::math::Vec3::splat(f32::MAX), bevy::math::Vec3::splat(f32::MIN));
            for v in &m.trunk.positions {
                lo = lo.min(*v);
                hi = hi.max(*v);
            }
            let width = (hi.x - lo.x).max(hi.z - lo.z);
            let height = hi.y - lo.y;
            println!(
                "{seed} {age} {nodes} {primaries} {subs}  {:.2}  {}  {}  {best:.2}",
                width / height,
                m.trunk.indices.len() / 3,
                m.trunk.positions.len(),
            );
        }
    }
}
