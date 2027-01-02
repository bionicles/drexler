//! Acetylene stays in the lock. Only checked strips cross the wall.
use crate::{
    body::CAR,
    material::Element,
    mill::{self, DIAMOND, SORTER, STAGES, TILES},
    units::{DALTON, K_B, T_ROOM},
};
use std::f64::consts::{PI, TAU};

/// Supply pressure upstream of the lock, Pa.
pub const PRESSURE: f64 = 1e5;
/// Mass of a molecule of acetylene, kg; and of the two carbon atoms in it. Some hydrogen stays in the caps.
pub(crate) const MOLECULE: f64 = CARBON + 2.0 * Element::H.weight() * DALTON;
pub(crate) const CARBON: f64 = 2.0 * Element::C.weight() * DALTON;
/// Molecules a second that it takes to make blocks of `mass` kilograms in `seconds`.
pub fn molecules(mass: f64, seconds: f64) -> f64 {
    mass / CARBON / seconds
}

/// Room that the acetylene for so many kilograms of carbon takes up at a pressure and at so many °C, m³.
pub fn volume(carbon: f64, pressure: f64, celsius: f64) -> f64 {
    molecules(carbon, 1.0) * K_B * (celsius + 273.15) / pressure
}

/// Molecules that a square metre of the wall behind the mills needs in a second, if they make a car's blocks in a day.
pub fn flux_a_day() -> f64 {
    let [_, height, width] = crate::Factory::demo().chamber;
    molecules(CAR * crate::carbon::DIAMOND_C, crate::mill::DAY) / (height * width)
}

/// Pitch from the stage geometry, m. See apm-geom/src/mill.rs.
pub(crate) const BAY: f64 = 6.4 / 3_u32.pow(17) as f64;
/// A mill takes up so much of the wall, m. 1.6 nanometres of each side are walls of its own.
pub(crate) const PLACE: [f64; 2] = [0.5 * BAY, 30.2e-9];

/// One rigid strip across the drum. One head for each tile across a block.
pub const HEADS: f64 = TILES[1];
/// Along the drum axis and along the guide, m. Clearances in apm-md/data/printing.txt.
pub const ROW: f64 = mill::TILE * DIAMOND * std::f64::consts::FRAC_1_SQRT_2;
/// Strip spacing along the guide, m.
pub const PITCH: f64 = 3.0 * DIAMOND;
/// Two lanes side by side. Allow twelve lattice cells for heads, guides and support.
pub const HEIGHT: f64 = 12.0 * DIAMOND;
/// Mills sharing a guide pair.
pub const BANK: f64 = 4.0;
pub(crate) const TRACK: f64 = HEIGHT * PLACE[1] / BANK;
/// Reserve one fiftieth of the wall for solid heat paths.
pub const POSTS: f64 = 1.0 / 50.0;

/// Heads per second per mill, with the guide full.
pub const fn capacity() -> f64 {
    crate::exhaust::PASSAGE.speed / PITCH * HEADS / BANK
}

/// Stray molecules per mill per second. Every one costs a block.
pub const STRAYS: f64 = 0.05;

/// Trial dose at 300 K. Three hits in a hundred stick to a target of ten square angstroms.
/// No direct measurement. See apm-md/data/printing.txt.
pub const DOSE: f64 = 10.0; // Pa
/// Exposure time in seconds.
pub const FILL: f64 = 0.025; // s
/// Target per head, m².
pub const AREA: f64 = 10e-20; // m²
/// Assumed sticking fraction.
pub const STICK: f64 = 0.03;
/// Allow one head in a thousand with a wrong product, in addition to residual H.
pub const WRONG: f64 = 0.001;
/// Share of faulty heads passing inspection.
pub const BLIND: f64 = 1e-6;

/// Hits per head during the dose. Hertz (1882), https://doi.org/10.1002/andp.18822531002.
pub fn hits(pressure: f64) -> f64 {
    pressure * AREA * FILL / (TAU * MOLECULE * K_B * T_ROOM).sqrt()
}

/// Every impurity hit spoils the head, even after filling. Use the fastest listed gas, H₂.
pub fn poison(hits: f64) -> f64 {
    let dirt = SORTER.balance(STAGES)[1];
    let ratio = (MOLECULE / (MOLECULE - CARBON)).sqrt();
    -(-hits * ratio * dirt / (1.0 - dirt)).exp_m1()
}

/// Reject the whole strip if any head fails inspection. Under independent faults
/// the conditional chance for one accepted head is the same as for one tested alone.
pub fn loading(pressure: f64) -> [f64; 2] {
    let n = hits(pressure);
    let empty = (-STICK * n).exp();
    let bad = 1.0 - (1.0 - crate::exhaust::RESIDUE) * (1.0 - empty) * (1.0 - WRONG);
    let pass = 1.0 - bad * (1.0 - BLIND);
    [pass.powf(HEADS), bad * BLIND / pass + poison(n)]
}

/// Geometry and flow for the separate gas-feed illustration only.
pub const PLACES: usize = 27;
/// Gas speed in the illustration only.
pub fn speed_a_day() -> f64 {
    RIBS.speed(flux_a_day())
}
/// Dimensions for the gas-feed illustration, m.
pub struct Ribs {
    /// Inside.
    pub wide: f64,
    /// From one to the next, up and down and sideways.
    pub apart: f64,
    /// Through the film, and through the walls on both sides.
    pub long: f64,
}

/// Those behind our mills.
pub const RIBS: Ribs = Ribs { wide: 2e-6, apart: 20e-6, long: 23e-6 };

impl Ribs {
    /// Share of the wall that they take up.
    pub fn share(&self) -> f64 {
        0.25 * PI * (self.wide / self.apart).powi(2)
    }
    /// How fast the gas goes through them, m/s, if so many molecules a second are needed behind a square metre of wall.
    pub fn speed(&self, flux: f64) -> f64 {
        flux * K_B * T_ROOM / PRESSURE / self.share()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{energy, exhaust as e, units::EV};

    #[test]
    fn check_each_load_before_printing() {
        let density = DOSE / (K_B * T_ROOM);
        let speed = (8. * K_B * T_ROOM / (PI * MOLECULE)).sqrt();
        let n = density * speed * AREA * FILL / 4.;
        assert!((hits(DOSE) / n - 1.).abs() < 1e-12);
        let [pass, bad] = loading(DOSE);
        assert!(pass * e::RESERVE >= 1.);
        assert!(bad < mill::mistakes_allowed(mill::MAX_PAIRS) / mill::STEPS_PER_PAIR);
        assert!(loading(0.)[1] > 0.999);
        assert!(poison(n * 2.) < 2. * poison(n));
        // A permanent poison hit anywhere on a strip costs all its heads.
        assert!((1.0 - poison(n)).powf(HEADS * e::CYCLES) > 0.99);
        assert!(mill::yield_after(mill::MAX_PAIRS, bad) > 0.99);
    }

    #[test]
    fn every_pair_has_a_head_and_a_way_back() {
        let line = crate::twin::Line::demo();
        let reading = line.forecast(1.);
        let kg = line.feed(reading).solid[0];
        let ceiling = |heat: bool| {
            let (mut lo, mut hi) = (0., if heat { line.heat * 2. } else { 1e-6 });
            for _ in 0..45 {
                let mid = (lo + hi) * 0.5;
                let trial = if heat {
                    crate::twin::Line { heat: mid, ..line }
                } else {
                    crate::twin::Line { faulty: mid, ..line }
                };
                if trial.bottleneck().1 >= 1. {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            lo
        };
        let (bad_max, heat_max) = (ceiling(false), ceiling(true));
        assert!(line.faulty < bad_max && line.heat < heat_max);
        assert!(crate::twin::Line { faulty: 2. * bad_max, ..line }.forecast(1.).cars < 1.);
        let [_, h, w] = crate::Factory::demo().chamber;
        let count = mill::mills([h, w]) * line.walls;
        let through = molecules(kg, mill::DAY);
        let peak = reading.traffic * capacity();
        let gross = mill::BLOCK_PAIRS / mill::seconds_per_block(reading.tools);
        assert!((gross * count * line.pace(reading.scrap) / through - 1.).abs() < 1e-9);
        assert!(peak > gross && peak <= capacity());
        let [left, pressure, _] = e::cycle(8192);
        let [pass, bad] = loading(DOSE);

        let step = mill::CONTACT / reading.tools;
        let limit = mill::mistakes_allowed(mill::MAX_PAIRS) / mill::STEPS_PER_PAIR;
        let air = crate::carbon::FromAir::of(kg / crate::carbon::DIAMOND_C);
        let fans = air.cooling.map(|watts| crate::heat::Cooler::default().pairs(watts));
        let summary = serde_json::json!({
            "bad_max":bad_max,"heat_max":heat_max,"warm":e::WARM,"cold":e::PASSAGE.long/e::PASSAGE.speed,
            "slip":energy::SLIDING,"residue":e::residue(),"stray_rate":line.leak,"width":PLACE[1],"height":HEIGHT,
            "ideal":STICK,"risk":BLIND,"speed":e::PASSAGE.speed,"gas":poison(hits(DOSE)),
            "budget":energy::TRANSPORT*CARBON/EV,"seating":energy::INDEXING*CARBON/EV,"index":e::INDEX,"kg":kg,"face":h*w*line.walls,
            "mills":count,"through":through,"peak":peak,"gross":gross,"rate":reading.tools,"scrap":reading.scrap,
        });
        let cycle = serde_json::json!({
            "cars":line.bottleneck().1,"pressure":pressure,"left":left,"pass":pass,"bad":bad,
            "stray":e::escaped(0.),"flow":e::pumped()*kg/mill::DAY,"feed":line.feed(reading).raw,
            "power":(energy::HEAT-energy::REACTION)*kg/mill::DAY,"wall":crate::heat::WALL*kg/mill::DAY,
            "circuit":e::CIRCUIT,"hot":e::HOT_HOURS,"area":e::PASSAGE.share(through),"pitch":PITCH,"row":ROW,
            "atoms":e::ATOMS,"caps":e::CAPS,"back":e::BACK,"temp":e::HOT,"dose":DOSE,"hits":hits(DOSE),
        });
        let checks = serde_json::json!({
            "hold":e::HOLD,"bind":e::BINDING/EV,"limit":limit,"step":step,
            "barrier":mill::overcome(step,limit,mill::MILLS_AT[0])/EV,"water":reading.water[1],
            "pump":e::mouths()*kg/mill::DAY,"lock":e::LOCK,"fill":FILL,"visits":energy::FREED,
            "heat":energy::HEAT,"spare":e::RESERVE,"track":TRACK*count,"slides":capacity(),
            "fans":fans,"air":air.electricity/mill::DAY,"heads":e::inventory(through),
            "wrong":WRONG,"occupied":e::RESIDUE,"stages":mill::STAGES,"ntu":e::NTU,
        });
        let sizes = serde_json::json!({
            "bare":1.-mill::SURPLUS,"n":HEADS,"bank":BANK,"max_pairs":mill::MAX_PAIRS,
            "calm":e::PASSAGE.long,"hot_mill":mill::MILLS_AT[1],"t_room":T_ROOM,
            "h_out":line.feed(reading).hydrogen,"h_caps":line.feed(reading).solid[1],
            "strip_limit":line.limits()[0].1,"cold_mill":mill::MILLS_AT[0],
            "control":mill::HANDLE,"mill":mill::LONG_BELT,"per_block":mill::BLOCK_PAIRS,
            "sort":SORTER.balance(STAGES),"slow":e::TRIES-0.5e13,"arrival":reading.water[0],
            "advances":crate::gaps::between_drums(),"mass":CAR,"tools":mill::TOOLS.map(|tool|tool.stiffness),
        });
        // The study reads these inputs without copying the design constants.
        println!("PRINT [{summary},{cycle},{checks},{sizes}]");
    }
}
