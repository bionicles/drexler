//! How a tool lays carbon next to carbon that is already there.

use serde::Serialize;

/// How something was found out, from the weakest evidence to the strongest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Evidence {
    /// Nobody has tried it, not even on a computer.
    Idea,
    /// Molecular dynamics with a reactive force field.
    ForceField,
    /// Molecular dynamics with fast, approximate quantum mechanics (GFN2-xTB).
    FastQuantum,
    /// Quantum chemistry: density functional theory, one step at a time.
    Quantum,
    /// In a laboratory.
    Laboratory,
}

impl Evidence {
    /// In words.
    pub const fn describe(self) -> &'static str {
        match self {
            Self::Idea => "only an idea",
            Self::ForceField => "simulated, with a force field",
            Self::FastQuantum => "simulated, with fast, approximate quantum mechanics",
            Self::Quantum => "calculated, with quantum chemistry",
            Self::Laboratory => "done in a laboratory",
        }
    }
}

/// How often something went right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Tries {
    /// Tries after which every atom was in its place, and the tool had let go.
    pub right: u32,
    /// All tries.
    pub all: u32,
}

impl Tries {
    /// What to expect of the next try, if one knew nothing before: Laplace's rule of succession. Two of two are not yet a
    /// certainty.
    pub fn expected(&self) -> f64 {
        f64::from(self.right + 1) / f64::from(self.all + 2)
    }
}

/// One idea for laying two carbon atoms.
pub trait Placement: Sync {
    /// What it is called.
    fn name(&self) -> &'static str;
    /// How it works.
    fn how(&self) -> &'static str;
    /// Steps with a tool for every two carbon atoms.
    fn steps(&self) -> f64;
    /// The first test: two carbon atoms next to two that a tool has laid before, on open ground. How it went, and how we know.
    fn beside_a_neighbour(&self) -> Option<(Tries, Evidence)>;
    /// The second one, for ideas that pass the first: the same with a finished row on one side. Most of a layer is like that.
    fn beside_a_row(&self) -> Option<(Tries, Evidence)>;
    /// The start of a new row, where there is no neighbour yet.
    fn first_of_a_row(&self) -> Option<(Tries, Evidence)>;
    /// The same beside a finished row without the shortcuts that the other trials take: for the pairs that are laid first, and
    /// for those in the gaps between them.
    fn without_shortcuts(&self) -> Option<[Tries; 2]> {
        None
    }
    /// The hardest place in which all ideas have been tried in the same way.
    fn hardest(&self) -> Tries {
        let tried = self.beside_a_row().or(self.beside_a_neighbour());
        tried.map_or(Tries { right: 0, all: 0 }, |(tries, _)| tries)
    }
    /// What speaks against it.
    fn doubt(&self) -> &'static str;
}

/// Diamond's flat face, covered with hydrogen: the way of our first mill.
struct OnTheFlatFace;
/// The ridged face, covered with hydrogen, except where the pair goes.
struct OnCoveredRidges;
/// The ridged face without any hydrogen, pair after pair.
struct OnBareRidges;
/// The same, but every second pair first, and then those in the gaps.
struct InTwoRounds;
/// The same with the tool at the right angle, and with hydrogen on part of the groove next to the one that is filled.
struct WithAFewHydrogens;
/// The first order, with a tool that holds the pair in a cage.
struct InACage;
/// One carbon after the other, with two hydrogens on each.
struct OneByOne;

/// All ideas so far.
pub const PLACEMENTS: &[&dyn Placement] =
    &[&OnTheFlatFace, &OnCoveredRidges, &OnBareRidges, &InTwoRounds, &WithAFewHydrogens, &InACage, &OneByOne];

const fn tries(right: u32, all: u32) -> Tries {
    Tries { right, all }
}

impl Placement for OnTheFlatFace {
    fn name(&self) -> &'static str {
        "Pairs on the flat face, covered"
    }
    fn how(&self) -> &'static str {
        "Diamond's flat face (111) stays covered with hydrogen. One tool takes hydrogens off where they are in the way, the next lays a pair, and others put hydrogen back."
    }
    fn steps(&self) -> f64 {
        434.0 / 90.0
    }
    fn beside_a_neighbour(&self) -> Option<(Tries, Evidence)> {
        Some((tries(0, 41), Evidence::ForceField))
    }
    fn beside_a_row(&self) -> Option<(Tries, Evidence)> {
        None
    }
    fn first_of_a_row(&self) -> Option<(Tries, Evidence)> {
        Some((tries(24, 24), Evidence::ForceField))
    }
    fn doubt(&self) -> &'static str {
        "Beside a finished row, there is no room for the tool."
    }
}

impl Placement for OnCoveredRidges {
    fn name(&self) -> &'static str {
        "Pairs on the ridged face, covered"
    }
    fn how(&self) -> &'static str {
        "The same face and the same tool, but hydrogen stays on the face, except in the two places where the pair goes."
    }
    fn steps(&self) -> f64 {
        3.0
    }
    fn beside_a_neighbour(&self) -> Option<(Tries, Evidence)> {
        Some((tries(0, 2), Evidence::FastQuantum))
    }
    fn beside_a_row(&self) -> Option<(Tries, Evidence)> {
        None
    }
    fn first_of_a_row(&self) -> Option<(Tries, Evidence)> {
        Some((tries(2, 2), Evidence::FastQuantum))
    }
    fn doubt(&self) -> &'static str {
        "The second pair of a row bonded to the first one instead of the diamond."
    }
}

impl Placement for OnBareRidges {
    fn name(&self) -> &'static str {
        "Pairs on the ridged face, bare"
    }
    fn how(&self) -> &'static str {
        "The face (110) has zigzag rows of carbon with grooves between them. All hydrogen is taken off it once. Then a tool with two germanium atoms lays one pair after another across a groove, which leaves a bare face for the next layer. Only the finished block gets hydrogen again."
    }
    fn steps(&self) -> f64 {
        1.0
    }
    fn beside_a_neighbour(&self) -> Option<(Tries, Evidence)> {
        Some((tries(2, 3), Evidence::FastQuantum))
    }
    fn beside_a_row(&self) -> Option<(Tries, Evidence)> {
        Some((tries(1, 4), Evidence::FastQuantum))
    }
    fn first_of_a_row(&self) -> Option<(Tries, Evidence)> {
        Some((tries(2, 3), Evidence::FastQuantum))
    }
    fn doubt(&self) -> &'static str {
        "Beside a finished row, half of the pairs lean on their neighbour. And every place of a bare face takes whatever hits it, so the vacuum has to be five times better."
    }
}

impl Placement for InTwoRounds {
    fn name(&self) -> &'static str {
        "The same, but every second pair first"
    }
    fn how(&self) -> &'static str {
        "The same bare face and the same tool. In each row, every second pair is laid first, and then those in the gaps. So no pair ever has a single neighbour to lean on."
    }
    fn steps(&self) -> f64 {
        1.0
    }
    fn beside_a_neighbour(&self) -> Option<(Tries, Evidence)> {
        None
    }
    fn beside_a_row(&self) -> Option<(Tries, Evidence)> {
        // Four laid first, and one of four in the gaps: below the others, bonds tear. Two more went well between two finished rows.
        Some((tries(5, 8), Evidence::FastQuantum))
    }
    fn first_of_a_row(&self) -> Option<(Tries, Evidence)> {
        OnBareRidges.first_of_a_row()
    }
    fn without_shortcuts(&self) -> Option<[Tries; 2]> {
        Some([tries(5, 5), tries(0, 5)])
    }
    fn doubt(&self) -> &'static str {
        "In the gaps, bonds tear in the diamond below, even when the tool holds the pair at the right angle. And it needs the same good vacuum."
    }
}

impl Placement for WithAFewHydrogens {
    fn name(&self) -> &'static str {
        "Every second pair first, on a covered face"
    }
    fn how(&self) -> &'static str {
        "The same order, but all of the face keeps its hydrogen, except in the groove that is being filled. So the diamond below stays whole. The tool is turned by the right angle. The new row is covered when it is complete, and not before, for hydrogen on a pair would keep the next one out. This is what the film shows."
    }
    fn steps(&self) -> f64 {
        // Two hydrogens go on, and two come off again, for each pair at worst.
        5.0
    }
    fn beside_a_neighbour(&self) -> Option<(Tries, Evidence)> {
        None
    }
    fn beside_a_row(&self) -> Option<(Tries, Evidence)> {
        // In the gaps, which are the hardest places. Two of them were the last gap of a row.
        Some((tries(4, 4), Evidence::FastQuantum))
    }
    fn first_of_a_row(&self) -> Option<(Tries, Evidence)> {
        OnBareRidges.first_of_a_row()
    }
    fn doubt(&self) -> &'static str {
        "It takes four more steps for each pair: two hydrogens have to come off before, and two go on again after."
    }
}

impl Placement for InACage {
    fn name(&self) -> &'static str {
        "A tool that holds the pair flat"
    }
    fn how(&self) -> &'static str {
        "Two bridges of carbon tie the two germanium atoms of the tool together, so that the pair is the third bridge, and lies in a cage. Pair after pair, on the same bare face."
    }
    fn steps(&self) -> f64 {
        1.0
    }
    fn beside_a_neighbour(&self) -> Option<(Tries, Evidence)> {
        None
    }
    fn beside_a_row(&self) -> Option<(Tries, Evidence)> {
        Some((tries(2, 3), Evidence::FastQuantum))
    }
    fn first_of_a_row(&self) -> Option<(Tries, Evidence)> {
        None
    }
    fn doubt(&self) -> &'static str {
        "One pair stood up after all, and stayed on the tool. How to make such a tool, and how to load it again, is open."
    }
}

impl Placement for OneByOne {
    fn name(&self) -> &'static str {
        "One carbon at a time"
    }
    fn how(&self) -> &'static str {
        "A tool sets down one carbon with two hydrogens. Another takes one of these off, and the next carbon goes there."
    }
    fn steps(&self) -> f64 {
        6.0
    }
    fn beside_a_neighbour(&self) -> Option<(Tries, Evidence)> {
        Some((tries(0, 5), Evidence::FastQuantum))
    }
    fn beside_a_row(&self) -> Option<(Tries, Evidence)> {
        None
    }
    fn first_of_a_row(&self) -> Option<(Tries, Evidence)> {
        Some((tries(5, 5), Evidence::FastQuantum))
    }
    fn doubt(&self) -> &'static str {
        "The second carbon went to the wrong place every time."
    }
}

/// The ideas, best first: by what to expect of the next pair in the hardest place that each has been tried in, with the same
/// shortcuts for all. That makes them comparable, and says little about how often they would work: see
/// [`Placement::without_shortcuts`].
pub fn ranked() -> Vec<&'static dyn Placement> {
    let mut list = PLACEMENTS.to_vec();
    let expected = |it: &dyn Placement| it.hardest().expected();
    list.sort_by(|a, b| expected(*b).total_cmp(&expected(*a)));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_of_two_are_no_certainty() {
        assert_eq!(tries(2, 2).expected(), 0.75);
        assert_eq!(tries(0, 0).expected(), 0.5);
        assert!(tries(0, 41).expected() < 0.03);
    }

    #[test]
    fn the_film_shows_the_best() {
        let list = ranked();
        println!("{:?}", list.iter().map(|it| (it.name(), it.hardest().expected())).collect::<Vec<_>>());
        assert_eq!([list[0].name(), list[1].name()], [WithAFewHydrogens.name(), InTwoRounds.name()]);
    }

    /// What the doubt about bare faces says: how many open places there are, and for how many steps, until a layer is done.
    #[test]
    fn bare_faces_need_a_better_vacuum() {
        const PAIRS: f64 = crate::mill::PAIRS_PER_TILE;
        // The tool, and the two places under it.
        let covered = PAIRS * OnTheFlatFace.steps() * 3.0;
        let bare = PAIRS * OnBareRidges.steps() * 2.0 * PAIRS;
        assert!((4.0..6.0).contains(&(bare / covered)), "{}", bare / covered);
    }
}
