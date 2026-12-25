//! How the corner of a block wears away in glowing hydrogen, atom by atom, over more time than molecular dynamics can
//! follow.
//!
//! This is a kinetic Monte Carlo simulation on the lattice. Hydrogen takes the carbon away one atom at a time, as methane.
//! How soon depends on one thing only: how many carbon neighbours hold it. On a face (001) an atom has just two, but there
//! neighbours pair up, and that counts for a third. At 1,100 K each more makes it thousands of times slower. So edges and
//! corners go first, and on the ridged faces whole rows: once an atom of one has gone, the others follow, one after another.
//! What was below is then no better held than the rows beside it. So these faces get grooves, a nanometre or so deep.
//!
//! What it leaves out: atoms that come back, diamond that turns to graphite before it goes, and the time that all of this
//! takes. The order is what counts here. In experiments, a face loses between 3 and 100 nanometres in an hour.

use std::collections::HashMap;

use glam::DVec3;

use crate::{build::Carve, rng::Rng};

/// How much higher the barrier is for each carbon neighbour more that holds an atom, eV. An assumption: nobody has computed
/// these barriers.
const BARRIER: f64 = 0.8;
/// Thermal energy in the oven, eV: at 1,100 K.
const HEAT: f64 = 8.617e-5 * 1100.0;

/// How many times longer an atom stays for each neighbour more.
fn hold() -> f64 {
    (BARRIER / HEAT).exp()
}

/// One carbon atom.
#[derive(Clone, Debug)]
pub struct Wearing {
    /// Where it is, Å.
    pub position: DVec3,
    /// When it leaves: as a share of the way through, 0–1. Infinite for those that stay.
    pub gone: f32,
    /// Where its four neighbours are, or would be, and when they leave. Less than nothing if they were never there, and
    /// infinite if they are in the part of the block that is not simulated.
    pub bonds: [(DVec3, f32); 4],
}

/// The course of it.
#[derive(Clone, Debug, Default)]
pub struct Wear {
    /// All atoms.
    pub atoms: Vec<Wearing>,
    /// Those that leave, in that order: their numbers.
    pub leaving: Vec<usize>,
}

impl Wear {
    /// When the one at this place in the order leaves. They do so at an even pace.
    pub fn when(&self, place: usize) -> f32 {
        (place as f32 + 0.5) / self.leaving.len() as f32
    }
}

/// Takes so many atoms off `piece`, which is part of a larger one: where that goes on, `is_behind`. What the cutter left out
/// near the cut, because it hung by one bond, counts as part of that.
pub fn wear(piece: &Carve, is_behind: impl Fn(DVec3) -> bool, count: usize, seed: u64) -> Wear {
    let network = piece.network();
    // Places around the piece get numbers, too: those that are empty from the beginning, or belong to the rest.
    let mut around: HashMap<[i64; 3], usize> = HashMap::new();
    let mut there = vec![true; network.len()];
    let partners: Vec<[usize; 4]> = network
        .iter()
        .map(|node| {
            node.bonds.map(|(at, number)| {
                number.unwrap_or_else(|| {
                    *around.entry((at * 100.0).round().to_array().map(|x| x as i64)).or_insert_with(|| {
                        there.push(is_behind(at));
                        there.len() - 1
                    })
                })
            })
        })
        .collect();
    let mut beside = vec![Vec::new(); there.len()];
    for (atom, places) in partners.iter().enumerate() {
        places.iter().for_each(|&place| beside[place].push(atom));
    }
    let mut crystal =
        Crystal { partners, beside, there, ready: Default::default(), listed: vec![None; network.len()] };
    (0..network.len()).for_each(|atom| crystal.sort(atom));

    let mut rng = Rng::new(seed);
    let leaving: Vec<usize> = std::iter::from_fn(|| {
        let next = crystal.next(&mut rng)?;
        crystal.remove(next);
        Some(next)
    })
    .take(count)
    .collect();

    let mut wear = Wear { atoms: Vec::new(), leaving };
    let mut gone = crystal.there[..].iter().map(|_| f32::INFINITY).collect::<Vec<_>>();
    around.values().filter(|place| !crystal.there[**place]).for_each(|&place| gone[place] = -1.0);
    for (place, &atom) in wear.leaving.iter().enumerate() {
        gone[atom] = wear.when(place);
    }
    let bonds = |atom: usize| {
        let places = crystal.partners[atom];
        std::array::from_fn(|n| (network[atom].bonds[n].0, gone[places[n]]))
    };
    wear.atoms = (0..network.len())
        .map(|atom| Wearing { position: network[atom].position, gone: gone[atom], bonds: bonds(atom) })
        .collect();
    wear
}

/// What is left, and who may leave next.
struct Crystal {
    /// The four places next to each atom.
    partners: Vec<[usize; 4]>,
    /// The atoms that were next to each place at first.
    beside: Vec<Vec<usize>>,
    /// Whether there is an atom at each place.
    there: Vec<bool>,
    /// Those that may leave, by how firmly they are held: by none, up to three.
    ready: [Vec<usize>; 4],
    /// In which of these lists each one is, and where.
    listed: Vec<Option<[usize; 2]>>,
}

impl Crystal {
    fn neighbours(&self, atom: usize) -> usize {
        self.partners[atom].iter().filter(|place| self.there[**place]).count()
    }

    /// How firmly an atom is held: by so many neighbours. One with only two pairs up with another like it, if there is an empty
    /// place between them.
    fn held(&self, atom: usize) -> usize {
        let count = self.neighbours(atom);
        let is_like_it = |other: &usize| *other != atom && self.there[*other] && self.neighbours(*other) == 2;
        let mut empty = self.partners[atom].iter().filter(|place| !self.there[**place]);
        let is_paired = count == 2 && empty.any(|place| self.beside[*place].iter().any(is_like_it));
        count + usize::from(is_paired)
    }

    /// Puts an atom into the list where it belongs now.
    fn sort(&mut self, atom: usize) {
        if let Some([list, place]) = self.listed[atom].take() {
            self.ready[list].swap_remove(place);
            if let Some(&moved) = self.ready[list].get(place) {
                self.listed[moved] = Some([list, place]);
            }
        }
        let held = self.held(atom);
        if self.there[atom] && held < 4 {
            self.listed[atom] = Some([held, self.ready[held].len()]);
            self.ready[held].push(atom);
        }
    }

    /// Picks who leaves next.
    fn next(&self, rng: &mut Rng) -> Option<usize> {
        let slower = hold();
        let rate = |held: usize| self.ready[held].len() as f64 * slower.powi(-(held as i32));
        let mut pick = rng.uniform() * (0..4).map(rate).sum::<f64>();
        let list = (0..4).find(|&held| {
            pick -= rate(held);
            pick < 0.0
        });
        let list = &self.ready[list.or_else(|| (0..4).find(|&held| !self.ready[held].is_empty()))?];
        Some(list[((rng.uniform() * list.len() as f64) as usize).min(list.len() - 1)])
    }

    fn remove(&mut self, atom: usize) {
        self.there[atom] = false;
        // This changes how its neighbours are held, and those that they pair up with.
        let mut touched = vec![atom];
        for &place in self.partners[atom].iter().filter(|place| **place < self.partners.len()) {
            touched.push(place);
            let empty = self.partners[place].iter().filter(|place| !self.there[**place]);
            touched.extend(empty.flat_map(|place| &self.beside[*place]));
        }
        touched.sort_unstable();
        touched.dedup();
        touched.into_iter().for_each(|atom| self.sort(atom));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corner of a block, with its faces (001), (110) and (1̄10): how far it goes along each, Å.
    const SIZE: DVec3 = DVec3::new(40.0, 25.0, 30.0);

    fn axes() -> [DVec3; 3] {
        [DVec3::Z, DVec3::new(1.0, 1.0, 0.0), DVec3::new(-1.0, 1.0, 0.0)].map(DVec3::normalize)
    }
    /// How far below each face something is, from the middle of the piece.
    fn below(p: DVec3) -> DVec3 {
        let along = DVec3::from_array(axes().map(|axis| axis.dot(p)));
        0.5 * SIZE - along
    }
    fn corner(count: usize) -> Wear {
        let piece = Carve::rough(32.0, |p| {
            let below = below(p);
            below.min_element() > 0.0 && below.cmplt(SIZE).all()
        });
        wear(&piece, |p| below(p).cmpge(SIZE - 3.0).any(), count, 1)
    }

    #[test]
    fn exactly_as_many_leave_as_they_should_and_each_only_once() {
        let wear = corner(1500);
        assert_eq!(wear.leaving.len(), 1500);
        assert_eq!(wear.atoms.iter().filter(|atom| atom.gone.is_finite()).count(), 1500);
        assert!((0..1500).all(|n| wear.atoms[wear.leaving[n]].gone == wear.when(n)));
    }

    /// Nothing leaves from the inside, or from where the block goes on.
    #[test]
    fn only_what_hydrogen_can_reach_leaves() {
        let wear = corner(1500);
        for atom in wear.atoms.iter().filter(|atom| atom.gone.is_finite()) {
            assert!(atom.bonds.iter().any(|(_, gone)| *gone < atom.gone), "{atom:?}");
        }
    }

    /// Most go from the ends of rows, where only two others hold them. The first of a row has three. And nothing digs deep
    /// holes.
    #[test]
    fn rows_unzip_from_their_ends() {
        let wear = corner(900);
        let gone = || wear.atoms.iter().filter(|atom| atom.gone.is_finite());
        let held = |atom: &&Wearing| atom.bonds.iter().filter(|(_, gone)| *gone > atom.gone).count();
        let loose = gone().filter(|atom| held(atom) <= 2).count() as f32 / gone().count() as f32;
        assert!(loose > 0.8, "only {loose} of them were held by two or less");
        let deepest = gone().map(|atom| below(atom.position).min_element()).fold(0.0, f64::max);
        assert!(deepest < 16.0, "a hole {deepest} deep");
    }

    #[test]
    fn neighbours_agree_about_each_other() {
        let wear = corner(800);
        let near = |a: DVec3, b: DVec3| a.distance(b) < 1e-6;
        for atom in wear.atoms.iter().step_by(37) {
            for (towards, gone) in atom.bonds {
                if let Some(other) = wear.atoms.iter().find(|other| near(other.position, towards)) {
                    assert_eq!(other.gone, gone);
                } else {
                    assert!(gone == -1.0 || gone.is_infinite());
                }
            }
        }
    }
}
