fn main() {
use bevy_flora::{TreeParams, TreePreset, build_tree};

let birch = TreePreset::Birch.params(); // twig_lead 0.6
let mut waiting = birch.clone();
waiting.growth.twig_lead = 0.0; // a twig waits until its branch reaches the place it stands at
let leaf_vertices_at_age_1_5 = |params: &TreeParams| build_tree(params, 1.5).foliage.positions.len();
assert!(leaf_vertices_at_age_1_5(&birch) > 0); // a tuft on a limb
assert_eq!(leaf_vertices_at_age_1_5(&waiting), 0); // a pole
println!("snippet ok");
}
