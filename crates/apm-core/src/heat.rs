//! Getting the heat out (C45): machinery in thin slabs, with water flowing between them.
//!
//! The ledger counts reaction heat and purchased work separately. The sheet heaters,
//! sorter and compressors have their own coolers outside the wall.

use serde::Serialize;

use crate::{
    carbon::{Balance, Feed},
    energy::{EXTERNAL, HEAT},
    mill, supply,
};

/// Heat reaching the water at the mills, J/kg.
pub const WALL: f64 = HEAT - EXTERNAL;

/// Share of a mill's volume that is solid; the rest is room to move.
pub(crate) const FILL: f64 = 0.3;
/// Density of diamond, kg/m³.
pub(crate) const DIAMOND_DENSITY: f64 = 3510.0;
/// Specific heat of diamond at room temperature, J/(kg·K).
pub(crate) const DIAMOND_HEAT: f64 = 510.0;

/// Water at about 300 K: heat capacity by volume, J/(m³·K).
pub(crate) const WATER_HEAT: f64 = 4.17e6;
/// Its thermal conductivity, W/(m·K).
const WATER_CONDUCTIVITY: f64 = 0.61;
/// Its viscosity at 50 °C, Pa·s.
const WATER_VISCOSITY: f64 = 0.55e-3;
/// Heat it takes to evaporate it, J/kg.
const WATER_LATENT: f64 = 2.43e6;
/// Nusselt number of smooth flow between two plates that both give off heat evenly.
const NUSSELT: f64 = 8.235;

/// Mass of mill in a cubic metre of machinery, kg.
pub const MILL_DENSITY: f64 = FILL * DIAMOND_DENSITY;

/// Heat given off by a cubic metre of mills at full speed, W.
pub fn power_density() -> f64 {
    WALL * MILL_DENSITY / mill::self_mass_time()
}

/// Average heat load of making `mass` kilograms of blocks in `seconds`, W.
pub fn load(mass: f64, seconds: f64) -> f64 {
    HEAT * mass / seconds
}

/// Water that takes up so many watts and gets `warmer` by so many kelvin, m³/s.
pub fn stream(watts: f64, warmer: f64) -> f64 {
    watts / (WATER_HEAT * warmer)
}

/// How many times as many mills as in a factory that makes one car a day would make one every `seconds`, each with a wall and
/// a film of water of its own.
pub fn walls_for(seconds: f64) -> f64 {
    DAY / seconds
}

/// How much warmer the water gets behind the mills that make a car's blocks in a day, K.
pub fn warming_a_day() -> f64 {
    let [_, height, width] = crate::Factory::demo().chamber;
    Jacket::behind([height, width], crate::plan::CAR, DAY).warming()
}

/// How often a car can be built out of used blocks, if this share of them has to be replaced and the mills make a car's worth
/// of blocks in a day, s.
pub fn pace_with_used(replaced: f64) -> f64 {
    DAY * replaced
}

const DAY: f64 = 86_400.0;

/// What the heat of a factory could do instead of warming the air.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Uses {
    /// Homes that it keeps warm, over the year.
    pub homes: f64,
    /// Fresh water from the sea, m³ a day.
    pub water: f64,
    /// Heat for each kilogram of carbon dioxide that holds the carbon of what was built, J.
    pub for_carbon: f64,
    /// Electricity that an engine would make of it, W.
    pub electricity: f64,
}

impl Uses {
    /// Heat that filters need to let go of a kilogram of carbon dioxide from the air, at about 100 °C, J: from the best of
    /// those that a review lists (Prats-Salvado and others, 2024) to one that was measured (Oak Ridge, 2023).
    pub const CAPTURE: [f64; 2] = [2.9e6, 7.0e6];

    /// Of making `mass` kilograms of blocks, all of it carbon, in `seconds`, with water that leaves at `hot` °C.
    pub fn of(mass: f64, seconds: f64, hot: f64) -> Self {
        /// Heat that 6,900 Danish homes get in a year from a data centre in Odense, shared among them, J.
        const HOME: f64 = 100e6 * 3.6e6 / 6_900.0;
        const YEAR: f64 = 365.25 * DAY;
        /// Distilling sea water takes 2.4 MJ for each kilogram, and the same heat can do it again at every 2.5 degrees or so, down to 30 °C.
        const ONCE: f64 = 2.4e9;
        let again = ((hot - 30.0) / 2.5).clamp(1.0, 14.0);
        /// Small engines for lukewarm heat get about half of what is possible.
        const OF_CARNOT: f64 = 0.5;
        const OUTSIDE: f64 = 293.0;
        let watts = WALL * mass / seconds;
        // Integrate the Carnot factor over the cooling stream, down to the inlet.
        let inlet = mill::MILLS_AT[0];
        let rise = (hot + 273.15 - inlet).max(0.0);
        let mean = if rise > 0.0 { rise / (rise / inlet).ln_1p() } else { inlet };
        Self {
            homes: watts * YEAR / HOME,
            water: watts * DAY / (ONCE / again),
            for_carbon: WALL / Balance::new([1.0, 0.0], Feed::Air).dioxide[0],
            electricity: watts * OF_CARNOT * (1.0 - OUTSIDE / mean),
        }
    }
}

/// Water that a cooling tower has to evaporate for each kilogram of blocks, kg.
pub fn water_evaporated() -> f64 {
    HEAT / WATER_LATENT
}

/// How far water flows along the wall behind the mills before fresh water takes its place, m, and how fast, m/s.
pub const FILM: [f64; 2] = [3e-3, 2.0];
/// Design clearance between the water plates, m.
pub const GAP: f64 = 20e-6;

/// Parallel heat paths through thin walls and solid posts. Assumed effective
/// conductivities in W/(m K), including scattering at the surface.
pub fn conducts() -> f64 {
    let [high, wide] = supply::PLACE;
    let thin = 1.6e-9 * (high + wide) * mill::mills([1., 1.]);
    thin * 7.0 + supply::POSTS * 50.0
}

/// A film of water behind a wall that gives off heat, as on the back of the whole factory. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Jacket {
    /// Heat that crosses a square metre of the wall, W.
    pub flux: f64,
    /// Thickness of the film.
    pub gap: f64,
    /// How far the water flows along the wall before it is replaced by cold water.
    pub length: f64,
    /// Average speed of the water, m/s.
    pub speed: f64,
}

impl Jacket {
    /// For a factory whose back wall is so wide and high, and that makes the blocks for `mass` kilograms in `seconds`.
    pub fn behind([height, width]: [f64; 2], mass: f64, seconds: f64) -> Self {
        Self { flux: WALL * mass / (seconds * height * width), gap: GAP, length: FILM[0], speed: FILM[1] }
    }

    /// How much warmer the water is when it leaves than when it came, K.
    pub fn warming(&self) -> f64 {
        self.flux * self.length / (WATER_HEAT * self.gap * self.speed)
    }

    /// How much warmer the wall is than the water next to it, on average, K. Only one side of the film is heated.
    pub fn film(&self) -> f64 {
        const NUSSELT_ONE_SIDED: f64 = 5.385;
        self.flux * 2.0 * self.gap / (NUSSELT_ONE_SIDED * WATER_CONDUCTIVITY)
    }

    /// How much hotter the far end of the mills is than the wall, K, if they are `depth` metres deep. They give off heat evenly all
    /// the way.
    pub fn inside(&self, depth: f64) -> f64 {
        self.flux * depth / (2.0 * conducts())
    }

    /// Speed of the water `across` the film (0 at the hot wall, 1 at the other), as a multiple of the average.
    pub fn flow(across: f64) -> f64 {
        6.0 * across * (1.0 - across)
    }

    /// How warm the water is `across` the film, from 1 at the hot wall to 0 at the other. Solves heat conduction across
    /// smooth flow: the curvature of the temperature is [`Self::flow`], and no heat crosses the far wall.
    pub fn warmth(across: f64) -> f64 {
        let x = across;
        (0.5 - x + x.powi(3) - 0.5 * x.powi(4)) / 0.5
    }
}

/// What brings water to a [`Jacket`] and takes it away: channels behind it, side by side, every other one for cold water. Each
/// feeds the film above it and the film below. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Manifold {
    /// The film that they feed.
    pub jacket: Jacket,
    /// How long a channel is from the end where water comes in to where no more is left.
    pub long: f64,
    /// How high and how deep it is.
    pub across: [f64; 2],
}

impl Manifold {
    /// Channels across the whole wall, into which water comes from both sides. Size both headers for the farthest film.
    pub fn behind(jacket: Jacket, wide: f64) -> Self {
        Self { jacket, long: 0.5 * wide, across: [0.7 * jacket.length, 0.075] }
    }

    /// Pressure that drives the water through a film, Pa. The ribs that bring the gas stand in its way.
    pub fn through_film(&self) -> f64 {
        const AROUND_RIBS: f64 = 1.8;
        AROUND_RIBS * 12.0 * WATER_VISCOSITY * self.jacket.speed * self.jacket.length / self.jacket.gap.powi(2)
    }

    /// Water that enters a channel, m³/s.
    fn enters(&self) -> f64 {
        2.0 * self.jacket.speed * self.jacket.gap * self.long
    }

    /// Pressure lost along a channel, Pa. Less and less water flows in it, so integrate (1 − x)^1.75 over the length. Friction is
    /// that of turbulent flow between smooth walls (Blasius).
    pub fn along(&self) -> f64 {
        const DENSITY: f64 = 997.0;
        let [high, deep] = self.across;
        let speed = self.enters() / (high * deep);
        let hydraulic = 2.0 * high * deep / (high + deep);
        let reynolds = DENSITY * speed * hydraulic / WATER_VISCOSITY;
        let friction = (0.316 / reynolds.powf(0.25)).max(96.0 / reynolds);
        (friction * self.long / hydraulic / if reynolds < 4000.0 { 2.0 } else { 2.75 } + 1.0)
            * 0.5
            * DENSITY
            * speed
            * speed
    }

    /// Estimated fractional spread with supply and return at the same edge. Junction losses need measuring.
    pub fn uneven(&self) -> f64 {
        2.0 * self.along() / self.through_film()
    }

    /// Power of the pump for a wall so high, W.
    pub fn pumping(&self, high: f64) -> f64 {
        let films = high / self.jacket.length;
        (self.through_film() + 2.0 * self.along()) * self.jacket.speed * self.jacket.gap * 2.0 * self.long * films
    }
}

/// What gives the heat to the air outside: fans that draw air through pipes with fins, in which the water flows.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Cooler {
    /// How warm the air is, that comes and that goes, °C.
    pub air: [f64; 2],
    /// Fans, and how wide each of them is, m.
    pub fans: (u32, f64),
}

impl Default for Cooler {
    /// Outside the factory, on a hot day.
    fn default() -> Self {
        Self { air: [30.0, 45.0], fans: (2, 1.24) }
    }
}

impl Cooler {
    /// Whole pairs for a design speed of at most 10 m/s.
    pub fn pairs(&self, watts: f64) -> f64 {
        (self.draught(watts) / 10.0).ceil()
    }

    /// How fast the air has to flow through the fans to take away so many watts, m/s.
    pub fn draught(&self, watts: f64) -> f64 {
        /// Heat capacity of air by volume, J/(m³·K).
        const AIR: f64 = 1.15e3;
        let (count, wide) = self.fans;
        let area = f64::from(count) * std::f64::consts::PI * 0.25 * wide * wide;
        watts / (AIR * (self.air[1] - self.air[0])) / area
    }
}

/// Machinery between two channels of cooling water. Lengths in metres.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Slab {
    /// Thickness of the machinery.
    pub thickness: f64,
    /// How well it conducts heat, W/(m·K).
    pub conductivity: f64,
    /// Width of a channel.
    pub gap: f64,
    /// Length of a channel, from where cold water comes in to where warm water leaves.
    pub length: f64,
    /// Speed of the water, m/s.
    pub speed: f64,
}

impl Default for Slab {
    /// Conducts no better than glass: moving parts touch in few places. Solid diamond does two thousand times better.
    fn default() -> Self {
        Self { thickness: 20e-6, conductivity: 1.0, gap: 20e-6, length: 0.5e-3, speed: 2.0 }
    }
}

/// How much warmer than the incoming water things get at the hottest place, in three steps. All K.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rise {
    /// The water itself, by the time it leaves.
    pub water: f64,
    /// From the water to the wall of the slab.
    pub film: f64,
    /// From the wall to the middle of the slab.
    pub inside: f64,
}

impl Rise {
    /// The three together.
    pub fn total(&self) -> f64 {
        self.water + self.film + self.inside
    }
}

impl Slab {
    /// Heat crossing a square metre of wall per kelvin, W.
    fn film(&self) -> f64 {
        NUSSELT * WATER_CONDUCTIVITY / (2.0 * self.gap)
    }

    /// Heat that the water over a square metre of wall takes up per kelvin, J. Two walls share a channel.
    fn water_capacity(&self) -> f64 {
        0.5 * self.gap * WATER_HEAT
    }

    /// The steady state, if every cubic metre gives off `power` watts.
    pub fn rise(&self, power: f64) -> Rise {
        let half = 0.5 * self.thickness;
        let flux = power * half;
        Rise {
            water: flux * self.length / (self.water_capacity() * self.speed),
            film: flux / self.film(),
            inside: flux * half / (2.0 * self.conductivity),
        }
    }

    /// Pressure that drives the water through, Pa.
    pub fn pressure(&self) -> f64 {
        12.0 * WATER_VISCOSITY * self.length * self.speed / (self.gap * self.gap)
    }

    /// Power for pumping, as a share of the heat carried away.
    pub fn pumping(&self, power: f64) -> f64 {
        self.pressure() * self.gap * self.speed / (power * self.thickness * self.length)
    }
}

/// Temperatures in half a slab and in the water beside it, above that of the incoming water, K.
#[derive(Clone, Debug)]
pub struct Field {
    slab: Slab,
    across: usize,
    along: usize,
    /// For each place along the channel: the slab from its middle to its wall, and then the water.
    kelvin: Vec<f64>,
    /// Heat given off, and heat that has left with the water, since the start, J per metre of slab.
    given: f64,
    carried: f64,
}

impl Field {
    /// Everything as cold as the incoming water, in `across` × `along` cells.
    pub fn new(slab: Slab, across: usize, along: usize) -> Self {
        assert!(across > 0 && along > 0);
        Self { slab, across, along, kelvin: vec![0.0; (across + 1) * along], given: 0.0, carried: 0.0 }
    }

    /// Lets `seconds` pass while every cubic metre gives off `power` watts. Fully implicit, so any step is stable,
    /// and what one cell loses another gains.
    pub fn step(&mut self, seconds: f64, power: f64) {
        let Slab { conductivity, length, speed, .. } = self.slab;
        let (dx, dz) = (0.5 * self.slab.thickness / self.across as f64, length / self.along as f64);
        // Heat that a cell holds per kelvin, and that crosses between neighbours per kelvin and second. All per
        // square metre of wall.
        let solid = MILL_DENSITY * DIAMOND_HEAT * dx / seconds;
        let water = self.slab.water_capacity() / seconds;
        let inner = conductivity / dx;
        let wall = 1.0 / (1.0 / self.slab.film() + 0.5 * dx / conductivity);
        let flow = self.slab.water_capacity() * speed / dz;

        let n = self.across;
        let link = |cell: usize| if cell + 1 == n { wall } else { inner };
        let mut upstream = 0.0;
        let mut sweep = vec![(0.0, 0.0); n];
        for column in self.kelvin.chunks_exact_mut(n + 1) {
            // Each cell is tied to the next one out, so one sweep out and one back in solve the column.
            let mut before = (0.0, 0.0);
            for cell in 0..n {
                let from = if cell == 0 { 0.0 } else { link(cell - 1) };
                let own = solid + link(cell) + from * (1.0 - before.0);
                let source = solid * column[cell] + power * dx + from * before.1;
                before = (link(cell) / own, source / own);
                sweep[cell] = before;
            }
            let own = water + flow + wall * (1.0 - before.0);
            column[n] = (water * column[n] + flow * upstream + wall * before.1) / own;
            for cell in (0..n).rev() {
                column[cell] = sweep[cell].0 * column[cell + 1] + sweep[cell].1;
            }
            upstream = column[n];
        }
        self.given += power * 0.5 * self.slab.thickness * length * seconds;
        self.carried += self.slab.water_capacity() * speed * upstream * seconds;
    }

    /// Temperature at `depth` (0 in the middle of the slab, 1 at its wall) and `along` (0 where water enters, 1 where
    /// it leaves), K above the incoming water.
    pub fn slab_at(&self, depth: f64, along: f64) -> f64 {
        let cell = |share: f64, cells: usize| ((share * cells as f64) as usize).min(cells - 1);
        self.kelvin[cell(along, self.along) * (self.across + 1) + cell(depth, self.across)]
    }

    /// Temperature of the water at `along`, K above the incoming water.
    pub fn water_at(&self, along: f64) -> f64 {
        let column = ((along * self.along as f64) as usize).min(self.along - 1);
        self.kelvin[column * (self.across + 1) + self.across]
    }

    /// The hottest place, K above the incoming water.
    pub fn hottest(&self) -> f64 {
        self.kelvin.iter().copied().fold(0.0, f64::max)
    }

    /// Heat given off so far that is neither still here nor gone with the water, as a share of all of it. Should be
    /// zero but for rounding.
    pub fn unaccounted(&self) -> f64 {
        let (dx, dz) = (0.5 * self.slab.thickness / self.across as f64, self.slab.length / self.along as f64);
        let held = |column: &[f64]| {
            let (water, solid) = column.split_last().expect("a column has at least the water");
            solid.iter().sum::<f64>() * MILL_DENSITY * DIAMOND_HEAT * dx + water * self.slab.water_capacity()
        };
        let held: f64 = self.kelvin.chunks_exact(self.across + 1).map(held).sum::<f64>() * dz;
        (self.given - self.carried - held) / self.given
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs a field until nothing changes any more.
    fn settled(slab: Slab, power: f64) -> Field {
        let mut field = Field::new(slab, 40, 200);
        for _ in 0..4000 {
            field.step(5e-6, power);
        }
        field
    }

    #[test]
    fn the_simulation_agrees_with_the_closed_form() {
        let (slab, power) = (Slab::default(), power_density());
        let (field, rise) = (settled(slab, power), slab.rise(power));
        assert!((field.water_at(1.0) / rise.water - 1.0).abs() < 0.01, "{} {rise:?}", field.water_at(1.0));
        assert!((field.hottest() / rise.total() - 1.0).abs() < 0.01, "{} {rise:?}", field.hottest());
    }

    #[test]
    fn no_heat_is_lost_or_invented_on_the_way() {
        let mut field = Field::new(Slab::default(), 12, 30);
        for step in 0..500 {
            // On and off, so that it is never steady.
            field.step(2e-6, if step / 100 % 2 == 0 { power_density() } else { 0.0 });
            assert!(field.unaccounted().abs() < 1e-9, "{}", field.unaccounted());
        }
    }

    #[test]
    fn c45_thin_slabs_stay_cool_and_thick_ones_do_not() {
        let power = power_density();
        let thin = Slab::default();
        assert!(thin.rise(power).total() < 70.0, "{:?}", thin.rise(power));
        assert!(thin.pumping(power) < 0.01, "{}", thin.pumping(power));
        // A solid millimetre of the same machinery would destroy itself.
        let thick = Slab { thickness: 1e-3, ..thin };
        assert!(thick.rise(power).inside > 5000.0, "{:?}", thick.rise(power));
    }

    /// Mass of the car in the tour, kg.
    use crate::plan::CAR;

    #[test]
    fn c45_a_day_is_easy_and_thirty_seconds_is_a_power_station() {
        assert!((load(CAR, DAY) * DAY / (load(CAR, 30.0) * 30.0) - 1.).abs() <= 2. * f64::EPSILON);
        assert!(water_evaporated() * WATER_LATENT > crate::energy::DRIVE);
    }

    /// What the narrator says about a car every half minute, and about used blocks.
    #[test]
    fn speed_comes_from_stock_and_from_used_blocks() {
        assert!((2800.0..3000.0).contains(&walls_for(30.0)), "almost three thousand walls");
        let plate = Jacket::behind([3.2, 3.9], CAR, DAY);
        let headers = Manifold::behind(plate, 3.9);
        // Stacking the same plates behind one another also stacks the water channels.
        let length = walls_for(30.0) * (mill::LONG_BELT + GAP + headers.across[1]);
        assert!(length > crate::store::DEEP);
        let river = stream(load(CAR, 30.0), 50.0);
        assert!(river * 50.0 * WATER_HEAT >= 0.999 * load(CAR, 30.0), "a river: {river} m³/s");
        // With as many bad blocks as the narrator says, two in a hundred, it is a car every half hour. The last scene shows one
        // every 140 seconds from each machine, in real time.
        assert!((28.0..30.0).contains(&(pace_with_used(0.02) / 60.0)));
        assert!((137.0..147.0).contains(&pace_with_used(1.0 / 610.0)));
    }

    /// What the narrator says.
    #[test]
    fn the_water_carries_away_the_load() {
        let jacket = Jacket::behind([3.2, 3.9], CAR, DAY);
        let flow = jacket.gap * jacket.speed * 3.2 * 3.9 / jacket.length;
        assert!((flow / stream(WALL * CAR / DAY, warming_a_day()) - 1.0).abs() < 1e-9);
    }

    /// The narrator says that the heat could warm more than a thousand homes, or catch the carbon for the next car.
    #[test]
    fn the_heat_is_worth_something() {
        let uses = Uses::of(CAR, DAY, 45.0 + warming_a_day());
        println!("wall uses {uses:?}");
        assert!(uses.homes > 1000.0, "{} homes", uses.homes);
        assert!(uses.water < WALL * CAR / 2.4e9 * 14.0, "{} m³", uses.water);
        assert!(uses.for_carbon > Uses::CAPTURE[1]);
        assert!(uses.electricity < WALL * CAR / DAY * (1.0 - 293.0 / mill::MILLS_AT[0]), "{} W", uses.electricity);
        // The slower the water flows, the warmer it leaves: here, at more than 95 °C if it comes at 25.
        let slow = Jacket { speed: 0.08, ..Jacket::behind([3.2, 3.9], CAR, DAY) };
        assert!(slow.warming() > 95.0 - 25.0, "{} K", slow.warming());
    }

    /// A square metre of a cooker's plate gives off about 70 kilowatts.
    #[test]
    fn the_wall_gives_off_more_than_two_cookers() {
        let jacket = Jacket::behind([3.2, 3.9], CAR, 86_400.0);
        let plate = 1800.0 / (std::f64::consts::PI * 0.09 * 0.09);
        assert!(jacket.flux > 2.0 * plate, "{}", jacket.flux / plate);
    }

    #[test]
    fn water_gets_to_every_film_and_heat_into_the_air() {
        let jacket = Jacket::behind([3.2, 3.9], CAR, 86_400.0);
        let manifold = Manifold::behind(jacket, 3.9);
        assert!(manifold.through_film() > 2.0 * manifold.along());
        assert!(manifold.uneven() < 0.1, "{} of it is lost on the way", manifold.uneven());
        let pump = manifold.pumping(3.2);
        assert!(pump < 0.02 * load(CAR, DAY), "{pump} W");
        println!("headers spread {}, hydraulic {pump} W", manifold.uneven());
        // Size both fan banks for the air route.
        let watts = crate::carbon::FromAir::of(CAR).cooling;
        let fan = Cooler::default();
        for heat in watts {
            let pairs = fan.pairs(heat);
            assert!(fan.draught(heat / pairs) <= 10.0 && fan.draught(heat / (pairs - 1.0)) > 10.0);
        }
    }

    #[test]
    fn the_film_behind_the_factory_warms_as_much_as_the_narrator_says() {
        let jacket = Jacket::behind([3.2, 3.9], CAR, 86_400.0);
        assert!(jacket.warming() < jacket.inside(mill::LONG_BELT));
        assert!(jacket.film() < 2.8, "{} K", jacket.film());
        let inside = jacket.inside(mill::BELT);
        // Heat crossing each slice rises from zero at the tip to full flux at the water.
        let layers = mill::LAYERS as usize;
        let integrated: f64 = (0..layers)
            .map(|i| {
                let flow = jacket.flux * (i as f64 + 0.5) / mill::LAYERS;
                flow * (mill::BELT / mill::LAYERS) / conducts()
            })
            .sum();
        assert!((inside / integrated - 1.).abs() < 1e-12);
        assert!(jacket.gap < 50e-6, "thinner than a hair");
    }

    #[test]
    fn the_temperature_across_the_film_solves_the_equation_for_it() {
        let h = 1e-3;
        for n in 1..20 {
            let x = f64::from(n) / 20.0;
            let bend = (Jacket::warmth(x + h) - 2.0 * Jacket::warmth(x) + Jacket::warmth(x - h)) / (h * h);
            assert!((0.5 * bend - Jacket::flow(x)).abs() < 1e-5, "at {x}");
        }
        assert!((Jacket::warmth(0.0), Jacket::warmth(1.0)) == (1.0, 0.0));
        assert!(
            (Jacket::warmth(1.0) - Jacket::warmth(1.0 - h)).abs() / h < 0.01,
            "heat leaves through the far wall"
        );
        // As much water passes as at the average speed.
        let sum: f64 = (0..1000).map(|n| Jacket::flow((f64::from(n) + 0.5) / 1000.0)).sum();
        assert!((sum / 1000.0 - 1.0).abs() < 1e-5);
    }
}
