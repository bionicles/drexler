//! From the factory as drawn to one with margins.
//!
//! The film gives the arms 30 seconds per car. Size the error allowance for the tallest piece
//! and the hottest mill. Compare that with smaller pieces, slower arms and colder mills.
//! A [`Design`] says how the factory is run and built; [`Design::questions`] works out what it then asks of nature.

use serde::Serialize;

use super::{Belief, Limit, Prior, QUESTIONS, Question, data::LOADING};
use crate::{
    energy::{EnergyLedger, HEAT},
    factory::{Factory, GARAGE_PERIOD},
    mill::{MAX_PAIRS, mistakes_allowed},
    strategy::{
        grip,
        latch::{BOLT, required_energy},
    },
    units::{EV, KWH, T_ROOM, thermal_energy},
};

/// Share of the best possible cooling that large machines reach.
const COOLING: f64 = 0.35;
/// Dollars for a kilowatt-hour.
const PER_KWH: f64 = 0.0914;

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
    /// Share of every joint that has bolts.
    pub bolted: f64,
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
        name: "Allow five minutes per car",
        how: "Keep the order of the moves. At a tenth of the speed, acceleration takes a hundredth of the force. The hand still has to hold the weight. Give it a flat seat over the centre of mass wherever the pads fit. Use a solid stem 48 millimetres in radius in the garage, scaled down with the hand.",
        price: "Fewer cars per hour from stock.",
        make: |design| design.period = Factory::stocked().stage(0).period,
    },
    Change {
        name: "Steer a thousand small arms with one computer",
        how: "Most of the smallest arms do the same thing at the same time. A thousand of them follow one command.",
        price: "If one of them stops, the others do not notice. So blocks have to be checked behind every group.",
        make: |design| design.in_step = 1000.0,
    },
    Change {
        name: "Make the first blocks 27 times smaller",
        how: "Divide each block into 27 pieces and check each one. For the same yield, a pair can go wrong about 27 times as often. Share that allowance among 30 steps per pair, up from 13.",
        price: "One more stage of beams and sliding shoes, and more than twice as many drums.",
        make: |design| {
            design.pairs /= 27.0;
            design.steps = 30.0;
        },
    },
    Change {
        name: "Put bolts all over every joint",
        how: "If only one mill in 27 makes slots, bolts hold a ninth of a joint. Put slots across the whole face, as in the film. Once the bolts open, raised pads touch one percent of the face. An arm lifts one edge to start a crack.",
        price: "Nine times as many mills for slots and rails, and moving parts in every block.",
        make: |design| design.bolted = 1.0,
    },
    Change {
        name: "Give each tool a queue",
        how: "Give tools a separate belt. That allows a thousand times as long to load them, check them and let them settle. Empty tools go round again.",
        price: "A thousand times as many tools, plus space for the belts.",
        make: |design| design.queue = 1000.0,
    },
    Change {
        name: "Stand the tools on a wide base",
        how: "The tip alone can reach a stiffness of 13 N/m in our calculations. Make its support stiff enough to keep most of that advantage.",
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
        how: "A cone slides into a matching hole and guides the part home. The arm need only bring the tip to the opening.",
        price: "None.",
        make: |design| design.keys = 2e-6,
    },
    Change {
        name: "Roll, and repair every week",
        how: "Allow one percent slip on rollers. On small sleds, two motors pull from opposite sides. Four sets of teeth take turns pushing. Provide a second set of mills and make spare parts on site.",
        price: "More parts, and a small arm for repairs.",
        make: |design| {
            design.sliding = grip::SLIP;
            design.repairs = 1.0;
            design.waste = 0.1;
            design.mills *= 2.0;
        },
    },
];

impl Design {
    /// The factory that the film shows.
    pub const fn drawn() -> Self {
        Self {
            period: GARAGE_PERIOD,
            temperature: crate::mill::MILLS_AT[1],
            pairs: MAX_PAIRS,
            steps: crate::mill::STEPS_PER_PAIR,
            mills: 1.0,
            queue: 1.0,
            bolted: 1.0 / 9.0,
            keys: 2e-7,
            sliding: 1.0,
            repairs: 52.0 / 12.0,
            waste: 0.02,
            in_step: 1.0,
            braced: false,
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

    /// How often one step may go wrong in each way, so that half of the blocks are good.
    fn error_per_step(&self) -> f64 {
        mistakes_allowed(self.pairs) / self.steps
    }

    /// Horizontal sled thrust per square metre. Carry the whole arm and include
    /// the assumed shear of sliding bearings in energy.rs, reduced by rolling.
    fn drive(&self) -> f64 {
        let small = Factory::demo().stage(grip::SMALL);
        grip::load(small.chamber[0], self.period).drive + self.sliding * grip::SLIDING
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
            Limit::AtLeast(_) if question.id == "tough-joints" => Limit::AtLeast(required_energy()),
            Limit::AtLeast(_) if question.id == "motors" => Limit::AtLeast(self.drive()),
            Limit::AtLeast(_) if question.id == "grip" => Limit::AtLeast(grip::required(self.period)),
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
            // What counts is the two together: stiffness, times the square of how far a tool may be off. We keep asking for the
            // same stiffness, and let it aim worse.
            "tool-stiffness" => (1.0, self.braced.then_some(Prior::Decades([7.0, 10.0, 13.0]))),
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
                // Estimate the gain from a longer wait at room temperature.
                let more = thermal_energy(T_ROOM) / EV * self.queue.ln();
                (1.0 + more / LOADING, None)
            }
            "heat-per-kilogram" => (ratio(&|design| design.mills), None),
            "tough-joints" => {
                // A crack can cross a row more easily than a pull test on a single slice suggests.
                let simulated = self.bolted * BOLT.work / BOLT.area;
                (1.0, Some(Prior::Decades([0.3 * simulated, 0.8 * simulated, 1.2 * simulated])))
            }
            // Bolts pull the faces together, whatever their attraction, and most dust falls between the pads. It takes bolts
            // all over the joint.
            "adhesion" if self.bolted == 1.0 => (0.01, None),
            "dirt" if self.bolted == 1.0 => (1000.0, None),
            "seating" => (ratio(&|design| design.keys), None),
            "friction" => (ratio(&pace) / self.sliding.max(0.1), None),
            "wear" => (self.sliding, None),
            "control" => (ratio(&pace) * self.in_step, None),
            "failures" => (ratio(&|design| 1.0 / design.repairs), None),
            "radiation" => (ratio(&|design| design.waste), None),
            _ => (1.0, None),
        }
    }

    /// How many of the [`QUESTIONS`] can be expected to have an answer that this design can live with. Whether the answers
    /// have to do with each other does not matter for that.
    pub fn answered(&self) -> f64 {
        self.questions().iter().map(|question| Belief::new(question).chance()).sum()
    }

    /// Work for stocked assembly, J/kg. In the zero-speed limit of the
    /// generic ledger only sliding remains. Count it once, at the chosen slip.
    pub fn motion(&self) -> f64 {
        let mut factory = Factory::demo();
        factory.speed = 0.0;
        let sliding = EnergyLedger::from_blocks(&factory).motion * self.sliding;
        factory.speed = crate::factory::REFERENCE_SPEED * GARAGE_PERIOD / self.period;
        factory.arm_work() + sliding
    }

    /// Acetylene, electricity including assembly, and mill cooling, dollars.
    pub fn running(&self, mass: f64) -> [f64; 3] {
        let [electricity, acetylene] = crate::energy::price(mass);
        let assembly = (self.motion() - EnergyLedger::demo().motion) * mass * PER_KWH / KWH;
        [acetylene, electricity + assembly, mass * self.cooling(HEAT)]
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
            match (ours.id, ours.limit) {
                ("tough-joints" | "motors", Limit::AtLeast(need)) => {
                    // The generic catalogue lists a frame test and a motor test.
                    // A whole car also loads the skin and moves the sled.
                    let Limit::AtLeast(component) = theirs.limit else { unreachable!() };
                    assert!(need >= component);
                }
                _ => assert_eq!(ours.limit, theirs.limit, "{}", ours.id),
            }
            // The question is about the best latch, and the drawing has fewer of them.
            assert!(ours.prior == theirs.prior || ours.id == "tough-joints", "{}", ours.id);
        }
    }

    /// Every change has to be worth it, and no answer may get worse by more than a little.
    #[test]
    fn every_change_helps() {
        for count in 1..=CHANGES.len() {
            let [before, after] = [count - 1, count].map(|n| Design::with(n).answered());
            println!("{:50} {after:.1}", CHANGES[count - 1].name);
            assert!(after > before + 0.1, "{}: {before} to {after}", CHANGES[count - 1].name);
        }
        let [drawn, proposed] = [Design::drawn(), Design::proposed()];
        for question in QUESTIONS {
            let [a, b] = [&drawn, &proposed].map(|design| chance(design, question.id));
            println!(
                "{:20} {a:.2} -> {b:.2}, {:?} -> {:?}",
                question.id,
                question.limit,
                proposed.questions().iter().find(|it| it.id == question.id).unwrap().limit
            );
            assert!(b > a - 0.02, "{}: {a} to {b}", question.id);
        }
    }

    #[test]
    fn colder_is_surer_and_dearer() {
        let steps: Vec<(f64, f64, f64)> = [300.0, 250.0, 200.0, 150.0, 100.0, 77.0]
            .map(|t| Design::proposed().at(t))
            .iter()
            .map(|design| (design.temperature, design.answered(), design.running(crate::plan::CAR)[2]))
            .collect();
        println!("{steps:?}");
        assert!(steps.windows(2).all(|pair| pair[1].1 > pair[0].1 && pair[1].2 > pair[0].2));
    }
}
