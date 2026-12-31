//! Mills that are too small or too far away for their parts to be told apart: one long shape for each thing that runs
//! through all of a mill, in its place and its colour.

use apm_geom::{machines::WALL, mill::DUCT};

use super::*;

/// How far things dissolve into haze before these shapes take over from them, and how far the shapes do themselves.
pub(super) const MIST: f32 = 0.4;
/// How many pixels long a bay is where even these shapes begin to dissolve, and where nothing is left of them. Closer lines
/// would make patterns that are not there.
const DISSOLVED: [f32; 2] = [20.0, 12.0];
/// From there on, the colour of the blocks is left, so clearly at first, and nothing where a bay is so many pixels long.
const TINT: f32 = 0.45;
const COLOURLESS: f32 = 2.0;

/// Whether these shapes stand for mills whose bays are so many pixels long: from where they begin to dissolve.
pub(crate) fn takes_over(bays: f32) -> bool {
    bays <= DISSOLVED[0]
}

/// Whether nothing is left of mills whose bays are so many pixels long.
pub(super) fn is_gone(bays: f32) -> bool {
    bays <= DISSOLVED[1]
}

/// How clearly the colour of the blocks shows in mills whose bays are so many pixels long.
pub(super) fn tint(bays: f32) -> f32 {
    TINT * ramp(COLOURLESS, DISSOLVED[1], bays)
}

/// What the blocks of a mill look like: their colour, and how many layers they get.
#[derive(Clone, Copy)]
pub(super) struct Make {
    pub paint: Paint,
    pub layers: usize,
    pub cut: Option<Cut>,
}

impl Make {
    /// What a mill makes that gets this `work`.
    pub(super) fn of(work: &Work) -> Self {
        match work {
            // Blocks are as thick as the places in the product that they are for. All in sight are for the same.
            Work::Cube { half, paint, .. } => {
                Self { paint: *paint, layers: (tall(*half) / LAYER).round() as usize, cut: None }
            }
            _ => Self { paint: Paint::Ivory, layers: LAYERS, cut: None },
        }
    }

    /// The same with slots, or rails for that.
    pub(super) fn for_latches(self, cut: Cut) -> Self {
        Self { paint: latches::paint(cut, self.paint), cut: Some(cut), ..self }
    }
}

impl Painter<'_> {
    /// How deep in haze, and how red, what is left of mills is whose bays are so many pixels long.
    fn left_of(&self, bays: f32) -> [f32; 2] {
        let [haze, warmth] = super::super::warm_haze(self.heat);
        [haze.min(1.0 - tint(bays)), warmth]
    }

    /// The mill in `row` from `depth` bays on, back to where it begins, and what is behind that.
    pub(super) fn afar(&mut self, row: &Row, depth: f32, make: Make) {
        let size = row.feeders;
        if is_gone(size) {
            return self.rest_of(&row.bay, depth, Some((make.paint, tint(size))));
        }
        let gone = ramp(DISSOLVED[0], DISSOLVED[1], size);
        self.rest(&row.bay, 0.5 - BEGINNING / BAY);
        let [low, high] = self.in_view(row);
        let (low, seen) = (low.max(BEGINNING), high);
        let high = seen.min((0.5 - depth) * BAY);
        if low >= high {
            return;
        }
        // They turn into what is left of them, and the bars in front of that come out at the same pace.
        self.bars(&row.bay, depth, gone);
        let [haze, warmth] = {
            let (now, then) = ([MIST, self.warmth()], self.left_of(size));
            [0, 1].map(|n| now[n] + (then[n] - now[n]) * gone)
        };
        let mesh = self.kits.mill.slab;
        // Blocks are gone when their middles are, so here they begin where the last of them ends.
        let ahead = (high + blocks::HALF.x).min(seen);
        let (tall, deep) = (0.5 * HEIGHT * BAY, 0.5 * DEPTH * BAY);
        // At this size, outlines are all that is left to see, and haze alone does not hide them. So a cover that looks like what
        // takes their place comes down in front of them.
        if gone > 0.0 {
            let [haze, warmth] = self.left_of(size);
            let front = deep + 0.25 * super::super::STANDS_OUT * BAY;
            let corners = [Vec3::new(low, tall - 2.0 * tall * gone, -deep), Vec3::new(ahead, tall, front)];
            let [from, to] = corners.map(|corner| corner / BAY);
            let cover = row.bay.instance(slot::AFAR, span(from, to)).paint(make.paint);
            self.out.draw(mesh, cover.haze(haze).heat(warmth));
        }
        let mut long = |[from, to]: [f32; 2], [bottom, top]: [f32; 2], [back, front]: [f32; 2], paint| {
            let (from, to) = (from.max(low), to.min(ahead));
            if from < to && bottom < top {
                let size = BAY.recip();
                let shape = span(Vec3::new(from, bottom, back) * size, Vec3::new(to, top, front) * size);
                let solid = row.bay.instance(slot::AFAR, shape).paint(paint).haze(haze).heat(warmth);
                self.out.draw(mesh, solid);
            }
        };
        let all = [BEGINNING, high];
        // There are no drums where blocks come down to the table.
        let drums = [BEGINNING, high.min(LAST + 0.5 * GAP)];
        // The wall behind, the ceiling, the floor, the drums, and the duct above them. They are a hair thicker than those of the
        // rooms, which would show through.
        let wall = WALL * BAY + 0.05;
        long(all, [-tall, tall], [-deep, wall - deep], Paint::Wall);
        long(all, [tall - wall, tall], [-deep, deep], Paint::Slate);
        long(all, [-tall, FLOOR - 1.4], [-deep, deep], Paint::Ivory);
        long(drums, [DRUMS - 0.6 * DRUM, DRUMS + 0.6 * DRUM], [-6.0, 6.0], Paint::Mustard);
        long(drums, [DUCT[0] - DUCT[1], DUCT[0] + DUCT[1]], [-deep, deep - 1.0], Paint::Ivory);
        // The blocks: a layer thinner in every section. Several share a shape while that is less than a pixel.
        let several = (BAY / (LAYER * size)).ceil() as usize;
        let end = |section: usize| LAST - SECTION * section as f32;
        // A hair larger than each of them, so that no two faces are in the same place.
        let across = blocks::HALF.y + 0.05;
        // The same ones share it wherever the picture ends.
        let nearest = ((LAST - high) / SECTION).max(0.0) as usize / several * several;
        let sections = make.layers + CROWN;
        for section in (nearest..sections).step_by(several).take_while(|section| end(*section) > low) {
            let next = (section + several).min(sections);
            // Nothing is added where hydrogen is given.
            let layers = (sections - (section + next).div_ceil(2)).min(make.layers);
            let ends = [LAST - SECTION * next as f32, end(section)];
            long(ends, [WORK - layers as f32 * LAYER, WORK + RIM + 0.05], [-across, across], make.paint);
        }
        // From the last drum on, they come down, and go on along the table. Rails do not get that far.
        const PIECES: usize = 6;
        let [from, to] = blocks::LEVEL;
        let last = latches::belt_ends(make.cut).map_or(ahead, |end| end.min(ahead));
        let step = |piece: usize| from + (to - from) * piece as f32 / PIECES as f32;
        let tall = make.layers as f32 * LAYER + RIM + 0.05;
        let mut lie = |from: f32, to: f32| {
            let bottom = blocks::level(make.layers, 0.5 * (from + to)).0;
            long([from, to.min(last)], [bottom, bottom + tall], [-across, across], make.paint);
        };
        lie(LAST, from);
        (0..PIECES).for_each(|piece| lie(step(piece), step(piece + 1)));
        lie(to, last.max(to));
    }
}
