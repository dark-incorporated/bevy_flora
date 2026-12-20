//! Throwaway probe (never committed): the time of an eight-variant pool of every preset.
use bevy::asset::Assets;
use bevy::mesh::Mesh;
use bevy_flora::{build_pool, LodSettings, TreePreset};
use std::time::Instant;

fn main() {
    let lod = LodSettings::default();
    for preset in TreePreset::ALL {
        let params = preset.params();
        let mut best = f64::MAX;
        for _ in 0..7 {
            let mut meshes = Assets::<Mesh>::default();
            let t = Instant::now();
            let _pool = build_pool(&params, 8, f32::INFINITY, &lod, &mut meshes);
            best = best.min(t.elapsed().as_secs_f64() * 1000.0);
        }
        println!("{:<16} {best:.2} ms", preset.name());
    }
}
