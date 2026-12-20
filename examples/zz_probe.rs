//! Throwaway: cost and fill of a preset with overrides. `zz_probe <preset> [path=value]...`
use std::time::Instant;
use bevy_flora::{TreePreset, build_tree};

const CELL: f32 = 0.05;
const BANDS: usize = 8;

/// Fill of the crown seen along `axis` (0 = from +z, projecting x; 1 = from +x, projecting z): per band of the crown's height
/// (from 15% to 95% of the foliage's span), covered cells over the cells inside the band's own extent.
fn fill(positions: &[bevy::math::Vec3], indices: &[u32], axis: usize) -> (f32, f32) {
    let p = |v: bevy::math::Vec3| if axis == 0 { (v.x, v.y) } else { (v.z, v.y) };
    let (mut lo_y, mut hi_y, mut lo_x, mut hi_x) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for &v in positions { let (x, y) = p(v); lo_y = lo_y.min(y); hi_y = hi_y.max(y); lo_x = lo_x.min(x); hi_x = hi_x.max(x); }
    let w = ((hi_x - lo_x) / CELL) as usize + 2;
    let h = ((hi_y - lo_y) / CELL) as usize + 2;
    let mut grid = vec![false; w * h];
    for t in indices.chunks_exact(3) {
        let a = p(positions[t[0] as usize]); let b = p(positions[t[1] as usize]); let c = p(positions[t[2] as usize]);
        let (minx, maxx) = (a.0.min(b.0).min(c.0), a.0.max(b.0).max(c.0));
        let (miny, maxy) = (a.1.min(b.1).min(c.1), a.1.max(b.1).max(c.1));
        let det = (b.1 - c.1) * (a.0 - c.0) + (c.0 - b.0) * (a.1 - c.1);
        let ix0 = ((minx - lo_x) / CELL) as usize; let ix1 = ((maxx - lo_x) / CELL) as usize + 1;
        let iy0 = ((miny - lo_y) / CELL) as usize; let iy1 = ((maxy - lo_y) / CELL) as usize + 1;
        for iy in iy0..=iy1.min(h - 1) { for ix in ix0..=ix1.min(w - 1) {
            let (px, py) = (lo_x + (ix as f32 + 0.5) * CELL, lo_y + (iy as f32 + 0.5) * CELL);
            if det.abs() < 1e-12 { grid[iy * w + ix] = true; continue; }
            let l1 = ((b.1 - c.1) * (px - c.0) + (c.0 - b.0) * (py - c.1)) / det;
            let l2 = ((c.1 - a.1) * (px - c.0) + (a.0 - c.0) * (py - c.1)) / det;
            let l3 = 1.0 - l1 - l2;
            if l1 >= -0.02 && l2 >= -0.02 && l3 >= -0.02 { grid[iy * w + ix] = true; }
        } }
    }
    let span = hi_y - lo_y;
    let mut total = 0.0f32; let mut count = 0.0f32;
    for band in 0..BANDS {
        let y0 = lo_y + span * (0.15 + 0.80 * band as f32 / BANDS as f32);
        let y1 = lo_y + span * (0.15 + 0.80 * (band + 1) as f32 / BANDS as f32);
        let (r0, r1) = (((y0 - lo_y) / CELL) as usize, (((y1 - lo_y) / CELL) as usize).min(h - 1));
        let (mut cx_lo, mut cx_hi) = (w, 0);
        for iy in r0..=r1 { for ix in 0..w { if grid[iy * w + ix] { cx_lo = cx_lo.min(ix); cx_hi = cx_hi.max(ix); } } }
        if cx_lo >= cx_hi { continue; }
        let mut covered = 0usize; let mut cells = 0usize;
        for iy in r0..=r1 { for ix in cx_lo..=cx_hi { cells += 1; if grid[iy * w + ix] { covered += 1; } } }
        total += covered as f32 / cells as f32; count += 1.0;
    }
    (total / count.max(1.0), hi_x - lo_x)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let preset = TreePreset::from_name(&args[0]).expect("preset");
    let mut params = preset.params();
    for a in &args[1..] {
        let (k, v) = a.split_once('=').expect("k=v");
        params.set_field(k, v.parse().expect("number")).expect("field");
    }
    let (mut tris, mut ftris, mut nodes, mut f0, mut f1, mut wh, mut hh) = (0usize, 0usize, 0usize, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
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
        let (a, wide) = fill(&tree.foliage.positions, &tree.foliage.indices, 0);
        let (b, _) = fill(&tree.foliage.positions, &tree.foliage.indices, 1);
        f0 += a; f1 += b; wh += wide; hh += tree.foliage.positions.iter().map(|p| p.y).fold(f32::MIN, f32::max) - tree.foliage.positions.iter().map(|p| p.y).fold(f32::MAX, f32::min);
        ms = ms.min(best);
    }
    println!("{} nodes {} trunk_tris {} foliage_tris {} best_ms {:.2} fill_front {:.3} fill_side {:.3} crown_width_m {:.2} crown_height_m {:.2}", args[0], nodes / 4, tris / 4, ftris / 4, ms, f0 / 4.0, f1 / 4.0, wh / 4.0, hh / 4.0);
}
