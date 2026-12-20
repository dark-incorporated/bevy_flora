//! throwaway: first leaf, share at fractions of mature_at, and build time at young ages
use bevy_flora::*;
use std::time::Instant;

fn area(m: &MeshData) -> f32 {
    let mut a = 0.0;
    for t in m.indices.chunks_exact(3) {
        let (p0, p1, p2) = (m.positions[t[0] as usize], m.positions[t[1] as usize], m.positions[t[2] as usize]);
        a += 0.5 * (p1 - p0).cross(p2 - p0).length();
    }
    a
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let preset = TreePreset::from_name(&a[1]).expect("preset");
    let params = preset.params();
    let full = build_tree(&params, f32::INFINITY);
    let leaf_full = area(&full.foliage);
    let mat = full.mature_at;
    let mut first = f32::NAN;
    let mut age = 0.0;
    while age < 2.0 * mat {
        if build_tree(&params, age).foliage.indices.len() > 0 {
            first = age;
            break;
        }
        age += 0.05;
    }
    println!("{} lead {} mature_at {:.2} first leaf {:.2} ({:.0}% of mature_at)", a[1], params.growth.twig_lead, mat, first, 100.0 * first / mat);
    for f in [0.25, 1.0 / 3.0, 0.5, 0.67, 1.0] {
        let t = build_tree(&params, f * mat);
        println!("  {:.2} of mature_at (age {:.2}): leaf share {:.2} nodes {} leaf tris {}", f, f * mat, area(&t.foliage) / leaf_full, t.skeleton.nodes.len(), t.foliage.indices.len() / 3);
    }
    for age in [2.0_f32, 3.0, 4.0, 6.0, f32::INFINITY] {
        let mut best = f64::MAX;
        let mut tris = 0;
        for _ in 0..15 {
            let s = Instant::now();
            let t = build_tree(&params, age);
            best = best.min(s.elapsed().as_secs_f64() * 1e3);
            tris = (t.foliage.indices.len() + t.trunk.indices.len()) / 3;
        }
        println!("  build age {:>5}: {:6.2} ms (min of 15), {} tris", age, best, tris);
    }
}
