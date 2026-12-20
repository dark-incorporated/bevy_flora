//! Scratch probe (iteration 23, deleted before commit): build cost and level-of-detail boxes.
use bevy::math::Vec3;
use bevy_flora::{LodSettings, MeshData, TreeMeshes, TreePreset, build_lods, build_tree};
use std::time::Instant;

fn bounds_of(meshes: &[&MeshData]) -> Option<(Vec3, Vec3)> {
    let mut it = meshes.iter().flat_map(|m| m.positions.iter().copied());
    let first = it.next()?;
    Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
}

fn all(m: &TreeMeshes) -> Option<(Vec3, Vec3)> {
    bounds_of(&[&m.trunk, &m.foliage, &m.flowers])
}

fn tris(m: &TreeMeshes) -> usize {
    (m.trunk.indices.len() + m.foliage.indices.len() + m.flowers.indices.len()) / 3
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let preset: TreePreset = args[0].parse().expect("preset");
    let mut params = preset.params();
    for a in &args[1..] {
        let (k, v) = a.split_once('=').expect("path=value");
        params.set_field(k, v.parse().expect("number")).expect("field");
    }
    let time = |age: f32| {
        let mut best = f64::MAX;
        let mut last = None;
        for _ in 0..7 {
            let t = Instant::now();
            let m = build_tree(&params, age);
            best = best.min(t.elapsed().as_secs_f64() * 1000.0);
            last = Some(m);
        }
        (best, last.expect("built"))
    };
    let (mature_ms, mature) = time(f32::INFINITY);
    let (age4_ms, age4) = time(4.0);
    println!(
        "{} nodes {} leaves-tris {} wood-tris {} total-tris {} | build mature {mature_ms:.2} ms, age4 {age4_ms:.2} ms ({} tris)",
        preset.name(),
        mature.skeleton.nodes.len(),
        mature.foliage.indices.len() / 3,
        mature.trunk.indices.len() / 3,
        tris(&mature),
        tris(&age4),
    );
    let mut best = f64::MAX;
    let mut lods = None;
    for _ in 0..5 {
        let t = Instant::now();
        let l = build_lods(&params, f32::INFINITY, &LodSettings::default());
        best = best.min(t.elapsed().as_secs_f64() * 1000.0);
        lods = Some(l);
    }
    let lods = lods.expect("lods");
    let (flo, fhi) = all(&lods[0]).expect("geometry");
    let fine = fhi - flo;
    println!("  build_lods {best:.2} ms; tris {:?}", lods.each_ref().map(tris));
    for (level, lod) in lods.iter().enumerate().skip(1) {
        let (lo, hi) = all(lod).expect("geometry");
        let size = hi - lo;
        let ratio = size / fine;
        let over_all = (flo - lo).max(hi - fhi);
        let (wlo, whi) = bounds_of(&[&lod.trunk]).unwrap_or((lo, hi));
        let (llo, lhi) = bounds_of(&[&lod.foliage]).unwrap_or((lo, hi));
        let over_wood = (flo - wlo).max(whi - fhi).max_element();
        let over_leaf = (flo - llo).max(lhi - fhi).max_element();
        println!(
            "  level {level}: size/fine x{:.3} y{:.3} z{:.3}; overshoot {:.4} m (wood {over_wood:.4}, leaves {over_leaf:.4}) per-axis {over_all:?}",
            ratio.x,
            ratio.y,
            ratio.z,
            over_all.max_element(),
        );
    }
}
