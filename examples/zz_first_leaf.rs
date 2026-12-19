// Scratch (iteration 20): the age of a preset's first leaf and its maturity at lead 0 and at its own lead.
use bevy_flora::generate_skeleton;
use bevy_flora::pipeline::build_tree;
use bevy_flora::presets::TreePreset;

fn first_leaf(params: &bevy_flora::TreeParams) -> f32 {
    let mut age = 0.0;
    while age <= 40.0 {
        if !build_tree(params, age).foliage.is_empty() {
            return age;
        }
        age += 0.125;
    }
    f32::NAN
}

fn main() {
    for preset in TreePreset::ALL {
        let own = preset.params();
        let mut plain = own.clone();
        plain.growth.crown_lead = 0.0;
        let mature = |p: &bevy_flora::TreeParams| generate_skeleton(p).mature_at(&p.growth);
        println!(
            "{:<15} maturity_age {:>5.1} lead {:.2} | first leaf {:>6.3} -> {:>6.3} | mature_at {:>6.3} -> {:>6.3}",
            preset.name(),
            own.growth.maturity_age,
            own.growth.crown_lead,
            first_leaf(&plain),
            first_leaf(&own),
            mature(&plain),
            mature(&own)
        );
    }
}
