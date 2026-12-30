//! One bed job at a time: walk to the bed, act, and land the result mid-swing.

use bevy::prelude::*;

use super::{Farm, Obstacle, Plot, SOAKED, Tool, grid, horizontal, plot_center, raised};

/// How far from a bed's centre the farmer stands to reach it.
pub(super) const REACH: f32 = 0.58;
pub(super) const ARRIVED: f32 = 0.08;
/// How far past a blow the clip runs before the next one, and where that one starts from.
const FOLLOW: f32 = 0.22;
const WIND: f32 = 0.2;

/// The stretch of an imported clip one action plays.
pub(crate) struct Move {
    pub(crate) clip: &'static str,
    pub(crate) start: f32,
    pub(crate) end: f32,
    pub(crate) speed: f32,
    pub(super) impact: f32,
}

impl Move {
    fn seconds(&self) -> f32 {
        (self.end - self.start) / self.speed
    }

    fn lands_after(&self) -> f32 {
        (self.impact - self.start) / self.speed
    }
}

/// Times are seconds into the motion-captured clip; weeds come up by hand, not by spade,
/// and wood comes down to the axe.
fn motion(tool: Tool, weeding: bool, chopping: bool) -> Move {
    let (clip, start, impact, end, speed) = match tool {
        Tool::Hoe if weeding => ("pull", 0.5, 1.9, 4.4, 1.6),
        Tool::Hoe if chopping => ("chop", 0.0, 0.92, 1.9, 1.2),
        Tool::Hoe => ("till", 0.0, 1.0, 3.6, 1.4),
        // Kneels, works the soil with the trowel, sows and stands.
        Tool::Seed(_) | Tool::Irrigator | Tool::Mulch | Tool::Flowers | Tool::Hedge => {
            ("plant", 0.0, 3.5, 5.4, 1.9)
        }
        Tool::Water => ("water", 0.0, 2.0, 5.3, 1.9),
        Tool::Harvest => ("harvest", 0.8, 1.9, 6.6, 2.4),
    };
    Move {
        clip,
        start,
        end,
        speed,
        impact,
    }
}

#[derive(Clone, Copy)]
pub(super) struct Job {
    bed: usize,
    tool: Tool,
    /// Kept from the order, since the weeds are gone once the job lands.
    weeding: bool,
    chopping: bool,
    stand: Vec2,
    /// `None` while still walking over.
    elapsed: Option<f32>,
    landed: bool,
    /// Swings that have landed without bringing it down yet.
    dealt: usize,
}

/// What the player sees of the job under way.
#[derive(Clone, Copy)]
pub(crate) struct Acting {
    pub(crate) tool: Tool,
    pub(crate) weeding: bool,
    pub(crate) chopping: bool,
    pub(crate) elapsed: f32,
}

impl Acting {
    pub(crate) fn motion(self) -> Move {
        motion(self.tool, self.weeding, self.chopping)
    }

    /// Where the clip has got to.
    pub(crate) fn clip_time(self) -> f32 {
        let motion = self.motion();
        (motion.start + self.elapsed * motion.speed).min(motion.end)
    }

    /// Fades the action in and out over the walk and idle clips.
    pub(crate) fn weight(self) -> f32 {
        let left = self.motion().seconds() - self.elapsed;
        (self.elapsed / 0.18).min(left / 0.18).clamp(0.0, 1.0)
    }
}

/// The sides of a bed, nearest first for someone at `from`.
fn sides(bed: usize, from: Vec2) -> [Vec2; 8] {
    let center = plot_center(bed);
    let mut sides: [Vec2; 8] =
        std::array::from_fn(|way| center + grid::run(way).normalize() * REACH);
    sides.sort_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    sides
}

impl Farm {
    /// What the thing in hand would do to a bed, or why it would do nothing.
    /// When it has nothing to do there, a farming tool gives way to the bed's next chore.
    pub(super) fn use_of(&self, bed: usize) -> Result<Tool, &'static str> {
        let held = Tool::ALL[self.tool];
        self.usable(bed, held)
            .or_else(|refusal| match self.chore(bed, held) {
                Some(tool) => self.usable(bed, tool),
                None => Err(refusal),
            })
    }

    /// What the bed is waiting for. Lifting what was built is never a chore, and which seed
    /// to sow is left to the farmer.
    fn chore(&self, bed: usize, held: Tool) -> Option<Tool> {
        let plot = self.plots[bed];
        let farming = matches!(
            held,
            Tool::Hoe | Tool::Seed(_) | Tool::Water | Tool::Harvest
        );
        if !farming || plot.fixture.is_some() || plot.irrigator || plot.cover.is_some() {
            None
        } else if plot.obstacle.is_some() {
            Some(Tool::Hoe)
        } else if plot.ready() {
            Some(Tool::Harvest)
        } else if plot.thirsty() {
            Some(Tool::Water)
        } else {
            (!plot.tilled).then_some(Tool::Hoe)
        }
    }

    fn usable(&self, bed: usize, tool: Tool) -> Result<Tool, &'static str> {
        let plot: Plot = self.plots[bed];
        if plot.obstacle.is_some() {
            return (tool == Tool::Hoe)
                .then_some(tool)
                .ok_or("Clear it with the hoe first.");
        }
        if plot.fixture.is_some() {
            return (tool == Tool::Hoe)
                .then_some(tool)
                .ok_or("Lift this structure with the hoe.");
        }
        if plot.irrigator {
            return (tool == Tool::Hoe)
                .then_some(tool)
                .ok_or("An irrigator stands here. Lift it with the hoe.");
        }
        if plot.cover.is_some() {
            return (tool == Tool::Hoe)
                .then_some(tool)
                .ok_or("Something grows here. Lift it with the hoe.");
        }
        self.can_plant(bed, tool)?;
        let refusal = match tool {
            Tool::Hoe if plot.tilled => "Already tilled.",
            Tool::Water | Tool::Seed(_) if !plot.tilled => "Till it with the hoe first.",
            Tool::Water | Tool::Seed(_) if plot.ready() => "Ripe. Pick it with the basket.",
            Tool::Water if plot.moisture >= SOAKED => "This soil is soaked.",
            Tool::Water if self.can == 0 => "The can is empty. Refill it at the water tower.",
            Tool::Seed(_) if plot.thirsty() => "Water it with the can.",
            Tool::Seed(_) if plot.crop.is_some() => "Watered. Sleep to let it grow.",
            Tool::Seed(seed) if self.market.seeds[seed as usize] == 0 => {
                "Buy more seeds at the farm stand."
            }
            Tool::Harvest if plot.crop.is_none() => "Nothing to pick here.",
            Tool::Harvest if !plot.ready() => "Not ripe yet.",
            Tool::Irrigator if self.irrigators == 0 => "Buy an irrigator at the farm stand.",
            Tool::Irrigator if plot.crop.is_some() => "Harvest this bed first.",
            Tool::Irrigator if raised(bed) => "Set irrigators in the ground, not in a planter.",
            Tool::Mulch if self.mulch_stock() == 0 => "Cut grass or gather kelp.",
            Tool::Mulch if !plot.tilled => "Till it with the hoe first.",
            Tool::Mulch if plot.mulched => "Already mulched.",
            _ => return Ok(tool),
        };
        Err(refusal)
    }

    /// Takes `tool` in hand.
    pub(super) fn hold(&mut self, tool: Tool) {
        if tool == Tool::Irrigator && self.irrigators == 0 {
            self.message = "Buy an irrigator at the farm stand.";
            return;
        }
        if super::habitat::Cover::of(tool).is_some_and(|cover| self.in_stock(cover) == 0) {
            self.message = "Buy more at the farm stand.";
            return;
        }
        if tool == Tool::Mulch && self.mulch_stock() == 0 {
            self.message = "Cut grass or gather kelp.";
            return;
        }
        self.tool = Tool::index(tool);
        self.message = match tool {
            Tool::Seed(seed) => {
                self.seed = seed;
                seed.strain().in_hand
            }
            _ => "",
        };
    }

    /// Sends the farmer to use what is in hand on `bed`, or just to walk there.
    pub(super) fn order(&mut self, bed: usize, from: Vec2) {
        self.target = bed;
        match self.use_of(bed) {
            Ok(tool) => {
                let Some(stand) = sides(bed, from)
                    .into_iter()
                    .find(|side| self.walk(from, *side))
                else {
                    self.message = "Clear a way in first.";
                    return;
                };
                self.message = "";
                self.job = Some(Job {
                    bed,
                    tool,
                    weeding: matches!(
                        self.plots[bed].obstacle,
                        Some(Obstacle::Weeds | Obstacle::TallGrass | Obstacle::Thicket)
                    ),
                    chopping: matches!(
                        self.plots[bed].obstacle,
                        Some(Obstacle::Tree | Obstacle::Trunk | Obstacle::Stump | Obstacle::Log)
                    ),
                    stand,
                    elapsed: None,
                    landed: false,
                    dealt: 0,
                });
            }
            Err(message) => {
                self.job = None;
                sides(bed, from)
                    .into_iter()
                    .find(|side| self.walk(from, *side));
                self.message = message;
            }
        }
    }

    /// Moves the job along, returning the step that just took effect.
    pub(super) fn advance_job(&mut self, position: Vec2, dt: f32) -> Option<(Tool, usize)> {
        let mut job = self.job?;
        let Some(elapsed) = job.elapsed else {
            if position.distance(job.stand) <= ARRIVED {
                job.elapsed = Some(0.0);
                self.job = Some(job);
            }
            return None;
        };
        let motion = motion(job.tool, job.weeding, job.chopping);
        let mut elapsed = elapsed + dt;
        let mut done = None;
        let lands = motion.lands_after();
        let more = self.plots[job.bed]
            .obstacle
            .filter(|_| job.tool == Tool::Hoe)
            // A better hoe needs fewer swings.
            .map(|kind| {
                (
                    kind,
                    kind.swings()
                        .saturating_sub(self.gear.clearing_tier())
                        .max(1),
                )
            })
            .filter(|&(_, swings)| job.dealt + 1 < swings);
        if !job.landed && elapsed >= lands {
            if let Some((kind, _)) = more {
                // Told once, as the blow passes; then the swing is wound up again.
                if elapsed - dt < lands {
                    self.struck = Some((job.bed, kind));
                }
                if elapsed >= lands + FOLLOW {
                    job.dealt += 1;
                    elapsed = WIND;
                }
            } else {
                job.landed = true;
                self.target = job.bed;
                self.tend_area(job.tool);
                done = Some((job.tool, job.bed));
            }
        }
        job.elapsed = Some(elapsed);
        self.job = (elapsed < motion.seconds()).then_some(job);
        done
    }

    /// Stepping away drops a walk, or the tail of a finished swing.
    pub(super) fn interrupt_job(&mut self) {
        if self
            .job
            .is_some_and(|job| job.elapsed.is_none() || job.landed || job.dealt > 0)
        {
            self.job = None;
        }
        self.path.clear();
        self.errand = None;
    }

    pub(crate) fn is_working(&self) -> bool {
        self.job
            .is_some_and(|job| job.elapsed.is_some() && !job.landed)
    }

    pub(crate) fn acting(&self) -> Option<Acting> {
        self.job.and_then(|job| {
            Some(Acting {
                tool: job.tool,
                weeding: job.weeding,
                chopping: job.chopping,
                elapsed: job.elapsed?,
            })
        })
    }

    /// What the job under way is clearing, if anything.
    pub(super) fn job_obstacle(&self) -> Option<Obstacle> {
        self.job.and_then(|job| self.plots[job.bed].obstacle)
    }

    #[cfg(test)]
    pub(super) fn arrive_at_work(&mut self) {
        let stand = self.job.expect("a job to walk to").stand;
        self.advance_job(stand, 0.0);
    }

    pub(crate) fn walk_goal(&self) -> Option<Vec3> {
        if self.job.is_some_and(|job| job.elapsed.is_some()) {
            return None;
        }
        let next = self.path.last().copied();
        next.or(self.job.map(|job| job.stand))
            .map(|at| Vec3::new(at.x, 0.0, at.y))
    }

    /// Whether the walk goes on past the next waypoint, so there is no need to slow for it.
    pub(crate) fn walks_on(&self) -> bool {
        self.path.len() > 1
    }

    pub(super) fn job_bed(&self) -> Option<usize> {
        self.job.map(|job| job.bed)
    }

    pub(super) fn work_label(&self) -> &'static str {
        let Some(job) = self.job else {
            return match self.use_of(self.target) {
                Ok(Tool::Hoe) if self.plots[self.target].fixture.is_some() => "Lift structure",
                Ok(Tool::Hoe) if self.plots[self.target].irrigator => "Lift irrigator",
                Ok(Tool::Hoe) if self.plots[self.target].cover.is_some() => "Lift planting",
                Ok(Tool::Flowers) => "Plant wildflowers",
                Ok(Tool::Hedge) => "Plant hedge",
                Ok(Tool::Irrigator) => "Place irrigator",
                Ok(Tool::Mulch) => "Mulch bed",
                Ok(Tool::Hoe) => self.plots[self.target]
                    .obstacle
                    .map_or("Till bed", |o| o.action()),
                Ok(Tool::Seed(_)) => "Plant seed",
                Ok(Tool::Water) => "Water bed",
                Ok(Tool::Harvest) => "Harvest",
                Err(_) => "Work bed",
            };
        };
        if job.elapsed.is_none() {
            return "Walking to bed";
        }
        match job.tool {
            Tool::Hoe if self.plots[self.target].obstacle.is_some() => "Clearing",
            Tool::Hoe => "Tilling",
            Tool::Seed(_) | Tool::Flowers | Tool::Hedge => "Planting",
            Tool::Water => "Watering",
            Tool::Harvest => "Harvesting",
            Tool::Irrigator => "Setting up",
            Tool::Mulch => "Mulching",
        }
    }

    /// The bed being worked, for the farmer to turn toward.
    pub(crate) fn work_focus(&self) -> Option<Vec3> {
        self.job.filter(|job| job.elapsed.is_some()).map(|job| {
            let center = plot_center(job.bed);
            Vec3::new(center.x, 0.0, center.y)
        })
    }

    /// Selects the bed just ahead of a walking farmer.
    pub(super) fn aim(&mut self, position: Vec3, forward: Vec3) {
        let probe = horizontal(position + forward * 0.45);
        let Some(center) = super::bed_at(grid::cell_at(probe - super::PLOT_ORIGIN)) else {
            return;
        };
        let near = std::iter::once(center)
            .chain(super::neighbours(center))
            .filter(|bed| self.has_bed(*bed))
            .map(|bed| (bed, plot_center(bed).distance(probe)))
            .filter(|(_, distance)| *distance < 0.7)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((bed, _)) = near {
            self.target = bed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::farm::Crop;

    fn work(farm: &mut Farm, bed: usize) -> Option<(Tool, usize)> {
        farm.order(bed, Vec2::ZERO);
        // The walk may bend round a rock first; arrive where the job itself is done.
        let stand = farm.job?.stand;
        farm.advance_job(stand, 0.0);
        let mut done = None;
        while farm.job.is_some() {
            done = farm.advance_job(stand, 0.1).or(done);
        }
        done
    }

    #[test]
    fn a_tool_with_nothing_to_do_gives_way_to_the_beds_chore() {
        let mut farm = Farm::default();
        farm.plots[4] = Plot::default();
        farm.tool = Tool::index(Tool::Water);
        assert_eq!(farm.use_of(4), Ok(Tool::Hoe));
        farm.plots[4].tilled = true;
        farm.plots[4].crop = Some(Crop::Radish);
        farm.tool = Tool::index(Tool::Seed(Crop::Radish));
        assert_eq!(farm.use_of(4), Ok(Tool::Water));
        farm.plots[4].growth = Crop::Radish.days();
        assert_eq!(farm.use_of(4), Ok(Tool::Harvest));
        farm.plots[4] = Plot {
            irrigator: true,
            ..Plot::default()
        };
        farm.tool = Tool::index(Tool::Water);
        assert!(farm.use_of(4).is_err());
    }

    #[test]
    fn the_thing_in_hand_takes_a_bed_from_grass_to_basket() {
        let mut farm = Farm::default();
        let seed = Tool::Seed(Crop::Radish);
        for tool in [Tool::Hoe, seed, Tool::Water] {
            farm.hold(tool);
            assert_eq!(work(&mut farm, 4), Some((tool, 4)));
        }
        farm.hold(Tool::Harvest);
        assert_eq!(work(&mut farm, 4), None);
        farm.sleep();
        farm.hold(Tool::Water);
        assert_eq!(work(&mut farm, 4), Some((Tool::Water, 4)));
        farm.sleep();
        let plants = u32::from(farm.plots[4].count());
        farm.hold(Tool::Harvest);
        assert_eq!(work(&mut farm, 4), Some((Tool::Harvest, 4)));
        assert_eq!(farm.harvest[0], plants);
        // The second morning, Kenji is waiting for some of it.
        assert_eq!(farm.objective(), "Deliver an order");
        farm.errands = Default::default();
        assert_eq!(farm.objective(), "Sell at the farm stand");
        let coins = farm.market.coins;
        let value = farm.basket_value();
        farm.sell_basket();
        assert_eq!(u64::from(farm.market.coins - coins), value);
        assert_eq!(farm.objective(), "Plant a seed");
    }

    #[test]
    fn kelp_mulch_holds_moisture_for_one_night() {
        let mut farm = Farm::default();
        farm.hold(Tool::Mulch);
        assert_ne!(farm.tool, Tool::index(Tool::Mulch));
        farm.finds.kelp = 1;
        farm.hold(Tool::Hoe);
        work(&mut farm, 4);
        farm.hold(Tool::Water);
        work(&mut farm, 4);
        farm.hold(Tool::Mulch);
        assert_eq!(work(&mut farm, 4), Some((Tool::Mulch, 4)));
        assert_eq!((farm.finds.kelp, farm.tool), (0, Tool::index(Tool::Hoe)));
        farm.sleep();
        assert_eq!(farm.plots[4].moisture, crate::farm::SOAKED);
        farm.sleep();
        assert!(farm.plots[4].moisture < crate::farm::SOAKED);
    }

    #[test]
    fn nothing_changes_until_the_farmer_arrives_and_swings() {
        let mut farm = Farm::default();
        farm.order(4, Vec2::ZERO);
        farm.advance_job(Vec2::ZERO, 1.0);
        farm.advance_job(Vec2::ZERO, 1.0);
        assert!(!farm.plots[4].tilled && farm.acting().is_none());
        farm.interrupt_job();
        assert!(farm.job.is_none());
    }

    #[test]
    fn a_tree_takes_three_swings_before_it_is_down() {
        let mut farm = Farm::default();
        farm.plots[4].obstacle = Some(Obstacle::Tree);
        farm.hold(Tool::Hoe);
        farm.order(4, Vec2::ZERO);
        let stand = farm.job.unwrap().stand;
        farm.advance_job(stand, 0.0);
        let mut blows = 0;
        while farm.job.is_some() {
            farm.advance_job(stand, 0.05);
            blows += u32::from(farm.struck.take().is_some());
        }
        // Two that shake it, and the third fells it.
        assert_eq!(blows, 2);
        assert_eq!(farm.plots[4].obstacle, Some(Obstacle::Trunk));
    }

    #[test]
    fn every_action_lands_inside_its_clip() {
        for tool in Tool::ALL {
            for (weeding, chopping) in [(false, false), (true, false), (false, true)] {
                let motion = motion(tool, weeding, chopping);
                assert!(motion.start < motion.impact && motion.impact < motion.end);
            }
        }
    }
}
