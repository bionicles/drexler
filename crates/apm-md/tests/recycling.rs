//! Parting two blocks and turning a block into gas, on systems small enough for a quick test.

use apm_md::build::block;
use apm_md::element::Element;
use apm_md::molecules::Formula;
use apm_md::scenario::etch::EtchExperiment;
use apm_md::scenario::peel::{PeelExperiment, Way};
use apm_md::structure::{Motion, Structure};
use glam::DVec3;

/// Two equal blocks of two bilayers, one on the other. As in the recordings, whose blocks have
/// six bilayers more and hence the same stacking, the hydrogens of one face sit in the hollows
/// of the other.
fn contact(apothem: f64) -> Structure {
    const GAP: f64 = 1.9;
    let mut pair = block(apothem, 2);
    let heights = || pair.atoms.iter().map(|a| a.position.z);
    let height = heights().fold(f64::MIN, f64::max) - heights().fold(f64::MAX, f64::min);
    let mut upper = pair.clone();
    upper.translate(DVec3::Z * (height + GAP));
    pair.append(&upper);
    pair
}

/// The gain from starting at an edge is that of a lever, so it is the same for every size.
#[test]
fn opening_from_the_edge_halves_the_force_at_any_size() {
    for apothem in [4.0, 6.5] {
        let experiment = PeelExperiment::new(contact(apothem));
        let [straight, edge] = [Way::Straight, Way::FromEdge].map(|way| experiment.quasi_static(way, 0.2));
        let [pull, lift] = [&straight, &edge].map(|resistance| resistance.peak().1);
        println!(
            "{:.2} nm²: {pull:.2} nN and {:.2} eV straight, {lift:.2} nN and {:.2} eV from the edge",
            experiment.area(),
            straight.work,
            edge.work,
        );
        assert!((0.4..0.55).contains(&(lift / pull)));
        assert!((1.0..2.5).contains(&(pull / experiment.area())), "pressure in GPa");
        // The far edge still sticks when the turn ends, so part of the work is yet to be done.
        assert!((0.6..1.0).contains(&(edge.work / straight.work)));
    }
}

#[test]
fn a_block_can_be_peeled_off_without_breaking_a_bond() {
    let experiment = PeelExperiment::new(contact(4.0));
    let run = experiment.run(Way::FromEdge, 400.0, 1);
    assert_eq!(run.failure, None);
    assert!(run.opens.unwrap() < run.apart.unwrap());
    assert!(run.resistance.work > 0.0);
    let (first, last) = (run.trajectory.frame(0), run.trajectory.frame(run.trajectory.frame_count() - 1));
    for (i, atom) in experiment.structure.atoms.iter().enumerate() {
        match atom.motion {
            Motion::Fixed => assert_eq!(first[i], last[i]),
            Motion::Driven => assert!(last[i][2] > first[i][2] + 4.0),
            Motion::Free => {}
        }
    }
}

#[test]
fn a_block_in_very_hot_hydrogen_turns_into_gas() {
    let mut experiment = EtchExperiment::with_block(4.0, 2);
    assert!(experiment.misfits() > 0);
    // Far hotter than in the recording, to be done within a picosecond.
    (experiment.temperature, experiment.duration) = (12_000.0, 1200.0);
    (experiment.hydrogens, experiment.radius) = (100, 13.0);
    let run = experiment.run(1);

    let elements = &run.trajectory.elements;
    let total = Formula {
        carbons: elements.iter().filter(|&&e| e == Element::C).count(),
        hydrogens: elements.iter().filter(|&&e| e == Element::H).count(),
    };
    for tally in &run.census {
        assert_eq!(tally.carbon(|_| true), total.carbons);
        assert_eq!(tally.formulas.iter().map(|f| f.hydrogens).sum::<usize>(), total.hydrogens);
    }
    assert_eq!(run.census[0].carbon_in_gas(), 0.0);
    assert!(run.census.last().unwrap().carbon_in_gas() > 0.0);
    assert_eq!(run.recorded(0), Some(0));
    let end = run.census.last().unwrap().frame;
    assert_eq!(run.recorded(end), Some(run.trajectory.frame_count() - 1));
    // Nothing gets far beyond the wall.
    let farthest = run.trajectory.frame(run.trajectory.frame_count() - 1).iter();
    let farthest = farthest.map(|x| x.iter().map(|c| c * c).sum::<f32>().sqrt()).fold(0.0, f32::max);
    assert!(farthest < 15.0);
}
