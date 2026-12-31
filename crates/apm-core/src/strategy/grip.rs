//! How the hands of arms hold parts, and let go of them.
//!
//! A hand has to hold a part while it is moved as fast as arms move, and it must lose it to the joint where the part belongs. In
//! recycling, it is the other way round: there, it has to win against a joint whose latches are open.

use serde::Serialize;

use super::latch::{Bolts, FLAW, Latch, touching};
use crate::{
    Factory,
    joint::Faces,
    ladder,
    material::MaterialId,
    mill::{adhesion_energy, adhesion_strength},
};

/// The strongest push with which arms move a part in the film, where the first chamber takes 30 seconds for a car, m/s². It counts for the
/// largest arms. Smaller ones move as fast, so they push harder, but their parts are thinner by as much.
pub const PUSH: f64 = 80.0;
/// The pull at the edge of a hand's pads while a car takes 30 seconds, Pa, if the part weighs 50 kilograms, more than any other: a part
/// hangs off the middle of the pads, and tilts when it is pushed. From the sums for an elastic arm in all 27 moves, with load, stiffness
/// and mount known to a hundredth: `scripts/carry.py`.
pub const NEEDED: f64 = 1.48e6;
/// How much stronger the winner has to be than the loser when a part goes from one holder to the next. Our choice.
const SURELY: f64 = 2.0;

/// One idea for a grip, for a square metre of the face that a hand holds.
pub trait Grip: Sync {
    /// What it is called.
    fn name(&self) -> &'static str;
    /// How it works.
    fn how(&self) -> &'static str;
    /// How strongly it holds.
    fn holds(&self) -> Faces;
    /// How strongly it still holds once it has been told to let go: just as strongly if it can't be told.
    fn lets_go(&self) -> Faces {
        self.holds()
    }
    /// How deep it reaches into the part, m.
    fn depth(&self) -> f64 {
        0.0
    }
    /// The narrowest part that it can hold, m.
    fn narrowest(&self) -> f64 {
        0.0
    }
    /// Why it might not work, although the numbers say so.
    fn doubt(&self) -> &'static str;
}

/// How a grip does on parts of one size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Trial {
    /// Length of the part, m.
    pub part: f64,
    /// Pull that it bears, as a multiple of what it needs to.
    pub holds: f64,
    /// Strength of a joint in which the part has just been put, before its latches are shut, as a multiple of the hand's.
    pub leaves: f64,
    /// Strength of the hand as a multiple of that of a joint whose latches are open.
    pub fetches: f64,
    /// Whether the part has room for it.
    pub fits: bool,
}

impl Trial {
    /// Whether it will do to put parts together.
    pub fn builds(&self) -> bool {
        self.fits && self.holds >= 1.0 && self.leaves >= SURELY
    }

    /// Whether it will do to take them apart.
    pub fn takes_apart(&self) -> bool {
        self.fits && self.holds >= 1.0 && self.fetches >= SURELY
    }

    /// Tries `grip` on parts of this size.
    pub fn new(grip: &dyn Grip, part: f64) -> Self {
        let frame = MaterialId::Frame.get();
        let modulus = frame.lattice(frame.fill).modulus();
        // Every holder may have a spot that does not touch, as wide as for latches, and at the edge, where it does the most harm.
        let bears = |faces: Faces| faces.strength_with_edge_flaw(FLAW.min(part), modulus);
        let joint = bears(Bolts.open(part).expect("bolts open"));
        Self {
            part,
            holds: bears(grip.holds()) / NEEDED,
            leaves: joint / bears(grip.lets_go()),
            fetches: bears(grip.holds()) / joint,
            // Like latches, it may take up an eighth of the part's thickness, which is about a third of its length.
            fits: grip.depth() <= 0.125 * 0.37 * part && grip.narrowest() <= part,
        }
    }
}

/// Tries `grip` on every size of part that arms handle, largest first.
pub fn trials(grip: &dyn Grip, factory: &Factory) -> Vec<Trial> {
    ladder::sizes(factory).iter().filter(|size| size.part > 1e-8).map(|size| Trial::new(grip, size.part)).collect()
}

/// A hand as flat as the part.
struct Flat;
/// Hands of coated nanotubes, as in the laboratory.
struct Carpet;
/// Narrow rims, so that less of a hand touches than of a joint.
pub struct Rims;
/// Strips of alternating charge just below the rims.
pub struct Strips;
/// The same bolts as in the joints.
struct Bolted;

/// All ideas so far.
pub const GRIPS: &[&dyn Grip] = &[&Rims, &Strips, &Bolted, &Carpet, &Flat];

impl Grip for Flat {
    fn name(&self) -> &'static str {
        "A flat hand"
    }
    fn how(&self) -> &'static str {
        "Clean faces hold each other by the weak attraction between all atoms."
    }
    fn holds(&self) -> Faces {
        Faces::clean()
    }
    fn doubt(&self) -> &'static str {
        "It never lets go: the part sticks to the hand more than to its place."
    }
}

impl Grip for Carpet {
    fn name(&self) -> &'static str {
        "A carpet of nanotubes"
    }
    fn how(&self) -> &'static str {
        "Coated nanotubes under tension from a voltage. It holds and lets go in the laboratory, on parts of a few millimetres."
    }
    fn holds(&self) -> Faces {
        // We assume that it gives way by a micrometre before it lets go.
        Faces { energy: 2e4 * 1e-6, strength: 2e4 }
    }
    fn lets_go(&self) -> Faces {
        Faces { energy: 2e2 * 1e-6, strength: 2e2 }
    }
    fn doubt(&self) -> &'static str {
        "Arms would have to move only half as fast, and it is too thick for small hands."
    }
    fn depth(&self) -> f64 {
        0.0
    }
}

impl Rims {
    /// Share of the part that touches a hand.
    pub const SHARE: f64 = 0.02;
}

impl Grip for Rims {
    fn name(&self) -> &'static str {
        "Narrow rims"
    }
    fn how(&self) -> &'static str {
        "Shelves, hands and joints hold alike, but each touches more of the part than the one before: a shelf less than a hundredth, a hand two hundredths, a joint a tenth. So a part goes on by itself, without a switch. Pins in its slots keep it from sliding sideways."
    }
    fn holds(&self) -> Faces {
        touching(Self::SHARE)
    }
    fn doubt(&self) -> &'static str {
        "It only goes one way. A dirty joint would lose its part to the hand."
    }
}

impl Strips {
    /// From the face of the hand to the part, m.
    const GAP: f64 = 10e-9;
    /// From the middle of one strip to the next, m, and the voltage between them, V. Half of the face is covered.
    const PITCH: f64 = 100e-9;
    const VOLTS: f64 = 15.0;
    /// The pull on diamond at this gap, and the energy to take it away, for ε₀·V²/pitch² and ε₀·V²/pitch: from the field
    /// between strips, by `scripts/strips.py`.
    const PULL: f64 = 2.77;
    const WORK: f64 = 0.28;
    /// Pressure that the posts bear which keep the gap open, Pa: a hundredth of what diamond does.
    const POSTS: f64 = 1e9;

    /// The field between two strips, V/m.
    pub fn field() -> f64 {
        Self::VOLTS / (0.5 * Self::PITCH)
    }

    /// Pull of the charges alone, Pa.
    pub fn pull() -> f64 {
        Self::PULL * VACUUM * (Self::VOLTS / Self::PITCH).powi(2)
    }
}

/// Permittivity of the vacuum, F/m.
const VACUUM: f64 = 8.854e-12;

impl Grip for Strips {
    fn name(&self) -> &'static str {
        "Strips with charges"
    }
    fn how(&self) -> &'static str {
        "Strips in the hand, 50 nanometres wide, are charged in turn to plus and minus 7.5 volts. Their field pulls at the part across a gap of 10 nanometres, which tiny posts keep open. Without the voltage, little of that is left."
    }
    fn holds(&self) -> Faces {
        let Faces { energy, strength } = self.lets_go();
        Faces {
            energy: energy + Self::WORK * VACUUM * Self::VOLTS.powi(2) / Self::PITCH,
            strength: strength + Self::pull(),
        }
    }
    fn lets_go(&self) -> Faces {
        // The posts touch, and all atoms attract each other a little across the gap.
        let posts = touching(Self::pull() / Self::POSTS);
        Faces {
            energy: posts.energy + adhesion_energy(1.0, Self::GAP),
            strength: posts.strength + adhesion_strength(Self::GAP),
        }
    }
    fn narrowest(&self) -> f64 {
        // Two strips, and the gap between them.
        1.5 * Self::PITCH
    }
    fn doubt(&self) -> &'static str {
        "Charges that stay behind in the part would go on pulling. It needs wires in every hand, and the smallest blocks are too narrow for two strips."
    }
}

impl Grip for Bolted {
    fn name(&self) -> &'static str {
        "Bolts, as in the joints"
    }
    fn how(&self) -> &'static str {
        "The hand has the same rails with bolts as a block, and reaches into the slots of the part. A key of its own opens and shuts them."
    }
    fn holds(&self) -> Faces {
        Bolts.shut(1.0)
    }
    fn lets_go(&self) -> Faces {
        // Its pads can be as narrow as rims.
        touching(Rims::SHARE)
    }
    fn depth(&self) -> f64 {
        Bolts.depth()
    }
    fn doubt(&self) -> &'static str {
        "It has to open and shut for every single part, twenty billion times in five years for the smallest hands. No bolt has been opened more than once, and that in a simulation."
    }
}

#[cfg(test)]
impl Bolted {
    /// How far the rails of one hand slide while `cars` are made in chambers of this `stage`, m. It is as little for a large part as for
    /// a small one: to open, a rail goes half as far as from one bolt to the next, and to shut, as far again.
    fn slides(stage: i32, cars: f64) -> f64 {
        // Each of four arms takes its share of 27 parts, and a chamber a third as large works three times as often.
        27.0 / 4.0 * 3f64.powi(stage) * cars * super::latch::BOLT.pitch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(grip: &dyn Grip, of: impl Fn(&Trial) -> bool) -> usize {
        trials(grip, &Factory::demo()).iter().filter(|trial| of(trial)).count()
    }

    #[test]
    fn every_idea_is_tried_on_every_size() {
        for grip in GRIPS {
            println!("{}", grip.name());
            for Trial { part, holds, leaves, fetches, fits } in trials(*grip, &Factory::demo()) {
                println!(
                    "  {part:9.2e} m  holds {holds:9.2}  leaves {leaves:9.2}  fetches {fetches:9.3}  fits {fits}"
                );
            }
        }
        let all = trials(&Rims, &Factory::demo()).len();
        for (grip, puts, takes) in [(&Rims as &dyn Grip, 4, 0), (&Strips, 0, 0), (&Carpet, 0, 0), (&Flat, 0, 7)] {
            assert_eq!(count(grip, Trial::builds), puts, "{} build", grip.name());
            assert_eq!(count(grip, Trial::takes_apart), takes, "{} take apart", grip.name());
        }
        // Where bolts have no room, rims are strong enough. So there is a hand for every size.
        let builds = |grip: &dyn Grip| trials(grip, &Factory::demo()).into_iter().map(|trial| trial.builds());
        assert!(builds(&Rims).zip(builds(&Bolted)).all(|(rims, bolts)| rims || bolts));
        // Whoever can win against joints has to be told to let go.
        for good in [Trial::builds, Trial::takes_apart] {
            assert_eq!(count(&Bolted, good), all - 2, "as for latches, the two smallest have no room");
        }
        // With some to spare.
        let spare = trials(&Bolted, &Factory::demo()).iter().map(|trial| trial.holds).fold(f64::MAX, f64::min);
        assert!((1.9..2.2).contains(&spare), "{spare}");
    }

    /// Where bolts do not fit, no hand is needed: there, presses join what tongues bring.
    #[test]
    fn whatever_an_arm_carries_has_room_for_bolts() {
        let factory = Factory::demo();
        let carried = factory.chamber[0] / 3f64.powi(factory.stages as i32);
        assert!(Trial::new(&Bolted, carried).fits, "{carried} m");
    }

    #[test]
    fn hands_with_bolts_hardly_slide() {
        let (stages, cars) = (Factory::demo().stages as i32, 5.0 * 365.0);
        let slides = Bolted::slides(stages - 1, cars);
        assert!((200.0..230.0).contains(&slides), "{slides} m");
        // An arm's foot slides 43 m for every car.
        assert!(slides < 3e-3 * 43.0 * cars);
    }

    /// The field is far below what tears electrons out of clean faces, some 10 billion volts per metre.
    #[test]
    fn a_little_voltage_will_do() {
        assert!((2.9e8..3.1e8).contains(&Strips::field()));
        assert!((5.0e5..6.0e5).contains(&Strips::pull()), "{}", Strips::pull());
    }
}
