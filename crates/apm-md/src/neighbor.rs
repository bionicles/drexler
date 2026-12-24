//! Boundary conditions, cell grid and Verlet neighbour lists.

use glam::{DVec3, IVec3};

use crate::covalent::MAX_BOND_CUTOFF;

/// Boundary conditions of the simulated system.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Boundary {
    /// Isolated system in vacuum.
    #[default]
    Open,
    /// Orthorhombic periodic box with these edge lengths, Å. Every interaction range must be
    /// less than half the shortest edge.
    Periodic(DVec3),
}

impl Boundary {
    /// Shortest displacement leading `from` one point `to` another.
    #[inline]
    pub fn displacement(self, from: DVec3, to: DVec3) -> DVec3 {
        let d = to - from;
        match self {
            Self::Open => d,
            Self::Periodic(edges) => d - edges * (d / edges).round(),
        }
    }
}

/// Uniform cell grid used to enumerate pairs within a distance.
struct CellGrid {
    dims: IVec3,
    /// First atom of each cell, or `NONE`.
    head: Vec<u32>,
    /// Next atom in the same cell, or `NONE`.
    next: Vec<u32>,
    wraps: bool,
}

const NONE: u32 = u32::MAX;

impl CellGrid {
    /// Bins the atoms, or returns `None` when a periodic box is too small for a cell grid.
    fn new(positions: &[DVec3], boundary: Boundary, cutoff: f64) -> Option<Self> {
        let (origin, extent, wraps) = match boundary {
            Boundary::Periodic(edges) => (DVec3::ZERO, edges, true),
            Boundary::Open => {
                let lo = positions.iter().copied().fold(DVec3::INFINITY, DVec3::min);
                let hi = positions.iter().copied().fold(DVec3::NEG_INFINITY, DVec3::max);
                (lo, (hi - lo).max(DVec3::splat(1e-3)), false)
            }
        };
        // Bound the memory even if an atom has escaped far away.
        let limit = (4 * positions.len() + 64) as f64;
        let mut size = cutoff;
        let cells_at = |size: f64| (extent / size).floor().max(DVec3::ONE);
        while cells_at(size).element_product() > limit {
            size *= 1.5;
        }
        let dims = cells_at(size).as_ivec3();
        if wraps && dims.min_element() < 3 {
            return None;
        }
        let mut grid = Self {
            dims,
            head: vec![NONE; dims.element_product() as usize],
            next: vec![NONE; positions.len()],
            wraps,
        };
        for (i, &x) in positions.iter().enumerate() {
            let fraction = (x - origin) / extent;
            let fraction = if wraps { fraction - fraction.floor() } else { fraction };
            let cell = (fraction * dims.as_dvec3()).as_ivec3().clamp(IVec3::ZERO, dims - 1);
            let index = grid.index(cell);
            grid.next[i] = grid.head[index];
            grid.head[index] = i as u32;
        }
        Some(grid)
    }

    fn index(&self, c: IVec3) -> usize {
        ((c.z * self.dims.y + c.y) * self.dims.x + c.x) as usize
    }

    fn neighbour(&self, cell: IVec3, offset: IVec3) -> Option<usize> {
        let c = cell + offset;
        if self.wraps {
            Some(self.index(c.rem_euclid(self.dims)))
        } else {
            (c.cmpge(IVec3::ZERO).all() && c.cmplt(self.dims).all()).then(|| self.index(c))
        }
    }

    fn members(&self, cell: usize) -> impl Iterator<Item = u32> + '_ {
        let link = |i: u32| (i != NONE).then_some(i);
        std::iter::successors(link(self.head[cell]), move |&i| link(self.next[i as usize]))
    }
}

/// Calls `visit(i, j)` once for every unordered pair closer than `cutoff`.
pub fn for_each_pair(positions: &[DVec3], boundary: Boundary, cutoff: f64, mut visit: impl FnMut(usize, usize)) {
    if positions.is_empty() {
        return;
    }
    let mut test = |i: usize, j: usize| {
        let d = boundary.displacement(positions[i], positions[j]);
        if d.length_squared() < cutoff * cutoff {
            visit(i, j);
        }
    };
    let Some(grid) = CellGrid::new(positions, boundary, cutoff) else {
        for i in 0..positions.len() {
            (i + 1..positions.len()).for_each(|j| test(i, j));
        }
        return;
    };
    // Half of the 26 neighbours, so that each pair of cells is visited once.
    let half_shell: Vec<IVec3> = (0..27)
        .map(|n| IVec3::new(n % 3 - 1, n / 3 % 3 - 1, n / 9 - 1))
        .filter(|o| (o.z, o.y, o.x) > (0, 0, 0))
        .collect();
    for z in 0..grid.dims.z {
        for y in 0..grid.dims.y {
            for x in 0..grid.dims.x {
                let cell = IVec3::new(x, y, z);
                let home = grid.index(cell);
                for i in grid.members(home) {
                    let mut rest = grid.next[i as usize];
                    while rest != NONE {
                        test(i as usize, rest as usize);
                        rest = grid.next[rest as usize];
                    }
                }
                for other in half_shell.iter().filter_map(|&o| grid.neighbour(cell, o)) {
                    for i in grid.members(home) {
                        for j in grid.members(other) {
                            test(i as usize, j as usize);
                        }
                    }
                }
            }
        }
    }
}

/// Lists of atom indices in compressed-row layout, ascending within each row.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    first: Vec<u32>,
    items: Vec<u32>,
}

impl Rows {
    fn from_pairs(rows: usize, pairs: &[(u32, u32)]) -> Self {
        let mut first = vec![0u32; rows + 1];
        for &(i, _) in pairs {
            first[i as usize + 1] += 1;
        }
        for i in 0..rows {
            first[i + 1] += first[i];
        }
        let mut cursor = first.clone();
        let mut items = vec![0; pairs.len()];
        for &(i, j) in pairs {
            let slot = &mut cursor[i as usize];
            items[*slot as usize] = j;
            *slot += 1;
        }
        for i in 0..rows {
            items[first[i] as usize..first[i + 1] as usize].sort_unstable();
        }
        Self { first, items }
    }

    /// Items of row `i`.
    #[inline]
    pub fn row(&self, i: usize) -> &[u32] {
        self.items.get(self.first[i] as usize..self.first[i + 1] as usize).unwrap_or_default()
    }
}

/// Verlet lists, rebuilt only once an atom has moved half the skin distance.
#[derive(Clone, Debug)]
pub struct NeighborLists {
    skin: f64,
    /// Longest distance at which two atoms can be bonded, Å.
    bond_range: f64,
    built_at: Vec<DVec3>,
    covalent: Rows,
    nonbonded: Rows,
}

impl NeighborLists {
    /// Empty lists with the given skin, Å; the first [`NeighborLists::refresh`] fills them.
    pub fn new(skin: f64) -> Self {
        Self {
            skin,
            bond_range: MAX_BOND_CUTOFF,
            built_at: Vec::new(),
            covalent: Rows::default(),
            nonbonded: Rows::default(),
        }
    }

    /// Rebuilds the lists if they may have gone stale. Non-bonded pairs are
    /// listed only if `nonbonded_range` is given, and only those for which `keep(i, j)` holds.
    pub fn refresh(
        &mut self,
        positions: &[DVec3],
        boundary: Boundary,
        nonbonded_range: Option<f64>,
        keep: impl Fn(usize, usize) -> bool,
    ) {
        let limit = (0.5 * self.skin).powi(2);
        let fresh = self.built_at.len() == positions.len()
            && positions.iter().zip(&self.built_at).all(|(x, y)| x.distance_squared(*y) < limit);
        if fresh {
            return;
        }
        let n = positions.len();
        let mut pairs = Vec::new();
        for_each_pair(positions, boundary, self.bond_range + self.skin, |i, j| {
            pairs.push((i as u32, j as u32));
            pairs.push((j as u32, i as u32));
        });
        self.covalent = Rows::from_pairs(n, &pairs);
        pairs.clear();
        if let Some(range) = nonbonded_range {
            for_each_pair(positions, boundary, range + self.skin, |i, j| {
                if keep(i, j) {
                    pairs.push((i.min(j) as u32, i.max(j) as u32));
                }
            });
        }
        self.nonbonded = Rows::from_pairs(n, &pairs);
        self.built_at.clear();
        self.built_at.extend_from_slice(positions);
    }

    /// Lists pairs up to `range` Å apart as possibly bonded. Only surrogate bonds need more than
    /// [`MAX_BOND_CUTOFF`].
    pub fn set_bond_range(&mut self, range: f64) {
        self.bond_range = range;
        self.invalidate();
    }

    /// Forces a rebuild at the next [`NeighborLists::refresh`].
    pub fn invalidate(&mut self) {
        self.built_at.clear();
    }

    /// Every atom that might be bonded to `i` (each pair appears in both rows).
    pub fn covalent(&self, i: usize) -> &[u32] {
        self.covalent.row(i)
    }

    /// Atoms `j > i` that might be within non-bonded range of `i`.
    pub fn nonbonded(&self, i: usize) -> &[u32] {
        self.nonbonded.row(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn cell_grid_finds_the_same_pairs_as_brute_force() {
        let mut rng = Rng::new(3);
        let edges = DVec3::new(11.0, 13.0, 17.0);
        let points: Vec<DVec3> =
            (0..300).map(|_| edges * DVec3::new(rng.uniform(), rng.uniform(), rng.uniform())).collect();
        for boundary in [Boundary::Open, Boundary::Periodic(edges)] {
            for cutoff in [2.0, 3.3, 5.0] {
                let mut found = Vec::new();
                for_each_pair(&points, boundary, cutoff, |i, j| {
                    found.push((i.min(j), i.max(j)));
                });
                found.sort_unstable();
                let mut expected = Vec::new();
                for i in 0..points.len() {
                    for j in i + 1..points.len() {
                        if boundary.displacement(points[i], points[j]).length() < cutoff {
                            expected.push((i, j));
                        }
                    }
                }
                assert_eq!(found, expected, "{boundary:?} {cutoff}");
            }
        }
    }
}
