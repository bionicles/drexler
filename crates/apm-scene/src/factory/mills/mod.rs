//! Behind the last stage of the works: mills, which make blocks out of molecules.
//!
//! A block grows on a belt, under one drum of tools after another. Each drum does one thing in one place of every
//! [tile](crate::layer), and nothing is ever added but by one of them. The drums for one layer make up a *section*, which
//! has gas of its own, and there is a section for each layer. The last [`CROWN`] sections close the top with hydrogen.
//!
//! Lengths are nanometres, measured from the middle of the bay at the hatch. Everything is driven by the belt. While it
//! moves on by one [`PITCH`], a *beat*, one tool of every drum meets the block, one pocket of every roller meets a tool,
//! and one molecule for each row settles in a pocket. A molecule's way is a function of how many beats are left until it
//! is handed over, so any moment can be drawn directly.
//!
//! After each layer, the belt sinks by its thickness. So every drum works at the same height.

use std::f32::consts::{PI, TAU};

use apm_core::{line, schedule::EXIT_AT};
use apm_geom::{
    Paint, facet,
    latch::Cut,
    machines::{DEPTH, HEIGHT, TABLE},
    mill::{BAY, DRUM, LAYER, LAYERS, PITCH, POCKET, ROLL, SIDES, SITES, STEPS, TIPS, TIPS_PER_BLOCK, TOOL},
};
use glam::{Affine3A, Quat, Vec2, Vec3, Vec3A, Vec4};

pub(super) mod afar;
mod blocks;
mod drums;
mod gas;
mod lane;
mod latches;
mod rooms;
mod scrap;
pub mod sights;
mod takers;

use afar::{MIST, Make};
pub(super) use blocks::OnBelt;
use blocks::Progress;
pub(super) use latches::Makers;

use super::{Painter, Place, Row, Work, slot};
use crate::{
    ease::ramp,
    frame::{AtomsId, Instance, MeshId},
    layer::{CROWN, Deed, Hand, Layer, Step, Tile, layers_below},
    library::{Part, SUNK},
};

/// From one drum to the next: three stand in every bay.
const GAP: f32 = BAY / 3.0;
/// Where the last drum is, in the middle of a bay. Behind it, there is room for the lofts, and the belt comes down to the
/// table.
const LAST: f32 = scrap::Gate::FIRST.at() - 7.0 * BAY;
/// Where the first drum of the last section is.
const FIRST: f32 = LAST - GAP * (STEPS - 1) as f32;
/// The beginning of every section has no drums: there the gas comes in.
const STATION: f32 = 2.0 * BAY;
/// From one section to the next: whole bays. After every other layer, drums at the end of its section begin with the sides of
/// the next one. The others leave that place free.
const SECTION: f32 = (STEPS.div_ceil(3) + SIDES.div_ceil(3)) as f32 * BAY + STATION;
/// Where the belt begins, 0.07 millimetres from here.
const BEGINNING: f32 = LAST - SECTION * (LAYERS + CROWN) as f32;

/// The top of the table, where finished blocks go.
const FLOOR: f32 = TABLE * BAY;
/// Height of what blocks have when they come into a section. It is that of the tallest on the table.
const WORK: f32 = FLOOR + LAYERS as f32 * LAYER;
/// The solids that stand for blocks reach a little higher than their last layer.
const RIM: f32 = 0.03;
/// How high the carbon atoms are that a section begins with.
const SURFACE: f32 = WORK + RIM - SUNK;
/// How close a tool brings its load to the place where that belongs, as in the quantum trials.
const ABOVE: f32 = 0.06;
/// Heights of the axes of drums that lay carbon, and of their rollers.
const DRUMS: f32 = SURFACE + LAYER + ABOVE + DRUM;
const ROLLERS: f32 = DRUMS + 0.5 * ROLLER;
/// How far the axis of a roller is from that of the drum that it feeds.
const ROLLER: f32 = DRUM + POCKET + 0.16;
/// Where the belt ends and the table begins.
const END: f32 = -0.5 * BAY;
/// Mills that stand behind others are hidden by their walls up to here.
const HIDDEN: f32 = LAST - 6.0 * GAP;
/// Where the middle of a block is when it is handed on.
const HANDED_ON: f32 = EXIT_AT as f32 * BAY;

/// Beats after a tool of a drum that lays carbon has met the block until the roller loads it again, a third of the way round,
/// and until takers fetch the two hydrogens of what it has got: at the top, and on the other side.
const LOADED: f32 = TIPS as f32 / 3.0;
const TAKEN: [f32; 2] = [TIPS as f32 / 2.0, 6.8];
/// Angle at which a pocket takes a molecule from the duct, that at which it meets a tool, and beats from one to the other.
const CAUGHT: f32 = 0.30 * PI;
const MEETING: f32 = LOADED * STEP - 1.5 * PI;
const HELD: f32 = (CAUGHT - MEETING) / ROLL_STEP;
/// Tools are counted as they meet the block. This is the number that one has the next time, if it had this one.
const fn next_time(tool: i64) -> i64 {
    tool + TIPS as i64
}
/// Where something is that a drum meets so many beats after it met the block, seen from its axis, if it is so far away.
fn around(beats: f32, far: f32) -> Vec3 {
    let turn = beats * STEP;
    far * Vec3::new(turn.sin(), -turn.cos(), 0.0)
}
/// Angle from one tool to the next, and from one pocket of a roller to the next.
const STEP: f32 = TAU / TIPS as f32;
const ROLL_STEP: f32 = TAU / SITES as f32;
/// Beats from the block to where the tools that close its top get their hydrogen: three quarters round the drum, on its upstream
/// side.
const GIVEN: f32 = 0.75 * TIPS as f32;

/// The stem of a tool: how far from the axis it stands on the drum, and how far from the tool's end it holds that.
const STEM: [f32; 2] = [DRUM - TOOL - 0.45, TOOL - 0.12];

/// Root-mean-square thermal displacement per axis, nm. Bonded atoms in diamond move about 0.004 at 300 K. In acetylene,
/// the distance between carbon and hydrogen varies by about 0.0075, and this makes it do so: atoms of a molecule tremble
/// each by itself.
const SOLID: f32 = 0.0042;
const LOOSE: f32 = 0.0050;

/// Below so many pixels a nanometre, parts are drawn as solids: nobody could tell their atoms apart.
const ATOMS_FROM: f32 = 7.0;
/// Below the first of these, those solids are rough ones, and below the second hardly more than bars.
const ROUGH_BELOW: [f32; 2] = [3.2, 2.2];
/// Between these, molecules grow from nothing to their full size. Below, there are none.
const MOLECULES_FROM: [f32; 2] = [4.0, 7.0];
/// How many bays to the left of the eye a mill begins to fade into haze, and how many away it is lost.
const FADE: [f32; 2] = [4.0, 6.5];

/// How many bays to the left of the eye the hatch of a mill is.
fn away(row: &Row) -> f32 {
    -row.bay.at.x / row.bay.axes().x
}
/// How far things at `x` in it are lost in haze because of that.
fn faded(row: &Row, x: f32) -> f32 {
    ramp(FADE[0], FADE[1], away(row) - x / BAY)
}

/// Where the mills begin, in lengths of the first chamber of the works from its middle.
pub(super) fn start_in_works() -> f32 {
    (0..super::WORKS_STAGES).map(|stage| super::feeder_center(super::HERO).x / 3f32.powi(stage)).sum()
}

/// Where the wall behind the mills is, in bays from the middle of the first.
pub(super) fn far_end() -> f32 {
    (super::jacket::WALL[0] - start_in_works()) * 3f32.powi(super::WORKS_STAGES)
}

/// Where they end.
pub(super) fn end_in_works() -> f32 {
    start_in_works() + BEGINNING / (3f32.powi(super::WORKS_STAGES) * BAY)
}

/// Where the drum for a step of the last layer is.
pub fn drum(step: usize) -> f32 {
    FIRST + GAP * step as f32
}

/// Which of a part's solids to draw where a nanometre covers so many pixels.
fn roughness(sharp: f32) -> usize {
    ROUGH_BELOW.iter().filter(|below| sharp < **below).count()
}

/// How tall a finished block is that is made of parts of this size.
fn tall(half: Vec3) -> f32 {
    2.0 * half.y * super::RATIO as f32 * BAY
}

/// A mill as its hatch sees it, or one section of it.
#[derive(Clone, Copy)]
struct Mill<'a> {
    row: &'a Row,
    /// Pitches that the belt has moved.
    beats: f64,
    /// Number that no other mill in view has.
    number: u32,
    /// Whether it is next to the window. The others are hidden by the walls of those in front, but for their ends.
    is_front: bool,
    /// How many layers its blocks get.
    layers: usize,
    /// What it makes for latches, if anything.
    cut: Option<Cut>,
    /// Its number, counted from the hatch, and how far it is from the last one.
    section: usize,
    origin: f32,
}

impl Mill<'_> {
    /// Where it ends for the viewer: at its beginning, or at the walls of those in front of it.
    fn hidden(&self) -> f32 {
        if self.is_front { BEGINNING } else { HIDDEN }
    }
    /// One of its sections, counted from the hatch, in which places are the same as in the last.
    fn section(&self, section: usize) -> Self {
        let number = self.number.wrapping_add(613 * section as u32);
        Self { section, origin: -SECTION * section as f32, number, ..*self }
    }
    /// Whether the tool with that number has something to do in this row of tiles.
    fn has_work(&self, step: &Step, tool: i64, row: usize) -> bool {
        has_work(step, tool) && self.wants(step, tile(tool), row)
    }
    /// How long a nanometre is, seen from the eye.
    fn scale(&self) -> f32 {
        self.row.bay.scale / BAY
    }
    /// A pose in nanometres, seen from the eye.
    fn put(&self, local: Affine3A) -> Affine3A {
        let axes = self.row.bay.axes() / BAY;
        let at = self.point(Vec3::ZERO);
        Affine3A::from_scale_rotation_translation(axes, Quat::IDENTITY, at) * local
    }
    fn point(&self, local: Vec3) -> Vec3 {
        self.row.bay.at + (local + Vec3::X * self.origin) * self.row.bay.axes() / BAY
    }
    /// How far a block's middle has come, `block` blocks after the latest that was handed on.
    fn along(&self, block: i64) -> f32 {
        line::center(self.beats / TIPS_PER_BLOCK as f64 - block as f64) as f32 * BAY
    }
    /// Which way round this section works. Layers are counted from the top, which is the same for all blocks.
    fn hand(&self) -> Hand {
        Hand::on(layers_below(self.section))
    }
    /// How many tools of the drum at `x` have met the place on a tile that belongs to `step`, and beats since the latest did,
    /// 0–1.
    fn meets(&self, step: &Step, x: f32) -> (i64, f32) {
        let met = self.met(step, x);
        (met.floor() as i64, met.rem_euclid(1.0) as f32)
    }
    fn met(&self, step: &Step, x: f32) -> f64 {
        met(self.beats, self.origin + x - step.at.x)
    }
    /// How many pockets of a roller have met a tool, and beats since the latest did.
    fn loads(&self, roller: &gas::Roller) -> (i64, f32) {
        self.meets(roller.step, roller.drum + LOADED * PITCH)
    }
    /// How far that drum has turned since a certain one of its tools met a block. Its atoms do not look the same from tool to
    /// tool, so it matters which.
    fn turned(&self, step: &Step, x: f32) -> f32 {
        self.met(step, x).rem_euclid(TIPS as f64) as f32 * STEP
    }
    /// The same for a roller, which meets a tool of the drum with each of its pockets.
    fn rolled(&self, step: &Step, x: f32) -> f32 {
        self.met(step, x).rem_euclid(SITES as f64) as f32 * ROLL_STEP
    }
}

/// Which tile the tool with that number meets, in the order in which tools of a drum meet the belt. Tiles are counted from the
/// rear of a block, and the last is the gap in front of it.
fn tile(tool: i64) -> usize {
    // Corner number 0 is under the middle of a block.
    ((TIPS_PER_BLOCK / 2) as i64 - tool).rem_euclid(TIPS_PER_BLOCK as i64) as usize
}

/// Whether the tool with that number has something to do. If not, it comes empty: a cam keeps the pocket of the roller shut
/// that would load it. Or what it brings would be lost.
fn has_work(step: &Step, tool: i64) -> bool {
    step.is_for(blocks::kind(tile(tool)))
}

/// How many corners of tiles have passed `x` when the belt has moved so many pitches. One is under the middle of every
/// block.
pub fn met(beats: f64, x: f32) -> f64 {
    beats + (line::center(0.0) * f64::from(BAY) - f64::from(x)) / f64::from(PITCH)
}

/// A repeatable random number in 0–1.
pub(super) fn noise(seed: u32, stream: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ stream.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// How something wanders smoothly within the unit cube and tumbles about: the part of it that stays the same.
#[derive(Clone, Copy)]
pub(super) struct Restless {
    /// Two waves per axis, with periods that never line up: how often they swing in a beat, and where they begin.
    rates: [Vec3A; 2],
    phases: [Vec3A; 2],
    /// Turns the axis that it tumbles about upright.
    across: Quat,
    spin: f32,
    turned: f32,
}

impl Restless {
    pub(super) fn new(seed: u32) -> Self {
        let each = |stream: u32| Vec3A::from_array([0, 1, 2].map(|axis| noise(seed, stream + 4 * axis)));
        // A long molecule turns about an axis across it.
        let axis = Vec3::from_array([60, 61, 62].map(|stream| noise(seed, stream) - 0.5)).normalize_or(Vec3::Z);
        Self {
            rates: [0.14 + 0.24 * each(40), 2.1 * (0.14 + 0.24 * each(41))],
            phases: [each(20), each(21)],
            across: Quat::from_rotation_arc(Vec3::Z, axis),
            spin: 0.6 + 1.4 * noise(seed, 63),
            turned: TAU * noise(seed, 64),
        }
    }

    /// Where it is after so many beats, within the unit cube.
    pub(super) fn drift(&self, beats: f32) -> Vec3 {
        let [slow, quick] = [0, 1].map(|wave| swing(self.rates[wave] * beats + self.phases[wave]));
        (0.6 * slow + 0.4 * quick).into()
    }

    /// How it lies then.
    pub(super) fn tumble(&self, beats: f32) -> Quat {
        self.across * Quat::from_rotation_z(self.spin * beats + self.turned)
    }
}

/// See [`Restless::drift`].
pub(super) fn drift(seed: u32, beats: f32) -> Vec3 {
    Restless::new(seed).drift(beats)
}

/// See [`Restless::tumble`].
pub(super) fn tumble(seed: u32, beats: f32) -> Quat {
    Restless::new(seed).tumble(beats)
}

/// Swings between −1 and 1 once in every unit of `t`: much like a sine, but there are thousands to work out.
fn swing(t: Vec3A) -> Vec3A {
    let t = t - t.floor() - 0.5;
    16.0 * t * (0.5 - t.abs())
}

/// From `a` to `b`, always the same way round. (Taking the shorter way would flip things over whenever the other
/// way becomes the shorter one.)
fn blend(a: Quat, b: Quat, t: f32) -> Quat {
    Quat::from_vec4(Vec4::from(a).lerp(b.into(), t).normalize())
}

/// Turned about z, at `spot`.
fn turned(angle: f32, spot: Vec3) -> Affine3A {
    Affine3A::from_rotation_translation(Quat::from_rotation_z(angle), spot)
}

/// A box from `min` to `max`, as a pose for the unit cube.
pub(super) fn span(min: Vec3, max: Vec3) -> Affine3A {
    Affine3A::from_scale_rotation_translation(max - min, Quat::IDENTITY, 0.5 * (min + max))
}

/// The same for a part that stands free, with its size rounded to whole cells of the crystal. Otherwise its edges would cut
/// atoms in two. Not for walls: they have to meet.
fn crystal(min: Vec3, max: Vec3) -> Affine3A {
    let cells = Vec3::from(facet::periods());
    let half = 0.5 * ((max - min) / cells).round().max(Vec3::ONE) * cells;
    let middle = 0.5 * (min + max);
    span(middle - half, middle + half)
}

impl<'w> Painter<'w> {
    /// The nine mills behind a chamber of the last stage. `work` says what the chamber makes.
    pub(super) fn mills(
        &mut self,
        place: Place,
        stretch: f32,
        feeders: f32,
        cycles: f64,
        work: &dyn Fn(i64) -> Work<'w>,
    ) {
        let factory = self.factory;
        for hatch in 0..super::RATIO * super::RATIO {
            let bay = place.feeder(hatch).flattened(stretch);
            let row = Row { hatch, bay, near: self.eye.least.dissolution(feeders), feeders };
            let made = factory.feeder(hatch, cycles);
            // One works for the next lane.
            let wanted = hatch + usize::from(self.latches.lends(bay.number));
            let work = |block| factory.feeder_work(wanted, work, block, place.mirrored);
            let cut = self.cut(&bay);
            // Those that work together keep in step.
            let made = if cut.is_some() { factory.feeder(super::HERO, cycles) } else { made };
            self.mill(&row, cut, made, &work);
        }
    }

    /// One mill, which has made so many blocks; `work` says which. With a `cut`, it makes slots in them, or rails for that.
    pub(super) fn mill(&mut self, row: &Row, cut: Option<Cut>, made: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let make = Make::of(&work(made.floor() as i64));
        let make = cut.map_or(make, |cut| make.for_latches(cut));
        self.halls(row, make);
        if row.near >= 1.0 || !self.sees_mill(row) {
            return;
        }
        let is_front = !row.bay.is_behind;
        let beats = made * TIPS_PER_BLOCK as f64;
        let (number, layers, section, origin) = (row.bay.number, make.layers, 0, 0.0);
        let mill = Mill { row, beats, number, is_front, layers, cut, section, origin };
        match cut {
            Some(cut) => self.cut_blocks(&mill, cut, made, work),
            None => self.finished(&mill, made, work),
        }
        self.belt(&mill);
        self.sections(&mill);
        if cut == Some(Cut::Rails) {
            self.lent(&mill, made, work);
        } else {
            self.ends(&mill);
        }
        if let Some(cut) = cut {
            self.cut_tiles(&mill, cut);
            self.chain(&mill, cut, made);
            return;
        }
        self.tiles(&mill);
        self.faults(&mill);
        self.lofts(&mill, made, work);
    }

    /// All mills behind a chamber of the works that is too small for anyone to look into it. The feeders of each chamber
    /// hide those behind them, so only the ones in front count.
    pub(super) fn mills_afar(&mut self, stage: i32, place: Place, cycles: f64, work: &dyn Fn(i64) -> Work<'w>) {
        let (factory, last) = (self.factory, stage + 1 == self.stages);
        // Mills are long. What counts is where they come nearest to the eye, as in [`Self::mills`].
        let bays = self.width(stage, &place) / (super::RATIO as f32).powi(self.stages - stage);
        if afar::is_gone(bays) {
            // All of them make blocks for the same chamber, and most of those are of one kind.
            let make = Make::of(&work(cycles.floor() as i64));
            return self.rest_of(&place, 1.0, Some((make.paint, afar::tint(bays))));
        }
        for hatch in (0..super::RATIO).map(|row| row * super::RATIO + super::RATIO - 1) {
            let feeder = place.feeder(hatch);
            let (center, half) = feeder.bounds(self.far_end(stage + 1));
            if !self.eye.sees_long_box(center, half) {
                continue;
            }
            // The feeder itself is lost in haze, as it is at first when one comes nearer.
            let whole = Affine3A::from_scale(Vec3::new(1.0, HEIGHT, DEPTH));
            self.out.draw(self.kits.mill.slab, feeder.instance(slot::SHELL, whole).haze(1.0));
            let inner = factory.feeder(hatch, cycles);
            let work = |cycle| factory.feeder_work(hatch, work, cycle, place.mirrored);
            if last {
                let row = Row { hatch, bay: feeder, near: 1.0, feeders: bays };
                self.afar(&row, 1.0, Make::of(&work(inner.floor() as i64)));
            } else {
                self.mills_afar(stage + 1, feeder, inner, &work);
            }
        }
    }

    /// The sections of a mill that can be seen.
    fn sections(&mut self, mill: &Mill) {
        let [low, high] = self.in_sight(mill.row);
        let first = ((LAST - high) / SECTION).max(0.0) as usize;
        // What belongs to one ends before the first drum of the next.
        let end = |section: usize| FIRST + SECTION - SECTION * section as f32;
        for section in (first..mill.layers + CROWN).take_while(|section| end(*section) > low) {
            let mill = mill.section(section);
            self.drums(&mill);
            // Only carbon comes as a gas.
            if mill.is_front && section >= CROWN {
                self.reader(&mill);
                self.supply(&mill);
                self.sorting(&mill);
            }
        }
    }

    /// Whether anything in a mill is in view. Shadows stay in its own rooms: there are floors and walls between them.
    fn sees_mill(&self, row: &Row) -> bool {
        let half = 0.5 * Vec3::new(1.0 - BEGINNING / BAY, HEIGHT, DEPTH);
        let center = Vec3::X * (0.5 - half.x);
        self.eye.sees_long_box(row.bay.point(center), half * row.bay.axes().abs())
    }

    /// How far things at `x` in a mill have dissolved into haze, if there is anything left of them.
    fn misty(&self, row: &Row, x: f32) -> Option<f32> {
        let bay = row.bay(-x / BAY);
        let small = self.eye.least.dissolution(self.eye.pixels(bay.at, bay.scale));
        let (far, inside) = (small.max(faded(row, x)), ramp(0.0, 1.0, -x / BAY));
        let haze = row.near + (MIST * far - row.near) * inside;
        (haze < 1.0 && far * inside < 1.0).then_some(haze)
    }

    /// The stretch of a mill that can be seen, nm. If that is none of it, the end that is nearest to the picture.
    fn in_view(&self, row: &Row) -> [f32; 2] {
        let Place { at, scale, .. } = row.bay;
        // At the front of the bay, and at its back.
        let reach = self.eye.reach([0.5, -0.5].map(|side| at.z + side * scale * DEPTH));
        let place = |x: f32| (x - at.x) / row.bay.axes().x * BAY;
        let ends = reach.map(place);
        [ends[0].min(ends[1]), ends[0].max(ends[1])].map(|x| x.clamp(BEGINNING, HANDED_ON))
    }

    /// The same without what is lost in haze further on: the stretch in which there are things to draw one by one. The
    /// first bay never is: the chamber in front takes its blocks from there. See [`Self::misty`].
    fn in_sight(&self, row: &Row) -> [f32; 2] {
        let lost = -BAY * (FADE[1] - away(row));
        let [low, high] = self.in_view(row);
        [low.max(lost.min(-BAY)), high]
    }

    /// Where along the mill the middle of the picture is, at the depth of `at`.
    fn looks_at(&self, mill: &Mill, at: Vec3) -> f32 {
        let (ray, z) = (Vec3::from(self.eye.axes.z_axis), mill.point(at).z);
        let bay = mill.row.bay;
        (ray.x * z / ray.z.min(-1e-3) - bay.at.x) / bay.axes().x * BAY - mill.origin
    }

    /// How red a mill is with the heat of new bonds: the same everywhere. In diamond, heat gets from one drum to the next in
    /// less than a billionth of a second, and blocks take milliseconds. All of it flows to the far end of the mill, which is
    /// only about a degree cooler ([`apm_core::heat::Jacket::inside`]).
    fn warmth(&self) -> f32 {
        const RED: f32 = 0.35;
        RED * self.heat
    }

    /// The rooms that a mill stands in.
    fn halls(&mut self, row: &Row, make: Make) {
        self.shutter(row);
        let fixtures = &self.kits.fixtures;
        let warmth = self.warmth();
        let [low, high] = self.in_view(row);
        let first = ((-0.5 * BAY - high).max(0.0) / BAY) as i32;
        let last = ((BAY - low) / BAY) as i32 + 1;
        let mut depths = std::iter::once(0).chain((first - 1).max(1)..=last);
        let lost = depths.find(|&depth| {
            let haze = match self.misty(row, -BAY * depth as f32) {
                Some(haze) => haze,
                None if depth == 0 => 1.0,
                None => return true,
            };
            let bay = Place { number: row.bay.number.wrapping_add(977 * depth as u32), ..row.bay(depth as f32) };
            let special = match make.cut {
                Some(cut) => latches::is_shaft(cut, depth).then(|| latches::shaft_room(cut, depth)),
                None => scrap::room(depth, row),
            };
            if let Some(shell) = special {
                self.shell(&bay, shell, haze, warmth);
                return false;
            }
            self.out.draw(fixtures.frame, bay.frame().haze(if depth == 0 { 0.0 } else { haze }).heat(warmth));
            if depth == 0 && make.cut == Some(Cut::Rails) {
                self.passage(&bay, haze, warmth);
                return false;
            }
            self.out.draw(fixtures.room, bay.instance(slot::SHELL, Affine3A::IDENTITY).haze(haze).heat(warmth));
            false
        });
        // What comes next: rooms that are lost in haze, or what is behind the inlet for the gas. The haze does not go from room
        // to room, but moves with the eye.
        if let Some(depth) = lost.or((!row.bay.mirrored).then_some(last + 1)).map(|depth| depth as f32) {
            self.afar(row, (FADE[1] - away(row)).clamp((depth - 1.0).max(0.0), depth), make);
        }
        if row.near < 1.0 {
            let table = Affine3A::from_translation(Vec3::ZERO);
            self.out.draw(fixtures.table, row.bay.instance(slot::TABLE, table).haze(row.near));
            let ledge = Affine3A::from_translation(Vec3::new(0.5, TABLE, 0.0));
            self.out.draw(fixtures.ledge, row.bay.instance(slot::LEDGE, ledge).haze(row.near));
        }
    }

    /// Draws a solid in a mill.
    fn solid(&mut self, mill: &Mill, mesh: MeshId, paint: Option<Paint>, number: u32, pose: Affine3A) {
        self.solid_like(mill, mesh, number, pose, |solid| paint.map_or(solid, |paint| solid.paint(paint)));
    }

    /// The same with a certain look.
    fn solid_like(
        &mut self,
        mill: &Mill,
        mesh: MeshId,
        number: u32,
        pose: Affine3A,
        look: impl Fn(Instance) -> Instance,
    ) {
        if let Some(haze) = self.misty(mill.row, mill.origin + pose.translation.x) {
            let number = mill.number.wrapping_mul(8191).wrapping_add(number);
            let solid = Instance::new(mill.put(pose)).tag(number).heat(self.warmth());
            self.out.draw(mesh, look(solid).haze(haze));
        }
    }

    /// Whether anything of a box in a mill is in the picture, `half` as large, with its middle at `at`.
    fn sees_around(&self, mill: &Mill, at: Vec3, half: Vec3) -> bool {
        self.eye.sees_box(mill.point(at), half * mill.row.bay.axes().abs() / BAY)
    }

    /// Pixels that a nanometre covers at `at`.
    fn sharpness(&self, mill: &Mill, at: Vec3) -> f32 {
        /// Of mills behind others there is little to see. They count as so much smaller.
        const BEHIND: f32 = 0.4;
        let size = if mill.is_front { 1.0 } else { BEHIND };
        self.eye.pixels(mill.point(at), size * mill.row.bay.scale / BAY)
    }

    /// Draws copies of a group of atoms, each with its number, where they are in view and big enough.
    fn group(
        &mut self,
        mill: &Mill,
        atoms: AtomsId,
        poses: impl IntoIterator<Item = (u32, Affine3A)>,
        jiggle: f32,
    ) {
        self.group_like(mill, atoms, poses, jiggle, |atoms| atoms);
    }

    /// The same with a certain look.
    fn group_like(
        &mut self,
        mill: &Mill,
        atoms: AtomsId,
        poses: impl IntoIterator<Item = (u32, Affine3A)>,
        jiggle: f32,
        look: impl Fn(Instance) -> Instance,
    ) {
        let radius = self.kits.reach[atoms.0 as usize] * mill.row.bay.scale / BAY;
        let first = mill.number.wrapping_mul(8191).wrapping_add(1009 * atoms.0);
        let place = mill.put(Affine3A::IDENTITY);
        // Gas has hardly anything to be warm with.
        let warmth = if jiggle == LOOSE { 0.0 } else { self.warmth() };
        let mut gathered = std::mem::take(&mut self.atoms);
        let copies = poses.into_iter().filter_map(|(number, local)| {
            let pose = place * local;
            if !self.eye.sees(pose.translation.into(), radius) {
                return None;
            }
            let haze = self.misty(mill.row, mill.origin + local.translation.x)?;
            Some(look(Instance::of_atoms(pose, jiggle, first.wrapping_add(number)).heat(warmth)).haze(haze))
        });
        gathered.add(&self.eye, atoms, copies);
        self.atoms = gathered;
    }

    /// Draws molecules, each with its number. How large depends on how many pixels a nanometre covers.
    fn molecules(&mut self, mill: &Mill, atoms: AtomsId, sharp: f32, poses: Vec<(u32, Affine3A)>) {
        let size = Vec3::splat(ramp(MOLECULES_FROM[0], MOLECULES_FROM[1], sharp).max(1e-3));
        let grown = poses.into_iter().map(|(number, pose)| (number, pose * Affine3A::from_scale(size)));
        self.group(mill, atoms, grown, LOOSE);
    }

    /// Draws a machine part: its atoms from near, and a solid of the same shape from afar.
    fn part_of_mill(&mut self, mill: &Mill, part: Part, number: u32, pose: Affine3A) {
        self.part_in(mill, part, None, number, pose);
    }

    /// The same in another paint.
    fn part_in(&mut self, mill: &Mill, part: Part, paint: Option<Paint>, number: u32, pose: Affine3A) {
        match self.sharpness(mill, pose.translation.into()) {
            sharp if sharp >= ATOMS_FROM => self.group_in(mill, part.atoms, paint, number, pose),
            sharp => self.solid(mill, part.meshes[roughness(sharp)], paint, number, pose),
        }
    }

    /// The atoms of a part, all but the hydrogen in this paint, if there is one.
    fn group_in(&mut self, mill: &Mill, atoms: AtomsId, paint: Option<Paint>, number: u32, pose: Affine3A) {
        self.group_like(mill, atoms, [(number, pose)], SOLID, |atoms| {
            paint.map_or(atoms, |paint| atoms.paint(paint))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long a loaded tool has to hold its molecule counts on this.
    #[test]
    fn the_first_taker_is_where_the_sums_have_it() {
        let turn = f64::from((TAKEN[0] - LOADED) / TIPS as f32);
        assert!((turn - apm_core::mill::TO_TAKER).abs() < 1e-6, "{turn} of a turn");
    }

    /// The sums about heat count on a belt of a certain length.
    #[test]
    fn the_belt_is_as_long_as_in_the_sums() {
        let nanometres = f64::from(END - BEGINNING);
        assert!((nanometres * 1e-9 / apm_core::mill::BELT - 1.0).abs() < 0.03, "{nanometres} nm");
    }
}
