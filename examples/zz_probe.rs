//! Throwaway probe (iteration 26): build_tree per preset at maturity and age 4, best of N, and the trunk's numbers.
use bevy_flora::{TreePreset, build_tree};
use std::time::Instant;

fn main() {
    let runs = 15;
    println!("preset\tage\tseed\tms_best\tms_median\ttrunk_v\ttrunk_tris\tfoliage_tris");
    for preset in TreePreset::ALL {
        let params = preset.params();
        for age in [4.0_f32, f32::INFINITY] {
            let mut times = Vec::new();
            let mut last = None;
            for _ in 0..runs {
                let t = Instant::now();
                let m = build_tree(&params, age);
                times.push(t.elapsed().as_secs_f64() * 1000.0);
                last = Some(m);
            }
            times.sort_by(|a, b| a.partial_cmp(b).unwrap());
            let m = last.unwrap();
            println!(
                "{}\t{}\t{}\t{:.3}\t{:.3}\t{}\t{}\t{}",
                preset.name(),
                if age.is_finite() { "4" } else { "mature" },
                params.seed,
                times[0],
                times[runs / 2],
                m.trunk.positions.len(),
                m.trunk.indices.len() / 3,
                m.foliage.indices.len() / 3
            );
        }
    }
}
