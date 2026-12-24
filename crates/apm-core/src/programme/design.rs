//! From the factory as drawn to one with margins.
//!
//! The drawing follows the book: a car in 30 seconds, at room temperature. Many of its limits are knife-edges. An engineer
//! would not wait for the answers, but change the design until it can live with most of them, and count what that costs.
//! A [`Design`] says how the factory is run and built; [`Design::questions`] works out what it then asks of nature.

use std::f64::consts::LN_2;

use serde::Serialize;

use super::{Belief, Limit, Prior, QUESTIONS, Question};
use crate::{
    energy::{BONDING_PER_KG, HAND_SPEED},
    factory::{Factory, GARAGE_PERIOD},
    joint::DIAMOND_MODULUS,
    mill::BLOCK_PAIRS,
    units::{EV, KWH, T_ROOM, thermal_energy},
};

/// Share of the best possible cooling that large machines reach.
const COOLING: f64 = 0.35;
/// Dollars for a kilowatt-hour.
const PER_KWH: f64 = 0.0914;
/// Stages whose arms are large enough for ordinary motors, which can hold a load against gravity.
const LARGE: i32 = 3;

/// How a factory is built and run.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Design {
    /// Seconds for a car, from blocks in stock.
    pub period: f64,
    /// How cold the mills are, K.
    pub temperature: f64,
    /// Pairs of carbon atoms in the blocks that they make.
    pub pairs: f64,
    /// Steps for each pair that the mills have room for.
    pub steps: f64,
    /// How many times more mills there are than needed when all run as fast as they can.
    pub mills: f64,
    /// How many times longer each tool may take to get ready, on a belt of its own beside the drum.
    pub queue: f64,
    /// Length of the bolts that latch large blocks together, m. None: plain faces.
    pub bolts: Option<f64>,
    /// How far tapered keys pull a part into place, m.
    pub keys: f64,
    /// Share of the way that parts slide in bearings, instead of rolling.
    pub sliding: f64,
    /// Weeks between two rounds of repairs.
    pub repairs: f64,
    /// Share of the blocks that may be worn out after fifteen years.
    pub waste: f64,
    /// How many of the smallest arms follow the same command.
    pub in_step: f64,
    /// Whether tools stand on a wide base.
    pub braced: bool,
    /// Whether silicon stands in where diamond refuses.
    pub hedged: bool,
}

/// One change to a design.
#[derive(Clone, Copy, Debug)]
pub struct Change {
    /// What it is called.
    pub name: &'static str,
    /// What is done.
    pub how: &'static str,
    /// What it costs, in words.
    pub price: &'static str,
    /// Does it.
    pub make: fn(&mut Design),
}

/// The changes that we propose, in the order in which we would make them.
pub const CHANGES: &[Change] = &[
    Change {
        name: "Take five minutes, not thirty seconds",
        how: "The mills make one car a day, so a car in thirty seconds helps nobody. At a tenth of the speed, small arms need a fortieth of the force, and friction, steering and motors have ten times as much time.",
        price: "None.",
        make: |design| {
            design.period *= 10.0;
            design.in_step = 1000.0;
        },
    },
    Change {
        name: "Make the first blocks 27 times smaller",
        how: "Every block is checked, and a flawed one is thrown away. A smaller block has fewer chances for a flaw, so each step may go wrong 27 times as often. And each pair may take thirty steps instead of ten.",
        price: "One more stage of presses, and three times as many drums.",
        make: |design| {
            design.pairs /= 27.0;
            design.steps = 30.0;
        },
    },
    Change {
        name: "Latch the blocks with bolts",
        how: "Small bolts of diamond slide from one block into the next, and are drawn back to take them apart. A crack then has to pull every bolt out or break it. Faces touch only on raised pads, so most dust falls between them.",
        price: "A tenth of each face, and moving parts in every block above ten microns.",
        make: |design| design.bolts = Some(1e-6),
    },
    Change {
        name: "Give each tool a queue",
        how: "Tools ride on a belt of their own, as in the community's drawing of Drexler's arm: they are filled, checked and calmed far from the diamond, a thousand times longer than on a drum. Empty ones go round again.",
        price: "A thousand times as many tools. They weigh little.",
        make: |design| design.queue = 1000.0,
    },
    Change {
        name: "Stand the tools on a wide base",
        how: "By our quantum chemistry, the last atoms of a tool give way by 13 N/m at worst, whether they are held by one germanium atom or two. All the rest should be so stiff that it does not add to that.",
        price: "None.",
        make: |design| design.braced = true,
    },
    Change {
        name: "Cool the mills",
        how: "Heat is what shakes tools on to the wrong atom, and what drives wrong reactions. The table below shows what each temperature buys.",
        price: "Electricity for cooling, see the table.",
        make: |design| design.temperature = 200.0,
    },
    Change {
        name: "Pull parts into place with tapered keys",
        how: "Cones that slide into cones, as in ordinary machines. They only have to catch.",
        price: "None.",
        make: |design| design.keys = 2e-6,
    },
    Change {
        name: "Roll, and repair every week",
        how: "Rollers slide a hundred times less far than sliders. And the factory makes its own spare parts.",
        price: "More parts, and a small arm for repairs.",
        make: |design| {
            design.sliding = 0.01;
            design.repairs = 1.0;
            design.waste = 0.1;
            design.mills *= 2.0;
        },
    },
    Change {
        name: "Try silicon beside diamond",
        how: "Tools have taken single hydrogens off silicon and put carbon on it. If diamond refuses, silicon parts are weaker and heavier, but they would show whether the rest works.",
        price: "A second line of experiments, until the gate where one of them goes.",
        make: |design| design.hedged = true,
    },
];

impl Design {
    /// The factory that the film shows.
    pub const fn drawn() -> Self {
        Self {
            period: GARAGE_PERIOD,
            temperature: T_ROOM,
            pairs: BLOCK_PAIRS,
            steps: 10.0,
            mills: 1.0,
            queue: 1.0,
            bolts: None,
            keys: 2e-7,
            sliding: 1.0,
            repairs: 52.0 / 12.0,
            waste: 0.02,
            in_step: 1.0,
            braced: false,
            hedged: false,
        }
    }

    /// The one with all [`CHANGES`].
    pub fn proposed() -> Self {
        Self::with(CHANGES.len())
    }

    /// The one with the first `count` changes.
    pub fn with(count: usize) -> Self {
        let mut design = Self::drawn();
        CHANGES.iter().take(count).for_each(|change| (change.make)(&mut design));
        design
    }

    /// The same at another temperature of the mills.
    pub fn at(self, temperature: f64) -> Self {
        Self { temperature, ..self }
    }

    /// How often one step may go wrong, so that half of the blocks are good.
    fn error_per_step(&self) -> f64 {
        LN_2 / self.pairs / self.steps
    }

    /// How much force small arms need, as a share of what they need in the drawing: speed counts twice, and gravity does not
    /// care.
    fn force(&self) -> f64 {
        const GRAVITY: f64 = 9.81;
        let slower = GARAGE_PERIOD / self.period;
        // Up to full speed and back within half the length of the chamber.
        let push = HAND_SPEED.powi(2) / (0.25 * Factory::demo().chamber[0]) * 3f64.powi(LARGE);
        slower.powi(2) + (1.0 - slower.powi(2)) * GRAVITY / push
    }

    /// Energy to pull bolts of this length out of a joint or break them, J/m²: what they store when they are stretched to a
    /// fifth of what perfect diamond bears, with a tenth of the face taken up by them.
    pub fn bolted(length: f64) -> f64 {
        const SHARE: f64 = 0.1;
        const STRESS: f64 = 0.2 * 90e9;
        SHARE * STRESS * STRESS / (2.0 * DIAMOND_MODULUS) * length
    }

    /// What it costs to cool the mills, dollars for each kilogram of product that gives off `heat` J/kg.
    pub fn cooling(&self, heat: f64) -> f64 {
        let work = (T_ROOM / self.temperature - 1.0).max(0.0) / COOLING;
        work * heat / KWH * PER_KWH
    }

    /// The highest barrier that a wanted step may have if it is to happen in a microsecond at this temperature, eV. A tool that
    /// presses can lower it, but cold helps the wanted steps no more than the others.
    pub fn wanted(&self) -> f64 {
        const TRIES: f64 = 1e13;
        const TIME: f64 = 1e-6;
        const LEFT_OUT: f64 = 1e-6;
        // All but one in a million have happened by then.
        thermal_energy(self.temperature) / EV * (TRIES * TIME / -f64::ln(LEFT_OUT)).ln()
    }

    /// The questions with the limits that this design sets, and with what we believe about the changed parts.
    pub fn questions(&self) -> Vec<Question> {
        QUESTIONS.iter().map(|question| self.question(question)).collect()
    }

    fn question(&self, question: &Question) -> Question {
        let drawn = Self::drawn();
        let mut new = *question;
        // Whatever this design asks for, compared to the drawing.
        let (scale, prior) = self.compared(&drawn, question);
        new.limit = match question.limit {
            Limit::AtMost(limit) => Limit::AtMost(limit * scale),
            Limit::AtLeast(limit) => Limit::AtLeast(limit * scale),
            Limit::Yes => Limit::Yes,
        };
        new.prior = prior.unwrap_or(question.prior);
        new
    }

    /// How many times larger the limit of a `question` is than in the design that was `drawn`, and what we believe about it
    /// if that is something else.
    fn compared(&self, drawn: &Self, question: &Question) -> (f64, Option<Prior>) {
        let ratio = |of: &dyn Fn(&Self) -> f64| of(self) / of(drawn);
        let heat = |design: &Self| thermal_energy(design.temperature);
        let margin = |design: &Self| heat(design) * design.error_per_step().recip().ln();
        let pace = |design: &Self| design.period;
        match question.id {
            "side-reactions" => (ratio(&margin), None),
            "tool-stiffness" => (ratio(&margin), self.braced.then_some(Prior::Decades([7.0, 10.0, 13.0]))),
            "tolerance" => (ratio(&|design| margin(design).sqrt()), None),
            "steps-per-pair" => (ratio(&|design| design.steps), None),
            "idle-tools" => {
                // Those that are still excited after so much longer. If they calm down at all, few are left.
                let calmer = Prior::Decades([1e-13, 1e-9, 1e-5]);
                (ratio(&|design| design.error_per_step()), (self.queue > 1.0).then_some(calmer))
            }
            "stray-gas" => (ratio(&|design| 1.0 / design.pairs), None),
            // Empty ones are found in the queue, and go round again. There just must not be too many.
            "empty-pockets" => (ratio(&|design| design.pairs.cbrt().recip()) * self.queue.cbrt(), None),
            "loading" => {
                // Heat is not what limits it: tools are filled at room temperature.
                let more = thermal_energy(T_ROOM) / EV * self.queue.ln();
                (1.0 + more / 0.90, None)
            }
            "heat-per-kilogram" => (ratio(&|design| design.mills), None),
            "tough-joints" => (
                1.0,
                self.bolts.map(|length| {
                    let holds = Self::bolted(length);
                    // The unknown: how good the bolts are, and how many of them hold.
                    Prior::Decades([0.2 * holds, holds, 3.0 * holds])
                }),
            ),
            // Bolts pull the faces together, whatever their attraction, and most dust falls between the pads.
            "adhesion" if self.bolts.is_some() => (0.01, None),
            "dirt" if self.bolts.is_some() => (1000.0, None),
            "seating" => (ratio(&|design| design.keys), None),
            "friction" => (ratio(&pace) / self.sliding.max(0.1), None),
            "wear" => (self.sliding, None),
            "grip" | "motors" => (self.force(), None),
            "control" => (ratio(&pace) * self.in_step, None),
            "failures" => (ratio(&|design| 1.0 / design.repairs), None),
            "radiation" => (ratio(&|design| design.waste), None),
            "hydrogen-off" if self.hedged => (1.0, Some(Prior::Yes(0.95))),
            "carbon-on" if self.hedged => (1.0, Some(Prior::Yes(0.80))),
            _ => (1.0, None),
        }
    }

    /// Chance that this design can live with every answer, if they have nothing to do with each other.
    pub fn chance(&self) -> f64 {
        self.questions().iter().map(|question| Belief::new(question).chance()).product()
    }

    /// What a car of this `mass` costs to run through the factory, dollars: acetylene, electricity for bonding, and cooling.
    pub fn running(&self, mass: f64) -> [f64; 3] {
        let [electricity, acetylene] = crate::energy::price(mass);
        [acetylene, electricity, mass * self.cooling(BONDING_PER_KG)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chance(design: &Design, id: &str) -> f64 {
        Belief::new(design.questions().iter().find(|question| question.id == id).unwrap()).chance()
    }

    #[test]
    fn nothing_changes_without_a_change() {
        assert_eq!(Design::with(0), Design::drawn());
        for (ours, theirs) in Design::drawn().questions().iter().zip(QUESTIONS) {
            assert_eq!((ours.limit, ours.prior), (theirs.limit, theirs.prior), "{}", ours.id);
        }
        assert!((1.0 / Design::drawn().chance()) > 1e7);
    }

    /// Every change has to be worth it, and no answer may get worse by more than a little.
    #[test]
    fn every_change_helps() {
        for count in 1..=CHANGES.len() {
            let [before, after] = [count - 1, count].map(|n| Design::with(n).chance());
            println!("{:50} 1 in {:.3e}", CHANGES[count - 1].name, 1.0 / after);
            assert!(after > 1.2 * before, "{}: {before:e} to {after:e}", CHANGES[count - 1].name);
        }
        let [drawn, proposed] = [Design::drawn(), Design::proposed()];
        for question in QUESTIONS {
            let [a, b] = [&drawn, &proposed].map(|design| chance(design, question.id));
            println!("{:20} {a:.2} -> {b:.2}", question.id);
            assert!(b > a - 0.02, "{}: {a} to {b}", question.id);
        }
    }

    #[test]
    fn colder_is_surer_and_dearer() {
        let steps: Vec<(f64, f64, f64)> = [300.0, 250.0, 200.0, 150.0, 100.0, 77.0]
            .map(|t| Design::proposed().at(t))
            .iter()
            .map(|design| (design.temperature, design.chance(), design.running(1352.0)[2]))
            .collect();
        println!("{steps:?}");
        assert!(steps.windows(2).all(|pair| pair[1].1 > pair[0].1 && pair[1].2 > pair[0].2));
    }

    #[test]
    fn bolts_of_a_micron_are_tough_enough() {
        // More than a hard stop asks for, with a spot of a millimetre that has not bonded.
        let needed = match QUESTIONS.iter().find(|question| question.id == "tough-joints").unwrap().limit {
            Limit::AtLeast(least) => least,
            _ => unreachable!(),
        };
        assert!(Design::bolted(1e-6) > 3.0 * needed, "{} against {needed}", Design::bolted(1e-6));
    }
}
