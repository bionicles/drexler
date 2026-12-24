//! The shipped trajectories must show what their metadata claims.
#![cfg(feature = "bake")]

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use apm_md::build::{PLACES, Place};
use apm_md::element::Element;
use apm_md::metadata::Metadata;
use apm_md::molecules::{Formula, molecules_at};
use apm_md::scenario::etch::GAS_CARBONS;
use apm_md::scenario::layer;
use apm_md::scenario::layer::record::indices;
use apm_md::scenario::stiffness::thermal_once;
use apm_md::structure::{Motion, Role};
use apm_md::traj::{Trajectory, bonds_with};

fn load(name: &str) -> (Trajectory, Metadata) {
    let stem = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/assets/md").join(name);
    let read = |extension: &str| {
        let path = stem.with_extension(extension);
        fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}; run `bake-md`", path.display()))
    };
    let trajectory = Trajectory::from_bytes(&read("apmt")).unwrap();
    let metadata: Metadata = serde_json::from_slice(&read("json")).unwrap();
    assert_eq!(metadata.atom_count, trajectory.atom_count());
    assert_eq!(metadata.frame_count, trajectory.frame_count());
    assert!(metadata.events.iter().all(|e| e.frame < trajectory.frame_count()));
    (trajectory, metadata)
}

type Bonds = Vec<(u32, u32)>;

/// Bonds broken and bonds formed between the first and the last frame.
fn changes(trajectory: &Trajectory) -> (Bonds, Bonds) {
    let (first, last) = (trajectory.bonds(0), trajectory.bonds(trajectory.frame_count() - 1));
    let without = |a: &[(u32, u32)], b: &[(u32, u32)]| a.iter().filter(|x| !b.contains(x)).copied().collect();
    (without(&first, &last), without(&last, &first))
}

/// Frame at which the named event happens.
fn event(metadata: &Metadata, name: &str) -> usize {
    metadata.events.iter().find(|e| e.name == name).unwrap_or_else(|| panic!("no event {name}")).frame
}

fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt()
}

/// Roles at the ends of a bond, payload first.
fn roles(trajectory: &Trajectory, (i, j): (u32, u32)) -> [Role; 2] {
    let mut roles = [i, j].map(|k| trajectory.roles[k as usize]);
    roles.sort_by_key(|&r| r != Role::Payload);
    roles
}

#[test]
fn abstraction_moves_exactly_one_hydrogen_to_the_tool() {
    let (trajectory, metadata) = load("abstract");
    let (broken, formed) = changes(&trajectory);
    assert_eq!((broken.len(), formed.len()), (1, 1));
    assert_eq!(roles(&trajectory, broken[0]), [Role::Payload, Role::Workpiece]);
    assert_eq!(roles(&trajectory, formed[0]), [Role::Payload, Role::Tool]);
    assert_eq!(metadata.events[0].name, "h_transfer");
    assert!(metadata.reaction_energy_ev < -1.0);
    assert!(metadata.surrogates.is_empty() && metadata.surrogate_bonds.is_empty());
}

#[test]
fn placement_leaves_the_payload_on_the_workpiece() {
    let (trajectory, metadata) = load("place");
    let (broken, formed) = changes(&trajectory);
    assert_eq!((broken.len(), formed.len()), (1, 1));
    assert_eq!(roles(&trajectory, broken[0]), [Role::Payload, Role::Tool]);
    assert_eq!(roles(&trajectory, formed[0]), [Role::Payload, Role::Workpiece]);
    assert!(event(&metadata, "payload_bonded") < event(&metadata, "tool_released"));
    // The weakened bond is the one that breaks, and it is declared.
    let surrogate = metadata.surrogate_bonds[0];
    assert!(surrogate.joins(broken[0].0 as usize, broken[0].1 as usize));
    assert!(!metadata.surrogates.is_empty());
    // It is said to break when it does, and not when a C–C bond of its length would have.
    let length = |frame: usize| {
        let [a, b] = surrogate.atoms.map(|i| trajectory.frame(frame)[i as usize]);
        f64::from(distance(a, b))
    };
    let released = event(&metadata, "tool_released");
    assert!((length(0) - surrogate.length).abs() < 0.2);
    assert!(surrogate.span(length(released)) > 2.65 && surrogate.span(length(released - 1)) < 2.75);
    assert!((released + 5..trajectory.frame_count()).all(|frame| length(frame) > 4.0));
}

/// The recording must show the stiffness given for it, and that must be a likely draw from the
/// runs that the main value was measured on.
#[test]
fn the_recordings_show_the_stiffness_they_claim() {
    for name in ["abstract", "place"] {
        let (trajectory, metadata) = load(name);
        let tip = metadata.tip_stiffness.unwrap();
        assert!(tip.free_frames < metadata.events[0].frame);
        let shown = thermal_once(&trajectory, tip.atom, tip.free_frames, metadata.temperature_k);
        let runs = metadata.reliability.unwrap().runs as f64;
        let directions = [tip.thermal.sideways, tip.thermal.vertical];
        for ((shown, claimed), all) in shown.into_iter().zip(tip.recording).zip(directions) {
            println!("{name}: {shown:.1} N/m, all runs {:.1} ± {:.1} N/m", all.value, all.error);
            assert!((shown / claimed - 1.0).abs() < 0.02);
            // Scatter of the mean square displacement between single runs, relative to its mean.
            let scatter = all.error / all.value * runs.sqrt();
            assert!((all.value / shown - 1.0).abs() < 3.0 * scatter);
        }
    }
}

#[test]
fn blocks_meet_without_reacting() {
    let (trajectory, metadata) = load("snap");
    assert_eq!(changes(&trajectory), (vec![], vec![]));
    let gap = |frame: usize| trajectory.observables[frame].tool_height;
    assert!(gap(0) > 4.5 && gap(trajectory.frame_count() - 1) < 3.0);
    assert_eq!(metadata.events[0].name, "contact");
    assert!(metadata.reaction_energy_kt < -10.0);
}

#[test]
fn blocks_part_from_the_edge_without_reacting() {
    let (trajectory, metadata) = load("peel");
    let last = trajectory.frame_count() - 1;
    let bonds = trajectory.bonds(0);
    assert!((1..=last).all(|frame| trajectory.bonds(frame) == bonds));
    let (opens, apart) = (event(&metadata, "opens"), event(&metadata, "apart"));
    assert!(opens < apart && apart < last);
    let gap = |frame: usize| trajectory.observables[frame].tool_height;
    assert!(gap(0) < 2.5 && gap(last) > 8.0);
    for (i, (a, b)) in trajectory.frame(0).iter().zip(trajectory.frame(last)).enumerate() {
        match trajectory.motions[i] {
            Motion::Fixed => assert_eq!(a, b),
            Motion::Driven => assert!(distance(*a, *b) > 7.0),
            Motion::Free => {}
        }
    }

    // The recording belongs to the table of pulls, and the text quotes the table.
    let pull = |way: &str, speed: f64| {
        metadata.pulls.iter().find(|p| p.way.starts_with(way) && p.speed_m_per_s == speed).unwrap()
    };
    let speed = metadata.tool_speed_m_per_s.unwrap();
    let (edge, straight) = (pull("from the edge", speed), pull("straight", speed));
    let work = f64::from(trajectory.observables[last].handle_work);
    assert!(edge.work_range_ev[0] - 0.01 <= work && work <= edge.work_range_ev[1] + 0.01);
    assert!((0.35..0.6).contains(&(edge.peak_nn / straight.peak_nn)));
    for pull in &metadata.pulls {
        let [least, most] = pull.peak_range_nn;
        assert!((least..=most).contains(&pull.mean_peak_nn));
        // Whatever the way and the speed, the same bodies end up equally far apart.
        assert!((pull.work_ev - edge.work_ev).abs() < 0.25);
    }
    assert!(metadata.description.contains(&format!("{:.1} nN", straight.peak_nn)));
}

#[test]
fn the_damaged_block_turns_into_gas() {
    let (trajectory, metadata) = load("etch");
    let census = metadata.census.as_ref().unwrap();
    let last = trajectory.frame_count() - 1;
    let formulas =
        |frame: usize| -> Vec<Formula> { molecules_at(&trajectory, frame).iter().map(|m| m.formula).collect() };
    let gas = |formulas: &[Formula]| {
        let carbon: usize = formulas.iter().map(|f| f.carbons).filter(|&c| c <= GAS_CARBONS).sum();
        carbon as f64 / census.carbon_atoms as f64
    };

    // At first there is one block and pure hydrogen, all of which came in as gas.
    let start = formulas(0);
    assert_eq!(start[0].carbons, census.carbon_atoms);
    assert!(start[1..].iter().all(|f| *f == Formula { carbons: 0, hydrogens: 2 }));
    let supplied = trajectory.roles.iter().filter(|&&r| r == Role::Payload).count();
    assert_eq!(supplied, 2 * (start.len() - 1));

    let (first, half) = (event(&metadata, "first_molecule"), event(&metadata, "half_gone"));
    assert!(first < event(&metadata, "quarter_gone"));
    assert!(event(&metadata, "quarter_gone") < half);
    assert!(gas(&formulas(first)) > 0.0 && gas(&formulas(half)) >= 0.5);

    // The caveat about the lattice: few carbons still have four carbon neighbours by then.
    let in_lattice = |frame: usize| {
        let mut neighbours = vec![0; trajectory.atom_count()];
        let carbon = |i: u32| trajectory.elements[i as usize] == Element::C;
        for (i, j) in trajectory.bonds(frame).into_iter().filter(|&(i, j)| carbon(i) && carbon(j)) {
            neighbours[i as usize] += 1;
            neighbours[j as usize] += 1;
        }
        neighbours.iter().filter(|&&n| n == 4).count()
    };
    assert!(10 * in_lattice(event(&metadata, "quarter_gone")) < in_lattice(0));

    // The atoms in the last frame are the molecules that the census lists.
    let end = formulas(last);
    let entry = census.entries.last().unwrap();
    assert!((gas(&end) - entry.carbon_in_gas).abs() < 1e-3);
    for product in &census.products {
        let found = end.iter().filter(|f| f.to_string() == product.formula).count();
        assert_eq!(found, product.count, "{}", product.formula);
    }
    let acetylene = end.iter().filter(|f| **f == Formula { carbons: 2, hydrogens: 2 }).count();
    let share = 2.0 * acetylene as f64 / census.carbon_atoms as f64;
    assert!((share - census.carbon_in_acetylene).abs() < 1e-3);
    assert!(census.entries.iter().all(|e| e.counts.len() == census.kinds.len()));
}

/// Between two frames that follow from each other, no atom moves so far that the eye would lose
/// it. Across a cut they do.
#[test]
fn etching_can_be_followed_from_frame_to_frame() {
    let (trajectory, metadata) = load("etch");
    let radius = metadata.container_radius_angstrom.unwrap() as f32;
    let cuts: Vec<usize> = metadata.cuts.iter().map(|c| c.frame).collect();
    assert!(!cuts.is_empty() && metadata.cuts.is_sorted_by(|a, b| a.frame < b.frame && a.time_ps < b.time_ps));
    for frame in 1..trajectory.frame_count() {
        let (before, now) = (trajectory.frame(frame - 1), trajectory.frame(frame));
        let mut moved: Vec<f32> = before.iter().zip(now).map(|(a, b)| distance(*a, *b)).collect();
        moved.sort_by(f32::total_cmp);
        let [median, farthest] = [moved[moved.len() / 2], moved[moved.len() - 1]];
        if cuts.contains(&frame) {
            assert!(median > 3.0, "frame {frame} follows from the one before");
        } else {
            assert!(farthest < 4.5, "frame {frame}: an atom moves {farthest} Å");
        }
        assert!(now.iter().all(|x| distance(*x, [0.0; 3]) < radius + 2.0));
    }
    let carbon = trajectory.elements.iter().filter(|&&e| e == Element::C).count();
    assert_eq!(carbon, metadata.census.unwrap().carbon_atoms);
}

#[test]
fn held_atoms_stay_put_and_nothing_escapes() {
    for name in ["abstract", "place", "snap"] {
        let (trajectory, _) = load(name);
        let (first, last) = (trajectory.frame(0), trajectory.frame(trajectory.frame_count() - 1));
        for (i, (a, b)) in first.iter().zip(last).enumerate() {
            let moved = distance(*a, *b);
            let limit = match (trajectory.motions[i], trajectory.roles[i]) {
                (Motion::Fixed, _) => 1e-6,
                (Motion::Free, Role::Workpiece) => 6.0,
                _ => 10.0,
            };
            assert!(moved <= limit, "{name}: atom {i} moved {moved} Å");
        }
    }
}

#[test]
fn a_live_simulation_can_continue_from_a_frame() {
    use apm_md::simulation::{Config, Simulation};
    let (trajectory, metadata) = load("place");
    let config = Config { surrogate_bonds: metadata.surrogate_bonds, ..Config::default() };
    let middle = trajectory.frame_count() / 2;
    let mut simulation = Simulation::from_trajectory_frame(&trajectory, middle, config);
    simulation.step(200);
    assert!(simulation.temperature() < 600.0);
}

/// Bonds in one frame of the layer, across the edges of the cell as well, between atoms that are
/// there. An atom is given by its kind and place, hydrogen by its number. Pairs of old surface
/// atoms are left out: whether they are bonded depends on the atoms below, which are not recorded.
fn layer_bonds(trajectory: &Trajectory, metadata: &Metadata, frame: usize) -> BTreeSet<[(String, [usize; 2]); 2]> {
    let atoms = &metadata.layer.as_ref().unwrap().atoms;
    let there: Vec<usize> =
        (0..atoms.len()).filter(|&i| (atoms[i].first..=atoms[i].last).contains(&frame)).collect();
    let positions = trajectory.structure(frame).positions();
    let elements: Vec<Element> = there.iter().map(|&i| trajectory.elements[i]).collect();
    let positions: Vec<_> = there.iter().map(|&i| positions[i]).collect();
    let name = |k: u32| {
        let i = there[k as usize];
        (atoms[i].kind.clone(), if atoms[i].kind == "H" { [i, 0] } else { atoms[i].place })
    };
    let sorted = |(i, j)| {
        let mut ends = [name(i), name(j)];
        // Hydrogen last.
        ends.sort_by_key(|end| (end.0 == "H", end.clone()));
        ends
    };
    let bonds = bonds_with(&elements, &positions, &[], layer::boundary()).into_iter().map(sorted);
    bonds.filter(|ends| ends.iter().any(|end| end.0 != "S")).collect()
}

/// Compared with the lattice itself, not with what the sequence was meant to do.
#[test]
fn the_layer_ends_with_exactly_the_bonds_of_diamond() {
    let (trajectory, metadata) = load("layer");
    let found = layer_bonds(&trajectory, &metadata, trajectory.frame_count() - 1);
    let carbon = |kind: &str, place: Place| (kind.to_string(), indices(place));
    let mut expected = BTreeSet::new();
    for place in Place::all() {
        expected.insert([carbon("A", place), carbon("S", place)]);
        expected.extend(place.uppers().map(|upper| [carbon("A", place), carbon("B", upper)]));
    }
    let (hydrogen, carbons): (Vec<_>, Vec<_>) = found.into_iter().partition(|bond| bond[1].0 == "H");
    let carbons: BTreeSet<_> = carbons.into_iter().collect();
    let differences: Vec<_> = carbons.symmetric_difference(&expected).collect();
    assert!(differences.is_empty(), "{differences:?}");
    let capped: BTreeSet<_> = hydrogen.iter().map(|bond| bond[0].clone()).collect();
    assert_eq!((hydrogen.len(), capped), (PLACES, Place::all().map(|p| carbon("B", p)).collect()));

    // It is the same surface as before, one bilayer higher and shifted: no stacking fault.
    let atoms = &metadata.layer.as_ref().unwrap().atoms;
    let last = trajectory.structure(trajectory.frame_count() - 1);
    let mean = |ideal: fn(Place) -> glam::DVec3, kind: &str| {
        let offsets = Place::all().map(|p| {
            let i = atoms.iter().position(|a| a.kind == kind && a.place == indices(p)).unwrap();
            layer::boundary().displacement(ideal(p), last.atoms[i].position)
        });
        let offsets: Vec<_> = offsets.collect();
        let mean = offsets.iter().sum::<glam::DVec3>() / PLACES as f64;
        (mean, offsets.into_iter().map(|d| (d - mean).length()).fold(0.0, f64::max))
    };
    for (ideal, kind) in [(Place::surface as fn(_) -> _, "S"), (Place::lower, "A"), (Place::upper, "B")] {
        let (shift, spread) = mean(ideal, kind);
        assert!(shift.length() < 0.05 && spread < 0.02, "{kind}: {shift} {spread}");
    }
}

#[test]
fn every_atom_of_the_layer_is_accounted_for() {
    let (trajectory, metadata) = load("layer");
    let layer = metadata.layer.as_ref().unwrap();
    let last = trajectory.frame_count() - 1;
    assert_eq!((layer.steps.len(), layer.atoms.len()), (last, trajectory.atom_count()));
    let count = |kind: &str| layer.steps.iter().filter(|s| s.kind == kind).count();
    let counts = layer.counts;
    assert_eq!((counts.take, counts.lay, counts.give), (count("take"), count("lay"), count("give")));
    // Carbon: what is there at the end is the old surface and what was laid.
    let carbon =
        |frame: usize| layer.atoms.iter().filter(|a| a.kind != "H" && (a.first..=a.last).contains(&frame)).count();
    assert_eq!((carbon(0), carbon(last)), (PLACES, PLACES + 2 * counts.lay));
    assert_eq!(counts.lay, PLACES);
    // Hydrogen: taken = given + left over from the start, minus what covers the new surface.
    let hydrogen: Vec<_> = layer.atoms.iter().filter(|a| a.kind == "H").collect();
    let given = hydrogen.iter().filter(|a| a.first > 0).count();
    let taken = hydrogen.iter().filter(|a| a.last < last).count();
    assert_eq!((given, taken), (counts.give, counts.take));
    assert_eq!(PLACES + given - taken, PLACES);

    for (n, step) in layer.steps.iter().enumerate() {
        // Each step moves just the atoms it says, and they are parked whenever they are not there.
        let changed = |a: &apm_md::metadata::LayerAtom| a.first == n + 1 || a.last == n;
        let moved: BTreeSet<usize> =
            (0..layer.atoms.len()).filter(|&i| changed(&layer.atoms[i]) && n < last).collect();
        assert_eq!(step.atoms.iter().copied().collect::<BTreeSet<_>>(), moved, "step {n}");
        assert_eq!(moved.len(), if step.kind == "lay" { 2 } else { 1 });
    }
    for frame in 0..=last {
        for (atom, x) in layer.atoms.iter().zip(trajectory.frame(frame)) {
            let there = (atom.first..=atom.last).contains(&frame);
            assert_eq!(there, f64::from(x[2]) > layer.parked_at_angstrom + 10.0);
        }
        // Nothing floats about: every hydrogen that is there sits on a carbon.
        let held = layer_bonds(&trajectory, &metadata, frame).into_iter().filter(|b| b[1].0 == "H");
        let held: BTreeSet<_> = held.map(|b| b[1].1).collect();
        let present = hydrogen.iter().filter(|a| (a.first..=a.last).contains(&frame)).count();
        assert_eq!(held.len(), present, "frame {frame}");
    }
}

/// The numbers in the metadata of the layer agree with each other.
#[test]
fn the_layer_reports_its_failures() {
    let (_, metadata) = load("layer");
    let layer = metadata.layer.unwrap();
    let pairs: usize = layer.products.iter().map(|p| p.pairs).sum();
    assert_eq!(pairs, layer.counts.lay);
    assert!(layer.products.iter().all(|p| p.pairs <= p.right && p.right <= p.tries));
    assert!(layer.steps.iter().all(|s| s.lattice_bonds == s.unlike_diamond.is_empty()));
    assert!(layer.steps.last().unwrap().lattice_bonds);
    assert!(layer.tools.iter().all(|t| t.right <= t.handed_over && t.handed_over <= t.runs));
    let runs: usize = layer.tools.iter().map(|t| t.runs).sum();
    assert!(layer.tools_summary.starts_with(&format!("{runs} runs")));
    assert!(metadata.reliability.is_none(), "the recording is a choice of successes");
}
