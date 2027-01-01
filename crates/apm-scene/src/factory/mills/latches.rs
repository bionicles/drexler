//! Mills that make latches: blocks with slots, and rails with bolts ([`apm_geom::latch`]). They are mills like all others, but
//! where a slot is to be, tools come empty. Next to them, a mill for blocks and one for rails work together: one stands on
//! top of the other, both belts run in step, and a chain takes the rails down and slides them into the slots.

use std::ops::Range;

use apm_geom::{
    latch::{ACROSS, ALONG, BAR, DEEP, FORWARD, LONG, PITCH as PITCHES, SLOT_DEPTH},
    mill::{ROW, ROWS},
};

use super::{
    super::{HERO, RATIO, Work, feeder_number, fitted::OUT},
    blocks::{BARE, HALF, OnBelt, TILES, TILES_FROM, corner, fitting, level},
    rooms::Shell,
    *,
};
use crate::{
    ease::{linstep, smoother},
    layer::Mask,
};

/// From one floor to the next.
pub(super) const STOREY: f32 = HEIGHT * BAY;
/// From one block to the next along the belt.
const APART: f32 = TIPS_PER_BLOCK as f32 * PITCH;

/// How far from the middle of the first bay of the mill that we follow the shaft is, and how many floors below.
pub(super) fn shaft() -> Vec3 {
    Vec3::new(LEAVES + 0.5 * DROPS, -2.5 * STOREY, 0.0)
}

/// From one slot to the next, nm.
const PITCH_OF_SLOTS: f32 = PITCHES[0];
/// How much smaller what fills them is than the block, nm.
const INSET: f32 = 0.02;

/// Where the belt with the rails ends.
const BELT_ENDS: f32 = -168.0;
/// Where the middle of a set of rails is when it goes down, and on how long a way.
const LEAVES: f32 = BELT_ENDS + HALF.x + 0.6;
const DROPS: f32 = 45.0;
/// The rooms that it falls through, counted from the hatch.
const SHAFT: std::ops::RangeInclusive<i32> = 2..=3;

/// A lap of the chain is so many blocks long.
const CARRIERS: i32 = 6;
/// Where carriers come to the front, and how deep the lane is on which they go back.
const JOINS: f32 = BELT_ENDS - 8.0;
const BACK: f32 = -12.5;
/// How far carriers are above the rails before they take them, and after they have let go. That takes so long.
const FREE: f32 = 0.6;
const TAKES: f32 = 5.0;
/// Half the size of what holds the rails by their ends, and how high above that the chain runs.
const GRIP: Vec3 = Vec3::new(13.9, 0.6, 0.9);
const HIGH: f32 = 3.2;

/// Every third stack makes latch parts. Each bank has three floors,
/// from the bottom up. The presses draw matching cuts from stock.
const BANK: [Cut; 3] = [Cut::Guides, Cut::Rails, Cut::Slots];
const LEVELS: usize = RATIO.pow(3);

pub(in super::super) struct Makers {
    first: u32,
    presses: [u32; 4],
}

impl Makers {
    pub(in super::super) fn around([first, outer, inner]: [u32; 3]) -> Self {
        Self {
            first: (0..3).fold(first, |room, _| feeder_number(room, 0)),
            presses: [inner, feeder_number(outer, HERO - RATIO), outer, feeder_number(first, HERO - RATIO)],
        }
    }

    fn cut(&self, number: u32) -> Option<Cut> {
        // Each digit is a hatch in a three by three press. The front
        // hatch leaves room for a donor directly behind the rail mill.
        let mut index = number.wrapping_sub(self.first) as usize;
        if index >= LEVELS * LEVELS || index % RATIO != RATIO - 1 {
            return None;
        }
        let mut level = 0;
        for scale in [1, RATIO, RATIO * RATIO] {
            level += scale * (index / RATIO % RATIO);
            index /= RATIO * RATIO;
        }
        // Keep the middle mill for plain blocks and one free floor at either end.
        if [0, LEVELS / 2, LEVELS - 1].contains(&level) {
            return None;
        }
        Some(BANK[(level - 1 - usize::from(level > LEVELS / 2)) % BANK.len()])
    }

    /// The two stock sizes can be stacked and trimmed to the number of
    /// whole pitches a face takes. Transfers between presses are not modelled.
    pub(in super::super) fn fitted(&self, number: u32) -> Option<usize> {
        match self.cut(number) {
            Some(Cut::Slots) => Some(0),
            Some(Cut::Guides) => Some(1),
            _ => self.presses.iter().position(|&p| p == number).map(|p| p + 2),
        }
    }

    /// The rear mill supplies the empty hatch at the foot of each rail belt.
    pub(in super::super) fn lends(&self, number: u32) -> bool {
        self.cut(number.wrapping_add(1)) == Some(Cut::Rails)
    }
}

/// The colour of what a mill makes for latches, in blocks of a certain colour.
pub(super) fn paint(cut: Cut, block: Paint) -> Paint {
    match cut {
        Cut::Slots | Cut::Guides => block,
        Cut::Rails => Paint::Mustard,
    }
}

/// Where its belt ends, if that is not at the table.
pub(super) fn belt_ends(cut: Option<Cut>) -> Option<f32> {
    (cut == Some(Cut::Rails)).then_some(BELT_ENDS)
}

/// Whether there is no floor in a room, or no ceiling, because rails come down through it.
pub(super) fn is_shaft(cut: Cut, depth: i32) -> bool {
    cut != Cut::Slots && SHAFT.contains(&depth)
}

/// What a room looks like that rails come down through: it has no floor, or no ceiling.
pub(super) fn shaft_room(cut: Cut, depth: i32) -> Shell {
    let is_above = cut == Cut::Rails;
    let across = [*SHAFT.end(), *SHAFT.start()].map(|last| [depth == last; 2]);
    Shell { floor: !is_above, ceiling: is_above, front: true, across, hatch: None }
}

/// Which way round the layer is that comes on top of so many, in a block that gets `tall` layers. They are counted from the top.
fn hand(tall: usize, below: usize) -> Hand {
    Hand::on(below + LAYERS - tall)
}

/// Whether a block with `tall` layers gets a pair at this place of a tile, in the layer on top of so many. The tile is one of so
/// many along the block, and in one of the rows across it.
fn is_laid(cut: Cut, [tall, below]: [usize; 2], [tile, across]: [usize; 2], [row, pair]: [i32; 2]) -> bool {
    let row = (6 * tile as i32 + row) as f32 + hand(tall, below).shift();
    cut.keeps(tall, row, 6 * across as i32 + pair, below)
}

/// Which pairs of a tile are laid.
fn mask(cut: Cut, [tall, below]: [usize; 2], at: [usize; 2]) -> Mask {
    Mask::of(hand(tall, below), |row, pair| is_laid(cut, [tall, below], at, [row as i32, pair as i32]))
}

/// How far a set of rails has come down when it is at `x`, and how far to the front.
fn lowered(x: f32) -> (f32, f32) {
    let way = linstep(LEAVES, LEAVES + DROPS, x);
    // It is in front of its slots before it gets to them.
    (STOREY * smoother(way), FORWARD * ramp(0.0, 0.42, way))
}

/// A place on the chain.
struct Link {
    at: Vec3,
    /// Whether it is on its way there, and not back.
    is_front: bool,
}

/// Depths of the chain: at the front where it begins and where it ends, from the middle of the belt.
fn lanes() -> [f32; 2] {
    let upper = 0.5 * (BAR[0] + BAR[1]) - HALF.y;
    [upper, upper + FORWARD]
}

/// Radii of the bends at both ends, and how long it is between them.
fn bends() -> ([f32; 2], f32) {
    let radii = lanes().map(|front| 0.5 * (front - BACK));
    (radii, 0.5 * (CARRIERS as f32 * APART - PI * (radii[0] + radii[1])))
}

/// Where the lower end of a carrier is that has gone so far since it came to the front, if rails are `tall` layers long. Heights
/// are as in the mill below.
fn link(tall: usize, gone: f32) -> Link {
    let (radii, straight) = bends();
    let ends = JOINS + straight;
    let [upper, lower] = lanes();
    let bend = |x: f32, radius: f32, front: f32, angle: f32, way: f32| {
        Vec3::new(x + way * radius * angle.sin(), 0.0, front - radius * (1.0 - angle.cos()))
    };
    let turn = PI * radii[1];
    let (place, is_front) = if gone < straight {
        let x = JOINS + gone;
        (Vec3::new(x, 0.0, upper + lowered(x).1), true)
    } else if gone < straight + turn {
        let angle = (gone - straight) / radii[1];
        (bend(ends, radii[1], lower, angle, 1.0), angle < 0.5 * PI)
    } else if gone < 2.0 * straight + turn {
        (Vec3::new(ends - (gone - straight - turn), 0.0, BACK), false)
    } else {
        let angle = PI - (gone - 2.0 * straight - turn) / radii[0];
        (bend(JOINS, radii[0], upper, angle, -1.0), angle < 0.5 * PI)
    };
    let x = place.x;
    let done = LEAVES + DROPS;
    let free = FREE * (1.0 - ramp(JOINS, JOINS + TAKES, x) * (1.0 - ramp(done, done + TAKES, x)));
    let free = if is_front { free } else { FREE };
    let top = level(tall, x).0 + STOREY - lowered(x).0 + tall as f32 * LAYER + RIM;
    Link { at: place.with_y(top + free), is_front }
}

impl Mill<'_> {
    /// Whether there is anything to do for a tool on this tile, in this row of tiles across the belt. The ends of these blocks do not lean.
    pub(super) fn wants(&self, cut: Cut, step: &Step, tile: usize, across: usize) -> bool {
        let counted = layers_below(self.section);
        let below = [self.layers, counted.saturating_sub(LAYERS - self.layers)];
        let is_on = tile < TILES && step.is_for(Tile::Inner);
        is_on && is_laid(cut, below, [tile, across], Hand::on(counted).row_and_pair(step.at))
    }
}

impl<'w> Painter<'w> {
    /// What a mill makes for latches, if it does.
    pub(super) fn cut(&self, bay: &Place) -> Option<Cut> {
        self.latches.cut(bay.number)
    }

    /// The same as [`Self::finished`] for blocks with slots, and rails.
    pub(super) fn cut_blocks(&mut self, mill: &Mill, cut: Cut, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let [low, high] = self.in_sight(mill.row);
        self.on_belt.clear();
        self.recorded.clear();
        for block in made.floor() as i64.. {
            let x = mill.along(block);
            if x < low.max(mill.hidden()) - HALF.x {
                break;
            }
            let has_left = cut == Cut::Rails && x > LEAVES;
            if x - HALF.x > high || (made - block as f64) > 1.0 || has_left {
                continue;
            }
            let Work::Cube { half, paint: colour, .. } = work(block) else { continue };
            let paint = paint(cut, colour);
            let layer = &self.kits.layer;
            let tiles = std::array::from_fn(|tile| Progress::new(layer, mill.layers, x + corner(tile)));
            let (height, slope) = level(mill.layers, x);
            let grown = Affine3A::from_scale(Vec3::new(1.0, 1.0 + fitting(mill.layers, half, x), 1.0));
            let pose = turned(slope.atan(), Vec3::new(x, height, 0.0)) * grown;
            let number = numbered(block);
            let on_belt = OnBelt { x, paint, number, gate: None, tiles, pose, is_close: false };
            // From afar, slots are too fine to be seen, or lost in haze: then something fills them.
            let slotted = self.slotted(mill.point(Vec3::new(x, SURFACE, HALF.y)), PITCH_OF_SLOTS * mill.scale())
                * (1.0 - faded(mill.row, x));
            for (tiles, layers, is_bare) in on_belt.stretches(mill.layers, slotted > 0.0) {
                let rows = 6 * tiles.start as i32..6 * tiles.end as i32;
                if layers == 0 {
                    continue;
                }
                // Below the slot resolution draw just the outline. Neither
                // the lips inside a plate nor the rail gaps can be seen.
                if slotted <= 0.0 || (cut != Cut::Rails && slotted < 1.0) {
                    let [from, to] = [rows.start, rows.end].map(|row| row as f32 * ACROSS - HALF.x);
                    let [back, front] = if cut == Cut::Rails {
                        use apm_core::strategy::latch::pattern::TALL;
                        [BAR[0] - ALONG - HALF.y, BAR[0] + TALL as f32 * ALONG - HALF.y]
                    } else {
                        let depth = if cut == Cut::Guides { DEEP } else { SLOT_DEPTH };
                        [-HALF.y, HALF.y - depth * slotted]
                    };
                    let top = layers as f32 * LAYER + RIM;
                    let filling = span(Vec3::new(from, 0.0, back) + INSET, Vec3::new(to, top, front) - INSET);
                    let look = |solid: Instance| solid.paint(paint).surface(layers, LAYERS - mill.layers, is_bare);
                    self.solid_like(mill, self.kits.mill.slab, number, pose * filling, look);
                }
                if slotted > 0.0 {
                    self.diamond(mill, cut, (number, paint, pose), rows, (layers, is_bare));
                }
            }
            if slotted > 0.0 && cut == Cut::Guides && x >= LEAVES + DROPS {
                // From afar, they are hidden with their slots.
                let hidden = 2.0 * HALF.y * OUT * (1.0 - slotted) * ramp(0.0, 20.0, x - LEAVES - DROPS);
                self.rails(mill, block, pose * Affine3A::from_translation(Vec3::Z * (FORWARD - hidden)));
            }
            self.on_belt.push(on_belt);
        }
    }

    /// A whole set of rails.
    fn rails(&mut self, mill: &Mill, block: i64, pose: Affine3A) {
        let solid = (numbered(block) + 2, paint(Cut::Rails, Paint::Block), pose);
        self.diamond(mill, Cut::Rails, solid, 0..LONG, (mill.layers, false));
    }

    /// Some rows of a block, with so many layers. `pose` is that of the middle of its bottom.
    fn diamond(
        &mut self,
        mill: &Mill,
        cut: Cut,
        (number, paint, pose): (u32, Paint, Affine3A),
        rows: Range<i32>,
        (layers, is_bare): (usize, bool),
    ) {
        let place = |at: Vec3| at * Vec3::new(ACROSS, LAYER, ALONG) - Vec3::new(HALF.x, 0.0, HALF.y);
        for [low, high] in cut.boxes(mill.layers, rows, 0..layers) {
            let [bottom, top] = [low, high].map(|corner| corner.y as usize);
            let is_bare = is_bare && top == layers;
            let rim = if is_bare { RIM - BARE } else { RIM };
            let solid = span(place(low), place(high) + Vec3::Y * rim);
            let look =
                |solid: Instance| solid.paint(paint).surface(top - bottom, bottom + LAYERS - mill.layers, is_bare);
            self.solid_like(mill, self.kits.mill.slab, number, pose * solid, look);
        }
    }

    /// The same as [`Self::tiles`], where some pairs are left out, and half rows on the walls that this makes.
    pub(super) fn cut_tiles(&mut self, mill: &Mill, cut: Cut) {
        let layer = &self.kits.layer;
        let blocks = std::mem::take(&mut self.on_belt);
        for block in &blocks {
            for (tile, progress) in block.tiles.iter().enumerate().take(TILES) {
                let at = block.x + corner(tile);
                if self.sharpness(mill, Vec3::new(at, SURFACE, HALF.y)) < TILES_FROM {
                    continue;
                }
                let Some(section) = mill.layers.checked_sub(1 + progress.sections) else { continue };
                let below = [mill.layers, progress.sections.min(mill.layers - 1)];
                let new =
                    (progress.steps > 0).then(|| layer.pass(section).after(progress.steps, Tile::Inner)).flatten();
                // Every other layer has half a row on its walls. It is there until that layer is finished, and part of the block.
                let walls =
                    if Hand::on(layers_below(section)) == Hand::AsFilmed { layer.walls() } else { [None; 2] };
                for across in 0..ROWS {
                    let place = Vec3::new(at, SURFACE, across as f32 * ROW - HALF.y);
                    let mut put = |atoms: Option<AtomsId>, mask: Mask, x: f32| {
                        let Some(atoms) = atoms.filter(|_| !mask.is_empty()) else { return };
                        let pose = Affine3A::from_translation(place + Vec3::X * x);
                        self.group_like(mill, atoms, [(block.number, pose)], SOLID, |atoms| {
                            atoms.paint(block.paint).only(mask.0)
                        });
                    };
                    put(new, mask(cut, below, [tile, across]), 0.0);
                    if walls == [None; 2] {
                        continue;
                    }
                    for row in 0..6 {
                        for (atoms, outwards) in walls.into_iter().zip([1, -1]) {
                            let is_wall = |pair: usize| {
                                let (row, pair) = (6 * tile as i32 + row, 6 * across as i32 + pair as i32);
                                cut.closes(below[0], row, pair, below[1]) == Some(outwards)
                            };
                            let mask = Mask::of(Hand::AsFilmed, |first, pair| first == 0 && is_wall(pair));
                            put(atoms, mask, row as f32 * ACROSS);
                        }
                    }
                }
            }
        }
        self.on_belt = blocks;
    }

    /// Rails on their way down, and the chain that takes them there. Each of the two mills draws those that are nearer to it,
    /// and the lower one draws the chain.
    pub(super) fn chain(&mut self, mill: &Mill, cut: Cut, made: f64) {
        if cut == Cut::Slots || !mill.is_front {
            return;
        }
        let is_upper = cut == Cut::Rails;
        // The first block that has not come to the chain yet.
        let first = (made.floor() as i64..).find(|block| mill.along(*block) < JOINS).expect("they go on for ever");
        for block in (first - CARRIERS as i64..first).filter(|block| *block as f64 > made - 1.0) {
            let x = mill.along(block);
            let (down, forward) = lowered(x);
            if (LEAVES..LEAVES + DROPS).contains(&x) && is_upper == (down < 0.5 * STOREY) {
                let height = level(mill.layers, x).0 - down + if is_upper { 0.0 } else { STOREY };
                self.rails(mill, block, Affine3A::from_translation(Vec3::new(x, height, forward)));
            }
        }
        if is_upper {
            return;
        }
        let slab = self.kits.mill.slab;
        let lap = CARRIERS as f32 * APART;
        let ahead = mill.along(first) - JOINS;
        for carrier in 1..=CARRIERS {
            let Link { at, .. } = link(mill.layers, ahead + carrier as f32 * APART);
            // Whatever number it had a lap ago, it has again.
            let number = 97_000 + 4 * (first - i64::from(carrier)).rem_euclid(i64::from(CARRIERS)) as u32;
            let grip = at + Vec3::Y * GRIP.y;
            self.solid(mill, slab, Some(Paint::Coral), number, span(grip - GRIP, grip + GRIP));
            let hook = [at + Vec3::new(-0.6, GRIP.y, -0.45), at + Vec3::new(0.6, HIGH, 0.45)];
            self.solid(mill, slab, Some(Paint::Slate), number + 1, span(hook[0], hook[1]));
        }
        // What it runs on, in pieces, and what that hangs on: arms that reach over it from the back wall.
        const PIECES: usize = 48;
        let at = |piece: usize| link(mill.layers, lap * (piece % PIECES) as f32 / PIECES as f32 + 1e-3);
        for piece in 0..PIECES {
            let [from, to] = [at(piece).at, at(piece + 1).at].map(|at| at + Vec3::Y * HIGH);
            let along = Quat::from_rotation_arc(Vec3::X, (to - from).normalize());
            let size = Vec3::new(from.distance(to) + 0.15, 0.5, 0.7);
            let pose = Affine3A::from_scale_rotation_translation(size, along, 0.5 * (from + to));
            self.solid(mill, slab, Some(Paint::Slate), 97_100 + piece as u32, pose);
            if piece % 3 == 1 && at(piece).is_front {
                let top = from + Vec3::Y * 0.25;
                let arm =
                    [Vec3::new(top.x - 0.5, top.y, 0.8 - 0.5 * DEPTH * BAY), top + Vec3::new(0.5, 0.7, 0.35)];
                self.solid(mill, slab, Some(Paint::Ivory), 97_200 + piece as u32, span(arm[0], arm[1]));
            }
        }
    }
}

/// The number of a block that is not the same as that of any other in view.
pub(super) fn numbered(block: i64) -> u32 {
    100 + 4 * block.rem_euclid(1024) as u32
}

#[cfg(test)]
mod tests {
    use apm_geom::machines::{BEAM, WALL};

    use super::*;

    /// Layers in the blocks that we see being made, and in the tallest.
    const TALLS: [usize; 2] = [apm_core::strategy::latch::pattern::FILM, LAYERS];

    /// Masks can only tell two kinds of pairs apart on a tile.
    #[test]
    fn masks_say_what_is_laid() {
        for (tall, cut) in TALLS.into_iter().flat_map(|tall| Cut::ALL.map(|cut| (tall, cut))) {
            use apm_core::strategy::latch::pattern::{OFFSET, RIDGE, head};
            for below in
                [RIDGE - 1, RIDGE, head(tall) + OFFSET, 0, 1, head(tall) - 1, head(tall), tall - 2, tall - 1]
                    .map(|below| [tall, below])
            {
                for (tile, across) in (0..TILES).flat_map(|tile| (0..ROWS).map(move |across| (tile, across))) {
                    let Mask(bits) = mask(cut, below, [tile, across]);
                    for (row, pair) in (0..6).flat_map(|row| (0..6).map(move |pair| (row, pair))) {
                        let rows = if pair >= ((bits >> 12) & 7) as i32 { bits >> 6 } else { bits };
                        let is_there = bits == 0 || (rows >> row) & 1 == 1;
                        assert_eq!(
                            is_there,
                            is_laid(cut, below, [tile, across], [row, pair]),
                            "{cut:?} {below:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_rail_mill_has_a_matching_guide_below_and_slot_above() {
        use apm_geom::latch::FITTED;
        let first = u32::MAX - 4;
        let outer = feeder_number(first, HERO);
        let inner = feeder_number(outer, HERO);
        let makers = Makers::around([first, outer, inner]);
        // Walk the hatches in physical order, independently of their numbers.
        let mut levels = vec![first];
        for _ in 0..3 {
            levels = levels
                .into_iter()
                .flat_map(|room| (RATIO - 1..RATIO * RATIO).step_by(RATIO).map(move |h| feeder_number(room, h)))
                .collect();
        }
        let route = levels.iter().position(|&n| n == feeder_number(inner, HERO)).unwrap();
        assert_eq!(makers.cut(levels[route]), None);
        assert_eq!(makers.cut(levels[route - 2]), Some(Cut::Rails));
        let mut sets = 0;
        for (i, &mill) in levels.iter().enumerate() {
            if makers.cut(mill) == Some(Cut::Rails) {
                assert!(makers.lends(mill.wrapping_sub(1)));
                assert_eq!(FITTED[makers.fitted(levels[i - 1]).unwrap()].cut, Cut::Guides);
                assert_eq!(FITTED[makers.fitted(levels[i + 1]).unwrap()].cut, Cut::Slots);
                sets += 1;
            }
        }
        assert_eq!(3 * sets, levels.iter().filter(|&&m| makers.cut(m).is_some()).count());
        // One ordinary piece behind each slot and guide is replaced by
        // its cut piece. The rails require a separate mill cycle.
        use apm_core::strategy::latch::{Stock, pattern};
        let stock = Stock::for_block(pattern::COMPUTER, pattern::FILM);
        let pieces = LEVELS.pow(3) as f64;
        let places = LEVELS.pow(2);
        let mills = places - 2 * places / apm_core::supply::PLACES;
        let banks =
            (0..places).filter(|i| makers.cut(makers.first.wrapping_add(*i as u32)) == Some(Cut::Rails)).count();
        assert_eq!(banks, sets * LEVELS / RATIO);
        let cut = stock.each / banks as f64;
        let plain = (pieces - 2.0 * stock.each) / (mills - 3 * banks) as f64;
        let pace = cut.max(plain);
        assert!(pace > pieces / mills as f64 && pace < 2.0 * pieces / mills as f64);
        println!(
            "{banks} mills per cut, {} plain. Cycles per block {} to {pace}",
            mills - 3 * banks,
            pieces / mills as f64
        );
    }

    /// Tools come empty where there is to be a slot, and only there.
    #[test]
    fn tools_lay_what_there_is_to_be() {
        let layer = Layer::planned();
        for section in [0, 1] {
            let below = layers_below(section);
            for step in &layer.pass(section).steps {
                let [row, pair] = Hand::on(below).row_and_pair(step.at);
                assert!((0..6).contains(&row) && (0..6).contains(&pair), "{:?}", step.at);
                let middle = (row as f32 + Hand::on(below).shift()) * ACROSS;
                // Hydrogens are beside the middle of the row that they make room for, or cover.
                let aside = if step.deed == Deed::Lay { 0.02 } else { 0.35 * ACROSS };
                assert!((middle - step.at.x).abs() < aside, "{row} {}", step.at);
            }
        }
    }

    /// A carrier meets every set of rails, holds it until it is in its block, and is back in time.
    #[test]
    fn carriers_keep_step_with_the_rails() {
        let (_, straight) = bends();
        assert!(JOINS + straight > LEAVES + DROPS + TAKES, "the chain is too short: {straight}");
        for step in 0..=1000 {
            let x = JOINS + straight * step as f32 / 1000.0;
            let Link { at, is_front } = link(LAYERS, x - JOINS);
            assert!(is_front && (at.x - x).abs() < 1e-3);
            let (down, forward) = lowered(x);
            let top = level(LAYERS, x).0 + STOREY - down + LAYERS as f32 * LAYER + RIM;
            assert!((at.z - lanes()[0] - forward).abs() < 1e-4);
            let is_held = (JOINS + TAKES..=LEAVES + DROPS).contains(&x);
            assert!(if is_held { (at.y - top).abs() < 1e-3 } else { at.y >= top - 1e-3 }, "at {x}");
        }
        let lap = CARRIERS as f32 * APART;
        for step in 0..2000 {
            let [a, b] = [step, step + 1].map(|step| link(LAYERS, lap * step as f32 / 2000.0 % lap).at);
            assert!(a.distance(b) < 0.35, "a jump from {a} to {b}");
        }
    }

    /// Rails neither touch the blocks before they are above their slots, nor the edges of the shaft, nor each other.
    #[test]
    fn rails_have_a_free_way_down() {
        let tall = LAYERS as f32 * LAYER;
        let [low, high] = [*SHAFT.end() as f32 + 0.5, *SHAFT.start() as f32 - 0.5].map(|bays| -bays * BAY);
        for step in 0..=900 {
            let x = LEAVES + 0.05 * step as f32;
            let (down, forward) = lowered(x);
            let above = STOREY - down;
            assert!(above > tall + 0.5 || (FORWARD - forward).abs() < 1e-3, "{above} nm above the belt at {x}");
            // The floor that they pass is between the two rooms.
            let is_in_floor = down > 0.8;
            let edge = BEAM * BAY + 0.3;
            let is_free = x - HALF.x > low + edge && x + HALF.x < high - edge;
            assert!(!is_in_floor || is_free, "{x}");
            let next = lowered(x + APART).0 - down;
            assert!(next >= 0.0 && APART > 2.0 * HALF.x);
        }
        const { assert!(LEAVES - HALF.x > BELT_ENDS, "the belt ends below them") };
    }

    /// The carriers come back between the block and the wall behind.
    #[test]
    fn the_way_back_is_free() {
        let wall = WALL * BAY - 0.5 * DEPTH * BAY;
        assert!(BACK - GRIP.z > wall + 0.5);
        assert!(lanes()[0] - GRIP.z > BACK + GRIP.z + 0.5);
    }
}
