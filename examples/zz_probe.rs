//! throwaway: a preset's timeline by year, with twig_lead overridden
use bevy_flora::*;
use bevy::math::Vec3;

fn area(m: &MeshData) -> f32 {
    let mut a = 0.0;
    for t in m.indices.chunks_exact(3) {
        let (p0, p1, p2) = (m.positions[t[0] as usize], m.positions[t[1] as usize], m.positions[t[2] as usize]);
        a += 0.5 * (p1 - p0).cross(p2 - p0).length();
    }
    a
}
fn width(m: &MeshData) -> (f32, f32) {
    if m.positions.is_empty() { return (0.0, 0.0); }
    let mut lo = Vec3::splat(f32::MAX); let mut hi = Vec3::splat(f32::MIN);
    for p in &m.positions { lo = lo.min(*p); hi = hi.max(*p); }
    ((hi.x - lo.x).max(hi.z - lo.z), hi.y)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let preset = TreePreset::from_name(&a[1]).expect("preset");
    let mut params = preset.params();
    if let Some(v) = a.get(2) { params.growth.twig_lead = v.parse().unwrap(); }
    let full = build_tree(&params, f32::INFINITY);
    let leaf_full = area(&full.foliage);
    println!("{} twig_lead {} mature_at {:.1} full leaf area {:.1} m2 tris {}", a[1], params.growth.twig_lead, full.mature_at, leaf_full, full.foliage.indices.len()/3);
    for i in 1..=12 {
        let age = i as f32;
        let t = build_tree(&params, age);
        let (cw, top) = width(&t.foliage);
        let (tw, th) = width(&t.trunk);
        println!("  age {:2} nodes {:3} leaf share {:4.2} leaf tris {:6} crown w {:5.2} | wood w {:5.2} top {:5.2}", i, t.skeleton.nodes.len(), area(&t.foliage)/leaf_full, t.foliage.indices.len()/3, cw, tw, th.max(top));
    }
}
