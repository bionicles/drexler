//! The blocks on the belt, and the belt.

use std::f32::consts::PI;

use apm_geom::mill::{ROW, ROWS};
use glam::Vec2;

use super::*;
use apm_geom::crystal::DIAMOND;

use crate::{
    ease::{linstep, smoother},
    layer,
};

/// Half the size of a block along the belt and across it: whole tiles.
pub(super) const HALF: Vec2 = Vec2::new(0.5 * TILES as f32 * PITCH, 0.5 * ROWS as f32 * ROW);
/// A block that has no hydrogen on top is drawn lower by so much, so that its carbon atoms touch the outside (`LOWER` in
/// `grain.wgsl`).
pub(super) const BARE: f32 = 0.044;
/// Tiles along a block. The place of one more is the gap in front of it, into which its front leans.
pub(super) const TILES: usize = TIPS_PER_BLOCK - 1;
/// From so many pixels a nanometre on, one can see the atoms of a layer that is not finished, and the steps at the ends of a block. With fewer,
/// it has straight ends, and the top of its last finished layer.
pub(super) const TILES_FROM: f32 = 5.0;
/// From so many on, the carbon atoms of the last finished layer are there one by one, while a new one is laid on them: those at the edge of
/// the block stick out. With fewer, the block is drawn up to their tops, and they are only painted on it.
const FLOOR_FROM: f32 = 24.0;
/// How far the sides of a row reach from its middle, in rows, with the atoms and what is drawn around them. Rows are one apart.
const SIDE: f32 = 0.375;
/// So far back from a place on a block is the corner that a tile begins with, in rows, so that the block is as long on both sides
/// of its middle. See [`layer::begins`].
const BACK_BY: f32 = 1.5;

/// A plate of the belt: half its size. They are about twice the pitch apart.
const PLATE: Vec3 = Vec3::new(1.85, 0.25, 1.6);
/// From so many pixels a nanometre on, one can tell them apart.
const PLATES_FROM: f32 = 3.2;
/// How far behind the blocks the belt runs back.
const BACK: f32 = 11.0;
/// Behind the last drum, blocks come down to one level while their middles go from here to here. It is a little lower than
/// the table as long as they are below the lofts, and rises again between the other two.
pub(super) const LEVEL: [f32; 2] = [LAST + HALF.x + 2.0, scrap::Gate::FIRST.at() + scrap::LIFTED - 26.0];
const RISING: [f32; 2] = [scrap::PASSED, END - HALF.x - 2.0];
/// Between two sections, the belt sinks from here to here, measured from the first drum of the later one.
const SINKING: [f32; 2] = [GAP - STATION, -GAP];

/// A block on its way along the belt.
pub(in super::super) struct OnBelt {
    /// Where its middle is, along the belt.
    pub(super) x: f32,
    pub(super) paint: Paint,
    pub(super) number: u32,
    /// If something went wrong on it: the gate that will take it out.
    pub(super) gate: Option<scrap::Gate>,
    /// How far each of its tiles has come, from the rear to the front, and the place in front of it.
    pub(super) tiles: [Progress; TILES + 1],
    /// Where the middle of its bottom is on the belt, and how it lies there.
    pub(super) pose: Affine3A,
    /// Whether the last finished layer is drawn atom by atom where a new one has begun.
    pub(super) is_close: bool,
}

/// How far a tile has come: sections that it has passed, and steps in the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Progress {
    pub(super) sections: usize,
    pub(super) steps: usize,
}

impl Progress {
    /// That of a tile whose corner is at `x`, on its way to so many layers.
    pub(super) fn new(layer: &Layer, wanted: usize, x: f32) -> Self {
        let section = ((FIRST - PITCH - x) / SECTION).ceil().max(0.0) as usize;
        let Some(sections) = wanted.checked_sub(1 + section) else { return Self::default() };
        let x = x + SECTION * section as f32;
        let todo = &layer.pass(section).steps;
        // All drums before this one have done their work. It and the next may have, too.
        let near = (((x - FIRST) / GAP).floor().max(0.0) as usize).min(todo.len());
        let is_done = |(step, at): &(usize, &Step)| x + at.at.x >= drum(*step);
        let steps = near + todo.iter().enumerate().skip(near).take(2).take_while(is_done).count();
        if steps < todo.len() { Self { sections, steps } } else { Self { sections: sections + 1, steps: 0 } }
    }
    /// Finished layers, of those that are wanted.
    fn layers(self, wanted: usize) -> usize {
        self.sections.min(wanted)
    }
    /// How many layers a solid shows there, and whether their top is bare: where its hydrogens are drawn one by one, because some
    /// of them have been fetched. From close by, all of the last layer is.
    fn look(self, wanted: usize, is_near: bool, is_close: bool) -> (usize, bool) {
        let is_bare = is_near && self.steps > 0;
        (self.layers(wanted).saturating_sub(usize::from(is_bare && is_close)), is_bare)
    }
}

/// Height of the belt at `x`, and its slope there, if blocks are to have so many layers.
pub(super) fn level(wanted: usize, x: f32) -> (f32, f32) {
    let height = |x: f32| {
        // From the height where the last section leaves it down to the table.
        let down = smoother(linstep(LEVEL[0], LEVEL[1], x));
        let dip = scrap::DIP * (down - smoother(linstep(RISING[0], RISING[1], x)));
        let spare = (LAYERS as f32 - wanted as f32) * LAYER * (1.0 - down) - dip;
        let behind = ((FIRST + SINKING[1] - x) / SECTION + 1.0).max(0.0);
        let into = behind.fract() * SECTION / (SINKING[1] - SINKING[0]);
        FLOOR + spare + LAYER * (behind.floor() + into.min(1.0))
    };
    (height(x), height(x + 0.5) - height(x - 0.5))
}

/// By how much a block that is finished has grown when it is at `x`. On its way to the table, it gets exactly the size of its place,
/// whose parts are twice `half` as large: the rest of a layer more or less.
pub(super) fn fitting(layers: usize, half: Vec3, x: f32) -> f32 {
    ramp(LEVEL[0], LEVEL[1], x) * (tall(half) / (layers as f32 * LAYER + RIM) - 1.0)
}

/// What kind of tile this is, counted from the rear of a block.
pub(super) fn kind(tile: usize) -> Tile {
    match tile {
        0 => Tile::Rear,
        TILES => Tile::Front,
        _ => Tile::Inner,
    }
}

/// Where a tile of a block begins, from the middle of the block.
pub(super) fn corner(tile: usize) -> f32 {
    tile as f32 * PITCH - HALF.x - BACK_BY * DIAMOND
}

impl<'w> Painter<'w> {
    /// The blocks on the belt, with all layers that are finished, and on the table.
    pub(super) fn finished(&mut self, mill: &Mill, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let [low, high] = self.in_sight(mill.row);
        let (slab, layer) = (self.kits.mill.slab, &self.kits.layer);
        let latest = made.floor() as i64;
        self.on_belt.clear();
        self.recorded.clear();
        for block in latest.. {
            let x = mill.along(block);
            if x < low.max(mill.hidden()) - HALF.x {
                break;
            }
            // Those for the next lane are drawn with the rest of that.
            let has_left = self.latches.lends(mill.row.bay.number) && x >= lane::CROSSES[0];
            if x - HALF.x > high || (made - block as f64) > 1.0 || has_left {
                continue;
            }
            let Work::Cube { half, paint, .. } = work(block) else { continue };
            let tiles = std::array::from_fn(|tile| Progress::new(layer, mill.layers, x + corner(tile)));
            let (height, slope) = level(mill.layers, x);
            let pose = turned(slope.atan(), Vec3::new(x, height, 0.0));
            let number = latches::numbered(block);
            let gate = self.gate(mill, block);
            let sharp = self.sharpness(mill, Vec3::new(x, SURFACE, HALF.y));
            let on_belt = OnBelt { x, paint, number, gate, tiles, pose, is_close: sharp >= FLOOR_FROM };
            if gate.is_some_and(|gate| gate.has_taken(x)) {
                // It is in the loft, and so is the one that takes its place.
                self.on_belt.push(on_belt);
                continue;
            }
            let missing = LAYERS - mill.layers.min(LAYERS);
            let is_near = sharp >= TILES_FROM;
            let thick = |layers: usize, is_bare: bool| {
                let grown = if layers == mill.layers { fitting(layers, half, x) } else { 0.0 };
                (layers as f32 * LAYER + RIM) * (1.0 + grown) - if is_bare { BARE } else { 0.0 }
            };
            // From one place to another, each given by a tile and by rows from its corner.
            let mut stretch = |ends: [(usize, f32); 2], [low, high]: [f32; 2], (below, layers, of), is_bare| {
                let [from, to] = ends.map(|(tile, rows)| corner(tile) + rows * DIAMOND);
                let solid = span(Vec3::new(from, low, -HALF.y), Vec3::new(to, high, HALF.y));
                let look = |solid: Instance| {
                    solid.paint(paint).surface(layers, missing, is_bare).piece(below, of, ends[1].1 * DIAMOND)
                };
                self.solid_like(mill, slab, number, pose * solid, look);
            };
            // What all layers have in common, in rows from both ends. From afar, it is as long as they are on average.
            let [least, most] =
                if is_near { layer::BEGINS } else { [0.5 * (layer::BEGINS[0] + layer::BEGINS[1]); 2] };
            // From close by, the last rows are there atom by atom.
            let side = if on_belt.is_close { SIDE - 1.0 } else { SIDE };
            let [rear, front] = [most - side, least + side - 1.0];
            for (tiles, layers, is_bare) in on_belt.stretches(mill.layers, is_near) {
                if layers == 0 {
                    continue;
                }
                let from = (tiles.start, if tiles.start == 0 { rear } else { 0.0 });
                let to = (tiles.end, if tiles.end == TILES { front } else { 0.0 });
                stretch([from, to], [0.0, thick(layers, is_bare)], (0, layers, layers), is_bare);
            }
            if is_near {
                for end in [0, TILES] {
                    let (layers, is_bare) = on_belt.tiles[end].look(mill.layers, is_near, on_belt.is_close);
                    for (below, above) in (0..layers).map(|below| (below, mill.layers - 1 - below)) {
                        let begins = layer::begins(above as i32);
                        let [from, to] =
                            if end == 0 { [begins - side, rear] } else { [front, begins + side - 1.0] };
                        if to - from < 0.1 {
                            continue;
                        }
                        let (is_last, top) = (below + 1 == layers, thick(layers, is_bare));
                        let high = if is_last { top } else { (below + 1) as f32 * LAYER + RIM };
                        let low = if below == 0 { 0.0 } else { below as f32 * LAYER + RIM };
                        let ends = [from, to].map(|rows| (end, rows));
                        stretch(ends, [low, high], (below, below + 1, layers), is_last && is_bare);
                    }
                }
            }
            self.on_belt.push(on_belt);
            self.pushes(mill, block, made, 1.0);
        }
    }

    /// What pushes a block along the table: there it takes over from the belt. It lets go before it gets to the ledge. `up` says
    /// how far it is up otherwise.
    pub(super) fn pushes(&mut self, mill: &Mill, block: i64, made: f64, up: f32) {
        let Place { at, scale, .. } = mill.row.bay;
        let rear = mill.along(block) - HALF.x;
        let up = up * ramp(END, END + 1.2, rear) * (1.0 - ramp(0.78, 0.86, (made - block as f64) as f32));
        let bay = Place { number: mill.row.bay.number.wrapping_add(31), ..mill.row.bay };
        let (width, near) = (self.eye.pixels(at, scale), mill.row.near);
        self.pusher(&bay, block.rem_euclid(4) as u32, Vec2::X * (rear / BAY), up, width, |part| part.haze(near));
    }

    /// A block that is finished, in the size of its place. The middle of its bottom is `at`.
    pub(super) fn finished_block(&mut self, mill: &Mill, block: i64, (paint, half): (Paint, Vec3), at: Vec3) {
        let solid = span(Vec3::new(-HALF.x, 0.0, -HALF.y), Vec3::new(HALF.x, tall(half), HALF.y));
        let pose = Affine3A::from_translation(at) * solid;
        self.solid_like(mill, self.kits.mill.slab, latches::numbered(block), pose, |solid| {
            solid.paint(paint).surface(LAYERS, 0, false)
        });
    }

    /// The hydrogens on the slopes at the ends of blocks, as far as their layers are finished, and from close by the last rows, too.
    pub(super) fn ends(&mut self, mill: &Mill) {
        let layer = &self.kits.layer;
        let blocks = std::mem::take(&mut self.on_belt);
        for block in &blocks {
            for (end, kind) in [(0, Tile::Rear), (TILES, Tile::Front)] {
                let at = block.x + corner(end);
                if self.sharpness(mill, Vec3::new(at, SURFACE, HALF.y)) < ATOMS_FROM {
                    continue;
                }
                let solid = block.tiles[end].look(mill.layers, true, block.is_close).0;
                for below in 0..block.tiles[end].layers(mill.layers) {
                    let above = mill.layers - 1 - below;
                    let pose = |row: usize| {
                        let place = Vec3::new(corner(end), block.top(below), row as f32 * ROW - HALF.y);
                        (block.number, block.pose * Affine3A::from_translation(place))
                    };
                    let mut put = |atoms: Option<AtomsId>, rows: std::ops::Range<usize>| {
                        let Some(atoms) = atoms else { return };
                        self.group_like(mill, atoms, rows.map(pose), SOLID, |atoms| atoms.paint(block.paint));
                    };
                    if below > 0 {
                        put(layer.slope(above, kind), 0..ROWS);
                    }
                    if block.is_close && below < solid {
                        let tip = layer.tip(above, kind);
                        put(tip.row, 0..ROWS);
                        put(tip.sides[0], 0..1);
                        put(tip.sides[1], ROWS - 1..ROWS);
                    }
                }
            }
        }
        self.on_belt = blocks;
    }

    /// What there is of layers that are not finished, atom by atom.
    pub(super) fn tiles(&mut self, mill: &Mill) {
        let layer = &self.kits.layer;
        let blocks = std::mem::take(&mut self.on_belt);
        for block in &blocks {
            let started = block.tiles.iter().enumerate().filter_map(|(tile, progress)| {
                let section = mill.layers.checked_sub(1 + progress.sections).filter(|_| progress.steps > 0)?;
                let atoms = layer.pass(section).after(progress.steps, kind(tile))?;
                let floor = block.is_close.then(|| layer.floor(section, kind(tile))).flatten();
                Some((block.x + corner(tile), atoms, floor))
            });
            // At both sides, hydrogens close the ends of the rows.
            for (tile, progress) in block.tiles.iter().enumerate() {
                let x = block.x + corner(tile);
                let Some(section) = mill.layers.checked_sub(1 + progress.sections) else { continue };
                if self.sharpness(mill, Vec3::new(x, SURFACE, HALF.y)) < TILES_FROM {
                    continue;
                }
                for (side, row) in layer::AT_SIDES.into_iter().enumerate() {
                    if let Some(atoms) = layer.pass(section).beside(progress.steps, kind(tile), side) {
                        let at = Vec3::new(x, SURFACE, row as f32 * ROW - HALF.y);
                        let pose = (block.number, Affine3A::from_translation(at));
                        self.group_like(mill, atoms, std::iter::once(pose), SOLID, |atoms| {
                            atoms.paint(block.paint)
                        });
                    }
                }
            }
            for (x, atoms, floor) in started {
                if self.sharpness(mill, Vec3::new(x, SURFACE, HALF.y)) < TILES_FROM {
                    continue;
                }
                let places = (0..ROWS).map(|row| Vec2::new(x, row as f32 * ROW - HALF.y));
                // Where recorded atoms are at work, they take the place of some of these.
                let recorded = |place: Vec2| {
                    let is_there = |(at, _): &&(Vec2, AtomsId)| {
                        let within = (*at - place) / Vec2::new(PITCH, ROW);
                        within.min_element() >= 0.0 && within.max_element() < 1.0
                    };
                    self.recorded.iter().find(is_there).map(|(_, rest)| *rest)
                };
                let pose =
                    |place: Vec2| (block.number, Affine3A::from_translation(Vec3::new(place.x, SURFACE, place.y)));
                let (rest, whole): (Vec<_>, Vec<_>) =
                    places.map(|place| (recorded(place), pose(place))).partition(|(rest, _)| rest.is_some());
                let whole: Vec<_> = whole.into_iter().map(|(_, pose)| pose).collect();
                if let Some(floor) = floor {
                    self.group_like(mill, floor, whole.iter().copied(), SOLID, |atoms| atoms.paint(block.paint));
                }
                let rest = rest.into_iter().map(|(rest, pose)| (rest.unwrap_or(atoms), vec![pose]));
                for (atoms, poses) in std::iter::once((atoms, whole)).chain(rest) {
                    self.group_like(mill, atoms, poses, SOLID, |atoms| atoms.paint(block.paint));
                }
            }
        }
        self.on_belt = blocks;
    }

    /// The belt that carries them: plates on a rail, which go round behind the blocks and back to the beginning.
    pub(super) fn belt(&mut self, mill: &Mill) {
        let [low, high] = self.in_sight(mill.row);
        let end = latches::belt_ends(mill.cut).unwrap_or(END);
        let (low, high) = (low.max(mill.hidden()), high.min(end));
        if low >= high {
            return;
        }
        let slab = self.kits.mill.slab;
        // Rails, in lengths of one bay so that they fade one by one.
        for part in (low / BAY).floor() as i32..=(high / BAY).ceil() as i32 {
            let (from, to) = ((part as f32 * BAY).max(mill.hidden()), ((part + 1) as f32 * BAY).min(end));
            if from >= to {
                continue;
            }
            for (lane, z) in [0.0, -BACK].into_iter().enumerate() {
                let (height, slope) = level(mill.layers, 0.5 * (from + to));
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
        let straight = f64::from(end - PLATE.x) - radius - begin;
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
                let (height, slope) = level(mill.layers, x as f32);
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
    pub(super) fn stretches(&self, wanted: usize, is_near: bool) -> Vec<(std::ops::Range<usize>, usize, bool)> {
        let mut found: Vec<(std::ops::Range<usize>, usize, bool)> = vec![];
        for (tile, progress) in self.tiles.iter().enumerate().take(TILES) {
            let look = progress.look(wanted, is_near, self.is_close);
            match found.last_mut() {
                Some((tiles, layers, is_bare)) if (*layers, *is_bare) == look => tiles.end = tile + 1,
                _ => found.push((tile..tile + 1, look.0, look.1)),
            }
        }
        found
    }

    /// Where a pair stands upright on it, if one does.
    pub(super) fn fault(&self) -> Option<f32> {
        self.gate.map(|_| scrap::fault_at(self.x))
    }

    /// How high its uppermost carbon atoms are above the belt, once it has so many layers.
    pub(super) fn top(&self, layers: usize) -> f32 {
        layers as f32 * LAYER + RIM - SUNK
    }

    /// Whether a place on the belt is on this block, and `margin` away from its ends.
    pub(super) fn holds(&self, x: f32, margin: f32) -> bool {
        (x - self.x).abs() < HALF.x - margin
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The patterns on the sides of a block begin where its layers are.
    #[test]
    fn sides_and_layers_agree() {
        assert!((RIM - SUNK - apm_geom::facet::LOWEST).abs() < 1e-6);
    }

    #[test]
    fn every_section_begins_at_the_same_height() {
        for section in 0..LAYERS {
            let x = FIRST - SECTION * section as f32;
            for x in [x, x + 0.5 * SECTION, x + LAST - FIRST] {
                for wanted in [LAYERS, LAYERS - 17].into_iter().filter(|wanted| section < *wanted) {
                    let top = level(wanted, x).0 + (wanted - 1 - section) as f32 * LAYER;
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
        assert_eq!((last.sections, last.steps, count), (LAYERS, 0, LAYERS * STEPS));
    }

    /// Tools know what they will meet.
    #[test]
    fn tools_know_their_tile() {
        for (tool, beats) in [(0, 1000.0), (7, 1234.5), (-8, 77.25), (100, 50.0)] {
            // Where the corner with that number is then, and on which block, or in front of which.
            let corner =
                line::center(0.0) as f32 * BAY + corner(TIPS_PER_BLOCK / 2) + (beats - tool as f64) as f32 * PITCH;
            let blocks = (-2000..2000).map(|block| line::center(beats / TIPS_PER_BLOCK as f64 - f64::from(block)));
            let mut on = blocks.map(|middle| (corner - middle as f32 * BAY - self::corner(0)) / PITCH);
            let on = on.find(|tiles| (-0.1..TIPS_PER_BLOCK as f32 - 0.1).contains(tiles)).expect("there is one");
            assert!((on - tile(tool) as f32).abs() < 0.01, "{tool}: {on}, not {}", tile(tool));
        }
    }

    /// The tool of a drum meets a tile just when the tile takes its next step.
    #[test]
    fn tiles_change_when_a_tool_meets_them() {
        let layer = Layer::planned();
        for section in [0usize, 1, 2, 3, 30] {
            for (index, step) in layer.pass(section).steps.iter().enumerate().step_by(7) {
                let corner = drum(index) - SECTION * section as f32 - step.at.x;
                let around = [-0.05, 0.05].map(|x| Progress::new(&layer, LAYERS, corner + x));
                assert_eq!(around[0], Progress { sections: LAYERS - 1 - section, steps: index });
                assert_ne!(around[0], around[1]);
            }
        }
    }
}
