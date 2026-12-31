//! A two-link arm whose foot slides along a rail: where its joints are, and the path its wrist follows.
//!
//! Four arms share a chamber without ever touching, because each has its own territory. A floor arm serves
//! the two lower rows of hatches on its side and builds the outer column of the product there. The ceiling
//! arms serve the top row, take turns at the middle column, and stay above the floor arms. Nobody goes back
//! to a rest pose: between parts, an arm waits in front of the hatch it will serve next.

use apm_core::{Task, schedule::Pace};
use apm_geom::{
    machines::{HAND, HEIGHT, LINKS, RAILS, SHOULDER, TABLE, WALL},
    shape::{smooth_max, smooth_min},
};
use glam::{Affine3A, Mat3A, Quat, Vec3};

use crate::{
    ease::{linstep, ramp, smoother},
    factory::{RATIO, feeder_center},
};

/// Everything that tells floor arms from ceiling arms. Lengths are in chamber units, angles in radians.
///
/// The numbers belong together: a random search chose them to keep everything as far apart as it could.
/// `factory::clearance` measures the gaps, so check there after changing any of them.
#[derive(Clone, Copy, Debug)]
struct Style {
    /// Where on the rail the foot is when the wrist is at a hatch, over the nearest seats, and over the
    /// farthest ones.
    foot: [f32; 3],
    /// How far the elbow leans outwards from straight up: at the hatches, and over the product.
    lean: [f32; 2],
    /// How much farther it leans per distance that the wrist is away from the rail, sideways.
    splay: f32,
    /// Where the wrist waits for a part: along the flow, and above the ledge.
    station: [f32; 2],
    /// Distance from the centre line while waiting at a middle hatch, and at an outer one.
    waiting_lane: [f32; 2],
    /// The same while carrying a part out from between the ledges.
    carrying_lane: [f32; 2],
    /// Where along the flow a part is clear of the ledges, and how much of its climb it does there.
    corridor: [f32; 2],
    /// Share of the free height above a waiting part by which it is lifted off its ledge.
    lift: f32,
    /// Height above its seat from which a part is lowered, and to which the empty hand rises.
    clearance: [f32; 2],
    /// Where along the flow the empty hand is clear of the product, and may come down to its next hatch.
    way_back: f32,
    /// How much each stretch of a path overlaps the one before: the second and the last, where something is close, and all others.
    overlap: [f32; 2],
    /// Stretches much shorter than this take as long as the same push needs for them, and longer ones as long as the same speed does.
    soft: f32,
    pace: Pace,
}

const FLOOR: Style = Style {
    foot: [-0.151, 0.031, 0.430],
    lean: [-0.109, -0.590],
    splay: 3.375,
    station: [-0.253, 0.114],
    waiting_lane: [0.141, 0.189],
    carrying_lane: [0.102, 0.113],
    corridor: [-0.307, 0.983],
    lift: 0.109,
    clearance: [0.009, 0.012],
    way_back: -0.223,
    overlap: [0.316, 0.52],
    soft: 1.3,
    pace: Pace { reach: 0.446, carry: 1.365, back: 1.030 },
};

const CEILING: Style = Style {
    foot: [-0.075, 0.181, 0.430],
    lean: [1.550, 1.368],
    splay: 0.290,
    station: [-0.231, 0.089],
    waiting_lane: [0.038, 0.114],
    carrying_lane: [-0.037, 0.077],
    corridor: [-0.141, 0.121],
    lift: 0.239,
    clearance: [0.012, 0.017],
    way_back: -0.135,
    overlap: [0.843, 1.0],
    soft: 1.2,
    pace: Pace { reach: 0.443, carry: 1.408, back: 0.983 },
};

/// Wrist positions along the flow that [`Style::foot`] refers to: a hatch, the nearest seats, the farthest.
/// The foot does not go on when the wrist goes beyond them.
const REACHES: [f32; 3] = [-0.392, -0.062, 0.372];

/// Room the wrist joint needs above its axis.
const WRIST: f32 = 0.014;

/// Number of arms in a chamber.
pub const ARMS: usize = 4;

/// Whether an arm is on the window side. Odd ones are.
const fn is_front(arm: usize) -> bool {
    arm % 2 == 1
}
/// Whether an arm hangs from the ceiling. The upper two do.
const fn is_high(arm: usize) -> bool {
    arm >= 2
}

/// How an arm is mounted and how it moves.
#[derive(Clone, Copy, Debug)]
pub struct Mount {
    style: Style,
    /// +1 standing on the floor, −1 hanging from the ceiling.
    up: f32,
    /// +1 at the window, −1 at the back wall.
    side: f32,
}

/// A part to be moved, all in chamber units.
#[derive(Clone, Copy, Debug)]
pub struct Load {
    /// Its centre where it waits, and in the finished product.
    pub from: Vec3,
    /// See `from`.
    pub to: Vec3,
    /// Where a gripper touches it, relative to its centre.
    pub grip: Vec3,
    /// Its height.
    pub height: f32,
}

/// What an arm is doing.
#[derive(Clone, Copy, Debug)]
pub struct Carry {
    /// Where the wrist is.
    pub wrist: Vec3,
    /// Displacement of the part from its final place, once lifted and until it is placed.
    pub part: Option<Vec3>,
}

/// Height of the ledge that parts from `hatch` wait on.
fn ledge(hatch: usize) -> f32 {
    feeder_center(hatch).y + TABLE / RATIO as f32
}

/// Free height above that ledge: up to the next one, or to the ceiling.
fn headroom(hatch: usize) -> f32 {
    if hatch / RATIO == RATIO - 1 { 0.5 * HEIGHT - WALL - ledge(hatch) } else { HEIGHT / RATIO as f32 - 0.004 }
}

/// Poses of an arm's five moving pieces, in chamber units.
#[derive(Clone, Copy, Debug)]
pub struct ArmPose {
    /// The foot, on its rail.
    pub foot: Affine3A,
    /// The turning shoulder.
    pub turret: Affine3A,
    /// Shoulder to elbow.
    pub upper: Affine3A,
    /// Elbow to wrist.
    pub fore: Affine3A,
    /// Wrist and gripper.
    pub hand: Affine3A,
}

impl Mount {
    /// The mount of arm number `arm`.
    pub const fn of(arm: usize) -> Self {
        let (style, up) = if is_high(arm) { (CEILING, -1.0) } else { (FLOOR, 1.0) };
        Self { style, up, side: if is_front(arm) { 1.0 } else { -1.0 } }
    }

    /// How long the arm takes over each part of a task.
    pub const fn pace(&self) -> Pace {
        self.style.pace
    }

    /// Where the foot stands for a place of the wrist: on the parabola through the three given positions, or as much closer as it
    /// takes to reach that place.
    fn foot(&self, wrist: Vec3) -> Vec3 {
        /// An arm is never stretched further than this.
        const STRETCH: f32 = 0.985;
        let x = wrist.x;
        let [a, b, c] = REACHES;
        let [near_hatch, near_seat, far_seat] = self.style.foot;
        let x = smooth_min(smooth_max(x, a, 0.05), c, 0.05);
        let weight = |at: f32, p: f32, q: f32| (x - p) * (x - q) / ((at - p) * (at - q));
        let along = near_hatch * weight(a, b, c) + near_seat * weight(b, a, c) + far_seat * weight(c, a, b);
        let rail = RAILS[usize::from(self.up < 0.0)];
        let foot = Vec3::new(along, self.up * (WALL - 0.5 * HEIGHT), self.side * rail);
        let away = (foot + Vec3::Y * (self.up * SHOULDER) - wrist).with_x(0.0);
        let most = ((STRETCH * (LINKS[0] + LINKS[1])).powi(2) - away.length_squared()).max(1e-4).sqrt();
        foot.with_x(wrist.x + smooth_min(smooth_max(foot.x - wrist.x, -most, 0.01), most, 0.01))
    }

    /// Joint positions and piece poses that put the wrist at `wrist`. A test checks that it gets there in all chambers.
    pub fn solve(&self, wrist: Vec3) -> ArmPose {
        let (foot, up) = (self.foot(wrist), Vec3::Y * self.up);
        let shoulder = foot + up * SHOULDER;
        let [a, b] = LINKS;
        let to = wrist - shoulder;
        let distance = to.length().clamp((a - b).abs() + 0.02, a + b - 1e-4);
        let along = to.normalize_or(Vec3::NEG_X);
        // Law of cosines; the elbow is on a circle around the line to the wrist, `lean` away from its top.
        let cos = (a * a + distance * distance - b * b) / (2.0 * a * distance);
        let top = Vec3::Y.reject_from_normalized(along).normalize_or(Vec3::X);
        let [at_hatch, at_seat] = self.style.lean;
        let aside = (foot.z - wrist.z) * self.side;
        let lean = at_hatch + (at_seat - at_hatch) * ramp(-0.30, 0.15, wrist.x) + self.style.splay * aside;
        let across = top * lean.cos() + top.cross(along) * (self.side * lean.sin());
        let elbow = shoulder + (along * cos + across * (1.0 - cos * cos).max(0.0).sqrt()) * a;
        let wrist = shoulder + along * distance;

        let hinge = along.cross(across);
        let bone = |from: Vec3, to: Vec3| {
            let y = (to - from).normalize();
            let axes = Mat3A::from_cols(y.cross(hinge).into(), y.into(), hinge.into());
            Affine3A { matrix3: axes, translation: from.into() }
        };
        // A floor arm bends upright, so its turret faces the wrist. A ceiling arm bends sideways: the elbow.
        let ahead = if self.up > 0.0 { along } else { elbow - shoulder };
        let flat = ahead.with_y(0.0).normalize_or(Vec3::NEG_X);
        let turret = Mat3A::from_cols(flat.into(), up.into(), flat.cross(up).into());
        ArmPose {
            foot: Affine3A::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, up), foot),
            turret: Affine3A { matrix3: turret, translation: foot.into() },
            upper: bone(shoulder, elbow),
            fore: bone(elbow, wrist),
            hand: Affine3A::from_translation(wrist),
        }
    }

    /// Distance from the centre line in front of `hatch`; `lanes` are for the middle and the outer hatches.
    fn lane(&self, hatch: usize, lanes: [f32; 2]) -> f32 {
        self.side * lanes[usize::from(hatch % RATIO != RATIO / 2)]
    }

    /// Where the wrist waits for the next part from `hatch`.
    fn station(&self, hatch: usize) -> Vec3 {
        let [x, above] = self.style.station;
        Vec3::new(x, ledge(hatch) + above, self.lane(hatch, self.style.waiting_lane))
    }

    /// What the arm is doing at `phase` of the chamber's cycle, for a task or after it. `part` is the part to
    /// move, if there is one; without it the arm just strolls to its next hatch.
    pub fn work(&self, task: &Task, part: Option<Load>, phase: f32) -> Carry {
        let (here, next) = (self.station(task.hatch), self.station(task.next));
        let Some(Load { from, to, grip, height }) = part else {
            return Carry { wrist: here.lerp(next, ramp(task.pick, task.end, phase)), part: None };
        };
        let grip = grip + Vec3::Y * HAND;
        // Height of the wrist, relative to the part's centre, at which the hand moves freely above it.
        let top = 0.5 * height + HAND;
        let [lower, rise] = self.style.clearance.map(|height| Vec3::Y * height);
        let lift = Vec3::Y * self.style.lift * (headroom(task.hatch) - height - HAND - WRIST).max(0.0);
        if phase < task.pick {
            let pick = from + grip;
            let hover = pick.with_y(from.y + top) + lift;
            let door = hover.with_x(here.x.max(pick.x));
            let wrist = self.glide([here, door, hover, pick], linstep(task.start, task.pick, phase));
            Carry { wrist, part: None }
        } else if phase < task.place {
            let (lifted, above) = (from + lift, to + lower);
            let [x, climb] = self.style.corridor;
            let out = Vec3::new(x, lifted.y, self.lane(task.hatch, self.style.carrying_lane));
            let up = out.with_x(x + 0.02).with_y(lifted.y + (above.y - lifted.y) * climb);
            let part = self.glide([from, lifted, out, up, above, to], linstep(task.pick, task.place, phase));
            Carry { wrist: part + grip, part: Some(part - to) }
        } else {
            let place = to + grip;
            let hover = place.with_y(to.y + top) + rise;
            let away = Vec3::new(self.style.way_back, hover.y.max(next.y + rise.y), 0.5 * (place.z + next.z));
            let wrist = self.glide([place, hover, away, next], linstep(task.place, task.end, phase));
            Carry { wrist, part: None }
        }
    }

    /// Along straight lines from point to point, with a soft start and stop, each line blending into the next.
    fn glide<const N: usize>(&self, points: [Vec3; N], t: f32) -> Vec3 {
        let Style { overlap: [gentle, usual], soft, .. } = self.style;
        let legs = || points.windows(2).map(|ends| ends[1] - ends[0]);
        let takes = |leg: Vec3| (leg.length() * (leg.length() + soft)).sqrt().max(1e-6);
        let mut starts = [0.0; N];
        let (mut end, mut last) = (0.0, 0.0);
        for (n, (start, leg)) in starts.iter_mut().zip(legs()).enumerate() {
            let span = takes(leg);
            let overlap = if n == 1 || n + 2 == N { gentle } else { usual };
            *start = end - overlap * span.min(last);
            (end, last) = (*start + span, span);
        }
        let moved = |(start, leg): (&f32, Vec3)| leg * smoother((t * end - start) / takes(leg));
        points[0] + starts.iter().zip(legs()).map(moved).sum::<Vec3>()
    }
}

#[cfg(test)]
mod tests {
    use apm_core::{Schedule, schedule::CREW};
    use apm_geom::machines::STAND;

    use super::*;

    #[test]
    fn the_solved_chain_is_connected_and_reaches_the_wrist() {
        for arm in 0..ARMS {
            let mount = Mount::of(arm);
            let row = if is_high(arm) { 0.2 } else { 0.0 };
            for target in [Vec3::new(-0.35, row, 0.1 * mount.side), Vec3::new(0.3, 0.1, 0.05 * mount.side)] {
                let pose = mount.solve(target);
                let elbow = pose.upper.transform_point3(Vec3::Y * LINKS[0]);
                let wrist = pose.fore.transform_point3(Vec3::Y * LINKS[1]);
                assert!(elbow.distance(pose.fore.translation.into()) < 1e-5);
                assert!(wrist.distance(pose.hand.translation.into()) < 1e-5);
                assert!(wrist.distance(target) < 1e-4, "arm {arm} falls short of {target}");
                assert!(pose.upper.matrix3.determinant() > 0.99, "links must not be mirrored");
            }
        }
    }

    /// A part of the usual size, for a task.
    fn typical(task: &Task) -> Load {
        let [i, j, k] = [task.cell % 3, task.cell / 3 % 3, task.cell / 9].map(|index| index as f32 - 1.0);
        let half = Vec3::new(0.10, 0.05, 0.045);
        Load {
            from: Vec3::new(-0.392, ledge(task.hatch) + half.y, feeder_center(task.hatch).z),
            to: Vec3::new(STAND, TABLE + 3.0 * half.y, 0.0) + 2.0 * half * Vec3::new(i, j, k),
            grip: Vec3::Y * half.y,
            height: 2.0 * half.y,
        }
    }

    #[test]
    fn arms_never_whip_round() {
        // A thousand steps for every task, with and without a part: no joint may move farther than the hand
        // could sensibly swing it, and no shoulder may spin.
        let schedule = Schedule::new(RATIO, &CREW, |arm| Mount::of(arm).pace());
        for task in &schedule.tasks {
            let mount = Mount::of(task.arm);
            let load = typical(task);
            for part in [Some(load), None] {
                let pose = |step: i32| {
                    let phase = task.start + (task.end - task.start) * step as f32 / 1000.0;
                    mount.solve(mount.work(task, part, phase).wrist)
                };
                for step in 1..=1000 {
                    let (before, now) = (pose(step - 1), pose(step));
                    let moved = Vec3::from(now.fore.translation - before.fore.translation).length();
                    assert!(moved < 0.012, "arm {} elbow jumps {moved} at step {step} of {task:?}", task.arm);
                    let turned = now.turret.matrix3.x_axis.angle_between(before.turret.matrix3.x_axis);
                    assert!(turned < 0.05, "arm {} spins {turned} at step {step} of {task:?}", task.arm);
                }
            }
        }
    }

    /// What the list of gaps says about the arms, and what the energy ledger reckons with.
    #[test]
    fn hands_move_as_fast_as_the_ledger_says() {
        const STEPS: i32 = 2000;
        let stage = apm_core::Factory::demo().stage(0);
        let (size, period) = (stage.chamber[0], stage.period);
        let schedule = Schedule::new(RATIO, &CREW, |arm| Mount::of(arm).pace());
        let (mut way, mut time, mut peaks, mut hardest) = (0.0, 0.0, Vec::new(), 0.0_f64);
        for task in &schedule.tasks {
            let mount = Mount::of(task.arm);
            let part = Some(typical(task));
            let step = f64::from(task.place - task.pick) / f64::from(STEPS) * period;
            let at = |i: i32| {
                // Not quite to the ends, where there is no part in the hand.
                let phase = task.pick + (task.place - task.pick) * (i as f32 + 0.5) / (STEPS + 1) as f32;
                mount.work(task, part, phase).wrist.as_dvec3() * size
            };
            let places: Vec<_> = (0..=STEPS).map(at).collect();
            let speeds: Vec<_> = places.windows(2).map(|ends| (ends[1] - ends[0]) / step).collect();
            way += speeds.iter().map(|speed| speed.length() * step).sum::<f64>();
            time += step * f64::from(STEPS);
            peaks.push(speeds.iter().map(|speed| speed.length()).fold(0.0, f64::max));
            // Over a few thousandths of the way: shorter than any stretch, and long enough that rounding does not count.
            let pushes = speeds.windows(9).map(|some| (some[8] - some[0]).length() / (8.0 * step));
            hardest = pushes.fold(hardest, f64::max);
        }
        peaks.sort_by(f64::total_cmp);
        let (mean, typical, most) = (way / time, peaks[peaks.len() / 2], peaks[peaks.len() - 1]);
        println!("mean {mean:.2} m/s, typical peak {typical:.2}, highest {most:.2}, push {hardest:.0} m/s²");
        assert!((0.9..1.0).contains(&(hardest / apm_core::strategy::grip::PUSH)), "{hardest} m/s²");
        assert!((typical / apm_core::energy::HAND_SPEED - 1.0).abs() < 0.1);
    }

    #[test]
    fn paths_start_and_end_where_asked() {
        let mount = Mount::of(0);
        let points = [Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.0, 0.4, 0.0), Vec3::new(1.0, -0.2, 0.3)];
        assert!(mount.glide(points, 0.0).distance(points[0]) < 1e-6);
        assert!(mount.glide(points, 1.0).distance(points[2]) < 1e-6);
    }
}
