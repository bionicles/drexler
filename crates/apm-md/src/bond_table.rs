//! Per-step table of partially or fully formed bonds.

use std::ops::Range;

use glam::DVec3;

use crate::covalent::{BondRange, MAX_BOND_CUTOFF, SurrogateBond, blocks, shade};
use crate::element::Element;
use crate::neighbor::{Boundary, NeighborLists};

/// One directed bond `i → to`.
#[derive(Clone, Copy, Debug)]
pub struct Bond {
    /// Index of the neighbour.
    pub to: usize,
    /// Element of the neighbour.
    pub element: Element,
    /// Length, Å.
    pub r: f64,
    /// Unit vector from the owner towards the neighbour.
    pub dir: DVec3,
    /// Weight in `(0, 1]`: 1 for a whole bond.
    pub w: f64,
    /// `∂w/∂r`.
    pub dw: f64,
    /// Factor on the covalent energy; 1 except for a [`SurrogateBond`].
    pub strength: f64,
    /// Length at which the pair terms are evaluated, Å; `r` except for a [`SurrogateBond`].
    pub span: f64,
    /// `∂span/∂r`.
    pub d_span: f64,
    /// Index of the same bond seen from the other end.
    pub reverse: usize,
}

/// Dependence of a bond's weight on a third atom that partly screens it.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    /// Index of the bond, seen from its lower-numbered end.
    pub bond: usize,
    /// The screening atom.
    pub atom: usize,
    /// Gradients of the weight with respect to the displacements of the screening atom from the
    /// owner and from the far end of the bond.
    pub gradients: [DVec3; 2],
}

/// A possible neighbour of the atom under consideration.
#[derive(Clone, Copy, Debug)]
struct Candidate {
    atom: usize,
    displacement: DVec3,
    r2: f64,
}

/// Bonds of smaller weight are left out.
const NEGLIGIBLE: f64 = 1e-12;

/// Logarithm of a shade that makes any bond negligible.
const NEGLIGIBLE_LOG: f64 = -28.0;

/// All directed bonds in compressed-row layout, with weighted coordination numbers.
#[derive(Clone, Debug)]
pub struct BondTable {
    elements: Vec<Element>,
    bond_range: BondRange,
    surrogates: Vec<SurrogateBond>,
    /// Longest distance at which any two of the atoms can be bonded, Å.
    longest: f64,
    first: Vec<usize>,
    bonds: Vec<Bond>,
    screens: Vec<Screen>,
    /// `[N_C, N_H]` of each atom, counting partial bonds by weight.
    coordination: Vec<[f64; 2]>,
    candidates: Vec<Candidate>,
}

impl BondTable {
    /// Creates a table without bonds for the given atoms.
    pub fn new(elements: Vec<Element>, bond_range: BondRange) -> Self {
        Self {
            first: vec![0; elements.len() + 1],
            coordination: vec![[0.0; 2]; elements.len()],
            bonds: Vec::new(),
            screens: Vec::new(),
            candidates: Vec::new(),
            surrogates: Vec::new(),
            longest: MAX_BOND_CUTOFF,
            elements,
            bond_range,
        }
    }

    /// Recomputes the table for the current positions, reusing its allocations.
    pub fn update(&mut self, positions: &[DVec3], boundary: Boundary, lists: &NeighborLists) {
        self.first.clear();
        self.bonds.clear();
        self.screens.clear();
        self.coordination.clear();
        self.first.push(0);
        for (i, &x) in positions.iter().enumerate() {
            self.find_candidates(x, positions, boundary, lists.covalent(i));
            for &atom in lists.covalent(i) {
                let to = atom as usize;
                if to < i {
                    self.mirror(i, to);
                } else {
                    let displacement = boundary.displacement(x, positions[to]);
                    self.connect(i, to, displacement);
                }
            }
            let mut n = [0.0; 2];
            for bond in &self.bonds[self.first[i]..] {
                n[bond.element.index()] += bond.w;
            }
            self.first.push(self.bonds.len());
            self.coordination.push(n);
        }
    }

    /// Lists the atoms around `x` that may screen its bonds, nearest shell first because that is
    /// where a blocking atom is most likely found.
    fn find_candidates(&mut self, x: DVec3, positions: &[DVec3], boundary: Boundary, neighbours: &[u32]) {
        const FIRST_SHELL: f64 = 1.95;
        self.candidates.clear();
        if self.bond_range == BondRange::Published {
            return;
        }
        let mut near = 0;
        for &atom in neighbours {
            let displacement = boundary.displacement(x, positions[atom as usize]);
            let r2 = displacement.length_squared();
            if r2 < self.longest * self.longest {
                self.candidates.push(Candidate { atom: atom as usize, displacement, r2 });
                if r2 < FIRST_SHELL * FIRST_SHELL {
                    let last = self.candidates.len() - 1;
                    self.candidates.swap(near, last);
                    near += 1;
                }
            }
        }
    }

    /// Copies the bond that atom `to < i` already has with atom `i`, if there is one.
    fn mirror(&mut self, i: usize, to: usize) {
        let Some(reverse) = self.range(to).find(|&b| self.bonds[b].to == i) else {
            return;
        };
        let bond = self.bonds[reverse];
        self.bonds[reverse].reverse = self.bonds.len();
        self.bonds.push(Bond { to, element: self.elements[to], dir: -bond.dir, reverse, ..bond });
    }

    /// Adds the bond from `i` to `to > i` if the two are close enough and not screened.
    fn connect(&mut self, i: usize, to: usize, displacement: DVec3) {
        let (owner, element) = (self.elements[i], self.elements[to]);
        let r2 = displacement.length_squared();
        let surrogate = self.surrogates.iter().find(|s| s.joins(i, to)).copied();
        let longest = self.bond_range.longest(owner, element);
        let longest = surrogate.map_or(longest, |s| s.length_at(longest));
        if r2 >= longest.powi(2) {
            return;
        }
        let r = r2.sqrt();
        let (strength, span, d_span) =
            surrogate.map_or((1.0, r, 1.0), |s| (s.strength, s.span(r), 1.0 / s.stretch));
        let first_screen = self.screens.len();
        let shade = match self.bond_range.can_be_screened(owner, element, span) {
            true => self.screen(to, displacement, r2),
            false => Some((1.0, 0.0)),
        };
        if shade.is_none() {
            self.screens.truncate(first_screen);
            if self.bond_range.needs_line_of_sight(owner, element, span) {
                return;
            }
        }
        let (shade, d_shade) = shade.unwrap_or((0.0, 0.0));
        let reach = self.bond_range.reach(owner, element, span);
        let screenable = reach.screenable.0 * shade;
        let w = reach.free.0 + screenable;
        if w <= NEGLIGIBLE {
            self.screens.truncate(first_screen);
            return;
        }
        for screen in &mut self.screens[first_screen..] {
            screen.gradients = screen.gradients.map(|g| g * screenable);
        }
        let dw = (reach.free.1 + reach.screenable.1 * shade) * d_span + screenable * d_shade;
        let dir = displacement / r;
        self.bonds.push(Bond { to, element, r, dir, w, dw, strength, span, d_span, reverse: usize::MAX });
    }

    /// Multiplies the shades of all candidates on the bond about to be added. Returns the product
    /// and the slope of its logarithm with respect to the bond length, or `None` if the bond is
    /// blocked. Appends a [`Screen`] with gradients of the logarithm for every partial shade.
    fn screen(&mut self, to: usize, displacement: DVec3, r2: f64) -> Option<(f64, f64)> {
        let r = r2.sqrt();
        let (mut log, mut d_log) = (0.0, 0.0);
        for candidate in &self.candidates {
            if candidate.atom == to || candidate.r2 >= r2 {
                continue;
            }
            let from_far_end = candidate.displacement - displacement;
            let far2 = from_far_end.length_squared();
            if far2 >= r2 {
                continue;
            }
            if blocks(r2, candidate.r2, far2) {
                return None;
            }
            let (near, far) = (candidate.r2.sqrt(), far2.sqrt());
            let Some(shade) = shade(r, near, far) else {
                continue;
            };
            log += shade.log;
            d_log += shade.slopes[0];
            if log < NEGLIGIBLE_LOG {
                return None;
            }
            self.screens.push(Screen {
                bond: self.bonds.len(),
                atom: candidate.atom,
                gradients: [
                    candidate.displacement * (shade.slopes[1] / near),
                    from_far_end * (shade.slopes[2] / far),
                ],
            });
        }
        Some((log.exp(), d_log))
    }

    /// Replaces the set of surrogate bonds.
    pub fn set_surrogates(&mut self, surrogates: Vec<SurrogateBond>) {
        let lengths = surrogates.iter().map(|s| s.length_at(MAX_BOND_CUTOFF));
        self.longest = lengths.fold(MAX_BOND_CUTOFF, f64::max);
        self.surrogates = surrogates;
    }

    /// Longest distance at which any two of the atoms can be bonded, Å.
    pub fn longest(&self) -> f64 {
        self.longest
    }

    /// Elements of the atoms, in index order.
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    /// Element of atom `i`.
    pub fn element(&self, i: usize) -> Element {
        self.elements[i]
    }

    /// Indices into the bond array of the bonds that start at atom `i`.
    pub fn range(&self, i: usize) -> Range<usize> {
        self.first[i]..self.first[i + 1]
    }

    /// Bonds that start at atom `i`.
    pub fn of(&self, i: usize) -> &[Bond] {
        &self.bonds[self.range(i)]
    }

    /// Pairs of atoms that are at least half bonded, sorted, each with the smaller index first.
    ///
    /// This is not a plain distance criterion: with [`BondRange::Screened`] a C–C bond being
    /// pulled apart counts until 2.7 Å, although unbonded second neighbours in diamond are only
    /// 2.5 Å apart.
    pub fn formed(&self) -> Vec<(u32, u32)> {
        let mut bonds = Vec::with_capacity(self.bonds.len() / 2);
        for i in 0..self.elements.len() {
            let formed = self.of(i).iter().filter(|b| i < b.to && b.w > 0.5);
            bonds.extend(formed.map(|b| (i as u32, b.to as u32)));
        }
        bonds.sort_unstable();
        bonds
    }

    /// Bond by index.
    pub fn bond(&self, index: usize) -> &Bond {
        &self.bonds[index]
    }

    /// Bonds whose weight depends on third atoms.
    pub fn screens(&self) -> &[Screen] {
        &self.screens
    }

    /// Number of directed bonds.
    pub fn len(&self) -> usize {
        self.bonds.len()
    }

    /// Whether there are no bonds at all.
    pub fn is_empty(&self) -> bool {
        self.bonds.is_empty()
    }

    /// Weighted coordination `[N_C, N_H]` of atom `i`.
    pub fn coordination(&self, i: usize) -> [f64; 2] {
        self.coordination[i]
    }

    /// Weighted total coordination of atom `i`.
    pub fn total_coordination(&self, i: usize) -> f64 {
        let [c, h] = self.coordination[i];
        c + h
    }
}
