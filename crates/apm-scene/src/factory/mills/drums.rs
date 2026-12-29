//! The drums, what makes their tools ready, and the tools at work.

use apm_geom::{
    crystal::Atom,
    mill::{BEARING, DUCT, LEAN, LONG, ROW, ROWS, leaning, rows},
};

use super::*;
use crate::{
    ease::{linstep, smoother},
    factory::CASTS,
    layer,
    library::{CAPS, SUNK},
    recording::{HOLE, PATCH, is_in_patch},
};

/// How far the hydrogens of a molecule are from its middle.
const APART: f32 = 0.166;

/// From so many pixels a nanometre on, the tools in the front row are the recorded ones.
const RECORDED_FROM: f32 = 26.0;
/// Beats after which what a tool has brought counts as part of the block.
pub(super) const NEW: f32 = 1.0;
/// Room between the floor of the duct and the axis of a roller.
const CLEAR: f32 = 2.5;
/// How far the housing beside a roller reaches, from its axis.
const HOUSING: [f32; 2] = [-0.9, -3.0];

/// One drum of a section.
pub(super) struct Drum<'a> {
    /// Its number in the section, and what it does.
    index: usize,
    step: &'a Step,
    /// Its axis. It lies so far along the drum that the tools meet the places that are their job.
    pub axis: Vec3,
}

impl<'a> Drum<'a> {
    pub(super) fn new(index: usize, step: &'a Step) -> Self {
        let high = SURFACE + step.at.y + ABOVE + DRUM;
        Self { index, step, axis: Vec3::new(drum(index), high, step.at.z - 0.5 * ROW) }
    }
    fn number(&self) -> u32 {
        10 * self.index as u32
    }
    /// Where a molecule is that goes from a tool to the end of a block, which it meets at `age` 0: with the tool, which has this
    /// `pose` on its drum, and then with the block. In between, it turns its hydrogens outwards and up. `row` is where the axis
    /// of the drum is in its row.
    fn handing_over(&self, age: f32, pose: Affine3A, row: Affine3A) -> Affine3A {
        /// Beats before and after they meet in which it goes over.
        const GOING: f32 = 0.07;
        let out = -self.step.at.x.signum();
        let place = Vec3::from(row.translation).with_y(SURFACE + self.step.at.y + layer::CLOSED[2]);
        let place = place + Vec3::X * (age * PITCH + out * layer::CLOSED[1]);
        let gone = smoother(linstep(-GOING, GOING, age));
        // The angle of its hydrogens about the pair, from straight down, towards the outside.
        let held = out * f32::atan2(pose.x_axis.y, pose.x_axis.x);
        let angle = held + (layer::RISEN - held) * gone;
        let at = Vec3::from((row * pose).translation).lerp(place, gone);
        Affine3A::from_rotation_translation(Quat::from_rotation_z(out * angle), at)
    }
    /// How far its tools lean, about its axis. Those for the ends of a block lean over it, so that the hydrogens of what they
    /// bring point away from it.
    fn lean(&self) -> f32 {
        match self.step.deed {
            Deed::Close => -LEAN * self.step.at.x.signum(),
            Deed::Lay | Deed::Give => 0.0,
        }
    }
}

/// Where the roller is that puts hydrogen on the tools of a drum, seen from the axis of the drum.
fn beside() -> Vec3 {
    let turn = GIVEN * STEP;
    (DRUM + POCKET + 0.16) * Vec3::new(turn.sin(), -turn.cos(), 0.0)
}

impl Painter<'_> {
    /// The drums of a section, the rollers that feed them, and the floor of the duct above.
    pub(super) fn drums(&mut self, mill: &Mill) {
        let layer = &self.kits.layer;
        let [low, high] = self.in_sight(mill.row).map(|x| x - mill.origin);
        let low = if mill.is_front { low } else { low.max(HIDDEN) };
        // As far as from one drum to the next, and what stands beside it.
        let near = low - 1.5 * GAP..high + 0.5 * GAP;
        for (index, step) in layer.steps(mill.section).filter(|(index, _)| near.contains(&drum(*index))) {
            let drum = Drum::new(index, step);
            self.bearing(mill, &drum, drum.axis);
            match step.deed {
                Deed::Lay | Deed::Close => self.carbon(mill, &drum),
                Deed::Give => self.hydrogen(mill, &drum),
            }
        }
        self.closed(mill);
    }

    /// A drum that lays pairs of carbon atoms, and the roller above it that brings them.
    fn carbon(&mut self, mill: &Mill, drum: &Drum) {
        let kit = self.kits.mill;
        let x = drum.axis.x;
        let is_whole = drum.step.deed == Deed::Close;
        let tools = if is_whole { [kit.tools.turned; 2] } else { kit.tools.pair[mill.hand() as usize] };
        self.drum(mill, drum, tools, CARRIED);
        // The roller turns against the drum below it, pocket on tool: half a beat after another tool met the block.
        let axis = drum.axis + Vec3::Y * ROLLER;
        let roll = -0.5 * PI + 0.5 * ROLL_STEP - mill.rolled(drum.step, x);
        self.part_of_mill(mill, kit.roller, drum.number() + 8, turned(roll, axis));
        self.bearing(mill, drum, axis);
        for (side, number) in [(-1.0, 0), (1.0, 1)] {
            let ends = [x + side * CLEAR, x + side * 0.5 * GAP];
            let number = 9000 + 2 * drum.index as u32 + number;
            self.floor(mill, ends[0].min(ends[1]), ends[0].max(ends[1]), number);
        }
        // Both hydrogens of a molecule stay in the pocket. A housing on the far side leads them away.
        self.housing(mill, axis, [DUCT[0] + DUCT[1], ROLLERS + 0.9], 20_000 + drum.index as u32);
        let sharp = self.sharpness(mill, axis);
        if !mill.is_front || is_whole || sharp <= MOLECULES_FROM[0] {
            return;
        }
        let (tool, since) = mill.meets(drum.step, x - 0.5 * PITCH);
        let left = (0..2).flat_map(|n| rows().enumerate().map(move |(row, z)| (n, row, z)));
        let left = left.filter(|(n, row, _)| mill.has_work(drum.step, loaded_by(tool - n), *row));
        let poses = left.flat_map(|(n, row, z)| {
            let angle = -0.5 * PI - (since + n as f32) * ROLL_STEP;
            let at = axis + POCKET * Vec3::new(angle.cos(), angle.sin(), 0.0) + Vec3::Z * z;
            let number = 2 * gas::seed(tool - n, row as i64, drum.index);
            [(number, at - Vec3::Z * APART), (number + 1, at + Vec3::Z * APART)]
        });
        let poses = poses.map(|(number, at)| (700_000 + number, Affine3A::from_translation(at))).collect();
        self.molecules(mill, kit.hydrogen, sharp, poses);
    }

    /// A drum that puts hydrogen on. The roller beside it carries it from a housing to the tools: some of what the molecules
    /// lose at the other drums. It gets there through the back.
    fn hydrogen(&mut self, mill: &Mill, drum: &Drum) {
        let kit = self.kits.mill;
        self.drum(mill, drum, kit.tools.hydrogen, GIVEN);
        self.floor(mill, drum.axis.x - 0.5 * GAP, drum.axis.x + 0.5 * GAP, 9000 + 2 * drum.index as u32);

        let axis = drum.axis + beside();
        // Where tools and pockets meet, seen from the roller. It turns the other way than the drum.
        let meeting = GIVEN * STEP + 0.5 * PI;
        let place = drum.axis.x + GIVEN * PITCH;
        let (tool, since) = mill.meets(drum.step, place);
        let roll = meeting - mill.rolled(drum.step, place);
        self.part_of_mill(mill, kit.roller, drum.number() + 9, turned(roll, axis));
        self.bearing(mill, drum, axis);
        let half = ROLL - 0.02;
        self.housing(mill, axis, [axis.y - half, axis.y + half], 20_000 + drum.index as u32);

        let sharp = self.sharpness(mill, axis);
        if !mill.is_front || sharp <= MOLECULES_FROM[0] {
            return;
        }
        // Half a turn brings them well out of the housing.
        let half = SITES as i64 / 2;
        let poses: Vec<_> = (-1 - half..=-1)
            .flat_map(|n| rows().enumerate().map(move |(row, z)| (n, row, z)))
            // A tool goes round once more before it meets the block.
            .filter(|(n, row, _)| mill.has_work(drum.step, tool - n + TIPS as i64, *row))
            .map(|(n, row, z)| {
                let angle = meeting - (since + n as f32) * ROLL_STEP;
                let at = axis + POCKET * Vec3::new(angle.cos(), angle.sin(), 0.0) + Vec3::Z * z;
                (700_000 + gas::seed(tool - n, row as i64, drum.index), Affine3A::from_translation(at))
            })
            .collect();
        self.molecules(mill, kit.hydrogen, sharp, poses);
    }

    /// What closes off the side of a roller that no tool gets to.
    fn housing(&mut self, mill: &Mill, axis: Vec3, [low, high]: [f32; 2], number: u32) {
        let (wall, front) = (0.8 - 0.5 * DEPTH * BAY, axis.z + LONG + 0.3);
        let housing =
            crystal(Vec3::new(axis.x + HOUSING[1], low, wall), Vec3::new(axis.x + HOUSING[0], high, front));
        self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), number, housing);
    }

    /// What holds the journals of something that turns, with this axis. Bearings stand on the back wall. Those at the
    /// front are cut away, like the wall they stand on.
    fn bearing(&mut self, mill: &Mill, drum: &Drum, axis: Vec3) {
        if self.sharpness(mill, axis) < ROUGH_BELOW[1] {
            return; // Behind the drum, nobody would see it.
        }
        let (wall, near) = (0.8 - 0.5 * DEPTH * BAY, axis.z - LONG - BEARING[2]);
        let size = Vec3::new(1.0, 1.0, near - wall);
        let number = 30_000 + drum.number() + if axis == drum.axis { 0 } else { 1 };
        let block = Affine3A::from_scale_rotation_translation(size, Quat::IDENTITY, axis.with_z(wall));
        self.solid(mill, self.kits.mill.bearing, None, number, block);
    }

    /// A drum whose tools look like the first of `tools` until they have met the block, and then like the second for so many
    /// beats.
    fn drum(&mut self, mill: &Mill, drum: &Drum, tools: [AtomsId; 2], beats: f32) {
        let kit = self.kits.mill;
        let (axis, number) = (drum.axis, drum.number());
        let (paint, solids) = match drum.step.deed {
            Deed::Give => (Some(CAPS), kit.capper),
            Deed::Lay | Deed::Close => (None, kit.drum.meshes),
        };
        let (met, since) = mill.meets(drum.step, axis.x);
        let turn = -0.5 * PI + mill.turned(drum.step, axis.x);
        let sharp = self.sharpness(mill, axis);
        // The rough ones have their tools.
        let rough = roughness(sharp);
        if rough > 0 {
            return self.solid(mill, solids[rough], None, number, turned(turn, axis));
        }
        // Row by row, solids turn into atoms, and then the drum itself: all at once, it would show.
        let as_atoms = |part: usize| sharp >= ATOMS_FROM * (1.0 + 0.04 * part as f32);
        if as_atoms(ROWS) {
            self.group_in(mill, kit.drum.atoms, paint, number, turned(turn, axis));
        } else {
            self.solid(mill, solids[0], None, number, turned(turn, axis));
        }
        if !self.shows_tools(mill, axis, sharp) {
            return;
        }
        let front = ROWS - 1;
        let nearest = axis + Vec3::Z * front as f32 * 0.5 * ROW;
        // How much the tools there look as they were recorded: all of it, if they are close and in the middle of the view.
        let close = ramp(RECORDED_FROM, 1.3 * RECORDED_FROM, self.sharpness(mill, nearest));
        let aside = (self.looks_at(mill, nearest) - axis.x).abs() / GAP;
        let is_filmed = drum.step.deed == Deed::Lay && layer::is_filmed(drum.index);
        let recorded = if is_filmed { close * (1.0 - ramp(0.7, 0.9, aside)) } else { 0.0 };
        for tool in 0..TIPS as i64 {
            // Beats since it met the block. The tools on the other half of the drum have yet to meet it.
            let ago = since + tool as f32;
            // Numbered in the order in which they meet it, so that tools at work at the same time have numbers in a row.
            let (age, count) =
                if ago < CARRIED { (ago, met - tool) } else { (ago - TIPS as f32, met - tool + TIPS as i64) };
            let tag = number + 97 * count.rem_euclid(TIPS as i64) as u32;
            let pose = leaning(age * STEP, drum.lean());
            for (row, z) in rows().enumerate() {
                let shift = Affine3A::from_translation(axis + Vec3::Z * z);
                self.stem(mill, age * STEP, shift, pose, 40_000 + tag + 11 * row as u32);
                if !as_atoms(row) {
                    self.solid(mill, kit.tool, None, tag + 11 * row as u32, shift * pose);
                    continue;
                }
                let has_work = mill.has_work(drum.step, count, row);
                let is_recorded = recorded > 0.0 && row == front && mill.cut.is_none() && has_work;
                if !(is_recorded && self.at_work(mill, drum, shift, (age, count), pose, recorded)) {
                    let look = tools[usize::from(ago < beats || !has_work)];
                    self.group(mill, look, [(tag + 11 * row as u32, shift * pose)], SOLID);
                }
                if drum.step.deed == Deed::Close && age < NEW && has_work {
                    let molecule = drum.handing_over(age, pose, shift);
                    self.group(mill, kit.tools.handed, [(50_000 + tag + 11 * row as u32, molecule)], SOLID);
                }
            }
        }
    }

    /// Whether the tools of a drum with this axis have to be drawn: if it is in the picture, or so large that one would miss
    /// their shadows.
    fn shows_tools(&self, mill: &Mill, axis: Vec3, sharp: f32) -> bool {
        let reach = DRUM + 1.0;
        2.0 * reach * sharp > CASTS || self.sees_around(mill, axis, Vec3::new(reach, reach, LONG + 1.0))
    }

    /// What holds a tool: a stem that bends as the tool swings. We draw it straight.
    fn stem(&mut self, mill: &Mill, angle: f32, shift: Affine3A, tool: Affine3A, number: u32) {
        let from = STEM[0] * Vec3::new(angle.sin(), -angle.cos(), 0.0);
        let to = tool.transform_point3(Vec3::Y * STEM[1]);
        let along = Quat::from_rotation_arc(Vec3::Y, (to - from).normalize());
        let size = Vec3::new(0.30, (to - from).length(), 0.30);
        let rod = Affine3A::from_scale_rotation_translation(size, along, 0.5 * (from + to));
        self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), number, shift * rod);
    }

    /// Shows a tool of a drum as it was filmed, together with the surface under it. It met the block `age` beats ago, and is the
    /// one numbered `count`; `row` is where the axis of the drum is in its row. False if that is not when it is at work. Over
    /// the first part of its way down, and the last of its way up, it turns from the drawn tool, which is at `pose`, into
    /// the filmed one and back; and so it does as `recorded` goes from 0 to 1.
    fn at_work(
        &mut self,
        mill: &Mill,
        drum: &Drum,
        row: Affine3A,
        (age, count): (f32, i64),
        pose: Affine3A,
        recorded: f32,
    ) -> bool {
        // Around its lowest point, a tool on a drum hardly moves up or down. That is when the recorded one rests.
        const REST: f32 = 0.05;
        let kits = self.kits;
        let Some(recording) = &kits.laying else { return false };
        let rise = DRUM * (1.0 - ((age.abs() - REST).max(0.0) * STEP).cos());
        let dwell = (age + REST) / (2.0 * REST);
        // Until it counts as part of the block, a new pair stays as the recording leaves it.
        let after = (0.0..NEW).contains(&age).then_some(1.0);
        let Some(moment) = recording.moment(rise, age < 0.0, dwell).or(after) else { return false };
        let site = Vec3::from(row.translation).with_y(SURFACE) + Vec3::X * age * PITCH;
        // Blocks are counted along the whole belt, and not from the section that the drum is in.
        let on_belt = Vec2::new(site.x + mill.origin, site.z);
        if site.z.abs() + PATCH > blocks::HALF.y {
            return false; // Recorded atoms would hang over the edge.
        }
        let Some(block) = self.on_belt.iter().find(|block| block.holds(on_belt.x, PATCH)) else { return false };
        let paint = block.paint;
        let site = Affine3A::from_translation(site);
        let copy = count.rem_euclid(3) as usize;
        let atoms = recording.atoms[copy];
        let share = recorded * (1.0 - ramp(0.6 * recording.height(), recording.height(), rise));
        let instead = (site.inverse() * row * pose, share);
        self.out.atom_updates.push((atoms, recording.atoms_at(moment, paint, mill.hand(), Some(instead))));
        // The other atoms of the unfinished layer there. Those that are not to be seen are deep in the block.
        let grown = kits.layer.grown(drum.index).iter().map(|at| mill.hand().turn(*at));
        let others = grown.filter(|at| !is_in_patch((*at - drum.step.at).with_y(0.0)));
        let mut others: Vec<Atom> = others.map(|at| Atom::new(at, Paint::Block)).collect();
        others.resize(2 * STEPS, Atom::new(Vec3::NEG_Y, Paint::Block));
        self.out.atom_updates.push((recording.tiles[copy], others));
        self.recorded.push((on_belt, recording.tiles[copy]));
        if self.out.holes.len() < crate::Frame::MOST_HOLES {
            self.out.holes.push((mill.point(site.transform_point3(Vec3::Y * SUNK)), HOLE));
        }
        // The recording trembles by itself.
        self.group(mill, atoms, [(1, site)], 0.0);
        // What holds the end of the tool goes where that has been driven.
        let holder =
            Affine3A::from_translation(share * mill.hand().turn_around(recording.aside(moment))) * row * pose;
        self.group(
            mill,
            kits.mill.tools.holder[mill.hand() as usize],
            [(count.rem_euclid(97) as u32, holder)],
            SOLID,
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It has room between the block, the duct and the next drum, and hands each hydrogen over where the tool holds it.
    #[test]
    fn the_roller_beside_a_drum_fits_and_meets_the_tools() {
        let layer = Layer::planned();
        for step in &layer.pass(0).steps {
            assert_eq!(step.deed, Deed::Give);
            let drum = Drum::new(0, step).axis.with_x(0.0).with_z(0.0);
            let axis = drum + beside();
            assert!(axis.y - ROLL > WORK + 0.2, "{} nm above the block", axis.y - ROLL - WORK);
            let below = DUCT[0] - DUCT[1] - axis.y - ROLL;
            assert!(below > 0.0, "{below} nm below the duct");
            // The tools of the next drum swing out by their own length.
            assert!(axis.x + HOUSING[1] > DRUM + 1.0 - GAP);
            let held = drum + Vec3::from(leaning(GIVEN * STEP, 0.0).translation);
            let pocket = axis + (drum - axis).normalize() * POCKET;
            assert!(held.distance(pocket) < 0.25, "{held} {pocket}");
        }
    }

    /// The tools of every drum come down where its step says.
    #[test]
    fn tools_reach_the_atoms_that_are_their_job() {
        let layer = Layer::planned();
        for section in 0..CROWN + 2 {
            for (index, step) in layer.pass(section).steps.iter().enumerate() {
                let drum = Drum::new(index, step);
                for (row, z) in rows().enumerate() {
                    let corner = row as f32 * ROW - 0.5 * ROWS as f32 * ROW;
                    assert!((drum.axis.z + z - corner - step.at.z).abs() < 1e-4, "step {index}");
                }
                assert!((drum.axis.y - DRUM - ABOVE - SURFACE - step.at.y).abs() < 1e-5, "step {index}");
            }
        }
    }

    /// Atoms that stand on other tiles are drawn as ever, so none of them may be where recorded ones take over.
    #[test]
    fn filmed_steps_have_their_surroundings_for_themselves() {
        /// From the middle of a pair to its ends, one way round or the other, nm.
        const ENDS: [Vec3; 4] = [
            Vec3::new(0.0446, 0.0, 0.0631),
            Vec3::new(-0.0446, 0.0, 0.0631),
            Vec3::new(0.0446, 0.0, -0.0631),
            Vec3::new(-0.0446, 0.0, -0.0631),
        ];
        /// Atoms have to be further out than the rim by at least this share.
        const CLEAR: f32 = 0.015;
        let layer = Layer::planned();
        let at = |step: usize| layer.pass(sights::LAYING).steps[step].at.with_y(0.0);
        let filmed: Vec<_> = (0..STEPS).filter(|step| layer::is_filmed(*step)).collect();
        for step in &filmed {
            for other in 0..*step {
                let tiles = (0..9).filter(|tile| *tile != 4).map(|tile| (tile % 3 - 1, tile / 3 - 1));
                for (x, z) in tiles {
                    let away = at(other) + Vec3::new(x as f32 * PITCH, 0.0, z as f32 * ROW) - at(*step);
                    let is_clear = ENDS.iter().all(|end| !is_in_patch((away + end) * (1.0 - CLEAR)));
                    assert!(is_clear, "{step}: {other} is {away} away on the next tile");
                }
            }
        }
        assert!(filmed.len() > 5, "{filmed:?}");
    }

    /// Atoms with how large they are drawn.
    fn sized(atoms: impl IntoIterator<Item = Atom>) -> Vec<(Vec3, f32)> {
        let size = |atom: &Atom| match atom.look[0] {
            paint if paint == Paint::Hydrogen as u8 => 0.10,
            paint if paint == Paint::Germanium as u8 => 0.18,
            _ => 0.145,
        };
        atoms.into_iter().map(|atom| (atom.position.into(), size(&atom))).collect()
    }

    /// Room between two groups of atoms, nm. Negative if they are inside each other.
    fn between(some: &[(Vec3, f32)], others: &[(Vec3, f32)]) -> f32 {
        const FAR: f32 = 0.5;
        let near = |a: Vec3, b: Vec3| (a - b).abs().max_element() < FAR;
        some.iter()
            .flat_map(|a| others.iter().filter(|b| near(a.0, b.0)).map(|b| a.0.distance(b.0) - a.1 - b.1))
            .fold(FAR, f32::min)
    }

    #[test]
    fn tools_run_into_neither_their_drum_nor_each_other() {
        let z = apm_geom::mill::rows().nth(3).expect("there are six");
        let drum = apm_geom::Crystal::carve(&apm_geom::mill::drum()).visible().into_iter();
        let drum = sized(drum.filter(|atom| (atom.position[2] - z).abs() < 1.2));
        for (name, tool, lean) in crate::library::tools_of_drums() {
            let tool = sized(tool);
            let put = |angle: f32, back: f32| -> Vec<(Vec3, f32)> {
                let pose = turned(back, Vec3::ZERO) * leaning(angle, lean);
                tool.iter().map(|(at, size)| (pose.transform_point3(*at) + Vec3::Z * z, *size)).collect()
            };
            for step in -60..60 {
                let angle = step as f32 * PI / 60.0;
                // Seen from the drum, on which the first tool points along x.
                let free = between(&put(angle, 0.5 * PI - angle), &drum);
                assert!(free > 0.0, "{name}: {free} nm from the drum at {angle}");
                let next = (angle + STEP + PI).rem_euclid(TAU) - PI;
                let free = between(&put(angle, 0.0), &put(next, 0.0));
                assert!(free > 0.0, "{name}: {free} nm from the next one at {angle}");
            }
        }
    }
}
