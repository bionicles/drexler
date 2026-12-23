//! The shipped trajectories must show what their metadata claims.
#![cfg(feature = "bake")]

use std::fs;
use std::path::PathBuf;

use apm_md::metadata::Metadata;
use apm_md::structure::{Motion, Role};
use apm_md::traj::Trajectory;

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
    let frame = |name| metadata.events.iter().find(|e| e.name == name).unwrap().frame;
    assert!(frame("payload_bonded") < frame("tool_released"));
    // The weakened bond is the one that breaks, and it is declared.
    let surrogate = metadata.surrogate_bonds[0];
    assert!(surrogate.joins(broken[0].0 as usize, broken[0].1 as usize));
    assert!(!metadata.surrogates.is_empty());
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
fn held_atoms_stay_put_and_nothing_escapes() {
    for name in ["abstract", "place", "snap"] {
        let (trajectory, _) = load(name);
        let (first, last) = (trajectory.frame(0), trajectory.frame(trajectory.frame_count() - 1));
        for (i, (a, b)) in first.iter().zip(last).enumerate() {
            let moved = (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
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
