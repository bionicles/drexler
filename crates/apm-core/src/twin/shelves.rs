//! One car out of exactly one car's worth of blocks: every hatch only gives what is on its own shelf, and some parts of a car are
//! far more solid than others.

use serde::Serialize;

use crate::{Factory, factory::GARAGE_PERIOD, store};

/// Share of the length of the car in which a shelf has to deliver blocks: the least, and then what so many twentieths of all
/// shelves do not exceed. Counted on the car's shape by a test in `apm-geom`.
pub const NEEDS: [f64; 21] = [
    0.000, 0.000, 0.000, 0.000, 0.097, 0.153, 0.181, 0.208, 0.236, 0.250, 0.264, 0.306, 0.375, 0.431, 0.486,
    0.514, 0.542, 0.653, 0.750, 0.875, 0.972,
];

/// What happens to an order.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Order {
    /// Share of the shelves that run empty before the car is done.
    pub empty: f64,
    /// Seconds after which the first of them does.
    pub first: Option<f64>,
}

/// How deep a shelf has to be if it delivers a block for every place along the car, m.
pub fn fullest() -> f64 {
    let factory = Factory::demo();
    let hatches = f64::from(factory.ratio).powi(2 * factory.stages as i32);
    store::depth(&factory, hatches * f64::from(factory.ratio).powi(factory.stages as i32))
}

/// A car from shelves that are all `depth` metres deep, and full at the start.
pub fn order(depth: f64) -> Order {
    let lasts = depth / fullest();
    // Between two twentieths, as if they changed evenly.
    let share = |need: usize| {
        let [low, high] = [NEEDS[need], NEEDS[need + 1]];
        if high <= lasts { 0.0 } else { ((high - lasts) / (high - low)).min(1.0) }
    };
    let empty = (0..NEEDS.len() - 1).map(share).sum::<f64>() / (NEEDS.len() - 1) as f64;
    Order { empty, first: (empty > 0.0).then_some(lasts * GARAGE_PERIOD) }
}

/// The least depth with which no shelf runs empty, if all are equally deep, m.
pub fn deepest() -> f64 {
    NEEDS[NEEDS.len() - 1] * fullest()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::DEPTH;

    /// What the list of gaps says about the stockroom.
    #[test]
    fn a_car_s_worth_of_blocks_is_not_enough_if_all_shelves_are_equal() {
        assert!((3.9..4.2).contains(&fullest()), "{} m", fullest());
        let even = order(DEPTH);
        assert!((10.0..12.0).contains(&even.first.expect("some run empty")), "{even:?}");
        assert!((0.3..0.6).contains(&even.empty), "{even:?}");
        // Cut to measure, they hold no more, and none runs empty.
        let average =
            NEEDS.windows(2).map(|pair| 0.5 * (pair[0] + pair[1])).sum::<f64>() / (NEEDS.len() - 1) as f64;
        assert!((average * fullest() / DEPTH - 1.0).abs() < 0.1, "{} m", average * fullest());
        assert_eq!(order(deepest()), Order { empty: 0.0, first: None });
    }
}
