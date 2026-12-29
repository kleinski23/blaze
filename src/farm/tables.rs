//! The tables worked at indoors. The breeding table is in `lab.rs`; the rest is nursery tables
//! in a greenhouse's room: a seed sown in a slot is three by the next
//! morning, as in the nursery's trays. From outside, the plants show through the glass.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    Crop, Farm,
    home::{Layout, Piece, Room},
    house::{CELL, Glasshouse, TABLE_SLOTS},
};
use crate::{visual, world::relief};

/// Seeds a slot gives back for the one sown in it.
const YIELD: u32 = 3;
/// How near the farmer stands to tend a table.
const REACH: f32 = 1.7;

/// What is sown on one table, which is known by the tile it stands on.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Table {
    at: [i32; 2],
    sown: Vec<Crop>,
    ready: bool,
}

impl Glasshouse {
    fn table(&self, piece: Piece) -> Option<&Table> {
        self.sown
            .iter()
            .find(|table| table.at == piece.cell().to_array())
    }

    fn table_mut(&mut self, piece: Piece) -> &mut Table {
        let at = piece.cell().to_array();
        let index = self.sown.iter().position(|table| table.at == at);
        let index = index.unwrap_or_else(|| {
            self.sown.push(Table {
                at,
                sown: Vec::new(),
                ready: false,
            });
            self.sown.len() - 1
        });
        &mut self.sown[index]
    }

    /// Keeps a loaded greenhouse within what a table holds.
    pub(super) fn clamped(mut self) -> Self {
        for table in &mut self.sown {
            table.sown.truncate(TABLE_SLOTS);
        }
        self
    }

    /// Each night what is sown sprouts, and what stood on a table taken away is lost.
    fn sprout(&mut self) {
        let standing: Vec<[i32; 2]> = self
            .home
            .pieces()
            .filter(|piece| piece.item.is_nursery_table())
            .map(|piece| piece.cell().to_array())
            .collect();
        self.sown.retain(|table| standing.contains(&table.at));
        for table in &mut self.sown {
            table.ready = !table.sown.is_empty();
        }
    }

    /// Where each plant stands in the room, and whether it is ready to collect.
    fn plants(&self, room: Layout) -> Vec<(Vec3, bool)> {
        let mut plants = Vec::new();
        for piece in self
            .home
            .pieces()
            .filter(|piece| piece.item.is_nursery_table())
        {
            let Some(table) = self.table(piece) else {
                continue;
            };
            let place = self.home.placed(room, piece);
            for index in 0..table.sown.len() {
                let (column, row) = ((index % 3) as f32, (index / 3) as f32);
                let local = Vec3::new((column - 1.0) * 0.55, 1.04, (row - 0.5) * 0.34);
                plants.push((place.transform_point(local), table.ready));
            }
        }
        plants
    }
}

impl Farm {
    fn is_table(&self, piece: Piece) -> bool {
        piece.item.is_breeding_table()
            || piece.item.is_nursery_table() && matches!(self.indoors.room, Room::Greenhouse(_))
    }

    /// The table within reach of the farmer, in the room they are in.
    pub(super) fn table_near(&self, at: Vec2) -> Option<Piece> {
        if !self.is_indoors() {
            return None;
        }
        let room = self.layout();
        self.room_home()
            .pieces()
            .filter(|piece| self.is_table(*piece))
            .map(|piece| (piece, piece.centre(room).distance(at)))
            .filter(|(_, away)| *away < REACH)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(piece, _)| piece)
    }

    /// Whether the room the farmer is in has a table to tend.
    pub(super) fn has_table(&self) -> bool {
        self.room_home()
            .pieces()
            .any(|piece| piece.item.is_nursery_table())
    }

    /// The table under the pointer, anywhere on it.
    pub(super) fn table_under(&self, ray: Ray3d) -> Option<Piece> {
        let room = self.layout();
        self.room_home()
            .pieces()
            .filter(|piece| self.is_table(*piece))
            .filter_map(|piece| {
                let half = piece.span().as_vec2() / 2.0;
                Some((
                    super::pointer::entry(ray, piece.centre(room), half, 1.05)?,
                    piece,
                ))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, piece)| piece)
    }

    /// A click on a table: tend it if it is at hand, or else walk over and then tend it.
    pub(super) fn go_to_table(&mut self, piece: Piece, from: Vec2) {
        if self.table_near(from) == Some(piece) {
            self.halt();
            self.tend_table(from);
            return;
        }
        let room = self.layout();
        let way = piece
            .cells()
            .flat_map(|cell| [IVec2::Y, IVec2::X, IVec2::NEG_X, IVec2::NEG_Y].map(|by| cell + by))
            .filter_map(|cell| {
                let to = room.middle(cell);
                let mut path = self.floor_path(from, to)?;
                // Already on that tile, it only takes stepping to the middle.
                if path.is_empty() {
                    path.push(to);
                }
                Some(path)
            })
            .min_by_key(Vec::len);
        self.halt();
        match way {
            Some(path) => {
                self.path = path;
                self.errand = Some(super::Command::Forage);
                self.message = "";
            }
            None => self.message = "Clear a way there first.",
        }
    }

    fn glasshouse_here(&self) -> Option<&Glasshouse> {
        match self.indoors.room {
            Room::Greenhouse(index) => self.houses.glasshouse(index),
            Room::Farmhouse | Room::Breeding => None,
        }
    }

    /// What pressing F at the table would do now.
    pub(super) fn table_label(&self, at: Vec2) -> &'static str {
        if self
            .table_near(at)
            .is_some_and(|piece| piece.item.is_breeding_table())
        {
            return self.lab_label();
        }
        let table = self
            .table_near(at)
            .zip(self.glasshouse_here())
            .and_then(|(piece, glasshouse)| glasshouse.table(piece));
        match table {
            Some(table) if table.ready => "Collect seeds",
            Some(table) if table.sown.len() >= TABLE_SLOTS => "Sprouting overnight",
            _ => "Sow seed",
        }
    }

    /// The prompt over a table, when the farmer stands at one.
    pub(super) fn table_prompt(&self, at: Vec2) -> Option<String> {
        let piece = self.table_near(at)?;
        if piece.item.is_breeding_table() {
            return Some(format!("Breeding table · F · {}", self.lab_label()));
        }
        let sown = self
            .glasshouse_here()
            .and_then(|glasshouse| glasshouse.table(piece))
            .map_or(0, |table| table.sown.len());
        let slots = format!("{sown}/{TABLE_SLOTS}");
        Some(match self.table_label(at) {
            "Sow seed" => format!(
                "Nursery table {slots} · F to sow a {} seed",
                self.seed.name()
            ),
            "Collect seeds" => format!("Nursery table {slots} · F to collect seeds"),
            label => format!("Nursery table {slots} · {label}"),
        })
    }

    /// Collects every ready slot of the table at hand, or sows the seed in hand in a free one.
    pub(super) fn tend_table(&mut self, at: Vec2) {
        if self
            .table_near(at)
            .is_some_and(|piece| piece.item.is_breeding_table())
        {
            self.open_bench();
            return;
        }
        let (Some(piece), Room::Greenhouse(index)) = (self.table_near(at), self.indoors.room)
        else {
            return;
        };
        let seed = self.seed;
        let Some(glasshouse) = self.houses.glasshouse_mut(index) else {
            return;
        };
        let table = glasshouse.table_mut(piece);
        if table.ready {
            let crops = std::mem::take(&mut table.sown);
            let mut kept = Vec::new();
            for crop in crops {
                // A full pouch leaves the slot as it is rather than losing seeds.
                match self.market.seeds[crop as usize].checked_add(YIELD) {
                    Some(total) => self.market.seeds[crop as usize] = total,
                    None => kept.push(crop),
                }
            }
            table.ready = !kept.is_empty();
            self.message = if kept.is_empty() {
                "Seeds added to your pouch."
            } else {
                "Seed pouch full. Plant a seed first."
            };
            table.sown = kept;
        } else if table.sown.len() >= TABLE_SLOTS {
            self.message = "Sprouting. Come back tomorrow.";
        } else if self.market.seeds[seed as usize] == 0 {
            self.message = "Buy more seeds at the farm stand.";
        } else {
            self.market.seeds[seed as usize] -= 1;
            table.sown.push(seed);
            self.message = "Seed sown. Three will be ready tomorrow.";
        }
    }

    /// Every night, in every greenhouse.
    pub(super) fn tables_next_day(&mut self) {
        for index in 0..self.houses.glasshouses().len() {
            if let Some(glasshouse) = self.houses.glasshouse_mut(index) {
                glasshouse.sprout();
            }
        }
    }
}

/// A greenhouse's furnishings and plants seen from outside, through its glass.
#[derive(Component)]
pub(crate) struct Display;

/// The plants standing in the room the farmer is in.
#[derive(Component)]
pub(crate) struct Seedling;

#[derive(Default)]
pub(crate) struct Shown {
    outside: Option<Vec<Glasshouse>>,
    inside: Option<(Room, Vec<(Vec3, bool)>)>,
    looks: Option<(Handle<Mesh>, [Handle<StandardMaterial>; 2])>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn show_greenhouses(
    farm: Res<Farm>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    displays: Query<Entity, With<Display>>,
    seedlings: Query<Entity, With<Seedling>>,
    mut shown: Local<Shown>,
) {
    let (mesh, paints) = shown
        .looks
        .get_or_insert_with(|| {
            (
                meshes.add(Sphere::new(0.07).mesh().uv(12, 8)),
                [
                    materials.add(StandardMaterial {
                        base_color: Color::srgb_u8(110, 160, 70),
                        perceptual_roughness: 0.8,
                        ..default()
                    }),
                    materials.add(StandardMaterial {
                        base_color: Color::srgb_u8(170, 210, 90),
                        perceptual_roughness: 0.7,
                        ..default()
                    }),
                ],
            )
        })
        .clone();
    let plant = |at: Vec3, ready: bool, scale: f32| {
        let grown = if ready { 1.5 } else { 1.0 } * scale;
        (
            Mesh3d(mesh.clone()),
            MeshMaterial3d(paints[usize::from(ready)].clone()),
            Transform::from_translation(at).with_scale(Vec3::new(1.0, 1.2, 1.0) * grown),
        )
    };

    // From outside: each greenhouse's room, shrunk onto the plot of its glass.
    if shown.outside.as_deref() != Some(farm.houses.glasshouses()) {
        shown.outside = Some(farm.houses.glasshouses().to_vec());
        for entity in &displays {
            commands.entity(entity).despawn();
        }
        for (index, glasshouse) in farm.houses.glasshouses().iter().enumerate() {
            let room = glasshouse.layout(index);
            let corner = glasshouse.corner().as_vec2() * CELL;
            let map = |at: Vec3| {
                let flat = corner + (Vec2::new(at.x, at.z) - room.origin) * CELL;
                Vec3::new(flat.x, relief::footing(flat) + at.y * CELL, flat.y)
            };
            for piece in glasshouse.home.pieces() {
                let there = glasshouse.home.placed(room, piece);
                let entity = visual::scene(
                    &mut commands,
                    &assets,
                    piece.item.path(),
                    Transform {
                        translation: map(there.translation),
                        rotation: there.rotation,
                        scale: there.scale * CELL,
                    },
                    None,
                );
                commands.entity(entity).insert(Display);
            }
            for (at, ready) in glasshouse.plants(room) {
                commands
                    .spawn((Display, plant(map(at), ready, CELL)))
                    .insert(Visibility::Inherited);
            }
        }
    }

    // From inside: the plants where the tables are.
    let inside = match farm.indoors.room {
        room @ Room::Greenhouse(index) if farm.is_indoors() => farm
            .houses
            .glasshouse(index)
            .map(|glasshouse| (room, glasshouse.plants(farm.layout()))),
        _ => None,
    };
    if shown.inside != inside {
        for entity in &seedlings {
            commands.entity(entity).despawn();
        }
        for (at, ready) in inside.iter().flat_map(|(_, plants)| plants) {
            commands.spawn((Seedling, plant(*at, *ready, 1.0)));
        }
        shown.inside = inside;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farm::{
        home::{FARM, Home, Item},
        house::GREENHOUSES,
        save::Snapshot,
    };

    fn table(cell: IVec2) -> Piece {
        Piece::new(Item::named("nursery-table").unwrap(), cell, 0)
    }

    /// A farm with a lean-to 8×4 built, and the farmer inside it by the first table.
    fn inside() -> (Farm, Vec2) {
        let mut farm = Farm::default();
        assert!(
            farm.houses
                .add_greenhouse(GREENHOUSES[1], IVec2::new(-30, -30), 0)
        );
        let door = farm.houses.glasshouse(0).unwrap().door_at();
        let mut farmer = Transform::from_xyz(door.x, 0.0, door.y + 0.8);
        assert!(farm.at_door(door + Vec2::Y * 0.8));
        assert!(farm.pass_door(&mut farmer));
        assert_eq!(farm.indoors.room, Room::Greenhouse(0));
        let room = farm.layout();
        let piece = table(IVec2::new(1, 1));
        assert!(farm.room_home_mut().add(room, piece));
        (farm, piece.centre(room))
    }

    #[test]
    fn a_greenhouse_door_leads_to_a_room_of_its_own_and_back() {
        let (mut farm, _) = inside();
        assert!(farm.layout().glass && farm.is_indoors());
        let entry = farm.layout().entry();
        let mut farmer = Transform::from_xyz(entry.x, 0.0, entry.y);
        assert!(farm.pass_door(&mut farmer));
        assert!(!farm.is_indoors());
        assert_eq!(farm.indoors.room, Room::Farmhouse);
    }

    #[test]
    fn its_door_stays_shut_from_outside() {
        let (farm, _) = inside();
        let door = farm.houses.glasshouse(0).unwrap().door_at();
        assert!(farm.houses.glass_door_near(door).is_some());
        assert!(farm.houses.sealed(door));
    }

    #[test]
    fn tables_are_limited_by_size_and_never_stand_in_the_farmhouse() {
        let (mut farm, _) = inside();
        let room = farm.layout();
        assert!(farm.room_home_mut().add(room, table(IVec2::new(4, 1))));
        assert!(!farm.room_home_mut().add(room, table(IVec2::new(1, 3))));
        assert!(!Home::default().fits(FARM, table(IVec2::new(1, 1))));
    }

    #[test]
    fn a_click_on_a_table_walks_over_and_tends_it() {
        let (mut farm, _) = inside();
        let room = farm.layout();
        let piece = farm.room_home().pieces().next().unwrap();
        let far = room.middle(IVec2::new(7, 3));
        assert!(farm.table_near(far).is_none());
        farm.go_to_table(piece, far);
        let end = farm.path[0];
        assert_eq!(farm.table_near(end), Some(piece));
        farm.path = vec![end];
        assert!(matches!(
            farm.follow(end),
            Some(crate::farm::Command::Forage)
        ));
        let seed = farm.seed;
        farm.market.seeds[seed as usize] = 5;
        farm.go_to_table(piece, end);
        assert_eq!(farm.market.seeds[seed as usize], 4);
    }

    #[test]
    fn a_seed_sown_on_a_table_is_three_by_morning_and_survives_a_save() {
        let (mut farm, at) = inside();
        let seed = farm.seed;
        farm.market.seeds[seed as usize] = 5;
        farm.tend_table(at);
        farm.tend_table(at);
        assert_eq!(farm.market.seeds[seed as usize], 3);
        assert_eq!(farm.table_label(at), "Sow seed");
        farm.tables_next_day();
        assert_eq!(farm.table_label(at), "Collect seeds");
        let saved = serde_json::to_string(&Snapshot::capture(&farm)).unwrap();
        let mut loaded = Farm::default();
        Snapshot::decode(&saved).unwrap().restore(&mut loaded);
        assert_eq!(loaded.houses, farm.houses);
        farm.tend_table(at);
        assert_eq!(farm.market.seeds[seed as usize], 9);
        assert_eq!(farm.table_label(at), "Sow seed");
    }
}
