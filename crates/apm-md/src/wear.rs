//! How a piece of diamond wears away in hot hydrogen, atom by atom, from more atoms than molecular dynamics can follow
//! for long enough.
//!
//! This is a kinetic Monte Carlo simulation on the lattice. The carbon leaves in pairs, as acetylene; an atom that has
//! nobody left to pair with leaves alone, as methane. How soon depends on one thing only: how many carbon neighbours
//! hold it. Each more makes it [`HOLD`] times slower. That is enough for corners to go first, then edges, and for flat
//! faces to go layer by layer.
//!
//! What it leaves out: diamond that turns to graphite before it goes, reactions between neighbours, and the time that
//! all of this takes. The order is what counts here.

use glam::DVec3;

use crate::build::Carve;
use crate::rng::Rng;

/// How many times longer an atom stays for each carbon neighbour more that holds it. With a barrier that is 0.8 eV
/// higher for each, it would be that at 3,500 K. An assumption: the barriers have not been computed.
pub const HOLD: f64 = 14.0;

/// One carbon atom.
#[derive(Clone, Debug)]
pub struct Wearing {
    /// Where it is, Å.
    pub position: DVec3,
    /// When it leaves: as a share of the way through, 0–1. Infinite for those that are kept.
    pub gone: f32,
    /// Where its four neighbours are, or would be, and when they leave. Less than nothing if they were never there.
    pub bonds: [(DVec3, f32); 4],
}

/// A molecule that leaves.
#[derive(Clone, Copy, Debug)]
pub struct Leaving {
    /// When.
    pub at: f32,
    /// From where, Å.
    pub from: DVec3,
    /// Whether it is acetylene. If not, it is methane.
    pub is_pair: bool,
}

/// The course of it.
#[derive(Clone, Debug, Default)]
pub struct Wear {
    /// All atoms.
    pub atoms: Vec<Wearing>,
    /// All molecules, in the order in which they leave.
    pub leaving: Vec<Leaving>,
}

/// Wears `piece` down to the atoms that it is told to `keep`. The clock runs so that its width shrinks evenly.
pub fn wear(piece: &Carve, keep: impl Fn(DVec3) -> bool, seed: u64) -> Wear {
    let network = piece.network();
    let kept: Vec<bool> = network.iter().map(|node| keep(node.position)).collect();
    let mut crystal = Crystal {
        partners: network.iter().map(|node| node.bonds.map(|(_, number)| number)).collect(),
        held: network
            .iter()
            .map(|node| node.bonds.iter().filter(|(_, number)| number.is_some()).count())
            .collect(),
        is_there: vec![true; network.len()],
        ready: Default::default(),
        place: vec![0; network.len()],
        kept,
    };
    (0..network.len()).for_each(|atom| crystal.enter(atom));

    let mut rng = Rng::new(seed);
    let mut order: Vec<(usize, Option<usize>)> = Vec::new();
    while let Some(first) = crystal.next(&mut rng) {
        // It takes the neighbour along that is held least, if that one is not held by more than two others.
        let second = crystal
            .neighbours(first)
            .filter(|&other| !crystal.kept[other] && crystal.held[other] <= 3)
            .min_by_key(|&other| crystal.held[other]);
        crystal.remove(first);
        if let Some(second) = second {
            crystal.remove(second);
        }
        order.push((first, second));
    }

    let whole = network.len() as f64;
    let core = crystal.is_there.iter().filter(|is_there| **is_there).count() as f64;
    // How wide what is left is, compared to the beginning.
    let width = |left: f64| (left / whole).cbrt();
    let mut left = whole;
    let mut gone = vec![f32::INFINITY; network.len()];
    let leaving = order
        .iter()
        .map(|&(first, second)| {
            left -= 1.0 + f64::from(u8::from(second.is_some()));
            let at = ((1.0 - width(left)) / (1.0 - width(core))) as f32;
            let atoms = [Some(first), second];
            atoms.into_iter().flatten().for_each(|atom| gone[atom] = at);
            let position = |atom: usize| network[atom].position;
            let from = second.map_or(position(first), |second| 0.5 * (position(first) + position(second)));
            Leaving { at, from, is_pair: second.is_some() }
        })
        .collect();
    let atoms = network
        .iter()
        .zip(&gone)
        .map(|(node, &own)| Wearing {
            position: node.position,
            gone: own,
            bonds: node.bonds.map(|(towards, number)| (towards, number.map_or(-1.0, |number| gone[number]))),
        })
        .collect();
    Wear { atoms, leaving }
}

/// What is left, and who may leave next.
struct Crystal {
    /// The neighbours that each atom has at first.
    partners: Vec<[Option<usize>; 4]>,
    /// How many of them are still there.
    held: Vec<usize>,
    is_there: Vec<bool>,
    kept: Vec<bool>,
    /// Those that may leave, by how many neighbours hold them: none to three.
    ready: [Vec<usize>; 4],
    /// Where in its list each one is.
    place: Vec<usize>,
}

impl Crystal {
    fn neighbours(&self, atom: usize) -> impl Iterator<Item = usize> + '_ {
        self.partners[atom].iter().flatten().copied().filter(|&other| self.is_there[other])
    }

    fn enter(&mut self, atom: usize) {
        if !self.kept[atom] && self.held[atom] < 4 {
            let list = &mut self.ready[self.held[atom]];
            self.place[atom] = list.len();
            list.push(atom);
        }
    }

    fn leave_list(&mut self, atom: usize) {
        if !self.kept[atom] && self.held[atom] < 4 {
            let list = &mut self.ready[self.held[atom]];
            let place = self.place[atom];
            list.swap_remove(place);
            if let Some(&moved) = list.get(place) {
                self.place[moved] = place;
            }
        }
    }

    /// Picks who leaves next.
    fn next(&self, rng: &mut Rng) -> Option<usize> {
        let rate = |held: usize| self.ready[held].len() as f64 * HOLD.powi(-(held as i32));
        let mut pick = rng.uniform() * (0..4).map(rate).sum::<f64>();
        let list = (0..4).find(|&held| {
            pick -= rate(held);
            pick < 0.0
        });
        let list = &self.ready[list.or_else(|| (0..4).find(|&held| !self.ready[held].is_empty()))?];
        Some(list[((rng.uniform() * list.len() as f64) as usize).min(list.len() - 1)])
    }

    fn remove(&mut self, atom: usize) {
        self.leave_list(atom);
        self.is_there[atom] = false;
        let others: Vec<usize> = self.neighbours(atom).collect();
        for other in others {
            self.leave_list(other);
            self.held[other] -= 1;
            self.enter(other);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: DVec3 = DVec3::new(20.0, 14.0, 12.0);

    fn brick() -> Carve {
        Carve::new(30.0, |p| p.abs().cmplt(HALF).all())
    }
    fn is_core(p: DVec3) -> bool {
        p.length() < 6.0
    }

    #[test]
    fn everything_goes_but_the_core() {
        let wear = wear(&brick(), is_core, 1);
        assert!(wear.atoms.iter().all(|atom| atom.gone.is_infinite() == is_core(atom.position)));
        let molecules = |is_pair: bool| wear.leaving.iter().filter(|m| m.is_pair == is_pair).count();
        let gone = wear.atoms.iter().filter(|atom| atom.gone.is_finite()).count();
        assert_eq!(2 * molecules(true) + molecules(false), gone);
        assert!(molecules(true) > 3 * molecules(false), "{} of {} alone", molecules(false), wear.leaving.len());
        assert!(wear.leaving.is_sorted_by(|a, b| a.at <= b.at));
        assert!((wear.leaving.last().unwrap().at - 1.0).abs() < 1e-3);
    }

    #[test]
    fn corners_go_before_faces() {
        let wear = wear(&brick(), is_core, 1);
        // How far out an atom is along each axis, and when those near corners and near the middles of faces leave.
        let mean = |include: &dyn Fn([f64; 3]) -> bool| {
            let times: Vec<f32> = wear
                .atoms
                .iter()
                .filter(|atom| include((atom.position.abs() / HALF).to_array()))
                .map(|atom| atom.gone)
                .collect();
            assert!(times.len() > 20, "{} atoms", times.len());
            times.iter().sum::<f32>() / times.len() as f32
        };
        let corner = mean(&|out| out.iter().all(|x| *x > 0.7));
        let face = mean(&|out| out.iter().any(|x| *x > 0.85) && out.iter().filter(|x| **x < 0.4).count() == 2);
        assert!(corner < 0.75 * face, "corners at {corner}, faces at {face}");
    }

    #[test]
    fn neighbours_agree_about_each_other() {
        let wear = wear(&brick(), is_core, 2);
        for atom in &wear.atoms {
            for (towards, gone) in atom.bonds {
                let other = wear.atoms.iter().find(|other| other.position.distance(towards) < 1e-6);
                assert_eq!(other.map_or(-1.0, |other| other.gone), gone);
            }
        }
    }
}
