//! The drums, what makes their tools ready, and the tools at work.

use apm_geom::{
    crystal::Atom,
    mill::{BEARING, LONG, ROW, ROWS, rows, tool_at},
};

use super::*;
use crate::{
    factory::CASTS,
    layer,
    library::SUNK,
    recording::{HOLE, ON_TILE, PATCH, is_in_patch},
    takers::{ASIDE, OVER},
};

/// From so many pixels a nanometre on, the tools in the front row are the recorded ones.
const RECORDED_FROM: f32 = 26.0;
/// Beats after which what a tool has brought counts as part of the block.
pub(super) const NEW: f32 = 1.7;

/// One drum of a section.
pub(super) struct Drum<'a> {
    /// Its number in the section, and what it does.
    pub index: usize,
    pub step: &'a Step,
    /// Its axis. It lies so far along the drum that the tools, or the takers, meet the places that are their job.
    pub axis: Vec3,
}

impl<'a> Drum<'a> {
    pub(super) fn new(index: usize, step: &'a Step) -> Self {
        let (high, aside) = match step.deed {
            Deed::Lay => (ABOVE + DRUM, 0.0),
            Deed::Clear | Deed::Give => (OVER, ASIDE),
        };
        Self {
            index,
            step,
            axis: Vec3::new(drum(index), SURFACE + step.at.y + high, step.at.z - 0.5 * ROW - aside),
        }
    }
    pub(super) fn number(&self) -> u32 {
        10 * self.index as u32
    }
}

impl Painter<'_> {
    /// The drums of a section, the rollers that feed them, and the duct above.
    pub(super) fn drums(&mut self, mill: &Mill) {
        let layer = &self.kits.layer;
        let [low, high] = self.in_sight(mill.row).map(|x| x - mill.origin);
        let low = if mill.is_front { low } else { low.max(HIDDEN) };
        // As far as from one drum to the next, and what stands beside it.
        let near = low - 1.5 * GAP..high + 0.5 * GAP;
        for (index, step) in layer.steps(mill.section).filter(|(index, _)| near.contains(&drum(*index))) {
            let drum = Drum::new(index, step);
            self.bearing(mill, &drum, drum.axis, 0);
            match step.deed {
                Deed::Lay => self.carbon(mill, &drum),
                Deed::Clear | Deed::Give => self.hydrogen(mill, &drum),
            }
        }
        self.duct(mill, near);
    }

    /// A drum that lays pairs of carbon atoms, the roller beside it that brings acetylene, and what takes its hydrogens away.
    fn carbon(&mut self, mill: &Mill, drum: &Drum) {
        let kit = self.kits.mill;
        let x = drum.axis.x;
        self.drum(mill, drum, kit.tools.pair[mill.hand() as usize], |_| TAKEN[1] + takers::SETTLED);
        // The roller turns against the drum, pocket on tool.
        let axis = gas::Roller::of(drum).axis;
        let roll = MEETING - mill.rolled(drum.step, x);
        self.part_of_mill(mill, kit.roller, drum.number() + 8, turned(roll, axis));
        self.bearing(mill, drum, axis, 1);
        if mill.is_front {
            self.takers(mill, drum);
        }
    }

    /// Where hydrogen is fetched or put on: a wheel of takers instead of a drum.
    fn hydrogen(&mut self, mill: &Mill, drum: &Drum) {
        self.serving(mill, drum);
    }

    /// What holds the journals of something that turns, with this axis, one of several of a drum. Bearings stand on the back
    /// wall. Those at the front are cut away, like the wall they stand on.
    pub(super) fn bearing(&mut self, mill: &Mill, drum: &Drum, axis: Vec3, which: u32) {
        if self.sharpness(mill, axis) < ROUGH_BELOW[1] {
            return; // Behind the drum, nobody would see it.
        }
        let (wall, near) = (0.8 - 0.5 * DEPTH * BAY, axis.z - LONG - BEARING[2]);
        let size = Vec3::new(1.0, 1.0, near - wall);
        let number = 30_000 + drum.number() + which;
        let block = Affine3A::from_scale_rotation_translation(size, Quat::IDENTITY, axis.with_z(wall));
        self.solid(mill, self.kits.mill.bearing, None, number, block);
    }

    /// A drum whose tools look like the first of `tools` until they have met the block, and then like the second until they are
    /// ready again. How many beats that takes, `ready` says for the one that then has this number.
    fn drum(&mut self, mill: &Mill, drum: &Drum, tools: [AtomsId; 2], ready: impl Fn(i64) -> f32) {
        let kit = self.kits.mill;
        let (axis, number) = (drum.axis, drum.number());
        let solids = kit.drum.meshes;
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
            self.group(mill, kit.drum.atoms, [(number, turned(turn, axis))], SOLID);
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
        let round = (mill.section == 0).then(|| layer::round_of(drum.index)).flatten();
        let recorded = if round.is_some() { close * (1.0 - ramp(0.7, 0.9, aside)) } else { 0.0 };
        for tool in 0..TIPS as i64 {
            // Beats since it met the block. From when it is loaded, those until it meets it again count.
            let ago = since + tool as f32;
            // Numbered in the order in which they meet it, so that tools at work at the same time have numbers in a row.
            let (age, count) =
                if ago < LOADED { (ago, met - tool) } else { (ago - TIPS as f32, next_time(met - tool)) };
            let tag = number + 97 * count.rem_euclid(TIPS as i64) as u32;
            let pose = tool_at(age * STEP);
            for (row, z) in rows().enumerate() {
                let shift = Affine3A::from_translation(axis + Vec3::Z * z);
                let stem = 40_000 + tag + 11 * row as u32;
                if !as_atoms(row) {
                    self.stem(mill, age * STEP, shift, pose, stem);
                    self.solid(mill, kit.tool, None, tag + 11 * row as u32, shift * pose);
                    continue;
                }
                let has_work = mill.has_work(drum.step, count, row);
                let round = round.filter(|_| recorded > 0.0 && row == front && has_work);
                if !round
                    .is_some_and(|round| self.at_work(mill, drum, (round, recorded), (age, count), shift, pose))
                {
                    self.stem(mill, age * STEP, shift, pose, stem);
                    let look = tools[usize::from(!has_work || ago < ready(count))];
                    self.group(mill, look, [(tag + 11 * row as u32, shift * pose)], SOLID);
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
        self.rod(mill, [from, to].map(|at| shift.transform_point3(at)), 0.30, number);
        let seat = shift
            * tool
            * Affine3A::from_scale_rotation_translation(
                Vec3::new(0.52, 0.09, 0.46),
                Quat::IDENTITY,
                Vec3::Y * STEM[1],
            );
        self.solid(mill, self.kits.mill.slab, Some(Paint::Mustard), number + 1, seat);
    }

    /// A straight rod from one place to another.
    pub(super) fn rod(&mut self, mill: &Mill, [from, to]: [Vec3; 2], thick: f32, number: u32) {
        let along = Quat::from_rotation_arc(Vec3::Y, (to - from).normalize());
        let size = Vec3::new(thick, (to - from).length(), thick);
        let rod = Affine3A::from_scale_rotation_translation(size, along, 0.5 * (from + to));
        self.solid(mill, self.kits.mill.slab, Some(Paint::Slate), number, rod);
    }

    /// Shows a tool of a drum as it was calculated in the recorded round, together with the surface under it. It met the block
    /// `age` beats ago, and is the one numbered `count`; `row` is where the axis of the drum is in its row. False if that is not when it is at work. Over
    /// the first part of its way down, and the last of its way up, it turns from the drawn tool, which is at `pose`, into
    /// the filmed one and back; and so it does as `recorded` goes from 0 to 1.
    fn at_work(
        &mut self,
        mill: &Mill,
        drum: &Drum,
        (round, recorded): (usize, f32),
        (age, count): (f32, i64),
        row: Affine3A,
        pose: Affine3A,
    ) -> bool {
        let kits = self.kits;
        let Some(recording) = kits.rounds.get(round) else { return false };
        let Some((moment, share, pushed)) = stroke(recording, age, recorded) else { return false };
        let site = Vec3::from(row.translation).with_y(SURFACE) + Vec3::X * age * PITCH;
        // Blocks are counted along the whole belt, and not from the section that the drum is in.
        let on_belt = Vec2::new(site.x + mill.origin, site.z);
        if site.z.abs() + PATCH > blocks::HALF.y {
            return false; // Recorded atoms would hang over the edge.
        }
        let Some(block) = self.on_belt.iter().find(|block| block.holds(on_belt.x, PATCH)) else { return false };
        let (paint, close) = (block.paint, block.is_close);
        let site = Affine3A::from_translation(site);
        let copy = count.rem_euclid(3) as usize;
        let atoms = recording.atoms[copy];
        let instead = (site.inverse() * row * pose, share);
        let frame = recording.atoms_at(moment, paint, mill.hand(), Some(instead), pushed);
        if pushed > 0.01 {
            for (n, (a, b, color)) in recording.contacts(&frame).into_iter().enumerate() {
                let length = a.distance(b);
                let bond = Affine3A::from_scale_rotation_translation(
                    Vec3::new(0.034 * pushed, 0.034 * pushed, length),
                    Quat::from_rotation_arc(Vec3::Z, (b - a) / length),
                    0.5 * (a + b),
                );
                self.solid(mill, kits.round.unwrap(), Some(color), 70_000 + n as u32, site * bond);
            }
        }
        // The other atoms of the unfinished layer there. Those that are not to be seen are deep in the block.
        let floor = if close { layer::below_rounds() } else { &[] };
        let others = layer::around(round)
            .iter()
            .chain(floor)
            .filter(|atom| !is_in_patch((Vec3::from(atom.position) - drum.step.at).with_y(0.0)));
        let mut others: Vec<Atom> = others.copied().collect();
        // Open the neighbouring spheres gradually too, so a foreground
        // hydrogen cannot hide the new contacts. The low bits retain
        // the paint of the atom to which it belongs.
        for atom in &mut others {
            let off = Vec3::from(atom.position) - drum.step.at;
            let open = pushed * (1. - ramp(0.42, 0.82, off.with_y(0.).length()));
            atom.look[3] |= 128;
            atom.look[2] = (255. * open).round() as u8;
        }
        // Hydrogens of the adjacent covered rows also need their sticks
        // where the display opens up around the contact.
        let origin = drum.step.at.with_y(0.);
        for (n, h) in
            others.iter().enumerate().filter(|(_, a)| a.look[0] == Paint::Hydrogen as u8 && a.look[2] > 0)
        {
            let at = Vec3::from(h.position) - origin;
            let beside = others
                .iter()
                .filter(|a| a.look[0] != Paint::Hydrogen as u8)
                .map(|a| Vec3::from(a.position) - origin);
            let inside =
                frame.iter().filter(|a| a.look[0] != Paint::Hydrogen as u8).map(|a| Vec3::from(a.position));
            if let Some(c) = beside.chain(inside).find(|p| at.distance_squared(*p) < 0.125_f32.powi(2)) {
                self.rod(
                    mill,
                    [at, c].map(|p| site.transform_point3(p)),
                    0.012 * f32::from(h.look[2]) / 255.,
                    72_000 + n as u32,
                );
            }
        }
        self.out.atom_updates.push((atoms, frame));
        others.resize(ON_TILE, Atom::new(Vec3::NEG_Y, Paint::Block));
        self.out.atom_updates.push((recording.tiles[copy], others));
        self.recorded.push((on_belt, recording.tiles[copy]));
        if self.out.holes.len() < crate::Frame::MOST_HOLES {
            // In the top of what is drawn of the block there.
            let top = if close { SUNK - LAYER } else { SUNK };
            self.out.holes.push((mill.point(site.transform_point3(Vec3::Y * top)), HOLE));
            // Continue the crystal beneath the calculated layers. A ray
            // through the open web must not reach the far wall of the mill.
            let under = site
                * Affine3A::from_scale_rotation_translation(
                    Vec3::new(1.6, 0.13, 1.6),
                    Quat::IDENTITY,
                    -Vec3::Y * 0.37,
                );
            self.solid(mill, kits.mill.slab, Some(paint), drum.number() + 9, under);
        }
        self.group(mill, atoms, [(1, site)], -pushed);
        // What holds the end of the tool goes where that has been driven.
        let holder = site * recording.holder(moment, instead.0, share);
        let local = row.inverse() * holder;
        self.stem(mill, age * STEP, row, local, 40_000 + drum.number());
        self.group(
            mill,
            kits.mill.tools.holder[mill.hand() as usize],
            [(count.rem_euclid(97) as u32, holder)],
            0.,
        );
        true
    }
}

/// Sample time and weights of the recorded grip and surface. The
/// nominal height follows the drum, with a short dwell at the bottom.
fn stroke(run: &crate::recording::Recording, age: f32, close: f32) -> Option<(f32, f32, f32)> {
    const REST: f32 = 0.05;
    if age >= NEW {
        return None;
    }
    let rise = DRUM * (1.0 - ((age.abs() - REST).max(0.0) * STEP).cos());
    let dwell = (age + REST) / (2.0 * REST);
    let gone = run.leaves() / STEP + REST;
    let moment = run
        .moment(rise, age < 0., dwell)
        .or_else(|| (age >= gone).then(|| run.later((age - gone) / (0.8 * NEW - gone))))?;
    let share = close * (1. - ramp(0.5 * run.height(), run.height(), rise));
    let pushed = if age < 0. { share } else { close * (1. - ramp(0.85 * NEW, NEW, age)) };
    Some((moment, share, pushed))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tools of every drum come down where its step says.
    #[test]
    fn tools_reach_the_atoms_that_are_their_job() {
        let layer = Layer::planned();
        for section in 0..layer::PERIOD {
            for (index, step) in layer.pass(section).steps.iter().enumerate() {
                let drum = Drum::new(index, step);
                for (row, z) in rows().enumerate() {
                    let corner = row as f32 * ROW - 0.5 * ROWS as f32 * ROW;
                    let aside = if step.deed == Deed::Lay { 0.0 } else { ASIDE };
                    assert!((drum.axis.z + z + aside - corner - step.at.z).abs() < 1e-4, "step {index}");
                }
                // As far above its place as in the trials.
                let above = drum.axis.y - SURFACE - step.at.y;
                let wanted = if step.deed == Deed::Lay { DRUM + ABOVE } else { OVER };
                assert!((above - wanted).abs() < 1e-5, "step {index}");
            }
        }
    }

    /// Atoms that stand on other tiles are drawn as ever, so none of them may be where calculated ones take over.
    #[test]
    fn calculated_steps_have_their_surroundings_for_themselves() {
        /// Atoms have to be further out than the rim by at least this share.
        const CLEAR: f32 = 0.015;
        let layer = Layer::planned();
        for (round, step) in layer::calculated().into_iter().enumerate() {
            let (at, atoms) = (layer.pass(sights::LAYING).steps[step].at, layer::around(round));
            for atom in atoms {
                let tiles = (0..9).filter(|tile| *tile != 4).map(|tile| (tile % 3 - 1, tile / 3 - 1));
                for (x, z) in tiles {
                    let away = Vec3::from(atom.position) + Vec3::new(x as f32 * PITCH, 0.0, z as f32 * ROW) - at;
                    assert!(!is_in_patch(away.with_y(0.0) * (1.0 - CLEAR)), "{away} is on the next tile");
                }
            }
            assert!(atoms.len() > 100, "{}", atoms.len());
        }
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
    fn tilted_strokes_keep_clear_and_move_continuously() {
        let runs = crate::recording::Recording::row(&mut crate::frame::Assets::default());
        let atoms = crate::library::pair_tool();
        let rest = sized(
            atoms
                .iter()
                .filter(|a| a.part == apm_md::build::ridge_tool::Part::Rest)
                .map(|a| Atom::new(a.at, a.paint)),
        );
        let loaded = sized(crate::library::loaded_tool());
        let put = |group: &[(Vec3, f32)], pose: Affine3A| {
            group.iter().map(|&(at, r)| (pose.transform_point3(at), r)).collect::<Vec<_>>()
        };
        let mut worst = 0f32;
        for run in runs {
            let mut last = Vec::new();
            for tick in -600..1700 {
                let age = tick as f32 * 0.001;
                let Some((t, share, pushed)) = stroke(&run, age, 1.) else { continue };
                let site = Affine3A::from_translation(Vec3::new(age * PITCH, -DRUM - LAYER - ABOVE, 0.));
                let pose = site.inverse() * tool_at(age * STEP);
                let head = run.atoms_at(t, Paint::Block, Hand::AsFilmed, Some((pose, share)), pushed);
                let holder = site * run.holder(t, pose, share);
                let mut whole = put(&rest, holder);
                whole.extend(put(&sized(head), site));
                for ((at, _), prev) in whole.iter().zip(&last) {
                    worst = worst.max(at.distance(*prev));
                }
                last = whole.iter().map(|p| p.0).collect();
                if tick % 10 == 0 && share > 0. {
                    for offset in [-1., 1.] {
                        let adjacent = put(&loaded, tool_at((age + offset) * STEP));
                        let free = between(&whole, &adjacent);
                        assert!(free > 0., "tangent {free} at {age}");
                        let across =
                            put(&loaded, Affine3A::from_translation(Vec3::Z * ROW * offset) * tool_at(age * STEP));
                        let free = between(&whole, &across);
                        assert!(free > 0., "across {free} at {age}");
                    }
                }
            }
        }
        // Include both the rolling tip and the faster outer arc of
        // the swivel, in nm per thousandth of a pitch.
        assert!(worst < 0.006 * PITCH, "largest step {worst}");
    }

    #[test]
    fn tools_run_into_neither_their_drum_nor_each_other() {
        let z = apm_geom::mill::rows().nth(3).expect("there are six");
        let drum = apm_geom::Crystal::carve(&apm_geom::mill::drum()).visible().into_iter();
        let drum = sized(drum.filter(|atom| (atom.position[2] - z).abs() < 1.2));
        {
            let tool = sized(crate::library::loaded_tool());
            let put = |angle: f32, back: f32| -> Vec<(Vec3, f32)> {
                let pose = turned(back, Vec3::ZERO) * tool_at(angle);
                tool.iter().map(|(at, size)| (pose.transform_point3(*at) + Vec3::Z * z, *size)).collect()
            };
            for step in -60..60 {
                let angle = step as f32 * PI / 60.0;
                // Seen from the drum, on which the first tool points along x.
                let free = between(&put(angle, 0.5 * PI - angle), &drum);
                assert!(free > 0.0, "{free} nm from the drum at {angle}");
                let next = (angle + STEP + PI).rem_euclid(TAU) - PI;
                let free = between(&put(angle, 0.0), &put(next, 0.0));
                assert!(free > 0.0, "{free} nm from the next one at {angle}");
            }
        }
    }
}
