//! The drums, what makes their tools ready, and the tools at work.

use apm_geom::mill::{DUCT, JOURNAL, LONG, ROW, ROWS, rows};
use glam::Vec2;

use super::*;
use crate::{layer, recording::PATCH};

/// How far the hydrogens of a molecule are from its middle.
const APART: f32 = 0.166;

/// From so many pixels a nanometre on, the tools in the front row are the recorded ones.
const RECORDED_FROM: f32 = 26.0;
/// Room between the floor of the duct and the axis of a roller.
const CLEAR: f32 = 2.5;
/// How far the housing beside a roller reaches, from its axis.
const HOUSING: [f32; 2] = [-0.9, -3.0];

/// One drum of a section.
struct Drum<'a> {
    /// Its number in the section, and what it does.
    index: usize,
    step: &'a Step,
    /// Its axis. It lies so far along the drum that the tools meet the row of atoms that is their job.
    axis: Vec3,
}

impl<'a> Drum<'a> {
    fn new(index: usize, step: &'a Step) -> Self {
        let raised = if step.deed == Deed::Lay { 0.0 } else { HIGHER + step.at.y };
        let axis = Vec3::new(drum(index), DRUMS + raised, step.at.z - 0.5 * ROW);
        Self { index, step, axis }
    }
    fn number(&self) -> u32 {
        10 * self.index as u32
    }
}

/// Where the roller is that takes hydrogen off the tools of a drum, or puts it on them, seen from the axis of the drum.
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
        let range = [low - 1.5 * GAP, high + 1.5 * GAP].map(|x| ((x - FIRST) / GAP).max(0.0) as usize);
        for (index, step) in layer.steps.iter().enumerate().take(range[1]).skip(range[0]) {
            let drum = Drum::new(index, step);
            self.bearing(mill, &drum, drum.axis);
            match step.deed {
                Deed::Lay => self.carbon(mill, &drum),
                Deed::Take | Deed::Give => self.hydrogen(mill, &drum),
            }
        }
        self.closed(mill);
    }

    /// A drum that lays pairs of carbon atoms, and the roller above it that brings them.
    fn carbon(&mut self, mill: &Mill, drum: &Drum) {
        let kit = self.kits.mill;
        let Vec3 { x, z, .. } = drum.axis;
        self.drum(mill, drum, [kit.tools.loaded, kit.tools.bare], CARRIED);
        // The roller turns against the drum below it, pocket on tool: half a beat after another tool met the block.
        let axis = Vec3::new(x, ROLLERS, z);
        let roll = -0.5 * PI + 0.5 * STEP - mill.turned(drum.step, x);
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
        if !mill.is_front || sharp <= MOLECULES_FROM[0] {
            return;
        }
        let (tool, since) = mill.meets(drum.step, x - 0.5 * PITCH);
        let left = (0..2).flat_map(|n| rows().enumerate().map(move |(row, z)| (n, row, z)));
        let poses = left.flat_map(|(n, row, z)| {
            let angle = -0.5 * PI - (since + n as f32) * STEP;
            let at = axis + POCKET * Vec3::new(angle.cos(), angle.sin(), 0.0) + Vec3::Z * z;
            let number = 2 * gas::seed(tool - n, row as i64, drum.index);
            [(number, at - Vec3::Z * APART), (number + 1, at + Vec3::Z * APART)]
        });
        let poses = poses.map(|(number, at)| (700_000 + number, Affine3A::from_translation(at))).collect();
        self.molecules(mill, kit.hydrogen, sharp, poses);
    }

    /// A drum that takes hydrogen off, or puts it on. The roller beside it carries the hydrogen from the tools into a
    /// housing, or the other way. What some drums take, others give: that leads through the back.
    fn hydrogen(&mut self, mill: &Mill, drum: &Drum) {
        let kit = self.kits.mill;
        let is_taking = drum.step.deed == Deed::Take;
        let looks = [kit.tools.open, kit.tools.used];
        self.drum(mill, drum, if is_taking { looks } else { [looks[1], looks[0]] }, GIVEN);
        self.floor(mill, drum.axis.x - 0.5 * GAP, drum.axis.x + 0.5 * GAP, 9000 + 2 * drum.index as u32);

        let axis = drum.axis + beside();
        // Where tools and pockets meet, seen from the roller. It turns the other way than the drum.
        let meeting = GIVEN * STEP + 0.5 * PI;
        let place = drum.axis.x + GIVEN * PITCH;
        let (tool, since) = mill.meets(drum.step, place);
        let roll = meeting - mill.turned(drum.step, place);
        self.part_of_mill(mill, kit.roller, drum.number() + 9, turned(roll, axis));
        self.bearing(mill, drum, axis);
        let half = DRUM - 0.02;
        self.housing(mill, axis, [axis.y - half, axis.y + half], 20_000 + drum.index as u32);

        let sharp = self.sharpness(mill, axis);
        if !mill.is_front || sharp <= MOLECULES_FROM[0] {
            return;
        }
        // Half a turn takes them well into the housing, or out of it.
        let half = TIPS as i64 / 2;
        let carried = if is_taking { 0..=half } else { -1 - half..=-1 };
        let poses: Vec<_> = carried
            .flat_map(|n| rows().enumerate().map(move |(row, z)| (n, row, z)))
            .map(|(n, row, z)| {
                let angle = meeting - (since + n as f32) * STEP;
                let at = axis + POCKET * Vec3::new(angle.cos(), angle.sin(), 0.0) + Vec3::Z * z;
                (700_000 + gas::seed(tool - n, row as i64, drum.index), Affine3A::from_translation(at))
            })
            .collect();
        self.molecules(mill, kit.hydrogen, sharp, poses);
    }

    /// What closes off the side of a roller that no tool gets to.
    fn housing(&mut self, mill: &Mill, axis: Vec3, [low, high]: [f32; 2], number: u32) {
        let (wall, front) = (0.8 - 0.5 * DEPTH * BAY, axis.z + LONG + 0.3);
        let housing = span(Vec3::new(axis.x + HOUSING[1], low, wall), Vec3::new(axis.x + HOUSING[0], high, front));
        self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), number, housing);
    }

    /// What holds the journals of something that turns, with this axis. Bearings stand on the back wall. Those at the
    /// front are cut away, like the wall they stand on.
    fn bearing(&mut self, mill: &Mill, drum: &Drum, axis: Vec3) {
        if self.sharpness(mill, axis) < ROUGH_BELOW[1] {
            return; // Behind the drum, nobody would see it.
        }
        const HALF: f32 = JOURNAL[1] + 0.45;
        let (wall, near) = (0.8 - 0.5 * DEPTH * BAY, axis.z - LONG - 0.5 * JOURNAL[0]);
        let half = Vec3::new(HALF, HALF, 0.0);
        let block = span(axis.with_z(wall) - half, axis.with_z(near) + half);
        let number = 30_000 + drum.number() + if axis == drum.axis { 0 } else { 1 };
        self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), number, block);
    }

    /// A drum whose tools look like the first of `tools` until they have met the block, and then like the second for so many
    /// beats.
    fn drum(&mut self, mill: &Mill, drum: &Drum, tools: [AtomsId; 2], beats: f32) {
        let kit = self.kits.mill;
        let (axis, number) = (drum.axis, drum.number());
        let (met, since) = mill.meets(drum.step, axis.x);
        let turn = -0.5 * PI + mill.turned(drum.step, axis.x);
        let sharp = self.sharpness(mill, axis);
        // The rough ones have their tools.
        let rough = roughness(sharp);
        if rough > 0 {
            return self.solid(mill, kit.drum.meshes[rough], None, number, turned(turn, axis));
        }
        // Row by row, solids turn into atoms, and then the drum itself: all at once, it would show.
        let as_atoms = |part: usize| sharp >= ATOMS_FROM * (1.0 + 0.04 * part as f32);
        for (row, z) in rows().enumerate().filter(|(row, _)| !as_atoms(*row)) {
            let pose = turned(turn, axis + Vec3::Z * z);
            self.solid(mill, kit.spikes, None, number + 1 + 1000 * (1 + row as u32), pose);
        }
        if as_atoms(ROWS) {
            self.group(mill, kit.drum.atoms, [(number, turned(turn, axis))], SOLID);
        } else {
            self.solid(mill, kit.drum.meshes[0], None, number, turned(turn, axis));
        }
        if !as_atoms(0) {
            return;
        }
        let front = ROWS - 1;
        let nearest = axis + Vec3::Z * front as f32 * 0.5 * ROW;
        // How much the tools there look as they were recorded: all of it, if they are close and in the middle of the view.
        let close = ramp(RECORDED_FROM, 1.3 * RECORDED_FROM, self.sharpness(mill, nearest));
        let aside = (self.looks_at(mill, nearest) - axis.x).abs() / GAP;
        let film = layer::film(drum.index).filter(|_| mill.section == 0);
        let recorded = if film.is_some() { close * (1.0 - ramp(0.7, 0.9, aside)) } else { 0.0 };
        for tool in 0..TIPS as i64 {
            // Beats since it met the block. The tools on the other half of the drum have yet to meet it.
            let ago = since + tool as f32;
            // Numbered in the order in which they meet it, so that tools at work at the same time have numbers in a row.
            let (age, count) =
                if ago < CARRIED { (ago, met - tool) } else { (ago - TIPS as f32, met - tool + TIPS as i64) };
            let tag = number + 97 * count.rem_euclid(TIPS as i64) as u32;
            let pose = tool_at(age * STEP);
            for (row, z) in rows().enumerate().filter(|(row, _)| as_atoms(*row)) {
                let shift = Affine3A::from_translation(axis + Vec3::Z * z);
                let is_recorded = recorded > 0.0 && row == front;
                if !(is_recorded && self.at_work(mill, film, shift, (age, count), pose, recorded)) {
                    let look = tools[usize::from(ago < beats)];
                    self.group(mill, look, [(tag + 11 * row as u32, shift * pose)], SOLID);
                }
                self.stem(mill, age * STEP, shift, 40_000 + tag + 11 * row as u32);
            }
        }
    }

    /// What holds a tool that does not point straight away from the axis: a short rod from its socket.
    fn stem(&mut self, mill: &Mill, angle: f32, shift: Affine3A, number: u32) {
        let from = SOCKET[0] * Vec3::new(angle.sin(), -angle.cos(), 0.0);
        let to = tool_at(angle).transform_point3(Vec3::Y * SOCKET[1]);
        let reach = (to - from).length();
        if reach < 0.12 {
            return;
        }
        let along = Quat::from_rotation_arc(Vec3::Y, (to - from) / reach);
        let size = Vec3::new(0.42, reach + 0.3, 0.42);
        let rod = Affine3A::from_scale_rotation_translation(size, along, 0.5 * (from + to));
        self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), number, shift * rod);
    }

    /// Shows a tool as it was filmed, together with the surface under it. It met the block `age` beats ago, and is the one
    /// numbered `count`; `row` is where the axis of its drum is in its row. False if that is not when it is at work. Over
    /// the first part of its way down, and the last of its way up, it turns from the drawn tool, which is at `pose`, into
    /// the filmed one and back; and so it does as `recorded` goes from 0 to 1.
    fn at_work(
        &mut self,
        mill: &Mill,
        film: Option<&str>,
        row: Affine3A,
        (age, count): (f32, i64),
        pose: Affine3A,
        recorded: f32,
    ) -> bool {
        // Around its lowest point, a tool on a drum hardly moves up or down. That is when the recorded one rests.
        const REST: f32 = 0.05;
        let Some(recording) = self.kits.lab.iter().find(|recording| Some(&*recording.name) == film) else {
            return false;
        };
        let rise = DRUM * (1.0 - ((age.abs() - REST).max(0.0) * STEP).cos());
        let dwell = (age + REST) / (2.0 * REST);
        let Some(moment) = recording.moment(rise, age < 0.0, dwell) else { return false };
        let site = Vec3::from(row.translation).with_y(SURFACE) + Vec3::X * age * PITCH;
        let Some(block) = self.on_belt.iter().find(|block| block.holds(site.x, PATCH)) else { return false };
        let paint = block.paint;
        let site = Affine3A::from_translation(site);
        let atoms = recording.atoms[count.rem_euclid(3) as usize];
        let share = recorded * (1.0 - ramp(0.6 * recording.height(), recording.height(), rise));
        let instead = (site.inverse() * row * pose, share);
        self.out.atom_updates.push((atoms, recording.atoms_at(moment, paint, Some(instead))));
        self.recorded.push(Vec2::new(site.translation.x, site.translation.z));
        if self.out.holes.len() < crate::Frame::MOST_HOLES {
            self.out.holes.push((mill.point(site.transform_point3(Vec3::Y * SUNK)), PATCH));
        }
        // The recording trembles by itself.
        self.group(mill, atoms, [(1, site)], 0.0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It has room between the block, the duct and the next drum, and takes each hydrogen where the tool holds it.
    #[test]
    fn the_roller_beside_a_drum_fits_and_meets_the_tools() {
        const HYDROGEN: f32 = 0.106;
        // The highest place that any of them works at.
        let highest = crate::layer::steps().iter().map(|step| step.at.y).fold(0.0, f32::max);
        for raised in [0.0, highest] {
            let drum = Vec3::new(0.0, DRUMS + HIGHER + raised, 0.0);
            let axis = drum + beside();
            assert!(axis.y - DRUM > WORK + 0.2, "{} nm above the block", axis.y - DRUM - WORK);
            let below = DUCT[0] - DUCT[1] - axis.y - DRUM;
            assert!(below > 0.0, "{below} nm below the duct");
            // The tools of the next drum swing out by their own length.
            assert!(axis.x + HOUSING[1] > DRUM + 1.0 - GAP);
            let held = drum + Vec3::from(tool_at(GIVEN * STEP).translation) * (1.0 + HYDROGEN / DRUM);
            let pocket = axis + (drum - axis).normalize() * POCKET;
            assert!(held.distance(pocket) < 0.1, "{held} {pocket}");
        }
    }

    /// The tools of every drum come down where its step says.
    #[test]
    fn tools_reach_the_atoms_that_are_their_job() {
        for (index, step) in crate::layer::steps().iter().enumerate() {
            let drum = Drum::new(index, step);
            for (row, z) in rows().enumerate() {
                let corner = row as f32 * ROW - 0.5 * ROWS as f32 * ROW;
                assert!((drum.axis.z + z - corner - step.at.z).abs() < 1e-4, "step {index}");
            }
            let end = drum.axis.y - DRUM;
            assert!((0.0..0.4).contains(&(end - SURFACE - step.at.y)), "step {index}");
        }
    }
}
