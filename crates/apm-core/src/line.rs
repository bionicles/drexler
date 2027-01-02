//! Our own second design: a chamber without arms, in which all parts of a product are joined at once.
//!
//! In the book's factory, arms set down 27 parts one after another, so a part spends most of its time waiting for
//! others. Here every hatch pushes out three parts in a row, which close up into a bar. The nine bars close
//! sideways into three slabs, and the slabs close up or down into the product. All of it happens while everything
//! moves forward at one steady speed. A feeder chamber is the same thing at a third of the size, and hands over
//! its products without stopping them.
//!
//! Lengths are in units of the chamber's length and times in units of its period, so one description serves every
//! stage. A product is at *phase* 1 when it reaches the place where the next larger chamber takes it over.

use crate::{
    factory::{self, PRODUCT_FILL},
    schedule::EXIT_AT,
};

/// Distance from one product to the next along the flow: its own length, and a gap to tell them apart. For blocks from the
/// mills, that is 90 rows of atoms, so that all of them lie the same way under the tools.
pub const PITCH: f64 = PRODUCT_FILL + 0.038_401;

/// Parts that follow each other out of the same hatch.
const RATIO: f64 = factory::RATIO as f64;

/// Where the centre of a part is when the chamber takes it over from its feeder. Feeders stand against the left
/// wall, and let go of their products at [`EXIT_AT`] of their own.
pub const TAKEN_OVER: f64 = -0.5 - 0.5 / RATIO + EXIT_AT / RATIO;

/// Phase at which a product's foremost parts are taken over. (Its centre is then one part's length behind them,
/// still far to the left.)
pub const FIRST_PART: f64 = 1.0 + (TAKEN_OVER - PRODUCT_FILL / RATIO - EXIT_AT) / PITCH;

/// Where the centre of a product is at `phase`.
pub fn center(phase: f64) -> f64 {
    EXIT_AT + PITCH * (phase - 1.0)
}

/// Phase at which the centre of a product is at `x`: the inverse of [`center`].
pub const fn phase_at(x: f64) -> f64 {
    1.0 + (x - EXIT_AT) / PITCH
}

/// Phase at which the `delivery`th part from each hatch is taken over (0 is the foremost).
pub fn taken_over(delivery: usize) -> f64 {
    FIRST_PART + delivery as f64 / RATIO
}

/// How many products a feeder has finished when its parent has finished `parent` (fractions included).
pub fn feeder(parent: f64) -> f64 {
    (parent - FIRST_PART) * RATIO + 1.0
}

/// From a chamber's first part to its first product.
pub const LEAD: f64 = 1.0 - FIRST_PART;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_feeder_hands_over_each_part_just_when_it_is_taken() {
        for product in 0..4 {
            for delivery in 0..3 {
                let finished = feeder(f64::from(product) + taken_over(delivery));
                assert!((finished - f64::from(product * 3) - delivery as f64 - 1.0).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn parts_change_hands_without_changing_speed() {
        // In the same units, a feeder's products are three times as close together and follow each other three
        // times as fast.
        let step = 1e-3;
        let in_parent = center(step) - center(0.0);
        let in_feeder = (center(feeder(step)) - center(feeder(0.0))) / RATIO;
        assert!((in_parent - in_feeder).abs() < 1e-12);
    }
}
