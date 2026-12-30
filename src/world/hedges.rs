//! Ground footprints for the modular boxwood kit. Foliage can overhang these cores.

use bevy::prelude::*;

pub(crate) fn parts(model: &str) -> Vec<(Vec2, Vec2)> {
    let Some(key) = model.strip_prefix("yard/hedge-module-") else {
        return Vec::new();
    };
    let length = match key {
        "1x1" => 1.0,
        "1x2" | "wall" | "trellis" => 2.0,
        "1x3" => 3.0,
        "1x4" => 4.0,
        "arch" => {
            return [-1.5, 1.5]
                .map(|x| (Vec2::new(x, 0.0), Vec2::splat(0.5)))
                .to_vec();
        }
        _ => return Vec::new(),
    };
    vec![(Vec2::ZERO, Vec2::new(length / 2.0, 0.5))]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kit_footprints_match_the_manifest_and_leave_the_arch_open() {
        let kit: serde_json::Value =
            serde_json::from_str(include_str!("../../web/workspace/hedge-kit.json")).unwrap();
        for asset in kit["assets"].as_array().unwrap() {
            let model = asset["model"].as_str().unwrap();
            let parts = parts(model);
            assert!(!parts.is_empty(), "{model}");
            let reach = parts
                .iter()
                .map(|(at, half)| at.x.abs() + half.x)
                .fold(0.0, f32::max);
            assert_eq!(reach * 2.0, asset["footprint"][0].as_f64().unwrap() as f32);
            if model.ends_with("-arch") {
                assert!(parts.iter().all(|(at, half)| at.x.abs() - half.x >= 1.0));
            }
        }
        assert!(parts("yard/hedge-1x1").is_empty());
    }
}
