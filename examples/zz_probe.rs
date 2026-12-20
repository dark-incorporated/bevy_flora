//! Throwaway probe (iteration 28): crown fill, size and build time of every preset. Deleted before the commit.
use bevy::math::Vec2;
use bevy_flora::mesh::MeshData;
use bevy_flora::{build_tree, TreePreset};
use std::time::Instant;

fn crown_fill(foliage: &MeshData, side_on: bool) -> f32 {
    const CELL_M: f32 = 0.05;
    const BANDS: usize = 8;
    if foliage.positions.is_empty() {
        return 0.0;
    }
    let seen: Vec<Vec2> = foliage.positions.iter().map(|p| if side_on { Vec2::new(p.z, p.y) } else { Vec2::new(p.x, p.y) }).collect();
    let (lo, hi) = seen.iter().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let (w, h) = (((hi.x - lo.x) / CELL_M) as usize + 2, ((hi.y - lo.y) / CELL_M) as usize + 2);
    let mut covered = vec![false; w * h];
    for tri in foliage.indices.chunks_exact(3) {
        let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| seen[i as usize]);
        let (min, max) = (a.min(b).min(c), a.max(b).max(c));
        let det = (b.y - c.y) * (a.x - c.x) + (c.x - b.x) * (a.y - c.y);
        for iy in (((min.y - lo.y) / CELL_M) as usize)..=((((max.y - lo.y) / CELL_M) as usize) + 1).min(h - 1) {
            for ix in (((min.x - lo.x) / CELL_M) as usize)..=((((max.x - lo.x) / CELL_M) as usize) + 1).min(w - 1) {
                let at = lo + Vec2::new(ix as f32 + 0.5, iy as f32 + 0.5) * CELL_M;
                let l1 = ((b.y - c.y) * (at.x - c.x) + (c.x - b.x) * (at.y - c.y)) / det;
                let l2 = ((c.y - a.y) * (at.x - c.x) + (a.x - c.x) * (at.y - c.y)) / det;
                if det.abs() > 1e-12 && l1 >= -0.02 && l2 >= -0.02 && 1.0 - l1 - l2 >= -0.02 {
                    covered[iy * w + ix] = true;
                }
            }
        }
    }
    let span = hi.y - lo.y;
    let row_at = |share: f32| ((span * (0.15 + 0.80 * share / BANDS as f32)) / CELL_M) as usize;
    let (mut total, mut bands) = (0.0, 0.0);
    for band in 0..BANDS {
        let rows = row_at(band as f32)..=row_at(band as f32 + 1.0).min(h - 1);
        let (mut left, mut right) = (w, 0);
        for iy in rows.clone() {
            for ix in (0..w).filter(|&ix| covered[iy * w + ix]) {
                (left, right) = (left.min(ix), right.max(ix));
            }
        }
        if left >= right {
            continue;
        }
        let (mut hits, mut cells) = (0, 0);
        for iy in rows {
            for ix in left..=right {
                cells += 1;
                hits += usize::from(covered[iy * w + ix]);
            }
        }
        total += hits as f32 / cells as f32;
        bands += 1.0;
    }
    if bands == 0.0 {
        0.0
    } else {
        total / bands
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let only: Vec<&str> = args.iter().skip(1).map(String::as_str).filter(|a| !a.contains('=')).collect();
    let sets: Vec<(&str, f32)> = args
        .iter()
        .skip(1)
        .filter_map(|a| a.split_once('='))
        .map(|(k, v)| (k, v.parse::<f32>().expect("number")))
        .collect();
    println!("preset      seed nodes trunkT foliT  w_m   h_m  w/h  fillF fillS  crown%  low%  gap%  build_ms");
    for preset in TreePreset::ALL {
        let name = format!("{preset:?}").to_lowercase();
        if !only.is_empty() && !only.iter().any(|o| name.contains(o)) {
            continue;
        }
        let mut sums = [0.0f32; 8];
        for seed in 1..=4i32 {
            let mut params = preset.params();
            params.seed = seed;
            for (k, v) in &sets {
                params.set_field(k, *v).expect("field");
            }
            let tree = build_tree(&params, f32::INFINITY);
            let mut best = f64::MAX;
            for _ in 0..8 {
                let t = Instant::now();
                let _ = build_tree(&params, f32::INFINITY);
                best = best.min(t.elapsed().as_secs_f64() * 1000.0);
            }
            let all = tree.trunk.positions.iter().chain(tree.foliage.positions.iter());
            let (lo, hi) = all.fold((bevy::math::Vec3::MAX, bevy::math::Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            let (w, h) = ((hi.x - lo.x).max(hi.z - lo.z), hi.y - lo.y);
            let (flo, fhi) = tree.foliage.positions.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
            let (crown, low) = if tree.foliage.positions.is_empty() { (0.0, 0.0) } else { ((fhi - flo) / h * 100.0, (flo - lo.y) / h * 100.0) };
            let gap = {
                let mut ys: Vec<f32> = tree.foliage.positions.iter().map(|p| p.y).collect();
                ys.sort_by(|a, b| a.total_cmp(b));
                ys.windows(2).map(|w| w[1] - w[0]).fold(0.0f32, f32::max) / h * 100.0
            };
            let (ff, fs) = (crown_fill(&tree.foliage, false), crown_fill(&tree.foliage, true));
            println!(
                "{name:<11} {seed:>4} {:>5} {:>6} {:>5} {w:>5.2} {h:>5.2} {:>4.2} {ff:>5.3} {fs:>5.3} {crown:>6.1} {low:>5.1} {gap:>5.1} {best:>8.3}",
                tree.skeleton.nodes.len(),
                tree.trunk.indices.len() / 3,
                tree.foliage.indices.len() / 3,
                w / h,
            );
            sums[0] += ff;
            sums[1] += fs;
            sums[2] += (tree.foliage.indices.len() / 3) as f32;
            sums[3] += w / h;
            sums[4] += crown;
            sums[5] += low;
            sums[6] += best as f32;
            sums[7] += gap;
        }
        println!("{name:<11} mean                  {:>5.0}        {:>4.2} {:>5.3} {:>5.3} {:>6.1} {:>5.1} {:>5.1} {:>8.3}", sums[2] / 4.0, sums[3] / 4.0, sums[0] / 4.0, sums[1] / 4.0, sums[4] / 4.0, sums[5] / 4.0, sums[7] / 4.0, sums[6] / 4.0);
    }
}
