//! Sample the car in delivery order. Each hatch keeps its own stock.
//! The fresh-car estimate allows two trips for each surplus batch.
//! The dock replay uses local replacements.

use serde::Serialize;
use std::sync::LazyLock;

use crate::{Factory, factory::GARAGE_PERIOD, store};

/// Share of the places in the car that a shelf serves where it has to deliver a block: the least, and then what so many
/// twentieths of all shelves do not exceed. Counted on the car's shape by a test in `apm-geom`, along the order in which arms
/// take the parts: a shelf serves places all over the car.
pub const NEEDS: [f64; 21] = [
    0.000, 0.123, 0.160, 0.198, 0.222, 0.235, 0.259, 0.284, 0.296, 0.321, 0.346, 0.358, 0.383, 0.407, 0.432,
    0.444, 0.469, 0.519, 0.568, 0.630, 0.790,
];

// Same four splits as apm-geom/src/products/mod.rs. Each occupied centre
// represents one batch of like parts. The order of the outer deliveries
// changes slowest, since a feeder runs three times in one parent cycle.
const LEVELS: u32 = 4;
const SIDE: usize = 3usize.pow(LEVELS);
/// Independently stocked rows behind the wall.
pub(crate) const HATCHES: usize = SIDE * SIDE;

#[derive(Clone, Copy, Debug)]
pub(super) struct Part {
    pub kind: crate::MaterialId,
    pub slot: usize,
    pub mass: f64,
}

pub(super) struct Orders {
    pub rows: Vec<Vec<Part>>,
    pub busiest: usize,
    total: usize,
}

pub(super) static ORDERS: LazyLock<Orders> = LazyLock::new(|| {
    // scripts/sample_shelves.rs records volumes and materials at the cell centres.
    let (sizes, runs) = include_str!("car.rle").split_once('\n').unwrap();
    let volumes: Vec<f64> = sizes.split_whitespace().map(|n| n.parse().unwrap()).collect();
    let mut grid = Vec::with_capacity(SIDE.pow(3));
    let mut count = 0;
    for byte in runs.bytes().filter(|b| !b.is_ascii_whitespace()) {
        if byte.is_ascii_digit() {
            count = count * 10 + usize::from(byte - b'0');
        } else {
            grid.extend(std::iter::repeat_n(byte, count));
            count = 0;
        }
    }
    assert_eq!(grid.len(), SIDE.pow(3));
    let mut cells = [[0; 3]; 9];
    for task in crate::Schedule::stocked().tasks {
        cells[task.hatch][task.delivery] = task.cell;
    }
    let mut rows = vec![Vec::new(); HATCHES];
    let (mut mass, mut total) = (0.0, 0);
    for (hatch, row) in rows.iter_mut().enumerate() {
        for slot in 0..SIDE {
            let mut index = 0;
            let mut outer = 0;
            for d in 0..LEVELS {
                let cell = cells[hatch / 9usize.pow(d) % 9][slot / 3usize.pow(LEVELS - 1 - d) % 3];
                if d == 0 {
                    outer = cell;
                }
                index = index * 3 + cell % 3 + SIDE * (cell / 3 % 3 + SIDE * (cell / 9));
            }
            if grid[index] != b'.' {
                let m = crate::material::MATERIALS[usize::from(grid[index] - b'A')];
                let weight = volumes[outer] * m.fill * m.density;
                row.push(Part { kind: m.id, slot, mass: weight });
                mass += weight;
                total += 1;
            }
        }
    }
    for p in rows.iter_mut().flatten() {
        p.mass /= mass;
    }
    let busiest = (0..rows.len()).max_by_key(|&i| rows[i].len()).unwrap();
    Orders { rows, busiest, total }
});

/// What happens to an order.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Order {
    /// Share of the shelves that run empty before the car is done.
    pub empty: f64,
    /// First unfilled delivery, seconds into the film period.
    pub first: Option<f64>,
}

/// How deep a shelf has to be if it delivers a block for every place that it serves, m.
pub fn fullest() -> f64 {
    let factory = Factory::demo();
    let hatches = f64::from(factory.ratio).powi(2 * factory.stages as i32);
    store::depth(&factory, hatches * f64::from(factory.ratio).powi(factory.stages as i32))
}

/// A car from shelves that are all `depth` metres deep, and full at the start.
pub fn order(depth: f64) -> Order {
    let room = (depth / fullest() * SIDE as f64 + 1e-9).floor() as usize;
    let missed = ORDERS.rows.iter().filter_map(|row| row.get(room).map(|p| p.slot));
    let first = missed.clone().min().map(|slot| slot as f64 / SIDE as f64 * GARAGE_PERIOD);
    Order { empty: missed.count() as f64 / ORDERS.rows.len() as f64, first }
}

/// Mean and mean excess above a uniform allocation of places.
fn mean_and_astray() -> [f64; 2] {
    let mean = ORDERS.total as f64 / ORDERS.rows.len() as f64;
    let excess: f64 = ORDERS.rows.iter().map(|row| (row.len() as f64 - mean).max(0.0)).sum();
    [mean / SIDE as f64, excess / ORDERS.total as f64]
}

/// How much more the arms have to do for a car of new blocks, as a share of the work for the car itself, so that all mills can
/// work alike: what is astray goes up through all stages, and down again.
pub fn evening_out() -> f64 {
    static EXTRA: LazyLock<f64> = LazyLock::new(|| 2.0 * mean_and_astray()[1]);
    *EXTRA
}

/// How many times as fast as on average the mills behind the busiest shelf would have to work if nobody evened the shelves out.
pub fn busiest() -> f64 {
    (ORDERS.rows[ORDERS.busiest].len() as f64 / SIDE as f64) / mean_and_astray()[0]
}

/// The least depth with which no shelf runs empty, if all are equally deep, m.
pub fn deepest() -> f64 {
    (ORDERS.rows[ORDERS.busiest].len() as f64 / SIDE as f64) * fullest()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{DEEP, DEPTH};

    /// What the list of gaps says about the stockroom.
    #[test]
    fn a_car_s_worth_of_blocks_is_not_enough_if_all_shelves_are_equal() {
        assert!((3.9..4.2).contains(&fullest()), "{} m", fullest());
        let even = order(DEPTH);
        println!(
            "equal shelves {even:?}, two {:?}, busiest {} of {}, {} parts, depth {}, extra {}",
            order(DEEP),
            ORDERS.busiest,
            ORDERS.rows.len(),
            ORDERS.total,
            deepest(),
            evening_out()
        );
        assert!(even.first.is_some() && even.empty > 0.0);
        assert!(order(DEEP).first > even.first);
        let mut sorted: Vec<_> = ORDERS.rows.iter().map(Vec::len).collect();
        sorted.sort_unstable();
        for (i, need) in NEEDS.iter().enumerate() {
            let found = sorted[i * (sorted.len() - 1) / (NEEDS.len() - 1)] as f64 / SIDE as f64;
            assert!((found - need).abs() < 0.03, "{found} vs {need}");
        }
        assert!(ORDERS.rows.iter().all(|r| r.windows(2).all(|pair| pair[0].slot < pair[1].slot)));
        // Cut to measure, they hold no more, and none runs empty.
        let [average, _] = mean_and_astray();
        assert!((average * fullest() / DEPTH - 1.0).abs() < 0.1, "{} m", average * fullest());
        assert_eq!(order(deepest()), Order { empty: 0.0, first: None });
    }

    /// What the list of gaps says about evening them out.
    #[test]
    fn arms_can_even_the_shelves_out() {
        assert!((2.2..2.3).contains(&busiest()), "{}", busiest());
        assert!((0.34..0.37).contains(&evening_out()), "{}", evening_out());
    }
}
