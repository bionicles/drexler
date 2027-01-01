//! One car out of exactly one car's worth of blocks: every hatch only gives what is on its own shelf, and some parts of a car are
//! far more solid than others.
//!
//! The mills behind all shelves are alike. So over a day, they would fill some shelves too slowly, and others with more than
//! anybody needs. Neighbours cannot help each other out, for what differs are whole regions of the car. But the arms, which only
//! work for half a minute a day at that pace, can: they carry blocks from full shelves up to where the way to an empty one
//! branches off, and down again.

use serde::Serialize;

use crate::{Factory, factory::GARAGE_PERIOD, store};

/// Share of the places in the car that a shelf serves where it has to deliver a block: the least, and then what so many
/// twentieths of all shelves do not exceed. Counted on the car's shape by a test in `apm-geom`, along the order in which arms
/// take the parts: a shelf serves places all over the car.
pub const NEEDS: [f64; 21] = [
    0.000, 0.123, 0.160, 0.198, 0.222, 0.235, 0.259, 0.284, 0.296, 0.321, 0.346, 0.358, 0.383, 0.407, 0.432,
    0.444, 0.469, 0.519, 0.568, 0.630, 0.790,
];

/// What happens to an order.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Order {
    /// Share of the shelves that run empty before the car is done.
    pub empty: f64,
    /// Seconds after which the first of them does, if it needs its blocks evenly spread.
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
    let lasts = depth / fullest();
    // Between two twentieths, as if they changed evenly.
    let share = |need: usize| {
        let [low, high] = [NEEDS[need], NEEDS[need + 1]];
        if high <= lasts { 0.0 } else { ((high - lasts) / (high - low)).min(1.0) }
    };
    let empty = (0..NEEDS.len() - 1).map(share).sum::<f64>() / (NEEDS.len() - 1) as f64;
    Order { empty, first: (empty > 0.0).then_some(lasts / NEEDS[NEEDS.len() - 1] * GARAGE_PERIOD) }
}

/// The mean of all shelves' needs, and the share of a car's blocks that a mill makes for another shelf than its own.
fn mean_and_astray() -> [f64; 2] {
    let between = || NEEDS.windows(2).map(|pair| 0.5 * (pair[0] + pair[1]));
    let count = (NEEDS.len() - 1) as f64;
    let mean = between().sum::<f64>() / count;
    [mean, 0.5 * between().map(|need| (need - mean).abs()).sum::<f64>() / count / mean]
}

/// How much more the arms have to do for a car of new blocks, as a share of the work for the car itself, so that all mills can
/// work alike: what is astray goes up through all stages, and down again.
pub fn evening_out() -> f64 {
    2.0 * mean_and_astray()[1]
}

/// How many times as fast as on average the mills behind the busiest shelf would have to work if nobody evened the shelves out.
pub fn busiest() -> f64 {
    NEEDS[NEEDS.len() - 1] / mean_and_astray()[0]
}

/// The least depth with which no shelf runs empty, if all are equally deep, m.
pub fn deepest() -> f64 {
    NEEDS[NEEDS.len() - 1] * fullest()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{CARS, DEEP, DEPTH};

    /// What the list of gaps says about the stockroom.
    #[test]
    fn a_car_s_worth_of_blocks_is_not_enough_if_all_shelves_are_equal() {
        assert!((3.9..4.2).contains(&fullest()), "{} m", fullest());
        let even = order(DEPTH);
        assert!((13.0..15.0).contains(&even.first.expect("some run empty")), "{even:?}");
        assert!((0.3..0.6).contains(&even.empty), "{even:?}");
        // The same for two cars in a row, from shelves that hold two.
        let first = order(DEEP).first.expect("some run empty");
        assert!((27.5..28.5).contains(&first) && even.empty > 0.4, "{first} s, {even:?}");
        assert!((6.2..6.6).contains(&(CARS * deepest())), "{} m", CARS * deepest());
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
