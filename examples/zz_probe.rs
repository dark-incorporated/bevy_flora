//! Throwaway: build counts and times. `zz_probe [preset|ron <file>] ...`
use std::time::Instant;

use bevy_flora::{build_lods, build_tree, LodSettings, TreeParams, TreePreset};

fn report(label: &str, params: &TreeParams, age: f32) {
    let mut best = f64::MAX;
    let mut tree = build_tree(params, age);
    for _ in 0..80 {
        let t = Instant::now();
        tree = build_tree(params, age);
        best = best.min(t.elapsed().as_secs_f64() * 1000.0);
    }
    let lods = build_lods(params, age, &LodSettings::default());
    println!(
        "{label:28} age {:>5} nodes {:>4} wood {:>6}v/{:>6}t foliage {:>6}v/{:>6}t flowers {:>5}v | lod1 {:>6}t/{:>6}t lod2 {:>6}t/{:>6}t | build {:.3} ms",
        if age.is_infinite() { "inf".to_string() } else { format!("{age}") },
        tree.skeleton.nodes.len(),
        tree.trunk.positions.len(),
        tree.trunk.indices.len() / 3,
        tree.foliage.positions.len(),
        tree.foliage.indices.len() / 3,
        tree.flowers.positions.len(),
        lods[1].trunk.indices.len() / 3,
        lods[1].foliage.indices.len() / 3,
        lods[2].trunk.indices.len() / 3,
        lods[2].foliage.indices.len() / 3,
        best
    );
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut ages: Vec<f32> = vec![f32::INFINITY];
    let mut targets: Vec<(String, TreeParams)> = Vec::new();
    while let Some(a) = args.next() {
        match a.as_str() {
            "--ages" => ages = args.next().unwrap().split(',').map(|s| if s == "inf" { f32::INFINITY } else { s.parse().unwrap() }).collect(),
            "--seed" => {
                let seed: i32 = args.next().unwrap().parse().unwrap();
                for (_, p) in targets.iter_mut() {
                    p.seed = seed;
                }
            }
            "ron" => {
                let f = args.next().unwrap();
                targets.push((f.clone(), TreeParams::from_ron(&std::fs::read_to_string(&f).unwrap()).unwrap()));
            }
            "all" => {
                for p in TreePreset::ALL {
                    targets.push((p.name().to_string(), p.params()));
                }
            }
            name => targets.push((name.to_string(), name.parse::<TreePreset>().unwrap().params())),
        }
    }
    for (label, params) in &targets {
        for &age in &ages {
            report(label, params, age);
        }
    }
}
