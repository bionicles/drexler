//! Turns the stages of [`growth`](super::growth) into a recording with one frame per state.

use std::collections::BTreeMap;

use glam::DVec3;

use super::growth::Stage;
use super::{Carbon, Identity, Kind, Snapshot};
use crate::build::{COLUMNS, Place, ROWS, edges};
use crate::element::Element;
use crate::metadata::{Layer, LayerAtom, LayerCounts, LayerPlace, LayerProducts, LayerStep};
use crate::structure::{Atom, Role, Structure};
use crate::traj::{Observables, Trajectory};

/// Height at which atoms are kept while they are not there, Å.
const PARKED: f64 = -40.0;

const AXES: &str = "The recording has x along [-1 1 0], y along [-1 -1 2] and z up along [1 1 1], in \
    angstrom. The belt of the mill has x along [1 1 -2], y up and z along [1 -1 0]: x = -y, y = z and \
    z = -x of the recording. Places count i along x of the belt and j along its z.";

/// Row along the belt and position within it.
pub fn indices(place: Place) -> [usize; 2] {
    [(ROWS - place.row) % ROWS, (COLUMNS - place.column) % COLUMNS]
}

fn name(carbon: Carbon) -> String {
    format!("{carbon:?}")
}

fn surrounding(stage: &Stage) -> String {
    // As in the JSON of the enum.
    format!("{:?}", stage.surrounding)
}

/// The recording and what happens in it. `bare` is the state before the first stage.
pub fn record(bare: &Snapshot, stages: &[Stage]) -> (Trajectory, Layer) {
    let snapshots: Vec<&Snapshot> = std::iter::once(bare).chain(stages.iter().map(|s| &s.after)).collect();
    // First and last frame of every atom above the substrate, by its number.
    let mut lives: BTreeMap<usize, (Identity, usize, usize, DVec3)> = BTreeMap::new();
    for (frame, snapshot) in snapshots.iter().enumerate() {
        for ((&number, &identity), &x) in
            snapshot.numbers.iter().zip(&snapshot.identities).zip(&snapshot.positions)
        {
            if identity != Identity::Substrate {
                lives.entry(number).or_insert((identity, frame, frame, x)).2 = frame;
            }
        }
    }
    let index: BTreeMap<usize, usize> = lives.keys().enumerate().map(|(i, &number)| (number, i)).collect();
    let structure = Structure {
        atoms: lives
            .values()
            .map(|&(identity, first, _, x)| {
                let element = if identity == Identity::Hydrogen { Element::H } else { Element::C };
                Atom::at_rest(element, if first == 0 { Role::Workpiece } else { Role::Payload }, x)
            })
            .collect(),
    };
    let mut trajectory = Trajectory::new(&structure, 0.0);
    for snapshot in &snapshots {
        let mut positions: Vec<DVec3> = lives.values().map(|l| l.3.with_z(PARKED)).collect();
        for (number, &x) in snapshot.numbers.iter().zip(&snapshot.positions) {
            if let Some(&i) = index.get(number) {
                positions[i] = x;
            }
        }
        let potential_energy = (snapshot.energy - bare.energy) as f32;
        trajectory.push(&positions, Observables { potential_energy, ..Observables::default() });
    }

    let holder = |frame: usize, x: DVec3| {
        let snapshot = snapshots[frame];
        let cell = super::boundary();
        let carbons = snapshot.identities.iter().zip(&snapshot.positions).filter_map(|(i, &y)| match *i {
            Identity::Carbon(_, place) => Some((place, cell.displacement(x, y).length())),
            _ => None,
        });
        carbons.min_by(|a, b| a.1.total_cmp(&b.1)).expect("there are carbons").0
    };
    let atoms = lives
        .values()
        .map(|&(identity, first, last, x)| {
            let (kind, place) = match identity {
                Identity::Carbon(carbon, place) => (name(carbon), place),
                _ => ("H".into(), holder(first, x)),
            };
            LayerAtom { kind, place: indices(place), first, last }
        })
        .collect();

    let mut counts = LayerCounts::default();
    let mut products: BTreeMap<_, LayerProducts> = BTreeMap::new();
    let mut steps = Vec::new();
    for (frame, stage) in stages.iter().enumerate() {
        let encounter = stage.encounter;
        let kind = match encounter.kind {
            Kind::Take => {
                counts.take += 1;
                "take"
            }
            Kind::Lay => {
                counts.lay += 1;
                "lay"
            }
            Kind::Give => {
                counts.give += 1;
                "give"
            }
        };
        let group: Vec<&Stage> = stages.iter().filter(|s| s.group == stage.group).collect();
        let pair = group.iter().find(|s| s.encounter.kind == Kind::Lay).expect("every group lays a pair");
        if encounter.kind == Kind::Lay {
            let entry = products.entry(stage.surrounding).or_insert_with(|| LayerProducts {
                surrounding: surrounding(stage),
                pairs: 0,
                tries: 0,
                right: 0,
            });
            entry.pairs += 1;
            entry.right += stage.tries.0;
            entry.tries += stage.tries.1;
        }
        let (before, after) = (&snapshots[frame].numbers, &snapshots[frame + 1].numbers);
        let gone = before.iter().filter(|n| !after.contains(n));
        let come = after.iter().filter(|n| !before.contains(n));
        steps.push(LayerStep {
            kind: kind.into(),
            carbon: name(encounter.carbon),
            place: indices(encounter.place),
            side: encounter.side.to_array().map(|c| (c * 1000.0).round() / 1000.0),
            pair: indices(pair.encounter.place),
            surrounding: surrounding(stage),
            atoms: gone.chain(come).map(|n| index[n]).collect(),
            energy_ev: (stage.energy * 1000.0).round() / 1000.0,
            lattice_bonds: stage.faults.is_empty(),
            unlike_diamond: stage.faults.clone(),
        });
    }
    let edges = edges();
    let places = Place::all().map(|place| {
        let ([i, j], at) = (indices(place), place.surface());
        let nm = |x: f64, edge: f64| ((-x).rem_euclid(edge) * 1000.0).round() / 10_000.0;
        LayerPlace { i, j, x_nm: nm(at.y, edges.y), z_nm: nm(at.x, edges.x) }
    });
    let mut places: Vec<LayerPlace> = places.collect();
    places.sort_by_key(|p| (p.i, p.j));
    let layer = Layer {
        axes: AXES.into(),
        cell_angstrom: [edges.x, edges.y],
        parked_at_angstrom: PARKED,
        counts,
        places,
        atoms,
        steps,
        products: products.into_values().collect(),
        tools: Vec::new(),
        tools_summary: String::new(),
        alternatives: Vec::new(),
        theory: Vec::new(),
    };
    (trajectory, layer)
}
