//! What a chamber with arms costs that is late: all those that wait for it, one inside the other, up to the car.

use crate::Factory;

/// How late each chamber on the way up is, s, the garage last, if one in `stage` (0 is the garage) stands still for so many
/// `seconds`. In front of each, `waiting` sets of parts lie ready besides the one that comes just in time. A set lasts one cycle.
/// They only pile up while the car is not begun yet, or if chambers are a little faster than they have to be: a test in
/// [`super::works`] lets a machine stand still, and finds the same.
pub fn late(factory: &Factory, stage: u32, seconds: f64, waiting: usize) -> Vec<f64> {
    let parents = (0..stage).rev().scan(seconds, |late, parent| {
        *late = (*late - waiting as f64 * factory.stage(parent).period).max(0.0);
        Some(*late)
    });
    parents.collect()
}

/// The longest that a chamber in `stage` may stand still before the car is late, s.
pub fn patience(factory: &Factory, stage: u32, waiting: usize) -> f64 {
    (0..stage).map(|parent| waiting as f64 * factory.stage(parent).period).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_waits_is_above_the_one_that_is_late() {
        let factory = Factory::demo();
        // Just in time means that nothing makes up for a delay.
        assert_eq!(late(&factory, 13, 1.0, 0), vec![1.0; 13]);
        // With a set that waits everywhere, the small chambers have nearly nothing to spare, and the big ones have enough.
        let late = late(&factory, 13, 1.0, 1);
        assert!(late[0] > 0.999 && late[12] == 0.0, "{late:?}");
        assert!(late.windows(2).all(|pair| pair[1] <= pair[0]), "{late:?}");
        assert!((patience(&factory, 13, 1) - 45.0).abs() < 0.01, "{}", patience(&factory, 13, 1));
        assert_eq!(patience(&factory, 13, 0), 0.0);
    }
}
