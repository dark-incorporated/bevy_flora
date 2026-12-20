//! Throwaway: level-of-detail bounds against level 0 for a preset with fields set. usage: zz_lod preset [path=value]...
use bevy_flora::{LodSettings, TreePreset, build_lods};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let preset: TreePreset = args[0].parse().expect("preset");
    let mut params = preset.params();
    for kv in &args[1..] {
        let (k, v) = kv.split_once('=').expect("k=v");
        params.set_field(k, v.parse::<f32>().expect("number")).expect("field");
    }
    let lods = build_lods(&params, f32::INFINITY, &LodSettings::default());
    let bounds = |m: &bevy_flora::TreeMeshes| {
        let pts = m.trunk.positions.iter().chain(&m.foliage.positions).chain(&m.flowers.positions).copied();
        let mut lo = bevy::math::Vec3::splat(f32::MAX);
        let mut hi = bevy::math::Vec3::splat(f32::MIN);
        for p in pts { lo = lo.min(p); hi = hi.max(p); }
        (lo, hi)
    };
    let (flo, fhi) = bounds(&lods[0]);
    let fine = fhi - flo;
    print!("{:10} extent {:.2} {:.2} {:.2}  tris {}", preset.name(), fine.x, fine.y, fine.z, lods[0].foliage.indices.len() / 3);
    for l in 1..3 {
        let (lo, hi) = bounds(&lods[l]);
        let s = (hi - lo) / fine;
        print!(" | L{l} {:.3} {:.3} {:.3} (over {:.3})", s.x, s.y, s.z, (flo - lo).max(hi - fhi).max_element());
    }
    println!();
}
