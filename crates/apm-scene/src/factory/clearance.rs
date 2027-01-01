//! Measures how close the arms and the parts they carry come to each other and to everything else.
//!
//! `cargo test -p apm-scene clearance -- --nocapture` prints the closest approach of each kind.

use std::collections::BTreeMap;

use apm_geom::{
    Aabb,
    machines::{GIRTH, GRIPPER, HAND, PUSHER, RAILS, SHOULDER, WALL},
};

use super::{tests::part_of, *};
use crate::library::{
    BlockKit,
    tests::{cut_products, outline_of_car},
};

/// Moments per cycle at which everything is measured. A hand moves 0.02 between two of them at most.
const MOMENTS: usize = 2400;
/// Gaps wider than this need not be exact.
const FAR: f32 = 0.03;
/// Radius of a ball around the elbow and the wrist that holds the joint there.
const JOINTS: [f32; 2] = [0.0235, 0.0145];

/// A tapered rod with round ends.
#[derive(Clone, Copy)]
struct Rod {
    ends: [Vec3; 2],
    radii: [f32; 2],
}

impl Rod {
    fn ball(center: Vec3, radius: f32) -> Self {
        Self { ends: [center; 2], radii: [radius; 2] }
    }

    fn at(&self, t: f32) -> (Vec3, f32) {
        let ([a, b], [ra, rb]) = (self.ends, self.radii);
        (a.lerp(b, t), ra + (rb - ra) * t)
    }

    fn gap_to_rod(&self, other: &Self) -> f32 {
        let ([a, b], [c, d]) = (self.ends, other.ends);
        let (u, v, w) = (b - a, d - c, a - c);
        let (uu, uv, vv, uw, vw) = (u.dot(u), u.dot(v), v.dot(v), u.dot(w), v.dot(w));
        let slant = uu * vv - uv * uv;
        let s = if slant > 1e-9 { ((uv * vw - vv * uw) / slant).clamp(0.0, 1.0) } else { 0.0 };
        let t = ((uv * s + vw) / vv.max(1e-9)).clamp(0.0, 1.0);
        let s = ((uv * t - uw) / uu.max(1e-9)).clamp(0.0, 1.0);
        let ((p, rp), (q, rq)) = (self.at(s), other.at(t));
        p.distance(q) - rp - rq
    }

    /// The distance to a box is convex along the rod, so closing in on its minimum finds it. Far away, a
    /// lower bound is good enough.
    fn gap_to_box(&self, other: &Aabb) -> f32 {
        let least = other.distance(self.at(0.5).0)
            - 0.5 * self.ends[0].distance(self.ends[1])
            - self.radii[0].max(self.radii[1]);
        if least > FAR {
            return least;
        }
        let gap = |t: f32| {
            let (p, r) = self.at(t);
            other.distance(p) - r
        };
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..16 {
            let third = (high - low) / 3.0;
            if gap(low + third) < gap(high - third) { high -= third } else { low += third }
        }
        gap(0.5 * (low + high)).min(gap(0.0)).min(gap(1.0))
    }
}

/// Distance between two boxes; if they overlap, minus the least they would have to move apart.
pub(super) fn gap_between_boxes(a: &Aabb, b: &Aabb) -> f32 {
    let apart = (a.min - b.max).max(b.min - a.max);
    if apart.max_element() < 0.0 { apart.max_element() } else { apart.max(Vec3::ZERO).length() }
}

/// The outline of an arm.
struct Body {
    /// Upper arm, forearm, elbow and wrist, and then the turret on its foot.
    rods: [Rod; 5],
    gripper: Aabb,
}

impl Body {
    fn of(mount: &Mount, wrist: Vec3) -> Self {
        let pose = mount.solve(wrist);
        let short = wrist.distance(pose.hand.translation.into());
        assert!(short < 1e-4, "the hand misses {wrist} by {short}");
        let [foot, shoulder, elbow, wrist] =
            [pose.foot, pose.upper, pose.fore, pose.hand].map(|piece| Vec3::from(piece.translation));
        let grip = wrist - Vec3::Y * HAND;
        Self {
            rods: [
                Rod { ends: [shoulder, elbow], radii: GIRTH[0] },
                Rod { ends: [elbow, wrist], radii: GIRTH[1] },
                Rod::ball(elbow, JOINTS[0]),
                Rod::ball(wrist, JOINTS[1]),
                Rod { ends: [foot + (shoulder - foot) * 0.5, shoulder], radii: [0.5 * SHOULDER, 0.034] },
            ],
            gripper: Aabb { min: grip - GRIPPER, max: grip + GRIPPER + Vec3::Y * 0.009 },
        }
    }

    fn gap_to_box(&self, other: &Aabb) -> f32 {
        let rods = self.rods.iter().map(|rod| rod.gap_to_box(other));
        rods.fold(gap_between_boxes(&self.gripper, other), f32::min)
    }

    fn gap_to_arm(&self, other: &Self) -> f32 {
        let rods = self.rods.iter().flat_map(|a| other.rods.iter().map(|b| a.gap_to_rod(b)));
        let hands = [self.gap_to_box(&other.gripper), other.gap_to_box(&self.gripper)];
        rods.chain(hands).fold(f32::INFINITY, f32::min)
    }

    /// The same without the turret, which has to be close to its rail.
    fn gap_above_turret(&self, other: &Aabb) -> f32 {
        let rods = self.rods[..4].iter().map(|rod| rod.gap_to_box(other));
        rods.fold(gap_between_boxes(&self.gripper, other), f32::min)
    }

    /// The same for the part that the hand itself takes, holds or has just let go. The forearm counts only if
    /// the part is a full block: others are held where they are low, inside their box.
    fn gap_to_own_part(&self, part: &Aabb, full: bool) -> f32 {
        let [upper, fore, _, _, turret] = &self.rods;
        let gap = upper.gap_to_box(part).min(turret.gap_to_box(part));
        if full { gap.min(fore.gap_to_box(part)) } else { gap }
    }

    /// Room left, above the turret, to the floor, the ceiling, and the four sides.
    fn gap_to_walls(&self) -> f32 {
        let inside = room();
        let rods = self.rods[..4].iter().flat_map(|rod| rod.ends.into_iter().zip(rod.radii));
        rods.map(|(p, r)| (p - inside.min).min(inside.max - p).min_element() - r).fold(f32::INFINITY, f32::min)
    }
}

/// The space inside a chamber's walls.
fn room() -> Aabb {
    let half = 0.5 * Vec3::new(1.0, HEIGHT, DEPTH);
    Aabb { min: -half + Vec3::new(0.0, WALL, WALL), max: half - Vec3::new(0.0, WALL, 0.0) }
}

/// Something for an arm to keep away from, and whose it is.
type Thing = (&'static str, Owner, Aabb);

/// Whose a thing is.
#[derive(Clone, Copy, PartialEq)]
enum Owner {
    Nobody,
    Hatch(usize),
    /// The arm whose turn it is at this point of the schedule.
    Turn(usize),
}

/// The table, and the rails on the floor and under the ceiling.
fn furniture() -> impl Iterator<Item = Thing> {
    let rail = |from: f32, y: f32, z: f32| Aabb {
        min: Vec3::new(from, y - 0.007, z - 0.012),
        max: Vec3::new(0.475, y + 0.007, z + 0.012),
    };
    let ([low, high], Aabb { min, max }) = (RAILS, room());
    let table = Aabb { min: Vec3::new(-0.17, TABLE - 0.016, -0.17), max: Vec3::new(0.5, TABLE, 0.17) };
    let all = [
        table,
        rail(-0.26, min.y, -low),
        rail(-0.26, min.y, low),
        rail(-0.475, max.y, -high),
        rail(-0.475, max.y, high),
    ];
    all.into_iter().map(|thing| ("table or rail", Owner::Nobody, thing))
}

/// The cells of a part that hold anything, as boxes relative to its centre. Parts seldom fill all of them.
fn occupied(kit: Option<&BlockKit>, half: Vec3, mirrored: bool) -> Vec<Aabb> {
    let Some(kit) = kit else { return vec![Aabb { min: -half, max: half }] };
    let holds = (0..kit.cells.len()).filter(|&cell| kit.cells[cell].is_some());
    let boxed = holds.map(|cell| {
        let at =
            Vec3::from(split(cell).map(|index| index as f32 - 1.0)) * if mirrored { MIRROR } else { Vec3::ONE };
        Aabb::centered(at * half * (2.0 / 3.0), half / 3.0)
    });
    boxed.collect()
}

/// What came close to what.
type Kind = [&'static str; 2];
/// Closest approach of each kind, and when: phase and turn.
type Gaps = BTreeMap<Kind, (f32, f32, usize)>;

fn note(gaps: &mut Gaps, kind: Kind, gap: f32, phase: f32, turn: usize) {
    let worst = gaps.entry(kind).or_insert((f32::INFINITY, 0.0, 0));
    if gap < worst.0 {
        *worst = (gap, phase, turn);
    }
}

/// Watches a chamber through one whole cycle of making `work`.
fn watch(work: Work<'_>, mirrored: bool) -> Gaps {
    let factory = Factory::default();
    let tasks = &factory.schedule.tasks;
    let mut cells: Vec<Vec<Aabb>> = vec![vec![]; RATIO.pow(3)];
    let parts: Vec<Option<(Part, Aabb)>> = (0..RATIO.pow(3))
        .map(|cell| {
            let part = part_of(work, cell, mirrored)?;
            let source = work.cell_at(cell, mirrored, Method::Arms)?;
            let kit = match work {
                Work::Product(kit) => kit.blocks[source].as_ref(),
                Work::Block(kit) => kit.parts[source].as_ref(),
                _ => None,
            };
            cells[cell] = occupied(kit, part.half, mirrored);
            let filled = cells[cell].iter().copied().reduce(Aabb::union)?;
            Some((part, filled))
        })
        .collect();
    let part = |task: &Task| parts[task.cell].as_ref();
    let moved = |filled: &Aabb, shift: Vec3| Aabb { min: filled.min + shift, max: filled.max + shift };
    let full = matches!(work, Work::Cube { .. });
    // A part takes this long to slide out of its feeder.
    let sliding = (EXIT[1] - EXIT[0]) / RATIO as f32;

    let mut gaps = Gaps::new();
    for moment in 0..MOMENTS {
        let phase = moment as f32 / MOMENTS as f32;
        let mut things: Vec<Thing> = furniture().collect();
        for (turn, task) in tasks.iter().enumerate() {
            let Some((part, filled)) = part(task) else { continue };
            let kit = work.kit(task.cell, mirrored, Method::Arms);
            let up = stands::risen(if matches!(work, Work::Product(_)) { 0 } else { 1 }, task.place, phase);
            if up > 0. && stands::first(work, task.cell, mirrored) {
                let shift = Vec3::X * SLIDE * ramp(EXIT[0], EXIT[1], phase);
                stands::pads(part, kit, home(part) + shift, TABLE, up, |pad| {
                    things.push(("cradle", Owner::Turn(turn), pad));
                });
            }
            let presented = factory.schedule.presented(task);
            for now in [phase, phase - 1.] {
                if let Some(tray) = stands::tray(task.hatch, part, now, presented, task.pick) {
                    things.push(("tray", Owner::Hatch(task.hatch), tray));
                    if now >= presented {
                        let up = stands::pickup(task.pick, now);
                        stands::pads(part, kit, waiting(task.hatch, part), tray.max.y, up, |pad| {
                            things.push(("hatch seat", Owner::Turn(turn), pad));
                        });
                    }
                }
            }
            if phase >= task.place {
                things.push(("placed part", Owner::Turn(turn), moved(filled, home(part))));
            }
            // Parts for the next product can already be waiting.
            let there = factory.schedule.presented(task) - sliding..task.pick;
            if there.contains(&phase) || there.contains(&(phase - 1.0)) {
                things.push(("waiting part", Owner::Turn(turn), moved(filled, waiting(task.hatch, part))));
            }
        }
        // The shuttle behind the product, which it touches.
        if let Some((gone, up)) = shuttle(true, true, phase) {
            let rear = parts.iter().flatten().map(|(part, _)| home(part).x - part.half.x);
            let rear = rear.reduce(f32::min).unwrap_or(STAND) + SLIDE * gone;
            let (min, max) = (Vec3::new(rear - 0.018, 0.0, -PUSHER.z), Vec3::new(rear, PUSHER.y * up, PUSHER.z));
            let shuttle = Aabb { min: min + Vec3::Y * TABLE, max: max + Vec3::Y * TABLE };
            let still = |(name, ..): &&Thing| *name == "waiting part" || *name == "placed part" && gone == 0.0;
            for (_, _, thing) in things.iter().filter(still) {
                note(&mut gaps, ["shuttle", "part"], gap_between_boxes(&shuttle, thing), phase, 0);
            }
            things.push(("shuttle", Owner::Nobody, shuttle));
        }
        // Any part may be missing, and then its arm just goes to its next hatch: try both.
        let arms: Vec<Vec<(usize, Body, Option<Aabb>)>> = (0..ARMS)
            .map(|arm| {
                let (task, now) = factory.schedule.latest(arm, phase).unwrap();
                let turn = tasks.iter().position(|other| other == task).unwrap();
                [part(task), None]
                    .into_iter()
                    .map(|it| {
                        let carry = factory.work(task, it.map(|(part, _)| part), now);
                        let carried =
                            it.zip(carry.part).map(|((part, filled), shift)| moved(filled, home(part) + shift));
                        (turn, Body::of(&factory.mounts[arm], carry.wrist), carried)
                    })
                    .collect()
            })
            .collect();

        for (arm, doing) in arms.iter().enumerate() {
            let others = || arms.iter().enumerate().filter(|(who, _)| *who != arm).flat_map(|(_, doing)| doing);
            for (turn, body, carried) in doing {
                let mut note = |a, b, gap| note(&mut gaps, [a, b], gap, phase, *turn);
                note("arm", "wall", body.gap_to_walls());
                for (name, owner, thing) in &things {
                    let mut gap = match *owner {
                        Owner::Turn(whose) if whose == *turn => body.gap_to_own_part(thing, full),
                        Owner::Nobody => body.gap_above_turret(thing),
                        _ => body.gap_to_box(thing),
                    };
                    // The box around a part of a roof is mostly empty. So where it is touched, look at what is in it.
                    if let (&"placed part", &Owner::Turn(whose), true) = (name, owner, gap < 0.0) {
                        let cell = tasks[whose].cell;
                        let there = parts[cell].as_ref().map_or(Vec3::ZERO, |(part, _)| home(part));
                        let near = |thing: &Aabb| match whose == *turn {
                            true => body.gap_to_own_part(&moved(thing, there), full),
                            false => body.gap_to_box(&moved(thing, there)),
                        };
                        gap = cells[cell].iter().map(near).fold(f32::INFINITY, f32::min);
                    }
                    note("arm", name, gap);
                }
                for (_, other, load) in others() {
                    note("arm", "arm", body.gap_to_arm(other));
                    if let Some(load) = load {
                        note("arm", "part in another's hand", body.gap_to_box(load));
                    }
                }
                let Some(carried) = carried else { continue };
                note("arm", "part in its own hand", body.gap_to_own_part(carried, full));
                // A part starts out lying on its own ledge.
                let shelf = Owner::Hatch(tasks[*turn].hatch);
                for (name, _, thing) in
                    things.iter().filter(|(_, owner, _)| *owner != shelf && *owner != Owner::Turn(*turn))
                {
                    note("carried part", name, gap_between_boxes(carried, thing));
                }
                for load in others().filter_map(|(.., load)| load.as_ref()) {
                    note("carried part", "carried part", gap_between_boxes(carried, load));
                }
            }
        }
    }
    gaps
}

/// Least gap allowed for each kind. Below zero they overlap, by too little to see: the rods and boxes here are a
/// little bigger than what is drawn, and parts seldom fill their boxes.
fn allowed(kind: Kind) -> f32 {
    match kind {
        ["arm", "arm"] => 0.004,
        [_, "part in another's hand" | "carried part"] => 0.002,
        ["arm", "waiting part"] => -0.005,
        ["arm", "part in its own hand"] => -0.004,
        _ => -0.003,
    }
}

/// Checks the closest approach in several runs. `slack` lets arms come that much closer to things that are not
/// arms, nor in another arm's hand.
fn check(name: &str, slack: f32, runs: impl IntoIterator<Item = Gaps>) {
    let mut worst: BTreeMap<_, (f32, f32, usize, usize)> = BTreeMap::new();
    for (run, gaps) in runs.into_iter().enumerate() {
        for (kind, (gap, phase, turn)) in gaps {
            let entry = worst.entry(kind).or_insert((gap, phase, turn, run));
            if gap < entry.0 {
                *entry = (gap, phase, turn, run);
            }
        }
    }
    println!("{name}:");
    for (kind, (gap, phase, turn, run)) in &worst {
        println!("  {:36} {gap:7.4} at phase {phase:.3}, turn {turn}, run {run}", kind.join(" - "));
    }
    let least = |kind| match allowed(kind) {
        apart if apart > 0.0 => apart,
        overlap => overlap - slack,
    };
    let bad: Vec<_> = worst.iter().filter(|(kind, (gap, ..))| *gap < least(**kind)).collect();
    assert!(bad.is_empty(), "{name}: too close: {bad:?}");
}

#[test]
fn nothing_touches_while_the_car_is_built_or_taken_apart() {
    let car = &cut_products()[0];
    check("car, and car in the recycler", 0.0, [false, true].map(|mirrored| watch(Work::Product(car), mirrored)));
}

/// Run `2n` is the n-th block of the car, and run `2n + 1` the same in the recycler.
#[test]
fn nothing_touches_in_the_feeders_of_the_car() {
    let car = outline_of_car();
    let blocks: Vec<_> = car.blocks.iter().flatten().collect();
    let runs = |block: &&BlockKit| [false, true].map(|mirrored| watch(Work::Block(block), mirrored));
    let runs: Vec<_> = std::thread::scope(|scope| {
        let workers: Vec<_> = blocks
            .chunks(blocks.len().div_ceil(5))
            .map(|chunk| scope.spawn(move || chunk.iter().flat_map(runs).collect::<Vec<_>>()))
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("measured")).collect()
    });
    // Some of these blocks are mostly empty, and their parts have to be held low or by an edge. There a forearm
    // may brush a ledge.
    check("blocks of the car", 0.007, runs);
}

/// Half the sizes of parts farther in. There, every part fills its cell, and is as big as the block of the car it will end up in.
pub(super) const PLAIN: [Vec3; 3] =
    [Vec3::new(0.1016, 0.0492, 0.0453), Vec3::new(0.1016, 0.0231, 0.0445), Vec3::new(0.1016, 0.0309, 0.0453)];

#[test]
fn nothing_touches_in_the_chambers_behind_them() {
    let runs = PLAIN.map(|half| watch(Work::Cube { half, paint: Paint::Frame, parts: Parts::Alike }, false));
    check("plain blocks", 0.0, runs);
}

/// Test the additional equipment also where the four arms use different
/// shaped loads. A missing part leaves its seat empty.
#[test]
fn carriers_clear_the_other_loads_in_every_product() {
    let mut bad = Vec::new();
    for kit in &cut_products()[1..] {
        let gaps = watch(Work::Product(kit), false);
        for ([who, what], (gap, phase, turn)) in gaps {
            if matches!(what, "tray" | "cradle" | "hatch seat") {
                println!("{} {who} - {what} {gap:.5}", kit.id);
                if gap < -1e-5 {
                    bad.push(format!("{} {who} and {what}, {gap} at {phase}, turn {turn}", kit.id));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
