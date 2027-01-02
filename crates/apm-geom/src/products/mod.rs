//! Things to build. Each product is one function that returns painted solids and where to cut them.
//!
//! To add one, write a function returning a [`Product`] and list it in [`Product::catalogue`].

mod car;
pub use car::service_surfaces;
mod chip;
mod drone;
mod factory;
mod house;
mod humanoid;
mod rocket;

use apm_core::store;
use glam::Vec3;

use crate::{
    blocks::BlockGrid,
    shape::{Aabb, Shape, Solid, layered},
};

/// Length, height and width of the space that a chamber has for its product, relative to the length of the chamber.
pub const ENVELOPE: Vec3 = Vec3::new(3.9 / 6.4, 0.30, 0.34);
/// The longest that one of its 27 parts may be, in the same units. Feeders cut each part in three again and again, so all smaller
/// blocks are as long for their rows as this one.
const PART: f32 = (store::PITCH as f32 - PUSHED) / 3.0;
/// Room that each block leaves in its row for the plate that pushes it, and for the feet of that.
const PUSHED: f32 = 0.020;

/// A design the factory can make.
#[derive(Clone)]
pub struct Product {
    /// Stable identifier.
    pub id: &'static str,
    /// Name shown to people.
    pub name: &'static str,
    /// Disjoint solids in metres: x is the exit direction, y is up, and the ground is y = 0.
    pub solids: Vec<Solid>,
    /// Outer box, m.
    pub bounds: Aabb,
    /// How the last stage's parts divide it.
    pub grid: BlockGrid,
    /// What turns when it drives.
    pub wheels: Vec<Wheel>,
}

/// A wheel. It turns about an axis across the direction in which the product drives.
#[derive(Clone)]
pub struct Wheel {
    /// All that turns lies in here, and nothing else.
    pub room: Shape,
    /// A point on its axis, m.
    pub axle: Vec3,
    /// How far that is above the ground, m.
    pub radius: f32,
}

impl Product {
    /// Assembles a product; `cuts` are the inner cut positions along each axis.
    fn new(id: &'static str, name: &'static str, solids: Vec<Solid>, cuts: [&[f32]; 3]) -> Self {
        let solids = layered(solids);
        let bounds = solids.iter().fold(Aabb::EMPTY, |all, solid| all.union(solid.shape.bounds()));
        let grid = BlockGrid::new(std::array::from_fn(|a| [&[bounds.min[a]], cuts[a], &[bounds.max[a]]].concat()));
        Self { id, name, solids, bounds, grid, wheels: Vec::new() }
    }

    /// The same on wheels.
    fn on(self, wheels: Vec<Wheel>) -> Self {
        Self { wheels, ..self }
    }

    /// Every product, the book's car first.
    pub fn catalogue() -> Vec<fn() -> Self> {
        vec![
            car::car,
            humanoid::humanoid,
            chip::chip,
            drone::drone,
            house::house,
            rocket::rocket,
            factory::factory,
        ]
    }

    /// Longest side, m.
    pub fn length(&self) -> f32 {
        self.bounds.size().max_element()
    }

    /// How much it is shrunk to fit the chamber that makes it, in lengths of the chamber for each metre.
    pub fn scale(&self) -> f32 {
        let longest = self.grid.cells().map(|at| self.grid.cell(at).size().x).fold(0.0, f32::max);
        (ENVELOPE / self.bounds.size()).min_element().min(PART / longest)
    }
}

/// Smoothly interpolated curve through `(x, y)` knots (monotone cubic, so it never overshoots).
fn curve(knots: &'static [(f32, f32)]) -> impl Fn(f32) -> f32 + Send + Sync + Copy {
    move |x| {
        let last = knots.len() - 1;
        if x <= knots[0].0 {
            return knots[0].1;
        }
        if x >= knots[last].0 {
            return knots[last].1;
        }
        let i = knots.partition_point(|knot| knot.0 <= x) - 1;
        let secant = |i: usize| (knots[i + 1].1 - knots[i].1) / (knots[i + 1].0 - knots[i].0);
        let slope = |i: usize| match i {
            0 => secant(0),
            i if i == last => secant(last - 1),
            i if secant(i - 1) * secant(i) <= 0.0 => 0.0,
            i => 2.0 / (1.0 / secant(i - 1) + 1.0 / secant(i)),
        };
        let h = knots[i + 1].0 - knots[i].0;
        let t = (x - knots[i].0) / h;
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * knots[i].1
            + (t3 - 2.0 * t2 + t) * h * slope(i)
            + (3.0 * t2 - 2.0 * t3) * knots[i + 1].1
            + (t3 - t2) * h * slope(i + 1)
    }
}

/// Farther than any product reaches, m.
const FAR: f32 = 100.0;

/// Everywhere that the coordinate along `axis` (a unit basis vector) is between two values, for
/// painting and trimming.
fn slab(axis: Vec3, from: f32, to: f32) -> Shape {
    let across = (Vec3::ONE - axis) * FAR;
    Shape::new(Aabb { min: axis * from - across, max: axis * to + across }, move |p| {
        let along = p.dot(axis);
        (from - along).max(along - to)
    })
}

/// Shorthand for a point.
const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Moves solids and their decals together.
fn placed(solids: Vec<Solid>, place: impl Fn(Shape) -> Shape) -> Vec<Solid> {
    let place_one = |solid: Solid| Solid {
        shape: place(solid.shape),
        paint: solid.paint,
        decals: solid.decals.into_iter().map(|(region, paint)| (place(region), paint)).collect(),
    };
    solids.into_iter().map(place_one).collect()
}

/// Ellipsoid on the origin with the given half-axes.
fn ellipsoid(radii: Vec3) -> Shape {
    let deepest = radii.min_element();
    Shape::new(Aabb::centered(Vec3::ZERO, radii), move |p| {
        let (level, slope) = ((p / radii).length(), (p / (radii * radii)).length());
        // First-order distance; it means nothing near the centre, so never claim to be deeper than possible.
        if level < 0.1 { -deepest } else { (level * (level - 1.0) / slope).max(-deepest) }
    })
}

/// Solid of revolution around the x axis between `ends`. `radius(x)` may slope by up to about 1 and is
/// nowhere more than `widest`.
fn revolved(ends: [f32; 2], widest: f32, radius: impl Fn(f32) -> f32 + Send + Sync + 'static) -> Shape {
    let bounds = Aabb { min: v(ends[0], -widest, -widest), max: v(ends[1], widest, widest) };
    Shape::new(bounds, move |p| {
        let across = p.y.hypot(p.z) - radius(p.x);
        across.max(ends[0] - p.x).max(p.x - ends[1])
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use apm_core::{
        Factory,
        body::CAR,
        material::Element,
        mill,
        plan::{BuildPlan, Design},
        schedule::{CREW, Pace, Schedule},
        twin::shelves::NEEDS,
        units::DALTON,
    };
    use glam::{IVec3, UVec3};

    use super::*;
    use crate::{Detail, blocks::volumes};

    /// A feeder chamber is a third as big, with a little room to spare.
    const FEEDER_ENVELOPE: f32 = 0.38;

    fn each(check: impl Fn(Product)) {
        Product::catalogue().into_iter().for_each(|make| check(make()));
    }

    #[test]
    fn products_travel_lengthwise_and_stand_on_the_ground() {
        each(|product| {
            let (id, size) = (product.id, product.bounds.size());
            assert!(product.bounds.min.y.abs() < 1e-3 * size.x, "{id} floats: {:?}", product.bounds);
            assert_eq!(size.max_element(), size.x, "{id} is longest sideways: {size}");
            // Shrunk to fit, it still uses at least two thirds of the length there is.
            let scale = product.scale();
            assert!(scale * size.x > 0.66 * ENVELOPE.x, "{id} is too short for its size: {size}");
        });
    }

    #[test]
    fn all_27_parts_fit_the_chambers_that_make_them() {
        each(|product| {
            assert_eq!(product.grid.counts(), UVec3::splat(3), "{}", product.id);
            let scale = product.scale();
            for at in product.grid.cells() {
                let share = scale * product.grid.cell(at).size() / ENVELOPE;
                assert!(share.max_element() < FEEDER_ENVELOPE, "{} part {at} takes {share}", product.id);
                assert!(
                    3.0 * share.x * ENVELOPE.x < store::PITCH as f32 - 0.99 * PUSHED,
                    "{} part {at} is too long",
                    product.id
                );
            }
        });
    }

    #[test]
    fn the_car_is_as_long_as_its_chamber_allows() {
        assert!((Product::catalogue()[0]().scale() * 6.4 - 1.0).abs() < 1e-5);
    }

    #[test]
    fn products_are_made_of_real_materials() {
        each(|product| {
            let step = product.length() / 100.0;
            let counted: f64 = volumes(&product.solids, step).iter().map(|(_, volume)| volume).sum();
            let mut samples = 0;
            for solid in &product.solids {
                let bounds = solid.shape.bounds();
                let n = (bounds.size() / step).ceil().as_uvec3();
                samples += (0..n.element_product())
                    .map(|i| {
                        bounds.min + (UVec3::new(i % n.x, i / n.x % n.y, i / (n.x * n.y)).as_vec3() + 0.5) * step
                    })
                    .filter(|&p| solid.shape.distance(p) < 0.0)
                    .count();
            }
            let share = counted / (samples as f64 * f64::from(step).powi(3));
            assert!(share > 0.9, "{}: only {share:.2} is material", product.id);
        });
    }

    /// What the narrator and the list of gaps say about the car, and about the shelves that hold its blocks.
    #[test]
    fn the_car_weighs_and_takes_as_much_as_we_say() {
        let car = Product::catalogue()[0]();
        let weigh = |samples: f32| {
            let volumes = volumes(&car.solids, car.length() / samples);
            let volumes = volumes.into_iter().map(|(material, volume)| (material, volume, None)).collect();
            BuildPlan::new(&Design { name: car.id.into(), length: car.length().into(), volumes }, Factory::demo())
        };
        let [rough, fine] = [130.0, 200.0].map(weigh);
        assert!((rough.mass / fine.mass - 1.0).abs() < 0.02, "{} or {} kg", rough.mass, fine.mass);
        assert!((fine.mass / CAR - 1.0).abs() < 0.025, "{} kg", fine.mass);
        // Every block comes out of 27 cubed pieces from a mill, or would, if it were solid.
        let piece = 2.0 * mill::BLOCK_PAIRS * Element::C.weight() * DALTON;
        let filled = (fine.mass - apm_core::body::EXTRA) / (fine.trays * 27f64.powi(3) * piece);
        assert!((filled / mill::FILLED - 1.0).abs() < 0.03, "{filled}");
        let deep = store::depth(&Factory::demo(), fine.trays);
        assert!((0.93..=1.0).contains(&(deep / store::DEPTH)), "{deep} m");
    }

    /// The blocks of one shelf go to places all over the car: in every chamber on their way, a hatch serves three cells in turn,
    /// often at different heights. So this follows the hatches from chamber to chamber, down to pieces of a centimetre.
    #[test]
    fn some_shelves_need_far_more_blocks_than_others() {
        const DEPTH: u32 = 4;
        let schedule = Schedule::new(3, &CREW, |_| Pace { reach: 0.4, carry: 1.4, back: 1.0 });
        let served = |hatch: usize, delivery: usize| {
            let task = schedule.tasks.iter().find(|task| (task.hatch, task.delivery) == (hatch, delivery));
            let cell = task.expect("three from every hatch").cell as u32;
            UVec3::new(cell % 3, cell / 3 % 3, cell / 9)
        };
        let car = Product::catalogue()[0]();
        let is_solid = |p: Vec3| car.solids.iter().any(|solid| solid.shape.distance(p) < 0.0);
        let place = |shelf: usize, block: usize| {
            let digits = (0..DEPTH).map(|depth| (shelf / 9usize.pow(depth) % 9, block / 3usize.pow(depth) % 3));
            let last = digits.fold(None, |outer: Option<Aabb>, (hatch, delivery)| {
                let cell = served(hatch, delivery);
                Some(outer.map_or_else(
                    || car.grid.cell(cell),
                    |outer| {
                        let size = outer.size() / 3.0;
                        let min = outer.min + cell.as_vec3() * size;
                        Aabb { min, max: min + size }
                    },
                ))
            });
            last.expect("some chambers").center()
        };
        let blocks = 3usize.pow(DEPTH);
        let share = |shelf: usize| {
            (0..blocks).filter(|block| is_solid(place(shelf, *block))).count() as f64 / blocks as f64
        };
        let mut needs: Vec<f64> = (0..9usize.pow(DEPTH)).map(share).collect();
        needs.sort_by(f64::total_cmp);
        let found: [f64; 21] = std::array::from_fn(|n| needs[n * (needs.len() - 1) / 20]);
        let off = found.iter().zip(NEEDS).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        assert!(off < 0.03, "{found:.3?}");
    }

    #[test]
    fn every_part_is_one_piece() {
        let broken: Vec<String> = Product::catalogue()
            .into_iter()
            .map(|make| make())
            .flat_map(|product| {
                let lumps = |at| (at, lumps(&product, at));
                let broken: Vec<_> =
                    product.grid.cells().map(lumps).filter(|(_, lumps)| lumps.len() > 1).collect();
                broken.into_iter().map(move |(at, lumps)| format!("{} {at}: {lumps:.3?}", product.id))
            })
            .collect();
        assert!(broken.is_empty(), "parts fall apart:\n{}", broken.join("\n"));
    }

    /// Size and centre of each separate lump in a part, by flood fill: a part you can pick up has one.
    fn lumps(product: &Product, at: UVec3) -> Vec<(i32, Vec3)> {
        const N: i32 = 30;
        let cell = product.grid.cell(at);
        let step = cell.size() / N as f32;
        let solid = |i: IVec3| {
            let p = cell.min + (i.as_vec3() + 0.5) * step;
            let near = 0.35 * step.max_element();
            product.solids.iter().any(|s| s.shape.bounds().distance(p) < near && s.shape.distance(p) < near)
        };
        let mut open: HashSet<IVec3> =
            (0..N.pow(3)).map(|i| IVec3::new(i % N, i / N % N, i / (N * N))).filter(|&i| solid(i)).collect();
        let mut lumps = Vec::new();
        while let Some(&seed) = open.iter().next() {
            let (mut stack, mut size, mut sum) = (vec![seed], 0, IVec3::ZERO);
            open.remove(&seed);
            while let Some(i) = stack.pop() {
                size += 1;
                sum += i;
                for step in [IVec3::X, IVec3::Y, IVec3::Z] {
                    stack.extend([i + step, i - step].into_iter().filter(|n| open.remove(n)));
                }
            }
            lumps.push((size, cell.min + sum.as_vec3() / size as f32 * step));
        }
        lumps
    }

    #[test]
    fn most_parts_are_not_empty() {
        each(|product| {
            let count = product.grid.blocks(&product.solids, Detail::full(product.length() / 65.0), 0.0).count();
            assert!((18..=27).contains(&count), "{}: {count} parts", product.id);
        });
    }
}
