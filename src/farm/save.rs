use super::coop::{CAPACITY, Coop};
use super::{
    BASE_BEDS, BEDS, Crop, FIELD_BEDS, FIRST_FIELD, Farm, Finds, Market, PLANTERS, Plot, Waters,
};
use crate::world::town;
use bevy::prelude::*;
use serde::{Deserialize, Deserializer, Serialize, de::Error};

/// 26 allows map-defined planting capacity; 25 keys strain tables by strain ID.
const VERSION: u32 = 26;
const TOWN_CROWDED: &str = "Some town edits did not fit on your farm. What stood there was kept.";
const MAX_BYTES: usize = 8_388_608;
const STORAGE_UNAVAILABLE: &str = "Autosave is unavailable. Progress is kept for this session.";
const INVALID_SAVE: &str = "This farm save could not be loaded. The original save is still stored.";
const SAVE_FAILED: &str = "Progress is unsaved. Keep this window open while saving retries.";
const SAVE_CHANGED: &str =
    "The saved farm changed in another window. Refresh or reopen to load it.";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Snapshot {
    version: u32,
    day: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    recap_day: Option<u64>,
    #[serde(serialize_with = "save_beds", deserialize_with = "every_bed")]
    plots: Vec<Plot>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    field_layout: Option<String>,
    #[serde(default)]
    planters: u8,
    #[serde(default)]
    planters_gone: u8,
    #[serde(default = "full_can")]
    can: u8,
    #[serde(default)]
    irrigators: u8,
    #[serde(default)]
    flowers: u8,
    #[serde(default)]
    hedges: u8,
    #[serde(default)]
    tiers: super::plots::Tiers,
    /// Saves from before the square grid are fitted to it on loading.
    #[serde(default)]
    square_grid: bool,
    #[serde(default)]
    meadow: Option<usize>,
    #[serde(default)]
    home: super::home::Home,
    /// Saves from before the farmhouse came furnished get the first set if it stands empty.
    #[serde(default)]
    home_furnished: bool,
    #[serde(default, skip_serializing_if = "super::signs::Names::is_empty")]
    signs: super::signs::Names,
    #[serde(default)]
    yard: super::yard::Yard,
    #[serde(default, skip_serializing_if = "super::Painted::is_empty")]
    paint: super::Painted,
    #[serde(
        default,
        skip_serializing_if = "crate::world::sculpt::Sculpt::is_empty"
    )]
    sculpt: crate::world::sculpt::Sculpt,
    #[serde(default, skip_serializing_if = "super::pipes::Pipes::is_empty")]
    pipes: super::pipes::Pipes,
    #[serde(default)]
    solar: super::solar::Storage,
    #[serde(
        rename = "buildings",
        default,
        skip_serializing_if = "super::house::Houses::is_empty"
    )]
    houses: super::house::Houses,
    /// Saves from before the trees became yard pieces have them planted on loading.
    #[serde(default)]
    trees_planted: bool,
    /// Saves from before the town gate was a yard piece get it at the port.
    #[serde(default)]
    gate_placed: bool,
    #[serde(default)]
    port_moved: bool,
    /// Saves from before the house garden get it, and the bigger buildings their new spots.
    #[serde(default)]
    homestead: bool,
    /// Saves from before the town's buildings and lamps were yard pieces get them.
    #[serde(default)]
    town_settled: bool,
    /// The edited town this farm was last set out from. None is the built-in one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    town: Option<town::Layout>,
    /// Saves from before the camp's furniture and poles were yard pieces get them.
    #[serde(default)]
    camp_settled: bool,
    #[serde(default)]
    finish: [u8; 2],
    #[serde(with = "super::strain::by_strain")]
    harvest: [u32; Crop::COUNT],
    #[serde(default)]
    materials: super::clearing::Materials,
    #[serde(default, with = "super::strain::by_strain")]
    packed: [super::Packs; Crop::COUNT],
    #[serde(default)]
    collected_seeds: [bool; 2],
    fruit: [u32; 2],
    picked: [bool; 2],
    fish: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    market: Option<Market>,
    #[serde(default)]
    shop: super::shop::Shop,
    #[serde(default)]
    fleet: super::boats::Fleet,
    #[serde(default)]
    bikes: super::bikes::Bikes,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    waters: Option<Waters>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    finds: Option<Finds>,
    #[serde(default)]
    wild: super::wild::Wild,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    coop: Option<Coop>,
    #[serde(default)]
    shed: super::drying::Shed,
    #[serde(default)]
    nursery: super::nursery::Nursery,
    #[serde(default)]
    lab: super::lab::Lab,
    /// The big greenhouse's furniture. Saves from before it could be entered get the first set.
    #[serde(default = "super::home::breeding_room", with = "super::home::loose")]
    breeding_room: super::home::Home,
    #[serde(default)]
    dishes: Vec<super::dining::Dish>,
    #[serde(default)]
    terrace: super::terrace::Terrace,
    #[serde(default)]
    xp: u32,
    #[serde(default)]
    extra_bag_rows: u8,
    #[serde(default)]
    gear: super::skills::Gear,
    #[serde(default)]
    sites: super::Sites,
    #[serde(default)]
    high: super::high::Kept,
    #[serde(default, with = "super::strain::by_strain")]
    joints: [u32; Crop::COUNT],
    #[serde(default)]
    errands: super::errands::Errands,
    #[serde(default)]
    league: crate::football::League,
}

fn full_can() -> u8 {
    super::CAN
}

/// Saves up to version 6 list only the nine garden beds.
fn save_beds<S: serde::Serializer>(beds: &[Plot], serializer: S) -> Result<S::Ok, S::Error> {
    beds.serialize(serializer)
}

fn every_bed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<Plot>, D::Error> {
    let stored = Vec::<Plot>::deserialize(deserializer)?;
    const FIRST: usize = BASE_BEDS + FIRST_FIELD;
    if !(BEDS..=16000).contains(&stored.len())
        && !matches!(
            stored.len(),
            FIELD_BEDS | BASE_BEDS | FIRST | super::LEGACY_BEDS | super::HOME_BEDS | BEDS
        )
    {
        return Err(D::Error::custom("unexpected bed count"));
    }
    let mut plots = super::new_plots();
    let count = plots.len().min(stored.len());
    plots[..count].copy_from_slice(&stored[..count]);
    Ok(plots)
}

impl Snapshot {
    pub(super) fn capture(farm: &Farm) -> Self {
        Self {
            version: VERSION,
            day: farm.day,
            recap_day: farm.recap_day,
            plots: farm.plots.clone(),
            field_layout: town::field_key(),
            planters: farm.planters,
            planters_gone: farm.planters_gone,
            can: farm.can,
            irrigators: farm.irrigators,
            flowers: farm.flowers,
            hedges: farm.hedges,
            tiers: farm.tiers,
            square_grid: true,
            meadow: farm.meadow,
            signs: farm.signs.clone(),
            home: farm.kept_home(),
            home_furnished: true,
            yard: farm.kept_yard(),
            paint: farm.paint.clone(),
            sculpt: farm.sculpt.clone(),
            pipes: farm.pipes.clone(),
            solar: farm.solar.kept(&farm.kept_yard()),
            houses: farm.kept_houses(),
            trees_planted: true,
            gate_placed: true,
            port_moved: true,
            homestead: true,
            town_settled: true,
            town: (town::layout() != town::built_in()).then(|| town::layout().clone()),
            camp_settled: true,
            finish: farm.finish,
            harvest: farm.harvest,
            materials: farm.materials,
            packed: farm.packed,
            collected_seeds: farm.collected_seeds,
            fruit: farm.fruit,
            picked: farm.picked,
            fish: farm.fish,
            market: Some(farm.market),
            shop: farm.shop,
            fleet: farm.home_fleet(),
            bikes: farm.bikes,
            waters: Some(farm.waters),
            finds: Some(farm.finds),
            wild: farm.wild,
            coop: Some(farm.coop),
            shed: farm.shed,
            nursery: farm.nursery,
            lab: farm.lab,
            breeding_room: farm.kept_breeding_room(),
            dishes: farm.dishes.clone(),
            terrace: farm.terrace,
            xp: farm.xp,
            extra_bag_rows: farm.extra_bag_rows,
            gear: farm.gear,
            sites: farm.sites,
            high: farm.high.kept(),
            joints: farm.joints,
            errands: farm.errands.clone(),
            league: farm.league.clone(),
        }
    }

    pub(super) fn restore(self, farm: &mut Farm) {
        farm.day = self.day;
        farm.recap_day = self.recap_day;
        farm.plots = if self.field_layout == town::field_key() {
            self.plots
        } else {
            super::new_plots()
        };
        farm.planters = self.planters;
        farm.planters_gone = self.planters_gone;
        farm.can = self.can;
        farm.irrigators = self.irrigators;
        farm.flowers = self.flowers;
        farm.hedges = self.hedges;
        farm.tiers = self.tiers;
        farm.meadow = self.meadow;
        farm.signs = self.signs;
        farm.home = if self.home_furnished || self.home.pieces().next().is_some() {
            self.home
        } else {
            super::home::first_home()
        };
        farm.yard = self.yard;
        farm.yard.regrid(!self.square_grid);
        farm.paint = self.paint;
        farm.sculpt = self.sculpt;
        farm.sculpt.retain_rocks(|cell| {
            !super::terraform::by_the_piers(super::PLOT_ORIGIN + super::grid::center(cell))
        });
        farm.pipes = self.pipes.clamped();
        farm.solar = self.solar;
        farm.advance_solar(0.0, 0.0, false);
        farm.houses = self.houses.clamped();
        if !self.square_grid {
            farm.join_upright_fences();
        }
        if !self.trees_planted {
            farm.yard.plant(town::layout());
        }
        if !self.gate_placed {
            farm.yard.seat_gate();
        } else if !self.port_moved {
            farm.yard.move_gate();
        }
        if !self.town_settled {
            farm.yard.settle_town(town::layout(), &farm.signs);
        }
        if !self.camp_settled {
            farm.yard.settle_camp();
        }
        farm.finish = self.finish.map(|style| style.min(1));
        farm.harvest = self.harvest;
        farm.materials = self.materials;
        farm.packed = self.packed;
        farm.collected_seeds = self.collected_seeds;
        farm.fruit = self.fruit;
        farm.picked = self.picked;
        farm.fish = self.fish;
        farm.market = self.market.unwrap_or_default();
        farm.shop = self.shop;
        farm.fleet = self.fleet;
        farm.bikes = self.bikes;
        farm.waters = self.waters.unwrap_or_default();
        farm.finds = self.finds.unwrap_or_default();
        farm.wild = self.wild;
        farm.coop = self.coop.unwrap_or_default();
        farm.shed = self.shed;
        farm.nursery = self.nursery.clamped();
        farm.lab = self.lab.clamped();
        farm.breeding_room = self.breeding_room;
        farm.dishes = self.dishes;
        farm.dishes
            .retain(|dish| dish.species < super::species::COUNT);
        farm.terrace = self.terrace.clamped();
        farm.xp = self.xp;
        farm.extra_bag_rows = self.extra_bag_rows;
        farm.gear = self.gear.clamped();
        farm.sites = self.sites.clamped();
        if !self.homestead {
            farm.sites.resettle();
        }
        let was = self.town.as_ref().unwrap_or(town::built_in());
        farm.follow_town(was, town::layout());
        farm.yard.clear_structures(&farm.sites);
        if !self.homestead {
            farm.yard.fence_the_house(&farm.sites);
        }
        farm.high = self.high.restore();
        farm.joints = self.joints;
        farm.errands = self.errands;
        farm.league = self.league.clamped();
    }

    pub(super) fn decode(value: &str) -> Option<Self> {
        if value.len() > MAX_BYTES {
            return None;
        }
        let mut snapshot = serde_json::from_str::<Self>(value).ok()?;
        match (
            snapshot.version,
            snapshot.market,
            snapshot.waters,
            snapshot.finds,
            snapshot.coop,
        ) {
            (1, None, None, None, None) => {
                snapshot.market = Some(Market::default());
                snapshot.waters = Some(Waters::default());
            }
            (2, Some(_), None, None, None) => {
                snapshot.waters = Some(Waters::default());
            }
            (3, Some(_), Some(_), None, None) | (4, Some(_), Some(_), Some(_), None) => (),
            (5..=VERSION, Some(_), Some(_), Some(_), Some(coop))
                if coop.fed <= coop.hens && coop.hens <= CAPACITY => {}
            _ => return None,
        }
        let version = std::mem::replace(&mut snapshot.version, VERSION);
        for plot in &mut snapshot.plots {
            if std::mem::take(&mut plot.watered_before) {
                plot.moisture = super::SOAKED;
            }
        }
        let irrigators = snapshot.plots.iter().filter(|plot| plot.irrigator).count()
            + usize::from(snapshot.irrigators);
        let mut finds = snapshot.finds.unwrap_or_default();
        // Up to version 15 each find was kept as its flag: two shells and a piece of sea glass.
        if version < 16 {
            let [shell, glass, dollar] = std::mem::take(&mut finds.collected).map(u32::from);
            finds.shells = shell + dollar;
            finds.glass = glass;
        }
        snapshot.finds = Some(finds);
        snapshot.coop = Some(snapshot.coop.unwrap_or_default());
        let owned = FIELD_BEDS + usize::from(snapshot.planters.min(PLANTERS));
        let valid = snapshot.day > 0
            && snapshot.shop.valid(snapshot.day)
            && snapshot.fleet.valid()
            && snapshot.bikes.valid()
            && snapshot.planters <= PLANTERS
            && snapshot.plots.iter().enumerate().all(|(i, p)| {
                (p.fixture.is_none() || !super::raised(i))
                    && (p.obstacle.is_none() || (!super::raised(i) && !p.tilled))
            })
            && snapshot.plots[owned..BASE_BEDS]
                .iter()
                .all(|plot| *plot == Plot::default())
            && snapshot.can <= snapshot.gear.capacity()
            && irrigators <= usize::from(super::MAX_IRRIGATORS)
            && snapshot.flowers <= super::habitat::MAX_COVER
            && snapshot.hedges <= super::habitat::MAX_COVER
            && snapshot.meadow.is_none_or(|bed| bed < super::bed_count())
            && snapshot.plots.iter().all(|plot| {
                plot.cover.is_none()
                    || (!plot.tilled
                        && !plot.irrigator
                        && plot.obstacle.is_none()
                        && plot.crop.is_none())
            })
            && snapshot.plots.iter().all(|plot| {
                (!plot.premium || plot.ready())
                    && (plot.fixture.is_none()
                        || (plot.crop.is_none()
                            && !plot.mulched
                            && plot.obstacle.is_none()
                            && !plot.irrigator
                            && plot.cover.is_none()))
                    && plot.moisture <= super::SOAKED
                    && (!plot.mulched || plot.tilled)
                    && (!plot.irrigator || (!plot.tilled && plot.obstacle.is_none()))
                    && match plot.crop {
                        Some(crop) => plot.tilled && plot.growth <= crop.days() && plot.plants <= 4,
                        None => plot.growth == 0 && plot.plants == 0,
                    }
            });
        valid.then_some(snapshot)
    }
}

impl Farm {
    /// Carries what changed in the Town editor over to a farm already under way.
    fn follow_town(&mut self, was: &town::Layout, now: &town::Layout) {
        if was == now {
            return;
        }
        let moved = was.structures != now.structures;
        // The camp and the house's garden are up while the town changes, so nothing meets them.
        let lifted = moved.then(|| {
            self.sites.follow(&was.structures, &now.structures);
            self.yard.lift_farmyard(&was.structures, &now.structures)
        });
        let (sites, houses) = (self.sites, &self.houses);
        let taken = |at| sites.covers_ground(at, 0.0) || houses.covers(at, 0.0);
        let mut room = self.yard.follow_town(was, now, taken);
        if let Some(lifted) = lifted {
            room &= self.yard.follow_farmyard(lifted, &sites, taken);
            // Level ground under the walls and before the doors.
            let clear = |cell| {
                let at = super::PLOT_ORIGIN + super::grid::center(cell);
                !super::yard::in_farmyard_way(at) && !sites.covers_ground(at, 0.0)
            };
            self.sculpt.retain_rocks(clear);
            let dug: Vec<_> = self.sculpt.cells().map(|(cell, _)| cell).collect();
            for cell in dug.into_iter().filter(|&cell| !clear(cell)) {
                self.sculpt.set(cell, None);
            }
            // A house the player built is theirs to move.
            room &= town::STRUCTURES
                .iter()
                .all(|name| !houses.covers(now.structures.spot(name), 1.2));
        }
        if !room {
            self.message = TOWN_CROWDED;
        }
    }
}

enum Commit {
    Saved,
    Changed,
}

#[derive(Resource)]
pub(crate) struct FarmSave {
    backend: Option<storage::Backend>,
    original: Option<String>,
    committed: Snapshot,
    retry_at: f64,
}

pub(crate) fn load() -> (Farm, FarmSave) {
    let mut farm = Farm {
        dev: storage::dev(),
        home: super::home::first_home(),
        ..default()
    };
    let mut town = None;
    let (backend, original) = match storage::Backend::open(farm.dev).and_then(|backend| {
        let original = backend.read()?;
        Ok((backend, original))
    }) {
        Ok((backend, Some(value))) => match Snapshot::decode(&value) {
            Some(snapshot) => {
                town = Some(snapshot.town.clone());
                snapshot.restore(&mut farm);
                (Some(backend), Some(value))
            }
            None => {
                warn!("Farm save is invalid or uses an unsupported version; preserving it");
                farm.save_problem = INVALID_SAVE;
                (None, None)
            }
        },
        Ok((backend, None)) => (Some(backend), None),
        Err(error) => {
            warn!("Farm storage unavailable: {error}");
            farm.save_problem = STORAGE_UNAVAILABLE;
            (None, None)
        }
    };
    refill(&mut farm);
    let today = farm.day;
    farm.errands.restock(today);
    let mut committed = Snapshot::capture(&farm);
    // A town edited since is saved at once, so it is not laid out anew on every start.
    if let Some(town) = town {
        committed.town = town;
    }
    let save = FarmSave {
        backend,
        original,
        committed,
        retry_at: 0.0,
    };
    (farm, save)
}

/// Building materials are filled back to this once they run under a tenth of it.
const STOCKED: u32 = 999;

fn low_on_materials(farm: &Farm) -> bool {
    let had = farm.materials;
    had.wood.min(had.stone).min(had.fiber) < STOCKED / 10
}

fn refill(farm: &mut Farm) {
    if low_on_materials(farm) {
        let had = &mut farm.materials;
        had.wood = had.wood.max(STOCKED);
        had.stone = had.stone.max(STOCKED);
        had.fiber = had.fiber.max(STOCKED);
    }
    if farm.dev {
        farm.top_up();
    } else {
        farm.market.coins = farm.market.coins.max(super::skills::DEV_COINS);
    }
}

/// Keep spending available without erasing sale proceeds or advancing skills.
pub(crate) fn cheat(mut farm: ResMut<Farm>) {
    // Checked first, so an untouched farm is not marked as changed.
    if farm.market.coins < super::skills::DEV_COINS
        || low_on_materials(&farm)
        || (farm.dev && farm.short_of_anything())
    {
        refill(&mut farm);
    }
}

pub(crate) fn autosave(mut farm: ResMut<Farm>, mut save: ResMut<FarmSave>, time: Res<Time>) {
    let Some(backend) = save.backend.as_ref() else {
        return;
    };
    let now = time.elapsed_secs_f64();
    if now < save.retry_at || (!farm.is_changed() && save.retry_at == 0.0) {
        return;
    }
    let next = Snapshot::capture(&farm);
    if next == save.committed {
        save.retry_at = 0.0;
        if farm.save_problem == SAVE_FAILED {
            farm.save_problem = "";
        }
        return;
    }
    let result = serde_json::to_string(&next)
        .map_err(|error| error.to_string())
        .and_then(|value| {
            backend
                .commit(save.original.as_deref(), &value)
                .map(|result| (result, value))
        });
    match result {
        Ok((Commit::Saved, value)) => {
            save.original = Some(value);
            save.committed = next;
            save.retry_at = 0.0;
            farm.save_problem = "";
        }
        Ok((Commit::Changed, _)) => {
            save.backend = None;
            farm.save_problem = SAVE_CHANGED;
        }
        Err(error) => {
            warn!("Farm autosave failed: {error}");
            farm.save_problem = SAVE_FAILED;
            save.retry_at = now + 2.0;
        }
    }
}

/// The character outfit last picked in the workspace Library, as JSON.
pub(crate) fn outfit_json() -> Option<String> {
    storage::outfit()
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn town_file() -> Option<std::path::PathBuf> {
    storage::town()
}

#[cfg(target_arch = "wasm32")]
mod storage {
    use super::Commit;

    pub(super) fn outfit() -> Option<String> {
        web_sys::window()?
            .local_storage()
            .ok()??
            .get_item("bevyhorde.outfit")
            .ok()?
    }

    /// The page marks itself when it was opened with `?dev`.
    pub(super) fn dev() -> bool {
        web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id("farm-ui"))
            .is_some_and(|root| root.has_attribute("data-dev"))
    }

    pub(super) struct Backend {
        key: &'static str,
    }

    impl Backend {
        fn storage() -> Result<web_sys::Storage, String> {
            web_sys::window()
                .and_then(|window| window.local_storage().ok().flatten())
                .ok_or_else(|| "browser local storage is blocked".into())
        }

        pub(super) fn open(dev: bool) -> Result<Self, String> {
            let key = if dev {
                "bevyhorde.orchard-farm-dev"
            } else {
                "bevyhorde.orchard-farm"
            };
            Self::storage().map(|_| Self { key })
        }

        pub(super) fn read(&self) -> Result<Option<String>, String> {
            Self::storage()?
                .get_item(self.key)
                .map_err(|_| "could not read browser storage".into())
        }

        pub(super) fn commit(&self, expected: Option<&str>, value: &str) -> Result<Commit, String> {
            let storage = Self::storage()?;
            let current = storage
                .get_item(self.key)
                .map_err(|_| "could not read browser storage")?;
            if current.as_deref() != expected {
                return Ok(Commit::Changed);
            }
            storage
                .set_item(self.key, value)
                .map_err(|_| "could not write browser storage")?;
            Ok(Commit::Saved)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use super::{Commit, MAX_BYTES};
    use std::{
        env, fs,
        io::{self, Read, Write},
        path::PathBuf,
    };

    fn directory() -> Option<PathBuf> {
        env::var_os("LOCALAPPDATA")
            .or_else(|| env::var_os("XDG_DATA_HOME"))
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .map(|directory| directory.join("BevyHorde"))
    }

    /// The town this farm is played in, once it has been edited.
    pub(super) fn town() -> Option<PathBuf> {
        let name = if dev() { "town-dev.json" } else { "town.json" };
        Some(directory()?.join(name))
    }

    pub(super) fn outfit() -> Option<String> {
        fs::read_to_string(directory()?.join("outfit.json")).ok()
    }

    /// Started with `--dev`.
    pub(super) fn dev() -> bool {
        env::args().any(|arg| arg == "--dev")
    }

    pub(super) struct Backend {
        path: PathBuf,
    }

    impl Backend {
        pub(super) fn open(dev: bool) -> Result<Self, String> {
            let directory = directory()
                .ok_or_else(|| "the local application data folder is unavailable".to_string())?;
            Ok(Self {
                path: directory.join(if dev {
                    "orchard-farm-dev.json"
                } else {
                    "orchard-farm.json"
                }),
            })
        }

        pub(super) fn read(&self) -> Result<Option<String>, String> {
            self.read_file().map_err(|error| error.to_string())
        }

        fn read_file(&self) -> io::Result<Option<String>> {
            match fs::File::open(&self.path) {
                Ok(file) => {
                    let mut value = String::new();
                    file.take(MAX_BYTES as u64 + 1).read_to_string(&mut value)?;
                    Ok(Some(value))
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(error),
            }
        }

        pub(super) fn commit(&self, expected: Option<&str>, value: &str) -> Result<Commit, String> {
            self.write_file(expected, value)
                .map_err(|error| error.to_string())
        }

        fn write_file(&self, expected: Option<&str>, value: &str) -> io::Result<Commit> {
            let parent = self.path.parent().expect("farm save has a parent folder");
            fs::create_dir_all(parent)?;
            let lock = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(self.path.with_extension("lock"))?;
            lock.try_lock()?;
            if self.read_file()?.as_deref() != expected {
                return Ok(Commit::Changed);
            }
            let temporary = self.path.with_extension("tmp");
            let mut file = fs::File::create(&temporary)?;
            file.write_all(value.as_bytes())?;
            file.sync_all()?;
            drop(file);
            fs::rename(temporary, &self.path)?;
            Ok(Commit::Saved)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn native_save_replaces_a_current_revision_and_preserves_a_newer_one() {
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let directory = env::temp_dir().join(format!(
                "bevyhorde-save-test-{}-{nonce}",
                std::process::id()
            ));
            fs::create_dir(&directory).unwrap();
            let backend = Backend {
                path: directory.join("farm.json"),
            };
            assert!(matches!(backend.commit(None, "first"), Ok(Commit::Saved)));
            assert!(matches!(
                backend.commit(Some("first"), "second"),
                Ok(Commit::Saved)
            ));
            assert!(matches!(
                backend.commit(Some("first"), "stale"),
                Ok(Commit::Changed)
            ));
            assert_eq!(backend.read().unwrap().as_deref(), Some("second"));
            fs::remove_file(backend.path.with_extension("lock")).unwrap();
            fs::remove_file(&backend.path).unwrap();
            fs::remove_dir(directory).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backpack_expansion_survives_loading_and_defaults_to_four_rows() {
        let mut farm = Farm {
            extra_bag_rows: 3,
            ..default()
        };
        let mut json = serde_json::to_value(Snapshot::capture(&farm)).unwrap();
        farm.extra_bag_rows = 0;
        Snapshot::decode(&json.to_string())
            .unwrap()
            .restore(&mut farm);
        assert_eq!(farm.extra_bag_rows, 3);
        json.as_object_mut().unwrap().remove("extra_bag_rows");
        Snapshot::decode(&json.to_string())
            .unwrap()
            .restore(&mut farm);
        assert_eq!(farm.extra_bag_rows, 0);
    }

    #[test]
    fn solar_charge_round_trips_and_legacy_solar_banks_start_empty() {
        let mut farm = Farm {
            yard: default(),
            ..default()
        };
        for (key, x) in [("array-1", 0), ("solar-controller", 1), ("bank-1", 2)] {
            let item = (0..)
                .map_while(super::super::yard::Item::at)
                .find(|i| i.entry().key == key)
                .unwrap();
            farm.yard.add(super::super::yard::Piece::new(
                item,
                IVec2::new(x - 30, -30),
                0,
            ));
        }
        farm.advance_solar(1.0, 1.0, false);
        let expected = Snapshot::capture(&farm);
        let mut restored = Farm::default();
        Snapshot::decode(&serde_json::to_string(&expected).unwrap())
            .unwrap()
            .restore(&mut restored);
        assert_eq!(Snapshot::capture(&restored), expected);
        assert!(!restored.solar_cells().is_empty());
        let mut legacy = serde_json::to_value(expected).unwrap();
        legacy["version"] = 23.into();
        legacy.as_object_mut().unwrap().remove("solar");
        for piece in legacy["yard"].as_array_mut().unwrap() {
            piece.as_object_mut().unwrap().remove("power_id");
        }
        Snapshot::decode(&legacy.to_string())
            .unwrap()
            .restore(&mut restored);
        assert!(
            restored.solar_cells().is_empty(),
            "old layouts acquire no free charge"
        );
        restored.advance_solar(1.0, 1.0, false);
        assert!(!restored.solar_cells().is_empty());
    }

    /// A farm under way takes on any of the Town editor's templates, and goes back again.
    #[test]
    fn a_farm_under_way_moves_to_every_template_and_back() {
        for (name, layout) in town::template_layouts() {
            let mut farm = Farm::default();
            farm.follow_town(town::built_in(), &layout);
            let stands = |farm: &Farm, layout: &town::Layout| {
                layout
                    .buildings
                    .iter()
                    .filter(|b| {
                        !farm
                            .yard
                            .pieces()
                            .any(|p| p.stands_for(&b.model, b.at.into()))
                    })
                    .map(|b| format!("{} {:?}", b.model, b.at))
                    .collect::<Vec<_>>()
            };
            assert_eq!(stands(&farm, &layout), Vec::<String>::new(), "{name}");
            assert_ne!(farm.message, TOWN_CROWDED, "{name}");
            assert_eq!(farm.sites, super::super::Sites::of(&layout.structures));
            let mut new = Farm::default();
            new.yard = super::super::yard::Yard::set_out(&layout, &farm.sites);
            assert_eq!(trees(&farm), trees(&new), "{name}: old trees stay behind");
            farm.follow_town(&layout, town::built_in());
            assert_eq!(
                stands(&farm, town::built_in()),
                Vec::<String>::new(),
                "{name}"
            );
        }
    }

    #[test]
    fn a_farm_under_way_moves_to_the_published_town() {
        let layout = town::published_layout();
        let mut farm = Farm::default();
        farm.follow_town(town::built_in(), &layout);
        let missing: Vec<_> = layout
            .buildings
            .iter()
            .filter(|b| {
                !farm
                    .yard
                    .pieces()
                    .any(|p| p.stands_for(&b.model, b.at.into()))
            })
            .map(|b| format!("{} {:?}", b.model, b.at))
            .collect();
        assert_eq!(missing, Vec::<String>::new());
        assert_ne!(farm.message, TOWN_CROWDED);
        assert_eq!(farm.sites, super::super::Sites::of(&layout.structures));
    }

    fn trees(farm: &Farm) -> usize {
        let yard = farm.yard.pieces();
        yard.filter(|p| p.item.entry().key.ends_with("-tree"))
            .count()
    }

    /// The built-in town plays here unless ORCHARD_TOWN names another, whose farmyard an old
    /// farm then moves to.
    #[test]
    fn a_farm_from_the_first_farmyard_follows_the_one_being_played() {
        let (was, now) = (town::built_in(), town::layout());
        let mut farm = Farm {
            sites: super::super::Sites::of(&was.structures),
            ..Farm::default()
        };
        farm.yard = super::super::yard::Yard::set_out(was, &farm.sites);
        let pieces = farm.yard.pieces().count();
        farm.follow_town(was, now);
        assert_eq!(farm.sites, super::super::Sites::default());
        assert_ne!(farm.message, TOWN_CROWDED);
        let fresh = Farm::default();
        for tent in fresh
            .yard
            .pieces()
            .filter(|p| p.item.entry().key.starts_with("camp-"))
        {
            assert!(
                farm.yard.pieces().any(|p| p == tent),
                "{} {:?}",
                tent.item.entry().key,
                tent.centre()
            );
        }
        assert_eq!(trees(&farm), trees(&fresh), "old trees stay behind");
        if was == now {
            assert_eq!(farm.yard.pieces().count(), pieces);
        }
    }

    #[test]
    fn a_farm_set_out_from_an_edited_town_follows_the_next_edit() {
        let lamps = |farm: &Farm| {
            let yard = farm.yard.pieces();
            yard.filter(|p| p.item.entry().key == "street-lamp").count()
        };
        let mut farm = Farm::default();
        let built_in = lamps(&farm);
        let mut town = town::built_in().clone();
        town.lanterns.push((7.0, 0.25));
        farm.follow_town(town::built_in(), &town);
        assert_eq!((lamps(&farm), farm.message), (built_in + 1, ""));

        // Saved with that town, then loaded with the built-in one back in place.
        let mut saved = Snapshot::capture(&farm);
        assert!(saved.town.is_none());
        saved.town = Some(town);
        let saved = serde_json::to_string(&saved).unwrap();
        let mut loaded = Farm::default();
        Snapshot::decode(&saved).unwrap().restore(&mut loaded);
        assert_eq!(lamps(&loaded), built_in);
        assert!(Snapshot::capture(&loaded).town.is_none());
    }

    #[test]
    fn a_town_edit_with_no_room_says_so() {
        let mut farm = Farm::default();
        let mut town = town::built_in().clone();
        // The middle of a bed.
        let bed =
            super::super::PLOT_ORIGIN + super::super::grid::center(super::super::plot_cell(4));
        town.lanterns.push(bed.into());
        farm.follow_town(town::built_in(), &town);
        assert_eq!(farm.message, TOWN_CROWDED);
    }

    #[test]
    fn daily_recap_survives_reload_and_returns_on_the_next_day() {
        let mut farm = Farm::default();
        let original = serde_json::to_string(&Snapshot::capture(&farm)).unwrap();
        assert!(!original.contains("recap_day"));
        Snapshot::decode(&original).unwrap().restore(&mut farm);
        assert!(farm.daily_recap(100).is_none());
        farm.coop.nest = 3;
        assert!(
            farm.daily_recap(100)
                .unwrap()
                .contains("Eggs in the coop: 3")
        );
        farm.acknowledge_recap(100);

        let saved = serde_json::to_string(&Snapshot::capture(&farm)).unwrap();
        let mut reloaded = Farm::default();
        Snapshot::decode(&saved).unwrap().restore(&mut reloaded);
        assert!(reloaded.daily_recap(100).is_none());
        assert!(reloaded.daily_recap(99).is_none());
        assert!(reloaded.daily_recap(101).is_some());
    }

    #[test]
    fn expansion_preserves_each_legacy_plot_and_round_trips_buildings() {
        let mut farm = Farm::default();
        farm.plots[4].irrigator = true;
        let mut old = serde_json::to_value(Snapshot::capture(&farm)).unwrap();
        old["version"] = 17.into();
        old.as_object_mut().unwrap().remove("materials");
        old["plots"]
            .as_array_mut()
            .unwrap()
            .truncate(super::super::LEGACY_BEDS);
        let restored = Snapshot::decode(&old.to_string()).unwrap();
        assert_eq!(restored.materials, Default::default());
        assert_eq!(restored.plots, farm.plots);
        farm.plots[BEDS - 1] = Plot {
            fixture: Some(super::super::Kit::Lantern),
            ..default()
        };
        let current = Snapshot::capture(&farm);
        assert_eq!(
            Snapshot::decode(&serde_json::to_string(&current).unwrap()),
            Some(current)
        );
    }

    #[test]
    fn unlimited_coins_preserve_earnings_and_progress() {
        let mut farm = Farm::default();
        refill(&mut farm);
        assert_eq!((farm.market.coins, farm.xp), (999_999, 0));
        farm.buy_planter();
        refill(&mut farm);
        assert_eq!((farm.planters, farm.market.coins), (1, 999_999));
        farm.harvest[0] = 1;
        farm.sell_basket();
        refill(&mut farm);
        assert!(farm.market.coins > 999_999);
        assert_eq!(farm.basket_value(), 0);
    }

    #[test]
    fn round_trip_restores_progress_and_leaves_session_state_at_defaults() {
        let mut farm = Farm {
            day: 7,
            plots: (0..BEDS)
                .map(|index| match index {
                    2 => Plot {
                        obstacle: None,
                        tilled: true,
                        moisture: 100,
                        crop: Some(Crop::Bean),
                        growth: 1,
                        plants: 3,
                        ..default()
                    },
                    6 => Plot {
                        obstacle: None,
                        tilled: true,
                        moisture: 40,
                        crop: Some(Crop::Radish),
                        growth: 1,
                        plants: 2,
                        ..default()
                    },
                    _ => default(),
                })
                .collect(),
            harvest: crate::farm::sold([4, 2, 1, 5, 0, 2, 0, 0]),
            materials: super::super::clearing::Materials {
                wood: 6,
                stone: 3,
                fiber: 2,
            },
            packed: [super::super::Packs { bags: 2, jars: 1 }; Crop::COUNT],
            fruit: [3, 2],
            picked: [true, false],
            fish: 6,
            market: Market {
                coins: 29,
                seeds: crate::farm::sold([2, 5, 0, 1, 0, 3, 0, 0]),
            },
            sailing: true,
            waters: Waters {
                mackerel: 3,
                snapper: 2,
                today: [0, 3, 1, 0],
                ..Default::default()
            },
            finds: Finds {
                collected: [true, false, true],
                shells: 4,
                glass: 2,
                kelp: 1,
            },
            ..default()
        };
        farm.fish_at(bevy::math::Vec2::new(20.0, -20.0), true, 0.0);
        let expected = Snapshot::capture(&farm);
        let encoded = serde_json::to_string(&expected).unwrap();
        let mut restored = Farm::default();
        Snapshot::decode(&encoded).unwrap().restore(&mut restored);
        assert_eq!(Snapshot::capture(&restored), expected);
        assert!(!restored.sailing && restored.cast.is_none());
    }

    #[test]
    fn version_fifteen_finds_become_stock() {
        let mut farm = Farm::default();
        farm.finds.collected = [true; 3];
        let mut value = serde_json::to_value(Snapshot::capture(&farm)).unwrap();
        value["version"] = 15.into();
        let finds = Snapshot::decode(&value.to_string()).unwrap().finds.unwrap();
        assert_eq!(finds.collected, [false; 3]);
        assert_eq!((finds.shells, finds.glass, finds.kelp), (2, 1, 0));
    }

    #[test]
    fn version_eight_preserves_stock_and_adds_empty_regional_slots() {
        let mut value = serde_json::to_value(Snapshot::capture(&Farm::default())).unwrap();
        value["version"] = 8.into();
        value["packed"]["base:og_kush"]["jars"] = 3.into();
        // Version 8 kept each table as a plain list of the first six strains.
        let first_six = |table: &serde_json::Value| -> serde_json::Value {
            super::super::strain::all()
                .iter()
                .take(6)
                .map(|strain| table[strain.id].clone())
                .collect()
        };
        let list = first_six(&value["packed"]);
        value["packed"] = list;
        let list = first_six(&value["harvest"]);
        value["harvest"] = list;
        let list = first_six(&value["market"]["seeds"]);
        value["market"]["seeds"] = list;
        value.as_object_mut().unwrap().remove("collected_seeds");
        let loaded = Snapshot::decode(&value.to_string()).unwrap();
        assert_eq!(loaded.packed[5].jars, 3);
        assert_eq!(loaded.packed[6].jars, 0);
        assert_eq!(loaded.market.unwrap().seeds[7], 0);
        assert_eq!(loaded.collected_seeds, [false; 2]);
    }

    #[test]
    fn a_bed_watered_in_an_older_save_loads_damp() {
        let mut value = serde_json::to_value(Snapshot::capture(&Farm::default())).unwrap();
        value["version"] = 14.into();
        value.as_object_mut().unwrap().remove("can");
        value["plots"][4] =
            serde_json::json!({"tilled": true, "watered": true, "crop": "bean", "growth": 1});
        let loaded = Snapshot::decode(&value.to_string()).unwrap();
        assert_eq!(loaded.plots[4].moisture, 100);
        assert_eq!(loaded.can, super::super::CAN);
    }

    #[test]
    fn version_seven_loads_without_packs() {
        let mut value = serde_json::to_value(Snapshot::capture(&Farm::default())).unwrap();
        value["version"] = 7.into();
        value.as_object_mut().unwrap().remove("packed");
        assert_eq!(
            Snapshot::decode(&value.to_string()).unwrap().packed,
            Farm::default().packed
        );
    }

    #[test]
    fn a_three_strain_save_keeps_its_crops_and_basket() {
        let mut value = serde_json::to_value(Snapshot::capture(&Farm::default())).unwrap();
        value["version"] = 5.into();
        value["harvest"] = serde_json::json!([4, 2, 1]);
        value["market"]["seeds"] = serde_json::json!([2, 0, 8]);
        value["plots"][0] =
            serde_json::json!({"tilled": true, "watered": false, "crop": "bean", "growth": 1});
        value["plots"].as_array_mut().unwrap().truncate(9);
        value.as_object_mut().unwrap().remove("planters");
        let loaded = Snapshot::decode(&value.to_string()).unwrap();
        assert_eq!(loaded.harvest, crate::farm::sold([4, 2, 1, 0, 0, 0, 0, 0]));
        assert_eq!(
            loaded.market.unwrap().seeds,
            crate::farm::sold([2, 0, 8, 0, 0, 0, 0, 0])
        );
        assert_eq!(loaded.plots[0].count(), 1);
        assert_eq!(loaded.planters, 0);
    }

    #[test]
    fn bicycles_round_trip_and_old_saves_start_with_the_roadster() {
        let mut farm = Farm::default();
        farm.customize(crate::farm::bikes::Change::Frame);
        farm.customize(crate::farm::bikes::Change::Paint);
        farm.customize(crate::farm::bikes::Change::Upgrade);
        let mut value = serde_json::to_value(Snapshot::capture(&farm)).unwrap();
        let mut restored = Farm::default();
        Snapshot::decode(&value.to_string())
            .unwrap()
            .restore(&mut restored);
        assert_eq!(restored.bikes, farm.bikes);
        value["bikes"]["paint"][1] = 99.into();
        assert!(Snapshot::decode(&value.to_string()).is_none());
        value.as_object_mut().unwrap().remove("bikes");
        let old = Snapshot::decode(&value.to_string()).unwrap();
        assert_eq!(old.bikes, Default::default());
    }

    #[test]
    fn fleet_migrates_and_rejects_unknown_hulls_and_finishes() {
        let mut value = serde_json::to_value(Snapshot::capture(&Farm::default())).unwrap();
        value["version"] = 11.into();
        value.as_object_mut().unwrap().remove("fleet");
        let old = Snapshot::decode(&value.to_string()).unwrap();
        assert_eq!(old.fleet, Default::default());
        let mut saved = serde_json::to_value(old).unwrap();
        saved["fleet"]["selected"] = 9.into();
        assert!(Snapshot::decode(&saved.to_string()).is_none());
        saved["fleet"]["selected"] = 4.into();
        saved["fleet"]["styles"][4][3] = 3.into();
        assert!(Snapshot::decode(&saved.to_string()).is_none());
        saved["fleet"]["styles"][4][3] = 2.into();
        let mut restored = Farm::default();
        Snapshot::decode(&saved.to_string())
            .unwrap()
            .restore(&mut restored);
        assert_eq!(
            serde_json::to_value(Snapshot::capture(&restored)).unwrap(),
            saved
        );
    }

    #[test]
    fn shop_migrates_and_only_owned_displays_restore() {
        let mut farm = Farm::default();
        let mut value = serde_json::to_value(Snapshot::capture(&farm)).unwrap();
        value["version"] = 9.into();
        value.as_object_mut().unwrap().remove("shop");
        let old = Snapshot::decode(&value.to_string()).unwrap();
        assert_eq!(old.shop, farm.shop);
        let mut saved = serde_json::to_value(old).unwrap();
        saved["shop"]["installed"][1] = 2.into();
        assert!(Snapshot::decode(&saved.to_string()).is_none());
        saved["shop"]["owned"][1] = 2.into();
        saved["shop"]["tipped"] = 1.into();
        Snapshot::decode(&saved.to_string())
            .unwrap()
            .restore(&mut farm);
        assert_eq!(
            serde_json::to_value(Snapshot::capture(&farm)).unwrap(),
            saved
        );
        assert!(!farm.designing());
        saved["shop"]["installed"][1] = 255.into();
        assert!(Snapshot::decode(&saved.to_string()).is_none());
    }

    #[test]
    fn custom_signs_round_trip_and_old_farms_have_defaults() {
        let mut farm = Farm::default();
        let old = serde_json::to_string(&Snapshot::capture(&farm)).unwrap();
        assert!(!old.contains("signs"));
        assert!(Snapshot::decode(&old).unwrap().signs.is_empty());
        farm.signs.insert(
            "farmhouse".into(),
            "Oak House".to_string().try_into().unwrap(),
        );
        farm.home = serde_json::from_str(
            r#"[{"item":"sidewalk-sign","x":2,"z":2,"turn":0,"caption":"Bread"}]"#,
        )
        .unwrap();
        farm.yard = serde_json::from_str(
            r#"[{"item":"sign-board","col":1,"row":1,"turn":0,"caption":"West"}]"#,
        )
        .unwrap();
        let data = serde_json::to_string(&Snapshot::capture(&farm)).unwrap();
        let mut restored = Farm::default();
        Snapshot::decode(&data).unwrap().restore(&mut restored);
        assert_eq!(restored.signs, farm.signs);
        assert_eq!(restored.home, farm.home);
        assert_eq!(restored.yard, farm.yard);
    }

    #[test]
    fn yard_decorations_survive_saving() {
        let farm = Farm {
            yard: serde_json::from_str(
                r#"[{"item":"garden-bench","x":2,"z":-11,"turn":0},
                    {"item":"lamp-post","x":4,"z":-11,"turn":1}]"#,
            )
            .unwrap(),
            ..default()
        };
        let saved = Snapshot::capture(&farm);
        let mut restored = Farm::default();
        Snapshot::decode(&serde_json::to_string(&saved).unwrap())
            .unwrap()
            .restore(&mut restored);
        assert_eq!(restored.yard, farm.yard);
    }

    #[test]
    fn an_empty_farmhouse_is_furnished_once() {
        let empty = Farm::default();
        let mut value = serde_json::to_value(Snapshot::capture(&empty)).unwrap();
        let loaded = |value: &serde_json::Value| {
            let mut farm = Farm::default();
            Snapshot::decode(&value.to_string())
                .unwrap()
                .restore(&mut farm);
            farm.home
        };
        // Cleared out by the player, it stays as they left it.
        assert_eq!(loaded(&value), empty.home);
        value.as_object_mut().unwrap().remove("home_furnished");
        assert_eq!(loaded(&value), super::super::home::first_home());
        // An older room with anything in it is left alone.
        value["home"] = serde_json::json!([{"item": "lamp", "x": 2, "z": 2, "turn": 0}]);
        assert_eq!(loaded(&value).pieces().count(), 1);
    }

    #[test]
    fn a_hex_room_starts_over_but_the_rest_of_the_farm_is_kept() {
        let farm = Farm {
            day: 6,
            fruit: [2, 0],
            ..default()
        };
        let mut value = serde_json::to_value(Snapshot::capture(&farm)).unwrap();
        value["home"] = serde_json::json!([
            {"item": "bed", "q": 0, "r": 0, "turn": 0},
            {"item": "poster-bloom", "q": 1, "r": 0, "turn": 3}
        ]);
        let mut restored = Farm::default();
        Snapshot::decode(&value.to_string())
            .unwrap()
            .restore(&mut restored);
        assert_eq!(
            serde_json::to_value(restored.home).unwrap(),
            serde_json::json!([])
        );
        assert_eq!(restored.day, 6);
        assert_eq!(restored.fruit, [2, 0]);
    }

    #[test]
    fn reclaiming_land_survives_reload_and_extends_old_farms() {
        let mut farm = Farm::default();
        let mut data = serde_json::to_value(Snapshot::capture(&farm)).unwrap();
        data["version"] = 10.into();
        data["plots"].as_array_mut().unwrap().truncate(BASE_BEDS);
        data["plots"][0] = serde_json::to_value(Plot::default()).unwrap();
        Snapshot::decode(&data.to_string())
            .unwrap()
            .restore(&mut farm);
        assert_eq!(farm.plots[0], Plot::default());
        assert_eq!(
            farm.plots[BASE_BEDS].obstacle,
            Some(super::super::Obstacle::Tree)
        );
        farm.plots[BASE_BEDS].obstacle = None;
        let saved = serde_json::to_string(&Snapshot::capture(&farm)).unwrap();
        assert!(saved.len() < MAX_BYTES);
        assert_eq!(Snapshot::decode(&saved).unwrap().plots, farm.plots);
    }

    #[test]
    fn invalid_and_future_saves_are_rejected() {
        let mut save = Snapshot::capture(&Farm::default());
        for (version, day) in [(VERSION + 1, 1), (VERSION, 0)] {
            save.version = version;
            save.day = day;
            assert!(Snapshot::decode(&serde_json::to_string(&save).unwrap()).is_none());
        }
        assert!(Snapshot::decode("{invalid").is_none());
        save.day = 1;
        save.plots[0].crop = Some(Crop::Tomato);
        assert!(Snapshot::decode(&serde_json::to_string(&save).unwrap()).is_none());
    }

    #[test]
    fn v1_picks_up_starter_money_and_seeds_without_losing_progress() {
        let farm = Farm {
            day: 6,
            fruit: [2, 0],
            picked: [true, false],
            ..default()
        };
        let v1 = Snapshot {
            version: 1,
            coop: None,
            market: None,
            waters: None,
            finds: None,
            ..Snapshot::capture(&farm)
        };
        let decoded = Snapshot::decode(&serde_json::to_string(&v1).unwrap()).unwrap();
        assert_eq!(decoded, Snapshot::capture(&farm));
        let sold = Snapshot {
            fruit: [0, 0],
            ..decoded
        };
        assert_eq!(
            Snapshot::decode(&serde_json::to_string(&sold).unwrap()),
            Some(sold)
        );
    }

    #[test]
    fn v2_retains_the_wallet_seeds_and_perch_when_waters_are_added() {
        let farm = Farm {
            day: 10,
            fish: 4,
            market: Market {
                coins: 54,
                seeds: crate::farm::sold([2, 0, 8, 0, 0, 0, 0, 0]),
            },
            ..default()
        };
        let legacy = Snapshot {
            version: 2,
            coop: None,
            waters: None,
            finds: None,
            ..Snapshot::capture(&farm)
        };
        let decoded = Snapshot::decode(&serde_json::to_string(&legacy).unwrap()).unwrap();
        assert_eq!(decoded, Snapshot::capture(&farm));
    }

    #[test]
    fn v3_keeps_the_charts_and_offshore_basket() {
        let farm = Farm {
            waters: Waters {
                mackerel: 2,
                snapper: 1,
                today: Default::default(),
                ..Default::default()
            },
            ..default()
        };
        let legacy = Snapshot {
            version: 3,
            coop: None,
            finds: None,
            ..Snapshot::capture(&farm)
        };
        let decoded = Snapshot::decode(&serde_json::to_string(&legacy).unwrap()).unwrap();
        assert_eq!(decoded, Snapshot::capture(&farm));
    }
    #[test]
    fn v4_retains_reef_finds_and_current_saves_round_trip_coop() {
        let mut farm = Farm::default();
        farm.finds.collected[0] = true;
        let legacy = Snapshot {
            version: 4,
            coop: None,
            ..Snapshot::capture(&farm)
        };
        let upgraded = Snapshot::decode(&serde_json::to_string(&legacy).unwrap()).unwrap();
        // The old flag comes across as a shell in stock.
        farm.finds = Finds {
            shells: 1,
            ..Finds::default()
        };
        assert_eq!(upgraded, Snapshot::capture(&farm));

        farm.coop = Coop {
            hens: 2,
            fed: 1,
            nest: 3,
            eggs: 4,
        };
        let current = Snapshot::capture(&farm);
        let mut restored = Farm::default();
        Snapshot::decode(&serde_json::to_string(&current).unwrap())
            .unwrap()
            .restore(&mut restored);
        assert_eq!(restored.coop, farm.coop);
        farm.coop.fed = 3;
        assert!(
            Snapshot::decode(&serde_json::to_string(&Snapshot::capture(&farm)).unwrap()).is_none()
        );
    }

    /// Written by the build before the strain registry (version 23): strain tables are
    /// plain lists in order and plots name their strain by the old enum names.
    const BEFORE_THE_REGISTRY: &str = include_str!("fixtures/save-v23.json");

    #[test]
    fn a_save_from_before_the_registry_loads_every_strain_where_it_was() {
        let save = Snapshot::decode(BEFORE_THE_REGISTRY).expect("the old save loads");
        assert_eq!(save.harvest, crate::farm::sold([1, 2, 3, 4, 5, 6, 7, 8]));
        assert_eq!(save.joints, crate::farm::sold([8, 7, 6, 5, 4, 3, 2, 1]));
        assert_eq!(
            save.market.unwrap().seeds,
            crate::farm::sold([4, 0, 7, 1, 0, 2, 9, 5])
        );
        assert_eq!(save.shed.hung, crate::farm::sold([0, 1, 0, 2, 0, 3, 0, 4]));
        assert_eq!(save.shed.cured, crate::farm::sold([4, 0, 3, 0, 2, 0, 1, 0]));
        assert_eq!(save.packed[3].jars, 2);
        assert_eq!(
            save.lab.lines[0].describe(),
            "Yield V · Speed III · Potency IV"
        );
        assert_eq!(
            save.lab.lines[7].describe(),
            "Yield II · Speed I · Potency V"
        );
        assert_eq!(save.wild.found[18], 10);
        assert_eq!(save.wild.found[7], 4);
        let crops: Vec<_> = save.plots[..3].iter().map(|plot| plot.crop).collect();
        assert_eq!(
            crops,
            [
                Some(Crop::Tomato),
                Some(Crop::HangKrarok),
                Some(Crop::TideCitrus)
            ]
        );
    }

    #[test]
    fn a_solar_save_that_still_lists_strains_loads() {
        // Version 24 added solar storage while strain tables were still lists.
        let mut value: serde_json::Value = serde_json::from_str(BEFORE_THE_REGISTRY).unwrap();
        value["version"] = 24.into();
        let save = Snapshot::decode(&value.to_string()).expect("a version 24 save loads");
        assert_eq!(save.harvest, crate::farm::sold([1, 2, 3, 4, 5, 6, 7, 8]));
    }

    #[test]
    fn who_has_joined_is_saved_and_an_older_save_has_nobody() {
        let old = Snapshot::decode(BEFORE_THE_REGISTRY).unwrap();
        assert_eq!(old.league, crate::football::League::default());
        let mut farm = Farm::default();
        farm.league.beat("town");
        assert!(farm.league.join("jonah"));
        let text = serde_json::to_string(&Snapshot::capture(&farm)).unwrap();
        let mut back = Farm::default();
        Snapshot::decode(&text).unwrap().restore(&mut back);
        assert_eq!(back.league, farm.league);
    }

    #[test]
    fn an_old_save_resaves_by_id_and_reads_back_the_same() {
        let save = Snapshot::decode(BEFORE_THE_REGISTRY).unwrap();
        let text = serde_json::to_string(&save).unwrap();
        for old in ["\"tomato\"", "\"hang_krarok\"", "\"tide_citrus\""] {
            assert!(!text.contains(old), "{old} should now be an id");
        }
        for id in [
            "\"base:purple_haze\"",
            "\"base:hang_krarok\"",
            "\"base:cedar_haze\"",
            "\"base:temple_krarok\"",
        ] {
            assert!(text.contains(id), "{id} should be written");
        }
        assert!(text.len() < MAX_BYTES);
        assert_eq!(Snapshot::decode(&text).unwrap(), save);
    }

    #[test]
    fn saves_from_a_build_with_more_strains_keep_what_this_one_knows() {
        let save = Snapshot::decode(BEFORE_THE_REGISTRY).unwrap();
        let mut value: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap();
        value["market"]["seeds"]["winter:frost_crown"] = 9.into();
        value["wild"]["found"]["winter:icicle"] = 3.into();
        let loaded = Snapshot::decode(&value.to_string()).expect("unknown strains are skipped");
        assert_eq!(
            loaded.market.unwrap().seeds,
            crate::farm::sold([4, 0, 7, 1, 0, 2, 9, 5])
        );
        assert_eq!(loaded.wild.found[18], 10);
    }
}

#[test]
fn changing_the_prototype_field_layout_resets_beds_without_moving_crops() {
    let mut original = Farm::default();
    original.plots[2].obstacle = None;
    original.plots[2].tilled = true;
    original.plots[2].crop = Some(Crop::Bean);
    let mut snapshot = Snapshot::capture(&original);
    snapshot.field_layout = Some("a different prototype map".into());
    let mut restored = Farm::default();
    snapshot.restore(&mut restored);
    assert_eq!(restored.plots, super::new_plots());
}
