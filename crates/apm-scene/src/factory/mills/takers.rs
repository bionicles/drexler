//! What becomes of the hydrogens of acetylene. A tool has taken up the whole molecule. On its way to the block, it passes two
//! wheels with takers, and each fetches one hydrogen. On the other side of the wheel, a germanium atom loosens the grip of
//! the taker, and that puts its hydrogen on a crystal of germanium. A chain carries the crystals through the back wall, where they
//! hand it on: it leaves as a gas in a hot room far behind (see `exhaust` in `apm-core`). On its way, the chain passes the wheels that close
//! the tops of blocks: their takers fetch what hydrogen they need from full crystals. Above the block, germanium loosens that, too.
//!
//! The atoms are in [`crate::takers`].

use apm_geom::mill::{DUCT, LONG, ROW, ROWS, TAKERS, TAKING, TALL, rows, tool_at};

use super::{
    drums::Drum,
    gas::{BONDS, Roller, bound, seed},
    *,
};
use crate::{
    ease::{smoother, window},
    takers::{APART, ASIDE, DEEP, FACE, FETCHED, FETCHES, HOLDS, Load, OVER, PLACES, Taker, place},
};

/// Beats before and after a hydrogen gets to a crystal in which it goes over.
const HOPS: f32 = 0.06;
/// Beats before and after that in which the germanium comes and goes.
const LOOSENS: [f32; 2] = [0.3, 0.75];
/// Beats from the block until a taker that closes tops is at the crystals again: three quarters round, on the upstream side.
const AGAIN: f32 = 0.75 * TAKERS as f32;
/// Beats after that in which the chain moves on.
const MOVES: [f32; 2] = [0.30, 0.85];
/// The links of the chain, each with a crystal for one row of takers: how thick and how wide they are.
const LINK: [f32; 2] = [0.34, 0.55];
/// How far a link is behind the crystal on it, and what holds the chain behind the links.
const BEHIND: f32 = 0.05;
const PLATE: f32 = 0.25;
/// Where the chain turns: how far it is there from the middle of the mill, and half the way between its two tracks.
const FRONT: f32 = LONG + 0.9;
const TURN: f32 = 0.98;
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
    /// How far its takers lean along its axis there, in line with the bond that they break.
    leans: f32,
    chain: Chain,
}

/// A chain with crystals, to the left of a wheel that fills or empties them.
pub(super) struct Chain {
    /// The middle of the face of the crystal for the row through the middle, when its first pair is at work.
    face: Vec3,
    /// Beats until what turns gets there, how far it is from its axis then, and by which angle it turns in a beat.
    after: f32,
    far: f32,
    step: f32,
    is_emptied: bool,
    /// Where its way back is: 1 above, and −1 below.
    back: f32,
}

impl Wheel {
    fn new(drum: &Drum, which: usize, hand: Hand) -> Self {
        let turn = TAKEN[which] * STEP;
        let [goal, carbon] = Load::goal(which, hand);
        let bond = goal - carbon;
        let seen = goal - Vec3::Y * (DRUM + FETCHES + TAKING);
        let meeting = turn + 0.5 * PI;
        let axis = drum.axis + Quat::from_rotation_z(turn) * seen;
        Self {
            axis,
            meeting,
            leans: f32::atan2(bond.z, -bond.y),
            chain: Chain {
                face: axis + Vec3::new(-FACE, 0.0, ASIDE - place(0).z),
                after: (meeting - PI) / ROLL_STEP,
                far: FACE - place(0).x,
                step: ROLL_STEP,
                is_emptied: false,
                back: -1.0,
            },
        }
    }
    /// How a taker is turned so many beats after it met a tool. While it is there, it leans, and that about the end that reaches for the
    /// hydrogen.
    fn turned(&self, beats: f32) -> Affine3A {
        /// Beats before and after they meet in which it straightens up.
        const LEANS: [f32; 2] = [0.3, 0.7];
        let since = beats.min(TAKERS as f32 - beats).abs();
        let leans = self.leans * (1.0 - ramp(LEANS[0], LEANS[1], since));
        let end = Vec3::X * (TAKING + FETCHES);
        let lean = Affine3A::from_rotation_translation(Quat::from_rotation_y(leans), end)
            * Affine3A::from_translation(-end);
        turned(self.meeting - beats * ROLL_STEP, self.axis) * lean
    }
}

impl Chain {
    /// The one beside a wheel that serves the block. If that gives hydrogen, its takers fetch it from full crystals, on their way
    /// out. The takers come down past them.
    fn beside(wheel: &Drum) -> Self {
        if wheel.step.deed == Deed::Give {
            let face = wheel.axis - Vec3::new(HOLDS + FETCHED, 0.0, place(0).z);
            return Self { face, after: 0.0, far: HOLDS, step: -ROLL_STEP, is_emptied: true, back: 1.0 };
        }
        let face = wheel.axis + Vec3::new(-FACE, 0.0, ASIDE - place(0).z);
        Self { face, after: 0.0, far: FACE - place(0).x, step: -ROLL_STEP, is_emptied: false, back: 1.0 }
    }
    /// Beats until a taker is at this place of a crystal.
    fn until(&self, place: Vec3) -> f32 {
        self.after + (place.y / self.far).asin() / self.step
    }
    /// Beats until the one with this number has done its work there, if that is how it is counted by what it does to blocks.
    fn done(&self, step: &Step, tool: i64) -> f32 {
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
/// it meets the takers. Behind the front, it goes `back` above or below.
fn link_at(along: f32, back: f32) -> Affine3A {
    let beyond = along - FRONT;
    if beyond <= 0.0 {
        return Affine3A::from_translation(Vec3::Z * along);
    }
    let angle = (beyond / TURN).min(PI);
    let gone = (beyond - PI * TURN).max(0.0);
    let at = Vec3::new(0.0, back * TURN * (1.0 - angle.cos()), FRONT + TURN * angle.sin() - gone);
    Affine3A::from_rotation_translation(Quat::from_rotation_x(-back * angle), at)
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
                self.taker(mill, &taker, pose, tag);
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

    /// A wheel whose takers serve the block. They fetch hydrogens from where new atoms are to go, and put them on the crystals of a chain,
    /// or fetch some from there, and cover new atoms with them.
    pub(super) fn serving(&mut self, mill: &Mill, wheel: &Drum) {
        let number = 100_000 + 10_000 * wheel.number();
        // Counted by the places on the block that the takers meet.
        let (met, since) = mill.meets(wheel.step, wheel.axis.x);
        let angle = |beats: f32| beats * ROLL_STEP - 0.5 * PI;
        let turn = angle(met.rem_euclid(TAKERS as i64) as f32 + since);
        self.part_of_mill(mill, self.kits.mill.hub, number, turned(turn, wheel.axis));
        if !mill.is_front {
            return;
        }
        let gives = wheel.step.deed == Deed::Give;
        let chain = Chain::beside(wheel);
        // Crystals count the takers by what those do next, or have just done, to the block.
        let next = |taker: i64| if gives { taker + TAKERS as i64 } else { taker };
        let (there, ago) = mill.meets(wheel.step, wheel.axis.x + AGAIN * PITCH);
        let sharp = self.sharpness(mill, wheel.axis);
        self.crystals(mill, &chain, number, sharp, chain.moves(wheel.step, next(there), ago));
        if sharp < ATOMS_FROM {
            return;
        }
        for n in 0..TAKERS as i64 {
            // Beats since it was above the block, or until it is there the next time.
            let beats = since + n as f32;
            let is_back = beats >= if gives { AGAIN - 1.0 } else { AGAIN + 1.0 };
            let (age, count) =
                if is_back { (beats - TAKERS as f32, met - n + TAKERS as i64) } else { (beats, met - n) };
            // Germanium loosens its hydrogen where it puts that down: on the block, or on a crystal.
            let [near, far] = LOOSENS;
            let loosened = |at: f32| window(at - far, at - near, at + near, at + far, age);
            let taker = Taker::new(if gives {
                loosened(0.0)
            } else {
                loosened(AGAIN).max(loosened(AGAIN - TAKERS as f32))
            });
            let pose = turned(angle(age), wheel.axis);
            let place = at_work(worked(wheel.step, count) - 1);
            let served = chain.done(wheel.step, count);
            let tag = number + 100 * count.rem_euclid(TAKERS as i64) as u32;
            for (row, z) in rows().enumerate() {
                let (tag, pose) = (tag + row as u32, Affine3A::from_translation(Vec3::Z * z) * pose);
                self.taker(mill, &taker, pose, tag);
                // It has a hydrogen from when it has emptied a place on a crystal until it is above the block, or from there until it has filled one.
                let has = if gives { AGAIN - TAKERS as f32 + served..0.0 } else { 0.0..AGAIN + served };
                if has.contains(&age) && mill.has_work(wheel.step, count, row) {
                    let held = pose.transform_point3(taker.hydrogen);
                    let crystal = chain.face + Vec3::Z * z + self::place(0) + (place - self::place(0)).with_z(0.0);
                    let block = wheel.axis + Vec3::new(age * PITCH, -OVER, z + ASIDE);
                    let (from, to) = if gives { (crystal, block) } else { (block, crystal) };
                    let at = from
                        .lerp(held, smoother((age - has.start) / (2.0 * HOPS)))
                        .lerp(to, smoother(1.0 + (age - has.end) / (2.0 * HOPS)));
                    self.group(mill, self.kits.mill.hydrogen, [(tag + 80, Affine3A::from_translation(at))], SOLID);
                }
            }
        }
    }

    /// The atoms of a taker, and the arm with its germanium.
    fn taker(&mut self, mill: &Mill, taker: &Taker, pose: Affine3A, tag: u32) {
        let kit = self.kits.mill;
        self.group(mill, kit.takers.post, [(tag, pose * taker.post)], SOLID);
        self.group(mill, kit.takers.arm, [(tag, pose * taker.arm)], SOLID);
        self.rod(mill, taker.stem().map(|at| pose.transform_point3(at)), 0.22, tag + 20);
        let single = |at: Vec3| Affine3A::from_translation(pose.transform_point3(at));
        let carbon = [0, 1].map(|n| (tag + 40 + 20 * n as u32, single(taker.carbon[n])));
        self.group(mill, kit.takers.carbon[1], carbon, SOLID);
    }

    /// A chain with its crystals, when so many places have been filled or emptied, and it has moved by `gone`.
    fn crystals(&mut self, mill: &Mill, chain: &Chain, number: u32, sharp: f32, (done, gone): (i64, f64)) {
        let kit = self.kits.mill;
        let face = chain.face;
        let back = face.x - DEEP - BEHIND - LINK[0];
        // The heights of both tracks, and from where to where they reach.
        let tracks = [face.y, face.y + chain.back * 2.0 * TURN];
        let (high, low) = (tracks[0].max(tracks[1]) + 0.5 * LINK[1], tracks[0].min(tracks[1]) - 0.5 * LINK[1]);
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
            for (n, y) in tracks.into_iter().enumerate() {
                let half = 0.5 * LINK[1];
                let track = [Vec3::new(back, y - half, WALL_AT), Vec3::new(face.x, y + half, FRONT + 0.5 * TURN)];
                self.wall(mill, number + 992 + n as u32, Paint::Germanium, track);
            }
            return;
        }
        let middle = Vec3::new(back + 0.5 * LINK[0], 0.5 * (tracks[0] + tracks[1]), FRONT);
        let turn = -chain.back * (gone / f64::from(TURN)).rem_euclid(f64::from(TAU)) as f32;
        let sprocket = Affine3A::from_rotation_translation(Quat::from_rotation_x(turn), middle);
        self.part_of_mill(mill, kit.sprocket, number + 994, sprocket);

        // Links are numbered along the chain. Those with a number from 0 on are the ones at work when nothing is filled yet.
        let first = rows().next().expect("there are rows") + face.z;
        let along = |link: i64| ((link as f64 * f64::from(ROW)) - gone) as f32 + first;
        let begin = ((f64::from(WALL_AT - first) - 0.8 + gone) / f64::from(ROW)).ceil() as i64;
        let long = 2.0 * (FRONT - WALL_AT) + PI * TURN + 1.6;
        let count = (long / ROW) as i64;
        for link in begin..begin + count {
            let pose = Affine3A::from_translation(face.with_z(0.0)) * link_at(along(link), chain.back);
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
            let pose = tool_at((ago - TIPS as f32) * STEP);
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
            assert!(low > WORK + RIM + 0.1, "{low} is not above {}", WORK + RIM);
            let far = beside.x - FACE - DEEP - BEHIND - LINK[0] - 0.05 - PLATE;
            assert!(far - (roller.x - drum.axis.x - GAP) > ROLL + 0.3, "{far}");
        }
        for step in &layer.pass(0).steps {
            let drum = Drum::new(0, step);
            let face = Chain::beside(&drum).face;
            assert!(face.y - 0.45 > SURFACE + step.at.y + SUNK + 0.1, "{}", face.y);
            // Its way back is above, below the duct.
            let high = face.y + 2.0 * TURN + 0.45;
            assert!(high < DUCT[0] - DUCT[1] - 0.1, "{high} of {}", DUCT[0] - DUCT[1]);
            // Where the hydrogen is on a full crystal and then on the taker that fetches it.
            let goes = drum.axis.x - HOLDS - (face.x + place(0).x);
            assert!(step.deed != Deed::Give || (0.05..0.08).contains(&goes), "{goes}");
        }
    }

    /// While germanium loosens its hydrogen, a taker stays clear of the hydrogens that the block has already.
    #[test]
    fn takers_have_room_above_the_block() {
        let [near, far] = LOOSENS;
        let parts = [crate::takers::post(), crate::takers::arm()];
        let room = |age: f32| {
            let taker = Taker::new(window(-far, -near, near, far, age));
            let pose = turned(age * ROLL_STEP - 0.5 * PI, Vec3::ZERO);
            let all = parts.iter().zip([taker.post, taker.arm]);
            let low = all.flat_map(|(atoms, part)| {
                atoms.iter().map(move |atom| (pose * part).transform_point3(atom.position.into()).y)
            });
            OVER + low.fold(0.0, f32::min)
        };
        let least = (-100..=100).map(|n| room(0.01 * n as f32)).fold(9.0, f32::min);
        // As close as takers may come to their own arms: hydrogens touch at a little more, and give way.
        assert!(least > 0.17, "only {least} nm");
    }

    /// Above the block, a taker holds its hydrogen right over the place where it belongs, and as far away as in the trial.
    #[test]
    fn takers_bring_hydrogen_to_the_block() {
        let layer = Layer::planned();
        for section in 0..2 {
            for (index, step) in layer.steps(section).filter(|(_, step)| step.deed == Deed::Give) {
                let wheel = Drum::new(index, step);
                let held = turned(-0.5 * PI, wheel.axis).transform_point3(Taker::new(1.0).hydrogen);
                let goal = Vec3::new(wheel.axis.x, SURFACE + step.at.y, step.at.z - 0.5 * ROW);
                let far = held - goal;
                assert!(
                    (0.09..0.13).contains(&far.y) && far.with_y(0.0).length() < 0.02,
                    "step {index}: {far} away"
                );
            }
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
            let tool = tool_at((TAKEN[which] - TIPS as f32) * STEP);
            let goal = drum.axis + tool.transform_point3(Load::goal(which, hand)[0]);
            let taker = Taker::new(0.0);
            let [_, last] = taker.carbon.map(|at| wheel.turned(0.0).transform_point3(at));
            assert!((goal.distance(last) - FETCHES).abs() < 1e-3, "{}", goal.distance(last));
        }
    }
}
