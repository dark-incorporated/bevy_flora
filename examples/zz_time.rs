//! throwaway: build_tree time at young ages, leaf_threshold 0.5 (old default) against 0.0, interleaved.
use bevy_flora::{TreePreset, build_tree};
use std::time::Instant;

fn median(v: &mut Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn main() {
    println!("preset\tage\told_ms\tnew_ms\tratio");
    for preset in TreePreset::ALL {
        let mut old = preset.params();
        let mut new = preset.params();
        if preset != TreePreset::Palm {
            old.growth.leaf_threshold = 0.5;
            new.growth.leaf_threshold = 0.0;
        } else {
            continue;
        }
        for age in [2.0_f32, 3.0, 4.0, 6.0] {
            let (mut a, mut b) = (Vec::new(), Vec::new());
            for _ in 0..40 {
                let t0 = Instant::now();
                let _ = build_tree(&old, age);
                a.push(t0.elapsed().as_secs_f64() * 1000.0);
                let t1 = Instant::now();
                let _ = build_tree(&new, age);
                b.push(t1.elapsed().as_secs_f64() * 1000.0);
            }
            let (ma, mb) = (median(&mut a), median(&mut b));
            println!("{}\t{}\t{:.3}\t{:.3}\t{:.2}", preset.name(), age, ma, mb, mb / ma);
        }
    }
}
