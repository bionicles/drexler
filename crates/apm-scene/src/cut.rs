//! Blocks that the surface of a product runs through.
//!
//! Seen from close enough, any smooth surface is flat, and so is the border between two materials. So a block that is
//! not the same throughout is described as flat layers stacked along one direction. Each of its 27 cells is then
//! either full, or empty, or again a stack of layers along the same direction: that is how every stage knows the
//! exact shape of what it has to make.

use apm_geom::Paint;
use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Beyond the corners of any block.
const BEYOND: f32 = 3.0;

/// What a block consists of, where it reaches from −1 to 1 along each axis.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "Packed", into = "Packed")]
pub struct Layers {
    /// Across the layers, of length 1.
    pub across: Vec3,
    /// Where one layer ends and the next begins, along `across`.
    pub borders: [f32; 2],
    /// What each layer is made of, if anything.
    pub paints: [Option<Paint>; 3],
}

/// What there is in part of a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fill {
    /// Nothing.
    Empty,
    /// One material.
    Full(Paint),
    /// Several, or a surface.
    Cut(Layers),
}

/// How [`Layers`] are written to a file.
type Packed = ([i16; 3], [i16; 2], [u8; 3]);
const STEPS: f32 = 10_000.0;
const NOTHING: u8 = u8::MAX;

impl From<Layers> for Packed {
    fn from(Layers { across, borders, paints }: Layers) -> Self {
        let pack = |x: f32| (x * STEPS).round() as i16;
        (across.to_array().map(pack), borders.map(pack), paints.map(|paint| paint.map_or(NOTHING, |p| p as u8)))
    }
}

impl From<Packed> for Layers {
    fn from((across, borders, paints): Packed) -> Self {
        let unpack = |x: i16| f32::from(x) / STEPS;
        Self {
            across: Vec3::from(across.map(unpack)).normalize_or(Vec3::Y),
            borders: borders.map(unpack),
            paints: paints.map(|paint| Paint::ALL.get(usize::from(paint)).copied()),
        }
    }
}

impl Layers {
    /// Each layer that is made of something: of what, from where, and to where.
    pub fn solid(self) -> impl Iterator<Item = (Paint, [f32; 2])> {
        let [a, b] = self.borders;
        let extents = [[-BEYOND, a], [a, b], [b, BEYOND]];
        self.paints.into_iter().zip(extents).filter_map(|(paint, extent)| Some((paint?, extent)))
    }

    /// What there is at `p`.
    pub fn at(&self, p: Vec3) -> Option<Paint> {
        let along = self.across.dot(p);
        self.paints[self.borders.iter().filter(|border| along >= **border).count()]
    }

    /// What there is in the cell at `[i, j, k]`, each 0–2.
    pub fn cell(&self, at: [usize; 3]) -> Fill {
        let center = middle(at);
        // Seen from the cell, borders are nearer by its distance from the middle, and three times as far.
        let borders = self.borders.map(|border| 3.0 * (border - self.across.dot(center)));
        Self { borders: borders.map(|border| border.clamp(-BEYOND, BEYOND)), ..*self }.simplified()
    }

    /// The first and the last slice of cells along each axis that hold anything.
    pub fn span(&self) -> [[u8; 2]; 3] {
        let reach = self.across.abs();
        [0, 1, 2].map(|axis| {
            // How far a slice reaches along `across`, to either side of its middle.
            let half = reach.element_sum() - reach[axis] * (2.0 / 3.0);
            let holds = |slice: u8| {
                let middle = self.across[axis] * (f32::from(slice) - 1.0) * (2.0 / 3.0);
                self.solid().any(|(_, [from, to])| from < to && from < middle + half && to > middle - half)
            };
            [(0..3).find(|slice| holds(*slice)).unwrap_or(0), (0..3).rfind(|slice| holds(*slice)).unwrap_or(2)]
        })
    }

    /// The same with other paints.
    pub fn repainted(self, change: impl Fn(Paint) -> Paint) -> Self {
        Self { paints: self.paints.map(|paint| paint.map(&change)), ..self }
    }

    /// The least that describes this.
    fn simplified(self) -> Fill {
        let corner = self.across.abs().element_sum();
        let [a, b] = self.borders;
        let seen = [a > -corner, b > a && a < corner && b > -corner, b < corner];
        let mut paints = self.paints.into_iter().zip(seen).filter(|(_, seen)| *seen).map(|(paint, _)| paint);
        let first = paints.next().expect("the borders are in order");
        match (paints.all(|paint| paint == first), first) {
            (false, _) => Fill::Cut(self),
            (true, None) => Fill::Empty,
            (true, Some(paint)) => Fill::Full(paint),
        }
    }

    /// The best place to hold it from above, as near as possible to `target` along x and z.
    pub fn grip(self, target: Vec3) -> Vec3 {
        const N: usize = 9;
        let top = |x: f32, z: f32| {
            let start = self.across.dot(Vec3::new(x, 0.0, z));
            let tops = self.solid().filter_map(|(_, extent)| {
                if self.across.y.abs() < 1e-4 {
                    return (extent[0] <= start && start <= extent[1]).then_some(1.0);
                }
                let [y0, y1] = extent.map(|border| (border - start) / self.across.y);
                let (low, high) = (y0.min(y1).max(-1.0), y0.max(y1).min(1.0));
                (low < high).then_some(high)
            });
            tops.reduce(f32::max)
        };
        let place = |i: usize| (2 * i + 1) as f32 / N as f32 - 1.0;
        (0..N * N)
            .filter_map(|i| {
                let (x, z) = (place(i % N), place(i / N));
                Some(Vec3::new(x, top(x, z)?, z))
            })
            .max_by(|a, b| {
                let score = |p: &Vec3| p.y - 0.9 * ((*p - target) * Vec3::new(1.0, 0.0, 1.0)).length();
                score(a).total_cmp(&score(b))
            })
            .unwrap_or(Vec3::Y)
    }

    /// Finds the layers that best describe a block of which `sample` tells what is where, and which share of it
    /// they get wrong.
    pub fn fit(sample: impl Fn(Vec3) -> Option<Paint>) -> (Fill, f32) {
        let samples: Vec<(Vec3, Option<Paint>)> = grid(9).map(|p| (p, sample(p))).collect();
        let mut kinds: Vec<(usize, Option<Paint>)> = Vec::new();
        for (_, paint) in &samples {
            match kinds.iter_mut().find(|(_, kind)| kind == paint) {
                Some((count, _)) => *count += 1,
                None => kinds.push((1, *paint)),
            }
        }
        kinds.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
        kinds.truncate(3);
        let kinds: Vec<_> = kinds.into_iter().map(|(_, paint)| paint).collect();
        let try_out = |across: Vec3| stack(&samples, &kinds, across);

        let starts = (0..27).map(|cell| middle([cell % 3, cell / 3 % 3, cell / 9])).filter(|p| {
            // Opposite directions describe the same layers.
            [p.x, p.y, p.z].into_iter().find(|x| *x != 0.0).is_some_and(|x| x > 0.0)
        });
        let mut best =
            starts.map(|start| try_out(start.normalize())).max_by_key(|(right, _)| *right).expect("some");
        for step in [0.3, 0.2, 0.1, 0.05, 0.025, 0.012] {
            for _ in 0..3 {
                let (u, v) = best.1.across.any_orthonormal_pair();
                let turned = [u, -u, v, -v].map(|side| try_out((best.1.across + side * step).normalize()));
                let better = turned.into_iter().max_by_key(|(right, _)| *right).expect("four");
                if better.0 <= best.0 {
                    break;
                }
                best = better;
            }
        }
        (best.1.simplified(), 1.0 - best.0 as f32 / samples.len() as f32)
    }
}

/// The best layers along `across`, and how many samples they get right.
fn stack(samples: &[(Vec3, Option<Paint>)], kinds: &[Option<Paint>], across: Vec3) -> (usize, Layers) {
    let mut order: Vec<(f32, usize)> = samples
        .iter()
        .map(|(p, paint)| (across.dot(*p), kinds.iter().position(|kind| kind == paint).unwrap_or(kinds.len())))
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    // How many of each kind there are before each sample.
    let mut before = vec![[0i32; 4]];
    for (_, kind) in &order {
        let mut count = before[before.len() - 1];
        count[*kind] += 1;
        before.push(count);
    }
    let all = before[order.len()];
    let border = |n: usize| match n {
        0 => -BEYOND,
        n if n == order.len() => BEYOND,
        n => 0.5 * (order[n - 1].0 + order[n].0),
    };
    let mut best = (0, [0, 0], [0; 3]);
    let count = kinds.len();
    for [a, b, c] in (0..count.pow(3)).map(|n| [n % count, n / count % count, n / count / count]) {
        if count > 1 && (a == b || b == c) {
            continue;
        }
        // Samples right with `a` up to the first border, `b` up to the second, and `c` beyond.
        let mut first = (0, 0);
        for (n, counts) in before.iter().enumerate() {
            let gain = counts[a] - counts[b];
            if gain > first.0 {
                first = (gain, n);
            }
            let right = first.0 + counts[b] + all[c] - counts[c];
            if right > best.0 {
                best = (right, [first.1, n], [a, b, c]);
            }
        }
    }
    let (right, borders, paints) = best;
    (right as usize, Layers { across, borders: borders.map(border), paints: paints.map(|kind| kinds[kind]) })
}

/// The middle of a cell.
fn middle(at: [usize; 3]) -> Vec3 {
    (Vec3::from(at.map(|index| index as f32)) - 1.0) * (2.0 / 3.0)
}

/// The middles of `n`³ cells.
fn grid(n: usize) -> impl Iterator<Item = Vec3> {
    let place = move |i: usize| (2 * i + 1) as f32 / n as f32 - 1.0;
    (0..n.pow(3)).map(move |i| Vec3::new(place(i % n), place(i / n % n), place(i / n / n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SKIN: Option<Paint> = Some(Paint::Skin);
    const FRAME: Option<Paint> = Some(Paint::Frame);

    fn slope() -> Layers {
        Layers { across: Vec3::new(0.3, 0.9, -0.2).normalize(), borders: [0.1, 0.35], paints: [FRAME, SKIN, None] }
    }

    #[test]
    fn finds_the_layers_there_are() {
        let (fill, wrong) = Layers::fit(|p| slope().at(p));
        assert!(wrong < 0.02, "{wrong} wrong");
        let Fill::Cut(found) = fill else { panic!("{fill:?}") };
        let wrong = grid(20).filter(|p| found.at(*p) != slope().at(*p)).count();
        assert!(wrong < 8000 / 25, "{wrong} of 8000 wrong: {found:?}");
    }

    #[test]
    fn knows_when_a_block_is_all_the_same() {
        assert_eq!(Layers::fit(|_| SKIN).0, Fill::Full(Paint::Skin));
        assert_eq!(Layers::fit(|_| None).0, Fill::Empty);
    }

    #[test]
    fn cells_put_together_are_the_block() {
        for cell in (0..27).map(|cell| [cell % 3, cell / 3 % 3, cell / 9]) {
            for p in grid(5) {
                let whole = slope().at(middle(cell) + p / 3.0);
                let part = match slope().cell(cell) {
                    Fill::Empty => None,
                    Fill::Full(paint) => Some(paint),
                    Fill::Cut(layers) => layers.at(p),
                };
                assert_eq!(whole, part, "{cell:?} {p}");
            }
        }
    }

    #[test]
    fn spans_from_the_first_to_the_last_cell_with_anything_in_it() {
        for (axis, span) in slope().span().into_iter().enumerate() {
            let cells = (0..27).map(|cell| [cell % 3, cell / 3 % 3, cell / 9]);
            let slices = || cells.clone().filter(|at| slope().cell(*at) != Fill::Empty).map(|at| at[axis] as u8);
            assert_eq!(span, [slices().min().unwrap(), slices().max().unwrap()], "along axis {axis}");
        }
    }

    #[test]
    fn a_grip_is_on_the_surface() {
        let grip = slope().grip(Vec3::ZERO);
        assert!(
            slope().at(grip - Vec3::Y * 0.01).is_some() && slope().at(grip + Vec3::Y * 0.01).is_none(),
            "{grip}"
        );
    }

    #[test]
    fn files_keep_layers() {
        let back = Layers::from(Packed::from(slope()));
        assert!(back.across.distance(slope().across) < 1e-3 && back.paints == slope().paints);
    }
}
