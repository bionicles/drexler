//! The recorded layer, rebuilt as far as that is quick.
#![cfg(feature = "bake")]

use std::fs;
use std::path::PathBuf;

use apm_md::build::Place;
use apm_md::scenario::layer::tools::trials;
use apm_md::scenario::layer::{Carbon, Identity, Kind, State, boundary, growth, record, sequence};
use apm_md::traj::{QUANTUM, Trajectory};

fn recording() -> Trajectory {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web/assets/md/layer.apmt");
    Trajectory::from_bytes(&fs::read(path).unwrap()).unwrap()
}

/// The first four encounters, done again with the same random numbers, give the same frames.
#[test]
fn the_first_pair_comes_out_as_recorded() {
    let groups = sequence();
    let bare = State::bare();
    let start = bare.snapshot();
    let mut stages = Vec::new();
    growth::grow(bare, &groups[..1], 0, 1, 1, |new| stages.extend_from_slice(new)).unwrap();
    let (again, _) = record::record(&start, &stages);
    let recorded = recording();
    assert_eq!(again.frame_count(), 1 + groups[0].encounters.len());
    for frame in 0..again.frame_count() {
        // The recording has more atoms, all of which come later.
        for (x, y) in again.frame(frame).iter().zip(recorded.frame(frame)) {
            assert!((0..3).all(|k| (x[k] - y[k]).abs() <= QUANTUM), "frame {frame}: {x:?} {y:?}");
        }
    }
}

/// The last frame is the relaxed ideal structure of a finished layer, which owes nothing to the
/// way there.
#[test]
fn the_last_frame_is_the_ideal_layer() {
    let ideal = State::after(&sequence());
    assert_eq!(ideal.faults(), Vec::<String>::new());
    let recorded = recording();
    let last = recorded.structure(recorded.frame_count() - 1).positions();
    let mut compared = 0;
    for (identity, atom) in ideal.identities.iter().zip(&ideal.structure.atoms) {
        if *identity != Identity::Substrate {
            let distance = |x: &glam::DVec3| boundary().displacement(*x, atom.position).length();
            let nearest = last.iter().map(distance).fold(f64::INFINITY, f64::min);
            assert!(nearest < 0.02, "{identity:?}: {nearest} Å");
            compared += 1;
        }
    }
    assert_eq!(compared, 4 * Place::all().count());
}

#[test]
fn every_trial_is_about_an_encounter_of_the_sequence() {
    let groups = sequence();
    for trial in trials() {
        let encounter = groups[trial.group].encounters[trial.encounter];
        // Only C₂ has reason to be moved aside, and only next to a finished row is there an edge.
        assert!(encounter.kind == Kind::Lay || trial.swing == [0.0; 3]);
        assert!(!trial.edge_capped || groups[trial.group].encounters[1].carbon == Carbon::A);
    }
}
