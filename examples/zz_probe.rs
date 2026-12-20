//! Throwaway: cost of a preset with overrides. `zz_probe <preset> [path=value]...`
use std::time::Instant;
use bevy_flora::{TreePreset, build_tree};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let preset = TreePreset::from_name(&args[0]).expect("preset");
    let mut params = preset.params();
    for a in &args[1..] {
        let (k, v) = a.split_once('=').expect("k=v");
        params.set_field(k, v.parse().expect("number")).expect("field");
    }
    let mut tris = 0usize;
    let mut ftris = 0usize;
    let mut nodes = 0usize;
    let mut ms = f64::MAX;
    for seed in 1..=4 {
        params.seed = seed;
        let mut best = f64::MAX;
        let mut last = None;
        for _ in 0..5 {
            let t = Instant::now();
            let tree = build_tree(&params, f32::INFINITY);
            best = best.min(t.elapsed().as_secs_f64() * 1000.0);
            last = Some(tree);
        }
        let tree = last.unwrap();
        tris += tree.trunk.indices.len() / 3;
        ftris += tree.foliage.indices.len() / 3;
        nodes += tree.skeleton.nodes.len();
        ms = ms.min(best);
    }
    println!("{} nodes {} trunk_tris {} foliage_tris {} best_ms {:.2}", args[0], nodes / 4, tris / 4, ftris / 4, ms);
}
