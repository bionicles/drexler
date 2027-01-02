//! The tool that lays pairs of carbon atoms: diamond that ends in a ridge, with two germanium atoms that hold one atom of the
//! pair each. It stands as it does when it lays them: turned by 65 degrees against the pose in which its end was first calculated.
//!
//! The loading pose comes from the earlier `scripts/two_rounds.py` run. The film registers the holder to the driven collar in each new recording. The diamond above it is that of the crystal which the end was
//! cut from. `scripts/turned_tool.py` puts them together.

use glam::DVec3;

/// What kind of atom it is. The potential of this crate does not know germanium, so it is no [`crate::element::Element`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Kind {
    Carbon,
    Hydrogen,
    Germanium,
}

/// Which part of the tool an atom belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The pair that it brings.
    Pair,
    /// The end that has been simulated.
    End,
    /// Hydrogen that stood in for the rest of the tool there.
    Cut,
    /// The rest.
    Rest,
    /// Acetylene that has just been loaded, seen from the same place.
    Whole,
    /// What is left of it after the first taker.
    Left,
}

/// An atom of the tool.
#[derive(Clone, Copy, Debug)]
pub struct ToolAtom {
    /// What it is.
    pub kind: Kind,
    /// And what for.
    pub part: Part,
    /// Where it is, seen from the middle of the pair, Å: *x* along the row that the pair belongs to, and *z* up.
    pub at: DVec3,
}

fn all() -> impl Iterator<Item = ToolAtom> {
    let lines = include_str!("../../data/turned_tool.txt").lines().filter(|line| !line.starts_with('#'));
    lines.map(|line| read(line).unwrap_or_else(|| panic!("not an atom: {line}")))
}

/// The atoms, first those that were simulated, in the order of the simulation.
pub fn ridge_tool() -> Vec<ToolAtom> {
    all().filter(|atom| !matches!(atom.part, Part::Whole | Part::Left)).collect()
}

/// What it carries earlier: the two carbon atoms, and then the hydrogens that are left.
pub fn carried(when: Part) -> Vec<DVec3> {
    all().filter(|atom| atom.part == when).map(|atom| atom.at).collect()
}

fn read(line: &str) -> Option<ToolAtom> {
    let mut words = line.split_whitespace();
    let kind = match words.next()? {
        "C" => Kind::Carbon,
        "H" => Kind::Hydrogen,
        "Ge" => Kind::Germanium,
        _ => return None,
    };
    let part = match words.next()? {
        "pair" => Part::Pair,
        "end" => Part::End,
        "cut" => Part::Cut,
        "rest" => Part::Rest,
        "whole" => Part::Whole,
        "left" => Part::Left,
        _ => return None,
    };
    let mut number = || words.next()?.parse().ok();
    Some(ToolAtom { kind, part, at: DVec3::new(number()?, number()?, number()?) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every carbon has four bonds, except in the socket. The pair holds together by a triple one. While the tool carries it, one of its
    /// carbons leans over and is held by both germanium atoms, and one of these then has four bonds and not three.
    #[test]
    fn every_atom_of_the_tool_is_held() {
        /// Bonds to what is higher than this are in the socket, Å.
        const SOCKET: f64 = 9.6;
        let tool: Vec<_> = ridge_tool().into_iter().filter(|atom| atom.part != Part::Cut).collect();
        let bonded = |a: &ToolAtom, b: &ToolAtom| {
            let reach = match (a.kind, b.kind) {
                (Kind::Hydrogen, Kind::Hydrogen) => 0.0,
                (Kind::Hydrogen, _) | (_, Kind::Hydrogen) => 1.3,
                (Kind::Germanium, _) | (_, Kind::Germanium) => 2.2,
                _ => 1.85,
            };
            (0.1..reach).contains(&a.at.distance(b.at))
        };
        for atom in &tool {
            let bonds = tool.iter().filter(|other| bonded(atom, other)).count();
            let expected = match (atom.kind, atom.part) {
                (Kind::Hydrogen, _) => 1..=1,
                (Kind::Germanium, _) => 3..=4,
                (Kind::Carbon, Part::Pair) => 2..=3,
                (Kind::Carbon, _) => 4..=4,
            };
            assert!(expected.contains(&bonds) || atom.at.z > SOCKET, "{bonds} bonds: {atom:?}");
        }
        assert_eq!(tool.iter().filter(|atom| atom.kind == Kind::Germanium).count(), 2);
    }

    #[test]
    fn hydrogens_keep_their_distance() {
        let tool = ridge_tool();
        let hydrogens: Vec<_> =
            tool.iter().filter(|atom| atom.kind == Kind::Hydrogen && atom.part != Part::Cut).collect();
        for (n, a) in hydrogens.iter().enumerate() {
            assert!(hydrogens[..n].iter().all(|b| a.at.distance(b.at) > 1.6), "{a:?}");
        }
    }
}
