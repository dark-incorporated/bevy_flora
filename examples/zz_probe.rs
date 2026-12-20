//! throwaway: first leaf age and young foliage per preset, at several leaf thresholds, plus build time.
use bevy_flora::{TreePreset, build_tree};
use std::time::Instant;

fn main() {
    let overrides: Vec<Option<f32>> = vec![None, Some(0.5), Some(0.15), Some(0.0)];
    println!("preset\tthr\tfirst_leaf\tleaf_tris@2\t@3\t@4\t@6\tmature_tris\tbuild_ms@4\tmature_at");
    for preset in TreePreset::ALL {
        for ov in &overrides {
            let mut params = preset.params();
            if let Some(t) = ov {
                params.growth.leaf_threshold = *t;
            }
            let thr = params.growth.leaf_threshold;
            let mature_at = build_tree(&params, f32::INFINITY).mature_at;
            let mut first = f32::NAN;
            let mut age = 0.0;
            while age <= mature_at {
                if !build_tree(&params, age).foliage.is_empty() {
                    first = age;
                    break;
                }
                age += 0.125;
            }
            let tris = |a: f32| build_tree(&params, a).foliage.indices.len() / 3;
            let mut times = Vec::new();
            for _ in 0..5 {
                let t0 = Instant::now();
                let _ = build_tree(&params, 4.0);
                times.push(t0.elapsed().as_secs_f64() * 1000.0);
            }
            times.sort_by(|a, b| a.partial_cmp(b).unwrap());
            println!(
                "{}\t{:.2}{}\t{:.3}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{:.2}",
                preset.name(),
                thr,
                if ov.is_none() { "*" } else { "" },
                first,
                tris(2.0),
                tris(3.0),
                tris(4.0),
                tris(6.0),
                tris(f32::INFINITY),
                times[2],
                mature_at
            );
        }
    }
}
