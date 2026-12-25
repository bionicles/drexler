//! The blocks on the belt, and the belt.

use std::f32::consts::PI;

use apm_geom::mill::{ROW, ROWS};
use glam::Vec2;

use super::*;
use crate::ease::{linstep, smoother};

/// Half the size of a block along the belt and across it: whole tiles.
pub(super) const HALF: Vec2 = Vec2::new(0.5 * TILES as f32 * PITCH, 0.5 * ROWS as f32 * ROW);
/// A block that has no hydrogen on top is drawn lower by so much, so that its carbon atoms touch the outside (`LOWER` in
/// `grain.wgsl`).
const BARE: f32 = 0.044;
/// Tiles along a block. The place of one more is the gap behind it.
const TILES: usize = TIPS_PER_BLOCK - 1;
/// From so many pixels a nanometre on, one can see the atoms of a layer that is not finished.
const TILES_FROM: f32 = 5.0;

/// A plate of the belt: half its size. They are about twice the pitch apart.
const PLATE: Vec3 = Vec3::new(1.85, 0.25, 1.6);
/// From so many pixels a nanometre on, one can tell them apart.
const PLATES_FROM: f32 = 3.2;
/// How far behind the blocks the belt runs back.
const BACK: f32 = 11.0;
/// Behind the last drum, blocks come down to the table while their middles go from here to here.
const LEVEL: [f32; 2] = [LAST + HALF.x + 2.0, END - HALF.x - 2.0];
/// Between two sections, the belt sinks from here to here, measured from the first drum of the later one.
const SINKING: [f32; 2] = [GAP - STATION, -GAP];

/// A block on its way along the belt.
pub(in super::super) struct OnBelt {
    /// Where its middle is, along the belt.
    pub(super) x: f32,
    pub(super) paint: Paint,
    number: u32,
    /// How far each of its tiles has come, from the rear to the front.
    tiles: [Progress; TILES],
}

/// How far a tile has come: sections that it has passed, and steps in the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Progress {
    sections: usize,
    steps: usize,
}

impl Progress {
    /// That of a tile whose corner is at `x`, on its way to so many layers.
    fn new(layer: &Layer, wanted: usize, x: f32) -> Self {
        let section = ((FIRST - PITCH - x) / SECTION).ceil().max(0.0) as usize;
        let Some(sections) = (wanted + CROWN).checked_sub(1 + section) else { return Self::default() };
        let x = x + SECTION * section as f32 + shift_in(section).x;
        let todo = &layer.pass(section).steps;
        // Drums that the whole tile has passed. It may be under the next one.
        let passed = ((x - FIRST) / GAP + 1.0).floor().max(0.0) as usize;
        let steps = match todo.get(passed) {
            Some(next) if x + next.at.x >= drum(passed) => passed + 1,
            _ => passed,
        };
        if steps < todo.len() { Self { sections, steps } } else { Self { sections: sections + 1, steps: 0 } }
    }
    /// Finished layers, of those that are wanted.
    fn layers(self, wanted: usize) -> usize {
        self.sections.min(wanted)
    }
    /// Whether the top has no hydrogen yet, or not all of it.
    fn is_bare(self, wanted: usize) -> bool {
        self.sections < wanted + CROWN
    }
}

/// Height of the belt at `x`, and its slope there, if blocks are to have so many layers.
fn belt(wanted: usize, x: f32) -> (f32, f32) {
    let height = |x: f32| {
        // From the height where the last section leaves it down to the table.
        let spare = (LAYERS as f32 - wanted as f32) * LAYER * (1.0 - smoother(linstep(LEVEL[0], LEVEL[1], x)));
        // It does not sink where hydrogen is given: no layer has been added there.
        let behind = ((FIRST + SINKING[1] - x) / SECTION - (CROWN - 1) as f32).max(0.0);
        let into = behind.fract() * SECTION / (SINKING[1] - SINKING[0]);
        FLOOR + spare + LAYER * (behind.floor() + into.min(1.0))
    };
    (height(x), height(x + 0.5) - height(x - 0.5))
}

/// Where a tile of a block begins, from the middle of the block.
fn corner(tile: usize) -> f32 {
    tile as f32 * PITCH - HALF.x
}

impl<'w> Painter<'w> {
    /// The blocks on the belt, with all layers that are finished, and on the table.
    pub(super) fn finished(&mut self, mill: &Mill, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let [low, high] = self.in_sight(mill.row);
        let width = self.eye.pixels(mill.row.bay.at, mill.row.bay.scale);
        let (slab, layer) = (self.kits.mill.slab, &self.kits.layer);
        let latest = made.floor() as i64;
        self.on_belt.clear();
        self.recorded.clear();
        for block in latest.. {
            let x = mill.along(block);
            if x < low.max(mill.hidden()) - HALF.x {
                break;
            }
            if x - HALF.x > high || (made - block as f64) > 1.0 {
                continue;
            }
            let Work::Cube { half, paint, .. } = work(block) else { continue };
            let tiles = std::array::from_fn(|tile| Progress::new(layer, mill.layers, x + corner(tile)));
            let (height, slope) = belt(mill.layers, x);
            let pose = turned(slope.atan(), Vec3::new(x, height, 0.0));
            let number = 100 + 4 * block.rem_euclid(1024) as u32;
            let on_belt = OnBelt { x, paint, number, tiles };
            let missing = LAYERS - mill.layers.min(LAYERS);
            for (tiles, layers, is_bare) in on_belt.stretches(mill.layers) {
                // On its way to the table, a block gets exactly the size of its place: the rest of a layer more or less.
                let done = if layers == mill.layers { ramp(LEVEL[0], LEVEL[1], x) } else { 0.0 };
                let thick = (layers as f32 * LAYER + RIM) * (1.0 - done) + tall(half) * done;
                if layers == 0 {
                    continue;
                }
                let (from, to) = (corner(tiles.start), corner(tiles.end));
                let thick = if is_bare { thick - BARE } else { thick };
                let solid = span(Vec3::new(from, 0.0, -HALF.y), Vec3::new(to, thick, HALF.y));
                let look = |solid: Instance| solid.paint(paint).surface(layers + missing, is_bare);
                self.solid_like(mill, slab, number, pose * solid, look);
            }
            if self.heat > 0.0 {
                self.warmth(mill, &on_belt);
            }
            self.on_belt.push(on_belt);
            // On the table, a pusher takes over from the belt. It lets go before it gets to the ledge.
            let rear = x - HALF.x;
            let up = ramp(END, END + 1.2, rear) * (1.0 - ramp(0.78, 0.86, (made - block as f64) as f32));
            let near = mill.row.near;
            let bay = Place { number: mill.row.bay.number.wrapping_add(31), ..mill.row.bay };
            self.pusher(&bay, block.rem_euclid(4) as u32, Vec2::X * (rear / BAY), up, width, |part| {
                part.haze(near)
            });
        }
    }

    /// What there is of layers that are not finished, atom by atom.
    pub(super) fn tiles(&mut self, mill: &Mill) {
        let layer = &self.kits.layer;
        let blocks = std::mem::take(&mut self.on_belt);
        let missing = LAYERS - mill.layers.min(LAYERS);
        for block in &blocks {
            let started = block.tiles.iter().enumerate().filter_map(|(tile, progress)| {
                let section = (mill.layers + CROWN).checked_sub(1 + progress.sections)?;
                let atoms = layer.pass(section).after(progress.steps)?;
                Some((block.x + corner(tile), shift(progress.layers(mill.layers) + missing), atoms))
            });
            for (x, shift, atoms) in started {
                if self.sharpness(mill, Vec3::new(x, SURFACE, HALF.y)) < TILES_FROM {
                    continue;
                }
                let places = (0..ROWS).map(|row| Vec2::new(x, row as f32 * ROW - HALF.y));
                // Where recorded atoms are at work, they take the place of some of these.
                let recorded = |place: Vec2| {
                    let is_there = |(at, _): &&(Vec2, AtomsId)| {
                        let within = (*at - place - shift) / Vec2::new(PITCH, ROW);
                        within.min_element() >= 0.0 && within.max_element() < 1.0
                    };
                    self.recorded.iter().find(is_there).map(|(_, rest)| *rest)
                };
                let pose = |place: Vec2| {
                    let corner = place + shift;
                    (block.number, Affine3A::from_translation(Vec3::new(corner.x, SURFACE, corner.y)))
                };
                let (rest, whole): (Vec<_>, Vec<_>) =
                    places.map(|place| (recorded(place), pose(place))).partition(|(rest, _)| rest.is_some());
                let whole: Vec<_> = whole.into_iter().map(|(_, pose)| pose).collect();
                let rest = rest.into_iter().map(|(rest, pose)| (rest.unwrap_or(atoms), vec![pose]));
                for (atoms, poses) in std::iter::once((atoms, whole)).chain(rest) {
                    self.group_like(mill, atoms, poses, SOLID, |atoms| atoms.paint(block.paint));
                }
            }
        }
        self.on_belt = blocks;
    }

    /// The heat of the bonds that were just made: at its strongest under a drum that lays carbon, and spreading from there.
    fn warmth(&mut self, mill: &Mill, block: &OnBelt) {
        const STRIPE: f32 = 1.3;
        let section = ((LAST - block.x - HALF.x) / SECTION).floor().max(0.0) as usize;
        let steps = &self.kits.layer.pass(section).steps;
        let first = FIRST - SECTION * section as f32;
        let near = |x: f32| ((x - first) / GAP).max(0.0) as usize;
        for step in near(block.x - HALF.x - 9.0 * STRIPE)..=near(block.x + HALF.x) {
            if steps.get(step).is_none_or(|step| step.deed != Deed::Lay) {
                continue;
            }
            let at = first + GAP * step as f32 - block.x;
            for n in 0..9 {
                let from = at - 0.4 + n as f32 * STRIPE;
                let (low, high) = (from.max(-HALF.x), (from + STRIPE).min(HALF.x));
                if low >= high {
                    continue;
                }
                let hot = self.heat * (-(n as f32) * STRIPE / 4.5).exp();
                let deep = 0.35 + 0.5 * n as f32 * STRIPE;
                let top = SURFACE + SUNK;
                let skin = span(
                    Vec3::new(block.x + low, top - deep, -HALF.y),
                    Vec3::new(block.x + high, top + 0.005, HALF.y + 0.02),
                );
                self.solid_like(mill, self.kits.mill.slab, block.number, skin, |skin| {
                    skin.paint(block.paint).heat(hot)
                });
            }
        }
    }

    /// The belt that carries them: plates on a rail, which go round behind the blocks and back to the beginning.
    pub(super) fn belt(&mut self, mill: &Mill) {
        let [low, high] = self.in_sight(mill.row);
        let (low, high) = (low.max(mill.hidden()), high.min(END));
        if low >= high {
            return;
        }
        let slab = self.kits.mill.slab;
        // Rails, in lengths of one bay so that they fade one by one.
        for part in (low / BAY).floor() as i32..=(high / BAY).ceil() as i32 {
            let (from, to) = ((part as f32 * BAY).max(mill.hidden()), ((part + 1) as f32 * BAY).min(END));
            if from >= to {
                continue;
            }
            for (lane, z) in [0.0, -BACK].into_iter().enumerate() {
                let (height, slope) = belt(mill.layers, 0.5 * (from + to));
                let half = 0.5 * (to - from);
                let rail = span(Vec3::new(-half, -1.15, z - 0.9), Vec3::new(half, -0.6, z + 0.9));
                let pose = turned(slope.atan(), Vec3::new(0.5 * (from + to), height, 0.0)) * rail;
                self.solid(mill, slab, Some(Paint::Slate), 5000 + 2 * part.unsigned_abs() + lane as u32, pose);
            }
        }
        if self.sharpness(mill, Vec3::new(0.5 * (low + high), FLOOR, 0.0)) < PLATES_FROM {
            return;
        }
        // Plates two pitches apart. One lap is a whole number of them, and so long that it takes exact numbers.
        let radius = 0.5 * f64::from(BACK);
        let bend = std::f64::consts::PI * radius;
        let begin = f64::from(BEGINNING) + radius;
        let straight = f64::from(END - PLATE.x) - radius - begin;
        let lap = 2.0 * (straight + bend);
        let count = (lap / (2.0 * f64::from(PITCH))).round();
        let gap = lap / count;
        let moved = (mill.beats * f64::from(PITCH)).rem_euclid(lap);
        let (low, high) = (f64::from(low) - 2.0, f64::from(high) + 2.0);
        // Where the plates in view are on their lap: on the way there, round the bend, and on the way back.
        let there = [low.max(begin) - begin, high.min(begin + straight) - begin];
        let round = [straight, if high > begin + straight { straight + bend } else { straight }];
        let back = there.map(|along| 2.0 * straight + bend - along);
        for [from, to] in [there, round, [back[1], back[0]]] {
            let numbered = |along: f64| ((along - moved) / gap).ceil() as i64;
            for plate in numbered(from)..numbered(to) {
                let along = plate as f64 * gap + moved;
                let (x, z, turn) = if along < straight {
                    (begin + along, 0.0, 0.0)
                } else if along < straight + bend {
                    let angle = (along - straight) / radius;
                    (begin + straight + radius * angle.sin(), radius * (angle.cos() - 1.0), angle as f32)
                } else {
                    (begin + 2.0 * straight + bend - along, -2.0 * radius, PI)
                };
                let (height, slope) = belt(mill.layers, x as f32);
                let pose = Affine3A::from_rotation_translation(
                    Quat::from_rotation_z(slope.atan()) * Quat::from_rotation_y(turn),
                    Vec3::new(x as f32, height - PLATE.y - 0.02, z as f32),
                );
                let number = 7000 + plate.rem_euclid(count as i64) as u32 % 4096;
                let size = Affine3A::from_scale(2.0 * PLATE);
                self.solid(mill, slab, Some(Paint::Ivory), number, pose * size);
            }
        }
    }
}

impl OnBelt {
    /// Stretches of tiles that look the same but for the layer that is not finished: which tiles, how many layers, and whether
    /// they are bare.
    fn stretches(&self, wanted: usize) -> Vec<(std::ops::Range<usize>, usize, bool)> {
        let mut found: Vec<(std::ops::Range<usize>, usize, bool)> = vec![];
        for (tile, progress) in self.tiles.iter().enumerate() {
            let look = (progress.layers(wanted), progress.is_bare(wanted));
            match found.last_mut() {
                Some((tiles, layers, is_bare)) if (*layers, *is_bare) == look => tiles.end = tile + 1,
                _ => found.push((tile..tile + 1, look.0, look.1)),
            }
        }
        found
    }

    /// Whether a place on the belt is on this block, and `margin` away from its ends.
    pub(super) fn holds(&self, x: f32, margin: f32) -> bool {
        (x - self.x).abs() < HALF.x - margin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where hydrogen is given, no layer is missing any more.
    fn missing(section: usize) -> usize {
        (section + 1).saturating_sub(CROWN)
    }

    #[test]
    fn every_section_begins_at_the_same_height() {
        for section in 0..LAYERS + CROWN {
            let x = FIRST - SECTION * section as f32;
            for x in [x, x + 0.5 * SECTION, x + LAST - FIRST] {
                for wanted in [LAYERS, LAYERS - 17].into_iter().filter(|wanted| missing(section) <= *wanted) {
                    let top = belt(wanted, x).0 + (wanted - missing(section)) as f32 * LAYER;
                    assert!((top - WORK).abs() < 2e-3, "section {section} of {wanted}: {top}");
                }
            }
        }
    }

    /// From the beginning of the belt to its end, every tile goes through every step of every section, one at a time.
    #[test]
    fn no_step_is_left_out() {
        let layer = Layer::planned();
        let mut last = Progress::default();
        let mut count = 0;
        let mut x = f64::from(BEGINNING) - 10.0;
        while x < f64::from(END) {
            let now = Progress::new(&layer, LAYERS, x as f32);
            if now != last {
                let next = match last {
                    Progress { sections, steps } if steps + 1 < STEPS => Progress { sections, steps: steps + 1 },
                    Progress { sections, .. } => Progress { sections: sections + 1, steps: 0 },
                };
                assert_eq!(now, next, "at {x}");
                (last, count) = (now, count + 1);
            }
            x += 2.0;
        }
        assert_eq!((last.sections, last.steps, count), (LAYERS + CROWN, 0, (LAYERS + CROWN) * STEPS));
        assert!(last.layers(LAYERS) == LAYERS && !last.is_bare(LAYERS));
    }

    /// The tool of a drum meets a tile just when the tile takes its next step.
    #[test]
    fn tiles_change_when_a_tool_meets_them() {
        let layer = Layer::planned();
        for section in [0usize, 1, 2, 3, 30] {
            for (index, step) in layer.pass(section).steps.iter().enumerate().step_by(7) {
                let offset = step.at.x + shift_in(section).x;
                let corner = drum(index) - SECTION * section as f32 - offset;
                let around = [-0.05, 0.05].map(|x| Progress::new(&layer, LAYERS, corner + x));
                assert_eq!(around[0], Progress { sections: LAYERS + CROWN - 1 - section, steps: index });
                assert_ne!(around[0], around[1]);
            }
        }
    }
}
