//! Throwaway: leaf area ratio of a mature tree (projected leaf area over the convex hull of the leaves), per preset.
//! usage: zz_probe [preset [path=value]...]
use bevy::math::Vec2;
use bevy_flora::{TreePreset, build_tree};

fn hull(mut pts: Vec<Vec2>) -> f32 {
    pts.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap().then(a.y.partial_cmp(&b.y).unwrap()));
    pts.dedup();
    if pts.len() < 3 {
        return 0.0;
    }
    let cross = |o: Vec2, a: Vec2, b: Vec2| (a - o).perp_dot(b - o);
    let mut lower: Vec<Vec2> = Vec::new();
    for &p in &pts {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper: Vec<Vec2> = Vec::new();
    for &p in pts.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    let mut a = 0.0;
    for i in 0..lower.len() {
        let (p, q) = (lower[i], lower[(i + 1) % lower.len()]);
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() * 0.5
}

fn ratio(params: &bevy_flora::TreeParams, age: f32) -> (f32, usize, f32, f32) {
    let tree = build_tree(params, age);
    let f = &tree.foliage;
    if f.indices.is_empty() {
        return (0.0, 0, 0.0, 0.0);
    }
    let mut out = [0.0f32; 2];
    for (k, view) in [|p: bevy::math::Vec3| Vec2::new(p.x, p.y), |p: bevy::math::Vec3| Vec2::new(p.z, p.y)].iter().enumerate() {
        let pts: Vec<Vec2> = f.positions.iter().map(|&p| view(p)).collect();
        let area: f32 = f
            .indices
            .chunks(3)
            .map(|t| {
                let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
                (b - a).perp_dot(c - a).abs() * 0.5
            })
            .sum();
        out[k] = area / hull(pts).max(1e-6);
    }
    let top = f.positions.iter().fold(f32::MIN, |m, p| m.max(p.y));
    let bottom = f.positions.iter().fold(f32::MAX, |m, p| m.min(p.y));
    ((out[0] + out[1]) * 0.5, f.indices.len() / 3, top, bottom)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let age = f32::INFINITY;
    let presets: Vec<TreePreset> = if let Some(first) = args.first() {
        vec![first.parse().expect("preset")]
    } else {
        TreePreset::ALL.to_vec()
    };
    for preset in presets {
        let mut params = preset.params();
        for kv in args.iter().skip(1) {
            let (k, v) = kv.split_once('=').expect("path=value");
            params.set_field(k, v.parse::<f32>().expect("number")).expect("field");
        }
        let (r, tris, top, bottom) = ratio(&params, age);
        println!("{:16} height {:5.1}  leaf tris {:6}  leaves span {:5.2}..{:5.2} m  area ratio {:.3}", preset.name(), params.trunk.height, tris, bottom, top, r);
    }
}
