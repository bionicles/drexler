//! Encounters of the layer with the tool present.

use glam::{DVec3, dvec3};

use super::growth::Stage;
use super::{Carbon, Encounter, Group, Identity, Kind, State, boundary};
use crate::build::{COLUMNS, Tool};
use crate::covalent::SurrogateBond;
use crate::scenario::placement::GERMANIUM;
use crate::scenario::tool_run::{Aim, Approach, ToolExperiment, ToolRun};
use crate::structure::{Motion, Role, Structure};

/// The bond that stands in for Ge–H in the tool that gives hydrogen, with the atoms still to be
/// filled in.
///
/// * **Energy.** 3.51 eV for the germanium tool against 4.12 eV for the same bond of its carbon
///   twin (Freitas & Merkle, *J. Comput. Theor. Nanosci.* **5**, 760 (2008), tool HDon).
/// * **Length.** 1.525 Å in germane, in place of 1.09 Å.
/// * **Stretch.** Gives 0.55 of the stiffness of C–H, the ratio of the two stretching force
///   constants of germane and methane (about 2.8 and 5.0 mdyn/Å).
pub const GERMANIUM_HYDRIDE: SurrogateBond =
    SurrogateBond { atoms: [0, 0], strength: 0.85, stretch: 1.24, length: 1.525, reference: 1.09 };

/// Distances of the tip from the target carbon, along the axis of the tool.
fn approach(kind: Kind) -> Approach {
    match kind {
        Kind::Take => Approach { start: 5.5, lowest: 2.55, end: 7.0 },
        Kind::Lay => Approach { start: 5.0, lowest: 1.45, end: 6.0 },
        Kind::Give => Approach { start: 5.0, lowest: 1.15, end: 6.0 },
    }
}

/// Direction that leans `lean.0` degrees from the vertical, towards `lean.1` degrees from *x*.
pub fn axis(lean: (f64, f64)) -> DVec3 {
    let (tilt, towards) = (lean.0.to_radians(), lean.1.to_radians());
    dvec3(tilt.sin() * towards.cos(), tilt.sin() * towards.sin(), tilt.cos())
}

/// Sets up `encounter` on `state` with a tool that leans by `lean`.
pub fn experiment(state: &State, encounter: &Encounter, lean: (f64, f64)) -> Result<ToolExperiment, String> {
    let site = state.carbon(encounter.carbon, encounter.place).ok_or("the carbon is not there")?;
    let slab = state.structure.clone();
    let count = slab.atoms.len();
    let aim = Aim { target: slab.atoms[site].position, axis: axis(lean), boundary: boundary() };
    let course = approach(encounter.kind);
    Ok(match encounter.kind {
        Kind::Take => {
            let hydrogen = state.hydrogen(site, encounter.side).ok_or("there is no hydrogen to take")?;
            let tool = Tool::new();
            let forms = (hydrogen, count + tool.tip);
            ToolExperiment::aimed(slab, tool, aim, course, forms, (site, hydrogen), Vec::new())
        }
        Kind::Lay => {
            let mut tool = Tool::new();
            for carbon in [tool.inner, tool.tip] {
                let atom = &mut tool.structure.atoms[carbon];
                atom.role = Role::Payload;
                atom.position.z -= GERMANIUM.length - GERMANIUM.reference;
            }
            let [apex, inner, tip] = [tool.apex, tool.inner, tool.tip].map(|i| count + i);
            let bond = SurrogateBond { atoms: [apex as u32, inner as u32], ..GERMANIUM };
            ToolExperiment::aimed(slab, tool, aim, course, (site, tip), (apex, inner), vec![bond])
        }
        Kind::Give => {
            let mut tool = Tool::with_hydrogen();
            let atom = &mut tool.structure.atoms[tool.tip];
            atom.role = Role::Payload;
            atom.position.z -= GERMANIUM_HYDRIDE.length - GERMANIUM_HYDRIDE.reference;
            let [apex, tip] = [tool.apex, tool.tip].map(|i| count + i);
            let bond = SurrogateBond { atoms: [apex as u32, tip as u32], ..GERMANIUM_HYDRIDE };
            ToolExperiment::aimed(slab, tool, aim, course, (site, tip), (apex, tip), vec![bond])
        }
    })
}

/// The surface that `run` left behind, without the tool, relaxed.
pub fn result(state: &State, encounter: &Encounter, experiment: &ToolExperiment, run: &ToolRun) -> State {
    let mut after = state.clone();
    let count = state.structure.atoms.len();
    let atoms = &run.last.atoms;
    after.structure = Structure { atoms: atoms[..count].to_vec() };
    let key = (encounter.carbon, encounter.place);
    match encounter.kind {
        Kind::Take => {
            after.forget(experiment.breaks.1);
            *after.hydrogens.entry(key).or_default() -= 1;
        }
        Kind::Lay => {
            for (carbon, atom) in [(Carbon::A, experiment.tip), (Carbon::B, experiment.breaks.1)] {
                after.add(Identity::Carbon(carbon, encounter.place), atoms[atom].position);
            }
        }
        Kind::Give => {
            after.add(Identity::Hydrogen, atoms[experiment.tip].position);
            *after.hydrogens.entry(key).or_default() += 1;
        }
    }
    for atom in &mut after.structure.atoms {
        atom.velocity = DVec3::ZERO;
        debug_assert_ne!(atom.motion, Motion::Driven);
    }
    after.energy = after.relax(20_000);
    after
}

/// The shortest distance in `run` between the upper carbon of the C₂ group and a lower atom of
/// another pair that it should bond to, Å. `None` if there is none, or no C₂.
pub fn nearest_neighbor(
    state: &State,
    encounter: &Encounter,
    experiment: &ToolExperiment,
    run: &ToolRun,
) -> Option<f64> {
    if encounter.kind != Kind::Lay {
        return None;
    }
    let upper = experiment.breaks.1;
    let others = encounter.place.lowers().into_iter().skip(1);
    let others: Vec<usize> = others.filter_map(|p| state.carbon(Carbon::A, p)).collect();
    let distances = (0..run.trajectory.frame_count()).flat_map(|frame| {
        let positions = run.trajectory.structure(frame).positions();
        let distance = |&i: &usize| boundary().displacement(positions[upper], positions[i]).length();
        others.iter().map(distance).collect::<Vec<_>>()
    });
    distances.min_by(f64::total_cmp)
}

/// Speed of the handle in the trials, m/s. Twice that of the other tool runs, for want of time.
pub const TRIAL_SPEED: f64 = 100.0;

/// One way of doing one encounter with a tool.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trial {
    /// Number of the group in [`sequence`](super::sequence).
    pub group: usize,
    /// Number of the encounter within the group.
    pub encounter: usize,
    /// Lean of the tool: degrees from the vertical, and the direction, degrees from *x* to *y*.
    pub lean: (f64, f64),
    /// How far the tool moves aside before it leaves, Å.
    pub swing: [f64; 3],
    /// Whether the hydrogen on the edge of the finished row, which should be gone before C₂ comes,
    /// is still there.
    pub edge_capped: bool,
    /// Least distance of the tip from the target carbon, if not the usual one, Å.
    pub lowest: Option<f64>,
    /// Seeds `1..=seeds` are run.
    pub seeds: u64,
}

/// Everything that was tried, whatever came of it.
pub fn trials() -> Vec<Trial> {
    const STILL: [f64; 3] = [0.0; 3];
    // Groups with a certain surrounding.
    const ALONE: usize = 0;
    const SECOND_IN_FIRST_ROW: usize = 3;
    const ROW_START: usize = 45;
    const CORNER: usize = 48;
    const ROW_END: usize = 53;
    const TRENCH_START: usize = 81;
    const TRENCH: usize = 83;
    const CLOSING: usize = 89;
    let lay = |group, tilt, towards, edge_capped, swing| {
        // In the first row there is no edge hydrogen to take off before.
        let encounter = if group < COLUMNS { 1 } else { 2 };
        Trial { group, encounter, lean: (tilt, towards), swing, edge_capped, lowest: None, seeds: 1 }
    };
    let other = |group, encounter, lean, lowest| Trial {
        group,
        encounter,
        lean,
        swing: STILL,
        edge_capped: false,
        lowest,
        seeds: 1,
    };
    let thrice = |trial| Trial { seeds: 3, ..trial };
    vec![
        // On the open surface, to know whether a tool works at all.
        other(ALONE, 0, (0.0, 0.0), None),
        other(ALONE, 2, (0.0, 0.0), None),
        lay(SECOND_IN_FIRST_ROW, 0.0, 0.0, false, STILL),
        // Next to a finished row, whose nearest edge bond is open.
        lay(ROW_START, 0.0, 30.0, false, STILL),
        lay(ROW_START, 20.0, 30.0, false, STILL),
        thrice(lay(ROW_START, 15.0, 60.0, false, STILL)),
        lay(ROW_START, 0.0, 60.0, false, [1.2, 2.1, -1.5]),
        lay(ROW_START, 15.0, 60.0, false, [0.8, 1.4, -1.2]),
        lay(ROW_START, 15.0, 60.0, false, [2.0, 3.5, -2.0]),
        // Next to a finished row and the last pair. Their open edge bonds have paired up.
        lay(CORNER, 0.0, 30.0, false, STILL),
        lay(CORNER, 15.0, 30.0, false, STILL),
        lay(CORNER, 30.0, 30.0, false, STILL),
        lay(CORNER, 0.0, 30.0, false, [1.26, 0.73, -0.5]),
        lay(CORNER, 15.0, 30.0, false, [1.0, 0.58, -0.4]),
        // The same with only the bond of the last pair open.
        thrice(lay(CORNER, 0.0, 30.0, true, STILL)),
        lay(CORNER, 15.0, 30.0, true, STILL),
        lay(CORNER, 30.0, 30.0, true, STILL),
        lay(CORNER, 20.0, 0.0, true, STILL),
        thrice(lay(CORNER, 25.0, 0.0, true, STILL)),
        lay(CORNER, 35.0, 0.0, true, STILL),
        lay(CORNER, 0.0, 30.0, true, [1.26, 0.73, -0.5]),
        lay(CORNER, 0.0, 30.0, true, [1.4, 0.0, -0.5]),
        lay(CORNER, 0.0, 30.0, true, [2.0, 0.0, -0.9]),
        lay(CORNER, 0.0, 30.0, true, [2.6, 0.4, -1.3]),
        lay(CORNER, 0.0, 30.0, true, [2.5, 0.0, -2.0]),
        lay(CORNER, 0.0, 30.0, true, [3.2, 0.0, -1.5]),
        lay(CORNER, 15.0, 0.0, true, [1.5, 0.0, -1.2]),
        lay(CORNER, 15.0, 0.0, true, [4.5, 0.0, -1.5]),
        lay(CORNER, 20.0, 0.0, true, [2.0, 0.0, -1.5]),
        lay(CORNER, 25.0, 0.0, true, [1.5, 0.0, -1.2]),
        lay(CORNER, 25.0, 0.0, true, [4.0, 0.0, -2.5]),
        lay(CORNER, 30.0, 0.0, true, [3.0, 0.0, -1.5]),
        lay(ROW_END, 0.0, 30.0, false, STILL),
        // Between two rows.
        lay(TRENCH_START, 0.0, 30.0, false, STILL),
        lay(TRENCH_START, 15.0, 30.0, false, STILL),
        lay(TRENCH, 0.0, 30.0, false, STILL),
        lay(CLOSING, 0.0, 30.0, false, STILL),
        // Hydrogen in an inner corner.
        other(CORNER, 0, (0.0, 0.0), None),
        other(CORNER, 0, (0.0, 0.0), Some(2.2)),
        other(CORNER, 1, (45.0, 270.0), None),
        other(CORNER, 1, (55.0, 270.0), Some(2.0)),
        other(CORNER, 3, (0.0, 0.0), None),
        other(CORNER, 4, (45.0, 270.0), None),
    ]
}

impl Trial {
    /// The state before, the encounter, and the experiment. The encounters before this one are
    /// replaced by their products. `stages` are those of the first row at least.
    pub fn set_up(
        &self,
        groups: &[Group],
        stages: &[Stage],
    ) -> Result<(State, Encounter, ToolExperiment), String> {
        let group = &groups[self.group];
        let along = group.place.row == 0;
        let mut state = match self.group {
            0 => State::bare(),
            // Within the first row the open bonds are not where they are in a finished one.
            g if along => {
                let before = stages.iter().rfind(|s| s.group + 1 == g).ok_or("the chain is missing")?;
                State::restore(&before.after)
            }
            g => State::after(&groups[..g]),
        };
        for (n, encounter) in group.encounters[..self.encounter].iter().enumerate() {
            if !(self.edge_capped && n == 1) {
                state.advance(encounter, (30.0, if along { 0.0 } else { 30.0 }), 7)?;
            }
        }
        let encounter = group.encounters[self.encounter];
        let mut experiment = experiment(&state, &encounter, self.lean)?;
        experiment.swing = DVec3::from_array(self.swing);
        experiment.approach.lowest = self.lowest.unwrap_or(experiment.approach.lowest);
        Ok((state, encounter, experiment))
    }

    /// In words.
    pub fn course(&self, experiment: &ToolExperiment) -> String {
        let Approach { start, lowest, end } = experiment.approach;
        let mut words = match self.lean {
            (0.0, _) => "tool upright".to_string(),
            (tilt, towards) => format!("tool leans {tilt} degrees towards {towards} degrees from x"),
        };
        words += &format!("; tip from {start} to {lowest} to {end} Å from the carbon");
        if self.swing != [0.0; 3] {
            words += &format!("; moves aside by {:?} Å before it leaves", self.swing);
        }
        if self.edge_capped {
            words += "; the edge hydrogen of the finished row is still on";
        }
        words
    }
}
