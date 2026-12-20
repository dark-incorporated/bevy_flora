//! Throwaway: first-leaf age, leaf triangles at ages, and build_tree time for presets, old settings against new.
use bevy_flora::{TreePreset, build_tree};
use std::time::Instant;

fn old_of(preset: TreePreset) -> bevy_flora::TreeParams {
    let mut p = preset.params();
    p.growth.twig_lead = 0.0;
    let set = |p: &mut bevy_flora::TreeParams, k: &str, v: f32| p.set_field(k, v).expect("field");
    match preset {
        TreePreset::Birch => {
            set(&mut p, "foliage.leaf_size", 0.26);
            set(&mut p, "foliage.density", 3.5);
            set(&mut p, "branches.density", 3.0);
            set(&mut p, "branches.sub_branch_count", 3.0);
        }
        TreePreset::Redwood => {
            set(&mut p, "foliage.leaf_size", 0.18);
            set(&mut p, "branches.density", 2.4);
            set(&mut p, "branches.sub_branch_count", 2.0);
        }
        TreePreset::Cypress => {
            set(&mut p, "foliage.leaf_size", 0.15);
            set(&mut p, "branches.density", 3.0);
        }
        _ => {}
    }
    p
}

fn median_ms(params: &bevy_flora::TreeParams, age: f32) -> f64 {
    let mut t: Vec<f64> = (0..25)
        .map(|_| {
            let s = Instant::now();
            let tree = build_tree(params, age);
            std::hint::black_box(&tree);
            s.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    t.sort_by(|a, b| a.partial_cmp(b).unwrap());
    t[t.len() / 2]
}

fn first_leaf(params: &bevy_flora::TreeParams) -> f32 {
    let mut age = 0.0;
    while age < 12.0 {
        age += 0.125;
        if !build_tree(params, age).foliage.indices.is_empty() {
            return age;
        }
    }
    f32::NAN
}

fn main() {
    let which: Vec<TreePreset> = std::env::args()
        .nth(1)
        .map(|s| s.split(',').map(|n| n.parse().expect("preset")).collect())
        .unwrap_or_else(|| TreePreset::ALL.to_vec());
    println!("{:15} {:>6} | first leaf | leaf tris at 2/3/4/6/mature | build ms at 4/mature", "preset", "set");
    for preset in which {
        for (label, params) in [("old", old_of(preset)), ("new", preset.params())] {
            let tris = |a: f32| build_tree(&params, a).foliage.indices.len() / 3;
            println!(
                "{:15} {:>6} | {:6.3} | {:6} {:6} {:6} {:6} {:6} | {:6.3} {:6.3}",
                preset.name(),
                label,
                first_leaf(&params),
                tris(2.0),
                tris(3.0),
                tris(4.0),
                tris(6.0),
                tris(f32::INFINITY),
                median_ms(&params, 4.0),
                median_ms(&params, f32::INFINITY)
            );
        }
    }
}
