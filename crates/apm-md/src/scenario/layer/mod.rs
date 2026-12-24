//! One whole layer of diamond, built on C(111):H one pair of carbon atoms at a time.
//!
//! The surface repeats, see [`terrace`], and every step happens in all its images at once, as with
//! a row of tools that work together. This module holds the order of the encounters and puts in
//! their *products*: an atom is added or removed, the structure relaxes, moves for a moment at
//! 300 K and relaxes again. No tool is present, so this shows which bonds the products settle
//! into, not whether a tool can bring them about.

pub mod growth;
pub mod record;
pub mod tools;

use std::collections::BTreeMap;

use glam::{DQuat, DVec3};
use serde::{Deserialize, Serialize};

use crate::build::{COLUMNS, PLACES, Place, ROWS, edges, terrace};
use crate::element::Element;
use crate::minimize::relax;
use crate::neighbor::Boundary;
use crate::potential::{Model, Potential};
use crate::scenario::TEMPERATURE;
use crate::simulation::{Config, Simulation};
use crate::structure::{Atom, Role, Structure};
use crate::traj::bonds_with;

/// Bilayers of the substrate.
const BILAYERS: usize = 3;
/// Column of the first pair of every row.
const FIRST: usize = 4;
/// Range of the non-bonded forces, Å.
const CUTOFF: f64 = 7.0;
/// Time step, fs.
const TIME_STEP: f64 = 0.25;
/// Time at 300 K after each encounter, fs.
const PAUSE: f64 = 500.0;

/// The carbon of a [`Place`] that an encounter acts on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Carbon {
    /// The surface atom below the pair.
    S,
    /// The lower atom of the pair.
    A,
    /// The upper atom of the pair.
    B,
}

/// What an encounter does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    /// Takes one hydrogen off.
    Take,
    /// Sets down C₂.
    Lay,
    /// Gives one hydrogen.
    Give,
}

/// One tool encounter.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Encounter {
    /// What it does.
    pub kind: Kind,
    /// Which carbon it acts on; for [`Kind::Lay`] the surface atom.
    pub carbon: Carbon,
    /// The place of that carbon.
    pub place: Place,
    /// Side of the carbon where the hydrogen sits.
    pub side: DVec3,
}

/// What surrounds a pair when it is laid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Surrounding {
    /// Nothing.
    Alone,
    /// The last pair of the first row, nothing else.
    FirstRow,
    /// Both ends of the first row.
    FirstRowEnd,
    /// A finished row.
    RowStart,
    /// A finished row and the last pair: an inner corner.
    Corner,
    /// A finished row and both ends of its own.
    RowEnd,
    /// Finished rows on both sides.
    TrenchStart,
    /// Finished rows on both sides and the last pair.
    Trench,
    /// Pairs on all sides.
    Closing,
}

/// Encounters that belong together: those of one pair, or a clean-up.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// The pair.
    pub place: Place,
    /// Its surrounding.
    pub surrounding: Surrounding,
    /// What to do, in order.
    pub encounters: Vec<Encounter>,
}

/// The whole layer.
pub fn sequence() -> Vec<Group> {
    use Kind::{Give, Lay, Take};
    let up = DVec3::Z;
    let surface = |kind, place| Encounter { kind, carbon: Carbon::S, place, side: up };
    let lower = |kind, p: Place, towards: Place| Encounter {
        kind,
        carbon: Carbon::A,
        place: p,
        side: side(p.lower(), towards.upper()),
    };
    let upper = |kind, p: Place, side| Encounter { kind, carbon: Carbon::B, place: p, side };
    let mut groups = Vec::new();
    // Downwards from row 0, so that every row meets the lower atoms of the one before.
    for row in std::iter::once(0).chain((1..ROWS).rev()) {
        for n in 0..COLUMNS {
            let p = Place::new(FIRST as i64 - n as i64, row as i64);
            let last = n + 1 == COLUMNS;
            // The lower atom of the finished row that the new upper atom reaches, and the open side
            // of the new lower atom.
            let (across, ahead) = (p.lowers()[2], p.uppers()[2]);
            let mut encounters = vec![surface(Take, p), surface(Lay, p)];
            let surrounding = if row == 0 {
                encounters.push(upper(Give, p, up));
                if n == 0 {
                    encounters.push(upper(Give, p, side(p.upper(), p.lowers()[1].lower())));
                }
                let start = Place { column: FIRST, row };
                if last {
                    // The first pair, a methyl group until now, closes the row.
                    encounters.push(upper(Take, start, side(start.upper(), p.lower())));
                }
                // The lower atom of the pair before now has both its neighbours in the row.
                if n > 0 {
                    let before = p.lowers()[1];
                    encounters.push(lower(Give, before, before.uppers()[2]));
                }
                if last {
                    encounters.push(lower(Give, p, ahead));
                }
                [Surrounding::Alone, Surrounding::FirstRow, Surrounding::FirstRowEnd][n.min(1) + usize::from(last)]
            } else {
                // Before the group comes, so that it finds an open bond to lean on.
                encounters.insert(1, lower(Take, across, p));
                encounters.push(upper(Give, p, up));
                if row > 1 {
                    encounters.push(lower(Give, p, ahead));
                    [Surrounding::RowStart, Surrounding::Corner, Surrounding::RowEnd][n.min(1) + usize::from(last)]
                } else {
                    [Surrounding::TrenchStart, Surrounding::Trench, Surrounding::Closing]
                        [n.min(1) + usize::from(last)]
                }
            };
            groups.push(Group { place: p, surrounding, encounters });
        }
    }
    groups
}

/// Direction from one point to another in the periodic cell.
fn side(from: DVec3, to: DVec3) -> DVec3 {
    boundary().displacement(from, to).normalize()
}

/// The periodic cell.
pub fn boundary() -> Boundary {
    Boundary::Periodic(edges())
}

/// What an atom is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Identity {
    /// Deeper than the surface.
    Substrate,
    /// A carbon of the surface or of the new layer.
    Carbon(Carbon, Place),
    /// A hydrogen that an encounter may take or has given.
    Hydrogen,
}

/// A [`State`] in a form that can be stored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// See [`State::numbers`].
    pub numbers: Vec<usize>,
    /// See [`State::identities`].
    pub identities: Vec<Identity>,
    /// Positions, Å.
    pub positions: Vec<DVec3>,
    /// Potential energy, eV.
    pub energy: f64,
}

/// The surface at some point of the sequence.
#[derive(Clone, Debug)]
pub struct State {
    /// The atoms.
    pub structure: Structure,
    /// Number of each atom, which it keeps for good.
    pub numbers: Vec<usize>,
    /// What each atom is.
    pub identities: Vec<Identity>,
    /// Potential energy, eV.
    pub energy: f64,
    /// Hydrogens every carbon of surface and layer should have.
    hydrogens: BTreeMap<(Carbon, Place), usize>,
    /// Number of the next atom.
    next: usize,
}

impl State {
    /// The bare surface, relaxed.
    pub fn bare() -> Self {
        let structure = terrace(BILAYERS);
        let mut identities = vec![Identity::Substrate; structure.atoms.len()];
        for place in Place::all() {
            identities[place.index()] = Identity::Carbon(Carbon::S, place);
            identities[PLACES + place.index()] = Identity::Hydrogen;
        }
        let next = identities.len();
        let mut state = Self {
            structure,
            numbers: (0..next).collect(),
            identities,
            energy: 0.0,
            hydrogens: Place::all().map(|p| ((Carbon::S, p), 1)).collect(),
            next,
        };
        state.energy = state.relax(20_000);
        state
    }

    /// What `groups`, from the beginning of the sequence to the end of a row, should leave behind,
    /// relaxed.
    pub fn after(groups: &[Group]) -> Self {
        let mut state = Self::bare();
        for group in groups {
            let p = group.place;
            let hydrogen = state.carbon(Carbon::S, p).and_then(|i| state.hydrogen(i, DVec3::Z));
            if let Some(hydrogen) = hydrogen {
                state.forget(hydrogen);
            }
            state.hydrogens.insert((Carbon::S, p), 0);
            state.add(Identity::Carbon(Carbon::A, p), p.lower());
            state.add(Identity::Carbon(Carbon::B, p), p.upper());
            state.add(Identity::Hydrogen, p.upper() + DVec3::Z * 1.09);
            state.hydrogens.insert((Carbon::B, p), 1);
        }
        let laid: Vec<Place> = Place::all().filter(|&p| state.carbon(Carbon::A, p).is_some()).collect();
        for p in laid {
            let ahead = p.uppers()[2];
            let open = state.carbon(Carbon::B, ahead).is_none();
            if open {
                state.add(Identity::Hydrogen, p.lower() + side(p.lower(), ahead.upper()) * 1.09);
            }
            state.hydrogens.insert((Carbon::A, p), usize::from(open));
        }
        state.energy = state.relax(20_000);
        state
    }

    /// For storage.
    pub fn snapshot(&self) -> Snapshot {
        let Self { structure, numbers, identities, energy, .. } = self;
        let (numbers, identities) = (numbers.clone(), identities.clone());
        Snapshot { numbers, identities, positions: structure.positions(), energy: *energy }
    }

    /// The state that `snapshot` was made of. Every carbon should have the hydrogens it has.
    pub fn restore(snapshot: &Snapshot) -> Self {
        let bare = terrace(BILAYERS);
        let atom = |((&number, &identity), &position): ((&usize, &Identity), &DVec3)| {
            let element = if identity == Identity::Hydrogen { Element::H } else { Element::C };
            let atom = bare.atoms.get(number).copied();
            Atom { position, ..atom.unwrap_or(Atom::at_rest(element, Role::Payload, position)) }
        };
        let Snapshot { numbers, identities, positions, energy } = snapshot.clone();
        let atoms = numbers.iter().zip(&identities).zip(&positions).map(atom).collect();
        let next = numbers.iter().max().map_or(0, |n| n + 1);
        let mut state =
            Self { structure: Structure { atoms }, numbers, identities, energy, hydrogens: BTreeMap::new(), next };
        for (i, identity) in state.identities.iter().enumerate() {
            if let Identity::Carbon(carbon, place) = *identity {
                let near = state.neighbors(i).into_iter();
                let count = near.filter(|&j| state.identities[j] == Identity::Hydrogen).count();
                state.hydrogens.insert((carbon, place), count);
            }
        }
        state
    }

    /// Index of a carbon of the surface or the new layer.
    pub fn carbon(&self, carbon: Carbon, place: Place) -> Option<usize> {
        self.identities.iter().position(|&i| i == Identity::Carbon(carbon, place))
    }

    /// Pairs of bonded atoms.
    pub fn bonds(&self) -> Vec<(u32, u32)> {
        bonds_with(&self.structure.elements(), &self.structure.positions(), &[], boundary())
    }

    /// Indices of the atoms bonded to atom `i`.
    fn neighbors(&self, i: usize) -> Vec<usize> {
        let other = |(a, b): (u32, u32)| match (a as usize, b as usize) {
            (a, b) if a == i => Some(b),
            (a, b) if b == i => Some(a),
            _ => None,
        };
        self.bonds().into_iter().filter_map(other).collect()
    }

    /// Unit vector from atom `i` to atom `j`.
    fn direction(&self, i: usize, j: usize) -> DVec3 {
        side(self.structure.atoms[i].position, self.structure.atoms[j].position)
    }

    /// Relaxes everything and returns the energy, eV.
    fn relax(&mut self, steps: usize) -> f64 {
        let mut potential = Potential::new(self.structure.elements(), boundary(), Model::full(CUTOFF));
        potential.set_rigid_groups(self.structure.atoms.iter().map(|a| a.motion as u8).collect());
        let mut positions = self.structure.positions();
        let relaxed = relax(&mut potential, &mut positions, &self.structure.movable(), 5e-3, steps);
        self.structure.set_positions(&positions);
        relaxed.energy.total()
    }

    /// Turns the pair at `place` about the vertical through its lower atom until its upper atom
    /// points to `azimuth`, radians from *x* towards *y*. It does so by itself all the time while
    /// the lower atom has a single bond to the layer.
    pub fn turn(&mut self, place: Place, azimuth: f64) {
        let Some((a, b)) = self.carbon(Carbon::A, place).zip(self.carbon(Carbon::B, place)) else { return };
        let mut group = vec![b];
        for carbon in [a, b] {
            let near = self.neighbors(carbon).into_iter();
            group.extend(near.filter(|&j| self.identities[j] == Identity::Hydrogen));
        }
        let now = self.direction(a, b);
        let pivot = self.structure.atoms[a].position;
        let turn = DQuat::from_rotation_z(azimuth - now.y.atan2(now.x));
        for i in group {
            let position = &mut self.structure.atoms[i].position;
            *position = pivot + turn * (*position - pivot);
        }
        self.energy = self.relax(4_000);
    }

    /// The hydrogen of atom `i` that is nearest to the direction `side`.
    fn hydrogen(&self, i: usize, side: DVec3) -> Option<usize> {
        let facing = |&j: &usize| self.direction(i, j).dot(side);
        let near = self.neighbors(i).into_iter();
        near.filter(|&j| self.structure.atoms[j].element == Element::H)
            .max_by(|a, b| facing(a).total_cmp(&facing(b)))
    }

    /// Removes an atom.
    fn forget(&mut self, i: usize) {
        self.structure.atoms.remove(i);
        self.identities.remove(i);
        self.numbers.remove(i);
    }

    /// Adds an atom.
    fn add(&mut self, identity: Identity, position: DVec3) {
        let element = if identity == Identity::Hydrogen { Element::H } else { Element::C };
        self.structure.atoms.push(Atom::at_rest(element, Role::Payload, position));
        self.identities.push(identity);
        self.numbers.push(self.next);
        self.next += 1;
    }

    /// Relaxes, moves for a moment at 300 K.
    fn settle(&mut self, seed: u64) {
        self.relax(500);
        let config = Config {
            time_step: TIME_STEP,
            temperature: TEMPERATURE,
            friction: 0.005,
            model: Model::full(CUTOFF),
            seed,
            ..Config::default()
        };
        let mut simulation = Simulation::within(&self.structure, boundary(), config);
        simulation.randomize_velocities();
        simulation.step((PAUSE / TIME_STEP) as usize);
        self.structure.set_positions(simulation.positions());
    }

    /// Puts in the product of `encounter`, lets it settle, and returns the energy it released or
    /// cost, eV. `lean` is that of the C₂ group.
    pub fn advance(&mut self, encounter: &Encounter, lean: (f64, f64), seed: u64) -> Result<f64, String> {
        let Encounter { kind, carbon, place, side } = *encounter;
        let at = self.carbon(carbon, place).ok_or("the carbon is not there")?;
        let origin = self.structure.atoms[at].position;
        match kind {
            Kind::Take => {
                let hydrogen = self.hydrogen(at, side).ok_or("there is no hydrogen to take")?;
                self.forget(hydrogen);
                *self.hydrogens.entry((carbon, place)).or_default() -= 1;
            }
            Kind::Give => {
                let crowd: DVec3 = self.neighbors(at).into_iter().map(|j| self.direction(at, j)).sum();
                self.add(Identity::Hydrogen, origin + (side - 0.4 * crowd).normalize() * 1.15);
                *self.hydrogens.entry((carbon, place)).or_default() += 1;
            }
            Kind::Lay => {
                let axis = tools::axis(lean);
                self.add(Identity::Carbon(Carbon::A, place), origin + 1.55 * axis);
                self.add(Identity::Carbon(Carbon::B, place), origin + 2.76 * axis);
                // The tool still holds the group; a hydrogen stands for it.
                self.add(Identity::Hydrogen, origin + 3.83 * axis);
                self.settle(seed + 50);
                self.forget(self.identities.len() - 1);
                self.next -= 1;
            }
        }
        self.settle(seed);
        let before = std::mem::replace(&mut self.energy, 0.0);
        self.energy = self.relax(4_000);
        Ok(self.energy - before)
    }

    /// Everything that differs from perfect diamond with the hydrogens it should have. Bonds that
    /// are still to come count as missing. Places are given by their [`record::indices`].
    pub fn faults(&self) -> Vec<String> {
        let mut faults = Vec::new();
        let bonds = self.bonds();
        let place = |carbon: Carbon, p: Place| {
            let [i, j] = record::indices(p);
            format!("{carbon:?}({i}, {j})")
        };
        let mut found = Vec::new();
        let mut hydrogens: BTreeMap<(Carbon, Place), usize> = BTreeMap::new();
        for &(i, j) in &bonds {
            let mut ends = [self.identities[i as usize], self.identities[j as usize]];
            if let [Identity::Hydrogen, _] = ends {
                ends.reverse();
            }
            match ends {
                [Identity::Carbon(a, p), Identity::Carbon(b, q)] => {
                    found.push(if a <= b { ((a, p), (b, q)) } else { ((b, q), (a, p)) });
                }
                [Identity::Carbon(a, p), Identity::Hydrogen] => *hydrogens.entry((a, p)).or_default() += 1,
                _ => {}
            }
        }
        for &((a, p), (b, q)) in &found {
            let belongs = match (a, b) {
                (Carbon::S, Carbon::A) => p == q,
                (Carbon::A, Carbon::B) => p.uppers().contains(&q),
                _ => false,
            };
            if !belongs {
                faults.push(format!("{}-{} is wrong", place(a, p), place(b, q)));
            }
        }
        for p in Place::all().filter(|&p| self.carbon(Carbon::A, p).is_some()) {
            if !found.contains(&((Carbon::S, p), (Carbon::A, p))) {
                faults.push(format!("{}-{} is missing", place(Carbon::S, p), place(Carbon::A, p)));
            }
            for q in p.uppers().into_iter().filter(|&q| self.carbon(Carbon::B, q).is_some()) {
                if !found.contains(&((Carbon::A, p), (Carbon::B, q))) {
                    faults.push(format!("{}-{} is missing", place(Carbon::A, p), place(Carbon::B, q)));
                }
            }
        }
        // With a second bond to the layer a lower atom can no longer turn: its own upper atom has
        // to be on the right side for good.
        for p in Place::all() {
            let [own, others @ ..] = p.uppers();
            let bonded = |q: &Place| found.contains(&((Carbon::A, p), (Carbon::B, *q)));
            if let Some((a, b)) = self.carbon(Carbon::A, p).zip(self.carbon(Carbon::B, p))
                && others.iter().any(bonded)
            {
                let near = |q: Place| self.direction(a, b).dot(side(p.lower(), q.upper()));
                if others.iter().any(|&q| near(q) > near(own)) {
                    faults.push(format!("{} is on the wrong side", place(Carbon::B, p)));
                }
            }
        }
        for (&(carbon, p), &wanted) in &self.hydrogens {
            let count = hydrogens.get(&(carbon, p)).copied().unwrap_or(0);
            if count != wanted {
                faults.push(format!("{} has {count} H, not {wanted}", place(carbon, p)));
            }
        }
        let mut degree = vec![0; self.identities.len()];
        for (i, j) in bonds {
            degree[i as usize] += 1;
            degree[j as usize] += 1;
        }
        for (i, atom) in self.structure.atoms.iter().enumerate() {
            let fine = match (atom.element, self.identities[i]) {
                (Element::H, _) => degree[i] == 1,
                (_, Identity::Substrate) => degree[i] == 4,
                _ => degree[i] <= 4,
            };
            if !fine {
                let name = match self.identities[i] {
                    Identity::Carbon(carbon, p) => place(carbon, p),
                    Identity::Substrate => "a carbon below the surface".into(),
                    Identity::Hydrogen => "a hydrogen".into(),
                };
                faults.push(format!("{name} has {} bonds", degree[i]));
            }
        }
        faults
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts on paper, without any forces.
    #[test]
    fn the_sequence_lays_every_pair_once_and_balances_the_hydrogen() {
        let groups = sequence();
        assert_eq!(groups.len(), PLACES);
        let mut hydrogens: BTreeMap<(Carbon, Place), i32> = Place::all().map(|p| ((Carbon::S, p), 1)).collect();
        for encounter in groups.iter().flat_map(|g| &g.encounters) {
            let Encounter { kind, carbon, place, .. } = *encounter;
            match kind {
                Kind::Lay => {
                    assert_eq!((carbon, hydrogens[&(Carbon::S, place)]), (Carbon::S, 0));
                    assert!(hydrogens.insert((Carbon::A, place), 0).is_none(), "laid twice");
                    hydrogens.insert((Carbon::B, place), 0);
                }
                Kind::Take => *hydrogens.get_mut(&(carbon, place)).unwrap() -= 1,
                Kind::Give => *hydrogens.get_mut(&(carbon, place)).unwrap() += 1,
            }
            assert!((0..=3).contains(&hydrogens[&(carbon, place)]));
        }
        assert_eq!(hydrogens.len(), 3 * PLACES);
        for ((carbon, place), count) in hydrogens {
            assert_eq!(count, i32::from(carbon == Carbon::B), "{carbon:?} {place:?}");
        }
    }

    #[test]
    fn a_stored_state_comes_back_the_same() {
        let state = State::after(&sequence()[..COLUMNS]);
        let back = State::restore(&state.snapshot());
        assert_eq!(back.snapshot(), state.snapshot());
        assert_eq!(back.hydrogens, state.hydrogens);
        assert_eq!(back.structure, state.structure);
        assert_eq!(state.faults(), Vec::<String>::new());
    }
}
