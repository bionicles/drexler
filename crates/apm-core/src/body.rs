//! One permanent shell and its replaceable assemblies. SI throughout.
//! Mass bins integrate products/car.rs at 10 mm in studies/mend/body/body.py.
//! Counts, cuts, equal splits within bins and screw sizes are design choices.

use crate::{
    MaterialId,
    crash::{BRAKE, HIGH, JOLT, LADEN, OFFSET, YAW},
    material::MATERIALS,
    strategy::latch::LOAD_FACTOR,
};
use MaterialId::*;
use std::f64::consts::PI;

const DENSITY: f64 = MATERIALS[Frame as usize].density;
/// Shell without its fittings, kg.
pub const SHELL: f64 = 310.328102 + 153.1538225;
/// Six replaceable guards, 0.4 m² each. Reserve 1.25 mm solid
/// equivalent for tiles, sliding sleeves and backing (body/guard.py).
const GUARDS: f64 = 6. * 0.4 * 0.00125 * DENSITY;
/// One spare position per assembly, including its fasteners.
pub struct Part {
    /// Name on the rack.
    pub name: &'static str,
    /// Main material, for sorting only.
    pub kind: MaterialId,
    /// Number fitted.
    pub count: usize,
    /// Total mass without screws, kg.
    pub kg: f64,
    /// Fasteners on each part.
    pub screws: usize,
    /// Diameter at the root, m.
    pub root: f64,
}

const fn part(name: &'static str, kind: MaterialId, count: usize, kg: f64, screws: usize, mm: f64) -> Part {
    Part { name, kind, count, kg, screws, root: mm / 1000. }
}

/// The wheel comes with its shaft and hub. The two harnesses include their connectors.
pub const PARTS: &[Part] = &[
    part("Wheel", Tread, 4, 76.706767, 6, 9.),
    part("Door", Skin, 4, 26.500991, 6, 6.),
    part("Bonnet", Skin, 1, 19.4692335, 6, 10.),
    part("Boot", Skin, 1, 9.157981, 6, 7.),
    part("Glazing", Window, 6, 177.6428275, 8, 10.),
    part("Motor", Motor, 4, 143.424, 8, 10.),
    part("Battery", Battery, 6, 357.2064, 8, 13.),
    part("Controls and sensors", Computer, 1, 24.096, 6, 10.),
    part("Harness", Conductor, 2, 2.7486, 4, 4.),
    part("Seat", Cushion, 2, 4.44432, 10, 15.),
    part("Lamp", Lamp, 3, 8.7280965, 4, 6.),
    part("Brake bank", Frame, 2, BRAKE.mass(), 16, 24.),
    part("Guard", Skin, 6, GUARDS, 6, 4.),
];

/// Nominal stress under the jack. Retain nine tenths after seating (trial).
pub const PRELOAD: f64 = 140e6;

impl Part {
    /// Fastener, two receivers and locking cap. The shank is 3 diameters
    /// long, heads 2 wide and 0.9 deep, sockets 2.5 outside and 1.5 inside.
    pub const fn hardware(&self) -> f64 {
        let volume = PI / 4.
            * self.root
            * self.root
            * self.root
            * (3. + 2. * 0.9 * 4. + 2. * (2.5 * 2.5 - 1.5 * 1.5) + 0.25 * 4.);
        self.screws as f64 * volume * DENSITY
    }

    /// Inertia per surviving screw. Bound yaw by translation plus angular
    /// acceleration times the corner radius (OpenStax 2016, University
    /// Physics I, https://openstax.org/books/university-physics-volume-1/pages/10-7-newtons-second-law-for-rotation).
    /// Allow twice mean load for eccentricity. Brake thrust acts directly.
    pub fn demand(&self) -> f64 {
        let peak = BRAKE.force() * HIGH * JOLT / BRAKE.friction;
        let radius = 1.95_f64.hypot(0.90);
        let acceleration = (peak / CAR).max(peak / 2. * (1. / CAR + OFFSET * radius / YAW));
        let passenger = if self.kind == Cushion { (LADEN - CAR) / self.count as f64 } else { 0. };
        let inertia = acceleration * (self.kg / self.count as f64 + self.hardware() + passenger);
        // On a three-g bump the rear axle takes the larger reaction.
        // Moments about the front axle, then equal left and right.
        // Grid centre and axle spacing from weigh_car.py at 10 mm.
        let rear = 3. * super::strategy::grip::G * LADEN * (1. + 0.081517 / 1.30) / 4.;
        let force = match self.kind {
            Frame => inertia + peak / 2.,
            Tread => inertia.max(rear),
            _ => inertia,
        };
        LOAD_FACTOR * 2. * force / (self.screws - 1) as f64
    }
}

const fn sum() -> (f64, usize, f64) {
    let (mut mass, mut screws, mut i, mut hardware) = (SHELL, 0, 0, 0.);
    while i < PARTS.len() {
        let p = &PARTS[i];
        mass += p.kg;
        hardware += p.count as f64 * p.hardware();
        screws += p.count * p.screws;
        i += 1;
    }
    (mass + hardware, screws, hardware)
}
/// Complete car before passengers, kg.
pub const CAR: f64 = sum().0;
/// Fasteners to undo for full service.
pub const SCREWS: usize = sum().1;
/// Extra mass outside the sampled geometry, kg.
pub const EXTRA: f64 = sum().2 + GUARDS + BRAKE.mass();

/// Parallel heads if a jack takes half a second and turns at ten revolutions per second.
pub fn drivers(seconds: f64) -> usize {
    let turns = (seconds / (0.5 + 0.25 / 10.)) as usize;
    if turns == 0 { usize::MAX } else { SCREWS.div_ceil(turns) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{joint::DIAMOND_MODULUS, strategy::latch::grown_face};

    #[test]
    fn one_fewer_driver_runs_out_of_time() {
        for seconds in [crate::factory::GARAGE_PERIOD, crate::Factory::stocked().stage(0).period] {
            let n = drivers(seconds);
            let time = |heads: usize| SCREWS.div_ceil(heads) as f64 * (0.5 + 1. / 40.);
            assert!(time(n) <= seconds && (n == 1 || time(n - 1) > seconds));
        }
    }

    #[test]
    fn wheels_carry_the_road_reaction_even_with_one_screw_out() {
        let wheel = PARTS.iter().find(|p| p.kind == Tread).unwrap();
        let load = wheel.demand() * (wheel.screws - 1) as f64 / (2. * LOAD_FACTOR);
        let both_axles = 3. * LADEN * crate::strategy::grip::G;
        assert!(4. * load > both_axles && 2. * load < both_axles);
    }

    #[test]
    fn a_missing_screw_leaves_compression_and_a_shear_path() {
        let limit = grown_face(1.).strength_with_edge_flaw(3e-6, DIAMOND_MODULUS);
        for p in PARTS {
            let area = PI * (p.root / 2.).powi(2);
            let stress = p.demand() / area;
            // External tension adds a fifth to the shank load. Fitted
            // shoulder in shear. Jack removed before loading. Mohr circle
            // (Roylance 2001 https://web.mit.edu/course/3/3.11/www/modules/trans.pdf).
            let half = (PRELOAD + 0.2 * stress) / 2.;
            let root = 2. * (half + half.hypot(4. * stress / 3.));
            assert!(stress < 0.9 * PRELOAD && root < limit, "{}", p.name);
        }
    }
}
