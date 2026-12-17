//! The `world.json` file the workspace's World Editor writes (version 1).
//! `web/workspace/world-schema.js` is the full validator, including catalogue ids; this
//! reads the file and enforces the structure the game relies on.

use serde::Deserialize;
use std::collections::HashMap;

pub const VERSION: u32 = 1;
pub const GROUNDS: [&str; 5] = ["grass", "dirt", "sand", "cobble", "water"];
pub const PATH_KINDS: [&str; 3] = ["fence", "path", "hedge"];

/// One painted hex: `[column, row, ground, height]` in the file.
#[derive(Debug, Deserialize)]
pub struct Cell(pub i32, pub i32, pub String, pub i32);

#[derive(Debug, Deserialize)]
pub struct Prop {
    pub id: String,
    pub column: i32,
    pub row: i32,
    pub rot: u8,
    #[serde(default = "one")]
    pub scale: f32,
}

#[derive(Debug, Deserialize)]
pub struct Path {
    pub kind: String,
    pub points: Vec<[i32; 2]>,
}

#[derive(Debug, Deserialize)]
pub struct World {
    pub version: u32,
    pub name: String,
    #[serde(default)]
    pub seed: Option<i64>,
    #[serde(default)]
    pub biome: Option<String>,
    pub cells: Vec<Cell>,
    pub props: Vec<Prop>,
    pub paths: Vec<Path>,
}

fn one() -> f32 {
    1.0
}

/// Hex steps between two `[column, row]` cells; odd rows sit half a cell east.
pub fn distance(a: [i32; 2], b: [i32; 2]) -> i32 {
    let cube = |[column, row]: [i32; 2]| {
        let x = column - (row - (row & 1)) / 2;
        [x, row, -x - row]
    };
    let (a, b) = (cube(a), cube(b));
    (0..3)
        .map(|axis| (a[axis] - b[axis]).abs())
        .max()
        .unwrap_or(0)
}

impl World {
    /// Reads and checks a world; the error says what is wrong and where.
    pub fn parse(text: &str) -> Result<World, String> {
        let world: World = serde_json::from_str(text).map_err(|e| e.to_string())?;
        world.check()?;
        Ok(world)
    }

    fn check(&self) -> Result<(), String> {
        if self.version != VERSION {
            return Err(format!("version: must be {VERSION}"));
        }
        if self.name.trim().is_empty() {
            return Err("name: must not be empty".into());
        }
        let mut ground = HashMap::new();
        for (i, Cell(column, row, kind, height)) in self.cells.iter().enumerate() {
            if !GROUNDS.contains(&kind.as_str()) {
                return Err(format!("cells[{i}]: unknown ground {kind}"));
            }
            if !(-4..=8).contains(height) {
                return Err(format!("cells[{i}]: height out of range"));
            }
            if ground.insert((*column, *row), kind.as_str()).is_some() {
                return Err(format!("cells[{i}]: cell listed twice"));
            }
        }
        let mut taken = Vec::new();
        for (i, p) in self.props.iter().enumerate() {
            match ground.get(&(p.column, p.row)) {
                None => return Err(format!("props[{i}]: cell has no ground")),
                Some(&"water") => return Err(format!("props[{i}]: cell is water")),
                _ => {}
            }
            if p.rot > 5 || !(0.5..=2.0).contains(&p.scale) {
                return Err(format!("props[{i}]: rot or scale out of range"));
            }
            if taken.contains(&(p.column, p.row)) {
                return Err(format!("props[{i}]: cell already holds a prop"));
            }
            taken.push((p.column, p.row));
        }
        for (i, path) in self.paths.iter().enumerate() {
            if !PATH_KINDS.contains(&path.kind.as_str()) || path.points.len() < 2 {
                return Err(format!("paths[{i}]: needs a known kind and two points"));
            }
            if let Some(pair) = path
                .points
                .windows(2)
                .find(|pair| distance(pair[0], pair[1]) != 1)
            {
                return Err(format!(
                    "paths[{i}]: {:?} does not touch {:?}",
                    pair[1], pair[0]
                ));
            }
            if let Some(p) = path
                .points
                .iter()
                .find(|p| !ground.contains_key(&(p[0], p[1])))
            {
                return Err(format!("paths[{i}]: cell {},{} has no ground", p[0], p[1]));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = include_str!("../web/workspace/worlds/mill-creek.json");

    #[test]
    fn the_sample_world_parses() {
        let world = World::parse(SAMPLE).unwrap();
        assert_eq!(world.name, "Mill Creek");
        assert_eq!(world.cells.len(), 77);
        assert_eq!(world.props[1].scale, 1.0);
    }

    #[test]
    fn bad_worlds_are_refused() {
        for (from, to, wanted) in [
            ("\"version\":1", "\"version\":2", "version"),
            ("\"rot\":2", "\"rot\":9", "rot"),
            ("\"column\":3,\"row\":-3", "\"column\":3,\"row\":0", "water"),
            ("\"kind\":\"path\"", "\"kind\":\"moat\"", "kind"),
        ] {
            let error = World::parse(&SAMPLE.replace(from, to)).unwrap_err();
            assert!(error.contains(wanted), "{error}");
        }
    }

    #[test]
    fn lines_must_step_one_cell_at_a_time() {
        assert_eq!(distance([0, 0], [1, 0]), 1);
        assert_eq!(distance([0, 0], [0, 1]), 1);
        assert_eq!(distance([0, 0], [-1, 1]), 1);
        assert_eq!(distance([0, 0], [0, 2]), 2);
        let gap = SAMPLE.replace("[[-5,-2],[-4,-2],[-3,-2],[-2,-2]]", "[[-5,-2],[-3,-2]]");
        assert!(World::parse(&gap).unwrap_err().contains("touch"));
    }

    #[test]
    fn unknown_fields_are_ignored() {
        assert!(
            World::parse(&SAMPLE.replace("\"seed\":17", "\"seed\":17,\"lighting\":\"dusk\""))
                .is_ok()
        );
    }
}
