//! What becomes of the hydrogens of acetylene. A tool has taken up the whole molecule. On its way to the block, it passes two
//! wheels with takers, and each fetches one hydrogen. On the other side of the wheel, a germanium atom loosens the grip of
//! the taker, and that puts its hydrogen on a crystal of germanium. A chain carries the crystals through the back wall, to
//! where it is so hot that the hydrogen leaves as a gas, and brings them back empty. On its way, it passes the drums that close
//! the tops of blocks: their tools take what hydrogen they need from full crystals.
//!
//! The atoms are in [`crate::takers`].

use apm_geom::mill::{DUCT, LONG, ROW, ROWS, TAKERS, TAKING, TALL, leaning, rows};

use super::{
    drums::Drum,
    gas::{BONDS, Roller, bound, seed},
    *,
};
use crate::{
    ease::{smoother, window},
    takers::{APART, ASIDE, DEEP, FACE, FETCHED, FETCHES, Load, PLACES, Taker, place},
};

/// Beats before and after a hydrogen gets to a crystal in which it goes over.
const HOPS: f32 = 0.06;
/// Beats before and after that in which the germanium comes and goes.
const LOOSENS: [f32; 2] = [0.3, 0.75];
/// Beats after that in which the chain moves on.
const MOVES: [f32; 2] = [0.30, 0.85];
/// The links of the chain, each with a crystal for one row of takers: how thick and how wide they are.
const LINK: [f32; 2] = [0.34, 0.55];
/// How far a link is behind the crystal on it, and what holds the chain behind the links.
const BEHIND: f32 = 0.05;
const PLATE: f32 = 0.25;
/// Where the chain turns: how far it is there from the middle of the mill, and half the way between its two tracks.
const FRONT: f32 = LONG + 0.9;
const TURN: f32 = 1.05;
/// The walls beside the wheel above a drum, seen from the axis of that: from where to where they are, and how far down they
/// reach.
const SCREENS: [[f32; 3]; 2] = [[-3.95, -3.65, DUCT[0] - DUCT[1]], [2.35, 2.60, DRUMS + 3.7]];
/// How far to the left of a drum the floor of the duct ends.
pub(super) const BESIDE: f32 = -SCREENS[0][0];
/// Beats after a tool has lost its second hydrogen until its pair has come to rest.
pub(super) const SETTLED: f32 = 0.4;
/// Where the back wall is, as far as things in the mill are concerned.
const WALL_AT: f32 = 0.8 - 0.5 * DEPTH * BAY;

/// The wheel that fetches the first hydrogens of what a drum carries, or the second.
struct Wheel {
    axis: Vec3,
    /// Angle at which its takers meet the tools, seen from its axis.
    meeting: f32,
    chain: Chain,
}

/// A chain with crystals, to the left of something that turns: a wheel that fills them, or a drum that empties them.
pub(super) struct Chain {
    /// The middle of the face of the crystal for the row through the middle, when its first pair is at work.
    face: Vec3,
    /// Beats until what turns gets there, how far it is from its axis then, and by which angle it turns in a beat.
    after: f32,
    far: f32,
    step: f32,
    is_emptied: bool,
}

impl Wheel {
    fn new(drum: &Drum, which: usize, hand: Hand) -> Self {
        let turn = TAKEN[which] * STEP;
        let goal = Load::goal(which, hand);
        let seen = goal - Vec3::Y * (DRUM + FETCHES + TAKING);
        let meeting = turn + 0.5 * PI;
        let axis = drum.axis + Quat::from_rotation_z(turn) * seen;
        Self {
            axis,
            meeting,
            chain: Chain {
                face: axis + Vec3::new(-FACE, 0.0, ASIDE - place(0).z),
                after: (meeting - PI) / ROLL_STEP,
                far: FACE - place(0).x,
                step: ROLL_STEP,
                is_emptied: false,
            },
        }
    }
    /// How a taker is turned so many beats after it met a tool.
    fn turned(&self, beats: f32) -> Affine3A {
        turned(self.meeting - beats * ROLL_STEP, self.axis)
    }
}

impl Chain {
    /// The one from which the tools of a drum fetch hydrogen: full crystals, on their way to where it is hot. The tools come
    /// down past them.
    pub(super) fn beside(drum: &Drum) -> Self {
        let face = drum.axis - Vec3::new(DRUM + FETCHED, 0.0, place(0).z);
        Self { face, after: 0.0, far: DRUM, step: -STEP, is_emptied: true }
    }
    /// Beats until a taker or a tool is at this place of a crystal.
    fn until(&self, place: Vec3) -> f32 {
        self.after + (place.y / self.far).asin() / self.step
    }
    /// Beats until the one with this number has done its work there, if that is how it is counted by what it does to blocks.
    pub(super) fn done(&self, step: &Step, tool: i64) -> f32 {
        self.until(at_work(worked(step, tool) - 1)) + HOPS
    }
    /// How many places on the crystals have been filled or emptied, counted from some beginning on, and how far the chain has
    /// moved, so many beats after a taker met the tool that has this number the next time, or after that tool was there.
    fn moves(&self, step: &Step, tool: i64, since: f32) -> (i64, f64) {
        let there = since - self.after;
        // The latest taker that got to the crystal, and the ones before and after it.
        let (latest, ago) = (tool + there.floor() as i64, there.rem_euclid(1.0));
        let [before, now, then] = [-1, 0, 1].map(|n| worked(step, latest + n));
        let is_over = |places: i64, beats: f32| beats > self.until(at_work(places - 1)) - self.after + HOPS;
        let filled = if now > before && !is_over(now, ago) {
            before
        } else if then > now && is_over(then, ago - 1.0) {
            then
        } else {
            now
        };
        let [from, to] = [now, then].map(|places| moved(places - 1));
        (filled, from + (to - from) * f64::from(ramp(MOVES[0], MOVES[1], ago)))
    }
}

/// How many of the tools up to the one with this number had something to do, from some beginning on.
fn worked(step: &Step, tool: i64) -> i64 {
    let period = TIPS_PER_BLOCK as i64;
    let within = |last: i64| (0..=last).filter(|tool| has_work(step, *tool)).count() as i64;
    tool.div_euclid(period) * within(period - 1) + within(tool.rem_euclid(period))
}

/// The place on a crystal that is filled as number so many, counted from some beginning on.
fn at_work(filling: i64) -> Vec3 {
    place(filling.rem_euclid(PLACES as i64) as usize)
}

/// How far the chain has moved when the place with this number is filled, counted from some beginning on.
fn moved(filling: i64) -> f64 {
    let (crystal, place) = (filling.div_euclid(PLACES as i64), filling.rem_euclid(PLACES as i64));
    f64::from(ROW) * (ROWS as i64 * crystal) as f64 + f64::from(APART) * (place / 2) as f64
}

/// A link of the chain that is so far along it, counted from the middle of the mill: how it lies, seen from the track where
/// it meets the takers. Behind the front, it goes back below.
fn link_at(along: f32) -> Affine3A {
    let beyond = along - FRONT;
    if beyond <= 0.0 {
        return Affine3A::from_translation(Vec3::Z * along);
    }
    let angle = (beyond / TURN).min(PI);
    let back = (beyond - PI * TURN).max(0.0);
    let at = Vec3::new(0.0, TURN * (angle.cos() - 1.0), FRONT + TURN * angle.sin() - back);
    Affine3A::from_rotation_translation(Quat::from_rotation_x(angle), at)
}

impl Painter<'_> {
    /// Both wheels of a drum, and what belongs to them.
    pub(super) fn takers(&mut self, mill: &Mill, drum: &Drum) {
        for which in 0..TAKEN.len() {
            let wheel = Wheel::new(drum, which, mill.hand());
            self.wheel(mill, drum, &wheel, which);
        }
        self.loads(mill, drum);
        // Takers would grip acetylene. So two walls keep it away from the wheel above the drum. One in front of it is cut away,
        // like that of the whole mill.
        for (n, [from, to, low]) in SCREENS.into_iter().enumerate() {
            let low = Vec3::new(drum.axis.x + from, low, WALL_AT);
            let high = Vec3::new(drum.axis.x + to, TALL, FRONT + TURN + 1.0);
            self.wall(mill, 60_000 + 2 * drum.number() + n as u32, Paint::Ivory, [low, high]);
        }
    }

    fn wheel(&mut self, mill: &Mill, drum: &Drum, wheel: &Wheel, which: usize) {
        let kit = self.kits.mill;
        let number = 100_000 + 1000 * (10 * drum.number() + which as u32);
        // Counted by the tools that the takers meet.
        let (tool, since) = mill.meets(drum.step, drum.axis.x + TAKEN[which] * PITCH);
        let turn = (tool.rem_euclid(TAKERS as i64) as f32 + since) * ROLL_STEP;
        self.part_of_mill(mill, kit.hub, number, turned(wheel.meeting - turn, wheel.axis));
        self.bearing(mill, drum, wheel.axis, 2 + which as u32);

        let sharp = self.sharpness(mill, wheel.axis);
        let moves = wheel.chain.moves(drum.step, next_time(tool), since);
        self.crystals(mill, &wheel.chain, number, sharp, moves);
        if sharp < ATOMS_FROM {
            return;
        }
        for n in 0..TAKERS as i64 {
            let beats = since + n as f32;
            let count = next_time(tool - n);
            let place = at_work(worked(drum.step, count) - 1);
            let hop = wheel.chain.until(place);
            let [near, far] = LOOSENS;
            let taker = Taker::new(window(
                wheel.chain.after - far,
                wheel.chain.after - near,
                wheel.chain.after + near,
                wheel.chain.after + far,
                beats,
            ));
            let pose = wheel.turned(beats);
            let tag = number + 100 * count.rem_euclid(TAKERS as i64) as u32;
            for (row, z) in rows().enumerate() {
                let (tag, pose) = (tag + row as u32, Affine3A::from_translation(Vec3::Z * z) * pose);
                self.group(mill, kit.takers.post, [(tag, pose * taker.post)], SOLID);
                self.group(mill, kit.takers.arm, [(tag, pose * taker.arm)], SOLID);
                self.rod(mill, taker.stem().map(|at| pose.transform_point3(at)), 0.22, tag + 20);
                let single = |at: Vec3| Affine3A::from_translation(pose.transform_point3(at));
                let carbon = [0, 1].map(|n| (tag + 40 + 20 * n as u32, single(taker.carbon[n])));
                self.group(mill, kit.takers.carbon[1], carbon, SOLID);
                if (0.0..hop + HOPS).contains(&beats) && mill.has_work(drum.step, count, row) {
                    let held = pose.transform_point3(taker.hydrogen);
                    let face = wheel.chain.face + Vec3::Z * z;
                    // The chain has brought the pair to where the taker is.
                    let given = face + self::place(0) + (place - self::place(0)).with_z(0.0);
                    let at = held.lerp(given, smoother((beats - hop + HOPS) / (2.0 * HOPS)));
                    self.group(mill, kit.hydrogen, [(tag + 80, Affine3A::from_translation(at))], SOLID);
                }
            }
        }
    }

    /// The chain beside a drum that closes the top of blocks, `since` beats after the tool with this number was there.
    pub(super) fn full_chain(&mut self, mill: &Mill, drum: &Drum, chain: &Chain, tool: i64, since: f32) {
        let sharp = self.sharpness(mill, chain.face);
        self.crystals(mill, chain, 100_000 + 10_000 * drum.number(), sharp, chain.moves(drum.step, tool, since));
    }

    /// A chain with its crystals, when so many places have been filled or emptied, and it has moved by `gone`.
    fn crystals(&mut self, mill: &Mill, chain: &Chain, number: u32, sharp: f32, (done, gone): (i64, f64)) {
        let kit = self.kits.mill;
        let face = chain.face;
        let back = face.x - DEEP - BEHIND - LINK[0];
        let (high, low) = (face.y + 0.5 * LINK[1], face.y - 2.0 * TURN - 0.5 * LINK[1]);
        // From far away, the wheel hides it.
        if sharp < ROUGH_BELOW[1] {
            return;
        }
        let plate = [Vec3::new(back - 0.05 - PLATE, low, WALL_AT), Vec3::new(back - 0.05, high, FRONT)];
        self.wall(mill, number + 990, Paint::Ivory, plate);
        // Where it goes through the wall.
        let slot = [
            Vec3::new(back - 0.4, low - 0.4, WALL_AT - 0.12),
            Vec3::new(face.x + 0.5, high + 0.4, WALL_AT + 0.12),
        ];
        self.wall(mill, number + 991, Paint::Slate, slot);
        if sharp < ATOMS_FROM {
            for (n, y) in [face.y, face.y - 2.0 * TURN].into_iter().enumerate() {
                let half = 0.5 * LINK[1];
                let track = [Vec3::new(back, y - half, WALL_AT), Vec3::new(face.x, y + half, FRONT + 0.5 * TURN)];
                self.wall(mill, number + 992 + n as u32, Paint::Germanium, track);
            }
            return;
        }
        let middle = Vec3::new(back + 0.5 * LINK[0], face.y - TURN, FRONT);
        let turn = (gone / f64::from(TURN)).rem_euclid(f64::from(TAU)) as f32;
        let sprocket = Affine3A::from_rotation_translation(Quat::from_rotation_x(turn), middle);
        self.part_of_mill(mill, kit.sprocket, number + 994, sprocket);

        // Links are numbered along the chain. Those with a number from 0 on are the ones at work when nothing is filled yet.
        let first = rows().next().expect("there are rows") + face.z;
        let along = |link: i64| ((link as f64 * f64::from(ROW)) - gone) as f32 + first;
        let begin = ((f64::from(WALL_AT - first) - 0.8 + gone) / f64::from(ROW)).ceil() as i64;
        let long = 2.0 * (FRONT - WALL_AT) + PI * TURN + 1.6;
        let count = (long / ROW) as i64;
        for link in begin..begin + count {
            let pose = Affine3A::from_translation(face.with_z(0.0)) * link_at(along(link));
            // As many as there are rows are at work at the same time.
            let before = link.div_euclid(ROWS as i64) * PLACES as i64;
            let places = (done - before).clamp(0, PLACES as i64) as usize;
            let tag = number + 700 + link.rem_euclid(97) as u32;
            self.group(mill, kit.takers.crystal[usize::from(chain.is_emptied)][places], [(tag, pose)], SOLID);
            // Shorter than their share, so that their corners pass each other where the chain turns.
            let size = Vec3::new(LINK[0], LINK[1], ROW - 0.18);
            let body = Affine3A::from_scale_rotation_translation(
                size,
                Quat::IDENTITY,
                Vec3::X * (back + 0.5 * LINK[0] - face.x),
            );
            self.solid(mill, kit.slab, Some(Paint::Slate), tag + 100, pose * body);
        }
    }

    /// What the tools of a drum carry, from when they are loaded to when only the pair is left.
    fn loads(&mut self, mill: &Mill, drum: &Drum) {
        let sharp = self.sharpness(mill, drum.axis);
        if sharp <= MOLECULES_FROM[0] {
            return;
        }
        let kit = self.kits.mill;
        let hand = mill.hand();
        let roller = Roller::of(drum);
        let (met, since) = mill.meets(drum.step, drum.axis.x);
        let [mut carbon, mut hydrogen] = [Vec::new(), Vec::new()];
        for n in 0..TIPS as i64 {
            let ago = since + n as f32;
            if !(LOADED - BONDS..TAKEN[1] + SETTLED).contains(&ago) {
                continue;
            }
            let count = next_time(met - n);
            let pose = leaning((ago - TIPS as f32) * STEP, 0.0);
            let load = Load::after(TAKEN.map(|taken| ago - taken), hand);
            // On its way from the pocket.
            let bonds = smoother((ago - LOADED + BONDS) / (2.0 * BONDS));
            for (row, z) in rows().enumerate().filter(|(row, _)| mill.has_work(drum.step, count, *row)) {
                let shift = Affine3A::from_translation(drum.axis + Vec3::Z * z);
                let pocket = bound(&roller, row, ago - LOADED, 0, 0.0, hand);
                let tag = 1_000_000 + 4 * seed(count, row as i64, drum.number() as usize);
                let place = |at: Vec3, along: f32| {
                    let held = pocket.transform_point3(Vec3::X * along);
                    Affine3A::from_translation(held.lerp((shift * pose).transform_point3(at), bonds))
                };
                for (n, side) in [(0, 1.0), (1, -1.0)] {
                    carbon.push((tag + n, place(load.carbon[n as usize], side * 0.0601)));
                    hydrogen.extend(load.hydrogen[n as usize].map(|at| (tag + 2 + n, place(at, side * 0.1664))));
                }
            }
        }
        self.molecules(mill, kit.takers.carbon[0], sharp, carbon);
        self.molecules(mill, kit.hydrogen, sharp, hydrogen);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layer::Layer;

    /// Both wheels of a drum of the last layer, for each way round.
    fn wheels(layer: &Layer) -> Vec<(&Step, Wheel)> {
        let steps = layer.steps(sights::LAYING).filter(|(_, step)| step.deed == Deed::Lay);
        let drums = steps.map(|(index, step)| Drum::new(index, step)).step_by(7);
        drums
            .flat_map(|drum| {
                let both = Hand::BOTH.into_iter().flat_map(|hand| [0, 1].map(|which| (hand, which)));
                both.map(move |(hand, which)| (drum.step, Wheel::new(&drum, which, hand)))
            })
            .collect()
    }

    /// Every hydrogen gets to its place, one after the other, and the chain never moves while one is on its way. And so it is where
    /// the crystals are emptied.
    #[test]
    fn crystals_fill_up_place_by_place() {
        const EVERY: f32 = 0.01;
        let layer = Layer::planned();
        let filled = wheels(&layer).into_iter().map(|(step, wheel)| (step, wheel.chain));
        let emptied =
            layer.steps(0).map(|(index, step)| (step, Chain::beside(&Drum::new(index, step)))).step_by(9);
        for (step, chain) in filled.chain(emptied) {
            let mut last: Option<(i64, f64)> = None;
            for tick in 0..6000 {
                let beats = 300.0 + tick as f32 * EVERY;
                let (tool, since) = (beats.floor() as i64, beats.fract());
                let (filled, gone) = chain.moves(step, tool, since);
                if let Some((before, was)) = last {
                    assert!((0..=1).contains(&(filled - before)), "{before} {filled} at {beats}");
                    assert!((0.0..1.0).contains(&(gone - was)), "it jumps by {} at {beats}", gone - was);
                }
                for n in 0..TAKERS as i64 {
                    let place = at_work(worked(step, tool - n) - 1);
                    let left = chain.until(place) - since - n as f32;
                    if has_work(step, tool - n) && left.abs() < HOPS {
                        let ready = moved(worked(step, tool - n) - 1);
                        assert!((gone - ready).abs() < 1e-3, "{gone} instead of {ready} at {beats}");
                    }
                }
                last = Some((filled, gone));
            }
            let (filled, _) = last.expect("it ran");
            assert!((worked(step, 354) - filled).abs() < 8, "{filled} of {}", worked(step, 354));
        }
    }

    /// Wheels, chains and walls stay clear of the blocks, of what turns beside them, and of the ceiling.
    #[test]
    fn wheels_have_room() {
        const REACH: f32 = crate::takers::HOLDS + 0.1;
        let layer = Layer::planned();
        let step = layer.steps(sights::LAYING).next().expect("there are steps").1;
        let drum = Drum::new(0, step);
        let roller = Roller::of(&drum).axis;
        for hand in Hand::BOTH {
            let [above, beside] = [0, 1].map(|which| Wheel::new(&drum, which, hand).axis - drum.axis);
            assert!(TALL - drum.axis.y - above.y > REACH);
            assert!(DUCT[0] - DUCT[1] - drum.axis.y - beside.y > REACH);
            assert!((above - beside).truncate().length() > 2.0 * REACH);
            assert!(
                (above + drum.axis - roller).truncate().length() > REACH + ROLL + SCREENS[1][1] - SCREENS[1][0]
            );
            // The chain beside a drum hangs down behind its wheel.
            let low = beside.y + drum.axis.y - 2.0 * TURN - 0.45;
            assert!(low > SURFACE + SUNK + 0.1, "{low}");
            let far = beside.x - FACE - DEEP - BEHIND - LINK[0] - 0.05 - PLATE;
            assert!(far - (roller.x - drum.axis.x - GAP) > ROLL + 0.3, "{far}");
        }
        for step in &layer.pass(0).steps {
            let drum = Drum::new(0, step);
            let face = Chain::beside(&drum).face;
            let low = face.y - 2.0 * TURN - 0.45;
            assert!(low > SURFACE + step.at.y + SUNK + 0.1, "{low}");
            // Where the hydrogen is on the crystal and then on the tool.
            let goes = drum.axis.x - DRUM - (face.x + place(0).x);
            assert!((0.05..0.08).contains(&goes), "{goes}");
        }
    }

    /// Each taker comes as close to its hydrogen as in the trials, from outside.
    #[test]
    fn takers_meet_the_hydrogens() {
        let layer = Layer::planned();
        let step = layer.steps(sights::LAYING).next().expect("there are steps").1;
        let drum = Drum::new(0, step);
        for (hand, which) in Hand::BOTH.into_iter().flat_map(|hand| [(hand, 0), (hand, 1)]) {
            let wheel = Wheel::new(&drum, which, hand);
            let tool = leaning((TAKEN[which] - TIPS as f32) * STEP, 0.0);
            let goal = drum.axis + tool.transform_point3(Load::goal(which, hand));
            let taker = Taker::new(0.0);
            let [_, last] = taker.carbon.map(|at| wheel.turned(0.0).transform_point3(at));
            assert!((goal.distance(last) - FETCHES).abs() < 1e-3, "{}", goal.distance(last));
        }
    }
}
